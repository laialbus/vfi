//! One ask of Tiingo: the request it becomes, the order it is sent in, and what
//! comes back.
//!
//! Nothing here reaches a real source. The key, every ticker and every body are
//! invented, but for `BRK-B`, which is how Tiingo spells a class share. Time is
//! driven, on both clocks at once.

use std::collections::BTreeSet;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use vfi_contracts::fetch_analyze::Reason;
use vfi_fetch::funnel::Calendar;
use vfi_fetch::price::spent::{Entry, InMemory, SpentRecord, Unkept};
use vfi_fetch::price::{Ask, REQUESTS_PER_DAY, Reply, SYMBOLS_PER_MONTH, Tiingo};
use vfi_fetch::{
    ApiKey, Cleared, Clock, Pace, Response, TIINGO_DAILY_WINDOW, TIINGO_HOST,
    TIINGO_MINIMUM_SPACING, TIINGO_MONTHLY_WINDOW, TIINGO_REQUESTS_PER_DAY,
    TIINGO_SYMBOLS_PER_MONTH, Ticker, Transport,
};

/// Invented, and belonging to nobody. Upper case, so that no three characters of
/// it turn up in a message by chance.
const KEY: &str = "INVENTED0KEY0FOR0TESTS";

/// Invented, and not a price answer, so that a body handed back unchanged is one
/// nothing has read.
const BODY: &[u8] = b"an invented body \xff";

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

/// A source with no wire: it answers with a status and [`BODY`], or fails where
/// it has no status.
struct Source {
    status: Option<u16>,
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
            body: BODY.to_vec(),
        })
    }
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
        let sent = Arc::default();
        let source = Source {
            status,
            time: time.clone(),
            spent: spent.clone(),
            sent: Arc::clone(&sent),
        };
        Self {
            tiingo: Tiingo::new(source, key, Pace::tiingo(time.clone())),
            time: time.clone(),
            spent: spent.clone(),
            sent,
        }
    }

    fn new(time: &Time, spent: &Spent) -> Self {
        Self::under(Some(ApiKey::new(KEY)), Some(200), time, spent)
    }

    fn send(&mut self, ask: &Ask) -> Reply {
        self.tiingo.send(ask, &mut self.spent, &self.time)
    }

    fn ask(&mut self, ticker: &str) -> Reply {
        self.send(&ask(ticker, "2030-06-28", &[]))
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
    session.send(ask);
    let sent = session.sent();
    assert_eq!(sent.len(), 1);
    sent[0].url.clone()
}

fn start_of(url: &str) -> &str {
    let (_, range) = url.split_once("startDate=").expect("a start is asked for");
    range.split_once('&').expect("an end follows it").0
}

fn spent(allowance: &str) -> Reply {
    Reply::Absent(Reason::AllowanceSpent {
        allowance: Box::from(allowance),
    })
}

fn is_answered(reply: &Reply) -> bool {
    matches!(reply, Reply::Answered { .. })
}

#[test]
fn one_ask_is_one_request_and_its_answer_comes_back_unread() {
    let time = Time::new();
    let mut session = Session::new(&time, &Spent::holding([]));

    let reply = session.send(&ask(
        "BRK-B",
        "2030-06-28",
        &["2029-12-31", "2027-12-31", "2028-12-31", "2027-12-31"],
    ));

    let url =
        "https://api.tiingo.com/tiingo/daily/BRK-B/prices?startDate=2027-12-24&endDate=2030-06-28";
    let sent = session.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].url, url);

    let Reply::Answered { body, source } = reply else {
        panic!("a 200 gave {reply:?}");
    };
    assert_eq!(body, BODY);
    assert_eq!(source.url(), url);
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
    let refused = |status| Reply::Absent(Reason::Refused { status });
    let unreachable = Reply::Absent(Reason::Unreachable {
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

        assert_eq!(session.ask("VFIQ"), Reply::Absent(reason));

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
