//! One filer's history, in the shape `canonical-concepts` v3 publishes.
//!
//! `docs/adr/what-normalize-emits.md` fixes what the stage hands the next: "for
//! one filer: the filer, and the set of periods Rule 1 admits, each named by
//! its dates and by nothing else. At each period, every concept the vocabulary
//! publishes, exactly once, in exactly one of the three states." This puts
//! [`crate::periods`] and [`crate::standing`] together over one filer and
//! writes what they answer in the contract's types. Nothing is decided here:
//! the periods are Rule 1's, handed over in the order it hands them, and each
//! state is what [`standing::stands`] answered, translated as it stands. No
//! filing is ordered, `filed` and `form` are unread, and the registry is asked
//! nothing about a tag.
//!
//! **The kind is the registry's.** The one [`Registry::kind_of`] holds for the
//! filer, and a filer it holds none for is run with none — which Rule 1 admits
//! no period for.
//!
//! **A value crosses as the way [`SetBy`] already names.** A rule's value is
//! `read`, carrying each element it read with the currency code its fact's unit
//! key names, as [`answering::currency_of`] reads it, the filing those facts
//! were reported in — the attempt Rule 3 chose — and the rule as the pair of
//! registry version and rule id. An assertion is `asserted`, carrying that pair and the filing it
//! cites. A silence zero is `silence`, carrying its reading and the registry it
//! was found under. None carries a field of another way.
//!
//! **An `Unknown` carries every attempt under its filing's accession,** one
//! that considered no candidate included, and at a tie each tied filing's
//! attempt beside the tie, as `docs/adr/tie-and-undated-cross-into-v2.md`
//! rules.
//!
//! **An unreadable `filed` is a stop, not a state.** The same record: "a
//! filing whose `filed` does not read as one is a broken boundary reached at
//! run time … It does not cross into v2 as a state." So [`history`] fails
//! naming every such filing it met, whether Rule 1 met it deciding which
//! periods there are or the run met it at one of them, and
//! [`Undecided::Undated`] crosses into nothing.

use std::collections::BTreeSet;
use std::fmt;

use vfi_contracts::canonical_concepts::{
    self as v3, Attempted, Attempts, Concept, History, Resolution, Row, SourceTag, Tie,
};
use vfi_contracts::fetch_normalize::{self, Filer};

use crate::answering;
use crate::periods;
use crate::registry::Registry;
use crate::settling::SetBy;
use crate::standing::{self, Stands, Undecided};

/// Filings whose `filed` does not read as a date, which the boundary publishes
/// no such thing as: the run stops on them rather than crossing a state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Undated {
    accessions: Vec<Box<str>>,
}

impl Undated {
    /// Every such filing met, each once, in the order accessions sort in.
    pub fn accessions(&self) -> &[Box<str>] {
        &self.accessions
    }
}

impl fmt::Display for Undated {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let named: Vec<&str> = self.accessions.iter().map(|held| &**held).collect();
        write!(
            out,
            "filings whose filed does not read as a date: {}",
            named.join(", ")
        )
    }
}

/// `filer`'s history as `canonical-concepts` v3 publishes it, over every fact
/// fetch handed over for it and the registry.
pub fn history(registry: &Registry, filer: &Filer) -> Result<History, Undated> {
    let cik = &*filer.cik;
    let kind = registry.kind_of(cik);
    let facts = &filer.facts;

    let mut undated = BTreeSet::new();
    let admitted = periods::admitted(registry, cik, kind, facts, &mut undated);

    let mut rows = Vec::with_capacity(admitted.len());
    for period in admitted {
        let mut resolutions = Vec::with_capacity(Concept::ALL.len());
        for concept in Concept::ALL {
            let stood = standing::stands(registry, cik, kind, *concept, period, facts)
                .expect("a fact carries every period Rule 1 admits, so a filing answers it");
            match crossed(*concept, stood) {
                Ok(resolution) => resolutions.push(resolution),
                Err(accessions) => undated.extend(accessions),
            }
        }
        // A row short of a concept is one an undated filing stopped, which
        // `undated` now names, so the history it would have joined is never
        // handed over.
        if let Ok(resolutions) = resolutions.try_into() {
            rows.push(Row::at(dated(period), resolutions));
        }
    }

    if !undated.is_empty() {
        return Err(Undated {
            accessions: undated.into_iter().map(Into::into).collect(),
        });
    }
    Ok(History::of(filer.cik.clone(), rows))
}

/// What stands for `concept`, as the state v3 publishes, or the filings whose
/// `filed` left Rule 3 nothing to order.
fn crossed<'f>(concept: Concept, stood: Stands<'_, 'f>) -> Result<Resolution, Vec<&'f str>> {
    let unsettled = match stood {
        Stands::NotApplicable(state) => return Ok(state),
        Stands::Value(value) => {
            return Ok(Resolution::Value {
                amount: value.amount().into(),
                set_by: way(concept, value.set_by()),
            });
        }
        Stands::Unknown(unsettled) => unsettled,
    };

    let tie = match unsettled.undecided() {
        Some(Undecided::Undated(accessions)) => return Err(accessions.clone()),
        Some(Undecided::Tie(accessions)) => Some(Tie::between(
            accessions.iter().map(|held| (*held).into()).collect(),
        )),
        None => None,
    };

    let mut each = unsettled
        .attempted()
        .iter()
        .map(|(accession, attempt)| Attempted::in_filing((*accession).into(), attempt.clone()));
    let first = each
        .next()
        .expect("an Unknown is built from an attempt that ran, and a tie from two");
    let attempted = Attempts::in_filings(first, each.collect());
    Ok(Resolution::Unknown {
        attempted: match tie {
            Some(tie) => attempted.undecided_by(tie),
            None => attempted,
        },
    })
}

/// The way a value of `concept` was set, with the carriage v3 fixes for that
/// way.
fn way(concept: Concept, set_by: &SetBy) -> v3::SetBy {
    match set_by {
        SetBy::Rule {
            version,
            rule,
            facts,
        } => v3::SetBy::Read {
            source_tags: facts
                .iter()
                .map(|fact| SourceTag {
                    taxonomy: fact.taxonomy.clone(),
                    tag: fact.tag.clone(),
                    currency: answering::currency_of(&fact.unit, concept.definition().unit)
                        .map(Into::into),
                })
                .collect(),
            filing: facts
                .first()
                .expect("every form a rule takes reads at least one element")
                .accession
                .clone(),
            rule: v3::Rule {
                registry: version.rendered().into(),
                id: rule.id().into(),
            },
        },
        SetBy::Assertion { version, assertion } => v3::SetBy::Asserted {
            rule: v3::Rule {
                registry: version.rendered().into(),
                id: assertion.rule().into(),
            },
            filing: assertion.source().accession().into(),
        },
        SetBy::Silence { reading, version } => v3::SetBy::Silence {
            reading: *reading,
            registry: version.rendered().into(),
        },
    }
}

/// A period as v3 names it: the dates, as the characters the facts carried.
fn dated(period: &fetch_normalize::Period) -> v3::Period {
    match period {
        fetch_normalize::Period::Instant { at } => v3::Period::Instant { at: at.clone() },
        fetch_normalize::Period::Duration { start, end } => v3::Period::Duration {
            start: start.clone(),
            end: end.clone(),
        },
    }
}
