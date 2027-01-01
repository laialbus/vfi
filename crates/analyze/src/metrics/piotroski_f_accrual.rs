//! Piotroski's F_ACCRUAL: one where cash flow from operations over a year is
//! above net income over it, each scaled by total assets at the instant the
//! year opens at, and zero otherwise. The signal is formed in `piotroski.rs`,
//! which cites its source, and is stated over a year as
//! `docs/adr/piotroski-signals-and-score.md` fixes it. It reads the year
//! alone, and nothing of the year before.
//!
//! Its one group, cash flow from operations and net income, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version, and is asked after the year test. Total assets scale both
//! terms alike and are in no group.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::piotroski::{
    GOOD_SIGN, PAPER, PROFIT_READ, STUDIED, ZERO_OPENING_TOTAL_ASSETS, accrual_group, f_accrual,
    over_a_year,
};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::constants::piotroski::PIOTROSKI_PROFITABILITY_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece};

pub(super) const PIOTROSKI_F_ACCRUAL: Derivation = Derivation {
    entry: Entry {
        name: "piotroski_f_accrual",
        meaning: "One where cash flow from operations over a year divided by total assets at \
                  the instant it opens at is above net income over the year divided by the \
                  same; zero otherwise. It compares cash flow from operations and net income \
                  each scaled by total assets at the instant the year opens at.",
        meaning_terms: &[
            Term::OperatingCashFlow,
            Term::TotalAssets,
            Term::Instant,
            Term::NetIncome,
            Term::ScaledBy,
        ],
        // The record, "The nine signals, in formula order": what it asks.
        plain_name: Part::Written(&[
            Piece::Said("Piotroski's "),
            Piece::Term {
                words: "signal",
                of: Term::Signal,
            },
            Piece::Said(" for cash above "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
        ]),
        measures: Part::Written(&[
            // The record, "The nine signals, in formula order", 4.
            Piece::Said(
                "Whether the company's operations brought in more cash over the year than the ",
            ),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" it reported. It is 1 where they did, and 0 where they did not."),
        ]),
        high: Part::Written(&[
            // The record, "The nine signals, in formula order", 4.
            Piece::Said("1 means more cash came in than "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" was reported."),
            // The copy, §2.3, p. 6.
            GOOD_SIGN,
        ]),
        low: Part::Written(&[
            // The record, "The nine signals, in formula order", 4. The copy,
            // §2.3.1, p. 7.
            Piece::Said("0 means the "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(
                " was as large as the cash, or larger. Piotroski points to a study that found \
                 profit of this kind, where ",
            ),
            // The copy, §2.3.1, p. 7.
            Piece::Quoted {
                words: "profits are greater than cash flow from operations",
                cited: PIOTROSKI_PROFITABILITY_CITED,
            },
            Piece::Beside(&[Term::Profit, Term::OperatingCashFlow]),
            Piece::Said(", to be "),
            Piece::Quoted {
                words: "a bad signal about future profitability and returns",
                cited: PIOTROSKI_PROFITABILITY_CITED,
            },
            Piece::Beside(&[Term::Profitability, Term::TotalReturn]),
            Piece::Said("."),
        ]),
        misleads: Part::Written(&[
            // The record, "The proof the implementing tasks bring", the F_ROA
            // and F_CFO rows of its flips.
            Piece::Said("1 does not mean the company made a "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(", or that cash came in. A company that "),
            Piece::Term {
                words: "lost money",
                of: Term::Loss,
            },
            Piece::Said(
                " shows 1 where its operations used up less cash than the loss it reported. ",
            ),
            // Follows from the definition: what the figure leaves out.
            Piece::Said("A small gap counts the same as a large one. "),
            // The record, as the piece says.
            PROFIT_READ,
            // The copy and the record, as the piece says.
            STUDIED,
        ]),
        source: Part::Written(&[
            // The record, "The source".
            PAPER,
            // The copy, §2.3.1, p. 7.
            Piece::Quoted {
                words: "current year's net income before extraordinary items less cash flow from \
                        operations, scaled by beginning of the year total assets",
                cited: PIOTROSKI_PROFITABILITY_CITED,
            },
            Piece::Beside(&[
                Term::NetIncome,
                Term::ExtraordinaryItems,
                Term::OperatingCashFlow,
                Term::ScaledBy,
                Term::TotalAssets,
            ]),
            // The record, "The nine signals, in formula order", 4.
            Piece::Said(". The "),
            Piece::Term {
                words: "signal",
                of: Term::Signal,
            },
            Piece::Said(" is 1 where that comes to less than 0."),
        ]),
        unit: Unit::Signals,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[
            Concept::NetIncome,
            Concept::OperatingCashFlow,
            Concept::TotalAssets,
        ],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            NOT_IN_ONE_CURRENCY,
            ZERO_OPENING_TOTAL_ASSETS,
        ],
    },
    readings: &[None, None, Some(Reading::Opening)],
    derived: piotroski_f_accrual,
};

fn piotroski_f_accrual(computing: &Computing) -> Result<Number, Reasons> {
    let [net_income, operating_cash_flow, opening_total_assets] =
        over_a_year(computing, &PIOTROSKI_F_ACCRUAL)?;
    in_one_currency(&[&accrual_group(computing, &PIOTROSKI_F_ACCRUAL)])?;
    f_accrual(&net_income, &operating_cash_flow, &opening_total_assets)
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::PIOTROSKI_F_ACCRUAL;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PIOTROSKI_F_ACCRUAL.entry;
        assert_eq!(entry.name, "piotroski_f_accrual");
        assert!(!entry.name.contains("common"));
        for words in [
            "One where cash flow from operations over a year divided by total assets at the \
             instant it opens at is above net income over the year divided by the same; zero \
             otherwise.",
            "compares cash flow from operations and net income each scaled by total assets at \
             the instant the year opens at",
        ] {
            assert!(entry.meaning.contains(words), "{words}");
        }
        assert_eq!(entry.unit, Unit::Signals);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [
                Concept::NetIncome,
                Concept::OperatingCashFlow,
                Concept::TotalAssets
            ]
        );
        assert_eq!(
            PIOTROSKI_F_ACCRUAL.readings,
            [None, None, Some(Reading::Opening)]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "not_in_one_currency",
                "zero_opening_total_assets",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &PIOTROSKI_F_ACCRUAL.entry;
        let used = [
            ("cash flow from operations", Term::OperatingCashFlow),
            ("total assets", Term::TotalAssets),
            ("instant", Term::Instant),
            ("net income", Term::NetIncome),
            ("scaled by", Term::ScaledBy),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
