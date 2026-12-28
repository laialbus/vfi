//! One filer's history, in the shape `canonical-concepts` v4 publishes.
//!
//! `docs/adr/what-normalize-emits.md` fixes what the stage hands the next: "for
//! one filer: the filer, and the set of periods Rule 1 admits, each named by
//! its dates and by nothing else. At each period, every concept the vocabulary
//! publishes, exactly once, in exactly one of the three states." This puts
//! [`crate::periods`] and [`crate::standing`] together over one filer and
//! writes what they answer in the contract's types. Nothing is decided here:
//! the periods are Rule 1's, handed over in the order it hands them, and each
//! state is what [`crate::standing`] answered, translated as it stands. No
//! filing is ordered, `filed` and `form` are unread, and the registry is asked
//! nothing about a tag. The filer's facts are gathered once, by
//! [`crate::filings`], and both rounds of askings read what was gathered.
//!
//! **The kind is the registry's.** The one [`Registry::kind_of`] holds for the
//! filer, and a filer it holds none for is run with none, at the periods any
//! concept resolves at.
//!
//! **A value crosses as the way [`SetBy`] already names.** A rule's value is
//! `read`, carrying each element it read with the currency code its fact's unit
//! key names, as [`answering::currency_of`] reads it, the filing those facts
//! were reported in — the attempt Rule 3 chose — and the rule as the pair of
//! registry version and rule id, and beside these each stand-in that attempt
//! kept, with its amount, its elements read the same way and its rule as that
//! pair. An assertion is `asserted`, carrying that pair and the filing it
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
//!
//! **Two histories are likened** by [`likeness`], as
//! `docs/adr/who-runs-the-corpus-pass-and-writes-to-store.md` rules under "The
//! likeness".

use std::collections::BTreeSet;
use std::fmt;

use vfi_contracts::canonical_concepts::{
    self as v4, Attempted, Attempts, Concept, Declined, History, KeptBeside, Resolution, Row,
    SourceTag, Tie,
};
use vfi_contracts::fetch_normalize::{self, Fact, Filer};

use crate::answering::{self, Admits};
use crate::filings::Gathered;
use crate::periods;
use crate::registry::{Registry, Version};
use crate::settling::{PAIR, SetBy};
use crate::standing::{self, Stands, Undecided};

/// Filings whose facts do not state one `filed` that reads as a date, which
/// the boundary publishes no such thing as: the run stops on them rather than
/// crossing a state.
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
            "filings whose facts do not state one filed that reads as a date: {}",
            named.join(", ")
        )
    }
}

