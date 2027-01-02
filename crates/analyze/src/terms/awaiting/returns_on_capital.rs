//! The two returns on capital, and the conditions stated with the capital terms.

use super::{Excused, Family};
use crate::terms::Term;

const MONEY_BROUGHT_IN: &str = "said of money brought in, and not of a dividend made higher";

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::Split,
            form: "split",
            of: "metric return_on_capital_employed",
            part: "misleads",
            reason: "to set apart what is due within a year, and no split of shares",
        },
        Excused {
            term: Term::Raise,
            form: "raise",
            of: "metric return_on_invested_capital",
            part: "high",
            reason: MONEY_BROUGHT_IN,
        },
        Excused {
            term: Term::Raise,
            form: "raise",
            of: "metric return_on_invested_capital",
            part: "low",
            reason: MONEY_BROUGHT_IN,
        },
    ],
};
