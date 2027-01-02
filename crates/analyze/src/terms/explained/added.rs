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

// The table, row "Depreciation and Amortization": "Accounting write-off of capital
// investments from previous years. Reflects the depletion in valuation of existing assets
// - depreciation for tangible and amortization for intangible." The appendix, printed
// page A2-12: "Capital expenses are written off over their useful life (in terms of
// generating benefits) as depreciation or amortization." Page A2-7: "intangible assets.
// These include patents and trademarks", and "when an intangible asset is acquired from
// an external party, it is treated as an asset."
// The tool's own reading: that no cash goes out when it is charged, which the table says
// of depreciation alone.
pub(in crate::terms) const AMORTIZATION: Explanation = Explanation {
    name: "amortization",
    explanation: Part::Written(&[
        Piece::Said("Amortization is a cost that a company's "),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said(
            " charge for things it owns that cannot be touched, such as a patent it has bought. \
             It spreads what was paid for a thing over the years it is of use, as ",
        ),
        Piece::Term {
            words: "depreciation",
            of: Term::Depreciation,
        },
        Piece::Said(
            " does for things that can be touched, such as buildings and machines. No cash goes \
             out when it is charged, since the thing was bought before.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's table of financial ratios, which has "),
        Piece::Quoted {
            words: "depreciation for tangible and amortization for intangible",
            cited: table!("Depreciation and Amortization", "2027-01-02"),
        },
        Piece::Beside(&[Term::Depreciation]),
        Piece::Said(" things. His appendix on financial statements counts "),
        Piece::Quoted {
            words: "patents and trademarks",
            cited: appendix!("A2-7"),
        },
        Piece::Said(" among the intangible ones, and has what was paid "),
        Piece::Quoted {
            words: "written off over their useful life",
            cited: appendix!("A2-12"),
        },
        Piece::Said(". That no cash goes out when it is charged is the tool's own reading."),
    ]),
};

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

