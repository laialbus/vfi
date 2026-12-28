//! What a read of every filer at the periods the caller's function chooses
//! answers.

use vfi_contracts::canonical_concepts::Period;

use crate::Row;

/// The filers held under the premises asked, each at the periods chosen for
/// it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Chosen {
    pub(crate) filers: Vec<HeldAt>,
    pub(crate) unheld: Vec<Box<str>>,
}

impl Chosen {
    /// Every filer held under the premises asked, in CIK order.
    pub fn filers(&self) -> &[HeldAt] {
        &self.filers
    }

    /// Each metric asked that no row of those filers holds, at any period,
    /// each once, in byte order.
    pub fn unheld(&self) -> &[Box<str>] {
        &self.unheld
    }
}

/// One filer, every duration it holds, and its rows at the periods chosen.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeldAt {
    pub(crate) cik: Box<str>,
    pub(crate) written: Box<str>,
    pub(crate) valuation_date: Option<Box<str>>,
    pub(crate) durations: Vec<Period>,
    pub(crate) rows: Vec<Row>,
}

impl HeldAt {
    pub fn cik(&self) -> &str {
        &self.cik
    }

    /// As the caller of the write stated it.
    pub fn written(&self) -> &str {
        &self.written
    }

    /// The valuation date prices were asked at, or nothing where none were
    /// asked.
    pub fn valuation_date(&self) -> Option<&str> {
        self.valuation_date.as_deref()
    }

    /// Every duration the filer holds, in byte order of its start and then
    /// its end: what the caller's function was given.
    pub fn durations(&self) -> &[Period] {
        &self.durations
    }

    /// The filer's row at each period chosen that it holds, each once, a
    /// duration before an instant and then in byte order of start and end.
    /// Each carries one cell per metric asked, in the order asked.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }
}
