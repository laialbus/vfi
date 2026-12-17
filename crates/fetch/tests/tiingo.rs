//! One ask of Tiingo: the request it becomes, the order it is sent in, and how
//! its answer is read.
//!
//! Nothing here reaches a real source. The key, every ticker, every row of the
//! ticker list and every body are invented, but for `BRK-B`, which is how
//! Tiingo spells a class share. Each body has the shape
//! `sessions/2026-12-14-lead.md` recorded, and none of its figures is one Tiingo
//! published. Time is driven, on both clocks at once.

use std::collections::BTreeSet;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use vfi_contracts::fetch_analyze::{Answer, CloseCurrency, Reason, SplitFactor, Splits, Unstated};
use vfi_fetch::funnel::Calendar;
use vfi_fetch::price::spent::{Entry, InMemory, SpentRecord, Unkept};
use vfi_fetch::price::{
    Answers, Ask, PriceProvider, REQUESTS_PER_DAY, SYMBOLS_PER_MONTH, TickerList, Tiingo,
    ticker_list,
};
use vfi_fetch::{
    ApiKey, Cleared, Clock, Pace, Response, SystemClock, TIINGO_DAILY_WINDOW, TIINGO_HOST,
    TIINGO_MINIMUM_SPACING, TIINGO_MONTHLY_WINDOW, TIINGO_REQUESTS_PER_DAY,
    TIINGO_SYMBOLS_PER_MONTH, Ticker, Transport,
};

/// Invented, and belonging to nobody. Upper case, so that no three characters of
/// it turn up in a message by chance.
const KEY: &str = "INVENTED0KEY0FOR0TESTS";

/// Invented: two trading days inside every range a valuation date of
/// 2030-06-28 is asked over, and no split.
const BODY: &[u8] = br#"[
{"date":"2030-06-27T00:00:00.000Z","close":20.5,"high":21.0,"low":20.0,"open":20.25,"volume":1000,"adjClose":20.5,"adjHigh":21.0,"adjLow":20.0,"adjOpen":20.25,"adjVolume":1000,"divCash":0.0,"splitFactor":1.0},
{"date":"2030-06-28T00:00:00.000Z","close":21.25,"high":21.5,"low":20.5,"open":20.5,"volume":1200,"adjClose":21.25,"adjHigh":21.5,"adjLow":20.5,"adjOpen":20.5,"adjVolume":1200,"divCash":0.0,"splitFactor":1.0}
]"#;

const SECOND: Duration = Duration::from_secs(1);

/// Both clocks, passing only when a request waits. The wall clock can also be
/// set, as a machine's can, and the other cannot.
#[derive(Clone)]
struct Time(Arc<Mutex<(Instant, SystemTime)>>);

impl Time {
    fn new() -> Self {
        let wall = UNIX_EPOCH + Duration::from_secs(1_900_000_000);
        Self(Arc::new(Mutex::new((Instant::now(), wall))))
    }

    fn both(&self) -> MutexGuard<'_, (Instant, SystemTime)> {
        self.0.lock().expect("no case here panics under this lock")
    }

    fn wall(&self) -> SystemTime {
        self.both().1
    }

    fn set_back(&self, by: Duration) {
        self.both().1 -= by;
    }
}

impl Clock for Time {
    fn now(&self) -> Instant {
        self.both().0
    }

    fn wait_until(&self, moment: Instant) {
        let mut both = self.both();
        let waited = moment.saturating_duration_since(both.0);
        both.0 += waited;
        both.1 += waited;
    }
}

impl Calendar for Time {
    fn now(&self) -> SystemTime {
        self.wall()
    }
}

/// The in-memory record, where a transport can read it while an ask holds it.
#[derive(Clone)]
struct Spent {
    kept: Arc<Mutex<InMemory>>,
    /// Whether an entry is said to have landed. It counts either way.
    lands: bool,
}

impl Spent {
    fn holding(entries: impl IntoIterator<Item = Entry>) -> Self {
        let mut kept = InMemory::new();
        for entry in entries {
            kept.record(entry)
                .expect("a record in memory takes an entry");
        }
        Self {
            kept: Arc::new(Mutex::new(kept)),
            lands: true,
        }
    }

    fn entries(&self) -> Vec<Entry> {
        self.after(UNIX_EPOCH)
    }
}

impl SpentRecord for Spent {
    fn record(&mut self, entry: Entry) -> Result<(), Unkept> {
        self.kept
            .lock()
            .expect("no case here panics under this lock")
            .record(entry)?;
        if self.lands {
            return Ok(());
        }
        Err(Unkept::Unwritten {
            why: io::Error::other("the stand-in record has no disk"),
        })
    }

    fn after(&self, moment: SystemTime) -> Vec<Entry> {
        self.kept
            .lock()
            .expect("no case here panics under this lock")
            .after(moment)
    }
}

/// One request as the transport was handed it.
struct Sent {
    url: String,
    target: String,
    left: Instant,
    /// What was on record at that moment.
    on_record: Vec<Entry>,
}


/// A source with no wire: it answers with a status and its body, or fails where
/// it has no status.
struct Source {
    status: Option<u16>,
    body: Vec<u8>,
    time: Time,
    spent: Spent,
    sent: Arc<Mutex<Vec<Sent>>>,
}

impl Transport for Source {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        self.sent
            .lock()
            .expect("no case here panics under this lock")
            .push(Sent {
                url: request.url().to_owned(),
                target: request.target().to_owned(),
                left: Clock::now(&self.time),
                on_record: self.spent.entries(),
            });

        let status = self
            .status
            .ok_or_else(|| io::Error::other("the stand-in transport has no wire"))?;
        Ok(Response {
            status,
            body: self.body.clone(),
        })
    }
}

/// Where the invented ticker list is served from, as the provider records it.
const LIST: &str = "https://apimedia.tiingo.com/docs/tiingo/daily/supported_tickers.zip";

/// The list's header, which the provider reads it under.
const HEADER: &str = "ticker,exchange,assetType,priceCurrency,startDate,endDate";

/// A source of the ticker list with no wire, answering its one request with an
/// archive of `rows`.
struct Listing(Option<Vec<u8>>);

impl Transport for Listing {
    fn send(&mut self, _: Cleared<'_>) -> io::Result<Response> {
        let body = self.0.take().expect("the list is asked for once");
        Ok(Response { status: 200, body })
    }
}

