//! The net margin, the return on assets and the asset turnover.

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
    ],
    excused: &[],
};
