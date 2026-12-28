//! The second entry point, [`rank`]: a screen, or a ranking, over the rows
//! store keeps, which a caller above the stages reads and hands it. It reads
//! nothing else, and nothing outlives the call.
//!
//! A ranking reads each company at two rows. [`read_at`] says which, of one
//! filer's durations, and a caller hands it to store's `Reads::chosen`, so
//! that store reads the cells of those rows alone. [`rank_read`] gives
//! [`rank`]'s answer over what that read answers. Both find the year through
//! the one year test.
//!
//! What a request asks, which row each company is read at, how a score is
//! made and what comes back is
//! `docs/adr/how-a-ranking-scores-and-orders-companies.md`'s, under
//! [`RANKING_VERSION`], and none of that argument is repeated here.
//! Everything handed in is written in `analyze-store` v6's terms: figures in
//! its grammar, metric names, its reason names, its note names, periods and
//! premises. A figure's notes are handed on with it and decide nothing:
//! `docs/adr/what-a-reader-is-told-where-a-filers-own-tags-disagree.md`.
//!
//! What a reader is told of a score, of a share and of each reason a company
//! is listed apart stands here too, beside the type it is of. Why is
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s. Nothing a
//! ranking is made from reads a word.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::num::NonZeroU32;

use vfi_contracts::analyze_store::{Names, Premises};
use vfi_contracts::canonical_concepts::Period;

use crate::arithmetic::Number;
use crate::catalogue;
use crate::constants::altman::ALTMAN_ZONE_OF_IGNORANCE_LOWER_BOUND;
use crate::constants::ranking::RANKING_VERSION;
use crate::date::Date;
use crate::metrics;
use crate::words::{
    Entries, Fault, Filling, HELD, Of, Part, Parts, Place, Sentence, Words, carried_in, said_in,
    told,
};
use read::Reading;

mod read;
mod score;
mod table;

pub use table::{Range, Use, table};

pub(crate) const VERSION: NonZeroU32 =
    NonZeroU32::new(RANKING_VERSION).expect("the ranking version is a positive integer");

/// What a caller read from store and hands [`rank`] or [`rank_read`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stored {
    /// The filers store holds, each once. One held under premises other than
    /// the request's is not read.
    pub filers: Vec<Filer>,
    /// Every duration each filer holds, since a year is found among them all,
    /// and the instants it holds, or the one its year read ends at. Each
    /// filer and period once.
    ///
    /// The cells are of the metrics the request names. [`rank`] is handed
    /// those of every row. [`rank_read`] is handed those of the rows
    /// [`read_at`] names, and any other row with none.
    pub rows: Vec<Row>,
}

/// What store holds for one filer, short of its rows.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Filer {
    /// The ten digits.
    pub cik: Box<str>,
    /// The time store says the filer was written, as the writer stated it.
    pub written: Box<str>,
    pub premises: Premises,
    /// The date prices were asked at, or none where none were asked.
    pub valuation_date: Option<Box<str>>,
}

/// One filer at one period.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Row {
    pub cik: Box<str>,
    pub period: Period,
    /// A metric with no cell here is not held at this row.
    pub cells: Vec<Cell>,
}

/// A row's cell for one metric.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cell {
    pub metric: Box<str>,
    pub found: Found,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Found {
    /// The figure's characters, as analyze wrote them, and its notes: each
    /// note's name, and the name and shape joined by `.`, as store keeps
    /// them. No note is read: the answer hands each on beside its figure.
    Value {
        figure: Box<str>,
        notes: Vec<Box<str>>,
    },
    /// Each reason's name, and for a reason with a shape of its own the name
    /// and shape joined by `.`, as store keeps them.
    Absent { reasons: Vec<Box<str>> },
    /// The hand-over that wrote the row did not compute the metric.
    NotHeld,
}

