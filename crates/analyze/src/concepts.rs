//! A concept's name for a reader: one entry for each concept of the
//! vocabulary, matched with no catch-all, so a concept the vocabulary gains
//! does not build until it has one. Why the names stand in analyze is
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s.
//!
//! The vocabulary states each concept's own name and meaning. Neither is
//! typed here a second time: an entry is held by the concept itself.

use vfi_contracts::canonical_concepts::Concept;

use crate::catalogue;
use crate::words::{Fault, HELD, Part, Piece, named_in, plain};

/// The name a person reads for `concept`: a name and no sentence, which stands
/// at the head of a line and inside a sentence. Each comes from the concept's
/// `meaning` in the vocabulary, in the words the metrics' own entries use for
/// the same line.
pub(crate) fn plain_name(concept: Concept) -> Part {
    match concept {
        Concept::Revenue => Part::Written(&[Piece::Said("Revenue")]),
        Concept::GrossProfit => Part::Written(&[Piece::Said("Gross profit")]),
        Concept::OperatingIncome => Part::Written(&[Piece::Said("Operating income")]),
        Concept::PretaxIncome => Part::Written(&[Piece::Said("Profit before tax")]),
        Concept::IncomeTaxExpense => Part::Written(&[Piece::Said("Income tax expense")]),
        // The meaning leaves out what "net income" alone takes in.
        Concept::NetIncome => {
            Part::Written(&[Piece::Said("Net income from continuing operations")])
        }
        Concept::InterestExpense => Part::Written(&[Piece::Said("Interest expense")]),
        Concept::DepreciationAndAmortization => {
            Part::Written(&[Piece::Said("Depreciation and amortization")])
        }
        Concept::PreferredDividends => Part::Written(&[Piece::Said("Preferred dividends")]),
        Concept::EarningsPerShareDiluted => Part::Written(&[Piece::Said(
            "Diluted earnings per share from continuing operations",
        )]),
        Concept::DilutedSharesWeightedAverage => {
            Part::Written(&[Piece::Said("Weighted average diluted shares")])
        }
        Concept::SharesOutstanding => Part::Written(&[Piece::Said("Common shares outstanding")]),
        Concept::DividendsDeclaredPerShare => {
            Part::Written(&[Piece::Said("Dividends declared per common share")])
        }
        Concept::TotalAssets => Part::Written(&[Piece::Said("Total assets")]),
        Concept::CurrentAssets => Part::Written(&[Piece::Said("Current assets")]),
        Concept::Inventory => Part::Written(&[Piece::Said("Inventory")]),
        Concept::CashAndEquivalents => Part::Written(&[Piece::Said("Cash and equivalents")]),
        Concept::ShortTermInvestments => Part::Written(&[Piece::Said("Short-term investments")]),
        Concept::TotalLiabilities => Part::Written(&[Piece::Said("Total liabilities")]),
        Concept::CurrentLiabilities => Part::Written(&[Piece::Said("Current liabilities")]),
        // The meaning counts the part of long-term debt that is due within a year.
        Concept::ShortTermDebt => Part::Written(&[Piece::Said("Debt due within a year")]),
        Concept::LongTermDebt => Part::Written(&[Piece::Said("Long-term debt")]),
        Concept::ShareholdersEquity => Part::Written(&[Piece::Said("Shareholders' equity")]),
        Concept::PreferredEquity => Part::Written(&[Piece::Said("Preferred stock")]),
        Concept::RetainedEarnings => Part::Written(&[Piece::Said("Retained earnings")]),
        Concept::OperatingCashFlow => Part::Written(&[Piece::Said("Cash from operations")]),
        Concept::CapitalExpenditure => Part::Written(&[Piece::Said(
            "Cash spent on property, equipment and software",
        )]),
        Concept::DividendsPaid => Part::Written(&[Piece::Said("Dividends paid")]),
    }
}

/// `concept` with its name for a reader, as the catalogue states it.
pub(crate) fn catalogued(concept: Concept) -> Result<catalogue::Input, Fault> {
    let plain_name = plain(plain_name(concept))?;
    Ok(catalogue::Input {
        concept,
        terms_named: named_in([&plain_name]),
        plain_name,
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
