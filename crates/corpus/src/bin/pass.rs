//! Run a pass over the whole corpus, stop it, and carry it on.
//!
//! ```text
//! cargo run --release -p vfi-corpus --bin pass -- --new --new-store --settings preset --registry registry --store ../vfi-data/store --journal ../vfi-data/journal
//! ```
//!
//! and, to carry a stopped run on, the command it prints:
//!
//! ```text
//! cargo run --release -p vfi-corpus --bin pass -- --resume <number> --settings preset --registry registry --store ../vfi-data/store --journal ../vfi-data/journal
//! ```
//!
//! Only a person runs this. No test, gate, CI job or agent runs it against a
//! source: the tests below hand it a transport that opens nothing.
//!
//! It asks who is asking at a prompt, once per start, and takes the line typed
//! as the declaration EDGAR asks for (*invented:* `Example Person
//! person@example.invalid`). The line is sent on every request and put nowhere
//! else: not on screen, not in the journal, not in the store. No argument
//! carries it.
//!
//! The store and the journal are kept outside the repository, in a folder the
//! person makes beside it; the tool makes no folder. Pressing Enter stops the
//! pass after the filer it is on, and so does a second's worth of requests in a
//! row that brought no document. Either way nothing is removed, and the tool
//! prints the command that carries the run on.
//!
//! Why each of these is so, and what it costs, is
//! `docs/adr/what-runs-a-pass-over-the-whole-corpus.md`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::env;
use std::fmt;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use vfi_analyze::Settings;
use vfi_corpus::{Ended, Halt, Pass, Run, Unpassed, pass};
use vfi_fetch::funnel::{Calendar, SystemCalendar};
use vfi_fetch::ledger::{FilerKey, FilerLedger, Journal, Record, Step, Unkept, Verdict};
use vfi_fetch::{
    Cleared, Declaration, Egress, Https, MAX_REQUESTS_PER_SECOND, Pace, Response, Transport,
};
use vfi_store::LocalStore;

/// What a person types before the arguments, for the command printed to
/// carry a run on.
const COMMAND: &str = "cargo run --release -p vfi-corpus --bin pass --";

const USAGE: &str = "usage: pass (--new | --resume <number>) [--new-store] --settings preset \
                     --registry <path> --store <path> --journal <path>";

/// The record's own words for the prompt.
const PROMPT: &str = "The SEC asks every program to say who is asking. \
                      Type your name and an email address, then press Enter:";

/// The one answer that is a document. Every other status, and no answer at
/// all, counts toward the stop.
const DOCUMENT: u16 = 200;

/// The record: a progress line "at most every half minute and at each step's
/// end".
const BETWEEN_LINES: Duration = Duration::from_secs(30);

fn main() -> ExitCode {
    let (mut out, mut err) = (io::stdout(), io::stderr());
    run(
        env::args().skip(1),
        Around {
            typed: io::stdin(),
            out: &mut out,
            err: &mut err,
            calendar: SystemCalendar,
            now: &Instant::now,
            stop: Arc::new(AtomicBool::new(false)),
        },
        Https::new,
    )
}

/// What the tool reads of the machine around it besides its arguments, handed
/// in so that a test can hand its own.
struct Around<'a, R, C> {
    /// The terminal: the declaration's line, then the lines that stop a pass.
    typed: R,
    out: &'a mut dyn Write,
    err: &'a mut dyn Write,
    /// The run's number on `--new`, and every date the pass records.
    calendar: C,
    /// The progress line's clock.
    now: &'a dyn Fn() -> Instant,
    /// Set when a line is typed once the declaration has been read.
    stop: Arc<AtomicBool>,
}

fn run<T, R, C>(
    given: impl IntoIterator<Item = String>,
    around: Around<'_, R, C>,
    transport: impl FnOnce() -> io::Result<T>,
) -> ExitCode
where
    T: Transport,
    R: Read + Send + 'static,
    C: Calendar + 'static,
{
    let Around {
        typed,
        out,
        err,
        calendar,
        now,
        stop,
    } = around;

    let asked = match read_arguments(given) {
        Ok(asked) => asked,
        Err(why) => {
            let _ = writeln!(err, "pass: {why}");
            let _ = writeln!(err, "{USAGE}");
            return ExitCode::from(2);
        }
    };
    let placed = match repository().and_then(|repository| placed(&asked, &repository)) {
        Ok(placed) => placed,
        Err(why) => return refused(err, &why),
    };

    let mut typed = BufReader::new(typed);
    let declaration = match declared(&mut typed, err) {
        Ok(declaration) => declaration,
        Err(why) => return refused(err, &why),
    };

    let journal = match Journal::at(&placed.journal) {
        Ok(journal) => journal,
        Err(why) => {
            let why = format!(
                "the journal at {} was not opened: {why}",
                shown(&asked.journal)
            );
            return refused(err, &why);
        }
    };
    let _lock = match locked(&placed.journal) {
        Ok(lock) => lock,
        Err(why) => return refused(err, &why),
    };
    let opened = match asked.new_store {
        true => LocalStore::create(&placed.store),
        false => LocalStore::open(&placed.store),
    };
    let mut store = match opened {
        Ok(store) => store,
        Err(why) => {
            let why = format!("the store at {} was not opened: {why}", shown(&asked.store));
            return refused(err, &why);
        }
    };
    let transport = match transport() {
        Ok(transport) => transport,
        Err(why) => return refused(err, &format!("no transport to send through, because {why}")),
    };

    let number = match asked.run {
        Asking::New => match number_at(calendar.now()) {
            Ok(number) => number,
            Err(why) => return refused(err, &why),
        },
        Asking::Resume(number) => number,
    };
    let run = Run {
        pass: Pass::new(number),
        resumes: asked.run != Asking::New,
    };

    let tally = Rc::new(RefCell::new(Tally::default()));
    let mut edgar = Egress::new(
        Counting {
            transport,
            tally: Rc::clone(&tally),
        },
        declaration,
        Pace::system(),
    );

    let _ = writeln!(
        out,
        "pass {number} · {}. Press Enter to stop it after the filer it is on.",
        match run.resumes {
            true => "carrying the run on",
            false => "a new run",
        }
    );
    let listening = Arc::clone(&stop);
    thread::spawn(move || listen(typed, &listening));

    let started = now();
    let mut watched = Watched {
        ledger: journal,
        pass: run.pass,
        judged: RefCell::new(BTreeMap::new()),
        at: None,
        started,
        last_line: started,
        now,
        tally: Rc::clone(&tally),
        out,
    };
    let stopping =
        || stop.load(Ordering::Relaxed) || tally.borrow().in_a_row >= MAX_REQUESTS_PER_SECOND;

    let ended = pass(
        &mut edgar,
        &mut watched,
        &mut store,
        &asked.registry,
        &Settings::preset(),
        run,
        calendar,
        stopping,
        |_, _| {},
    );

    let tally = tally.borrow();
    match ended {
        Ok(Ended::Complete { run }) => {
            watched.line(true);
            completed(watched.out, run);
            ExitCode::SUCCESS
        }
        Ok(Ended::Stopped { run, by }) => {
            let missed = tally.in_a_row >= MAX_REQUESTS_PER_SECOND;
            let _ = writeln!(watched.out, "{}", stopped(&asked, run, &by, &tally));
            match (by, missed) {
                (Halt::Asked, false) => ExitCode::SUCCESS,
                _ => ExitCode::FAILURE,
            }
        }
        Err(why) => {
            let _ = writeln!(err, "{}", unpassed(&asked, number, &why));
            ExitCode::FAILURE
        }
    }
}

/// What a pass that completed prints.
fn completed(out: &mut dyn Write, run: Run) {
    let _ = writeln!(out, "pass {} completed.", run.pass.as_number());
}

/// What a pass that stopped prints: the run, why, that nothing was removed,
/// and the command that carries it on.
fn stopped(asked: &Asked, run: Run, by: &Halt, tally: &Tally) -> String {
    let number = run.pass.as_number();
    let why = match (by, &tally.last) {
        (Halt::Asked, Some(last)) if tally.in_a_row >= MAX_REQUESTS_PER_SECOND => format!(
            "{} requests in a row brought no document. The last: {last}",
            tally.in_a_row
        ),
        (Halt::Asked, _) => "a line was typed, so it stopped between two filers".to_owned(),
        (Halt::Unwritten(why), _) => why.to_string(),
        (Halt::Unread(why), _) => why.to_string(),
    };
    format!(
        "pass {number} stopped: {why}. Nothing was removed. To carry on later:\n  {}",
        onward(asked, number)
    )
}

