//! The payouts and the coverages, and the conditions stated in their files and
//! with free cash flow.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[Excused {
        term: Term::Return,
        form: "return",
        of: "metric dividend_payout_on_earnings",
        part: "high",
        reason: "to hand cash back to investors, and not what was earned on a stake",
    }],
};
