//! Dividend coverage per share: how many times diluted earnings per share
//! cover the dividend declared per share, over one period.
//!
//! Both are flows `canonical-concepts` v2 states at a duration and applies to
//! every kind of filer, so the metric reads one row and no other period, and
//! no price and no share count. Diluted earnings per share as the filer
//! reports them are already after preferred dividends, so the per-share form
//! is common-specific and reads no `preferred_dividends`. A
//! `dividends_declared_per_share` a silence reading set to zero is a value of
//! zero, a period in which nothing was declared, and nothing is a multiple of
//! it, so the coverage is then declined. A loss gives a negative figure.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::dividend_coverage::NO_SOURCE_DEFINES_A_COVERAGE;
use super::dividend_payout_on_earnings::AFFORDABLE;
use super::dividend_payout_per_share::{COMMON_ALONE, DECLARED, WHAT_EARNINGS_LEAVE_OUT};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::return_on_assets::INVENTED_YEAR;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Sentence, Told};

// F and R, here and below, are as `dividend_payout_per_share.rs` has them, and
// V and O as `dividend_payout_on_earnings.rs` has them.

/// Dividends declared per share are zero at the period the metric is stated
/// at. Nothing is a multiple of zero, and a year that declared nothing shows
/// no dividend to value as continuing. The dividend discount value reaches
/// this one definition.
pub(super) const ZERO_DIVIDENDS_DECLARED_PER_SHARE: &str = "zero_dividends_declared_per_share";

pub(super) const ZERO_DIVIDENDS_DECLARED_PER_SHARE_SAID: Sentence = Sentence {
    name: ZERO_DIVIDENDS_DECLARED_PER_SHARE,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" "),
        Piece::Term {
            words: "declared",
            of: Term::Declared,
        },
        Piece::Said(" for each "),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(" was zero."),
    ]),
    // The same; and O, "What supports the two zeroes" and "What the zero
    // costs when it is wrong". It is said so as to hold for a coverage and for
    // a value worked out from the dividend, since both ask this condition.
    account: Some(Part::Written(&[
        Piece::Said("This figure is worked out from the "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" "),
        Piece::Term {
            words: "declared",
            of: Term::Declared,
        },
        Piece::Said(" for each "),
        Piece::Term {
            words: "common share",
            of: Term::Common,
        },
        Piece::Said(" in the period, and there was none. Where a company's "),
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

pub(super) const DIVIDEND_COVERAGE_PER_SHARE: Derivation = Derivation {
    entry: Entry {
        name: "dividend_coverage_per_share",
        meaning: "Diluted earnings per share over dividends declared per share for the \
                  period: the times each common share's earnings cover the dividend \
                  declared to it.",
        meaning_terms: &[
            Term::Diluted,
            Term::EarningsPerShare,
            Term::Dividend,
            Term::Declared,
            Term::Share,
            Term::Common,
            Term::Earnings,
        ],
        plain_name: Part::Written(&[
            Piece::Said("Dividend coverage per share ("),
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
            Piece::Said(". This figure works it out for each "),
            Piece::Term {
                words: "common share",
                of: Term::Common,
            },
            Piece::Said(": how many times over what the "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(" earned would pay the dividend "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" on it. "),
            AFFORDABLE,
            // The form, earnings over the dividend, beside the payout's, and
            // at 1.
            Piece::Said("It is the "),
            Piece::Term {
                words: "payout per share",
                of: Term::PayoutPerShare,
            },
            Piece::Said(" turned the other way up. At 1 the "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" just match the dividend. "),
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
                    Told::Said(" a share. Its coverage is "),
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
            Piece::Said("Above 1, each "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(" earned more than the "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(
                " on it. Beyond that, the tool does not know how to read a high figure. No source \
                 it has read for this figure says.",
            ),
        ]),
        low: Part::Written(&[
            Piece::Said("Below 1, the company "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" more for each "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(" than the share earned. A "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(
                " gives a figure below 0. Beyond that, the tool does not know how to read a low \
                 figure. No source it has read for this figure says.",
            ),
        ]),
        misleads: Part::Written(&[
            // Follows from the definition: what the figure leaves out.
            Piece::Said("It sets the "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" against "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(", and says nothing of the cash the company had to pay it with. "),
            // R, "Decision", of the payout per share.
            Piece::Said("At a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" there is still a figure here if a dividend was "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(", where the "),
            Piece::Term {
                words: "payout per share",
                of: Term::PayoutPerShare,
            },
            Piece::Said(" is left blank. "),
            DECLARED,
            COMMON_ALONE,
            // F, "Retention", "Dilution", and what F says diluted shares
            // count, under "The three terms, each formed once".
            Piece::Said("It is worked out from "),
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
            Piece::Said(". Over a "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" that can make the figure lower, and never higher. "),
            WHAT_EARNINGS_LEAVE_OUT,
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
                "It reads one period alone. There is no figure for a company that declared no \
                 dividend, or whose dividend the tool did not find.",
            ),
        ]),
        source: Part::Written(&[NO_SOURCE_DEFINES_A_COVERAGE]),
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[
            Concept::EarningsPerShareDiluted,
            Concept::DividendsDeclaredPerShare,
        ],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_DIVIDENDS_DECLARED_PER_SHARE],
    },
    readings: &[None, None],
    derived: dividend_coverage_per_share,
};

fn dividend_coverage_per_share(computing: &Computing) -> Result<Number, Reasons> {
    let [earnings_per_share_diluted, dividends_declared_per_share] =
        read(computing, &DIVIDEND_COVERAGE_PER_SHARE)?;
    in_one_currency(&[&read_at(computing, &DIVIDEND_COVERAGE_PER_SHARE)])?;
    earnings_per_share_diluted
        .divided(&dividends_declared_per_share)
        .ok_or_else(|| declined(ZERO_DIVIDENDS_DECLARED_PER_SHARE))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DIVIDEND_COVERAGE_PER_SHARE;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_COVERAGE_PER_SHARE.entry;
        assert_eq!(entry.name, "dividend_coverage_per_share");
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [
                Concept::EarningsPerShareDiluted,
                Concept::DividendsDeclaredPerShare
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_dividends_declared_per_share",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DIVIDEND_COVERAGE_PER_SHARE.entry;
        let used = [
            ("Diluted", Term::Diluted),
            ("earnings per share", Term::EarningsPerShare),
            ("dividends", Term::Dividend),
            ("declared", Term::Declared),
            ("per share", Term::Share),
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
