//! What explains each term under "Valuation and rates" that has an entry of its own.

use super::accounts::{appendix, chapter, table};
use crate::terms::{Explanation, Term, unexplained};
use crate::words::{Part, Piece};

pub(in crate::terms) const DISCOUNTED_CASH_FLOW: Explanation = unexplained("discounted_cash_flow");
pub(in crate::terms) const FLOW: Explanation = unexplained("flow");

// Appendix 3, printed page A3-2: "There are three reasons why a cash flow in the
// future is worth less than a similar cash flow today. 1. Individuals prefer present
// consumption to future consumption." Page A3-3: "2. When there is monetary inflation,
// the value of currency decreases over time." "3. A promised cash flow might not be
// delivered for a number of reasons". "The process by which future cash flows are
// adjusted to reflect these factors is called discounting". Page A3-4: "the present
// value of a cash flow will decrease as the discount rate increases and continue to
// decrease the further into the future the cash flow occurs."
// The entry for the discount rate names this one, so this one does not name it.
pub(in crate::terms) const DISCOUNTED: Explanation = Explanation {
    name: "discounted",
    explanation: Part::Written(&[Piece::Said(
        "An amount due later is discounted when it is worked back to what it is worth today, which \
         is less. People would rather have money now than later, prices may have risen by the time \
         it comes, and it may not come at all. The longer the wait, and the higher the rate used, \
         the less it is worth today.",
    )]),
    source: Part::Written(&[
        Piece::Said("Damodaran's appendix on the time value of money, which calls this "),
        Piece::Quoted {
            words: "discounting",
            cited: appendix!(three, "A3-3"),
        },
        Piece::Said(" and gives three reasons for it: people "),
        Piece::Quoted {
            words: "prefer present consumption to future consumption",
            cited: appendix!(three, "A3-2"),
        },
        Piece::Said(", prices rise, and what is promised "),
        Piece::Quoted {
            words: "might not be delivered",
            cited: appendix!(three, "A3-3"),
        },
        Piece::Said(
            ". It says that what an amount is worth today falls as the rate rises, and continues ",
        ),
        Piece::Quoted {
            words: "to decrease the further into the future",
            cited: appendix!(three, "A3-4"),
        },
        Piece::Said(" the amount is."),
    ]),
};

// Chapter 12, printed page 5: "Because firms have infinite lives, the way we apply
// closure is to estimate a terminal value at a point in time and dispense with
// estimating cash flows beyond that point. To do this in the context of discounted
// cash flow valuation, we have to assume that the growth rate in cash flows beyond
// this point in time are constant forever", and "the present value of these cash flows
// can be estimated as the present value of a growing perpetuity." Page 6, its Figure
// 12.1: "Discount the cashflows and terminal value to the present".
pub(in crate::terms) const TERMINAL_VALUE: Explanation = Explanation {
    name: "terminal_value",
    explanation: Part::Written(&[
        Piece::Said(
            "Terminal value stands for all the cash a business is expected to bring in after the \
             years that are worked out one by one. It is what that cash is reckoned to be worth at \
             the end of those years, taken as a ",
        ),
        Piece::Term {
            words: "perpetuity",
            of: Term::Perpetuity,
        },
        Piece::Said(
            " that grows at one steady rate. That day is still to come, so the terminal value is \
             then ",
        ),
        Piece::Term {
            words: "discounted",
            of: Term::Discounted,
        },
        Piece::Said(" to what it is worth today."),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's book on corporate finance, which puts one figure "),
        Piece::Quoted {
            words: "at a point in time",
            cited: chapter!(twelve, "5"),
        },
        Piece::Said(" in the place of every year beyond it, takes those years as "),
        Piece::Quoted {
            words: "a growing perpetuity",
            cited: chapter!(twelve, "5"),
        },
        Piece::Beside(&[Term::Perpetuity]),
        Piece::Said(" and has the reader "),
        Piece::Quoted {
            words: "Discount the cashflows and terminal value to the present",
            cited: chapter!(twelve, "6"),
        },
        Piece::Said("."),
    ]),
};

