//! Run a pass over the whole corpus, stop it, and carry it on; keep every
//! document it retrieves from EDGAR, and run a later pass over the kept
//! documents in place of EDGAR.
//!
//! Before the first pass that keeps, once, the person makes the kept folder
//! beside the store and the journal:
//!
//! ```text
//! mkdir ../vfi-data/kept
//! ```
//!
//! A pass that asks EDGAR and keeps what it retrieves:
//!
//! ```text
//! cargo run --release -p vfi-corpus --bin pass -- --new --settings preset --registry registry --store ../vfi-data/store --journal ../vfi-data/journal --kept ../vfi-data/kept
//! ```
//!
//! After a rule is corrected, a pass over the kept documents, in place of
//! EDGAR:
//!
//! ```text
//! cargo run --release -p vfi-corpus --bin pass -- --new --settings preset --registry registry --store ../vfi-data/store --journal ../vfi-data/journal --from-kept ../vfi-data/kept
//! ```
//!
//! `--new-store` beside `--new` makes the store where none is yet. To carry a
//! stopped run on, the command it prints, which names the flag the run used:
//!
//! ```text
//! cargo run --release -p vfi-corpus --bin pass -- --resume <number> --settings preset --registry registry --store ../vfi-data/store --journal ../vfi-data/journal --kept ../vfi-data/kept
//! ```
//!
//! Only a person runs this. No test, gate, CI job or agent runs it against a
//! source: the tests below hand it a transport that opens nothing.
//!
//! On `--kept` it asks who is asking at a prompt, once per start, and takes the
//! line typed as the declaration EDGAR asks for (*invented:* `Example Person
//! person@example.invalid`). The line is sent on every request and put nowhere
//! else: not on screen, not in the journal, not in the store, not in the kept
//! folder. No argument carries it. Every answer of 200 from an EDGAR host is
//! kept through fetch's `Keeping`: its body, compressed, one file per document
//! in the kept folder, and no header of the request or the answer. A document
//! that cannot be kept stops the pass at the next filer, naming it. When the
//! pass completes, every kept document it did not retrieve is removed.
//!
//! On `--from-kept` it sends nothing. It builds no transport that can send and
//! shows no prompt: every document is read through fetch's `Rereading`, which
//! reads nothing retrieved after the run's start, and it writes and removes
//! nothing in the folder. A request with no document kept leaves its filer
//! unjudged at that step, as the store holds it; such requests are counted, and
//! do not stop the run. When it stops or completes it prints how many documents
//! it read of each kind, the earliest and latest moments they were retrieved,
//! and the runs that retrieved them: its results are as of those days.
//!
//! The store, the journal and the kept folder are kept outside the repository,
//! in a folder the person makes beside it. The tool makes no folder but those
//! inside the kept folder, refuses a kept folder that holds the store or the
//! journal, and locks the kept folder for the call. Pressing Enter stops the
//! pass after the filer it is on, and so, on `--kept`, does a second's worth of
//! requests in a row that brought no document. Whatever stops it, nothing is
//! removed from the store or the folder, and the tool prints the command that
//! carries the run on, with this call's time, requests and verdicts.
//!
//! On `--kept`, a call that stops or completes prints how many documents of
//! each kind it kept and how many the folder then holds, with their bytes as
//! received and on disk.
//!
//! A call that stops or completes, on either flag, prints where the time of
//! each step it reached went: on the wire, or reading the kept folder; the
//! pace's waits; keeping documents; reading documents into facts or verdicts;
//! normalize; the store's reads; likeness and analyze; the store's writes; the
//! ledger; and all else. They sum to the step's time. A step's time runs from
//! the end line of the step before, so the first request of a step falls in the
//! step before it. On a stop, the step it stopped in is marked unfinished. A
//! call that carries a run on prints its own times alone.
//!
//! With the times of the facts step come six lines by size of filer, for the
//! filers under 5,000, 10,000, 20,000, 30,000 and 40,000 facts, each from the
//! bound before it, and for those above: how many filers this call's facts step
//! admitted, their facts, their periods, the sum of facts times periods, and
//! the seconds in normalize and in likeness and analyze. The facts and the
//! periods are what the `facts` and `stored` verdicts were judged on. A filer
//! whose `stored` verdict carries no periods, such as one left unchanged or one
//! normalize could not date, is in no size and is counted on a line apart.
//!
//! `pass` is not asked for these times: the tool reads its clock at each call
//! `pass` makes on what it is handed, and names the work between two calls by
//! their order. A change to that order can put time under the wrong name.
//!
//! A pass that completes is followed by what it came to: this call's time,
//! requests and verdicts, what the store holds, and the default ranking, read
//! from the store, the journal and the registry. Where the ranking scored
//! companies, after them comes how many of them carry the note
//! `stated_otherwise` in each of its two shapes, and in either, on a figure
//! the ranking scored: counted from the ranking's answer alone, so a figure it
//! did not score, and a company listed apart, are not counted. Then comes how
//! many filings, and how many filers, the registry's list of forms turned
//! away, by form, read from the kept company facts documents of the whole run.
//! That reading is in no step's time. EDGAR is not asked again, and nothing of
//! it is written anywhere but the terminal. Last come the time the store's
//! report with the default ranking took and the time that reading took. A run
//! that stops prints neither.
//!
//! Why each of these is so, and what it costs, is
//! `docs/adr/what-runs-a-pass-over-the-whole-corpus.md`, for the kept
//! folder `docs/adr/what-a-pass-keeps-of-what-it-retrieves.md`, and for the
//! times `docs/adr/what-a-run-times-at-the-facts-step.md`.

use std::array;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::{self, Write as _};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use vfi_analyze::Settings;
use vfi_analyze::rank::{Answer, Company, Order, ReasonName, Request, Scored, Struck, Why};
use vfi_analyze::settings::default_composite;
use vfi_contracts::analyze_store::{HandOver, Names, Outcome};
use vfi_contracts::canonical_concepts::{self as concepts, Concept, Period};
use vfi_corpus::{Ended, Halt, Pass, Run, Unpassed, pass, rank_stored};
use vfi_fetch::funnel::{Calendar, SystemCalendar};
use vfi_fetch::kept::{self, Keeping, Rereading};
use vfi_fetch::ledger::{FilerKey, FilerLedger, Journal, Record, Step, Unkept, Verdict};
use vfi_fetch::{
    Cik, Cleared, Clock, Declaration, Egress, Https, MAX_REQUESTS_PER_SECOND, Pace, Response,
    SystemClock, Transport, company_facts,
};
use vfi_normalize::registry::Registry;
use vfi_store::{Held, Kept, LocalStore, Query, Reads, Unread, Unwritten, Writes};

/// What a person types before the arguments, for the command printed to
/// carry a run on.
const COMMAND: &str = "cargo run --release -p vfi-corpus --bin pass --";

const USAGE: &str = "usage: pass (--new | --resume <number>) [--new-store] --settings preset \
                     --registry <path> --store <path> --journal <path> \
                     (--kept <folder> | --from-kept <folder>)";

/// The record's own words for the prompt.
const PROMPT: &str = "The SEC asks every program to say who is asking. \
                      Type your name and an email address, then press Enter:";

/// The one answer that is a document. Every other status, and no answer at
/// all, counts toward the stop.
const DOCUMENT: u16 = 200;

/// The record: a progress line "at most every half minute and at each step's
/// end".
const BETWEEN_LINES: Duration = Duration::from_secs(30);

/// The rule names `vfi-corpus` gives an Admitted `stored` verdict, and the name
/// under which it records the registry the pass read, as
/// `crates/corpus/src/stored.rs` spells them. A test's pass pins each.
const WRITTEN: &str = "written";
const UNCHANGED: &str = "unchanged";
const REGISTRY: &str = "registry";

/// What an Admitted `facts` verdict, and a `stored` one named `written`, name
/// the counts they were judged on.
const FACTS: &str = "facts";
const PERIODS: &str = "periods";

/// The metric the liabilities count reads, and the one that puts a filer with
/// no kind in its range, as analyze's catalogue names each.
const LIABILITIES_TO_ASSETS: &str = "liabilities_to_assets";
const CURRENT_RATIO: &str = "current_ratio";

/// The one note a figure may carry and its two shapes, as
/// `contracts/analyze-store/v6.toml` names them. A ranking's answer hands on
/// the note's name, and the name and each shape joined by `.`.
const STATED_OTHERWISE: &str = "stated_otherwise";
const STATED_OTHERWISE_SHAPES: [&str; 2] = ["other_sign", "other_size"];

const SECONDS_PER_DAY: i64 = 86_400;
const SECONDS_PER_HOUR: i64 = 3_600;
const SECONDS_PER_MINUTE: i64 = 60;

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
            pace: SystemClock,
            stop: Arc::new(AtomicBool::new(false)),
        },
        Https::new,
    )
}

/// What the tool reads of the machine around it besides its arguments, handed
/// in so that a test can hand its own.
struct Around<'a, R, C, P> {
    /// The terminal: on `--kept` the declaration's line, then the lines that
    /// stop a pass.
    typed: R,
    out: &'a mut dyn Write,
    err: &'a mut dyn Write,
    /// The run's number on `--new`, every date the pass records, and when each
    /// document kept was retrieved.
    calendar: C,
    /// The clock of the progress lines and of each step's times.
    now: &'a dyn Fn() -> Instant,
    /// The clock EDGAR's pace waits by.
    pace: P,
    /// Set when a line is typed once the declaration has been read.
    stop: Arc<AtomicBool>,
}

fn run<T, R, C, P>(
    given: impl IntoIterator<Item = String>,
    around: Around<'_, R, C, P>,
    transport: impl FnOnce() -> io::Result<T>,
) -> ExitCode
where
    T: Transport,
    R: Read + Send + 'static,
    C: Calendar + Clone + 'static,
    P: Clock + 'static,
{
    let Around {
        typed,
        out,
        err,
        calendar,
        now,
        pace,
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
    let declaration = match asked.documents {
        Documents::Keep(_) => match declared(&mut typed, err) {
            Ok(declaration) => Some(declaration),
            Err(why) => return refused(err, &why),
        },
        Documents::FromKept(_) => None,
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
    let _kept_lock = match kept::lock(&placed.kept) {
        Ok(lock) => lock,
        Err(why) => {
            let why = format!(
                "the kept folder at {} was not locked: {why}. Nothing was sent",
                shown(asked.documents.folder())
            );
            return refused(err, &why);
        }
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
    let spending = Rc::new(Spending::new(now));
    let mut through = match declaration {
        Some(declaration) => {
            let transport = match transport() {
                Ok(transport) => transport,
                Err(why) => {
                    return refused(err, &format!("no transport to send through, because {why}"));
                }
            };
            Through::Edgar(asking(
                transport,
                declaration,
                pace,
                &spending,
                &tally,
                &placed.kept,
                run.pass,
                calendar.clone(),
            ))
        }
        None => Through::Kept(rereading(&placed.kept, number, &spending)),
    };
    let asks = matches!(through, Through::Edgar(_));

    let _ = writeln!(
        out,
        "pass {number} · {}{}. Press Enter to stop it after the filer it is on.",
        match run.resumes {
            true => "carrying the run on",
            false => "a new run",
        },
        match asks {
            true => "",
            false => " over the kept documents, sending nothing",
        }
    );
    let listening = Arc::clone(&stop);
    thread::spawn(move || listen(typed, &listening));

    let started = now();
    let mut watched = Watched::new(
        journal,
        run,
        started,
        Rc::clone(&spending),
        asks,
        Rc::clone(&tally),
        out,
    );
    // Only a pass that asks EDGAR counts its requests, so a run over kept
    // documents stops on a typed line alone.
    let stopping = || {
        let tally = tally.borrow();
        stop.load(Ordering::Relaxed)
            || tally.in_a_row >= MAX_REQUESTS_PER_SECOND
            || tally.unwritten.is_some()
    };
    let clock = calendar.clone();

    let ended = match &mut through {
        Through::Edgar(edgar) => passed(
            edgar,
            &mut watched,
            &mut store,
            &asked.registry,
            calendar,
            stopping,
            |_, _| {},
        ),
        Through::Kept(rereading) => passed(
            rereading,
            &mut watched,
            &mut store,
            &asked.registry,
            calendar,
            stopping,
            |_, _| {},
        ),
    };
    if let Ok(Ended::Stopped { .. }) = &ended {
        watched.stopped();
    }

    let tally = tally.borrow();
    let took = now().saturating_duration_since(started);
    let call = |run: Run| match &through {
        Through::Edgar(_) => ran(run, took, &tally),
        Through::Kept(rereading) => read_kept(run, took, rereading.transport()),
    };
    match ended {
        Ok(Ended::Complete { run }) => {
            let mut failed = false;
            if let Through::Edgar(edgar) = &through {
                for unwritten in edgar.transport().keeping.inner.unwritten() {
                    let _ = writeln!(err, "pass {number}: {unwritten}");
                    failed = true;
                }
                if let Err(why) = kept::remove_other_runs(&placed.kept, run.pass) {
                    let _ = writeln!(
                        err,
                        "pass {number}: the kept documents this run did not retrieve were not \
                         all removed from {}: {why}",
                        shown(asked.documents.folder())
                    );
                    failed = true;
                }
            }
            watched.line(true);
            let _ = writeln!(watched.out, "pass {number} completed.");
            let _ = writeln!(watched.out, "{}", call(run));
            failed |= !print_kept(watched.out, err, number, &through, &placed.kept);
            let _ = write!(watched.out, "{}", step_times(number, asks, &watched.times));
            let _ = write!(watched.out, "{}", watched.by_size());
            let _ = write!(watched.out, "{}", verdicts(number, &watched.recorded));
            let today = day_of(clock.now());
            let report_began = now();
            let reported = completed(
                watched.out,
                &store,
                &watched.ledger,
                &asked.registry,
                run.pass,
                &today,
            );
            let report_took = now().saturating_duration_since(report_began);
            let not_after = match asks {
                true => clock.now(),
                false => UNIX_EPOCH + Duration::from_secs(number),
            };
            let filers = watched.with_facts_read();
            let count_began = now();
            let counted = turned_away(
                watched.out,
                &mut Rereading::egress(&placed.kept, not_after, now),
                &filers,
                &watched.ledger,
                &asked.registry,
                run.pass,
            );
            let count_took = now().saturating_duration_since(count_began);
            let _ = write!(
                watched.out,
                "{}",
                after_the_run(number, report_took, count_took)
            );
            for why in [reported, counted].into_iter().filter_map(Result::err) {
                let _ = writeln!(err, "pass {number}: {why}");
                failed = true;
            }
            match failed {
                false => ExitCode::SUCCESS,
                true => ExitCode::FAILURE,
            }
        }
        Ok(Ended::Stopped { run, by }) => {
            let mut failed = tally.in_a_row >= MAX_REQUESTS_PER_SECOND || tally.unwritten.is_some();
            let _ = writeln!(watched.out, "{}", call(run));
            failed |= !print_kept(watched.out, err, number, &through, &placed.kept);
            let _ = write!(watched.out, "{}", step_times(number, asks, &watched.times));
            let _ = write!(watched.out, "{}", watched.by_size());
            let _ = write!(watched.out, "{}", verdicts(number, &watched.recorded));
            let _ = writeln!(watched.out, "{}", stopped(&asked, run, &by, &tally));
            match (by, failed) {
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

/// What `pass` asks through: EDGAR, keeping every document it answers, or the
/// kept folder in its place.
enum Through<'a, T: Transport> {
    Edgar(Egress<Counting<'a, T>>),
    Kept(Egress<Rereading<'a>>),
}

/// EDGAR's chokepoint around `transport`, keeping every document it answers in
/// `folder`, with the time each part of a request takes told to `spending`.
#[allow(clippy::too_many_arguments)]
fn asking<'a, T: Transport>(
    transport: T,
    declaration: Declaration,
    pace: impl Clock + 'static,
    spending: &Rc<Spending<'a>>,
    tally: &Rc<RefCell<Tally>>,
    folder: &Path,
    pass: Pass,
    calendar: impl Calendar + 'static,
) -> Egress<Counting<'a, T>> {
    let wire = Timed {
        inner: transport,
        now: spending.now,
        spent: spending.wire.clone(),
    };
    Egress::new(
        Counting {
            keeping: Timed {
                inner: Keeping::new(wire, folder, pass, calendar),
                now: spending.now,
                spent: spending.sends.clone(),
            },
            spending: Rc::clone(spending),
            tally: Rc::clone(tally),
        },
        declaration,
        Pace::new(Waited {
            within: pace,
            nanos: Arc::clone(&spending.waited),
        }),
    )
}

/// The kept folder in EDGAR's place for run `number`, with the time spent
/// reading it told to `spending`.
fn rereading<'a>(folder: &Path, number: u64, spending: &Rc<Spending<'a>>) -> Egress<Rereading<'a>> {
    let asked = Rc::clone(spending);
    let rereading = Rereading::egress(
        folder,
        UNIX_EPOCH + Duration::from_secs(number),
        // `Rereading` reads the clock as it is asked for each document, which
        // is the one sign of a request a run over kept documents gives.
        move || {
            let at = (asked.now)();
            asked.requested(at);
            at
        },
    );
    let reading = rereading.transport().reading_time();
    let _ = spending.reading.set(Box::new(move || reading.so_far()));
    rereading
}

/// [`pass`], with every call it makes on the ledger, the store and the stop
/// check telling `watched`'s [`Spending`] where one part of its work ends and
/// the next begins.
fn passed<T: Transport, L: FilerLedger, S: Writes>(
    edgar: &mut Egress<T>,
    watched: &mut Watched<'_, L>,
    store: &mut S,
    registry: &Path,
    calendar: impl Calendar + 'static,
    mut stopping: impl FnMut() -> bool,
    progress: impl FnMut(Step, u64),
) -> Result<Ended, Unpassed> {
    let run = watched.run;
    let spending = Rc::clone(&watched.spending);
    let mut store = Parting {
        store: Timed {
            inner: store,
            now: spending.now,
            spent: spending.writes.clone(),
        },
        spending: Rc::clone(&spending),
    };
    pass(
        edgar,
        watched,
        &mut store,
        registry,
        &Settings::preset(),
        run,
        calendar,
        || {
            let stops = stopping();
            spending.checked(stops);
            stops
        },
        progress,
    )
}

/// The run's number, this call's time, the requests this call sent and how
/// many of them brought no document. The tool keeps nothing between calls, so
/// a call that carried the run on knows its own time and no other.
fn ran(run: Run, took: Duration, tally: &Tally) -> String {
    format!(
        "pass {} · {} · {} requests sent, {} of them brought no document",
        run.pass.as_number(),
        call_took(run, took),
        grouped(tally.sent),
        grouped(tally.missed)
    )
}

fn call_took(run: Run, took: Duration) -> String {
    match run.resumes {
        false => format!("this call took {}", lasted(took)),
        true => format!(
            "this call took {}, its own time alone: it carried the run on, and the run's \
             earlier calls printed theirs when they stopped",
            lasted(took)
        ),
    }
}

/// What a call over kept documents came to: its time, the requests answered
/// from the folder and how many of them found no document kept, then the
/// documents read of each kind, the earliest and latest moments they were
/// retrieved, and the runs that retrieved them. A document read at two steps
/// is counted at each.
fn read_kept(run: Run, took: Duration, rereading: &Rereading) -> String {
    let number = run.pass.as_number();
    let read = rereading.read();
    let documents: u64 = kept::Kind::ALL.iter().map(|kind| read.files(*kind)).sum();
    let mut text = format!(
        "pass {number} · {} · nothing was sent: {} requests were answered from the kept folder, \
         {} of them found no document kept\n",
        call_took(run, took),
        grouped(documents + rereading.not_kept()),
        grouped(rereading.not_kept())
    );
    let kinds: Vec<String> = kept::Kind::ALL
        .iter()
        .map(|kind| format!("{} {}", document_kind(*kind), grouped(read.files(*kind))))
        .collect();
    let _ = writeln!(
        text,
        "pass {number} · the kept documents this call read, each read counted: {}; {}",
        grouped(documents),
        kinds.join(", ")
    );
    match (rereading.earliest(), rereading.latest()) {
        (Some(earliest), Some(latest)) => {
            let runs: Vec<String> = rereading
                .runs()
                .map(|run| format!("pass {}", run.as_number()))
                .collect();
            let _ = write!(
                text,
                "  retrieved from {} to {}, by {}. Its results are as of those days",
                moment_of(earliest),
                moment_of(latest),
                runs.join(", ")
            );
        }
        _ => text.push_str("  none was read, so no moment of retrieval is known"),
    }
    text
}

fn document_kind(kind: kept::Kind) -> &'static str {
    match kind {
        kept::Kind::List => "the list",
        kept::Kind::Submissions => "submissions documents",
        kept::Kind::Page => "overflow pages",
        kept::Kind::CompanyFacts => "company facts",
        kept::Kind::Other => "other",
    }
}

/// On a pass that keeps, prints what this call kept and what the folder now
/// holds, and answers whether the folder could be counted. A run over kept
/// documents keeps nothing, so nothing is printed.
fn print_kept<T: Transport>(
    out: &mut dyn Write,
    err: &mut dyn Write,
    number: u64,
    through: &Through<'_, T>,
    folder: &Path,
) -> bool {
    let Through::Edgar(edgar) = through else {
        return true;
    };
    let _ = write!(
        out,
        "pass {number} · kept by this call, a document retrieved twice counted once:\n{}",
        of_each_kind(edgar.transport().keeping.inner.wrote())
    );
    match kept::held(folder) {
        Ok(held) => {
            let _ = write!(
                out,
                "pass {number} · the kept folder now holds:\n{}  kept files that do not read, \
                 counted in no kind: {}\n",
                of_each_kind(&held),
                grouped(held.unreadable())
            );
            true
        }
        Err(why) => {
            let _ = writeln!(
                err,
                "pass {number}: what the kept folder holds could not be counted: {why}"
            );
            false
        }
    }
}

fn of_each_kind(tally: &kept::Tally) -> String {
    let mut lines = String::new();
    for kind in kept::Kind::ALL {
        let _ = writeln!(
            lines,
            "  {}: {} files, {} bytes as received, {} bytes on disk",
            document_kind(kind),
            grouped(tally.files(kind)),
            grouped(tally.received(kind)),
            grouped(tally.on_disk(kind))
        );
    }
    lines
}

/// Where each step's time went. All else is taken from the figures as printed,
/// so that the parts printed sum to the step's time as printed.
fn step_times(number: u64, asks: bool, times: &[StepTime]) -> String {
    let mut text = format!(
        "pass {number} · where each step's time went, from the end of the step before to its own:\n"
    );
    for time in times {
        let took = time.took.as_millis();
        let _ = writeln!(
            text,
            "  {}{} · {}:",
            time.step.map_or("before the first verdict", named),
            if time.ended { "" } else { " · unfinished" },
            in_seconds(took)
        );
        let mut told = 0;
        for part in Part::ALL {
            let spent = time.spent[part as usize].as_millis();
            told += spent;
            let _ = writeln!(text, "    {}: {}", part.label(asks), in_seconds(spent));
        }
        let _ = writeln!(
            text,
            "    all else: {}",
            in_seconds(took.saturating_sub(told))
        );
    }
    text
}

/// The two times a run that completes prints beside its steps'.
fn after_the_run(number: u64, report: Duration, count: Duration) -> String {
    format!(
        "pass {number} · two more times, after the run and in no step's:\n  the store's report \
         with the default ranking: {}\n  reading every kept company facts document again, for \
         the count of forms turned away: {}\n",
        in_seconds(report.as_millis()),
        in_seconds(count.as_millis())
    )
}

/// `millis` milliseconds, in seconds to the millisecond.
fn in_seconds(millis: u128) -> String {
    format!("{}.{:03} s", grouped(millis / 1_000), millis % 1_000)
}

/// The verdicts this call recorded, counted by step, kind and rule name.
fn verdicts(number: u64, recorded: &BTreeMap<Step, BTreeMap<FilerKey, (Kind, String)>>) -> String {
    let mut counted: BTreeMap<(Step, Kind, &str), u64> = BTreeMap::new();
    for (step, filers) in recorded {
        for (kind, rule) in filers.values() {
            *counted.entry((*step, *kind, rule)).or_default() += 1;
        }
    }
    let mut table =
        format!("pass {number} · the verdicts this call recorded, by step, kind and rule:\n");
    if counted.is_empty() {
        table.push_str("  none\n");
    }
    for ((step, kind, rule), count) in counted {
        let _ = writeln!(
            table,
            "  {} · {} · {rule}: {}",
            named(step),
            kind.word(),
            grouped(count)
        );
    }
    table
}

/// What a pass that completed came to beyond this call's own counts: the
/// store, and the default ranking as of `today` with the liabilities count.
/// Each is read from `store`, `ledger` and the registry under `registry`.
fn completed<S: Reads, L: FilerLedger>(
    out: &mut dyn Write,
    store: &S,
    ledger: &L,
    registry: &Path,
    pass: Pass,
    today: &str,
) -> Result<(), String> {
    let number = pass.as_number();
    let holdings = holdings(store, ledger)?;

    let with_rows = holdings.iter().filter(|holding| holding.rows).count();
    let of_this_run = |rule: &str| {
        holdings
            .iter()
            .filter(|holding| holding.admitted_in(pass) && holding.rule() == Some(rule))
            .count()
    };
    let _ = writeln!(
        out,
        "pass {number} · the store: {} held, {} with rows and {} with none; this run wrote {} \
         and left {} unchanged",
        grouped(holdings.len()),
        grouped(with_rows),
        grouped(holdings.len() - with_rows),
        grouped(of_this_run(WRITTEN)),
        grouped(of_this_run(UNCHANGED)),
    );

    let Some(premised) = premised(&holdings, pass) else {
        let _ = writeln!(
            out,
            "pass {number} · no filer held has a stored verdict this run admitted, so there are \
             no premises to rank under, and nothing was ranked."
        );
        return Ok(());
    };
    let request = Request {
        as_of: today.into(),
        premises: premised.held.premises().clone(),
        screen: Vec::new(),
        ranking: Some(default_composite()),
    };
    let _ = writeln!(
        out,
        "pass {number} · the default ranking as of {today}, under the premises filer {} was \
         written with, method version {}:",
        premised.held.cik(),
        request.premises.method_version()
    );
    let answer = match rank_stored(store, &request) {
        Ok(answer) => answer,
        Err(why) => {
            let _ = writeln!(out, "  nothing was ranked: {why}");
            return Ok(());
        }
    };
    let _ = write!(out, "{}", ranked(&answer));

    let registry = match Registry::read_from(registry) {
        Ok(registry) => registry,
        Err(refusal) => {
            let _ = writeln!(
                out,
                "pass {number} · no liabilities count: the registry cannot be read: {refusal}"
            );
            return Ok(());
        }
    };
    if premised.registry() != Some(registry.version().rendered().as_str()) {
        let _ = writeln!(
            out,
            "pass {number} · no liabilities count: the registry is not the one the pass read"
        );
        return Ok(());
    }

    let read = read_at(&answer);
    let (mut counted, mut in_range_with_rows) = (0_usize, 0_usize);
    for holding in &holdings {
        let at_year = match read.get(holding.held.cik()) {
            Some(company) => store
                .read(holding.held.cik())
                .map_err(|why| format!("the store could not be read: {why}"))?
                .map(|kept| (kept, company.year_end())),
            None => None,
        };
        let at_year = at_year.as_ref().map(|(kept, year_end)| (kept, *year_end));
        if !Operating::counts(&registry, holding, pass, at_year) {
            continue;
        }
        if holding.rows {
            in_range_with_rows += 1;
        }
        if at_year.is_some_and(|(kept, year_end)| no_total_for_liabilities(kept, year_end)) {
            counted += 1;
        }
    }

    let no_kind: Vec<&Holding> = holdings
        .iter()
        .filter(|holding| registry.kind_of(holding.held.cik()).is_none())
        .collect();
    let no_kind_with_rows: BTreeSet<&str> = no_kind
        .iter()
        .filter(|holding| holding.rows)
        .map(|holding| holding.held.cik())
        .collect();
    let scored: BTreeSet<&str> = match &answer.order {
        Order::Scored(scored) => scored.iter().map(|each| &*each.company.cik).collect(),
        Order::Passing(_) | Order::Only(_) => BTreeSet::new(),
    };
    let current_ratio_unknown: BTreeSet<&str> = answer
        .apart
        .iter()
        .filter(|apart| apart.reasons.iter().any(current_ratio_input_unknown))
        .map(|apart| &*apart.cik)
        .collect();
    let _ = writeln!(
        out,
        "pass {number} · no total for liabilities at the year read: {}, counted over {}\n  \
         such filers held with rows: {}\n  held filers with no kind: {}\n    of them, holding \
         rows: {}\n    of those, scored by the default ranking: {}\n    of those, listed apart \
         with current_ratio absent, input_unknown: {}",
        grouped(counted),
        Operating::OVER,
        grouped(in_range_with_rows),
        grouped(no_kind.len()),
        grouped(no_kind_with_rows.len()),
        grouped(no_kind_with_rows.intersection(&scored).count()),
        grouped(
            no_kind_with_rows
                .intersection(&current_ratio_unknown)
                .count()
        ),
    );
    Ok(())
}

/// Prints, for each form the registry does not list, how many filings of it the
/// kept company facts documents of `filers` carry and how many filers had one.
///
/// A filing is an accession, so one that two filers' documents carry is one
/// filing and two filers. A document that no longer reads from the folder is
/// told as left out of the count.
fn turned_away<L: FilerLedger>(
    out: &mut dyn Write,
    kept: &mut Egress<Rereading>,
    filers: &[Cik],
    ledger: &L,
    registry: &Path,
    pass: Pass,
) -> Result<(), String> {
    let number = pass.as_number();
    let mut none_taken = |why: &str| {
        let _ = writeln!(
            out,
            "pass {number} · no count of the filings the list of forms turned away: {why}"
        );
        Ok(())
    };
    let registry = match Registry::read_from(registry) {
        Ok(registry) => registry,
        Err(refusal) => return none_taken(&format!("the registry cannot be read: {refusal}")),
    };
    match registry_read(ledger, filers, pass)? {
        Some(read) if read == registry.version().rendered() => {}
        Some(_) => return none_taken("the registry is not the one the pass read"),
        None if filers.is_empty() => {}
        None => return none_taken("no verdict of this run names the registry the pass read"),
    }

    let (mut documents, mut unread) = (0_usize, 0_usize);
    let mut by_form: BTreeMap<Box<str>, (BTreeSet<Box<str>>, usize)> = BTreeMap::new();
    for cik in filers {
        let Ok(filer) = company_facts(kept, *cik) else {
            unread += 1;
            continue;
        };
        documents += 1;
        let mut of_filer: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for fact in filer
            .facts
            .iter()
            .filter(|fact| !registry.lists(&fact.form))
        {
            of_filer
                .entry(&fact.form)
                .or_default()
                .insert(&fact.accession);
        }
        for (form, accessions) in of_filer {
            let (filings, had_one) = by_form.entry(form.into()).or_default();
            filings.extend(accessions.into_iter().map(Box::from));
            *had_one += 1;
        }
    }

    let _ = writeln!(
        out,
        "pass {number} · filings on a form the registry does not list, which answer nothing, by \
         form, counted over {} company facts documents:",
        grouped(documents)
    );
    if by_form.is_empty() {
        let _ = writeln!(out, "  none: 0 filings, 0 filers had one");
    }
    for (form, (filings, had_one)) in &by_form {
        let _ = writeln!(
            out,
            "  {form}: {} filings, {} filers had one",
            grouped(filings.len()),
            grouped(had_one)
        );
    }
    if unread > 0 {
        let _ = writeln!(
            out,
            "  not in the count: {} company facts documents the pass read that the kept folder \
             did not give back",
            grouped(unread)
        );
    }
    Ok(())
}

/// The registry the run read, as the first of `filers` with an Admitted
/// `stored` verdict of `pass` names it.
fn registry_read<L: FilerLedger>(
    ledger: &L,
    filers: &[Cik],
    pass: Pass,
) -> Result<Option<String>, String> {
    for cik in filers {
        let verdicts = ledger
            .verdicts(&FilerKey::Cik(*cik))
            .map_err(|why| why.to_string())?;
        let named = verdicts
            .iter()
            .filter(|record| record.step() == Step::Stored && record.when().pass() == pass)
            .find_map(registry_named);
        if let Some(named) = named {
            return Ok(Some(named.to_owned()));
        }
    }
    Ok(None)
}

/// The registry a `stored` verdict names, where it names one.
fn registry_named(record: &Record) -> Option<&str> {
    judged_on(record.verdict(), REGISTRY)
}

/// What `verdict` was judged on under the name `what`, where it names it.
fn judged_on<'v>(verdict: &'v Verdict, what: &str) -> Option<&'v str> {
    verdict
        .reason()
        .judged_on()
        .iter()
        .find(|judged| judged.what() == what)
        .map(|judged| judged.value())
}

/// The count `verdict` was judged on under the name `what`, where it has one.
fn count_judged_on(verdict: &Verdict, what: &str) -> Option<u64> {
    judged_on(verdict, what)?.parse().ok()
}

/// Which held filers the liabilities count ranges over, as
/// `docs/adr/how-a-filer-with-no-kind-file-is-normalized.md` sets it. The
/// words printed beside the count are kept here with the answer, so the two
/// change together.
struct Operating;

impl Operating {
    const OVER: &str = "the filers the pass admitted that the registry assigns `operating`, and \
                        those it admitted that have no kind and whose current_ratio has a figure \
                        at the year read. For a filer with no kind, \"operating\" here means \
                        \"reports current assets and current liabilities\", and is not a kind; \
                        one whose current liabilities are zero has no figure for its \
                        current_ratio and falls outside";

    /// A filer whose latest `stored` verdict is an Admitted one of `pass`,
    /// and which the registry the pass read either assigns `operating`, or
    /// assigns no kind where its kept hand-over holds a figure for
    /// `current_ratio` at the instant the year read ends at. `at_year` is
    /// that hand-over and that instant, where the ranking read the filer.
    fn counts(
        registry: &Registry,
        holding: &Holding,
        pass: Pass,
        at_year: Option<(&Kept, &str)>,
    ) -> bool {
        holding.admitted_in(pass)
            && match registry.kind_of(holding.held.cik()) {
                Some(kind) => kind == concepts::Kind::Operating,
                None => at_year.is_some_and(|(kept, year_end)| {
                    outcomes_at(kept, CURRENT_RATIO, year_end)
                        .any(|outcome| matches!(outcome, Outcome::Value { .. }))
                }),
            }
    }
}

/// Whether `why` strikes `current_ratio` as absent with `input_unknown` among
/// the absence's reasons.
fn current_ratio_input_unknown(why: &Why) -> bool {
    matches!(
        why,
        Why::Struck { metric, struck: Struck::Absent { reasons } }
            if **metric == *CURRENT_RATIO
                && reasons.iter().any(|reason| **reason == *ReasonName::InputUnknown.name())
    )
}

/// One filer store holds, as the report reads it.
struct Holding {
    held: Held,
    /// Whether its kept hand-over holds results at any period.
    rows: bool,
    /// The latest `stored` verdict the journal holds for it, of any run.
    latest: Option<Record>,
}

impl Holding {
    fn admitted_in(&self, pass: Pass) -> bool {
        self.latest.as_ref().is_some_and(|record| {
            record.when().pass() == pass && matches!(record.verdict(), Verdict::Admitted(_))
        })
    }

    fn rule(&self) -> Option<&str> {
        self.latest
            .as_ref()
            .map(|record| record.verdict().reason().name())
    }

    /// The registry the latest `stored` verdict names, where it names one.
    fn registry(&self) -> Option<&str> {
        self.latest.as_ref().and_then(registry_named)
    }
}

/// The filer whose premises the ranking is asked under: of `holdings` in CIK
/// order, the first whose latest `stored` verdict is an Admitted one of
/// `pass`. Its kept hand-over is under the run's premises, and nothing has
/// rewritten it since.
fn premised(holdings: &[Holding], pass: Pass) -> Option<&Holding> {
    holdings.iter().find(|holding| holding.admitted_in(pass))
}

/// Every filer `store` holds, in CIK order, with whether it holds rows and its
/// latest `stored` verdict in `ledger`.
fn holdings<S: Reads, L: FilerLedger>(store: &S, ledger: &L) -> Result<Vec<Holding>, String> {
    let unread = |why: vfi_store::Unread| format!("the store could not be read: {why}");
    let mut holdings = Vec::new();
    for held in store.held().map_err(unread)? {
        let key = held
            .cik()
            .parse()
            .map(|cik| FilerKey::Cik(Cik::new(cik)))
            .map_err(|_| {
                format!(
                    "the store holds a filer named {}, which is no CIK",
                    held.cik()
                )
            })?;
        let rows = store
            .read(held.cik())
            .map_err(unread)?
            .is_some_and(|kept| !kept.handover().results().is_empty());
        let latest = ledger
            .verdicts(&key)
            .map_err(|why| why.to_string())?
            .into_iter()
            .rfind(|record| record.step() == Step::Stored);
        holdings.push(Holding { held, rows, latest });
    }
    Ok(holdings)
}

/// Each company the answer read at a year, by CIK.
fn read_at(answer: &Answer) -> BTreeMap<&str, &Company> {
    let ordered: Vec<&Company> = match &answer.order {
        Order::Passing(passing) => passing.iter().collect(),
        Order::Scored(scored) => scored.iter().map(|scored| &scored.company).collect(),
        Order::Only(only) => vec![&only.company],
    };
    ordered
        .into_iter()
        .chain(answer.apart.iter().filter_map(|apart| apart.read.as_ref()))
        .chain(answer.screened_out.iter().map(|out| &out.company))
        .map(|company| (&*company.cik, company))
        .collect()
}

/// Whether the kept hand-over's outcome of `liabilities_to_assets` at the
/// instant `year_end` is absent with total liabilities unknown among its
/// reasons. A ranking's answer names the reason and not the input, so the
/// hand-over is read.
fn no_total_for_liabilities(kept: &Kept, year_end: &str) -> bool {
    outcomes_at(kept, LIABILITIES_TO_ASSETS, year_end).any(|outcome| match outcome {
        Outcome::Absent { reasons } => reasons.each().any(|reason| {
            matches!(
                reason.names(),
                Names::InputUnknown {
                    concept: Concept::TotalLiabilities,
                    ..
                }
            )
        }),
        Outcome::Value { .. } => false,
    })
}

/// Each outcome of `metric` the kept hand-over holds at the instant
/// `year_end`.
fn outcomes_at<'a>(
    kept: &'a Kept,
    metric: &'a str,
    year_end: &'a str,
) -> impl Iterator<Item = &'a Outcome> {
    kept.handover()
        .results()
        .iter()
        .filter(
            move |results| matches!(results.period(), Period::Instant { at } if **at == *year_end),
        )
        .flat_map(|results| results.metrics())
        .filter(move |each| *each.name == *metric)
        .map(|each| &each.outcome)
}

