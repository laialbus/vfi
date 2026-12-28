//! What the corpus tests share: a driven clock, an EDGAR and a Tiingo with no
//! wire that answer out of one table, the invented filer of the record's five
//! runs, a copy of the registry per test, and a store in a temporary directory.
//!
//! Every filer, ticker, filing, fact, close, ticker list row, key and date here
//! is invented, after the record's own: "*The filer, its CIK, ticker, dates,
//! runs and counts are invented.*" No figure is one a source published, and no
//! transport reaches a network.

#![allow(dead_code)]

pub mod key;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use vfi_analyze::Settings;
use vfi_contracts::analyze_store::{HandOver, Outcome, Prices};
use vfi_contracts::canonical_concepts::Period;
use vfi_corpus::{Ended, Pass, Run, Shortlist, Shortlisted, Unpassed, Unshortlisted};
use vfi_fetch::funnel::Calendar;
use vfi_fetch::ledger::{FilerKey, FilerLedger, InMemory, Record, Step, Verdict};
use vfi_fetch::price::spent::{Entry, Journal, SpentRecord};
use vfi_fetch::{
    Cik, Cleared, Clock, Declaration, Egress, Pace, Response, TIINGO_HOST, TIINGO_REQUESTS_PER_DAY,
    Ticker, Transport,
};
use vfi_store::{LocalStore, Reads, Unwritten, Writes};
use vfi_valuation::{PriceRequest, Quotes, Spent, Tickers};

/// Example Holdings, the record's invented filer.
pub const EXHD: u64 = 9_999_999_901;
/// Two more invented filers, beside it in the map.
pub const SECOND: u64 = 9_999_999_902;
pub const THIRD: u64 = 9_999_999_903;
pub const FOURTH: u64 = 9_999_999_904;

pub const MAP: &str = "https://www.sec.gov/files/company_tickers.json";

pub fn submissions_url(cik: u64) -> String {
    format!("https://data.sec.gov/submissions/CIK{cik:010}.json")
}

pub fn facts_url(cik: u64) -> String {
    format!("https://data.sec.gov/api/xbrl/companyfacts/CIK{cik:010}.json")
}

/// The ten digits a history and store name a filer by.
pub fn digits(cik: u64) -> String {
    Cik::new(cik).to_string()
}

pub fn key(cik: u64) -> FilerKey {
    FilerKey::Cik(Cik::new(cik))
}

/// Both clocks, passing only when a request waits.
#[derive(Clone)]
pub struct Time(Arc<Mutex<(Instant, SystemTime)>>);