/// `filer`'s history as `canonical-concepts` v4 publishes it, over every fact
/// fetch handed over for it and the registry.
pub fn history(registry: &Registry, filer: &Filer) -> Result<History, Undated> {
    let cik = &*filer.cik;
    let kind = registry.kind_of(cik);
    let gathered = Gathered::from(registry, &filer.facts);

    let mut undated = BTreeSet::new();
    let admitted = periods::admitted(registry, cik, kind, &gathered, &mut undated);

    let mut rows = Vec::with_capacity(admitted.len());
    for period in admitted {
        let answering = gathered.answering(period);
        let mut resolutions = Vec::with_capacity(Concept::ALL.len());
        for concept in Concept::ALL {
            let stood = standing::standing(
                registry,
                cik,
                kind,
                *concept,
                period,
                &answering,
                Admits::EveryEntry,
            )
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

/// What stands for `concept`, as the state v4 publishes, or the filings whose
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

/// The way a value of `concept` was set, with the carriage v4 fixes for that
/// way.
fn way(concept: Concept, set_by: &SetBy) -> v4::SetBy {
    let read_from = |facts: &[&Fact]| -> Vec<SourceTag> {
        facts
            .iter()
            .map(|fact| SourceTag {
                taxonomy: fact.taxonomy.clone(),
                tag: fact.tag.clone(),
                currency: answering::currency_of(&fact.unit, concept.definition().unit)
                    .map(Into::into),
            })
            .collect()
    };
    let pair = |version: &Version, id: &str| v4::Rule {
        registry: version.rendered().into(),
        id: id.into(),
    };

    match set_by {
        SetBy::Rule {
            version,
            rule,
            facts,
            kept_beside,
        } => v4::SetBy::Read {
            source_tags: read_from(facts),
            filing: facts
                .first()
                .expect("every form a rule takes reads at least one element")
                .accession
                .clone(),
            rule: pair(version, rule.id()),
            kept_beside: kept_beside
                .iter()
                .map(|kept| KeptBeside {
                    amount: kept.amount().into(),
                    source_tags: read_from(kept.facts()),
                    rule: pair(version, kept.rule().id()),
                })
                .collect(),
        },
        SetBy::Assertion { version, assertion } => v4::SetBy::Asserted {
            rule: pair(version, assertion.rule()),
            filing: assertion.source().accession().into(),
        },
        SetBy::Silence { reading, version } => v4::SetBy::Silence {
            reading: *reading,
            registry: version.rendered().into(),
        },
    }
}

/// A period as v4 names it: the dates, as the characters the facts carried.
fn dated(period: &fetch_normalize::Period) -> v4::Period {
    match period {
        fetch_normalize::Period::Instant { at } => v4::Period::Instant { at: at.clone() },
        fetch_normalize::Period::Duration { start, end } => v4::Period::Duration {
            start: start.clone(),
            end: end.clone(),
        },
    }
}

/// How two histories stand to each other.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Likeness {
    /// The same filer and the same rows, the rows as a set whose order means
    /// nothing.
    Equal,
    /// Under two registries, equal once each history's own version, the one it
    /// names throughout, is set aside, and with it the candidates each filing
    /// declined and the reasons for them.
    OtherRegistry,
    /// Anything else.
    Unlike,
}

/// How `one` stands to `other`.
///
/// A version stands in a rule's pair, beside a silence, and inside both halves
/// of a declined pair, where it is a word spelled as [`Version::rendered`]
/// spells one with the separator after it that [`crate::settling::named`]
/// writes. Those characters anywhere else are not a version.
///
/// Two histories are under two registries where each names one version
/// throughout and the two differ. Only then is anything set aside, as the
/// decider ruled in `sessions/2026-12-17-decider-5.md`: under one registry, or
/// where either history names none or two, what is not [`Likeness::Equal`] is
/// [`Likeness::Unlike`]. The filings an `Unknown` was sought in, their
/// accessions and any tie still count.
///
/// Not built on [`crate::rendering`], which omits a source tag's currency.
pub fn likeness(one: &History, other: &History) -> Likeness {
    if one.filer() != other.filer() || one.periods().len() != other.periods().len() {
        return Likeness::Unlike;
    }
    let ones = by_dates(one);
    let others = by_dates(other);
    if ones == others {
        return Likeness::Equal;
    }

    // The walk that sets aside reads no text, so it goes first and stops at the
    // first difference. The walk that finds the versions reads every declined
    // pair, so a version there counts though the pair itself is set aside.
    let alike = ones
        .iter()
        .zip(&others)
        .all(|(one, other)| rows_alike(one, other));
    if !alike {
        return Likeness::Unlike;
    }
    match (one_version(&ones), one_version(&others)) {
        (Some(one), Some(other)) if one != other => Likeness::OtherRegistry,
        _ => Likeness::Unlike,
    }
}

/// The characters a version is spelled in: two hexadecimal digits per byte of
/// the digest, as [`Version::rendered`] writes them.
const SPELLED: usize = 2 * std::mem::size_of::<Version>();

/// The rows in the order of their dates, which is one order for a set of
/// periods each named once.
fn by_dates(history: &History) -> Vec<&Row> {
    let mut rows: Vec<&Row> = history.periods().iter().collect();
    rows.sort_by(|one, other| dates(one.period()).cmp(&dates(other.period())));
    rows
}

fn dates(period: &v4::Period) -> (&str, Option<&str>) {
    match period {
        v4::Period::Instant { at } => (at, None),
        v4::Period::Duration { start, end } => (start, Some(end)),
    }
}

/// The one version `rows` name throughout, or none where they name none or
/// more than one.
fn one_version<'h>(rows: &[&'h Row]) -> Option<&'h str> {
    let mut named: Option<&'h str> = None;
    let mut names = |version: &'h str| *named.get_or_insert(version) == version;
    for row in rows {
        for (_, resolution) in row.concepts() {
            let throughout = match resolution {
                Resolution::Value { set_by, .. } => match set_by {
                    v4::SetBy::Read {
                        rule, kept_beside, ..
                    } => {
                        names(&rule.registry)
                            && kept_beside.iter().all(|kept| names(&kept.rule.registry))
                    }
                    v4::SetBy::Asserted { rule, .. } => names(&rule.registry),
                    v4::SetBy::Silence { registry, .. } => names(registry),
                },
                Resolution::NotApplicable { .. } => true,
                Resolution::Unknown { attempted } => attempted
                    .in_each_filing()
                    .flat_map(|filing| filing.attempt().declined())
                    .all(|Declined { candidate, rule }| {
                        versions_in(candidate).all(&mut names) && versions_in(rule).all(&mut names)
                    }),
            };
            if !throughout {
                return None;
            }
        }
    }
    named
}

