//! What one concept settles to, over one filing at one period.
//!
//! This is `docs/adr/candidate-choice.md`'s procedure and nothing else. It is
//! asked one question — given a filer and its kind, a concept, one period, and
//! the facts of one filing, what does the concept take? — and it answers with
//! one of the three states the vocabulary publishes.
//!
//! Four things are settled before it runs, each by a record that owns them, and
//! each already landed next door. Applicability is asked first, by
//! [`crate::applicability`], and a concept the kind excludes stops there — which
//! is why nothing below can produce a correct absence, and why nothing below
//! needs to. An assertion is total, by the registry: where a filer's file
//! asserts the concept over the period, that is the value and no rule is looked
//! up beneath it. The eligible rules are the registry's answer, reached through
//! its one interface, already reduced by kind scope and by the filer's own
//! `include` and `exclude`. And which of the filing's facts answer the period is
//! [`crate::answering`], asked of one rule at a time.
//!
//! ## The four steps
//!
//! 1. **Candidates.** An eligible rule is a candidate when every fact it needs
//!    answers the period: one fact for a `tag`, every operand for a `sum`, both
//!    terms for a `difference`. A composition missing an operand is not a
//!    candidate, because reading a missing operand as zero is reading silence as
//!    zero for that component, which the vocabulary's own silence test refused
//!    for the concepts it matters to. A `difference` whose concept operand did
//!    not itself resolve to a value is not a candidate either; that operand is
//!    resolved by this same procedure, and the registry gate has already refused
//!    a cycle among those edges, so nothing here re-walks them.
//! 2. **Exact before stand-in.** If any candidate reads the concept exactly, the
//!    candidates that only stand in for it are dropped.
//! 3. **The whole before its part.** Among what survives, a candidate whose
//!    facts are strictly contained in another survivor's is dropped. A component
//!    never competes with a composition that contains it.
//! 4. **Settle.** Exactly one survivor is the value. More than one is `Unknown`,
//!    carrying every candidate and the reason each was dropped or left
//!    undecided — including two survivors that agree, because a value records
//!    the rule that set it, singular, and a rule picked among equals is a choice
//!    nothing could replay. None is the silence reading the vocabulary publishes
//!    for the concept, read as [`supplies`] has it.
//!
//! No step is skipped and nothing is added between them. There is no tie-break:
//! not the larger, not the more common, not the one that agrees with a
//! neighbouring period. Each of those is a plausible pick, and every one of them
//! is recoverable by a per-filer `exclude` or `assert` — a file with a rule id
//! behind it, which is the difference between a choice someone signed and a
//! choice a function made quietly.
//!
//! ## A candidate is a rule together with the facts it read
//!
//! Ordinarily that is one candidate per rule, because the boundary's five-field
//! identity makes one element, unit, period and filing one fact. Where two facts
//! do share those five, or where one entry answers one period under two currency
//! keys, the rule reads two figures and there are two candidates, which step 4
//! leaves undecided: nothing crossing the boundary says which of them is the
//! undimensioned one or which currency the filing reports in, so nothing here
//! prefers one. Step 3's own words are why the shape is this way — "a candidate
//! whose facts are strictly contained in another survivor's facts" is a sentence
//! about candidates that have facts.
//!
//! ## What is written here, and what is data
//!
//! The procedure carries no per-filer branch and no table of concepts and
//! favoured tags. Which candidate reads the concept exactly is the registry's
//! `reading`; which measure, unit and silence reading a concept carries is the
//! published vocabulary's. The one place a concept is named in this source is
//! [`conditioned_on`], where the vocabulary publishes its condition as prose
//! naming another concept and there is nothing mechanical beside it to read the
//! pairing off. Nothing checks that this holds; it is written here so that a
//! later reader can see it broken.

mod figure;

use vfi_contracts::canonical_concepts::{
    Attempt, Concept, Declined, Kind, Measure, Resolution, Silence,
};
use vfi_contracts::fetch_normalize::{Fact, Period};

use crate::answering::Admits;
use crate::registry::{Assertion, Form, Operand, Outcome, Reading, Registry, Rule, Version};
use crate::{answering, applicability};
use figure::Figure;