/// The invented list holding `rows`, each written as the list writes one.
fn listing(rows: &[&str]) -> TickerList {
    let mut text = format!("{HEADER}\n");
    for row in rows {
        text.push_str(row);
        text.push('\n');
    }
    ticker_list(
        Listing(Some(archive(text.as_bytes()))),
        Pace::tiingo_media(SystemClock),
    )
    .expect("the invented list reads")
}

/// A list stating dollars for every ticker a case here prices, whatever the
/// dates.
fn dollars() -> TickerList {
    let rows: Vec<String> = ["BRK-B", "NEW", "OLD", "ONEMORE", "VF IQ", "VFIQ"]
        .iter()
        .map(|ticker| format!("{ticker},EXCH,Stock,USD,2000-01-03,2030-12-31"))
        .collect();
    listing(&rows.iter().map(String::as_str).collect::<Vec<_>>())
}

fn usd() -> CloseCurrency {
    CloseCurrency::Stated {
        code: "USD".into(),
        retrieved_from: LIST.into(),
    }
}

/// A zip archive of one stored file holding `content`, laid out as PKWARE's
/// APPNOTE.TXT lays one out.
fn archive(content: &[u8]) -> Vec<u8> {
    let name = b"tickers.csv";
    let name_length = u16::try_from(name.len()).expect("a short name");
    let size = u32::try_from(content.len()).expect("an invented list is small");
    let crc = crc32(content);

    let mut zip = Vec::new();
    zip.extend(0x0403_4b50_u32.to_le_bytes());
    for half in [20_u16, 0, 0, 0, 0] {
        zip.extend(half.to_le_bytes());
    }
    for word in [crc, size, size] {
        zip.extend(word.to_le_bytes());
    }
    zip.extend(name_length.to_le_bytes());
    zip.extend(0_u16.to_le_bytes());
    zip.extend(name);
    zip.extend(content);

    let central = u32::try_from(zip.len()).expect("an invented archive is small");
    zip.extend(0x0201_4b50_u32.to_le_bytes());
    for half in [20_u16, 20, 0, 0, 0, 0] {
        zip.extend(half.to_le_bytes());
    }
    for word in [crc, size, size] {
        zip.extend(word.to_le_bytes());
    }
    for half in [name_length, 0, 0, 0, 0] {
        zip.extend(half.to_le_bytes());
    }
    zip.extend(0_u32.to_le_bytes());
    zip.extend(0_u32.to_le_bytes());
    zip.extend(name);
    let directory = u32::try_from(zip.len()).expect("an invented archive is small") - central;

    zip.extend(0x0605_4b50_u32.to_le_bytes());
    for half in [0_u16, 0, 1, 1] {
        zip.extend(half.to_le_bytes());
    }
    zip.extend(directory.to_le_bytes());
    zip.extend(central.to_le_bytes());
    zip.extend(0_u16.to_le_bytes());
    zip
}

/// The CRC-32 a zip archive states, bit by bit.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                0xEDB8_8320 ^ (crc >> 1)
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// A session: a fresh provider and a fresh pace over a record that may have been
/// kept before it.
struct Session {
    tiingo: Tiingo<Source>,
    time: Time,
    spent: Spent,
    sent: Arc<Mutex<Vec<Sent>>>,
}

impl Session {
    fn under(key: Option<ApiKey>, status: Option<u16>, time: &Time, spent: &Spent) -> Self {
        Self::answering_under(key, status, BODY, time, spent)
    }

    fn answering_under(
        key: Option<ApiKey>,
        status: Option<u16>,
        body: &[u8],
        time: &Time,
        spent: &Spent,
    ) -> Self {
        Self::listed_under(key, status, body, time, spent, dollars())
    }

    fn listed_under(
        key: Option<ApiKey>,
        status: Option<u16>,
        body: &[u8],
        time: &Time,
        spent: &Spent,
        tickers: TickerList,
    ) -> Self {
        let sent = Arc::default();
        let source = Source {
            status,
            body: body.to_vec(),
            time: time.clone(),
            spent: spent.clone(),
            sent: Arc::clone(&sent),
        };
        Self {
            tiingo: Tiingo::new(source, key, Pace::tiingo(time.clone()), tickers),
            time: time.clone(),
            spent: spent.clone(),
            sent,
        }
    }

    fn new(time: &Time, spent: &Spent) -> Self {
        Self::under(Some(ApiKey::new(KEY)), Some(200), time, spent)
    }

    /// A first session under a key, whose source answers 200 with `body`.
    fn answering(body: &[u8]) -> Self {
        let key = Some(ApiKey::new(KEY));
        Self::answering_under(key, Some(200), body, &Time::new(), &Spent::holding([]))
    }

    fn answer(&mut self, ask: &Ask) -> Answers {
        self.tiingo.ask(ask, &mut self.spent, &self.time)
    }

    fn ask(&mut self, ticker: &str) -> Answers {
        self.answer(&ask(ticker, "2030-06-28", &[]))
    }

    fn sent(&self) -> MutexGuard<'_, Vec<Sent>> {
        self.sent
            .lock()
            .expect("no case here panics under this lock")
    }
}

fn ask(ticker: &str, valuation_date: &str, earlier_dates: &[&str]) -> Ask {
    Ask::new(&Ticker::new(ticker), valuation_date, earlier_dates).expect("this can be asked")
}

fn left(moment: SystemTime, ticker: &str) -> Entry {
    Entry::new(moment, ticker, TIINGO_HOST)
}

/// The one request `ask` is sent as.
fn url_of(ask: &Ask) -> String {
    let mut session = Session::new(&Time::new(), &Spent::holding([]));
    session.answer(ask);
    let sent = session.sent();
    assert_eq!(sent.len(), 1);
    sent[0].url.clone()
}

fn start_of(url: &str) -> &str {
    let (_, range) = url.split_once("startDate=").expect("a start is asked for");
    range.split_once('&').expect("an end follows it").0
}

/// `reason` for every date `Session::ask` asks and for the split list.
fn absent(reason: Reason) -> Answers {
    Answers {
        at_valuation_date: Answer::Absence {
            date_asked: "2030-06-28".into(),
            reason: reason.clone(),
        },
        at_earlier_dates: vec![],
        splits: Splits::Absence { reason },
        close_currency: usd(),
    }
}

