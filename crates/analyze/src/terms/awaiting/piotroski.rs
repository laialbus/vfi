//! Piotroski's nine signals, his score and the five conditions that stand
//! beside them.

use super::{Excused, Family};
use crate::terms::Term;

const A_PART_OF_SALES: &str = "the part of its sales a company keeps, and not of its stock";

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::Flow,
            form: "flow",
            of: "metric piotroski_f_roa",
            part: "high",
            reason: "the cash flow of a company's accounts, and no flow of a valuation",
        },
        Excused {
            term: Term::Flow,
            form: "flow",
            of: "metric piotroski_f_cfo",
            part: "high",
            reason: "the cash flow of a company's accounts, and no flow of a valuation",
        },
        Excused {
            term: Term::Flow,
            form: "flows",
            of: "metric piotroski_f_delta_roa",
            part: "high",
            reason: "the cash a firm may bring in later, and no flow of a valuation",
        },
        Excused {
            term: Term::Signal,
            form: "signal",
            of: "metric piotroski_f_accrual",
            part: "low",
            reason: "a hint of what is to come, in another author's study, and none of the nine",
        },
        Excused {
            term: Term::Signal,
            form: "signal",
            of: "metric piotroski_f_delta_liquid",
            part: "high",
            reason: "a hint of how well a firm can pay, and not the test that gives one or zero",
        },
        Excused {
            term: Term::Return,
            form: "returns",
            of: "metric piotroski_f_accrual",
            part: "low",
            reason: "what a share brings its holder, and no return on equity or on capital",
        },
        Excused {
            term: Term::Raise,
            form: "raise",
            of: "metric piotroski_eq_offer",
            part: "low",
            reason: "to bring in capital, and not to make a dividend higher",
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "metric piotroski_f_delta_margin",
            part: "measures",
            reason: A_PART_OF_SALES,
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "metric piotroski_f_delta_margin",
            part: "high",
            reason: A_PART_OF_SALES,
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "metric piotroski_f_delta_margin",
            part: "low",
            reason: A_PART_OF_SALES,
        },
        Excused {
            term: Term::Share,
            form: "shares",
            of: "metric piotroski_f_delta_margin",
            part: "misleads",
            reason: A_PART_OF_SALES,
        },
    ],
};
