//! What explains each term under "The accounts" that has an entry of its own.

use crate::terms::{Explanation, Term, unexplained};
use crate::words::{Part, Piece};

/// Where a passage of the author's table of ratios stands, by its row.
macro_rules! table {
    ($row:literal) => {
        concat!(
            "Damodaran, A., Financial Ratios and Measures, Stern School of Business, New York ",
            "University, undated, ",
            "https://pages.stern.nyu.edu/~adamodar/New_Home_Page/definitions.html, read on ",
            "2026-12-31 and quoted as it stood that day, row \"",
            $row,
            "\"",
        )
    };
}
pub(super) use table;

/// Where a passage of the appendix stands, by its printed page.
macro_rules! appendix {
    ($page:literal) => {
        concat!(
            "Damodaran, A., Applied Corporate Finance: A User's Manual, 3rd ed., John Wiley and ",
            "Sons, appendix 2, \"Financial Statements\", the author's own copy, ",
            "https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/app2.pdf, 8 sheets, ",
            "sha256 87ba97d273ab98c7003f2c00712f1095f01ce694870466735fec3b09fefa7bb1, printed ",
            "page ",
            $page,
        )
    };
}
pub(super) use appendix;

pub(in crate::terms) const ANNUAL_REPORT: Explanation = unexplained("annual_report");
pub(in crate::terms) const ACCOUNTS: Explanation = unexplained("accounts");
pub(in crate::terms) const FILING: Explanation = unexplained("filing");

// The appendix, printed page A2-1: "The first is the balance sheet, shown in
// Figure A2.1, which summarizes the assets owned by a firm, the value of these
// assets, and the mix of financing, debt, and equity used to finance these assets
// at a point in time." The figure, on page A2-2, sets debt, other liabilities and
// equity against the assets.
// The tool's own reading: that what is left is the owners', and that a day is not
// a year.
pub(in crate::terms) const BALANCE_SHEET: Explanation = Explanation {
    name: "balance_sheet",
    explanation: Part::Written(&[Piece::Said(
        "A balance sheet sets out what a company owns, what it owes and what is left for its \
         owners. It is a picture of one day, and not of what came in and went out over a year.",
    )]),
    source: Part::Written(&[
        Piece::Said("Damodaran's appendix on financial statements, which says it "),
        Piece::Quoted {
            words: "summarizes the assets owned by a firm",
            cited: appendix!("A2-1"),
        },
        Piece::Said(" and how they were paid for, "),
        Piece::Quoted {
            words: "at a point in time",
            cited: appendix!("A2-1"),
        },
        Piece::Said(
            ". That what is left is the owners', and that one day is not a year, are the tool's \
             own reading.",
        ),
    ]),
};

pub(in crate::terms) const CURRENT_SUBTOTALS: Explanation = unexplained("current_subtotals");
pub(in crate::terms) const WORKING_CAPITAL: Explanation = unexplained("working_capital");

// The appendix, printed page A2-6: "receivables (summarizing moneys owed to the
// firm)", and "Accounts receivable are generally recorded as the amount owed to
// the firm based on the billing at the time of the credit sale. The only major
// valuation and accounting issue is when the firm has to recognize accounts
// receivable that are not collectible."
pub(in crate::terms) const RECEIVABLES: Explanation = Explanation {
    name: "receivables",
    explanation: Part::Written(&[Piece::Said(
        "Receivables are money owed to a company, such as what its customers have been billed for \
         and have not paid yet. Some of it may never be paid.",
    )]),
    source: Part::Written(&[
        Piece::Said("Damodaran's appendix on financial statements, which has them as "),
        Piece::Quoted {
            words: "moneys owed to the firm",
            cited: appendix!("A2-6"),
        },
        Piece::Said(" and says that some can be "),
        Piece::Quoted {
            words: "not collectible",
            cited: appendix!("A2-6"),
        },
        Piece::Said("."),
    ]),
};