fn spent(allowance: &str) -> Answers {
    absent(Reason::AllowanceSpent {
        allowance: Box::from(allowance),
    })
}

fn is_answered(answers: &Answers) -> bool {
    matches!(answers.at_valuation_date, Answer::Price { .. })
}

fn price(date_asked: &str, trading_date: &str, close: &str, url: &str) -> Answer {
    Answer::Price {
        date_asked: date_asked.into(),
        trading_date: trading_date.into(),
        close: close.into(),
        retrieved_from: url.into(),
    }
}

fn no_close(date_asked: &str) -> Answer {
    Answer::Absence {
        date_asked: date_asked.into(),
        reason: Reason::NoClose {},
    }
}

fn too_old(date_asked: &str, last_traded: &str) -> Answer {
    Answer::Absence {
        date_asked: date_asked.into(),
        reason: Reason::CloseTooOld {
            last_traded: last_traded.into(),
        },
    }
}

fn split(date: &str, factor: &str) -> SplitFactor {
    SplitFactor {
        date: date.into(),
        factor: factor.into(),
    }
}

#[test]
fn one_ask_is_one_request_and_its_answer_comes_back_read() {
    let time = Time::new();
    let body = br#"[
{"date":"2027-12-31T00:00:00.000Z","close":18.0,"splitFactor":1.0},
{"date":"2028-12-29T00:00:00.000Z","close":19.75,"splitFactor":1.0},
{"date":"2029-12-31T00:00:00.000Z","close":20.0,"splitFactor":1.0},
{"date":"2030-06-28T00:00:00.000Z","close":21.25,"splitFactor":1.0}
]"#;
    let key = Some(ApiKey::new(KEY));
    let mut session =
        Session::answering_under(key, Some(200), body, &time, &Spent::holding([]));

    let answers = session.answer(&ask(
        "BRK-B",
        "2030-06-28",
        &["2029-12-31", "2027-12-31", "2028-12-31", "2027-12-31"],
    ));

    let url =
        "https://api.tiingo.com/tiingo/daily/BRK-B/prices?startDate=2027-12-24&endDate=2030-06-28";
    let sent = session.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].url, url);

    assert_eq!(
        answers,
        Answers {
            at_valuation_date: price("2030-06-28", "2030-06-28", "21.25", url),
            at_earlier_dates: vec![
                price("2027-12-31", "2027-12-31", "18.0", url),
                price("2028-12-31", "2028-12-29", "19.75", url),
                price("2029-12-31", "2029-12-31", "20.0", url),
            ],
            splits: Splits::Listed { factors: vec![] },
            close_currency: usd(),
        }
    );
    assert_eq!(session.spent.entries(), [left(time.wall(), "BRK-B")]);
}


/// 19 April 2030 is Good Friday, when the New York exchanges close, so the last
/// close on or before that Sunday is Thursday's.
#[test]
fn a_sunday_after_a_friday_holiday_has_the_thursday_in_range() {
    for ask in [
        ask("VFIQ", "2030-04-21", &[]),
        ask("VFIQ", "2030-06-28", &["2030-04-21"]),
    ] {
        let url = url_of(&ask);
        assert!(start_of(&url) <= "2030-04-18", "{url}");
    }
}

#[test]
fn an_ask_reaching_past_thirty_years_is_sent_for_thirty() {
    for (valuation, earlier, start) in [
        ("2030-06-28", "1971-12-31", "2000-06-28"),
        ("2030-06-28", "2000-07-01", "2000-06-28"),
        ("2030-06-28", "2000-07-06", "2000-06-29"),
        ("2028-02-29", "1971-12-31", "1998-03-01"),
    ] {
        let url = url_of(&ask("VFIQ", valuation, &[earlier]));
        assert_eq!(start_of(&url), start, "{url}");
        assert!(url.ends_with(&format!("&endDate={valuation}")), "{url}");
    }
}

#[test]
fn a_ticker_stays_one_path_segment_whatever_it_holds() {
    for (ticker, segment) in [
        ("BRK-B", "BRK-B"),
        ("VF/IQ", "VF%2FIQ"),
        ("../VFIQ", "..%2FVFIQ"),
        ("VFIQ?X=1&Y", "VFIQ%3FX%3D1%26Y"),
        ("VFIQ#X", "VFIQ%23X"),
        ("%2E%2E", "%252E%252E"),
        ("VF IQ", "VF%20IQ"),
        ("VFIQ\r\nHOST: X", "VFIQ%0D%0AHOST%3A%20X"),
        ("VFIQ\\X", "VFIQ%5CX"),
        ("VFIQ\u{c9}", "VFIQ%C3%89"),
    ] {
        let time = Time::new();
        let mut session = Session::new(&time, &Spent::holding([]));

        let reply = session.ask(ticker);

        assert!(is_answered(&reply), "{ticker:?} gave {reply:?}");
        assert_eq!(
            session.sent()[0].target,
            format!("/tiingo/daily/{segment}/prices?startDate=2030-06-21&endDate=2030-06-28")
        );
        assert_eq!(session.spent.entries(), [left(time.wall(), segment)]);
    }
}

#[test]
fn an_entry_thirty_seconds_old_holds_a_later_sessions_first_request_forty_two() {
    let time = Time::new();
    let (began, wall) = *time.both();
    let mut session = Session::new(
        &time,
        &Spent::holding([
            left(wall - SECOND * 30, "VFIQ"),
            left(wall - SECOND * 900, "VFIR"),
        ]),
    );

    assert!(is_answered(&session.ask("VFIQ")));

    assert_eq!(session.sent()[0].left, began + SECOND * 42);
    let newest = session.spent.entries().pop();
    assert_eq!(newest, Some(left(wall + SECOND * 42, "VFIQ")));
}