/// A screen alone, or a ranking.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    /// The date the answer is made at, as RFC 3339 `full-date`.
    pub as_of: Box<str>,
    /// The one method version and set of settings read. A filer held under
    /// any other is not read.
    pub premises: Premises,
    /// Every condition must hold at the row a company is read at.
    pub screen: Vec<Condition>,
    /// None for a screen alone.
    pub ranking: Option<Ranking>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ranking {
    /// One or more, each metric once.
    pub criteria: Vec<Criterion>,
    /// The one date a price criterion is read at, as RFC 3339 `full-date`.
    pub valuation_date: Option<Box<str>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Criterion {
    pub metric: Box<str>,
    pub better: Better,
    /// A decimal above zero, read as a setting's rate is read.
    pub weight: Box<str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Better {
    Higher,
    Lower,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Condition {
    /// A figure within the bounds given. A bound not given is open. A bound
    /// never matches an absence, on either side.
    Within {
        metric: Box<str>,
        lower: Option<Bound>,
        upper: Option<Bound>,
    },
    /// The metric absent, and where `reason` is given, absent for it among
    /// others.
    Absent {
        metric: Box<str>,
        reason: Option<ReasonName>,
    },
    NotHeld {
        metric: Box<str>,
    },
}

impl Condition {
    pub fn metric(&self) -> &str {
        match self {
            Condition::Within { metric, .. }
            | Condition::Absent { metric, .. }
            | Condition::NotHeld { metric } => metric,
        }
    }
}

/// One end of a range, as a figure in the grammar.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Bound {
    pub figure: Box<str>,
    pub inclusive: bool,
}

impl Bound {
    /// Altman's advocated cut-off, as a bound on either side.
    pub fn altman_zone_of_ignorance_lower_bound(inclusive: bool) -> Bound {
        Bound {
            figure: ALTMAN_ZONE_OF_IGNORANCE_LOWER_BOUND.into(),
            inclusive,
        }
    }
}

/// The seven reasons of `analyze-store` v6, by name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReasonName {
    InputNotApplicable,
    InputUnknown,
    NoPeriod,
    NoPrice,
    BasisUnproven,
    Declined,
    CurrencyUnproven,
}

impl ReasonName {
    /// The reason `names` is.
    pub fn of(names: &Names) -> ReasonName {
        match names {
            Names::InputNotApplicable { .. } => ReasonName::InputNotApplicable,
            Names::InputUnknown { .. } => ReasonName::InputUnknown,
            Names::NoPeriod { .. } => ReasonName::NoPeriod,
            Names::NoPrice { .. } => ReasonName::NoPrice,
            Names::BasisUnproven { .. } => ReasonName::BasisUnproven,
            Names::Declined { .. } => ReasonName::Declined,
            Names::CurrencyUnproven { .. } => ReasonName::CurrencyUnproven,
        }
    }

    /// The name, as `contracts/analyze-store/v6.toml` spells it.
    pub fn name(self) -> &'static str {
        match self {
            ReasonName::InputNotApplicable => "input_not_applicable",
            ReasonName::InputUnknown => "input_unknown",
            ReasonName::NoPeriod => "no_period",
            ReasonName::NoPrice => "no_price",
            ReasonName::BasisUnproven => "basis_unproven",
            ReasonName::Declined => "declined",
            ReasonName::CurrencyUnproven => "currency_unproven",
        }
    }
}

/// Why nothing was ranked. Each names its cause.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Refusal {
    AsOfNotADate {
        as_of: Box<str>,
    },
    ValuationDateNotADate {
        valuation_date: Box<str>,
    },
    NoCriterion,
    NotInCatalogue {
        metric: Box<str>,
    },
    /// The table does not place the metric.
    NotInTable {
        metric: Box<str>,
    },
    /// The table does not let a screen, or a ranking, use the metric.
    NotUsable {
        metric: Box<str>,
        held: Use,
    },
    WeightNotAboveZero {
        metric: Box<str>,
        weight: Box<str>,
    },
    MetricTwice {
        metric: Box<str>,
    },
    BoundNotAFigure {
        metric: Box<str>,
        bound: Box<str>,
    },
    LowerAboveUpper {
        metric: Box<str>,
    },
    /// A price criterion in a ranking that names no valuation date.
    NoValuationDate {
        metric: Box<str>,
    },
    FilerTwice {
        cik: Box<str>,
    },
    RowTwice {
        cik: Box<str>,
        period: Period,
    },
    /// Each metric the request names that no stored row holds, each once, in
    /// byte order.
    Unheld {
        metrics: Vec<Box<str>>,
    },
}

