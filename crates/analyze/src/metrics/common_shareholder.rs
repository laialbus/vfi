//! The common-shareholder terms: common equity and income available to
//! common, each formed once, here. Every metric that reads one reads it from
//! this module, and none writes either subtraction itself. What each term is,
//! and that the common dividend total is left unformed, is
//! `docs/adr/common-shareholder-forms.md`'s, under the method version.
//!
//! Each term is formed at each row its inputs were read at, before any mean,
//! so an averaged term is the average of the term.

use super::reading::Reads;
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Part, Piece, Sentence};

/// The common equity a metric divides by is zero, and no ratio to zero is
/// defined. Every metric over common equity is undefined under this one
/// condition.
pub(super) const ZERO_COMMON_EQUITY: &str = "zero_common_equity";

pub(super) const ZERO_COMMON_EQUITY_SAID: Sentence = Sentence {
    name: ZERO_COMMON_EQUITY,
    carries: &[],
    // Follows from the definition: for which company the figure is blank. It
    // is said so as to hold for a stake averaged over a period and for one at
    // a single day, since both kinds of metric ask this condition.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "common",
            of: Term::Common,
        },
        Piece::Said(" "),
        Piece::Term {
            words: "shareholders",
            of: Term::Shareholder,
        },
        Piece::Said("' stake that this figure is measured against was zero."),
    ]),
    // `docs/adr/common-shareholder-forms.md`, "The three terms, each formed
    // once", with equity said as "In plain words" of
    // `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`
    // says it, and that record's "an undefined division".
    account: Some(Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "common",
            of: Term::Common,
        },
        Piece::Said(" "),
        Piece::Term {
            words: "shareholders",
            of: Term::Shareholder,
        },
        Piece::Said(
            "' stake is what a company owns, less what it owes, less the part that belongs to ",
        ),
        Piece::Term {
            words: "preferred stock",
            of: Term::PreferredStock,
        },
        Piece::Said(", which ranks ahead of common stock. Nothing can be divided by zero."),
    ])),
};

/// Common equity: shareholders' equity less preferred equity, at each instant
/// both were read at.
///
/// Source: Penman, S. H., *Financial Statement Analysis and Security
/// Valuation*, 5th ed., McGraw-Hill Education, 2013, not read from the
/// workspace. Beside it, the denominator of the item
/// `RETURN_ON_COMMON_EQUITY_CITED` in `constants/financial_ratio_list.rs`
/// names, "Average common shareholders’ equity".
pub(super) fn common_equity(shareholders_equity: &Reads, preferred_equity: &Reads) -> Reads {
    shareholders_equity.with(preferred_equity, Number::minus)
}

/// Income available to common: net income less preferred dividends, over one
/// duration. A negative deduction raises it above net income, and the sign is
/// not branched on.
///
/// Source: Financial Accounting Standards Board, Statement of Financial
/// Accounting Standards No. 128, *Earnings per Share*, 1997, ¶9, codified at
/// ASC 260-10-45-11, <https://storage.fasb.org/fas128.pdf>, footnotes left
/// out: "Income available to common stockholders shall be computed by
/// deducting both the dividends declared in the period on preferred stock
/// (whether or not paid) and the dividends accumulated for the period on
/// cumulative preferred stock (whether or not earned) from income from
/// continuing operations (if that amount appears in the income statement)
/// and also from net income." For the redemption's difference from carrying
/// amount: Emerging Issues Task Force, Topic No. D-42, *The Effect on the
/// Calculation of Earnings per Share for the Redemption or Induced Conversion
/// of Preferred Stock*, SEC staff announcement, 1995, codified at ASC
/// 260-10-S99-2, not read from the workspace.
pub(super) fn income_available_to_common(net_income: &Reads, preferred_dividends: &Reads) -> Reads {
    net_income.with(preferred_dividends, Number::minus)
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use crate::metrics::DERIVATIONS;

    #[test]
    fn an_entry_reads_a_preferred_concept_exactly_where_its_name_says_common() {
        for derivation in DERIVATIONS {
            let entry = &derivation.entry;
            let preferred = entry.inputs.iter().any(|concept| {
                matches!(
                    concept,
                    Concept::PreferredEquity | Concept::PreferredDividends
                )
            });
            assert_eq!(preferred, entry.name.contains("common"), "{}", entry.name);
        }
    }

    #[test]
    fn no_entry_reads_both_dividends_paid_and_preferred_dividends() {
        for derivation in DERIVATIONS {
            let inputs = derivation.entry.inputs;
            assert!(
                !(inputs.contains(&Concept::DividendsPaid)
                    && inputs.contains(&Concept::PreferredDividends)),
                "{}",
                derivation.entry.name
            );
        }
    }
}