// The appendix, printed page A2-4: "The accounting view of asset value is to a
// great extent grounded in the notion of historical cost, which is the original
// cost of the asset, adjusted upward for improvements made to the asset since
// purchase and downward for loss in value associated with the aging of the asset.
// This historical cost is called the book value." Page A2-5: "When a current
// market value exists for an asset that is different from the book value". Page
// A2-8: "both debt and equity also get measured primarily at book value".
// The tool's own reading: that "at book" is at book value, whatever the amount is
// of.
pub(in crate::terms) const AT_BOOK: Explanation = Explanation {
    name: "at_book",
    explanation: Part::Written(&[
        Piece::Said("At book means at the amount a company's "),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said(
            " carry. For what a company owns, that amount mostly starts from what was paid for \
             it, changed since for improvements and for age. So it can differ from what the same \
             thing would sell for today.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's appendix on financial statements, which writes of what was first paid, \
             so changed: ",
        ),
        Piece::Quoted {
            words: "This historical cost is called the book value",
            cited: appendix!("A2-4"),
        },
        Piece::Beside(&[Term::BookValue]),
        Piece::Said(
            ". That at book means at that value, for whatever is counted so, is the tool's own \
             reading.",
        ),
    ]),
};

// The appendix, printed page A2-1: "In acquiring them, firms can use the funds of
// the owners (equity) or borrowed money (debt), and the mix is likely to change as
// the assets age." Page A2-8, of what a firm owes: "The firm cannot avoid the
// obligation."
// The tool's own reading: the wider use, as in "debts larger than everything it
// owns".
pub(in crate::terms) const DEBT: Explanation = Explanation {
    name: "debt",
    explanation: Part::Written(&[Piece::Said(
        "Debt is money a company has borrowed and has to pay back. It is one way to pay for what \
         the company owns, and its owners' own money is another. Now and then the word is used \
         more widely, for anything a company owes.",
    )]),
    source: Part::Written(&[
        Piece::Said("Damodaran's appendix on financial statements, which has it as "),
        Piece::Quoted {
            words: "borrowed money",
            cited: appendix!("A2-1"),
        },
        Piece::Said(". The wider use is the tool's own reading of how its sentences use the word."),
    ]),
};

pub(in crate::terms) const LENDER: Explanation = unexplained("lender");
pub(in crate::terms) const PLANT: Explanation = unexplained("plant");

// The table, row "Net Margin": "Net Income/ Sales", which "Measures the profit
// mark-up on all costs". Row "Gross Margin": "Gross Profit/ Sales". Row "Operating
// Margin (Pre-tax)": "Operating Income/ Sales", the "mark-up on operating costs".
// The tool's own reading: what the three have in common, and room to spare, which
// is what a margin of safety's own form measures.
pub(in crate::terms) const MARGIN: Explanation = Explanation {
    name: "margin",
    explanation: Part::Written(&[
        Piece::Said(
            "A margin is the part of a company's sales that is left once costs are taken off. \
             Which costs are taken off depends on which margin it is. In a ",
        ),
        Piece::Term {
            words: "margin of safety",
            of: Term::MarginOfSafety,
        },
        Piece::Said(", or a margin for error, the word means something else: room to spare."),
    ]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's table of financial ratios, which has a row for each kind and gives the \
             net one as ",
        ),
        Piece::Quoted {
            words: "Net Income/ Sales",
            cited: table!("Net Margin"),
        },
        Piece::Beside(&[Term::NetIncome]),
        Piece::Said(
            ". What is said here of every kind at once, and the other meaning, are the tool's own \
             reading.",
        ),
    ]),
};

