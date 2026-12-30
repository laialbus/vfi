//! A ranking's score and share, the reasons a company is listed apart, the
//! ranges, and the reasons a request is refused.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        ("score", "measures high misleads source"),
        ("share", "measures high low misleads source"),
        ("listed apart no_year", "account"),
        ("listed apart out_of_date", "said account"),
        ("listed apart struck", "account"),
        ("listed apart absent", "account"),
        ("listed apart outside_range", "account"),
        ("listed apart other_valuation_date", "said"),
        ("listed apart never_priced", "said"),
        ("range any", "account"),
        ("range at_zero_or_above", "account"),
        ("range above_zero", "account"),
        ("refused valuation_date_not_a_date", "said"),
        ("refused priced", "said"),
        ("refused screened", "account"),
        ("refused no", "account"),
        ("refused weight_not_above_zero", "said account"),
        ("refused no_valuation_date", "said"),
    ],
    excused: &[
        Excused {
            term: Term::Share,
            form: "share",
            of: "share",
            part: "plain_name",
            reason: "a part of the other companies, and not of a company's stock",
        },
        Excused {
            term: Term::Split,
            form: "split",
            of: "share",
            part: "measures",
            reason: "said of a tie, which is shared evenly between the companies in it",
        },
    ],
};