impl Time {
    /// 2030-03-04T00:00:00Z on the wall.
    pub fn new() -> Self {
        let wall = UNIX_EPOCH + Duration::from_secs(1_898_812_800);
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

/// Every URL EDGAR or Tiingo was asked for, in order.
pub type Sent = Rc<RefCell<Vec<String>>>;

/// EDGAR, and Tiingo where a shortlist asks it, with no wire: each URL answers
/// with what the table holds for it, or for it without its query, the answers
/// in turn and the last from then on. A URL the table does not hold fails the
/// test.
#[derive(Clone, Default)]
pub struct Edgar {
    table: BTreeMap<String, Vec<(u16, Vec<u8>)>>,
    sent: Sent,
}

impl Edgar {
    pub fn to(mut self, url: &str, status: u16, body: impl Into<Vec<u8>>) -> Self {
        self.table
            .entry(url.to_owned())
            .or_default()
            .push((status, body.into()));
        self
    }

    /// The table's answer for `url` is `body` from now on.
    pub fn answer(&mut self, url: &str, status: u16, body: impl Into<Vec<u8>>) {
        self.table
            .insert(url.to_owned(), vec![(status, body.into())]);
    }

    /// The table's answers for `url` are `answers` in turn from now on, the
    /// last of them once each has been given.
    pub fn in_turn(&mut self, url: &str, answers: &[(u16, &str)]) {
        let answers = answers
            .iter()
            .map(|(status, body)| (*status, body.as_bytes().to_vec()))
            .collect();
        self.table.insert(url.to_owned(), answers);
    }

    pub fn sent(&self) -> Vec<String> {
        self.sent.borrow().clone()
    }

    /// A stop check that says stop once `url` has been sent.
    pub fn once_sent(&self, url: String) -> impl FnMut() -> bool + use<> {
        let sent = Rc::clone(&self.sent);
        move || sent.borrow().contains(&url)
    }

    pub fn forget(&self) {
        self.sent.borrow_mut().clear();
    }

    fn egress(&self, time: &Time) -> Egress<Answering> {
        let who =
            Declaration::new("VFI test suite nobody@example.invalid").expect("this names somebody");
        Egress::new(self.wire(), who, Pace::new(time.clone()))
    }

    /// A transport answering out of the table as it stands, keeping each URL
    /// it is sent on the one list.
    pub fn wire(&self) -> Answering {
        Answering {
            table: self.table.clone(),
            sent: Rc::clone(&self.sent),
            asked: BTreeMap::new(),
        }
    }

    /// A transport that keeps each URL it is sent on the one list and reaches
    /// nothing.
    pub fn cut(&self) -> Cut {
        Cut(Rc::clone(&self.sent))
    }
}

pub struct Answering {
    table: BTreeMap<String, Vec<(u16, Vec<u8>)>>,
    sent: Sent,
    asked: BTreeMap<String, usize>,
}

impl Transport for Answering {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        let url = request.url().to_owned();
        self.sent.borrow_mut().push(url.clone());
        let answers = self
            .table
            .get(&url)
            .or_else(|| self.table.get(without_query(&url)))
            .unwrap_or_else(|| panic!("{url}: this case says nothing about that request"));
        let before = self.asked.entry(url).or_default();
        let (status, body) = &answers[(*before).min(answers.len() - 1)];
        *before += 1;
        Ok(Response {
            status: *status,
            body: body.clone(),
        })
    }
}

/// A transport whose every request fails to reach anything.
pub struct Cut(Sent);

impl Transport for Cut {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        self.0.borrow_mut().push(request.url().to_owned());
        Err(io::Error::other("the stand-in transport has no wire"))
    }
}

/// `url` up to its query, if it has one.
pub fn without_query(url: &str) -> &str {
    url.split_once('?').map_or(url, |(before, _)| before)
}

/// Every URL sent, each without its query.
pub fn asked(edgar: &Edgar) -> Vec<String> {
    edgar
        .sent()
        .iter()
        .map(|url| without_query(url).to_owned())
        .collect()
}

/// Where Tiingo's ticker list is asked for.
pub const LIST: &str = "https://apimedia.tiingo.com/docs/tiingo/daily/supported_tickers.zip";

/// Where Tiingo's closes for `ticker` are asked for, without the query that
/// names the range.
pub fn prices_url(ticker: &str) -> String {
    format!("https://api.tiingo.com/tiingo/daily/{ticker}/prices")
}

/// The list's header, which fetch reads it under.
const LIST_HEADER: &str = "ticker,exchange,assetType,priceCurrency,startDate,endDate";

/// An invented ticker list stating US dollars for every invented ticker, as
/// the zip archive it is served in.
pub fn dollars() -> Vec<u8> {
    let mut text = format!("{LIST_HEADER}\n");
    for cik in [EXHD, SECOND, THIRD, FOURTH] {
        text.push_str(&format!(
            "{},EXCH,Stock,USD,2000-01-03,2035-12-31\n",
            ticker(cik)
        ));
    }
    archive(text.as_bytes())
}

