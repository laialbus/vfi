//! The corpus pass: every filer EDGAR publishes, through the funnel, normalize
//! and analyze, into store, with a verdict on the ledger for every write made
//! or declined; the priced shortlist, valued from what store holds; and the
//! ranking of what store holds, under premises its caller reads from store.
//!
//! This is not a pipeline stage. It sits above the pipeline beside
//! `vfi-valuation`, calls the stages in their order, and no stage depends on
//! it. The one crate that may is `vfi-boundary`, the shell's door to the engine.
//! It is the one crate that writes to store. Why, and everything it does for a
//! filer, is `docs/adr/who-runs-the-corpus-pass-and-writes-to-store.md`.
//!
//! [`pass`], [`value_shortlist`], [`rank_stored`] and [`premises_held`] are
//! the entry points. Each is handed everything it reads and keeps nothing
//! between calls. A pass is handed no price transport, key or spent record, so
//! it cannot ask a price. A shortlist asks prices only through the price
//! request it is handed, which holds the key, and through `vfi-valuation`. A
//! ranking is handed a store it can only read, and no ledger, transport or
//! key. So is [`premises_held`], which gives each set of premises store's
//! filers are held under, for a ranking's caller to name one in its request.
//!
//! Two rules a caller on either side of the shell's door needs stand here
//! once: [`Repository`], which says whether a path's real place is outside
//! the repository the engine was built from, and [`day_of`], the day a
//! moment falls on. Neither is handed a store, a ledger or a key.

mod ledger;
mod moment;
mod place;
mod premises;
mod ranking;
mod resume;
mod shortlist;
mod stored;
mod written;

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;
use std::rc::Rc;
use std::time::SystemTime;

use vfi_analyze::rank::{Answer, Request};
use vfi_analyze::{AnotherFiler, Settings, analyze};
use vfi_contracts::analyze_store::{Premises, Prices};
use vfi_contracts::fetch_normalize;
use vfi_fetch::funnel::{self, Calendar, Sweep, Unswept};
use vfi_fetch::ledger::{FilerKey, FilerLedger, Step, Unkept};
use vfi_fetch::{Cik, Egress, Transport};
use vfi_normalize::history::{self, Likeness};
use vfi_normalize::registry::{Refusal, Registry};
use vfi_store::{Reads, Unread, Unwritten, Writes};

pub use moment::{day_of, moment_of};
pub use place::{Misplaced, Repository};
pub use premises::premises_held;
pub use ranking::Unranked;
pub use shortlist::{
    NoPrice, SHORTLIST_MOST, Shortlist, Shortlisted, Unshortlisted, Unstored, value_shortlist,
};
pub use vfi_fetch::ledger::Pass;

use ledger::Handle;
use stored::Stored;

/// Which pass a call runs, and whether it resumes one that stopped.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Run {
    /// Chosen by the caller. The record recommends the run's start in seconds
    /// since the epoch, so nothing keeps a counter.
    pub pass: Pass,
    /// Whether this call carries on a pass of the same number that stopped.
    pub resumes: bool,
}

/// How a pass that ran ended.
#[derive(Debug)]
pub enum Ended {
    /// Every step ran over every filer, and filers that left the scope were
    /// removed.
    Complete { run: Run },
    /// The pass stopped between two filers. Nothing was removed, and the same
    /// run marked as resuming carries it on.
    Stopped { run: Run, by: Halt },
}

/// What stopped a pass or a shortlist.
#[derive(Debug)]
pub enum Halt {
    /// The stop check said stop.
    Asked,
    /// Store answered `Busy` or `Io` to a write or a removal.
    Unwritten(Unwritten),
    /// Store could not read back what it keeps for a filer.
    Unread(Unread),
}

/// Why a pass did not run, or could not go on.
#[derive(Debug)]
pub enum Unpassed {
    /// A resume under premises other than the run's. Nothing was sent or
    /// written.
    Unresumable { run: Run, because: Unresumable },
    /// The registry could not be read. Nothing was sent or written.
    Registry(Refusal),
    /// The funnel ended for a reason other than the stop check: EDGAR's map did
    /// not arrive, or the ledger did not keep or read back a verdict.
    Funnel(Unswept),
    /// The ledger did not keep or read back a verdict of this crate's own.
    Unkept(Unkept),
    /// Analyze refused a stored crossing as another filer's. Store keeps a
    /// crossing only inside the hand-over of its own filer, so this is a
    /// defect.
    AnotherFiler(AnotherFiler),
}

/// Why a resume was refused.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unresumable {
    /// The filer compared was written under other premises, under another
    /// registry, or both.
    Differs { premises: bool, registry: bool },
    /// The run wrote filers, and a later run has written every one of them
    /// since, so none is left to compare against.
    NoneComparable,
}