#[test]
fn a_thousand_entries_inside_a_day_send_nothing() {
    let time = Time::new();
    let (began, wall) = *time.both();
    let inside = left(wall - TIINGO_DAILY_WINDOW + SECOND, "VFIQ");
    let outside = left(wall - TIINGO_DAILY_WINDOW, "VFIQ");

    let full = vec![inside.clone(); TIINGO_REQUESTS_PER_DAY];
    let mut session = Session::new(&time, &Spent::holding(full.clone()));
    assert_eq!(session.ask("VFIQ"), spent(REQUESTS_PER_DAY));
    assert_eq!(REQUESTS_PER_DAY, "requests_per_day");
    assert!(session.sent().is_empty());
    assert_eq!(session.spent.entries(), full);
    assert_eq!(Clock::now(&time), began);

    let mut room = vec![inside; TIINGO_REQUESTS_PER_DAY - 1];
    room.extend(vec![outside; 10]);
    let mut session = Session::new(&time, &Spent::holding(room));
    assert!(is_answered(&session.ask("VFIQ")));
    assert_eq!(session.ask("VFIQ"), spent(REQUESTS_PER_DAY));
    assert_eq!(session.sent().len(), 1);
}

#[test]
fn a_month_of_five_hundred_tickers_takes_no_new_one_and_still_sends_a_counted_one() {
    let time = Time::new();
    let wall = time.wall();
    let tickers =
        |count: usize, at: SystemTime| (0..count).map(move |nth| left(at, &format!("VFI{nth}")));
    let inside = wall - TIINGO_MONTHLY_WINDOW + SECOND;

    let full: Vec<_> = tickers(TIINGO_SYMBOLS_PER_MONTH, inside).collect();
    let mut session = Session::new(&time, &Spent::holding(full.clone()));
    assert_eq!(session.ask("NEW"), spent(SYMBOLS_PER_MONTH));
    assert_eq!(SYMBOLS_PER_MONTH, "symbols_per_month");
    assert!(session.sent().is_empty());
    assert_eq!(session.spent.entries(), full);
    assert!(is_answered(&session.ask("VFI0")));

    // Two requests for one ticker are one symbol, and one at the window's edge
    // has left it.
    let room = tickers(TIINGO_SYMBOLS_PER_MONTH - 1, inside)
        .chain(tickers(TIINGO_SYMBOLS_PER_MONTH - 1, inside + SECOND))
        .chain([left(wall - TIINGO_MONTHLY_WINDOW, "OLD")]);
    let mut session = Session::new(&time, &Spent::holding(room));
    assert!(is_answered(&session.ask("NEW")));
    assert_eq!(session.ask("OLD"), spent(SYMBOLS_PER_MONTH));
}

/// The record names a counted ticker as it was sent, so one that is encoded has
/// to be looked for that way.
#[test]
fn a_counted_ticker_is_known_by_the_characters_that_were_sent() {
    let time = Time::new();
    let full = (1..TIINGO_SYMBOLS_PER_MONTH)
        .map(|nth| format!("VFI{nth}"))
        .chain(["VF%20IQ".to_owned()])
        .map(|ticker| left(time.wall() - TIINGO_DAILY_WINDOW * 2, &ticker));
    let mut session = Session::new(&time, &Spent::holding(full));

    assert!(is_answered(&session.ask("VF IQ")));
}

#[test]
fn a_record_gone_stale_holds_nothing_back() {
    let time = Time::new();
    let (began, wall) = *time.both();
    let stale = (0..TIINGO_REQUESTS_PER_DAY)
        .map(|nth| left(wall - TIINGO_MONTHLY_WINDOW, &format!("VFI{nth}")));
    let mut session = Session::new(&time, &Spent::holding(stale));

    assert!(is_answered(&session.ask("NEW")));

    assert_eq!(session.sent()[0].left, began);
}

#[test]
fn a_stamp_later_than_the_wall_clock_owes_one_spacing_at_most() {
    for ahead in [SECOND, TIINGO_DAILY_WINDOW * 365] {
        let time = Time::new();
        let (began, wall) = *time.both();
        let mut session = Session::new(&time, &Spent::holding([left(wall + ahead, "VFIQ")]));

        assert!(is_answered(&session.ask("VFIQ")));

        assert_eq!(session.sent()[0].left, began + TIINGO_MINIMUM_SPACING);
    }
}

/// The same inside one session, where the pace is owed a turn of its own and
/// the later stamp is the earlier request's.
#[test]
fn a_clock_set_back_between_two_asks_costs_the_second_one_spacing() {
    let time = Time::new();
    let began = Clock::now(&time);
    let mut session = Session::new(&time, &Spent::holding([]));

    for nth in 0..3 {
        assert!(is_answered(&session.ask("VFIQ")));
        assert_eq!(
            session.sent().last().expect("it was sent").left,
            began + TIINGO_MINIMUM_SPACING * nth
        );
        time.set_back(SECOND * 3600);
    }
}

#[test]
fn the_entry_is_on_record_when_the_transport_is_handed_the_request() {
    let time = Time::new();
    let wall = time.wall();
    let earlier = left(wall - SECOND * 30, "VFIR");
    let mut session = Session::new(&time, &Spent::holding([earlier.clone()]));

    session.ask("VFIQ");

    let this = left(wall + SECOND * 42, "VFIQ");
    assert_eq!(session.sent()[0].on_record, [earlier, this]);
}

#[test]
fn an_entry_the_record_could_not_keep_is_still_sent_and_still_counts() {
    let time = Time::new();
    let began = Clock::now(&time);
    let mut unkept = Spent::holding([]);
    unkept.lands = false;

    for nth in 0..2 {
        let mut session = Session::new(&time, &unkept);
        assert!(is_answered(&session.ask("VFIQ")));
        assert_eq!(session.sent()[0].left, began + TIINGO_MINIMUM_SPACING * nth);
    }
}

#[test]
fn a_request_refused_or_lost_on_the_wire_stays_counted() {
    let refused = |status| absent(Reason::Refused { status });
    let unreachable = absent(Reason::Unreachable {
        why: "api.tiingo.com: not reached, because the stand-in transport has no wire".into(),
    });

    for (status, expected) in [
        (Some(204), refused(204)),
        (Some(302), refused(302)),
        (Some(403), refused(403)),
        (Some(404), refused(404)),
        (Some(429), refused(429)),
        (Some(500), refused(500)),
        (None, unreachable),
    ] {
        let time = Time::new();
        let key = Some(ApiKey::new(KEY));
        let mut session = Session::under(key, status, &time, &Spent::holding([]));

        assert_eq!(session.ask("VFIQ"), expected);

        assert_eq!(session.spent.entries(), [left(time.wall(), "VFIQ")]);
    }
}

