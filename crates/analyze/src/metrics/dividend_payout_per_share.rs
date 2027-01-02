//! Dividend payout per share: the dividend declared per share as a fraction
//! of diluted earnings per share, over one period.
//!
//! Both are flows `canonical-concepts` v2 states at a duration and applies to
//! every kind of filer, so the metric reads one row and no other period, and
//! no price and no share count. Diluted earnings per share as the filer
//! reports them are already after preferred dividends, so the per-share form
//! is common-specific and reads no `preferred_dividends`. A
//! `dividends_declared_per_share` a silence reading set to zero is a value of
//! zero, and the payout is then zero. A loss is a condition, beside the one
//! at zero, which
//! `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`
//! decides: there are no earnings for a dividend to be a share of.
//!
//! Source: the origins and the item [`DIVIDEND_PAYOUT_RATIO_CITED`] names. The
//! list states the ratio over totals, and it is said here per share as
//! `docs/adr/common-shareholder-forms.md` has it of retention.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::dividend_payout_on_earnings::AFFORDABLE;
use super::price_to_earnings_per_share::NEGATIVE_EARNINGS_PER_SHARE_DILUTED;
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::return_on_assets::INVENTED_YEAR;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::constants::financial_ratio_list::DIVIDEND_PAYOUT_RATIO_CITED;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Sentence, Told};

// F, here and below, is `docs/adr/common-shareholder-forms.md`, R is
// `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`, and V
// and O are as `dividend_payout_on_earnings.rs` has them.

/// V, `dividends_declared_per_share`, and F, "Retention", "Declared, not
/// paid". And O, answer 6, of a special dividend, with what
/// `registry/concepts/dividends_declared_per_share.toml` says of one a filer
/// reports apart.
pub(super) const DECLARED: Piece = Piece::Shared(&[
    Piece::Said("It counts the "),
    Piece::Term {
        words: "dividends",
        of: Term::Dividend,
    },
    Piece::Said(" "),
    Piece::Term {
        words: "declared",
        of: Term::Declared,
    },
    Piece::Said(" for the period, and not the cash paid in it. A "),
    Piece::Term {
        words: "special dividend",
        of: Term::SpecialDividend,
    },
    Piece::Said(" is counted where a "),
    Piece::Term {
        words: "filing",
        of: Term::Filing,
    },
    Piece::Said(" gives it in one total with the "),
    Piece::Term {
        words: "regular",
        of: Term::Regular,
    },
    Piece::Said(
        " ones. It then moves one period's figure and falls out of the next. Where a filing gives \
         it apart, the tool can miss it. ",
    ),
]);

/// O, answer 3, "already common-specific"; and V, `dividends_paid`: what the
/// figure leaves out.
pub(super) const COMMON_ALONE: Piece = Piece::Shared(&[
    Piece::Said("It is for "),
    Piece::Term {
        words: "common shares",
        of: Term::Common,
    },
    Piece::Said(" alone. "),
    Piece::Term {
        words: "Dividends",
        of: Term::Dividend,
    },
    Piece::Said(" on "),
    Piece::Term {
        words: "preferred stock",
        of: Term::PreferredStock,
    },
    Piece::Said(", which ranks ahead of common stock, are not in the dividend, and the "),
    Piece::Term {
        words: "earnings",
        of: Term::Earnings,
    },
    Piece::Said(" are what is left after them. Cash spent on "),
    Piece::Term {
        words: "buying back shares",
        of: Term::BuyingBackShares,
    },
    Piece::Said(" is not counted as a dividend. "),
]);

/// Follows from V, `earnings_per_share_diluted`: what the figure leaves out.
/// And `registry/concepts/earnings_per_share_diluted.toml`, its stand-in.
pub(super) const WHAT_EARNINGS_LEAVE_OUT: Piece = Piece::Shared(&[
    Piece::Said("The "),
    Piece::Term {
        words: "earnings",
        of: Term::Earnings,
    },
    Piece::Said(" leave out the results of a "),
    Piece::Term {
        words: "business the company has discontinued",
        of: Term::DiscontinuedBusiness,
    },
    Piece::Said(
        ". Where a company reports only earnings that count a discontinued business, the tool \
         takes those. ",
    ),
]);