// The appendix, printed page A2-12: "Operating expenses are subtracted from
// revenues in the current period to arrive at a measure of operating earnings from
// the firm. Financing expenses are subtracted from operating earnings to estimate
// earnings to equity investors or net income." Page A2-15 has another kind: "net
// profit after taxes and interest expenses". Page A2-11: "the revenue from selling
// a good or service is recognized in the period in which the good is sold or the
// service is performed".
// The tool's own reading: that a profit is therefore not the same as cash.
pub(in crate::terms) const PROFIT: Explanation = Explanation {
    name: "profit",
    explanation: Part::Written(&[Piece::Said(
        "Profit is what a business brings in over a period, less its costs. There is more than \
         one kind, because some take off only part of the costs. A sale counts when it is made \
         and not when it is paid for, so a profit is not the same as cash.",
    )]),
    source: Part::Written(&[
        Piece::Said("Damodaran's appendix on financial statements, where "),
        Piece::Quoted {
            words: "Operating expenses are subtracted from revenues",
            cited: appendix!("A2-12"),
        },
        Piece::Beside(&[Term::Revenue]),
        Piece::Said(
            ", and other costs after them. That a profit is not the same as cash is the tool's \
             own reading of when it says a sale is counted.",
        ),
    ]),
};

// The appendix, printed page A2-10, of equity: "augmented by any earnings made
// since then (or reduced by losses, if any)". Page A2-12, as for a profit:
// expenses "are subtracted from revenues".
// The tool's own reading: that a loss is what that subtraction gives when the
// expenses are the larger.
pub(in crate::terms) const LOSS: Explanation = Explanation {
    name: "loss",
    explanation: Part::Written(&[
        Piece::Said("A loss is the opposite of a "),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said(
            ": the costs came to more than what was brought in. Unless something else makes up \
             for it, it leaves the owners with a smaller stake in the company.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's appendix on financial statements, which says the owners' stake is ",
        ),
        Piece::Quoted {
            words: "reduced by losses, if any",
            cited: appendix!("A2-10"),
        },
        Piece::Said(
            ". That a loss is costs above what was brought in is the tool's own reading of how it \
             works out a ",
        ),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said("."),
    ]),
};

// The appendix, printed page A2-12: "Operating expenses are subtracted from
// revenues in the current period to arrive at a measure of operating earnings from
// the firm. Financing expenses are subtracted from operating earnings to estimate
// earnings to equity investors or net income." Figure A2.2, on page A2-3, takes
// taxes off too before "Earnings to Common & Preferred Equity for Current Period".
// Page A2-14: "Earnings before interest and taxes (EBIT) is the accounting measure
// of operating income".
// The tool's own reading: which of them the word means when it stands alone.
pub(in crate::terms) const EARNINGS: Explanation = Explanation {
    name: "earnings",
    explanation: Part::Written(&[
        Piece::Said("Earnings are a company's "),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said(
            ". Said alone, the word usually means what is left for the owners once every cost is \
             met, the cost of borrowed money among them. Where the words say earnings before some \
             cost, that cost has not been taken off.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's appendix on financial statements, which takes off the cost of borrowed \
             money to estimate ",
        ),
        Piece::Quoted {
            words: "earnings to equity investors",
            cited: appendix!("A2-12"),
        },
        Piece::Beside(&[Term::Equity]),
        Piece::Said(
            ". What the word usually means when it stands alone is the tool's own reading.",
        ),
    ]),
};

pub(in crate::terms) const EARNINGS_PER_SHARE: Explanation = unexplained("earnings_per_share");
pub(in crate::terms) const DILUTED: Explanation = unexplained("diluted");
pub(in crate::terms) const CONTINUING_OPERATIONS: Explanation =
    unexplained("continuing_operations");
pub(in crate::terms) const DISCONTINUED_BUSINESS: Explanation =
    unexplained("discontinued_business");
pub(in crate::terms) const ONE_TIME_GAIN: Explanation = unexplained("one_time_gain");
pub(in crate::terms) const RESTATED: Explanation = unexplained("restated");
pub(in crate::terms) const AS_REPORTED: Explanation = unexplained("as_reported");
pub(in crate::terms) const FREE_CASH_FLOW: Explanation = unexplained("free_cash_flow");
pub(in crate::terms) const LIQUIDITY: Explanation = unexplained("liquidity");
pub(in crate::terms) const CAPITAL: Explanation = unexplained("capital");
