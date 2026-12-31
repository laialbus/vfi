//! The two estimates of a value per share, and the conditions that stand
//! beside them.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric discounted_cash_flow_value_per_share",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric dividend_discount_value_per_share",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "condition discount_rate_not_above_terminal_growth",
            "said account",
        ),
        ("condition non_positive_diluted_shares", "said account"),
        ("condition non_positive_free_cash_flow", "said account"),
        (
            "condition required_return_not_above_growth_rate",
            "said account",
        ),
    ],
    excused: &[Excused {
        term: Term::Flow,
        form: "flows",
        of: "metric discounted_cash_flow_value_per_share",
        part: "source",
        reason: "the cash flows of a company's accounts, and no flow of a valuation",
    }],
};
