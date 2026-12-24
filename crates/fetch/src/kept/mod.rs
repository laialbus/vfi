//! The documents a pass retrieves from EDGAR, kept one file each in a folder
//! the person names, and read back in place of EDGAR by a later run.
//!
//! [`Keeping`] is a [`Transport`] around the one that sends: every answer comes
//! back unchanged, and a 200 from a host [`crate::hosts`] gives to EDGAR is
//! written to the folder first. [`Rereading`] is a [`Transport`] with no wire
//! under it, answering each request from the folder; [`Rereading::egress`] is
//! the only way to one, and it builds EDGAR's [`Egress`] around it. The funnel
//! and its caller reach the folder only as a transport, and how a document is
//! kept is this module's alone: no caller reads a kept file or spells its path.
//!
//! What a caller is told instead is counted here: what [`Keeping`] wrote and
//! could not write, what [`Rereading`] read, when it was retrieved and how long
//! reading took, and what the folder holds, by [`held`]. [`remove_other_runs`]
//! clears what a completed run did not retrieve, and [`lock`] keeps one run to a
//! folder.
//!
//! This sits outside `egress/` on purpose. It opens no connection: what
//! [`Keeping`] sends is what the transport it wraps sends, and [`Rereading`]
//! sends nothing.

mod file;
mod folder;

use std::cell::Cell;
use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use crate::company::PADDED_DIGITS;
use crate::egress::{Cleared, Egress, Response, Transport};
use crate::funnel::Calendar;
use crate::hosts::{self, Upstream};
use crate::ledger::Pass;
use crate::pace::{Clock, Pace};
use crate::policy::Declaration;

pub use folder::{held, lock, remove_other_runs};

use file::{DOCUMENT, Unread};

/// Who [`Rereading::egress`]'s chokepoint says is asking. `Egress::new` takes a
/// declaration and no request leaves, so this names nobody and reaches nobody.
const NOBODY: &str = "VFI reading kept documents nobody@example.invalid";

/// Which of the documents a pass retrieves a kept one is, read off its URL.
///
/// The first four are the rows of the table in
/// `what-a-pass-keeps-of-what-it-retrieves.md`. The URLs are spelled
/// again here, beside `edgar/`'s private constants, and `tests/kept.rs` holds
/// the two together by running the funnel through [`Keeping`] and asking what
/// kind each file it kept is.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Kind {
    /// EDGAR's list of filers.
    List,
    /// A filer's submissions document.
    Submissions,
    /// An overflow page of a filer's history.
    Page,
    /// A filer's company facts.
    CompanyFacts,
    /// Any other document from an EDGAR host. A pass asks for none.
    Other,
}

impl Kind {
    /// Every kind, in the order above.
    pub const ALL: [Kind; KINDS] = [
        Kind::List,
        Kind::Submissions,
        Kind::Page,
        Kind::CompanyFacts,
        Kind::Other,
    ];

    fn of(url: &str) -> Kind {
        let Some((host, path)) = url
            .strip_prefix("https://")
            .and_then(|named| named.split_once('/'))
        else {
            return Kind::Other;
        };

        if host.eq_ignore_ascii_case("www.sec.gov") && path == "files/company_tickers.json" {
            return Kind::List;
        }
        if !host.eq_ignore_ascii_case("data.sec.gov") {
            return Kind::Other;
        }
        if let Some(name) = path.strip_prefix("submissions/")
            && !name.contains('/')
        {
            return if keyed(name) {
                Kind::Submissions
            } else {
                Kind::Page
            };
        }
        match path.strip_prefix("api/xbrl/companyfacts/") {
            Some(name) if keyed(name) => Kind::CompanyFacts,
            _ => Kind::Other,
        }
    }
}

const KINDS: usize = 5;

/// `CIK`, the padded key and `.json`: how EDGAR names a filer's own document.
fn keyed(name: &str) -> bool {
    name.strip_prefix("CIK")
        .and_then(|rest| rest.strip_suffix(".json"))
        .is_some_and(|key| key.len() == PADDED_DIGITS && key.bytes().all(|b| b.is_ascii_digit()))
}

/// Files and bytes, of each [`Kind`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Tally {
    files: [u64; KINDS],
    received: [u64; KINDS],
    on_disk: [u64; KINDS],
    unreadable: u64,
}

impl Tally {
    /// How many documents of `kind`.
    pub fn files(&self, kind: Kind) -> u64 {
        self.files[kind as usize]
    }

    /// Their bodies' bytes, as they were received.
    pub fn received(&self, kind: Kind) -> u64 {
        self.received[kind as usize]
    }

    /// Their files' bytes on disk, line and compressed body.
    pub fn on_disk(&self, kind: Kind) -> u64 {
        self.on_disk[kind as usize]
    }

    /// Of a folder, by [`held`]: the kept files whose line does not read, which
    /// no kind counts. Nothing else counts any.
    pub fn unreadable(&self) -> u64 {
        self.unreadable
    }