impl fmt::Display for Unpassed {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unpassed::Unresumable { run, because } => write!(
                out,
                "pass {} cannot be resumed: {because}",
                run.pass.as_number()
            ),
            Unpassed::Registry(refusal) => write!(out, "the registry cannot be read: {refusal}"),
            Unpassed::Funnel(why) => why.fmt(out),
            Unpassed::Unkept(why) => why.fmt(out),
            Unpassed::AnotherFiler(another) => another.fmt(out),
        }
    }
}

impl fmt::Display for Unresumable {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unresumable::Differs {
                premises: true,
                registry: true,
            } => write!(out, "the settings or method and the registry have changed"),
            Unresumable::Differs { premises: true, .. } => {
                write!(out, "the settings or method have changed")
            }
            Unresumable::Differs { .. } => write!(out, "the registry has changed"),
            Unresumable::NoneComparable => write!(
                out,
                "every filer it wrote has been written by another run since"
            ),
        }
    }
}

impl std::error::Error for Unpassed {}

/// `rank`'s answer to `request` over every filer `store` holds under the
/// request's premises, each read at its latest year and the instant that
/// year ends at.
///
/// Store is asked once, through `Reads::chosen`: the metrics the request
/// names, each once, its premises, and analyze's function that names the
/// periods read among one filer's durations. What it is asked is the same
/// whatever the number of filers held, and the filers and their rows are of
/// one transaction.
//
// The first `pub fn` in this file with its signature on one line ending in
// `{`, which the benchmark proof in `scripts/gates.sh` slows. Every ranking
// goes through it, so `tests/bench.rs` counts what the proof adds.
pub fn rank_stored<S: Reads>(store: &S, request: &Request) -> Result<Answer, Unranked> {
    ranking::ranked(store, request)
}

/// The corpus pass, or the rest of one where `run` resumes it.
///
/// EDGAR is asked through `edgar`, every verdict goes to `ledger`, and every
/// write and removal to `store`. The registry under `registry` is read once.
/// `calendar` dates each verdict and each write. `stopping` is asked between
/// filers, and `progress` is told a step and how many filers have a verdict at
/// it in this run each time one is recorded.
#[allow(clippy::too_many_arguments)]
pub fn pass<T, L, S>(
    edgar: &mut Egress<T>,
    ledger: &mut L,
    store: &mut S,
    registry: &Path,
    settings: &Settings,
    run: Run,
    calendar: impl Calendar + 'static,
    mut stopping: impl FnMut() -> bool,
    mut progress: impl FnMut(Step, u64),
) -> Result<Ended, Unpassed>
where
    T: Transport,
    L: FilerLedger,
    S: Writes,
{
    let registry = Registry::read_from(registry).map_err(Unpassed::Registry)?;
    let version = registry.version().rendered();
    let calendar: Rc<dyn Calendar> = Rc::new(calendar);

    if run.resumes {
        match resume::check(&*ledger, &*store, run.pass, settings, &version) {
            Ok(Ok(())) => {}
            Ok(Err(because)) => return Err(Unpassed::Unresumable { run, because }),
            Err(why) => return why.ended(run),
        }
    }

    let handle = Handle::new(ledger, run, &mut progress);
    let stored = Stored::new(
        handle.clone(),
        run.pass,
        Rc::clone(&calendar),
        Some(version),
    );
    let sweep = Sweep::new(run.pass, Dated(calendar));
    let halted: RefCell<Option<Halted>> = RefCell::new(None);
    let mut check = || halted.borrow().is_some() || stopping();

    let swept = (|| {
        let considered = funnel::seed(edgar, &mut handle.clone(), &sweep, &mut check)?;
        let handed = |step| {
            resume::handed(&handle, run, &considered, step).map_err(|why| Unswept::Unkept { why })
        };
        let gate = handed(Step::Metadata)?;
        funnel::gate(edgar, &mut handle.clone(), &sweep, &gate, &mut check)?;
        let history = handed(Step::History)?;
        funnel::history(edgar, &mut handle.clone(), &sweep, &history, &mut check)?;
        let facts = handed(Step::Facts)?;
        funnel::facts(
            edgar,
            &mut handle.clone(),
            &sweep,
            &facts,
            &mut check,
            |facts| {
                if halted.borrow().is_some() {
                    return;
                }
                if let Err(why) = one(&registry, store, settings, &stored, run.pass, &facts) {
                    *halted.borrow_mut() = Some(why);
                }
            },
        )?;
        Ok(considered)
    })();

    // A store failure at the last filer meets no stop check after it, so the
    // funnel ends as if complete.
    let halted = halted.into_inner();
    let considered = match (swept, halted) {
        (_, Some(why)) => return why.ended(run),
        (Ok(considered), None) => considered,
        (Err(Unswept::Stopped), None) => return Ok(stopped(run, Halt::Asked)),
        (Err(why), None) => return Err(Unpassed::Funnel(why)),
    };

    match remove(store, &handle, &stored, run.pass, &considered) {
        Ok(()) => Ok(Ended::Complete { run }),
        Err(why) => why.ended(run),
    }
}

fn stopped(run: Run, by: Halt) -> Ended {
    Ended::Stopped { run, by }
}