/// The order an answer gives, how many of the companies it scored carry the
/// note in each shape, and how many were listed apart by reason.
fn ranked(answer: &Answer) -> String {
    let mut text = String::new();
    match &answer.order {
        Order::Scored(scored) if scored.is_empty() => text.push_str("  none was scored\n"),
        Order::Scored(scored) => {
            let _ = writeln!(text, "  {} scored:", grouped(scored.len()));
            for each in scored {
                let figures: Vec<String> = each
                    .criteria
                    .iter()
                    .map(|placed| {
                        format!(
                            "{} {} (share {})",
                            placed.metric, placed.figure, placed.share
                        )
                    })
                    .collect();
                let _ = writeln!(
                    text,
                    "    place {} · {} · {} · score {} · {}",
                    each.place,
                    each.company.cik,
                    year(&each.company),
                    each.score,
                    figures.join(", ")
                );
            }
            text.push_str(&stated_otherwise(scored));
        }
        Order::Only(only) => {
            let figures: Vec<String> = only
                .figures
                .iter()
                .map(|each| format!("{} {}", each.metric, each.figure))
                .collect();
            let _ = writeln!(
                text,
                "  none was scored: one company only would be, and with no other no share is \
                 defined\n    {} · {} · {}",
                only.company.cik,
                year(&only.company),
                figures.join(", ")
            );
        }
        Order::Passing(passing) => {
            let _ = writeln!(text, "  {} passing:", grouped(passing.len()));
            for company in passing {
                let _ = writeln!(text, "    {} · {}", company.cik, year(company));
            }
        }
    }

    let mut counted: BTreeMap<(u8, String), usize> = BTreeMap::new();
    for apart in &answer.apart {
        let reasons: BTreeSet<(u8, String)> = apart.reasons.iter().flat_map(reasons).collect();
        for reason in reasons {
            *counted.entry(reason).or_default() += 1;
        }
    }
    let _ = writeln!(
        text,
        "  {} listed apart, counted by reason:",
        grouped(answer.apart.len())
    );
    for ((_, reason), count) in counted {
        let _ = writeln!(text, "    {reason}: {}", grouped(count));
    }
    text
}

/// How many of `scored` carry the note `stated_otherwise` in each of its
/// shapes, and in either, on one or more of the figures the ranking scored
/// for them. Each note is read as the answer hands it on, and none is worked
/// out here.
fn stated_otherwise(scored: &[Scored]) -> String {
    let carrying = |named: &str| {
        scored
            .iter()
            .filter(|each| {
                each.criteria
                    .iter()
                    .flat_map(|placed| &placed.notes)
                    .any(|note| **note == *named)
            })
            .count()
    };
    let mut text = format!(
        "  scored companies carrying the note {STATED_OTHERWISE}, counted over the figures this \
         ranking scored and no other figure a company holds:\n"
    );
    for shape in STATED_OTHERWISE_SHAPES {
        let _ = writeln!(
            text,
            "    {shape}: {}",
            grouped(carrying(&format!("{STATED_OTHERWISE}.{shape}")))
        );
    }
    let _ = writeln!(
        text,
        "    either shape, a company carrying both counted once: {}",
        grouped(carrying(STATED_OTHERWISE))
    );
    text
}

/// Each reason `why` names, ranked so that a missing year comes first.
fn reasons(why: &Why) -> Vec<(u8, String)> {
    match why {
        Why::NoYear { .. } => vec![(0, "no year".to_owned())],
        Why::OutOfDate { .. } => vec![(1, "out of date".to_owned())],
        Why::Struck { metric, struck } => {
            let named: Vec<String> = match struck {
                Struck::Absent { reasons } => reasons
                    .iter()
                    .map(|reason| format!("absent, {reason}"))
                    .collect(),
                Struck::NotHeld => vec!["not held".to_owned()],
                Struck::NoInstant { .. } => vec!["with no row at the year's end".to_owned()],
                Struck::OutsideRange { .. } => vec!["outside its range".to_owned()],
                Struck::NotAFigure { .. } => vec!["not a figure".to_owned()],
                Struck::OtherValuationDate { .. } => {
                    vec!["priced at another valuation date, or never".to_owned()]
                }
            };
            named
                .into_iter()
                .map(|what| (2, format!("{metric} {what}")))
                .collect()
        }
    }
}

/// A company's year as the ranking read it.
fn year(company: &Company) -> String {
    match &company.year {
        Period::Duration { start, end } => format!("year {start} to {end}"),
        Period::Instant { at } => format!("at {at}"),
    }
}

/// The day `moment` falls on in UTC, as RFC 3339 §5.6's `full-date`.
///
/// `crates/corpus/src/written.rs` holds the same arithmetic privately, so
/// this is a second copy of it in the crate.
fn day_of(moment: SystemTime) -> String {
    let (year, month, day) = civil(seconds_of(moment).div_euclid(SECONDS_PER_DAY));
    format!("{year:04}-{month:02}-{day:02}")
}

/// `moment` in UTC to the second, as RFC 3339 §5.6's `date-time`.
fn moment_of(moment: SystemTime) -> String {
    let seconds = seconds_of(moment);
    let (year, month, day) = civil(seconds.div_euclid(SECONDS_PER_DAY));
    let of_day = seconds.rem_euclid(SECONDS_PER_DAY);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        of_day / SECONDS_PER_HOUR,
        of_day % SECONDS_PER_HOUR / SECONDS_PER_MINUTE,
        of_day % SECONDS_PER_MINUTE
    )
}

/// The whole seconds from the epoch to `moment`, rounded down.
fn seconds_of(moment: SystemTime) -> i64 {
    match moment.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
        Err(before) => {
            let before = before.duration();
            let whole = i64::try_from(before.as_secs()).unwrap_or(i64::MAX);
            -whole - i64::from(before.subsec_nanos() > 0)
        }
    }
}

