//! Altman's four ratios, his score and the three conditions that stand
//! beside them.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric altman_working_capital_to_total_assets",
            "plain_name measures misleads source meaning",
        ),
        (
            "metric altman_retained_earnings_to_total_assets",
            "plain_name measures misleads source meaning",
        ),
        (
            "metric altman_ebit_to_total_assets",
            "plain_name measures misleads source meaning",
        ),
        (
            "metric altman_market_value_of_equity_to_total_liabilities",
            "plain_name measures misleads source meaning",
        ),
        (
            "metric altman_z_score",
            "measures high low misleads source meaning",
        ),
        ("condition negative_total_assets", "said account"),
        ("condition negative_total_liabilities", "said account"),
        ("condition zero_total_liabilities", "said account"),
    ],
    excused: &[],
};
