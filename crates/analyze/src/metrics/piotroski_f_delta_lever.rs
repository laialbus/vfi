//! Piotroski's F_ΔLEVER: one where long-term debt at the instant a year closes
//! at, scaled by the average of total assets at the instants it opens and
//! closes at, fell from the same over the year before it, and zero otherwise.
//! The signal is formed in `piotroski.rs`, which cites its source and argues
//! that an unchanged ratio gives zero, and is stated over a year as
//! `docs/adr/piotroski-signals-and-score.md` fixes it. Total assets at the
//! instant the year opens at are also the year before's at its close, and are
//! read once.
//!
//! Its one group, every amount it reads at both years, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version, and is asked after the year test. The balance at the
//! instant the year opens at stands in both years' averages and ties them.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::piotroski::{
    GOOD_SIGN, PAPER, STUDIED, ZERO_PRECEDING_AVERAGE_TOTAL_ASSETS, both_years_a_group,
    f_delta_lever, over_a_year_and_the_year_before_averaged,
};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit, ZERO_AVERAGE_TOTAL_ASSETS};
use crate::arithmetic::Number;
use crate::constants::piotroski::PIOTROSKI_FUNDS_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece};

pub(super) const PIOTROSKI_F_DELTA_LEVER: Derivation = Derivation {
    entry: Entry {
        name: "piotroski_f_delta_lever",
        meaning: "One where long-term debt, without its current portion, at the instant a year \
                  closes at, divided by the average of total assets at the instants it opens \
                  and closes at, fell from the same over the year before it; zero otherwise, \
                  and an unchanged ratio gives zero.",
        meaning_terms: &[
            Term::LongTermDebt,
            Term::CurrentPortion,
            Term::Instant,
            Term::TotalAssets,
        ],
        // The record, "The nine signals, in formula order": what it asks.
        plain_name: Part::Written(&[
            Piece::Said("Piotroski's "),
            Piece::Term {
                words: "signal",
                of: Term::Signal,
            },
            Piece::Said(" for less "),
            Piece::Term {
                words: "long-term debt",
                of: Term::LongTermDebt,
            },
        ]),
        measures: Part::Written(&[
            // The record, "The nine signals, in formula order", 7. The record,
            // "ΔLEVER: the current portion of long-term debt".
            Piece::Said("Whether the company's "),
            Piece::Term {
                words: "long-term debt",
                of: Term::LongTermDebt,
            },
            Piece::Said(" fell over the year, set against its "),
            Piece::Term {
                words: "total assets",
                of: Term::TotalAssets,
            },
            Piece::Said(". "),
            Piece::Term {
                words: "Debt due within a year",
                of: Term::ShortTermDebt,
            },
            Piece::Said(" is not counted. It is 1 where it fell, and 0 where it did not."),
        ]),
        high: Part::Written(&[
            // The record, "The nine signals, in formula order", 7.
            Piece::Said("1 means "),
            Piece::Term {
                words: "long-term debt",
                of: Term::LongTermDebt,
            },
            Piece::Said(" became smaller against the company's assets."),
            // The copy, §2.3, p. 6.
            GOOD_SIGN,
        ]),
        low: Part::Written(&[
            // The record, "The nine signals, in formula order", 7. The copy,
            // §2.3.2, p. 8.
            Piece::Said(
                "0 means it became larger, or stayed the same. Piotroski counts a rise as a bad \
                 sign: ",
            ),
            // The copy, §2.3.2, p. 8.
            Piece::Quoted {
                words: "an increase in long-term debt is likely to place additional constraints \
                        on the firm's financial flexibility",
                cited: PIOTROSKI_FUNDS_CITED,
            },
            Piece::Beside(&[Term::LongTermDebt]),
            // The record, "An unchanged ratio gives zero" and "What it costs".
            Piece::Said(
                ". His paper does not say what an unchanged figure means, and giving it 0 is the \
                 tool's choice. So a company with no ",
            ),
            Piece::Term {
                words: "long-term debt",
                of: Term::LongTermDebt,
            },
            Piece::Said(" gets 0, and for it 0 is not a sign of more "),
            Piece::Term {
                words: "debt",
                of: Term::Debt,
            },
            Piece::Said("."),
        ]),
        misleads: Part::Written(&[
            // The record, "ΔLEVER: the current portion of long-term debt".
            Piece::Said("It can flatter a company in trouble. When "),
            Piece::Term {
                words: "long-term debt",
                of: Term::LongTermDebt,
            },
            Piece::Said(" comes due within the year, or a broken promise to "),
            Piece::Term {
                words: "lenders",
                of: Term::Lender,
            },
            Piece::Said(" makes all of it due, it leaves this figure, and the "),
            Piece::Term {
                words: "signal",
                of: Term::Signal,
            },
            Piece::Said(
                " can read 1 though the company owes as much as before. Piotroski's own figure \
                 still counts that ",
            ),
            Piece::Term {
                words: "debt",
                of: Term::Debt,
            },
            Piece::Said(". The tool cannot tell it apart from other "),
            Piece::Term {
                words: "short-term borrowing",
                of: Term::ShortTermDebt,
            },
            Piece::Said(
                ". Moving debt the other way, from due soon to due later, can read as a rise. ",
            ),
            // Follows from the definition: what the figure leaves out.
            Piece::Said(
                "It is set against assets, so it can be 1 where the debt grew and the assets grew \
                 faster. ",
            ),
            // The record, "What no check can see", a debt-free filer.
            Piece::Said(
                "Where the tool reads no figure for long-term debt, the signal is blank and not \
                 0. ",
            ),
            // The copy and the record, as the piece says.
            STUDIED,
        ]),
        source: Part::Written(&[
            // The record, "The source".
            PAPER,
            // The copy, §2.3.2, p. 8.
            Piece::Quoted {
                words: "the historical change in the ratio of total long-term debt to average \
                        total assets",
                cited: PIOTROSKI_FUNDS_CITED,
            },
            Piece::Beside(&[Term::LongTermDebt, Term::TotalAssets]),
            Piece::Said("."),
        ]),
        unit: Unit::Signals,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::LongTermDebt, Concept::TotalAssets],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            NOT_IN_ONE_CURRENCY,
            ZERO_AVERAGE_TOTAL_ASSETS,
            ZERO_PRECEDING_AVERAGE_TOTAL_ASSETS,
        ],
    },
    readings: &[Some(Reading::Closing), Some(Reading::Averaged)],
    derived: piotroski_f_delta_lever,
};

