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
//! What a reader is told of a score, of a share, of each reason a company is
//! listed apart and of each reason a request is refused stands here too,
//! beside the type it is of. Why is
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s. Nothing a
//! ranking is made from reads a word.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::num::NonZeroU32;

use vfi_contracts::analyze_store::{BasisUnproven, CurrencyUnproven, Names, NoPrice, Premises};
use vfi_contracts::canonical_concepts::{Concept, Period};

use crate::arithmetic::Number;
use crate::catalogue;
use crate::constants::altman::ALTMAN_ZONE_OF_IGNORANCE_LOWER_BOUND;
use crate::constants::calendar::MONTHS;
use crate::constants::figure::SIGNIFICANT_DIGITS;
use crate::constants::ranking::{
    ALIGNMENT_MONTH, QUALITY_MINUS_JUNK_ALIGNMENT_CITED, QUALITY_MINUS_JUNK_RANKS_CITED,
    QUALITY_MINUS_JUNK_SAID, RANKING_VERSION,
};
use crate::date::Date;
use crate::metrics;
use crate::terms::Term;
use crate::words::{
    Entries, Fault, Filling, HELD, Of, Part, Parts, Piece, Place, Sentence, Stated, Words,
    carried_in, metrics_in, said_in, told,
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

impl Better {
    /// Both, each once. A test of the catalogue holds that neither is left
    /// out.
    const ALL: &[Better] = &[Better::Higher, Better::Lower];

    /// The one whose name `name` is, as [`catalogue::better_named`] gives it,
    /// or none where it is the name of neither.
    pub fn named(name: &str) -> Option<Better> {
        Better::ALL
            .iter()
            .copied()
            .find(|better| catalogue::better_named(*better) == name)
    }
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
    /// One condition of each kind on `metric`, in the order the type declares
    /// them, each asking nothing further: no bound, and an absence for any
    /// reason. A test of the catalogue holds that no kind is left out.
    pub fn of_each_kind(metric: &str) -> Vec<Condition> {
        vec![
            Condition::Within {
                metric: metric.into(),
                lower: None,
                upper: None,
            },
            Condition::Absent {
                metric: metric.into(),
                reason: None,
            },
            Condition::NotHeld {
                metric: metric.into(),
            },
        ]
    }

    /// The condition of [`Condition::of_each_kind`] on `metric` whose name
    /// `name` is, as [`catalogue::condition_named`] gives it, or none where
    /// it is the name of no kind.
    pub fn named(name: &str, metric: &str) -> Option<Condition> {
        Condition::of_each_kind(metric)
            .into_iter()
            .find(|condition| catalogue::condition_named(condition) == name)
    }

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
    /// Every reason, each once. A test holds that none is left out.
    const ALL: &[ReasonName] = &[
        ReasonName::InputNotApplicable,
        ReasonName::InputUnknown,
        ReasonName::NoPeriod,
        ReasonName::NoPrice,
        ReasonName::BasisUnproven,
        ReasonName::Declined,
        ReasonName::CurrencyUnproven,
    ];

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

    /// The name the contract states for the reason, as the contracts crate
    /// offers it.
    pub fn name(self) -> &'static str {
        self.bare().published_name()
    }

    /// The contract's reason of this name. The contracts crate names a reason
    /// only with what it carries, and the name reads none of that, so what
    /// this one carries says nothing. It is asked its name and handed to no
    /// one.
    fn bare(self) -> Names {
        let concept = Concept::Revenue;
        let period = Period::Instant { at: Box::default() };
        match self {
            ReasonName::InputNotApplicable => Names::InputNotApplicable { concept, period },
            ReasonName::InputUnknown => Names::InputUnknown { concept, period },
            ReasonName::NoPeriod => Names::NoPeriod {
                computing_at: period,
                sought_by: Box::default(),
            },
            ReasonName::NoPrice => Names::NoPrice {
                no_price: NoPrice::NotAsked {},
            },
            ReasonName::BasisUnproven => Names::BasisUnproven {
                basis_unproven: BasisUnproven::SplitsAbsent {},
            },
            ReasonName::Declined => Names::Declined {
                condition: Box::default(),
            },
            ReasonName::CurrencyUnproven => Names::CurrencyUnproven {
                currency_unproven: CurrencyUnproven::CloseCurrencyUnstated {},
            },
        }
    }

    /// The reason whose name `name` is, as [`ReasonName::name`] gives it,
    /// or none where it is the name of none.
    pub fn named(name: &str) -> Option<ReasonName> {
        ReasonName::ALL
            .iter()
            .copied()
            .find(|reason| reason.name() == name)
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

// What a reader is told of each case of [`Refusal`]. Where a comment names no
// record, no accepted record states the rule the case refuses under, and the
// sentence says only what the case is and carries.

const AS_OF_NOT_A_DATE: Sentence = Sentence {
    name: "as_of_not_a_date",
    carries: &[Place::AsOf],
    // "What a user hands in, and what comes back": "an as-of date outside the
    // grammar".
    said: Part::Written(&[
        Piece::Said("The day the list is made is given as “"),
        Piece::Place(Place::AsOf),
        Piece::Said("”, which the tool cannot read as a date."),
    ]),
    account: Some(Part::Written(&[
        // "Which row each company is read at".
        Piece::Said(
            "Every list has a day it is made, and a company is read at its latest year that \
             ended on or before that day. ",
        ),
        // "The date reading, defined once" of
        // `docs/adr/which-other-period-a-metric-reads.md`, its grammar.
        Piece::Said(
            "The day is read as the year in full, the month and the day of the month, in that order, \
             in digits with a hyphen between them and a zero before a month or a day of one \
             digit. It has to be a day the calendar has.",
        ),
    ])),
};

const VALUATION_DATE_NOT_A_DATE: Sentence = Sentence {
    name: "valuation_date_not_a_date",
    carries: &[Place::ValuationDate],
    said: Part::Written(&[
        Piece::Said("The day for "),
        Piece::Term {
            words: "share prices",
            of: Term::SharePrice,
        },
        Piece::Said(" is given as “"),
        Piece::Place(Place::ValuationDate),
        Piece::Said("”, which the tool cannot read as a date."),
    ]),
    account: None,
};

const NO_CRITERION: Sentence = Sentence {
    name: "no_criterion",
    carries: &[],
    // "What a user hands in, and what comes back": "a ranking with no
    // criterion".
    said: Part::Written(&[Piece::Said(
        "The list is to rank companies, and it names no measure to rank them on.",
    )]),
    // The same section: "one or more **criteria**", and "A screen alone
    // returns the passing companies".
    account: Some(Part::Written(&[Piece::Said(
        "A list that ranks companies ranks them on one measure or more. A list made of \
         conditions alone ranks nothing, and gives the companies that meet every condition.",
    )])),
};

const NOT_IN_CATALOGUE: Sentence = Sentence {
    name: "not_in_catalogue",
    carries: &[Place::MetricTyped],
    // "What a user hands in, and what comes back": "a metric name not in
    // analyze's catalogue".
    said: Part::Written(&[
        Piece::Said("The tool has no measure named “"),
        Piece::Place(Place::MetricTyped),
        Piece::Said("”."),
    ]),
    account: None,
};

const NOT_IN_TABLE: Sentence = Sentence {
    name: "not_in_table",
    carries: &[Place::Metric],
    said: Part::Written(&[
        Piece::Place(Place::Metric),
        Piece::Said(" is a measure the tool has not said how a list may use."),
    ]),
    account: None,
};

const NOT_USABLE: Sentence = Sentence {
    name: "not_usable",
    carries: &[Place::Metric, Place::Use],
    // "What a user hands in, and what comes back": "a metric the table below
    // does not let a ranking or a screen use".
    said: Part::Written(&[
        Piece::Place(Place::Metric),
        Piece::Said(" cannot be used in the way this list asks. "),
        Piece::Place(Place::Use),
    ]),
    // The same section's two lists of what is handed in.
    account: Some(Part::Written(&[Piece::Said(
        "A list can use a measure to rank companies, or in a condition a company has to meet \
         to be on the list. Not every measure can be used in each way.",
    )])),
};

const WEIGHT_NOT_ABOVE_ZERO: Sentence = Sentence {
    name: "weight_not_above_zero",
    carries: &[Place::Metric, Place::Weight],
    // "What a user hands in, and what comes back": "a weight of zero or
    // below, or outside the grammar".
    said: Part::Written(&[
        Piece::Place(Place::Metric),
        Piece::Said(" is given a "),
        Piece::Term {
            words: "weight",
            of: Term::Weight,
        },
        Piece::Said(" of “"),
        Piece::Place(Place::Weight),
        Piece::Said("”, and a weight has to be a number above zero that the tool can read."),
    ]),
    account: Some(Part::Written(&[
        // K, "What a score says".
        Piece::Said("Each measure counts in the score as much as it is "),
        Piece::Term {
            words: "weighted",
            of: Term::Weight,
        },
        Piece::Said(". "),
        // The same line of the section's list, its reasons.
        Piece::Said(
            "At a weight of zero a measure would count for nothing, and a company with no \
             figure for it would still be left out. A weight below zero would say only that \
             lower is better, which is chosen apart from the weight. ",
        ),
        // The section's "a decimal above zero, read as a setting's rate is
        // read", and of that "The number" and "A numeric setting's value" of
        // `docs/adr/how-analyze-computes-and-writes-a-figure.md`.
        Piece::Said(
            "A weight is read in digits, with at most one point, between digits, and no other \
             mark. It has at most ",
        ),
        Piece::Constant(Stated::Count(SIGNIFICANT_DIGITS as usize)),
        Piece::Said(" digits, not counting the zeros it starts or ends with."),
    ])),
};

const METRIC_TWICE: Sentence = Sentence {
    name: "metric_twice",
    carries: &[Place::Metric],
    // "What a user hands in, and what comes back": "the same metric twice
    // among the criteria".
    said: Part::Written(&[
        Piece::Place(Place::Metric),
        Piece::Said(
            " is named more than once as a measure to rank on, and a list can rank on it only \
             once.",
        ),
    ]),
    account: None,
};

const BOUND_NOT_A_FIGURE: Sentence = Sentence {
    name: "bound_not_a_figure",
    carries: &[Place::Metric, Place::Bound],
    // "What a user hands in, and what comes back": "a bound outside the
    // grammar".
    said: Part::Written(&[
        Piece::Place(Place::Metric),
        Piece::Said(" is given a limit of “"),
        Piece::Place(Place::Bound),
        Piece::Said("”, which the tool cannot read as a number."),
    ]),
    account: Some(Part::Written(&[
        // The same section: "a metric's figure within bounds".
        Piece::Said(
            "A condition can ask that a company's figure is within limits: a lower limit, an \
             upper limit, or each. ",
        ),
        // Its "any figure in the grammar", and of that "The number" of
        // `docs/adr/how-analyze-computes-and-writes-a-figure.md`.
        Piece::Said(
            "A limit is read in digits, with at most one point, between digits, a minus sign in \
             front where it is below zero, and no other mark.",
        ),
    ])),
};

const LOWER_ABOVE_UPPER: Sentence = Sentence {
    name: "lower_above_upper",
    carries: &[Place::Metric],
    // "What a user hands in, and what comes back": "a lower bound above the
    // upper".
    said: Part::Written(&[
        Piece::Place(Place::Metric),
        Piece::Said(
            " is given a lower limit that is above its upper limit, and no figure is within \
             such limits.",
        ),
    ]),
    account: None,
};

const NO_VALUATION_DATE: Sentence = Sentence {
    name: "no_valuation_date",
    carries: &[Place::Metric],
    // "What a user hands in, and what comes back": "A ranking with a price
    // criterion also names one valuation date."
    said: Part::Written(&[
        Piece::Place(Place::Metric),
        Piece::Said(" needs a "),
        Piece::Term {
            words: "share price",
            of: Term::SharePrice,
        },
        Piece::Said(", and the list ranks on it and names no day for share prices."),
    ]),
    account: Some(ONE_DAY_FOR_PRICES),
};

const FILER_TWICE: Sentence = Sentence {
    name: "filer_twice",
    carries: &[Place::Company],
    said: Part::Written(&[
        Piece::Said("What was read for this list holds the company numbered "),
        Piece::Place(Place::Company),
        Piece::Said(" more than once."),
    ]),
    account: None,
};

/// What a reader is told of [`Refusal::RowTwice`] at an instant.
const INSTANT_TWICE: Sentence = Sentence {
    name: "instant_twice",
    carries: &[Place::Company, Place::At],
    said: Part::Written(&[
        Piece::Said("What was read for this list holds the figures of the company numbered "),
        Piece::Place(Place::Company),
        Piece::Said(" on "),
        Piece::Place(Place::At),
        Piece::Said(" more than once."),
    ]),
    account: None,
};

/// What a reader is told of [`Refusal::RowTwice`] over a duration.
const DURATION_TWICE: Sentence = Sentence {
    name: "duration_twice",
    carries: &[Place::Company, Place::Start, Place::End],
    said: Part::Written(&[
        Piece::Said("What was read for this list holds the figures of the company numbered "),
        Piece::Place(Place::Company),
        Piece::Said(" from "),
        Piece::Place(Place::Start),
        Piece::Said(" to "),
        Piece::Place(Place::End),
        Piece::Said(" more than once."),
    ]),
    account: None,
};

const UNHELD: Sentence = Sentence {
    name: "unheld",
    carries: &[Place::Metrics],
    // "What a user hands in, and what comes back": "a metric no stored row
    // holds", each named.
    said: Part::Written(&[
        Piece::Said("The list asks for measures the tool has nothing stored for, at any company: "),
        Piece::Place(Place::Metrics),
        Piece::Said("."),
    ]),
    account: None,
};

/// Every reason a request is refused, each once, with the uses a metric may
/// have under the one that names a use.
const REFUSED: &[(&Sentence, &[&Sentence])] = &[
    (&AS_OF_NOT_A_DATE, &[]),
    (&VALUATION_DATE_NOT_A_DATE, &[]),
    (&NO_CRITERION, &[]),
    (&NOT_IN_CATALOGUE, &[]),
    (&NOT_IN_TABLE, &[]),
    (&NOT_USABLE, Use::TOLD),
    (&WEIGHT_NOT_ABOVE_ZERO, &[]),
    (&METRIC_TWICE, &[]),
    (&BOUND_NOT_A_FIGURE, &[]),
    (&LOWER_ABOVE_UPPER, &[]),
    (&NO_VALUATION_DATE, &[]),
    (&FILER_TWICE, &[]),
    (&INSTANT_TWICE, &[]),
    (&DURATION_TWICE, &[]),
    (&UNHELD, &[]),
];

pub(crate) fn refusal(refusal: &Refusal) -> &'static Sentence {
    match refusal {
        Refusal::AsOfNotADate { .. } => &AS_OF_NOT_A_DATE,
        Refusal::ValuationDateNotADate { .. } => &VALUATION_DATE_NOT_A_DATE,
        Refusal::NoCriterion => &NO_CRITERION,
        Refusal::NotInCatalogue { .. } => &NOT_IN_CATALOGUE,
        Refusal::NotInTable { .. } => &NOT_IN_TABLE,
        Refusal::NotUsable { .. } => &NOT_USABLE,
        Refusal::WeightNotAboveZero { .. } => &WEIGHT_NOT_ABOVE_ZERO,
        Refusal::MetricTwice { .. } => &METRIC_TWICE,
        Refusal::BoundNotAFigure { .. } => &BOUND_NOT_A_FIGURE,
        Refusal::LowerAboveUpper { .. } => &LOWER_ABOVE_UPPER,
        Refusal::NoValuationDate { .. } => &NO_VALUATION_DATE,
        Refusal::FilerTwice { .. } => &FILER_TWICE,
        Refusal::RowTwice {
            period: Period::Instant { .. },
            ..
        } => &INSTANT_TWICE,
        Refusal::RowTwice {
            period: Period::Duration { .. },
            ..
        } => &DURATION_TWICE,
        Refusal::Unheld { .. } => &UNHELD,
    }
}

/// What a reader is told by `refused`, whole: each thing it carries filled
/// into its sentence, from the words `kept` gives.
pub(crate) fn refusal_said(refused: &Refusal, kept: Entries<'_>) -> Result<Words, Fault> {
    let named = |metric: &str| said_in(Place::Metric, Of::Metric(metric), kept);
    let carried = match refused {
        Refusal::AsOfNotADate { as_of } => vec![carried_in(Place::AsOf, as_of)],
        Refusal::ValuationDateNotADate { valuation_date } => {
            vec![carried_in(Place::ValuationDate, valuation_date)]
        }
        Refusal::NoCriterion => Vec::new(),
        Refusal::NotInCatalogue { metric } => vec![carried_in(Place::MetricTyped, metric)],
        Refusal::NotInTable { metric }
        | Refusal::MetricTwice { metric }
        | Refusal::LowerAboveUpper { metric }
        | Refusal::NoValuationDate { metric } => vec![named(metric)?],
        Refusal::NotUsable { metric, held } => vec![
            named(metric)?,
            (Place::Use, Filling::Words(use_said(*held, kept)?)),
        ],
        Refusal::WeightNotAboveZero { metric, weight } => {
            vec![named(metric)?, carried_in(Place::Weight, weight)]
        }
        Refusal::BoundNotAFigure { metric, bound } => {
            vec![named(metric)?, carried_in(Place::Bound, bound)]
        }
        Refusal::FilerTwice { cik } => vec![carried_in(Place::Company, cik)],
        Refusal::RowTwice {
            cik,
            period: Period::Instant { at },
        } => vec![carried_in(Place::Company, cik), carried_in(Place::At, at)],
        Refusal::RowTwice {
            cik,
            period: Period::Duration { start, end },
        } => vec![
            carried_in(Place::Company, cik),
            carried_in(Place::Start, start),
            carried_in(Place::End, end),
        ],
        Refusal::Unheld { metrics } => vec![metrics_in(Place::Metrics, metrics, kept)?],
    };
    told(Of::Refusal(refused), &carried, kept)
}

fn use_said(held: Use, kept: Entries<'_>) -> Result<Words, Fault> {
    let carried = match held {
        Use::Ranked { range } => vec![said_in(Place::Range, Of::Range(range), kept)?],
        Use::Priced | Use::Screened | Use::No => Vec::new(),
    };
    told(Of::Use(held), &carried, kept)
}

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

/// The paper's own words on ranking its figures before it scores them.
const RANKS_FIRST: Piece = Piece::Shared(&[
    Piece::Quoted {
        words: "we convert each variable into ranks and standardize to obtain a z-score",
        cited: QUALITY_MINUS_JUNK_RANKS_CITED,
    },
    Piece::Beside(&[
        Term::AccountingVariable,
        Term::Standardize,
        Term::StandardizedScore,
    ]),
]);

/// What a reader is told of [`Scored::score`].
///
/// K, here and below, is "In plain words" of
/// `docs/adr/how-a-ranking-scores-and-orders-companies.md`, and C is "In
/// plain words" of `docs/adr/which-criteria-the-default-composite-weighs.md`.
/// A section named with neither letter is the ranking record's.
const SCORE: Parts = Parts {
    // K, "What a score says": its word for the figure.
    plain_name: Part::Written(&[Piece::Said("Score")]),
    measures: Part::Written(&[
        // K, "What a score says", its first two sentences.
        Piece::Said(
            "A score says how a company compares with the other companies in the same list, \
             on the measures you chose. For each measure, the tool counts how many of the \
             others the company does better than, ",
        ),
        // K's third sentence, said with no number but the two ends "How
        // figures of different units become one score" gives a share.
        Piece::Said(
            "as a share of them. 1 means it beats every one of them, and 0 means every one of \
             them beats it. ",
        ),
        // K, the rest of the passage.
        Piece::Said(
            "The overall score is the average of those counts, with each measure counted as much \
             as you ",
        ),
        Piece::Term {
            words: "weighted",
            of: Term::Weight,
        },
        Piece::Said(" it. The figures come from each company's most recent "),
        Piece::Term {
            words: "annual report",
            of: Term::AnnualReport,
        },
        Piece::Said("."),
    ]),
    // K, "Reading a high and a low score", its first sentence.
    high: Part::Written(&[
        Piece::Said(
            "A high score means the company beat most of the other companies in the list on the \
             measures you ",
        ),
        Piece::Term {
            words: "weighted",
            of: Term::Weight,
        },
        Piece::Said(" most."),
    ]),
    // K, the same passage, its second sentence.
    low: Part::Written(&[Piece::Said(
        "A low score means most of the other companies in the list beat it.",
    )]),
    misleads: Part::Written(&[
        // K, "What it does not say".
        Piece::Said(
            "A score does not say a company is good, only that it looks better than the others in \
             this list on these measures. The best of a weak group still looks good. It is not a ",
        ),
        Piece::Term {
            words: "forecast",
            of: Term::Forecast,
        },
        Piece::Said(", and it is not advice to buy or sell. The tool never gives that. "),
        // K, "Reading a high and a low score", from its third sentence, the
        // count of companies said without its number.
        Piece::Said(
            "A middling score can hide very different companies. One is average on \
             everything. Another is excellent on one measure and poor on another. Look at \
             each measure's share beside the score. ",
        ),
        // K, "Why a weight is a judgement", each size said without its
        // number.
        Piece::Said("Giving "),
        Piece::Term {
            words: "debt",
            of: Term::Debt,
        },
        Piece::Said(" more "),
        Piece::Term {
            words: "weight",
            of: Term::Weight,
        },
        Piece::Said(" than "),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said(" says that debt matters more to you. No fact in a company's "),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said(
            " says that. Careful people can weight differently and each be reasonable. The tool \
             does what you choose and records it with the result. ",
        ),
        // K, "Where a ranking misleads", its six items in order.
        Piece::Said(
            "A ranking only compares. Add or remove one company and every other score can move. It \
             hides distance. A company just ahead and one far ahead count the same. One year can \
             be unusual. A ",
        ),
        Piece::Term {
            words: "one-off sale or loss",
            of: Term::OneTimeGain,
        },
        Piece::Said(" moves that year's figures. "),
        Piece::Term {
            words: "Industries",
            of: Term::Industry,
        },
        Piece::Said(" differ. A shop and a "),
        Piece::Term {
            words: "utility",
            of: Term::Utility,
        },
        Piece::Said(" have different normal debt and "),
        Piece::Term {
            words: "liquidity",
            of: Term::Liquidity,
        },
        Piece::Said(
            ". A ranking across industries rewards the industry as much as the company. You can ",
        ),
        Piece::Term {
            words: "screen",
            of: Term::Screen,
        },
        Piece::Said(
            " to one kind of company first. Left out is not bad. A company listed apart, such as \
             a ",
        ),
        Piece::Term {
            words: "bank",
            of: Term::Bank,
        },
        Piece::Said(
            " on a measure banks do not have, has not been measured. It has not failed. Some \
             figures read the wrong way. A company with debts larger than everything it owns shows \
             a negative ",
        ),
        Piece::Term {
            words: "debt-to-equity",
            of: Term::DebtToEquity,
        },
        Piece::Said(
            " figure. That looks like no debt at all. Such a figure is listed apart, never \
             ranked. ",
        ),
        // "How figures of different units become one score": the one case
        // the figure is blank in.
        Piece::Said(
            "With only one company in the list there is none to compare it with, and it is \
             given no score.",
        ),
    ]),
    source: Part::Written(&[
        // "How figures of different units become one score": the method is
        // the record's own choice where its sources disagree, and of the
        // rivals it weighs the paper's is "the close second".
        Piece::Said(
            "No source fixes how a score is made, so this is the tool's own decision. \
             Published methods disagree on how figures of different units become one score. \
             The tool is nearest ",
        ),
        Piece::Said(QUALITY_MINUS_JUNK_SAID),
        Piece::Said(", which ranks its figures before it scores them: "),
        RANKS_FIRST,
        Piece::Said(
            ". The tool takes each measure's rank as the share of the other companies beaten, and \
             averages the shares by the ",
        ),
        Piece::Term {
            words: "weights",
            of: Term::Weight,
        },
        Piece::Said(" you set."),
    ]),
};

/// What a reader is told of [`Placed::share`].
const SHARE: Parts = Parts {
    // "How figures of different units become one score": "the share of the
    // other companies it beats".
    plain_name: Part::Written(&[Piece::Said("Share of the other companies beaten")]),
    measures: Part::Written(&[
        // K, "What a score says", its second sentence, of one measure, and
        // its third said with no number but the two ends a share has.
        Piece::Said(
            "For one measure, the tool counts how many of the other companies in the list the \
             company does better than, as a share of them. 1 means it beats every one of \
             them, and 0 means every one of them beats it. ",
        ),
        // "How figures of different units become one score": "counting each
        // one it ties as half", said without its number.
        Piece::Said("Companies with the same figure tie, and a tie is split evenly between them."),
    ]),
    // K, "What a score says", its third sentence, said without its number.
    high: Part::Written(&[Piece::Said(
        "A high share means the company beats most of the other companies on that measure.",
    )]),
    // "How figures of different units become one score": a rank is "1 the
    // worst", and the share is "the share of the other companies it beats".
    low: Part::Written(&[Piece::Said(
        "A low share means the company beats few of the other companies on that measure.",
    )]),
    misleads: Part::Written(&[
        // K, "Where a ranking misleads", its first two items, said of the
        // share: "Ties, order and the set a score is relative to" has
        // "can move every other company's share".
        Piece::Said(
            "A share only compares. Add or remove one company and every other company's \
             share can move. It hides distance. A company just ahead and one far ahead count \
             the same. ",
        ),
        // "How figures of different units become one score": the figures
        // are ordered "`higher` or `lower` first as the criterion says".
        Piece::Said(
            "A high share is not a high figure. Where you chose lower as better, the company \
             with the lowest figure has the highest share. ",
        ),
        // The same section: the one case the figure is blank in.
        Piece::Said(
            "With only one company in the list there is none to compare it with, and it has \
             no share.",
        ),
    ]),
    source: Part::Written(&[
        // "How figures of different units become one score", and under
        // Alternatives "The share is the rank put on one scale."
        Piece::Said(
            "No source fixes it, so this is the tool's own decision. Ranking the figures \
             first is the way of ",
        ),
        Piece::Said(QUALITY_MINUS_JUNK_SAID),
        Piece::Said(": "),
        RANKS_FIRST,
        Piece::Said(
            ". The share is a company's rank on one measure put on one scale, from 0 to 1.",
        ),
    ]),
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
    // Follows from the definition: which period the figures are read at.
    said: Part::Written(&[Piece::Said(
        "The tool found no full year of this company's figures that it can read, ending on or \
         before the day the list is made.",
    )]),
    // "Which row each company is read at", and for a year passed over what
    // follows from the definition: which period is read.
    account: Some(Part::Written(&[
        Piece::Said("A company is read at its latest year. "),
        Piece::Term {
            words: "Quarters",
            of: Term::Quarter,
        },
        Piece::Said(
            " and parts of years are never read, and a year that overlaps another year the company \
             reported is passed over.",
        ),
    ])),
};

const OUT_OF_DATE: Sentence = Sentence {
    name: "out_of_date",
    carries: &[Place::YearEnd],
    // C, "Who is not on the list, and why that is not a verdict", its second
    // item's heading, with the year end "Which row each company is read at"
    // lists the company with.
    said: Part::Written(&[
        Piece::Said("The company's latest "),
        Piece::Term {
            words: "annual report",
            of: Term::AnnualReport,
        },
        Piece::Said(" is too old: its latest year ended on "),
        Piece::Place(Place::YearEnd),
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[
        // C, the same item, each month filled in by its name. "Which row
        // each company is read at" reads the first "as from its first day",
        // and the second is the last a calendar year has.
        Piece::Said("From the first day of "),
        Piece::Constant(Stated::Month(ALIGNMENT_MONTH)),
        Piece::Said(", a company whose latest year ended before the previous "),
        Piece::Term {
            words: "calendar year",
            of: Term::CalendarYear,
        },
        Piece::Said(" is left out. Before "),
        Piece::Constant(Stated::Month(ALIGNMENT_MONTH)),
        Piece::Said(", the cut-off is a year earlier, since a "),
        Piece::Constant(Stated::Month(MONTHS)),
        Piece::Said(" year's "),
        Piece::Term {
            words: "report",
            of: Term::Report,
        },
        Piece::Said(" may not be in yet. "),
        // The constant's own citation.
        Piece::Said("The month comes from "),
        Piece::Said(QUALITY_MINUS_JUNK_SAID),
        Piece::Said(": "),
        Piece::Quoted {
            words: "align accounting variables at the end of the firm’s fiscal year ending \
                    anywhere in calendar year t-1 to June of calendar year t.",
            cited: QUALITY_MINUS_JUNK_ALIGNMENT_CITED,
        },
        Piece::Beside(&[
            Term::AccountingVariable,
            Term::FiscalYear,
            Term::CalendarYear,
        ]),
        // C, the line that closes the list.
        Piece::Said(" Being left out says nothing about whether a company is good or bad."),
    ])),
};

const STRUCK: Sentence = Sentence {
    name: "struck",
    carries: &[Place::Metric, Place::Struck],
    // "Which metrics a ranking or a screen can use", for its word.
    said: Part::Written(&[
        Piece::Place(Place::Metric),
        Piece::Said(" could not be used for this company. "),
        Piece::Place(Place::Struck),
    ]),
    account: Some(Part::Written(&[
        // "A missing figure": "scored only where every criterion has a
        // figure that can be placed", and "Averaging the rest is a guess".
        Piece::Said(
            "A company is scored only where every measure has a figure that can be used. The \
             tool does not average the measures that are left, which would be a guess. ",
        ),
        // K, "Where a ranking misleads", its fifth item.
        Piece::Said("Left out is not bad. A company listed apart, such as a "),
        Piece::Term {
            words: "bank",
            of: Term::Bank,
        },
        Piece::Said(" on a measure banks do not have, has not been measured. It has not failed."),
    ])),
};

/// What a reader is told of [`Struck::Absent`]. The absence's reasons are
/// handed on by name alone, and each has its own sentence where the metric's
/// outcome is shown.
const ABSENT: Sentence = Sentence {
    name: "absent",
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[Piece::Said(
        "The figure is absent for the year read, and its own reasons say why.",
    )]),
    account: Some(Part::Written(&[
        // "A missing figure", "What the user is told, by reason", its first
        // two.
        Piece::Said(
            "An absence has its own reasons, such as a measure that does not apply to a company of \
             this kind, or an amount the tool could not read from the company's ",
        ),
        Piece::Term {
            words: "filings",
            of: Term::Filing,
        },
        Piece::Said(". "),
        // C, "Who is not on the list, and why that is not a verdict", its
        // third item.
        Piece::Said("The tool leaves a company out rather than guess a number."),
    ])),
};