/// Diluted earnings per share are zero, and no fraction of zero is defined.
/// Every metric over diluted earnings per share is undefined under this one
/// condition.
pub(super) const ZERO_EARNINGS_PER_SHARE_DILUTED: &str = "zero_earnings_per_share_diluted";

pub(super) const ZERO_EARNINGS_PER_SHARE_DILUTED_SAID: Sentence = Sentence {
    name: ZERO_EARNINGS_PER_SHARE_DILUTED,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Earnings",
            of: Term::Earnings,
        },
        Piece::Said(" for each "),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(" were zero."),
    ]),
    // The same, with V's `earnings_per_share_diluted`. It is said so as to hold
    // for a figure divided by the earnings, for one worked out from such a
    // figure and for a price Graham's rule sets on them, since all ask this
    // condition.
    account: Some(Part::Written(&[
        Piece::Said("This figure, or a part of it, rests on what the company earned for each "),
        Piece::Term {
            words: "common share",
            of: Term::Common,
        },
        Piece::Said(". The company reported "),
        Piece::Term {
            words: "earnings",
            of: Term::Earnings,
        },
        Piece::Said(" of zero for each "),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(", so there is nothing for the figure to rest on."),
    ])),
};

/// The one account of a payout opened, and what it is of.
const DAMODARANS_ACCOUNT: Piece = Piece::Shared(&[
    Piece::Said("The one account opened for the "),
    Piece::Term {
        words: "payouts",
        of: Term::Payout,
    },
    Piece::Said(" is Damodaran's. He speaks of a company's whole "),
    Piece::Term {
        words: "profit",
        of: Term::Profit,
    },
    Piece::Said(", so his account is given under the "),
    Piece::Term {
        words: "dividend payout on earnings",
        of: Term::PayoutOnEarnings,
    },
    Piece::Said("."),
]);