#[test]
fn without_a_key_that_can_be_sent_nothing_is_sent_and_nothing_recorded() {
    let unsendable = format!("{KEY}\r\nX-SECOND: {KEY}");
    for (key, reason) in [
        (None, Reason::NoKey {}),
        (
            Some(ApiKey::new(&unsendable)),
            Reason::KeyNotAHeaderValue {},
        ),
    ] {
        let time = Time::new();
        let (began, wall) = *time.both();
        let before = [left(wall - SECOND * 30, "VFIQ")];
        let mut session = Session::under(key, Some(200), &time, &Spent::holding(before.clone()));

        assert_eq!(session.ask("VFIQ"), absent(reason));

        assert!(session.sent().is_empty());
        assert_eq!(session.spent.entries(), before);
        assert_eq!(Clock::now(&time), began);
    }
}

#[test]
fn nothing_that_comes_back_or_goes_on_record_holds_any_part_of_the_key() {
    let time = Time::new();
    let unsendable = format!("{KEY}\u{e9}");
    let full = vec![left(time.wall(), "VFIQ"); TIINGO_REQUESTS_PER_DAY];

    for (key, status, before) in [
        (KEY, Some(200), vec![]),
        (KEY, Some(403), vec![]),
        (KEY, None, vec![]),
        (KEY, Some(200), full),
        (&*unsendable, Some(200), vec![]),
    ] {
        let key = Some(ApiKey::new(key));
        let mut session = Session::under(key, status, &time, &Spent::holding(before));

        let reply = session.ask("VFIQ");

        let shown = format!("{reply:?} {:?}", session.spent.entries());
        for part in KEY.as_bytes().windows(3) {
            let part = std::str::from_utf8(part).expect("the invented key is ASCII");
            assert!(!shown.contains(part), "{part} is in {shown}");
        }
    }
}

#[test]
fn a_shortlist_of_five_hundred_fits_one_day_and_the_next_ticker_waits_for_the_month() {
    let time = Time::new();
    let mut session = Session::new(&time, &Spent::holding([]));

    for nth in 0..TIINGO_SYMBOLS_PER_MONTH {
        let reply = session.ask(&format!("VFI{nth}"));
        assert!(is_answered(&reply), "{nth} gave {reply:?}");
    }
    assert_eq!(session.ask("ONEMORE"), spent(SYMBOLS_PER_MONTH));

    let sent = session.sent();
    assert_eq!(sent.len(), 500);
    let asked: BTreeSet<_> = sent.iter().map(|request| &request.url).collect();
    assert_eq!(asked.len(), 500);

    let took = sent[499].left - sent[0].left;
    assert_eq!(took, TIINGO_MINIMUM_SPACING * 499);
    assert!(took < TIINGO_DAILY_WINDOW);
}

/// Every date `answers` holds and its split list carry one `unreadable`, and
/// what that is.
fn unreadable(answers: &Answers) -> String {
    let Splits::Absence {
        reason: Reason::Unreadable { why },
    } = &answers.splits
    else {
        panic!("the split list is not unreadable in {answers:?}");
    };
    let every = std::iter::once(&answers.at_valuation_date).chain(&answers.at_earlier_dates);
    for answer in every {
        let Answer::Absence { reason, .. } = answer else {
            panic!("{answer:?} is not an absence");
        };
        assert_eq!(
            *reason,
            Reason::Unreadable { why: why.clone() },
            "{answers:?}"
        );
    }
    why.to_string()
}

/// A row of the recorded shape, every field invented.
fn row(date: &str, close: &str, factor: &str) -> String {
    format!(
        r#"{{"date":"{date}","close":{close},"high":99.0,"low":1.0,"open":50.0,"volume":1000,"adjClose":77.0,"adjHigh":99.0,"adjLow":1.0,"adjOpen":50.0,"adjVolume":1000,"divCash":0.0,"splitFactor":{factor}}}"#
    )
}

fn body(rows: &[String]) -> Vec<u8> {
    format!("[{}]", rows.join(",")).into_bytes()
}

#[test]
fn a_day_published_at_midnight_utc_crosses_as_its_full_date_on_a_close_and_on_a_split() {
    let published = "2030-01-02T00:00:00.000Z";
    let mut session = Session::answering(&body(&[row(published, "20.5", "10.0")]));

    let answers = session.answer(&ask("VFIQ", "2030-01-02", &[]));

    let url =
        "https://api.tiingo.com/tiingo/daily/VFIQ/prices?startDate=2029-12-26&endDate=2030-01-02";
    assert_eq!(
        answers,
        Answers {
            at_valuation_date: price("2030-01-02", "2030-01-02", "20.5", url),
            at_earlier_dates: vec![],
            splits: Splits::Listed {
                factors: vec![split("2030-01-02", "10.0")],
            },
            close_currency: usd(),
        }
    );
}

/// Each form `docs/adr/how-a-price-date-reaches-analyze.md` refuses, on a row
/// beside one that reads.
#[test]
fn a_day_published_in_any_other_form_makes_the_whole_answer_unreadable_and_is_quoted() {
    for published in [
        "2030-06-28T05:00:00.000Z",
        "2030-06-28T00:00:00.000+00:00",
        "2030-06-28T00:00:00.000-05:00",
        "2030-06-28",
        "2030-06-28T00:00:00Z",
        "2030-06-28T00:00:00.0Z",
        "2030-06-28T00:00:00.000000Z",
        "2030-02-30T00:00:00.000Z",
    ] {
        let mut session = Session::answering(&body(&[
            row("2030-06-24T00:00:00.000Z", "20.5", "10.0"),
            row(published, "21.25", "1.0"),
        ]));

        let answers = session.answer(&ask("VFIQ", "2030-06-28", &["2030-06-24"]));

        let why = unreadable(&answers);
        assert!(why.contains(&format!("{published:?}")), "{published}: {why}");
    }
}