/// What a pass that did not run, or could not go on, prints.
fn unpassed(asked: &Asked, number: u64, why: &Unpassed) -> String {
    match why {
        Unpassed::Unresumable { .. } => format!(
            "{why}. Nothing was sent or written. Start a new pass instead:\n  {}",
            command(asked, "--new")
        ),
        _ => format!("pass {number} ended without completing: {why}"),
    }
}

/// The command that carries run `number` on: the same arguments, with
/// `--resume <number>` in place of `--new` and without `--new-store`.
fn onward(asked: &Asked, number: u64) -> String {
    command(asked, &format!("--resume {number}"))
}

fn command(asked: &Asked, run: &str) -> String {
    format!(
        "{COMMAND} {run} --settings preset --registry {} --store {} --journal {}",
        quoted(&asked.registry),
        quoted(&asked.store),
        quoted(&asked.journal)
    )
}

/// A path as a shell reads it back: as it is where every character is one a
/// shell leaves alone, and in single quotes otherwise.
fn quoted(path: &Path) -> String {
    let text = path.to_string_lossy();
    let plain = |c: char| c.is_ascii_alphanumeric() || "/._-+,:@%=".contains(c);
    match !text.is_empty() && text.chars().all(plain) {
        true => text.into_owned(),
        false => format!("'{}'", text.replace('\'', r"'\''")),
    }
}

fn shown(path: &Path) -> String {
    path.display().to_string()
}

fn refused(err: &mut dyn Write, why: &str) -> ExitCode {
    let _ = writeln!(err, "pass: {why}");
    ExitCode::FAILURE
}

/// What the person asked for, every part of it named: none has a default.
#[derive(Debug, Eq, PartialEq)]
struct Asked {
    store: PathBuf,
    new_store: bool,
    journal: PathBuf,
    registry: PathBuf,
    settings: Premises,
    run: Asking,
}

/// The settings a pass runs under. The preset is the one value accepted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Premises {
    Preset,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Asking {
    New,
    Resume(u64),
}

/// The arguments, read by hand.
///
/// No value given is printed back in a refusal, so a declaration typed as an
/// argument by habit is not shown either.
fn read_arguments(given: impl IntoIterator<Item = String>) -> Result<Asked, String> {
    let mut given = given.into_iter();
    let (mut store, mut journal, mut registry) = (None, None, None);
    let (mut settings, mut new, mut resume, mut new_store) = (None, None, None, None);

    while let Some(argument) = given.next() {
        match argument.as_str() {
            "--store" => once(&mut store, "--store", value(&mut given, "--store")?)?,
            "--journal" => once(&mut journal, "--journal", value(&mut given, "--journal")?)?,
            "--registry" => once(
                &mut registry,
                "--registry",
                value(&mut given, "--registry")?,
            )?,
            "--settings" => {
                let premises = match value(&mut given, "--settings")?.as_str() {
                    "preset" => Premises::Preset,
                    _ => {
                        return Err("--settings takes `preset`, the one value accepted".to_owned());
                    }
                };
                once(&mut settings, "--settings", premises)?;
            }
            "--new" => once(&mut new, "--new", ())?,
            "--resume" => {
                let number = value(&mut given, "--resume")?
                    .parse::<u64>()
                    .map_err(|_| "--resume takes the run's number, a whole number".to_owned())?;
                once(&mut resume, "--resume", number)?;
            }
            "--new-store" => once(&mut new_store, "--new-store", ())?,
            _ => {
                return Err(
                    "an argument this tool does not know was given. The declaration is typed \
                     at the prompt, never given as an argument"
                        .to_owned(),
                );
            }
        }
    }

    let run = match (new, resume) {
        (Some(()), Some(_)) => {
            return Err("--new and --resume were both given, and a run is one or the other".into());
        }
        (Some(()), None) => Some(Asking::New),
        (None, Some(number)) => Some(Asking::Resume(number)),
        (None, None) => None,
    };
    if matches!(run, Some(Asking::Resume(_))) && new_store.is_some() {
        return Err(
            "--new-store was given with --resume, and a run is carried on in the store \
                    it was writing"
                .into(),
        );
    }

    let missing: Vec<&str> = [
        (settings.is_none(), "--settings preset"),
        (registry.is_none(), "--registry <path>"),
        (store.is_none(), "--store <path>"),
        (journal.is_none(), "--journal <path>"),
        (run.is_none(), "one of --new and --resume <number>"),
    ]
    .into_iter()
    .filter_map(|(absent, what)| absent.then_some(what))
    .collect();
    match (store, journal, registry, settings, run) {
        (Some(store), Some(journal), Some(registry), Some(settings), Some(run)) => Ok(Asked {
            store: PathBuf::from(store),
            new_store: new_store.is_some(),
            journal: PathBuf::from(journal),
            registry: PathBuf::from(registry),
            settings,
            run,
        }),
        _ => Err(format!(
            "missing, and none has a default: {}",
            missing.join(", ")
        )),
    }
}

fn value(given: &mut impl Iterator<Item = String>, after: &str) -> Result<String, String> {
    match given.next() {
        Some(value) if !value.starts_with("--") => Ok(value),
        _ => Err(format!("{after} wants a value after it")),
    }
}

fn once<V>(held: &mut Option<V>, what: &str, value: V) -> Result<(), String> {
    match held.replace(value) {
        Some(_) => Err(format!("{what} was given twice")),
        None => Ok(()),
    }
}

/// The repository this tool was built from, as the operating system resolves
/// it.
fn repository() -> Result<PathBuf, String> {
    let built = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    fs::canonicalize(&built).map_err(|why| {
        format!(
            "the repository this tool was built from is not at {} ({why}), so no path can be \
             checked against it",
            built.display()
        )
    })
}

/// Where the store and the journal really are, once each is shown to be a
/// place they may be.
struct Placed {
    store: PathBuf,
    journal: PathBuf,
}

/// The checks that need nothing made or opened: each path's folder is there
/// and outside `repository`, the two paths differ, a resume's journal is
/// there, and a store is where the arguments say one is or is not.
fn placed(asked: &Asked, repository: &Path) -> Result<Placed, String> {
    let store = resolved("store", &asked.store)?;
    let journal = resolved("journal", &asked.journal)?;

    for (what, real, given) in [
        ("store", &store, &asked.store),
        ("journal", &journal, &asked.journal),
    ] {
        if real.starts_with(repository) {
            return Err(format!(
                "the {what} at {} is inside the repository at {}. It is kept outside it, in a \
                 folder beside it",
                shown(given),
                repository.display()
            ));
        }
    }
    if store == journal {
        return Err("the store and the journal were given one path, and each needs its own".into());
    }

    if let Asking::Resume(_) = asked.run
        && !journal.is_file()
    {
        return Err(format!(
            "no journal is at {}, and a resume carries on from the journal its run kept",
            shown(&asked.journal)
        ));
    }
    let something = fs::symlink_metadata(&store).is_ok();
    match (asked.new_store, something) {
        (true, true) => Err(format!(
            "something is already at {}, and --new-store makes a store where nothing is",
            shown(&asked.store)
        )),
        (false, false) => Err(format!(
            "no store is at {}. --new-store makes one",
            shown(&asked.store)
        )),
        _ => Ok(Placed { store, journal }),
    }
}

/// `path` with its folder resolved to its real place, and the file itself
/// where it is a link.
fn resolved(what: &str, path: &Path) -> Result<PathBuf, String> {
    let Some(name) = path.file_name() else {
        return Err(format!("the {what} path {} names no file", shown(path)));
    };
    let folder = match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    let real = fs::canonicalize(folder).map_err(|why| {
        format!(
            "the {what}'s folder, {}, is not there ({why}). The tool makes no folder",
            shown(folder)
        )
    })?;
    let full = real.join(name);
    match fs::symlink_metadata(&full) {
        Ok(found) if found.file_type().is_symlink() => fs::canonicalize(&full)
            .map_err(|why| format!("the {what} at {} is a link to nothing ({why})", shown(path))),
        _ => Ok(full),
    }
}

/// One line from the terminal, without its ending, as the declaration.
fn declared(typed: &mut impl BufRead, err: &mut dyn Write) -> Result<Declaration, String> {
    let _ = write!(err, "{PROMPT} ");
    let _ = err.flush();

    let mut line = String::new();
    match typed.read_line(&mut line) {
        Ok(0) => {
            let _ = writeln!(err);
            return Err(
                "no declaration was typed: the input ended before a line, and EDGAR's \
                        declaration has no default"
                    .into(),
            );
        }
        Ok(_) => {}
        Err(why) => return Err(format!("the declaration could not be read ({why})")),
    }
    let line = line.strip_suffix('\n').unwrap_or(&line);
    let line = line.strip_suffix('\r').unwrap_or(line);
    Declaration::new(line).map_err(|why| format!("the declaration was refused: {why}"))
}

