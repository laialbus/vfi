//! The four multiples of a price, and the conditions stated in their files and
//! with market capitalisation.

use super::{Excused, Family};
use crate::terms::Term;

const OF_WHAT_A_COMPANY_EARNS: &str =
    "of what a company earns, and neither a dividend's nor one the tool assumes";

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::AssumedGrowthRate,
            form: "growth rates",
            of: "metric price_to_earnings_per_share",
            part: "high",
            reason: OF_WHAT_A_COMPANY_EARNS,
        },
        Excused {
            term: Term::AssumedGrowthRate,
            form: "growth rates",
            of: "metric price_to_earnings_per_share",
            part: "low",
            reason: OF_WHAT_A_COMPANY_EARNS,
        },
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