/// The rows stand newest first here, and the second date asked is six days
/// after the last trading day before it.
#[test]
fn each_date_takes_the_last_close_on_or_before_it_by_the_rows_dates_and_not_their_order() {
    let mut session = Session::answering(&body(&[
        row("2030-06-28T00:00:00.000Z", "21.25", "1.0"),
        row("2030-06-21T00:00:00.000Z", "20.10", "1.0"),
        row("2029-12-24T00:00:00.000Z", "19.5", "1.0"),
    ]));

    let answers = session.answer(&ask("VFIQ", "2030-06-28", &["2029-12-31", "2030-06-27"]));

    let url =
        "https://api.tiingo.com/tiingo/daily/VFIQ/prices?startDate=2029-12-24&endDate=2030-06-28";
    assert_eq!(
        answers,
        Answers {
            at_valuation_date: price("2030-06-28", "2030-06-28", "21.25", url),
            at_earlier_dates: vec![
                price("2029-12-31", "2029-12-24", "19.5", url),
                price("2030-06-27", "2030-06-21", "20.10", url),
            ],
            splits: Splits::Listed { factors: vec![] },
            close_currency: usd(),
        }
    );
}

/// No binary float holds the first, and one would print the second as 20.5.
#[test]
fn a_close_is_the_characters_published_and_never_the_adjusted_one() {
    for close in ["123456789.123456789123456789", "20.50", "0.0001"] {
        let mut session =
            Session::answering(&body(&[row("2030-06-28T00:00:00.000Z", close, "1.0")]));

        let answers = session.ask("VFIQ");

        let Answer::Price { close: crossed, .. } = &answers.at_valuation_date else {
            panic!("{answers:?}");
        };
        assert_eq!(&**crossed, close);
    }
}

#[test]
fn the_split_list_holds_every_factor_that_is_not_one_as_published() {
    let mut session = Session::answering(&body(&[
        row("2030-06-21T00:00:00.000Z", "20.0", "1"),
        row("2030-06-24T00:00:00.000Z", "2.0", "10.0"),
        row("2030-06-25T00:00:00.000Z", "2.5", "1.0"),
        row("2030-06-26T00:00:00.000Z", "20.0", "0.125"),
        row("2030-06-27T00:00:00.000Z", "20.5", "1.000"),
        row("2030-06-28T00:00:00.000Z", "21.25", "1.0"),
    ]));

    let answers = session.ask("VFIQ");

    assert_eq!(
        answers.splits,
        Splits::Listed {
            factors: vec![split("2030-06-24", "10.0"), split("2030-06-26", "0.125")],
        }
    );
}

#[test]
fn an_answer_with_no_trading_day_has_no_close_for_any_date_and_an_empty_split_list() {
    let mut session = Session::answering(b"[]");

    let answers = session.answer(&ask("VFIQ", "2030-06-28", &["2030-06-24"]));

    assert_eq!(
        answers,
        Answers {
            at_valuation_date: no_close("2030-06-28"),
            at_earlier_dates: vec![no_close("2030-06-24")],
            splits: Splits::Listed { factors: vec![] },
            close_currency: usd(),
        }
    );
}

#[test]
fn a_date_before_the_first_row_of_an_ask_cut_at_thirty_years_has_no_close_alone() {
    let mut session = Session::answering(&body(&[
        row("2000-06-28T00:00:00.000Z", "5.0", "1.0"),
        row("2000-06-30T00:00:00.000Z", "5.5", "1.0"),
        row("2030-06-28T00:00:00.000Z", "21.25", "1.0"),
    ]));

    let answers = session.answer(&ask("VFIQ", "2030-06-28", &["1971-12-31", "2000-06-30"]));

    let url =
        "https://api.tiingo.com/tiingo/daily/VFIQ/prices?startDate=2000-06-28&endDate=2030-06-28";
    assert_eq!(session.sent()[0].url, url);
    assert_eq!(
        answers,
        Answers {
            at_valuation_date: price("2030-06-28", "2030-06-28", "21.25", url),
            at_earlier_dates: vec![
                no_close("1971-12-31"),
                price("2000-06-30", "2000-06-30", "5.5", url),
            ],
            splits: Splits::Listed { factors: vec![] },
            close_currency: usd(),
        }
    );
}

/// The ask covers 2030-06-17 to 2030-06-28.
#[test]
fn a_body_not_of_the_recorded_shape_makes_the_whole_answer_unreadable() {
    let day = "2030-06-28T00:00:00.000Z";
    let good = row(day, "21.25", "1.0");
    let mut bodies: Vec<Vec<u8>> = [
        "",
        "an invented body",
        "<html>an invented page</html>",
        r#"{"detail":"an invented refusal"}"#,
        r#""2030-06-28T00:00:00.000Z""#,
        "null",
        "[1]",
        "[null]",
        "[[]]",
        r#"[["2030-06-28T00:00:00.000Z",21.25,1.0]]"#,
        r#"[{"close":21.25,"splitFactor":1.0}]"#,
        r#"[{"date":"2030-06-28T00:00:00.000Z","splitFactor":1.0}]"#,
        r#"[{"date":"2030-06-28T00:00:00.000Z","close":21.25}]"#,
        r#"[{"date":null,"close":21.25,"splitFactor":1.0}]"#,
        r#"[{"date":"2030-06-28T00:00:00.000Z","close":null,"splitFactor":1.0}]"#,
        r#"[{"date":"2030-06-28T00:00:00.000Z","close":21.25,"splitFactor":null}]"#,
        r#"[{"date":20300628,"close":21.25,"splitFactor":1.0}]"#,
        r#"[{"date":"2030-06-28T00:00:00.000Z","close":"21.25","splitFactor":1.0}]"#,
        r#"[{"date":"2030-06-28T00:00:00.000Z","close":true,"splitFactor":1.0}]"#,
        r#"[{"date":"2030-06-28T00:00:00.000Z","close":[21.25],"splitFactor":1.0}]"#,
        r#"[{"date":"2030-06-28T00:00:00.000Z","close":21.25,"splitFactor":"1.0"}]"#,
        r#"[{"date":"2030-06-28T00:00:00.000Z","close":21.25,"splitFactor":{}}]"#,
        r#"[{"date":"2030-06-28T00:00:00.000Z","close":21.25,"close":2.5,"splitFactor":1.0}]"#,
    ]
    .iter()
    .map(|text| text.as_bytes().to_vec())
    .collect();
    bodies.extend([
        b"an invented body \xff".to_vec(),
        format!("[{good}").into_bytes(),
        format!("[{}", &good[..good.len() / 2]).into_bytes(),
        format!("[{good}] [{good}]").into_bytes(),
        body(&[good.clone(), row(day, "21.5", "1.0")]),
        body(&[row("2030-06-16T00:00:00.000Z", "20.0", "1.0"), good.clone()]),
        body(&[good.clone(), row("2030-06-29T00:00:00.000Z", "22.0", "1.0")]),
    ]);

    for body in bodies {
        let mut session = Session::answering(&body);

        let answers = session.answer(&ask("VFIQ", "2030-06-28", &["2030-06-24"]));

        let shown = String::from_utf8_lossy(&body);
        assert!(!unreadable(&answers).is_empty(), "{shown}");
    }
}