/// The lock that keeps one tool to a journal, held as long as the file it
/// returns is.
fn locked(journal: &Path) -> Result<File, String> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(journal)
        .map_err(|why| {
            format!(
                "the journal at {} could not be locked ({why})",
                shown(journal)
            )
        })?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(format!(
            "the journal at {} is locked: another start of this tool holds it. Nothing was sent",
            shown(journal)
        )),
        Err(TryLockError::Error(why)) => Err(format!(
            "the journal at {} could not be locked ({why})",
            shown(journal)
        )),
    }
}

/// The run's number on `--new`: the start of the run in seconds since the
/// epoch, as the corpus record recommends.
fn number_at(moment: SystemTime) -> Result<u64, String> {
    moment
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_secs())
        .map_err(|_| "the machine's clock reads before 1970, so a run cannot be numbered".into())
}

/// Sets `stop` at the first line typed. The end of input sets nothing.
fn listen(mut typed: impl BufRead, stop: &AtomicBool) {
    let mut line = Vec::new();
    if let Ok(read) = typed.read_until(b'\n', &mut line)
        && read > 0
        && line.ends_with(b"\n")
    {
        stop.store(true, Ordering::Relaxed);
    }
}

/// What the requests sent in this call came to.
#[derive(Default)]
struct Tally {
    sent: u64,
    /// The requests in a row that brought no document.
    in_a_row: u32,
    last: Option<Last>,
}

/// The last request sent, and the status it was answered with, if any.
struct Last {
    url: String,
    answered: Option<u16>,
}

impl fmt::Display for Last {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.answered {
            Some(status) => write!(out, "{} answered {status}", self.url),
            None => write!(
                out,
                "{} brought no answer, and the journal keeps why",
                self.url
            ),
        }
    }
}

/// The transport `Egress` is handed: every request goes through to the one it
/// wraps, and only the status and whether an answer came are read.
struct Counting<T> {
    transport: T,
    tally: Rc<RefCell<Tally>>,
}

impl<T: Transport> Transport for Counting<T> {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        let url = request.url().to_owned();
        let answer = self.transport.send(request);

        let mut tally = self.tally.borrow_mut();
        tally.sent += 1;
        let answered = answer.as_ref().ok().map(|response| response.status);
        tally.in_a_row = match answered {
            Some(DOCUMENT) => 0,
            _ => tally.in_a_row.saturating_add(1),
        };
        tally.last = Some(Last { url, answered });
        answer
    }
}

/// What one verdict says of its filer.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Kind {
    GoesOn,
    LeftOut,
    NotJudged,
}

impl Kind {
    fn of(verdict: &Verdict) -> Self {
        match verdict {
            Verdict::Admitted(_) => Kind::GoesOn,
            Verdict::Rejected(_) => Kind::LeftOut,
            Verdict::Unjudged(_) => Kind::NotJudged,
        }
    }
}

/// The ledger `pass` is handed: every record goes through to the journal, and
/// each step's verdicts of this run are counted by kind, the latest for each
/// filer.
///
/// What the journal answers is counted too, so a resumed call counts the
/// verdicts the run recorded before it: `pass` reads back every filer it hands
/// a step before the step starts.
struct Watched<'a, L> {
    ledger: L,
    pass: Pass,
    judged: RefCell<BTreeMap<Step, BTreeMap<FilerKey, Kind>>>,
    /// The latest step of the funnel this call recorded a verdict at.
    at: Option<Step>,
    started: Instant,
    last_line: Instant,
    now: &'a dyn Fn() -> Instant,
    tally: Rc<RefCell<Tally>>,
    out: &'a mut dyn Write,
}

impl<L> Watched<'_, L> {
    /// The progress line for the step this call is at. `ended` marks the
    /// line printed at that step's end.
    fn line(&mut self, ended: bool) {
        let Some(step) = self.at else {
            return;
        };
        let now = (self.now)();
        self.last_line = now;

        let judged = self.judged.borrow();
        let count = |step: Step| {
            let kinds = judged.get(&step);
            let of = |kind| kinds.map_or(0, |kinds| kinds.values().filter(|k| **k == kind).count());
            (
                kinds.map_or(0, BTreeMap::len),
                of(Kind::GoesOn),
                of(Kind::LeftOut),
                of(Kind::NotJudged),
            )
        };
        let (all, goes_on, left_out, not_judged) = count(step);
        let of = match step {
            Step::Seed => "the list".to_owned(),
            Step::Metadata => grouped(count(Step::Seed).1),
            Step::History => grouped(count(Step::Metadata).1),
            _ => grouped(count(Step::History).1),
        };
        let tally = self.tally.borrow();
        let in_a_row = match tally.in_a_row {
            0 => "none refused in a row".to_owned(),
            n => format!("{n} refused in a row"),
        };

        let _ = writeln!(
            self.out,
            "pass {} · {}{}: {} of {of} judged ({} go on, {} left out, {} not judged) · {} \
             requests, {in_a_row} · {}",
            self.pass.as_number(),
            named(step),
            if ended { " ended" } else { "" },
            grouped(all),
            grouped(goes_on),
            grouped(left_out),
            grouped(not_judged),
            grouped(tally.sent),
            lasted(now.saturating_duration_since(self.started)),
        );
        let _ = self.out.flush();
    }
}

impl<L: FilerLedger> FilerLedger for Watched<'_, L> {
    fn record(&mut self, verdict: Record) -> Result<(), Unkept> {
        let step = verdict.step();
        let filer = verdict.filer().key().clone();
        let kind = Kind::of(verdict.verdict());

        // `stored` verdicts fall inside the facts step and after it, and are
        // not a step of the funnel's own.
        if step != Step::Stored && self.at.is_none_or(|at| step > at) {
            if self.at.is_some() {
                self.line(true);
            }
            self.at = Some(step);
        }

        self.ledger.record(verdict)?;
        self.judged
            .get_mut()
            .entry(step)
            .or_default()
            .insert(filer, kind);

        if (self.now)().saturating_duration_since(self.last_line) >= BETWEEN_LINES {
            self.line(false);
        }
        Ok(())
    }

    fn verdicts(&self, filer: &FilerKey) -> Result<Vec<Record>, Unkept> {
        let verdicts = self.ledger.verdicts(filer)?;
        let mut judged = self.judged.borrow_mut();
        for record in verdicts
            .iter()
            .filter(|record| record.when().pass() == self.pass)
        {
            judged
                .entry(record.step())
                .or_default()
                .insert(record.filer().key().clone(), Kind::of(record.verdict()));
        }
        Ok(verdicts)
    }
}

fn named(step: Step) -> &'static str {
    match step {
        Step::Seed => "seed",
        Step::Metadata => "gate",
        Step::History => "history",
        Step::Facts => "facts",
        Step::Stored => "stored",
    }
}

