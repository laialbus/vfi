//! What the valuation tests share: driven clocks, transports with no wire,
//! invented histories, invented maps and invented ticker lists.
//!
//! Every filer, ticker, map row, row of a ticker list, close and key here is
//! invented, the ones that borrow `JPM` and `JPM-PC` from the record included.
//! No figure is one a source published, and no transport reaches a network.

#![allow(dead_code)]

mod key;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use vfi_analyze::{Settings, analyze};
use vfi_contracts::analyze_store::{HandOver, Outcome};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Period, Resolution, Row, Rule, SetBy,
    SourceTag, Unit,
};
use vfi_fetch::funnel::Calendar;
use vfi_fetch::{Cik, Cleared, Clock, Declaration, Egress, Pace, Response, Ticker, Transport};
use vfi_valuation::{PriceRequest, Spent, Tickers, Valuation, Valued};

/// The valuation date every request here names.
pub const VALUATION_DATE: &str = "2030-01-02";

/// Both clocks, passing only when a request waits.
#[derive(Clone)]
pub struct Time(Arc<Mutex<(Instant, SystemTime)>>);

impl Time {
    pub fn new() -> Self {
        let wall = UNIX_EPOCH + Duration::from_secs(1_900_000_000);
        Self(Arc::new(Mutex::new((Instant::now(), wall))))
    }
}

impl Clock for Time {
    fn now(&self) -> Instant {
        self.0.lock().expect("no test panics under this lock").0
    }

    fn wait_until(&self, moment: Instant) {
        let mut both = self.0.lock().expect("no test panics under this lock");
        let waited = moment.saturating_duration_since(both.0);
        both.0 += waited;
        both.1 += waited;
    }
}

impl Calendar for Time {
    fn now(&self) -> SystemTime {
        self.0.lock().expect("no test panics under this lock").1
    }
}

/// Every URL a transport was handed, in order.
pub type Sent = Arc<Mutex<Vec<String>>>;

pub fn urls(sent: &Sent) -> Vec<String> {
    sent.lock().expect("no test panics under this lock").clone()
}

/// A source with no wire, answering every request with one status and body.
pub struct Answering {
    status: u16,
    body: Vec<u8>,
    sent: Sent,
}

impl Answering {
    pub fn with(status: u16, body: Vec<u8>) -> (Self, Sent) {
        let sent = Sent::default();
        (Self::onto(&sent, status, body), sent)
    }

    /// Answering with `status` and `body`, keeping each URL on `sent`, which
    /// other transports may keep theirs on too.
    pub fn onto(sent: &Sent, status: u16, body: Vec<u8>) -> Self {
        Self {
            status,
            body,
            sent: Arc::clone(sent),
        }
    }
}

impl Transport for Answering {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        self.sent
            .lock()
            .expect("no test panics under this lock")
            .push(request.url().to_owned());
        Ok(Response {
            status: self.status,
            body: self.body.clone(),
        })
    }
}

/// A source with no wire that is never reached.
pub struct Unreached(pub Sent);

impl Transport for Unreached {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        self.0
            .lock()
            .expect("no test panics under this lock")
            .push(request.url().to_owned());
        Err(io::Error::other("the stand-in transport has no wire"))
    }
}

/// A transport that fails the test if it is handed anything.
pub struct Forbidden;

impl Transport for Forbidden {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        panic!("nothing may be sent here, and {} was", request.url())
    }
}

/// An invented EDGAR ticker map holding `rows`, each a key and a ticker, in
/// this order.
pub fn map(rows: &[(u64, &str)]) -> Vec<u8> {
    let rows: Vec<String> = rows
        .iter()
        .enumerate()
        .map(|(at, (cik, ticker))| {
            format!(
                r#""{at}":{{"cik_str":{cik},"ticker":"{ticker}","title":"Invented filer {cik}"}}"#
            )
        })
        .collect();
    format!("{{{}}}", rows.join(",")).into_bytes()
}