// Appendix 3, printed page A3-14: "A perpetuity is a constant cash flow at regular
// intervals forever." Page A3-15: "A growing perpetuity is a cash flow that is expected
// to grow at a constant rate forever", and "the fact that a growing perpetuity lasts
// forever puts constraints on the growth rate. It has to be less than the discount rate
// for this formula to work."
// The tool's own reading: why the whole is worth a limited amount, which follows from
// what page A3-4 says of an amount the later it comes.
pub(in crate::terms) const PERPETUITY: Explanation = Explanation {
    name: "perpetuity",
    explanation: Part::Written(&[
        Piece::Said(
            "A perpetuity is an amount of money that comes at even intervals, such as once a year, \
             for ever. It can stay the same each time, or it can grow at one steady rate. As long \
             as it does not grow too fast, all of it together is worth a limited amount today, \
             because what comes very late counts for almost nothing once it is ",
        ),
        Piece::Term {
            words: "discounted",
            of: Term::Discounted,
        },
        Piece::Said("."),
    ]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's appendix on the time value of money, which has one that is constant, at \
             even ",
        ),
        Piece::Quoted {
            words: "intervals forever",
            cited: appendix!(three, "A3-14"),
        },
        Piece::Said(", and one that is "),
        Piece::Quoted {
            words: "expected to grow at a constant rate forever",
            cited: appendix!(three, "A3-15"),
        },
        Piece::Said(". Of that one's growth it says that it "),
        Piece::Quoted {
            words: "has to be less than",
            cited: appendix!(three, "A3-15"),
        },
        Piece::Said(" the rate it is "),
        Piece::Term {
            words: "discounted",
            of: Term::Discounted,
        },
        Piece::Said(" at. Why the whole is then worth a limited amount is the tool's own reading."),
    ]),
};

pub(in crate::terms) const FORECAST: Explanation = unexplained("forecast");
pub(in crate::terms) const EXCESS_GROWTH: Explanation = unexplained("excess_growth");

// Chapter 4, printed page 71: the rate asked of a project will reflect the costs of
// debt and of a hybrid as well as of equity, "in proportion to their use in the
// financing mix. Intuitively, the cost of capital is the weighted average of the costs
// of the different components of financing—including debt, equity, and hybrid
// securities—used by a firm to fund its financial requirements." Page 90: "The cost of
// capital is a measure of the composite cost of raising money that a firm faces. It
// will generally be lower than the cost of equity, which is the cost of just equity
// funding." The table, row "Cost of Capital": "Measures the current long-term cost of
// funding the firm."
// The tool's own reading: that it is for each year, as the discount rate is.
pub(in crate::terms) const COST_OF_CAPITAL: Explanation = Explanation {
    name: "cost_of_capital",
    explanation: Part::Written(&[
        Piece::Said(
            "The cost of capital is what it costs a company, as a rate for each year, to have the \
             money it runs on: its ",
        ),
        Piece::Term {
            words: "debt",
            of: Term::Debt,
        },
        Piece::Said(
            " and its owners' own money, taken together. It is an average of what each kind of \
             money costs, in which the kind the company uses more of counts for more. What the \
             owners' money costs by itself is the ",
        ),
        Piece::Term {
            words: "cost of equity",
            of: Term::CostOfEquity,
        },
        Piece::Said("."),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's chapter on measuring risk, which has it as an average of "),
        Piece::Quoted {
            words: "the costs of the different components of financing",
            cited: chapter!(four, "71"),
        },
        Piece::Said(", each counted "),
        Piece::Quoted {
            words: "in proportion to their use",
            cited: chapter!(four, "71"),
        },
        Piece::Said(", and sets it against the "),
        Piece::Term {
            words: "cost of equity",
            of: Term::CostOfEquity,
        },
        Piece::Said(", "),
        Piece::Quoted {
            words: "the cost of just equity funding",
            cited: chapter!(four, "90"),
        },
        Piece::Beside(&[Term::Equity]),
        Piece::Said(". That it is a rate for each year is the tool's own reading."),
    ]),
};

