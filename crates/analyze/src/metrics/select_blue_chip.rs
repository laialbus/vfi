//! The one count of years above the year before, over the window of the
//! Criteria for Select Blue Chips: the `SELECT_BLUE_CHIP_YEARS` years ending
//! at the year computed at, each compared with the year before it, so that one
//! year more is read. Every metric that counts such years reads its window
//! and counts it here, and none compares years in its own file. Why the
//! window and the count are as they are is
//! `docs/adr/dividend-quality-heuristics.md`'s, under the method version.

use std::num::NonZeroUsize;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::over_years;
use super::reading::year::Year;
use crate::arithmetic::Number;
use crate::constants::select_blue_chip::SELECT_BLUE_CHIP_YEARS;

/// What `concept` states at `year` and at each of the
/// `SELECT_BLUE_CHIP_YEARS` years before it, in series order, or a reason for
/// each of those reads that states none. The window is never shortened.
pub(super) fn window(year: &Year<'_, '_>, concept: Concept) -> Result<Vec<Number>, Reasons> {
    over_years(
        year,
        concept,
        NonZeroUsize::MIN.saturating_add(SELECT_BLUE_CHIP_YEARS),
    )
}

/// How many of `figures`, in series order, are above the figure after them,
/// which is the year before's, where `counts_from` admits that year before's
/// figure as one a rise is counted from. The last figure is compared only as
/// a year before, and a figure equal to the year before's counts nothing.
pub(super) fn years_above_the_year_before(
    figures: &[Number],
    counts_from: fn(&Number) -> bool,
) -> Number {
    figures
        .iter()
        .zip(figures.iter().skip(1))
        .filter(|(year, before)| year > before && counts_from(before))
        .fold(Number::zero(), |count, _| count.plus(&Number::one()))
}

#[cfg(test)]
mod tests {
    use super::years_above_the_year_before;
    use crate::arithmetic::Number;
    use crate::constants::select_blue_chip::SELECT_BLUE_CHIP_YEARS;

    fn numbers(amounts: &[&str]) -> Vec<Number> {
        amounts
            .iter()
            .map(|amount| Number::read(amount).expect("a decimal"))
            .collect()
    }

    fn any(_: &Number) -> bool {
        true
    }

    #[test]
    fn each_year_is_compared_with_the_year_after_it_in_series_order() {
        let figures = numbers(&["3", "2", "2", "1", "4"]);
        assert_eq!(
            years_above_the_year_before(&figures, any),
            Number::read("2").expect("a decimal")
        );
    }

    #[test]
    fn a_year_before_counts_from_refuses_counts_nothing() {
        let figures = numbers(&["1", "0", "-1"]);
        assert_eq!(
            years_above_the_year_before(&figures, any),
            Number::read("2").expect("a decimal")
        );
        let above_zero = |before: &Number| before.sign() == std::cmp::Ordering::Greater;
        assert_eq!(
            years_above_the_year_before(&figures, above_zero),
            Number::zero()
        );
    }

    #[test]
    fn a_single_figure_is_compared_with_nothing() {
        assert_eq!(
            years_above_the_year_before(&numbers(&["5"]), any),
            Number::zero()
        );
    }

    #[test]
    fn the_window_is_the_sources_twelve_years() {
        assert_eq!(SELECT_BLUE_CHIP_YEARS, 12);
    }
}
