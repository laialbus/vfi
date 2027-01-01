//! Piotroski's F_ROA: one where net income over a year, scaled by total
//! assets at the instant the year opens at, is above zero, and zero
//! otherwise. The signal is formed in `piotroski.rs`, which cites its source,
//! and is stated over a year as `docs/adr/piotroski-signals-and-score.md`
//! fixes it. It reads the year alone, and nothing of the year before.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::piotroski::{
    BAD_SIGN, GOOD_SIGN, PAPER, PROFIT_READ, STUDIED, ZERO_OPENING_TOTAL_ASSETS, f_roa, over_a_year,
};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::constants::piotroski::PIOTROSKI_PROFITABILITY_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece};

pub(super) const PIOTROSKI_F_ROA: Derivation = Derivation {
    entry: Entry {
        name: "piotroski_f_roa",
        meaning: "One where net income over a year divided by total assets at the instant it \
                  opens at is above zero; zero otherwise.",
        meaning_terms: &[Term::NetIncome, Term::TotalAssets, Term::Instant],
        // The record, "The nine signals, in formula order": what it asks.
        plain_name: Part::Written(&[
            Piece::Said("Piotroski's "),
            Piece::Term {
                words: "signal",
                of: Term::Signal,
            },
            Piece::Said(" for a "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
        ]),
        measures: Part::Written(&[
            // The record, "The nine signals, in formula order", 1.
            Piece::Said("Whether the company made a "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" over the year. It is 1 where it did, and 0 where it did not."),
        ]),
        high: Part::Written(&[
            // The record, "The nine signals, in formula order", 1.
            Piece::Said("1 means the company made a "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said("."),
            // The copy, §2.3, p. 6.
            GOOD_SIGN,
            // The copy, §2.3.1, p. 7.
            Piece::Said(" He says that "),
            Piece::Quoted {
                words: "any firm currently generating positive cash flow or profits is \
                        demonstrating a capacity to generate funds through operating activities",
                cited: PIOTROSKI_PROFITABILITY_CITED,
            },
            Piece::Beside(&[Term::CashFlow, Term::OperatingCashFlow, Term::Profit]),
            Piece::Said("."),
        ]),
        low: Part::Written(&[
            // The record, "The nine signals, in formula order", 1.
            Piece::Said("0 means it made no "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(": a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(", or exactly nothing."),
            // The copy, §2.3, p. 6.
            BAD_SIGN,
        ]),
        misleads: Part::Written(&[
            // Follows from the definition: what the figure leaves out, and
            // which period it reads.
            Piece::Said("A small "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(
                " counts the same as a large one. It reads this year alone, so it does not say \
                 whether the profit is growing. ",
            ),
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
                words: "I define ROA and CFO as net income before extraordinary items and cash \
                        flow from operations, respectively, scaled by beginning of the year total \
                        assets.",
                cited: PIOTROSKI_PROFITABILITY_CITED,
            },
            Piece::Beside(&[
                Term::NetIncome,
                Term::ExtraordinaryItems,
                Term::OperatingCashFlow,
                Term::ScaledBy,
                Term::TotalAssets,
            ]),
        ]),
        unit: Unit::Signals,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::NetIncome, Concept::TotalAssets],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            ZERO_OPENING_TOTAL_ASSETS,
        ],
    },
    readings: &[None, Some(Reading::Opening)],
    derived: piotroski_f_roa,
};

fn piotroski_f_roa(computing: &Computing) -> Result<Number, Reasons> {
    let [net_income, opening_total_assets] = over_a_year(computing, &PIOTROSKI_F_ROA)?;
    f_roa(&net_income, &opening_total_assets)
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::PIOTROSKI_F_ROA;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PIOTROSKI_F_ROA.entry;
        assert_eq!(entry.name, "piotroski_f_roa");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "One where net income over a year divided by total assets at the instant it opens \
             at is above zero; zero otherwise."
        );
        assert_eq!(entry.unit, Unit::Signals);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::NetIncome, Concept::TotalAssets]);
        assert_eq!(PIOTROSKI_F_ROA.readings, [None, Some(Reading::Opening)]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "zero_opening_total_assets",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &PIOTROSKI_F_ROA.entry;
        let used = [
            ("net income", Term::NetIncome),
            ("total assets", Term::TotalAssets),
            ("instant", Term::Instant),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
