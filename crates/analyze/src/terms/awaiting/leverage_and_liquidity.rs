//! Debt to equity, liabilities to assets, the three ratios of liquidity, and
//! the two conditions that stand beside them.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric debt_to_equity",
            "measures low misleads source meaning",
        ),
        (
            "metric liabilities_to_assets",
            "plain_name measures misleads source meaning",
        ),
        ("metric current_ratio", "misleads source meaning"),
        ("condition zero_shareholders_equity", "account"),
        ("condition zero_total_assets", "said account"),
        ("metric quick_ratio", "meaning"),
        ("metric cash_ratio", "meaning"),
    ],
    excused: &[],
};
