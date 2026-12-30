//! The two counts of years of rises.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric dividend_per_share_increase_years",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric earnings_per_share_increase_years",
            "plain_name measures high low misleads source meaning",
        ),
    ],
    excused: &[Excused {
        term: Term::Raise,
        form: "raises",
        of: "metric earnings_per_share_increase_years",
        part: "misleads",
        reason: "said of earnings per share, which buying back shares makes higher",
    }],
};
