//! The dividend discount value per share: the mean of the dividends declared
//! per common share over the `dividend_discount_base_years` years ending at
//! the year it is computed at, grown once at `dividend_discount_growth_rate`,
//! over `dividend_discount_required_return` less that rate. Its four steps,
//! its settings, its conditions and how its absence composes are
//! `docs/adr/dividend-discount-valuation-and-margin-of-safety.md`'s, its
//! window `docs/adr/which-duration-precedes-a-duration.md`'s, and its one
//! group, every year of the window,
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the method
//! version.
//!
//! It is stated over a year, so at a duration that is not one it gives the
//! year test's one reason and makes no read. At a year it reads that year and
//! each year before it through the window's last, each reached only through
//! the series of years before, each read, and each counting once. A year the
//! series does not find is a reason, and so is every read beyond it: the
//! window is never shortened to the years found and never closed up across a
//! gap. A zero inside the window is a figure and counts in the mean. The
//! growth rate is the setting alone, so the computed `dividend_growth_rate`
//! is never read, and no price is read.
//!
//! Nothing in the history marks a special dividend, which the mean carries at
//! one part in `dividend_discount_base_years` for that many years, or a share
//! split inside the window, whose years then stand on different share bases.
//! The value reads no crossing and sees neither, and each raises it.
//!
//! The origins, not read from the workspace: Gordon, M.J., *The Investment,
//! Financing and Valuation of the Corporation*, Richard D. Irwin, 1962, for
//! the form; and Williams, J.B., *The Theory of Investment Value*, 1938, for
//! the present value of dividends.
//!
//! Source of the form: the chapter [`dividend_discount_models_cited`] names,
//! once, for these comments and for the source a reader is shown. Its printed
//! page numbers match their positions. The copy is 85,483 bytes and was read
//! again on 2026-12-30. Page 2:
//! "The Gordon growth model relates the value of a stock to its expected
//! dividends in the next time period, the cost of equity and the expected
//! growth rate in dividends." The equation that follows is set as an object
//! the page's text does not carry: the dividend expected one year on over the
//! required return less the growth rate, its terms defined beneath it as
//! "DPS1 = Expected Dividends one year from now (next period)", "ke= Required
//! rate of return for equity investors" and "g = Growth rate in dividends
//! forever". Page 3: "as the growth rate converges on the discount rate, the
//! value goes to infinity". Page 4: "If the growth rate exceeds the cost of
//! equity, the value per share becomes negative." The same page: "the Gordon
//! growth model is best suited for firms growing at a rate comparable to or
//! lower than the nominal growth in the economy and which have well
//! established dividend payout policies that they intend to continue into the
//! future."
//!
//! Page 5 values Consolidated Edison from "Dividends per share in 2000 =
//! $2.19", "Cost of Equity = 5.4% + 0.90*4% = 9%" and an expected growth rate
//! "= (1-0.6997)(0.1163) = 3.49%". Page 6, in an equation read from the
//! rendered page, forms the dividend expected one year on as that dividend
//! grown once, over 0.09 less 0.0349, and prints the value as "$41.15". That
//! figure is not the exact quotient of the printed inputs, which begins
//! 41.1330. The growth rate before rounding, 0.03492489, gives 41.1526, which
//! rounds to the page's figure. The tests pin both.
//!
//! Beside it, the survey [`survey_cited`] names, read again the same day.
//! Page 9:
//! "the value of a stock is the present value of dividends through infinity".
//! Page 10 sets the stable-growth equation as "Expected Dividends next
//! period" over "(Cost of equity - Expected growth rate in perpetuity", and
//! its footnote 11 names the origin of the present value: "Williams, J.B.,
//! 1938, Theory of Investment Value, Fraser Publishing company (reprint)."
//! Page 11, footnote 14, running onto page 12: "Gordon, M.J., 1962, The
//! Investment, Financing and Valuation of the Corporation, Homewood,
//! Illinois: Richard D. Irwin, Inc." Page 15: "There are two reasons why
//! dividend discount model remain widely used to value financial service
//! companies."
//!
//! No source fixes the base. The chapter's illustration takes one year's
//! dividend, and neither text states a rule for choosing a base from a
//! history. The mean over the window, the window's length and a zero at the
//! computing year as a condition are each the record's own decision:
//!
//! - The mean, because `dividends_declared_per_share` is the year's total,
//!   regular and special together, and
//!   `docs/adr/canonical-concepts-open-questions.md`, answer 6, says the
//!   valuation "must not take one period's declared total as a perpetuity".
//!   The mean does not remove a year's excess. It carries one part of it for
//!   each year of the window, where the computing year alone would carry the
//!   whole.
//! - The window's length, a setting whose domain starts at two, because one
//!   year is the base that sentence forbids.
//! - A zero at the computing year, because the mean alone would value a
//!   dividend that is not being declared as though it went on for ever, where
//!   page 4 confines the form to payout policies "that they intend to
//!   continue into the future", and because a filer that pays nothing would
//!   be valued at nothing, which is no valuation.
//!
//! The nearest passage in the chapter is page 15, of buybacks, whose ratio
//! "for any one year can be skewed by the fact that stock buybacks, unlike
//! dividends, are not smoothed out". It is said of another flow, and is cited
//! for the reasoning behind the mean only.