/// The amount a silence the vocabulary reads as zero takes. The vocabulary's
/// number rather than this procedure's, and written once.
const ZERO: &str = "0";

/// What separates the two halves of a rule's name. The version is sixty-four
/// hexadecimal characters, so the pair reads apart wherever it is printed.
pub(crate) const PAIR: char = '|';

/// What one concept settles to: one of the three states the vocabulary
/// publishes, never two of them and never none.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Settled<'r, 'f> {
    /// The filer's kind is excluded from the concept, as [`crate::applicability`]
    /// answered before anything was looked up. It travels as that module built
    /// it, because a state assembled a second time is a second place a correct
    /// absence is constructed.
    NotApplicable(Resolution),
    /// The concept resolved to an amount.
    Value(Value<'r, 'f>),
    /// An attempt ran and returned nothing, carrying what it tried.
    Unknown(Attempt),
}

/// A resolved amount, and what set it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Value<'r, 'f> {
    amount: Box<str>,
    set_by: SetBy<'r, 'f>,
}

/// What set a value, which is not one thing.
///
/// The vocabulary asks a value for the source tag it was read from, the filing
/// it was reported in and the rule that set it, and only a value a rule read out
/// of a filing's facts has all three. An asserted value has a rule and a cited
/// filing and no tag; a value the vocabulary's silence reading supplies has none
/// of the three. Keeping them apart is what stops this module writing an empty
/// tag onto a value that never had one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SetBy<'r, 'f> {
    /// One rule of the registry, over the facts of this filing that answered it.
    ///
    /// The facts are the ones the rule read directly: one for a `tag`, one per
    /// element for a `sum`, and the element term of a `difference`. A
    /// difference's concept operand is a resolved concept rather than a fact,
    /// and the rule id names it, so replaying the value under the same version
    /// walks to it again rather than reading a copy kept here.
    ///
    /// `kept_beside` is every stand-in step 2 dropped behind this reading whose
    /// registry entry is marked to be kept, in the order the registry states
    /// them. `docs/adr/what-a-reader-is-told-where-a-filers-own-tags-disagree.md`:
    /// "from the same filing at the same period. It is kept whether or not it
    /// equals the value. Normalize compares nothing."
    Rule {
        version: Version,
        rule: &'r Rule,
        facts: Vec<&'f Fact>,
        kept_beside: Vec<KeptBeside<'r, 'f>>,
    },
    /// An override stating this concept outright for this filer and this period.
    Assertion {
        version: Version,
        assertion: &'r Assertion,
    },
    /// Nothing reached the concept, and the vocabulary reads its silence as a
    /// zero — outright, or on the condition it publishes with the concept.
    ///
    /// The version is the registry the concept was not reached under, which is
    /// what replaying the zero needs and the only thing this way names. A
    /// version with no rule id beside it is not a rule, so the value still
    /// carries no tag, no filing and no rule.
    ///
    /// What the four steps found is not here.
    /// `docs/adr/silence-zero-supplied-once-per-period.md` makes the reading
    /// once for the period, so the zero is no one filing's to give and carries
    /// no one filing's attempt. A filing whose own zero the period withholds
    /// keeps what it attempted beside its state, where the attempt ran.
    Silence { reading: Silence, version: Version },
}

/// A candidate step 2 dropped that the registry marks to be kept: its rule, the
/// facts of the filing that rule read, and the amount they came to.
///
/// Which entries are kept is the registry's [`Rule::kept_beside`] and nothing
/// else: no concept and no element is named here to decide it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeptBeside<'r, 'f> {
    amount: Box<str>,
    rule: &'r Rule,
    facts: Vec<&'f Fact>,
}

impl<'r, 'f> KeptBeside<'r, 'f> {
    /// The amount, as a decimal literal, written as a value's is.
    pub fn amount(&self) -> &str {
        &self.amount
    }

    pub fn rule(&self) -> &'r Rule {
        self.rule
    }

    /// The facts the rule read directly, as a value's are.
    pub fn facts(&self) -> &[&'f Fact] {
        &self.facts
    }
}