#[test]
fn no_field_but_the_three_read_can_make_the_answer_unreadable() {
    let mut session = Session::answering(
        br#"[
{"date":"2030-06-27T00:00:00.000Z","close":20.5,"splitFactor":1.0},
{"date":"2030-06-28T00:00:00.000Z","close":21.25,"adjClose":null,"high":"invented","volume":{"invented":[1]},"divCash":-1,"open":true,"open":false,"invented":"\u0000","splitFactor":1.0}
]"#,
    );

    let answers = session.ask("VFIQ");

    let url =
        "https://api.tiingo.com/tiingo/daily/VFIQ/prices?startDate=2030-06-21&endDate=2030-06-28";
    assert_eq!(
        answers,
        Answers {
            at_valuation_date: price("2030-06-28", "2030-06-28", "21.25", url),
            at_earlier_dates: vec![],
            splits: Splits::Listed { factors: vec![] },
            close_currency: usd(),
        }
    );
}

#[test]
fn whitespace_between_the_tokens_is_no_part_of_what_is_read() {
    let mut session = Session::answering(
        b" [ \n\t{ \"date\" : \"2030-06-28T00:00:00.000Z\" ,\r\n \"close\" :\t21.25 , \"splitFactor\" : 0.5 } ] \n",
    );

    let answers = session.ask("VFIQ");

    let url =
        "https://api.tiingo.com/tiingo/daily/VFIQ/prices?startDate=2030-06-21&endDate=2030-06-28";
    assert_eq!(
        answers,
        Answers {
            at_valuation_date: price("2030-06-28", "2030-06-28", "21.25", url),
            at_earlier_dates: vec![],
            splits: Splits::Listed {
                factors: vec![split("2030-06-28", "0.5")],
            },
            close_currency: usd(),
        }
    );
}

/// The earlier date is asked so that both closes are in range whichever stands
/// in the body.
#[test]
fn a_close_seven_days_old_is_a_price_and_one_eight_days_old_is_too_old() {
    let url =
        "https://api.tiingo.com/tiingo/daily/VFIQ/prices?startDate=2030-06-07&endDate=2030-06-28";
    for (traded, expected) in [
        ("2030-06-21", price("2030-06-28", "2030-06-21", "20.5", url)),
        ("2030-06-20", too_old("2030-06-28", "2030-06-20")),
    ] {
        let mut session = Session::answering(&body(&[
            row("2030-06-14T00:00:00.000Z", "20.0", "1.0"),
            row(&format!("{traded}T00:00:00.000Z"), "20.5", "1.0"),
        ]));

        let answers = session.answer(&ask("VFIQ", "2030-06-28", &["2030-06-14"]));

        assert_eq!(session.sent()[0].url, url);
        assert_eq!(
            answers,
            Answers {
                at_valuation_date: expected,
                at_earlier_dates: vec![price("2030-06-14", "2030-06-14", "20.0", url)],
                splits: Splits::Listed { factors: vec![] },
                close_currency: usd(),
            }
        );
    }
}

/// The shape of 11 to 16 September 2001: Monday's close is six days old by
/// Sunday.
#[test]
fn a_monday_close_answers_the_sunday_after_it() {
    let mut session = Session::answering(&body(&[row("2030-07-01T00:00:00.000Z", "20.5", "1.0")]));

    let answers = session.answer(&ask("VFIQ", "2030-07-07", &[]));

    let url =
        "https://api.tiingo.com/tiingo/daily/VFIQ/prices?startDate=2030-06-30&endDate=2030-07-07";
    assert_eq!(
        answers.at_valuation_date,
        price("2030-07-07", "2030-07-01", "20.5", url)
    );
}

/// Example Mills, of `docs/adr/how-old-a-close-may-be.md`: every row, close and
/// split invented. It last trades on 2027-03-12, on a split, and is valued at
/// 2030-06-28. Each period end is judged against itself and not against the
/// valuation date.
#[test]
fn a_company_that_stopped_trading_has_a_close_too_old_with_its_period_ends_and_none_alone() {
    let mut session = Session::answering(&body(&[
        row("2024-12-31T00:00:00.000Z", "12.0", "1.0"),
        row("2025-12-31T00:00:00.000Z", "13.5", "1.0"),
        row("2026-12-31T00:00:00.000Z", "14.0", "1.0"),
        row("2027-03-12T00:00:00.000Z", "14.20", "2.0"),
    ]));

    let answers = session.answer(&ask(
        "VFIQ",
        "2030-06-28",
        &["2024-12-31", "2025-12-31", "2026-12-31"],
    ));

    let url =
        "https://api.tiingo.com/tiingo/daily/VFIQ/prices?startDate=2024-12-24&endDate=2030-06-28";
    assert_eq!(session.sent()[0].url, url);
    assert_eq!(
        answers,
        Answers {
            at_valuation_date: too_old("2030-06-28", "2027-03-12"),
            at_earlier_dates: vec![
                price("2024-12-31", "2024-12-31", "12.0", url),
                price("2025-12-31", "2025-12-31", "13.5", url),
                price("2026-12-31", "2026-12-31", "14.0", url),
            ],
            splits: Splits::Listed {
                factors: vec![split("2027-03-12", "2.0")],
            },
            close_currency: usd(),
        }
    );

    // Asked alone, the range holds none of its rows.
    let mut session = Session::answering(b"[]");

    let answers = session.answer(&ask("VFIQ", "2030-06-28", &[]));

    assert_eq!(
        session.sent()[0].url,
        "https://api.tiingo.com/tiingo/daily/VFIQ/prices?startDate=2030-06-21&endDate=2030-06-28"
    );
    assert_eq!(
        answers,
        Answers {
            at_valuation_date: no_close("2030-06-28"),
            at_earlier_dates: vec![],
            splits: Splits::Listed { factors: vec![] },
            close_currency: usd(),
        }
    );
}

