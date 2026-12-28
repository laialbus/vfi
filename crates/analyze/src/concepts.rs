//! A concept's name for a reader: one entry for each concept of the
//! vocabulary, matched with no catch-all, so a concept the vocabulary gains
//! does not build until it has one. Why the names stand in analyze is
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s.
//!
//! The vocabulary states each concept's own name and meaning. Neither is
//! typed here a second time: an entry is held by the concept itself.

use vfi_contracts::canonical_concepts::Concept;

use crate::catalogue;
use crate::words::{Fault, HELD, Part, plain};

/// The name a person reads for `concept`.
pub(crate) fn plain_name(concept: Concept) -> Part {
    match concept {
        Concept::Revenue => Part::NotYetWritten,
        Concept::GrossProfit => Part::NotYetWritten,
        Concept::OperatingIncome => Part::NotYetWritten,
        Concept::PretaxIncome => Part::NotYetWritten,
        Concept::IncomeTaxExpense => Part::NotYetWritten,
        Concept::NetIncome => Part::NotYetWritten,
        Concept::InterestExpense => Part::NotYetWritten,
        Concept::DepreciationAndAmortization => Part::NotYetWritten,
        Concept::PreferredDividends => Part::NotYetWritten,
        Concept::EarningsPerShareDiluted => Part::NotYetWritten,
        Concept::DilutedSharesWeightedAverage => Part::NotYetWritten,
        Concept::SharesOutstanding => Part::NotYetWritten,
        Concept::DividendsDeclaredPerShare => Part::NotYetWritten,
        Concept::TotalAssets => Part::NotYetWritten,
        Concept::CurrentAssets => Part::NotYetWritten,
        Concept::Inventory => Part::NotYetWritten,
        Concept::CashAndEquivalents => Part::NotYetWritten,
        Concept::ShortTermInvestments => Part::NotYetWritten,
        Concept::TotalLiabilities => Part::NotYetWritten,
        Concept::CurrentLiabilities => Part::NotYetWritten,
        Concept::ShortTermDebt => Part::NotYetWritten,
        Concept::LongTermDebt => Part::NotYetWritten,
        Concept::ShareholdersEquity => Part::NotYetWritten,
        Concept::PreferredEquity => Part::NotYetWritten,
        Concept::RetainedEarnings => Part::NotYetWritten,
        Concept::OperatingCashFlow => Part::NotYetWritten,
        Concept::CapitalExpenditure => Part::NotYetWritten,
        Concept::DividendsPaid => Part::NotYetWritten,
    }
}

/// `concept` with its name for a reader, as the catalogue states it.
pub(crate) fn catalogued(concept: Concept) -> Result<catalogue::Input, Fault> {
    Ok(catalogue::Input {
        concept,
        plain_name: plain(plain_name(concept))?,
    })
}

/// Every concept of the vocabulary with its name for a reader, in the
/// vocabulary's order.
pub(crate) fn all() -> Vec<catalogue::Input> {
    Concept::ALL
        .iter()
        .map(|concept| catalogued(*concept).expect(HELD))
        .collect()
}
