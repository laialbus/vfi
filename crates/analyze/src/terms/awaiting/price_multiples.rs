//! The four multiples of a price, and the conditions stated in their files and
//! with market capitalisation.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric price_to_earnings_per_share",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric price_to_common_book",
            "measures high low misleads source meaning",
        ),
        (
            "metric price_to_sales",
            "measures high low misleads source meaning",
        ),
        (
            "metric price_to_free_cash_flow",
            "plain_name measures high low misleads source meaning",
        ),
        ("condition negative_common_equity", "said account"),
        (
            "condition negative_earnings_per_share_diluted",
            "said account",
        ),
        ("condition negative_free_cash_flow", "said account"),
        ("condition non_positive_shares_outstanding", "said account"),
    ],
    excused: &[
        Excused {
            term: Term::DividendYield,
            form: "yield",
            of: "metric price_to_sales",
            part: "misleads",
            reason: "to give a value, and not what a dividend or a bond pays",
        },
        Excused {
            term: Term::DividendYield,
            form: "yield",
            of: "metric price_to_free_cash_flow",
            part: "misleads",
            reason: "to give a value, and not what a dividend or a bond pays",
        },
        Excused {
            term: Term::Flow,
            form: "flows",
            of: "metric price_to_free_cash_flow",
            part: "source",
            reason: "the cash flows of a company's accounts, and no flow of a valuation",
        },
        Excused {
            term: Term::Real,
            form: "real",
            of: "condition negative_free_cash_flow",
            part: "account",
            reason: "a ratio that means what it says, and no rate with inflation taken off",
        },
        Excused {
            term: Term::Real,
            form: "real",
            of: "condition negative_revenue",
            part: "account",
            reason: "a ratio that means what it says, and no rate with inflation taken off",
        },
    ],
};
