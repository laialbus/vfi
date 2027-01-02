//! The discounted cash flow margin of safety: the value per share less the
//! unadjusted close at the valuation date, over that value. It is stated over
//! a year, built on [`DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE`], and is the
//! first metric to read a price. Every year's margin is that year's value
//! against the one close. It carries no threshold.
//!
//! The form, the value less the close over the value, is
//! `docs/adr/discounted-cash-flow-and-margin-of-safety.md`'s own decision,
//! which no source fixes: it is the fraction by which the value could be too
//! high before the price stops being below it. The term is from Graham, B.,
//! *The Intelligent Investor*, the chapter "Margin of Safety as the Central
//! Concept of Investment", not read from the workspace, cited for the concept
//! and not for the formula.
//!
//! The close is put beside the value only where the share-basis rule holds,
//! whose comparisons and condition are `docs/adr/share-basis-rule-dates.md`'s.
//!
//! The value and the price read are both made and neither stops the other,
//! so a filer with no price still has the value and the reason this is
//! missing. Where the value is absent its reasons are given as it gives them,
//! `not_in_one_currency` among them, and the price read's one reason follows.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;

use super::discounted_cash_flow_value_per_share::{
    DISCOUNT_RATE_NOT_ABOVE_TERMINAL_GROWTH, DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE,
    INVENTED_ALL_YEAR, INVENTED_CASH_BROUGHT_IN, INVENTED_CASH_HELD, INVENTED_DEBT,
    INVENTED_SHARES, INVENTED_SPENDING, INVENTED_YEAR, NON_POSITIVE_DILUTED_SHARES,
    NON_POSITIVE_FREE_CASH_FLOW,
};
use super::dividend_discount_value_per_share::dividend_discount_models_cited;
use super::market_capitalisation::{
    AN_OLDER_FIGURE, BLANK_WITHOUT_A_PRICE, ONE_ACCOUNT_AND_NOT_ADVICE,
};
use super::reading::currency::NOT_IN_ONE_CURRENCY;
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::read_at;
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::{Computing, Derivation, Entry, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Sentence, Told};

// Words the two margins of safety share. F is
// `docs/adr/discounted-cash-flow-and-margin-of-safety.md`, and its form,
// "The margin of safety", is adopted by the dividend discount record.

/// F, "The margin of safety", "The form.", and what it is at zero.
pub(super) const WHAT_A_MARGIN_IS: Piece = Piece::Said(
    "The figure is how much of that estimate could be wrong, on the high side, before the price \
     stops being below it. At 0 the price and the estimate are the same. ",
);

/// The form; and F, the same section: "It is at most one for any positive
/// close."
pub(super) const A_HIGH_MARGIN: Piece =
    Piece::Said("A high figure means the price is well below the estimate. It is always below 1. ");

/// The form; and F, the same section: "negative where the price is above it".
pub(super) const A_LOW_MARGIN: Piece = Piece::Said(
    "A low figure means the price is close to the estimate or above it. Below 0, the price is \
     above the estimate. ",
);

/// What leads to the author's caution on a value that differs from a price.
pub(super) const OF_A_VALUE_AND_A_PRICE: Piece = Piece::Shared(&[
    Piece::Said("Damodaran writes of a value that differs from the "),
    Piece::Term {
        words: "market",
        of: Term::Market,
    },
    Piece::Said(" price: "),
]);

/// The chapter on dividend discount models, page 6.
pub(super) const YOU_ARE_RIGHT: Piece = Piece::Shared(&[
    Piece::Quoted {
        words: "There are three possible explanations for this deviation. One is that you are \
                right and the market is wrong",
        cited: dividend_discount_models_cited!("6"),
    },
    Piece::Beside(&[Term::Market]),
]);

pub(super) const THE_OTHER_TWO: Piece = Piece::Said(". The other two are ");