pub(super) const DIVIDEND_PAYOUT_PER_SHARE: Derivation = Derivation {
    entry: Entry {
        name: "dividend_payout_per_share",
        meaning: "Dividends declared per share over diluted earnings per share for the \
                  period: the fraction of each common share's earnings declared to it as \
                  dividends.",
        meaning_terms: &[
            Term::Dividend,
            Term::Declared,
            Term::Share,
            Term::Diluted,
            Term::EarningsPerShare,
            Term::Common,
            Term::Earnings,
        ],
        plain_name: Part::Written(&[
            Piece::Said("Dividend payout per share ("),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "common shares",
                of: Term::Common,
            },
            Piece::Said(")"),
        ]),
        measures: Part::Written(&[
            // The page `gross_margin` names, row "Dividend Payout", what the
            // figure measures; and the `meaning` above.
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
            Piece::Said(". This figure works it out for each "),
            Piece::Term {
                words: "common share",
                of: Term::Common,
            },
            Piece::Said(": how much of what the "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(" earned was "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" as a dividend on it. "),
            AFFORDABLE,
            // R's worked case, made a profit, as the retention rate has it.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company earns $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::EarningsPerShareDiluted,
                        at: INVENTED_YEAR,
                        amount: "2.00",
                    }),
                    Told::Said(" a share and declares a dividend of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::DividendsDeclaredPerShare,
                        at: INVENTED_YEAR,
                        amount: "0.50",
                    }),
                    Told::Said(" a share. Its payout is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // The form above 1; then the plain-words record's review, its third
        // condition, with where the one account opened stands. So too the low
        // figure.
        high: Part::Written(&[
            Piece::Said("Above 1, the company "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" more for each "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(
                " than the share earned. Beyond that, the tool does not know how to read a high \
                 figure for each share. ",
            ),
            DAMODARANS_ACCOUNT,
        ]),
        low: Part::Written(&[
            // O, "What supports the two zeroes" and "What the zero costs when
            // it is wrong".
            Piece::Said("A figure of 0 can mean that the company "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" no "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(", or that it declared one the tool did not find in its "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(". Beyond that, the tool does not know how to read a low figure for each "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(". "),
            DAMODARANS_ACCOUNT,
        ]),
        misleads: Part::Written(&[
            // R, "What you see instead", and "What retention rests on".
            Piece::Said("There is no figure where the company made a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" or earned nothing, because there are then no "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" for a "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" to be a share of. "),
            DECLARED,
            COMMON_ALONE,
            // F, "Retention", "Dilution", and what F says diluted shares
            // count, under "The three terms, each formed once".
            Piece::Said("It is worked out over "),
            Piece::Term {
                words: "diluted",
                of: Term::Diluted,
            },
            Piece::Said(" earnings, which count "),
            Piece::Term {
                words: "options",
                of: Term::Options,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "convertibles",
                of: Term::Convertibles,
            },
            Piece::Said(" as well as "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(". That can make the figure higher, and never lower. "),
            WHAT_EARNINGS_LEAVE_OUT,
            // O, "What this does not decide", of an investment company's
            // payout and coverage, at this figure's own blank.
            Piece::Said("An "),
            Piece::Term {
                words: "investment fund",
                of: Term::InvestmentCompany,
            },
            Piece::Said("'s "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(
                " counts the rise and fall in value of what it holds. So the same dividend gives \
                 a lower figure in a rising ",
            ),
            Piece::Term {
                words: "market",
                of: Term::Market,
            },
            Piece::Said(" and a higher one in a falling market, until a loss leaves none. "),
            // Follows from the definition: which period it reads.
            Piece::Said("It reads one period alone."),
        ]),
        source: Part::Written(&[
            Piece::Said("The CFA Institute's list of financial ratios: "),
            Piece::Quoted {
                words: "Dividend payout ratio = Common share dividends ÷ Net income attributable \
                        to common shares",
                cited: DIVIDEND_PAYOUT_RATIO_CITED,
            },
            Piece::Beside(&[Term::Dividend, Term::Payout, Term::Common, Term::NetIncome]),
            // F, "Retention", "Why per share".
            Piece::Said(
                ". The list states it over the company's totals. The tool works it out for each ",
            ),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(", because what it reads from "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(" holds no total of the common dividend."),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[
            Concept::DividendsDeclaredPerShare,
            Concept::EarningsPerShareDiluted,
        ],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            ZERO_EARNINGS_PER_SHARE_DILUTED,
            NEGATIVE_EARNINGS_PER_SHARE_DILUTED,
        ],
    },
    readings: &[None, None],
    derived: dividend_payout_per_share,
};

fn dividend_payout_per_share(computing: &Computing) -> Result<Number, Reasons> {
    let [dividends_declared_per_share, earnings_per_share_diluted] =
        read(computing, &DIVIDEND_PAYOUT_PER_SHARE)?;
    in_one_currency(&[&read_at(computing, &DIVIDEND_PAYOUT_PER_SHARE)])?;
    match earnings_per_share_diluted.sign() {
        Ordering::Equal => Err(declined(ZERO_EARNINGS_PER_SHARE_DILUTED)),
        Ordering::Less => Err(declined(NEGATIVE_EARNINGS_PER_SHARE_DILUTED)),
        Ordering::Greater => Ok(dividends_declared_per_share
            .divided(&earnings_per_share_diluted)
            .expect("the figure is above zero")),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DIVIDEND_PAYOUT_PER_SHARE;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_PAYOUT_PER_SHARE.entry;
        assert_eq!(entry.name, "dividend_payout_per_share");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [
                Concept::DividendsDeclaredPerShare,
                Concept::EarningsPerShareDiluted
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_earnings_per_share_diluted",
                "negative_earnings_per_share_diluted",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DIVIDEND_PAYOUT_PER_SHARE.entry;
        let used = [
            ("Dividends", Term::Dividend),
            ("declared", Term::Declared),
            ("per share", Term::Share),
            ("diluted", Term::Diluted),
            ("earnings per share", Term::EarningsPerShare),
            ("common share", Term::Common),
            ("earnings", Term::Earnings),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
