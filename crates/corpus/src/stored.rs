//! The ledger's `stored` step: one verdict per filer per run, after the store
//! call or the decision not to make one, under the table of
//! `docs/adr/who-runs-the-corpus-pass-and-writes-to-store.md`.

use std::fmt;
use std::rc::Rc;
use std::time::SystemTime;

use vfi_fetch::funnel::Calendar;
use vfi_fetch::ledger::{
    FilerKey, FilerLedger, Pass, Reason, Record, Ruleset, Step, Verdict, When,
};
use vfi_normalize::history::{Likeness, Undated};
use vfi_store::Refusal;

use crate::Halted;
use crate::ledger::Handle;

/// The version of these rules, carried by every verdict they record.
const RULES: Ruleset = Ruleset::version(1);

/// Admitted: the filer was written to store.
const WRITTEN: &str = "written";

/// Admitted: the filer's history and premises equal store's, so nothing was
/// written and the rows of an earlier run stand.
const UNCHANGED: &str = "unchanged";

/// Rejected: the filer left the scope this pass, and store holds it no more.
const REMOVED: &str = "removed";

/// Unjudged: nothing was written, and what store holds stands.
const KEPT: &str = "kept";

/// What an Admitted verdict names the registry the pass read under.
pub(crate) const REGISTRY: &str = "registry";

/// Records `stored` verdicts for one run.
pub(crate) struct Stored<'a, L> {
    handle: Handle<'a, L>,
    pass: Pass,
    calendar: Rc<dyn Calendar>,
    version: String,
}

/// What the funnel decided this pass about a filer store holds that the pass
/// wrote nothing for.
pub(crate) enum Judged {
    /// The seed set no longer names it.
    Unnamed,
    /// A step rejected it, by this rule.
    Rejected { step: Step, rule: String },
    /// A step could not judge it, by this rule.
    Unjudged { step: Step, rule: String },
}

impl Judged {
    pub(crate) fn removes(&self) -> bool {
        !matches!(self, Judged::Unjudged { .. })
    }
}

/// The first step at which the filer did not go on this pass, or nothing where
/// it went on at every step it reached.
pub(crate) fn judged(verdicts: &[Record], pass: Pass, named: bool) -> Option<Judged> {
    if !named {
        return Some(Judged::Unnamed);
    }
    for step in [Step::Seed, Step::Metadata, Step::History, Step::Facts] {
        let latest = verdicts
            .iter()
            .rev()
            .find(|record| record.step() == step && record.when().pass() == pass)?;
        let rule = latest.verdict().reason().name().to_owned();
        match latest.verdict() {
            Verdict::Admitted(_) => {}
            Verdict::Rejected(_) => return Some(Judged::Rejected { step, rule }),
            Verdict::Unjudged(_) => return Some(Judged::Unjudged { step, rule }),
        }
    }
    None
}

impl<'a, L: FilerLedger> Stored<'a, L> {
    pub(crate) fn new(
        handle: Handle<'a, L>,
        pass: Pass,
        calendar: Rc<dyn Calendar>,
        version: String,
    ) -> Self {
        Self {
            handle,
            pass,
            calendar,
            version,
        }
    }

    pub(crate) fn now(&self) -> SystemTime {
        self.calendar.now()
    }

    pub(crate) fn written(
        &self,
        filer: &FilerKey,
        periods: usize,
        likeness: Option<Likeness>,
        kept_valuation_date: Option<&str>,
        carried: bool,
    ) -> Result<(), Halted> {
        let mut reason =
            Reason::new(WRITTEN, "periods", periods).and("likeness", spelled(likeness));
        if let Some(date) = kept_valuation_date {
            reason = match carried {
                true => reason.and("crossing carried, valued at", date),
                false => reason.and("crossing replaced, valued at", date),
            };
        }
        self.record(
            filer,
            Verdict::Admitted(reason.and(REGISTRY, &self.version)),
        )
    }

    pub(crate) fn unchanged(&self, filer: &FilerKey, written: &str) -> Result<(), Halted> {
        let reason = Reason::new(UNCHANGED, "rows written", written).and(REGISTRY, &self.version);
        self.record(filer, Verdict::Admitted(reason))
    }

    pub(crate) fn undated(&self, filer: &FilerKey, undated: &Undated) -> Result<(), Halted> {
        let reason = Reason::new(KEPT, "undated filings", undated.accessions().join(", "));
        self.record(filer, Verdict::Unjudged(reason))
    }

    pub(crate) fn refused(&self, filer: &FilerKey, refusal: &Refusal) -> Result<(), Halted> {
        let reason = Reason::new(KEPT, "store refused", refusal);
        self.record(filer, Verdict::Unjudged(reason))
    }

    /// The verdict for a filer the pass wrote nothing for, once store has
    /// removed it where `judged` removes.
    pub(crate) fn after(&self, filer: &FilerKey, judged: Judged) -> Result<(), Halted> {
        let verdict = match judged {
            Judged::Unnamed => {
                Verdict::Rejected(Reason::new(REMOVED, "named by the seed set", "no"))
            }
            Judged::Rejected { step, rule } => Verdict::Rejected(
                Reason::new(REMOVED, "rejected at", Spelled(step)).and("rule", rule),
            ),
            Judged::Unjudged { step, rule } => {
                Verdict::Unjudged(Reason::new(KEPT, "unjudged at", Spelled(step)).and("rule", rule))
            }
        };
        self.record(filer, verdict)
    }

    /// `verdict`, filed under the filer and source of the filer's last record,
    /// since a source is fetch's to make. A filer with no record has no source
    /// to take, and nothing is recorded for it.
    fn record(&self, filer: &FilerKey, verdict: Verdict) -> Result<(), Halted> {
        let Some(last) = self
            .handle
            .verdicts_of(filer)
            .map_err(Halted::Unkept)?
            .pop()
        else {
            return Ok(());
        };
        let record = Record::new(
            last.filer().clone(),
            Step::Stored,
            verdict,
            last.source().clone(),
            When::new(self.now(), self.pass, RULES),
        );
        self.handle.clone().record(record).map_err(Halted::Unkept)
    }
}

fn spelled(likeness: Option<Likeness>) -> &'static str {
    match likeness {
        None => "nothing held",
        Some(Likeness::Equal) => "Equal",
        Some(Likeness::OtherRegistry) => "OtherRegistry",
        Some(Likeness::Unlike) => "Unlike",
    }
}

/// A step as the journal spells it.
struct Spelled(Step);

impl fmt::Display for Spelled {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self.0 {
            Step::Seed => "seed",
            Step::Metadata => "metadata",
            Step::History => "history",
            Step::Facts => "facts",
            Step::Stored => "stored",
        })
    }
}
