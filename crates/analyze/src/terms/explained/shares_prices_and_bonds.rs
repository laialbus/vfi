//! What explains each term under "Shares, prices and bonds" that has an entry of its own.

use super::accounts::appendix;
use crate::terms::{Explanation, Term, unexplained};
use crate::words::{Part, Piece};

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

// The appendix, printed page A2-1: "firms can use the funds of the owners (equity)
// or borrowed money (debt)". Page A2-8: "the value of both liabilities and equity
// in a firm are better estimated using historical costs with accounting
// adjustments, rather than with expected future cash flows or market value".
// The tool's own reading: what is owned less what is owed, which follows from the
// balance sheet's two sides, and what the shares sell for as the market value.
pub(in crate::terms) const EQUITY: Explanation = Explanation {
    name: "equity",
    explanation: Part::Written(&[
        Piece::Said(
            "Equity is the owners' stake in a company, as against the money it has borrowed. The \
             company's ",
        ),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said(
            " measure it as what the company owns, less what it owes. It can also be measured by \
             what the company's ",
        ),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(" sell for."),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's appendix on financial statements, which has it as "),
        Piece::Quoted {
            words: "the funds of the owners",
            cited: appendix!("A2-1"),
        },
        Piece::Said(
            ". The two ways to measure it are the tool's own reading of what it says of each side \
             of a company's books.",
        ),
    ]),
};

pub(in crate::terms) const UNDERVALUATION: Explanation = unexplained("undervaluation");