#[test]
fn one_ask_can_have_no_close_before_its_first_row_and_a_close_too_old_after_it() {
    let mut session = Session::answering(&body(&[row("2030-01-02T00:00:00.000Z", "20.5", "1.0")]));

    let answers = session.answer(&ask("VFIQ", "2030-06-28", &["2029-12-31"]));

    assert_eq!(
        answers,
        Answers {
            at_valuation_date: too_old("2030-06-28", "2030-01-02"),
            at_earlier_dates: vec![no_close("2029-12-31")],
            splits: Splits::Listed { factors: vec![] },
            close_currency: usd(),
        }
    );
}

/// The age of a close is judged and its amount never is.
#[test]
fn a_close_of_zero_is_a_price_while_fresh_and_too_old_after() {
    let mut session = Session::answering(&body(&[
        row("2030-06-14T00:00:00.000Z", "0", "1.0"),
        row("2030-06-20T00:00:00.000Z", "0", "1.0"),
    ]));

    let answers = session.answer(&ask("VFIQ", "2030-06-28", &["2030-06-14"]));

    let url =
        "https://api.tiingo.com/tiingo/daily/VFIQ/prices?startDate=2030-06-07&endDate=2030-06-28";
    assert_eq!(
        answers.at_valuation_date,
        too_old("2030-06-28", "2030-06-20")
    );
    assert_eq!(
        answers.at_earlier_dates,
        [price("2030-06-14", "2030-06-14", "0", url)]
    );
}

#[test]
fn a_close_too_old_beside_a_row_that_cannot_be_read_leaves_everything_unreadable() {
    let mut session = Session::answering(&body(&[
        row("2029-12-31T00:00:00.000Z", "null", "1.0"),
        row("2030-01-02T00:00:00.000Z", "20.5", "1.0"),
    ]));

    let answers = session.answer(&ask("VFIQ", "2030-06-28", &["2029-12-31"]));

    assert!(unreadable(&answers).contains("\"2029-12-31T00:00:00.000Z\""));
}

/// A source echoing what it was sent would put the key in such a body.
#[test]
fn a_body_that_is_one_json_string_is_named_and_none_of_it_quoted() {
    let shown = format!("Token {KEY} is an invented echo");
    let mut session = Session::answering(format!("{shown:?}").as_bytes());

    let answers = session.ask("VFIQ");

    assert_eq!(unreadable(&answers), "not a JSON array but a string");
}

/// An invented ticker reused: dollars once, then Australian dollars.
const REUSED: [&str; 2] = [
    "VFIQ,EXCH,Stock,USD,2010-10-15,2026-05-01",
    "VFIQ,EXCH,Stock,AUD,2026-05-04,2030-12-31",
];

fn australian() -> CloseCurrency {
    CloseCurrency::Stated {
        code: "AUD".into(),
        retrieved_from: LIST.into(),
    }
}

const DISAGREE: CloseCurrency = CloseCurrency::Unstated {
    reason: Unstated::RowsDisagree {},
};

/// A session under the invented key whose source answers 200 with `rows`, and
/// whose ticker list is `tickers`.
fn listed(rows: &[String], tickers: &[&str]) -> Session {
    let key = Some(ApiKey::new(KEY));
    let time = Time::new();
    let spent = Spent::holding([]);
    Session::listed_under(key, Some(200), &body(rows), &time, &spent, listing(tickers))
}

#[test]
fn the_currency_is_read_off_the_closes_answered() {
    let in_one = [
        row("2026-05-15T00:00:00.000Z", "10.0", "1.0"),
        row("2030-06-28T00:00:00.000Z", "21.25", "1.0"),
    ];
    let answers = listed(&in_one, &REUSED).answer(&ask("VFIQ", "2030-06-28", &["2026-05-15"]));
    assert_eq!(answers.close_currency, australian());

    let across = [
        row("2026-05-01T00:00:00.000Z", "10.0", "1.0"),
        row("2030-06-28T00:00:00.000Z", "21.25", "1.0"),
    ];
    let answers = listed(&across, &REUSED).answer(&ask("VFIQ", "2030-06-28", &["2026-05-08"]));
    assert!(matches!(answers.at_earlier_dates[0], Answer::Price { .. }));
    assert_eq!(answers.close_currency, DISAGREE);
}

/// A date answered by an absence has no close, so it puts no trading date
/// before the list, even where its reason names one.
#[test]
fn a_date_answered_by_an_absence_adds_no_trading_date() {
    let rows = [
        row("2026-04-30T00:00:00.000Z", "10.0", "1.0"),
        row("2030-06-28T00:00:00.000Z", "21.25", "1.0"),
    ];
    let answers =
        listed(&rows, &REUSED).answer(&ask("VFIQ", "2030-06-28", &["2026-04-20", "2026-05-15"]));

    assert_eq!(
        answers.at_earlier_dates,
        [no_close("2026-04-20"), too_old("2026-05-15", "2026-04-30")]
    );
    assert_eq!(answers.close_currency, australian());
}

#[test]
fn the_currency_is_answered_where_every_date_is_an_absence() {
    let time = Time::new();
    for (tickers, expected) in [
        (&["VFIQ,EXCH,Stock,USD,2010-10-15,2030-12-31"][..], usd()),
        (&REUSED[..], DISAGREE),
    ] {
        for (key, status) in [(None, Some(200)), (Some(ApiKey::new(KEY)), Some(404))] {
            let mut session = Session::listed_under(
                key,
                status,
                BODY,
                &time,
                &Spent::holding([]),
                listing(tickers),
            );

            let answers = session.ask("VFIQ");

            assert!(!is_answered(&answers));
            assert_eq!(answers.close_currency, expected);
        }
    }
}

#[test]
fn a_ticker_the_list_does_not_hold_is_still_priced_and_its_currency_unstated() {
    let mut session = listed(
        &[row("2030-06-28T00:00:00.000Z", "21.25", "1.0")],
        &["VFIR,EXCH,Stock,USD,2010-10-15,2030-12-31"],
    );

    let answers = session.ask("VFIQ");

    assert!(is_answered(&answers));
    assert_eq!(
        answers.close_currency,
        CloseCurrency::Unstated {
            reason: Unstated::NoRow {}
        }
    );
}
