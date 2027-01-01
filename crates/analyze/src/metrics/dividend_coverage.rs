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
        words: "payout on earnings",
        of: Term::PayoutOnEarnings,
    },
    Piece::Said(" and the "),
    Piece::Term {
        words: "payout per share",
        of: Term::PayoutPerShare,
    },
    Piece::Said(" come from, do not have it. The form is the tool's own."),
]);

/// Dividends paid are zero, and nothing is a multiple of zero.
const ZERO_DIVIDENDS_PAID: &str = "zero_dividends_paid";

pub(super) const ZERO_DIVIDENDS_PAID_SAID: Sentence = Sentence {
    name: ZERO_DIVIDENDS_PAID,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Dividends paid",
            of: Term::DividendsPaid,
        },
        Piece::Said(" are zero, so there is nothing to cover."),
    ]),
    // The same; and O, "What supports the two zeroes" and "What the zero
    // costs when it is wrong".
    account: Some(Part::Written(&[
        Piece::Said("A company that paid no "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" has a blank here, and the blank is not a bad figure. Where a company's "),
        Piece::Term {
            words: "filings",
            of: Term::Filing,
        },
        Piece::Said(
            " say nothing at all of dividends, the tool reads that as none. So the blank can also \
             be a dividend the tool did not find.",
        ),
    ])),
};

pub(super) const DIVIDEND_COVERAGE: Derivation = Derivation {
    entry: Entry {
        name: "dividend_coverage",
        meaning: "Net income over dividends paid for the period: the times the period's \
                  profit covers the cash paid to shareholders of every class.",
        meaning_terms: &[
            Term::NetIncome,
            Term::DividendsPaid,
            Term::Profit,
            Term::Shareholder,
        ],
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Dividend",
                of: Term::Dividend,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "coverage",
                of: Term::Coverage,
            },
            Piece::Said(" (paid, all "),
            Piece::Term {
                words: "shareholders",
                of: Term::Shareholder,
            },
            Piece::Said(")"),
        ]),
        measures: Part::Written(&[
            // The `meaning` above.
            Piece::Term {
                words: "Coverage",
                of: Term::Coverage,
            },
            Piece::Said(" is how many times over a company's "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" would pay its "),
            Piece::Term {
                words: "dividends",
                of: Term::Dividend,
            },
            Piece::Said(". "),
            DIVIDENDS_ARE,
            Piece::Said(
                "This figure counts the cash paid in the period to shareholders of every class, ",
            ),
            Piece::Term {
                words: "common",
                of: Term::Common,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "preferred",
                of: Term::PreferredStock,
            },
            Piece::Said(". "),
            AFFORDABLE,
            // The form, net income over dividends paid, beside the payout's,
            // and at 1.
            Piece::Said("It is the "),
            Piece::Term {
                words: "payout on earnings",
                of: Term::PayoutOnEarnings,
            },
            Piece::Said(" turned the other way up. At 1 the profit just matches the dividends. "),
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
        high: Part::Written(&[
            Piece::Said("Above 1, the "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" was more than the "),
            Piece::Term {
                words: "dividends paid",
                of: Term::DividendsPaid,
            },
            Piece::Said(
                ". Beyond that, the tool does not know how to read a high figure. No source it \
                 has read for this figure says.",
            ),
        ]),
        low: Part::Written(&[
            Piece::Said("Below 1, the company paid out more than its "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" for the period. Below 0, it made a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" and still paid a "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(
                ". Beyond that, the tool does not know how to read a low figure. No source it has \
                 read for this figure says.",
            ),
        ]),
        misleads: Part::Written(&[
            // Follows from the definition: what the figure leaves out.
            Piece::Said("It sets "),
            Piece::Term {
                words: "dividends",
                of: Term::Dividend,
            },
            Piece::Said(" against "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(
                ", and says nothing of the cash the company had to pay them with. Cash spent on ",
            ),
            Piece::Term {
                words: "buying back shares",
                of: Term::BuyingBackShares,
            },
            Piece::Said(" is not counted as a dividend. "),
            // O, answer 3: the total forms count every class.
            Piece::Said("Dividends on "),
            Piece::Term {
                words: "preferred stock",
                of: Term::PreferredStock,
            },
            Piece::Said(", which ranks ahead of "),
            Piece::Term {
                words: "common stock",
                of: Term::Common,
            },
            Piece::Said(", are counted in. The "),
            Piece::Term {
                words: "coverage per share",
                of: Term::CoveragePerShare,
            },
            Piece::Said(" is the one for common shares alone. "),
            CASH_PAID,
            WHAT_PROFIT_LEAVES_OUT,
            // O, "What this does not decide", of an investment company's
            // payout and coverage.
            Piece::Said("An "),
            Piece::Term {
                words: "investment fund",
                of: Term::InvestmentCompany,
            },
            Piece::Said(
                "'s profit counts the rise and fall in value of what it holds. So the same \
                 dividend gives a higher figure in a rising ",
            ),
            Piece::Term {
                words: "market",
                of: Term::Market,
            },
            Piece::Said(" and a lower one in a falling market. "),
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
    use crate::terms::Term;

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

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DIVIDEND_COVERAGE.entry;
        let used = [
            ("Net income", Term::NetIncome),
            ("dividends paid", Term::DividendsPaid),
            ("profit", Term::Profit),
            ("shareholders", Term::Shareholder),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