impl<'r, 'f> Value<'r, 'f> {
    /// The amount, as a decimal literal. A `tag` and an assertion hand theirs
    /// over as the characters they were published as; a composition renders the
    /// figure it composed, at the scale of whichever operand stated the most
    /// decimal places.
    pub fn amount(&self) -> &str {
        &self.amount
    }

    pub fn set_by(&self) -> &SetBy<'r, 'f> {
        &self.set_by
    }
}

impl SetBy<'_, '_> {
    /// The rule that set the value, as the pair of registry version and rule id
    /// and never the id alone — one id under two versions may name different
    /// bytes.
    ///
    /// `None` where the vocabulary's silence reading set it, there being no rule
    /// under a silence and no id to render.
    pub fn rule(&self) -> Option<String> {
        match self {
            SetBy::Rule { version, rule, .. } => Some(named(*version, rule.id())),
            SetBy::Assertion { version, assertion } => Some(named(*version, assertion.rule())),
            SetBy::Silence { .. } => None,
        }
    }
}

/// A rule named as a resolved value records it: the registry version and the
/// rule id, together.
///
/// One rendering, used wherever a rule is named — on a value, and on every
/// candidate an attempt reports — so that the two cannot drift into two
/// spellings of one thing.
pub fn named(version: Version, id: &str) -> String {
    format!("{version}{PAIR}{id}")
}

/// The question, carried whole.
///
/// Every step below is asked about the same things, and a difference's concept
/// operand is the same question with one of them changed. Carrying them together
/// is what makes that one line rather than a row of arguments threaded through
/// every step.
#[derive(Clone, Copy)]
struct Asked<'a, 'r, 'f> {
    registry: &'r Registry,
    filer: &'a str,
    kind: Option<Kind>,
    concept: Concept,
    period: &'a Period,
    filing: &'a [&'f Fact],
    admits: Admits,
    /// Whether this concept is being settled in the course of answering a
    /// conditional silence reading's condition.
    ///
    /// A condition names one other concept. That concept's own rules may name a
    /// third by a `difference`, and the registry gate has refused a cycle among
    /// those edges — but a difference edge that walked back to a concept whose
    /// condition asked the question in the first place is a walk with no first
    /// step, and it is not an edge that gate is over. So the second condition on
    /// one walk is refused rather than asked, which costs the zero and never the
    /// other direction.
    conditioned: bool,
}