const NOT_HELD: Sentence = Sentence {
    name: "not_held",
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[Piece::Said(
        "The tool has not worked the figure out for the year read.",
    )]),
    account: None,
};

const NO_INSTANT: Sentence = Sentence {
    name: "no_instant",
    carries: &[Place::At],
    // "Which row each company is read at": "A balance is read at that
    // year's end."
    said: Part::Written(&[
        Piece::Said("The figure is read on the last day of the company's latest year, "),
        Piece::Place(Place::At),
        Piece::Said(", and the tool holds nothing for that day."),
    ]),
    // The same section, with "No earlier year stands in." Which figures are
    // of one day follows from the definition: which period each reads.
    account: Some(Part::Written(&[Piece::Said(
        "Some figures are of one day and not of a whole year, such as what a company owes. \
         Such a figure is read on the last day of the company's latest year. Where the tool \
         holds nothing for that day, no earlier day stands in.",
    )])),
};

const OUTSIDE_RANGE: Sentence = Sentence {
    name: "outside_range",
    carries: &[Place::Range],
    // K, "Where a ranking misleads", its sixth item's heading.
    said: Part::Written(&[
        Piece::Said("The figure reads the wrong way. "),
        Piece::Place(Place::Range),
    ]),
    account: Some(Part::Written(&[
        // K, the same item's heading.
        Piece::Said("Some figures read the wrong way. "),
        // "Which metrics a ranking or a screen can use".
        Piece::Said("Outside its range a figure neither matches a "),
        Piece::Term {
            words: "screen",
            of: Term::Screen,
        },
        Piece::Said("'s bound nor gets a place. "),
        // K, the item's last sentence.
        Piece::Said("Such a figure is listed apart, never ranked."),
    ])),
};