use std::cmp::Ordering;
use std::num::NonZeroUsize;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::{Concept, Row};

use super::discounted_cash_flow_value_per_share::{
    AN_ESTIMATE_AND_NO_PRICE, HIGH_NOT_KNOWN, INVENTED_YEAR, LOW_NOT_KNOWN,
};
use super::dividend_coverage_per_share::ZERO_DIVIDENDS_DECLARED_PER_SHARE;
use super::dividend_streak::NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE;
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, Year, year};
use super::reading::{mean, over_years, over_years_at};
use super::{Computing, Derivation, Entry, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::settings::sources::survey_cited;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Sentence, Told};

/// Where a passage of the chapter stands, by its page.
macro_rules! dividend_discount_models_cited {
    ($page:literal) => {
        concat!(
            "Damodaran, A., Investment Valuation, 2nd ed., John Wiley and Sons, 2002, chapter ",
            "13, \"Dividend Discount Models\", the author's own copy, ",
            "https://pages.stern.nyu.edu/~adamodar/pdfiles/valn2ed/ch13.pdf, 37 pages, ",
            "sha256 bf8fbef1797f91f8a8cc24aeb4de12ca0d7e746d7257c946e6e3a37189ef98c1, page ",
            $page,
        )
    };
}

pub(super) use dividend_discount_models_cited;

// D, here and in the margin's file, is
// `docs/adr/dividend-discount-valuation-and-margin-of-safety.md`. A page is
// the chapter's, or the survey's where it says so.

/// What the example's company declared a share in the year ending at `at`.
pub(super) const fn invented_dividend(at: Dated) -> Invented {
    Invented::Amount {
        of: Concept::DividendsDeclaredPerShare,
        at,
        amount: "3.01",
    }
}

/// The example's years before the one it is worked at, each declaring what
/// that one did, which the example says of every year at once.
pub(super) const INVENTED_YEARS_BEFORE: &[Invented] = &[
    invented_dividend(Dated::Over("2023-01-01", "2023-12-31")),
    invented_dividend(Dated::Over("2022-01-01", "2022-12-31")),
    invented_dividend(Dated::Over("2021-01-01", "2021-12-31")),
    invented_dividend(Dated::Over("2020-01-01", "2020-12-31")),
];

/// The required return less the growth rate is zero or below. At equality the
/// divisor is zero, and below it the chapter's page 4 says "the value per
/// share becomes negative".
pub(super) const REQUIRED_RETURN_NOT_ABOVE_GROWTH_RATE: &str =
    "required_return_not_above_growth_rate";

