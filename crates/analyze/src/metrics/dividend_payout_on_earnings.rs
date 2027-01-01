//! Dividend payout on earnings: dividends paid as a fraction of net income,
//! over one period, in the total form.
//!
//! Both are flows `canonical-concepts` v2 states at a duration and applies to
//! every kind of filer, so the metric reads one row and no other period.
//! `dividends_paid` is cash paid to every class of shareholder, so this is an
//! all-holder measure and reads no `preferred_dividends`. A `dividends_paid` a
//! silence reading set to zero is a value of zero, and the payout is then
//! zero. A net loss is a value that gives a negative figure.
//!
//! Source: the row [`DIVIDEND_PAYOUT_CITED`] names.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::gross_margin::{DEFINED_IN_MANY_WAYS, DIVIDEND_PAYOUT_CITED, HIS_ATTEMPT};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::return_on_assets::INVENTED_YEAR;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Sentence, Told};

// The page, here and below, is the one `gross_margin` names, and its row is
// "Dividend Payout" unless another is said. V is the concepts' meanings in
// `canonical-concepts`, O is `docs/adr/canonical-concepts-open-questions.md`
// and D is `docs/adr/dividend-quality-heuristics.md`.

/// V, `dividends_paid`; and the page, row "Dividends".
pub(super) const DIVIDENDS_ARE: Piece = Piece::Shared(&[
    Piece::Term {
        words: "Dividends",
        of: Term::Dividend,
    },
    Piece::Said(" are cash a company hands to its "),
    Piece::Term {
        words: "shareholders",
        of: Term::Shareholder,
    },
    Piece::Said(". "),
]);

/// D, "Plain words for each figure", of the dividend raises: "It says nothing
/// of whether the dividend is affordable. Payout and coverage do."
pub(super) const AFFORDABLE: Piece = Piece::Shared(&[
    Piece::Said("It is one way to ask whether the company can afford its "),
    Piece::Term {
        words: "dividend",
        of: Term::Dividend,
    },
    Piece::Said(". "),
]);

/// O, "What supports the two zeroes" and "What the zero costs when it is
/// wrong".
pub(super) const ZERO_PAID: Piece = Piece::Shared(&[
    Piece::Said("A figure of 0 can mean that the company paid no "),
    Piece::Term {
        words: "dividend",
        of: Term::Dividend,
    },
    Piece::Said(", or that it paid one the tool did not find in its "),
    Piece::Term {
        words: "filings",
        of: Term::Filing,
    },
    Piece::Said(". "),
]);

/// Follows from V, `dividends_paid`: what the figure leaves out. And
/// `docs/adr/declared-cash-dividends-stand-in.md`, "Decision".
pub(super) const CASH_PAID: Piece = Piece::Shared(&[
    Piece::Said("It counts cash paid, and not a "),
    Piece::Term {
        words: "dividend",
        of: Term::Dividend,
    },
    Piece::Said(" "),
    Piece::Term {
        words: "declared",
        of: Term::Declared,
    },
    Piece::Said(" and still to be paid. Where a "),
    Piece::Term {
        words: "filing",
        of: Term::Filing,
    },
    Piece::Said(
        " does not state the cash paid, the tool can take the cash dividends declared instead. \
         Those can differ from the cash paid, and can leave out ",
    ),
    Piece::Term {
        words: "preferred stock",
        of: Term::PreferredStock,
    },
    Piece::Said(". "),
]);

/// Follows from V, `net_income`: what the figure leaves out. And
/// `registry/concepts/net_income.toml`, its stand-in.
pub(super) const WHAT_PROFIT_LEAVES_OUT: Piece = Piece::Shared(&[
    Piece::Said("The "),
    Piece::Term {
        words: "profit",
        of: Term::Profit,
    },
    Piece::Said(" leaves out the results of a "),
    Piece::Term {
        words: "business the company has discontinued",
        of: Term::DiscontinuedBusiness,
    },
    Piece::Said(
        ", and the part that belongs to outside owners of companies it controls. Where a company \
         reports only a profit that counts a discontinued business, the tool takes that one. ",
    ),
]);