/// The proleptic Gregorian date `days` after 1970-01-01: `civil_from_days`
/// from Howard Hinnant, "chrono-Compatible Low-Level Date Algorithms".
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// What a pass that stopped prints: the run, why, that nothing was removed,
/// and the command that carries it on.
fn stopped(asked: &Asked, run: Run, by: &Halt, tally: &Tally) -> String {
    let number = run.pass.as_number();
    let why = match (by, &tally.unwritten, &tally.last) {
        (Halt::Asked, Some(unwritten), _) => unwritten.clone(),
        (Halt::Asked, None, Some(last)) if tally.in_a_row >= MAX_REQUESTS_PER_SECOND => format!(
            "{} requests in a row brought no document. The last: {last}",
            tally.in_a_row
        ),
        (Halt::Asked, _, _) => "a line was typed, so it stopped between two filers".to_owned(),
        (Halt::Unwritten(why), _, _) => why.to_string(),
        (Halt::Unread(why), _, _) => why.to_string(),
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
        "{COMMAND} {run} --settings preset --registry {} --store {} --journal {} {} {}",
        quoted(&asked.registry),
        quoted(&asked.store),
        quoted(&asked.journal),
        asked.documents.flag(),
        quoted(asked.documents.folder())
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
    documents: Documents,
}

/// Where a run's documents come from, with the kept folder it names.
#[derive(Debug, Eq, PartialEq)]
enum Documents {
    /// From EDGAR, each kept in the folder as it arrives.
    Keep(PathBuf),
    /// From the folder, in place of EDGAR.
    FromKept(PathBuf),
}

impl Documents {
    fn folder(&self) -> &Path {
        match self {
            Documents::Keep(folder) | Documents::FromKept(folder) => folder,
        }
    }

    fn flag(&self) -> &'static str {
        match self {
            Documents::Keep(_) => "--kept",
            Documents::FromKept(_) => "--from-kept",
        }
    }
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
    let (mut keep, mut from_kept) = (None, None);

    while let Some(argument) = given.next() {
        match argument.as_str() {
            "--kept" => once(&mut keep, "--kept", value(&mut given, "--kept")?)?,
            "--from-kept" => once(
                &mut from_kept,
                "--from-kept",
                value(&mut given, "--from-kept")?,
            )?,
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

    let documents = match (keep, from_kept) {
        (Some(_), Some(_)) => {
            return Err(
                "--kept and --from-kept were both given, and a run either keeps what it \
                        retrieves from EDGAR or reads what was kept in its place"
                    .into(),
            );
        }
        (Some(folder), None) => Some(Documents::Keep(PathBuf::from(folder))),
        (None, Some(folder)) => Some(Documents::FromKept(PathBuf::from(folder))),
        (None, None) => None,
    };

    let missing: Vec<&str> = [
        (settings.is_none(), "--settings preset"),
        (registry.is_none(), "--registry <path>"),
        (store.is_none(), "--store <path>"),
        (journal.is_none(), "--journal <path>"),
        (run.is_none(), "one of --new and --resume <number>"),
        (
            documents.is_none(),
            "one of --kept <folder> and --from-kept <folder>",
        ),
    ]
    .into_iter()
    .filter_map(|(absent, what)| absent.then_some(what))
    .collect();
    match (store, journal, registry, settings, run, documents) {
        (
            Some(store),
            Some(journal),
            Some(registry),
            Some(settings),
            Some(run),
            Some(documents),
        ) => Ok(Asked {
            store: PathBuf::from(store),
            new_store: new_store.is_some(),
            journal: PathBuf::from(journal),
            registry: PathBuf::from(registry),
            settings,
            run,
            documents,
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

/// Where the store, the journal and the kept folder really are, once each is
/// shown to be a place they may be.
struct Placed {
    store: PathBuf,
    journal: PathBuf,
    kept: PathBuf,
}

/// The checks that need nothing made or opened: each path's folder is there
/// and outside `repository`, the two paths differ, the kept folder is there,
/// outside `repository`, and holds neither, a resume's journal is there, and a
/// store is where the arguments say one is or is not.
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

    let folder = asked.documents.folder();
    let kept = fs::canonicalize(folder).map_err(|why| {
        format!(
            "the kept folder, {}, is not there ({why}). The person makes it; the tool makes no \
             folder",
            shown(folder)
        )
    })?;
    if !kept.is_dir() {
        return Err(format!(
            "the kept folder at {} is not a folder",
            shown(folder)
        ));
    }
    if kept.starts_with(repository) {
        return Err(format!(
            "the kept folder at {} is inside the repository at {}. It is kept outside it, in a \
             folder beside it",
            shown(folder),
            repository.display()
        ));
    }
    for (what, real, given) in [
        ("store", &store, &asked.store),
        ("journal", &journal, &asked.journal),
    ] {
        if real.starts_with(&kept) {
            return Err(format!(
                "the {what} at {} lies inside the kept folder at {}, from which a completed \
                 pass removes files. Each needs a place of its own",
                shown(given),
                shown(folder)
            ));
        }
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
        _ => Ok(Placed {
            store,
            journal,
            kept,
        }),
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
    /// The requests that brought no document.
    missed: u64,
    /// The requests in a row that brought no document.
    in_a_row: u32,
    last: Option<Last>,
    /// The first document `Keeping` could not keep, as it tells it.
    unwritten: Option<String>,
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

/// The transport `Egress` is handed on a pass that asks EDGAR: every request
/// goes through `Keeping` to the one it wraps, and only the status, whether an
/// answer came and whether a document could not be kept are read.
struct Counting<'a, T: Transport> {
    keeping: Timed<'a, Keeping<Timed<'a, T>>>,
    spending: Rc<Spending<'a>>,
    tally: Rc<RefCell<Tally>>,
}

impl<T: Transport> Transport for Counting<'_, T> {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        let url = request.url().to_owned();
        self.spending.requested((self.spending.now)());
        let answer = self.keeping.send(request);

        let mut tally = self.tally.borrow_mut();
        tally.sent += 1;
        let answered = answer.as_ref().ok().map(|response| response.status);
        tally.in_a_row = match answered {
            Some(DOCUMENT) => 0,
            _ => {
                tally.missed += 1;
                tally.in_a_row.saturating_add(1)
            }
        };
        tally.last = Some(Last { url, answered });
        if tally.unwritten.is_none()
            && let Some(first) = self.keeping.inner.unwritten().first()
        {
            tally.unwritten = Some(first.to_string());
        }
        answer
    }
}

/// Time added up as it is spent. A clone is another handle on the same time.
#[derive(Clone, Default)]
struct Spent(Rc<Cell<Duration>>);

impl Spent {
    fn so_far(&self) -> Duration {
        self.0.get()
    }

    fn add(&self, took: Duration) {
        self.0.set(self.0.get() + took);
    }
}

/// The clock EDGAR's pace is built over. Both questions go to the clock within
/// as they are asked, and the time each wait took by it is added up. The pace
/// holds the tool to EDGAR's spacing by this clock, so it never comes back from
/// a wait before the clock within does.
struct Waited<P> {
    within: P,
    /// Shared with [`Spending`]. A [`Clock`] is `Sync`, so this is no
    /// [`Spent`].
    nanos: Arc<AtomicU64>,
}

impl<P: Clock> Clock for Waited<P> {
    fn now(&self) -> Instant {
        self.within.now()
    }

    fn wait_until(&self, moment: Instant) {
        let asked = self.within.now();
        self.within.wait_until(moment);
        let took = self.within.now().saturating_duration_since(asked);
        let nanos = u64::try_from(took.as_nanos()).unwrap_or(u64::MAX);
        self.nanos.fetch_add(nanos, Ordering::Relaxed);
    }
}

/// The parts of a step's time the tool tells apart. What is in none of them is
/// printed as all else.
#[derive(Clone, Copy)]
enum Part {
    /// On the wire, or reading the kept folder.
    Transport,
    Waits,
    Keeping,
    Documents,
    Normalize,
    StoreReads,
    Analyze,
    StoreWrites,
    Ledger,
}

const PARTS: usize = 9;

impl Part {
    /// Every part, in the order above, which is the order printed.
    const ALL: [Part; PARTS] = [
        Part::Transport,
        Part::Waits,
        Part::Keeping,
        Part::Documents,
        Part::Normalize,
        Part::StoreReads,
        Part::Analyze,
        Part::StoreWrites,
        Part::Ledger,
    ];

    fn label(self, asks: bool) -> &'static str {
        match self {
            Part::Transport if asks => "on the wire",
            Part::Transport => "reading the kept folder",
            Part::Waits => "the pace's waits",
            Part::Keeping => "keeping documents",
            Part::Documents => "reading documents into facts or verdicts",
            Part::Normalize => "normalize",
            Part::StoreReads => "the store's reads",
            Part::Analyze => "likeness and analyze",
            Part::StoreWrites => "the store's writes",
            Part::Ledger => "the ledger",
        }
    }
}

/// Work of `pass`'s own, between two calls it makes on what it is handed.
#[derive(Clone, Copy)]
enum Work {
    Documents,
    Normalize,
    Analyze,
}

/// The work under way: when it began, and how long requests had taken by then.
#[derive(Clone, Copy)]
struct Begun {
    work: Work,
    at: Instant,
    requests: Duration,
}

/// Where a call's time has gone so far, by the clock it is handed.
///
/// Time inside a call `pass` makes is added up around that call. Time between
/// two calls is the work [`Spending::begin`] was told of, less the requests
/// made during it.
struct Spending<'a> {
    now: &'a dyn Fn() -> Instant,
    wire: Spent,
    /// Inside `Keeping`'s send, the wire included.
    sends: Spent,
    /// Nanoseconds inside the pace's waits.
    waited: Arc<AtomicU64>,
    /// The time spent reading the kept folder, on a run over it.
    reading: OnceCell<Box<dyn Fn() -> Duration>>,
    documents: Spent,
    normalize: Spent,
    reads: Spent,
    analyze: Spent,
    writes: Spent,
    ledger: Spent,
    begun: Cell<Option<Begun>>,
}

impl<'a> Spending<'a> {
    fn new(now: &'a dyn Fn() -> Instant) -> Self {
        Self {
            now,
            wire: Spent::default(),
            sends: Spent::default(),
            waited: Arc::default(),
            reading: OnceCell::new(),
            documents: Spent::default(),
            normalize: Spent::default(),
            reads: Spent::default(),
            analyze: Spent::default(),
            writes: Spent::default(),
            ledger: Spent::default(),
            begun: Cell::new(None),
        }
    }

    fn so_far(&self, part: Part) -> Duration {
        match part {
            Part::Transport => match self.reading.get() {
                Some(reading) => reading(),
                None => self.wire.so_far(),
            },
            Part::Waits => Duration::from_nanos(self.waited.load(Ordering::Relaxed)),
            Part::Keeping => self.sends.so_far().saturating_sub(self.wire.so_far()),
            Part::Documents => self.documents.so_far(),
            Part::Normalize => self.normalize.so_far(),
            Part::StoreReads => self.reads.so_far(),
            Part::Analyze => self.analyze.so_far(),
            Part::StoreWrites => self.writes.so_far(),
            Part::Ledger => self.ledger.so_far(),
        }
    }

    fn requests(&self) -> Duration {
        [Part::Transport, Part::Waits, Part::Keeping]
            .map(|part| self.so_far(part))
            .iter()
            .sum()
    }

    /// `work` is under way from `at`, and whatever was under way ends there.
    fn begin(&self, work: Work, at: Instant) {
        self.end(at);
        self.begun.set(Some(Begun {
            work,
            at,
            requests: self.requests(),
        }));
    }

    /// Whatever work was under way ends at `at`.
    fn end(&self, at: Instant) {
        let Some(begun) = self.begun.take() else {
            return;
        };
        let requests = self.requests().saturating_sub(begun.requests);
        let took = at.saturating_duration_since(begun.at);
        let spent = match begun.work {
            Work::Documents => &self.documents,
            Work::Normalize => &self.normalize,
            Work::Analyze => &self.analyze,
        };
        spent.add(took.saturating_sub(requests));
    }

    /// Times a call `pass` makes, which ends the work before it, and answers
    /// when the call ended.
    fn call<A>(&self, spent: &Spent, does: impl FnOnce() -> A) -> (A, Instant) {
        let started = (self.now)();
        self.end(started);
        let answer = does();
        let ended = (self.now)();
        spent.add(ended.saturating_duration_since(started));
        (answer, ended)
    }

    /// The stop check was asked, and a filer's documents come next unless it
    /// stops the pass.
    fn checked(&self, stops: bool) {
        match stops {
            true => self.end((self.now)()),
            false => self.documents_from((self.now)()),
        }
    }

    /// A request is about to be answered. The seed step asks for the list ahead
    /// of its first stop check, and on a resume that follows `pass`'s check of
    /// one stored filer, which ends here.
    fn requested(&self, at: Instant) {
        self.documents_from(at);
    }

    fn documents_from(&self, at: Instant) {
        let under_way = self.begun.get().map(|begun| begun.work);
        if !matches!(under_way, Some(Work::Documents)) {
            self.begin(Work::Documents, at);
        }
    }
}

/// The store `pass` is handed: its reads are timed here and its writes by the
/// [`Timed`] within, and each call ends the work before it.
struct Parting<'a, S> {
    store: Timed<'a, S>,
    spending: Rc<Spending<'a>>,
}

impl<S: Reads> Reads for Parting<'_, &mut S> {
    fn read(&self, cik: &str) -> Result<Option<Kept>, Unread> {
        let spending = &self.spending;
        let (kept, ended) = spending.call(&spending.reads, || self.store.read(cik));
        if kept.is_ok() {
            spending.begin(Work::Analyze, ended);
        }
        kept
    }

    fn held(&self) -> Result<Vec<Held>, Unread> {
        let spending = &self.spending;
        spending.call(&spending.reads, || self.store.held()).0
    }

    fn query(&self, query: &Query) -> Result<vfi_store::Answer, Unread> {
        self.store.query(query)
    }

    fn chosen(
        &self,
        metrics: &[Box<str>],
        premises: &vfi_contracts::analyze_store::Premises,
        wanted: &dyn Fn(&[Period]) -> Vec<Period>,
    ) -> Result<vfi_store::Chosen, Unread> {
        self.store.chosen(metrics, premises, wanted)
    }
}

impl<S: Writes> Writes for Parting<'_, &mut S> {
    fn write(&mut self, handover: &HandOver, written: &str) -> Result<(), Unwritten> {
        self.spending.end((self.spending.now)());
        self.store.write(handover, written)
    }

    fn remove(&mut self, cik: &str) -> Result<bool, Unwritten> {
        self.spending.end((self.spending.now)());
        self.store.remove(cik)
    }
}

/// What it wraps, timed: a transport's every request, or a store's writes and
/// removals and none of its reads.
struct Timed<'a, I> {
    inner: I,
    now: &'a dyn Fn() -> Instant,
    spent: Spent,
}

impl<I> Timed<'_, I> {
    fn time<A>(&mut self, does: impl FnOnce(&mut I) -> A) -> A {
        let started = (self.now)();
        let answer = does(&mut self.inner);
        let took = (self.now)().saturating_duration_since(started);
        self.spent.add(took);
        answer
    }
}

impl<T: Transport> Transport for Timed<'_, T> {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        self.time(|transport| transport.send(request))
    }
}

impl<S: Reads> Reads for Timed<'_, &mut S> {
    fn read(&self, cik: &str) -> Result<Option<Kept>, Unread> {
        self.inner.read(cik)
    }

    fn held(&self) -> Result<Vec<Held>, Unread> {
        self.inner.held()
    }

    fn query(&self, query: &Query) -> Result<vfi_store::Answer, Unread> {
        self.inner.query(query)
    }

    fn chosen(
        &self,
        metrics: &[Box<str>],
        premises: &vfi_contracts::analyze_store::Premises,
        wanted: &dyn Fn(&[Period]) -> Vec<Period>,
    ) -> Result<vfi_store::Chosen, Unread> {
        self.inner.chosen(metrics, premises, wanted)
    }
}

impl<S: Writes> Writes for Timed<'_, &mut S> {
    fn write(&mut self, handover: &HandOver, written: &str) -> Result<(), Unwritten> {
        self.time(|store| store.write(handover, written))
    }

    fn remove(&mut self, cik: &str) -> Result<bool, Unwritten> {
        self.time(|store| store.remove(cik))
    }
}

/// What one verdict says of its filer.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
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

    /// The ledger's own word for the verdict, which reads at the `stored`
    /// step as well as at the funnel's.
    fn word(self) -> &'static str {
        match self {
            Kind::GoesOn => "admitted",
            Kind::LeftOut => "rejected",
            Kind::NotJudged => "unjudged",
        }
    }
}

/// The clock, and the time spent in each part so far, at one moment.
struct Mark {
    at: Instant,
    spent: [Duration; PARTS],
}

/// One step's time, and what of it passed in each part.
struct StepTime {
    /// None where a call that carried a run on stopped before it recorded a
    /// verdict, so nothing says which step it was at.
    step: Option<Step>,
    /// Whether the step ended, or the call stopped in it.
    ended: bool,
    took: Duration,
    spent: [Duration; PARTS],
}

/// The facts a filer has where one size ends and the next begins.
const BOUNDS: [u64; 5] = [5_000, 10_000, 20_000, 30_000, 40_000];

/// What the filers of one size, or those counted apart, came to.
#[derive(Clone, Copy, Default)]
struct Group {
    filers: u64,
    facts: u64,
    periods: u64,
    facts_times_periods: u64,
    normalize: Duration,
    analyze: Duration,
}

/// The filers this call's facts step admitted, by how many facts each has.
#[derive(Default)]
struct Sizes {
    sizes: [Group; BOUNDS.len() + 1],
    /// Those with no periods in a verdict to read.
    apart: Group,
}

impl Sizes {
    fn add(&mut self, facts: u64, periods: Option<u64>, normalize: Duration, analyze: Duration) {
        let group = match periods {
            Some(_) => &mut self.sizes[BOUNDS.partition_point(|bound| *bound <= facts)],
            None => &mut self.apart,
        };
        let periods = periods.unwrap_or_default();
        group.filers += 1;
        group.facts += facts;
        group.periods += periods;
        group.facts_times_periods += facts * periods;
        group.normalize += normalize;
        group.analyze += analyze;
    }

    fn lines(&self, number: u64) -> String {
        let mut text = format!(
            "pass {number} · the facts step by size of filer, over the filers this call admitted \
             there:\n"
        );
        for (at, size) in self.sizes.iter().enumerate() {
            let named = match (at.checked_sub(1).map(|at| BOUNDS[at]), BOUNDS.get(at)) {
                (None, Some(under)) => format!("under {} facts", grouped(under)),
                (Some(from), Some(under)) => {
                    format!("{} to under {} facts", grouped(from), grouped(under))
                }
                (from, None) => format!("{} facts and above", grouped(from.unwrap_or_default())),
            };
            let _ = writeln!(
                text,
                "  {named}: {} filers, {} facts, {} periods, facts times periods {} · {}",
                grouped(size.filers),
                grouped(size.facts),
                grouped(size.periods),
                grouped(size.facts_times_periods),
                size.seconds()
            );
        }
        let _ = writeln!(
            text,
            "  counted apart, with no periods in their verdict: {} filers, {} facts · {}",
            grouped(self.apart.filers),
            grouped(self.apart.facts),
            self.apart.seconds()
        );
        text
    }
}

impl Group {
    fn seconds(&self) -> String {
        format!(
            "normalize {}, likeness and analyze {}",
            in_seconds(self.normalize.as_millis()),
            in_seconds(self.analyze.as_millis())
        )
    }
}

/// The filer whose facts `pass` was last handed, and what normalize and
/// likeness and analyze had taken by then.
struct Handed {
    filer: FilerKey,
    facts: u64,
    normalize: Duration,
    analyze: Duration,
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
    run: Run,
    judged: RefCell<BTreeMap<Step, BTreeMap<FilerKey, Kind>>>,
    /// The verdicts this call recorded, the latest for each filer at each
    /// step, with its rule name. Nothing read back is counted here.
    recorded: BTreeMap<Step, BTreeMap<FilerKey, (Kind, String)>>,
    /// The latest step of the funnel this call recorded a verdict at.
    at: Option<Step>,
    started: Instant,
    last_line: Instant,
    spending: Rc<Spending<'a>>,
    /// The end line of the step before, or the call's start.
    marked: Mark,
    /// The steps this call has ended, in order, and the one it stopped in.
    times: Vec<StepTime>,
    sizes: Sizes,
    /// None once its filer is in `sizes`.
    handed: Option<Handed>,
    /// Whether the pass asks EDGAR, and so counts its requests.
    asks: bool,
    tally: Rc<RefCell<Tally>>,
    out: &'a mut dyn Write,
}

impl<'a, L> Watched<'a, L> {
    fn new(
        ledger: L,
        run: Run,
        started: Instant,
        spending: Rc<Spending<'a>>,
        asks: bool,
        tally: Rc<RefCell<Tally>>,
        out: &'a mut dyn Write,
    ) -> Self {
        spending.begin(Work::Documents, started);
        Self {
            ledger,
            run,
            judged: RefCell::new(BTreeMap::new()),
            recorded: BTreeMap::new(),
            at: None,
            started,
            last_line: started,
            spending,
            marked: Mark {
                at: started,
                spent: [Duration::ZERO; PARTS],
            },
            times: Vec::new(),
            sizes: Sizes::default(),
            handed: None,
            asks,
            tally,
            out,
        }
    }

    /// The time since the last mark is `step`'s, up to `at`.
    fn mark(&mut self, step: Option<Step>, ended: bool, at: Instant) {
        self.spending.end(at);
        self.sized(None);
        let mark = Mark {
            at,
            spent: Part::ALL.map(|part| self.spending.so_far(part)),
        };
        self.times.push(StepTime {
            step,
            ended,
            took: mark.at.saturating_duration_since(self.marked.at),
            spent: array::from_fn(|part| mark.spent[part].saturating_sub(self.marked.spent[part])),
        });
        self.marked = mark;
    }

    /// The filer last handed on, if it is in no size yet, is counted with
    /// `periods` and the time spent on it since.
    fn sized(&mut self, periods: Option<u64>) {
        let Some(handed) = self.handed.take() else {
            return;
        };
        let since = |part, before| self.spending.so_far(part).saturating_sub(before);
        let normalize = since(Part::Normalize, handed.normalize);
        let analyze = since(Part::Analyze, handed.analyze);
        self.sizes.add(handed.facts, periods, normalize, analyze);
    }

    /// The lines by size of filer, where this call has a time for the facts
    /// step, and nothing where it has none.
    fn by_size(&self) -> String {
        let at_facts = |time: &StepTime| time.step == Some(Step::Facts);
        match self.times.iter().any(at_facts) {
            true => self.sizes.lines(self.run.pass.as_number()),
            false => String::new(),
        }
    }

    /// The call stopped, in the step it last recorded a verdict at. A new run
    /// with none stopped in the seed step.
    fn stopped(&mut self) {
        let step = self.at.or((!self.run.resumes).then_some(Step::Seed));
        self.mark(step, false, (self.spending.now)());
    }

    /// The filers whose company facts document this run read, the calls before
    /// a resume included: those the facts step judged either way.
    fn with_facts_read(&self) -> Vec<Cik> {
        let judged = self.judged.borrow();
        judged
            .get(&Step::Facts)
            .into_iter()
            .flatten()
            .filter(|(_, kind)| **kind != Kind::NotJudged)
            .filter_map(|(filer, _)| match filer {
                FilerKey::Cik(cik) => Some(*cik),
                FilerKey::Unresolved(_) => None,
            })
            .collect()
    }