pub(super) const REQUIRED_RETURN_NOT_ABOVE_GROWTH_RATE_SAID: Sentence = Sentence {
    name: REQUIRED_RETURN_NOT_ABOVE_GROWTH_RATE,
    carries: &[],
    // D, "The `declined` conditions", when it holds.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "required return",
            of: Term::RequiredReturn,
        },
        Piece::Said(" is not above the "),
        Piece::Term {
            words: "growth rate",
            of: Term::AssumedGrowthRate,
        },
        Piece::Said(" set for the "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[
        // D, "The derivation, in formula order", "Undefined where r is not
        // above g."; and "The settings".
        Piece::Said(
            "Both rates are settings, so this says nothing of the company. The estimate supposes \
             a ",
        ),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" that grows for ever, and the "),
        Piece::Term {
            words: "required return",
            of: Term::RequiredReturn,
        },
        Piece::Said(
            " is what makes a dividend that comes later count for less. Damodaran calls the \
             required return the discount rate here, and writes that ",
        ),
        // Page 3.
        Piece::Quoted {
            words: "as the growth rate converges on the discount rate, the value goes to infinity",
            cited: dividend_discount_models_cited!("3"),
        },
        Piece::Beside(&[Term::AssumedGrowthRate]),
        // Page 4.
        Piece::Said(". Past that point, he writes, "),
        Piece::Quoted {
            words: "the value per share becomes negative",
            cited: dividend_discount_models_cited!("4"),
        },
        Piece::Beside(&[Term::Share]),
        Piece::Said(
            ". Neither is an estimate of anything. There is a figure again once the required \
             return is above the growth rate.",
        ),
    ])),
};

