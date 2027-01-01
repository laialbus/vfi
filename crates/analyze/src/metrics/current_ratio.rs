//! Current ratio: current assets as a ratio to current liabilities, at one
//! instant.
//!
//! Both are balances `canonical-concepts` v2 states at an instant and applies
//! to an operating filer alone, so the metric reads one row and no other
//! period, and any other kind carries it absent with `input_not_applicable`.
//!
//! Source: the item [`CURRENT_RATIO_CITED`] names.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::liabilities_to_assets::{INVENTED_DAY, ONE_DAY};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Shape, Unit, ZERO_CURRENT_LIABILITIES, declined, read};
use crate::arithmetic::Number;
use crate::constants::financial_ratio_list::CURRENT_RATIO_CITED;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Told};

pub(super) const CURRENT_RATIO: Derivation = Derivation {
    entry: Entry {
        name: "current_ratio",
        meaning: "Current assets over current liabilities at the period's end: what the \
                  business expects to turn into cash within a year for each unit it owes \
                  within one.",
        meaning_terms: &[
            Term::CurrentAssets,
            Term::CurrentLiabilities,
            Term::PeriodEnd,
        ],
        // C, here and below, is "In plain words" of
        // `docs/adr/which-criteria-the-default-composite-weighs.md`. C, the
        // measure's heading.
        plain_name: Part::Written(&[Piece::Said("Current ratio")]),
        // C, "The current ratio", its worked case with it.
        measures: Part::Written(&[
            Piece::Said(
                "What the company has that will turn into cash within a year, divided by the bills \
                 due within a year. ",
            ),
            Piece::Example(Example {
                said: &[
                    Told::Said("For an invented company, $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::CurrentAssets,
                        at: INVENTED_DAY,
                        amount: "1300",
                    }),
                    Told::Said(" against $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::CurrentLiabilities,
                        at: INVENTED_DAY,
                        amount: "1000",
                    }),
                    Told::Said(" due gives "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_DAY,
            }),
        ]),
        // C, "What the default list shows", "The current ratio" and "What the
        // list does not tell you". The last sentence is C's on a figure below
        // 1, at its other end.
        high: Part::Written(&[Piece::Said(
            "In the tool's default ranking, higher is better. That is how the ranking counts this \
             figure, and it is not advice to buy or sell. Above 1, what will come in is more than \
             the bills due soon.",
        )]),
        // C, "The current ratio".
        low: Part::Written(&[Piece::Said(
            "Below 1, the bills due soon are more than what will come in to pay them.",
        )]),
        misleads: Part::Written(&[
            // C, "The current ratio".
            Piece::Said("A very high figure can just mean idle cash. "),
            // Follows from the definition: what the figure leaves out.
            Piece::Said(
                "It does not tell cash in hand from goods not yet sold, and it does not say \
                 whether the cash will come in before the bills fall due. ",
            ),
            // `docs/adr/how-a-ranking-scores-and-orders-companies.md`, "In
            // plain words", "Industries differ", of liquidity alone.
            Piece::Term {
                words: "Industries",
                of: Term::Industry,
            },
            Piece::Said(" differ. A shop and a "),
            Piece::Term {
                words: "utility",
                of: Term::Utility,
            },
            Piece::Said(" have different normal "),
            Piece::Term {
                words: "liquidity",
                of: Term::Liquidity,
            },
            Piece::Said(". "),
            // C, "Who is not on the list", its first item.
            Piece::Term {
                words: "Banks",
                of: Term::Bank,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "insurers",
                of: Term::Insurer,
            },
            Piece::Said(", property trusts ("),
            Piece::Term {
                words: "REITs",
                of: Term::Reit,
            },
            Piece::Said(") and "),
            Piece::Term {
                words: "investment funds",
                of: Term::InvestmentCompany,
            },
            Piece::Said(" have no current ratio, because their "),
            Piece::Term {
                words: "balance sheets",
                of: Term::BalanceSheet,
            },
            Piece::Said(" do not split what is due within a year. "),
            // Follows from the definition: for which company it is blank.
            Piece::Said("Nor has a company with no bills due within a year. "),
            ONE_DAY,
        ]),
        source: Part::Written(&[
            Piece::Said("The CFA Institute's list of financial ratios: "),
            Piece::Quoted {
                words: "Current ratio = Current assets ÷ Current liabilities",
                cited: CURRENT_RATIO_CITED,
            },
            Piece::Beside(&[Term::CurrentAssets, Term::CurrentLiabilities]),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Instant,
        inputs: &[Concept::CurrentAssets, Concept::CurrentLiabilities],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_CURRENT_LIABILITIES],
    },
    readings: &[None, None],
    derived: current_ratio,
};

fn current_ratio(computing: &Computing) -> Result<Number, Reasons> {
    let [current_assets, current_liabilities] = read(computing, &CURRENT_RATIO)?;
    in_one_currency(&[&read_at(computing, &CURRENT_RATIO)])?;
    current_assets
        .divided(&current_liabilities)
        .ok_or_else(|| declined(ZERO_CURRENT_LIABILITIES))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::CURRENT_RATIO;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &CURRENT_RATIO.entry;
        assert_eq!(entry.name, "current_ratio");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Instant);
        assert_eq!(
            entry.inputs,
            [Concept::CurrentAssets, Concept::CurrentLiabilities]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_current_liabilities",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &CURRENT_RATIO.entry;
        let used = [
            ("Current assets", Term::CurrentAssets),
            ("current liabilities", Term::CurrentLiabilities),
            ("period's end", Term::PeriodEnd),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