    /// The progress line for the step this call is at. `ended` marks the
    /// line printed at that step's end.
    fn line(&mut self, ended: bool) {
        let Some(step) = self.at else {
            return;
        };
        let now = (self.spending.now)();
        self.last_line = now;
        if ended {
            self.mark(Some(step), true, now);
        }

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
        let sent = match (self.asks, tally.in_a_row) {
            (false, _) => "nothing sent".to_owned(),
            (true, 0) => format!("{} requests, none refused in a row", grouped(tally.sent)),
            (true, n) => format!("{} requests, {n} refused in a row", grouped(tally.sent)),
        };

        let _ = writeln!(
            self.out,
            "pass {} · {}{}: {} of {of} judged ({} go on, {} left out, {} not judged) · {sent} \
             · {}",
            self.run.pass.as_number(),
            named(step),
            if ended { " ended" } else { "" },
            grouped(all),
            grouped(goes_on),
            grouped(left_out),
            grouped(not_judged),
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
        let rule = verdict.verdict().reason().name().to_owned();
        let facts = count_judged_on(verdict.verdict(), FACTS);
        let periods = count_judged_on(verdict.verdict(), PERIODS);
        let spending = Rc::clone(&self.spending);
        spending.end((spending.now)());

        // `stored` verdicts fall inside the facts step and after it, and are
        // not a step of the funnel's own.
        if step != Step::Stored && self.at.is_none_or(|at| step > at) {
            if self.at.is_some() {
                self.line(true);
            }
            self.at = Some(step);
        }

        spending
            .call(&spending.ledger, || self.ledger.record(verdict))
            .0?;
        if step == Step::Stored && self.handed.as_ref().is_some_and(|on| on.filer == filer) {
            self.sized(periods);
        }
        self.recorded
            .entry(step)
            .or_default()
            .insert(filer.clone(), (kind, rule));
        self.judged
            .get_mut()
            .entry(step)
            .or_default()
            .insert(filer.clone(), kind);

        if (spending.now)().saturating_duration_since(self.last_line) >= BETWEEN_LINES {
            self.line(false);
        }
        // `pass` hands a filer's facts to normalize only once their verdict is
        // on record, and only where it admits the filer.
        if step == Step::Facts && kind == Kind::GoesOn {
            self.sized(None);
            self.handed = facts.map(|facts| Handed {
                filer,
                facts,
                normalize: spending.so_far(Part::Normalize),
                analyze: spending.so_far(Part::Analyze),
            });
            spending.begin(Work::Normalize, (spending.now)());
        }
        Ok(())
    }

    fn verdicts(&self, filer: &FilerKey) -> Result<Vec<Record>, Unkept> {
        let spending = &self.spending;
        let (verdicts, _) = spending.call(&spending.ledger, || self.ledger.verdicts(filer));
        let verdicts = verdicts?;
        let mut judged = self.judged.borrow_mut();
        for record in verdicts
            .iter()
            .filter(|record| record.when().pass() == self.run.pass)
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
/// out of a table and opens nothing. Each test keeps its store, its journal, its
/// kept folder and a copy of the registry in a directory of its own under the
/// system's temporary directory, outside the repository.
#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::collections::BTreeMap;
    use std::io::{self, Cursor};
    use std::path::{Path, PathBuf};
    use std::process::ExitCode;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use std::{env, fs, process};

    use vfi_analyze::rank::{Refusal, Request, Why};
    use vfi_analyze::settings::default_composite;
    use vfi_contracts::analyze_store::{
        self, HandOver, Metric, Names, Note, Noted, Notes, Outcome, Results, StatedOtherwise,
    };
    use vfi_contracts::canonical_concepts::{Concept, Period, Row};
    use vfi_corpus::{Halt, Pass, Run, Unpassed, Unranked, rank_stored};
    use vfi_fetch::funnel::Calendar;
    use vfi_fetch::kept::{self, Rereading};
    use vfi_fetch::ledger::{
        FilerKey, FilerLedger, Journal, Reason, Record, Ruleset, Step, Unkept, Verdict, When,
    };
    use vfi_fetch::{
        Cik, Cleared, Clock, DECLARATION_HEADER, Declaration, MAX_REQUESTS_PER_SECOND,
        MINIMUM_SPACING, Response, Transport,
    };
    use vfi_store::{LocalStore, Reads, Unread, Unwritten, Writes};

    use super::{
        Around, Asked, Asking, Documents, Operating, PROMPT, Part, Premises, Sizes, Spending,
        Spent, StepTime, Tally, Timed, Waited, Watched, Work, after_the_run, asking, completed,
        day_of, grouped, holdings, lasted, listen, locked, moment_of, number_at, passed, premised,
        ranked, read_arguments, run, step_times, stopped, turned_away, unpassed,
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
        /// When it was sent, by the driven clock.
        at: Instant,
        declared: Option<String>,
    }

    /// A clock that moves only as it is told to: the moment it stands at, and
    /// how far the next reading of it moves it on.
    #[derive(Clone)]
    struct Driven(Arc<Mutex<(Instant, Duration)>>);

    impl Driven {
        fn new() -> Self {
            Self(Arc::new(Mutex::new((Instant::now(), Duration::ZERO))))
        }

        fn at(&self) -> Instant {
            self.0.lock().expect("no case panics under this lock").0
        }

        fn on(&self, by: Duration) {
            self.0.lock().expect("no case panics under this lock").0 += by;
        }

        /// `by` passes once the clock has next been read.
        fn on_once_read(&self, by: Duration) {
            self.0.lock().expect("no case panics under this lock").1 = by;
        }

        /// The moment it stands at, `tick` passing after it.
        fn read(&self, tick: Duration) -> Instant {
            let mut held = self.0.lock().expect("no case panics under this lock");
            let at = held.0;
            let after = std::mem::take(&mut held.1);
            held.0 += tick + after;
            at
        }
    }

    /// What waiting for a turn does to the driven clock.
    #[derive(Clone, Copy)]
    enum Waits {
        /// Nothing, so a pace over it holds no request back.
        Never,
        /// Moves it to the moment waited for, where that is ahead.
        Until,
        /// The same, and then on by this much.
        Over(Duration),
    }

    /// The driven clock, as a pace is handed one.
    #[derive(Clone)]
    struct Turns {
        clock: Driven,
        waits: Waits,
    }

    impl Clock for Turns {
        fn now(&self) -> Instant {
            self.clock.at()
        }

        fn wait_until(&self, moment: Instant) {
            let until = moment.saturating_duration_since(self.clock.at());
            match self.waits {
                Waits::Never => {}
                Waits::Until => self.clock.on(until),
                Waits::Over(by) => self.clock.on(until + by),
            }
        }
    }

    /// A pass's world: answers, what was sent, a driven clock, the stop flag,
    /// and the directory the data and the registry copy are kept in.
    struct Case {
        dir: PathBuf,
        answers: Rc<RefCell<BTreeMap<String, Answer>>>,
        seen: Rc<RefCell<Vec<Seen>>>,
        clock: Driven,
        /// How far each request moves the clock on.
        tick: Duration,
        /// How far each reading of the clock moves it on.
        read_tick: Duration,
        /// How far each reading of the calendar moves the clock on.
        dated_tick: Duration,
        /// What the pace's waits do to the clock.
        waits: Waits,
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
            fs::create_dir(dir.join("kept")).expect("the kept folder can be made");
            copy(&committed(), &dir.join("registry"));
            if let Some((first, _)) = filers.first() {
                kind(&dir.join("registry"), *first);
            }

            let case = Self {
                dir,
                answers: Rc::default(),
                seen: Rc::default(),
                clock: Driven::new(),
                tick: Duration::ZERO,
                read_tick: Duration::ZERO,
                dated_tick: Duration::ZERO,
                waits: Waits::Never,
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

        /// Invented filer `cik` is assigned `operating`, and its facts are
        /// [`changed`]'s.
        fn operating(&self, cik: u64, changes: &[(&str, Option<&'static str>)]) {
            kind(&self.registry(), cik);
            self.reports(cik, changes);
        }

        /// Invented filer `cik`'s facts are [`changed`]'s, whatever kind the
        /// registry copy assigns it.
        fn reports(&self, cik: u64, changes: &[(&str, Option<&'static str>)]) {
            self.answer(
                &facts_url(cik),
                Answer::Status(200, facts_of(cik, &changed(changes))),
            );
        }

        /// Invented filer `cik` is one a pass holds with no rows: its facts
        /// carry no element any rule reads, so normalize finds no period for
        /// it, and the registry copy assigns it no kind.
        fn hold_with_no_rows(&self, cik: u64) {
            let file = self
                .registry()
                .join("filers")
                .join(format!("{cik:010}.toml"));
            if file.exists() {
                fs::remove_file(file).expect("the copy gives up a file");
            }
            self.answer(&facts_url(cik), Answer::Status(200, facts_of(cik, UNREAD)));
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

        fn kept(&self) -> PathBuf {
            self.dir.join("kept")
        }

        /// `head`, then every other argument, naming this case's paths, its
        /// kept folder named by `--kept`.
        fn full(&self, head: &[&str]) -> Vec<String> {
            self.naming(head, "--kept")
        }

        /// [`Case::full`], its kept folder named by `--from-kept`.
        fn from_kept(&self, head: &[&str]) -> Vec<String> {
            self.naming(head, "--from-kept")
        }

        fn naming(&self, head: &[&str], documents: &str) -> Vec<String> {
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
                documents.into(),
                text(&self.kept()),
            ] {
                given.push(word);
            }
            given
        }

        /// One start of the tool, `typed` at its terminal, at the moment `at`.
        fn start(&self, given: Vec<String>, typed: &str, at: u64) -> Started {
            self.begin(given, typed, at, false, || Ok(self.stand()))
        }

        fn stand(&self) -> Stand {
            Stand {
                answers: Rc::clone(&self.answers),
                seen: Rc::clone(&self.seen),
                clock: self.clock.clone(),
                tick: self.tick,
                stop: Arc::clone(&self.stop),
                stop_once: Rc::clone(&self.stop_once),
            }
        }

        /// One start of the tool with nothing typed at its terminal, at the
        /// moment `at`, handed a transport factory that fails the test if
        /// called. `stopped` sets the stop flag before the start, as a line
        /// typed at once would.
        fn reread(&self, given: Vec<String>, at: u64, stopped: bool) -> Started {
            self.begin(given, "", at, stopped, || -> io::Result<Stand> {
                panic!("a run over kept documents asked for a transport")
            })
        }

        fn begin(
            &self,
            given: Vec<String>,
            typed: &str,
            at: u64,
            stopped: bool,
            transport: impl FnOnce() -> io::Result<Stand>,
        ) -> Started {
            let before = self.seen.borrow().len();
            self.stop.store(stopped, Ordering::Relaxed);
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let now = || self.clock.read(self.read_tick);

            let code = run(
                given,
                Around {
                    typed: Cursor::new(typed.as_bytes().to_vec()),
                    out: &mut out,
                    err: &mut err,
                    calendar: Fixed {
                        at: UNIX_EPOCH + Duration::from_secs(at),
                        clock: self.clock.clone(),
                        tick: self.dated_tick,
                    },
                    now: &now,
                    pace: Turns {
                        clock: self.clock.clone(),
                        waits: self.waits,
                    },
                    stop: Arc::clone(&self.stop),
                },
                transport,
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

        /// Nothing is in the kept folder.
        fn nothing_kept(&self) -> bool {
            fs::read_dir(self.kept())
                .expect("the kept folder reads")
                .next()
                .is_none()
        }

        /// The file the record spells for `url` in the kept folder:
        /// `<host>/<path>.kept`.
        fn kept_file(&self, url: &str) -> PathBuf {
            let mut path = self.kept();
            for segment in url.strip_prefix("https://").expect("https").split('/') {
                path.push(segment);
            }
            let mut name = path.into_os_string();
            name.push(".kept");
            PathBuf::from(name)
        }

        /// What the kept folder holds of each kind, by fetch's own count.
        fn held_kept(&self) -> kept::Tally {
            kept::held(&self.kept()).expect("the kept folder reads")
        }

        /// The lines that count the documents kept for `urls`, each named
        /// once: the bytes received are those the case answers with, and the
        /// bytes on disk those of the files.
        fn counted(&self, urls: &[String]) -> String {
            let kind = |url: &str| match url {
                MAP => "the list",
                url if url.contains("-submissions-") => "overflow pages",
                url if url.contains("/submissions/") => "submissions documents",
                url if url.contains("/companyfacts/") => "company facts",
                _ => "other",
            };
            let mut lines = String::new();
            for named in [
                "the list",
                "submissions documents",
                "overflow pages",
                "company facts",
                "other",
            ] {
                let (mut files, mut received, mut on_disk) = (0_u64, 0, 0);
                for url in urls.iter().filter(|url| kind(url) == named) {
                    let answers = self.answers.borrow();
                    let Some(Answer::Status(200, body)) = answers.get(url) else {
                        panic!("{url} is answered with no document");
                    };
                    files += 1;
                    received += body.len();
                    on_disk += fs::metadata(self.kept_file(url)).expect("kept").len();
                }
                lines.push_str(&format!(
                    "  {named}: {} files, {} bytes as received, {} bytes on disk\n",
                    grouped(files),
                    grouped(received),
                    grouped(on_disk)
                ));
            }
            lines
        }

        /// What a pass that keeps prints of the documents it kept, `by_call`,
        /// and of those the folder holds, `held`, with `unread` files beside
        /// them that do not read.
        fn kept_lines(
            &self,
            number: u64,
            by_call: &[String],
            held: &[String],
            unread: u64,
        ) -> String {
            format!(
                "pass {number} · kept by this call, a document retrieved twice counted once:\n{}\
                 pass {number} · the kept folder now holds:\n{}  kept files that do not read, \
                 counted in no kind: {unread}\n",
                self.counted(by_call),
                self.counted(held)
            )
        }

        /// The run whose document is kept for `url`, read back through
        /// `Rereading`, or none where no document reads.
        fn kept_by(&self, url: &str) -> Option<u64> {
            let mut reading = Rereading::egress(
                self.kept(),
                UNIX_EPOCH + Duration::from_secs(AT + DAY),
                Instant::now,
            );
            reading.fetch(url).ok()?;
            reading.transport().runs().next().map(|run| run.as_number())
        }

        /// Every file under the kept folder, by path, with its bytes.
        fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
            every_file(&self.kept())
                .into_iter()
                .map(|path| {
                    let bytes = fs::read(&path).expect("a kept file reads");
                    (path, bytes)
                })
                .collect()
        }
    }

    /// A day, in seconds.
    const DAY: u64 = 86_400;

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
        clock: Driven,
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
                at: self.clock.at(),
                declared,
            });
            self.clock.on(self.tick);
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

    /// A calendar standing at one moment, each reading of which moves the
    /// driven clock on by `tick`.
    #[derive(Clone)]
    struct Fixed {
        at: SystemTime,
        clock: Driven,
        tick: Duration,
    }

    impl Calendar for Fixed {
        fn now(&self) -> SystemTime {
            self.clock.on(self.tick);
            self.at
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

    /// The registry copy at `root` assigns invented filer `cik` `operating`.
    fn kind(root: &Path, cik: u64) {
        assigned(root, cik, "operating");
    }

    /// The registry copy at `root` assigns invented filer `cik` the kind
    /// `named`.
    fn assigned(root: &Path, cik: u64, named: &str) {
        fs::write(
            root.join("filers").join(format!("{cik:010}.toml")),
            format!("# An invented filer.\n\ncik = \"{cik:010}\"\nkind = \"{named}\"\n"),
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
        facts_of(cik, REPORTED)
    }

    /// The current assets and liabilities each invented year's facts report
    /// where a test asks for them, as [`REPORTED`] reads.
    const CURRENT: &[Fact] = &[
        ("us-gaap", "AssetsCurrent", "USD", false, "900000"),
        ("us-gaap", "LiabilitiesCurrent", "USD", false, "400000"),
    ];

    type Fact = (&'static str, &'static str, &'static str, bool, &'static str);

    /// A fact under an element no rule of the committed registry names.
    const UNREAD: &[Fact] = &[("us-gaap", "AreaOfLand", "sqm", false, "900")];

    /// [`REPORTED`] and [`CURRENT`], with each tag `changed` names reported at
    /// its amount, or left out where it names none.
    fn changed(changed: &[(&str, Option<&'static str>)]) -> Vec<Fact> {
        REPORTED
            .iter()
            .chain(CURRENT)
            .filter_map(|&(taxonomy, tag, unit, over_the_year, value)| {
                match changed.iter().find(|(named, _)| *named == tag) {
                    Some((_, Some(amount))) => Some((taxonomy, tag, unit, over_the_year, *amount)),
                    Some((_, None)) => None,
                    None => Some((taxonomy, tag, unit, over_the_year, value)),
                }
            })
            .collect()
    }

    fn facts_of(cik: u64, reported: &[Fact]) -> String {
        let mut nested: BTreeMap<&str, BTreeMap<&str, Vec<String>>> = BTreeMap::new();
        for &(taxonomy, tag, _, over_the_year, value) in reported {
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
            reported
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
        let kept = case.snapshot();
        assert!(kept.len() > 1, "the folder holds documents: {kept:?}");
        for bytes in kept.into_values() {
            searched.push(("the kept folder", bytes));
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

        let mut urls = vec![MAP.to_owned()];
        for at in 1..=2 {
            urls.push(submissions_url(filer(at)));
            urls.push(facts_url(filer(at)));
        }
        let mut kept: Vec<String> = urls.iter().map(|url| text(&case.kept_file(url))).collect();
        kept.push(text(&case.kept().join("lock")));
        kept.sort();
        assert_eq!(every_file(&case.kept()), kept);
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
                documents: Documents::Keep(case.kept()),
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
            documents: Documents::Keep(PathBuf::from("../vfi-data/kept")),
        };
        let run = Run {
            pass: Pass::new(AT),
            resumes: false,
        };
        let onward = format!(
            "Nothing was removed. To carry on later:\n  cargo run --release -p vfi-corpus --bin \
             pass -- --resume {AT} --settings preset --registry registry --store \
             ../vfi-data/store --journal ../vfi-data/journal --kept ../vfi-data/kept"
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

    /// The heading of the steps' times.
    fn times_heading(number: u64) -> String {
        format!(
            "pass {number} · where each step's time went, from the end of the step before to its \
             own:\n"
        )
    }

    /// The parts of a step's time as they are printed, in order, after the
    /// time inside the transport.
    const AFTER_THE_TRANSPORT: [&str; 9] = [
        "the pace's waits",
        "keeping documents",
        "reading documents into facts or verdicts",
        "normalize",
        "the store's reads",
        "likeness and analyze",
        "the store's writes",
        "the ledger",
        "all else",
    ];

    /// The times of `steps`, each as printed, on a clock that stood still.
    fn no_time_at(number: u64, inside: &str, steps: &[&str]) -> String {
        let mut lines = times_heading(number);
        for step in steps {
            lines.push_str(&format!("  {step} · 0.000 s:\n"));
            for part in [inside].iter().chain(&AFTER_THE_TRANSPORT) {
                lines.push_str(&format!("    {part}: 0.000 s\n"));
            }
        }
        lines
    }

    /// The times of a completed pass on a clock that stood still.
    fn no_time(number: u64, inside: &str) -> String {
        no_time_at(number, inside, &["seed", "gate", "history", "facts"])
    }

    /// What the filers of one size came to: how many, their facts, their
    /// periods, the sum of facts times periods, and the milliseconds in
    /// normalize and in likeness and analyze.
    type OfSize = (u64, u64, u64, u64, u64, u64);

    /// The lines by size of filer: `sizes` by place, none in any other, and
    /// how many are counted `apart`, with their facts and their milliseconds.
    fn sizes_lines(number: u64, sizes: &[(usize, OfSize)], apart: (u64, u64, u64, u64)) -> String {
        let seconds = |normalize: u64, analyze: u64| {
            format!(
                "normalize {}.{:03} s, likeness and analyze {}.{:03} s",
                normalize / 1_000,
                normalize % 1_000,
                analyze / 1_000,
                analyze % 1_000
            )
        };
        let mut lines = format!(
            "pass {number} · the facts step by size of filer, over the filers this call admitted \
             there:\n"
        );
        for (at, named) in [
            "under 5,000 facts",
            "5,000 to under 10,000 facts",
            "10,000 to under 20,000 facts",
            "20,000 to under 30,000 facts",
            "30,000 to under 40,000 facts",
            "40,000 facts and above",
        ]
        .iter()
        .enumerate()
        {
            let (filers, facts, periods, product, normalize, analyze) = sizes
                .iter()
                .find(|(place, _)| *place == at)
                .map_or_else(Default::default, |(_, size)| *size);
            lines.push_str(&format!(
                "  {named}: {filers} filers, {} facts, {} periods, facts times periods {} \
                 · {}\n",
                grouped(facts),
                grouped(periods),
                grouped(product),
                seconds(normalize, analyze)
            ));
        }
        let (filers, facts, normalize, analyze) = apart;
        lines.push_str(&format!(
            "  counted apart, with no periods in their verdict: {filers} filers, {} facts · {}\n",
            grouped(facts),
            seconds(normalize, analyze)
        ));
        lines
    }

    /// The periods the store holds for the `n`th invented filer.
    fn periods_of(case: &Case, n: usize) -> u64 {
        let kept = LocalStore::open(&case.store())
            .expect("the store opens")
            .read(&ten(n))
            .expect("the store reads")
            .expect("the filer is held");
        kept.handover().results().len() as u64
    }

    /// The two times after a run that completed, on a clock that stood still.
    fn no_time_after(number: u64) -> String {
        after_the_run(number, Duration::ZERO, Duration::ZERO)
    }

    /// One step's times as printed, in milliseconds.
    #[derive(Debug)]
    struct Printed {
        /// The step, with ` · unfinished` where it is marked so.
        step: String,
        took: u64,
        /// Inside the transport, then [`AFTER_THE_TRANSPORT`]'s.
        parts: [u64; 10],
    }

    impl Printed {
        fn inside(&self) -> u64 {
            self.parts[0]
        }

        fn of(&self, part: &str) -> u64 {
            let at = AFTER_THE_TRANSPORT
                .iter()
                .position(|named| *named == part)
                .unwrap_or_else(|| panic!("no part is {part:?}"));
            self.parts[at + 1]
        }
    }

    /// Each step's times as printed.
    fn times(out: &str, number: u64, inside: &str) -> Vec<Printed> {
        let millis = |figure: &str| -> u64 {
            figure
                .strip_suffix(" s")
                .unwrap_or_else(|| panic!("{figure:?} is no time"))
                .replace(['.', ','], "")
                .parse()
                .expect("a figure to the millisecond")
        };
        let heading = times_heading(number);
        let from = out.find(&heading).expect("the times are printed") + heading.len();
        let lines: Vec<&str> = out[from..]
            .lines()
            .take_while(|line| line.starts_with("  "))
            .collect();
        lines
            .chunks(1 + 1 + AFTER_THE_TRANSPORT.len())
            .map(|lines| {
                let (step, took) = lines[0]
                    .trim()
                    .strip_suffix(':')
                    .and_then(|line| line.rsplit_once(" · "))
                    .expect("a step and its time");
                let mut parts = [0; 10];
                let named = [inside].into_iter().chain(AFTER_THE_TRANSPORT);
                assert_eq!(lines.len(), 1 + parts.len(), "{out}");
                for ((part, line), named) in parts.iter_mut().zip(&lines[1..]).zip(named) {
                    let (label, figure) = line.trim().split_once(": ").expect("a part");
                    assert_eq!(label, named, "{out}");
                    *part = millis(figure);
                }
                Printed {
                    step: step.to_owned(),
                    took: millis(took),
                    parts,
                }
            })
            .collect()
    }

    /// The parts sum to the step's time.
    fn parts_sum(times: &[Printed]) {
        for time in times {
            assert_eq!(time.took, time.parts.iter().sum::<u64>(), "{time:?}");
        }
    }

    /// The parts sum to the step's time, and the steps' times run from one end
    /// line to the next.
    fn times_agree(out: &str, times: &[Printed]) {
        parts_sum(times);
        let ends: Vec<(String, u64)> = progress(out)
            .into_iter()
            .filter(|(_, ended, _)| *ended)
            .map(|(step, _, seconds)| (step, seconds))
            .collect();
        assert_eq!(ends.len(), times.len(), "{out}");
        let mut since = 0;
        for (time, (ended, seconds)) in times.iter().zip(&ends) {
            since += time.took;
            assert_eq!((&time.step, since / 1_000), (ended, *seconds), "{out}");
        }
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

    /// The one invented filer a pass holds with no rows.
    fn held_with_no_rows() -> u64 {
        filer(9)
    }

    /// The ten digits of the `n`th invented filer.
    fn ten(n: usize) -> String {
        format!("{:010}", filer(n))
    }

    /// What a completed call printed from its "completed." line on.
    fn report(out: &str) -> &str {
        let at = out.find(" completed.\n").expect("the pass completed");
        let line = out[..at].rfind('\n').map_or(0, |at| at + 1);
        &out[line..]
    }

    /// The method version every invented filer here is written under.
    fn method_version(case: &Case) -> String {
        LocalStore::open(&case.store())
            .expect("the store opens")
            .held()
            .expect("the store reads")[0]
            .premises()
            .method_version()
            .to_string()
    }

    /// Two operating filers that are scored, one operating filer whose facts
    /// leave out its total liabilities, one whose total assets are unknown, and
    /// the filer held with no rows.
    fn reported(test: &str) -> Case {
        let mut filers = filers(4, |_| Behaves::Admitted);
        filers.push((held_with_no_rows(), Behaves::Admitted));
        let case = Case::new(test, &filers);
        case.operating(filer(1), &[]);
        case.operating(filer(2), &[("NetIncomeLoss", Some("200000"))]);
        case.operating(filer(3), &[("Liabilities", None)]);
        case.operating(filer(4), &[("Assets", None)]);
        case.hold_with_no_rows(held_with_no_rows());
        case
    }

    #[test]
    fn a_completed_pass_prints_the_run_its_verdicts_the_store_and_the_default_ranking() {
        let case = reported("whole");
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert_eq!(started.sent.len(), 21);

        let mut all = vec![MAP.to_owned()];
        for cik in (1..=4).map(filer).chain([held_with_no_rows()]) {
            all.push(submissions_url(cik));
            all.push(facts_url(cik));
        }
        let expected = format!(
            "pass {AT} completed.
pass {AT} · this call took 0 s · 21 requests sent, 0 of them brought no document
{kept}{times}{sizes}pass {AT} · the verdicts this call recorded, by step, kind and rule:
  seed · admitted · the entry names the filer EDGAR keys it under: 5
  gate · admitted · files its annual report as a domestic filer: 5
  history · admitted · the filings EDGAR publishes for this filer were retrieved: 5
  facts · admitted · the facts EDGAR publishes for this filer were retrieved: 5
  stored · admitted · written: 5
pass {AT} · the store: 5 held, 4 with rows and 1 with none; this run wrote 5 and left 0 unchanged
pass {AT} · the default ranking as of 2030-03-04, under the premises filer {one} was written with, method version {version}:
  2 scored:
    place 1 · {two} · year 2029-01-01 to 2029-12-31 · score 0.75 · return_on_assets 0.1 (share 1), liabilities_to_assets 0.4 (share 0.5), current_ratio 2.25 (share 0.5)
    place 2 · {one} · year 2029-01-01 to 2029-12-31 · score 0.25 · return_on_assets 0.06 (share 0), liabilities_to_assets 0.4 (share 0.5), current_ratio 2.25 (share 0.5)
  scored companies carrying the note stated_otherwise, counted over the figures this ranking scored and no other figure a company holds:
    other_sign: 0
    other_size: 0
    either shape, a company carrying both counted once: 0
  3 listed apart, counted by reason:
    no year: 1
    liabilities_to_assets absent, input_unknown: 2
    return_on_assets absent, input_unknown: 1
pass {AT} · no total for liabilities at the year read: 1, counted over the filers the pass admitted that the registry assigns `operating`, and those it admitted that have no kind and whose current_ratio has a figure at the year read. For a filer with no kind, \"operating\" here means \"reports current assets and current liabilities\", and is not a kind; one whose current liabilities are zero has no figure for its current_ratio and falls outside
  such filers held with rows: 4
  held filers with no kind: 1
    of them, holding rows: 0
    of those, scored by the default ranking: 0
    of those, listed apart with current_ratio absent, input_unknown: 0
{none}",
            none = last_lines(AT, 5, &[]),
            kept = case.kept_lines(AT, &all, &all, 0),
            times = no_time(AT, "on the wire"),
            sizes = {
                let periods = (1..=4).map(|n| periods_of(&case, n)).collect::<Vec<_>>();
                let times_facts = 24 * (periods[0] + periods[1]) + 22 * (periods[2] + periods[3]);
                let small = (5, 94, periods.iter().sum(), times_facts, 0, 0);
                sizes_lines(AT, &[(0, small)], (0, 0, 0, 0))
            },
            one = ten(1),
            two = ten(2),
            version = method_version(&case),
        );
        assert_eq!(report(&started.out), expected);
    }

    #[test]
    fn nothing_is_sent_after_a_pass_completes() {
        let case = Case::new("after", &filers(2, |_| Behaves::Admitted));
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(started.out.contains("the default ranking as of"));

        let (one, two) = (filer(1), filer(2));
        assert_eq!(
            started.sent,
            [
                MAP.to_owned(),
                submissions_url(one),
                submissions_url(two),
                submissions_url(one),
                submissions_url(two),
                facts_url(one),
                submissions_url(one),
                facts_url(two),
                submissions_url(two),
            ]
        );
        assert!(started.out.contains(&format!(
            "· {} requests sent, 0 of them brought no document",
            started.sent.len()
        )));
    }

    #[test]
    fn a_new_call_and_a_resumed_call_each_print_their_own_time_and_requests() {
        let mut case = Case::new(
            "time",
            &filers(4, |at| match at {
                3 => Behaves::Refused(404),
                _ => Behaves::Admitted,
            }),
        );
        case.tick = Duration::from_secs(20);
        case.stop_once_sent(submissions_url(filer(2)));

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert!(started.out.contains(&format!(
            "pass {AT} · this call took 1 min 0 s · 3 requests sent, 0 of them brought no \
             document\n"
        )));

        let resumed = case.start(case.full(&["--resume", &AT.to_string()]), &typed(), AT + 60);
        assert_eq!(resumed.code, ExitCode::SUCCESS, "{}", resumed.said());
        let took = lasted(Duration::from_secs(20 * resumed.sent.len() as u64));
        assert!(
            resumed.out.contains(&format!(
                "pass {AT} completed.\npass {AT} · this call took {took}, its own time alone: it \
                 carried the run on, and the run's earlier calls printed theirs when they \
                 stopped · {} requests sent, 1 of them brought no document\n",
                resumed.sent.len()
            )),
            "{}",
            resumed.out
        );
    }

    #[test]
    fn the_verdicts_are_counted_by_step_kind_and_rule() {
        let case = Case::new(
            "table",
            &filers(5, |at| match at {
                2 | 4 => Behaves::Foreign,
                3 => Behaves::Refused(404),
                _ => Behaves::Admitted,
            }),
        );
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(
            started.out.contains(&format!(
                "pass {AT} · the verdicts this call recorded, by step, kind and rule:
  seed · admitted · the entry names the filer EDGAR keys it under: 5
  gate · admitted · files its annual report as a domestic filer: 2
  gate · rejected · files its annual report as a foreign private issuer: 2
  gate · unjudged · the metadata did not arrive: 1
  history · admitted · the filings EDGAR publishes for this filer were retrieved: 2
  facts · admitted · the facts EDGAR publishes for this filer were retrieved: 2
  stored · admitted · written: 2
pass {AT} · the store: 2 held"
            )),
            "{}",
            started.out
        );
    }

    /// Neither the store nor the ranking is in what a stopped call printed.
    fn neither_store_nor_ranking(out: &str) {
        for part in [
            "the store:",
            "the default ranking",
            "no total for liabilities",
            "nothing was ranked",
        ] {
            assert!(!out.contains(part), "{part:?} in {out}");
        }
    }

    #[test]
    fn a_call_stopped_by_a_typed_line_prints_its_own_verdicts_and_no_store_or_ranking() {
        let case = Case::new("stopped-typed", &filers(4, |_| Behaves::Admitted));
        case.stop_once_sent(submissions_url(filer(2)));

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        let kept = [
            MAP.to_owned(),
            submissions_url(filer(1)),
            submissions_url(filer(2)),
        ];
        assert!(
            started.out.contains(&format!(
                "pass {AT} · this call took 0 s · 3 requests sent, 0 of them brought no document
{kept}{times}pass {AT} · the verdicts this call recorded, by step, kind and rule:
  seed · admitted · the entry names the filer EDGAR keys it under: 4
  gate · admitted · files its annual report as a domestic filer: 2
pass {AT} stopped: a line was typed",
                kept = case.kept_lines(AT, &kept, &kept, 0),
                times = no_time_at(AT, "on the wire", &["seed", "gate · unfinished"]),
            )),
            "{}",
            started.out
        );
        neither_store_nor_ranking(&started.out);
    }

    #[test]
    fn a_call_stopped_by_the_count_of_misses_prints_its_own_verdicts_and_no_store_or_ranking() {
        let (case, started) = after_a_pass_that_wrote("stopped-misses", Behaves::Refused(403));
        let number = AT + 60;
        assert!(
            started.out.contains(&format!(
                "pass {number} · this call took 0 s · {sent} requests sent, {LIMIT} of them \
                 brought no document
pass {number} · kept by this call, a document retrieved twice counted once:
{by_call}pass {number} · the kept folder now holds:
",
                sent = LIMIT + 1,
                by_call = case.counted(&[MAP.to_owned()]),
            )),
            "{}",
            started.out
        );
        assert!(
            started.out.contains(&format!(
                "  kept files that do not read, counted in no kind: 0
{times}pass {number} · the verdicts this call recorded, by step, kind and rule:
  seed · admitted · the entry names the filer EDGAR keys it under: {seeded}
  gate · unjudged · the metadata did not arrive: {LIMIT}
pass {number} stopped: {LIMIT} requests in a row brought no document.",
                seeded = LIMIT + 2,
                times = no_time_at(number, "on the wire", &["seed", "gate · unfinished"]),
            )),
            "{}",
            started.out
        );
        neither_store_nor_ranking(&started.out);
    }

    #[test]
    fn the_store_is_counted_held_with_and_without_rows_written_and_left_unchanged() {
        let case = Case::new("store", &filers(2, |_| Behaves::Admitted));
        case.operating(filer(1), &[]);
        case.operating(filer(2), &[]);
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());

        case.answer(
            MAP,
            Answer::Status(
                200,
                map(&[
                    (filer(1), Behaves::Admitted),
                    (filer(2), Behaves::Admitted),
                    (held_with_no_rows(), Behaves::Admitted),
                ]),
            ),
        );
        case.behaves(held_with_no_rows(), Behaves::Admitted);
        case.hold_with_no_rows(held_with_no_rows());
        case.operating(filer(2), &[("NetIncomeLoss", Some("200000"))]);

        let second = case.start(case.full(&["--new"]), &typed(), AT + 60);
        assert_eq!(second.code, ExitCode::SUCCESS, "{}", second.said());
        assert!(
            second.out.contains(&format!(
                "pass {} · the store: 3 held, 2 with rows and 1 with none; this run wrote 2 and \
                 left 1 unchanged\n",
                AT + 60
            )),
            "{}",
            second.out
        );
        assert!(second.out.contains("  stored · admitted · unchanged: 1\n"));
        assert!(second.out.contains("  stored · admitted · written: 2\n"));
    }

    /// Rewrites the filer `cik` store holds under its premises with the
    /// method version `more` above its own.
    fn rewritten_under_other_premises(store: &mut LocalStore, cik: &str, more: u32) {
        let kept = store.read(cik).expect("reads").expect("held");
        let handover = kept.handover();
        let premises = analyze_store::Premises::under(
            handover
                .premises()
                .method_version()
                .checked_add(more)
                .expect("a small version"),
            handover.premises().settings().to_vec(),
        )
        .expect("each name once");
        let handover = HandOver::of(
            handover.history().clone(),
            handover.prices().clone(),
            premises,
            handover.results().to_vec(),
        )
        .expect("one filer, each period once");
        store.write(&handover, kept.written()).expect("written");
    }

    /// Records by hand a `stored` verdict for the `n`th invented filer under
    /// run `number`, as the pass's own rules would name it.
    fn stored_by_hand(journal: &mut Journal, n: usize, number: u64, verdict: Verdict) {
        let key = FilerKey::Cik(Cik::new(filer(n)));
        let last = journal
            .verdicts(&key)
            .expect("reads")
            .pop()
            .expect("the filer has a record");
        let record = Record::new(
            last.filer().clone(),
            Step::Stored,
            verdict,
            last.source().clone(),
            When::new(
                UNIX_EPOCH + Duration::from_secs(number),
                Pass::new(number),
                Ruleset::version(1),
            ),
        );
        journal.record(record).expect("recorded");
    }

    #[test]
    fn the_premises_are_the_first_held_filers_whose_latest_stored_verdict_this_run_admitted() {
        let case = Case::new("premises", &filers(3, |_| Behaves::Admitted));
        for at in 1..=3 {
            case.operating(filer(at), &[]);
        }
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());

        let mut store = LocalStore::open(&case.store()).expect("the store opens");
        rewritten_under_other_premises(&mut store, &ten(1), 1);
        rewritten_under_other_premises(&mut store, &ten(2), 2);

        // The first filer's latest `stored` verdict stays the earlier run's;
        // the second's is this run's and not Admitted.
        let this_run = AT + 60;
        let mut journal = Journal::at(case.journal()).expect("the journal opens");
        stored_by_hand(
            &mut journal,
            2,
            this_run,
            Verdict::Unjudged(Reason::new("kept", "unjudged at", "metadata")),
        );
        stored_by_hand(
            &mut journal,
            3,
            this_run,
            Verdict::Admitted(Reason::new("unchanged", "rows written", "invented")),
        );

        let held = holdings(&store, &journal).expect("reads");
        let chosen = premised(&held, Pass::new(this_run)).expect("one is admitted");
        assert_eq!(chosen.held.cik(), ten(3));
        assert_ne!(chosen.held.premises(), held[0].held.premises());
        assert_ne!(chosen.held.premises(), held[1].held.premises());

        let mut out = Vec::new();
        completed(
            &mut out,
            &store,
            &journal,
            &case.registry(),
            Pass::new(this_run),
            "2030-03-04",
        )
        .expect("the report reads");
        let out = String::from_utf8(out).expect("text");
        assert!(
            out.contains(&format!(
                "the default ranking as of 2030-03-04, under the premises filer {} was written \
                 with, method version {}:\n  none was scored: one company only would be, and \
                 with no other no share is defined\n    {} · year",
                ten(3),
                chosen.held.premises().method_version(),
                ten(3)
            )),
            "{out}"
        );
    }

    #[test]
    fn a_run_that_admitted_no_filer_at_stored_says_so_and_ranks_nothing() {
        let case = Case::new("unranked", &filers(1, |_| Behaves::Admitted));
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());

        case.behaves(filer(1), Behaves::Refused(404));
        let second = case.start(case.full(&["--new"]), &typed(), AT + 60);
        assert_eq!(second.code, ExitCode::SUCCESS, "{}", second.said());
        assert!(
            second.out.ends_with(&format!(
                "pass {number} · the store: 1 held, 1 with rows and 0 with none; this run wrote 0 \
                 and left 0 unchanged\npass {number} · no filer held has a stored \
                 verdict this run admitted, so there are no premises to rank under, and nothing \
                 was ranked.\n{none}",
                number = AT + 60,
                none = last_lines(AT + 60, 0, &[])
            )),
            "{}",
            second.out
        );
    }

    #[test]
    fn the_as_of_date_is_the_day_the_pass_completed_in_utc() {
        for (seconds, day) in [
            (0, "1970-01-01"),
            (1_835_442_855, "2028-02-29"),
            (1_893_455_999, "2029-12-31"),
            (1_893_456_000, "2030-01-01"),
            (AT, "2030-03-04"),
        ] {
            assert_eq!(day_of(UNIX_EPOCH + Duration::from_secs(seconds)), day);
        }
        assert_eq!(day_of(UNIX_EPOCH - Duration::from_millis(1)), "1969-12-31");

        let case = Case::new("as-of", &filers(1, |_| Behaves::Admitted));
        let started = case.start(
            case.full(&["--new", "--new-store"]),
            &typed(),
            1_893_455_999,
        );
        assert!(
            started
                .out
                .contains("the default ranking as of 2029-12-31, under"),
            "{}",
            started.out
        );
    }

    #[test]
    fn the_only_company_that_would_be_scored_is_told_apart_from_none() {
        let case = Case::new(
            "only",
            &[
                (filer(1), Behaves::Admitted),
                (held_with_no_rows(), Behaves::Admitted),
            ],
        );
        case.operating(filer(1), &[]);
        case.hold_with_no_rows(held_with_no_rows());
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert!(
            started.out.contains(&format!(
                "  none was scored: one company only would be, and with no other no share is \
                 defined\n    {} · year 2029-01-01 to 2029-12-31 · return_on_assets 0.06, \
                 liabilities_to_assets 0.4, current_ratio 2.25\n  1 listed apart, counted by \
                 reason:\n    no year: 1\n",
                ten(1)
            )),
            "{}",
            started.out
        );
    }

    #[test]
    fn a_ranking_that_scored_none_says_so_and_counts_each_reason() {
        let case = Case::new("none", &filers(2, |_| Behaves::Admitted));
        case.hold_with_no_rows(filer(2));
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert!(
            started.out.contains(
                "  none was scored\n  2 listed apart, counted by reason:\n    no year: 1\n    \
                 current_ratio absent, input_unknown: 1\n"
            ),
            "{}",
            started.out
        );
    }

    #[test]
    fn a_ranking_refused_is_told_in_the_librarys_words() {
        let case = Case::new(
            "refused-ranking",
            &[(held_with_no_rows(), Behaves::Admitted)],
        );
        case.hold_with_no_rows(held_with_no_rows());
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());

        let refused = Unranked::Refused(Refusal::Unheld {
            metrics: vec![
                "current_ratio".into(),
                "liabilities_to_assets".into(),
                "return_on_assets".into(),
            ],
        });
        assert!(
            started.out.ends_with(&format!(
                "method version {version}:\n  nothing was ranked: {refused}\n{none}",
                version = method_version(&case),
                none = last_lines(AT, 1, &[])
            )),
            "{}",
            started.out
        );
    }

    /// The year every invented filer here is read at.
    fn year_read() -> Period {
        Period::Duration {
            start: "2029-01-01".into(),
            end: YEAR_END.into(),
        }
    }

    /// Invented filer `cik` is assigned `operating`, and its facts are
    /// [`changed`]'s by `changes` with its net income stated twice in each
    /// filing: `continuing` under the element the registry reads exactly, and
    /// `total` under the one it keeps beside.
    fn states_two_profits(
        case: &Case,
        cik: u64,
        continuing: &'static str,
        total: &'static str,
        changes: &[(&str, Option<&'static str>)],
    ) {
        let mut changes = changes.to_vec();
        changes.push(("NetIncomeLoss", Some(total)));
        let mut facts = changed(&changes);
        facts.push((
            "us-gaap",
            "IncomeLossFromContinuingOperations",
            "USD",
            true,
            continuing,
        ));
        kind(&case.registry(), cik);
        case.answer(&facts_url(cik), Answer::Status(200, facts_of(cik, &facts)));
    }

    /// The shapes of the notes the `n`th invented filer's kept hand-over holds
    /// on its figure of `metric` at `period`, as the contract names them.
    fn shapes_kept(
        store: &LocalStore,
        n: usize,
        metric: &str,
        period: &Period,
    ) -> Vec<&'static str> {
        let kept = store.read(&ten(n)).expect("reads").expect("held");
        let outcome = kept
            .handover()
            .results()
            .iter()
            .filter(|results| results.period() == period)
            .flat_map(|results| results.metrics())
            .find(|each| *each.name == *metric)
            .map(|each| &each.outcome)
            .expect("computed at the period");
        let Outcome::Value { notes, .. } = outcome else {
            panic!("{metric} has no figure: {outcome:?}");
        };
        notes
            .each()
            .map(|note| match note.names() {
                Noted::StatedOtherwise {
                    stated_otherwise: StatedOtherwise::OtherSign { .. },
                } => "other_sign",
                Noted::StatedOtherwise {
                    stated_otherwise: StatedOtherwise::OtherSize { .. },
                } => "other_size",
            })
            .collect()
    }

    /// Rewrites the `n`th invented filer store holds so that its figure of
    /// `metric` at `period` carries a note made by each of `shapes`, naming
    /// its net income over the year read. No figure moves.
    fn noted_by_hand(
        store: &mut LocalStore,
        n: usize,
        metric: &str,
        period: &Period,
        shapes: &[fn(&Row, Concept) -> Option<Note>],
    ) {
        let kept = store.read(&ten(n)).expect("reads").expect("held");
        let handover = kept.handover();
        let year = handover
            .history()
            .periods()
            .iter()
            .find(|row| *row.period() == year_read())
            .expect("the year is a row of the history");
        let notes: Vec<Note> = shapes
            .iter()
            .map(|shape| {
                shape(year, Concept::NetIncome).expect("net income was read with a figure beside")
            })
            .collect();
        let results = handover
            .results()
            .iter()
            .map(|results| {
                let metrics = results
                    .metrics()
                    .iter()
                    .map(|each| match &each.outcome {
                        Outcome::Value { figure, .. }
                            if *each.name == *metric && results.period() == period =>
                        {
                            Metric {
                                name: each.name.clone(),
                                outcome: Outcome::Value {
                                    figure: figure.clone(),
                                    notes: Notes::of(notes.clone()).expect("each note once"),
                                },
                            }
                        }
                        _ => each.clone(),
                    })
                    .collect();
                Results::at(results.period().clone(), metrics).expect("each metric once")
            })
            .collect();
        let handover = HandOver::of(
            handover.history().clone(),
            handover.prices().clone(),
            handover.premises().clone(),
            results,
        )
        .expect("one filer, each period once");
        store.write(&handover, kept.written()).expect("written");
    }

    /// The lines that count the scored companies carrying the note, as
    /// printed.
    fn note_counts(other_sign: usize, other_size: usize, either: usize) -> String {
        format!(
            "  scored companies carrying the note stated_otherwise, counted over the figures this \
             ranking scored and no other figure a company holds:\n    other_sign: \
             {other_sign}\n    other_size: {other_size}\n    either shape, a company carrying \
             both counted once: {either}\n"
        )
    }

    #[test]
    fn the_scored_companies_carrying_the_note_are_counted_once_under_each_shape_and_in_either() {
        let case = Case::new("notes", &filers(4, |_| Behaves::Admitted));
        states_two_profits(&case, filer(1), "60000", "-45000", &[]);
        states_two_profits(&case, filer(2), "90000", "120000", &[]);
        states_two_profits(&case, filer(3), "-70000", "20000", &[]);
        case.operating(filer(4), &[]);
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());

        // As analyze wrote them: one shape for each company whose two profits
        // differ, on the one figure of the three that reads net income.
        let mut store = LocalStore::open(&case.store()).expect("the store opens");
        let at_year_end = Period::Instant {
            at: YEAR_END.into(),
        };
        for (n, shapes) in [
            (1, &["other_sign"][..]),
            (2, &["other_size"]),
            (3, &["other_sign"]),
            (4, &[]),
        ] {
            assert_eq!(
                shapes_kept(&store, n, "return_on_assets", &year_read()),
                shapes,
                "{n}"
            );
            assert!(shapes_kept(&store, n, "current_ratio", &at_year_end).is_empty());
        }
        assert!(
            started.out.contains(&format!(
                "{}  0 listed apart, counted by reason:\n",
                note_counts(2, 1, 3)
            )),
            "{}",
            started.out
        );

        // The third then carries `other_sign` on two of its scored figures
        // and `other_size` on one.
        noted_by_hand(
            &mut store,
            3,
            "current_ratio",
            &at_year_end,
            &[Note::other_sign, Note::other_size],
        );
        assert_eq!(
            shapes_kept(&store, 3, "current_ratio", &at_year_end),
            ["other_sign", "other_size"]
        );
        let journal = Journal::at(case.journal()).expect("the journal opens");
        let mut out = Vec::new();
        completed(
            &mut out,
            &store,
            &journal,
            &case.registry(),
            Pass::new(AT),
            "2030-03-04",
        )
        .expect("the report reads");
        let out = String::from_utf8(out).expect("text");
        assert!(out.contains("  4 scored:\n"), "{out}");
        assert!(
            out.contains(&format!(
                "{}  0 listed apart, counted by reason:\n",
                note_counts(2, 2, 3)
            )),
            "{out}"
        );
    }

    #[test]
    fn a_note_on_a_figure_the_request_does_not_rank_is_not_counted_and_a_screen_alone_counts_none()
    {
        let case = Case::new("notes-unranked", &filers(3, |_| Behaves::Admitted));
        states_two_profits(&case, filer(1), "60000", "-45000", &[]);
        states_two_profits(&case, filer(2), "90000", "120000", &[]);
        case.operating(filer(3), &[]);
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(
            started.out.contains(&note_counts(1, 1, 2)),
            "{}",
            started.out
        );

        let store = LocalStore::open(&case.store()).expect("the store opens");
        let mut request = Request {
            as_of: "2030-03-04".into(),
            premises: store.held().expect("reads")[0].premises().clone(),
            screen: Vec::new(),
            ranking: Some(default_composite()),
        };
        let ranking = request.ranking.as_mut().expect("a ranking");
        ranking
            .criteria
            .retain(|criterion| *criterion.metric != *"return_on_assets");
        assert_eq!(ranking.criteria.len(), 2);

        let text = ranked(&rank_stored(&store, &request).expect("ranked"));
        assert!(text.starts_with("  3 scored:\n"), "{text}");
        assert!(!text.contains("return_on_assets"), "{text}");
        assert!(
            text.ends_with(&format!(
                "{}  0 listed apart, counted by reason:\n",
                note_counts(0, 0, 0)
            )),
            "{text}"
        );
        assert_eq!(
            shapes_kept(&store, 1, "return_on_assets", &year_read()),
            ["other_sign"]
        );
        assert_eq!(
            shapes_kept(&store, 2, "return_on_assets", &year_read()),
            ["other_size"]
        );

        request.ranking = None;
        let text = ranked(&rank_stored(&store, &request).expect("screened"));
        assert!(text.starts_with("  3 passing:\n"), "{text}");
        assert!(!text.contains("stated_otherwise"), "{text}");
    }

    #[test]
    fn a_company_listed_apart_whose_stored_figure_carries_the_note_is_not_counted() {
        let case = Case::new("notes-apart", &filers(3, |_| Behaves::Admitted));
        case.operating(filer(1), &[]);
        case.operating(filer(2), &[]);
        states_two_profits(&case, filer(3), "60000", "-45000", &[("Liabilities", None)]);
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(
            started
                .out
                .contains(&format!("  2 scored:\n    place 1 · {} · ", ten(1))),
            "{}",
            started.out
        );
        assert!(
            started.out.contains(&format!(
                "{}  1 listed apart, counted by reason:\n    liabilities_to_assets absent, \
                 input_unknown: 1\n",
                note_counts(0, 0, 0)
            )),
            "{}",
            started.out
        );

        let store = LocalStore::open(&case.store()).expect("the store opens");
        assert_eq!(
            shapes_kept(&store, 3, "return_on_assets", &year_read()),
            ["other_sign"]
        );
    }

    #[test]
    fn the_one_company_only_that_carries_the_note_is_printed_with_no_count() {
        let case = Case::new("notes-only", &filers(1, |_| Behaves::Admitted));
        states_two_profits(&case, filer(1), "60000", "-45000", &[]);
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(
            started.out.contains(
                "return_on_assets 0.03, liabilities_to_assets 0.4, current_ratio 2.25\n  0 \
                 listed apart, counted by reason:\n"
            ),
            "{}",
            started.out
        );
        assert!(!started.out.contains("stated_otherwise"), "{}", started.out);

        let store = LocalStore::open(&case.store()).expect("the store opens");
        assert_eq!(
            shapes_kept(&store, 1, "return_on_assets", &year_read()),
            ["other_sign"]
        );
    }

    #[test]
    fn the_liabilities_count_reads_the_kept_hand_over_and_not_the_rankings_reason() {
        let case = reported("liabilities");
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(
            started.out.contains(&format!(
                "pass {AT} · no total for liabilities at the year read: 1, counted over the \
                 filers the pass admitted that the registry assigns `operating`, and those it \
                 admitted that have no kind and whose current_ratio has a figure at the year \
                 read. For a filer with no kind, \"operating\" here means \"reports current \
                 assets and current liabilities\", and is not a kind; one whose current \
                 liabilities are zero has no figure for its current_ratio and falls outside\n  \
                 such filers held with rows: 4\n  held filers with no kind: 1\n"
            )),
            "{}",
            started.out
        );

        // What a pass gives a filer whose facts no rule reads: held, with no
        // rows, and listed apart with no year.
        let store = LocalStore::open(&case.store()).expect("the store opens");
        let no_rows = format!("{:010}", held_with_no_rows());
        let kept = store.read(&no_rows).expect("reads").expect("held");
        assert!(kept.handover().results().is_empty());
        let request = Request {
            as_of: "2030-03-04".into(),
            premises: kept.handover().premises().clone(),
            screen: Vec::new(),
            ranking: Some(default_composite()),
        };
        let answer = rank_stored(&store, &request).expect("ranked");
        let apart = |cik: &str| {
            answer
                .apart
                .iter()
                .find(|apart| *apart.cik == *cik)
                .expect("listed apart")
        };
        let held = apart(&no_rows);
        assert_eq!(held.read, None);
        assert_eq!(
            held.reasons,
            [Why::NoYear {
                passed_over: Vec::new()
            }]
        );

        // Both are listed apart for the same reason, and only the first
        // states no total for liabilities.
        for n in [3, 4] {
            assert!(
                apart(&ten(n)).reasons.iter().any(|why| matches!(
                    why,
                    Why::Struck { metric, struck: vfi_analyze::rank::Struck::Absent { reasons } }
                        if **metric == *"liabilities_to_assets"
                            && reasons.iter().map(|reason| &**reason).eq(["input_unknown"])
                )),
                "{n}: {:?}",
                apart(&ten(n))
            );
        }
    }

    /// The names of the outcome of `liabilities_to_assets` the `n`th invented
    /// filer's kept hand-over holds at `at`.
    fn liabilities_named(store: &LocalStore, n: usize, at: &str) -> Vec<Names> {
        named(store, n, "liabilities_to_assets", at)
    }

    /// The names of the outcome of `metric` the `n`th invented filer's kept
    /// hand-over holds at `at`, and none where it is a figure.
    fn named(store: &LocalStore, n: usize, metric: &str, at: &str) -> Vec<Names> {
        let kept = store.read(&ten(n)).expect("reads").expect("held");
        let results = kept
            .handover()
            .results()
            .iter()
            .find(|results| *results.period() == Period::Instant { at: at.into() })
            .expect("results at the year's end");
        let metric = results
            .metrics()
            .iter()
            .find(|each| *each.name == *metric)
            .expect("computed");
        match &metric.outcome {
            Outcome::Absent { reasons } => reasons
                .each()
                .map(|reason| reason.names().clone())
                .collect(),
            Outcome::Value { .. } => Vec::new(),
        }
    }

    #[test]
    fn a_filer_with_both_totals_unknown_names_its_liabilities_first_and_is_counted() {
        let case = Case::new("both-unknown", &filers(2, |_| Behaves::Admitted));
        case.operating(filer(1), &[]);
        case.operating(filer(2), &[("Liabilities", None), ("Assets", None)]);
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());

        let store = LocalStore::open(&case.store()).expect("the store opens");
        let at = Period::Instant {
            at: "2029-12-31".into(),
        };
        assert_eq!(
            liabilities_named(&store, 2, "2029-12-31"),
            [
                Names::InputUnknown {
                    concept: Concept::TotalLiabilities,
                    period: at.clone(),
                },
                Names::InputUnknown {
                    concept: Concept::TotalAssets,
                    period: at,
                },
            ]
        );
        assert!(
            started
                .out
                .contains("no total for liabilities at the year read: 1, counted over"),
            "{}",
            started.out
        );
    }

    #[test]
    fn no_liabilities_count_is_taken_over_a_registry_other_than_the_one_the_pass_read() {
        let case = reported("registry-changed");
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());

        kind(&case.registry(), held_with_no_rows());
        let store = LocalStore::open(&case.store()).expect("the store opens");
        let journal = Journal::at(case.journal()).expect("the journal opens");
        let mut out = Vec::new();
        completed(
            &mut out,
            &store,
            &journal,
            &case.registry(),
            Pass::new(AT),
            "2030-03-04",
        )
        .expect("the report reads");
        let out = String::from_utf8(out).expect("text");
        assert!(
            out.ends_with(&format!(
                "pass {AT} · no liabilities count: the registry is not the one the pass read\n"
            )),
            "{out}"
        );
    }

    /// The year read for every invented filer here ends at this instant.
    const YEAR_END: &str = "2029-12-31";

    /// A pass over an invented operating filer whose facts carry every total,
    /// and a second invented filer whose facts are [`changed`]'s by
    /// `changes`, assigned `kind` by the registry copy or none.
    fn beside_an_operating_filer(
        test: &str,
        kind: Option<&str>,
        changes: &[(&str, Option<&'static str>)],
    ) -> (Case, Started) {
        let case = Case::new(test, &filers(2, |_| Behaves::Admitted));
        case.operating(filer(1), &[]);
        if let Some(kind) = kind {
            assigned(&case.registry(), filer(2), kind);
        }
        case.reports(filer(2), changes);
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        (case, started)
    }

    /// The liabilities count, how many filers of its range hold rows, and how
    /// many held filers have no kind, as printed.
    fn liabilities_count(counted: usize, with_rows: usize, no_kind: usize) -> String {
        format!(
            "pass {AT} · no total for liabilities at the year read: {counted}, counted over {}\n  \
             such filers held with rows: {with_rows}\n  held filers with no kind: {no_kind}\n",
            Operating::OVER
        )
    }

    /// `n`'s total liabilities are unknown at the year's end, so that only
    /// the range decides whether it is counted.
    fn total_liabilities_unknown(case: &Case, n: usize) {
        let store = LocalStore::open(&case.store()).expect("the store opens");
        assert_eq!(
            liabilities_named(&store, n, YEAR_END),
            [Names::InputUnknown {
                concept: Concept::TotalLiabilities,
                period: Period::Instant {
                    at: YEAR_END.into()
                },
            }]
        );
    }

    #[test]
    fn a_filer_with_no_kind_reporting_current_subtotals_and_no_total_liabilities_is_counted() {
        let (case, started) =
            beside_an_operating_filer("no-kind-current", None, &[("Liabilities", None)]);
        assert!(
            started.out.contains(&liabilities_count(1, 2, 1)),
            "{}",
            started.out
        );

        total_liabilities_unknown(&case, 2);
        let store = LocalStore::open(&case.store()).expect("the store opens");
        assert_eq!(named(&store, 2, "current_ratio", YEAR_END), []);
    }

    #[test]
    fn a_filer_with_no_kind_reporting_no_current_subtotal_is_outside_the_range() {
        let (case, started) = beside_an_operating_filer(
            "no-kind-no-current",
            None,
            &[
                ("Liabilities", None),
                ("AssetsCurrent", None),
                ("LiabilitiesCurrent", None),
            ],
        );
        assert!(
            started.out.contains(&liabilities_count(0, 1, 1)),
            "{}",
            started.out
        );
        total_liabilities_unknown(&case, 2);
    }

    #[test]
    fn a_filer_the_registry_assigns_bank_is_outside_the_range() {
        let (case, started) =
            beside_an_operating_filer("bank", Some("bank"), &[("Liabilities", None)]);
        assert!(
            started.out.contains(&liabilities_count(0, 1, 0)),
            "{}",
            started.out
        );
        total_liabilities_unknown(&case, 2);
    }

    #[test]
    fn a_filer_with_no_kind_whose_current_liabilities_are_zero_is_outside_the_range() {
        let (case, started) = beside_an_operating_filer(
            "no-kind-zero",
            None,
            &[("Liabilities", None), ("LiabilitiesCurrent", Some("0"))],
        );
        assert!(
            started.out.contains(&liabilities_count(0, 1, 1)),
            "{}",
            started.out
        );
        total_liabilities_unknown(&case, 2);

        let store = LocalStore::open(&case.store()).expect("the store opens");
        let current = named(&store, 2, "current_ratio", YEAR_END);
        assert!(
            matches!(current[..], [Names::Declined { .. }]),
            "{current:?}"
        );
        assert!(
            started
                .out
                .contains("    current_ratio absent, declined: 1\n"),
            "{}",
            started.out
        );
        assert!(
            started.out.contains(&no_kind_counts(1, 1, 0, 0)),
            "{}",
            started.out
        );
    }

    /// The counts printed under the held filers with no kind.
    fn no_kind_counts(held: usize, with_rows: usize, scored: usize, apart: usize) -> String {
        format!(
            "  held filers with no kind: {held}\n    of them, holding rows: {with_rows}\n    of \
             those, scored by the default ranking: {scored}\n    of those, listed apart with \
             current_ratio absent, input_unknown: {apart}\n"
        )
    }

    /// An invented operating filer; one with no kind whose facts carry both
    /// current subtotals; one with no kind whose facts carry neither; and the
    /// filer held with no rows.
    fn with_no_kind(test: &str) -> Case {
        let mut filers = filers(3, |_| Behaves::Admitted);
        filers.push((held_with_no_rows(), Behaves::Admitted));
        let case = Case::new(test, &filers);
        case.operating(filer(1), &[]);
        case.reports(filer(2), &[]);
        case.hold_with_no_rows(held_with_no_rows());
        case
    }

    #[test]
    fn the_held_filers_with_no_kind_are_counted_holding_rows_scored_and_listed_apart() {
        let case = with_no_kind("no-kind-counts");
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(
            started.out.contains(&no_kind_counts(3, 2, 1, 1)),
            "{}",
            started.out
        );

        let store = LocalStore::open(&case.store()).expect("the store opens");
        let request = Request {
            as_of: "2030-03-04".into(),
            premises: store.held().expect("reads")[0].premises().clone(),
            screen: Vec::new(),
            ranking: Some(default_composite()),
        };
        let answer = rank_stored(&store, &request).expect("ranked");
        let vfi_analyze::rank::Order::Scored(scored) = &answer.order else {
            panic!("{:?}", answer.order);
        };
        let scored: Vec<&str> = scored.iter().map(|each| &*each.company.cik).collect();
        assert_eq!(scored, [ten(1), ten(2)]);
        let apart: Vec<(&str, &[Why])> = answer
            .apart
            .iter()
            .map(|apart| (&*apart.cik, &apart.reasons[..]))
            .collect();
        assert_eq!(
            apart,
            [
                (
                    &*ten(3),
                    &[Why::Struck {
                        metric: "current_ratio".into(),
                        struck: vfi_analyze::rank::Struck::Absent {
                            reasons: vec!["input_unknown".into()]
                        },
                    }][..]
                ),
                (
                    &*format!("{:010}", held_with_no_rows()),
                    &[Why::NoYear {
                        passed_over: Vec::new()
                    }][..]
                ),
            ]
        );
    }

    #[test]
    fn a_filer_with_no_kind_that_is_the_one_company_only_is_not_counted_scored() {
        let case = Case::new("no-kind-only", &filers(2, |_| Behaves::Admitted));
        case.operating(filer(1), &[("Liabilities", None)]);
        case.reports(filer(2), &[]);
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(
            started.out.contains(&format!(
                "  none was scored: one company only would be, and with no other no share is \
                 defined\n    {} · ",
                ten(2)
            )),
            "{}",
            started.out
        );
        assert!(
            started.out.contains(&no_kind_counts(1, 1, 0, 0)),
            "{}",
            started.out
        );
    }

    #[test]
    fn no_count_of_filers_with_no_kind_is_printed_over_a_registry_other_than_the_one_the_pass_read()
    {
        let case = with_no_kind("no-kind-registry-changed");
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(started.out.contains(&no_kind_counts(3, 2, 1, 1)));

        assigned(&case.registry(), filer(3), "bank");
        let store = LocalStore::open(&case.store()).expect("the store opens");
        let journal = Journal::at(case.journal()).expect("the journal opens");
        let mut out = Vec::new();
        completed(
            &mut out,
            &store,
            &journal,
            &case.registry(),
            Pass::new(AT),
            "2030-03-04",
        )
        .expect("the report reads");
        let out = String::from_utf8(out).expect("text");
        assert!(
            out.ends_with(&format!(
                "pass {AT} · no liabilities count: the registry is not the one the pass read\n"
            )),
            "{out}"
        );
        for part in [
            "no total for liabilities",
            "such filers held with rows",
            "held filers with no kind",
            "holding rows",
            "scored by the default ranking",
            "listed apart with current_ratio",
        ] {
            assert!(!out.contains(part), "{part:?} in {out}");
        }
    }

    /// Every file under `dir`, by its path below it.
    fn every_file(dir: &Path) -> Vec<String> {
        let mut found = Vec::new();
        for entry in fs::read_dir(dir).expect("the directory reads") {
            let path = entry.expect("an entry reads").path();
            if path.is_dir() {
                found.extend(every_file(&path));
            } else {
                found.push(text(&path));
            }
        }
        found.sort();
        found
    }

    #[test]
    fn a_completed_pass_and_its_report_make_nothing_but_the_journal_and_the_store() {
        let case = reported("nothing-else");
        let before = every_file(&case.dir);

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(started.out.contains("no total for liabilities"));

        let mut made: Vec<String> = every_file(&case.dir)
            .into_iter()
            .filter(|path| !before.contains(path))
            .collect();
        made.retain(|path| {
            ![case.store(), case.data("store-wal"), case.data("store-shm")]
                .iter()
                .any(|kept| text(kept) == *path)
        });
        let (in_kept, made): (Vec<String>, Vec<String>) = made
            .into_iter()
            .partition(|path| Path::new(path).starts_with(case.kept()));
        assert_eq!(made, [text(&case.journal())]);

        let lock = text(&case.kept().join("lock"));
        assert!(in_kept.contains(&lock), "{in_kept:?}");
        for path in &in_kept {
            assert!(*path == lock || path.ends_with(".kept"), "{path}");
        }
        let asked: std::collections::BTreeSet<&String> = started.sent.iter().collect();
        assert_eq!(in_kept.len(), 1 + asked.len(), "{in_kept:?}");
    }

    /// `given` with the value after `flag` set to `path`.
    fn with(mut given: Vec<String>, flag: &str, path: &Path) -> Vec<String> {
        let at = given.iter().position(|word| word == flag).expect("named");
        given[at + 1] = text(path);
        given
    }

    /// Nothing was sent, opened or made: neither the store nor the journal,
    /// nothing in the kept folder, and no request.
    fn nothing_at_all(case: &Case, started: &Started) {
        assert!(started.sent.is_empty(), "{:?}", started.sent);
        assert!(case.nothing_made());
        assert!(case.nothing_kept());
    }

    #[test]
    fn kept_and_from_kept_together_or_neither_are_refused_before_anything() {
        let case = Case::new("kept-flags", &filers(1, |_| Behaves::Admitted));

        let mut both = case.full(&["--new", "--new-store"]);
        both.push("--from-kept".into());
        both.push(text(&case.kept()));
        let started = case.start(both, &typed(), AT);
        assert_eq!(started.code, ExitCode::from(2));
        assert!(
            started
                .err
                .contains("--kept and --from-kept were both given"),
            "{}",
            started.err
        );
        assert!(!started.err.contains("person@example.invalid"));
        nothing_at_all(&case, &started);

        for neither in [
            without(&case.full(&["--new", "--new-store"]), "--kept"),
            without(&case.from_kept(&["--new", "--new-store"]), "--from-kept"),
        ] {
            let started = case.start(neither, &typed(), AT);
            assert_eq!(started.code, ExitCode::from(2));
            assert!(started.err.contains("missing"), "{}", started.err);
            assert!(
                started
                    .err
                    .contains("one of --kept <folder> and --from-kept <folder>"),
                "{}",
                started.err
            );
            assert!(started.err.contains(super::USAGE), "{}", started.err);
            nothing_at_all(&case, &started);
        }
        assert!(super::USAGE.contains("(--kept <folder> | --from-kept <folder>)"));
    }

    #[cfg(unix)]
    #[test]
    fn a_kept_folder_in_the_repository_or_reached_there_through_a_link_is_refused() {
        let case = Case::new("kept-repository", &filers(1, |_| Behaves::Admitted));
        let link = case.dir.join("link");
        std::os::unix::fs::symlink(repository(), &link).expect("a link can be made");

        for folder in [repository(), link] {
            for given in [
                case.full(&["--new", "--new-store"]),
                case.from_kept(&["--new", "--new-store"]),
            ] {
                let flag = if given.contains(&"--kept".to_owned()) {
                    "--kept"
                } else {
                    "--from-kept"
                };
                let started = case.reread(with(given, flag, &folder), AT, false);
                assert_eq!(started.code, ExitCode::FAILURE);
                assert!(
                    started.err.contains("the kept folder at")
                        && started.err.contains("is inside the repository"),
                    "{}",
                    started.err
                );
                assert!(!started.err.contains(PROMPT), "{flag}: no prompt");
                nothing_at_all(&case, &started);
                assert!(!repository().join("lock").exists());
            }
        }
    }

    #[test]
    fn a_kept_folder_that_is_not_there_or_is_no_folder_is_refused_and_none_is_made() {
        let case = Case::new("kept-absent", &filers(1, |_| Behaves::Admitted));
        let absent = case.dir.join("absent");
        let file = case.dir.join("a-file");
        fs::write(&file, "an invented file that is not a folder").expect("written");

        for (folder, why) in [(&absent, "is not there"), (&file, "is not a folder")] {
            for flag in ["--kept", "--from-kept"] {
                let given = match flag {
                    "--kept" => case.full(&["--new", "--new-store"]),
                    _ => case.from_kept(&["--new", "--new-store"]),
                };
                let started = case.reread(with(given, flag, folder), AT, false);
                assert_eq!(started.code, ExitCode::FAILURE);
                assert!(started.err.contains(why), "{flag}: {}", started.err);
                nothing_at_all(&case, &started);
                assert!(!absent.exists());
                assert_eq!(
                    fs::read_to_string(&file).expect("still there"),
                    "an invented file that is not a folder"
                );
            }
        }
    }

    #[test]
    fn a_kept_folder_holding_the_store_or_the_journal_is_refused() {
        let case = Case::new("kept-holding", &filers(1, |_| Behaves::Admitted));

        for folder in [case.dir.join("data"), case.dir.clone()] {
            for flag in ["--kept", "--from-kept"] {
                let given = match flag {
                    "--kept" => case.full(&["--new", "--new-store"]),
                    _ => case.from_kept(&["--new", "--new-store"]),
                };
                let started = case.reread(with(given, flag, &folder), AT, false);
                assert_eq!(started.code, ExitCode::FAILURE);
                assert!(
                    started.err.contains("lies inside the kept folder"),
                    "{}",
                    started.err
                );
                nothing_at_all(&case, &started);
                assert!(!folder.join("lock").exists());
            }
        }
    }

    #[test]
    fn a_start_on_a_kept_folder_another_run_holds_is_refused_naming_it_and_sends_nothing() {
        let case = Case::new("kept-held", &filers(1, |_| Behaves::Admitted));
        drop(LocalStore::create(&case.store()).expect("a store can be made"));
        fs::write(case.journal(), "").expect("a journal can be made");
        let held = kept::lock(&case.kept()).expect("the first is taken");

        for given in [
            case.full(&["--resume", "7"]),
            case.from_kept(&["--resume", "7"]),
        ] {
            let typed = match given.contains(&"--kept".to_owned()) {
                true => typed(),
                false => String::new(),
            };
            let started = case.begin(given, &typed, AT, false, || -> io::Result<Stand> {
                panic!("a refused start asked for a transport")
            });
            assert_eq!(started.code, ExitCode::FAILURE);
            assert!(started.err.contains(&text(&case.kept())), "{}", started.err);
            assert!(started.err.contains("is locked"), "{}", started.err);
            assert!(started.sent.is_empty());
        }
        assert_eq!(every_file(&case.kept()), [text(&case.kept().join("lock"))]);
        drop(held);
    }

    #[test]
    fn a_run_over_kept_documents_never_asks_for_a_transport_shows_no_prompt_and_leaves_the_folder()
    {
        let case = Case::new("reread", &filers(2, |_| Behaves::Admitted));
        let kept = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(kept.code, ExitCode::SUCCESS, "{}", kept.said());
        let sent = case.seen.borrow().len();
        let before = case.snapshot();

        let number = AT + 60;
        let reread = case.reread(case.from_kept(&["--new"]), number, false);
        assert_eq!(reread.code, ExitCode::SUCCESS, "{}", reread.said());
        assert_eq!(case.seen.borrow().len(), sent, "nothing was sent");
        assert!(!reread.said().contains(PROMPT), "{}", reread.err);
        assert_eq!(case.snapshot(), before, "the folder is as it was");

        assert!(reread.out.starts_with(&format!(
            "pass {number} · a new run over the kept documents, sending nothing. Press Enter"
        )));
        assert!(
            reread.out.contains(&format!(
                "pass {number} completed.
pass {number} · this call took 0 s · nothing was sent: 9 requests were answered from the kept \
                 folder, 0 of them found no document kept
pass {number} · the kept documents this call read, each read counted: 9; the list 1, submissions \
                 documents 6, overflow pages 0, company facts 2, other 0
  retrieved from 2030-03-04T00:00:00Z to 2030-03-04T00:00:00Z, by pass {AT}. Its results are as \
                 of those days
{times}{sizes}pass {number} · the verdicts this call recorded",
                times = no_time(number, "reading the kept folder"),
                sizes = sizes_lines(number, &[], (2, 40, 0, 0)),
            )),
            "{}",
            reread.out
        );
        assert!(reread.out.contains(" · nothing sent · "), "{}", reread.out);
        assert!(!reread.out.contains("refused in a row"), "{}", reread.out);
        for part in ["kept by this call", "the kept folder now holds"] {
            assert!(!reread.out.contains(part), "{part:?} in {}", reread.out);
        }
    }

    #[test]
    fn a_pass_that_keeps_then_a_run_over_its_documents_under_a_changed_registry_rewrites_the_filers_and_sends_nothing()
     {
        let case = Case::new("rewrites", &filers(2, |_| Behaves::Admitted));
        case.operating(filer(1), &[]);
        case.operating(filer(2), &[]);
        let kept = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(kept.code, ExitCode::SUCCESS, "{}", kept.said());
        assert!(kept.out.contains("  stored · admitted · written: 2\n"));
        let sent = case.seen.borrow().len();

        let unchanged = case.reread(case.from_kept(&["--new"]), AT + 60, false);
        assert_eq!(unchanged.code, ExitCode::SUCCESS, "{}", unchanged.said());
        assert!(
            unchanged
                .out
                .contains("  stored · admitted · unchanged: 2\n"),
            "{}",
            unchanged.out
        );

        kind(&case.registry(), filer(3));
        let number = AT + 120;
        let rewritten = case.reread(case.from_kept(&["--new"]), number, false);
        assert_eq!(rewritten.code, ExitCode::SUCCESS, "{}", rewritten.said());
        assert_eq!(case.seen.borrow().len(), sent, "nothing was sent");
        assert!(
            rewritten.out.contains("  stored · admitted · written: 2\n"),
            "{}",
            rewritten.out
        );
        assert!(
            rewritten.out.contains(&format!(
                "pass {number} · the store: 2 held, 2 with rows and 0 with none; this run wrote 2 \
                 and left 0 unchanged\n"
            )),
            "{}",
            rewritten.out
        );

        let journal = Journal::at(case.journal()).expect("the journal opens");
        for at in 1..=2 {
            let stored = journal
                .verdicts(&FilerKey::Cik(Cik::new(filer(at))))
                .expect("reads")
                .into_iter()
                .rfind(|record| record.step() == Step::Stored)
                .expect("a stored verdict");
            assert_eq!(stored.when().pass(), Pass::new(number));
            assert_eq!(stored.verdict().reason().name(), "written");
        }
    }

    #[test]
    fn a_held_filer_with_no_document_kept_stays_with_its_rows() {
        let case = Case::new("no-document", &filers(2, |_| Behaves::Admitted));
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());

        case.answer(&facts_url(filer(2)), Answer::Status(404, String::new()));
        let second = case.start(case.full(&["--new"]), &typed(), AT + 60);
        assert_eq!(second.code, ExitCode::SUCCESS, "{}", second.said());
        assert_eq!(case.kept_by(&facts_url(filer(2))), None);
        assert_eq!(case.kept_by(&facts_url(filer(1))), Some(AT + 60));

        let number = AT + 120;
        let reread = case.reread(case.from_kept(&["--new"]), number, false);
        assert_eq!(reread.code, ExitCode::SUCCESS, "{}", reread.said());
        assert!(
            reread.out.contains(&format!(
                "pass {number} · this call took 0 s · nothing was sent: 8 requests were answered \
                 from the kept folder, 1 of them found no document kept\n"
            )),
            "{}",
            reread.out
        );
        assert!(
            reread.out.contains("  stored · unjudged · kept: 1\n"),
            "{}",
            reread.out
        );
        assert_eq!(case.held(), [ten(1), ten(2)]);
        let store = LocalStore::open(&case.store()).expect("the store opens");
        let held = store.read(&ten(2)).expect("reads").expect("held");
        assert!(!held.handover().results().is_empty(), "its rows stand");
        assert!(
            held.written().contains(&AT.to_string()),
            "{}",
            held.written()
        );

        let journal = fs::read(case.journal()).expect("the journal reads");
        assert!(contains(&journal, b"no document is kept for this request"));
    }

    #[test]
    fn a_stop_leaves_earlier_copies_and_completion_removes_what_the_run_did_not_retrieve() {
        let case = Case::new("removal", &filers(3, |_| Behaves::Admitted));
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());
        let all = |held: &kept::Tally| {
            [
                held.files(kept::Kind::List),
                held.files(kept::Kind::Submissions),
                held.files(kept::Kind::CompanyFacts),
                held.unreadable(),
            ]
        };
        assert_eq!(all(&case.held_kept()), [1, 3, 3, 0]);

        let number = AT + 60;
        case.behaves(filer(3), Behaves::Refused(404));
        case.stop_once_sent(submissions_url(filer(2)));
        let stopped = case.start(case.full(&["--new"]), &typed(), number);
        assert!(
            stopped.out.contains(&format!(
                "pass {number} stopped: a line was typed, so it stopped between two filers. \
                 Nothing was removed."
            )),
            "{}",
            stopped.out
        );
        assert_eq!(all(&case.held_kept()), [1, 3, 3, 0]);
        assert_eq!(case.kept_by(MAP), Some(number));
        assert_eq!(case.kept_by(&submissions_url(filer(1))), Some(number));
        assert_eq!(case.kept_by(&submissions_url(filer(3))), Some(AT));
        for at in 1..=3 {
            assert_eq!(case.kept_by(&facts_url(filer(at))), Some(AT), "{at}");
        }

        // What a kill leaves, a file whose line does not read, and a file that
        // is neither kept nor being written.
        let part = case
            .kept_file(&submissions_url(filer(1)))
            .with_extension("kept.part");
        fs::write(&part, "an invented part of a document").expect("written");
        let unread = case.kept_file(&submissions_url(filer(8)));
        fs::write(&unread, "an invented line that is no kept file's\n").expect("written");
        let other = case.kept().join("data.sec.gov").join("notes.txt");
        fs::write(&other, "an invented note").expect("written");
        assert_eq!(case.held_kept().unreadable(), 1);

        let resumed = case.start(
            case.full(&["--resume", &number.to_string()]),
            &typed(),
            number + 60,
        );
        assert_eq!(resumed.code, ExitCode::SUCCESS, "{}", resumed.said());
        assert!(resumed.out.contains(&format!("pass {number} completed.")));

        assert_eq!(all(&case.held_kept()), [1, 2, 2, 0]);
        assert_eq!(case.kept_by(MAP), Some(number));
        for at in 1..=2 {
            assert_eq!(case.kept_by(&submissions_url(filer(at))), Some(number));
            assert_eq!(case.kept_by(&facts_url(filer(at))), Some(number));
        }
        assert_eq!(case.kept_by(&submissions_url(filer(3))), None);
        assert_eq!(case.kept_by(&facts_url(filer(3))), None);
        assert!(!case.kept_file(&submissions_url(filer(3))).exists());
        assert!(!part.exists());
        assert!(!unread.exists());
        assert_eq!(
            fs::read_to_string(&other).expect("left alone"),
            "an invented note"
        );
        assert!(case.kept().join("lock").exists());
        assert_eq!(case.held(), [ten(1), ten(2), ten(3)], "its rows stand");
    }

    #[test]
    fn a_document_that_cannot_be_kept_stops_the_pass_at_the_next_filer_naming_it() {
        let case = Case::new("unkept", &filers(3, |_| Behaves::Admitted));
        let host = case.kept().join("data.sec.gov");
        fs::create_dir(&host).expect("made");
        let blocking = host.join("api");
        fs::write(&blocking, "an invented file where a folder would be made").expect("written");

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::FAILURE, "{}", started.said());
        assert!(
            started.out.contains(&format!(
                "pass {AT} stopped: the document {} could not be kept (",
                facts_url(filer(1))
            )),
            "{}",
            started.out
        );
        assert!(
            started
                .out
                .contains("). Nothing was removed. To carry on later:\n"),
            "{}",
            started.out
        );
        let asked = read_back(&started.out);
        assert_eq!(asked.run, Asking::Resume(AT));
        assert_eq!(asked.documents, Documents::Keep(case.kept()));
        assert_eq!(
            started.sent[started.sent.len() - 2..],
            [facts_url(filer(1)), submissions_url(filer(1))]
        );
        assert_eq!(case.held(), [ten(1)]);
        assert_eq!(case.held_kept().files(kept::Kind::Submissions), 3);
        assert_eq!(case.held_kept().files(kept::Kind::CompanyFacts), 0);

        fs::remove_file(&blocking).expect("removed");
        let resumed = case.start(case.full(&["--resume", &AT.to_string()]), &typed(), AT + 60);
        assert_eq!(resumed.code, ExitCode::SUCCESS, "{}", resumed.said());
        assert!(!resumed.sent.contains(&facts_url(filer(1))));
        assert_eq!(case.kept_by(&facts_url(filer(1))), None);
        for at in 2..=3 {
            assert_eq!(case.kept_by(&facts_url(filer(at))), Some(AT), "{at}");
        }
        assert_eq!(case.held(), [ten(1), ten(2), ten(3)]);
    }

    /// With no next filer to stop at, the pass completes: the document is
    /// named, the older copy goes with the removal, and the call fails.
    #[test]
    fn a_document_not_kept_at_the_last_filer_is_named_and_the_completed_call_fails() {
        let case = Case::new("unkept-last", &filers(1, |_| Behaves::Admitted));
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());
        assert_eq!(case.kept_by(&facts_url(filer(1))), Some(AT));

        // A folder where the document's file would be written first.
        let part = case
            .kept_file(&facts_url(filer(1)))
            .with_extension("kept.part");
        fs::create_dir(&part).expect("made");

        let number = AT + 60;
        let second = case.start(case.full(&["--new"]), &typed(), number);
        assert_eq!(second.code, ExitCode::FAILURE, "{}", second.said());
        assert!(second.out.contains(&format!("pass {number} completed.")));
        assert!(
            second.err.contains(&format!(
                "pass {number}: the document {} could not be kept (",
                facts_url(filer(1))
            )),
            "{}",
            second.err
        );
        assert_eq!(case.kept_by(&submissions_url(filer(1))), Some(number));
        assert_eq!(case.held_kept().files(kept::Kind::CompanyFacts), 0);
    }

    #[test]
    fn a_run_over_kept_documents_that_stops_prints_what_it_read_and_carries_on_with_from_kept() {
        let case = Case::new("reread-stop", &filers(2, |_| Behaves::Admitted));
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());
        case.stop_once_sent(submissions_url(filer(1)));
        let second = case.start(case.full(&["--new"]), &typed(), AT + 60);
        assert!(second.out.contains("stopped:"), "{}", second.out);
        let sent = case.seen.borrow().len();

        let number = AT + 120;
        let stopped = case.reread(case.from_kept(&["--new"]), number, true);
        assert_eq!(stopped.code, ExitCode::SUCCESS, "{}", stopped.said());
        assert!(
            stopped.out.contains(&format!(
                "pass {number} · the kept documents this call read, each read counted: "
            )),
            "{}",
            stopped.out
        );
        assert!(
            stopped.out.contains(&format!(
                "pass {number} stopped: a line was typed, so it stopped between two filers. \
                 Nothing was removed. To carry on later:"
            )),
            "{}",
            stopped.out
        );
        let asked = read_back(&stopped.out);
        assert_eq!(asked.run, Asking::Resume(number));
        assert_eq!(asked.documents, Documents::FromKept(case.kept()));

        let resumed = case.reread(
            case.from_kept(&["--resume", &number.to_string()]),
            AT + 600,
            false,
        );
        assert_eq!(resumed.code, ExitCode::SUCCESS, "{}", resumed.said());
        assert!(resumed.out.contains(&format!("pass {number} completed.")));
        assert!(
            resumed.out.contains(&format!(
                "  retrieved from {} to {}, by pass {AT}, pass {}. Its results are as of those \
                 days\n",
                moment_of(UNIX_EPOCH + Duration::from_secs(AT)),
                moment_of(UNIX_EPOCH + Duration::from_secs(AT + 60)),
                AT + 60
            )),
            "{}",
            resumed.out
        );
        assert_eq!(case.seen.borrow().len(), sent, "nothing was sent");
    }

    #[test]
    fn a_run_over_kept_documents_reads_nothing_retrieved_after_its_start() {
        let case = Case::new("not-after", &filers(1, |_| Behaves::Admitted));
        let kept = case.start(case.full(&["--new", "--new-store"]), &typed(), AT + 600);
        assert_eq!(kept.code, ExitCode::SUCCESS, "{}", kept.said());

        let early = case.reread(case.from_kept(&["--new"]), AT + 599, false);
        assert_eq!(early.code, ExitCode::FAILURE);
        assert!(
            early.err.contains(&format!(
                "pass {} ended without completing: the pass has no filers to judge",
                AT + 599
            )),
            "{}",
            early.err
        );

        let on_time = case.reread(case.from_kept(&["--new"]), AT + 600, false);
        assert_eq!(on_time.code, ExitCode::SUCCESS, "{}", on_time.said());
    }

    #[test]
    fn a_run_over_kept_documents_does_not_stop_for_requests_in_a_row_that_found_no_document() {
        let case = Case::new("in-a-row", &filers(LIMIT + 2, |_| Behaves::Admitted));
        let kept = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(kept.code, ExitCode::SUCCESS, "{}", kept.said());
        for at in 1..=LIMIT {
            fs::remove_file(case.kept_file(&submissions_url(filer(at)))).expect("removed");
        }

        let number = AT + 60;
        let reread = case.reread(case.from_kept(&["--new"]), number, false);
        assert_eq!(reread.code, ExitCode::SUCCESS, "{}", reread.said());
        assert!(reread.out.contains(&format!("pass {number} completed.")));
        assert!(
            reread
                .out
                .contains(&format!("{LIMIT} of them found no document kept\n")),
            "{}",
            reread.out
        );
        assert!(
            reread.out.contains(&format!(
                "  gate · unjudged · the metadata did not arrive: {LIMIT}\n"
            )),
            "{}",
            reread.out
        );
        assert_eq!(case.held().len(), LIMIT + 2, "nothing was removed");
    }

    #[test]
    fn a_moment_of_retrieval_is_printed_in_utc_to_the_second() {
        for (seconds, written) in [
            (0, "1970-01-01T00:00:00Z"),
            (AT, "2030-03-04T00:00:00Z"),
            (AT + 3_661, "2030-03-04T01:01:01Z"),
            (1_893_455_999, "2029-12-31T23:59:59Z"),
        ] {
            assert_eq!(
                moment_of(UNIX_EPOCH + Duration::from_secs(seconds)),
                written
            );
        }
        assert_eq!(
            moment_of(UNIX_EPOCH - Duration::from_millis(1)),
            "1969-12-31T23:59:59Z"
        );
    }

    #[test]
    fn the_documents_kept_are_counted_with_their_bytes_by_the_call_and_in_the_folder() {
        let case = Case::new("bytes", &filers(3, |_| Behaves::Admitted));
        let paged = |cik: u64| {
            let name = format!("CIK{cik:010}-submissions-001.json");
            let page = r#"{"accessionNumber":[],"filingDate":[],"reportDate":[],"form":[],"primaryDocument":[]}"#;
            let url = format!("https://data.sec.gov/submissions/{name}");
            case.answer(&url, Answer::Status(200, page.to_owned()));
            let first = submissions(cik, "10-K").replace(
                r#""files":[]"#,
                &format!(
                    r#""files":[{{"name":"{name}","filingCount":0,"filingFrom":"2027-01-01","filingTo":"2027-12-31"}}]"#
                ),
            );
            case.answer(&submissions_url(cik), Answer::Status(200, first));
            url
        };
        let page = paged(filer(1));

        let of = |filers: std::ops::RangeInclusive<usize>| {
            let mut urls = vec![MAP.to_owned(), page.clone()];
            for at in filers {
                urls.push(submissions_url(filer(at)));
                urls.push(facts_url(filer(at)));
            }
            urls
        };
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());
        assert!(first.sent.contains(&page), "{:?}", first.sent);
        assert!(
            first
                .out
                .contains(&case.kept_lines(AT, &of(1..=3), &of(1..=3), 0)),
            "{}",
            first.out
        );

        let number = AT + 60;
        let unread = case.kept_file(&submissions_url(filer(8)));
        fs::write(&unread, "an invented line that is no kept file's\n").expect("written");
        case.stop_once_sent(submissions_url(filer(2)));
        let stopped = case.start(case.full(&["--new"]), &typed(), number);
        assert_eq!(stopped.code, ExitCode::SUCCESS, "{}", stopped.said());
        let by_call = [
            MAP.to_owned(),
            submissions_url(filer(1)),
            submissions_url(filer(2)),
        ];
        assert!(
            stopped
                .out
                .contains(&case.kept_lines(number, &by_call, &of(1..=3), 1)),
            "{}",
            stopped.out
        );
        assert!(stopped.out.contains(&times_heading(number)));

        case.behaves(filer(3), Behaves::Refused(404));
        let resumed = case.start(
            case.full(&["--resume", &number.to_string()]),
            &typed(),
            number + 60,
        );
        assert_eq!(resumed.code, ExitCode::SUCCESS, "{}", resumed.said());
        assert!(
            resumed
                .out
                .contains(&case.kept_lines(number, &of(1..=2), &of(1..=2), 0)),
            "{}",
            resumed.out
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_counted_is_told_and_fails_the_call() {
        use std::os::unix::fs::PermissionsExt;

        let case = Case::new("uncounted", &filers(2, |_| Behaves::Admitted));
        let shut = case.kept().join("data.sec.gov").join("shut");
        fs::create_dir_all(&shut).expect("made");
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o000)).expect("shut");
        case.stop_once_sent(submissions_url(filer(1)));

        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o700)).expect("opened");
        assert_eq!(started.code, ExitCode::FAILURE, "{}", started.said());
        assert!(
            started.err.contains(&format!(
                "pass {AT}: what the kept folder holds could not be counted: "
            )),
            "{}",
            started.err
        );
        assert!(started.out.contains("kept by this call"));
        assert!(!started.out.contains("the kept folder now holds"));
        assert!(started.out.contains("To carry on later:"));
    }

    /// The seed step ends once the gate has judged the first filer, so each
    /// step but the last takes in the first filer's requests at the next.
    #[test]
    fn a_pass_that_asks_prints_each_steps_time_on_the_wire_in_the_writes_and_the_rest() {
        let mut case = Case::new("times", &filers(3, |_| Behaves::Admitted));
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());

        // One filer is written again, one is unchanged, and one is removed.
        case.reports(filer(1), &[]);
        case.behaves(filer(3), Behaves::Foreign);
        case.tick = Duration::from_millis(700);
        case.read_tick = Duration::from_millis(1);
        case.dated_tick = Duration::from_millis(50);
        let number = AT + 60;
        let second = case.start(case.full(&["--new"]), &typed(), number);
        assert_eq!(second.code, ExitCode::SUCCESS, "{}", second.said());
        assert_eq!(case.held(), [ten(1), ten(2)]);
        assert!(second.out.contains("  stored · admitted · written: 1\n"));
        assert!(second.out.contains("  stored · admitted · unchanged: 1\n"));

        let times = times(&second.out, number, "on the wire");
        times_agree(&second.out, &times);
        // A request reads the clock at its start and its end, 1 ms apart, and
        // takes 700 ms between; keeping its document takes 50 ms more, which
        // is in neither.
        let parts: Vec<(&str, u64, u64)> = times
            .iter()
            .map(|time| {
                let writes = time.of("the store's writes");
                (time.step.as_str(), time.inside(), writes)
            })
            .collect();
        assert_eq!(
            parts,
            [
                ("seed", 2 * 701, 0),
                ("gate", 3 * 701, 0),
                ("history", 3 * 701, 0),
                ("facts", 2 * 701, 2),
            ],
            "{}",
            second.out
        );
        assert_eq!(second.sent.len(), 10);
        for time in &times {
            let rest = time.took - time.inside() - time.of("the store's writes");
            assert!(rest >= 100, "{}: {}", time.step, second.out);
        }
    }

    #[test]
    fn a_run_over_kept_documents_prints_each_steps_time_reading_in_the_writes_and_the_rest() {
        let mut case = Case::new("reread-times", &filers(2, |_| Behaves::Admitted));
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());

        kind(&case.registry(), filer(3));
        case.read_tick = Duration::from_millis(400);
        let number = AT + 60;
        let reread = case.reread(case.from_kept(&["--new"]), number, false);
        assert_eq!(reread.code, ExitCode::SUCCESS, "{}", reread.said());
        assert!(reread.out.contains("  stored · admitted · written: 2\n"));

        let times = times(&reread.out, number, "reading the kept folder");
        times_agree(&reread.out, &times);
        let parts: Vec<(&str, u64, u64)> = times
            .iter()
            .map(|time| {
                let writes = time.of("the store's writes");
                (time.step.as_str(), time.inside(), writes)
            })
            .collect();
        assert_eq!(
            parts,
            [
                ("seed", 2 * 400, 0),
                ("gate", 2 * 400, 0),
                ("history", 3 * 400, 0),
                ("facts", 2 * 400, 2 * 400),
            ],
            "{}",
            reread.out
        );
    }

    /// What a completed call prints of the filings the list of forms turned
    /// away: each form with its filings and its filers.
    fn turned_away_lines(number: u64, documents: usize, forms: &[(&str, usize, usize)]) -> String {
        let mut lines = format!(
            "pass {number} · filings on a form the registry does not list, which answer nothing, \
             by form, counted over {documents} company facts documents:\n"
        );
        if forms.is_empty() {
            lines.push_str("  none: 0 filings, 0 filers had one\n");
        }
        for (form, filings, filers) in forms {
            lines.push_str(&format!(
                "  {form}: {filings} filings, {filers} filers had one\n"
            ));
        }
        lines
    }

    /// The last lines of a completed call on a clock that stood still:
    /// [`turned_away_lines`], then the two times after the run.
    fn last_lines(number: u64, documents: usize, forms: &[(&str, usize, usize)]) -> String {
        turned_away_lines(number, documents, forms) + &no_time_after(number)
    }

    impl Case {
        /// Invented filer `cik`'s facts are [`REPORTED`]'s and, beside them,
        /// two facts on each of `filings`, an accession and its form.
        fn also_files(&self, cik: u64, filings: &[(&str, &str)]) {
            let facts: Vec<String> = filings
                .iter()
                .map(|(accession, form)| {
                    format!(
                        r#"{{"end":"2029-12-31","val":7,"accn":"{accession}","form":"{form}","filed":"2030-02-20"}}"#
                    )
                })
                .collect();
            let facts = facts.join(",");
            let beside = format!(
                r#""facts":{{"exh":{{"InventedOne":{{"units":{{"USD":[{facts}]}}}},"InventedTwo":{{"units":{{"USD":[{facts}]}}}}}},"#
            );
            let body = facts_of(cik, REPORTED).replacen(r#""facts":{"#, &beside, 1);
            self.answer(&facts_url(cik), Answer::Status(200, body));
        }
    }

    /// One filer with a filing on DEF 14A, one with a filing on DEF 14A and
    /// another on PRER14A, and one with filings on listed forms alone.
    fn with_filings_turned_away(test: &str) -> Case {
        let case = Case::new(test, &filers(3, |_| Behaves::Admitted));
        case.also_files(filer(1), &[("0009999991-30-000001", "DEF 14A")]);
        case.also_files(
            filer(2),
            &[
                ("0009999992-30-000001", "DEF 14A"),
                ("0009999992-30-000002", "PRER14A"),
            ],
        );
        case.also_files(
            filer(3),
            &[
                ("0009999993-30-000001", "10-Q"),
                ("0009999993-30-000002", "10-K/A"),
            ],
        );
        case
    }

    const TURNED_AWAY: &[(&str, usize, usize)] = &[("DEF 14A", 2, 2), ("PRER14A", 1, 1)];

    #[test]
    fn a_pass_and_a_run_over_its_documents_count_the_same_filings_turned_away_by_form() {
        let case = with_filings_turned_away("turned-away");
        let kept = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(kept.code, ExitCode::SUCCESS, "{}", kept.said());
        assert!(
            kept.out.ends_with(&last_lines(AT, 3, TURNED_AWAY)),
            "{}",
            kept.out
        );
        let sent = case.seen.borrow().len();
        assert_eq!(kept.sent.len(), 13, "the count sent nothing");

        let reread = case.reread(case.from_kept(&["--new"]), AT + 60, false);
        assert_eq!(reread.code, ExitCode::SUCCESS, "{}", reread.said());
        assert!(
            reread.out.ends_with(&last_lines(AT + 60, 3, TURNED_AWAY)),
            "{}",
            reread.out
        );
        assert_eq!(case.seen.borrow().len(), sent, "nothing was sent");
    }

    #[test]
    fn a_pass_stopped_and_carried_on_counts_the_filings_its_earlier_call_read() {
        let case = with_filings_turned_away("turned-away-resumed");
        case.stop_once_sent(facts_url(filer(2)));
        let stopped = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert!(
            stopped.out.contains(&format!("pass {AT} stopped:")),
            "{}",
            stopped.out
        );
        assert!(
            !stopped.out.contains("the registry does not list"),
            "{}",
            stopped.out
        );

        let resumed = case.start(case.full(&["--resume", &AT.to_string()]), &typed(), AT + 60);
        assert_eq!(resumed.code, ExitCode::SUCCESS, "{}", resumed.said());
        for (at, asked) in [(1, false), (2, false), (3, true)] {
            assert_eq!(resumed.sent.contains(&facts_url(filer(at))), asked, "{at}");
        }
        assert!(
            resumed.out.ends_with(&last_lines(AT, 3, TURNED_AWAY)),
            "{}",
            resumed.out
        );
    }

    #[test]
    fn a_filing_two_filers_documents_carry_is_one_filing_and_two_filers() {
        let case = Case::new("turned-away-joint", &filers(2, |_| Behaves::Admitted));
        for at in 1..=2 {
            case.also_files(filer(at), &[("0009999991-30-000001", "DEF 14A")]);
        }
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert!(
            started
                .out
                .ends_with(&last_lines(AT, 2, &[("DEF 14A", 1, 2)])),
            "{}",
            started.out
        );
    }

    #[test]
    fn a_pass_whose_facts_are_all_on_listed_forms_prints_a_count_of_none() {
        let case = Case::new("turned-away-none", &filers(2, |_| Behaves::Admitted));
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert!(
            started.out.ends_with(&format!(
                "counted over 2 company facts documents:\n  none: 0 filings, 0 filers had one\n{}",
                no_time_after(AT)
            )),
            "{}",
            started.out
        );
    }

    #[test]
    fn a_company_facts_document_not_given_back_is_told_as_not_counted() {
        let case = with_filings_turned_away("turned-away-unread");
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());
        fs::remove_file(case.kept_file(&facts_url(filer(2)))).expect("removed");

        assert_eq!(
            counted_again(&case, 1..=3),
            format!(
                "{}  not in the count: 1 company facts documents the pass read that the kept \
                 folder did not give back\n",
                turned_away_lines(AT, 2, &[("DEF 14A", 1, 1)])
            )
        );
    }

    /// The count of pass [`AT`] over the filers `of`, taken after it from what
    /// the case's folder, journal and registry copy now hold.
    fn counted_again(case: &Case, of: std::ops::RangeInclusive<usize>) -> String {
        let journal = Journal::at(case.journal()).expect("the journal opens");
        let filers: Vec<Cik> = of.map(|at| Cik::new(filer(at))).collect();
        let mut out = Vec::new();
        turned_away(
            &mut out,
            &mut Rereading::egress(
                case.kept(),
                UNIX_EPOCH + Duration::from_secs(AT),
                Instant::now,
            ),
            &filers,
            &journal,
            &case.registry(),
            Pass::new(AT),
        )
        .expect("the journal reads");
        String::from_utf8(out).expect("text")
    }

    #[test]
    fn no_filings_turned_away_are_counted_over_a_registry_the_pass_did_not_read() {
        let case = with_filings_turned_away("turned-away-registry");
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        assert_eq!(
            counted_again(&case, 1..=3),
            turned_away_lines(AT, 3, TURNED_AWAY)
        );
        let none = format!("pass {AT} · no count of the filings the list of forms turned away: ");

        kind(&case.registry(), filer(9));
        assert_eq!(
            counted_again(&case, 1..=3),
            format!("{none}the registry is not the one the pass read\n")
        );
        assert_eq!(
            counted_again(&case, 9..=9),
            format!("{none}no verdict of this run names the registry the pass read\n")
        );

        fs::remove_file(case.registry().join("filings.toml")).expect("removed");
        let unread = counted_again(&case, 1..=3);
        assert!(
            unread.starts_with(&format!("{none}the registry cannot be read: ")),
            "{unread}"
        );
        assert!(!unread.contains("DEF 14A"), "{unread}");
    }

    #[test]
    fn the_three_times_printed_sum_to_the_steps_where_none_is_a_whole_millisecond() {
        let mut spent = [Duration::ZERO; 9];
        spent[Part::Transport as usize] = Duration::from_micros(1_000_000_900);
        spent[Part::Normalize as usize] = Duration::from_micros(200_000_900);
        spent[Part::StoreWrites as usize] = Duration::from_micros(4_900);
        let lines = step_times(
            AT,
            true,
            &[StepTime {
                step: Some(Step::Facts),
                ended: true,
                took: Duration::from_micros(1_234_567_900),
                spent,
            }],
        );
        assert_eq!(
            lines,
            format!(
                "{}  facts · 1,234.567 s:
    on the wire: 1,000.000 s
    the pace's waits: 0.000 s
    keeping documents: 0.000 s
    reading documents into facts or verdicts: 0.000 s
    normalize: 200.000 s
    the store's reads: 0.000 s
    likeness and analyze: 0.000 s
    the store's writes: 0.004 s
    the ledger: 0.000 s
    all else: 34.563 s
",
                times_heading(AT)
            )
        );
        parts_sum(&times(&lines, AT, "on the wire"));
    }

    /// A store every call on which moves the clock on by a second.
    struct Slow {
        clock: Rc<Cell<Instant>>,
    }

    impl Slow {
        fn pass_a_second(&self) {
            self.clock.set(self.clock.get() + Duration::from_secs(1));
        }
    }

    impl Reads for Slow {
        fn read(&self, _: &str) -> Result<Option<vfi_store::Kept>, Unread> {
            self.pass_a_second();
            Ok(None)
        }

        fn held(&self) -> Result<Vec<vfi_store::Held>, Unread> {
            self.pass_a_second();
            Ok(Vec::new())
        }

        fn query(&self, _: &vfi_store::Query) -> Result<vfi_store::Answer, Unread> {
            self.pass_a_second();
            Err(Unread::Io(io::Error::other("an invented failure")))
        }

        fn chosen(
            &self,
            _: &[Box<str>],
            _: &vfi_contracts::analyze_store::Premises,
            _: &dyn Fn(&[Period]) -> Vec<Period>,
        ) -> Result<vfi_store::Chosen, Unread> {
            self.pass_a_second();
            Err(Unread::Io(io::Error::other("an invented failure")))
        }
    }

    impl Writes for Slow {
        fn write(&mut self, _: &HandOver, _: &str) -> Result<(), Unwritten> {
            self.pass_a_second();
            Err(Unwritten::Busy)
        }

        fn remove(&mut self, _: &str) -> Result<bool, Unwritten> {
            self.pass_a_second();
            Ok(true)
        }
    }

    #[test]
    fn a_stores_writes_and_removals_are_timed_and_its_reads_are_not() {
        let case = Case::new("slow-store", &filers(1, |_| Behaves::Admitted));
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());
        let kept = LocalStore::open(&case.store())
            .expect("the store opens")
            .read(&ten(1))
            .expect("reads")
            .expect("held");

        let clock = Rc::new(Cell::new(Instant::now()));
        let mut slow = Slow {
            clock: Rc::clone(&clock),
        };
        let now = || clock.get();
        let spent = Spent::default();
        let mut timed = Timed {
            inner: &mut slow,
            now: &now,
            spent: spent.clone(),
        };

        assert!(timed.read(&ten(1)).expect("reads").is_none());
        assert!(timed.held().expect("reads").is_empty());
        assert_eq!(spent.so_far(), Duration::ZERO);
        assert!(matches!(
            timed.write(kept.handover(), "invented"),
            Err(Unwritten::Busy)
        ));
        assert_eq!(spent.so_far(), Duration::from_secs(1));
        assert!(timed.remove(&ten(1)).expect("removed"));
        assert_eq!(spent.so_far(), Duration::from_secs(2));
    }