/// Net income is zero, and no fraction of zero is defined.
const ZERO_NET_INCOME: &str = "zero_net_income";

pub(super) const ZERO_NET_INCOME_SAID: Sentence = Sentence {
    name: ZERO_NET_INCOME,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Profit",
            of: Term::Profit,
        },
        Piece::Said(" was zero, so there is nothing for a "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" to be a part of."),
    ]),
    // The same.
    account: Some(Part::Written(&[
        Piece::Said("This figure is the part of a company's "),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said(" paid out as "),
        Piece::Term {
            words: "dividends",
            of: Term::Dividend,
        },
        Piece::Said(". The company made neither a profit nor a "),
        Piece::Term {
            words: "loss",
            of: Term::Loss,
        },
        Piece::Said(" in the period, and nothing can be divided by zero."),
    ])),
};

pub(super) const DIVIDEND_PAYOUT_ON_EARNINGS: Derivation = Derivation {
    entry: Entry {
        name: "dividend_payout_on_earnings",
        meaning: "Dividends paid over net income for the period: the fraction of the \
                  period's profit paid out in cash to shareholders of every class.",
        meaning_terms: &[
            Term::DividendsPaid,
            Term::NetIncome,
            Term::Profit,
            Term::Shareholder,
        ],
        // `docs/adr/common-shareholder-forms.md`, "Which metrics take a common
        // form", here and in the other four names: which forms count every
        // class, and which the common share alone.
        plain_name: Part::Written(&[
            Piece::Said("Dividend payout on earnings (paid, all "),
            Piece::Term {
                words: "shareholders",
                of: Term::Shareholder,
            },
            Piece::Said(")"),
        ]),
        measures: Part::Written(&[
            // The page, what the figure measures.
            Piece::Term {
                words: "Payout",
                of: Term::Payout,
            },
            Piece::Said(" is the part of its "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" that a company pays out as "),
            Piece::Term {
                words: "dividends",
                of: Term::Dividend,
            },
            Piece::Said(". "),
            DIVIDENDS_ARE,
            // V, `dividends_paid`.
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
                    Told::Said(". Its payout is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // The page, its definition and its comment. The first sentence is the
        // form above 1. The last is the plain-words record's review, its third
        // condition.
        high: Part::Written(&[
            Piece::Said("Above 1, the company paid out more than its "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" for the period. Damodaran writes that a "),
            Piece::Term {
                words: "payout",
                of: Term::Payout,
            },
            Piece::Said(" "),
            Piece::Quoted {
                words: "can be greater than 100%",
                cited: DIVIDEND_PAYOUT_CITED,
            },
            Piece::Said(
                ", which is a figure above 1 here. He calls the payout a widely followed sign of \
                 a company's growth prospects and of how far along it is in its life. Of \
                 companies that grow fast when young, he writes: ",
            ),
            Piece::Quoted {
                words: "As they mature, they tend to return more of the cash back to investors \
                        causing payout ratios to increase.",
                cited: DIVIDEND_PAYOUT_CITED,
            },
            Piece::Said(
                " That is his account, and not advice. It does not say whether a high payout can \
                 last, so the tool does not know.",
            ),
        ]),
        low: Part::Written(&[
            // The page, its comment.
            Piece::Said("Damodaran writes: "),
            Piece::Quoted {
                words: "High growth firms, early in their life cycles, generally have very low or \
                        zero payout ratios.",
                cited: DIVIDEND_PAYOUT_CITED,
            },
            Piece::Beside(&[Term::Payout]),
            Piece::Said(
                " So by his account a low payout is usual for a young company that is growing \
                 fast. That is his account, and not advice. ",
            ),
            // `docs/adr/how-a-ranking-scores-and-orders-companies.md`, "Which
            // metrics a ranking or a screen can use", its row for the payouts.
            Piece::Said("A figure below 0 is not a low payout. It means the company made a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" and still paid a "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said("."),
        ]),
        misleads: Part::Written(&[
            // The page, row "Dividends", and V, `dividends_paid`: what the
            // figure leaves out. Then the page, its comment.
            Piece::Term {
                words: "Buying back its own shares",
                of: Term::BuyingBackShares,
            },
            Piece::Said(" is another way for a company to hand cash to its "),
            Piece::Term {
                words: "shareholders",
                of: Term::Shareholder,
            },
            Piece::Said(", and this figure does not count it. Damodaran writes: "),
            Piece::Quoted {
                words: "In many markets, as companies have chosen to switch to stock buybacks as \
                        an alternative to dividends, this ratio has become less meaningful.",
                cited: DIVIDEND_PAYOUT_CITED,
            },
            Piece::Beside(&[Term::Stock, Term::Dividend]),
            // The page, its definition; and
            // `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`,
            // "Left open" and "Decision", of the two payouts at a loss.
            Piece::Said(" He also writes that a "),
            Piece::Term {
                words: "payout",
                of: Term::Payout,
            },
            Piece::Said(" "),
            Piece::Quoted {
                words: "Usually cannot be compute for money losing companies",
                cited: DIVIDEND_PAYOUT_CITED,
            },
            Piece::Beside(&[Term::Loss]),
            Piece::Said(
                ". The tool still shows this one at a loss, and it is below 0 if a dividend was \
                 paid. The ",
            ),
            Piece::Term {
                words: "payout per share",
                of: Term::PayoutPerShare,
            },
            Piece::Said(" is left blank at a loss instead. "),
            ZERO_PAID,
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
            Piece::Said(
                ", are counted in. The payout per share is the one for common shares alone. ",
            ),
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
                 dividend gives a lower figure in a rising ",
            ),
            Piece::Term {
                words: "market",
                of: Term::Market,
            },
            Piece::Said(" and a higher one in a falling market, until a loss takes it below 0. "),
            // Follows from the definition: which period it reads, and for
            // which company it is blank.
            Piece::Said(
                "It reads one period alone. There is no figure where the profit was exactly zero.",
            ),
        ]),
        // The page, its definition, and the paragraph above its table.
        source: Part::Written(&[
            Piece::Said("Damodaran's own table of financial ratios, which has it as "),
            Piece::Quoted {
                words: "Dividends/ Net Income",
                cited: DIVIDEND_PAYOUT_CITED,
            },
            Piece::Beside(&[Term::Dividend, Term::NetIncome]),
            Piece::Said(". It is one author's account. He calls the table "),
            HIS_ATTEMPT,
            Piece::Said(" and says such ratios are often "),
            DEFINED_IN_MANY_WAYS,
            Piece::Said("."),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::DividendsPaid, Concept::NetIncome],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_NET_INCOME],
    },
    readings: &[None, None],
    derived: dividend_payout_on_earnings,
};

fn dividend_payout_on_earnings(computing: &Computing) -> Result<Number, Reasons> {
    let [dividends_paid, net_income] = read(computing, &DIVIDEND_PAYOUT_ON_EARNINGS)?;
    in_one_currency(&[&read_at(computing, &DIVIDEND_PAYOUT_ON_EARNINGS)])?;
    dividends_paid
        .divided(&net_income)
        .ok_or_else(|| declined(ZERO_NET_INCOME))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DIVIDEND_PAYOUT_ON_EARNINGS;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_PAYOUT_ON_EARNINGS.entry;
        assert_eq!(entry.name, "dividend_payout_on_earnings");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::DividendsPaid, Concept::NetIncome]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_net_income",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DIVIDEND_PAYOUT_ON_EARNINGS.entry;
        let used = [
            ("Dividends paid", Term::DividendsPaid),
            ("net income", Term::NetIncome),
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