    fn add(&mut self, kind: Kind, received: u64, on_disk: u64) {
        let at = kind as usize;
        self.files[at] += 1;
        self.received[at] += received;
        self.on_disk[at] += on_disk;
    }

    fn take(&mut self, kind: Kind, received: u64, on_disk: u64) {
        let at = kind as usize;
        self.files[at] -= 1;
        self.received[at] -= received;
        self.on_disk[at] -= on_disk;
    }
}

/// A document [`Keeping`] could not write. Its answer was still returned.
#[derive(Debug)]
pub struct Unwritten {
    url: String,
    why: io::Error,
}

impl Unwritten {
    /// The URL the document answered.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// What the write said.
    pub fn why(&self) -> &io::Error {
        &self.why
    }
}

impl fmt::Display for Unwritten {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the document {} could not be kept ({})",
            self.url, self.why
        )
    }
}

impl std::error::Error for Unwritten {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.why)
    }
}

/// A transport that keeps every document EDGAR answers through the one it
/// wraps.
///
/// It reads a request's URL and host and never its headers, so the file holds
/// no header of the request or of the answer, and the declaration of who is
/// asking is kept nowhere.
pub struct Keeping<T: Transport> {
    inner: T,
    folder: PathBuf,
    run: Pass,
    calendar: Box<dyn Calendar>,
    written: HashMap<String, (Kind, u64, u64)>,
    wrote: Tally,
    unwritten: Vec<Unwritten>,
}

impl<T: Transport> Keeping<T> {
    /// Hand every request to `inner`, and keep EDGAR's documents in `folder`
    /// as retrieved by `run` at the moment `calendar` gives.
    pub fn new(
        inner: T,
        folder: impl Into<PathBuf>,
        run: Pass,
        calendar: impl Calendar + 'static,
    ) -> Self {
        Self {
            inner,
            folder: folder.into(),
            run,
            calendar: Box::new(calendar),
            written: HashMap::new(),
            wrote: Tally::default(),
            unwritten: Vec::new(),
        }
    }

    /// The transport it wraps, to read what it has been given.
    pub fn inner(&self) -> &T {
        &self.inner
    }

    /// The files it wrote, each once at its last size, of each kind.
    pub fn wrote(&self) -> &Tally {
        &self.wrote
    }

    /// The documents it could not write, oldest first. Empty while every
    /// document was kept; a caller's stop check reads this.
    pub fn unwritten(&self) -> &[Unwritten] {
        &self.unwritten
    }

    fn keep(&mut self, url: &str, body: &[u8]) {
        let Some(path) = file::place(&self.folder, url) else {
            return;
        };
        match file::write(&path, url, body, self.calendar.now(), self.run) {
            Ok(on_disk) => {
                let kind = Kind::of(url);
                let received = body.len() as u64;
                if let Some((was, old_received, old_on_disk)) = self
                    .written
                    .insert(url.to_owned(), (kind, received, on_disk))
                {
                    self.wrote.take(was, old_received, old_on_disk);
                }
                self.wrote.add(kind, received, on_disk);
            }
            Err(why) => self.unwritten.push(Unwritten {
                url: url.to_owned(),
                why,
            }),
        }
    }
}

impl<T: Transport> Transport for Keeping<T> {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        let url = request.url();
        let edgar = hosts::source_of(request.host()) == Some(Upstream::Edgar);

        let answer = self.inner.send(request)?;
        if edgar && answer.status == DOCUMENT {
            self.keep(url, &answer.body);
        }
        Ok(answer)
    }
}

/// A transport with no wire under it, answering each request from the kept
/// folder.
///
/// A request is answered 200 with the kept body where the file for its URL is
/// there, its line names that URL, its length and check value hold, and it was
/// retrieved no later than the moment the run began. Anything else is an
/// [`io::Error`] saying which, which [`Egress`] reports as not reached. It
/// writes and removes nothing in the folder.
pub struct Rereading<'a> {
    folder: PathBuf,
    not_after: SystemTime,
    read: Tally,
    earliest: Option<SystemTime>,
    latest: Option<SystemTime>,
    runs: BTreeSet<Pass>,
    not_kept: u64,
    now: Box<dyn Fn() -> Instant + 'a>,
    reading: ReadingTime,
}

impl<'a> Rereading<'a> {
    /// EDGAR's chokepoint around the kept folder at `folder`, reading nothing
    /// retrieved after `not_after` and timing its reading by `now`.
    ///
    /// Its pace is over a clock that does not wait, and its declaration is
    /// invented, since no request leaves. Both are private here, so no caller
    /// can build this chokepoint around a transport that sends.
    pub fn egress(
        folder: impl Into<PathBuf>,
        not_after: SystemTime,
        now: impl Fn() -> Instant + 'a,
    ) -> Egress<Self> {
        let rereading = Rereading {
            folder: folder.into(),
            not_after,
            read: Tally::default(),
            earliest: None,
            latest: None,
            runs: BTreeSet::new(),
            not_kept: 0,
            now: Box::new(now),
            reading: ReadingTime::default(),
        };
        let nobody = Declaration::new(NOBODY).expect("the invented declaration is one");
        Egress::new(rereading, nobody, Pace::new(Unwaiting::new()))
    }