impl fmt::Display for Refusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::AsOfNotADate { as_of } => {
                write!(out, "the as-of date {as_of} is no full-date")
            }
            Refusal::ValuationDateNotADate { valuation_date } => {
                write!(out, "the valuation date {valuation_date} is no full-date")
            }
            Refusal::NoCriterion => write!(out, "a ranking names no criterion"),
            Refusal::NotInCatalogue { metric } => {
                write!(out, "{metric} is no metric of analyze's catalogue")
            }
            Refusal::NotInTable { metric } => {
                write!(out, "the ranking's table does not place {metric}")
            }
            Refusal::NotUsable { metric, held } => {
                write!(
                    out,
                    "the ranking's table does not let {metric} be used so: {held:?}"
                )
            }
            Refusal::WeightNotAboveZero { metric, weight } => {
                write!(
                    out,
                    "the weight {weight} on {metric} is no decimal above zero"
                )
            }
            Refusal::MetricTwice { metric } => write!(out, "{metric} is a criterion twice"),
            Refusal::BoundNotAFigure { metric, bound } => {
                write!(out, "the bound {bound} on {metric} is no figure")
            }
            Refusal::LowerAboveUpper { metric } => {
                write!(out, "the lower bound on {metric} is above the upper")
            }
            Refusal::NoValuationDate { metric } => {
                write!(
                    out,
                    "{metric} reads a price, and the ranking names no valuation date"
                )
            }
            Refusal::FilerTwice { cik } => write!(out, "filer {cik} is handed twice"),
            Refusal::RowTwice { cik, period } => {
                write!(out, "filer {cik} is handed twice at {period:?}")
            }
            Refusal::Unheld { metrics } => {
                write!(out, "no stored row holds {}", metrics.join(", "))
            }
        }
    }
}

impl std::error::Error for Refusal {}

/// What a screen or a ranking comes to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Answer {
    pub order: Order,
    /// Each in CIK order, with every reason it was not scored.
    pub apart: Vec<Apart>,
    /// Each in CIK order, with the first condition it failed.
    pub screened_out: Vec<ScreenedOut>,
    pub made: Made,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Order {
    /// A screen alone: the passing companies, in CIK order.
    Passing(Vec<Company>),
    /// Every company scored, by place, and within a place in CIK order. Empty
    /// where none was.
    Scored(Vec<Scored>),
    /// The one company that would be scored: with no other, no share is
    /// defined, and it is unscored.
    Only(Only),
}

/// A company as it was read: at its latest year.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Company {
    pub cik: Box<str>,
    /// The latest year, a duration.
    pub year: Period,
    /// Each duration a year long, ending after the year read and on or
    /// before the as-of date, that the year test refused because another
    /// overlaps it; in byte order of its start and end.
    pub passed_over: Vec<Period>,
}