/// What ends a pass from inside a filer's work.
enum Halted {
    Unkept(Unkept),
    Unread(Unread),
    Unwritten(Unwritten),
    AnotherFiler(AnotherFiler),
}

impl From<Unkept> for Halted {
    fn from(why: Unkept) -> Self {
        Halted::Unkept(why)
    }
}

impl Halted {
    fn ended(self, run: Run) -> Result<Ended, Unpassed> {
        match self {
            Halted::Unkept(why) => Err(Unpassed::Unkept(why)),
            Halted::AnotherFiler(another) => Err(Unpassed::AnotherFiler(another)),
            Halted::Unread(why) => Ok(stopped(run, Halt::Unread(why))),
            Halted::Unwritten(why) => Ok(stopped(run, Halt::Unwritten(why))),
        }
    }
}

/// The five steps for one filer whose facts arrived.
fn one<L: FilerLedger, S: Writes>(
    registry: &Registry,
    store: &mut S,
    settings: &Settings,
    stored: &Stored<'_, L>,
    pass: Pass,
    facts: &fetch_normalize::Filer,
) -> Result<(), Halted> {
    let key = key_of(&facts.cik);

    let history = match history::history(registry, facts) {
        Ok(history) => history,
        Err(undated) => return Ok(stored.undated(&key, &undated)?),
    };

    let kept = store.read(&facts.cik).map_err(Halted::Unread)?;
    let likeness = kept
        .as_ref()
        .map(|kept| history::likeness(&history, kept.handover().history()));
    let kept_crossing = kept
        .as_ref()
        .and_then(|kept| match kept.handover().prices() {
            Prices::Asked { crossing } => Some(crossing),
            Prices::NotAsked {} => None,
        });
    let carried = match likeness {
        Some(Likeness::Equal | Likeness::OtherRegistry) => kept_crossing.cloned(),
        _ => None,
    };

    let handover = analyze(history, carried, settings).map_err(Halted::AnotherFiler)?;

    if let (Some(kept), Some(Likeness::Equal)) = (&kept, likeness)
        && alike(handover.premises(), kept.handover().premises())
    {
        return Ok(stored.unchanged(&key, kept.written())?);
    }

    let at = written::at(pass, stored.now());
    match store.write(&handover, &at) {
        Ok(()) => Ok(stored.written(
            &key,
            handover.results().len(),
            likeness,
            kept_crossing.map(|crossing| crossing.valuation_date()),
            matches!(handover.prices(), Prices::Asked { .. }),
        )?),
        Err(Unwritten::Refused(refusal)) => Ok(stored.refused(&key, &refusal)?),
        Err(why) => Err(Halted::Unwritten(why)),
    }
}

/// The same method version, and the same settings as a set.
fn alike(one: &Premises, other: &Premises) -> bool {
    let settings = |premises: &Premises| -> BTreeSet<(Box<str>, Box<str>)> {
        premises
            .settings()
            .iter()
            .map(|setting| (setting.name.clone(), setting.value.clone()))
            .collect()
    };
    one.method_version() == other.method_version()
        && one.settings().len() == other.settings().len()
        && settings(one) == settings(other)
}

/// The ledger's key for a filer named by its ten digits.
fn key_of(cik: &str) -> FilerKey {
    FilerKey::Cik(Cik::new(
        cik.parse()
            .expect("fetch and store name a filer by the digits of its key"),
    ))
}

/// At the end of a complete pass: each filer store holds that the pass gave no
/// `stored` verdict, removed where a step rejected it or the seed set no longer
/// names it, and kept where a step could not judge it.
fn remove<L: FilerLedger, S: Writes>(
    store: &mut S,
    handle: &Handle<'_, L>,
    stored: &Stored<'_, L>,
    pass: Pass,
    considered: &[FilerKey],
) -> Result<(), Halted> {
    let considered: BTreeSet<&FilerKey> = considered.iter().collect();
    for held in store.held().map_err(Halted::Unread)? {
        let key = key_of(held.cik());
        let verdicts = handle.verdicts_of(&key).map_err(Halted::Unkept)?;
        if verdicts.is_empty()
            || verdicts
                .iter()
                .any(|record| record.step() == Step::Stored && record.when().pass() == pass)
        {
            continue;
        }

        let Some(judged) = stored::judged(&verdicts, pass, considered.contains(&key)) else {
            continue;
        };
        if judged.removes() {
            match store.remove(held.cik()) {
                Ok(_) => {}
                Err(Unwritten::Refused(refusal)) => {
                    stored.refused(&key, &refusal)?;
                    continue;
                }
                Err(why) => return Err(Halted::Unwritten(why)),
            }
        }
        stored.after(&key, judged)?;
    }
    Ok(())
}

/// The calendar handed, shared between the sweep and the pass's own verdicts.
struct Dated(Rc<dyn Calendar>);

impl Calendar for Dated {
    fn now(&self) -> SystemTime {
        self.0.now()
    }
}
