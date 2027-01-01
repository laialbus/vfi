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

// Chapter 3, printed page 28: "Beta: The beta of any investment in the CAPM is a
// standardized measure of the risk that it adds to the market portfolio." "Since the
// covariance of the market portfolio with itself is its variance, the beta of the market
// portfolio, and by extension, the average asset in it, is one. Assets that are riskier
// than average (using this measure of risk) will have betas that exceed one and assets
// that are safer than average will have betas that are lower than one . The riskless
// asset will have a beta of zero." Page 27: "Intuitively, assets that move more with the
// market portfolio will tend to be riskier than assets that move less, since the
// movements that are unrelated to the market portfolio will not affect the overall value
// of the portfolio". Page 26: "This portfolio of every traded risky asset in the
// market place is called the market portfolio." The table, row "Equity Risk Premium
// (ERP)": "The ERP is a key component of the cost of equity for all companies, since it
// is multiplied by the beta to get to the cost of equiity." Row "Cost of Equity": "Cost
// of Equity = Riskfree Rate + Beta (Equity Risk Premium)". His spelling is as it stands.
// The entry for the risk premium does not name this one, since this one names it.
pub(in crate::terms) const BETA: Explanation = Explanation {
    name: "beta",
    explanation: Part::Written(&[
        Piece::Said("A beta is a number for how risky one investment, such as a company's "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(
            ", is beside the average one, judged only by how much it rises and falls along with \
             all the others taken together. The average investment has a beta of 1, a riskier one \
             has more, a safer one has less, and one with no risk at all has 0. To work out what \
             investors ask of that one investment, the ",
        ),
        Piece::Term {
            words: "risk premium",
            of: Term::RiskPremium,
        },
        Piece::Said(" is multiplied by its beta and added to the "),
        Piece::Term {
            words: "riskless rate",
            of: Term::RisklessRate,
        },
        Piece::Said("."),
    ]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's chapter on the basics of risk, which judges an investment by what it \
             adds to all the risky ones taken together. It says that those that move more with \
             the rest ",
        ),
        Piece::Quoted {
            words: "will tend to be riskier",
            cited: chapter!(three, "27"),
        },
        Piece::Said(", and that the riskier ones "),
        Piece::Quoted {
            words: "will have betas that exceed one",
            cited: chapter!(three, "28"),
        },
        Piece::Said(", the safer ones "),
        Piece::Quoted {
            words: "betas that are lower than one",
            cited: chapter!(three, "28"),
        },
        Piece::Said(" and the riskless one "),
        Piece::Quoted {
            words: "a beta of zero",
            cited: chapter!(three, "28"),
        },
        Piece::Said(". His table of financial ratios has the "),
        Piece::Term {
            words: "risk premium",
            of: Term::RiskPremium,
        },
        Piece::Said(" "),
        Piece::Quoted {
            words: "multiplied by the beta",
            cited: table!("Equity Risk Premium (ERP)", "2027-01-02"),
        },
        Piece::Said("."),
    ]),
};

// Chapter 4, printed page 1: "Most risk and return models in finance start off with an
// asset that is defined as risk-free and use the expected return on that asset as the
// risk-free rate. The expected returns", and on page 2, "on risky investments are then
// measured relative to the risk-free rate, with the risk creating an expected risk
// premium that is added on to the risk-free rate." "We defined a risk-free asset as one for which the investor
// knows the expected returns with certainty." "There has to be no default risk, which
// generally implies that the security has to be issued by a government. Note, though,
// that not all governments are default-free". Chapter 3, printed page 26: "Riskless
// Asset: A riskless asset is one, where the actual return is always equal to the
// expected return."
// The tool's own reading: that it is for a year, and why investors then ask for more.
// The entry for the risk premium names this one, so this one does not name it.
pub(in crate::terms) const RISKLESS_RATE: Explanation = Explanation {
    name: "riskless_rate",
    explanation: Part::Written(&[Piece::Said(
        "The riskless rate is what money earns in a year, as a rate, where there is no doubt \
         about what will be paid. It is usually taken from what a government pays to borrow, if \
         that government is trusted to pay all of it back. Since this much can be had without \
         taking a risk, investors ask for more than this before they take one.",
    )]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's book on corporate finance, which calls it the risk-free rate too. It is \
             for an investment ",
        ),
        Piece::Quoted {
            words: "where the actual return is always equal to the expected return",
            cited: chapter!(three, "26"),
        },
        Piece::Beside(&[Term::Return]),
        Piece::Said(". There can be "),
        Piece::Quoted {
            words: "no default risk",
            cited: chapter!(four, "2"),
        },
        Piece::Said(
            " in it, which he says generally means lending to a government, though not to every \
             one. What is asked of risky investments is then ",
        ),
        Piece::Quoted {
            words: "measured relative to the risk-free rate",
            cited: chapter!(four, "2"),
        },
        Piece::Said(
            ". That it is for a year, and why investors ask for more, are the tool's own reading.",
        ),
    ]),
};

