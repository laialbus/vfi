//! The two returns on capital, and the conditions stated with the capital terms.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric return_on_capital_employed",
            "plain_name measures high low misleads meaning",
        ),
        (
            "metric return_on_invested_capital",
            "plain_name measures high low misleads source meaning",
        ),
        ("condition negative_capital_employed", "account"),
        ("condition negative_invested_capital", "said account"),
        ("condition non_positive_pretax_income", "said account"),
        ("condition tax_rate_outside_zero_to_one", "said account"),
        ("condition zero_capital_employed", "account"),
        ("condition zero_invested_capital", "said account"),
    ],
    excused: &[],
};
