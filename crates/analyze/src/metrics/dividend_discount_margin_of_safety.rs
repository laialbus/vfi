//! The dividend discount margin of safety: the dividend discount value per
//! share less the unadjusted close at the valuation date, over that value. It
//! is stated over a year, built on [`DIVIDEND_DISCOUNT_VALUE_PER_SHARE`], and
//! every year's margin is that year's value against the one close. It carries
//! no threshold.
//!
//! The form, the value less the close over the value, is
//! `docs/adr/discounted-cash-flow-and-margin-of-safety.md`'s decision, which
//! `docs/adr/dividend-discount-valuation-and-margin-of-safety.md` adopts by
//! name: over the value, the margin is the share of the estimate that can be
//! lost before the purchase is no bargain. It is written once, beside the
//! discounted cash flow margin, and reached from there. The term is from
//! Graham, B., *The Intelligent Investor*, the chapter "Margin of Safety as
//! the Central Concept of Investment", not read from the workspace, cited for
//! the concept and not for the formula.
//!
//! The close is put beside the value only where the share-basis rule holds,
//! whose comparisons and condition are `docs/adr/share-basis-rule-dates.md`'s.
//! The date the rule is asked at is the dividend discount record's: E is the
//! end of the year computed at. That record names the exposure this leaves
//! open, a split inside the window before that year's end, which sets the
//! window's years on different share bases and which the rule at that E does
//! not see. `tests/dividend_discount_margin_of_safety.rs` pins it without
//! closing it.
//!
//! The value and the price read are both made and neither stops the other,
//! so a filer with no price still has the value and the reason this is
//! missing. Where the value is absent its reasons are given as it gives them,
//! `not_in_one_currency` among them, and the price read's one reason follows.
//! Where the value is a figure it is above zero, so no condition is asked of
//! it.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;

use super::discounted_cash_flow_margin_of_safety::{
    A_HIGH_MARGIN, A_LOW_MARGIN, NO_SAFETY_IF_WRONG, NON_POSITIVE_CLOSE,
    NOT_BROUGHT_UP_TO_THE_PRICE, OF_A_VALUE_AND_A_PRICE, THE_FORM_IS_THE_TOOLS, THE_OTHER_TWO,
    THE_VALUE_STILL_STANDS, WHAT_A_MARGIN_IS, WRONG_EITHER_WAY, YOU_ARE_RIGHT, YOU_ARE_WRONG,
    margin_of_safety,
};
use super::discounted_cash_flow_value_per_share::INVENTED_YEAR;
use super::dividend_coverage_per_share::ZERO_DIVIDENDS_DECLARED_PER_SHARE;
use super::dividend_discount_value_per_share::{
    DIVIDEND_DISCOUNT_VALUE_PER_SHARE, INVENTED_YEARS_BEFORE,
    REQUIRED_RETURN_NOT_ABOVE_GROWTH_RATE, invented_dividend, read_at,
};
use super::dividend_streak::NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE;
use super::market_capitalisation::{
    AN_OLDER_FIGURE, BLANK_WITHOUT_A_PRICE, ONE_ACCOUNT_AND_NOT_ADVICE,
};
use super::reading::currency::NOT_IN_ONE_CURRENCY;
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::{Computing, Derivation, Entry, Shape, Unit};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Told};

