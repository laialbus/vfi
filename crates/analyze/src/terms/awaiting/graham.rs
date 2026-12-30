//! Graham's two buying points, the two ratios of a price to them, his
//! setting and the two conditions of a working capital.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric graham_earnings_buying_point",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric price_to_graham_earnings_buying_point",
            "plain_name measures high misleads source meaning",
        ),
        (
            "metric graham_working_capital_buying_point",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric price_to_graham_working_capital_buying_point",
            "plain_name measures high misleads source meaning",
        ),
        (
            "setting graham_aaa_bond_yield",
            "plain_name meaning unit reason",
        ),
        ("condition negative_working_capital", "said account"),
        ("condition zero_working_capital", "said"),
    ],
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