/// EDGAR answering with an invented map of `rows`.
pub fn edgar(rows: &[(u64, &str)]) -> (Answering, Sent) {
    Answering::with(200, map(rows))
}

/// An invented Tiingo answer: two trading days, a close of 50 at the end of
/// 2029 and a close of 60 at the valuation date, and no split.
pub const TIINGO: &[u8] = br#"[
{"date":"2029-12-31T00:00:00.000Z","close":50,"high":50,"low":50,"open":50,"volume":1000,"adjClose":50,"adjHigh":50,"adjLow":50,"adjOpen":50,"adjVolume":1000,"divCash":0.0,"splitFactor":1.0},
{"date":"2030-01-02T00:00:00.000Z","close":60,"high":60,"low":60,"open":60,"volume":1000,"adjClose":60,"adjHigh":60,"adjLow":60,"adjOpen":60,"adjVolume":1000,"divCash":0.0,"splitFactor":1.0}
]"#;

/// Tiingo answering with [`TIINGO`].
pub fn tiingo() -> (Answering, Sent) {
    Answering::with(200, TIINGO.to_vec())
}

/// Where Tiingo's ticker list is asked for.
pub const LIST: &str = "https://apimedia.tiingo.com/docs/tiingo/daily/supported_tickers.zip";

/// The list's header, which fetch reads it under.
const LIST_HEADER: &str = "ticker,exchange,assetType,priceCurrency,startDate,endDate";

/// Every ticker these tests price.
const PRICED: [&str; 5] = ["VFIA", "VFIB", "VFIC", "JPM", "JPM-PC"];

/// An invented ticker list holding `rows`, as the zip archive it is served in.
pub fn ticker_list(rows: &[&str]) -> Vec<u8> {
    let mut text = format!("{LIST_HEADER}\n");
    for row in rows {
        text.push_str(row);
        text.push('\n');
    }
    archive(text.as_bytes())
}

/// Tiingo serving an invented ticker list of `rows`.
pub fn listing(rows: &[&str]) -> (Answering, Sent) {
    Answering::with(200, ticker_list(rows))
}

/// Tiingo serving an invented ticker list stating US dollars for every ticker
/// these tests price.
pub fn dollars() -> (Answering, Sent) {
    let rows: Vec<String> = PRICED
        .iter()
        .map(|ticker| format!("{ticker},EXCH,Stock,USD,2000-01-03,2030-12-31"))
        .collect();
    listing(&rows.iter().map(String::as_str).collect::<Vec<_>>())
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

/// A fresh directory of this test's own, and the path of a spent record in it
/// that does not exist yet.
pub fn record_path(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("vfi-valuation")
        .join(test);
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("the test's own directory can be cleared");
    }
    fs::create_dir_all(&dir).expect("the test's own directory can be made");
    dir.join("tiingo.spent")
}

/// A spent record at a fresh path holding one whole line that is no entry.
pub fn unreadable_record(test: &str) -> PathBuf {
    let path = record_path(test);
    fs::write(&path, b"not an entry\n").expect("the test's own file can be written");
    path
}

pub fn exists(path: &Path) -> bool {
    path.exists()
}

/// A price request for `VALUATION_DATE` through `edgar` and `tiingo`, with
/// `chosen` as the user's choices and the spent record at `record`, whose
/// ticker list states US dollars for every ticker these tests price.
pub fn request<E: Transport, T: Transport>(
    edgar: E,
    tiingo: T,
    chosen: &[(u64, &str)],
    record: &Path,
) -> PriceRequest<E, T, Time, Time, Answering> {
    listed_request(edgar, tiingo, dollars().0, chosen, record)
}

