//! The catalogue: what analyze says, for a reader, of every figure, setting
//! and reason, made from the definitions each time it is asked for and kept
//! nowhere. What it states, and why the words stand in analyze beside the
//! thing each describes, is
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s.
//!
//! A part is [`Words`]: its words, or that they are not yet written. A
//! sentence the catalogue gives of a reason holds a named [`Place`] for each
//! thing the reason carries. The functions beside [`catalogue`] are handed
//! one reason, one note, one reason a company is listed apart or one refusal
//! and hand back its sentence whole, every place filled, so a caller joins no
//! text.
//!
//! A term of the trade is explained once, in an entry of its own or in the
//! entry of the one thing it is the name of. Everything else the catalogue
//! holds says which entries explain the terms its parts use, and so does a
//! sentence handed back, by [`Words::terms_named`]. Why is
//! `docs/adr/where-a-term-of-the-trade-is-explained-once.md`'s.
//!
//! Nothing here reads a history, a price or a stored result, and nothing a
//! figure is worked out from reads a word.

use std::fmt;
use std::num::NonZeroU32;

use vfi_contracts::analyze_store::{Note, Reason};
use vfi_contracts::canonical_concepts::{self, Concept, Period, Resolution, SetBy};
use vfi_contracts::fetch_analyze::{self, Unstated};

use crate::arithmetic::places::{self, UNDRAWN};
use crate::arithmetic::shorter::ROUNDED;
use crate::constants::figure::SIGNIFICANT_DIGITS;
use crate::rank::{self, Better, Condition, Order, Refusal, Use, Why};
use crate::settings::{self, ShownDigits};
use crate::terms::Term;
use crate::words::{
    Fault, HELD, Of, Part, Parts, Piece, Places, Sentence, finish, named_in, plain,
};
use crate::{concepts, metrics, reasons, terms};

pub use crate::metrics::{ReadAs, Shape, Unit};
pub use crate::terms::ExplainedBy;
pub use crate::words::{Place, Run, Unheld, Words};

/// Everything analyze says for a reader, under the method version and the
/// ranking version it describes.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Catalogue {
    /// The method version the words describe. A result worked out under
    /// another was worked out by another method than the one described.
    pub method_version: NonZeroU32,
    /// The ranking version the words of a ranking describe.
    pub ranking_version: NonZeroU32,
    pub shown: Shown,
    /// Every metric, in the catalogue's order.
    pub metrics: Vec<Metric>,
    /// Every setting, in the order a result records them.
    pub settings: Vec<Setting>,
    pub units: Vec<UnitSaid>,
    pub shapes: Vec<ShapeSaid>,
    /// Every concept of the vocabulary, in the vocabulary's order.
    pub concepts: Vec<Input>,
    /// Each state a concept resolves to, in the vocabulary's order.
    pub states: Vec<Told>,
    /// Each way a value is set, in the vocabulary's order.
    pub ways: Vec<Told>,
    /// Every reason a metric is absent, each with the shapes it takes.
    pub reasons: Vec<Shaped>,
    /// Every rule that seeks another period, which a `no_period` reason
    /// names.
    pub rules: Vec<Told>,
    /// Every `declined` condition.
    pub conditions: Vec<Told>,
    /// Every reason the price source gives for no answer.
    pub price_reasons: Vec<Told>,
    /// Each way the price source's list states no one currency.
    pub unstated_currencies: Vec<Told>,
    /// Every note, each with the shapes it takes.
    pub notes: Vec<Shaped>,
    /// Every reason a series over the years is not drawn. A series of a whole
    /// number that counts has none here: it is shown as written, and nothing
    /// of it is missing.
    pub undrawn: Vec<Told>,
    /// What stands beside every series over the years of an amount per share.
    pub per_share: Beside,
    pub ranking: Ranking,
    /// Every term of the trade that has an entry of its own.
    pub terms: Vec<TermSaid>,
}

/// How a figure is shown, said once for every figure.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Shown {
    /// The preset count of significant digits a shorter form is written to.
    pub digits: ShownDigits,
    /// How many significant digits the full figure is written to.
    pub full_digits: u32,
    /// What tells a reader that a figure shown is rounded.
    pub rounded: Words,
}

/// What the catalogue states of a metric.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Metric {
    /// The name the hand-over carries the metric by.
    pub name: &'static str,
    /// A name a person reads.
    pub plain_name: Words,
    /// The form in words: how the figure is worked out.
    pub meaning: &'static str,
    /// What the figure measures, said plainly.
    pub measures: Words,
    /// How a high figure is read.
    pub high: Words,
    /// How a low figure is read.
    pub low: Words,
    /// Where the figure misleads.
    pub misleads: Words,
    /// The method's origin, and the open copy where one was read.
    pub source: Words,
    pub unit: Unit,
    /// Whether a reader is shown a shorter form of the figure. A whole
    /// number that counts is shown as written.
    pub shortened: bool,
    /// For a fraction of one, whether it is read as a fraction or per
    /// hundred, and none for any other unit.
    pub read_as: Option<ReadAs>,
    /// The shape of period the metric is stated at.
    pub stated_at: Shape,
    /// The concepts the metric reads, in the order its reasons follow.
    pub inputs: Vec<Input>,
    /// Each `declined` condition the metric can be absent under.
    pub conditions: Vec<Told>,
    /// The entries that explain the terms its parts use, each once, in the
    /// order they first stand there, and then those `meaning` alone uses.
    pub terms_named: Vec<ExplainedBy>,
}

/// A concept with its name for a reader and what the line it names is.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Input {
    pub concept: Concept,
    pub plain_name: Words,
    /// What the line is, and never how a high or a low amount of it is read.
    pub what_it_is: Words,
    /// The entries that explain the terms its parts use, each once, in the
    /// order they first stand there.
    pub terms_named: Vec<ExplainedBy>,
}

/// What the catalogue states of a setting.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Setting {
    /// The name a result records the setting by.
    pub name: Box<str>,
    /// A name a person reads.
    pub plain_name: Words,
    pub meaning: Words,
    pub unit: Words,
    /// The values the setting admits, as a refusal states them.
    pub domain: &'static str,
    /// The value the setting is pre-filled with, as analyze writes it.
    pub preset_value: Box<str>,
    /// Why the preset is the value it is.
    pub reason: Words,
    /// The preset's source, or none where none exists.
    pub source: Option<Words>,
    /// The entries that explain the terms its parts use, each once, in the
    /// order they first stand there.
    pub terms_named: Vec<ExplainedBy>,
}

/// The words for a unit.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct UnitSaid {
    pub unit: Unit,
    pub said: Words,
    /// The entries that explain the terms its parts use, each once, in the
    /// order they first stand there.
    pub terms_named: Vec<ExplainedBy>,
}

/// The words for a shape of period.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct ShapeSaid {
    pub shape: Shape,
    pub said: Words,
    /// The dates a period of the shape carries, each a place in `dated`.
    pub carries: &'static [Place],
    /// How one period of the shape is said, where a sentence has a place for
    /// a period.
    pub dated: Words,
    /// The entries that explain the terms its parts use, each once, in the
    /// order they first stand there.
    pub terms_named: Vec<ExplainedBy>,
}

/// What a reader is told of a reason, a shape of one, a rule, a condition, a
/// note, a state of a concept, a way a value is set, a reason a series is not
/// drawn, a series that is drawn, a range, a use of a metric, a reason a
/// company is listed apart or a reason a request is refused.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Told {
    /// The name the contract states, or the name analyze gives it.
    pub name: &'static str,
    /// Each thing it carries. `said` may hold a place for each, and for
    /// nothing else.
    pub carries: &'static [Place],
    /// Its sentence, short enough to stand in a cell.
    pub said: Words,
    /// A longer account of what it usually means, or none where none is
    /// written. An account holds no place.
    pub account: Option<Words>,
    /// The entries that explain the terms its parts use, each once, in the
    /// order they first stand there.
    pub terms_named: Vec<ExplainedBy>,
}

/// What a reader is told beside each drawn series of one kind, and the series
/// it stands beside.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Beside {
    pub told: Told,
    /// Each metric whose series it stands beside, by the name the hand-over
    /// carries it by, in the catalogue's order.
    pub metrics: Vec<&'static str>,
    /// Each concept whose series it stands beside, in the vocabulary's order.
    pub concepts: Vec<Concept>,
}

/// A reason, a note, a reason a company is listed apart or a reason a request
/// is refused, with the shapes it takes, each of which fills the place the
/// first has for its shape.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Shaped {
    pub told: Told,
    pub shapes: Vec<Told>,
}

/// What the catalogue states of a ranking.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Ranking {
    /// Of a company's score.
    pub score: Explained,
    /// Of a criterion's share.
    pub share: Explained,
    /// Every reason a company is listed apart, the one that names a metric
    /// with each way the metric's figure cannot be placed.
    pub apart: Vec<Shaped>,
    /// Every range a figure reads the right way in.
    pub ranges: Vec<Told>,
    /// Every reason a request is refused, the one that names what a metric
    /// may be used for with each such use.
    pub refusals: Vec<Shaped>,
}

/// What a reader is told of a figure that is no metric's.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Explained {
    pub plain_name: Words,
    pub measures: Words,
    pub high: Words,
    pub low: Words,
    pub misleads: Words,
    pub source: Words,
    /// The entries that explain the terms its parts use, each once, in the
    /// order they first stand there.
    pub terms_named: Vec<ExplainedBy>,
}

/// What the catalogue states of a term of the trade that has an entry of its
/// own.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct TermSaid {
    /// The name [`ExplainedBy::Term`] names the entry by.
    pub name: &'static str,
    /// The term, as a person reads it.
    pub term: &'static str,
    pub explanation: Words,
    /// Where the explanation came from.
    pub source: Words,
    /// The entries that explain the terms its parts use, each once, in the
    /// order they first stand there.
    pub terms_named: Vec<ExplainedBy>,
}

impl Told {
    pub(crate) fn of(sentence: &Sentence) -> Result<Told, Fault> {
        let said = finish(sentence.said, Places::Kept(sentence.carries), None)?;
        let account = sentence.account.map(plain).transpose()?;
        Ok(Told {
            name: sentence.name,
            carries: sentence.carries,
            terms_named: named_in(std::iter::once(&said).chain(&account)),
            said,
            account,
        })
    }
}

