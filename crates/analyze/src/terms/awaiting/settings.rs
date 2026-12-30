//! Every setting but Graham's.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        ("setting dividend_streak_years", "plain_name meaning reason"),
        (
            "setting discounted_cash_flow_discount_rate",
            "plain_name meaning unit reason source",
        ),
        (
            "setting discounted_cash_flow_growth_rate",
            "plain_name meaning unit reason",
        ),
        (
            "setting discounted_cash_flow_years",
            "plain_name meaning reason",
        ),
        (
            "setting discounted_cash_flow_terminal_growth_rate",
            "plain_name meaning unit reason source",
        ),
        ("setting dividend_growth_years", "plain_name meaning reason"),
        (
            "setting dividend_discount_required_return",
            "plain_name meaning unit reason source",
        ),
        (
            "setting dividend_discount_growth_rate",
            "plain_name meaning unit reason source",
        ),
        (
            "setting dividend_discount_base_years",
            "plain_name meaning reason",
        ),
        (
            "setting relative_dividend_yield_years",
            "plain_name meaning reason",
        ),
    ],
    excused: &[],
};