/// The same page.
pub(super) const YOU_ARE_WRONG: Piece = Piece::Shared(&[
    Piece::Quoted {
        words: "that the market is right and you are wrong or that the difference is too small to \
                draw any conclusions",
        cited: dividend_discount_models_cited!("6"),
    },
    Piece::Beside(&[Term::Market]),
]);

/// What the second of the three comes to for a wide margin.
pub(super) const NO_SAFETY_IF_WRONG: Piece = Piece::Shared(&[
    Piece::Said(". So a wide "),
    Piece::Term {
        words: "margin",
        of: Term::MarginOfSafety,
    },
    Piece::Said(" over an estimate that is wrong is no safety."),
]);

/// The same, for a narrow margin or none.
pub(super) const WRONG_EITHER_WAY: Piece = Piece::Said(
    ". So a low figure can come from an estimate that is wrong, and the tool does not know \
     whether it does.",
);

/// F, "What no check can see", "The value at Y's close beside a price at T."
/// and "The share count at Y beside a price at T.", which holds for a
/// dividend for each share too.
pub(super) const NOT_BROUGHT_UP_TO_THE_PRICE: Piece = Piece::Said(
    "The estimate is as of the end of its year, and is not brought up to the day of the price. ",
);

/// F, "The margin of safety": "The value per share is computed where the
/// margin is absent."
pub(super) const THE_VALUE_STILL_STANDS: Piece = Piece::Shared(&[
    Piece::Said(" Where the price is all that is missing, the value "),
    Piece::Term {
        words: "per share",
        of: Term::Share,
    },
    Piece::Said(" is still shown, because it needs none."),
]);

/// F, "The margin of safety", "The origin of the term."
pub(super) const THE_FORM_IS_THE_TOOLS: Piece = Piece::Shared(&[
    Piece::Said(
        "The form is the tool's own: no source it has read says what the gap between a value and \
         a price should be divided by. The term is from Graham's book \"The Intelligent \
         Investor\", the chapter \"",
    ),
    Piece::Term {
        words: "Margin of Safety",
        of: Term::MarginOfSafety,
    },
    Piece::Said(
        " as the Central Concept of Investment\". That book has not been read for this tool. ",
    ),
]);

/// The value per share is zero or below. Over a negative value the form reads
/// above one for any positive close, and a zero value is a zero divisor.
const NON_POSITIVE_VALUE_PER_SHARE: &str = "non_positive_value_per_share";

pub(super) const NON_POSITIVE_VALUE_PER_SHARE_SAID: Sentence = Sentence {
    name: NON_POSITIVE_VALUE_PER_SHARE,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Said("The estimate of what one "),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(" is worth was zero or below."),
    ]),
    // F, "The `declined` conditions", "A negative equity value is a figure."
    account: Some(Part::Written(&[
        Piece::Said("The company's "),
        Piece::Term {
            words: "debt",
            of: Term::Debt,
        },
        Piece::Said(", less its cash, came to as much as the estimate of what its "),
        Piece::Term {
            words: "cash flows",
            of: Term::CashFlow,
        },
        Piece::Said(" are worth, or to more. The "),
        Piece::Term {
            words: "margin",
            of: Term::MarginOfSafety,
        },
        Piece::Said(
            " is a part of the estimate, and there is no part of zero to take. Over an estimate \
             below zero it would come out above 1. That would look like the widest margin of all, \
             for the company least able to bear one. The value ",
        ),
        Piece::Term {
            words: "per share",
            of: Term::Share,
        },
        Piece::Said(" is still shown."),
    ])),
};

/// The close is zero or below. Over a zero or negative close the form gives
/// its most flattering figures.
pub(super) const NON_POSITIVE_CLOSE: &str = "non_positive_close";

