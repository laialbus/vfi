//! The dividend yield, the relative one and its condition.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::Return,
            form: "return",
            of: "metric dividend_yield_per_share",
            part: "measures",
            reason: "what a shareholder gains in all, and no return on equity or on capital",
        },
        Excused {
            term: Term::Multiple,
            form: "multiple",
            of: "metric relative_dividend_yield_per_share",
            part: "source",
            reason: "several, said of market cycles, and no price set over a figure",
        },
    ],
};
