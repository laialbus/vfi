//! The dividend yield, the relative one and its condition.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric dividend_yield_per_share",
            "measures high low misleads source meaning",
        ),
        (
            "metric relative_dividend_yield_per_share",
            "measures high low misleads source meaning",
        ),
        (
            "condition zero_past_year_dividends_declared_per_share",
            "said account",
        ),
    ],
    excused: &[],
};