/// `count` with its thousands set apart by commas.
fn grouped(count: impl fmt::Display) -> String {
    let digits = count.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

fn lasted(since: Duration) -> String {
    let seconds = since.as_secs();
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    match (hours, minutes) {
        (0, 0) => format!("{seconds} s"),
        (0, _) => format!("{minutes} min {seconds} s"),
        _ => format!("{hours} h {minutes} min {seconds} s"),
    }
}

/// Every filer, ticker, filing, fact and declaration here is invented, as the
/// corpus tests' own are, and no transport here reaches a network: each answers
/// out of a table and opens nothing. Each test keeps its store, its journal and
/// a copy of the registry in a directory of its own under the system's
/// temporary directory, outside the repository.
#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::io::{self, Cursor};
    use std::path::{Path, PathBuf};
    use std::process::ExitCode;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use std::{env, fs, process};

    use vfi_corpus::{Halt, Pass, Run, Unpassed};
    use vfi_fetch::funnel::Calendar;
    use vfi_fetch::ledger::Unkept;
    use vfi_fetch::{Cleared, DECLARATION_HEADER, MAX_REQUESTS_PER_SECOND, Response, Transport};
    use vfi_store::{LocalStore, Reads, Unread, Unwritten};

    use super::{
        Around, Asked, Asking, Premises, Tally, grouped, lasted, listen, locked, number_at,
        read_arguments, run, stopped, unpassed,
    };

    /// An invented declaration, under `example.invalid`.
    const DECLARED: &str = "Example Person person@example.invalid";

    /// An invented moment, 2030-03-04T00:00:00Z, in seconds since the epoch.
    const AT: u64 = 1_898_812_800;

    /// The misses in a row that stop a pass, as a count of filers.
    const LIMIT: usize = MAX_REQUESTS_PER_SECOND as usize;

    const MAP: &str = "https://www.sec.gov/files/company_tickers.json";

    /// The `n`th invented filer's key.
    fn filer(n: usize) -> u64 {
        9_999_999_900 + n as u64
    }

    fn submissions_url(cik: u64) -> String {
        format!("https://data.sec.gov/submissions/CIK{cik:010}.json")
    }

    fn facts_url(cik: u64) -> String {
        format!("https://data.sec.gov/api/xbrl/companyfacts/CIK{cik:010}.json")
    }

    /// How an invented filer's metadata request is answered.
    #[derive(Clone, Copy)]
    enum Behaves {
        /// Admitted at every step, its facts those of two invented years.
        Admitted,
        /// Files its annual report as a foreign private issuer, so the gate
        /// leaves it out.
        Foreign,
        /// Answered with this status, which is not a document.
        Refused(u16),
        /// Not reached.
        Down,
    }

    #[derive(Clone)]
    enum Answer {
        Status(u16, String),
        Down,
    }

    struct Seen {
        url: String,
        declared: Option<String>,
    }

    /// A pass's world: answers, what was sent, a driven clock, the stop flag,
    /// and the directory the data and the registry copy are kept in.
    struct Case {
        dir: PathBuf,
        answers: Rc<RefCell<BTreeMap<String, Answer>>>,
        seen: Rc<RefCell<Vec<Seen>>>,
        clock: Rc<Cell<Instant>>,
        tick: Duration,
        stop: Arc<AtomicBool>,
        stop_once: Rc<RefCell<Option<String>>>,
    }

    impl Drop for Case {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    impl Case {
        /// The invented filers `filers`, in the map's order, the first of them
        /// assigned a kind by the registry copy.
        fn new(test: &str, filers: &[(u64, Behaves)]) -> Self {
            let dir = env::temp_dir()
                .join("vfi-pass")
                .join(format!("{}-{test}", process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(dir.join("data")).expect("the test's own directory can be made");
            copy(&committed(), &dir.join("registry"));
            if let Some((first, _)) = filers.first() {
                kind(&dir.join("registry"), *first);
            }

            let case = Self {
                dir,
                answers: Rc::default(),
                seen: Rc::default(),
                clock: Rc::new(Cell::new(Instant::now())),
                tick: Duration::ZERO,
                stop: Arc::new(AtomicBool::new(false)),
                stop_once: Rc::default(),
            };
            case.answer(MAP, Answer::Status(200, map(filers)));
            for (cik, behaves) in filers {
                case.behaves(*cik, *behaves);
            }
            case
        }

        fn answer(&self, url: &str, answer: Answer) {
            self.answers.borrow_mut().insert(url.to_owned(), answer);
        }

        fn behaves(&self, cik: u64, behaves: Behaves) {
            let metadata = match behaves {
                Behaves::Admitted => Answer::Status(200, submissions(cik, "10-K")),
                Behaves::Foreign => Answer::Status(200, submissions(cik, "20-F")),
                Behaves::Refused(status) => Answer::Status(status, String::new()),
                Behaves::Down => Answer::Down,
            };
            self.answer(&submissions_url(cik), metadata);
            self.answer(&facts_url(cik), Answer::Status(200, facts(cik)));
        }

        fn data(&self, name: &str) -> PathBuf {
            self.dir.join("data").join(name)
        }

        fn store(&self) -> PathBuf {
            self.data("store")
        }

        fn journal(&self) -> PathBuf {
            self.data("journal")
        }

        fn registry(&self) -> PathBuf {
            self.dir.join("registry")
        }

        /// `head`, then every other argument, naming this case's paths.
        fn full(&self, head: &[&str]) -> Vec<String> {
            let mut given: Vec<String> = head.iter().map(|word| (*word).to_owned()).collect();
            for word in [
                "--settings".into(),
                "preset".into(),
                "--registry".into(),
                text(&self.registry()),
                "--store".into(),
                text(&self.store()),
                "--journal".into(),
                text(&self.journal()),
            ] {
                given.push(word);
            }
            given
        }

        /// One start of the tool, `typed` at its terminal, at the moment `at`.
        fn start(&self, given: Vec<String>, typed: &str, at: u64) -> Started {
            let before = self.seen.borrow().len();
            self.stop.store(false, Ordering::Relaxed);
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let clock = Rc::clone(&self.clock);
            let now = move || clock.get();

            let code = run(
                given,
                Around {
                    typed: Cursor::new(typed.as_bytes().to_vec()),
                    out: &mut out,
                    err: &mut err,
                    calendar: Fixed(UNIX_EPOCH + Duration::from_secs(at)),
                    now: &now,
                    stop: Arc::clone(&self.stop),
                },
                || {
                    Ok(Stand {
                        answers: Rc::clone(&self.answers),
                        seen: Rc::clone(&self.seen),
                        clock: Rc::clone(&self.clock),
                        tick: self.tick,
                        stop: Arc::clone(&self.stop),
                        stop_once: Rc::clone(&self.stop_once),
                    })
                },
            );

            *self.stop_once.borrow_mut() = None;
            Started {
                code,
                out: String::from_utf8(out).expect("the tool prints text"),
                err: String::from_utf8(err).expect("the tool prints text"),
                sent: self.seen.borrow()[before..]
                    .iter()
                    .map(|seen| seen.url.clone())
                    .collect(),
            }
        }

        /// The flag is set once `url` has been sent, as a typed line would set
        /// it.
        fn stop_once_sent(&self, url: String) {
            *self.stop_once.borrow_mut() = Some(url);
        }

        /// The filers the store at this case's path holds.
        fn held(&self) -> Vec<String> {
            LocalStore::open(&self.store())
                .expect("the store opens")
                .held()
                .expect("the store reads")
                .iter()
                .map(|held| held.cik().to_owned())
                .collect()
        }

        /// Neither the store nor the journal is at its path.
        fn nothing_made(&self) -> bool {
            !self.store().exists() && !self.journal().exists()
        }
    }

    struct Started {
        code: ExitCode,
        out: String,
        err: String,
        sent: Vec<String>,
    }

    impl Started {
        fn said(&self) -> String {
            format!("{}{}", self.out, self.err)
        }
    }

    /// A transport that answers out of the case's table and opens nothing.
    struct Stand {
        answers: Rc<RefCell<BTreeMap<String, Answer>>>,
        seen: Rc<RefCell<Vec<Seen>>>,
        clock: Rc<Cell<Instant>>,
        tick: Duration,
        stop: Arc<AtomicBool>,
        stop_once: Rc<RefCell<Option<String>>>,
    }

    impl Transport for Stand {
        fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
            let url = request.url().to_owned();
            let declared = request
                .headers()
                .iter()
                .find(|(name, _)| *name == DECLARATION_HEADER)
                .map(|(_, value)| (*value).to_owned());
            self.seen.borrow_mut().push(Seen {
                url: url.clone(),
                declared,
            });
            self.clock.set(self.clock.get() + self.tick);
            if self.stop_once.borrow().as_deref() == Some(url.as_str()) {
                self.stop.store(true, Ordering::Relaxed);
            }

            let answer = self.answers.borrow().get(&url).cloned();
            match answer.unwrap_or_else(|| panic!("{url}: this case says nothing about it")) {
                Answer::Status(status, body) => Ok(Response {
                    status,
                    body: body.into_bytes(),
                }),
                Answer::Down => Err(io::Error::other("the stand-in wire is down")),
            }
        }
    }

    /// A calendar standing at one moment.
    #[derive(Clone, Copy)]
    struct Fixed(SystemTime);

    impl Calendar for Fixed {
        fn now(&self) -> SystemTime {
            self.0
        }
    }

    fn text(path: &Path) -> String {
        path.to_str().expect("a test's path is text").to_owned()
    }

    fn committed() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registry")
    }

    fn repository() -> PathBuf {
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .expect("the repository is there")
    }

    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).expect("the copy can be made");
        for entry in fs::read_dir(from).expect("the registry can be read") {
            let entry = entry.expect("an entry of the registry can be read");
            let there = to.join(entry.file_name());
            if entry.path().is_dir() {
                copy(&entry.path(), &there);
            } else {
                fs::copy(entry.path(), &there).expect("a file of the registry can be copied");
            }
        }
    }

    /// The registry copy at `root` assigns invented filer `cik` a kind.
    fn kind(root: &Path, cik: u64) {
        fs::write(
            root.join("filers").join(format!("{cik:010}.toml")),
            format!("# An invented filer.\n\ncik = \"{cik:010}\"\nkind = \"operating\"\n"),
        )
        .expect("the copy takes a file");
    }

    fn map(filers: &[(u64, Behaves)]) -> String {
        let rows: Vec<String> = filers
            .iter()
            .enumerate()
            .map(|(at, (cik, _))| {
                let ticker = char::from(b'A' + u8::try_from(at).expect("a few filers"));
                format!(r#""{at}":{{"cik_str":{cik},"ticker":"EXH{ticker}","title":"Invented filer {cik}"}}"#)
            })
            .collect();
        format!("{{{}}}", rows.join(","))
    }

    /// The invented filings: the 10-K or 20-F for 2028 and for 2029.
    const FILINGS: [(&str, &str, &str); 2] = [
        ("0009999999-30-000001", "2030-02-15", "2029"),
        ("0009999999-29-000001", "2029-02-15", "2028"),
    ];

    fn submissions(cik: u64, form: &str) -> String {
        let column = |each: &dyn Fn(&(&str, &str, &str)) -> String| {
            FILINGS
                .iter()
                .map(|filing| format!("\"{}\"", each(filing)))
                .collect::<Vec<_>>()
                .join(",")
        };
        format!(
            r#"{{"cik":"{cik:010}","entityType":"operating","filings":{{"recent":{{"accessionNumber":[{}],"filingDate":[{}],"reportDate":[{}],"form":[{}],"primaryDocument":[{}]}},"files":[]}}}}"#,
            column(&|(accession, _, _)| (*accession).to_owned()),
            column(&|(_, filed, _)| (*filed).to_owned()),
            column(&|(_, _, year)| format!("{year}-12-31")),
            column(&|_| form.to_owned()),
            column(&|(accession, _, _)| format!("{accession}.htm")),
        )
    }

    /// Each invented year's facts: taxonomy, tag, unit, whether over the year
    /// or at its end, and the amount.
    const REPORTED: &[(&str, &str, &str, bool, &str)] = &[
        ("us-gaap", "Revenues", "USD", true, "1000000"),
        ("us-gaap", "NetIncomeLoss", "USD", true, "120000"),
        (
            "us-gaap",
            "EarningsPerShareDiluted",
            "USD/shares",
            true,
            "1.2",
        ),
        (
            "us-gaap",
            "WeightedAverageNumberOfDilutedSharesOutstanding",
            "shares",
            true,
            "100000",
        ),
        (
            "us-gaap",
            "NetCashProvidedByUsedInOperatingActivities",
            "USD",
            true,
            "150000",
        ),
        (
            "us-gaap",
            "PaymentsToAcquirePropertyPlantAndEquipment",
            "USD",
            true,
            "40000",
        ),
        ("us-gaap", "Assets", "USD", false, "2000000"),
        ("us-gaap", "Liabilities", "USD", false, "800000"),
        ("us-gaap", "StockholdersEquity", "USD", false, "1200000"),
        (
            "dei",
            "EntityCommonStockSharesOutstanding",
            "shares",
            false,
            "100000",
        ),
    ];

    fn facts(cik: u64) -> String {
        let mut nested: BTreeMap<&str, BTreeMap<&str, Vec<String>>> = BTreeMap::new();
        for &(taxonomy, tag, _, over_the_year, value) in REPORTED {
            for (accession, filed, year) in FILINGS {
                let end = match taxonomy {
                    "dei" => filed.to_owned(),
                    _ => format!("{year}-12-31"),
                };
                let start = match over_the_year {
                    true => format!(r#""start":"{year}-01-01","#),
                    false => String::new(),
                };
                nested.entry(taxonomy).or_default().entry(tag).or_default().push(format!(
                    r#"{{{start}"end":"{end}","val":{value},"accn":"{accession}","form":"10-K","filed":"{filed}"}}"#
                ));
            }
        }
        let unit_of = |tag: &str| {
            REPORTED
                .iter()
                .find(|reported| reported.1 == tag)
                .map(|reported| reported.2)
                .expect("every tag has its unit")
        };
        let taxonomies: Vec<String> = nested
            .iter()
            .map(|(taxonomy, tags)| {
                let tags: Vec<String> = tags
                    .iter()
                    .map(|(tag, facts)| {
                        format!(
                            r#""{tag}":{{"label":"{tag}","units":{{"{}":[{}]}}}}"#,
                            unit_of(tag),
                            facts.join(",")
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

    /// `n` invented filers, each behaving as `behaves` says of its place.
    fn filers(n: usize, behaves: impl Fn(usize) -> Behaves) -> Vec<(u64, Behaves)> {
        (1..=n).map(|at| (filer(at), behaves(at))).collect()
    }

    /// `given` without `flag` and, where it takes one, its value.
    fn without(given: &[String], flag: &str) -> Vec<String> {
        let mut kept = Vec::new();
        let mut given = given.iter();
        while let Some(word) = given.next() {
            if word == flag {
                if !matches!(flag, "--new" | "--new-store") {
                    given.next();
                }
                continue;
            }
            kept.push(word.clone());
        }
        kept
    }

    /// The words a shell reads out of `line`, single quotes and all.
    fn words(line: &str) -> Vec<String> {
        let mut words = Vec::new();
        let (mut word, mut quoted, mut any) = (String::new(), false, false);
        for c in line.chars() {
            match c {
                '\'' => {
                    quoted = !quoted;
                    any = true;
                }
                ' ' if !quoted => {
                    if any {
                        words.push(std::mem::take(&mut word));
                    }
                    any = false;
                }
                '\\' if !quoted => {}
                _ => {
                    word.push(c);
                    any = true;
                }
            }
        }
        if any {
            words.push(word);
        }
        words
    }

    /// The command printed to carry a run on, read back through the tool's own
    /// argument reader.
    fn read_back(said: &str) -> Asked {
        let line = said
            .lines()
            .skip_while(|line| !line.ends_with("To carry on later:"))
            .nth(1)
            .expect("the command follows");
        let words = words(line.trim());
        let after = words
            .iter()
            .position(|word| word == "--")
            .expect("the command hands its arguments after --");
        assert_eq!(
            words[..after].join(" "),
            "cargo run --release -p vfi-corpus --bin pass"
        );
        read_arguments(words[after + 1..].to_vec()).expect("the command reads back")
    }

    fn typed() -> String {
        format!("{DECLARED}\n")
    }

    #[test]
    fn each_of_the_six_missing_is_refused_by_name_before_anything() {
        let case = Case::new("six", &filers(1, |_| Behaves::Admitted));
        let full = case.full(&["--new", "--new-store"]);

        for (flag, named) in [
            ("--settings", "--settings"),
            ("--registry", "--registry"),
            ("--store", "--store"),
            ("--journal", "--journal"),
            ("--new", "--new"),
        ] {
            let started = case.start(without(&full, flag), &typed(), AT);
            assert_eq!(started.code, ExitCode::from(2), "{flag}");
            assert!(started.err.contains("missing"), "{}", started.err);
            assert!(started.err.contains(named), "{}", started.err);
            assert!(started.sent.is_empty(), "{flag}");
            assert!(case.nothing_made(), "{flag}");
        }

        let started = case.start(full, "", AT);
        assert_eq!(started.code, ExitCode::FAILURE);
        assert!(
            started.err.contains("no declaration was typed"),
            "{}",
            started.err
        );
        assert!(started.sent.is_empty());
        assert!(case.nothing_made());
    }

    #[test]
    fn settings_other_than_the_preset_are_refused_before_anything() {
        let case = Case::new("settings", &filers(1, |_| Behaves::Admitted));
        let mut given = case.full(&["--new", "--new-store"]);
        let at = given
            .iter()
            .position(|word| word == "preset")
            .expect("named");
        given[at] = "conservative".to_owned();

        let started = case.start(given, &typed(), AT);
        assert_eq!(started.code, ExitCode::from(2));
        assert!(
            started.err.contains("--settings takes `preset`"),
            "{}",
            started.err
        );
        assert!(started.sent.is_empty());
        assert!(case.nothing_made());
    }

    /// The planner's reading of "None has a default": what leaves the run or a
    /// path in doubt is refused too.
    #[test]
    fn arguments_that_leave_the_run_or_a_path_in_doubt_are_refused_before_anything() {
        let case = Case::new("doubt", &filers(1, |_| Behaves::Admitted));
        let elsewhere = text(&case.data("elsewhere"));

        for (given, why) in [
            (
                case.full(&["--new", "--new-store", "--fast"]),
                "does not know",
            ),
            (
                case.full(&["--new", "--new-store", DECLARED]),
                "does not know",
            ),
            (
                case.full(&["--new", "--new-store", "--store", &elsewhere]),
                "--store was given twice",
            ),
            (
                case.full(&["--new", "--new", "--new-store"]),
                "--new was given twice",
            ),
            (
                case.full(&["--new", "--resume", "7", "--new-store"]),
                "both given",
            ),
            (case.full(&["--resume", "seven"]), "a whole number"),
            (case.full(&["--resume", "-1"]), "a whole number"),
            (case.full(&["--resume", "1.5"]), "a whole number"),
            (
                case.full(&["--resume", "7", "--new-store"]),
                "--new-store was given with --resume",
            ),
        ] {
            let started = case.start(given, &typed(), AT);
            assert_eq!(started.code, ExitCode::from(2), "{why}");
            assert!(started.err.contains(why), "{why}: {}", started.err);
            assert!(!started.err.contains("person@example.invalid"));
            assert!(started.sent.is_empty(), "{why}");
            assert!(case.nothing_made(), "{why}");
            assert!(!case.data("elsewhere").exists());
        }
    }

    #[test]
    fn the_declaration_reaches_the_transport_and_nowhere_else() {
        let case = Case::new(
            "declaration",
            &[
                (filer(1), Behaves::Admitted),
                (filer(2), Behaves::Refused(403)),
                (filer(3), Behaves::Down),
            ],
        );

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(started.out.contains(&format!("pass {AT} completed.")));
        assert!(!started.sent.is_empty());
        for seen in case.seen.borrow().iter() {
            assert_eq!(seen.declared.as_deref(), Some(DECLARED), "{}", seen.url);
        }
        assert_eq!(case.held(), [format!("{:010}", filer(1))]);

        let journal = fs::read(case.journal()).expect("the journal was made");
        assert!(contains(&journal, b"answered 403"));
        assert!(contains(&journal, b"the stand-in wire is down"));

        let mut searched = vec![
            ("out", started.out.into_bytes()),
            ("err", started.err.into_bytes()),
            ("journal", journal),
        ];
        for name in ["store", "store-wal", "store-shm"] {
            if let Ok(bytes) = fs::read(case.data(name)) {
                searched.push((name, bytes));
            }
        }
        for (what, bytes) in &searched {
            for part in [DECLARED, "person@example.invalid", "Example Person"] {
                assert!(!contains(bytes, part.as_bytes()), "{part:?} is in {what}");
            }
        }
    }

    fn contains(bytes: &[u8], part: &[u8]) -> bool {
        bytes.windows(part.len()).any(|window| window == part)
    }

    #[test]
    fn a_refused_declaration_is_answered_with_the_reason_and_without_the_line() {
        let case = Case::new("refused", &filers(1, |_| Behaves::Admitted));
        let line = "Exämple Persoon persoon@example.invalid";

        let started = case.start(
            case.full(&["--new", "--new-store"]),
            &format!("{line}\n"),
            AT,
        );
        assert_eq!(started.code, ExitCode::FAILURE);
        assert!(started.err.contains("the declaration was refused"));
        assert!(started.err.contains("outside ASCII"), "{}", started.err);
        for part in line.split(' ') {
            assert!(!started.said().contains(part), "{part:?} was printed");
        }
        assert!(started.sent.is_empty());
        assert!(case.nothing_made());
    }

    #[test]
    fn a_store_or_a_journal_in_the_repository_is_refused() {
        let case = Case::new("repository", &filers(1, |_| Behaves::Admitted));
        let inside = repository().join("vfi-pass-test-refused");

        for (flag, path) in [("--store", &inside), ("--journal", &inside)] {
            let mut given = case.full(&["--new", "--new-store"]);
            let at = given.iter().position(|word| word == flag).expect("named");
            given[at + 1] = text(path);

            let started = case.start(given, &typed(), AT);
            assert_eq!(started.code, ExitCode::FAILURE);
            assert!(
                started.err.contains("is inside the repository"),
                "{}",
                started.err
            );
            assert!(started.sent.is_empty());
            assert!(!inside.exists());
            assert!(case.nothing_made());
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_path_reaching_the_repository_through_a_link_is_refused() {
        let case = Case::new("link", &filers(1, |_| Behaves::Admitted));
        let link = case.dir.join("link");
        std::os::unix::fs::symlink(repository(), &link).expect("a link can be made");

        let mut given = case.full(&["--new", "--new-store"]);
        let at = given
            .iter()
            .position(|word| word == "--store")
            .expect("named");
        given[at + 1] = text(&link.join("vfi-pass-test-refused"));

        let started = case.start(given, &typed(), AT);
        assert_eq!(started.code, ExitCode::FAILURE);
        assert!(
            started.err.contains("is inside the repository"),
            "{}",
            started.err
        );
        assert!(started.sent.is_empty());
        assert!(!repository().join("vfi-pass-test-refused").exists());
        assert!(case.nothing_made());
    }

    #[test]
    fn a_path_whose_folder_is_not_there_is_refused_and_no_folder_is_made() {
        let case = Case::new("folder", &filers(1, |_| Behaves::Admitted));
        let absent = case.dir.join("absent");

        for flag in ["--store", "--journal"] {
            let mut given = case.full(&["--new", "--new-store"]);
            let at = given.iter().position(|word| word == flag).expect("named");
            given[at + 1] = text(&absent.join("file"));

            let started = case.start(given, &typed(), AT);
            assert_eq!(started.code, ExitCode::FAILURE);
            assert!(started.err.contains("is not there"), "{}", started.err);
            assert!(started.err.contains("The tool makes no folder"));
            assert!(started.sent.is_empty());
            assert!(!absent.exists());
            assert!(case.nothing_made());
        }
    }

    #[test]
    fn one_path_for_both_is_refused() {
        let case = Case::new("both", &filers(1, |_| Behaves::Admitted));
        let both = case.data("both");
        let spelled = case.dir.join("data").join(".").join("both");

        let mut given = case.full(&["--new", "--new-store"]);
        let store = given
            .iter()
            .position(|word| word == "--store")
            .expect("named");
        given[store + 1] = text(&both);
        let journal = given
            .iter()
            .position(|word| word == "--journal")
            .expect("named");
        given[journal + 1] = text(&spelled);

        let started = case.start(given, &typed(), AT);
        assert_eq!(started.code, ExitCode::FAILURE);
        assert!(started.err.contains("one path"), "{}", started.err);
        assert!(started.sent.is_empty());
        assert!(!both.exists());
        assert!(case.nothing_made());
    }

    #[test]
    fn new_store_is_refused_where_a_file_already_is() {
        let case = Case::new("exists", &filers(1, |_| Behaves::Admitted));
        fs::write(case.store(), "an invented file that is not a store").expect("written");

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::FAILURE);
        assert!(
            started.err.contains("something is already at"),
            "{}",
            started.err
        );
        assert!(started.sent.is_empty());
        assert_eq!(
            fs::read_to_string(case.store()).expect("still there"),
            "an invented file that is not a store"
        );
        assert!(!case.journal().exists());
    }

    #[test]
    fn a_start_without_new_store_is_refused_where_no_store_is_and_where_the_file_is_none() {
        let case = Case::new("open", &filers(1, |_| Behaves::Admitted));

        let started = case.start(case.full(&["--new"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::FAILURE);
        assert!(started.err.contains("no store is at"), "{}", started.err);
        assert!(started.sent.is_empty());
        assert!(case.nothing_made());

        fs::write(case.store(), "an invented file that is not a store").expect("written");
        let started = case.start(case.full(&["--new"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::FAILURE);
        assert!(started.err.contains("is not a store"), "{}", started.err);
        assert!(started.sent.is_empty());
        assert_eq!(
            fs::read_to_string(case.store()).expect("still there"),
            "an invented file that is not a store"
        );
        for name in ["store-wal", "store-shm"] {
            assert!(!case.data(name).exists(), "{name}");
        }
    }

    #[test]
    fn a_resume_with_no_journal_is_refused_and_makes_none() {
        let case = Case::new("no-journal", &filers(1, |_| Behaves::Admitted));
        drop(LocalStore::create(&case.store()).expect("a store can be made"));

        let started = case.start(case.full(&["--resume", "7"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::FAILURE);
        assert!(started.err.contains("no journal is at"), "{}", started.err);
        assert!(started.sent.is_empty());
        assert!(!case.journal().exists());
    }

    #[test]
    fn a_pass_makes_only_the_journal_the_store_and_the_files_wal_keeps_beside_it() {
        let case = Case::new("made", &filers(2, |_| Behaves::Admitted));

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());

        let mut made: Vec<String> = fs::read_dir(case.dir.join("data"))
            .expect("the folder reads")
            .map(|entry| {
                entry
                    .expect("an entry reads")
                    .file_name()
                    .into_string()
                    .expect("a name")
            })
            .collect();
        made.sort();
        made.retain(|name| !matches!(name.as_str(), "store-wal" | "store-shm"));
        assert_eq!(made, ["journal", "store"]);
    }

    #[test]
    fn a_second_lock_on_the_journal_is_refused_while_the_first_is_held() {
        let case = Case::new("lock", &filers(1, |_| Behaves::Admitted));
        fs::write(case.journal(), "").expect("a journal can be made");

        let first = locked(&case.journal()).expect("the first is taken");
        let second = locked(&case.journal()).expect_err("the second is refused");
        assert!(second.contains(&text(&case.journal())), "{second}");
        assert!(second.contains("is locked"), "{second}");
        drop(first);
        assert!(locked(&case.journal()).is_ok());
    }

    #[test]
    fn a_start_on_a_journal_another_start_holds_is_refused_naming_it_and_sends_nothing() {
        let case = Case::new("held", &filers(1, |_| Behaves::Admitted));
        drop(LocalStore::create(&case.store()).expect("a store can be made"));
        fs::write(case.journal(), "").expect("a journal can be made");
        let held = locked(&case.journal()).expect("the first is taken");

        let started = case.start(case.full(&["--resume", "7"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::FAILURE);
        assert!(
            started.err.contains(&text(&case.journal())),
            "{}",
            started.err
        );
        assert!(started.err.contains("is locked"));
        assert!(started.sent.is_empty());
        drop(held);
    }

    #[test]
    fn a_new_run_is_numbered_by_the_moment_it_starts() {
        assert_eq!(number_at(UNIX_EPOCH + Duration::from_secs(AT)), Ok(AT));
        assert!(number_at(UNIX_EPOCH - Duration::from_secs(1)).is_err());

        let case = Case::new("number", &filers(1, |_| Behaves::Admitted));
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT + 1);
        let first = started.out.lines().next().expect("a first line");
        assert_eq!(
            first,
            format!(
                "pass {} · a new run. Press Enter to stop it after the filer it is on.",
                AT + 1
            )
        );
    }

    #[test]
    fn the_run_is_named_in_the_first_line_every_progress_line_and_the_stop_message() {
        let mut case = Case::new("named", &filers(4, |_| Behaves::Admitted));
        case.tick = Duration::from_secs(20);
        case.stop_once_sent(submissions_url(filer(3)));

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        let named = format!("pass {AT} ");
        let lines: Vec<&str> = started.out.lines().collect();
        assert!(lines[0].starts_with(&named), "{}", lines[0]);
        let progress: Vec<&&str> = lines
            .iter()
            .filter(|line| line.contains(" judged ("))
            .collect();
        assert!(progress.len() >= 2, "{}", started.out);
        for line in progress {
            assert!(line.starts_with(&named), "{line}");
        }
        assert!(started.out.contains(&format!("pass {AT} stopped:")));

        let asked = read_back(&started.out);
        assert_eq!(
            asked,
            Asked {
                store: case.store(),
                new_store: false,
                journal: case.journal(),
                registry: case.registry(),
                settings: Premises::Preset,
                run: Asking::Resume(AT),
            }
        );
    }

    #[test]
    fn a_typed_line_sets_the_flag_and_the_end_of_input_does_not() {
        for (typed, sets) in [
            (&b"\n"[..], true),
            (b"anything at all\n", true),
            (b"", false),
            (b"typed with no Enter", false),
        ] {
            let flag = AtomicBool::new(false);
            listen(Cursor::new(typed), &flag);
            assert_eq!(flag.load(Ordering::Relaxed), sets, "{typed:?}");
        }
    }

    #[test]
    fn the_flag_stops_the_pass_between_filers() {
        let case = Case::new("flag", &filers(4, |_| Behaves::Admitted));
        case.stop_once_sent(submissions_url(filer(2)));

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert_eq!(
            started.sent,
            [
                MAP.to_owned(),
                submissions_url(filer(1)),
                submissions_url(filer(2))
            ]
        );
        assert!(started.out.contains(&format!(
            "pass {AT} stopped: a line was typed, so it stopped between two filers. Nothing \
             was removed. To carry on later:"
        )));
        assert_eq!(read_back(&started.out).run, Asking::Resume(AT));

        let resumed = case.start(case.full(&["--resume", &AT.to_string()]), &typed(), AT + 60);
        assert_eq!(resumed.code, ExitCode::SUCCESS, "{}", resumed.said());
        assert!(resumed.out.contains(&format!("pass {AT} completed.")));
        assert_eq!(resumed.sent[0], MAP);
        // The history and facts steps each ask for the metadata again, and
        // only the gate step had judged the first two.
        for (at, times) in [(1, 2), (2, 2), (3, 3), (4, 3)] {
            let asked = resumed
                .sent
                .iter()
                .filter(|url| **url == submissions_url(filer(at)))
                .count();
            assert_eq!(asked, times, "filer {at}: {:?}", resumed.sent);
        }
    }

    /// A pass over the filers that writes them all, then a pass whose gate
    /// finds `missed` for the first [`LIMIT`] of them.
    fn after_a_pass_that_wrote(test: &str, missed: Behaves) -> (Case, Started) {
        let case = Case::new(test, &filers(LIMIT + 2, |_| Behaves::Admitted));
        let wrote = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(wrote.code, ExitCode::SUCCESS, "{}", wrote.said());
        let held = case.held();
        assert_eq!(held.len(), LIMIT + 2);

        for at in 1..=LIMIT {
            case.behaves(filer(at), missed);
        }
        let missing = case.start(case.full(&["--new"]), &typed(), AT + 60);
        assert_eq!(case.held(), held, "nothing was removed");
        (case, missing)
    }

    fn stopped_by_misses_and_carried_on(test: &str, missed: Behaves, answered: &str) {
        let (case, started) = after_a_pass_that_wrote(test, missed);
        let number = AT + 60;

        assert_eq!(started.code, ExitCode::FAILURE);
        let mut expected = vec![MAP.to_owned()];
        expected.extend((1..=LIMIT).map(|at| submissions_url(filer(at))));
        assert_eq!(started.sent, expected);
        assert!(
            started.out.contains(&format!(
                "pass {number} stopped: {LIMIT} requests in a row brought no document. The \
                 last: {} {answered}. Nothing was removed. To carry on later:",
                submissions_url(filer(LIMIT))
            )),
            "{}",
            started.out
        );
        assert_eq!(read_back(&started.out).run, Asking::Resume(number));

        for at in 1..=LIMIT {
            case.behaves(filer(at), Behaves::Admitted);
        }
        let resumed = case.start(
            case.full(&["--resume", &number.to_string()]),
            &typed(),
            AT + 120,
        );
        assert_eq!(resumed.code, ExitCode::SUCCESS, "{}", resumed.said());
        assert_eq!(resumed.sent[0], MAP);
        for at in 1..=LIMIT {
            assert!(
                !resumed.sent.contains(&submissions_url(filer(at))),
                "filer {at} was asked again"
            );
        }
        for at in [LIMIT + 1, LIMIT + 2] {
            assert!(resumed.sent.contains(&submissions_url(filer(at))));
        }
        assert_eq!(case.held().len(), LIMIT + 2);
    }

    #[test]
    fn a_seconds_worth_of_answers_other_than_200_stops_the_pass_and_a_resume_asks_none_again() {
        stopped_by_misses_and_carried_on("status", Behaves::Refused(403), "answered 403");
    }

    #[test]
    fn a_seconds_worth_of_requests_on_a_failing_wire_stops_the_pass_and_a_resume_asks_none_again() {
        stopped_by_misses_and_carried_on(
            "wire",
            Behaves::Down,
            "brought no answer, and the journal keeps why",
        );
    }

    #[test]
    fn one_miss_fewer_does_not_stop_the_pass() {
        let case = Case::new(
            "fewer",
            &filers(LIMIT, |at| match at {
                at if at < LIMIT => Behaves::Refused(403),
                _ => Behaves::Admitted,
            }),
        );

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(started.out.contains(&format!("pass {AT} completed.")));
        assert!(started.sent.contains(&facts_url(filer(LIMIT))));
    }

    #[test]
    fn a_document_between_sets_the_count_back() {
        let half = LIMIT / 2;
        let case = Case::new(
            "between",
            &filers(LIMIT + 1, |at| match at {
                at if at == half + 1 => Behaves::Admitted,
                _ => Behaves::Refused(403),
            }),
        );

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(started.out.contains(&format!("pass {AT} completed.")));
        let missed = case
            .seen
            .borrow()
            .iter()
            .filter(|seen| {
                (1..=LIMIT + 1)
                    .filter(|at| *at != half + 1)
                    .any(|at| seen.url == submissions_url(filer(at)))
            })
            .count();
        assert_eq!(missed, LIMIT);
    }

    #[test]
    fn an_unresumable_resume_says_what_changed_and_starts_nothing() {
        let case = Case::new("unresumable", &filers(2, |_| Behaves::Admitted));
        case.stop_once_sent(facts_url(filer(1)));
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert!(
            started.out.contains(&format!("pass {AT} stopped:")),
            "{}",
            started.out
        );

        kind(&case.registry(), filer(3));
        let resumed = case.start(case.full(&["--resume", &AT.to_string()]), &typed(), AT + 60);
        assert_eq!(resumed.code, ExitCode::FAILURE);
        assert!(
            resumed.err.contains(&format!(
                "pass {AT} cannot be resumed: the registry has changed"
            )),
            "{}",
            resumed.err
        );
        assert!(resumed.err.contains("Start a new pass instead:"));
        assert!(resumed.err.contains(" --new --settings preset "));
        assert!(resumed.sent.is_empty());
    }

    #[test]
    fn a_pass_that_cannot_run_is_answered_with_its_number_in_the_librarys_words() {
        let case = Case::new("unpassed", &filers(1, |_| Behaves::Admitted));
        case.answer(MAP, Answer::Status(403, String::new()));
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::FAILURE);
        assert!(
            started.err.contains(&format!(
                "pass {AT} ended without completing: the pass has no filers to judge"
            )),
            "{}",
            started.err
        );
        assert_eq!(started.sent, [MAP]);

        let mut given = case.full(&["--new"]);
        let at = given
            .iter()
            .position(|word| word == "--registry")
            .expect("named");
        given[at + 1] = text(&case.dir.join("no-registry"));
        let started = case.start(given, &typed(), AT + 1);
        assert!(
            started.err.contains(&format!(
                "pass {} ended without completing: the registry cannot be read",
                AT + 1
            )),
            "{}",
            started.err
        );
        assert!(started.sent.is_empty());
    }

    #[test]
    fn every_other_stop_and_failure_is_told_with_the_run_in_the_librarys_words() {
        let asked = Asked {
            store: PathBuf::from("../vfi-data/store"),
            new_store: false,
            journal: PathBuf::from("../vfi-data/journal"),
            registry: PathBuf::from("registry"),
            settings: Premises::Preset,
            run: Asking::New,
        };
        let run = Run {
            pass: Pass::new(AT),
            resumes: false,
        };
        let onward = format!(
            "Nothing was removed. To carry on later:\n  cargo run --release -p vfi-corpus --bin \
             pass -- --resume {AT} --settings preset --registry registry --store \
             ../vfi-data/store --journal ../vfi-data/journal"
        );

        let busy = stopped(
            &asked,
            run,
            &Halt::Unwritten(Unwritten::Busy),
            &Tally::default(),
        );
        assert_eq!(
            busy,
            format!("pass {AT} stopped: another writer held the store past the wait. {onward}")
        );
        let unread = Halt::Unread(Unread::Io(io::Error::other("an invented failure")));
        assert_eq!(
            stopped(&asked, run, &unread, &Tally::default()),
            format!(
                "pass {AT} stopped: the store could not be read: an invented failure. {onward}"
            )
        );

        let unkept = Unpassed::Unkept(Unkept::Unread {
            why: io::Error::other("an invented failure"),
        });
        assert_eq!(
            unpassed(&asked, AT, &unkept),
            format!(
                "pass {AT} ended without completing: what is on record did not read back, \
                 because an invented failure"
            )
        );
    }

    #[test]
    fn counts_and_times_read_as_the_records_invented_line_does() {
        assert_eq!(grouped(7_u64), "7");
        assert_eq!(grouped(1_240_u64), "1,240");
        assert_eq!(grouped(1_234_567_u64), "1,234,567");
        assert_eq!(lasted(Duration::from_secs(14)), "14 s");
        assert_eq!(lasted(Duration::from_secs(124)), "2 min 4 s");
        assert_eq!(lasted(Duration::from_secs(3_724)), "1 h 2 min 4 s");
    }

    /// Each progress line's step, whether it is the step's end, and its time
    /// since the call started, in seconds.
    fn progress(out: &str) -> Vec<(String, bool, u64)> {
        out.lines()
            .filter(|line| line.contains(" judged ("))
            .map(|line| {
                let fields: Vec<&str> = line.split(" · ").collect();
                let step = fields[1].split(':').next().expect("a step");
                let (step, ended) = match step.strip_suffix(" ended") {
                    Some(step) => (step, true),
                    None => (step, false),
                };
                let mut seconds = 0;
                let time: Vec<&str> = fields[fields.len() - 1].split(' ').collect();
                for pair in time.chunks(2) {
                    let n: u64 = pair[0].parse().expect("a count");
                    seconds += n * match pair[1] {
                        "h" => 3600,
                        "min" => 60,
                        _ => 1,
                    };
                }
                (step.to_owned(), ended, seconds)
            })
            .collect()
    }

    #[test]
    fn progress_lines_are_half_a_minute_apart_and_one_ends_each_step() {
        let mut case = Case::new(
            "progress",
            &filers(12, |at| match at {
                4 | 8 => Behaves::Foreign,
                12 => Behaves::Refused(404),
                _ => Behaves::Admitted,
            }),
        );
        case.tick = Duration::from_secs(7);

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        let lines = progress(&started.out);

        for step in ["seed", "gate", "history", "facts"] {
            assert!(
                lines.iter().any(|(at, ended, _)| at == step && *ended),
                "no line ends {step}: {}",
                started.out
            );
        }
        assert!(lines.iter().any(|(_, ended, _)| !ended), "{}", started.out);
        for pair in lines.windows(2) {
            let ((_, _, before), (step, ended, after)) = (&pair[0], &pair[1]);
            if !ended {
                assert!(after - before >= 30, "{step}: {}", started.out);
            }
        }
        assert!(started.out.contains(&format!(
            "pass {AT} · seed ended: 12 of the list judged (12 go on, 0 left out, 0 not judged)"
        )));
        assert!(
            started
                .out
                .contains("gate ended: 12 of 12 judged (9 go on, 2 left out, 1 not judged)"),
            "{}",
            started.out
        );
        assert!(
            started
                .out
                .contains("history ended: 9 of 9 judged (9 go on")
        );
        assert!(started.out.contains("facts ended: 9 of 9 judged (9 go on"));
    }

    #[test]
    fn a_resumed_calls_progress_counts_the_runs_earlier_verdicts_at_the_step() {
        let mut case = Case::new("resumed", &filers(12, |_| Behaves::Admitted));
        case.tick = Duration::from_secs(7);
        case.stop_once_sent(submissions_url(filer(5)));

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert!(
            started.out.contains(&format!("pass {AT} stopped:")),
            "{}",
            started.out
        );

        let resumed = case.start(
            case.full(&["--resume", &AT.to_string()]),
            &typed(),
            AT + 600,
        );
        assert_eq!(resumed.code, ExitCode::SUCCESS, "{}", resumed.said());
        let gate: Vec<&str> = resumed
            .out
            .lines()
            .filter(|line| line.contains(" · gate"))
            .collect();
        assert!(
            gate.iter()
                .any(|line| line.contains("gate ended: 12 of 12 judged (12 go on")),
            "{}",
            resumed.out
        );
        let periodic = gate.iter().find(|line| line.contains(" · gate: "));
        if let Some(line) = periodic {
            let judged: usize = line
                .split("gate: ")
                .nth(1)
                .and_then(|rest| rest.split(' ').next())
                .and_then(|count| count.parse().ok())
                .expect("a count");
            assert!(judged > 5, "{line}");
        }
    }
}
