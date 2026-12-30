//! What explains each term under "Dividends" that has an entry of its own.

use crate::terms::{Explanation, unexplained};

pub(in crate::terms) const DIVIDEND: Explanation = unexplained("dividend");
pub(in crate::terms) const DIVIDEND_PER_SHARE: Explanation = unexplained("dividend_per_share");
pub(in crate::terms) const DECLARED: Explanation = unexplained("declared");
pub(in crate::terms) const BOARD: Explanation = unexplained("board");
pub(in crate::terms) const SPECIAL_DIVIDEND: Explanation = unexplained("special_dividend");
pub(in crate::terms) const RAISE: Explanation = unexplained("raise");
pub(in crate::terms) const SKIPPED_RAISE: Explanation = unexplained("skipped_raise");
pub(in crate::terms) const CUT: Explanation = unexplained("cut");
pub(in crate::terms) const DIVIDEND_DECISION: Explanation = unexplained("dividend_decision");
pub(in crate::terms) const CONSECUTIVE_PAYING_YEARS: Explanation =
    unexplained("consecutive_paying_years");
pub(in crate::terms) const PAYOUT: Explanation = unexplained("payout");
pub(in crate::terms) const COVERAGE: Explanation = unexplained("coverage");
pub(in crate::terms) const BASE_DIVIDEND: Explanation = unexplained("base_dividend");