/// What `concept` settles to for this filer over `period`, out of `filing`'s
/// facts, with that filing asked under `admits`.
///
/// `filing` is the facts of one filing. Which filings answer a period, which
/// entries each of them is asked with, and what a restatement or an amendment
/// does to one already settled, belong to the alignment ruleset: a composition
/// drawn across two filings is a number no filing states, and nothing reaching
/// this far could tell one from a number that is stated.
///
/// The kind arrives as an argument rather than being read from the registry
/// here, as it does at every other door in this crate: the engine holds no
/// per-user state, and every operation takes its inputs explicitly.
pub fn settle<'r, 'f>(
    registry: &'r Registry,
    filer: &str,
    kind: Option<Kind>,
    concept: Concept,
    period: &Period,
    filing: &[&'f Fact],
    admits: Admits,
) -> Settled<'r, 'f> {
    reaching(registry, filer, kind, concept, period, filing, admits).settled
}

/// What one filing's attempt came to, for a reading made over every filing
/// answering the period.
///
/// `reached` is whether the attempt reached the concept: an assertion settled
/// it, or the first step found a candidate for it, whether or not the
/// candidates then settled. That one bit is what
/// `docs/adr/silence-beside-a-read-figure.md` lets cross from one filing to
/// another, and it is read off the steps rather than off the state, because an
/// `Unknown` is both a contest that did not settle and a silence read as
/// unknown, and only the first reached anything.
///
/// `withheld` is what the four steps found, and it is here only where the
/// vocabulary's zero is what settled the attempt. A reading made over the
/// period may withhold that zero, and this is the `Unknown` the filing comes to
/// where it does — kept beside the value because the zero names no filing and
/// carries no filing's attempt.
///
/// `declined` is what the four steps declined on the way to the one survivor,
/// and it is filled only where a rule settled the attempt to a value. Rule 3
/// may leave that value undecided in a tie, and
/// `docs/adr/tie-and-undated-cross-into-v2.md` has the tied filing's attempt
/// cross carrying what candidate choice declined inside it — never the
/// survivor, which was not declined.
pub(crate) struct Ran<'r, 'f> {
    pub settled: Settled<'r, 'f>,
    pub reached: bool,
    pub withheld: Option<Attempt>,
    pub declined: Vec<Declined>,
}

/// What [`settle`] answers, with the two things beside it a reading over the
/// period needs.
pub(crate) fn reaching<'r, 'f>(
    registry: &'r Registry,
    filer: &str,
    kind: Option<Kind>,
    concept: Concept,
    period: &Period,
    filing: &[&'f Fact],
    admits: Admits,
) -> Ran<'r, 'f> {
    attempt(Asked {
        registry,
        filer,
        kind,
        concept,
        period,
        filing,
        admits,
        conditioned: false,
    })
}

fn asked<'r, 'f>(question: Asked<'_, 'r, 'f>) -> Settled<'r, 'f> {
    attempt(question).settled
}

fn attempt<'r, 'f>(question: Asked<'_, 'r, 'f>) -> Ran<'r, 'f> {
    let ran = |settled, reached| Ran {
        settled,
        reached,
        withheld: None,
        declined: Vec::new(),
    };

    if let applicability::Answer::Excluded(state) =
        applicability::ask(question.concept, question.kind)
    {
        return ran(Settled::NotApplicable(state), false);
    }

    match matched(question) {
        Matched::Value(value, declined) => Ran {
            declined,
            ..ran(Settled::Value(value), true)
        },
        Matched::Undecided(declined) => ran(Settled::Unknown(Attempt::that_ran(declined)), true),
        Matched::Nothing(declined) => silent(question, declined),
    }
}

/// What the four steps came to, before the silence reading is asked for.
///
/// The separation is what lets a conditional silence reading ask whether the
/// concept it names is silent without asking that concept its own silence
/// reading, which names this one back. A question about facts terminates; two
/// conditions reading each other would not.
enum Matched<'r, 'f> {
    /// One survivor, or an assertion, and every candidate declined on the way
    /// to it.
    Value(Value<'r, 'f>, Vec<Declined>),
    /// More than one survivor, and every candidate with its reason.
    Undecided(Vec<Declined>),
    /// No candidate at all, and every eligible rule with the reason it was not
    /// one. This is what "the period's facts carry nothing this concept resolves
    /// from" is, read over one filing.
    Nothing(Vec<Declined>),
}

fn matched<'r, 'f>(question: Asked<'_, 'r, 'f>) -> Matched<'r, 'f> {
    let answer = question.registry.answer(
        question.filer,
        question.kind,
        question.concept,
        question.period,
    );
    let version = answer.version;

    let eligible = match answer.outcome {
        Outcome::Asserted(assertion) => {
            return Matched::Value(
                Value {
                    amount: assertion.value().into(),
                    set_by: SetBy::Assertion { version, assertion },
                },
                Vec::new(),
            );
        }
        Outcome::Eligible(eligible) => eligible,
    };

    let mut candidates = Vec::new();
    let mut declined = Vec::new();
    for rule in eligible {
        candidacy(question, rule, version, &mut candidates, &mut declined);
    }

    if candidates.is_empty() {
        return Matched::Nothing(declined);
    }

    let kept_beside = exact_before_stand_in(&mut candidates, version, &mut declined);
    the_whole_before_its_part(&mut candidates, version, &mut declined);

    if candidates.len() == 1 {
        let held = candidates.remove(0);
        return Matched::Value(
            Value {
                amount: held.amount,
                set_by: SetBy::Rule {
                    version,
                    rule: held.rule,
                    facts: held.facts,
                    kept_beside,
                },
            },
            declined,
        );
    }

    for (at, candidate) in candidates.iter().enumerate() {
        let others = candidates
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != at)
            .map(|(_, other)| other.named(version))
            .collect();
        declined.push(Declined {
            candidate: candidate.named(version).into(),
            rule: Because::UndecidedAmong(others).stated().into(),
        });
    }
    Matched::Undecided(declined)
}

/// One rule, and the facts of this filing it read.
///
/// The amount is composed as the candidate is made rather than once it has won,
/// so that a rule whose figures cannot be composed is never a survivor whose
/// value cannot be stated.
struct Candidate<'r, 'f> {
    rule: &'r Rule,
    facts: Vec<&'f Fact>,
    amount: Box<str>,
    /// Whether more than one candidate came off this one rule, which happens
    /// only where the boundary's five-field identity did not hold, or where one
    /// entry answered one period under two currency keys. Naming a candidate by
    /// its rule tells two of those apart not at all, so where this is set the
    /// name carries the facts as well.
    contested: bool,
}

impl Candidate<'_, '_> {
    fn named(&self, version: Version) -> String {
        let held = named(version, self.rule.id());
        match self.contested {
            false => held,
            true => {
                let read: Vec<String> = self.facts.iter().map(|fact| rendered(fact)).collect();
                format!("{held} reading {}", read.join(" with "))
            }
        }
    }
}

/// Step 1, for one rule: every fact it needs, or the reason it has none.
fn candidacy<'r, 'f>(
    question: Asked<'_, 'r, 'f>,
    rule: &'r Rule,
    version: Version,
    candidates: &mut Vec<Candidate<'r, 'f>>,
    declined: &mut Vec<Declined>,
) {
    let composed_from = match operand_concept(rule) {
        None => None,
        Some(operand) => match amount_of(question, operand) {
            Some(figure) => Some(figure),
            // Not "the operand is zero", and not "the difference is the term it
            // does have": a difference of a concept that did not resolve is a
            // number nothing states.
            None => {
                declined.push(Declined {
                    candidate: named(version, rule.id()).into(),
                    rule: Because::OperandConceptUnresolved.stated().into(),
                });
                return;
            }
        },
    };

    let answered = answering::ask(
        question.concept,
        rule,
        question.period,
        question.filing,
        question.admits,
    );
    let mut read: Vec<Vec<(&'f Fact, Figure)>> = vec![Vec::new()];

    for operand in answered.operands() {
        // A fact whose published amount is not a decimal literal states no
        // figure, so it answers a question that asks for one not at all. The
        // boundary does not publish such a literal; where one arrives, this is
        // the same direction the record takes for a broken boundary reached at
        // run time — an absence, never a reading invented for it.
        let figures: Vec<(&'f Fact, Figure)> = operand
            .facts()
            .iter()
            .filter_map(|fact| Figure::read(&fact.value).map(|figure| (*fact, figure)))
            .collect();

        if figures.is_empty() {
            declined.push(Declined {
                candidate: named(version, rule.id()).into(),
                rule: match rule.form() {
                    Form::Tag => Because::NoFact.stated().into(),
                    Form::Sum | Form::Difference => Because::OperandUnanswered(operand.operand())
                        .stated()
                        .into(),
                },
            });
            return;
        }

        let mut grown = Vec::with_capacity(read.len() * figures.len());
        for held in &read {
            for figure in &figures {
                let mut one = held.clone();
                one.push(figure.clone());
                grown.push(one);
            }
        }
        read = grown;
    }

    let contested = read.len() > 1;
    for held in read {
        candidates.push(Candidate {
            rule,
            amount: compose(rule.form(), composed_from.as_ref(), &held)
                .rendered()
                .into(),
            facts: held.into_iter().map(|(fact, _)| fact).collect(),
            contested,
        });
    }
}

/// What a rule's form makes of what it read.
///
/// A `tag` is its one figure. A `sum` is its operands added, in the order the
/// entry states them. A `difference` is its concept operand less its element
/// term, which is the one order the form has: the registry's difference is one
/// concept less one element.
fn compose(form: Form, composed_from: Option<&Figure>, read: &[(&Fact, Figure)]) -> Figure {
    let (mut held, rest) = match composed_from {
        Some(figure) => (figure.clone(), read),
        None => match read.split_first() {
            Some(((_, figure), rest)) => (figure.clone(), rest),
            None => (Figure::zero(), read),
        },
    };

    for (_, figure) in rest {
        held = match form {
            Form::Difference => held.plus(&figure.negated()),
            Form::Tag | Form::Sum => held.plus(figure),
        };
    }
    held
}

/// The concept a `difference` reads, where the rule is one.
fn operand_concept(rule: &Rule) -> Option<Concept> {
    match rule.form() {
        Form::Difference => rule.operands().iter().find_map(|operand| match operand {
            Operand::Concept(concept) => Some(*concept),
            Operand::Element { .. } => None,
        }),
        Form::Tag | Form::Sum => None,
    }
}

/// What another concept settles to here, as a figure, and nothing where it
/// settled to anything but a value.
///
/// The same procedure asked again rather than a second reading of it, so an
/// operand concept is settled by the rule that settles every concept —
/// applicability, an assertion, the four steps and the silence reading, in that
/// order. The registry gate has already refused a cycle among the concept edges
/// a difference draws, so the walk ends.
fn amount_of(question: Asked<'_, '_, '_>, concept: Concept) -> Option<Figure> {
    let operand = Asked {
        concept,
        ..question
    };
    match asked(operand) {
        Settled::Value(value) => Figure::read(value.amount()),
        Settled::NotApplicable(_) | Settled::Unknown(_) => None,
    }
}

/// Step 2. A candidate that reads the concept exactly drops the candidates that
/// only stand in for it.
///
/// What it hands back is each one dropped whose entry the registry marks to be
/// kept. A dropped candidate is declined either way, and one kept is in no
/// later step: it sets no value and contests none.
fn exact_before_stand_in<'r, 'f>(
    candidates: &mut Vec<Candidate<'r, 'f>>,
    version: Version,
    declined: &mut Vec<Declined>,
) -> Vec<KeptBeside<'r, 'f>> {
    let mut kept_beside = Vec::new();
    let exact = candidates
        .iter()
        .any(|candidate| candidate.rule.reading() == Reading::Exact);
    if !exact {
        return kept_beside;
    }

    candidates.retain_mut(|candidate| {
        if candidate.rule.reading() == Reading::Exact {
            return true;
        }
        declined.push(Declined {
            candidate: candidate.named(version).into(),
            rule: Because::StandInBehindExact.stated().into(),
        });
        if candidate.rule.kept_beside() {
            kept_beside.push(KeptBeside {
                amount: std::mem::take(&mut candidate.amount),
                rule: candidate.rule,
                facts: std::mem::take(&mut candidate.facts),
            });
        }
        false
    });
    kept_beside
}

/// Step 3. A candidate whose facts are strictly contained in another survivor's
/// is dropped, so a component never competes with a composition that contains
/// it.
///
/// Containment is transitive, so what a survivor is measured against is every
/// candidate that reached this step: one dropped here was contained in a third,
/// which contains whatever it contained.
fn the_whole_before_its_part(
    candidates: &mut Vec<Candidate<'_, '_>>,
    version: Version,
    declined: &mut Vec<Declined>,
) {
    let reached: Vec<Vec<&Fact>> = candidates
        .iter()
        .map(|candidate| candidate.facts.clone())
        .collect();

    let mut at = 0;
    candidates.retain(|candidate| {
        let facts = &reached[at];
        at += 1;
        let inside = reached
            .iter()
            .any(|other| contains(other, facts) && !contains(facts, other));
        if !inside {
            return true;
        }
        declined.push(Declined {
            candidate: candidate.named(version).into(),
            rule: Because::ContainedInALonger.stated().into(),
        });
        false
    });
}

/// Whether every fact of `part` is a fact of `whole` — the same fact of the same
/// filing, which is identity rather than equality: two facts colliding on the
/// five fields that identify one are two facts, and neither contains the other.
fn contains(whole: &[&Fact], part: &[&Fact]) -> bool {
    part.iter()
        .all(|fact| whole.iter().any(|held| std::ptr::eq(*held, *fact)))
}

/// Step 4's third case: nothing matched, so the concept takes the silence
/// reading the published vocabulary gives it.
///
/// The two conditional readings publish their zero on one condition — that the
/// period's facts are silent on this concept and on the concept named with it
/// alike — and an `Unknown` where that other concept resolves to a non-zero
/// value. Reaching here is the first half of the condition, so what is left to
/// ask is the second. Everything the pair of clauses does not cover takes the
/// reading the vocabulary's own silence test gives everywhere its zero is not
/// supported, which is `Unknown`: a zero here would be one no published clause
/// states, and the pair is the whole of what supports these two.
///
/// A member an override settled is not silent, whatever its number. Read the
/// other way the two clauses would both hold at once where an assertion states a
/// non-zero one — the facts being silent and the concept resolving all the
/// same — and only one of them can be right.
fn silent<'r, 'f>(question: Asked<'_, 'r, 'f>, declined: Vec<Declined>) -> Ran<'r, 'f> {
    let reading = question.concept.definition().silence;
    let attempted = Attempt::that_ran(declined);

    match supplies(question.concept, reading, question.period, |other| {
        silent_on(question, other)
    }) {
        true => Ran {
            settled: Settled::Value(zero(reading, question.registry.version())),
            reached: false,
            withheld: Some(attempted),
            declined: Vec::new(),
        },
        false => Ran {
            settled: Settled::Unknown(attempted),
            reached: false,
            withheld: None,
            declined: Vec::new(),
        },
    }
}

/// The zero the vocabulary supplies for `concept` over the whole period, and
/// nothing where its reading supplies none.
///
/// `docs/adr/silence-zero-supplied-once-per-period.md` makes the reading once,
/// for the period, after every answering filing's attempt has run and none
/// reached the concept: "the vocabulary then supplies the zero once. It carries
/// its reading and the registry version, names no filing, and has no `filed`
/// and no `form`, so there is nothing for Rule 3 to order and Rule 3 does not
/// run."
///
/// `reached` answers, of the concept a conditional reading is published
/// against, whether any filing answering the period reached it — the one bit
/// the silence record lets cross between filings, asked here for the second
/// half of the pair condition. The first half is that nothing reached this
/// concept, which is what asking this at all says. A concept the filer's kind
/// excludes is not silent, here as inside one filing: nothing was asked of the
/// facts about it, so they said nothing about it either way.
pub(crate) fn supplied<'r, 'f>(
    version: Version,
    kind: Option<Kind>,
    concept: Concept,
    period: &Period,
    reached: impl FnOnce(Concept) -> bool,
) -> Option<Value<'r, 'f>> {
    let reading = concept.definition().silence;
    supplies(concept, reading, period, |other| {
        applicability::ask(other, kind) == applicability::Answer::Proceeds && !reached(other)
    })
    .then(|| zero(reading, version))
}

/// Whether the vocabulary's reading supplies its zero, given the period it is
/// read at and what the concept its condition names came to where it publishes
/// one.
///
/// The three readings branch here and nowhere else, so the reading made inside
/// one filing and the reading made over the period cannot come apart on which
/// of them a zero is under.
///
/// **At a period of the other shape there is no zero to supply.**
/// `docs/adr/silence-zero-only-at-the-concepts-own-shape.md`: the silence test
/// licenses a zero because silence inside a filing is ambiguous between the
/// filer having none of the thing and the registry not recognising the element,
/// and it picks the safe wrong answer between those two. At a period of the
/// wrong shape "neither cause is in play: no fact of that shape can answer the
/// concept, so the silence says nothing about the filer and nothing about the
/// registry. A zero there is not a reading of ambiguous silence; it is a number
/// with no support." So the zero is supplied only where [`own_shape`] holds,
/// and the concept is `Unknown` at the other, carrying what each answering
/// filing attempted. A conditional reading's condition is not asked there at
/// all:
/// both members of the published pair are flows, so at an instant neither has a
/// zero for the other's silence to condition.
fn supplies(
    concept: Concept,
    reading: Silence,
    period: &Period,
    paired: impl FnOnce(Concept) -> bool,
) -> bool {
    if !own_shape(concept, period) {
        return false;
    }
    match reading {
        Silence::Unknown => false,
        Silence::Zero => true,
        Silence::Conditional => conditioned_on(concept).is_some_and(paired),
    }
}

/// Whether `period` is of `concept`'s own shape: an instant for a balance, a
/// duration for a flow.
///
/// The vocabulary's measure, read here as [`crate::answering`] reads it of a
/// fact — "neither shape is built from the other" — which is what makes a
/// period of the other shape one no fact could ever answer.
fn own_shape(concept: Concept, period: &Period) -> bool {
    matches!(
        (concept.definition().measure, period),
        (Measure::Flow, Period::Duration { .. }) | (Measure::Balance, Period::Instant { .. })
    )
}

/// The zero a silence reading supplies, as the value it is: the vocabulary's
/// number, the reading that supplied it, and the registry nothing reached the
/// concept under.
fn zero<'r, 'f>(reading: Silence, version: Version) -> Value<'r, 'f> {
    Value {
        amount: ZERO.into(),
        set_by: SetBy::Silence { reading, version },
    }
}

/// Whether the period's facts are silent on `concept`: applicability first, as
/// everywhere, and then the four steps stopped before their own silence
/// reading, which is what the condition asks about and all it asks about.
///
/// A concept the filer's kind excludes is not silent. Nothing was asked of the
/// facts about it, so they said nothing about it either way. Neither is one
/// reached while a condition was already being answered, for the reason
/// [`Asked::conditioned`] gives.
fn silent_on(question: Asked<'_, '_, '_>, concept: Concept) -> bool {
    if question.conditioned {
        return false;
    }

    let other = Asked {
        concept,
        conditioned: true,
        ..question
    };
    applicability::ask(concept, question.kind) == applicability::Answer::Proceeds
        && matches!(matched(other), Matched::Nothing(_))
}

/// The concept a conditional silence reading is published against.
///
/// The one place in this procedure a concept is named, and it is named because
/// the vocabulary publishes the condition as prose — "the period's facts are
/// silent on this concept and on `dividends_paid` alike" — with nothing
/// mechanical beside it to read the pairing off. A concept the vocabulary
/// publishes as conditional and this does not pair takes `Unknown`, which is the
/// direction to be wrong in: the pair is what supports the zero, so a condition
/// that cannot be read supports nothing.
pub(crate) fn conditioned_on(concept: Concept) -> Option<Concept> {
    match concept {
        Concept::DividendsDeclaredPerShare => Some(Concept::DividendsPaid),
        Concept::DividendsPaid => Some(Concept::DividendsDeclaredPerShare),
        _ => None,
    }
}

/// Why a candidate was declined: the closed set `docs/adr/candidate-choice.md`
/// supplies, in the record's own words and with nothing added to it. A seventh
/// reason would be a decision this procedure had made on its own.
enum Because<'a> {
    NoFact,
    OperandUnanswered(&'a Operand),
    OperandConceptUnresolved,
    StandInBehindExact,
    ContainedInALonger,
    UndecidedAmong(Vec<String>),
}

impl Because<'_> {
    fn stated(&self) -> String {
        match self {
            Because::NoFact => "no fact answering the period asked for".to_owned(),
            Because::OperandUnanswered(operand) => format!(
                "an operand with no fact answering it, so the composition was partial: {}",
                operand_named(operand)
            ),
            Because::OperandConceptUnresolved => {
                "an operand concept that did not resolve to a value".to_owned()
            }
            Because::StandInBehindExact => "a stand-in dropped behind an exact reading".to_owned(),
            Because::ContainedInALonger => {
                "a candidate contained in a longer composition".to_owned()
            }
            Because::UndecidedAmong(others) => format!(
                "undecided among survivors, which names the others: {}",
                others.join(", ")
            ),
        }
    }
}

fn operand_named(operand: &Operand) -> String {
    match operand {
        Operand::Element { taxonomy, tag } => format!("{taxonomy}:{tag}"),
        Operand::Concept(concept) => format!("{concept:?}"),
    }
}

/// One fact as an attempt reports it: the element, the unit it crossed in, the
/// period it is stated for, and the amount as published. The amount is in it
/// because where two facts have to be told apart at all, the five fields that
/// identify a fact are the ones they share.
fn rendered(fact: &Fact) -> String {
    let when = match &fact.period {
        Period::Instant { at } => format!("at {at}"),
        Period::Duration { start, end } => format!("from {start} to {end}"),
    };
    format!(
        "{}:{} {} {when} = {}",
        fact.taxonomy, fact.tag, fact.unit, fact.value
    )
}
