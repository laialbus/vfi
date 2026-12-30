//! Dividend payout on free cash flow: dividends paid as a fraction of
//! operating cash flow less capital expenditure, over one period, in the total
//! form.
//!
//! All three are flows `canonical-concepts` v2 states at a duration and
//! applies to every kind of filer, so the metric reads one row and no other
//! period. Free cash flow is formed in [`super::free_cash_flow`], and the
//! payout is read at every duration, with no year test. An `Unknown` capital
//! expenditure makes the payout absent naming it. A negative free cash flow
//! is a value that gives a negative figure.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::dividend_payout_on_earnings::{AFFORDABLE, CASH_PAID, DIVIDENDS_ARE, ZERO_PAID};
use super::free_cash_flow::{FREE_CASH_FLOW_FORM, ZERO_FREE_CASH_FLOW, free_cash_flow};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::return_on_assets::INVENTED_YEAR;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::words::{Example, Invented, Part, Piece, Told};

// F, here and below, is
// `docs/adr/discounted-cash-flow-and-margin-of-safety.md`, and V and O are as
// `dividend_payout_on_earnings.rs` has them.

pub(super) const DIVIDEND_PAYOUT_ON_FREE_CASH_FLOW: Derivation = Derivation {
    entry: Entry {
        name: "dividend_payout_on_free_cash_flow",
        meaning: "Dividends paid over operating cash flow less capital expenditure for \
                  the period: the fraction of the cash the business generated after \
                  investing in itself that was paid out to shareholders of every class.",
        meaning_terms: &[],
        plain_name: Part::Written(&[Piece::Said(
            "Dividend payout on free cash flow (paid, all shareholders)",
        )]),
        measures: Part::Written(&[
            // F, "Free cash flow, formed once", in V's words for its terms.
            Piece::Said(
                "Free cash flow is the cash a company's business brings in, less what it spends \
                 on property, equipment and software. ",
            ),
            DIVIDENDS_ARE,
            // The `meaning` above.
            Piece::Said(
                "This payout is the part of the free cash flow paid out as dividends, to \
                 shareholders of every class, common and preferred. ",
            ),
            AFFORDABLE,
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company's business brings in $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::OperatingCashFlow,
                        at: INVENTED_YEAR,
                        amount: "500",
                    }),
                    Told::Said(" of cash. It spends $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::CapitalExpenditure,
                        at: INVENTED_YEAR,
                        amount: "300",
                    }),
                    Told::Said(" on equipment and pays dividends of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::DividendsPaid,
                        at: INVENTED_YEAR,
                        amount: "100",
                    }),
                    Told::Said(". Its payout on free cash flow is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // The form above 1; then the plain-words record's review, its third
        // condition. So too the low figure.
        high: Part::Written(&[Piece::Said(
            "Above 1, the company paid out more than its free cash flow for the period. Beyond \
             that, the tool does not know how to read a high figure. No source it has read for \
             this figure says.",
        )]),
        low: Part::Written(&[
            // `docs/adr/how-a-ranking-scores-and-orders-companies.md`, "Which
            // metrics a ranking or a screen can use", its row for the payouts.
            Piece::Said(
                "A figure below 0 is not a low payout. It means the company spent more on \
                 property, equipment and software than its business brought in, and still paid a \
                 dividend. ",
            ),
            Piece::Said(
                "Beyond that, the tool does not know how to read a low figure. No source it has \
                 read for this figure says.",
            ),
        ]),
        misleads: Part::Written(&[
            // F, "What no check can see", "One year's flow as the base."
            Piece::Said(
                "It moves with how much a company invests, and not only with how its business \
                 does. A year of heavy spending on equipment leaves little free cash flow, and \
                 the year after can leave much more. ",
            ),
            ZERO_PAID,
            // O, answer 3: the total forms count every class.
            Piece::Said(
                "Dividends on preferred stock, which ranks ahead of common stock, are counted in. ",
            ),
            CASH_PAID,
            // Follows from the definition: what the figure leaves out.
            Piece::Said(
                "Cash spent on buying back shares is not counted as a dividend. Free cash flow \
                 is not lowered by debt paid back, or by the cost of buying other companies. ",
            ),
            // F, "By kind".
            Piece::Said(
                "For a bank, the cash that moves through its operations is partly its business \
                 itself. The tool still works the figure out, and does not know which way that \
                 makes it wrong. ",
            ),
            // Follows from the definition: which period it reads, and for
            // which company it is blank. And F, "No term contributes nothing."
            Piece::Said(
                "It reads one period alone. There is no figure where the free cash flow was \
                 exactly zero, or where a company's filings do not say what it spent on property \
                 and equipment, because the tool does not read that as nothing.",
            ),
        ]),
        source: Part::Written(&[
            // The plain-words record, "How the missing words come to be
            // written": "Where no copy defines the figure, the source part
            // says so".
            Piece::Said(
                "No source opened for this figure defines it. Damodaran's table and the CFA \
                 Institute's list, where the other payouts come from, do not have it. The form is \
                 the tool's own. ",
            ),
            // F, "Free cash flow, formed once", "The source."
            Piece::Said(
                "What free cash flow is comes from the United States Securities and Exchange \
                 Commission, which says it is ",
            ),
            FREE_CASH_FLOW_FORM,
            Piece::Said("."),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[
            Concept::DividendsPaid,
            Concept::OperatingCashFlow,
            Concept::CapitalExpenditure,
        ],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_FREE_CASH_FLOW],
    },
    readings: &[None, None, None],
    derived: dividend_payout_on_free_cash_flow,
};

fn dividend_payout_on_free_cash_flow(computing: &Computing) -> Result<Number, Reasons> {
    let [dividends_paid, operating_cash_flow, capital_expenditure] =
        read(computing, &DIVIDEND_PAYOUT_ON_FREE_CASH_FLOW)?;
    in_one_currency(&[&read_at(computing, &DIVIDEND_PAYOUT_ON_FREE_CASH_FLOW)])?;
    dividends_paid
        .divided(&free_cash_flow(&operating_cash_flow, &capital_expenditure))
        .ok_or_else(|| declined(ZERO_FREE_CASH_FLOW))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DIVIDEND_PAYOUT_ON_FREE_CASH_FLOW;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_PAYOUT_ON_FREE_CASH_FLOW.entry;
        assert_eq!(entry.name, "dividend_payout_on_free_cash_flow");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [
                Concept::DividendsPaid,
                Concept::OperatingCashFlow,
                Concept::CapitalExpenditure
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_free_cash_flow",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
