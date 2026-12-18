//! The ledger's `stored` step: one verdict per filer per run, after the store
//! call or the decision not to make one, under the table of
//! `docs/adr/who-runs-the-corpus-pass-and-writes-to-store.md`.

use std::fmt;
use std::rc::Rc;
use std::time::SystemTime;

use vfi_fetch::funnel::Calendar;
use vfi_fetch::ledger::{
    FilerKey, FilerLedger, Pass, Reason, Record, Ruleset, Step, Unkept, Verdict, When,
};
use vfi_normalize::history::{Likeness, Undated};
use vfi_store::Refusal;

use crate::ledger::Handle;
use crate::shortlist::NoPrice;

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
    /// The registry a pass read. A shortlist reads none.
    version: Option<String>,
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
        version: Option<String>,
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
    ) -> Result<(), Unkept> {
        let reason = wrote(periods, likeness, kept_valuation_date, carried);
        self.record(filer, Verdict::Admitted(self.registered(reason)))
    }

    pub(crate) fn unchanged(&self, filer: &FilerKey, written: &str) -> Result<(), Unkept> {
        let reason = Reason::new(UNCHANGED, "rows written", written);
        self.record(filer, Verdict::Admitted(self.registered(reason)))
    }

    /// A shortlist wrote the filer, its history the one store held, so `Equal`
    /// to it, replacing any crossing store held. A pass's verdict names the
    /// registry it read, and a shortlist reads none.
    pub(crate) fn shortlisted(
        &self,
        filer: &FilerKey,
        periods: usize,
        kept_valuation_date: Option<&str>,
        without_price: Option<&NoPrice>,
    ) -> Result<(), Unkept> {
        let mut reason = wrote(periods, Some(Likeness::Equal), kept_valuation_date, false);
        if let Some(because) = without_price {
            reason = reason.and("written without a price", because);
        }
        self.record(filer, Verdict::Admitted(reason))
    }

    /// A shortlist wrote nothing for the filer, for a price failure.
    pub(crate) fn unpriced(&self, filer: &FilerKey, because: &NoPrice) -> Result<(), Unkept> {
        let reason = Reason::new(KEPT, "price failure", because);
        self.record(filer, Verdict::Unjudged(reason))
    }

    fn registered(&self, reason: Reason) -> Reason {
        match &self.version {
            Some(version) => reason.and(REGISTRY, version),
            None => reason,
        }
    }

    pub(crate) fn undated(&self, filer: &FilerKey, undated: &Undated) -> Result<(), Unkept> {
        let reason = Reason::new(KEPT, "undated filings", undated.accessions().join(", "));
        self.record(filer, Verdict::Unjudged(reason))
    }

    pub(crate) fn refused(&self, filer: &FilerKey, refusal: &Refusal) -> Result<(), Unkept> {
        let reason = Reason::new(KEPT, "store refused", refusal);
        self.record(filer, Verdict::Unjudged(reason))
    }

    /// The verdict for a filer the pass wrote nothing for, once store has
    /// removed it where `judged` removes.
    pub(crate) fn after(&self, filer: &FilerKey, judged: Judged) -> Result<(), Unkept> {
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
    fn record(&self, filer: &FilerKey, verdict: Verdict) -> Result<(), Unkept> {
        let Some(last) = self.handle.verdicts_of(filer)?.pop() else {
            return Ok(());
        };
        let record = Record::new(
            last.filer().clone(),
            Step::Stored,
            verdict,
            last.source().clone(),
            When::new(self.now(), self.pass, RULES),
        );
        self.handle.clone().record(record)
    }
}

/// Admitted, written: the periods, the likeness, and the valuation date of the
/// crossing store held, carried or replaced.
fn wrote(
    periods: usize,
    likeness: Option<Likeness>,
    kept_valuation_date: Option<&str>,
    carried: bool,
) -> Reason {
    let reason = Reason::new(WRITTEN, "periods", periods).and("likeness", spelled(likeness));
    match (kept_valuation_date, carried) {
        (Some(date), true) => reason.and("crossing carried, valued at", date),
        (Some(date), false) => reason.and("crossing replaced, valued at", date),
        (None, _) => reason,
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