impl Company {
    pub fn year_end(&self) -> &str {
        match &self.year {
            Period::Duration { end, .. } => end,
            Period::Instant { at } => at,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Scored {
    /// One more than the number of companies scoring higher.
    pub place: usize,
    pub company: Company,
    /// The weighted mean of the shares, a fraction of one, as analyze writes
    /// a figure.
    pub score: Box<str>,
    /// One per criterion, in the request's order.
    pub criteria: Vec<Placed>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Placed {
    pub metric: Box<str>,
    /// As stored.
    pub figure: Box<str>,
    /// The figure's notes, as stored. They move no share.
    pub notes: Vec<Box<str>>,
    /// The share of the other companies scored this one beats, a tie
    /// counting half, as analyze writes a figure.
    pub share: Box<str>,
}

/// What a reader is told of [`Scored::score`].
const SCORE: Parts = Parts {
    plain_name: Part::NotYetWritten,
    measures: Part::NotYetWritten,
    high: Part::NotYetWritten,
    low: Part::NotYetWritten,
    misleads: Part::NotYetWritten,
    source: Part::NotYetWritten,
};

/// What a reader is told of [`Placed::share`].
const SHARE: Parts = Parts {
    plain_name: Part::NotYetWritten,
    measures: Part::NotYetWritten,
    high: Part::NotYetWritten,
    low: Part::NotYetWritten,
    misleads: Part::NotYetWritten,
    source: Part::NotYetWritten,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Only {
    pub company: Company,
    /// One per criterion, in the request's order.
    pub figures: Vec<Unplaced>,
}

/// A criterion's figure at the one company, which has no share.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unplaced {
    pub metric: Box<str>,
    /// As stored.
    pub figure: Box<str>,
    /// The figure's notes, as stored.
    pub notes: Vec<Box<str>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Apart {
    pub cik: Box<str>,
    /// None where no year was found.
    pub read: Option<Company>,
    pub reasons: Vec<Why>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Why {
    /// No duration of the filer's is a year ending on or before the as-of
    /// date.
    NoYear { passed_over: Vec<Period> },
    /// The latest year ends before the first day of the calendar year the
    /// as-of date allows.
    OutOfDate { year_end: Box<str> },
    /// A condition or a criterion on `metric` has no figure that can be
    /// placed at the company's row.
    Struck { metric: Box<str>, struck: Struck },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Struck {
    Absent {
        reasons: Vec<Box<str>>,
    },
    NotHeld,
    /// A metric stated at an instant, with no row at the instant the year
    /// ends at.
    NoInstant {
        at: Box<str>,
    },
    /// Reads the wrong way.
    OutsideRange {
        range: Range,
    },
    NotAFigure {
        figure: Box<str>,
    },
    /// A price criterion, at a filer priced at another valuation date, or
    /// never priced.
    OtherValuationDate {
        valuation_date: Option<Box<str>>,
    },
}

/// What a reader is told of [`Why::NoYear`]. The durations passed over are
/// a list, which no sentence has a place for.
const NO_YEAR: Sentence = Sentence {
    name: "no_year",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const OUT_OF_DATE: Sentence = Sentence {
    name: "out_of_date",
    carries: &[Place::YearEnd],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const STRUCK: Sentence = Sentence {
    name: "struck",
    carries: &[Place::Metric, Place::Struck],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

/// What a reader is told of [`Struck::Absent`]. The absence's reasons are
/// handed on by name alone, and each has its own sentence where the metric's
/// outcome is shown.
const ABSENT: Sentence = Sentence {
    name: "absent",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const NOT_HELD: Sentence = Sentence {
    name: "not_held",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const NO_INSTANT: Sentence = Sentence {
    name: "no_instant",
    carries: &[Place::At],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const OUTSIDE_RANGE: Sentence = Sentence {
    name: "outside_range",
    carries: &[Place::Range],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const NOT_A_FIGURE: Sentence = Sentence {
    name: "not_a_figure",
    carries: &[Place::Figure],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

/// What a reader is told of [`Struck::OtherValuationDate`] at a filer priced
/// at another valuation date.
const OTHER_VALUATION_DATE: Sentence = Sentence {
    name: "other_valuation_date",
    carries: &[Place::ValuationDate],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

/// What a reader is told of [`Struck::OtherValuationDate`] at a filer never
/// priced, which carries no date.
const NEVER_PRICED: Sentence = Sentence {
    name: "never_priced",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

/// Every reason a company is listed apart, each once, with the ways a
/// metric's figure cannot be placed under the one that names a metric.
const APART: &[(&Sentence, &[&Sentence])] = &[
    (&NO_YEAR, &[]),
    (&OUT_OF_DATE, &[]),
    (
        &STRUCK,
        &[
            &ABSENT,
            &NOT_HELD,
            &NO_INSTANT,
            &OUTSIDE_RANGE,
            &NOT_A_FIGURE,
            &OTHER_VALUATION_DATE,
            &NEVER_PRICED,
        ],
    ),
];

pub(crate) fn why(why: &Why) -> &'static Sentence {
    match why {
        Why::NoYear { .. } => &NO_YEAR,
        Why::OutOfDate { .. } => &OUT_OF_DATE,
        Why::Struck { .. } => &STRUCK,
    }
}

pub(crate) fn struck(struck: &Struck) -> &'static Sentence {
    match struck {
        Struck::Absent { .. } => &ABSENT,
        Struck::NotHeld => &NOT_HELD,
        Struck::NoInstant { .. } => &NO_INSTANT,
        Struck::OutsideRange { .. } => &OUTSIDE_RANGE,
        Struck::NotAFigure { .. } => &NOT_A_FIGURE,
        Struck::OtherValuationDate {
            valuation_date: Some(_),
        } => &OTHER_VALUATION_DATE,
        Struck::OtherValuationDate {
            valuation_date: None,
        } => &NEVER_PRICED,
    }
}

/// What a reader is told by `why`, whole: each thing it carries filled into
/// its sentence, from the words `kept` gives.
pub(crate) fn said(why: &Why, kept: Entries<'_>) -> Result<Words, Fault> {
    let carried = match why {
        Why::NoYear { .. } => Vec::new(),
        Why::OutOfDate { year_end } => vec![carried_in(Place::YearEnd, year_end)],
        Why::Struck { metric, struck } => vec![
            said_in(Place::Metric, Of::Metric(metric), kept)?,
            (Place::Struck, Filling::Words(struck_said(struck, kept)?)),
        ],
    };
    told(Of::Why(why), &carried, kept)
}

fn struck_said(struck: &Struck, kept: Entries<'_>) -> Result<Words, Fault> {
    let carried = match struck {
        Struck::Absent { .. }
        | Struck::NotHeld
        | Struck::OtherValuationDate {
            valuation_date: None,
        } => Vec::new(),
        Struck::NoInstant { at } => vec![carried_in(Place::At, at)],
        Struck::OutsideRange { range } => vec![said_in(Place::Range, Of::Range(*range), kept)?],
        Struck::NotAFigure { figure } => vec![carried_in(Place::Figure, figure)],
        Struck::OtherValuationDate {
            valuation_date: Some(valuation_date),
        } => vec![carried_in(Place::ValuationDate, valuation_date)],
    };
    told(Of::Struck(struck), &carried, kept)
}

/// What the catalogue states of a ranking.
pub(crate) fn told_of_a_ranking() -> catalogue::Ranking {
    catalogue::Ranking {
        score: catalogue::Explained::of(SCORE).expect(HELD),
        share: catalogue::Explained::of(SHARE).expect(HELD),
        apart: APART
            .iter()
            .map(|(why, struck)| catalogue::Shaped::of(why, struck).expect(HELD))
            .collect(),
        ranges: Range::ALL
            .iter()
            .map(|range| catalogue::Told::of(range.told()).expect(HELD))
            .collect(),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScreenedOut {
    pub company: Company,
    pub failed: Condition,
}

/// The premises of the answer, so that it can be made again while every
/// filer's written time is unchanged.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Made {
    /// With its as-of date and the premises read.
    pub request: Request,
    pub ranking_version: NonZeroU32,
    /// How many companies the order holds: those scored, the only one, or
    /// those passing a screen alone.
    pub scored: usize,
    /// Every company in the answer, in CIK order, with the time store says
    /// its filer was written.
    pub written: Vec<(Box<str>, Box<str>)>,
}

/// The answer to `request` over `stored`, or the refusal that stops it. A
/// metric the request names is held where a row handed holds it.
pub fn rank(stored: &Stored, request: &Request) -> Result<Answer, Refusal> {
    ranked(stored, request, |metric| {
        stored.rows.iter().any(|row| {
            row.cells
                .iter()
                .any(|cell| *cell.metric == *metric && cell.found != Found::NotHeld)
        })
    })
}

/// The periods a ranking as of `as_of` reads a filer at, of the `durations`
/// that filer holds: its latest year, as [`rank`] finds it among the same
/// durations in the same order, and the instant that year ends at. None where
/// the filer has no such year, and none where `as_of` is no full-date, which
/// a ranking refuses.
pub fn read_at(durations: &[Period], as_of: &str) -> Vec<Period> {
    Date::read(as_of).map_or_else(Vec::new, |as_of| read::read_at(durations, as_of))
}

/// [`rank`]'s answer to `request`, or its refusal, over a `stored` whose
/// cells are those of the rows [`read_at`] names alone. `unheld` is each
/// metric the request names that store says no row of these filers holds, at
/// any period: a metric held only at rows a ranking does not read is held.
pub fn rank_read(
    stored: &Stored,
    unheld: &[Box<str>],
    request: &Request,
) -> Result<Answer, Refusal> {
    ranked(stored, request, |metric| {
        !unheld.iter().any(|named| **named == *metric)
    })
}

/// The answer to `request` over `stored`, where `holds` says whether a
/// stored row holds a metric the request names.
fn ranked(
    stored: &Stored,
    request: &Request,
    holds: impl Fn(&str) -> bool,
) -> Result<Answer, Refusal> {
    let asked = Asked::of(request)?;
    let filers = held(stored, &request.premises)?;
    let unheld: Vec<Box<str>> = asked
        .metrics()
        .into_iter()
        .filter(|metric| !holds(metric))
        .map(Box::from)
        .collect();
    if !unheld.is_empty() {
        return Err(Refusal::Unheld { metrics: unheld });
    }

    let outcomes: Vec<(&Filer, Outcome)> = filers
        .into_values()
        .map(|(filer, rows)| (filer, outcome(filer, &rows, &asked)))
        .collect();

    let written = outcomes
        .iter()
        .map(|(filer, _)| (filer.cik.clone(), filer.written.clone()))
        .collect();
    let (mut kept, mut apart, mut screened_out) = (Vec::new(), Vec::new(), Vec::new());
    for (_, outcome) in outcomes {
        match outcome {
            Outcome::Kept(company) => kept.push(company),
            Outcome::Apart(company) => apart.push(company),
            Outcome::ScreenedOut(company) => screened_out.push(company),
        }
    }

    let scored = kept.len();
    let order = match &asked.criteria {
        None => Order::Passing(kept.into_iter().map(|(company, _)| company).collect()),
        Some(criteria) => score::order(criteria, kept),
    };
    Ok(Answer {
        order,
        apart,
        screened_out,
        made: Made {
            request: request.clone(),
            ranking_version: VERSION,
            scored,
            written,
        },
    })
}

/// A request read and checked: every date a day, every metric in the
/// catalogue and the table, every bound and weight a number.
struct Asked<'q> {
    as_of: Date,
    screen: Vec<Test<'q>>,
    criteria: Option<Vec<Weighed<'q>>>,
    valuation_date: Option<&'q str>,
}

struct Test<'q> {
    condition: &'q Condition,
    instant: bool,
    kind: Kind,
}

enum Kind {
    Within {
        lower: Option<(Number, bool)>,
        upper: Option<(Number, bool)>,
        range: Range,
    },
    Absent(Option<ReasonName>),
    NotHeld,
}

/// A criterion read and checked.
struct Weighed<'q> {
    metric: &'q str,
    instant: bool,
    better: Better,
    weight: Number,
    range: Range,
    priced: bool,
}

impl<'q> Asked<'q> {
    fn of(request: &'q Request) -> Result<Asked<'q>, Refusal> {
        let as_of = Date::read(&request.as_of).ok_or_else(|| Refusal::AsOfNotADate {
            as_of: request.as_of.clone(),
        })?;
        let valuation_date = match &request.ranking {
            Some(Ranking {
                valuation_date: Some(date),
                ..
            }) => {
                Date::read(date).ok_or_else(|| Refusal::ValuationDateNotADate {
                    valuation_date: date.clone(),
                })?;
                Some(&**date)
            }
            _ => None,
        };
        let criteria = match &request.ranking {
            None => None,
            Some(ranking) if ranking.criteria.is_empty() => return Err(Refusal::NoCriterion),
            Some(ranking) => Some(
                ranking
                    .criteria
                    .iter()
                    .enumerate()
                    .map(|(at, criterion)| {
                        weighed(criterion, &ranking.criteria[..at], valuation_date)
                    })
                    .collect::<Result<_, _>>()?,
            ),
        };
        let screen = request.screen.iter().map(test).collect::<Result<_, _>>()?;
        Ok(Asked {
            as_of,
            screen,
            criteria,
            valuation_date,
        })
    }

    /// Every metric the request names, each once, in byte order.
    fn metrics(&self) -> BTreeSet<&'q str> {
        self.screen
            .iter()
            .map(|test| test.condition.metric())
            .chain(
                self.criteria
                    .iter()
                    .flatten()
                    .map(|criterion| criterion.metric),
            )
            .collect()
    }
}

/// What the table says of `metric`, and whether it is stated at an instant,
/// or refused where the catalogue holds no such metric.
fn catalogued(metric: &str) -> Result<(Use, bool), Refusal> {
    let not_in_catalogue = || Refusal::NotInCatalogue {
        metric: metric.into(),
    };
    let instant = metrics::at_an_instant(metric).ok_or_else(not_in_catalogue)?;
    let held = table::use_of(metric).ok_or_else(|| Refusal::NotInTable {
        metric: metric.into(),
    })?;
    Ok((held, instant))
}

fn test(condition: &Condition) -> Result<Test<'_>, Refusal> {
    let metric = condition.metric();
    let (held, instant) = catalogued(metric)?;
    if !held.screened() {
        return Err(Refusal::NotUsable {
            metric: metric.into(),
            held,
        });
    }
    let kind = match condition {
        Condition::Within { lower, upper, .. } => {
            let bound = |bound: &Option<Bound>| {
                bound
                    .as_ref()
                    .map(|bound| {
                        Number::read(&bound.figure)
                            .map(|figure| (figure, bound.inclusive))
                            .ok_or_else(|| Refusal::BoundNotAFigure {
                                metric: metric.into(),
                                bound: bound.figure.clone(),
                            })
                    })
                    .transpose()
            };
            let (lower, upper) = (bound(lower)?, bound(upper)?);
            if let (Some((lower, _)), Some((upper, _))) = (&lower, &upper)
                && lower > upper
            {
                return Err(Refusal::LowerAboveUpper {
                    metric: metric.into(),
                });
            }
            Kind::Within {
                lower,
                upper,
                range: held.range(),
            }
        }
        Condition::Absent { reason, .. } => Kind::Absent(*reason),
        Condition::NotHeld { .. } => Kind::NotHeld,
    };
    Ok(Test {
        condition,
        instant,
        kind,
    })
}

fn weighed<'q>(
    criterion: &'q Criterion,
    earlier: &[Criterion],
    valuation_date: Option<&str>,
) -> Result<Weighed<'q>, Refusal> {
    let metric = &*criterion.metric;
    let (held, instant) = catalogued(metric)?;
    let range = held.ranked().ok_or(Refusal::NotUsable {
        metric: metric.into(),
        held,
    })?;
    let weight = Number::read(&criterion.weight)
        .filter(|weight| weight.within_significant_digits() && weight > &Number::zero())
        .ok_or_else(|| Refusal::WeightNotAboveZero {
            metric: metric.into(),
            weight: criterion.weight.clone(),
        })?;
    if earlier.iter().any(|other| *other.metric == *metric) {
        return Err(Refusal::MetricTwice {
            metric: metric.into(),
        });
    }
    let priced = held == Use::Priced;
    if priced && valuation_date.is_none() {
        return Err(Refusal::NoValuationDate {
            metric: metric.into(),
        });
    }
    Ok(Weighed {
        metric,
        instant,
        better: criterion.better,
        weight,
        range,
        priced,
    })
}

/// Every filer held under `premises`, in CIK order, with its rows; or refused
/// where a filer, or a filer at a period, is handed twice.
fn held<'s>(
    stored: &'s Stored,
    premises: &Premises,
) -> Result<BTreeMap<&'s str, (&'s Filer, Vec<&'s Row>)>, Refusal> {
    let mut filers: BTreeMap<&str, &Filer> = BTreeMap::new();
    for filer in &stored.filers {
        if filers.insert(&filer.cik, filer).is_some() {
            return Err(Refusal::FilerTwice {
                cik: filer.cik.clone(),
            });
        }
    }
    let mut rows: BTreeMap<&str, Vec<&Row>> = BTreeMap::new();
    for row in &stored.rows {
        let of_filer = rows.entry(&row.cik).or_default();
        if of_filer.iter().any(|seen| seen.period == row.period) {
            return Err(Refusal::RowTwice {
                cik: row.cik.clone(),
                period: row.period.clone(),
            });
        }
        of_filer.push(row);
    }
    Ok(filers
        .into_iter()
        .filter(|(_, filer)| same(&filer.premises, premises))
        .map(|(cik, filer)| (cik, (filer, rows.remove(cik).unwrap_or_default())))
        .collect())
}

/// One method version and one set of settings, the settings in any order.
fn same(one: &Premises, other: &Premises) -> bool {
    one.method_version() == other.method_version()
        && one.settings().len() == other.settings().len()
        && one
            .settings()
            .iter()
            .all(|setting| other.settings().contains(setting))
}

/// A company passing the screen and placed on every criterion, with each
/// criterion's figure.
type Kept = (Company, Vec<Figure>);

/// A criterion's figure at a company: as a number placed higher the better
/// it is, and as stored, with its notes as stored.
struct Figure {
    placed: Number,
    stored: Box<str>,
    notes: Vec<Box<str>>,
}

enum Outcome {
    Kept(Kept),
    Apart(Apart),
    ScreenedOut(ScreenedOut),
}

/// What `filer`, at `rows`, comes to under `asked`.
fn outcome(filer: &Filer, rows: &[&Row], asked: &Asked) -> Outcome {
    let reading = match Reading::latest(rows, asked.as_of) {
        Ok(reading) => reading,
        Err(passed_over) => {
            return Outcome::Apart(Apart {
                cik: filer.cik.clone(),
                read: None,
                reasons: vec![Why::NoYear { passed_over }],
            });
        }
    };
    let company = reading.company(&filer.cik);

    let mut unread = Vec::new();
    for test in &asked.screen {
        match holds(test, &reading) {
            Ok(true) => {}
            Ok(false) => {
                return Outcome::ScreenedOut(ScreenedOut {
                    company,
                    failed: test.condition.clone(),
                });
            }
            Err(struck) => unread.push(Why::Struck {
                metric: test.condition.metric().into(),
                struck,
            }),
        }
    }

    let out_of_date = reading.out_of_date(asked.as_of).then(|| Why::OutOfDate {
        year_end: company.year_end().into(),
    });
    let placed: Vec<Result<Figure, Why>> = asked
        .criteria
        .iter()
        .flatten()
        .map(|criterion| {
            place(criterion, filer, &reading, asked.valuation_date).map_err(|struck| Why::Struck {
                metric: criterion.metric.into(),
                struck,
            })
        })
        .collect();
    let reasons: Vec<Why> = out_of_date
        .into_iter()
        .chain(unread)
        .chain(
            placed
                .iter()
                .filter_map(|placed| placed.as_ref().err().cloned()),
        )
        .collect();
    if reasons.is_empty() {
        Outcome::Kept((company, placed.into_iter().flatten().collect()))
    } else {
        Outcome::Apart(Apart {
            cik: filer.cik.clone(),
            read: Some(company),
            reasons,
        })
    }
}

/// Whether `test` holds at `reading`, or why it cannot be read there.
fn holds(test: &Test, reading: &Reading) -> Result<bool, Struck> {
    let found = reading.found(test.condition.metric(), test.instant)?;
    Ok(match (&test.kind, found) {
        (
            Kind::Within {
                lower,
                upper,
                range,
            },
            Found::Value { figure, .. },
        ) => {
            let figure = in_range(figure, *range)?;
            let above = |(bound, inclusive): &(Number, bool)| {
                if *inclusive {
                    figure >= *bound
                } else {
                    figure > *bound
                }
            };
            let below = |(bound, inclusive): &(Number, bool)| {
                if *inclusive {
                    figure <= *bound
                } else {
                    figure < *bound
                }
            };
            lower.as_ref().is_none_or(above) && upper.as_ref().is_none_or(below)
        }
        (Kind::Absent(reason), Found::Absent { reasons }) => {
            reason.is_none_or(|reason| reasons.iter().any(|named| **named == *reason.name()))
        }
        (Kind::NotHeld, Found::NotHeld) => true,
        _ => false,
    })
}

/// `criterion`'s figure at `reading` as a number placed as it says, and as
/// stored with its notes; or why it has none that can be placed.
fn place(
    criterion: &Weighed,
    filer: &Filer,
    reading: &Reading,
    valuation_date: Option<&str>,
) -> Result<Figure, Struck> {
    if criterion.priced && filer.valuation_date.as_deref() != valuation_date {
        return Err(Struck::OtherValuationDate {
            valuation_date: filer.valuation_date.clone(),
        });
    }
    match reading.found(criterion.metric, criterion.instant)? {
        Found::Value { figure, notes } => {
            let number = in_range(figure, criterion.range)?;
            let placed = match criterion.better {
                Better::Higher => number,
                Better::Lower => number.negated(),
            };
            Ok(Figure {
                placed,
                stored: figure.clone(),
                notes: notes.clone(),
            })
        }
        Found::Absent { reasons } => Err(Struck::Absent {
            reasons: reasons.clone(),
        }),
        Found::NotHeld => Err(Struck::NotHeld),
    }
}

/// The number `figure` states, where it is in `range`.
fn in_range(figure: &str, range: Range) -> Result<Number, Struck> {
    let number = Number::read(figure).ok_or_else(|| Struck::NotAFigure {
        figure: figure.into(),
    })?;
    if range.holds(&number) {
        Ok(number)
    } else {
        Err(Struck::OutsideRange { range })
    }
}
