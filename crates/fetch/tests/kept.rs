//! What a pass keeps of what EDGAR answers, and what a later run reads back in
//! place of EDGAR.
//!
//! Nothing here reaches a source. Every transport answers out of a table the
//! case wrote and has no wire under it, every document and declaration is
//! invented, every CIK is one EDGAR has not issued, and each folder sits in the
//! machine's temporary directory and is removed when the case ends.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use vfi_contracts::fetch_normalize;
use vfi_fetch::funnel::{self, Calendar, Sweep};
use vfi_fetch::kept::{Keeping, Kind, Rereading, held, lock, remove_other_runs};
use vfi_fetch::ledger::{FilerKey, FilerLedger, InMemory, Pass, Record};
use vfi_fetch::price::ticker_list;
use vfi_fetch::{Cleared, Declaration, Egress, Error, Pace, Response, SystemClock, Transport};

const TICKER_MAP: &str = "https://www.sec.gov/files/company_tickers.json";

/// Invented, and distinct enough that no document here holds it by chance.
const DECLARATION: &str = "VFI kept-documents suite declared-nobody@example.invalid";

/// When the documents in these cases were retrieved.
const RETRIEVED: u64 = 1_900_000_000;

/// Filers EDGAR has not issued a CIK to.
const ADMITTED: u64 = 9_000_001;
const REJECTED_AT_GATE: u64 = 9_000_002;
const NO_FACT: u64 = 9_000_003;

const PAGE: &str = "CIK0009000001-submissions-001.json";

fn submissions_url(cik: u64) -> String {
    format!("https://data.sec.gov/submissions/CIK{cik:010}.json")
}

fn page_url(name: &str) -> String {
    format!("https://data.sec.gov/submissions/{name}")
}

fn facts_url(cik: u64) -> String {
    format!("https://data.sec.gov/api/xbrl/companyfacts/CIK{cik:010}.json")
}

/// What the stand-in answers one request with.
#[derive(Clone)]
enum Answer {
    Status(u16, Vec<u8>),
    Fails,
}

/// A transport answering out of a table, keeping the URLs it was asked for in
/// order. A URL given more than one answer answers with them in turn, then with
/// the last from then on.
#[derive(Default)]
struct Answers {
    documents: BTreeMap<String, Vec<Answer>>,
    asked: Vec<String>,
}

impl Answers {
    fn to(mut self, url: &str, status: u16, body: impl Into<Vec<u8>>) -> Self {
        self.documents
            .entry(url.to_owned())
            .or_default()
            .push(Answer::Status(status, body.into()));
        self
    }

    fn failing(mut self, url: &str) -> Self {
        self.documents
            .entry(url.to_owned())
            .or_default()
            .push(Answer::Fails);
        self
    }
}

impl Transport for Answers {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        let url = request.url();
        let before = self.asked.iter().filter(|asked| *asked == url).count();
        self.asked.push(url.to_owned());

        let answers = self
            .documents
            .get(url)
            .unwrap_or_else(|| panic!("{url}: this case says nothing about that request"));
        match &answers[before.min(answers.len() - 1)] {
            Answer::Status(status, body) => Ok(Response {
                status: *status,
                body: body.clone(),
            }),
            Answer::Fails => Err(io::Error::other("the stand-in transport has no wire")),
        }
    }
}

/// A calendar standing at one moment.
struct At(SystemTime);

impl Calendar for At {
    fn now(&self) -> SystemTime {
        self.0
    }
}

fn retrieved() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(RETRIEVED)
}

/// A fresh, empty folder for `case` in the temporary directory, removed when
/// the value is dropped.
struct Folder(PathBuf);

