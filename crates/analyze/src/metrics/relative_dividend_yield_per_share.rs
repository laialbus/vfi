//! Relative yield: a year's dividend yield at the valuation date's close over
//! the mean of the filer's own yields at the `relative_dividend_yield_years`
//! years before it, each at its own year's close. Its form, its years, its
//! three conditions and how its absence composes are
//! `docs/adr/relative-dividend-yield.md`'s, and its window
//! `docs/adr/which-duration-precedes-a-duration.md`'s, under the method
//! version.
//!
//! It is stated over a year, so at a duration that is not one it gives the
//! year test's one reason and makes no read. At a year it makes the yield's
//! two reads, and then the two of
//! [`super::dividend_yield_at_own_close`] at each year before, in series
//! order. None stops another and identical reasons are not merged. It is not
//! built on the yield's outcome: a condition is asked only where every read
//! and every price read gave a number, so this metric and the yield can give
//! different reasons at one year. The close at the year's own end enters no
//! figure, and the year's own yield there is not among the past yields. The
//! mean is never taken over the years the series did find.
//!
//! The origin of the method, which `docs/adr/price-provider.md` names: Weiss
//! and Lowe, *Dividends Don't Lie*, 1988, not read from the workspace.
//!
//! Source: the pages of Investment Quality Trends, live HTML with no stable
//! digest. The address of each and the days it was read stand once, in
//! `constants/select_blue_chip.rs`, and each is said here by its title.
//!
//! - Whose method the pages state, "About":
//!   "Investment Quality Trends is the creation of our Publisher Emerita, the
//!   incomparable Geraldine Weiss." And: "Mrs. Weiss co-authored the seminal
//!   work for dividend-centric value investing; Dividends Don’t Lie."
//! - The notion, a stock's current yield judged against that stock's own past
//!   yields, "Value Identification Basics": "Our Profiles of Value, the study
//!   and identification of the historically repetitive patterns of undervalue
//!   and overvalue areas of dividend- yield, is how we identify value, or when
//!   to buy, sell, or hold." And: "When a stock has passed this filter for its
//!   qualitative characteristics, we then analyze it further to determine its
//!   historically repetitive areas of undervalued and overvalued dividend
//!   yield."
//! - The comparison confined to payers, the same page: the filter is "six
//!   following qualifications", of which a stock meets "at least five", one
//!   reading "At least 25 years of uninterrupted dividends". Beside it,
//!   "Newsletter Content Overview": "one should purchase the top
//!   dividend-paying stocks when the dividend yield is historically high, sell when the dividend yield
//!   declines to historic lows and completely avoid stocks which pay no
//!   dividend at all".
//! - The past yields being the stock's own, "Dividend Increases & Yields to
//!   Watch": "The dividend yields indicating the Undervalue area
//!   have been established over multiple market cycles. Although these
//!   low-price/high-yield areas are repetitive, they are neither absolute nor
//!   inviolate." Two levels the page prints enter the derivation nowhere,
//!   each measured from an area this figure does not form: "In fact, a range
//!   of 10 percent above and below Undervalue is normal." and "deviates 30
//!   percent or 3 standard deviations or more from its historically
//!   repetitive area of Undervalue".
//! - What the figure is not, "Understanding IQT Data Tables":
//!   "Dividend- the current annual cash dividend.", "Yield-
//!   the current yield represented as a percent - (dividend/price) X 100.",
//!   "Hi Yld- This is the historical yield at Undervalue (or high yield)."
//!   and "Lo Yld- This is the historical yield at Overvalue (or low yield)."
//!
//! The current yield's form, and a zero dividend as a figure, are cited at
//! [`super::dividend_yield_per_share`], and a past year's yield at
//! [`super::dividend_yield_at_own_close`].
//!
//! What the pages do not state, so that each is the record's own decision:
//!
//! - A formula for setting a yield against its past, or a statistic of the
//!   past yields. The mean reads every year the same way and one year moves
//!   it by one part in `relative_dividend_yield_years`.
//! - A count of years, which is the setting.
//! - A date for a past yield. The close at each past fiscal period end is the
//!   provider record's.
//! - A past year that declared nothing as a condition,
//!   [`ZERO_PAST_YEAR_DIVIDENDS_DECLARED_PER_SHARE`].
//! - The fiscal year's declared total as the dividend, where the pages' is
//!   "the current annual cash dividend".
//!
//! What no check can see. The past closes are fiscal period ends' and not the
//! turning points of a yield's cycle, so the figure is not the newsletter's
//! Undervalue or Overvalue reading. A special dividend at the year stated at
//! lifts the figure by the whole of itself, and nothing in the history marks
//! it. And the form cannot tell a price that fell before a cut from value:
//! "A yield that is unusually high may indicate a company has a problem and
//! is being sold off.", the data tables page says.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::{Reason, Reasons};
use vfi_contracts::canonical_concepts::Concept;

