//! Dividend coverage: how many times net income covers dividends paid, over
//! one period, in the total form.
//!
//! Both are flows `canonical-concepts` v2 states at a duration and applies to
//! every kind of filer, so the metric reads one row and no other period.
//! `dividends_paid` is cash paid to every class of shareholder, so this is an
//! all-holder measure. A `dividends_paid` a silence reading set to zero is a
//! value of zero, a period in which nothing was paid, and nothing is a
//! multiple of it, so the coverage is then declined. A net loss is a value
//! that gives a negative figure.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::dividend_payout_on_earnings::{
    AFFORDABLE, CASH_PAID, DIVIDENDS_ARE, WHAT_PROFIT_LEAVES_OUT,
};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::return_on_assets::INVENTED_YEAR;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Sentence, Told};

// V and O, here and below, are as `dividend_payout_on_earnings.rs` has them.

/// The plain-words record, "How the missing words come to be written": "Where
/// no copy defines the figure, the source part says so". Both coverages have
/// this one.
pub(super) const NO_SOURCE_DEFINES_A_COVERAGE: Piece = Piece::Shared(&[
    Piece::Said(
        "No source opened for this figure defines it. Damodaran's table and the CFA Institute's \
         list of financial ratios, where the ",
    ),
    Piece::Term {
        words: "payout",
        of: Term::Payout,
    },
    Piece::Said(" on "),
    Piece::Term {
        words: "earnings",
        of: Term::Earnings,
    },
    Piece::Said(" and the payout "),
    Piece::Term {
        words: "per share",
        of: Term::Share,
    },
    Piece::Said(" come from, do not have it. The form is the tool's own."),
]);

/// Dividends paid are zero, and nothing is a multiple of zero.
const ZERO_DIVIDENDS_PAID: &str = "zero_dividends_paid";

pub(super) const ZERO_DIVIDENDS_PAID_SAID: Sentence = Sentence {
    name: ZERO_DIVIDENDS_PAID,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[Piece::Said(
        "Dividends paid are zero, so there is nothing to cover.",
    )]),
    // The same; and O, "What supports the two zeroes" and "What the zero
    // costs when it is wrong".
    account: Some(Part::Written(&[Piece::Said(
        "A company that paid no dividend has a blank here, and the blank is not a bad figure. \
         Where a company's filings say nothing at all of dividends, the tool reads that as none. \
         So the blank can also be a dividend the tool did not find.",
    )])),
};

pub(super) const DIVIDEND_COVERAGE: Derivation = Derivation {
    entry: Entry {
        name: "dividend_coverage",
        meaning: "Net income over dividends paid for the period: the times the period's \
                  profit covers the cash paid to shareholders of every class.",
        meaning_terms: &[],
        plain_name: Part::Written(&[Piece::Said("Dividend coverage (paid, all shareholders)")]),
        measures: Part::Written(&[
            // The `meaning` above.
            Piece::Said(
                "Coverage is how many times over a company's profit would pay its dividends. ",
            ),
            DIVIDENDS_ARE,
            Piece::Said(
                "This figure counts the cash paid in the period to shareholders of every class, \
                 common and preferred. ",
            ),
            AFFORDABLE,
            // The form, net income over dividends paid, beside the payout's,
            // and at 1.
            Piece::Said(
                "It is the payout on earnings turned the other way up. At 1 the profit just \
                 matches the dividends. ",
            ),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company makes a profit of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::NetIncome,
                        at: INVENTED_YEAR,
                        amount: "400",
                    }),
                    Told::Said(" and pays dividends of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::DividendsPaid,
                        at: INVENTED_YEAR,
                        amount: "100",
                    }),
                    Told::Said(". Its coverage is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // The form above 1; then the plain-words record's review, its third
        // condition. So too the low figure, at a figure below 1 and at a loss.
        high: Part::Written(&[Piece::Said(
            "Above 1, the profit was more than the dividends paid. Beyond that, the tool does not \
             know how to read a high figure. No source it has read for this figure says.",
        )]),
        low: Part::Written(&[Piece::Said(
            "Below 1, the company paid out more than its profit for the period. Below 0, it made \
             a loss and still paid a dividend. Beyond that, the tool does not know how to read a \
             low figure. No source it has read for this figure says.",
        )]),
        misleads: Part::Written(&[
            // Follows from the definition: what the figure leaves out.
            Piece::Said(
                "It sets dividends against profit, and says nothing of the cash the company had \
                 to pay them with. Cash spent on buying back shares is not counted as a dividend. ",
            ),
            // O, answer 3: the total forms count every class.
            Piece::Said(
                "Dividends on preferred stock, which ranks ahead of common stock, are counted in. \
                 The coverage per share is the one for common shares alone. ",
            ),
            CASH_PAID,
            WHAT_PROFIT_LEAVES_OUT,
            // O, "What this does not decide", of an investment company's
            // payout and coverage.
            Piece::Said(
                "An investment fund's profit counts the rise and fall in value of what it holds. \
                 So the same dividend gives a higher figure in a rising market and a lower one in \
                 a falling market. ",
            ),
            // Follows from the definition: which period it reads, and for
            // which company it is blank. And O, as the condition above has it.
            Piece::Said(
                "It reads one period alone. There is no figure for a company that paid no \
                 dividend, or whose dividend the tool did not find.",
            ),
        ]),
        source: Part::Written(&[NO_SOURCE_DEFINES_A_COVERAGE]),
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::NetIncome, Concept::DividendsPaid],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_DIVIDENDS_PAID],
    },
    readings: &[None, None],
    derived: dividend_coverage,
};

fn dividend_coverage(computing: &Computing) -> Result<Number, Reasons> {
    let [net_income, dividends_paid] = read(computing, &DIVIDEND_COVERAGE)?;
    in_one_currency(&[&read_at(computing, &DIVIDEND_COVERAGE)])?;
    net_income
        .divided(&dividends_paid)
        .ok_or_else(|| declined(ZERO_DIVIDENDS_PAID))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DIVIDEND_COVERAGE;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_COVERAGE.entry;
        assert_eq!(entry.name, "dividend_coverage");
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::NetIncome, Concept::DividendsPaid]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_dividends_paid",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