/// Whether two rows are alike once versions, declined candidates and their
/// reasons are set aside.
fn rows_alike(one: &Row, other: &Row) -> bool {
    one.period() == other.period()
        && one
            .concepts()
            .zip(other.concepts())
            .all(|((_, one), (_, other))| resolutions_alike(one, other))
}

fn resolutions_alike(one: &Resolution, other: &Resolution) -> bool {
    match (one, other) {
        (
            Resolution::Value { amount, set_by },
            Resolution::Value {
                amount: other_amount,
                set_by: other_set_by,
            },
        ) => amount == other_amount && ways_alike(set_by, other_set_by),
        (
            Resolution::NotApplicable { excluded },
            Resolution::NotApplicable {
                excluded: other_excluded,
            },
        ) => excluded == other_excluded,
        (
            Resolution::Unknown { attempted },
            Resolution::Unknown {
                attempted: other_attempted,
            },
        ) => {
            attempted.tie() == other_attempted.tie()
                && each_alike(
                    attempted.in_each_filing(),
                    other_attempted.in_each_filing(),
                    |one, other| one.accession() == other.accession(),
                )
        }
        _ => false,
    }
}

fn ways_alike(one: &v4::SetBy, other: &v4::SetBy) -> bool {
    match (one, other) {
        (
            v4::SetBy::Read {
                source_tags,
                filing,
                rule,
                kept_beside,
            },
            v4::SetBy::Read {
                source_tags: other_source_tags,
                filing: other_filing,
                rule: other_rule,
                kept_beside: other_kept_beside,
            },
        ) => {
            source_tags == other_source_tags
                && filing == other_filing
                && rule.id == other_rule.id
                && each_alike(
                    kept_beside.iter(),
                    other_kept_beside.iter(),
                    |one, other| {
                        one.amount == other.amount
                            && one.source_tags == other.source_tags
                            && one.rule.id == other.rule.id
                    },
                )
        }
        (
            v4::SetBy::Asserted { rule, filing },
            v4::SetBy::Asserted {
                rule: other_rule,
                filing: other_filing,
            },
        ) => filing == other_filing && rule.id == other_rule.id,
        (
            v4::SetBy::Silence { reading, .. },
            v4::SetBy::Silence {
                reading: other_reading,
                ..
            },
        ) => reading == other_reading,
        _ => false,
    }
}

/// Whether two iterators give as many items, each alike its counterpart.
fn each_alike<T>(
    mut one: impl Iterator<Item = T>,
    mut other: impl Iterator<Item = T>,
    mut alike: impl FnMut(T, T) -> bool,
) -> bool {
    loop {
        match (one.next(), other.next()) {
            (Some(held), Some(other_held)) => {
                if !alike(held, other_held) {
                    return false;
                }
            }
            (None, None) => return true,
            _ => return false,
        }
    }
}

/// Each version standing in `text`, in the order it stands there.
fn versions_in(mut text: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        let end = version_in(text)? + SPELLED;
        let version = &text[end - SPELLED..end];
        text = &text[end..];
        Some(version)
    })
}

/// Where the first version standing in `text` starts: a word of [`SPELLED`]
/// lowercase hexadecimal characters, with [`PAIR`] after it.
fn version_in(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    text.match_indices(PAIR).find_map(|(pair, _)| {
        let start = pair.checked_sub(SPELLED)?;
        let bounded = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
        let spelled = bytes[start..pair]
            .iter()
            .all(|held| matches!(held, b'0'..=b'9' | b'a'..=b'f'));
        (bounded && spelled).then_some(start)
    })
}