fn piotroski_f_delta_lever(computing: &Computing) -> Result<Number, Reasons> {
    let (
        [long_term_debt, average_total_assets],
        [preceding_long_term_debt, preceding_average_total_assets],
    ) = over_a_year_and_the_year_before_averaged(computing, &PIOTROSKI_F_DELTA_LEVER)?;
    in_one_currency(&[&both_years_a_group(computing, &PIOTROSKI_F_DELTA_LEVER)?])?;
    f_delta_lever(
        &long_term_debt,
        &average_total_assets,
        &preceding_long_term_debt,
        &preceding_average_total_assets,
    )
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::PIOTROSKI_F_DELTA_LEVER;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PIOTROSKI_F_DELTA_LEVER.entry;
        assert_eq!(entry.name, "piotroski_f_delta_lever");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "One where long-term debt, without its current portion, at the instant a year closes \
             at, divided by the average of total assets at the instants it opens and closes at, \
             fell from the same over the year before it; zero otherwise, and an unchanged ratio \
             gives zero."
        );
        assert_eq!(entry.unit, Unit::Signals);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::LongTermDebt, Concept::TotalAssets]);
        assert_eq!(
            PIOTROSKI_F_DELTA_LEVER.readings,
            [Some(Reading::Closing), Some(Reading::Averaged)]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "not_in_one_currency",
                "zero_average_total_assets",
                "zero_preceding_average_total_assets",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &PIOTROSKI_F_DELTA_LEVER.entry;
        let used = [
            ("long-term debt", Term::LongTermDebt),
            ("current portion", Term::CurrentPortion),
            ("instant", Term::Instant),
            ("total assets", Term::TotalAssets),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
