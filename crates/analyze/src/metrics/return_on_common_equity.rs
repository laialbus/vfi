//! Return on common equity: income available to common over a duration as a
//! fraction of the average of common equity at the instants the duration
//! opens and closes at.
//!
//! Net income and preferred dividends are flows `canonical-concepts` v2
//! states at a duration, and shareholders' equity and preferred equity
//! balances it states at an instant; all four apply to every kind of filer.
//! So the metric is stated at the duration, reads the flows at its row, and
//! reads the balances averaged, which
//! `docs/adr/which-other-period-a-metric-reads.md` fixes for return on common
//! equity in its table. Both terms are formed in [`super::common_shareholder`],
//! common equity at each instant before the two are averaged. A preferred
//! concept that is `Unknown` is an absence and is never read as zero, and
//! `return_on_equity` stands beside this as the total form. A negative
//! average common equity is a condition, beside the one at zero, which
//! `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`
//! decides and `price_to_common_book` already names.
//!
//! Source: the origin and the item [`RETURN_ON_COMMON_EQUITY_CITED`] names.
//!
//! Its one group, every amount it reads, each balance at both instants, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::common_shareholder::{ZERO_COMMON_EQUITY, common_equity, income_available_to_common};
use super::price_to_common_book::NEGATIVE_COMMON_EQUITY;
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::{read_at, reads};
use super::return_on_assets::{
    A_DISCONTINUED_BUSINESS_COUNTED, A_QUARTER_BESIDE_A_YEAR, INVENTED_CLOSING, INVENTED_OPENING,
    INVENTED_YEAR,
};
use super::return_on_equity::{
    A_STAKE_JUST_ABOVE_ZERO, THE_STAKE_IS_AN_AVERAGE, WHAT_THE_PROFIT_LEAVES_OUT,
};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::constants::financial_ratio_list::RETURN_ON_COMMON_EQUITY_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Told};

