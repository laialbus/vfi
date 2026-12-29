//! The day, which is the engine's to read:
//! `docs/adr/where-the-shell-keeps-the-key-and-learns-its-paths.md`, item 7.
//! Which day "today" is decides which filers a ranking calls out of date, so
//! the shell reads no clock for a date and is handed the characters here.
//!
//! The rule from a moment to its day is `vfi_corpus::day_of`, which the pass
//! tool reads its as-of date through, and the moment is read from the
//! machine's calendar as a pass reads it, through fetch's `SystemCalendar`.
//! Nothing here works a date out.

use pyo3::prelude::*;
use vfi_fetch::funnel::{Calendar, SystemCalendar};

/// The day it is in UTC, as the full date a request's as-of date and a
/// shortlist's valuation date are written as.
///
/// It is a plain call and no job: it reads the machine's calendar once and
/// writes ten characters. It opens no store, journal or network, waits on no
/// lock, and takes no longer however many filers a store holds, so it cannot
/// hold the interface.
#[pyfunction]
pub(crate) fn today() -> String {
    vfi_corpus::day_of(SystemCalendar.now())
}
