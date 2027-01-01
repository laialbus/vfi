//! What explains each term under "Shares, prices and bonds" that has an entry of its own.

use super::accounts::{appendix, chapter};
use crate::terms::{Explanation, Term, unexplained};
use crate::words::{Part, Piece};

// Chapter 7, printed page 5, of common stock: "In some cases, the common stock
// issued by a company is uniform; that is, each share receives a proportional share
// of both the cash flows (such as dividends) and the voting rights. In other cases,
// different classes of common stock will provide different dividends and voting
// rights." Chapter 2, printed page 12: "almost every company having common shares
// (with voting rights) and preferred shares (without voting rights)", and "who owns
// the shares in the company". Page 14: "the owners of the company (stockholders)".
// The tool's own reading: that a share is therefore a part of the ownership, and
// that what is said of common stock holds of the shares of any one kind.
pub(in crate::terms) const SHARE: Explanation = Explanation {
    name: "share",
    explanation: Part::Written(&[Piece::Said(
        "A share is one of the parts that the ownership of a company is divided into. Shares of \
         one kind are alike: each has the same claim on what the company pays out to its owners, \
         and the same say in its votes, if that kind has any. A company can have more than one \
         kind.",
    )]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's book on corporate finance, which says that where they are all alike each \
             one has ",
        ),
        Piece::Quoted {
            words: "a proportional share",
            cited: chapter!(seven, "5"),
        },
        Piece::Said(" of what is paid out and of "),
        Piece::Quoted {
            words: "the voting rights",
            cited: chapter!(seven, "5"),
        },
        Piece::Said(", and that there can be "),
        Piece::Quoted {
            words: "different classes",
            cited: chapter!(seven, "5"),
        },
        Piece::Said(
            ". That a share is a part of the ownership, and that the shares of any one kind are \
             alike, are the tool's own reading.",
        ),
    ]),
};

pub(in crate::terms) const SHARE_PRICE: Explanation = unexplained("share_price");
pub(in crate::terms) const STOCK: Explanation = unexplained("stock");

// Chapter 11, printed page 2: "firms increasingly turn to buying back their own
// stock, using either cash on hand or borrowed money, as a mechanism for returning
// cash to their stockholders", and "A stock buyback reduces the number of shares
// outstanding". Page 3: "Unlike a dividend, which returns cash to all stockholders
// in a firm, a stock buyback returns cash selectively to those stockholders who
// choose to sell their stock to the firm." Page 7, of those who run the company, where
// they do not sell: "they will end up holding a larger proportion of the firm".
// The tool's own reading: that this holds of everyone who does not sell, and that
// new shares can undo it.
pub(in crate::terms) const BUYING_BACK_SHARES: Explanation = Explanation {
    name: "buying_back_shares",
    explanation: Part::Written(&[
        Piece::Said("Buying back shares is a company paying for "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(" of its own. Like a "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(", it hands cash to "),
        Piece::Term {
            words: "shareholders",
            of: Term::Shareholder,
        },
        Piece::Said(
            ", but only to those who choose to sell. Unless the company also sells new ones, \
             fewer shares are left, and each stands for a larger part of the company.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's chapter on cash handed to stockholders, which says that it goes to ",
        ),
        Piece::Quoted {
            words: "those stockholders who choose to sell their stock to the firm",
            cited: chapter!(eleven, "3"),
        },
        Piece::Beside(&[Term::Stock]),
        Piece::Said(", that it "),
        Piece::Quoted {
            words: "reduces the number of shares outstanding",
            cited: chapter!(eleven, "2"),
        },
        Piece::Beside(&[Term::SharesOutstanding]),
        Piece::Said(" and that those who do not sell end up with "),
        Piece::Quoted {
            words: "a larger proportion of the firm",
            cited: chapter!(eleven, "7"),
        },
        Piece::Said(
            ". The last is said there of those who run the company. That it holds of everyone \
             who does not sell, and that selling new ones can undo it, are the tool's own reading.",
        ),
    ]),
};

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
