//! Asset turnover: revenue over a duration as a multiple of the average of
//! total assets at the instants the duration opens and closes at.
//!
//! Revenue is a flow `canonical-concepts` v2 states at a duration, and total
//! assets a balance it states at an instant; both apply to every kind of
//! filer. So the metric is stated at the duration, reads revenue at its row,
//! and reads total assets averaged, which
//! `docs/adr/which-other-period-a-metric-reads.md` fixes for asset turnover in
//! its table.
//!
//! Source: the origin and the item [`ASSET_TURNOVER_CITED`] names.
//!
//! Its one group, every amount it reads, each balance at both instants, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::return_on_assets::{INVENTED_CLOSING_ASSETS, INVENTED_OPENING_ASSETS, INVENTED_YEAR};
use super::{
    Computing, Derivation, Entry, Reading, Shape, Unit, ZERO_AVERAGE_TOTAL_ASSETS, declined, read,
};
use crate::arithmetic::Number;
use crate::constants::financial_ratio_list::ASSET_TURNOVER_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Told};

pub(super) const ASSET_TURNOVER: Derivation = Derivation {
    entry: Entry {
        name: "asset_turnover",
        meaning: "Revenue over the duration, divided by the average of total assets at the \
                  instants it opens and closes at: how many times over the business turned \
                  what it held into revenue.",
        meaning_terms: &[
            Term::Revenue,
            Term::Duration,
            Term::TotalAssets,
            Term::Instant,
        ],
        // The period record, "Which reading each metric reads", its table.
        plain_name: Part::Written(&[Piece::Said("Asset turnover")]),
        measures: Part::Written(&[
            // The `meaning` above, said for each dollar as C says a return on
            // assets.
            Piece::Said("The year's "),
            Piece::Term {
                words: "sales",
                of: Term::Revenue,
            },
            Piece::Said(" for each dollar the company owns. "),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company owns $"),
                    Told::Shown(INVENTED_OPENING_ASSETS),
                    Told::Said(" at the start of the year and $"),
                    Told::Shown(INVENTED_CLOSING_ASSETS),
                    Told::Said(" at the end, and has sales of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::Revenue,
                        at: INVENTED_YEAR,
                        amount: "1500",
                    }),
                    Told::Said(". Its asset turnover is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // The plain-words record's review, its third condition: no record and
        // no source opened says, here and in the low figure.
        high: Part::Written(&[
            Piece::Said(
                "The tool does not know how to read a high figure. No source it has read says. ",
            ),
            // `docs/adr/piotroski-signals-and-score.md`, "The nine signals, in
            // formula order", 6.
            Piece::Said(
                "Piotroski speaks of a rise from one year to the next, and the tool shows that as \
                 a ",
            ),
            Piece::Term {
                words: "signal",
                of: Term::Signal,
            },
            Piece::Said(" of its own."),
        ]),
        low: Part::Written(&[Piece::Said(
            "The tool does not know how to read a low figure. No source it has read says.",
        )]),
        misleads: Part::Written(&[
            // `docs/adr/altman-z-score.md`, on X5 as no metric of its own,
            // which quotes page 12 of the copy that record read.
            Piece::Said("It varies widely from one "),
            Piece::Term {
                words: "industry",
                of: Term::Industry,
            },
            Piece::Said(" to another. The paper the tool takes "),
            Piece::Term {
                words: "Altman's score",
                of: Term::AltmanZScore,
            },
            Piece::Said(" from says so. "),
            // Follows from the definition: what the figure leaves out.
            Piece::Said("It counts "),
            Piece::Term {
                words: "sales",
                of: Term::Revenue,
            },
            Piece::Said(" and not what they cost, so a company that makes a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" can still show a high figure. "),
            // `docs/adr/canonical-concepts-open-questions.md`, "What
            // `revenue` names for a `bank` and an `insurer`".
            Piece::Said("Sales are not the same thing for every kind of company. For a "),
            Piece::Term {
                words: "bank",
                of: Term::Bank,
            },
            Piece::Said(" they are the interest it earns less the "),
            Piece::Term {
                words: "interest",
                of: Term::InterestExpense,
            },
            Piece::Said(" it pays, together with its other income. "),
            // As `A_QUARTER_BESIDE_A_YEAR` in `return_on_assets.rs`, of sales.
            Piece::Said("The tool works this out for a "),
            Piece::Term {
                words: "quarter",
                of: Term::Quarter,
            },
            Piece::Said(
                " as well as for a year. A quarter's figure counts only that quarter's sales, so \
                 comparing it with a year's misleads. ",
            ),
            // Follows from the definition: which period it reads.
            Piece::Said(
                "What the company owns is the average of the start and the end of the period, so \
                 a change that came and went in between is not seen.",
            ),
        ]),
        source: Part::Written(&[
            Piece::Said("The CFA Institute's list of financial ratios: "),
            Piece::Quoted {
                words: "Total asset turnover ratio = Total revenue ÷ Average total assets",
                cited: ASSET_TURNOVER_CITED,
            },
            Piece::Beside(&[Term::Revenue, Term::TotalAssets]),
        ]),
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::Revenue, Concept::TotalAssets],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            ZERO_AVERAGE_TOTAL_ASSETS,
            START_NOT_A_DATE,
        ],
    },
    readings: &[None, Some(Reading::Averaged)],
    derived: asset_turnover,
};

fn asset_turnover(computing: &Computing) -> Result<Number, Reasons> {
    let [revenue, average_total_assets] = read(computing, &ASSET_TURNOVER)?;
    in_one_currency(&[&read_at(computing, &ASSET_TURNOVER)])?;
    revenue
        .divided(&average_total_assets)
        .ok_or_else(|| declined(ZERO_AVERAGE_TOTAL_ASSETS))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::ASSET_TURNOVER;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &ASSET_TURNOVER.entry;
        assert_eq!(entry.name, "asset_turnover");
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::Revenue, Concept::TotalAssets]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_average_total_assets",
                "start_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &ASSET_TURNOVER.entry;
        let used = [
            ("Revenue", Term::Revenue),
            ("duration", Term::Duration),
            ("total assets", Term::TotalAssets),
            ("instants", Term::Instant),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
