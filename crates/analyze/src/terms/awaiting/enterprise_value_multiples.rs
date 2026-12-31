//! The two multiples of an enterprise value, and the conditions stated in their
//! files and with the two terms they are formed from.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric enterprise_value_to_ebit",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric enterprise_value_to_ebitda",
            "plain_name measures high low misleads source meaning",
        ),
        ("condition negative_ebitda", "said account"),
        ("condition negative_operating_income", "said account"),
        ("condition non_positive_enterprise_value", "said account"),
        ("condition zero_ebitda", "said"),
        ("condition zero_operating_income", "said account"),
    ],
    excused: &[
        Excused {
            term: Term::Real,
            form: "real",
            of: "condition negative_ebitda",
            part: "account",
            reason: "a ratio that means what it says, and no rate with inflation taken off",
        },
        Excused {
            term: Term::Real,
            form: "real",
            of: "condition negative_operating_income",
            part: "account",
            reason: "a ratio that means what it says, and no rate with inflation taken off",
        },
    ],
};