impl Folder {
    fn new(case: &str) -> Self {
        let path = std::env::temp_dir().join(format!("vfi-kept-{}-{case}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("the temporary directory takes a folder");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    /// Every file under the folder, by its path inside it, with its bytes.
    fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        fn walk(root: &Path, dir: &Path, into: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for entry in fs::read_dir(dir).expect("the folder reads") {
                let path = entry.expect("an entry reads").path();
                if path.is_dir() {
                    walk(root, &path, into);
                } else {
                    let bytes = fs::read(&path).expect("a file reads");
                    into.insert(
                        path.strip_prefix(root).expect("under the root").to_owned(),
                        bytes,
                    );
                }
            }
        }
        let mut files = BTreeMap::new();
        walk(&self.0, &self.0, &mut files);
        files
    }

    /// The kept file whose name ends `ending`.
    fn kept(&self, ending: &str) -> PathBuf {
        let found: Vec<PathBuf> = self
            .files()
            .into_keys()
            .filter(|path| path.to_string_lossy().ends_with(ending))
            .collect();
        assert_eq!(found.len(), 1, "one file ends {ending}: {found:?}");
        self.0.join(&found[0])
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn declaration() -> Declaration {
    Declaration::new(DECLARATION).expect("this names somebody")
}

fn keeping(answers: Answers, folder: &Path, run: u64) -> Egress<Keeping<Answers>> {
    Egress::new(
        Keeping::new(answers, folder, Pass::new(run), At(retrieved())),
        declaration(),
        Pace::system(),
    )
}

/// Why a request read through `edgar` found no document, as `Rereading` said.
fn why_not(edgar: &mut Egress<Rereading<'_>>, url: &str) -> String {
    match edgar.fetch(url) {
        Err(Error::Unreachable { why, .. }) => why.to_string(),
        Ok(answer) => panic!("{url}: answered {} from the folder", answer.status),
        Err(other) => panic!("{url}: {other}"),
    }
}

fn body_of(edgar: &mut Egress<Rereading<'_>>, url: &str) -> Vec<u8> {
    let answer = edgar.fetch(url).expect("the kept document reads");
    assert_eq!(answer.status, 200);
    answer.body
}

#[test]
fn a_document_from_edgar_is_kept_and_nothing_else_is() {
    let folder = Folder::new("only-edgar");
    let mut edgar = keeping(
        Answers::default()
            .to(TICKER_MAP, 200, "{}")
            .to(&submissions_url(ADMITTED), 404, "not here")
            .failing(&facts_url(ADMITTED)),
        folder.path(),
        1,
    );

    assert_eq!(edgar.fetch(TICKER_MAP).expect("answered").status, 200);
    assert_eq!(
        edgar
            .fetch(&submissions_url(ADMITTED))
            .expect("answered")
            .status,
        404
    );
    assert!(edgar.fetch(&facts_url(ADMITTED)).is_err());

    let asked = Rc::new(Cell::new(0));
    let media = Media(Rc::clone(&asked));
    let _ = ticker_list(
        Keeping::new(media, folder.path(), Pass::new(1), At(retrieved())),
        Pace::tiingo_media(SystemClock),
    );
    assert_eq!(asked.get(), 1, "Tiingo's published file was asked for");

    let files = folder.files();
    assert_eq!(
        files.keys().collect::<Vec<_>>(),
        [Path::new("www.sec.gov/files/company_tickers.json.kept")],
        "only EDGAR's 200 is kept"
    );
    assert!(edgar.transport().unwritten().is_empty());
    assert_eq!(edgar.transport().wrote().files(Kind::List), 1);
}

/// Tiingo's published files, answering 200 with a body that is no archive.
struct Media(Rc<Cell<usize>>);

impl Transport for Media {
    fn send(&mut self, _: Cleared<'_>) -> io::Result<Response> {
        self.0.set(self.0.get() + 1);
        Ok(Response {
            status: 200,
            body: b"an invented file from a price source's host".to_vec(),
        })
    }
}

#[test]
fn the_kept_body_is_the_answer_byte_for_byte_and_holds_no_declaration() {
    let folder = Folder::new("byte-for-byte");
    let body: Vec<u8> = (0..=255u8)
        .cycle()
        .take(70_000)
        .chain(*b"\n\r\n{\"a\": \"line\"}\n")
        .collect();
    let mut edgar = keeping(
        Answers::default()
            .to(&facts_url(ADMITTED), 200, body.clone())
            .to(&submissions_url(ADMITTED), 200, ""),
        folder.path(),
        1,
    );
    edgar.fetch(&facts_url(ADMITTED)).expect("answered");
    edgar.fetch(&submissions_url(ADMITTED)).expect("answered");

    let mut kept = Rereading::egress(folder.path(), retrieved(), Instant::now);
    assert_eq!(body_of(&mut kept, &facts_url(ADMITTED)), body);
    assert_eq!(body_of(&mut kept, &submissions_url(ADMITTED)), b"");

    for (path, bytes) in folder.files() {
        for told in [DECLARATION, "declared-nobody@example.invalid"] {
            assert!(
                !bytes
                    .windows(told.len())
                    .any(|window| window == told.as_bytes()),
                "{path:?} holds the declaration"
            );
        }
    }
}

#[test]
fn a_second_answer_replaces_the_first_whole() {
    let folder = Folder::new("replaced");
    let url = submissions_url(ADMITTED);
    let first = "a first answer, longer than the second one is".repeat(40);
    let mut edgar = keeping(
        Answers::default()
            .to(&url, 200, first.clone())
            .to(&url, 200, "a second answer"),
        folder.path(),
        1,
    );
    edgar.fetch(&url).expect("answered");
    edgar.fetch(&url).expect("answered");

    assert_eq!(folder.files().len(), 1, "nothing is kept beside it");
    let wrote = edgar.transport().wrote();
    assert_eq!(wrote.files(Kind::Submissions), 1);
    assert_eq!(wrote.received(Kind::Submissions), 15);
    assert_eq!(
        body_of(
            &mut Rereading::egress(folder.path(), retrieved(), Instant::now),
            &url
        ),
        b"a second answer"
    );
    assert_eq!(held(folder.path()).expect("the folder reads"), *wrote);
}

#[test]
fn a_part_left_by_a_kill_is_ignored() {
    let folder = Folder::new("part");
    let mut edgar = keeping(
        Answers::default().to(&submissions_url(ADMITTED), 200, "the whole document"),
        folder.path(),
        1,
    );
    edgar.fetch(&submissions_url(ADMITTED)).expect("answered");

    let kept = folder.kept(".json.kept");
    let mut beside = kept.clone().into_os_string();
    beside.push(".part");
    fs::write(&beside, b"vfi-kept 1 half of a document").expect("written");
    let alone = folder
        .path()
        .join("data.sec.gov/submissions/CIK0009000002.json.kept.part");
    fs::write(&alone, b"half of another").expect("written");

    let mut reading = Rereading::egress(folder.path(), retrieved(), Instant::now);
    assert_eq!(
        body_of(&mut reading, &submissions_url(ADMITTED)),
        b"the whole document"
    );
    assert_eq!(
        why_not(&mut reading, &submissions_url(REJECTED_AT_GATE)),
        "no document is kept for this request"
    );
    let folder_holds = held(folder.path()).expect("the folder reads");
    assert_eq!(folder_holds.files(Kind::Submissions), 1);
    assert_eq!(folder_holds, *edgar.transport().wrote());
}

#[test]
fn what_does_not_hold_reads_as_not_kept_with_its_reason() {
    let folder = Folder::new("not-kept");
    let body = "an invented document, long enough to cut ".repeat(50);
    let mut answers = Answers::default();
    for cik in [9_000_011, 9_000_012, 9_000_013, 9_000_014, 9_000_015] {
        answers = answers.to(&submissions_url(cik), 200, body.clone());
    }
    let mut edgar = keeping(answers, folder.path(), 1);
    for cik in [9_000_011, 9_000_012, 9_000_013, 9_000_014] {
        edgar.fetch(&submissions_url(cik)).expect("answered");
    }

    fs::copy(
        folder.kept("CIK0009000011.json.kept"),
        folder.kept("CIK0009000012.json.kept"),
    )
    .expect("copied");
    let truncated = folder.kept("CIK0009000013.json.kept");
    let length = fs::metadata(&truncated).expect("there").len();
    fs::OpenOptions::new()
        .write(true)
        .open(&truncated)
        .and_then(|file| file.set_len(length - 5))
        .expect("cut");
    let flipped = folder.kept("CIK0009000014.json.kept");
    let mut bytes = fs::read(&flipped).expect("there");
    *bytes.last_mut().expect("not empty") ^= 0xff;
    fs::write(&flipped, bytes).expect("written");

    let before = folder.files();
    let mut reading = Rereading::egress(folder.path(), retrieved(), Instant::now);
    assert_eq!(
        body_of(&mut reading, &submissions_url(9_000_011)),
        body.as_bytes()
    );
    for (cik, why) in [
        (9_000_012, "no document is kept for this request"),
        (9_000_013, "the kept document fails its check"),
        (9_000_014, "the kept document fails its check"),
        (9_000_015, "no document is kept for this request"),
    ] {
        assert_eq!(why_not(&mut reading, &submissions_url(cik)), why, "{cik}");
    }
    assert_eq!(reading.transport().not_kept(), 4);
    assert_eq!(reading.transport().read().files(Kind::Submissions), 1);

    let mut earlier = Rereading::egress(
        folder.path(),
        retrieved() - Duration::from_secs(1),
        Instant::now,
    );
    assert_eq!(
        why_not(&mut earlier, &submissions_url(9_000_011)),
        "the kept document was retrieved after this run began"
    );
    assert_eq!(folder.files(), before, "reading writes and removes nothing");
}

#[test]
fn a_document_that_cannot_be_written_is_answered_and_reported() {
    let folder = Folder::new("unwritable");
    let blocked = folder.path().join("a-file-not-a-folder");
    fs::write(&blocked, b"").expect("written");
    let mut edgar = keeping(Answers::default().to(TICKER_MAP, 200, "{}"), &blocked, 1);

    let answer = edgar.fetch(TICKER_MAP).expect("answered");
    assert_eq!((answer.status, answer.body.as_slice()), (200, &b"{}"[..]));
    let unwritten = edgar.transport().unwritten();
    assert_eq!(unwritten.len(), 1);
    assert_eq!(unwritten[0].url(), TICKER_MAP);
    assert!(unwritten[0].to_string().contains(TICKER_MAP));
    assert_eq!(edgar.transport().wrote().files(Kind::List), 0);
}

#[test]
fn completion_removal_leaves_exactly_the_files_of_the_run_named() {
    let folder = Folder::new("removal");
    let answers = || {
        Answers::default()
            .to(&submissions_url(ADMITTED), 200, "a")
            .to(&submissions_url(REJECTED_AT_GATE), 200, "b")
            .to(&facts_url(ADMITTED), 200, "c")
    };
    let mut first = keeping(answers(), folder.path(), 1);
    first.fetch(&submissions_url(ADMITTED)).expect("answered");
    first
        .fetch(&submissions_url(REJECTED_AT_GATE))
        .expect("answered");
    let mut second = keeping(answers(), folder.path(), 2);
    second.fetch(&submissions_url(ADMITTED)).expect("answered");
    second.fetch(&facts_url(ADMITTED)).expect("answered");

    let part = folder
        .path()
        .join("data.sec.gov/submissions/CIK0009000003.json.kept.part");
    fs::write(&part, b"half").expect("written");
    for other in [
        "data.sec.gov/submissions/notes.txt",
        "data.sec.gov/kept",
        "beside-the-hosts.kept",
        "beside-the-hosts.part",
    ] {
        fs::write(folder.path().join(other), b"not the folder's to remove").expect("written");
    }
    let held_lock = lock(folder.path()).expect("nobody holds it");

    let removed = remove_other_runs(folder.path(), Pass::new(2)).expect("removed");

    assert_eq!(removed, 2);
    assert_eq!(
        folder.files().into_keys().collect::<Vec<_>>(),
        [
            "beside-the-hosts.kept",
            "beside-the-hosts.part",
            "data.sec.gov/api/xbrl/companyfacts/CIK0009000001.json.kept",
            "data.sec.gov/kept",
            "data.sec.gov/submissions/CIK0009000001.json.kept",
            "data.sec.gov/submissions/notes.txt",
            "lock",
        ]
        .map(PathBuf::from)
    );
    drop(held_lock);
}

/// A folder a person keeps in a kept folder named by mistake is not the
/// module's: not one on another source's host, and not one named as EDGAR's
/// host below it.
#[test]
fn a_folder_that_is_no_host_of_edgar_is_neither_counted_nor_removed_from() {
    let folder = Folder::new("not-a-host");
    let answers = || {
        Answers::default()
            .to(TICKER_MAP, 200, "{}")
            .to(&submissions_url(ADMITTED), 200, "a")
            .to(&facts_url(ADMITTED), 200, "c")
    };
    let mut first = keeping(answers(), folder.path(), 1);
    first.fetch(TICKER_MAP).expect("answered");
    first.fetch(&submissions_url(ADMITTED)).expect("answered");
    let of_run_one = fs::read(folder.kept("CIK0009000001.json.kept")).expect("there");
    let mut second = keeping(answers(), folder.path(), 2);
    second.fetch(&facts_url(ADMITTED)).expect("answered");

    let plant = |dir: &str| {
        let dir = folder.path().join(dir);
        fs::create_dir_all(&dir).expect("made");
        fs::write(dir.join("another-run.json.kept"), &of_run_one).expect("written");
        fs::write(dir.join("no-line.kept"), b"a person's own file").expect("written");
        fs::write(dir.join("half.part"), b"a person's own half").expect("written");
    };
    let others = [
        "papers",
        "papers/data.sec.gov",
        "api.tiingo.com",
        "api.tiingo.com/below",
        "data.sec.gov.example.com",
    ];
    for other in others {
        plant(other);
    }
    let planted = || -> BTreeMap<PathBuf, Vec<u8>> {
        folder
            .files()
            .into_iter()
            .filter(|(path, _)| {
                !path.starts_with("data.sec.gov") && !path.starts_with("www.sec.gov")
            })
            .collect()
    };
    let before = planted();
    assert_eq!(before.len(), others.len() * 3);

    let holds = held(folder.path()).expect("the folder reads");
    for (kind, files) in [
        (Kind::List, 1),
        (Kind::Submissions, 1),
        (Kind::Page, 0),
        (Kind::CompanyFacts, 1),
        (Kind::Other, 0),
    ] {
        assert_eq!(holds.files(kind), files, "{kind:?}");
    }
    assert_eq!(holds.unreadable(), 0);

    plant("data.sec.gov/submissions");
    let holds = held(folder.path()).expect("the folder reads");
    assert_eq!(holds.unreadable(), 1, "the one under the host folder");

    let removed = remove_other_runs(folder.path(), Pass::new(2)).expect("removed");

    assert_eq!(removed, 5, "two of run 1 and the three planted on the host");
    assert_eq!(planted(), before);
    assert_eq!(
        held(folder.path()).expect("the folder reads"),
        *second.transport().wrote()
    );
}

/// The clock moves on one tick each time it is read, and a request reads it as
/// it starts and as it ends, so each costs one tick, found or not.
#[test]
fn the_time_spent_reading_is_by_the_clock_handed_in_and_reads_while_the_egress_is_held() {
    const TICK: Duration = Duration::from_millis(250);

    let folder = Folder::new("reading-time");
    let mut asking = keeping(
        Answers::default()
            .to(TICKER_MAP, 200, "{}")
            .to(&submissions_url(ADMITTED), 200, "a"),
        folder.path(),
        1,
    );
    asking.fetch(TICKER_MAP).expect("answered");
    asking.fetch(&submissions_url(ADMITTED)).expect("answered");

    let start = Instant::now();
    let reads = Cell::new(0);
    let ticking = || {
        reads.set(reads.get() + 1);
        start + TICK * reads.get()
    };
    let mut reading = Rereading::egress(folder.path(), retrieved(), ticking);
    let time = reading.transport().reading_time();
    assert_eq!(time.so_far(), Duration::ZERO);

    let held_mutably = &mut reading;
    assert_eq!(body_of(held_mutably, TICKER_MAP), b"{}");
    assert_eq!(time.so_far(), TICK);
    assert_eq!(body_of(held_mutably, &submissions_url(ADMITTED)), b"a");
    assert_eq!(time.so_far(), TICK * 2);
    why_not(held_mutably, &facts_url(ADMITTED));
    assert_eq!(time.so_far(), TICK * 3);
    assert_eq!(body_of(held_mutably, TICKER_MAP), b"{}");

    assert_eq!(reads.get(), 8);
    assert_eq!(time.so_far(), TICK * 4);
    assert_eq!(reading.transport().reading(), time.so_far());
}

#[test]
fn the_lock_refuses_a_second_holder() {
    let folder = Folder::new("lock");
    let first = lock(folder.path()).expect("nobody holds it");
    let refused = lock(folder.path()).expect_err("the first holds it");
    assert_eq!(refused.kind(), io::ErrorKind::WouldBlock);
    drop(first);
    lock(folder.path()).expect("nobody holds it now");
}

/// One row of EDGAR's ticker map.
fn entry(row: u64, cik: u64, ticker: &str) -> String {
    format!(r#""{row}":{{"cik_str":{cik},"ticker":"{ticker}","title":"An invented filer"}}"#)
}

/// One page of filings given as `(form, filed)`, in the shape the fixtures
/// record, its accession numbers counted from `first`.
fn page_of(first: usize, filings: &[(&str, &str)]) -> String {
    let quoted = |values: Vec<String>| {
        values
            .iter()
            .map(|value| format!("\"{value}\""))
            .collect::<Vec<_>>()
            .join(",")
    };
    let rows = first..first + filings.len();
    format!(
        r#"{{"accessionNumber":[{}],"filingDate":[{}],"reportDate":[{}],"form":[{}],"primaryDocument":[{}]}}"#,
        quoted(
            rows.clone()
                .map(|row| format!("0000000000-26-{row:06}"))
                .collect()
        ),
        quoted(filings.iter().map(|(_, filed)| filed.to_string()).collect()),
        quoted(filings.iter().map(|(_, filed)| filed.to_string()).collect()),
        quoted(filings.iter().map(|(form, _)| form.to_string()).collect()),
        quoted(rows.map(|row| format!("filing-{row}.htm")).collect()),
    )
}

fn submissions_of(cik: u64, filings: &[(&str, &str)], overflow: &[&str]) -> String {
    format!(
        r#"{{"cik":"{cik:010}","entityType":"operating","filings":{{"recent":{},"files":[{}]}}}}"#,
        page_of(0, filings),
        overflow
            .iter()
            .map(|name| format!(r#"{{"name":"{name}"}}"#))
            .collect::<Vec<_>>()
            .join(","),
    )
}

fn facts_of(cik: u64, reported: usize) -> String {
    let values = (0..reported)
        .map(|row| {
            format!(
                r#"{{"end":"2025-09-30","val":{row},"accn":"0000000000-25-000001","fy":2025,"fp":"FY","form":"10-K","filed":"2025-11-01"}}"#
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let facts = if reported == 0 {
        String::new()
    } else {
        format!(r#""us-gaap":{{"Revenues":{{"label":"Revenues","units":{{"USD":[{values}]}}}}}}"#)
    };
    format!(r#"{{"cik":{cik},"entityName":"An invented filer","facts":{{{facts}}}}}"#)
}

/// Every document the funnel asks for in the case below, each answered 200: one
/// filer admitted with a page of older filings, one the gate rejects, one whose
/// facts hold none.
fn corpus() -> Answers {
    Answers::default()
        .to(
            TICKER_MAP,
            200,
            format!(
                "{{{},{},{}}}",
                entry(0, ADMITTED, "VFIA"),
                entry(1, REJECTED_AT_GATE, "VFIB"),
                entry(2, NO_FACT, "VFIC")
            ),
        )
        .to(
            &submissions_url(ADMITTED),
            200,
            submissions_of(ADMITTED, &[("10-K", "2025-11-01")], &[PAGE]),
        )
        .to(
            &page_url(PAGE),
            200,
            page_of(10, &[("10-K", "2015-10-28"), ("10-K", "2014-10-27")]),
        )
        .to(&facts_url(ADMITTED), 200, facts_of(ADMITTED, 2))
        .to(
            &submissions_url(REJECTED_AT_GATE),
            200,
            submissions_of(REJECTED_AT_GATE, &[("20-F", "2025-06-20")], &[]),
        )
        .to(
            &submissions_url(NO_FACT),
            200,
            submissions_of(NO_FACT, &[("10-K", "2025-11-01")], &[]),
        )
        .to(&facts_url(NO_FACT), 200, facts_of(NO_FACT, 0))
}

/// Which kind the case's own URLs are, spelled from the case rather than from
/// the module.
fn kind_in_case(url: &str) -> Kind {
    if url == TICKER_MAP {
        Kind::List
    } else if url == page_url(PAGE) {
        Kind::Page
    } else if [ADMITTED, REJECTED_AT_GATE, NO_FACT]
        .map(submissions_url)
        .contains(&url.to_owned())
    {
        Kind::Submissions
    } else if [ADMITTED, NO_FACT].map(facts_url).contains(&url.to_owned()) {
        Kind::CompanyFacts
    } else {
        panic!("{url} is no request of this case")
    }
}

struct Swept {
    considered: Vec<FilerKey>,
    verdicts: Vec<Vec<Record>>,
    reported: Vec<fetch_normalize::Filer>,
}

fn sweep<T: Transport>(edgar: &mut Egress<T>) -> Swept {
    let mut ledger = InMemory::new();
    let reported = RefCell::new(Vec::new());
    let sweep = Sweep::new(Pass::new(7), At(retrieved() + Duration::from_secs(3_600)));
    let considered = funnel::run(
        edgar,
        &mut ledger,
        &sweep,
        || false,
        |facts| reported.borrow_mut().push(facts),
    )
    .expect("nothing refused");
    let verdicts = considered
        .iter()
        .map(|key| ledger.verdicts(key).expect("a ledger in memory reads"))
        .collect();
    Swept {
        considered,
        verdicts,
        reported: reported.into_inner(),
    }
}

/// A run over what a pass kept judges every filer as the pass did, hands on
/// what it handed on, and reads exactly what the pass asked for. What the pass
/// says it wrote is what the folder holds, of every kind, which also holds the
/// module's reading of a URL's kind to the URLs the funnel asks for.
#[test]
fn the_funnel_over_rereading_gives_what_it_gave_over_the_documents_answered_directly() {
    let folder = Folder::new("funnel");
    let mut asking = keeping(corpus(), folder.path(), 5);
    let direct = sweep(&mut asking);
    let keeping = asking.transport();

    assert!(keeping.unwritten().is_empty());
    let holds = held(folder.path()).expect("the folder reads");
    assert_eq!(holds, *keeping.wrote());
    for (kind, files) in [
        (Kind::List, 1),
        (Kind::Submissions, 3),
        (Kind::Page, 1),
        (Kind::CompanyFacts, 2),
        (Kind::Other, 0),
    ] {
        assert_eq!(holds.files(kind), files, "{kind:?}");
    }
    let on_disk: u64 = folder
        .files()
        .values()
        .map(|bytes| bytes.len() as u64)
        .sum();
    assert_eq!(
        Kind::ALL
            .iter()
            .map(|kind| holds.on_disk(*kind))
            .sum::<u64>(),
        on_disk
    );
    let answers = corpus();
    let mut received: BTreeMap<Kind, u64> = BTreeMap::new();
    for (url, answered) in &answers.documents {
        let Answer::Status(_, body) = &answered[0] else {
            unreachable!("every answer here is a document")
        };
        *received.entry(kind_in_case(url)).or_default() += body.len() as u64;
    }
    for (kind, bytes) in &received {
        assert_eq!(holds.received(*kind), *bytes, "{kind:?}");
    }

    let before = folder.files();
    let mut reading = Rereading::egress(folder.path(), retrieved(), Instant::now);
    let reread = sweep(&mut reading);

    assert_eq!(reread.considered, direct.considered);
    assert_eq!(reread.verdicts, direct.verdicts);
    assert_eq!(reread.reported, direct.reported);
    assert_eq!(reread.reported.len(), 1);
    assert_eq!(folder.files(), before, "reading writes and removes nothing");

    let rereading = reading.transport();
    let mut asked: BTreeMap<Kind, (u64, u64)> = BTreeMap::new();
    for url in &asking.transport().inner().asked {
        let Answer::Status(_, body) = &answers.documents[url][0] else {
            unreachable!("every answer here is a document")
        };
        let count = asked.entry(kind_in_case(url)).or_default();
        count.0 += 1;
        count.1 += body.len() as u64;
    }
    for kind in Kind::ALL {
        let (files, bytes) = asked.get(&kind).copied().unwrap_or_default();
        assert_eq!(rereading.read().files(kind), files, "{kind:?}");
        assert_eq!(rereading.read().received(kind), bytes, "{kind:?}");
    }
    assert_eq!(rereading.not_kept(), 0);
    assert_eq!(rereading.earliest(), Some(retrieved()));
    assert_eq!(rereading.latest(), Some(retrieved()));
    assert_eq!(rereading.runs().collect::<Vec<_>>(), [Pass::new(5)]);
}
