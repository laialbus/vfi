//! The two margins of safety, and the two conditions stated with them.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::Flow,
            form: "flow",
            of: "metric discounted_cash_flow_margin_of_safety",
            part: "meaning",
            reason: "in the names of four settings, for the method, and no one year's flow",
        },
        Excused {
            term: Term::Return,
            form: "return",
            of: "metric dividend_discount_margin_of_safety",
            part: "meaning",
            reason: "in the name of a setting, of the return required, and not what was earned",
        },
        Excused {
            term: Term::Margin,
            form: "margin",
            of: "condition non_positive_value_per_share",
            part: "account",
            reason: "of safety, and not the part of its sales a company keeps",
        },
    ],
};
