//! What the corpus tests share: a driven clock, an EDGAR with no wire that
//! answers out of a table, the invented filer of the record's five runs, a
//! copy of the registry per test, and a store in a temporary directory.
//!
//! Every filer, ticker, filing, fact, close and date here is invented, after
//! the record's own: "*The filer, its CIK, ticker, dates, runs and counts are
//! invented.*" No figure is one a source published, and no transport reaches a
//! network.

#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use vfi_analyze::{Settings, analyze};
use vfi_contracts::analyze_store::{HandOver, Outcome, Prices};
use vfi_contracts::canonical_concepts::{History, Period};
use vfi_contracts::fetch_analyze::{Answer, CloseCurrency, Crossing, Splits};
use vfi_corpus::{Ended, Pass, Run, Unpassed};
use vfi_fetch::funnel::Calendar;
use vfi_fetch::ledger::{
    FilerKey, FilerLedger, InMemory, Reason, Record, Ruleset, Step, Verdict, When,
};
use vfi_fetch::{Cik, Cleared, Clock, Declaration, Egress, Pace, Response, Transport};
use vfi_store::{LocalStore, Reads, Unwritten, Writes};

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

/// Every URL EDGAR was asked for, in order.
pub type Sent = Rc<RefCell<Vec<String>>>;

/// EDGAR with no wire: each URL answers with what the table holds for it, the
/// answers in turn and the last from then on. A URL the table does not hold
/// fails the test.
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
        let answering = Answering {
            table: self.table.clone(),
            sent: Rc::clone(&self.sent),
            asked: BTreeMap::new(),
        };
        Egress::new(answering, who, Pace::new(time.clone()))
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

/// A copy of the committed registry under `dir`, assigning the invented
/// filers but [`THIRD`] a kind, without which normalize finds no period.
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

    /// The stand-in for the shortlist run between two passes: `cik`'s kept
    /// history analyzed beside an invented crossing valued at
    /// `valuation_date`, written through `Writes` under run `number`, and its
    /// `stored` verdict recorded under that run, as a shortlist would.
    pub fn priced(&mut self, cik: u64, number: u64, valuation_date: &str, settings: &Settings) {
        let kept = self.kept(cik).expect("the filer is held");
        let history = kept.handover().history().clone();
        let crossing = crossing(cik, valuation_date, &history);
        let handover =
            analyze(history, Some(crossing), settings).expect("the crossing is the filer's");
        let written = format!("shortlist {number} at {valuation_date}T12:00:00Z");
        self.store
            .write(&handover, &written)
            .expect("the store takes the write");

        let last = self.verdicts(cik).pop().expect("a pass judged the filer");
        let reason = Reason::new("written", "periods", handover.results().len())
            .and("valuation date", valuation_date);
        self.ledger
            .record(Record::new(
                last.filer().clone(),
                Step::Stored,
                Verdict::Admitted(reason),
                last.source().clone(),
                When::new(
                    Calendar::now(&self.time),
                    Pass::new(number),
                    Ruleset::version(1),
                ),
            ))
            .expect("a ledger in memory records");
    }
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

/// An invented crossing for `cik` valued at `valuation_date`: a close of 40 at
/// it and at every period end of `history` before it, in US dollars, with no
/// split.
pub fn crossing(cik: u64, valuation_date: &str, history: &History) -> Crossing {
    let close = |date: &str| Answer::Price {
        date_asked: date.into(),
        trading_date: date.into(),
        close: "40".into(),
        retrieved_from: format!("https://api.tiingo.com/tiingo/daily/{}/prices", ticker(cik))
            .into(),
    };
    let earlier = history
        .periods()
        .iter()
        .map(|row| match row.period() {
            Period::Duration { end, .. } => end.clone(),
            Period::Instant { at } => at.clone(),
        })
        .filter(|end| &**end < valuation_date)
        .map(|end| close(&end))
        .collect();
    Crossing {
        cik: digits(cik).into(),
        ticker: ticker(cik).into(),
        at_valuation_date: close(valuation_date),
        at_earlier_dates: earlier,
        splits: Splits::Listed {
            factors: Vec::new(),
        },
        close_currency: CloseCurrency::Stated {
            code: "USD".into(),
            retrieved_from: "https://apimedia.tiingo.com/docs/tiingo/daily/supported_tickers.zip"
                .into(),
        },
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
                    Outcome::Value { figure } => Some((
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
