//! Piotroski's F_ΔLIQUID: one where the current ratio at the instant a year
//! closes at, current assets divided by current liabilities, is above the same
//! at the instant the year before it closes at, and zero otherwise. The signal
//! is formed in `piotroski.rs`, which cites its source, and is stated over a
//! year as `docs/adr/piotroski-signals-and-score.md` fixes it.
//!
//! Its two groups, each year's current ratio, are
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version, and are asked after the year test.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::piotroski::{
    BAD_SIGN, PAPER, STUDIED, ZERO_PRECEDING_CURRENT_LIABILITIES, each_year_a_group,
    f_delta_liquid, over_a_year_and_the_year_before,
};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit, ZERO_CURRENT_LIABILITIES};
use crate::arithmetic::Number;
use crate::constants::piotroski::PIOTROSKI_FUNDS_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece};

pub(super) const PIOTROSKI_F_DELTA_LIQUID: Derivation = Derivation {
    entry: Entry {
        name: "piotroski_f_delta_liquid",
        meaning: "One where current assets divided by current liabilities, each at the instant \
                  a year closes at, is above the same at the instant the year before it closes \
                  at; zero otherwise.",
        meaning_terms: &[Term::CurrentAssets, Term::CurrentLiabilities, Term::Instant],
        // The record, "The nine signals, in formula order": what it asks.
        plain_name: Part::Written(&[
            Piece::Said("Piotroski's "),
            Piece::Term {
                words: "signal",
                of: Term::Signal,
            },
            Piece::Said(" for a higher "),
            Piece::Term {
                words: "current ratio",
                of: Term::CurrentRatio,
            },
        ]),
        measures: Part::Written(&[
            // The record, "The nine signals, in formula order", 8. The copy,
            // §2.3.2, p. 8.
            Piece::Said(
                "Whether the company ended the year better able to pay its near bills than it \
                 ended the year before. ",
            ),
            // `docs/adr/which-criteria-the-default-composite-weighs.md`, "In
            // plain words", of the current ratio.
            Piece::Said(
                "It sets what will turn into cash within a year against the bills due within a \
                 year. ",
            ),
            // The record, "The nine signals, in formula order", 8.
            Piece::Said("It is 1 where that ratio rose, and 0 where it did not."),
        ]),
        high: Part::Written(&[
            // The record, "The nine signals, in formula order", 8. The copy,
            // §2.3.2, p. 8.
            Piece::Said("1 means the ratio rose. Piotroski calls that "),
            // The copy, §2.3.2, p. 8.
            Piece::Quoted {
                words: "a good signal about the firm's ability to service current debt \
                        obligations",
                cited: PIOTROSKI_FUNDS_CITED,
            },
            Piece::Beside(&[Term::Debt]),
            Piece::Said("."),
        ]),
        low: Part::Written(&[
            // The record, "The nine signals, in formula order", 8.
            Piece::Said("0 means the ratio fell, or stayed exactly the same."),
            // The copy, §2.3, p. 6.
            BAD_SIGN,
        ]),
        misleads: Part::Written(&[
            // Follows from the definition: what the figure leaves out, and
            // which period it reads.
            Piece::Said(
                "It says the ratio rose, and not that it is high enough: it can be 1 where the \
                 bills due are still more than what will come in to pay them. A small rise counts \
                 the same as a large one. It reads the last day of each year, and no day between. \
                 ",
            ),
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
            Piece::Said(", for which the tool reads no "),
            Piece::Term {
                words: "current assets",
                of: Term::CurrentAssets,
            },
            Piece::Said(" and no "),
            Piece::Term {
                words: "current liabilities",
                of: Term::CurrentLiabilities,
            },
            Piece::Said(". "),
            // The copy and the record, as the piece says.
            STUDIED,
        ]),
        source: Part::Written(&[
            // The record, "The source".
            PAPER,
            // The copy, §2.3.2, p. 8.
            Piece::Quoted {
                words: "the historical change in the firm's current ratio between the current and \
                        prior year",
                cited: PIOTROSKI_FUNDS_CITED,
            },
            Piece::Beside(&[Term::CurrentRatio]),
            Piece::Said("."),
        ]),
        unit: Unit::Signals,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::CurrentAssets, Concept::CurrentLiabilities],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            NOT_IN_ONE_CURRENCY,
            ZERO_CURRENT_LIABILITIES,
            ZERO_PRECEDING_CURRENT_LIABILITIES,
        ],
    },
    readings: &[Some(Reading::Closing), Some(Reading::Closing)],
    derived: piotroski_f_delta_liquid,
};

fn piotroski_f_delta_liquid(computing: &Computing) -> Result<Number, Reasons> {
    let (
        [current_assets, current_liabilities],
        [preceding_current_assets, preceding_current_liabilities],
    ) = over_a_year_and_the_year_before(computing, &PIOTROSKI_F_DELTA_LIQUID)?;
    let (this, before) = each_year_a_group(computing, &PIOTROSKI_F_DELTA_LIQUID)?;
    in_one_currency(&[&this, &before])?;
    f_delta_liquid(
        &current_assets,
        &current_liabilities,
        &preceding_current_assets,
        &preceding_current_liabilities,
    )
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::PIOTROSKI_F_DELTA_LIQUID;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PIOTROSKI_F_DELTA_LIQUID.entry;
        assert_eq!(entry.name, "piotroski_f_delta_liquid");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "One where current assets divided by current liabilities, each at the instant a year \
             closes at, is above the same at the instant the year before it closes at; zero \
             otherwise."
        );
        assert_eq!(entry.unit, Unit::Signals);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [Concept::CurrentAssets, Concept::CurrentLiabilities]
        );
        assert_eq!(
            PIOTROSKI_F_DELTA_LIQUID.readings,
            [Some(Reading::Closing), Some(Reading::Closing)]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "not_in_one_currency",
                "zero_current_liabilities",
                "zero_preceding_current_liabilities",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &PIOTROSKI_F_DELTA_LIQUID.entry;
        let used = [
            ("current assets", Term::CurrentAssets),
            ("current liabilities", Term::CurrentLiabilities),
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
