//! Piotroski's F_ΔTURN: one where the asset turnover over a year, revenue
//! scaled by total assets at the instant the year opens at, less the same
//! over the year before it, is above zero, and zero otherwise. The signal is
//! formed in `piotroski.rs`, which cites its source and names Table 1's
//! average beside it, and is stated over a year as
//! `docs/adr/piotroski-signals-and-score.md` fixes it. Each year's turnover
//! is scaled by the balance at the instant that year opens at.
//!
//! Its two groups, each year's turnover, are
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version, and are asked after the year test.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::piotroski::{
    BAD_SIGN, EXTRA_WEEK, GOOD_SIGN, PAPER, STUDIED, ZERO_OPENING_TOTAL_ASSETS,
    ZERO_PRECEDING_OPENING_TOTAL_ASSETS, each_year_a_group, f_delta_turn,
    over_a_year_and_the_year_before,
};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::constants::piotroski::PIOTROSKI_EFFICIENCY_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece};

pub(super) const PIOTROSKI_F_DELTA_TURN: Derivation = Derivation {
    entry: Entry {
        name: "piotroski_f_delta_turn",
        meaning: "One where revenue over a year divided by total assets at the instant it \
                  opens at, less the same over the year before it, is above zero; zero \
                  otherwise.",
        meaning_terms: &[Term::Revenue, Term::TotalAssets, Term::Instant],
        // The record, "The nine signals, in formula order": what it asks.
        plain_name: Part::Written(&[
            Piece::Said("Piotroski's "),
            Piece::Term {
                words: "signal",
                of: Term::Signal,
            },
            Piece::Said(" for a higher "),
            Piece::Term {
                words: "asset turnover",
                of: Term::AssetTurnover,
            },
        ]),
        measures: Part::Written(&[
            // The record, "The nine signals, in formula order", 6.
            Piece::Said(
                "Whether the company sold more for its size than the year before. Its size here is \
                 the ",
            ),
            Piece::Term {
                words: "total assets",
                of: Term::TotalAssets,
            },
            Piece::Said(" it opened each year with. It is 1 where it did, and 0 where it did not."),
        ]),
        high: Part::Written(&[
            // The record, "The nine signals, in formula order", 6.
            Piece::Said("1 means it sold more for its size than the year before."),
            // The copy, §2.3, p. 6.
            GOOD_SIGN,
            // The copy, §2.3.3, p. 8.
            Piece::Said(" He says it "),
            Piece::Quoted {
                words: "signifies greater productivity from the asset base",
                cited: PIOTROSKI_EFFICIENCY_CITED,
            },
            Piece::Said(", and that it can come from "),
            Piece::Quoted {
                words: "more efficient operations (fewer assets generating the same levels of \
                        sales) or an increase in sales",
                cited: PIOTROSKI_EFFICIENCY_CITED,
            },
            Piece::Beside(&[Term::Revenue]),
            Piece::Said("."),
        ]),
        low: Part::Written(&[
            // The record, "The nine signals, in formula order", 6.
            Piece::Said("0 means it sold less for its size, or exactly the same."),
            // The copy, §2.3, p. 6.
            BAD_SIGN,
        ]),
        misleads: Part::Written(&[
            // Follows from the definition: what the figure leaves out.
            Piece::Said("It says nothing of "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(": a company can sell more and "),
            Piece::Term {
                words: "lose money",
                of: Term::Loss,
            },
            Piece::Said(" on it. A small rise counts the same as a large one. "),
            // The record, as the piece says.
            EXTRA_WEEK,
            // The record, "Where the copy and the accepted records do not say
            // one thing".
            Piece::Said("Piotroski's paper sets "),
            Piece::Term {
                words: "sales",
                of: Term::Revenue,
            },
            Piece::Said(
                " against the assets a year opens with in its text, and against the year's average \
                 in a table. The tool follows the text, and the average can give another answer. ",
            ),
            // The copy and the record, as the piece says.
            STUDIED,
        ]),
        source: Part::Written(&[
            // The record, "The source".
            PAPER,
            // The copy, §2.3.3, p. 8.
            Piece::Quoted {
                words: "the firm's current year asset turnover ratio (total sales scaled by \
                        beginning of the year total assets) less the prior year's asset turnover \
                        ratio",
                cited: PIOTROSKI_EFFICIENCY_CITED,
            },
            Piece::Beside(&[
                Term::AssetTurnover,
                Term::Revenue,
                Term::ScaledBy,
                Term::TotalAssets,
            ]),
            Piece::Said("."),
        ]),
        unit: Unit::Signals,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::Revenue, Concept::TotalAssets],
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
    derived: piotroski_f_delta_turn,
};

fn piotroski_f_delta_turn(computing: &Computing) -> Result<Number, Reasons> {
    let ([revenue, opening_total_assets], [preceding_revenue, preceding_opening_total_assets]) =
        over_a_year_and_the_year_before(computing, &PIOTROSKI_F_DELTA_TURN)?;
    let (this, before) = each_year_a_group(computing, &PIOTROSKI_F_DELTA_TURN)?;
    in_one_currency(&[&this, &before])?;
    f_delta_turn(
        &revenue,
        &opening_total_assets,
        &preceding_revenue,
        &preceding_opening_total_assets,
    )
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::PIOTROSKI_F_DELTA_TURN;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PIOTROSKI_F_DELTA_TURN.entry;
        assert_eq!(entry.name, "piotroski_f_delta_turn");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "One where revenue over a year divided by total assets at the instant it opens at, \
             less the same over the year before it, is above zero; zero otherwise."
        );
        assert_eq!(entry.unit, Unit::Signals);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::Revenue, Concept::TotalAssets]);
        assert_eq!(
            PIOTROSKI_F_DELTA_TURN.readings,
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
        let entry = &PIOTROSKI_F_DELTA_TURN.entry;
        let used = [
            ("revenue", Term::Revenue),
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
