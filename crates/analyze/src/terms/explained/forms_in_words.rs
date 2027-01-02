//! What explains each term under "What stands in a form in words alone" that has an entry of its own.

use super::accounts::{appendix, chapter, table};
use crate::terms::{Explanation, Term, unexplained};
use crate::words::{Part, Piece};

pub(in crate::terms) const EFFECTIVE_TAX_RATE: Explanation = unexplained("effective_tax_rate");

// Chapter 2, printed page 14: "the owners of the company (stockholders)". Page 13:
// "The largest stockholder in a company may be another company." Chapter 10, printed
// page 2, has the same people under both names: dividends are "paid out to
// stockholders", and the company "makes up a list of the shareholders to date", who
// "will receive the dividends".
// The tool's own reading: that one share is enough.
pub(in crate::terms) const SHAREHOLDER: Explanation = Explanation {
    name: "shareholder",
    explanation: Part::Written(&[
        Piece::Said("A shareholder is whoever owns at least one "),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(
            " of a company, be it a person or another company. Together, the shareholders are the \
             company's owners.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's book on corporate finance, which calls them stockholders too. It has ",
        ),
        Piece::Quoted {
            words: "the owners of the company (stockholders)",
            cited: chapter!(two, "14"),
        },
        Piece::Said(", and says that one of them "),
        Piece::Quoted {
            words: "may be another company",
            cited: chapter!(two, "13"),
        },
        Piece::Said(". That owning one is enough is the tool's own reading."),
    ]),
};