pub(super) const DIVIDEND_DISCOUNT_VALUE_PER_SHARE: Derivation = Derivation {
    entry: Entry {
        name: "dividend_discount_value_per_share",
        meaning: "The value per common share: the mean of the dividends declared per common \
                  share, regular and special together, over the dividend_discount_base_years \
                  years ending at this year, grown once at dividend_discount_growth_rate, over \
                  dividend_discount_required_return less that rate.",
        meaning_terms: &[
            Term::Common,
            Term::Mean,
            Term::Dividend,
            Term::Declared,
            Term::Regular,
            Term::SpecialDividend,
            Term::AssumedGrowthRate,
            Term::RequiredReturn,
        ],
        // D, its title and "Two metrics".
        plain_name: Part::Written(&[Piece::Said("Dividend discount value per share")]),
        measures: Part::Written(&[
            // D, "The derivation, in formula order", "The base dividend" and
            // "The settings".
            Piece::Said("An estimate of what one "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(" is worth, made from the "),
            Piece::Term {
                words: "dividends",
                of: Term::Dividend,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" on it. It takes the average dividend declared on one "),
            Piece::Term {
                words: "common share",
                of: Term::Common,
            },
            Piece::Said(
                " over several years, and supposes that it goes on for ever, growing each year at \
                 one rate chosen in the settings. A dividend that comes later counts for less, by \
                 the yearly ",
            ),
            Piece::Term {
                words: "return",
                of: Term::RequiredReturn,
            },
            Piece::Said(" an owner of the share is taken to require. "),
            AN_ESTIMATE_AND_NO_PRICE,
            // D, "The proof the implementing tasks bring", its first case,
            // with the mean of its years declared in each.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company declared a dividend of $"),
                    Told::Shown(invented_dividend(INVENTED_YEAR)),
                    Told::Said(
                        " a share in every year averaged. At the settings the tool starts with, \
                         its value per share is $",
                    ),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: INVENTED_YEARS_BEFORE,
                at: INVENTED_YEAR,
            }),
            // D, "The settings", the presets.
            Piece::Said(" Those settings are an average over "),
            Piece::Preset("dividend_discount_base_years"),
            Piece::Said(" years, growth of "),
            Piece::Preset("dividend_discount_growth_rate"),
            Piece::Said(" a year and a required return of "),
            Piece::Preset("dividend_discount_required_return"),
            Piece::Said(" a year. Each rate is "),
            Piece::Term {
                words: "a fraction of 1",
                of: Term::FractionOfOne,
            },
            Piece::Said("."),
        ]),
        high: Part::Written(&[
            // The form.
            Piece::Said("A larger "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(", faster growth or a lower "),
            Piece::Term {
                words: "required return",
                of: Term::RequiredReturn,
            },
            Piece::Said(" each make the figure higher. "),
            AN_ESTIMATE_AND_NO_PRICE,
            HIGH_NOT_KNOWN,
        ]),
        low: Part::Written(&[
            // The form.
            Piece::Said("A smaller "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(", slower growth or a higher "),
            Piece::Term {
                words: "required return",
                of: Term::RequiredReturn,
            },
            Piece::Said(" each make the figure lower. "),
            AN_ESTIMATE_AND_NO_PRICE,
            LOW_NOT_KNOWN,
        ]),
        misleads: Part::Written(&[
            // Page 3.
            Piece::Said("Damodaran writes that this way of "),
            Piece::Term {
                words: "valuing",
                of: Term::Valuation,
            },
            Piece::Said(" a "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(" is "),
            Piece::Quoted {
                words: "extremely sensitive to the inputs for the growth rate",
                cited: dividend_discount_models_cited!("3"),
            },
            Piece::Beside(&[Term::AssumedGrowthRate]),
            // D, "Nothing caps the value."
            Piece::Said(". The closer the growth rate comes to the "),
            Piece::Term {
                words: "required return",
                of: Term::RequiredReturn,
            },
            Piece::Said(", the larger the figure, and nothing limits how large. "),
            // Page 4.
            Piece::Said("He writes that it "),
            Piece::Quoted {
                words: "is best suited for firms growing at a rate comparable to or lower than \
                        the nominal growth in the economy and which have well established \
                        dividend payout policies that they intend to continue into the future",
                cited: dividend_discount_models_cited!("4"),
            },
            Piece::Beside(&[Term::Nominal, Term::Dividend, Term::Payout]),
            // Page 5.
            Piece::Said(". He also writes that it "),
            Piece::Quoted {
                words: "will under estimate the value of the stock in firms that consistently \
                        pay out less than they can afford and accumulate cash in the process",
                cited: dividend_discount_models_cited!("5"),
            },
            Piece::Beside(&[Term::Stock]),
            // The survey, page 14.
            Piece::Said(". For a company that pays out far more than it has, he writes, it "),
            Piece::Quoted {
                words: "can generate value estimates that are too optimistic",
                cited: survey_cited!("14"),
            },
            Piece::Beside(&[Term::EstimateOfValue]),
            // D, "What no check can see", "A filer outside the form."
            Piece::Said(". Nothing here says which kind a company is. Cash spent on "),
            Piece::Term {
                words: "buying back shares",
                of: Term::BuyingBackShares,
            },
            Piece::Said(" is not counted. "),
            // D, "What no check can see", "A grower under the presets."; and
            // "What it costs a grower."
            Piece::Said("A company that "),
            Piece::Term {
                words: "raises",
                of: Term::Raise,
            },
            Piece::Said(
                " its dividend reads low. The average of past years is below its latest dividend, \
                 and at the rates the tool starts with the dividend is taken to grow no faster \
                 than prices in general. ",
            ),
            // D, "What the mean does with an excess."; and "What a year inside
            // the window gives", "A zero."
            Piece::Said("A "),
            Piece::Term {
                words: "special dividend",
                of: Term::SpecialDividend,
            },
            Piece::Said(
                ", one a company does not mean to repeat, is spread over the years averaged and \
                 not removed, so it raises the figure in every year whose average holds it. A year \
                 with no dividend among those averaged lowers it. ",
            ),
            // D, "What no check can see", "A split inside the window."
            Piece::Said("If the shares were "),
            Piece::Term {
                words: "split",
                of: Term::Split,
            },
            Piece::Said(
                " within the years averaged, dividends from before the split can be averaged with \
                 dividends from after it. The figure is then wrong, most often too high, and \
                 nothing marks it. ",
            ),
            // D, "The presets and their reasons", "What it is not."
            Piece::Said("The required return the tool starts with is the whole "),
            Piece::Term {
                words: "market",
                of: Term::Market,
            },
            Piece::Said("'s, and not one worked out for this company. "),
            // D, "By kind".
            Piece::Said("For an "),
            Piece::Term {
                words: "investment company",
                of: Term::InvestmentCompany,
            },
            Piece::Said(
                " the tool still works the figure out, but no source it has read speaks of one, \
                 and it does not know which way the figure is wrong. ",
            ),
            // D, "What no check can see", "The value at Y beside a price at
            // T."; and "Which periods".
            Piece::Said(
                "It is an estimate as of the end of its year, and is not brought up to today. It \
                 is worked out for a whole year alone, because a ",
            ),
            Piece::Term {
                words: "quarter",
                of: Term::Quarter,
            },
            Piece::Said("'s dividend would be taken for a year's. "),
            // Follows from the definition: for which company it is blank.
            Piece::Said("There is no figure where the company "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(
                " no dividend in that year, or where the required return is not above the growth \
                 rate. There is none either where the tool has too few years to average, could not \
                 read the dividend of one of them, read one below zero, or read them in more than \
                 one ",
            ),
            Piece::Term {
                words: "currency",
                of: Term::Currency,
            },
            Piece::Said(". It needs no "),
            Piece::Term {
                words: "share price",
                of: Term::SharePrice,
            },
            Piece::Said("."),
        ]),
        source: Part::Written(&[
            // Page 2.
            Piece::Said("Damodaran's book Investment "),
            Piece::Term {
                words: "Valuation",
                of: Term::Valuation,
            },
            Piece::Said(", its chapter on "),
            Piece::Term {
                words: "dividend discount models",
                of: Term::DividendDiscount,
            },
            Piece::Said(". The one used here "),
            Piece::Quoted {
                words: "relates the value of a stock to its expected dividends in the next time \
                        period, the cost of equity and the expected growth rate in dividends",
                cited: dividend_discount_models_cited!("2"),
            },
            Piece::Beside(&[
                Term::Stock,
                Term::Dividend,
                Term::CostOfEquity,
                Term::AssumedGrowthRate,
            ]),
            // The same page, "Required rate of return for equity investors";
            // D, "The base dividend", "No source fixes this base.", "A zero at
            // Y is a condition, and not a figure of zero."; and D, "Sources",
            // "The origins".
            Piece::Said(". The cost of equity is the "),
            Piece::Term {
                words: "return",
                of: Term::RequiredReturn,
            },
            Piece::Said(" a "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(
                "'s owners require. Starting from the average of several years is the tool's own \
                 choice, and so is showing no figure for a year with no dividend. The model is \
                 older than his book. The tool's record of it names books by Gordon and by \
                 Williams, and neither has been read for this tool. The form is one author's \
                 account.",
            ),
        ]),
        unit: Unit::CurrencyPerShare,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::DividendsDeclaredPerShare],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
            ZERO_DIVIDENDS_DECLARED_PER_SHARE,
            REQUIRED_RETURN_NOT_ABOVE_GROWTH_RATE,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
        ],
    },
    readings: &[None],
    derived: dividend_discount_value_per_share,
};

/// The year test, then every read of the window, then the one-currency rule
/// over the window, then the three conditions in their order, then the base
/// dividend, the dividend expected one year on, and the value.
///
/// Where the conditions have passed, every figure read is at least zero and
/// the computing year's is above it, one plus the growth rate is above zero
/// by the setting's domain and the divisor is above zero, so the value is
/// above zero.
fn dividend_discount_value_per_share(computing: &Computing) -> Result<Number, Reasons> {
    let year = year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let (dividends_declared_per_share, base_years) = window(computing);
    let settings = computing.settings();
    let dividends = over_years(&year, dividends_declared_per_share, base_years)?;
    in_one_currency(&[&read_at(&year)])?;

    if dividends
        .iter()
        .any(|dividend| dividend.sign() == Ordering::Less)
    {
        return Err(declined(NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE));
    }
    let computing_year = dividends.first().expect("a series begins at its own year");
    if computing_year.sign() == Ordering::Equal {
        return Err(declined(ZERO_DIVIDENDS_DECLARED_PER_SHARE));
    }
    let growth_rate = settings.dividend_discount_growth_rate();
    let required_return_less_growth = settings
        .dividend_discount_required_return()
        .minus(growth_rate);
    if required_return_less_growth.sign() != Ordering::Greater {
        return Err(declined(REQUIRED_RETURN_NOT_ABOVE_GROWTH_RATE));
    }

    let base_dividend = mean(dividends.into_iter());
    let expected_one_year_on = base_dividend.times(&Number::one().plus(growth_rate));
    Ok(expected_one_year_on
        .divided(&required_return_less_growth)
        .expect("the required return is above the growth rate"))
}

/// The one input the value reads, and how many years ending at the year
/// computed at it reads it over.
fn window(computing: &Computing) -> (Concept, NonZeroUsize) {
    let &[dividends_declared_per_share] = DIVIDEND_DISCOUNT_VALUE_PER_SHARE.entry.inputs else {
        unreachable!("the value reads one input")
    };
    (
        dividends_declared_per_share,
        NonZeroUsize::from(computing.settings().dividend_discount_base_years()),
    )
}

/// Each year's dividend the value reads at `year`, at the row it is read at,
/// in series order: the figure a margin of safety puts beside the close.
pub(super) fn read_at<'a>(year: &Year<'_, 'a>) -> Vec<(&'a Row, Concept)> {
    let (dividends_declared_per_share, base_years) = window(year.computing());
    over_years_at(year, dividends_declared_per_share, base_years)
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{DIVIDEND_DISCOUNT_VALUE_PER_SHARE, REQUIRED_RETURN_NOT_ABOVE_GROWTH_RATE};
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{DERIVATIONS, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_DISCOUNT_VALUE_PER_SHARE.entry;
        assert_eq!(entry.name, "dividend_discount_value_per_share");
        assert!(entry.name.contains("per_share"));
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "The value per common share: the mean of the dividends declared per common share, \
             regular and special together, over the dividend_discount_base_years years ending \
             at this year, grown once at dividend_discount_growth_rate, over \
             dividend_discount_required_return less that rate."
        );
        assert_eq!(entry.unit, Unit::CurrencyPerShare);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::DividendsDeclaredPerShare]);
        for unread in [Concept::DividendsPaid, Concept::SharesOutstanding] {
            assert!(!entry.inputs.contains(&unread), "{unread:?}");
        }
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "negative_dividends_declared_per_share",
                "zero_dividends_declared_per_share",
                "required_return_not_above_growth_rate",
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                INPUT_NOT_A_DECIMAL
            ]
        );
        for unlisted in [
            "non_positive_value_per_share",
            "share_basis_date_not_a_date",
        ] {
            assert!(entry.declined().all(|condition| condition != unlisted));
        }
        assert_eq!(
            REQUIRED_RETURN_NOT_ABOVE_GROWTH_RATE,
            "required_return_not_above_growth_rate"
        );
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| {
                derivation.entry.name == DIVIDEND_DISCOUNT_VALUE_PER_SHARE.entry.name
            })
            .count();
        assert_eq!(named, 1);
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DIVIDEND_DISCOUNT_VALUE_PER_SHARE.entry;
        let used = [
            ("common share", Term::Common),
            ("the mean", Term::Mean),
            ("dividends", Term::Dividend),
            ("declared", Term::Declared),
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
