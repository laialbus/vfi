//! Piotroski's F_ΔMARGIN: one where the gross margin over a year, gross
//! profit as a fraction of revenue, less the same over the year before it,
//! is above zero, and zero otherwise. The signal is formed in
//! `piotroski.rs`, which cites its source, and is stated over a year as
//! `docs/adr/piotroski-signals-and-score.md` fixes it. It reads no balance.
//!
//! Its two groups, each year's margin, are
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version, and are asked after the year test.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::piotroski::{
    BAD_SIGN, GOOD_SIGN, PAPER, STUDIED, ZERO_PRECEDING_REVENUE, each_year_a_group, f_delta_margin,
    over_a_year_and_the_year_before,
};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Shape, Unit, ZERO_REVENUE};
use crate::arithmetic::Number;
use crate::constants::piotroski::PIOTROSKI_EFFICIENCY_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece};

pub(super) const PIOTROSKI_F_DELTA_MARGIN: Derivation = Derivation {
    entry: Entry {
        name: "piotroski_f_delta_margin",
        meaning: "One where gross profit over a year divided by revenue over it, less the same \
                  over the year before it, is above zero; zero otherwise.",
        meaning_terms: &[Term::GrossProfit, Term::Revenue],
        // The record, "The nine signals, in formula order": what it asks.
        plain_name: Part::Written(&[
            Piece::Said("Piotroski's "),
            Piece::Term {
                words: "signal",
                of: Term::Signal,
            },
            Piece::Said(" for a higher "),
            Piece::Term {
                words: "gross margin",
                of: Term::GrossMargin,
            },
        ]),
        measures: Part::Written(&[
            // The record, "The nine signals, in formula order", 5.
            Piece::Said("Whether the company kept a larger share of its "),
            Piece::Term {
                words: "sales",
                of: Term::Revenue,
            },
            Piece::Said(" as "),
            Piece::Term {
                words: "gross profit",
                of: Term::GrossProfit,
            },
            Piece::Said(" than the year before. "),
            // The copy, Table 1 (continued), "Variable definitions", p. 13:
            // "net sales less cost of good sold".
            Piece::Said("Gross profit is its sales less what the goods it sold had cost. "),
            // The record, "The nine signals, in formula order", 5.
            Piece::Said("It is 1 where it did, and 0 where it did not."),
        ]),
        high: Part::Written(&[
            // The record, "The nine signals, in formula order", 5.
            Piece::Said("1 means the share grew."),
            // The copy, §2.3, p. 6.
            GOOD_SIGN,
            // The copy, §2.3.3, p. 8.
            Piece::Said(" He writes: "),
            Piece::Quoted {
                words: "An improvement in margins signifies a potential improvement in factor \
                        costs, a reduction in inventory costs, or a rise in the price of the \
                        firm's product.",
                cited: PIOTROSKI_EFFICIENCY_CITED,
            },
            Piece::Beside(&[Term::Margin, Term::Inventory]),
        ]),
        low: Part::Written(&[
            // The record, "The nine signals, in formula order", 5.
            Piece::Said("0 means the share shrank, or stayed exactly the same."),
            // The copy, §2.3, p. 6.
            BAD_SIGN,
        ]),
        misleads: Part::Written(&[
            // Follows from the definition: what the figure leaves out.
            Piece::Said("It compares shares and not amounts, so it can be 1 in a year when "),
            Piece::Term {
                words: "sales",
                of: Term::Revenue,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "gross profit",
                of: Term::GrossProfit,
            },
            Piece::Said(" both fell. A small rise counts the same as a large one. "),
            // The record, "By kind".
            Piece::Said("There is no figure for "),
            Piece::Term {
                words: "banks",
                of: Term::Bank,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "insurers",
                of: Term::Insurer,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "investment companies",
                of: Term::InvestmentCompany,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "REITs",
                of: Term::Reit,
            },
            Piece::Said(", for which the tool reads no gross profit. "),
            // The copy and the record, as the piece says.
            STUDIED,
        ]),
        source: Part::Written(&[
            // The record, "The source".
            PAPER,
            // The copy, §2.3.3, p. 8.
            Piece::Quoted {
                words: "the firm's current gross margin ratio (gross margin scaled by total \
                        sales) less the prior year's gross margin ratio",
                cited: PIOTROSKI_EFFICIENCY_CITED,
            },
            Piece::Beside(&[Term::GrossMargin, Term::ScaledBy, Term::Revenue]),
            Piece::Said("."),
        ]),
        unit: Unit::Signals,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::GrossProfit, Concept::Revenue],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            NOT_IN_ONE_CURRENCY,
            ZERO_REVENUE,
            ZERO_PRECEDING_REVENUE,
        ],
    },
    readings: &[None, None],
    derived: piotroski_f_delta_margin,
};

fn piotroski_f_delta_margin(computing: &Computing) -> Result<Number, Reasons> {
    let ([gross_profit, revenue], [preceding_gross_profit, preceding_revenue]) =
        over_a_year_and_the_year_before(computing, &PIOTROSKI_F_DELTA_MARGIN)?;
    let (this, before) = each_year_a_group(computing, &PIOTROSKI_F_DELTA_MARGIN)?;
    in_one_currency(&[&this, &before])?;
    f_delta_margin(
        &gross_profit,
        &revenue,
        &preceding_gross_profit,
        &preceding_revenue,
    )
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::PIOTROSKI_F_DELTA_MARGIN;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PIOTROSKI_F_DELTA_MARGIN.entry;
        assert_eq!(entry.name, "piotroski_f_delta_margin");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "One where gross profit over a year divided by revenue over it, less the same over \
             the year before it, is above zero; zero otherwise."
        );
        assert_eq!(entry.unit, Unit::Signals);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::GrossProfit, Concept::Revenue]);
        assert_eq!(PIOTROSKI_F_DELTA_MARGIN.readings, [None, None]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "not_in_one_currency",
                "zero_revenue",
                "zero_preceding_revenue",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &PIOTROSKI_F_DELTA_MARGIN.entry;
        let used = [
            ("gross profit", Term::GrossProfit),
            ("revenue", Term::Revenue),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