pub(super) const DIVIDEND_DISCOUNT_MARGIN_OF_SAFETY: Derivation = Derivation {
    entry: Entry {
        name: "dividend_discount_margin_of_safety",
        meaning: "The dividend discount value per share, less the unadjusted close at the \
                  valuation date, over that value: the fraction by which the value could be too \
                  high before the price stops being below it. The value is the mean of the \
                  dividends declared per common share, regular and special together, over the \
                  dividend_discount_base_years years ending at this year, grown once at \
                  dividend_discount_growth_rate, over dividend_discount_required_return less \
                  that rate.",
        meaning_terms: &[
            Term::DividendDiscountValue,
            Term::UnadjustedClose,
            Term::ValuationDate,
            Term::Mean,
            Term::Dividend,
            Term::Declared,
            Term::Common,
            Term::Regular,
            Term::SpecialDividend,
            Term::AssumedGrowthRate,
            Term::RequiredReturn,
        ],
        // D, here and below, is as the value's file has it. D, "Two metrics".
        plain_name: Part::Written(&[Piece::Said("Dividend discount margin of safety")]),
        measures: Part::Written(&[
            // D, "Two metrics" and "The margin of safety".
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
                words: "dividend discount value per share",
                of: Term::DividendDiscountValue,
            },
            Piece::Said(", which is made from the "),
            Piece::Term {
                words: "dividends",
                of: Term::Dividend,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" on the share. "),
            WHAT_A_MARGIN_IS,
            // D, "The proof the implementing tasks bring", its margin at a
            // price, over the value's own example.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company declared a dividend of $"),
                    Told::Shown(invented_dividend(INVENTED_YEAR)),
                    Told::Said(" a share in every year averaged. At a share price of $"),
                    Told::Shown(Invented::Close {
                        asked: "2025-06-30",
                        traded: "2025-06-30",
                        close: "38.25",
                    }),
                    Told::Said(" and the settings the tool starts with, its "),
                    Told::Term {
                        words: "margin of safety",
                        of: Term::MarginOfSafety,
                    },
                    Told::Said(" is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &{
                    let [a, b, c, d] = INVENTED_YEARS_BEFORE else {
                        panic!("the value's example leaves out as many years as are named here");
                    };
                    let year_end = Invented::Close {
                        asked: "2024-12-31",
                        traded: "2024-12-31",
                        close: "50",
                    };
                    [*a, *b, *c, *d, year_end]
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
            // D, "How absence composes", item 4: "The margin is built on the
            // value."
            Piece::Said("It is only as good as the estimate. Everything said under where the "),
            Piece::Term {
                words: "dividend discount value per share",
                of: Term::DividendDiscountValue,
            },
            Piece::Said(" misleads holds here too, and where that estimate is too high, this "),
            Piece::Term {
                words: "margin",
                of: Term::MarginOfSafety,
            },
            Piece::Said(" is too wide. "),
            // D, "Where it is stated."
            AN_OLDER_FIGURE,
            // D, "What no check can see", "The value at Y beside a price at
            // T."
            NOT_BROUGHT_UP_TO_THE_PRICE,
            // D, "What no check can see", "A split inside the window."
            Piece::Said("The tool leaves a blank where the "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(" were "),
            Piece::Term {
                words: "split",
                of: Term::Split,
            },
            Piece::Said(
                " after the year ended, and does not see a split within the years averaged. ",
            ),
            // D, "Consequences", "Harder", "Two margins".
            Piece::Said("The "),
            Piece::Term {
                words: "discounted cash flow margin of safety",
                of: Term::DiscountedCashFlowMarginOfSafety,
            },
            Piece::Said(" rests on another estimate, so the two can differ for one company. "),
            // Follows from the definition: for which company it is blank.
            Piece::Said("There is no figure where there is no estimate. "),
            BLANK_WITHOUT_A_PRICE,
            THE_VALUE_STILL_STANDS,
        ]),
        source: Part::Written(&[
            THE_FORM_IS_THE_TOOLS,
            // The value's own source part.
            Piece::Said("The estimate follows the chapter on "),
            Piece::Term {
                words: "dividend discount models",
                of: Term::DividendDiscount,
            },
            Piece::Said(" in Damodaran's book Investment "),
            Piece::Term {
                words: "Valuation",
                of: Term::Valuation,
            },
            Piece::Said(", as the "),
            Piece::Term {
                words: "dividend discount value per share",
                of: Term::DividendDiscountValue,
            },
            Piece::Said(" says."),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: DIVIDEND_DISCOUNT_VALUE_PER_SHARE.entry.inputs,
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
            ZERO_DIVIDENDS_DECLARED_PER_SHARE,
            REQUIRED_RETURN_NOT_ABOVE_GROWTH_RATE,
            NON_POSITIVE_CLOSE,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: DIVIDEND_DISCOUNT_VALUE_PER_SHARE.readings,
    derived: dividend_discount_margin_of_safety,
};

/// The year test, so that a year's price is the only one read, then the value
/// and the price read side by side, then the form and its one condition.
fn dividend_discount_margin_of_safety(computing: &Computing) -> Result<Number, Reasons> {
    let year = year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let (value, close) = beside_the_close(
        (DIVIDEND_DISCOUNT_VALUE_PER_SHARE.derived)(computing),
        computing.close_at_valuation_date_beside(&read_at(&year)),
    )?;
    if value.sign() != Ordering::Greater {
        unreachable!("the value is above zero wherever it is a figure");
    }
    margin_of_safety(&value, &close)
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DIVIDEND_DISCOUNT_MARGIN_OF_SAFETY;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::dividend_discount_value_per_share::DIVIDEND_DISCOUNT_VALUE_PER_SHARE;
    use crate::metrics::{DERIVATIONS, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_DISCOUNT_MARGIN_OF_SAFETY.entry;
        assert_eq!(entry.name, "dividend_discount_margin_of_safety");
        assert!(!entry.name.contains("per_share"));
        assert_eq!(
            entry.meaning,
            "The dividend discount value per share, less the unadjusted close at the valuation \
             date, over that value: the fraction by which the value could be too high before the \
             price stops being below it. The value is the mean of the dividends declared per \
             common share, regular and special together, over the dividend_discount_base_years \
             years ending at this year, grown once at dividend_discount_growth_rate, over \
             dividend_discount_required_return less that rate."
        );
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "negative_dividends_declared_per_share",
                "zero_dividends_declared_per_share",
                "required_return_not_above_growth_rate",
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
        let margin = &DIVIDEND_DISCOUNT_MARGIN_OF_SAFETY;
        let value = &DIVIDEND_DISCOUNT_VALUE_PER_SHARE;
        assert_eq!(margin.entry.inputs, [Concept::DividendsDeclaredPerShare]);
        assert_eq!(margin.entry.inputs, value.entry.inputs);
        assert_eq!(margin.readings, value.readings);
    }

    #[test]
    fn the_catalogue_keeps_the_two_entries_apart_where_the_record_does() {
        let margin = &DIVIDEND_DISCOUNT_MARGIN_OF_SAFETY.entry;
        let value = &DIVIDEND_DISCOUNT_VALUE_PER_SHARE.entry;
        let lists = |conditions: &[&str], condition: &str| conditions.contains(&condition);
        for listed in ["share_basis_date_not_a_date", "non_positive_close"] {
            assert!(lists(margin.conditions, listed), "{listed}");
        }
        assert!(!lists(margin.conditions, "non_positive_value_per_share"));
        for unlisted in [
            "share_basis_date_not_a_date",
            "non_positive_close",
            "non_positive_value_per_share",
        ] {
            assert!(!lists(value.conditions, unlisted), "{unlisted}");
        }
        for entry in [margin, value] {
            assert!(!entry.name.contains("common"), "{}", entry.name);
            for unread in [Concept::DividendsPaid, Concept::SharesOutstanding] {
                assert!(!entry.inputs.contains(&unread), "{} {unread:?}", entry.name);
            }
        }
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| {
                derivation.entry.name == DIVIDEND_DISCOUNT_MARGIN_OF_SAFETY.entry.name
            })
            .count();
        assert_eq!(named, 1);
    }

    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DIVIDEND_DISCOUNT_MARGIN_OF_SAFETY.entry;
        let used = [
            (
                "dividend discount value per share",
                Term::DividendDiscountValue,
            ),
            ("unadjusted close", Term::UnadjustedClose),
            ("valuation date", Term::ValuationDate),
            ("the mean", Term::Mean),
            ("dividends", Term::Dividend),
            ("declared", Term::Declared),
            ("common share", Term::Common),
            ("regular", Term::Regular),
            ("special", Term::SpecialDividend),
            ("dividend_discount_growth_rate", Term::AssumedGrowthRate),
            ("dividend_discount_required_return", Term::RequiredReturn),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
