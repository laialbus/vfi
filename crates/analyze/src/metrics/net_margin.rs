//! Net margin: net income as a fraction of revenue, over one period.
//!
//! Both are flows `canonical-concepts` v2 states at a duration and applies to
//! every kind of filer, so the metric reads one row and no other period, and
//! is computed for a bank, an insurer and an investment company alike. A net
//! loss is a value that gives a negative figure.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::gross_margin::{DEFINED_IN_MANY_WAYS, HIS_ATTEMPT, NET_MARGIN_CITED};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::return_on_assets::A_DISCONTINUED_BUSINESS_COUNTED;
use super::{Computing, Derivation, Entry, Shape, Unit, ZERO_REVENUE, declined, read};
use crate::arithmetic::Number;
use crate::words::{Dated, Example, Invented, Part, Piece, Told};

/// The year the example is worked over.
const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

pub(super) const NET_MARGIN: Derivation = Derivation {
    entry: Entry {
        name: "net_margin",
        meaning: "Net income over revenue for the period: the fraction of each unit of \
                  revenue left as profit once every cost, interest and tax is met.",
        meaning_terms: &[],
        // The page `gross_margin` names, here and below, row "Net Margin".
        plain_name: Part::Written(&[Piece::Said("Net margin")]),
        measures: Part::Written(&[
            // The same row, what it measures.
            Piece::Said(
                "What part of its sales a company keeps as profit after every cost, interest \
                 and taxes included. ",
            ),
            // The form, net income over sales, at a net loss.
            Piece::Said("It is below 0 when the company made a loss. "),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company with sales of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::Revenue,
                        at: INVENTED_YEAR,
                        amount: "1000",
                    }),
                    Told::Said(" and a net income of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::NetIncome,
                        at: INVENTED_YEAR,
                        amount: "80",
                    }),
                    Told::Said(" has a net margin of "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // The same row, its note.
        high: Part::Written(&[
            Piece::Said(
                "Damodaran reads net margin as a reflection of how a company sets its prices. \
                 By his account some companies ",
            ),
            Piece::Quoted {
                words: "go for high-margin, low volume strategies",
                cited: NET_MARGIN_CITED,
            },
            Piece::Said(": they keep more of each sale and sell less."),
        ]),
        // The same row, its note.
        low: Part::Written(&[
            Piece::Said(
                "Damodaran reads net margin as a reflection of how a company sets its prices. \
                 By his account some companies ",
            ),
            Piece::Quoted {
                words: "adopt low-margin, high volume strategies",
                cited: NET_MARGIN_CITED,
            },
            Piece::Said(
                ": they keep less of each sale and sell more. He says borrowing lowers it too: ",
            ),
            Piece::Quoted {
                words: "Higher debt will lead to higher interest expenses and lower net income \
                        and net margins.",
                cited: NET_MARGIN_CITED,
            },
        ]),
        misleads: Part::Written(&[
            // The same row, its note.
            Piece::Said("Damodaran says net margins "),
            Piece::Quoted {
                words: "vary widely across sectors and, even within a sector, widely across firms",
                cited: NET_MARGIN_CITED,
            },
            Piece::Said(". "),
            // Follows from the definition of net income in
            // `canonical-concepts`: what the figure leaves out.
            Piece::Said(
                "It leaves out the results of a business the company has discontinued, and the \
                 part of the profit that belongs to outside owners of companies it controls. ",
            ),
            A_DISCONTINUED_BUSINESS_COUNTED,
            // Follows from the definition: which period it reads, and for
            // which company it is blank.
            Piece::Said(
                "It reads one period alone. There is no figure for a company with no sales.",
            ),
        ]),
        // The same row, and the paragraph above the page's table.
        source: Part::Written(&[
            Piece::Said("Damodaran's own table of financial ratios, which has it as "),
            Piece::Quoted {
                words: "Net Income/ Sales",
                cited: NET_MARGIN_CITED,
            },
            Piece::Said(". It is one author's account. He calls the table "),
            HIS_ATTEMPT,
            Piece::Said(" and says such ratios are "),
            DEFINED_IN_MANY_WAYS,
            Piece::Said("."),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::NetIncome, Concept::Revenue],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_REVENUE],
    },
    readings: &[None, None],
    derived: net_margin,
};

fn net_margin(computing: &Computing) -> Result<Number, Reasons> {
    let [net_income, revenue] = read(computing, &NET_MARGIN)?;
    in_one_currency(&[&read_at(computing, &NET_MARGIN)])?;
    net_income
        .divided(&revenue)
        .ok_or_else(|| declined(ZERO_REVENUE))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::NET_MARGIN;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &NET_MARGIN.entry;
        assert_eq!(entry.name, "net_margin");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::NetIncome, Concept::Revenue]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            ["not_in_one_currency", "zero_revenue", INPUT_NOT_A_DECIMAL]
        );
    }
}
