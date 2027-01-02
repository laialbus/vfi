//! The two estimates of a value per share, and the conditions that stand
//! beside them.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::Flow,
            form: "flow",
            of: "metric discounted_cash_flow_value_per_share",
            part: "meaning",
            reason: "in the names of four settings, for the method, and no one year's flow",
        },
        Excused {
            term: Term::Outstanding,
            form: "outstanding",
            of: "metric discounted_cash_flow_value_per_share",
            part: "source",
            reason: "of what others can claim, and not of the shares a company has issued",
        },
        Excused {
            term: Term::Return,
            form: "return",
            of: "metric dividend_discount_value_per_share",
            part: "meaning",
            reason: "in the name of a setting, of the return required, and not what was earned",
        },
        Excused {
            term: Term::DiscountRate,
            form: "discount rate",
            of: "condition required_return_not_above_growth_rate",
            part: "account",
            reason: "Damodaran's name for the required return, and not the rate the other \
                     estimate is made at",
        },
        Excused {
            term: Term::Loss,
            form: "loss",
            of: "condition non_positive_free_cash_flow",
            part: "account",
            reason: "of more cash going out than coming in, which a company with a profit can \
                     have too, and not of costs above what was brought in",
        },
    ],
};
