//! A filer's name and ticker, joined to a row by its CIK. The record:
//! "A row's name and ticker come from the filer ledger, through
//! `FilerLedger::verdicts`, from the filer's latest record that has them.
//! They are shown as EDGAR's list had them when that pass ran. A filer with
//! none shows its CIK and says that no name is held."
//!
//! The journal is read and never written: it is opened for reading alone,
//! which makes no file and records no verdict.

use std::path::Path;

use vfi_fetch::Cik;
use vfi_fetch::ledger::{Filer, FilerKey, FilerLedger, Journal, ReadJournal, Record, Unkept};

use crate::plain::Plain;

const HELD: &str = "held";
const NOT_HELD: &str = "not_held";

/// The journal names are read from, or none where no file is at its path.
pub(crate) struct Names {
    journal: Option<ReadJournal>,
}

impl Names {
    pub(crate) fn at(path: &Path) -> Result<Self, Unkept> {
        let journal = Journal::for_reading(path)?;
        Ok(Names { journal })
    }

    /// The name and the ticker of the filer `cik` names, each as a record
    /// that says whether one is held.
    pub(crate) fn of(&self, cik: &str) -> Result<[(&'static str, Plain); 2], Unkept> {
        let records = match (&self.journal, cik.parse::<u64>()) {
            (Some(journal), Ok(cik)) => journal.ledger().verdicts(&FilerKey::Cik(Cik::new(cik)))?,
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
