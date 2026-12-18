//! The fourth step: what the filer reported in what it filed.
//!
//! It asks about the filers the history step admitted and about nobody else,
//! read back out of the ledger rather than carried here, so a filer whose
//! history was rejected or never arrived is not asked about whatever the keys
//! handed to this step say.
//!
//! The retrieval is [`crate::company_facts`], which already exists, and this
//! step adds no second way to ask for facts. What it adds is the boundary and
//! the verdict. Why this document and what crosses out of it is
//! `docs/adr/fetch-normalize-contract.md`.
//!
//! Three outcomes, and each of them goes on record. The facts arrived, and they
//! are what normalize reads. The document arrived and holds no fact, which is
//! an answer: an empty fact set does not cross the boundary, because normalize
//! could not tell it from a retrieval that failed. Or the retrieval failed,
//! which says nothing about the filer. A 404 is one of those, and is not read as
//! EDGAR publishing no facts for the filer: no answer this repository holds
//! shows what EDGAR sends for such a filer, and reading a status as that answer
//! is how a bad minute becomes a permanent exclusion.

use vfi_contracts::fetch_normalize;

use crate::edgar;
use crate::egress::{Egress, Transport};
use crate::ledger::{FilerKey, FilerLedger, Reason, Record, Ruleset, Step, Verdict};
use crate::source::Source;

use super::{Sweep, Unswept, admitted};

/// The version of this step's rules, and the version every verdict it records
/// carries. It changes when anything below does, so a verdict read back years
/// later says which reading of the rules made it.
const RULES: Ruleset = Ruleset::version(1);

/// EDGAR published the facts the filer reported, so there are facts to hand on.
const THE_FACTS_ARRIVED: &str = "the facts EDGAR publishes for this filer were retrieved";

/// The facts document arrived and holds no fact. An answer, and the end of the
/// road for this filer: there is nothing for normalize to read.
const HOLDS_NO_FACT: &str = "the facts document EDGAR publishes for this filer holds no fact";

/// The facts did not arrive, so nothing was decided about the filer.
const NO_FACTS_ARRIVED: &str = "the facts did not arrive";

/// The filer is on record under no identifier, so there is nothing to ask EDGAR
/// about it with.
const NOTHING_TO_ASK_WITH: &str = "the filer is keyed by no identifier to ask with";

/// Retrieve the facts of every filer the history step admitted, and hand back
/// the verdicts that admitted the ones it got.
///
/// Both ends of this are the ledger's answer rather than a list carried in. Who
/// is asked about is who the history step admitted, read back out of `ledger`;
/// who goes on is who this step admitted, read back the same way. `judged` is
/// the keys to ask that about — the question, not the answer — and what
/// [`run`](super::run) hands it is the filers the history step admitted.
///
/// `reported` is handed each filer's facts as they arrive, and is handed them
/// only once the verdict for that filer is on record. A step that returned
/// every filer's facts would be holding the whole corpus in memory.
///
/// `stopping` is asked before each filer, ahead of its request, and so after
/// `reported` is done with the filer before it.
pub fn facts<T: Transport, L: FilerLedger>(
    edgar: &mut Egress<T>,
    ledger: &mut L,
    sweep: &Sweep,
    judged: &[FilerKey],
    mut stopping: impl FnMut() -> bool,
    mut reported: impl FnMut(fetch_normalize::Filer),
) -> Result<Vec<Record>, Unswept> {
    let considering = admitted(ledger, Step::History, judged)?;
    let mut evaluated = Vec::with_capacity(considering.len());

    for admitting in &considering {
        if stopping() {
            return Err(Unswept::Stopped);
        }

        let filer = admitting.filer().clone();
        let (source, verdict, arrived) = match filer.key() {
            FilerKey::Cik(cik) => match edgar::company_facts(edgar, *cik) {
                Ok(facts) if facts.facts.is_empty() => (
                    Source::new(&facts.retrieved_from),
                    Verdict::Rejected(Reason::new(HOLDS_NO_FACT, "facts", 0)),
                    None,
                ),
                Ok(facts) => (
                    Source::new(&facts.retrieved_from),
                    Verdict::Admitted(Reason::new(THE_FACTS_ARRIVED, "facts", facts.facts.len())),
                    Some(facts),
                ),
                Err(why) => (
                    why.request().clone(),
                    Verdict::Unjudged(Reason::new(NO_FACTS_ARRIVED, "what came back", &why)),
                    None,
                ),
            },
            // Nothing the history step admits is keyed this way, and a ledger
            // outlives the pass that wrote it. A filer this step cannot ask
            // about is one it cannot judge, which is a verdict it has — and not
            // a filer it passes over in silence.
            FilerKey::Unresolved(listed) => (
                admitting.source().clone(),
                Verdict::Unjudged(Reason::new(NOTHING_TO_ASK_WITH, "listed as", listed)),
                None,
            ),
        };

        evaluated.push(filer.key().clone());
        ledger
            .record(Record::new(
                filer,
                Step::Facts,
                verdict,
                source,
                sweep.now(RULES),
            ))
            .map_err(|why| Unswept::Unkept { why })?;

        // After the record and not before it: facts handed on ahead of their
        // verdict are facts normalize holds while the ledger says nothing about
        // where they came from, which is the outcome this funnel is built not
        // to have.
        if let Some(facts) = arrived {
            reported(facts);
        }
    }

    admitted(ledger, Step::Facts, &evaluated)
}
