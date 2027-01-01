//! What explains each term under "What the owner added once the list stood".

use super::accounts::{appendix, chapter, table};
use crate::terms::{Explanation, Term, unexplained};
use crate::words::{Part, Piece};

pub(in crate::terms) const CURRENCY: Explanation = unexplained("currency");
pub(in crate::terms) const EXCHANGE_RATE: Explanation = unexplained("exchange_rate");
pub(in crate::terms) const PRICE_SOURCE: Explanation = unexplained("price_source");
pub(in crate::terms) const KEY: Explanation = unexplained("key");
pub(in crate::terms) const STATUS: Explanation = unexplained("status");
pub(in crate::terms) const OPERATING_CYCLE: Explanation = unexplained("operating_cycle");
pub(in crate::terms) const MARKETABLE_SECURITIES: Explanation =
    unexplained("marketable_securities");
pub(in crate::terms) const DEPOSITS_DRAWN_ON_DEMAND: Explanation =
    unexplained("deposits_drawn_on_demand");
pub(in crate::terms) const NOTES_PAYABLE: Explanation = unexplained("notes_payable");
pub(in crate::terms) const COMMERCIAL_PAPER: Explanation = unexplained("commercial_paper");
pub(in crate::terms) const FINANCE_LEASE: Explanation = unexplained("finance_lease");

// The appendix, printed page A2-9: "In an operating lease, the lessor (or owner)
// transfers only the right to use the property to the lessee. At the end of the lease
// period, the lessee returns the property to the lessor. Because the lessee does not
// assume the risk of ownership, the lease expense is treated as an operating expense in
// the income statement, and the lease does not affect the balance sheet."
// The last clause is left out of the words, since the tool's parts speak of what a
// company owes on one.
// The tool's own reading: that what is owed on one is not counted as debt, which is
// what its entries for short-term and for long-term debt have.
pub(in crate::terms) const OPERATING_LEASE: Explanation = Explanation {
    name: "operating_lease",
    explanation: Part::Written(&[
        Piece::Said(
            "Under an operating lease, a company pays to use something that belongs to someone \
             else, such as a shop or a machine, and gives it back at the end. It does not take on \
             the risk of owning the thing. What it pays is taken off as a cost of running the \
             business, and the tool does not count what is still owed on the lease as ",
        ),
        Piece::Term {
            words: "debt",
            of: Term::Debt,
        },
        Piece::Said("."),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's appendix on financial statements, which says that the owner "),
        Piece::Quoted {
            words: "transfers only the right to use the property",
            cited: appendix!("A2-9"),
        },
        Piece::Said(", that the one who uses it "),
        Piece::Quoted {
            words: "does not assume the risk of ownership",
            cited: appendix!("A2-9"),
        },
        Piece::Said(" and that what is paid is "),
        Piece::Quoted {
            words: "treated as an operating expense",
            cited: appendix!("A2-9"),
        },
        Piece::Beside(&[Term::OperatingExpenses]),
        Piece::Said(". Leaving what is still owed out of "),
        Piece::Term {
            words: "debt",
            of: Term::Debt,
        },
        Piece::Said(" is how the tool counts it."),
    ]),
};

// The appendix, printed page A2-5, of what a company owns for the long term: it is held
// "at historical cost, adjusted for any estimated gain and loss in value from
// improvements and the aging, respectively, of these assets", and "these adjustments
// are called depreciation", with the loss taken "every year over its lifetime". The
// table, row "Depreciation and Amortization": "Accounting write-off of capital
// investments from previous years", "depreciation for tangible and amortization for
// intangible", and "While depreciation is an accounting expense, it is not a cash
// expense."
// The tool's own reading: that what was paid is therefore spread over the years of use.
pub(in crate::terms) const DEPRECIATION: Explanation = Explanation {
    name: "depreciation",
    explanation: Part::Written(&[
        Piece::Said("Depreciation is a cost that a company's "),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said(
            " charge as the things it owns that can be touched, such as buildings and machines, \
             get older. It spreads what was paid for a thing over the years it is used, and does \
             not take it all off at once. No cash goes out when it is charged, since the thing was \
             bought before.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's appendix on financial statements, which has what was paid for a thing \
             changed as it ages, and says that ",
        ),
        Piece::Quoted {
            words: "these adjustments are called depreciation",
            cited: appendix!("A2-5"),
        },
        Piece::Said(". His table of financial ratios has it "),
        Piece::Quoted {
            words: "for tangible",
            cited: table!("Depreciation and Amortization", "2027-01-01"),
        },
        Piece::Said(" things, as a cost "),
        Piece::Quoted {
            words: "from previous years",
            cited: table!("Depreciation and Amortization", "2027-01-01"),
        },
        Piece::Said(" that is "),
        Piece::Quoted {
            words: "not a cash expense",
            cited: table!("Depreciation and Amortization", "2027-01-01"),
        },
        Piece::Said(
            ". That what was paid is spread over the years of use is the tool's own reading.",
        ),
    ]),
};

