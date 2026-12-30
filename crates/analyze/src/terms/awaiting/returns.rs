//! The returns on assets, equity and capital, the turnover, the retention, the
//! sustainable growth, the net margin, and the conditions that stand beside
//! them.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric net_margin",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric return_on_assets",
            "plain_name measures high low misleads source meaning",
        ),
        ("metric asset_turnover", "high misleads source meaning"),
        (
            "metric return_on_equity",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric return_on_common_equity",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric return_on_capital_employed",
            "plain_name measures high low misleads meaning",
        ),
        (
            "metric return_on_invested_capital",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric retention_per_share",
            "measures high misleads source meaning",
        ),
        (
            "metric sustainable_growth_on_common_equity",
            "plain_name measures low misleads source meaning",
        ),
        ("condition negative_average_shareholders_equity", "account"),
        ("condition negative_capital_employed", "account"),
        ("condition negative_invested_capital", "said account"),
        ("condition non_positive_pretax_income", "said account"),
        ("condition tax_rate_outside_zero_to_one", "said account"),
        ("condition zero_average_shareholders_equity", "account"),
        ("condition zero_capital_employed", "account"),
        ("condition zero_common_equity", "said account"),
        ("condition zero_invested_capital", "said account"),
    ],
    excused: &[],
};
