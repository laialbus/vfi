//! Which canonical periods a filer has.
//!
//! `docs/adr/period-alignment.md` is accepted and this is its Rule 1, whole —
//! the record superseding its Rule 3 leaves this one as it stands. "A canonical
//! period is a period a fact of this filer carries, as the contract publishes
//! it: one date for an instant, two for a duration. Nothing is constructed,
//! nothing is rounded to a calendar, nothing is synthesised." And: "Of those, a
//! period is the filer's when at least one concept its kind admits resolves to
//! a `Value` at it, through entries that answer the period asked for."
//!
//! **A filer whose kind is not established has periods.**
//! `docs/adr/how-a-filer-with-no-kind-file-is-normalized.md` reads "a concept
//! its kind admits", for such a filer, "as every concept: no clause excludes
//! anything where there is no kind to exclude." What follows holds for it as
//! for any filer.
//!
//! **The candidates are the periods the facts carry,** compared as the
//! characters the boundary published, so an instant and a duration are never
//! one period. No quarter the filer never reported, no fourth quarter built
//! from a year less nine months, and nothing read off a length, an ordinal or
//! a fiscal label, none of which the boundary carries.
//!
//! **What admits a candidate is the value that stands over every filing
//! answering it,** which is Rule 3's answer in [`crate::standing`] and not one
//! filing's attempt. Nothing here orders filings, parses `filed` or reads a
//! form.
//!
//! **Only an entry that answers the period asked for is asked, and only a value
//! set through one counts** — read from a fact, or asserted. An entry that
//! answers the period of the filing it was reported in borrows a period named
//! elsewhere, so what it resolves is no evidence that this one exists: on the
//! merged fixture every one of the filer's ten cover dates is the `filed` of a
//! filing and no statement of it covers one. A `Value` the silence reading
//! supplied is set through no entry and makes no period exist either, which is
//! the owner's ruling on the 2026-09-18 M4-36 escalation, and what lets
//! `docs/adr/what-normalize-emits.md` count this filer's periods beside the
//! silence zeros rendered at them.
//!
//! **Nothing is dropped for being implausible.** A filer's own dates are its
//! periods where something resolves at them, and this ruleset has no evidence
//! with which to decide that one of them is wrong.
//!
//! The question is asked concept-first: the registry is never asked about a
//! tag.

use std::collections::BTreeSet;

use vfi_contracts::canonical_concepts::{Concept, Kind};
use vfi_contracts::fetch_normalize::{Fact, Period};

use crate::answering::Admits;
use crate::applicability;
use crate::filings::{Filing, Gathered};
use crate::registry::{Answers, Registry};
use crate::settling::SetBy;
use crate::standing::{self, Stands, Undecided};

/// Every canonical period this filer has, each once.
///
/// `facts` is every fact fetch handed over for the filer. The order the set is
/// handed over in carries no meaning.
///
/// A filer with no kind established has the periods at which any concept
/// resolves: with no kind, [`applicability::ask`] excludes no concept.
pub fn periods<'f>(
    registry: &Registry,
    filer: &str,
    kind: Option<Kind>,
    facts: &'f [Fact],
) -> Vec<&'f Period> {
    admitted(
        registry,
        filer,
        kind,
        &Gathered::from(registry, facts),
        &mut BTreeSet::new(),
    )
}

/// [`periods`] over a filer's facts as gathered, adding to `undated` every
/// filing Rule 3 met on the way whose facts do not state one `filed` that reads
/// as a date.
///
/// Such a filing leaves the value it produced standing nowhere, so a period it
/// alone would have admitted is not admitted, and the run over the filer's
/// history would never meet it again. `docs/adr/tie-and-undated-cross-into-v2.md`
/// makes it a stop wherever it is met, so what this question meets is kept.
pub(crate) fn admitted<'f>(
    registry: &Registry,
    filer: &str,
    kind: Option<Kind>,
    gathered: &Gathered<'f>,
    undated: &mut BTreeSet<&'f str>,
) -> Vec<&'f Period> {
    let mut candidates = gathered.periods().to_vec();
    candidates.retain(|period| {
        let answering = gathered.answering(period);
        Concept::ALL
            .iter()
            .any(|concept| resolves(registry, filer, kind, *concept, period, &answering, undated))
    });
    candidates
}

/// Whether `concept`, which `kind` admits, stands at `period` as a `Value` set
/// through an entry that answers the period asked for.
fn resolves<'f>(
    registry: &Registry,
    filer: &str,
    kind: Option<Kind>,
    concept: Concept,
    period: &Period,
    answering: &[&Filing<'f>],
    undated: &mut BTreeSet<&'f str>,
) -> bool {
    if applicability::ask(concept, kind) != applicability::Answer::Proceeds {
        return false;
    }
    let value = match standing::standing(
        registry,
        filer,
        kind,
        concept,
        period,
        answering,
        Admits::OnlyThePeriodAskedFor,
    ) {
        Some(Stands::Value(value)) => value,
        Some(Stands::Unknown(unsettled)) => {
            if let Some(Undecided::Undated(accessions)) = unsettled.undecided() {
                undated.extend(accessions);
            }
            return false;
        }
        Some(Stands::NotApplicable(_)) | None => return false,
    };
    match value.set_by() {
        SetBy::Rule { rule, .. } => rule.answers() == Answers::PeriodAskedFor,
        SetBy::Assertion { .. } => true,
        SetBy::Silence { .. } => false,
    }
}