    const fn ms(millis: u64) -> Duration {
        Duration::from_millis(millis)
    }

    // How far each call `pass` makes on what it is handed moves the driven
    // clock, no two alike.
    const WIRE: u64 = 1_000;
    const WAIT: u64 = 200;
    const KEEP: u64 = 30;
    const DATE: u64 = 7;
    const RECORD: u64 = 11;
    const VERDICTS: u64 = 13;
    const HELD: u64 = 17;
    const READ: u64 = 19;
    const WRITE: u64 = 23;
    const REMOVE: u64 = 29;

    /// What passes between a `facts` verdict and the call after it, and
    /// between a store's read and the call after it.
    const NORMALIZE: u64 = 4_000;
    const ANALYZE: u64 = 5_000;

    /// The journal, each call on which moves the driven clock on.
    struct SlowLedger {
        journal: Journal,
        clock: Driven,
    }

    impl FilerLedger for SlowLedger {
        fn record(&mut self, verdict: Record) -> Result<(), Unkept> {
            self.clock.on(ms(RECORD));
            self.journal.record(verdict)
        }

        fn verdicts(&self, filer: &FilerKey) -> Result<Vec<Record>, Unkept> {
            self.clock.on(ms(VERDICTS));
            self.journal.verdicts(filer)
        }
    }