pub(in crate::terms) const AMORTIZATION: Explanation = unexplained("amortization");
pub(in crate::terms) const OVERHEADS: Explanation = unexplained("overheads");
pub(in crate::terms) const PREMIUMS: Explanation = unexplained("premiums");
pub(in crate::terms) const OUTSTANDING: Explanation = unexplained("outstanding");
pub(in crate::terms) const REDEEMABLE_STOCK: Explanation = unexplained("redeemable_stock");
pub(in crate::terms) const EXTRAORDINARY_ITEMS: Explanation = unexplained("extraordinary_items");
pub(in crate::terms) const TAGGED_AMOUNTS: Explanation = unexplained("tagged_amounts");

// The table, row "EBITDA": "Earnings before interest expenses(or income), taxes,
// depreciation and amortization". "Firms that have large depreciaton charges often have
// large capital expenditure needs and they still have to pay taxes. In fact, it is
// entirely possible for a firm to have billions in EBITDA and no cash available to
// service debt payments". His spelling is as it stands.
// The tool's own reading: how it is worked out, which is
// `docs/adr/enterprise-value-and-its-multiples.md`'s, under "The two denominators".
pub(in crate::terms) const EBITDA: Explanation = Explanation {
    name: "ebitda",
    explanation: Part::Written(&[
        Piece::Said("EBITDA is short for "),
        Piece::Term {
            words: "earnings",
            of: Term::Earnings,
        },
        Piece::Said(" before "),
        Piece::Term {
            words: "interest",
            of: Term::InterestExpense,
        },
        Piece::Said(", "),
        Piece::Term {
            words: "taxes",
            of: Term::IncomeTaxExpense,
        },
        Piece::Said(", "),
        Piece::Term {
            words: "depreciation and amortization",
            of: Term::DepreciationAndAmortisation,
        },
        Piece::Said(
            ": what a business made before any of these was taken off. The tool works it out as ",
        ),
        Piece::Term {
            words: "operating income",
            of: Term::OperatingIncome,
        },
        Piece::Said(
            " with depreciation and amortization added back. It is not the cash that is left over, \
             since interest and taxes still have to be paid, and worn-out things replaced.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's table of financial ratios, which has it as "),
        Piece::Term {
            words: "earnings",
            of: Term::Earnings,
        },
        Piece::Said(" before "),
        Piece::Term {
            words: "interest",
            of: Term::InterestExpense,
        },
        Piece::Said(", "),
        Piece::Quoted {
            words: "taxes, depreciation and amortization",
            cited: table!("EBITDA", "2027-01-01"),
        },
        Piece::Beside(&[Term::IncomeTaxExpense, Term::DepreciationAndAmortisation]),
        Piece::Said(
            ". It says that firms where these charges are large often need to spend a lot on new \
             things and ",
        ),
        Piece::Quoted {
            words: "still have to pay taxes",
            cited: table!("EBITDA", "2027-01-01"),
        },
        Piece::Said(", and can have "),
        Piece::Quoted {
            words: "no cash available",
            cited: table!("EBITDA", "2027-01-01"),
        },
        Piece::Said(" for what they have borrowed. How the tool works it out is its own."),
    ]),
};

pub(in crate::terms) const MARGIN_OF_SAFETY: Explanation = unexplained("margin_of_safety");
pub(in crate::terms) const STATEMENT_OF_CASH_FLOWS: Explanation =
    unexplained("statement_of_cash_flows");
pub(in crate::terms) const GAAP: Explanation = unexplained("gaap");
pub(in crate::terms) const LEVERED: Explanation = unexplained("levered");
pub(in crate::terms) const TOTAL_RETURN: Explanation = unexplained("total_return");
pub(in crate::terms) const PRICE_APPRECIATION: Explanation = unexplained("price_appreciation");
pub(in crate::terms) const PRICE_VOLATILITY: Explanation = unexplained("price_volatility");

