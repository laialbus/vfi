//! Store stage: keeps each filer's last hand-over, and the rows read off it,
//! behind two traits: [`Reads`], and [`Writes`], which extends it.
//!
//! Why a row is one filer at one period, why a write replaces a filer whole,
//! why a figure is held as its characters and as an order key, and why the
//! file is SQLite is `docs/adr/what-store-keeps-and-its-interface.md`, and none
//! of that argument is repeated here. What lies beneath the traits is this
//! crate's own: `schema/v2.sql` is every table and index a store holds, and
//! `schema/v2.handover` is an invented hand-over in the encoding it keeps one
//! in.
//!
//! Nothing ambient. The path is the caller's, and so is the time of a write.
//! A store reads no clock, no key and no environment variable, and a handle
//! holds nothing about who is using it.

use std::error::Error;
use std::fmt;
use std::io;

use vfi_contracts::analyze_store::{HandOver, Premises};
use vfi_contracts::canonical_concepts::Period;

mod chosen;
mod encoding;
mod local;
mod order;
mod query;
#[cfg(test)]
mod tests;

pub use chosen::{Chosen, HeldAt};
pub use local::LocalStore;
pub use query::{
    Answer, Bound, Condition, Direction, Filers, Found, Order, Periods, Query, Row, Under,
};

/// What a store can be asked without changing it.
pub trait Reads {
    /// One filer's kept hand-over, as written, and when. Nothing where the
    /// filer is not held.
    fn read(&self, cik: &str) -> Result<Option<Kept>, Unread>;

    /// Every filer held, in CIK order, without its history.
    fn held(&self) -> Result<Vec<Held>, Unread>;

    /// A query over every company's rows.
    fn query(&self, query: &Query) -> Result<Answer, Unread>;

    /// Every filer held under `premises`, its method version and its set of
    /// settings in any order, each at the periods `wanted` chooses for it.
    /// The whole is one transaction, so every filer and row is of one moment.
    ///
    /// `wanted` is given one filer's durations, in byte order of start and
    /// then end, and names the periods of that filer whose rows come back,
    /// instants among them. A period it names that the filer does not hold
    /// has no row. Each row carries a cell for each of `metrics`, as `query`
    /// gives one.
    fn chosen(
        &self,
        metrics: &[Box<str>],
        premises: &Premises,
        wanted: &dyn Fn(&[Period]) -> Vec<Period>,
    ) -> Result<Chosen, Unread>;
}

/// What changes a store. Each call is one transaction, so a reader sees all of
/// a filer as it was or all of it as it is, never a mix.
pub trait Writes: Reads {
    /// Replaces the filer the hand-over names, whole: every period the
    /// hand-over does not hold is gone afterwards. `written` is the time of
    /// the write as the caller states it, kept and returned as given.
    fn write(&mut self, handover: &HandOver, written: &str) -> Result<(), Unwritten>;

    /// Removes a filer whole. Whether it was held.
    fn remove(&mut self, cik: &str) -> Result<bool, Unwritten>;
}

/// One filer's last hand-over, and when it was written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Kept {
    handover: HandOver,
    written: Box<str>,
}

impl Kept {
    pub fn handover(&self) -> &HandOver {
        &self.handover
    }

    /// As the caller stated it.
    pub fn written(&self) -> &str {
        &self.written
    }
}

/// What a store holds for one filer, short of its history and results.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Held {
    cik: Box<str>,
    written: Box<str>,
    premises: Premises,
    valuation_date: Option<Box<str>>,
}

impl Held {
    pub fn cik(&self) -> &str {
        &self.cik
    }

    /// As the caller stated it.
    pub fn written(&self) -> &str {
        &self.written
    }

    /// The premises of the kept hand-over, with its settings in the order of
    /// their names.
    pub fn premises(&self) -> &Premises {
        &self.premises
    }

    /// The valuation date prices were asked at, or nothing where none were
    /// asked.
    pub fn valuation_date(&self) -> Option<&str> {
        self.valuation_date.as_deref()
    }
}

/// Why no store was opened or created. Nothing on disk changed.
#[derive(Debug)]
pub enum Unopened {
    /// `open` on a path where nothing is.
    Missing,
    /// `create` on a path where something is.
    Exists,
    /// The file is not SQLite, or its application id is not a store's.
    NotAStore,
    /// The store's schema version is not the one this reads.
    OtherVersion {
        found: i32,
        expected: i32,
    },
    Io(io::Error),
}

/// Why a write or a removal did not happen. The store is as it was.
#[derive(Debug)]
pub enum Unwritten {
    Refused(Refusal),
    /// Another writer held the file past the wait.
    Busy,
    Io(io::Error),
}

/// What a store refuses to keep.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// A figure outside the grammar a figure is read in, which states no
    /// number to order.
    Figure {
        metric: Box<str>,
        period: Period,
        figure: Box<str>,
    },
}

/// Why a read answered nothing.
#[derive(Debug)]
pub enum Unread {
    /// A query whose bound on `metric` is outside the grammar a figure is
    /// read in, which states no number to compare. Nothing was read.
    Refused {
        metric: Box<str>,
        bound: Box<str>,
    },
    /// What is kept for `cik` failed to decode, or its parts disagree.
    Damaged {
        cik: Box<str>,
        what: Box<str>,
    },
    Io(io::Error),
}

impl fmt::Display for Unopened {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unopened::Missing => write!(out, "no store is at the path"),
            Unopened::Exists => write!(out, "something is already at the path"),
            Unopened::NotAStore => write!(out, "the file at the path is not a store"),
            Unopened::OtherVersion { found, expected } => write!(
                out,
                "the store is at schema version {found}, and this reads version {expected}"
            ),
            Unopened::Io(why) => write!(out, "the store could not be reached: {why}"),
        }
    }
}

impl fmt::Display for Unwritten {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unwritten::Refused(refusal) => write!(out, "the store refused the write: {refusal}"),
            Unwritten::Busy => write!(out, "another writer held the store past the wait"),
            Unwritten::Io(why) => write!(out, "the store could not be written: {why}"),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::Figure {
                metric,
                period,
                figure,
            } => write!(
                out,
                "{metric} at {period:?} is {figure:?}, which is outside the figure grammar"
            ),
        }
    }
}

impl fmt::Display for Unread {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unread::Refused { metric, bound } => write!(
                out,
                "the bound {bound:?} on {metric} is outside the figure grammar"
            ),
            Unread::Damaged { cik, what } => write!(out, "the store is damaged at {cik}: {what}"),
            Unread::Io(why) => write!(out, "the store could not be read: {why}"),
        }
    }
}

impl Error for Unopened {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Unopened::Io(why) => Some(why),
            _ => None,
        }
    }
}

impl Error for Unwritten {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Unwritten::Io(why) => Some(why),
            _ => None,
        }
    }
}

impl Error for Refusal {}

impl Error for Unread {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Unread::Io(why) => Some(why),
            Unread::Refused { .. } | Unread::Damaged { .. } => None,
        }
    }
}