// The appendix, printed page A2-16: "Because preferred stockholders have a different
// type of claim on the firm than common stockholders, the net income should be
// estimated after preferred dividends, and the book value of common equity should
// not include the book value of preferred stock." Chapter 7, printed page 2: "an
// equity claim entitles the holder to any residual cash flows after meeting all
// other promised claims", and its Figure 7.1 has common stock under equity. Page 14,
// of preferred stock: it "has a fixed dollar dividend", and "has a promised payment
// (the preferred dividend) in each period".
// The tool's own reading: that common therefore means ordinary, and that what the
// preferred ones are promised is among the claims met first.
pub(in crate::terms) const COMMON: Explanation = Explanation {
    name: "common",
    explanation: Part::Written(&[
        Piece::Said("Common is said of a company's ordinary "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(
            ", and of what belongs to them, as against its preferred ones. The preferred ones are \
             promised a set payment, which comes first. The common ones have a claim on what is \
             left.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's book on corporate finance, which says that "),
        Piece::Quoted {
            words: "preferred stockholders have a different type of claim on the firm than common \
                    stockholders",
            cited: appendix!("A2-16"),
        },
        Piece::Said(", that the preferred ones have "),
        Piece::Quoted {
            words: "a promised payment",
            cited: chapter!(seven, "14"),
        },
        Piece::Said(" and that an owner's claim is on what is left "),
        Piece::Quoted {
            words: "after meeting all other promised claims",
            cited: chapter!(seven, "2"),
        },
        Piece::Said(
            ". That common means ordinary, and that the promise to the preferred ones is among \
             those claims, are the tool's own reading.",
        ),
    ]),
};

pub(in crate::terms) const INCOME_AVAILABLE_TO_COMMON: Explanation =
    unexplained("income_available_to_common");
pub(in crate::terms) const PREFERRED_CLAIM: Explanation = unexplained("preferred_claim");
pub(in crate::terms) const CAPITAL_EMPLOYED: Explanation = unexplained("capital_employed");
pub(in crate::terms) const INVESTED_CAPITAL: Explanation = unexplained("invested_capital");
pub(in crate::terms) const NETTED: Explanation = unexplained("netted");
pub(in crate::terms) const NET_DEBT: Explanation = unexplained("net_debt");
pub(in crate::terms) const NON_CONTROLLING_INTERESTS: Explanation =
    unexplained("non_controlling_interests");
pub(in crate::terms) const EQUITY_VALUE: Explanation = unexplained("equity_value");
pub(in crate::terms) const WEIGHTED_AVERAGE: Explanation = unexplained("weighted_average");
pub(in crate::terms) const UNADJUSTED_CLOSE: Explanation = unexplained("unadjusted_close");
pub(in crate::terms) const VALUATION_DATE: Explanation = unexplained("valuation_date");
pub(in crate::terms) const TRADING_DAY: Explanation = unexplained("trading_day");

// The table, row "Market Capitalization": "Estimated market value of shares outstanding,
// obtained by multiplying the number of shares outstanding by the share price." "Market's
// estimate of what the common stock in a firm is worth." Its note, that it "should
// include the value of all shares and not just the most liquid class of shares", is left
// out: the tool reads one count of common shares and one price.
// The tool's own reading: that it can differ from book value, as its entry for that has
// that book value need not be what a buyer would pay.
pub(in crate::terms) const MARKET_CAPITALISATION: Explanation = Explanation {
    name: "market_capitalisation",
    explanation: Part::Written(&[
        Piece::Said("Market capitalisation is what all of a company's "),
        Piece::Term {
            words: "common shares",
            of: Term::Common,
        },
        Piece::Said(
            " together are worth at the price one of them sells for: that price, times the number \
             of them that ",
        ),
        Piece::Term {
            words: "shareholders",
            of: Term::Shareholder,
        },
        Piece::Said(
            " hold. It goes up and down with the price, and can be far from the company's ",
        ),
        Piece::Term {
            words: "book value",
            of: Term::BookValue,
        },
        Piece::Said(", which comes from its "),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said("."),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's table of financial ratios, which has it worked out by "),
        Piece::Quoted {
            words: "multiplying the number of shares outstanding by the share price",
            cited: table!("Market Capitalization", "2027-01-02"),
        },
        Piece::Beside(&[Term::SharesOutstanding, Term::SharePrice]),
        Piece::Said(" and calls it an estimate "),
        Piece::Quoted {
            words: "of what the common stock in a firm is worth",
            cited: table!("Market Capitalization", "2027-01-02"),
        },
        Piece::Beside(&[Term::Common]),
        Piece::Said(". That it can be far from "),
        Piece::Term {
            words: "book value",
            of: Term::BookValue,
        },
        Piece::Said(" is the tool's own reading."),
    ]),
};

pub(in crate::terms) const ENTERPRISE_VALUE: Explanation = unexplained("enterprise_value");
pub(in crate::terms) const EARNINGS_BEFORE_INTEREST_AND_TAX: Explanation =
    unexplained("earnings_before_interest_and_tax");

// Chapter 10, printed page 3: "the dividend can be a regular dividend, which is paid
// at regular intervals (quarterly, semi-annually, or annually)". Chapter 11, printed
// page 6: "Unlike regular dividends, which typically commit the firm to continue
// payment in future periods".
// The tool's own reading: that it can still stop, as its entry for a dividend has
// that a company can choose to pay none.
pub(in crate::terms) const REGULAR: Explanation = Explanation {
    name: "regular",
    explanation: Part::Written(&[
        Piece::Said("A regular "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(
            " is one a company pays at even intervals, such as once a year or several times a \
             year. Paying one usually commits a company to go on paying it, though it can still \
             stop.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's book on corporate finance, which says that it is "),
        Piece::Quoted {
            words: "paid at regular intervals",
            cited: chapter!(ten, "3"),
        },
        Piece::Said(" and that such ones "),
        Piece::Quoted {
            words: "typically commit the firm to continue payment in future periods",
            cited: chapter!(eleven, "6"),
        },
        Piece::Said(". That a company can still stop is the tool's own reading."),
    ]),
};

// The table, row "Annual Returns": "Returns from both price appreciation and dividends or
// cash flow generated by an investment during a year", and "The annual return is always
// defined in terms of what you iinvested at the start of the period". His spelling is as it
// stands. "It cannot be less than -100% for most assets (you cannot lose more than what you
// invested)". Appendix 2, printed page A2-1: "To evaluate whether the investments that a
// firm has already made are good, we need to estimate the returns being made on these
// investments."
// The tool's own reading: that what a lender is paid is one too, as the riskless rate is,
// and that a return need not be for a year.
pub(in crate::terms) const RETURN: Explanation = Explanation {
    name: "return",
    explanation: Part::Written(&[
        Piece::Said(
            "A return is what money put into something earns, measured against how much was put \
             in. It can be what a company makes on the money in its business, what a ",
        ),
        Piece::Term {
            words: "shareholder",
            of: Term::Shareholder,
        },
        Piece::Said(" gets from "),
        Piece::Term {
            words: "dividends",
            of: Term::Dividend,
        },
        Piece::Said(" and from a rise in the price of the "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(", or what someone is paid for lending. It is below zero when money is lost."),
    ]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's table of financial ratios, which counts both a rise in the price and ",
        ),
        Piece::Quoted {
            words: "dividends or cash flow generated by an investment",
            cited: table!("Annual Returns", "2027-01-02"),
        },
        Piece::Beside(&[Term::Dividend, Term::CashFlow]),
        Piece::Said(", set against what was put in "),
        Piece::Quoted {
            words: "at the start of the period",
            cited: table!("Annual Returns", "2027-01-02"),
        },
        Piece::Said(
            ", and has one fall below zero when money is lost. His appendix on financial \
                     statements writes of ",
        ),
        Piece::Quoted {
            words: "the returns being made",
            cited: appendix!("A2-1"),
        },
        Piece::Said(
            " on what a company has put its money into. That what is paid for lending is one too \
             is the tool's own reading.",
        ),
    ]),
};

pub(in crate::terms) const SIGNAL: Explanation = unexplained("signal");
pub(in crate::terms) const SCALED_BY: Explanation = unexplained("scaled_by");
pub(in crate::terms) const ISSUE: Explanation = unexplained("issue");
pub(in crate::terms) const CURRENT_PORTION: Explanation = unexplained("current_portion");
pub(in crate::terms) const DISCRIMINANT_FUNCTION: Explanation =
    unexplained("discriminant_function");
pub(in crate::terms) const DISTRESS: Explanation = unexplained("distress");
pub(in crate::terms) const INSTANT: Explanation = unexplained("instant");
pub(in crate::terms) const DURATION: Explanation = unexplained("duration");
