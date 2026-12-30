//! Graham's two buying points, the two ratios of a price to them, his
//! setting and the two conditions of a working capital.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::Raise,
            form: "raises",
            of: "metric graham_earnings_buying_point",
            part: "misleads",
            reason: "said of the buying point, which a gain or a peak year makes higher",
        },
        Excused {
            term: Term::Real,
            form: "real",
            of: "condition negative_working_capital",
            part: "account",
            reason: "a ratio that means what it says, and no rate with inflation taken off",
        },
    ],
};