pub(super) const RETURN_ON_COMMON_EQUITY: Derivation = Derivation {
    entry: Entry {
        name: "return_on_common_equity",
        meaning: "Income available to common, net income less preferred dividends, over the \
                  duration, divided by the average of common equity, shareholders' equity \
                  less preferred equity, at the instants it opens and closes at: the profit \
                  the business earned for its common owners for each unit of their claim \
                  while earning it.",
        meaning_terms: &[
            Term::IncomeAvailableToCommon,
            Term::NetIncome,
            Term::PreferredDividends,
            Term::Duration,
            Term::Common,
            Term::ShareholdersEquity,
            Term::PreferredStock,
            Term::Instant,
            Term::Profit,
        ],
        // F, here and below, is `docs/adr/common-shareholder-forms.md`, and R
        // is as `return_on_equity.rs` has it. F, "Which metrics take a common
        // form".
        plain_name: Part::Written(&[Piece::Said("Return on common equity")]),
        measures: Part::Written(&[
            // R, "What a return on equity is", over the terms of F, "The
            // three terms, each formed once".
            Piece::Said("The year's "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" for each dollar of the "),
            Piece::Term {
                words: "common",
                of: Term::Common,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "shareholders",
                of: Term::Shareholder,
            },
            Piece::Said(
                "' stake. That stake is what the company owns, less what it owes, less the part \
                 that belongs to ",
            ),
            Piece::Term {
                words: "preferred stock",
                of: Term::PreferredStock,
            },
            Piece::Said(
                ", which ranks ahead of common stock. The profit is what is left once the ",
            ),
            Piece::Term {
                words: "preferred dividends",
                of: Term::PreferredDividends,
            },
            Piece::Said(" are taken off. "),
            // F, "The proof the implementing tasks bring", its first case.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company's "),
                    Told::Term {
                        words: "equity",
                        of: Term::Equity,
                    },
                    Told::Said(" is $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::ShareholdersEquity,
                        at: INVENTED_OPENING,
                        amount: "1000",
                    }),
                    Told::Said(" at the start and at the end of the year, $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::PreferredEquity,
                        at: INVENTED_OPENING,
                        amount: "200",
                    }),
                    Told::Said(" of it preferred stock. It makes a profit of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::NetIncome,
                        at: INVENTED_YEAR,
                        amount: "120",
                    }),
                    Told::Said(", and its preferred dividends are $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::PreferredDividends,
                        at: INVENTED_YEAR,
                        amount: "20",
                    }),
                    Told::Said(". Its return on common equity is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[
                    Invented::Amount {
                        of: Concept::ShareholdersEquity,
                        at: INVENTED_CLOSING,
                        amount: "1000",
                    },
                    Invented::Amount {
                        of: Concept::PreferredEquity,
                        at: INVENTED_CLOSING,
                        amount: "200",
                    },
                ],
                at: INVENTED_YEAR,
            }),
        ]),
        // R's record, "The average, not each balance", of the income F forms.
        // And the plain-words record's review, its third condition. So too
        // the low figure.
        high: Part::Written(&[
            Piece::Said("A figure above zero means some "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" was left for the "),
            Piece::Term {
                words: "common",
                of: Term::Common,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "shareholders",
                of: Term::Shareholder,
            },
            Piece::Said(
                ". Beyond that, the tool does not know how to read a high figure. No source it has \
                 read says.",
            ),
        ]),
        low: Part::Written(&[
            Piece::Said("A figure below zero means the company made a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(", or that its "),
            Piece::Term {
                words: "preferred dividends",
                of: Term::PreferredDividends,
            },
            Piece::Said(" came to more than its "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(
                ". Beyond that, the tool does not know how to read a low figure. No source it has \
                 read says.",
            ),
        ]),
        misleads: Part::Written(&[
            // R, "Why one over a negative equity misleads" and "What you see
            // instead", of the common stake.
            Piece::Said("There is no figure where the "),
            Piece::Term {
                words: "common",
                of: Term::Common,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "shareholders",
                of: Term::Shareholder,
            },
            Piece::Said(
                "' stake was zero or below zero on average over the period. Dividing by a stake \
                 below zero would make a ",
            ),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" come out as a gain. "),
            A_STAKE_JUST_ABOVE_ZERO,
            // F, "How absence composes".
            Piece::Said("Where a company's "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(" say nothing of "),
            Piece::Term {
                words: "preferred stock",
                of: Term::PreferredStock,
            },
            Piece::Said(" or of its "),
            Piece::Term {
                words: "dividends",
                of: Term::Dividend,
            },
            Piece::Said(
                ", the tool does not read that as none. There is then no figure here, while the ",
            ),
            Piece::Term {
                words: "return on equity",
                of: Term::ReturnOnEquity,
            },
            Piece::Said(" is still shown. "),
            // F, "What no check can see", its item on a stand-in.
            Piece::Said("Some filings give the "),
            Piece::Term {
                words: "preferred dividends",
                of: Term::PreferredDividends,
            },
            Piece::Said(
                " alone, without the other amounts taken off for preferred stock. The profit left \
                 for the common shareholders is then overstated, and so is this figure. ",
            ),
            WHAT_THE_PROFIT_LEAVES_OUT,
            A_DISCONTINUED_BUSINESS_COUNTED,
            A_QUARTER_BESIDE_A_YEAR,
            THE_STAKE_IS_AN_AVERAGE,
        ]),
        source: Part::Written(&[
            Piece::Said("The CFA Institute's list of financial ratios: "),
            Piece::Quoted {
                words: "Return on common equity = (Net income – Preferred dividends) ÷ Average \
                        common shareholders’ equity",
                cited: RETURN_ON_COMMON_EQUITY_CITED,
            },
            Piece::Beside(&[
                Term::NetIncome,
                Term::PreferredDividends,
                Term::Common,
                Term::Shareholder,
                Term::Equity,
            ]),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[
            Concept::NetIncome,
            Concept::PreferredDividends,
            Concept::ShareholdersEquity,
            Concept::PreferredEquity,
        ],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            ZERO_COMMON_EQUITY,
            NEGATIVE_COMMON_EQUITY,
            START_NOT_A_DATE,
        ],
    },
    readings: &[None, None, Some(Reading::Averaged), Some(Reading::Averaged)],
    derived: return_on_common_equity,
};

fn return_on_common_equity(computing: &Computing) -> Result<Number, Reasons> {
    let [
        net_income,
        preferred_dividends,
        shareholders_equity,
        preferred_equity,
    ] = reads(computing, &RETURN_ON_COMMON_EQUITY)?;
    in_one_currency(&[&read_at(computing, &RETURN_ON_COMMON_EQUITY)])?;
    let average_common_equity = common_equity(&shareholders_equity, &preferred_equity).mean();
    match average_common_equity.sign() {
        Ordering::Equal => Err(declined(ZERO_COMMON_EQUITY)),
        Ordering::Less => Err(declined(NEGATIVE_COMMON_EQUITY)),
        Ordering::Greater => Ok(
            income_available_to_common(&net_income, &preferred_dividends)
                .mean()
                .divided(&average_common_equity)
                .expect("the average is above zero"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::RETURN_ON_COMMON_EQUITY;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &RETURN_ON_COMMON_EQUITY.entry;
        assert_eq!(entry.name, "return_on_common_equity");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        for term in [
            "net income less preferred dividends",
            "shareholders' equity less preferred equity",
        ] {
            assert!(entry.meaning.contains(term), "{term}");
        }
        assert_eq!(
            entry.inputs,
            [
                Concept::NetIncome,
                Concept::PreferredDividends,
                Concept::ShareholdersEquity,
                Concept::PreferredEquity
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_common_equity",
                "negative_common_equity",
                "start_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &RETURN_ON_COMMON_EQUITY.entry;
        let used = [
            ("Income available to common", Term::IncomeAvailableToCommon),
            ("net income", Term::NetIncome),
            ("preferred dividends", Term::PreferredDividends),
            ("duration", Term::Duration),
            ("common equity", Term::Common),
            ("shareholders' equity", Term::ShareholdersEquity),
            ("preferred equity", Term::PreferredStock),
            ("instants", Term::Instant),
            ("profit", Term::Profit),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