impl Shaped {
    pub(crate) fn of(sentence: &Sentence, shapes: &[&Sentence]) -> Result<Shaped, Fault> {
        Ok(Shaped {
            told: Told::of(sentence)?,
            shapes: shapes
                .iter()
                .map(|shape| Told::of(shape))
                .collect::<Result<_, _>>()?,
        })
    }
}

impl Beside {
    /// `sentence` beside every series stated in a currency per share, read
    /// from the unit each metric and each concept already has.
    fn per_share(sentence: &Sentence) -> Result<Beside, Fault> {
        Ok(Beside {
            told: Told::of(sentence)?,
            metrics: metrics::names()
                .filter(|name| metrics::unit(name) == Some(Unit::CurrencyPerShare))
                .collect(),
            concepts: Concept::ALL
                .iter()
                .copied()
                .filter(|concept| {
                    concept.definition().unit == canonical_concepts::Unit::CurrencyPerShare
                })
                .collect(),
        })
    }
}

impl Explained {
    pub(crate) fn of(parts: Parts) -> Result<Explained, Fault> {
        let plain_name = plain(parts.plain_name)?;
        let measures = plain(parts.measures)?;
        let high = plain(parts.high)?;
        let low = plain(parts.low)?;
        let misleads = plain(parts.misleads)?;
        let source = plain(parts.source)?;
        Ok(Explained {
            terms_named: named_in([&plain_name, &measures, &high, &low, &misleads, &source]),
            plain_name,
            measures,
            high,
            low,
            misleads,
            source,
        })
    }
}

impl fmt::Display for Unheld {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Unheld::Condition => "the catalogue holds no condition of that name",
            Unheld::Rule => "the catalogue holds no rule of that name",
            Unheld::Metric => "the catalogue holds no metric of that name",
        })
    }
}

impl std::error::Error for Unheld {}

/// What a line of an amount per share says of itself.
///
/// S is `docs/adr/which-currency-a-series-over-years-is-drawn-in.md`, and D is
/// `docs/adr/dividend-discount-valuation-and-margin-of-safety.md`, "What no
/// check can see", "A split inside the window."
const MAY_BE_A_SPLIT: Sentence = Sentence {
    name: "may_be_a_split",
    carries: &[],
    // S, the owner's third answer: "a sudden halving may be a split and not a
    // cut." A cut is said of a dividend alone, so what it would be of earnings
    // and of an estimate of value is said beside it.
    said: Part::Written(&[
        Piece::Said("A sudden halving here may be a "),
        Piece::Term {
            words: "split",
            of: Term::Split,
        },
        Piece::Said(" of the "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(", and not a "),
        Piece::Term {
            words: "cut",
            of: Term::Cut,
        },
        Piece::Said(" in the "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" or a fall in "),
        Piece::Term {
            words: "earnings",
            of: Term::Earnings,
        },
        Piece::Said(" or in value."),
    ]),
    account: Some(Part::Written(&[
        // S, "For the owner": "The tool draws a company's history as bars, one
        // for each year."
        Piece::Said("In a drawing of an amount per "),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(" over the years, each bar is the amount for one share. "),
        // S, case 7: "each share becomes two, and 0.50 is paid on each: the
        // same money to every owner."
        Piece::Said("A company can "),
        Piece::Term {
            words: "split",
            of: Term::Split,
        },
        Piece::Said(" its shares, for example by turning each share into two. If the "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(
            " on each share is then halved, nobody is paid less, because each owner has twice as \
             many shares. ",
        ),
        // S, the owner's question 3: "The bars the engine already prepares for
        // dividends and earnings per share have the same fault". Why they halve
        // follows from an amount per share being a whole divided among shares.
        Piece::Term {
            words: "Earnings per share",
            of: Term::EarningsPerShare,
        },
        Piece::Said(" and an "),
        Piece::Term {
            words: "estimate of value",
            of: Term::EstimateOfValue,
        },
        Piece::Said(
            " per share halve in the same way when the same whole is divided among twice as many \
             shares. ",
        ),
        // D: "A split at year S restates the years the filings after S still
        // quote, and the older ones keep the old basis." S, the owner's
        // question 3: "Older years may still be counted in the old, larger
        // shares. The bars then drop by half and look like a cut."
        Piece::Said(
            "Years from before the split may still be counted in the old, larger shares, where \
             no later ",
        ),
        Piece::Term {
            words: "report",
            of: Term::Report,
        },
        Piece::Said(
            " gives them again in the new ones. The bars can then drop by half. That looks like \
             a ",
        ),
        Piece::Term {
            words: "cut",
            of: Term::Cut,
        },
        Piece::Said(" in the dividend, or a fall in "),
        Piece::Term {
            words: "earnings",
            of: Term::Earnings,
        },
        Piece::Said(" or in value, and is none. "),
        // D: "A 2-for-1 split with two old-basis years reads 1, 1, 1, 2 and 2",
        // whose mean "is 1.4": each later year drops one old amount from it.
        Piece::Said("An estimate that averages several years can drop in smaller steps instead. "),
        // S, the owner's question 3: "the tool cannot tell whether the company
        // split its shares in between".
        Piece::Said(
            "The tool cannot see a split between two years, so it cannot say whether a drop \
             comes from one.",
        ),
    ])),
};

/// The catalogue, made from analyze's definitions as they stand.
///
/// An example in a metric's part is worked by the metric's own derivation
/// under every setting's preset, and its figure is shown to the preset count
/// of digits. It reads nothing, and keeps nothing between calls.
pub fn catalogue() -> Catalogue {
    let (presets, digits) = settings::examples_under();
    let told = |sentences: &[&Sentence]| -> Vec<Told> {
        sentences
            .iter()
            .map(|sentence| Told::of(sentence).expect(HELD))
            .collect()
    };
    Catalogue {
        method_version: crate::VERSION,
        ranking_version: rank::VERSION,
        shown: Shown {
            digits,
            full_digits: SIGNIFICANT_DIGITS,
            rounded: plain(ROUNDED).expect(HELD),
        },
        metrics: metrics::catalogued(&presets, digits),
        settings: settings::catalogued(),
        units: metrics::units(),
        shapes: metrics::shapes(),
        concepts: concepts::all(),
        states: told(concepts::STATES),
        ways: told(concepts::WAYS),
        reasons: reasons::catalogued(),
        rules: told(metrics::rules()),
        conditions: told(metrics::conditions()),
        price_reasons: reasons::price_reasons(),
        unstated_currencies: reasons::unstated_currencies(),
        notes: metrics::notes(),
        undrawn: told(UNDRAWN),
        per_share: Beside::per_share(&MAY_BE_A_SPLIT).expect(HELD),
        ranking: rank::told_of_a_ranking(),
        terms: terms::catalogued(),
    }
}

/// What a reader is told by `reason`, whole, or that its words are not yet
/// written.
///
/// Each thing the reason carries is filled into its sentence: a concept by
/// its name for a reader, a period as its shape says one, a rule, a
/// condition and a shape each by its own sentence, and a date as the
/// characters carried. Where any of those is not yet written, the whole is.
///
/// A reason of a result worked out under another method version can name a
/// condition or a rule this catalogue does not hold, and then it has no
/// sentence here.
pub fn reason_said(reason: &Reason) -> Result<Words, Unheld> {
    whole(reasons::said(reason.names(), &kept))
}

/// What a reader is told by `note`, whole, or that its words are not yet
/// written. Its concept and its period are filled in as a reason's are.
pub fn note_said(note: &Note) -> Words {
    whole(metrics::note_said(note.names(), &kept)).expect(NAMES_NOTHING)
}

/// What a reader is told by a price source's `reason`, whole, or that its
/// words are not yet written. What the source itself said is filled in as
/// the characters carried.
pub fn price_reason_said(reason: &fetch_analyze::Reason) -> Words {
    whole(reasons::price_reason_said(reason, &kept)).expect(NAMES_NOTHING)
}

/// What a reader is told where the price source's list states no one
/// currency, or that its words are not yet written.
pub fn unstated_said(unstated: Unstated) -> Words {
    whole(reasons::unstated_said(unstated, &kept)).expect(NAMES_NOTHING)
}

/// What a reader is told of `state`, what a concept resolved to at a period:
/// the sentence of the entry the catalogue holds under the state's name.
pub fn state_said(state: &Resolution) -> Words {
    plain(concepts::state(state).said).expect(HELD)
}

/// What a reader is told of `set_by`, the way a value was set: the sentence of
/// the entry the catalogue holds under the way's name.
pub fn way_said(set_by: &SetBy) -> Words {
    plain(concepts::way(set_by).said).expect(HELD)
}

/// The name a hand-over carries `series` by, what [`places`](crate::places())
/// handed back. For a series that is not drawn it is the name of the entry the
/// catalogue holds for why.
pub fn series_named(series: &places::Places) -> &'static str {
    series.name()
}

/// What a reader is told of why `series` is not drawn, whole, or that its
/// words are not yet written. There is none for a series placed, nor for one
/// of a whole number that counts, since nothing of either is missing.
pub fn undrawn_said(series: &places::Places) -> Option<Words> {
    series
        .undrawn()
        .map(|sentence| plain(sentence.said).expect(HELD))
}

/// What a reader is told by `why`, a reason a company is listed apart,
/// whole, or that its words are not yet written.
///
/// A metric is filled in by its name for a reader, a range and the way the
/// metric's figure cannot be placed each by its own sentence, and a date or
/// characters that are no figure as carried. The durations passed over and
/// an absence's reasons are lists, handed on beside the sentence and filled
/// into none.
///
/// A ranking made under another method version can name a metric this
/// catalogue does not hold, and then it has no sentence here.
pub fn apart_said(why: &Why) -> Result<Words, Unheld> {
    whole(rank::said(why, &kept))
}

/// The name of the entry the catalogue holds for `why`, a reason a company
/// is listed apart: the name a hand-over carries the reason by.
pub fn apart_named(why: &Why) -> &'static str {
    rank::why(why).name
}

/// The name of the entry the catalogue holds for `struck`, a way a metric's
/// figure cannot be placed. A filer never priced has an entry of its own,
/// and so a name of its own.
pub fn struck_named(struck: &rank::Struck) -> &'static str {
    rank::struck(struck).name
}

/// The name of the entry the catalogue holds for `range`, a range a figure
/// reads the right way in.
pub fn range_named(range: rank::Range) -> &'static str {
    range.told().name
}