pub(super) const NON_POSITIVE_CLOSE_SAID: Sentence = Sentence {
    name: NON_POSITIVE_CLOSE,
    carries: &[],
    // Follows from the definition: for which company the figure is blank. It
    // is said so as to hold for a figure that reads one price and for one that
    // reads the price at the end of earlier years too.
    said: Part::Written(&[
        Piece::Said("A "),
        Piece::Term {
            words: "share price",
            of: Term::SharePrice,
        },
        Piece::Said(" read for this figure was zero or below."),
    ]),
    // F, "The `declined` conditions", "Why a non-positive close declines.": "A
    // close is a price paid." It names no margin, multiple or yield, since
    // every figure that reads a price asks this condition.
    account: Some(Part::Written(&[
        Piece::Said("This figure, or a part of it, rests on a "),
        Piece::Term {
            words: "share price",
            of: Term::SharePrice,
        },
        Piece::Said(". A share price is what was paid for a "),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(
            ", so one of zero or below is no price to work from. The tool puts no other price in \
             its place.",
        ),
    ])),
};

pub(super) const DISCOUNTED_CASH_FLOW_MARGIN_OF_SAFETY: Derivation = Derivation {
    entry: Entry {
        name: "discounted_cash_flow_margin_of_safety",
        meaning: "The discounted cash flow value per share, less the unadjusted close at the \
                  valuation date, over that value: the fraction by which the value could be too \
                  high before the price stops being below it. The value is free cash flow, \
                  operating cash flow less capital expenditure, over a year, grown for the \
                  forecast years at the forecast growth rate and then for ever at the terminal \
                  growth rate, discounted at the discount rate, less the average of net debt at \
                  the instants the year opens and closes at, per diluted share weighted over the \
                  year; the preferred claim and non-controlling interests are not subtracted. It \
                  records the four settings it is computed under: \
                  discounted_cash_flow_discount_rate, discounted_cash_flow_growth_rate, \
                  discounted_cash_flow_years and discounted_cash_flow_terminal_growth_rate.",
        meaning_terms: &[
            Term::DiscountedCashFlowValue,
            Term::UnadjustedClose,
            Term::ValuationDate,
            Term::FreeCashFlow,
            Term::OperatingCashFlow,
            Term::CapitalExpenditure,
            Term::Forecast,
            Term::AssumedGrowthRate,
            Term::TerminalGrowthRate,
            Term::Discounted,
            Term::DiscountRate,
            Term::NetDebt,
            Term::Instant,
            Term::DilutedShares,
            Term::WeightedAverage,
            Term::PreferredClaim,
            Term::NonControllingInterests,
        ],
        // F, "Two metrics".
        plain_name: Part::Written(&[Piece::Said("Discounted cash flow margin of safety")]),
        measures: Part::Written(&[
            // F, "Two metrics" and "The margin of safety".
            Piece::Said("How far the "),
            Piece::Term {
                words: "share price",
                of: Term::SharePrice,
            },
            Piece::Said(" on the day chosen for prices is below the tool's estimate of what one "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(" is worth, as a part of that estimate. The estimate is the "),
            Piece::Term {
                words: "discounted cash flow value per share",
                of: Term::DiscountedCashFlowValue,
            },
            Piece::Said(", which is made from the cash the company's business brings in. "),
            WHAT_A_MARGIN_IS,
            // F, "The proof the implementing tasks bring", its margin at a
            // price, over the value's own example.
            Piece::Example(Example {
                said: &[
                    Told::Said("In a year, an invented company's business brings in $"),
                    Told::Shown(INVENTED_CASH_BROUGHT_IN),
                    Told::Said(" of cash, and it spends $"),
                    Told::Shown(INVENTED_SPENDING),
                    Told::Said(" on equipment. All year it owes $"),
                    Told::Shown(INVENTED_DEBT),
                    Told::Said(" and holds $"),
                    Told::Shown(INVENTED_CASH_HELD),
                    Told::Said(" of cash, with no "),
                    Told::Term {
                        words: "short-term investments",
                        of: Term::ShortTermInvestments,
                    },
                    Told::Said(". It has "),
                    Told::Shown(INVENTED_SHARES),
                    Told::Said(" shares, at a price of $"),
                    Told::Shown(Invented::Close {
                        asked: "2025-06-30",
                        traded: "2025-06-30",
                        close: "60",
                    }),
                    Told::Said(" each. At the settings the tool starts with, its "),
                    Told::Term {
                        words: "margin of safety",
                        of: Term::MarginOfSafety,
                    },
                    Told::Said(" is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &{
                    let [a, b, c, d, e, f] = INVENTED_ALL_YEAR else {
                        panic!("the value's example leaves out as many amounts as are named here");
                    };
                    let year_end = Invented::Close {
                        asked: "2024-12-31",
                        traded: "2024-12-31",
                        close: "50",
                    };
                    [*a, *b, *c, *d, *e, *f, year_end]
                },
                at: INVENTED_YEAR,
            }),
        ]),
        high: Part::Written(&[
            A_HIGH_MARGIN,
            OF_A_VALUE_AND_A_PRICE,
            YOU_ARE_RIGHT,
            THE_OTHER_TWO,
            YOU_ARE_WRONG,
            NO_SAFETY_IF_WRONG,
            ONE_ACCOUNT_AND_NOT_ADVICE,
        ]),
        low: Part::Written(&[
            A_LOW_MARGIN,
            OF_A_VALUE_AND_A_PRICE,
            YOU_ARE_RIGHT,
            THE_OTHER_TWO,
            YOU_ARE_WRONG,
            WRONG_EITHER_WAY,
            ONE_ACCOUNT_AND_NOT_ADVICE,
        ]),
        misleads: Part::Written(&[
            // F, "The flow is free cash flow, and not the flow to the firm":
            // "The margin of safety inherits both."
            Piece::Said("It is only as good as the estimate. Everything said under where the "),
            Piece::Term {
                words: "discounted cash flow value per share",
                of: Term::DiscountedCashFlowValue,
            },
            Piece::Said(" misleads holds here too, and where that estimate is too high, this "),
            Piece::Term {
                words: "margin",
                of: Term::MarginOfSafety,
            },
            Piece::Said(" is too wide. "),
            // F, "Where it is stated."
            AN_OLDER_FIGURE,
            NOT_BROUGHT_UP_TO_THE_PRICE,
            // F, "What no check can see", "The share count at Y beside a
            // price at T."
            Piece::Term {
                words: "Shares",
                of: Term::Share,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "issued",
                of: Term::Issue,
            },
            Piece::Said(" or "),
            Piece::Term {
                words: "bought back",
                of: Term::BuyingBackShares,
            },
            Piece::Said(" after that year are not seen. "),
            // The dividend discount record, "Consequences", "Harder", "Two
            // margins".
            Piece::Said("The "),
            Piece::Term {
                words: "dividend discount margin of safety",
                of: Term::DividendDiscountMarginOfSafety,
            },
            Piece::Said(" rests on another estimate, so the two can differ for one company. "),
            // Follows from the definition: for which company it is blank.
            Piece::Said(
                "There is no figure where there is no estimate, or where the estimate is zero or \
                 below. ",
            ),
            BLANK_WITHOUT_A_PRICE,
            THE_VALUE_STILL_STANDS,
        ]),
        source: Part::Written(&[
            THE_FORM_IS_THE_TOOLS,
            // The value's own source part.
            Piece::Said("The estimate follows Damodaran's survey of the ways to "),
            Piece::Term {
                words: "value a company",
                of: Term::Valuation,
            },
            Piece::Said(", as the "),
            Piece::Term {
                words: "discounted cash flow value per share",
                of: Term::DiscountedCashFlowValue,
            },
            Piece::Said(" says."),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE.entry.inputs,
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            NON_POSITIVE_FREE_CASH_FLOW,
            DISCOUNT_RATE_NOT_ABOVE_TERMINAL_GROWTH,
            NON_POSITIVE_DILUTED_SHARES,
            NON_POSITIVE_VALUE_PER_SHARE,
            NON_POSITIVE_CLOSE,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE.readings,
    derived: discounted_cash_flow_margin_of_safety,
};

/// The year test, so that a year's price is the only one read, then the value
/// and the price read side by side, then the two conditions in order.
fn discounted_cash_flow_margin_of_safety(computing: &Computing) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let (value, close) = beside_the_close(
        (DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE.derived)(computing),
        computing.close_at_valuation_date_beside(&read_at(
            computing,
            &DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE,
        )),
    )?;
    if value.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_VALUE_PER_SHARE));
    }
    margin_of_safety(&value, &close)
}

/// The form, written once for every margin of safety: `value` less `close`,
/// over `value`, or [`NON_POSITIVE_CLOSE`] where `close` is zero or below.
/// `value` is above zero, which the caller shows before asking.
pub(super) fn margin_of_safety(value: &Number, close: &Number) -> Result<Number, Reasons> {
    if close.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_CLOSE));
    }
    Ok(value
        .minus(close)
        .divided(value)
        .expect("the value is above zero"))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DISCOUNTED_CASH_FLOW_MARGIN_OF_SAFETY;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::discounted_cash_flow_value_per_share::DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DISCOUNTED_CASH_FLOW_MARGIN_OF_SAFETY.entry;
        assert_eq!(entry.name, "discounted_cash_flow_margin_of_safety");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        for words in [
            "The discounted cash flow value per share, less the unadjusted close at the \
             valuation date, over that value: the fraction by which the value could be too high \
             before the price stops being below it.",
            "free cash flow, operating cash flow less capital expenditure, over a year",
            "the preferred claim and non-controlling interests are not subtracted",
            "discounted_cash_flow_discount_rate",
            "discounted_cash_flow_growth_rate",
            "discounted_cash_flow_years",
            "discounted_cash_flow_terminal_growth_rate",
        ] {
            assert!(entry.meaning.contains(words), "{words}");
        }
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "non_positive_free_cash_flow",
                "discount_rate_not_above_terminal_growth",
                "non_positive_diluted_shares",
                "non_positive_value_per_share",
                "non_positive_close",
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "share_basis_date_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    #[test]
    fn its_inputs_and_readings_are_the_values() {
        let margin = &DISCOUNTED_CASH_FLOW_MARGIN_OF_SAFETY;
        let value = &DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE;
        assert_eq!(margin.entry.inputs, value.entry.inputs);
        assert_eq!(margin.readings, value.readings);
    }

    #[test]
    fn the_catalogue_keeps_the_two_entries_apart_where_the_record_does() {
        let margin = &DISCOUNTED_CASH_FLOW_MARGIN_OF_SAFETY.entry;
        let value = &DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE.entry;
        assert!(margin.conditions.contains(&SHARE_BASIS_DATE_NOT_A_DATE));
        assert!(!value.conditions.contains(&SHARE_BASIS_DATE_NOT_A_DATE));
        for entry in [margin, value] {
            assert!(!entry.name.contains("common"), "{}", entry.name);
            for read in [Concept::PreferredEquity, Concept::SharesOutstanding] {
                assert!(!entry.inputs.contains(&read), "{} {read:?}", entry.name);
            }
        }
    }

    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DISCOUNTED_CASH_FLOW_MARGIN_OF_SAFETY.entry;
        let used = [
            (
                "discounted cash flow value per share",
                Term::DiscountedCashFlowValue,
            ),
            ("unadjusted close", Term::UnadjustedClose),
            ("valuation date", Term::ValuationDate),
            ("free cash flow", Term::FreeCashFlow),
            ("operating cash flow", Term::OperatingCashFlow),
            ("capital expenditure", Term::CapitalExpenditure),
            ("forecast", Term::Forecast),
            ("forecast growth rate", Term::AssumedGrowthRate),
            ("terminal growth rate", Term::TerminalGrowthRate),
            ("discounted", Term::Discounted),
            ("discount rate", Term::DiscountRate),
            ("net debt", Term::NetDebt),
            ("instants", Term::Instant),
            ("diluted share", Term::DilutedShares),
            ("weighted over the year", Term::WeightedAverage),
            ("preferred claim", Term::PreferredClaim),
            ("non-controlling interests", Term::NonControllingInterests),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
