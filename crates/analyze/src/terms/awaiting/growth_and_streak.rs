//! The dividend's growth rate, its streak and the condition that stands
//! beside each.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric dividend_streak",
            "measures high low misleads source meaning",
        ),
        (
            "metric dividend_growth_rate",
            "measures high low misleads source meaning",
        ),
        (
            "condition negative_dividends_declared_per_share",
            "said account",
        ),
        (
            "condition zero_base_year_dividends_declared_per_share",
            "said account",
        ),
    ],
    excused: &[],
};