/// What a reader is told by `refusal`, a reason a request for a list is
/// refused, whole, or that its words are not yet written.
///
/// A metric is filled in by its name for a reader, and so is each metric of a
/// list of them, in order. What a metric may be used for is filled in by its
/// own sentence. A date, a weight, a bound, a company's number or a metric's
/// name the catalogue does not hold is filled in as the characters carried.
///
/// A refusal made by hand can name, as a metric the catalogue holds, one it
/// does not, and then it has no sentence here. None that `rank` hands back
/// does.
pub fn refusal_said(refusal: &Refusal) -> Result<Words, Unheld> {
    whole(rank::refusal_said(refusal, &kept))
}

/// The name of the entry the catalogue holds for `refusal`: the name a
/// hand-over carries the refusal by. A row handed twice has an entry at an
/// instant and another over a duration, and so a name for each.
pub fn refusal_named(refusal: &Refusal) -> &'static str {
    rank::refusal(refusal).name
}

/// The name a hand-over carries `place` by, spelled as an entry's name is.
pub fn place_named(place: Place) -> &'static str {
    // No catch-all: a place added does not build until it is named here.
    match place {
        Place::Concept => "concept",
        Place::Period => "period",
        Place::ComputingAt => "computing_at",
        Place::SoughtBy => "sought_by",
        Place::Shape => "shape",
        Place::Condition => "condition",
        Place::Date => "date",
        Place::DateAsked => "date_asked",
        Place::CoveredFrom => "covered_from",
        Place::CoveredThrough => "covered_through",
        Place::PeriodEnd => "period_end",
        Place::TradingDate => "trading_date",
        Place::SplitDate => "split_date",
        Place::SplitFactor => "split_factor",
        Place::Allowance => "allowance",
        Place::Status => "status",
        Place::Why => "why",
        Place::LastTraded => "last_traded",
        Place::At => "at",
        Place::Start => "start",
        Place::End => "end",
        Place::YearEnd => "year_end",
        Place::Metric => "metric",
        Place::Struck => "struck",
        Place::Range => "range",
        Place::Figure => "figure",
        Place::ValuationDate => "valuation_date",
        Place::AsOf => "as_of",
        Place::MetricTyped => "metric_typed",
        Place::Use => "use",
        Place::Weight => "weight",
        Place::Bound => "bound",
        Place::Company => "company",
        Place::Metrics => "metrics",
    }
}

/// The name a hand-over carries `unit` by, the unit a figure is written in.
pub fn unit_named(unit: Unit) -> &'static str {
    match unit {
        Unit::FractionOfOne => "fraction_of_one",
        Unit::Multiple => "multiple",
        Unit::Years => "years",
        Unit::CurrencyPerShare => "currency_per_share",
        Unit::Signals => "signals",
        Unit::DiscriminantScore => "discriminant_score",
    }
}

/// The name a hand-over carries `shape` by, the shape of period a metric is
/// stated at: the name the contract states for a period of that shape.
pub fn shape_named(shape: Shape) -> &'static str {
    // The contract names a period and no bare shape, so it is asked of one
    // that states no date.
    let period = match shape {
        Shape::Instant => Period::Instant { at: Box::default() },
        Shape::Duration => Period::Duration {
            start: Box::default(),
            end: Box::default(),
        },
    };
    period.published_name()
}

/// The name a hand-over carries `read_as` by, how a reader is shown a
/// fraction of one.
pub fn read_as_named(read_as: ReadAs) -> &'static str {
    match read_as {
        ReadAs::Fraction => "fraction",
        ReadAs::PerHundred => "per_hundred",
    }
}

/// The name of the entry the catalogue holds for `held`, what a ranking or a
/// screen may do with a metric.
pub fn use_named(held: Use) -> &'static str {
    held.told().name
}

/// The name a hand-over carries `better` by, the end of a metric's figures a
/// criterion prefers. [`Better::named`] reads it back.
pub fn better_named(better: Better) -> &'static str {
    match better {
        Better::Higher => "higher",
        Better::Lower => "lower",
    }
}

/// The name a hand-over carries the kind of `condition` by, a condition of a
/// screen and no `declined` one. [`Condition::named`] reads it back.
pub fn condition_named(condition: &Condition) -> &'static str {
    match condition {
        Condition::Within { .. } => "within",
        Condition::Absent { .. } => "absent",
        Condition::NotHeld { .. } => "not_held",
    }
}

/// The name a hand-over carries the kind of `order` by, what a screen or a
/// ranking came to.
pub fn order_named(order: &Order) -> &'static str {
    match order {
        Order::Passing(_) => "passing",
        Order::Scored(_) => "scored",
        Order::Only(_) => "only",
    }
}

/// The name a hand-over carries the state of `words` by.
pub fn words_named(words: &Words) -> &'static str {
    match words {
        Words::NotYetWritten => "not_yet_written",
        Words::Written(_) => "written",
    }
}

/// The name a hand-over carries the kind of `run` by.
pub fn run_named(run: &Run) -> &'static str {
    match run {
        Run::Said(_) => "said",
        Run::Quoted { .. } => "quoted",
        Run::Term { .. } => "term",
        Run::Place(_) => "place",
    }
}

/// The name a hand-over carries the kind of `entry` by, the kind of thing
/// whose entry explains a term.
pub fn explained_by_named(entry: ExplainedBy) -> &'static str {
    match entry {
        ExplainedBy::Term(_) => "term",
        ExplainedBy::Concept(_) => "concept",
        ExplainedBy::Metric(_) => "metric",
        ExplainedBy::Setting(_) => "setting",
    }
}

/// The name of the entry the catalogue holds that is `entry`, among those of
/// its kind.
pub fn explaining_entry_named(entry: ExplainedBy) -> &'static str {
    match entry {
        ExplainedBy::Term(name) | ExplainedBy::Metric(name) | ExplainedBy::Setting(name) => name,
        ExplainedBy::Concept(concept) => concept.published_name(),
    }
}

/// The name a hand-over carries `unheld` by, the kind of thing that was named
/// and that the catalogue does not hold.
pub fn unheld_named(unheld: Unheld) -> &'static str {
    match unheld {
        Unheld::Condition => "condition",
        Unheld::Rule => "rule",
        Unheld::Metric => "metric",
    }
}

/// Why a sentence that names no condition, rule or metric is always held.
const NAMES_NOTHING: &str = "the sentence names nothing by a name the catalogue might not hold";

/// The words analyze's own entries hold of `of`.
fn kept(of: Of<'_>) -> Result<Part, Unheld> {
    Ok(match of {
        Of::Concept(concept) => concepts::plain_name(concept),
        Of::Period(period) => metrics::dated(period),
        Of::Metric(name) => metrics::plain_name(name).ok_or(Unheld::Metric)?,
        Of::Condition(name) => metrics::condition(name).ok_or(Unheld::Condition)?.said,
        Of::Rule(name) => metrics::rule(name).ok_or(Unheld::Rule)?.said,
        Of::Reason(names) => reasons::reason(names).said,
        Of::NoPrice(shape) => reasons::no_price(shape).said,
        Of::BasisUnproven(shape) => reasons::basis_unproven(shape).said,
        Of::CurrencyUnproven(shape) => reasons::currency_unproven(shape).said,
        Of::Note(noted) => metrics::noted(noted).said,
        Of::StatedOtherwise(shape) => metrics::note_shaped(shape).said,
        Of::PriceReason(reason) => reasons::price_reason(reason).said,
        Of::Unstated(unstated) => reasons::unstated(unstated).said,
        Of::Why(why) => rank::why(why).said,
        Of::Struck(struck) => rank::struck(struck).said,
        Of::Range(range) => range.told().said,
        Of::Refusal(refusal) => rank::refusal(refusal).said,
        Of::Use(held) => held.told().said,
    })
}

