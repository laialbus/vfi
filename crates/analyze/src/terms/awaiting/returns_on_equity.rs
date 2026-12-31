//! The two returns on equity, the retention and the sustainable growth, and the
//! conditions stated in their files and with common equity.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric return_on_equity",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric return_on_common_equity",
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
        ("condition zero_average_shareholders_equity", "account"),
        ("condition zero_common_equity", "said account"),
    ],
    excused: &[],
};