use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::dividend_streak::NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE;
use super::dividend_yield_at_own_close::{AtOwnClose, reads_before};
use super::dividend_yield_per_share::{
    DIVIDEND_YIELD_FORM, UNUSUALLY_HIGH, YEAR_END_PRICE_CITED, dividend_yield,
};
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close, currency_once};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::reading::{mean, read_at};
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::constants::select_blue_chip::{
    INVESTMENT_QUALITY_TRENDS_DATA_TABLES_CITED, INVESTMENT_QUALITY_TRENDS_YIELDS_CITED,
};
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Sentence, Told};

/// How many earlier years are averaged, as a sentence fills it in.
const YEARS: Piece = Piece::Preset("relative_dividend_yield_years");

/// The year the example is worked over.
const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

/// What the example's company declared a share in each year averaged.
const fn invented_dividend(at: Dated) -> Invented {
    Invented::Amount {
        of: Concept::DividendsDeclaredPerShare,
        at,
        amount: "2",
    }
}

/// The example's share price at the end of each year averaged.
const fn invented_close(end: &'static str) -> Invented {
    Invented::Close {
        asked: end,
        traded: end,
        close: "50",
    }
}

/// A year read before the year stated at declared a dividend per common share
/// of zero.
///
/// Counted, the zero would lower the mean and raise the figure. v2 set this
/// concept's silence to zero under the test that "a wrongly-read zero cannot
/// flatter the company on any metric that consumes the concept", and relative
/// yield is a consumer the catalogue names. A true zero misleads the same
/// way: a filer that began paying inside the window would read far above one,
/// which says the dividend is new and nothing of the price. The cost: a
/// recent initiator, and a filer that suspended once, are absent until
/// `relative_dividend_yield_years` paying years stand behind the year
/// computed at.
///
/// The characters are new because neither other zero is this one.
/// `zero_dividends_declared_per_share` is "a zero at the year the metric is
/// stated at", which here is the figure `0` and no condition, and
/// `zero_base_year_dividends_declared_per_share` is a zero at the growth
/// rate's base year.
const ZERO_PAST_YEAR_DIVIDENDS_DECLARED_PER_SHARE: &str =
    "zero_past_year_dividends_declared_per_share";