/// A sentence finished from analyze's own entries, or what it names that
/// the catalogue does not hold.
fn whole(finished: Result<Words, Fault>) -> Result<Words, Unheld> {
    match finished {
        Ok(words) => Ok(words),
        Err(Fault::NotHeld(unheld)) => Err(unheld),
        Err(fault) => panic!("{HELD}: {fault:?}"),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fmt::Debug;

    use vfi_contracts::analyze_store::{
        BasisUnproven, CoveredRange, CurrencyUnproven, Names, NoPrice, Noted, StatedOtherwise,
    };
    use vfi_contracts::canonical_concepts::{Concept, Period, SourceTag};
    use vfi_contracts::fetch_analyze::{self, SplitFactor, Unstated};

    use super::{ExplainedBy, ReadAs, Shape, Shaped, Told, Unit, Words, catalogue, kept, whole};
    use crate::arithmetic::places::{self, Codes, SeriesOf, Written, places as placed};
    use crate::arithmetic::shorter::{Figure, shorter};
    use crate::constants::figure::SIGNIFICANT_DIGITS;
    use crate::constants::ranking::RANKING_VERSION;
    use crate::method::METHOD_VERSION;
    use crate::rank::{Better, Company, Condition, Only, Order, Range, Refusal, Struck, Use, Why};
    use crate::settings::ShownDigits;
    use crate::terms::Term;
    use crate::words::{Fault, Of, Part, Piece, Place, Run, Sentence, Unheld};
    use crate::{metrics, rank, reasons};

    fn at() -> Period {
        Period::Instant {
            at: "2024-12-31".into(),
        }
    }

    fn over() -> Period {
        Period::Duration {
            start: "2024-01-01".into(),
            end: "2024-12-31".into(),
        }
    }

    /// One shape of each name, over invented dates.
    fn no_prices() -> Vec<NoPrice> {
        let cases = vec![
            NoPrice::NotAsked {},
            NoPrice::DateNotAsked {
                date: "2025-06-30".into(),
            },
            NoPrice::AnsweredAbsent {
                date_asked: "2025-06-30".into(),
            },
        ];
        // No catch-all: a shape the contract gains does not build here until
        // it is added to the cases above.
        for case in &cases {
            match case {
                NoPrice::NotAsked {}
                | NoPrice::DateNotAsked { .. }
                | NoPrice::AnsweredAbsent { .. } => {}
            }
        }
        cases
    }

    fn bases_unproven() -> Vec<BasisUnproven> {
        let cases = vec![
            BasisUnproven::SplitsAbsent {},
            BasisUnproven::NotCovered {
                covered_range: CoveredRange {
                    from: "2025-01-02".into(),
                    through: "2025-06-30".into(),
                },
                period_end: "2024-12-31".into(),
                trading_date: "2025-06-30".into(),
            },
            BasisUnproven::SplitWithin {
                split: SplitFactor {
                    date: "2025-03-03".into(),
                    factor: "1250.5".into(),
                },
                period_end: "2024-12-31".into(),
                trading_date: "2025-06-30".into(),
            },
        ];
        // No catch-all: a shape the contract gains does not build here until
        // it is added to the cases above.
        for case in &cases {
            match case {
                BasisUnproven::SplitsAbsent {}
                | BasisUnproven::NotCovered { .. }
                | BasisUnproven::SplitWithin { .. } => {}
            }
        }
        cases
    }

    fn currencies_unproven() -> Vec<CurrencyUnproven> {
        let cases = vec![
            CurrencyUnproven::CurrencyDiffers {
                concept: Concept::Revenue,
                period: over(),
            },
            CurrencyUnproven::CurrencyUnstated {
                concept: Concept::Revenue,
                period: at(),
            },
            CurrencyUnproven::CloseCurrencyUnstated {},
        ];
        // No catch-all: a shape the contract gains does not build here until
        // it is added to the cases above.
        for case in &cases {
            match case {
                CurrencyUnproven::CurrencyDiffers { .. }
                | CurrencyUnproven::CurrencyUnstated { .. }
                | CurrencyUnproven::CloseCurrencyUnstated {} => {}
            }
        }
        cases
    }

    /// One reason of each name, in the contract's order, the first shape of
    /// each that takes one.
    fn reasons_named() -> Vec<Names> {
        let cases = vec![
            Names::InputNotApplicable {
                concept: Concept::Revenue,
                period: at(),
            },
            Names::InputUnknown {
                concept: Concept::Revenue,
                period: over(),
            },
            Names::NoPeriod {
                computing_at: over(),
                sought_by: "opening_instant".into(),
            },
            Names::NoPrice {
                no_price: NoPrice::NotAsked {},
            },
            Names::BasisUnproven {
                basis_unproven: BasisUnproven::SplitsAbsent {},
            },
            Names::Declined {
                condition: "zero_revenue".into(),
            },
            Names::CurrencyUnproven {
                currency_unproven: CurrencyUnproven::CloseCurrencyUnstated {},
            },
        ];
        // No catch-all: a reason the contract gains does not build here until
        // it is added to the cases above.
        for case in &cases {
            match case {
                Names::InputNotApplicable { .. }
                | Names::InputUnknown { .. }
                | Names::NoPeriod { .. }
                | Names::NoPrice { .. }
                | Names::BasisUnproven { .. }
                | Names::Declined { .. }
                | Names::CurrencyUnproven { .. } => {}
            }
        }
        cases
    }

    /// One reason of each name and of each shape.
    fn every_reason() -> Vec<Names> {
        let shaped = no_prices()
            .into_iter()
            .map(|no_price| Names::NoPrice { no_price })
            .chain(
                bases_unproven()
                    .into_iter()
                    .map(|basis_unproven| Names::BasisUnproven { basis_unproven }),
            )
            .chain(
                currencies_unproven()
                    .into_iter()
                    .map(|currency_unproven| Names::CurrencyUnproven { currency_unproven }),
            );
        reasons_named()
            .into_iter()
            .filter(|names| {
                !matches!(
                    names,
                    Names::NoPrice { .. }
                        | Names::BasisUnproven { .. }
                        | Names::CurrencyUnproven { .. }
                )
            })
            .chain(shaped)
            .collect()
    }

    fn price_reasons() -> Vec<fetch_analyze::Reason> {
        let cases = vec![
            fetch_analyze::Reason::NoKey {},
            fetch_analyze::Reason::KeyNotAHeaderValue {},
            fetch_analyze::Reason::AllowanceSpent {
                allowance: "an invented allowance".into(),
            },
            fetch_analyze::Reason::Refused { status: 500 },
            fetch_analyze::Reason::Unreachable {
                why: "an invented failure".into(),
            },
            fetch_analyze::Reason::Unreadable {
                why: "an invented answer".into(),
            },
            fetch_analyze::Reason::NoClose {},
            fetch_analyze::Reason::CloseTooOld {
                last_traded: "2025-01-02".into(),
            },
        ];
        // No catch-all: a reason the contract gains does not build here until
        // it is added to the cases above.
        for case in &cases {
            match case {
                fetch_analyze::Reason::NoKey {}
                | fetch_analyze::Reason::KeyNotAHeaderValue {}
                | fetch_analyze::Reason::AllowanceSpent { .. }
                | fetch_analyze::Reason::Refused { .. }
                | fetch_analyze::Reason::Unreachable { .. }
                | fetch_analyze::Reason::Unreadable { .. }
                | fetch_analyze::Reason::NoClose {}
                | fetch_analyze::Reason::CloseTooOld { .. } => {}
            }
        }
        cases
    }

    fn unstated() -> Vec<Unstated> {
        let cases = vec![Unstated::NoRow {}, Unstated::RowsDisagree {}];
        // No catch-all: a case the contract gains does not build here until
        // it is added to the cases above.
        for case in &cases {
            match case {
                Unstated::NoRow {} | Unstated::RowsDisagree {} => {}
            }
        }
        cases
    }

    fn notes_shaped() -> Vec<StatedOtherwise> {
        let cases = vec![
            StatedOtherwise::OtherSign {
                concept: Concept::NetIncome,
                period: over(),
            },
            StatedOtherwise::OtherSize {
                concept: Concept::NetIncome,
                period: at(),
            },
        ];
        // No catch-all: a shape the contract gains does not build here until
        // it is added to the cases above.
        for case in &cases {
            match case {
                StatedOtherwise::OtherSign { .. } | StatedOtherwise::OtherSize { .. } => {}
            }
        }
        cases
    }

    fn notes() -> Vec<Noted> {
        notes_shaped()
            .into_iter()
            .map(|stated_otherwise| Noted::StatedOtherwise { stated_otherwise })
            .collect()
    }

    fn struck() -> Vec<Struck> {
        vec![
            Struck::Absent {
                reasons: vec!["input_unknown".into()],
            },
            Struck::NotHeld,
            Struck::NoInstant {
                at: "2024-12-31".into(),
            },
            Struck::OutsideRange {
                range: Range::AboveZero,
            },
            Struck::NotAFigure {
                figure: "an invented figure".into(),
            },
            Struck::OtherValuationDate {
                valuation_date: Some("2025-06-30".into()),
            },
            Struck::OtherValuationDate {
                valuation_date: None,
            },
        ]
    }

    fn apart() -> Vec<Why> {
        [
            Why::NoYear {
                passed_over: vec![over()],
            },
            Why::OutOfDate {
                year_end: "2023-12-31".into(),
            },
        ]
        .into_iter()
        .chain(struck().into_iter().map(|struck| Why::Struck {
            metric: "gross_margin".into(),
            struck,
        }))
        .collect()
    }

    fn uses() -> Vec<Use> {
        let cases = vec![
            Use::Ranked {
                range: Range::AboveZero,
            },
            Use::Priced,
            Use::Screened,
            Use::No,
        ];
        // No catch-all: a use the type gains does not build here until it is
        // added to the cases above.
        for case in &cases {
            match case {
                Use::Ranked { .. } | Use::Priced | Use::Screened | Use::No => {}
            }
        }
        cases
    }

    /// One refusal of each entry the catalogue holds, in its order, and of
    /// the one that names a use, one of each use.
    fn refusals() -> Vec<Refusal> {
        let metric = || Box::from("gross_margin");
        let cases: Vec<Refusal> = [
            Refusal::AsOfNotADate {
                as_of: "an invented day".into(),
            },
            Refusal::ValuationDateNotADate {
                valuation_date: "another invented day".into(),
            },
            Refusal::NoCriterion,
            Refusal::NotInCatalogue {
                metric: "an invented name".into(),
            },
            Refusal::NotInTable { metric: metric() },
        ]
        .into_iter()
        .chain(uses().into_iter().map(|held| Refusal::NotUsable {
            metric: metric(),
            held,
        }))
        .chain([
            Refusal::WeightNotAboveZero {
                metric: metric(),
                weight: "-1.50".into(),
            },
            Refusal::MetricTwice { metric: metric() },
            Refusal::BoundNotAFigure {
                metric: metric(),
                bound: "1e2".into(),
            },
            Refusal::LowerAboveUpper { metric: metric() },
            Refusal::NoValuationDate { metric: metric() },
            Refusal::FilerTwice {
                cik: "0000000003".into(),
            },
            Refusal::RowTwice {
                cik: "0000000003".into(),
                period: at(),
            },
            Refusal::RowTwice {
                cik: "0000000003".into(),
                period: over(),
            },
            Refusal::Unheld {
                metrics: vec![metric(), "net_margin".into()],
            },
        ])
        .collect();
        // No catch-all: a refusal the type gains does not build here until it
        // is added to the cases above.
        for case in &cases {
            match case {
                Refusal::AsOfNotADate { .. }
                | Refusal::ValuationDateNotADate { .. }
                | Refusal::NoCriterion
                | Refusal::NotInCatalogue { .. }
                | Refusal::NotInTable { .. }
                | Refusal::NotUsable { .. }
                | Refusal::WeightNotAboveZero { .. }
                | Refusal::MetricTwice { .. }
                | Refusal::BoundNotAFigure { .. }
                | Refusal::LowerAboveUpper { .. }
                | Refusal::NoValuationDate { .. }
                | Refusal::FilerTwice { .. }
                | Refusal::RowTwice { .. }
                | Refusal::Unheld { .. } => {}
            }
        }
        cases
    }

    fn names_of(told: &[Told]) -> Vec<&'static str> {
        told.iter().map(|told| told.name).collect()
    }

    fn shapes_of<'a>(shaped: &'a [Shaped], name: &str) -> &'a [Told] {
        &shaped
            .iter()
            .find(|shaped| shaped.told.name == name)
            .expect("the catalogue holds what takes the shapes")
            .shapes
    }

    /// The catalogue's entries `told`, each once, against `offered`, every
    /// name the contracts crate offers of a set: every name has its entry, in
    /// the set's order, and no entry is of another name. `cases` is one value
    /// of each case of the set, and each has the entry of the name `published`
    /// offers for it.
    fn each_named<T: Debug>(
        told: &[Told],
        offered: &[&str],
        cases: &[T],
        published: impl Fn(&T) -> &'static str,
        entry: impl Fn(&T) -> &'static Sentence,
    ) {
        assert_eq!(names_of(told), offered);
        let walked: Vec<&str> = cases.iter().map(published).collect();
        assert_eq!(walked, offered, "the cases walked are not the whole set");
        for (case, name) in cases.iter().zip(offered) {
            assert_eq!(entry(case).name, *name, "{case:?}");
        }
    }

    #[test]
    fn every_reason_and_shape_the_contract_states_has_its_entry_and_no_entry_names_another() {
        let catalogue = catalogue();
        let reasons: Vec<Told> = catalogue
            .reasons
            .iter()
            .map(|shaped| shaped.told.clone())
            .collect();
        each_named(
            &reasons,
            Names::PUBLISHED_NAMES,
            &reasons_named(),
            Names::published_name,
            reasons::reason,
        );
        each_named(
            shapes_of(&catalogue.reasons, "no_price"),
            NoPrice::PUBLISHED_NAMES,
            &no_prices(),
            NoPrice::published_name,
            reasons::no_price,
        );
        each_named(
            shapes_of(&catalogue.reasons, "basis_unproven"),
            BasisUnproven::PUBLISHED_NAMES,
            &bases_unproven(),
            BasisUnproven::published_name,
            reasons::basis_unproven,
        );
        each_named(
            shapes_of(&catalogue.reasons, "currency_unproven"),
            CurrencyUnproven::PUBLISHED_NAMES,
            &currencies_unproven(),
            CurrencyUnproven::published_name,
            reasons::currency_unproven,
        );
        for shaped in &catalogue.reasons {
            assert_eq!(
                shaped.shapes.is_empty(),
                !shaped.told.carries.contains(&Place::Shape),
                "{}",
                shaped.told.name
            );
        }
    }

    #[test]
    fn every_reason_of_the_price_source_has_its_entry_and_no_entry_names_another() {
        let catalogue = catalogue();
        each_named(
            &catalogue.price_reasons,
            fetch_analyze::Reason::PUBLISHED_NAMES,
            &price_reasons(),
            fetch_analyze::Reason::published_name,
            reasons::price_reason,
        );
        each_named(
            &catalogue.unstated_currencies,
            Unstated::PUBLISHED_NAMES,
            &unstated(),
            Unstated::published_name,
            |unstated| reasons::unstated(*unstated),
        );
    }

    #[test]
    fn the_note_and_each_shape_of_it_has_its_entry_and_no_entry_names_another() {
        let catalogue = catalogue();
        let noted: Vec<Told> = catalogue
            .notes
            .iter()
            .map(|shaped| shaped.told.clone())
            .collect();
        each_named(
            &noted,
            Noted::PUBLISHED_NAMES,
            &notes()[..1],
            Noted::published_name,
            metrics::noted,
        );
        each_named(
            shapes_of(&catalogue.notes, "stated_otherwise"),
            StatedOtherwise::PUBLISHED_NAMES,
            &notes_shaped(),
            StatedOtherwise::published_name,
            metrics::note_shaped,
        );
    }

    #[test]
    fn every_concept_of_the_vocabulary_has_its_entry_and_no_entry_is_of_another() {
        let held: Vec<Concept> = catalogue()
            .concepts
            .iter()
            .map(|input| input.concept)
            .collect();
        assert_eq!(held, Concept::ALL);
        let named: Vec<&str> = held.iter().map(Concept::published_name).collect();
        assert_eq!(named, Concept::PUBLISHED_NAMES);
    }

    #[test]
    fn a_name_the_contract_states_with_no_entry_and_an_entry_of_no_name_are_both_caught() {
        let catalogue = catalogue();
        let held = |told: &[Told], cases: &[fetch_analyze::Reason]| {
            std::panic::catch_unwind(|| {
                each_named(
                    told,
                    fetch_analyze::Reason::PUBLISHED_NAMES,
                    cases,
                    fetch_analyze::Reason::published_name,
                    reasons::price_reason,
                );
            })
        };
        let (told, cases) = (&catalogue.price_reasons, price_reasons());
        assert!(held(told, &cases).is_ok());
        assert!(held(&told[1..], &cases).is_err());
        assert!(held(told, &cases[1..]).is_err());

        let renamed = Sentence {
            name: "an_invented_name",
            ..*reasons::unstated(Unstated::NoRow {})
        };
        let planted = [
            Told::of(&renamed).expect("the sentence is one a sentence may be"),
            catalogue.unstated_currencies[1].clone(),
        ];
        let misnamed = std::panic::catch_unwind(|| {
            each_named(
                &planted,
                Unstated::PUBLISHED_NAMES,
                &unstated(),
                Unstated::published_name,
                |unstated| reasons::unstated(*unstated),
            );
        });
        assert!(misnamed.is_err());
    }

    #[test]
    fn every_reason_a_company_is_listed_apart_has_its_entry() {
        let ranking = catalogue().ranking;
        let listed: Vec<&str> = ranking.apart.iter().map(|why| why.told.name).collect();
        assert_eq!(listed, ["no_year", "out_of_date", "struck"]);
        let held: Vec<&str> = apart()[..listed.len()]
            .iter()
            .map(|why| rank::why(why).name)
            .collect();
        assert_eq!(held, listed);

        let ways: Vec<&str> = struck()
            .iter()
            .map(|struck| rank::struck(struck).name)
            .collect();
        assert_eq!(ways, names_of(shapes_of(&ranking.apart, "struck")));

        let ranges: Vec<&str> = Range::ALL.iter().map(|range| range.told().name).collect();
        assert_eq!(ranges, names_of(&ranking.ranges));
        assert_eq!(ranges, ["any", "at_zero_or_above", "above_zero"]);
    }

    #[test]
    fn every_reason_a_request_is_refused_has_its_entry_and_the_name_offered_is_its_entrys() {
        let refused = catalogue().ranking.refusals;
        let listed: Vec<&str> = refused.iter().map(|refusal| refusal.told.name).collect();
        for (at, name) in listed.iter().enumerate() {
            assert!(!listed[..at].contains(name), "{name} names two refusals");
        }

        let mut held: Vec<&str> = refusals().iter().map(super::refusal_named).collect();
        held.dedup();
        assert_eq!(held, listed);

        let used: Vec<&str> = uses().iter().map(|held| held.told().name).collect();
        assert_eq!(used, names_of(shapes_of(&refused, "not_usable")));
        for shaped in &refused {
            assert_eq!(
                shaped.shapes.is_empty(),
                !shaped.told.carries.contains(&Place::Use),
                "{}",
                shaped.told.name
            );
        }
    }

    /// Every place a sentence may hold.
    fn places() -> Vec<Place> {
        let cases = vec![
            Place::Concept,
            Place::Period,
            Place::ComputingAt,
            Place::SoughtBy,
            Place::Shape,
            Place::Condition,
            Place::Date,
            Place::DateAsked,
            Place::CoveredFrom,
            Place::CoveredThrough,
            Place::PeriodEnd,
            Place::TradingDate,
            Place::SplitDate,
            Place::SplitFactor,
            Place::Allowance,
            Place::Status,
            Place::Why,
            Place::LastTraded,
            Place::At,
            Place::Start,
            Place::End,
            Place::YearEnd,
            Place::Metric,
            Place::Struck,
            Place::Range,
            Place::Figure,
            Place::ValuationDate,
            Place::AsOf,
            Place::MetricTyped,
            Place::Use,
            Place::Weight,
            Place::Bound,
            Place::Company,
            Place::Metrics,
        ];
        // No catch-all: a place the type gains does not build here until it
        // is added to the cases above.
        for case in &cases {
            match case {
                Place::Concept
                | Place::Period
                | Place::ComputingAt
                | Place::SoughtBy
                | Place::Shape
                | Place::Condition
                | Place::Date
                | Place::DateAsked
                | Place::CoveredFrom
                | Place::CoveredThrough
                | Place::PeriodEnd
                | Place::TradingDate
                | Place::SplitDate
                | Place::SplitFactor
                | Place::Allowance
                | Place::Status
                | Place::Why
                | Place::LastTraded
                | Place::At
                | Place::Start
                | Place::End
                | Place::YearEnd
                | Place::Metric
                | Place::Struck
                | Place::Range
                | Place::Figure
                | Place::ValuationDate
                | Place::AsOf
                | Place::MetricTyped
                | Place::Use
                | Place::Weight
                | Place::Bound
                | Place::Company
                | Place::Metrics => {}
            }
        }
        cases
    }

    #[test]
    fn the_name_offered_for_a_reason_apart_a_way_struck_and_a_range_is_its_entrys() {
        let ranking = catalogue().ranking;

        let mut reasons: Vec<&str> = apart().iter().map(super::apart_named).collect();
        reasons.dedup();
        let listed: Vec<&str> = ranking.apart.iter().map(|why| why.told.name).collect();
        assert_eq!(reasons, listed);

        let names_a_metric = Why::Struck {
            metric: "gross_margin".into(),
            struck: Struck::NotHeld,
        };
        let ways: Vec<&str> = struck().iter().map(super::struck_named).collect();
        assert_eq!(
            ways,
            names_of(shapes_of(
                &ranking.apart,
                super::apart_named(&names_a_metric)
            ))
        );

        let ranges: Vec<&str> = Range::ALL
            .iter()
            .map(|range| super::range_named(*range))
            .collect();
        assert_eq!(ranges, names_of(&ranking.ranges));
    }

    #[test]
    fn every_place_has_a_name_of_its_own_spelled_as_an_entrys_is() {
        let names: Vec<&str> = places().into_iter().map(super::place_named).collect();
        for (at, name) in names.iter().enumerate() {
            let spelled = name
                .chars()
                .all(|character| character.is_ascii_lowercase() || character == '_');
            assert!(!name.is_empty() && spelled, "{name:?}");
            assert!(!names[..at].contains(name), "{name} names two places");
        }
    }

    /// One value of each case of an enumeration, each beside the pattern of
    /// its case. The patterns are the arms of a match with no catch-all, so a
    /// case left out does not build, and a value beside another's pattern is
    /// caught when the list is made.
    macro_rules! each_case {
        ($type:ty: $( $case:pat => $value:expr, )+) => {{
            fn listed(value: &$type) -> &'static str {
                match value {
                    $( $case => stringify!($case), )+
                }
            }
            let values: Vec<$type> = vec![$( $value, )+];
            assert_eq!(
                values.iter().map(listed).collect::<Vec<_>>(),
                [$( stringify!($case), )+]
            );
            values
        }};
    }

    fn shapes_of_period() -> Vec<Shape> {
        each_case!(Shape:
            Shape::Instant => Shape::Instant,
            Shape::Duration => Shape::Duration,
        )
    }

    fn betters() -> Vec<Better> {
        each_case!(Better:
            Better::Higher => Better::Higher,
            Better::Lower => Better::Lower,
        )
    }

    fn conditions_of_a_screen() -> Vec<Condition> {
        each_case!(Condition:
            Condition::Within { .. } => Condition::Within {
                metric: "gross_margin".into(),
                lower: None,
                upper: None,
            },
            Condition::Absent { .. } => Condition::Absent {
                metric: "gross_margin".into(),
                reason: None,
            },
            Condition::NotHeld { .. } => Condition::NotHeld {
                metric: "gross_margin".into(),
            },
        )
    }

    /// What a series is handed back as, one of each case.
    fn series() -> Vec<places::Places> {
        let tags = ["AAA", "BBB"].map(|code| SourceTag {
            taxonomy: "invented".into(),
            tag: "Invented".into(),
            currency: Some(code.into()),
        });
        let handed_back = |of: SeriesOf<'_>, source_tags: &[SourceTag]| {
            let written = Written {
                figure: "3",
                codes: Codes::OfTags(source_tags),
            };
            placed(&[Some(written)], of, 4, ShownDigits::preset()).expect("the figure is a number")
        };
        let count = SeriesOf::Figure(Figure::Metric("piotroski_f_score"));
        each_case!(places::Places:
            places::Places::Placed(_) => handed_back(SeriesOf::Amount(Concept::Revenue), &tags[..1]),
            places::Places::ACount => handed_back(count, &[]),
            places::Places::InMoreThanOneCurrency => handed_back(SeriesOf::Amount(Concept::Revenue), &tags),
        )
    }

    /// The name of every case of each enumeration that is analyze's own and
    /// that a hand-over spells, beside the enumeration's.
    fn names_of_analyzes_own() -> [(&'static str, Vec<&'static str>); 12] {
        fn named<T>(cases: Vec<T>, name: impl Fn(&T) -> &'static str) -> Vec<&'static str> {
            cases.iter().map(name).collect()
        }
        let units = each_case!(Unit:
            Unit::FractionOfOne => Unit::FractionOfOne,
            Unit::Multiple => Unit::Multiple,
            Unit::Years => Unit::Years,
            Unit::CurrencyPerShare => Unit::CurrencyPerShare,
            Unit::Signals => Unit::Signals,
            Unit::DiscriminantScore => Unit::DiscriminantScore,
        );
        let ways_read = each_case!(ReadAs:
            ReadAs::Fraction => ReadAs::Fraction,
            ReadAs::PerHundred => ReadAs::PerHundred,
        );
        let uses = each_case!(Use:
            Use::Ranked { .. } => Use::Ranked { range: Range::Any },
            Use::Priced => Use::Priced,
            Use::Screened => Use::Screened,
            Use::No => Use::No,
        );
        let orders = each_case!(Order:
            Order::Passing(_) => Order::Passing(Vec::new()),
            Order::Scored(_) => Order::Scored(Vec::new()),
            Order::Only(_) => Order::Only(Only {
                company: Company {
                    cik: "0000000003".into(),
                    year: over(),
                    passed_over: Vec::new(),
                },
                figures: Vec::new(),
            }),
        );
        let words = each_case!(Words:
            Words::NotYetWritten => Words::NotYetWritten,
            Words::Written(_) => Words::Written(Vec::new()),
        );
        let runs = each_case!(Run:
            Run::Said(_) => Run::Said("invented".into()),
            Run::Quoted { .. } => Run::Quoted {
                words: "invented".into(),
                cited: "an invented page".into(),
                terms_named: Vec::new(),
            },
            Run::Term { .. } => Run::Term {
                words: "invented".into(),
                explained_by: ExplainedBy::Term("invented"),
            },
            Run::Place(_) => Run::Place(Place::Date),
        );
        let explained_by = each_case!(ExplainedBy:
            ExplainedBy::Term(_) => ExplainedBy::Term("invented"),
            ExplainedBy::Concept(_) => ExplainedBy::Concept(Concept::Revenue),
            ExplainedBy::Metric(_) => ExplainedBy::Metric("gross_margin"),
            ExplainedBy::Setting(_) => ExplainedBy::Setting("dividend_streak_years"),
        );
        let unheld = each_case!(Unheld:
            Unheld::Condition => Unheld::Condition,
            Unheld::Rule => Unheld::Rule,
            Unheld::Metric => Unheld::Metric,
        );
        [
            ("Unit", named(units, |unit| super::unit_named(*unit))),
            (
                "Shape",
                named(shapes_of_period(), |shape| super::shape_named(*shape)),
            ),
            (
                "ReadAs",
                named(ways_read, |read_as| super::read_as_named(*read_as)),
            ),
            ("Use", named(uses, |held| super::use_named(*held))),
            (
                "Better",
                named(betters(), |better| super::better_named(*better)),
            ),
            (
                "Condition",
                named(conditions_of_a_screen(), super::condition_named),
            ),
            ("Order", named(orders, super::order_named)),
            ("Words", named(words, super::words_named)),
            ("Run", named(runs, super::run_named)),
            (
                "ExplainedBy",
                named(explained_by, |entry| super::explained_by_named(*entry)),
            ),
            (
                "Unheld",
                named(unheld, |unheld| super::unheld_named(*unheld)),
            ),
            ("Places", named(series(), super::series_named)),
        ]
    }

    #[test]
    fn no_two_cases_of_one_enumeration_share_a_name() {
        for (of, names) in names_of_analyzes_own() {
            for (at, name) in names.iter().enumerate() {
                let spelled = name
                    .chars()
                    .all(|character| character.is_ascii_lowercase() || character == '_');
                assert!(!name.is_empty() && spelled, "{of}: {name:?}");
                assert!(
                    !names[..at].contains(name),
                    "{name} names two cases of {of}"
                );
            }
        }
    }

    #[test]
    fn a_shape_of_period_has_the_name_the_contract_states_for_a_period_of_it() {
        assert_eq!(super::shape_named(Shape::Instant), at().published_name());
        assert_eq!(super::shape_named(Shape::Duration), over().published_name());

        let named: Vec<&str> = shapes_of_period()
            .into_iter()
            .map(super::shape_named)
            .collect();
        assert_eq!(named.len(), Period::PUBLISHED_NAMES.len());
        for name in Period::PUBLISHED_NAMES {
            assert!(named.contains(name), "no shape is named {name}");
        }
    }

    #[test]
    fn the_name_offered_for_a_use_is_its_entrys() {
        let used: Vec<&str> = uses().into_iter().map(super::use_named).collect();
        let refused = catalogue().ranking.refusals;
        assert_eq!(used, names_of(shapes_of(&refused, "not_usable")));
    }

    #[test]
    fn a_series_that_is_not_drawn_has_the_entry_of_its_name_and_any_other_has_none() {
        let entries = catalogue().undrawn;
        let mut told = Vec::new();
        for series in series() {
            let name = super::series_named(&series);
            let entry = entries.iter().find(|entry| entry.name == name);
            assert_eq!(
                super::undrawn_said(&series),
                entry.map(|entry| entry.said.clone()),
                "{name}"
            );
            told.extend(entry.map(|entry| entry.name));
        }
        assert_eq!(told, names_of(&entries));
        assert_eq!(told, ["in_more_than_one_currency"]);
    }

    #[test]
    fn a_name_offered_is_read_back_as_its_case_and_any_other_as_none() {
        for better in betters() {
            assert_eq!(Better::named(super::better_named(better)), Some(better));
        }
        for condition in conditions_of_a_screen() {
            assert_eq!(
                Condition::named(super::condition_named(&condition), "gross_margin"),
                Some(condition)
            );
        }
        for name in ["", "Higher", "Within", "within ", "an_invented_name"] {
            assert_eq!(Better::named(name), None, "{name:?}");
            assert_eq!(Condition::named(name, "gross_margin"), None, "{name:?}");
        }
    }

    #[test]
    fn the_catalogue_says_which_method_and_which_ranking_it_describes() {
        let catalogue = catalogue();
        assert_eq!(catalogue.method_version.get(), METHOD_VERSION);
        assert_eq!(catalogue.ranking_version.get(), RANKING_VERSION);
    }

    #[test]
    fn the_catalogue_says_how_each_figure_is_shown_as_the_shorter_form_writes_it() {
        let catalogue = catalogue();
        assert_eq!(catalogue.shown.digits, ShownDigits::preset());
        assert_eq!(catalogue.shown.full_digits, SIGNIFICANT_DIGITS);

        let names: Vec<&str> = catalogue.metrics.iter().map(|metric| metric.name).collect();
        assert_eq!(names, crate::metric_names().collect::<Vec<_>>());

        // A fraction no form of three digits states exactly, so that a
        // figure shortened is other characters than the figure written.
        let figure = "0.123456";
        for metric in &catalogue.metrics {
            let form = shorter(figure, Figure::Metric(metric.name), catalogue.shown.digits)
                .expect("the catalogue holds the metric, and the figure is in the grammar");
            assert_eq!(
                metric.shortened,
                form.characters() != figure,
                "{}",
                metric.name
            );
            assert_eq!(
                metric.read_as == Some(super::ReadAs::PerHundred),
                form.characters().ends_with('%'),
                "{}",
                metric.name
            );
            assert_eq!(
                metric.read_as.is_some(),
                metric.unit == super::Unit::FractionOfOne,
                "{}",
                metric.name
            );
        }
    }

    /// A part the catalogue holds: what it is a part of, which part, and its
    /// words.
    pub(crate) type Held<'a> = (String, &'static str, &'a Words);

    /// Every part the catalogue holds.
    pub(crate) fn every_part(catalogue: &super::Catalogue) -> Vec<Held<'_>> {
        fn told<'a>(kind: &str, told: &'a Told) -> Vec<Held<'a>> {
            let of = format!("{kind} {}", told.name);
            std::iter::once((of.clone(), "said", &told.said))
                .chain(
                    told.account
                        .iter()
                        .map(|words| (of.clone(), "account", words)),
                )
                .collect()
        }
        fn shaped<'a>(kind: &str, shaped: &'a [Shaped]) -> Vec<Held<'a>> {
            shaped
                .iter()
                .flat_map(|shaped| std::iter::once(&shaped.told).chain(&shaped.shapes))
                .flat_map(|each| told(kind, each))
                .collect()
        }
        fn explained<'a>(kind: &str, explained: &'a super::Explained) -> Vec<Held<'a>> {
            [
                ("plain_name", &explained.plain_name),
                ("measures", &explained.measures),
                ("high", &explained.high),
                ("low", &explained.low),
                ("misleads", &explained.misleads),
                ("source", &explained.source),
            ]
            .map(|(part, words)| (kind.to_string(), part, words))
            .into()
        }
        fn all<'a>(kind: &str, each: &'a [Told]) -> Vec<Held<'a>> {
            each.iter().flat_map(|each| told(kind, each)).collect()
        }

        let metrics = catalogue.metrics.iter().flat_map(|metric| {
            [
                ("plain_name", &metric.plain_name),
                ("measures", &metric.measures),
                ("high", &metric.high),
                ("low", &metric.low),
                ("misleads", &metric.misleads),
                ("source", &metric.source),
            ]
            .map(|(part, words)| (format!("metric {}", metric.name), part, words))
        });
        let settings = catalogue.settings.iter().flat_map(|setting| {
            [
                ("plain_name", &setting.plain_name),
                ("meaning", &setting.meaning),
                ("unit", &setting.unit),
                ("reason", &setting.reason),
            ]
            .into_iter()
            .chain(setting.source.iter().map(|source| ("source", source)))
            .map(|(part, words)| (format!("setting {}", setting.name), part, words))
        });
        let units = catalogue
            .units
            .iter()
            .map(|unit| (format!("unit {:?}", unit.unit), "said", &unit.said));
        let shapes = catalogue.shapes.iter().flat_map(|shape| {
            [("said", &shape.said), ("dated", &shape.dated)]
                .map(|(part, words)| (format!("shape {:?}", shape.shape), part, words))
        });
        let concepts = catalogue.concepts.iter().flat_map(|input| {
            [
                ("plain_name", &input.plain_name),
                ("what_it_is", &input.what_it_is),
            ]
            .map(|(part, words)| {
                let of = format!("concept {}", input.concept.published_name());
                (of, part, words)
            })
        });
        let terms = catalogue.terms.iter().flat_map(|term| {
            [("explanation", &term.explanation), ("source", &term.source)]
                .map(|(part, words)| (format!("term {}", term.name), part, words))
        });
        let rounded = &catalogue.shown.rounded;

        std::iter::once(("the rounded figure".to_string(), "said", rounded))
            .chain(metrics)
            .chain(settings)
            .chain(units)
            .chain(shapes)
            .chain(concepts)
            .chain(all("state", &catalogue.states))
            .chain(all("way", &catalogue.ways))
            .chain(shaped("reason", &catalogue.reasons))
            .chain(all("rule", &catalogue.rules))
            .chain(all("condition", &catalogue.conditions))
            .chain(all("price reason", &catalogue.price_reasons))
            .chain(all("unstated currency", &catalogue.unstated_currencies))
            .chain(shaped("note", &catalogue.notes))
            .chain(all("undrawn", &catalogue.undrawn))
            .chain(told("per share", &catalogue.per_share.told))
            .chain(explained("score", &catalogue.ranking.score))
            .chain(explained("share", &catalogue.ranking.share))
            .chain(shaped("listed apart", &catalogue.ranking.apart))
            .chain(all("range", &catalogue.ranking.ranges))
            .chain(shaped("refused", &catalogue.ranking.refusals))
            .chain(terms)
            .collect()
    }

    /// Whether words written are words a reader can be shown: not blank, and
    /// in what the tool itself says no backtick, no line between two words
    /// and no digit but zero and one.
    fn shown_to_a_reader(words: &Words) -> bool {
        let Words::Written(runs) = words else {
            return true;
        };
        let blank = runs.iter().all(|run| match run {
            Run::Said(text) | Run::Quoted { words: text, .. } | Run::Term { words: text, .. } => {
                text.trim().is_empty()
            }
            Run::Place(_) => false,
        });
        let typed = runs.iter().all(|run| match run {
            Run::Said(text) | Run::Term { words: text, .. } => !text.contains(['`', '_']),
            Run::Quoted { .. } | Run::Place(_) => true,
        });
        !blank && typed
    }

    #[test]
    fn every_part_the_catalogue_holds_is_words_or_not_yet_written_and_never_a_blank() {
        let catalogue = catalogue();
        let parts = every_part(&catalogue);
        for (of, part, words) in &parts {
            assert!(shown_to_a_reader(words), "{of}, {part}: {words:?}");
        }

        let per_metric = 6;
        let per_setting = 5;
        assert_eq!(
            parts
                .iter()
                .filter(|(of, ..)| of.starts_with("metric "))
                .count(),
            crate::metric_names().count() * per_metric
        );
        assert_eq!(
            parts
                .iter()
                .filter(|(of, ..)| of.starts_with("setting "))
                .count(),
            crate::Settings::preset().used().len() * per_setting
        );
        let per_concept = 2;
        assert_eq!(
            parts
                .iter()
                .filter(|(of, ..)| of.starts_with("concept "))
                .count(),
            Concept::ALL.len() * per_concept
        );
        let per_term = 2;
        assert_eq!(
            parts
                .iter()
                .filter(|(of, ..)| of.starts_with("term "))
                .count(),
            catalogue.terms.len() * per_term
        );

        assert!(!shown_to_a_reader(&Words::Written(vec![Run::Said(
            " ".into()
        )])));
        assert!(!shown_to_a_reader(&Words::Written(vec![Run::Said(
            "an invented gross_margin".into()
        )])));
    }

    #[test]
    fn a_sentence_is_refused_where_it_is_empty_or_holds_what_no_sentence_may() {
        let sentence = |said: Part, account: Option<Part>| Sentence {
            name: "an_invented_sentence",
            carries: &[Place::Date],
            said,
            account,
        };
        let held = sentence(
            Part::Written(&[Piece::Said("Invented, on "), Piece::Place(Place::Date)]),
            Some(Part::Written(&[Piece::Said("An invented account.")])),
        );
        let told = Told::of(&held).expect("the sentence holds what a sentence may");
        assert_eq!(
            told.said,
            Words::Written(vec![
                Run::Said("Invented, on ".into()),
                Run::Place(Place::Date)
            ])
        );
        assert_eq!(told.carries, [Place::Date]);

        for (refused, fault) in [
            (sentence(Part::Written(&[]), None), Fault::Empty),
            (
                sentence(Part::Written(&[Piece::Said("")]), None),
                Fault::Empty,
            ),
            (
                sentence(Part::NotYetWritten, Some(Part::Written(&[]))),
                Fault::Empty,
            ),
            (
                sentence(
                    Part::Written(&[Piece::Said("Invented, at "), Piece::Place(Place::Concept)]),
                    None,
                ),
                Fault::PlaceNotCarried(Place::Concept),
            ),
            (
                sentence(
                    Part::NotYetWritten,
                    Some(Part::Written(&[Piece::Place(Place::Date)])),
                ),
                Fault::PlaceNotCarried(Place::Date),
            ),
            (
                sentence(Part::Written(&[Piece::Said("Invented in 2024.")]), None),
                Fault::NumberTyped,
            ),
            (
                sentence(
                    Part::Written(&[Piece::Said("An invented zero_revenue.")]),
                    None,
                ),
                Fault::NameFromTheCode,
            ),
        ] {
            assert_eq!(Told::of(&refused), Err(fault), "{refused:?}");
        }
    }

    #[test]
    fn a_sentence_says_which_terms_it_and_its_account_name() {
        let naming = Sentence {
            name: "an_invented_sentence",
            carries: &[],
            said: Part::Written(&[Piece::Term {
                words: "Invented earnings.",
                of: Term::Earnings,
            }]),
            account: Some(Part::Written(&[
                Piece::Term {
                    words: "Invented revenue",
                    of: Term::Revenue,
                },
                Piece::Term {
                    words: " and earnings.",
                    of: Term::Earnings,
                },
            ])),
        };
        let told = Told::of(&naming).expect("the sentence holds what a sentence may");
        assert_eq!(
            told.terms_named,
            [
                ExplainedBy::Term("earnings"),
                ExplainedBy::Concept(Concept::Revenue),
            ]
        );
        assert_eq!(told.said.terms_named(), [ExplainedBy::Term("earnings")]);
    }

    /// A sentence a test plants for `of`: a word for what it is of, and a
    /// place for each thing the entry analyze holds for it carries.
    fn planted(of: Of<'_>) -> Result<Part, Unheld> {
        fn sentence(kind: &'static str, carries: &[Place]) -> Part {
            let places = carries.iter().enumerate().flat_map(|(at, place)| {
                (at > 0)
                    .then_some(Piece::Said(" | "))
                    .into_iter()
                    .chain([Piece::Place(*place)])
            });
            let pieces: Vec<Piece> = [Piece::Said(kind), Piece::Said("<")]
                .into_iter()
                .chain(places)
                .chain([Piece::Said(">")])
                .collect();
            Part::Written(Box::leak(pieces.into_boxed_slice()))
        }
        Ok(match of {
            Of::Concept(_) => Part::Written(&[Piece::Said("a concept")]),
            Of::Period(Period::Instant { .. }) => {
                Part::Written(&[Piece::Said("at "), Piece::Place(Place::At)])
            }
            Of::Period(Period::Duration { .. }) => Part::Written(&[
                Piece::Said("from "),
                Piece::Place(Place::Start),
                Piece::Said(" to "),
                Piece::Place(Place::End),
            ]),
            Of::Metric(_) => Part::Written(&[Piece::Said("a metric")]),
            Of::Condition(_) => Part::Written(&[Piece::Said("a condition")]),
            Of::Rule(_) => Part::Written(&[Piece::Said("a rule")]),
            Of::Range(_) => Part::Written(&[Piece::Said("a range")]),
            Of::Unstated(_) => Part::Written(&[Piece::Said("unstated")]),
            Of::Reason(names) => sentence("reason", reasons::reason(names).carries),
            Of::NoPrice(shape) => sentence("shape", reasons::no_price(shape).carries),
            Of::BasisUnproven(shape) => sentence("shape", reasons::basis_unproven(shape).carries),
            Of::CurrencyUnproven(shape) => {
                sentence("shape", reasons::currency_unproven(shape).carries)
            }
            Of::Note(noted) => sentence("note", metrics::noted(noted).carries),
            Of::StatedOtherwise(shape) => sentence("shape", metrics::note_shaped(shape).carries),
            Of::PriceReason(reason) => sentence("source", reasons::price_reason(reason).carries),
            Of::Why(why) => sentence("apart", rank::why(why).carries),
            Of::Struck(struck) => sentence("struck", rank::struck(struck).carries),
            Of::Refusal(refusal) => sentence("refused", rank::refusal(refusal).carries),
            Of::Use(held) => sentence("use", held.told().carries),
        })
    }

    /// The one run of the tool's own words a sentence filled whole is.
    fn whole_said(words: Result<Words, Fault>) -> String {
        match words {
            Ok(Words::Written(runs)) => match &runs[..] {
                [Run::Said(said)] => said.to_string(),
                runs => panic!("a place is left unfilled: {runs:?}"),
            },
            other => panic!("the sentence is not filled whole: {other:?}"),
        }
    }

    #[test]
    fn a_reason_is_handed_back_with_every_place_its_sentence_holds_filled() {
        let said: Vec<String> = every_reason()
            .iter()
            .map(|names| whole_said(reasons::said(names, &planted)))
            .collect();
        assert_eq!(
            said,
            [
                "reason<a concept | at 2024-12-31>",
                "reason<a concept | from 2024-01-01 to 2024-12-31>",
                "reason<from 2024-01-01 to 2024-12-31 | a rule>",
                "reason<a condition>",
                "reason<shape<>>",
                "reason<shape<2025-06-30>>",
                "reason<shape<2025-06-30>>",
                "reason<shape<>>",
                "reason<shape<2025-01-02 | 2025-06-30 | 2024-12-31 | 2025-06-30>>",
                "reason<shape<2025-03-03 | 1,250.5 | 2024-12-31 | 2025-06-30>>",
                "reason<shape<a concept | from 2024-01-01 to 2024-12-31>>",
                "reason<shape<a concept | at 2024-12-31>>",
                "reason<shape<>>",
            ]
        );
    }

    #[test]
    fn a_note_a_price_sources_reason_and_a_company_listed_apart_are_each_filled_whole() {
        let noted: Vec<String> = notes()
            .iter()
            .map(|noted| whole_said(metrics::note_said(noted, &planted)))
            .collect();
        assert_eq!(
            noted,
            [
                "note<shape<a concept | from 2024-01-01 to 2024-12-31>>",
                "note<shape<a concept | at 2024-12-31>>",
            ]
        );

        let source: Vec<String> = price_reasons()
            .iter()
            .map(|reason| whole_said(reasons::price_reason_said(reason, &planted)))
            .collect();
        assert_eq!(
            source,
            [
                "source<>",
                "source<>",
                "source<an invented allowance>",
                "source<500>",
                "source<an invented failure>",
                "source<an invented answer>",
                "source<>",
                "source<2025-01-02>",
            ]
        );
        for unstated in unstated() {
            assert_eq!(
                whole_said(reasons::unstated_said(unstated, &planted)),
                "unstated"
            );
        }

        let apart: Vec<String> = apart()
            .iter()
            .map(|why| whole_said(rank::said(why, &planted)))
            .collect();
        assert_eq!(
            apart,
            [
                "apart<>",
                "apart<2023-12-31>",
                "apart<a metric | struck<>>",
                "apart<a metric | struck<>>",
                "apart<a metric | struck<2024-12-31>>",
                "apart<a metric | struck<a range>>",
                "apart<a metric | struck<an invented figure>>",
                "apart<a metric | struck<2025-06-30>>",
                "apart<a metric | struck<>>",
            ]
        );
    }

    #[test]
    fn a_refusal_is_handed_back_with_every_thing_it_carries_filled_into_its_place() {
        let said: Vec<String> = refusals()
            .iter()
            .map(|refusal| whole_said(rank::refusal_said(refusal, &planted)))
            .collect();
        assert_eq!(
            said,
            [
                "refused<an invented day>",
                "refused<another invented day>",
                "refused<>",
                "refused<an invented name>",
                "refused<a metric>",
                "refused<a metric | use<a range>>",
                "refused<a metric | use<>>",
                "refused<a metric | use<>>",
                "refused<a metric | use<>>",
                "refused<a metric | -1.50>",
                "refused<a metric>",
                "refused<a metric | 1e2>",
                "refused<a metric>",
                "refused<a metric>",
                "refused<0000000003>",
                "refused<0000000003 | 2024-12-31>",
                "refused<0000000003 | 2024-01-01 | 2024-12-31>",
                "refused<a metric; a metric>",
            ]
        );
    }

    /// Whether a sentence handed back for one reason is whole: not yet
    /// written, or words with no place left in them.
    fn whole_or_not_yet_written(words: &Words) -> bool {
        match words {
            Words::NotYetWritten => true,
            Words::Written(runs) => {
                shown_to_a_reader(words) && !runs.iter().any(|run| matches!(run, Run::Place(_)))
            }
        }
    }

    #[test]
    fn every_sentence_analyze_holds_is_handed_back_whole_or_as_not_yet_written() {
        let handed_back: Vec<Result<Words, Unheld>> = every_reason()
            .iter()
            .map(|names| whole(reasons::said(names, &kept)))
            .chain(
                notes()
                    .iter()
                    .map(|noted| whole(metrics::note_said(noted, &kept))),
            )
            .chain(
                price_reasons()
                    .iter()
                    .map(|reason| Ok(super::price_reason_said(reason))),
            )
            .chain(
                unstated()
                    .into_iter()
                    .map(|unstated| Ok(super::unstated_said(unstated))),
            )
            .chain(series().iter().filter_map(super::undrawn_said).map(Ok))
            .chain(apart().iter().map(super::apart_said))
            .chain(refusals().iter().map(super::refusal_said))
            .collect();
        for words in handed_back {
            let words = words.expect("the catalogue holds every name the cases carry");
            assert!(whole_or_not_yet_written(&words), "{words:?}");
        }

        assert!(!whole_or_not_yet_written(&Words::Written(vec![
            Run::Said("invented, on ".into()),
            Run::Place(Place::Date),
        ])));
        assert!(!whole_or_not_yet_written(&Words::Written(vec![Run::Said(
            "".into()
        )])));
    }

    #[test]
    fn a_sentence_not_yet_written_is_handed_back_as_that_and_never_as_a_blank() {
        let unwritten = |of: Of<'_>| match of {
            Of::Metric(_) | Of::Condition(_) | Of::Rule(_) => planted(of),
            _ => Ok(Part::NotYetWritten),
        };
        for names in every_reason() {
            assert_eq!(
                reasons::said(&names, &unwritten),
                Ok(Words::NotYetWritten),
                "{names:?}"
            );
        }
        for noted in notes() {
            assert_eq!(
                metrics::note_said(&noted, &unwritten),
                Ok(Words::NotYetWritten)
            );
        }
        for reason in price_reasons() {
            assert_eq!(
                reasons::price_reason_said(&reason, &unwritten),
                Ok(Words::NotYetWritten)
            );
        }
        for unstated in unstated() {
            assert_eq!(
                reasons::unstated_said(unstated, &unwritten),
                Ok(Words::NotYetWritten)
            );
        }
        for why in apart() {
            assert_eq!(
                rank::said(&why, &unwritten),
                Ok(Words::NotYetWritten),
                "{why:?}"
            );
        }
        for refusal in refusals() {
            assert_eq!(
                rank::refusal_said(&refusal, &unwritten),
                Ok(Words::NotYetWritten),
                "{refusal:?}"
            );
        }
        let second_unnamed = |of: Of<'_>| match of {
            Of::Metric("net_margin") => Ok(Part::NotYetWritten),
            of => planted(of),
        };
        assert_eq!(
            rank::refusal_said(
                refusals().last().expect("a refusal of each case"),
                &second_unnamed
            ),
            Ok(Words::NotYetWritten)
        );

        // One thing a sentence carries not yet written leaves the whole so,
        // whatever else is written.
        let no_concept = |of: Of<'_>| match of {
            Of::Concept(_) => Ok(Part::NotYetWritten),
            of => planted(of),
        };
        assert_eq!(
            reasons::said(&every_reason()[0], &no_concept),
            Ok(Words::NotYetWritten)
        );
        let no_shape = |of: Of<'_>| match of {
            Of::NoPrice(_) => Ok(Part::NotYetWritten),
            of => planted(of),
        };
        assert_eq!(
            reasons::said(&every_reason()[5], &no_shape),
            Ok(Words::NotYetWritten)
        );
    }

    #[test]
    fn a_name_the_catalogue_does_not_hold_has_no_sentence_and_is_said_to_have_none() {
        let declined = Names::Declined {
            condition: "an_invented_condition".into(),
        };
        assert_eq!(
            whole(reasons::said(&declined, &kept)),
            Err(Unheld::Condition)
        );
        let sought = Names::NoPeriod {
            computing_at: over(),
            sought_by: "an_invented_rule".into(),
        };
        assert_eq!(whole(reasons::said(&sought, &kept)), Err(Unheld::Rule));
        let struck = Why::Struck {
            metric: "an_invented_metric".into(),
            struck: Struck::NotHeld,
        };
        assert_eq!(super::apart_said(&struck), Err(Unheld::Metric));
        let unheld = Refusal::Unheld {
            metrics: vec!["gross_margin".into(), "an_invented_metric".into()],
        };
        assert_eq!(super::refusal_said(&unheld), Err(Unheld::Metric));
    }

    #[test]
    fn a_sentence_with_a_place_its_reason_does_not_fill_is_refused() {
        let astray = |of: Of<'_>| match of {
            Of::Reason(_) => Ok(Part::Written(&[
                Piece::Said("invented, on "),
                Piece::Place(Place::Date),
            ])),
            of => planted(of),
        };
        assert_eq!(
            reasons::said(&every_reason()[0], &astray),
            Err(Fault::PlaceNotCarried(Place::Date))
        );
    }
}