    /// The documents it read, of each kind, a document asked for twice counted
    /// twice.
    pub fn read(&self) -> &Tally {
        &self.read
    }

    /// The earliest moment a document it read was retrieved, to the second.
    pub fn earliest(&self) -> Option<SystemTime> {
        self.earliest
    }

    /// The latest moment a document it read was retrieved, to the second.
    pub fn latest(&self) -> Option<SystemTime> {
        self.latest
    }

    /// The runs that retrieved the documents it read, in order.
    pub fn runs(&self) -> impl Iterator<Item = Pass> + '_ {
        self.runs.iter().copied()
    }

    /// The requests it answered with no document, for any of the reasons.
    pub fn not_kept(&self) -> u64 {
        self.not_kept
    }

    /// The time it has spent reading the folder, by the clock it was handed.
    pub fn reading(&self) -> Duration {
        self.reading.so_far()
    }

    /// A handle on [`Rereading::reading`], for a caller to take before it hands
    /// the [`Egress`] over and read while another holds that mutably.
    pub fn reading_time(&self) -> ReadingTime {
        self.reading.clone()
    }

    fn answer(&mut self, url: &str) -> io::Result<Response> {
        let Some(path) = file::place(&self.folder, url) else {
            return Err(unkept(Unread::Absent));
        };
        let (body, line, on_disk) = file::read(&path, url, self.not_after).map_err(unkept)?;

        self.read.add(Kind::of(url), body.len() as u64, on_disk);
        self.earliest = Some(
            self.earliest
                .map_or(line.retrieved, |at| at.min(line.retrieved)),
        );
        self.latest = Some(
            self.latest
                .map_or(line.retrieved, |at| at.max(line.retrieved)),
        );
        self.runs.insert(line.run);

        Ok(Response {
            status: DOCUMENT,
            body,
        })
    }
}

/// The time a [`Rereading`] has spent reading the folder, as it stands whenever
/// it is asked. A clone is another handle on the same time.
#[derive(Clone, Debug, Default)]
pub struct ReadingTime(Rc<Cell<Duration>>);

impl ReadingTime {
    /// The time spent so far.
    pub fn so_far(&self) -> Duration {
        self.0.get()
    }

    fn add(&self, spent: Duration) {
        self.0.set(self.0.get() + spent);
    }
}

fn unkept(why: Unread) -> io::Error {
    match why {
        Unread::Absent => io::Error::new(
            io::ErrorKind::NotFound,
            "no document is kept for this request",
        ),
        Unread::Later => io::Error::other("the kept document was retrieved after this run began"),
        Unread::Damaged => io::Error::new(
            io::ErrorKind::InvalidData,
            "the kept document fails its check",
        ),
        Unread::Unopened(why) => io::Error::new(
            why.kind(),
            format!("the kept document could not be read ({why})"),
        ),
    }
}

impl Transport for Rereading<'_> {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        let started = (self.now)();
        let answer = self.answer(request.url());
        self.reading
            .add((self.now)().saturating_duration_since(started));
        if answer.is_err() {
            self.not_kept += 1;
        }
        answer
    }
}

/// A clock that waits for nothing: waiting moves it on to the moment waited
/// for, so it keeps [`Clock`]'s contract and a pace over it holds no request
/// back.
struct Unwaiting(Mutex<Instant>);

impl Unwaiting {
    fn new() -> Self {
        Self(Mutex::new(Instant::now()))
    }
}

impl Clock for Unwaiting {
    fn now(&self) -> Instant {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait_until(&self, moment: Instant) {
        let mut now = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        *now = (*now).max(moment);
    }
}

#[cfg(test)]
mod tests {
    use super::Kind;

    #[test]
    fn a_url_is_the_kind_its_place_on_edgar_says() {
        for (url, kind) in [
            ("https://www.sec.gov/files/company_tickers.json", Kind::List),
            (
                "https://data.sec.gov/submissions/CIK0000000001.json",
                Kind::Submissions,
            ),
            (
                "https://data.sec.gov/submissions/CIK0000000001-submissions-001.json",
                Kind::Page,
            ),
            (
                "https://data.sec.gov/api/xbrl/companyfacts/CIK0000000001.json",
                Kind::CompanyFacts,
            ),
            (
                "https://data.sec.gov/api/xbrl/companyfacts/CIK1.json",
                Kind::Other,
            ),
            (
                "https://data.sec.gov/submissions/a/CIK0000000001.json",
                Kind::Other,
            ),
            (
                "https://data.sec.gov/files/company_tickers.json",
                Kind::Other,
            ),
            ("https://www.sec.gov/Archives/edgar/x.htm", Kind::Other),
        ] {
            assert_eq!(Kind::of(url), kind, "{url}");
        }
    }
}