// Chapter 4, printed page 1: "The cost of equity is the rate of return that investors
// require to invest in the equity of a firm." Page 90: it "is the cost of just equity
// funding". The table, row "Cost of Equity": "It is implicit with equities and is
// captured in the stock price", and "The cost of equity can be viewed as an opportunity
// cost. This is the return you would expect to make on other investments with similar
// risk as the one that you are investing in."
// The tool's own reading: that it is for a year, and that what is implicit is no bill.
pub(in crate::terms) const COST_OF_EQUITY: Explanation = Explanation {
    name: "cost_of_equity",
    explanation: Part::Written(&[
        Piece::Said(
            "The cost of equity is what investors ask to earn in a year, as a rate on their money, \
             before they put it into a company's ",
        ),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(
            ". No one sends the company a bill for it: it is what they could expect to earn on \
             something else with about the same risk. It is the cost of the ",
        ),
        Piece::Term {
            words: "shareholders",
            of: Term::Shareholder,
        },
        Piece::Said("' money alone, and not of what the company has borrowed."),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's chapter on measuring risk, which has it as what "),
        Piece::Quoted {
            words: "investors require to invest in the equity of a firm",
            cited: chapter!(four, "1"),
        },
        Piece::Beside(&[Term::Equity]),
        Piece::Said(" and as "),
        Piece::Quoted {
            words: "the cost of just equity funding",
            cited: chapter!(four, "90"),
        },
        Piece::Beside(&[Term::Equity]),
        Piece::Said(". His table of financial ratios has it as what one would expect to make "),
        Piece::Quoted {
            words: "on other investments with similar risk",
            cited: table!("Cost of Equity", "2027-01-01"),
        },
        Piece::Said(
            ". That it is for a year, and that no bill is sent, are the tool's own reading.",
        ),
    ]),
};

pub(in crate::terms) const BETA: Explanation = unexplained("beta");
pub(in crate::terms) const RISKLESS_RATE: Explanation = unexplained("riskless_rate");
pub(in crate::terms) const RISK_PREMIUM: Explanation = unexplained("risk_premium");
pub(in crate::terms) const NOMINAL: Explanation = unexplained("nominal");
pub(in crate::terms) const REAL: Explanation = unexplained("real");
pub(in crate::terms) const INFLATION: Explanation = unexplained("inflation");
pub(in crate::terms) const PURCHASING_POWER: Explanation = unexplained("purchasing_power");
pub(in crate::terms) const COMPOUNDING: Explanation = unexplained("compounding");
pub(in crate::terms) const MEAN: Explanation = unexplained("mean");
pub(in crate::terms) const DIVIDEND_DISCOUNT: Explanation = unexplained("dividend_discount");
pub(in crate::terms) const VALUATION: Explanation = unexplained("valuation");
pub(in crate::terms) const MARKET: Explanation = unexplained("market");
pub(in crate::terms) const FINANCIAL_FIRM: Explanation = unexplained("financial_firm");
pub(in crate::terms) const BUSINESS_CYCLE: Explanation = unexplained("business_cycle");
pub(in crate::terms) const DOWNTURN: Explanation = unexplained("downturn");
pub(in crate::terms) const MARKET_CYCLE: Explanation = unexplained("market_cycle");
pub(in crate::terms) const UNDERVALUE_AREA: Explanation = unexplained("undervalue_area");
pub(in crate::terms) const CONSUMPTION_PRICE_INDEX: Explanation =
    unexplained("consumption_price_index");
pub(in crate::terms) const FEDERAL_RESERVE_MANDATES: Explanation =
    unexplained("federal_reserve_mandates");