// Appendix 4, printed page A4-1: "There are two types of options. A call option gives the
// buyer of the option the right to buy the underlying asset at a fixed price, whereas a
// put option gives the buyer the right to sell the underlying asset at a fixed price."
// Appendix 2, printed page A2-11: "warrants and equity options (such as those granted by
// many firms to management)", and "When the options are exercised, the cash inflows do
// ultimately show up in the book value of equity, and there is a corresponding increase
// in the number of shares outstanding." Chapter 12, printed page 52, its note 31: "When
// providing options to their employees, firms often require that they continue as
// employees for a set period (vesting period) before they can exercise these options."
// The tool's own reading: that its sentences mean this kind alone, and that each share is
// then a smaller part of the company.
pub(in crate::terms) const OPTIONS: Explanation = Explanation {
    name: "options",
    explanation: Part::Written(&[
        Piece::Said("An option, as the tool uses the word, is a right to buy a company's own "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(
            " from the company, at a price fixed beforehand. Companies often give options to the \
             people who run them or work for them. When options are used the number of shares can \
             go up, and each share is then a smaller part of the company.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's book on corporate finance, which has one kind of option as "),
        Piece::Quoted {
            words: "the right to buy the underlying asset at a fixed price",
            cited: appendix!(four, "A4-1"),
        },
        Piece::Said(", whatever the thing is. It has companies giving options on their own "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(" "),
        Piece::Quoted {
            words: "to management",
            cited: appendix!("A2-11"),
        },
        Piece::Said(" and "),
        Piece::Quoted {
            words: "to their employees",
            cited: chapter!(twelve, "52"),
        },
        Piece::Said(", and says that when these are used there is an "),
        Piece::Quoted {
            words: "increase in the number of shares outstanding",
            cited: appendix!("A2-11"),
        },
        Piece::Beside(&[Term::SharesOutstanding]),
        Piece::Said(
            ". Its other kind is a right to sell, which the tool's sentences do not mean. That, \
             and that each share is then a smaller part, are the tool's own reading.",
        ),
    ]),
};

pub(in crate::terms) const GROWTH_COMPANY: Explanation = unexplained("growth_company");
pub(in crate::terms) const CASH_FLOW: Explanation = unexplained("cash_flow");
pub(in crate::terms) const PROFITABILITY: Explanation = unexplained("profitability");

// The appendix, printed page A2-2: "The next is the income statement, shown in Figure
// A2.2, which provides information on the revenues and expenses of the firm and the
// resulting income made during a period. The period can be a quarter (if it is a
// quarterly income statement) or a year (if it is an annual report)." Page A2-12:
// "Operating expenses are subtracted from revenues in the current period to arrive at a
// measure of operating earnings from the firm. Financing expenses are subtracted from
// operating earnings to estimate earnings to equity investors or net income." Page A2-1:
// "There are three basic accounting statements that summarize information about a firm."
// The tool's own reading: that what is left can be a loss.
pub(in crate::terms) const INCOME_STATEMENT: Explanation = Explanation {
    name: "income_statement",
    explanation: Part::Written(&[
        Piece::Said("An income statement is the part of a company's "),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said(" that sets out its "),
        Piece::Term {
            words: "sales",
            of: Term::Revenue,
        },
        Piece::Said(" and its costs over a period, such as a year, and the "),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said(" or "),
        Piece::Term {
            words: "loss",
            of: Term::Loss,
        },
        Piece::Said(
            " they leave. The costs are taken off in steps: those of running the business come \
             off first, which gives ",
        ),
        Piece::Term {
            words: "operating income",
            of: Term::OperatingIncome,
        },
        Piece::Said(", and others, such as the cost of borrowed money, come off after that."),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's appendix on financial statements, which says that it has "),
        Piece::Quoted {
            words: "the revenues and expenses of the firm and the resulting income",
            cited: appendix!("A2-2"),
        },
        Piece::Beside(&[Term::Revenue]),
        Piece::Said(" of a period. It has the costs of running the business "),
        Piece::Quoted {
            words: "subtracted from revenues",
            cited: appendix!("A2-12"),
        },
        Piece::Beside(&[Term::Revenue]),
        Piece::Said(", and then those of borrowing "),
        Piece::Quoted {
            words: "subtracted from operating earnings",
            cited: appendix!("A2-12"),
        },
        Piece::Beside(&[Term::Earnings]),
        Piece::Said(". That what is left can be a "),
        Piece::Term {
            words: "loss",
            of: Term::Loss,
        },
        Piece::Said(" is the tool's own reading."),
    ]),
};

// The appendix, printed page A2-12: "Operating expenses are expenses that at least in
// theory provide benefits only for the current period; the cost of labor and materials
// expended to create products that are sold in the current period is a good example.
// Financing expenses are expenses arising from the nonequity financing used to raise
// capital for the business; the most common example is interest expenses." Page A2-13:
// "In practice, however, a number of expenses are classified as operating expenses that
// do not meet this test." "The second expense is research and development expenses, which
// accounting standards in the United States classify as operating expenses but which
// clearly provide benefits over multiple periods."
// The source of a profit names this entry, so this one does not name that.
pub(in crate::terms) const OPERATING_EXPENSES: Explanation = Explanation {
    name: "operating_expenses",
    explanation: Part::Written(&[
        Piece::Said(
            "Operating expenses are the costs of running a business, such as the pay and the \
             materials that go into what it sells. They are meant to be costs that help the \
             business only in the period they are charged to, but a company's ",
        ),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said(
            " count some that help it for longer too, such as research. The cost of borrowed \
             money is not one of them.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's appendix on financial statements, which says that they "),
        Piece::Quoted {
            words: "at least in theory provide benefits only for the current period",
            cited: appendix!("A2-12"),
        },
        Piece::Said(" and gives "),
        Piece::Quoted {
            words: "the cost of labor and materials",
            cited: appendix!("A2-12"),
        },
        Piece::Said(" as an example. It says that some "),
        Piece::Quoted {
            words: "do not meet this test",
            cited: appendix!("A2-13"),
        },
        Piece::Said(
            ", research among them under the rules of the United States, and it counts the cost \
             of borrowed money as another kind.",
        ),
    ]),
};

pub(in crate::terms) const PRINCIPAL: Explanation = unexplained("principal");
pub(in crate::terms) const DEPOSITS: Explanation = unexplained("deposits");
pub(in crate::terms) const RECESSION: Explanation = unexplained("recession");
pub(in crate::terms) const CONVERTIBLES: Explanation = unexplained("convertibles");
pub(in crate::terms) const ESTIMATE_OF_VALUE: Explanation = unexplained("estimate_of_value");
pub(in crate::terms) const REPORT: Explanation = unexplained("report");
