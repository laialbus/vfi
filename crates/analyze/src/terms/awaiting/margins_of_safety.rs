//! The two margins of safety, and the two conditions stated with them.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric discounted_cash_flow_margin_of_safety",
            "plain_name measures misleads source meaning",
        ),
        (
            "metric dividend_discount_margin_of_safety",
            "plain_name measures misleads source meaning",
        ),
        ("condition non_positive_close", "said account"),
        ("condition non_positive_value_per_share", "said account"),
    ],
    excused: &[],
};
