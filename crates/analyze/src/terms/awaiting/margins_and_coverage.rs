//! The gross and the operating margin, interest coverage and its condition.
//! The net margin is in `returns`, with which it shares a sentence.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric gross_margin",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric operating_margin",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric interest_coverage",
            "plain_name measures high low misleads source meaning",
        ),
        ("condition zero_interest_expense", "said account"),
    ],
    excused: &[],
};