const NOT_A_FIGURE: Sentence = Sentence {
    name: "not_a_figure",
    carries: &[Place::Figure],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Said("The tool cannot read what is stored for the figure, "),
        Piece::Place(Place::Figure),
        Piece::Said(", as a number."),
    ]),
    account: None,
};

/// What a reader is told of [`Struck::OtherValuationDate`] at a filer priced
/// at another valuation date.
const OTHER_VALUATION_DATE: Sentence = Sentence {
    name: "other_valuation_date",
    carries: &[Place::ValuationDate],
    // "A missing figure": "priced at a valuation date other than the one
    // named".
    said: Part::Written(&[
        Piece::Said("The figure needs a "),
        Piece::Term {
            words: "share price",
            of: Term::SharePrice,
        },
        Piece::Said(", and this company's was looked up for another day, "),
        Piece::Place(Place::ValuationDate),
        Piece::Said("."),
    ]),
    account: Some(ONE_DAY_FOR_PRICES),
};

// "What a user hands in, and what comes back": "also names one valuation
// date"; and "A missing figure": "ranks the valued shortlist".
const ONE_DAY_FOR_PRICES: Part = Part::Written(&[Piece::Said(
    "A list that ranks on a price names one day for prices, and ranks only the companies \
     whose price was looked up for that day.",
)]);

/// What a reader is told of [`Struck::OtherValuationDate`] at a filer never
/// priced, which carries no date.
const NEVER_PRICED: Sentence = Sentence {
    name: "never_priced",
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Said("The figure needs a "),
        Piece::Term {
            words: "share price",
            of: Term::SharePrice,
        },
        Piece::Said(", and none has been looked up for this company."),
    ]),
    // "A missing figure": "ranks the valued shortlist, since \"**Screening
    // makes no price call.**\"".
    account: Some(Part::Written(&[Piece::Said(
        "Making a list looks up no price. A list that ranks on a price ranks only the \
         companies whose price was already looked up, for the day it names.",
    )])),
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
        refusals: REFUSED
            .iter()
            .map(|(refusal, uses)| catalogue::Shaped::of(refusal, uses).expect(HELD))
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