/// The same, with the ticker list asked for through `tickers`.
pub fn listed_request<E: Transport, T: Transport, L: Transport>(
    edgar: E,
    tiingo: T,
    tickers: L,
    chosen: &[(u64, &str)],
    record: &Path,
) -> PriceRequest<E, T, Time, Time, L> {
    let time = Time::new();
    let who =
        Declaration::new("VFI test suite nobody@example.invalid").expect("this names somebody");
    PriceRequest {
        valuation_date: VALUATION_DATE.into(),
        chosen: chosen
            .iter()
            .map(|(cik, ticker)| (Cik::new(*cik), Ticker::new(ticker)))
            .collect(),
        edgar: Egress::new(edgar, who, Pace::new(time.clone())),
        quotes: key::quotes(tiingo, time.clone()),
        tickers: Tickers::new(tickers, time.clone()),
        spent: Spent::at(record, time),
    }
}

/// The filer `cik`, as the ten digits a history names it by.
pub fn filer(cik: u64) -> String {
    Cik::new(cik).to_string()
}

pub fn year(start: &str, end: &str) -> Period {
    Period::Duration {
        start: start.into(),
        end: end.into(),
    }
}

/// An invented fiscal year 2029, which ends before the valuation date.
pub fn year_2029() -> Period {
    year("2029-01-01", "2029-12-31")
}

/// `amount` for `concept`, read from one fact, as normalize emits one: in US
/// dollars where the concept is measured in currency, and in no currency for a
/// count of shares.
fn value(concept: Concept, amount: &str) -> Resolution {
    let currency = (concept.definition().unit != Unit::Shares).then(|| "USD".into());
    Resolution::Value {
        amount: amount.into(),
        set_by: SetBy::Read {
            source_tags: vec![SourceTag {
                taxonomy: "us-gaap".into(),
                tag: "WrittenForTheCase".into(),
                currency,
            }],
            filing: "0000000001-30-000001".into(),
            rule: Rule {
                registry: "1".into(),
                id: "read".into(),
            },
            kept_beside: Vec::new(),
        },
    }
}

/// A row at `period` with diluted earnings per share of 4, and every other
/// concept a value of 7.
pub fn row(period: Period) -> Row {
    Row::at(
        period,
        std::array::from_fn(|at| {
            let concept = Concept::ALL[at];
            if concept == Concept::EarningsPerShareDiluted {
                value(concept, "4")
            } else {
                value(concept, "7")
            }
        }),
    )
}

/// A row at `period` whose every concept is unknown.
pub fn unknown_row(period: Period) -> Row {
    let unknown = Resolution::Unknown {
        attempted: Attempts::in_filings(
            Attempted::in_filing("0000000001-30-000001".into(), Attempt::that_ran(Vec::new())),
            Vec::new(),
        ),
    };
    Row::at(period, std::array::from_fn(|_| unknown.clone()))
}

/// An invented history for filer `cik`, one row per period.
pub fn history(cik: u64, periods: &[Period]) -> History {
    History::of(
        filer(cik).into(),
        periods.iter().cloned().map(row).collect(),
    )
}

/// The hand-over analyze gives `history` with no crossing, under the preset.
pub fn unpriced(history: History) -> HandOver {
    analyze(history, None, &Settings::preset()).expect("no crossing names no other filer")
}

/// `name`'s outcome at `period` in `hand_over`.
pub fn outcome(hand_over: &HandOver, period: &Period, name: &str) -> Outcome {
    hand_over
        .results()
        .iter()
        .find(|results| results.period() == period)
        .expect("each period the history holds has its results")
        .metrics()
        .iter()
        .find(|metric| &*metric.name == name)
        .map(|metric| metric.outcome.clone())
        .expect("the metric is stated at the period")
}

/// The one filer a call was handed, reached.
pub fn the_one(valuation: Valuation) -> (HandOver, vfi_valuation::Priced) {
    let [filer] = <[Valued; 1]>::try_from(valuation.filers).expect("one filer was handed");
    reached(filer)
}

pub fn reached(filer: Valued) -> (HandOver, vfi_valuation::Priced) {
    match filer {
        Valued::Reached { hand_over, price } => (hand_over, price),
        Valued::NotReached { .. } => panic!("the filer was reached"),
    }
}

/// A stop check that never stops.
pub fn never() -> bool {
    false
}
