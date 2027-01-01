//! What explains each term under "Dividends" that has an entry of its own.

use super::accounts::{chapter, table};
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

// Chapter 10, printed page 2: "Dividends in publicly traded firms are usually set by
// the board of directors and paid out to stockholders a few weeks later. There are
// several key dates between the time the board declares the dividend until the
// dividend is actually paid." Of the first: "the date on which the board of directors
// declares the dollar dividend that will be paid for that quarter (or period)".
// The tool's own reading: that what is declared in a period and the cash paid in it
// can therefore differ.
pub(in crate::terms) const DECLARED: Explanation = Explanation {
    name: "declared",
    explanation: Part::Written(&[
        Piece::Said("A "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" is declared when a company's "),
        Piece::Term {
            words: "board",
            of: Term::Board,
        },
        Piece::Said(
            " says that it will be paid, and how much it will be. The money usually follows some \
             weeks later. So what is declared in a period can differ from the cash paid in it.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's chapter on dividend policy, which has "),
        Piece::Quoted {
            words: "the date on which the board of directors declares the dollar dividend that \
                    will be paid",
            cited: chapter!(ten, "2"),
        },
        Piece::Beside(&[Term::Board, Term::Dividend]),
        Piece::Said(", and has it paid out "),
        Piece::Quoted {
            words: "a few weeks later",
            cited: chapter!(ten, "2"),
        },
        Piece::Said(
            ". That what is declared in a period can differ from the cash paid in it is the \
             tool's own reading.",
        ),
    ]),
};

// Chapter 2, printed page 10: "The board of directors is the body that oversees the
// management of a publicly traded firm. As elected representatives of the
// stockholders, the directors are obligated to ensure that managers are looking out
// for stockholder interests." Chapter 10, printed page 2: "Dividends in publicly
// traded firms are usually set by the board of directors".
pub(in crate::terms) const BOARD: Explanation = Explanation {
    name: "board",
    explanation: Part::Written(&[
        Piece::Said("The board, or board of directors, is the group of people a company's "),
        Piece::Term {
            words: "shareholders",
            of: Term::Shareholder,
        },
        Piece::Said(
            " elect to watch over those who run it. It is usually the board that sets the ",
        ),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said("."),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's book on corporate finance, which says that the board "),
        Piece::Quoted {
            words: "oversees the management",
            cited: chapter!(two, "10"),
        },
        Piece::Said(", calls its members "),
        Piece::Quoted {
            words: "elected representatives of the stockholders",
            cited: chapter!(two, "10"),
        },
        Piece::Said(" and has "),
        Piece::Term {
            words: "dividends",
            of: Term::Dividend,
        },
        Piece::Said(" "),
        Piece::Quoted {
            words: "usually set by the board of directors",
            cited: chapter!(ten, "2"),
        },
        Piece::Said("."),
    ]),
};

// Chapter 10, printed page 3: "Second, the dividend can be a regular dividend, which
// is paid at regular intervals (quarterly, semi-annually, or annually), or a special
// dividend, which is paid in addition to the regular dividend. Most U.S. firms pay
// regular dividends every quarter; special dividends are paid at irregular
// intervals." Chapter 11, printed page 6: "They could also choose to pay special
// dividends, because these do not commit the firm to making similar payments in the
// future."
// The tool's own reading: that one can be paid where there is no regular dividend,
// and that a year without one can therefore follow.
pub(in crate::terms) const SPECIAL_DIVIDEND: Explanation = Explanation {
    name: "special_dividend",
    explanation: Part::Written(&[
        Piece::Said("A special dividend is a "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" a company pays apart from any "),
        Piece::Term {
            words: "regular",
            of: Term::Regular,
        },
        Piece::Said(
            " one, and at no set times. Paying one does not bind the company to pay as much \
             again, so a year with one can be followed by a year without.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's book on corporate finance, which says that it is paid "),
        Piece::Quoted {
            words: "in addition to the regular dividend",
            cited: chapter!(ten, "3"),
        },
        Piece::Beside(&[Term::Regular, Term::Dividend]),
        Piece::Said(" and "),
        Piece::Quoted {
            words: "at irregular intervals",
            cited: chapter!(ten, "3"),
        },
        Piece::Said(", and that such ones "),
        Piece::Quoted {
            words: "do not commit the firm to making similar payments in the future",
            cited: chapter!(eleven, "6"),
        },
        Piece::Said(
            ". That a company with no regular dividend can pay one too, and that a year without \
             can follow, are the tool's own reading.",
        ),
    ]),
};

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
