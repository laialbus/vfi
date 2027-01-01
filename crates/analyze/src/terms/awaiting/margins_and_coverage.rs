//! The gross and the operating margin, interest coverage and its condition.
//! The net margin is in `returns`, with which it shares a sentence.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::Cut,
            form: "cut",
            of: "metric gross_margin",
            part: "misleads",
            reason: "in \"clear-cut\", which is plain to see, and no dividend made smaller",
        },
        Excused {
            term: Term::Coverage,
            form: "coverage",
            of: "metric interest_coverage",
            part: "plain_name",
            reason: "of interest by income, and not of a dividend",
        },
        Excused {
            term: Term::Coverage,
            form: "coverage",
            of: "metric interest_coverage",
            part: "measures",
            reason: "of interest by income, and not of a dividend",
        },
        Excused {
            term: Term::Coverage,
            form: "coverage",
            of: "metric interest_coverage",
            part: "high",
            reason: "of interest by income, and not of a dividend",
        },
        Excused {
            term: Term::Coverage,
            form: "coverage",
            of: "metric interest_coverage",
            part: "misleads",
            reason: "of interest by income, and not of a dividend",
        },
        Excused {
            term: Term::Outstanding,
            form: "outstanding",
            of: "metric interest_coverage",
            part: "misleads",
            reason: "of debt not yet paid back, and not of the shares a company has issued",
        },
    ],
};
