//! What explains each term under "Dividends" that has an entry of its own.

use super::accounts::table;
use crate::terms::{Explanation, Term, unexplained};
use crate::words::{Part, Piece};

// The table, row "Dividends": "Dividends paid by firm to stockholders", which
// measures "Cash returned to stockholders", and "Dividends are discretionary and
// firms do not always pay out what they can afford to in dividends."
// The tool's own reading: that other words beside it can say it is not cash, as
// "stock dividend" does.
pub(in crate::terms) const DIVIDEND: Explanation = Explanation {
    name: "dividend",
    explanation: Part::Written(&[
        Piece::Said("A dividend is what a company hands out to its "),
        Piece::Term {
            words: "shareholders",
            of: Term::Shareholder,
        },
        Piece::Said(
            ", those who own a part of it. It is cash, unless the words beside it say otherwise. \
             A company can choose to pay none.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's table of financial ratios, which has it as "),
        Piece::Quoted {
            words: "Cash returned to stockholders",
            cited: table!("Dividends"),
        },
        Piece::Said(" and calls it "),
        Piece::Quoted {
            words: "discretionary",
            cited: table!("Dividends"),
        },
        Piece::Said(". That words beside it can say it is not cash is the tool's own reading."),
    ]),
};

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

// The table, row "Dividend Payout": "Dividends/ Net Income", which "Measures the
// proportion of earnings paid out and inversely, the amount retained in the firm."
// The tool's own reading: a payout of anything but earnings, which the row does
// not have.
pub(in crate::terms) const PAYOUT: Explanation = Explanation {
    name: "payout",
    explanation: Part::Written(&[
        Piece::Said("Payout is the part of a company's "),
        Piece::Term {
            words: "earnings",
            of: Term::Earnings,
        },
        Piece::Said(" that it pays out as "),
        Piece::Term {
            words: "dividends",
            of: Term::Dividend,
        },
        Piece::Said(". Where a payout is said to be of something else, such as "),
        Piece::Term {
            words: "free cash flow",
            of: Term::FreeCashFlow,
        },
        Piece::Said(", it is the part of that."),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's table of financial ratios, which says it measures "),
        Piece::Quoted {
            words: "the proportion of earnings paid out",
            cited: table!("Dividend Payout"),
        },
        Piece::Beside(&[Term::Earnings]),
        Piece::Said(". A payout of something else is the tool's own reading."),
    ]),
};

pub(in crate::terms) const COVERAGE: Explanation = unexplained("coverage");
pub(in crate::terms) const BASE_DIVIDEND: Explanation = unexplained("base_dividend");
