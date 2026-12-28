//! The years, among the twelve ending at the year computed at, whose dividend
//! declared per common share rose above the year before's while the year
//! before's was above zero. What it counts, its window and its conditions are
//! `docs/adr/dividend-quality-heuristics.md`'s, its series
//! `docs/adr/which-duration-precedes-a-duration.md`'s, and its one group,
//! the whole window,
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the method
//! version.
//!
//! A count, and never a verdict: it judges no number of the source's
//! criterion. A rise from zero, a start or a restart, is not counted, so a zero set
//! by silence can only remove a rise and never add one. It reads no price and
//! no setting, and a split inside the window is read as the filings state
//! each year, which the record leaves open.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::dividend_streak::NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE;
use super::reading::currency::NOT_IN_ONE_CURRENCY;
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::select_blue_chip::{window, years_above_the_year_before};
use super::{Computing, Derivation, Entry, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::words::Part;

pub(super) const DIVIDEND_PER_SHARE_INCREASE_YEARS: Derivation = Derivation {
    entry: Entry {
        name: "dividend_per_share_increase_years",
        meaning: "The number of years, among the 12 years ending at this year, whose dividends \
                  declared per common share, regular and special together, are above the year \
                  before's while the year before's are above zero. It is stated over a year, \
                  reads this year and the 12 years before it, and is absent unless every one \
                  of the 13 is read. It reads the criterion 'Dividend increases 5 times in the \
                  last 12 years' of Investment Quality Trends' Criteria for Select Blue Chips, \
                  and is not that criterion's count.",
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::Years,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::DividendsDeclaredPerShare],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            NOT_IN_ONE_CURRENCY,
            NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
        ],
    },
    readings: &[None],
    derived: dividend_per_share_increase_years,
};

/// The year test, then every read of the window and the one-currency rule
/// over it, then the negative condition, then the count.
fn dividend_per_share_increase_years(computing: &Computing) -> Result<Number, Reasons> {
    let year = year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let &[dividends_declared_per_share] = DIVIDEND_PER_SHARE_INCREASE_YEARS.entry.inputs else {
        unreachable!("the count reads one input")
    };
    let dividends = window(&year, dividends_declared_per_share)?;
    if dividends
        .iter()
        .any(|dividend| dividend.sign() == Ordering::Less)
    {
        return Err(declined(NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE));
    }
    Ok(years_above_the_year_before(&dividends, paid))
}

/// A year before that declared a dividend, from which a rise is a raise.
fn paid(dividend: &Number) -> bool {
    dividend.sign() == Ordering::Greater
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DIVIDEND_PER_SHARE_INCREASE_YEARS;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_PER_SHARE_INCREASE_YEARS.entry;
        assert_eq!(entry.name, "dividend_per_share_increase_years");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "The number of years, among the 12 years ending at this year, whose dividends \
             declared per common share, regular and special together, are above the year \
             before's while the year before's are above zero. It is stated over a year, reads \
             this year and the 12 years before it, and is absent unless every one of the 13 is \
             read. It reads the criterion 'Dividend increases 5 times in the last 12 years' of \
             Investment Quality Trends' Criteria for Select Blue Chips, and is not that \
             criterion's count."
        );
        assert_eq!(entry.unit, Unit::Years);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::DividendsDeclaredPerShare]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "not_in_one_currency",
                "negative_dividends_declared_per_share",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
