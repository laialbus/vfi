//! A filer's name and ticker, joined to a row by its CIK. The record:
//! "A row's name and ticker come from the filer ledger, through
//! `FilerLedger::verdicts`, from the filer's latest record that has them.
//! They are shown as EDGAR's list had them when that pass ran. A filer with
//! none shows its CIK and says that no name is held."
//!
//! The journal is read and never written: nothing here records a verdict.
//! `Journal::at` makes an empty file where there is none, so the file is
//! looked for first and the journal is opened only where it is there.

use std::io;
use std::path::Path;

use vfi_fetch::Cik;
use vfi_fetch::ledger::{Filer, FilerKey, FilerLedger, Journal, Record, Unkept};

use crate::plain::Plain;

const HELD: &str = "held";
const NOT_HELD: &str = "not_held";

/// The journal names are read from, or none where no file is at its path.
pub(crate) struct Names {
    journal: Option<Journal>,
}

/// Why no name could be read.
pub(crate) enum Unnamed {
    /// Whether a file is at the journal's path could not be told.
    Unfound(io::Error),
    Unkept(Unkept),
}

impl Names {
    pub(crate) fn at(path: &Path) -> Result<Self, Unnamed> {
        let journal = if path.try_exists().map_err(Unnamed::Unfound)? {
            Some(Journal::at(path).map_err(Unnamed::Unkept)?)
        } else {
            None
        };
        Ok(Names { journal })
    }

    /// The name and the ticker of the filer `cik` names, each as a record
    /// that says whether one is held.
    pub(crate) fn of(&self, cik: &str) -> Result<[(&'static str, Plain); 2], Unkept> {
        let records = match (&self.journal, cik.parse::<u64>()) {
            (Some(journal), Ok(cik)) => journal.verdicts(&FilerKey::Cik(Cik::new(cik)))?,
            _ => Vec::new(),
        };
        let name = latest(&records, Filer::name);
        let ticker = latest(&records, |filer| {
            filer.ticker().map(|ticker| ticker.as_str())
        });
        Ok([("name", held(name)), ("ticker", held(ticker))])
    }
}

/// What the latest of `records` that has one gives. They stand oldest first.
fn latest<'a>(
    records: &'a [Record],
    has: impl Fn(&'a Filer) -> Option<&'a str>,
) -> Option<&'a str> {
    records.iter().rev().find_map(|record| has(record.filer()))
}

fn held(text: Option<&str>) -> Plain {
    match text {
        Some(text) => Plain::Record(vec![
            ("state", Plain::text(HELD)),
            ("text", Plain::text(text)),
        ]),
        None => Plain::state(NOT_HELD),
    }
}

impl std::fmt::Display for Unnamed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unnamed::Unfound(why) => why.fmt(out),
            Unnamed::Unkept(why) => why.fmt(out),
        }
    }
}
