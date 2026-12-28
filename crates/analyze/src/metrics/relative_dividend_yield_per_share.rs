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
//! digest, each read whole on 2026-12-14 and quoted as it stood that day.
//!
//! - Whose method the pages state, <https://www.iqtrends.com/about.php>:
//!   "Investment Quality Trends is the creation of our Publisher Emerita, the
//!   incomparable Geraldine Weiss." And: "Mrs. Weiss co-authored the seminal
//!   work for dividend-centric value investing; Dividends Don’t Lie."
//! - The notion, a stock's current yield judged against that stock's own past
//!   yields, <https://www.iqtrends.com/value_identification_basics.php>,
//!   "Value Identification Basics": "Our Profiles of Value, the study and
//!   identification of the historically repetitive patterns of undervalue and
//!   overvalue areas of dividend- yield, is how we identify value, or when to
//!   buy, sell, or hold." And: "When a stock has passed this filter for its
//!   qualitative characteristics, we then analyze it further to determine its
//!   historically repetitive areas of undervalued and overvalued dividend
//!   yield."
//! - The comparison confined to payers, the same page: the filter is "six
//!   following qualifications", of which a stock meets "at least five", one
//!   reading "At least 25 years of uninterrupted dividends". Beside it,
//!   <https://www.iqtrends.com/content_overview.php>, "Newsletter Content
//!   Overview": "one should purchase the top dividend-paying stocks when the
//!   dividend yield is historically high, sell when the dividend yield
//!   declines to historic lows and completely avoid stocks which pay no
//!   dividend at all".
//! - The past yields being the stock's own,
//!   <https://www.iqtrends.com/dividends_yields.php>, "Dividend Increases &
//!   Yields to Watch": "The dividend yields indicating the Undervalue area
//!   have been established over multiple market cycles. Although these
//!   low-price/high-yield areas are repetitive, they are neither absolute nor
//!   inviolate." Two levels the page prints enter the derivation nowhere,
//!   each measured from an area this figure does not form: "In fact, a range
//!   of 10 percent above and below Undervalue is normal." and "deviates 30
//!   percent or 3 standard deviations or more from its historically
//!   repetitive area of Undervalue".
//! - What the figure is not,
//!   <https://www.iqtrends.com/understanding_data_tables.php>, "Understanding
//!   IQT Data Tables": "Dividend- the current annual cash dividend.", "Yield-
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
use super::dividend_yield_per_share::dividend_yield;
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close, currency_once};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::reading::{mean, read_at};
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::words::{Part, Sentence};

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
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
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
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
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
}