// Chapter 12, printed page 13, its note 5: "Arithmetic average growth rates represent
// simple averages of growth rates over multiple years. The geometric average growth
// rate is a compounded growth rate." Chapter 4, printed page 12, of what an investment
// makes: "the geometric average looks at the compounded return", and its note 9: "The
// compounded return is computed by taking the value of the investment at the start of
// the period (Value0) and the value at the end (ValueN)".
// The tool's own reading: the example, which follows from the two.
pub(in crate::terms) const GEOMETRIC_AVERAGE: Explanation = Explanation {
    name: "geometric_average",
    explanation: Part::Written(&[Piece::Said(
        "The geometric average of growth is the one steady rate that, kept up every year, takes \
         the first amount to the last. A simple average of each year's growth can say something \
         else: in it, a rise and then a fall at the same rate cancel out, though the amount ends \
         up smaller than it began.",
    )]),
    source: Part::Written(&[
        Piece::Said("Damodaran's book on corporate finance, which calls it "),
        Piece::Quoted {
            words: "compounded",
            cited: chapter!(twelve, "13"),
        },
        Piece::Said(" growth and sets it against "),
        Piece::Quoted {
            words: "simple averages",
            cited: chapter!(twelve, "13"),
        },
        Piece::Said(". It works out the like for an investment from "),
        Piece::Quoted {
            words: "the value of the investment at the start of the period",
            cited: chapter!(four, "12"),
        },
        Piece::Said(" and "),
        Piece::Quoted {
            words: "the value at the end",
            cited: chapter!(four, "12"),
        },
        Piece::Said(". The rise and the fall that cancel out are the tool's own reading."),
    ]),
};

pub(in crate::terms) const OVERVALUE: Explanation = unexplained("overvalue");
pub(in crate::terms) const UPSIDE: Explanation = unexplained("upside");

// The appendix, printed page A2-4, of what a company owns: "This historical cost is
// called the book value." Page A2-5: "When a current market value exists for an asset
// that is different from the book value, accounting convention seems to view it with
// suspicion." Page A2-8: "both debt and equity also get measured primarily at book
// value". Page A2-9: "the book value of debt is unaffected by changes in interest rates
// during the life of the loan or bond". Page A2-10: "A sustained period of negative
// earnings can make the book value of equity negative."
// The tool's own reading: what it usually means of a whole company, and that it is said
// of all a company owes. The table's row "Book Value of Equity" leaves preferred stock
// out, which does not hold of every part that uses the term, so it is not cited.
// The source of "at book" names this entry, so this one does not name that.
pub(in crate::terms) const BOOK_VALUE: Explanation = Explanation {
    name: "book_value",
    explanation: Part::Written(&[
        Piece::Said("Book value is the value a company's "),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said(
            " give to something: what the company owns, what it owes, or its owners' stake. Said \
             of a whole company, it usually means that stake, its ",
        ),
        Piece::Term {
            words: "equity",
            of: Term::Equity,
        },
        Piece::Said(
            ". It comes from the rules that accounts follow, so it need not be what a buyer would \
             pay.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's appendix on financial statements, which says it of a thing a company owns \
             and has what that would sell for as able to be ",
        ),
        Piece::Quoted {
            words: "different from the book value",
            cited: appendix!("A2-5"),
        },
        Piece::Said(". It also has "),
        Piece::Quoted {
            words: "the book value of debt",
            cited: appendix!("A2-9"),
        },
        Piece::Beside(&[Term::Debt]),
        Piece::Said(" and "),
        Piece::Quoted {
            words: "the book value of equity",
            cited: appendix!("A2-10"),
        },
        Piece::Beside(&[Term::Equity]),
        Piece::Said(
            ". That it is said of everything a company owes, and what it usually means of a whole \
             company, are the tool's own reading.",
        ),
    ]),
};

pub(in crate::terms) const PEAK_YEAR: Explanation = unexplained("peak_year");
pub(in crate::terms) const OVERPRICED: Explanation = unexplained("overpriced");
pub(in crate::terms) const ASSUMED_GROWTH_RATE: Explanation = unexplained("assumed_growth_rate");
pub(in crate::terms) const FEDERAL_RESERVE: Explanation = unexplained("federal_reserve");
pub(in crate::terms) const VALUE_INVESTING: Explanation = unexplained("value_investing");
pub(in crate::terms) const OPTIONS: Explanation = unexplained("options");
pub(in crate::terms) const GROWTH_COMPANY: Explanation = unexplained("growth_company");
pub(in crate::terms) const CASH_FLOW: Explanation = unexplained("cash_flow");
pub(in crate::terms) const PROFITABILITY: Explanation = unexplained("profitability");
pub(in crate::terms) const INCOME_STATEMENT: Explanation = unexplained("income_statement");
pub(in crate::terms) const OPERATING_EXPENSES: Explanation = unexplained("operating_expenses");
pub(in crate::terms) const PRINCIPAL: Explanation = unexplained("principal");
pub(in crate::terms) const DEPOSITS: Explanation = unexplained("deposits");
pub(in crate::terms) const RECESSION: Explanation = unexplained("recession");