    /// The store, each call on which moves the driven clock on, and after a
    /// read of which [`ANALYZE`] passes.
    struct SlowStore {
        store: LocalStore,
        clock: Driven,
    }

    impl Reads for SlowStore {
        fn read(&self, cik: &str) -> Result<Option<vfi_store::Kept>, Unread> {
            self.clock.on(ms(READ));
            self.clock.on_once_read(ms(ANALYZE));
            self.store.read(cik)
        }

        fn held(&self) -> Result<Vec<vfi_store::Held>, Unread> {
            self.clock.on(ms(HELD));
            self.store.held()
        }

        fn query(&self, query: &vfi_store::Query) -> Result<vfi_store::Answer, Unread> {
            self.store.query(query)
        }

        fn chosen(
            &self,
            metrics: &[Box<str>],
            premises: &vfi_contracts::analyze_store::Premises,
            wanted: &dyn Fn(&[Period]) -> Vec<Period>,
        ) -> Result<vfi_store::Chosen, Unread> {
            self.store.chosen(metrics, premises, wanted)
        }
    }

    impl Writes for SlowStore {
        fn write(&mut self, handover: &HandOver, written: &str) -> Result<(), Unwritten> {
            self.clock.on(ms(WRITE));
            self.store.write(handover, written)
        }

