//! What a query over every company's rows asks, and what it answers.

use std::num::NonZeroU32;
use std::sync::Arc;

use vfi_contracts::analyze_store::Premises;
use vfi_contracts::canonical_concepts::Period;

/// A query over every company's rows. A row comes back when it is at the
/// periods asked, under the premises asked, of a filer asked, and every
/// condition holds of it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Query {
    /// The metrics whose cells each row carries, in this order.
    pub metrics: Vec<Box<str>>,
    pub periods: Periods,
    pub premises: Under,
    pub filers: Filers,
    /// Every one of them must hold.
    pub conditions: Vec<Condition>,
    pub order: Option<Order>,
}

/// The periods a row may be at. A date is matched character for character.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Periods {
    #[default]
    Any,
    /// Instants, at `at`, or at any date where it is not given.
    Instants { at: Option<Box<str>> },
    /// Durations, starting on `start` and ending on `end`. A date not given is
    /// any.
    Durations {
        start: Option<Box<str>>,
        end: Option<Box<str>>,
    },
    /// Every period ending on `on`: an instant at it and a duration ending on
    /// it.
    Ending { on: Box<str> },
}

/// The premises a row's filer was written under.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Under {
    #[default]
    Any,
    MethodVersion(NonZeroU32),
    /// This method version and this set of settings, in any order.
    Premises(Premises),
}

/// The filers whose rows may come back.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum Filers {
    #[default]
    Any,
    Ciks(Vec<Box<str>>),
}

/// What must hold of a row's cell for one metric.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Condition {
    /// The metric has a value within the bounds given. A bound not given is
    /// open. An absence is never within, whichever bound it is held to, and
    /// neither is a metric not held.
    Within {
        metric: Box<str>,
        lower: Option<Bound>,
        upper: Option<Bound>,
    },
    /// The metric is absent, and where `reason` is given, one of its reasons
    /// is that reason or that shape: `no_price`, say, or `no_price.not_asked`.
    Absent {
        metric: Box<str>,
        reason: Option<Box<str>>,
    },
    /// The metric is not held: the hand-over that wrote the row did not
    /// compute it.
    NotHeld { metric: Box<str> },
}

/// One end of a range, as a figure in the grammar a figure is written in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Bound {
    pub figure: Box<str>,
    pub inclusive: bool,
}

/// The order of the rows with a value of `metric`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Order {
    pub metric: Box<str>,
    pub direction: Direction,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    /// The lowest number first.
    Up,
    /// The highest number first.
    Down,
}

/// The rows a query matched. Rows that tie, and rows with no order to place
/// them, fall by CIK and then by period, each compared byte by byte: a period
/// by its shape, then its start where it has one, then its end.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Answer {
    pub(crate) rows: Vec<Row>,
    pub(crate) apart: Vec<Row>,
    pub(crate) unheld: Vec<Box<str>>,
}

impl Answer {
    /// Where an order was asked, the rows with a value of its metric, in the
    /// order of their numbers. Otherwise every row.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// Where an order was asked, the rows where its metric is absent or not
    /// held. Otherwise none.
    pub fn apart(&self) -> &[Row] {
        &self.apart
    }

    /// Each metric the query names, among its metrics, its conditions or its
    /// order, that no row in the store holds, each once, in byte order.
    pub fn unheld(&self) -> &[Box<str>] {
        &self.unheld
    }
}

/// One filer at one period.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Row {
    pub(crate) cik: Box<str>,
    pub(crate) period: Period,
    pub(crate) premises: Arc<Premises>,
    pub(crate) cells: Vec<Found>,
}

impl Row {
    pub fn cik(&self) -> &str {
        &self.cik
    }

    pub fn period(&self) -> &Period {
        &self.period
    }

    /// The premises the row's filer was written under, with its settings in
    /// the order of their names.
    pub fn premises(&self) -> &Premises {
        &self.premises
    }

    /// One per metric the query asked, in the order it asked them.
    pub fn cells(&self) -> &[Found] {
        &self.cells
    }
}

/// A row's cell for one metric.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Found {
    /// The figure's characters, exactly as written, and the shapes of its
    /// notes: each note's name, and the name and the note's shape joined by
    /// `.`, each once, in byte order, and none where it carries no note. The
    /// notes in full are in the filer's kept hand-over.
    Value {
        figure: Box<str>,
        notes: Vec<Box<str>>,
    },
    /// The shapes of its reasons: each reason's name, and for a reason with a
    /// shape of its own, the name and shape joined by `.`, each once, in byte
    /// order. The reasons in full are in the filer's kept hand-over.
    Absent { shapes: Vec<Box<str>> },
    /// The hand-over that wrote the row did not compute the metric.
    NotHeld,
}
