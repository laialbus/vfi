//! The payouts and coverages, the multiples of a price and of an enterprise
//! value, the two margins of safety, and the conditions that stand beside them.
//! They are one family because they share sentences that use terms.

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
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric dividend_payout_per_share",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric dividend_coverage_per_share",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric discounted_cash_flow_margin_of_safety",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric dividend_discount_margin_of_safety",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric price_to_earnings_per_share",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric price_to_common_book",
            "measures high low misleads source meaning",
        ),
        (
            "metric price_to_sales",
            "measures high low misleads source meaning",
        ),
        (
            "metric price_to_free_cash_flow",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric enterprise_value_to_ebit",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric enterprise_value_to_ebitda",
            "plain_name measures high low misleads source meaning",
        ),
        ("condition negative_common_equity", "said account"),
        (
            "condition negative_earnings_per_share_diluted",
            "said account",
        ),
        ("condition negative_ebitda", "said account"),
        ("condition negative_free_cash_flow", "said account"),
        ("condition negative_operating_income", "said account"),
        ("condition negative_revenue", "account"),
        ("condition non_positive_close", "said account"),
        ("condition non_positive_enterprise_value", "said account"),
        ("condition non_positive_shares_outstanding", "said account"),
        ("condition non_positive_value_per_share", "said account"),
        (
            "condition zero_dividends_declared_per_share",
            "said account",
        ),
        ("condition zero_dividends_paid", "said account"),
        ("condition zero_earnings_per_share_diluted", "said account"),
        ("condition zero_ebitda", "said account"),
        ("condition zero_free_cash_flow", "said account"),
        ("condition zero_net_income", "said account"),
        ("condition zero_operating_income", "said account"),
    ],
    excused: &[],
};
