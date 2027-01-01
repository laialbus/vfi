//! Debt to equity, liabilities to assets, the three ratios of liquidity, and
//! the two conditions that stand beside them.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::IncomeTaxExpense,
            form: "tax",
            of: "metric liabilities_to_assets",
            part: "measures",
            reason: "of the authorities a company owes, and no charge against its profit",
        },
        Excused {
            term: Term::Split,
            form: "split",
            of: "metric current_ratio",
            part: "misleads",
            reason: "to set apart what is due within a year, and no split of shares",
        },
        Excused {
            term: Term::Stock,
            form: "stock",
            of: "metric quick_ratio",
            part: "meaning",
            reason: "the goods a business holds to sell, and no share in it",
        },
    ],
};