// Chapter 3, printed page 29: "The risk premium is the premium demanded by investors for
// investing in the market portfolio, which includes all risky assets in the market,
// instead of investing in a riskless asset. Thus, it does not relate to any individual
// risky asset but to risky assets as a class." The table, row "Equity Risk Premium
// (ERP)": "Premium over the riskfree rate demanded by investors for investing the
// average risk stock".
// The tool's own reading: that it is for a year, as the riskless rate is.
pub(in crate::terms) const RISK_PREMIUM: Explanation = Explanation {
    name: "risk_premium",
    explanation: Part::Written(&[
        Piece::Said("The risk premium is how much more than the "),
        Piece::Term {
            words: "riskless rate",
            of: Term::RisklessRate,
        },
        Piece::Said(
            " investors ask to earn in a year before they put their money into something that \
             carries a risk, such as ",
        ),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(
            ". It is the extra for taking a risk, and not the whole of what they ask. It is one \
             rate for risky investments taken together, and not for any one of them.",
        ),
    ]),
    source: Part::Written(&[
        Piece::Said("Damodaran's chapter on the basics of risk, which has it as what is "),
        Piece::Quoted {
            words: "demanded by investors",
            cited: chapter!(three, "29"),
        },
        Piece::Said(" for choosing risky investments "),
        Piece::Quoted {
            words: "instead of investing in a riskless asset",
            cited: chapter!(three, "29"),
        },
        Piece::Said(", and says that it is not of any one of them but of "),
        Piece::Quoted {
            words: "risky assets as a class",
            cited: chapter!(three, "29"),
        },
        Piece::Said(". His table of financial ratios has the one for shares as what is asked "),
        Piece::Quoted {
            words: "over the riskfree rate",
            cited: table!("Equity Risk Premium (ERP)", "2027-01-02"),
        },
        Piece::Beside(&[Term::RisklessRate, Term::Share]),
        Piece::Said(". That it is for a year is the tool's own reading."),
    ]),
};

pub(in crate::terms) const NOMINAL: Explanation = unexplained("nominal");
pub(in crate::terms) const REAL: Explanation = unexplained("real");
// Appendix 3, printed page A3-3: "When there is monetary inflation, the value of currency
// decreases over time. The greater the inflation, the greater the difference in value
// between a nominal cash flow today and the same cash flow in the future." And "the
// expected inflation rate (to capture the deterioration in the purchasing power of the
// cash flow)".
// The tool's own reading: that money loses value by prices rising, and what an amount
// that grows just as fast can buy, which is what the reasons for the two growth rates'
// presets say.
pub(in crate::terms) const INFLATION: Explanation = Explanation {
    name: "inflation",
    explanation: Part::Written(&[Piece::Said(
        "Inflation is prices in general going up over time, so that the same money buys less \
         later than it does today. It is usually given as a rate for a year. An amount that grows \
         at just that rate can buy as much each year as the year before, and no more.",
    )]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's appendix on the time value of money, which says that with inflation the \
             value of money ",
        ),
        Piece::Quoted {
            words: "decreases over time",
            cited: appendix!(three, "A3-3"),
        },
        Piece::Said(", and that the more of it there is, "),
        Piece::Quoted {
            words: "the greater the difference in value",
            cited: appendix!(three, "A3-3"),
        },
        Piece::Said(
            " between an amount today and the same amount later. That this is prices going up, \
             that it is given for a year, and what an amount that grows as fast can buy, are the \
             tool's own reading.",
        ),
    ]),
};

pub(in crate::terms) const PURCHASING_POWER: Explanation = unexplained("purchasing_power");
// Appendix 3, printed page A3-3: "the process of compounding converts present cash flows
// into future cash flows." Page A3-5: "Current cash flows can be moved to the future by
// compounding the cash flow at the appropriate discount rate. Future Value of Simple
// Cash Flow = CF0 (1 + r)t", the t set as a power, and "the compounding effect increases
// with both the discount rate and the compounding period." Page A3-6: "the cash flows
// were assumed to be discounted and compounded annually—that is, interest payments and
// income were computed at the end of each year, based on the balance at the beginning of
// the year." Chapter 4, printed page 12, its note 9: "The compounded return is computed
// by taking the value of the investment at the start of the period (Value0) and the
// value at the end (ValueN)".
// The tool's own reading: growth in general, where the copies write of money that earns
// a return.
pub(in crate::terms) const COMPOUNDING: Explanation = Explanation {
    name: "compounding",
    explanation: Part::Written(&[Piece::Said(
        "Growth compounds when each year's growth is worked out on the amount the year before \
         ended with, and not on the amount it all began with. So at one steady rate above 0, more \
         is added every year than the year before. A compound rate is the one steady rate that \
         takes the first amount to the last in this way.",
    )]),
    source: Part::Written(&[
        Piece::Said(
            "Damodaran's appendix on the time value of money, where what is earned in a year is \
             worked out ",
        ),
        Piece::Quoted {
            words: "based on the balance at the beginning of the year",
            cited: appendix!(three, "A3-6"),
        },
        Piece::Said(", and the effect of it "),
        Piece::Quoted {
            words: "increases with both",
            cited: appendix!(three, "A3-5"),
        },
        Piece::Said(
            " the rate and the time. His chapter on measuring risk works out a compounded rate \
             from ",
        ),
        Piece::Quoted {
            words: "the value of the investment at the start of the period",
            cited: chapter!(four, "12"),
        },
        Piece::Said(
            " and its value at the end. He writes of money put to use. That the same holds of \
             anything that grows is the tool's own reading.",
        ),
    ]),
};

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