        fn remove(&mut self, cik: &str) -> Result<bool, Unwritten> {
            self.clock.on(ms(REMOVE));
            self.store.remove(cik)
        }
    }

    /// The times printed of a run numbered `number` over the case's one filer,
    /// which the store already holds, through the tool's own wrappers and with
    /// every call moving the driven clock on.
    fn each_call_moves_the_clock(case: &Case, number: u64) -> Vec<Printed> {
        let clock = &case.clock;
        let now = || clock.read(Duration::ZERO);
        let dated = |tick| Fixed {
            at: UNIX_EPOCH + Duration::from_secs(number),
            clock: clock.clone(),
            tick: ms(tick),
        };
        let run = Run {
            pass: Pass::new(number),
            resumes: false,
        };
        let spending = Rc::new(Spending::new(&now));
        let tally = Rc::default();
        let mut edgar = asking(
            Stand {
                tick: ms(WIRE),
                ..case.stand()
            },
            Declaration::new(DECLARED).expect("a declaration"),
            Turns {
                clock: clock.clone(),
                waits: Waits::Over(ms(WAIT)),
            },
            &spending,
            &tally,
            &case.kept(),
            run.pass,
            dated(KEEP),
        );
        let mut out = Vec::new();
        let mut watched = Watched::new(
            SlowLedger {
                journal: Journal::at(&case.journal()).expect("the journal opens"),
                clock: clock.clone(),
            },
            run,
            now(),
            spending,
            true,
            tally,
            &mut out,
        );
        let mut store = SlowStore {
            store: LocalStore::open(&case.store()).expect("the store opens"),
            clock: clock.clone(),
        };

        let ended = passed(
            &mut edgar,
            &mut watched,
            &mut store,
            &case.registry(),
            dated(DATE),
            || false,
            |step, _| {
                if step == Step::Facts {
                    clock.on(ms(NORMALIZE));
                }
            },
        );
        assert!(
            matches!(ended, Ok(vfi_corpus::Ended::Complete { .. })),
            "{ended:?}"
        );
        watched.line(true);

        let printed = times(
            &step_times(number, true, &watched.times),
            number,
            "on the wire",
        );
        parts_sum(&printed);
        printed
    }

