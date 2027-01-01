//! Piotroski's F_ΔROA: one where ROA over a year, net income scaled by total
//! assets at the instant the year opens at, less the same over the year
//! before it, is above zero, and zero otherwise. The signal is formed in
//! `piotroski.rs`, which cites its source, and is stated over a year as
//! `docs/adr/piotroski-signals-and-score.md` fixes it. Each year's ROA is
//! scaled by the balance at the instant that year opens at.
//!
//! Its two groups, each year's ROA, are
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version, and are asked after the year test.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::piotroski::{
    BAD_SIGN, EXTRA_WEEK, GOOD_SIGN, PAPER, PROFIT_READ, STUDIED, ZERO_OPENING_TOTAL_ASSETS,
    ZERO_PRECEDING_OPENING_TOTAL_ASSETS, each_year_a_group, f_delta_roa,
    over_a_year_and_the_year_before,
};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::constants::piotroski::PIOTROSKI_PROFITABILITY_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece};

pub(super) const PIOTROSKI_F_DELTA_ROA: Derivation = Derivation {
    entry: Entry {
        name: "piotroski_f_delta_roa",
        meaning: "One where net income over a year divided by total assets at the instant it \
                  opens at, less the same over the year before it, is above zero; zero \
                  otherwise.",
        meaning_terms: &[Term::NetIncome, Term::TotalAssets, Term::Instant],
        // The record, "The nine signals, in formula order": what it asks.
        plain_name: Part::Written(&[
            Piece::Said("Piotroski's "),
            Piece::Term {
                words: "signal",
                of: Term::Signal,
            },
            Piece::Said(" for a higher "),
            Piece::Term {
                words: "return on assets",
                of: Term::ReturnOnAssets,
            },
        ]),
        measures: Part::Written(&[
            // The record, "The nine signals, in formula order", 2.
            Piece::Said("Whether the company made more "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" for its size than the year before. Its size here is the "),
            Piece::Term {
                words: "total assets",
                of: Term::TotalAssets,
            },
            Piece::Said(" it opened each year with. It is 1 where it did, and 0 where it did not."),
        ]),
        high: Part::Written(&[
            // The record, "The nine signals, in formula order", 2.
            Piece::Said("1 means it made more for its size than the year before."),
            // The copy, §2.3, p. 6.
            GOOD_SIGN,
            // The copy, §2.3.1, p. 7.
            Piece::Said(" He says that "),
            Piece::Quoted {
                words: "a positive earnings trend is suggestive of an improvement in the firm's \
                        underlying ability to generate positive future cash flows",
                cited: PIOTROSKI_PROFITABILITY_CITED,
            },
            Piece::Beside(&[Term::Earnings, Term::CashFlow]),
            Piece::Said("."),
        ]),
        low: Part::Written(&[
            // The record, "The nine signals, in formula order", 2.
            Piece::Said("0 means it made less for its size, or exactly the same."),
            // The copy, §2.3, p. 6.
            BAD_SIGN,
        ]),
        misleads: Part::Written(&[
            // The record, "The proof the implementing tasks bring", the F_ROA
            // row of its flips.
            Piece::Said("1 does not mean the company made a "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(": a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" smaller than the last one gives 1. "),
            // Follows from the definition: what the figure leaves out.
            Piece::Said("A small rise counts the same as a large one. "),
            // The record, as the piece says.
            EXTRA_WEEK,
            PROFIT_READ,
            // The copy and the record, as the piece says.
            STUDIED,
        ]),
        source: Part::Written(&[
            // The record, "The source".
            PAPER,
            // The copy, §2.3.1, p. 7.
            Piece::Quoted {
                words: "the current year's ROA less the prior year's ROA",
                cited: PIOTROSKI_PROFITABILITY_CITED,
            },
            // The copy, §2.3.1, p. 7, where the copy defines ROA.
            Piece::Said(". ROA, "),
            Piece::Term {
                words: "return on assets",
                of: Term::ReturnOnAssets,
            },
            Piece::Said(", is "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" set against the "),
            Piece::Term {
                words: "total assets",
                of: Term::TotalAssets,
            },
            Piece::Said(" the year opened with."),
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
            NOT_IN_ONE_CURRENCY,
            ZERO_OPENING_TOTAL_ASSETS,
            ZERO_PRECEDING_OPENING_TOTAL_ASSETS,
        ],
    },
    readings: &[None, Some(Reading::Opening)],
    derived: piotroski_f_delta_roa,
};

fn piotroski_f_delta_roa(computing: &Computing) -> Result<Number, Reasons> {
    let (
        [net_income, opening_total_assets],
        [preceding_net_income, preceding_opening_total_assets],
    ) = over_a_year_and_the_year_before(computing, &PIOTROSKI_F_DELTA_ROA)?;
    let (this, before) = each_year_a_group(computing, &PIOTROSKI_F_DELTA_ROA)?;
    in_one_currency(&[&this, &before])?;
    f_delta_roa(
        &net_income,
        &opening_total_assets,
        &preceding_net_income,
        &preceding_opening_total_assets,
    )
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::PIOTROSKI_F_DELTA_ROA;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PIOTROSKI_F_DELTA_ROA.entry;
        assert_eq!(entry.name, "piotroski_f_delta_roa");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "One where net income over a year divided by total assets at the instant it opens \
             at, less the same over the year before it, is above zero; zero otherwise."
        );
        assert_eq!(entry.unit, Unit::Signals);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::NetIncome, Concept::TotalAssets]);
        assert_eq!(
            PIOTROSKI_F_DELTA_ROA.readings,
            [None, Some(Reading::Opening)]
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
                "zero_preceding_opening_total_assets",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &PIOTROSKI_F_DELTA_ROA.entry;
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