/// An invented Tiingo answer: a close of 40 on each of `dates`, and no split.
pub fn closes(dates: &[&str]) -> String {
    let mut dates = dates.to_vec();
    dates.sort_unstable();
    dates.dedup();
    let rows: Vec<String> = dates
        .iter()
        .map(|date| {
            format!(
                r#"{{"date":"{date}T00:00:00.000Z","close":40,"high":40,"low":40,"open":40,"volume":1000,"adjClose":40,"adjHigh":40,"adjLow":40,"adjOpen":40,"adjVolume":1000,"divCash":0.0,"splitFactor":1.0}}"#
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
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

/// An invented ticker map, one row per filer.
pub fn map(filers: &[u64]) -> String {
    let rows: Vec<String> = filers
        .iter()
        .enumerate()
        .map(|(at, cik)| {
            format!(
                r#""{at}":{{"cik_str":{cik},"ticker":"{}","title":"Invented filer {cik}"}}"#,
                ticker(*cik)
            )
        })
        .collect();
    format!("{{{}}}", rows.join(","))
}

pub fn ticker(cik: u64) -> &'static str {
    match cik {
        EXHD => "EXHD",
        SECOND => "EXHB",
        THIRD => "EXHC",
        FOURTH => "EXHE",
        _ => "EXHZ",
    }
}

/// One filing a submissions document names.
#[derive(Clone, Copy)]
pub struct Filing {
    pub accession: &'static str,
    pub form: &'static str,
    pub filed: &'static str,
    pub report: &'static str,
}

/// The 10-K for the invented fiscal year 2028.
pub const K_2028: Filing = Filing {
    accession: "0009999999-29-000001",
    form: "10-K",
    filed: "2029-02-15",
    report: "2028-12-31",
};

/// The 10-K for the invented fiscal year 2029.
pub const K_2029: Filing = Filing {
    accession: "0009999999-30-000001",
    form: "10-K",
    filed: "2030-02-15",
    report: "2029-12-31",
};

/// The 10-K for the invented fiscal year 2030, the new filing of pass 200.
pub const K_2030: Filing = Filing {
    accession: "0009999999-31-000001",
    form: "10-K",
    filed: "2031-02-14",
    report: "2030-12-31",
};

/// A submissions document naming `filings`, newest first as EDGAR lists them,
/// with no overflow page.
pub fn submissions(cik: u64, filings: &[Filing]) -> String {
    let column = |each: &dyn Fn(&Filing) -> String| {
        filings
            .iter()
            .rev()
            .map(|filing| format!("\"{}\"", each(filing)))
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        r#"{{"cik":"{cik:010}","entityType":"operating","filings":{{"recent":{{"accessionNumber":[{}],"filingDate":[{}],"reportDate":[{}],"form":[{}],"primaryDocument":[{}]}},"files":[]}}}}"#,
        column(&|filing| filing.accession.to_owned()),
        column(&|filing| filing.filed.to_owned()),
        column(&|filing| filing.report.to_owned()),
        column(&|filing| filing.form.to_owned()),
        column(&|filing| format!("{}.htm", filing.accession)),
    )
}

/// One reported fact: taxonomy, tag, unit, start where a duration, end, value.
type Reported = (
    &'static str,
    &'static str,
    &'static str,
    Option<String>,
    String,
    String,
);

/// What `filing` reports for its own fiscal year, every amount invented.
/// `revenue` is the one amount a case changes.
fn annual(filing: &Filing, revenue: &str) -> Vec<(Reported, Filing)> {
    let year = &filing.report[..4];
    let start = Some(format!("{year}-01-01"));
    let end = filing.report.to_owned();
    let duration = |taxonomy, tag, unit, value: &str| {
        (
            (
                taxonomy,
                tag,
                unit,
                start.clone(),
                end.clone(),
                value.to_owned(),
            ),
            *filing,
        )
    };
    let instant = |taxonomy, tag, unit, at: &str, value: &str| {
        (
            (taxonomy, tag, unit, None, at.to_owned(), value.to_owned()),
            *filing,
        )
    };
    vec![
        duration("us-gaap", "Revenues", "USD", revenue),
        duration("us-gaap", "NetIncomeLoss", "USD", "120000"),
        duration("us-gaap", "EarningsPerShareDiluted", "USD/shares", "1.2"),
        duration(
            "us-gaap",
            "WeightedAverageNumberOfDilutedSharesOutstanding",
            "shares",
            "100000",
        ),
        duration(
            "us-gaap",
            "NetCashProvidedByUsedInOperatingActivities",
            "USD",
            "150000",
        ),
        duration(
            "us-gaap",
            "PaymentsToAcquirePropertyPlantAndEquipment",
            "USD",
            "40000",
        ),
        instant("us-gaap", "Assets", "USD", &end, "2000000"),
        instant("us-gaap", "Liabilities", "USD", &end, "800000"),
        instant("us-gaap", "StockholdersEquity", "USD", &end, "1200000"),
        instant(
            "dei",
            "EntityCommonStockSharesOutstanding",
            "shares",
            filing.filed,
            "100000",
        ),
    ]
}

/// A company facts document for `cik` holding `reported`.
fn company_facts(cik: u64, reported: &[(Reported, Filing)]) -> String {
    let mut nested: BTreeMap<&str, BTreeMap<&str, BTreeMap<&str, Vec<String>>>> = BTreeMap::new();
    for ((taxonomy, tag, unit, start, end, value), filing) in reported {
        let start = start
            .as_ref()
            .map(|start| format!(r#""start":"{start}","#))
            .unwrap_or_default();
        nested
            .entry(taxonomy)
            .or_default()
            .entry(tag)
            .or_default()
            .entry(unit)
            .or_default()
            .push(format!(
                r#"{{{start}"end":"{end}","val":{value},"accn":"{}","form":"{}","filed":"{}"}}"#,
                filing.accession, filing.form, filing.filed
            ));
    }
    let taxonomies: Vec<String> = nested
        .iter()
        .map(|(taxonomy, tags)| {
            let tags: Vec<String> = tags
                .iter()
                .map(|(tag, units)| {
                    let units: Vec<String> = units
                        .iter()
                        .map(|(unit, facts)| format!(r#""{unit}":[{}]"#, facts.join(",")))
                        .collect();
                    format!(
                        r#""{tag}":{{"label":"{tag}","units":{{{}}}}}"#,
                        units.join(",")
                    )
                })
                .collect();
            format!(r#""{taxonomy}":{{{}}}"#, tags.join(","))
        })
        .collect();
    format!(
        r#"{{"cik":{cik},"entityName":"Invented filer {cik}","facts":{{{}}}}}"#,
        taxonomies.join(",")
    )
}

/// EDGAR's answers about `cik` at every step, admitting it at each, as a filer
/// whose annual reports are `filings`, each reporting `revenue`.
pub fn admitted(edgar: Edgar, cik: u64, filings: &[Filing], revenue: &str) -> Edgar {
    let reported: Vec<(Reported, Filing)> = filings
        .iter()
        .flat_map(|filing| annual(filing, revenue))
        .collect();
    edgar
        .to(&submissions_url(cik), 200, submissions(cik, filings))
        .to(&facts_url(cik), 200, company_facts(cik, &reported))
}

/// The same, with the answers replaced.
pub fn now_files(edgar: &mut Edgar, cik: u64, filings: &[Filing], revenue: &str) {
    let reported: Vec<(Reported, Filing)> = filings
        .iter()
        .flat_map(|filing| annual(filing, revenue))
        .collect();
    edgar.answer(&submissions_url(cik), 200, submissions(cik, filings));
    edgar.answer(&facts_url(cik), 200, company_facts(cik, &reported));
}

/// An element no rule of the committed registry names.
pub const UNREAD: &str = "AreaOfLand";

/// What each of `filings` reports at its year's end: [`UNREAD`] and nothing
/// else.
fn unread(filings: &[Filing]) -> Vec<(Reported, Filing)> {
    filings
        .iter()
        .map(|filing| {
            (
                (
                    "us-gaap",
                    UNREAD,
                    "sqm",
                    None,
                    filing.report.to_owned(),
                    "900".to_owned(),
                ),
                *filing,
            )
        })
        .collect()
}

/// EDGAR's answers about `cik` at every step, admitting it at each, as a filer
/// whose annual reports are `filings` and whose facts carry no element any rule
/// reads, so normalize finds no period for it.
pub fn admitted_unread(edgar: Edgar, cik: u64, filings: &[Filing]) -> Edgar {
    edgar
        .to(&submissions_url(cik), 200, submissions(cik, filings))
        .to(&facts_url(cik), 200, company_facts(cik, &unread(filings)))
}

/// The same, with the answers replaced.
pub fn now_files_unread(edgar: &mut Edgar, cik: u64, filings: &[Filing]) {
    edgar.answer(&submissions_url(cik), 200, submissions(cik, filings));
    edgar.answer(&facts_url(cik), 200, company_facts(cik, &unread(filings)));
}

/// A facts document for `cik` holding no fact.
pub fn no_fact(cik: u64) -> String {
    format!(r#"{{"cik":{cik},"entityName":"Invented filer {cik}","facts":{{}}}}"#)
}

/// An invented 10-K whose filed date does not read as a date.
pub const UNDATED: Filing = Filing {
    accession: "0009999999-30-000007",
    form: "10-K",
    filed: "the fifteenth",
    report: "2029-12-31",
};

/// EDGAR's answers for `cik` as a filer whose annual reports are the 2028 one
/// and [`UNDATED`], so normalize stops on `Undated`.
pub fn undated(edgar: &mut Edgar, cik: u64) {
    now_files(edgar, cik, &[K_2028, UNDATED], "1000000");
}

/// A fresh directory of this test's own.
pub fn scratch(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("vfi-corpus")
        .join(test);
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("the test's own directory can be cleared");
    }
    fs::create_dir_all(&dir).expect("the test's own directory can be made");
    dir
}

/// The committed registry.
pub fn committed() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registry")
}

/// A copy of the committed registry under `dir`, assigning [`EXHD`] and
/// [`SECOND`] a kind, and [`THIRD`] and [`FOURTH`] none.
pub fn registry_in(dir: &Path) -> PathBuf {
    let root = dir.join("registry");
    copy(&committed(), &root);
    for cik in [EXHD, SECOND] {
        fs::write(
            root.join("filers").join(format!("{}.toml", digits(cik))),
            format!(
                "# An invented filer.\n\ncik = \"{}\"\nkind = \"operating\"\n",
                digits(cik)
            ),
        )
        .expect("the copy takes a file");
    }
    root
}

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("the copy can be made");
    for entry in fs::read_dir(from).expect("the registry can be read") {
        let entry = entry.expect("an entry of the registry can be read");
        let held = entry.path();
        let there = to.join(entry.file_name());
        if held.is_dir() {
            copy(&held, &there);
        } else {
            fs::copy(&held, &there).expect("a file of the registry can be copied");
        }
    }
}

/// `text` appended to `file` under the registry at `root`.
pub fn append(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    let mut held = fs::read_to_string(&path).expect("the registry file can be read");
    held.push_str(text);
    fs::write(&path, held).expect("the registry file can be written");
}

/// A general mapping entry for a tag no filer here reports, added to the
/// inventory concept, which the invented filer leaves unknown.
pub const NEVER_REPORTED: &str = "InventoryNobodyReports";

pub fn an_entry_nobody_uses(root: &Path) {
    append(
        root,
        "concepts/inventory.toml",
        &format!(
            "\n[[entry]]\nform = \"tag\"\nreading = \"exact\"\noperands = [\n  \
             {{ taxonomy = \"us-gaap\", tag = \"{NEVER_REPORTED}\" }},\n]\n"
        ),
    );
}

/// An edit to another filer's override, one this pass never reads.
pub fn another_filers_override(root: &Path) {
    append(
        root,
        "filers/0002003750.toml",
        "\n# an invented edit, and nothing else\n",
    );
}

/// Everything a pass reads and writes, kept between the passes of one test.
pub struct World {
    pub dir: PathBuf,
    pub edgar: Edgar,
    pub ledger: InMemory,
    pub store: LocalStore,
    pub registry: PathBuf,
    pub time: Time,
}

impl World {
    pub fn new(test: &str, edgar: Edgar) -> Self {
        let dir = scratch(test);
        let store = LocalStore::create(&dir.join("store")).expect("a store can be made");
        let registry = registry_in(&dir);
        Self {
            dir,
            edgar,
            ledger: InMemory::new(),
            store,
            registry,
            time: Time::new(),
        }
    }

    /// Pass `number`, new, under `settings`.
    pub fn pass(&mut self, number: u64, settings: &Settings) -> Result<Ended, Unpassed> {
        self.run(new(number), settings, || false, |_, _| {})
    }

    pub fn run(
        &mut self,
        run: Run,
        settings: &Settings,
        stopping: impl FnMut() -> bool,
        progress: impl FnMut(Step, u64),
    ) -> Result<Ended, Unpassed> {
        let mut egress = self.edgar.egress(&self.time);
        vfi_corpus::pass(
            &mut egress,
            &mut self.ledger,
            &mut self.store,
            &self.registry,
            settings,
            run,
            self.time.clone(),
            stopping,
            progress,
        )
    }

    /// Pass `number`, new, into this world's store behind a `Writes` that
    /// answers a write or removal for a filer with what `fails` gives for its
    /// ten digits, where it gives anything.
    pub fn failing(
        &mut self,
        number: u64,
        settings: &Settings,
        fails: impl Fn(&str) -> Option<Unwritten>,
    ) -> Result<Ended, Unpassed> {
        let mut egress = self.edgar.egress(&self.time);
        let mut failing = Failing {
            store: &mut self.store,
            fails: &fails,
        };
        vfi_corpus::pass(
            &mut egress,
            &mut self.ledger,
            &mut failing,
            &self.registry,
            settings,
            new(number),
            self.time.clone(),
            || false,
            |_, _| {},
        )
    }

    /// Every verdict on record for `cik`.
    pub fn verdicts(&self, cik: u64) -> Vec<Record> {
        self.ledger
            .verdicts(&key(cik))
            .expect("a ledger in memory reads")
    }

    /// The `stored` verdicts on record for `cik`, oldest first.
    pub fn stored(&self, cik: u64) -> Vec<Record> {
        self.verdicts(cik)
            .into_iter()
            .filter(|record| record.step() == Step::Stored)
            .collect()
    }

    /// What store keeps for `cik`.
    pub fn kept(&self, cik: u64) -> Option<vfi_store::Kept> {
        self.store.read(&digits(cik)).expect("the store reads")
    }

    /// The table answers Tiingo's list with [`dollars`], and Tiingo's closes
    /// for `cik` with a close of 40 at `valuation_date` and at every period
    /// end of its kept history before it.
    pub fn quoted(&mut self, cik: u64, valuation_date: &str) {
        let kept = self.kept(cik).expect("the filer is held");
        let mut dates: Vec<&str> = kept
            .handover()
            .history()
            .periods()
            .iter()
            .map(|row| match row.period() {
                Period::Duration { end, .. } => &**end,
                Period::Instant { at } => &**at,
            })
            .filter(|end| *end < valuation_date)
            .collect();
        dates.push(valuation_date);
        self.edgar.answer(LIST, 200, dollars());
        self.edgar
            .answer(&prices_url(ticker(cik)), 200, closes(&dates));
    }

    /// Where this world's spent record is kept.
    pub fn spent(&self) -> PathBuf {
        self.dir.join("tiingo.spent")
    }

    /// The spent record holds a day's allowance of requests, each in the hour
    /// before now, for a ticker no case here prices.
    pub fn spend_the_day(&self) {
        let mut journal = Journal::at(self.spent(), TIINGO_HOST).expect("the record opens");
        let now = Calendar::now(&self.time);
        for nth in 0..TIINGO_REQUESTS_PER_DAY {
            let before = u64::try_from(TIINGO_REQUESTS_PER_DAY - nth).expect("a small count");
            journal
                .record(Entry::new(
                    now - Duration::from_secs(before),
                    "EXHZ",
                    TIINGO_HOST,
                ))
                .expect("the entry lands");
        }
    }

    /// A price request for `valuation_date`: EDGAR's map and Tiingo's list
    /// asked out of the table, Tiingo's closes through `quotes`, `chosen` as
    /// the user's choices, and this world's spent record.
    pub fn request<T: Transport>(
        &self,
        valuation_date: &str,
        quotes: Quotes<T, Time>,
        chosen: &[(u64, &str)],
    ) -> PriceRequest<Answering, T, Time, Time, Answering> {
        PriceRequest {
            valuation_date: valuation_date.into(),
            chosen: chosen
                .iter()
                .map(|(cik, ticker)| (Cik::new(*cik), Ticker::new(ticker)))
                .collect(),
            edgar: self.edgar.egress(&self.time),
            quotes,
            tickers: Tickers::new(self.edgar.wire(), self.time.clone()),
            spent: Spent::at(self.spent(), self.time.clone()),
        }
    }

    /// The same, with Tiingo's closes asked out of the table under the
    /// invented key, and nothing chosen.
    pub fn asking(
        &self,
        valuation_date: &str,
    ) -> PriceRequest<Answering, Answering, Time, Time, Answering> {
        self.request(
            valuation_date,
            key::quotes(self.edgar.wire(), self.time.clone()),
            &[],
        )
    }

    /// A shortlist of `ciks` under run `number`.
    pub fn shortlist<T: Transport>(
        &mut self,
        ciks: &[u64],
        number: u64,
        prices: PriceRequest<Answering, T, Time, Time, Answering>,
        settings: &Settings,
        stopping: impl FnMut() -> bool,
    ) -> Result<Shortlist, Unshortlisted> {
        let ciks: BTreeSet<Cik> = ciks.iter().map(|cik| Cik::new(*cik)).collect();
        vfi_corpus::value_shortlist(
            &ciks,
            &mut self.store,
            &mut self.ledger,
            settings,
            prices,
            Pass::new(number),
            self.time.clone(),
            stopping,
        )
    }

    /// The same, into this world's store behind a `Writes` that answers a
    /// write for a filer with what `fails` gives for its ten digits, where it
    /// gives anything.
    pub fn shortlist_failing(
        &mut self,
        ciks: &[u64],
        number: u64,
        prices: PriceRequest<Answering, Answering, Time, Time, Answering>,
        fails: impl Fn(&str) -> Option<Unwritten>,
    ) -> Result<Shortlist, Unshortlisted> {
        let ciks: BTreeSet<Cik> = ciks.iter().map(|cik| Cik::new(*cik)).collect();
        let mut failing = Failing {
            store: &mut self.store,
            fails: &fails,
        };
        vfi_corpus::value_shortlist(
            &ciks,
            &mut failing,
            &mut self.ledger,
            &Settings::preset(),
            prices,
            Pass::new(number),
            self.time.clone(),
            || false,
        )
    }

    /// The shortlist run between two passes: `cik` alone, valued at
    /// `valuation_date` under run `number` with Tiingo's answers from
    /// [`quoted`](Self::quoted), and written priced.
    pub fn priced(&mut self, cik: u64, number: u64, valuation_date: &str, settings: &Settings) {
        self.quoted(cik, valuation_date);
        let prices = self.asking(valuation_date);
        let shortlist = self
            .shortlist(&[cik], number, prices, settings, || false)
            .expect("the shortlist runs");
        assert!(
            shortlist.halted.is_none()
                && matches!(
                    shortlist.filers[..],
                    [(
                        _,
                        Shortlisted::Written {
                            without_price: None
                        }
                    )]
                ),
            "{shortlist:?}"
        );
    }
}

/// What came of the one CIK a shortlist was handed.
pub fn the_one(shortlist: Shortlist) -> Shortlisted {
    let [(_, filer)] = <[_; 1]>::try_from(shortlist.filers).expect("one CIK was handed");
    filer
}

pub fn new(number: u64) -> Run {
    Run {
        pass: Pass::new(number),
        resumes: false,
    }
}

pub fn resuming(number: u64) -> Run {
    Run {
        pass: Pass::new(number),
        resumes: true,
    }
}

/// The rule a verdict names, and each value it was judged on.
pub fn reason(record: &Record) -> (String, Vec<(String, String)>) {
    let reason = record.verdict().reason();
    (
        reason.name().to_owned(),
        reason
            .judged_on()
            .iter()
            .map(|judged| (judged.what().to_owned(), judged.value().to_owned()))
            .collect(),
    )
}

/// The value `what` in `record`'s reason.
pub fn evidence(record: &Record, what: &str) -> Option<String> {
    record
        .verdict()
        .reason()
        .judged_on()
        .iter()
        .find(|judged| judged.what() == what)
        .map(|judged| judged.value().to_owned())
}

pub fn is_admitted(record: &Record) -> bool {
    matches!(record.verdict(), Verdict::Admitted(_))
}

/// The invented fiscal year 2029.
pub fn year_2029() -> Period {
    Period::Duration {
        start: "2029-01-01".into(),
        end: "2029-12-31".into(),
    }
}

/// A metric's outcome at `period` in `handover`.
pub fn outcome(handover: &HandOver, period: &Period, name: &str) -> Outcome {
    handover
        .results()
        .iter()
        .find(|results| results.period() == period)
        .expect("the period has its results")
        .metrics()
        .iter()
        .find(|metric| &*metric.name == name)
        .map(|metric| metric.outcome.clone())
        .expect("the metric is stated at the period")
}

/// Whether the price to earnings at 2029 is a figure: whether the filer is
/// priced.
pub fn priced_at_2029(handover: &HandOver) -> bool {
    matches!(
        outcome(handover, &year_2029(), "price_to_earnings_per_share"),
        Outcome::Value { .. }
    )
}

/// The valuation date of the crossing `handover` holds, if any.
pub fn valued_at(handover: &HandOver) -> Option<String> {
    match handover.prices() {
        Prices::Asked { crossing } => Some(crossing.valuation_date().to_owned()),
        Prices::NotAsked {} => None,
    }
}

/// Every figure in `handover`, by period and metric.
pub fn figures(handover: &HandOver) -> Vec<(Period, String, String)> {
    handover
        .results()
        .iter()
        .flat_map(|results| {
            results
                .metrics()
                .iter()
                .filter_map(|metric| match &metric.outcome {
                    Outcome::Value { figure, .. } => Some((
                        results.period().clone(),
                        metric.name.to_string(),
                        figure.to_string(),
                    )),
                    Outcome::Absent { .. } => None,
                })
        })
        .collect()
}

/// A `Writes` of the test's own over a `LocalStore`: it reads as the store
/// reads, and answers a write or removal for a filer with what `fails` gives
/// for its ten digits, writing through where it gives nothing.
pub struct Failing<'a> {
    store: &'a mut LocalStore,
    fails: &'a dyn Fn(&str) -> Option<Unwritten>,
}

impl Reads for Failing<'_> {
    fn read(&self, cik: &str) -> Result<Option<vfi_store::Kept>, vfi_store::Unread> {
        self.store.read(cik)
    }

    fn held(&self) -> Result<Vec<vfi_store::Held>, vfi_store::Unread> {
        self.store.held()
    }

    fn query(&self, query: &vfi_store::Query) -> Result<vfi_store::Answer, vfi_store::Unread> {
        self.store.query(query)
    }

    fn chosen(
        &self,
        metrics: &[Box<str>],
        premises: &vfi_contracts::analyze_store::Premises,
        wanted: &dyn Fn(&[Period]) -> Vec<Period>,
    ) -> Result<vfi_store::Chosen, vfi_store::Unread> {
        self.store.chosen(metrics, premises, wanted)
    }
}

impl Writes for Failing<'_> {
    fn write(&mut self, handover: &HandOver, written: &str) -> Result<(), Unwritten> {
        match (self.fails)(handover.filer()) {
            Some(why) => Err(why),
            None => self.store.write(handover, written),
        }
    }

    fn remove(&mut self, cik: &str) -> Result<bool, Unwritten> {
        match (self.fails)(cik) {
            Some(why) => Err(why),
            None => self.store.remove(cik),
        }
    }
}

/// `Busy` for `cik`, and nothing for any other filer.
pub fn busy_for(cik: u64) -> impl Fn(&str) -> Option<Unwritten> {
    move |held| (held == digits(cik)).then_some(Unwritten::Busy)
}
