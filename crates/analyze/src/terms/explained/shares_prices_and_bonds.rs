//! What explains each term under "Shares, prices and bonds" that has an entry of its own.

use crate::terms::{Explanation, unexplained};

pub(in crate::terms) const SHARE: Explanation = unexplained("share");
pub(in crate::terms) const SHARE_PRICE: Explanation = unexplained("share_price");
pub(in crate::terms) const STOCK: Explanation = unexplained("stock");
pub(in crate::terms) const BUYING_BACK_SHARES: Explanation = unexplained("buying_back_shares");
pub(in crate::terms) const SPLIT: Explanation = unexplained("split");
pub(in crate::terms) const SPLIT_EXPOSURE: Explanation = unexplained("split_exposure");
pub(in crate::terms) const MULTIPLE: Explanation = unexplained("multiple");
pub(in crate::terms) const BOND_YIELD: Explanation = unexplained("bond_yield");
pub(in crate::terms) const BOND: Explanation = unexplained("bond");
pub(in crate::terms) const AAA: Explanation = unexplained("aaa");
pub(in crate::terms) const INTEREST_RATE: Explanation = unexplained("interest_rate");
pub(in crate::terms) const EQUITY: Explanation = unexplained("equity");
pub(in crate::terms) const UNDERVALUATION: Explanation = unexplained("undervaluation");