    /// One filer the store holds, from an earlier pass over it.
    fn one_filer_held(test: &str) -> Case {
        let case = Case::new(test, &filers(1, |_| Behaves::Admitted));
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());
        case
    }

    /// The rule of the filer's latest `stored` verdict.
    fn stored_as(case: &Case) -> String {
        let journal = Journal::at(&case.journal()).expect("the journal opens");
        let verdicts = journal
            .verdicts(&FilerKey::Cik(Cik::new(filer(1))))
            .expect("the journal reads");
        let last = verdicts.last().expect("a verdict");
        assert_eq!(last.step(), Step::Stored);
        last.verdict().reason().name().to_owned()
    }

    /// The parts of `requests` requests answered and one verdict reached, then
    /// `ledger` spent in the ledger and nothing in any later part.
    fn asked(requests: u64, dates: u64, ledger: u64) -> [u64; 10] {
        [
            requests * WIRE,
            requests * WAIT,
            requests * KEEP,
            dates * DATE,
            0,
            0,
            0,
            0,
            ledger,
            0,
        ]
    }

    /// The seed, gate and history steps of one admitted filer. Each takes in
    /// the first request, and the date of the first verdict, of the next.
    fn before_the_facts_step(times: &[Printed]) {
        let steps: Vec<(&str, [u64; 10])> = times
            .iter()
            .map(|time| (time.step.as_str(), time.parts))
            .collect();
        assert_eq!(steps.len(), 4, "{times:?}");
        let then = RECORD + 3 * VERDICTS;
        assert_eq!(
            steps[..3],
            [
                ("seed", asked(2, 2, RECORD + 2 * VERDICTS)),
                ("gate", asked(1, 1, then)),
                ("history", asked(2, 1, then)),
            ]
        );
        assert_eq!(steps[3].0, "facts");
    }

    #[test]
    fn each_calls_time_is_its_own_parts_for_a_filer_written() {
        let case = one_filer_held("parts-written");
        case.reports(filer(1), &[]);
        let times = each_call_moves_the_clock(&case, AT + 60);
        assert_eq!(stored_as(&case), "written");

        before_the_facts_step(&times);
        assert_eq!(
            times[3].parts,
            [
                0,
                0,
                0,
                0,
                NORMALIZE,
                READ + HELD,
                ANALYZE + DATE,
                WRITE,
                2 * RECORD + 3 * VERDICTS,
                DATE,
            ]
        );
    }

    #[test]
    fn each_calls_time_is_its_own_parts_for_a_filer_left_unchanged() {
        let case = one_filer_held("parts-unchanged");
        let times = each_call_moves_the_clock(&case, AT + 60);
        assert_eq!(stored_as(&case), "unchanged");

        before_the_facts_step(&times);
        assert_eq!(
            times[3].parts,
            [
                0,
                0,
                0,
                0,
                NORMALIZE,
                READ + HELD,
                ANALYZE,
                0,
                2 * RECORD + 3 * VERDICTS,
                DATE,
            ]
        );
    }

    #[test]
    fn each_calls_time_is_its_own_parts_for_a_filer_normalize_could_not_date() {
        let case = one_filer_held("parts-undated");
        let undated =
            facts(filer(1)).replace(r#""filed":"2030-02-15""#, r#""filed":"the fifteenth""#);
        case.answer(&facts_url(filer(1)), Answer::Status(200, undated));
        let times = each_call_moves_the_clock(&case, AT + 60);
        assert_eq!(stored_as(&case), "kept");

        before_the_facts_step(&times);
        assert_eq!(
            times[3].parts,
            [
                0,
                0,
                0,
                0,
                NORMALIZE,
                HELD,
                0,
                0,
                2 * RECORD + 3 * VERDICTS,
                DATE,
            ]
        );
    }

    #[test]
    fn each_calls_time_is_its_own_parts_for_a_filer_removed_and_a_step_without_normalize_has_none()
    {
        let case = one_filer_held("parts-removed");
        case.behaves(filer(1), Behaves::Foreign);
        let times = each_call_moves_the_clock(&case, AT + 60);
        assert_eq!(stored_as(&case), "removed");

        let steps: Vec<&str> = times.iter().map(|time| time.step.as_str()).collect();
        assert_eq!(steps, ["seed", "gate"]);
        assert_eq!(times[0].parts, asked(2, 2, RECORD + 2 * VERDICTS));
        assert_eq!(
            times[1].parts,
            [
                0,
                0,
                0,
                0,
                0,
                HELD,
                0,
                REMOVE,
                2 * RECORD + 5 * VERDICTS,
                DATE,
            ]
        );
    }

    /// `pass` checks one stored filer before a resumed call's first request:
    /// it reads it back and analyzes it. A request ends that work.
    #[test]
    fn a_request_ends_the_work_before_it_and_begins_the_documents() {
        let clock = Driven::new();
        let now = || clock.read(Duration::ZERO);
        let spending = Spending::new(&now);

        spending.begin(Work::Analyze, now());
        clock.on(ms(5));
        spending.requested(now());
        clock.on(ms(3));
        spending.requested(now());
        clock.on(ms(4));
        spending.checked(false);
        clock.on(ms(2));
        spending.checked(true);
        clock.on(ms(1));
        spending.end(now());

        assert_eq!(spending.so_far(Part::Analyze), ms(5));
        assert_eq!(spending.so_far(Part::Documents), ms(9));
    }

    /// What was asked of a [`Within`], and that it came back from a wait.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Did {
        AskedToWait(Instant),
        CameBack(Instant),
    }

    /// A clock that writes down each wait asked of it, and comes back at the
    /// moment asked and no sooner.
    struct Within {
        clock: Driven,
        did: Arc<Mutex<Vec<Did>>>,
    }

    impl Clock for Within {
        fn now(&self) -> Instant {
            self.clock.at()
        }

        fn wait_until(&self, moment: Instant) {
            self.did
                .lock()
                .expect("held")
                .push(Did::AskedToWait(moment));
            let until = moment.saturating_duration_since(self.clock.at());
            self.clock.on(until);
            let back = Did::CameBack(self.clock.at());
            self.did.lock().expect("held").push(back);
        }
    }

    #[test]
    fn the_paces_clock_passes_every_question_to_the_clock_within_and_comes_back_no_sooner() {
        let clock = Driven::new();
        let did: Arc<Mutex<Vec<Did>>> = Arc::default();
        let nanos = Arc::new(AtomicU64::new(0));
        let waited = Waited {
            within: Within {
                clock: clock.clone(),
                did: Arc::clone(&did),
            },
            nanos: Arc::clone(&nanos),
        };

        let start = clock.at();
        assert_eq!(waited.now(), start);
        clock.on(ms(40));
        assert_eq!(waited.now(), start + ms(40));

        // Ahead by a nanosecond and by a turn, at the moment itself, and past.
        for (moment, back) in [
            (
                start + ms(40) + Duration::from_nanos(1),
                start + ms(40) + Duration::from_nanos(1),
            ),
            (start + ms(140), start + ms(140)),
            (start + ms(140), start + ms(140)),
            (start, start + ms(140)),
        ] {
            waited.wait_until(moment);
            assert_eq!(
                std::mem::take(&mut *did.lock().expect("held")),
                [Did::AskedToWait(moment), Did::CameBack(back)]
            );
            assert_eq!(waited.now(), clock.at());
        }
        assert_eq!(nanos.load(Ordering::Relaxed), 100_000_000);
    }

    #[test]
    fn a_pace_that_must_wait_shows_the_wait_and_a_run_over_kept_documents_shows_none() {
        let mut case = Case::new("waits", &filers(2, |_| Behaves::Admitted));
        case.tick = ms(30);
        case.waits = Waits::Until;
        let started = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(started.code, ExitCode::SUCCESS, "{}", started.said());

        let sent: Vec<Instant> = case.seen.borrow().iter().map(|seen| seen.at).collect();
        for pair in sent.windows(2) {
            assert_eq!(pair[1] - pair[0], MINIMUM_SPACING);
        }

        let printed = times(&started.out, AT, "on the wire");
        times_agree(&started.out, &printed);
        let wait = u64::try_from(MINIMUM_SPACING.as_millis()).expect("small") - 30;
        // The first request of all waits for nothing.
        let waits: Vec<(u64, u64)> = printed
            .iter()
            .map(|time| (time.inside(), time.of("the pace's waits")))
            .collect();
        assert_eq!(
            waits,
            [
                (2 * 30, wait),
                (2 * 30, 2 * wait),
                (3 * 30, 3 * wait),
                (2 * 30, 2 * wait),
            ]
        );
        for time in &printed {
            assert_eq!(time.took, time.inside() + time.of("the pace's waits"));
        }

        case.read_tick = ms(1);
        let number = AT + 60;
        let reread = case.reread(case.from_kept(&["--new"]), number, false);
        assert_eq!(reread.code, ExitCode::SUCCESS, "{}", reread.said());
        let printed = times(&reread.out, number, "reading the kept folder");
        times_agree(&reread.out, &printed);
        for time in &printed {
            assert!(time.inside() > 0, "{}", reread.out);
            assert_eq!(time.of("the pace's waits"), 0, "{}", reread.out);
            assert_eq!(time.of("keeping documents"), 0, "{}", reread.out);
        }
    }

    #[test]
    fn a_stopped_run_prints_its_times_its_last_step_unfinished_and_a_carried_on_call_its_own() {
        let mut case = Case::new("stopped-times", &filers(3, |_| Behaves::Admitted));
        case.tick = ms(700);
        case.stop_once_sent(facts_url(filer(1)));
        let stopped = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(stopped.code, ExitCode::SUCCESS, "{}", stopped.said());

        let inside = |out: &str, inside: &str| -> Vec<(String, u64)> {
            let printed = times(out, AT, inside);
            parts_sum(&printed);
            printed
                .iter()
                .map(|time| (time.step.clone(), time.inside()))
                .collect()
        };
        let named = |steps: &[(&str, u64)]| -> Vec<(String, u64)> {
            steps
                .iter()
                .map(|(step, requests)| ((*step).to_owned(), requests * 700))
                .collect()
        };
        assert_eq!(stopped.sent.len(), 9);
        assert_eq!(
            inside(&stopped.out, "on the wire"),
            named(&[
                ("seed", 2),
                ("gate", 3),
                ("history", 4),
                ("facts · unfinished", 0),
            ]),
            "{}",
            stopped.out
        );

        let resumed = case.start(case.full(&["--resume", &AT.to_string()]), &typed(), AT + 60);
        assert_eq!(resumed.code, ExitCode::SUCCESS, "{}", resumed.said());
        assert_eq!(resumed.sent.len(), 5);
        assert_eq!(
            inside(&resumed.out, "on the wire"),
            named(&[("facts", 5)]),
            "{}",
            resumed.out
        );
    }

    #[test]
    fn a_run_stopped_before_its_first_verdict_prints_its_times() {
        let mut case = Case::new("stopped-first", &filers(1, |_| Behaves::Admitted));
        case.tick = ms(700);
        case.stop_once_sent(MAP.to_owned());
        let stopped = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        let printed = times(&stopped.out, AT, "on the wire");
        parts_sum(&printed);
        assert_eq!(printed.len(), 1);
        assert_eq!(printed[0].step, "seed · unfinished");
        assert_eq!(printed[0].inside(), 700);

        case.stop_once_sent(MAP.to_owned());
        let again = case.start(case.full(&["--resume", &AT.to_string()]), &typed(), AT + 60);
        let printed = times(&again.out, AT, "on the wire");
        assert_eq!(printed.len(), 1);
        assert_eq!(printed[0].step, "before the first verdict · unfinished");
        assert_eq!(printed[0].inside(), 700);
    }

    #[test]
    fn a_filer_at_a_bound_is_in_the_size_above_it_and_one_with_no_periods_in_none() {
        let mut sizes = Sizes::default();
        for (at, facts) in [
            0, 4_999, 5_000, 9_999, 10_000, 19_999, 20_000, 29_999, 30_000, 39_999, 40_000, 90_000,
        ]
        .into_iter()
        .enumerate()
        {
            sizes.add(facts, Some(2), ms(1 << at), ms(3 << at));
        }
        sizes.add(4_999, None, ms(7), ms(0));
        sizes.add(40_000, None, ms(70), ms(9));

        let of = |at: u32, facts: u64| {
            let first = 1 << (2 * at);
            (2, facts, 4, 2 * facts, 3 * first, 9 * first)
        };
        assert_eq!(
            sizes.lines(AT),
            sizes_lines(
                AT,
                &[
                    (0, of(0, 4_999)),
                    (1, of(1, 14_999)),
                    (2, of(2, 29_999)),
                    (3, of(3, 49_999)),
                    (4, of(4, 69_999)),
                    (5, of(5, 130_000)),
                ],
                (2, 44_999, 77, 9)
            )
        );
    }

    /// The store, after a read of which an amount of the filer's own passes.
    struct OwnTime {
        store: LocalStore,
        clock: Driven,
        /// The filer whose write the store answers `Busy`.
        busy: Option<String>,
    }

    /// How long normalize takes over the `n`th invented filer, in
    /// milliseconds, and how long likeness and analyze do.
    fn own_time(n: u64) -> (u64, u64) {
        (1 << n, 1_000 << n)
    }

    impl Reads for OwnTime {
        fn read(&self, cik: &str) -> Result<Option<vfi_store::Kept>, Unread> {
            let n = cik.parse::<u64>().expect("ten digits") - filer(0);
            self.clock.on_once_read(ms(own_time(n).1));
            self.store.read(cik)
        }

        fn held(&self) -> Result<Vec<vfi_store::Held>, Unread> {
            self.store.held()
        }

        fn query(&self, query: &vfi_store::Query) -> Result<vfi_store::Answer, Unread> {
            self.store.query(query)
        }

        fn chosen(
            &self,
            metrics: &[Box<str>],
            premises: &vfi_contracts::analyze_store::Premises,
            wanted: &dyn Fn(&[Period]) -> Vec<Period>,
        ) -> Result<vfi_store::Chosen, Unread> {
            self.store.chosen(metrics, premises, wanted)
        }
    }

    impl Writes for OwnTime {
        fn write(&mut self, handover: &HandOver, written: &str) -> Result<(), Unwritten> {
            match self.busy.as_deref() == Some(handover.filer()) {
                true => Err(Unwritten::Busy),
                false => self.store.write(handover, written),
            }
        }

        fn remove(&mut self, cik: &str) -> Result<bool, Unwritten> {
            self.store.remove(cik)
        }
    }

    /// What run `number` over the case's filers prints of its facts step's
    /// parts and sizes, each filer taking its [`own_time`], and how it ended.
    fn each_filer_takes_its_own_time(
        case: &Case,
        number: u64,
        busy: Option<String>,
    ) -> (Printed, String, vfi_corpus::Ended) {
        let clock = &case.clock;
        let now = || clock.read(Duration::ZERO);
        let dated = Fixed {
            at: UNIX_EPOCH + Duration::from_secs(number),
            clock: clock.clone(),
            tick: Duration::ZERO,
        };
        let run = Run {
            pass: Pass::new(number),
            resumes: false,
        };
        let spending = Rc::new(Spending::new(&now));
        let tally = Rc::default();
        let mut edgar = asking(
            case.stand(),
            Declaration::new(DECLARED).expect("a declaration"),
            Turns {
                clock: clock.clone(),
                waits: Waits::Never,
            },
            &spending,
            &tally,
            &case.kept(),
            run.pass,
            dated.clone(),
        );
        let journal = Journal::at(&case.journal()).expect("the journal opens");
        let mut out = Vec::new();
        let mut watched = Watched::new(journal, run, now(), spending, true, tally, &mut out);
        let mut store = OwnTime {
            store: LocalStore::open(&case.store()).expect("the store opens"),
            clock: clock.clone(),
            busy,
        };

        // The facts step goes over the filers in the map's order, which is the
        // order of their places.
        let ended = passed(
            &mut edgar,
            &mut watched,
            &mut store,
            &case.registry(),
            dated,
            || false,
            |step, judged| {
                if step == Step::Facts {
                    clock.on(ms(own_time(judged).0));
                }
            },
        )
        .expect("the pass runs");
        match ended {
            vfi_corpus::Ended::Complete { .. } => watched.line(true),
            vfi_corpus::Ended::Stopped { .. } => watched.stopped(),
        }

        let printed = times(
            &step_times(number, true, &watched.times),
            number,
            "on the wire",
        );
        parts_sum(&printed);
        let facts_step = printed.into_iter().last().expect("a step");
        (facts_step, watched.by_size(), ended)
    }

    /// `n` filings of two facts each, on a form that answers nothing.
    fn beside(n: usize) -> Vec<(&'static str, &'static str)> {
        vec![("0009999991-30-000001", "DEF 14A"); n]
    }

    /// Six filers the store holds, answered again with: other facts; the same;
    /// facts normalize cannot date; 5,000 facts; 4,998 facts; and none, which
    /// the facts step leaves out.
    fn six_filers(test: &str) -> Case {
        let case = Case::new(test, &filers(6, |_| Behaves::Admitted));
        // These two then report no current subtotal, so they are written again.
        case.reports(filer(4), &[]);
        case.reports(filer(5), &[]);
        let first = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert_eq!(first.code, ExitCode::SUCCESS, "{}", first.said());

        case.reports(filer(1), &[]);
        let undated =
            facts(filer(3)).replace(r#""filed":"2030-02-15""#, r#""filed":"the fifteenth""#);
        case.answer(&facts_url(filer(3)), Answer::Status(200, undated));
        case.also_files(filer(4), &beside(2_490));
        case.also_files(filer(5), &beside(2_489));
        case.answer(
            &facts_url(filer(6)),
            Answer::Status(200, facts_of(filer(6), &[])),
        );
        case
    }

    #[test]
    fn a_sizes_figures_are_its_own_filers_and_those_with_no_periods_are_counted_apart() {
        let case = six_filers("sizes");
        let number = AT + 60;
        let (facts_step, by_size, ended) = each_filer_takes_its_own_time(&case, number, None);
        assert!(matches!(ended, vfi_corpus::Ended::Complete { .. }));

        let [one, four, five] = [1, 4, 5].map(|n| periods_of(&case, n));
        assert!(one > 0 && four > 0 && five > 0);
        let normalize = |n| own_time(n).0;
        let analyze = |n| own_time(n).1;
        assert_eq!(
            by_size,
            sizes_lines(
                number,
                &[
                    (
                        0,
                        (
                            2,
                            24 + 4_998,
                            one + five,
                            24 * one + 4_998 * five,
                            normalize(1) + normalize(5),
                            analyze(1) + analyze(5),
                        )
                    ),
                    (1, (1, 5_000, four, 5_000 * four, normalize(4), analyze(4))),
                ],
                // The filer normalize could not date never reached analyze.
                (2, 20 + 20, normalize(2) + normalize(3), analyze(2))
            )
        );
        assert_eq!(
            facts_step.of("normalize"),
            (1..=5).map(normalize).sum::<u64>()
        );
        assert_eq!(
            facts_step.of("likeness and analyze"),
            [1, 2, 4, 5].map(analyze).iter().sum::<u64>()
        );
    }

    #[test]
    fn a_filer_whose_write_stopped_the_run_is_counted_apart() {
        let case = six_filers("sizes-busy");
        let number = AT + 60;
        let (facts_step, by_size, ended) =
            each_filer_takes_its_own_time(&case, number, Some(ten(1)));
        assert!(matches!(ended, vfi_corpus::Ended::Stopped { .. }));
        assert_eq!(facts_step.step, "facts · unfinished");
        let (normalize, analyze) = own_time(1);
        assert_eq!(
            by_size,
            sizes_lines(number, &[], (1, 24, normalize, analyze))
        );
    }

    #[test]
    fn the_sizes_are_printed_with_the_facts_steps_times_and_the_two_times_on_completion_alone() {
        const TWO_TIMES: &str = "two more times, after the run";
        const BY_SIZE: &str = "the facts step by size of filer";
        let mut case = Case::new("two-times", &filers(3, |_| Behaves::Admitted));
        case.stop_once_sent(submissions_url(filer(2)));
        let at_the_gate = case.start(case.full(&["--new", "--new-store"]), &typed(), AT);
        assert!(at_the_gate.out.contains(&format!("pass {AT} stopped:")));
        assert!(!at_the_gate.out.contains(BY_SIZE), "{}", at_the_gate.out);
        assert!(!at_the_gate.out.contains(TWO_TIMES), "{}", at_the_gate.out);

        let resume = AT.to_string();
        case.stop_once_sent(facts_url(filer(1)));
        let at_facts = case.start(case.full(&["--resume", &resume]), &typed(), AT + 60);
        assert!(at_facts.out.contains(&format!("pass {AT} stopped:")));
        let periods = periods_of(&case, 1);
        let of = |filers: u64| {
            let size = (
                filers,
                20 * filers,
                periods * filers,
                20 * periods * filers,
                0,
                0,
            );
            sizes_lines(AT, &[(0, size)], (0, 0, 0, 0))
        };
        assert!(at_facts.out.contains(&of(1)), "{}", at_facts.out);
        assert!(!at_facts.out.contains(TWO_TIMES), "{}", at_facts.out);

        // Only the count of forms reads the clock between its own two
        // readings: twice for each of the two requests a filer takes.
        case.read_tick = ms(10);
        let completed = case.start(case.full(&["--resume", &resume]), &typed(), AT + 120);
        assert_eq!(completed.code, ExitCode::SUCCESS, "{}", completed.said());
        let sizes = completed.out.split(BY_SIZE).nth(1).expect("printed");
        assert!(sizes.contains("under 5,000 facts: 2 filers, 40 facts, "));
        assert!(
            completed.out.ends_with(&format!(
                "pass {AT} · {TWO_TIMES} and in no step's:
  the store's report with the default ranking: 0.010 s
  reading every kept company facts document again, for the count of forms turned away: 0.130 s
"
            )),
            "{}",
            completed.out
        );
    }
}