pub(super) const ZERO_PAST_YEAR_DIVIDENDS_DECLARED_PER_SHARE_SAID: Sentence = Sentence {
    name: ZERO_PAST_YEAR_DIVIDENDS_DECLARED_PER_SHARE,
    carries: &[],
    // The record, "The `declined` conditions", the condition's meaning.
    said: Part::Written(&[
        Piece::Said("The company "),
        Piece::Term {
            words: "declared",
            of: Term::Declared,
        },
        Piece::Said(" no "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" in at least one of the earlier years this figure averages."),
    ]),
    account: Some(Part::Written(&[
        // The same section, "A past year that declared nothing declines. It
        // is not counted as a yield of zero."
        Piece::Said("This figure compares a company's "),
        Piece::Term {
            words: "dividend yield",
            of: Term::DividendYield,
        },
        Piece::Said(" with its own average over earlier years. A year with no "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(
            ", counted as 0, would pull that average down and make the figure look high. That \
             would say that the dividend is new, or had stopped for a time, and nothing of the ",
        ),
        Piece::Term {
            words: "share's price",
            of: Term::SharePrice,
        },
        Piece::Said(
            ". So the tool leaves the figure blank. It comes back once every year it averages has \
             a dividend. ",
        ),
        // The record, "By kind", the zero arm of the conditional silence.
        Piece::Said("A year in which the company's "),
        Piece::Term {
            words: "filings",
            of: Term::Filing,
        },
        Piece::Said(" say nothing of dividends is read as a year with none."),
    ])),
};

pub(super) const RELATIVE_DIVIDEND_YIELD_PER_SHARE: Derivation = Derivation {
    entry: Entry {
        name: "relative_dividend_yield_per_share",
        meaning: "The dividend yield per common share at this year, the year's dividends \
                  declared per common share, regular and special together, over the unadjusted \
                  close at the valuation date, over the mean of the filer's own yields at the \
                  relative_dividend_yield_years years before it, each of those a year's \
                  dividends declared per common share over the unadjusted close on the last \
                  trading day on or before that year's own end.",
        meaning_terms: &[
            Term::DividendYield,
            Term::Common,
            Term::Dividend,
            Term::Declared,
            Term::Regular,
            Term::SpecialDividend,
            Term::UnadjustedClose,
            Term::ValuationDate,
            Term::Mean,
            Term::Filer,
            Term::TradingDay,
        ],
        // The record, "The name".
        plain_name: Part::Written(&[Piece::Said("Relative dividend yield")]),
        measures: Part::Written(&[
            // The record, "The derivation, in formula order" and "Why the
            // mean".
            Piece::Said("How a company's "),
            Piece::Term {
                words: "dividend yield",
                of: Term::DividendYield,
            },
            Piece::Said(
                " for this year compares with its own average over earlier years. A dividend yield \
                 is a year's ",
            ),
            Piece::Term {
                words: "dividends",
                of: Term::Dividend,
            },
            Piece::Said(" on one "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(", compared with the "),
            Piece::Term {
                words: "share's price",
                of: Term::SharePrice,
            },
            Piece::Said(
                ". This year's is set against the share price on the day chosen for prices, and \
                 each earlier year's against the price at the end of that year. How many earlier \
                 years are averaged is a setting, which starts at ",
            ),
            YEARS,
            // The record, "Why the mean", its last item, and "A zero at Y
            // gives the figure `0`."
            Piece::Said(
                ". At 1 the yield equals that average. Above 1 it is higher, and below 1 it is \
                 lower. It is 0 when the company ",
            ),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" no dividend this year and did in every year averaged. "),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company has a share price of $"),
                    Told::Shown(Invented::Close {
                        asked: "2025-06-30",
                        traded: "2025-06-30",
                        close: "60",
                    }),
                    Told::Said(" and declared $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::DividendsDeclaredPerShare,
                        at: INVENTED_YEAR,
                        amount: "3",
                    }),
                    Told::Said(" a share this year. In every year averaged it declared $"),
                    Told::Shown(invented_dividend(Dated::Over("2023-01-01", "2023-12-31"))),
                    Told::Said(" a share, and its share price ended the year at $"),
                    Told::Shown(invented_close("2023-12-31")),
                    Told::Said(". Its relative dividend yield is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[
                    invented_close("2024-12-31"),
                    invented_dividend(Dated::Over("2022-01-01", "2022-12-31")),
                    invented_close("2022-12-31"),
                    invented_dividend(Dated::Over("2021-01-01", "2021-12-31")),
                    invented_close("2021-12-31"),
                    invented_dividend(Dated::Over("2020-01-01", "2020-12-31")),
                    invented_close("2020-12-31"),
                    invented_dividend(Dated::Over("2019-01-01", "2019-12-31")),
                    invented_close("2019-12-31"),
                ],
                at: INVENTED_YEAR,
            }),
        ]),
        high: Part::Written(&[
            // The publisher's page on its tables, "Hi Yld" and "Undervalue
            // Lo Pr", "the low price (Undervalue price) that the stock will
            // reach when undervalued based on its historical high yield
            // profile".
            Piece::Said("Investment Quality Trends, a newsletter on "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(", reads a share's "),
            Piece::Term {
                words: "yield",
                of: Term::DividendYield,
            },
            Piece::Said(
                " against that share's own past yields. What it looks for at the high end is ",
            ),
            Piece::Quoted {
                words: "the historical yield at Undervalue (or high yield)",
                cited: INVESTMENT_QUALITY_TRENDS_DATA_TABLES_CITED,
            },
            Piece::Beside(&[Term::DividendYield, Term::UndervalueArea]),
            // The record, "Why the mean", "What the figure is not."
            Piece::Said(". Undervalue is its word for where it takes the "),
            Piece::Term {
                words: "share's price",
                of: Term::SharePrice,
            },
            Piece::Said(
                " to be low. The tool does not work out that point, so a figure above 1 does not \
                 say that a share is cheap.",
            ),
        ]),
        low: Part::Written(&[
            // The same page, "Lo Yld" and "Overvalue Hi Pr", "the high price
            // (Overvalue price) that the stock will reach when overvalued
            // based on the current dividend and its historical low yield
            // profile".
            Piece::Said("Investment Quality Trends, a newsletter on "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(", reads a share's "),
            Piece::Term {
                words: "yield",
                of: Term::DividendYield,
            },
            Piece::Said(
                " against that share's own past yields. What it looks for at the low end is ",
            ),
            Piece::Quoted {
                words: "the historical yield at Overvalue (or low yield)",
                cited: INVESTMENT_QUALITY_TRENDS_DATA_TABLES_CITED,
            },
            Piece::Beside(&[Term::DividendYield, Term::Overvalue]),
            // The record, as above.
            Piece::Said(". "),
            Piece::Term {
                words: "Overvalue",
                of: Term::Overvalue,
            },
            Piece::Said(" is its word for where it takes the "),
            Piece::Term {
                words: "share's price",
                of: Term::SharePrice,
            },
            Piece::Said(
                " to be high. The tool does not work out that point, so a figure below 1 does not \
                 say that a share is expensive.",
            ),
        ]),
        misleads: Part::Written(&[
            // The record, "What no check can see", "The figure is not the
            // newsletter's." and "The past closes are fiscal period ends'".
            Piece::Said(
                "This figure follows an idea of Investment Quality Trends, but it is not that \
                 newsletter's own figure. The tool sees one ",
            ),
            Piece::Term {
                words: "share price",
                of: Term::SharePrice,
            },
            Piece::Said(" a year, the last of each year averaged, so a high or a low "),
            Piece::Term {
                words: "yield",
                of: Term::DividendYield,
            },
            Piece::Said(
                " between those days is missed. The newsletter says of its own areas of high yield \
                 that ",
            ),
            // The publisher's page on yields.
            Piece::Quoted {
                words: "they are neither absolute nor inviolate",
                cited: INVESTMENT_QUALITY_TRENDS_YIELDS_CITED,
            },
            // The record, the same section, "A high figure from a fallen
            // price before a cut."
            Piece::Said(". A high figure can come from a share price that fell before a "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" was "),
            Piece::Term {
                words: "cut",
                of: Term::Cut,
            },
            Piece::Said(". The newsletter warns: "),
            UNUSUALLY_HIGH,
            Piece::Beside(&[Term::DividendYield]),
            // The same, "A special dividend."
            Piece::Said(" A "),
            Piece::Term {
                words: "special dividend",
                of: Term::SpecialDividend,
            },
            Piece::Said(
                " this year lifts the figure, one in a year averaged lowers it, and nothing here \
                 marks either. ",
            ),
            // The same, "The age of a figure at a past year."
            Piece::Said(
                "For an older year, that year's dividend is still set against the share price on \
                 the day chosen for prices, and nothing marks how old the figure is. ",
            ),
            // Follows from the definition: for which company it is blank.
            Piece::Said(
                "There is no figure without every share price it needs, for a company that has ",
            ),
            Piece::Term {
                words: "split",
                of: Term::Split,
            },
            Piece::Said(" its "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(
                " since the end of the earliest year averaged, for one with too few earlier years, \
                 or for one that ",
            ),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" no dividend in at least one of them."),
        ]),
        source: Part::Written(&[
            // The record, "Source", "The notion."
            Piece::Said("An idea of Investment Quality Trends, a newsletter on "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(", which reads a share's "),
            Piece::Term {
                words: "yield",
                of: Term::DividendYield,
            },
            Piece::Said(
                " against that share's own past yields. It is one publisher's account. It says: ",
            ),
            Piece::Quoted {
                words: "The dividend yields indicating the Undervalue area have been \
                        established over multiple market cycles.",
                cited: INVESTMENT_QUALITY_TRENDS_YIELDS_CITED,
            },
            Piece::Beside(&[Term::DividendYield, Term::UndervalueArea, Term::MarketCycle]),
            // The record, "Source", "What these pages do not state." and
            // "The origin."
            Piece::Said(
                " Its pages that the tool goes by give no formula, so taking an average, the \
                 number of years and the price at each ",
            ),
            Piece::Term {
                words: "year's end",
                of: Term::YearEnd,
            },
            Piece::Said(
                " are the tool's own choices. The book behind the idea, Dividends Don't Lie by \
                 Weiss and Lowe, has not been opened for this tool. The yield itself is from \
                 Damodaran's own book, which has it as ",
            ),
            DIVIDEND_YIELD_FORM,
            Piece::Beside(&[
                Term::DividendYield,
                Term::DividendPerShare,
                Term::SharePrice,
            ]),
            // The chapter, page 16.
            Piece::Said(" and in one table sets a year's dividend beside the "),
            Piece::Quoted {
                words: "Stock price at end of year",
                cited: YEAR_END_PRICE_CITED,
            },
            Piece::Beside(&[Term::Stock]),
            Piece::Said("."),
        ]),
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::DividendsDeclaredPerShare],
        conditions: &[
            NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
            NON_POSITIVE_CLOSE,
            ZERO_PAST_YEAR_DIVIDENDS_DECLARED_PER_SHARE,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: &[None],
    derived: relative_dividend_yield_per_share,
};

/// The year test, then every read and every price read, then the current
/// yield, each past yield in series order, their mean, and the quotient.
fn relative_dividend_yield_per_share(computing: &Computing) -> Result<Number, Reasons> {
    let year = year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let years = usize::from(computing.settings().relative_dividend_yield_years().get());
    let current = beside_the_close(
        read(computing, &RELATIVE_DIVIDEND_YIELD_PER_SHARE),
        computing.close_at_valuation_date_beside(&read_at(
            computing,
            &RELATIVE_DIVIDEND_YIELD_PER_SHARE,
        )),
    );
    let (([dividends_declared_per_share], close), past) =
        every_year(current, reads_before(&year, years).collect())?;

    let current_yield = dividend_yield(&dividends_declared_per_share, &close)?;
    let past_yields = past
        .iter()
        .map(AtOwnClose::dividend_yield)
        .collect::<Result<Vec<_>, _>>()?;
    // Each close is above zero here, so a yield is zero only where its
    // dividend is.
    if past_yields
        .iter()
        .any(|past_yield| past_yield.sign() == Ordering::Equal)
    {
        return Err(declined(ZERO_PAST_YEAR_DIVIDENDS_DECLARED_PER_SHARE));
    }
    Ok(current_yield
        .divided(&mean(past_yields.into_iter()))
        .expect("every past yield is above zero, and so is their mean"))
}

/// What the current year's reads and each past year's gave, where every one
/// gave a number; otherwise every reason any has, the current year's first and
/// then each past year's, in the order handed, a currency reason more than
/// one close gives listed at the first.
fn every_year<C, P>(
    current: Result<C, Reasons>,
    past: Vec<Result<P, Reasons>>,
) -> Result<(C, Vec<P>), Reasons> {
    let reasons: Vec<Reason> = current
        .as_ref()
        .err()
        .into_iter()
        .chain(past.iter().filter_map(|reads| reads.as_ref().err()))
        .flat_map(Reasons::each)
        .cloned()
        .collect();
    let mut reasons = currency_once(reasons).into_iter();
    match reasons.next() {
        Some(first) => Err(Reasons::of(first, reasons.collect())),
        None => Ok((current?, past.into_iter().collect::<Result<_, _>>()?)),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{RELATIVE_DIVIDEND_YIELD_PER_SHARE, ZERO_PAST_YEAR_DIVIDENDS_DECLARED_PER_SHARE};
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::date::START_NOT_A_DATE;
    use crate::metrics::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
    use crate::metrics::dividend_coverage_per_share::ZERO_DIVIDENDS_DECLARED_PER_SHARE;
    use crate::metrics::dividend_streak::NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
    use crate::metrics::{DERIVATIONS, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &RELATIVE_DIVIDEND_YIELD_PER_SHARE.entry;
        assert_eq!(entry.name, "relative_dividend_yield_per_share");
        assert_eq!(
            entry.meaning,
            "The dividend yield per common share at this year, the year's dividends declared per \
             common share, regular and special together, over the unadjusted close at the \
             valuation date, over the mean of the filer's own yields at the \
             relative_dividend_yield_years years before it, each of those a year's dividends \
             declared per common share over the unadjusted close on the last trading day on or \
             before that year's own end."
        );
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::DividendsDeclaredPerShare]);
        assert_eq!(RELATIVE_DIVIDEND_YIELD_PER_SHARE.readings, [None]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "negative_dividends_declared_per_share",
                "non_positive_close",
                "zero_past_year_dividends_declared_per_share",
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
    fn each_condition_it_reaches_is_listed_by_its_one_constant() {
        assert_eq!(
            RELATIVE_DIVIDEND_YIELD_PER_SHARE.entry.conditions,
            [
                NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
                NON_POSITIVE_CLOSE,
                ZERO_PAST_YEAR_DIVIDENDS_DECLARED_PER_SHARE,
                START_NOT_A_DATE,
                END_NOT_A_DATE,
                NOT_A_YEAR,
                OVERLAPS_ANOTHER_YEAR,
                SHARE_BASIS_DATE_NOT_A_DATE,
            ]
        );
    }

    #[test]
    fn a_zero_at_the_year_stated_at_is_no_condition_of_it() {
        assert!(
            !RELATIVE_DIVIDEND_YIELD_PER_SHARE
                .entry
                .declined()
                .any(|condition| condition == ZERO_DIVIDENDS_DECLARED_PER_SHARE)
        );
    }

    #[test]
    fn it_reads_no_total_and_no_count_and_its_name_says_per_share_and_not_common() {
        let entry = &RELATIVE_DIVIDEND_YIELD_PER_SHARE.entry;
        for unread in [Concept::DividendsPaid, Concept::SharesOutstanding] {
            assert!(!entry.inputs.contains(&unread), "{unread:?}");
        }
        assert!(entry.name.contains("per_share"));
        assert!(!entry.name.contains("common"));
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| {
                derivation.entry.name == RELATIVE_DIVIDEND_YIELD_PER_SHARE.entry.name
            })
            .count();
        assert_eq!(named, 1);
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &RELATIVE_DIVIDEND_YIELD_PER_SHARE.entry;
        let used = [
            ("dividend yield", Term::DividendYield),
            ("common share", Term::Common),
            ("dividends", Term::Dividend),
            ("declared", Term::Declared),
            ("regular", Term::Regular),
            ("special", Term::SpecialDividend),
            ("unadjusted close", Term::UnadjustedClose),
            ("valuation date", Term::ValuationDate),
            ("mean", Term::Mean),
            ("filer", Term::Filer),
            ("trading day", Term::TradingDay),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
