//! The payouts and the coverages, and the conditions stated in their files and
//! with free cash flow.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric dividend_payout_on_earnings",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric dividend_payout_on_free_cash_flow",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric dividend_coverage",
            "plain_name measures high low misleads meaning",
        ),
        (
            "metric dividend_payout_per_share",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric dividend_coverage_per_share",
            "plain_name measures high low misleads meaning",
        ),
        (
            "condition zero_dividends_declared_per_share",
            "said account",
        ),
        ("condition zero_dividends_paid", "said account"),
        ("condition zero_earnings_per_share_diluted", "said account"),
        ("condition zero_free_cash_flow", "said account"),
        ("condition zero_net_income", "said account"),
    ],
    excused: &[],
};
