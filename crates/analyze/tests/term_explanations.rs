//! What a reader is told of each term of the trade that has its explanation,
//! where that came from and which entries it leads to, held through the
//! catalogue alone.
//!
//! `docs/adr/where-a-term-of-the-trade-is-explained-once.md`.

use vfi_analyze::catalogue;
use vfi_analyze::catalogue::{ExplainedBy, Run, TermSaid, Words};
use vfi_contracts::canonical_concepts::Concept;

/// A copy a passage is cited from: whose it is, and where it stands.
type Copy = (&'static str, &'static str);

const TABLE: Copy = (
    "Damodaran, A., ",
    "https://pages.stern.nyu.edu/~adamodar/New_Home_Page/definitions.html",
);
const TABLE_READ_LATER: Copy = (
    "Damodaran, A., ",
    "https://pages.stern.nyu.edu/~adamodar/New_Home_Page/definitions.html, read on 2027-01-01 \
     and quoted as it stood that day",
);
const TABLE_READ_LAST: Copy = (
    "Damodaran, A., ",
    "https://pages.stern.nyu.edu/~adamodar/New_Home_Page/definitions.html, read on 2027-01-02 \
     and quoted as it stood that day",
);
const APPENDIX: Copy = (
    "Damodaran, A., ",
    "https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/app2.pdf",
);
const APPENDIX_THREE: Copy = (
    "Damodaran, A., ",
    "appendix 3, \"Time Value of Money\", the author's own copy, \
     https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/app3.pdf, 8 sheets, \
     sha256 300daec458fac75a7dc92003e9aa1df2ca47c4913492e95d9798b682d51a08ac",
);
const APPENDIX_FOUR: Copy = (
    "Damodaran, A., ",
    "appendix 4, \"Option Pricing\", the author's own copy, \
     https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/app4.pdf, 7 sheets, \
     sha256 912bec3d9bd786fd0876fe930b179eb13ac6e1de79d2d1bb73261264d7c2c637",
);
const CHAPTER_TWO: Copy = (
    "Damodaran, A., ",
    "chapter 2, \"The Objective in Decision Making\", the author's own copy, \
     https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch2.pdf, 35 sheets, \
     sha256 446c8aeb35c4049747772b29cd6ede50a34fde16e103ab9402c5df27e7444af4",
);
const CHAPTER_THREE: Copy = (
    "Damodaran, A., ",
    "chapter 3, \"The Basics of Risk\", the author's own copy, \
     https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch3.pdf, 30 sheets, \
     sha256 3cd47eb6aeb46007d3a172cc800afed5fe9632791ca40e3897e37afdfe3292af",
);
const CHAPTER_FOUR: Copy = (
    "Damodaran, A., ",
    "chapter 4, \"Risk Measurement and Hurdle Rates in Practice\", the author's own copy, \
     https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch4.pdf, 54 sheets, \
     sha256 fd1f89e2445328bcb593eee9c75712fac115e6d3a807cc77a60be3e2b1f2f6a7",
);
const CHAPTER_SEVEN: Copy = (
    "Damodaran, A., ",
    "chapter 7, \"Capital Structure: Overview of the Financing Decision\", the author's own \
     copy, https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch7.pdf, 45 sheets, \
     sha256 4e2d70bd62f86fc2b38b473e2be0f50e64cf51f933f002e0d53bb9a955284537",
);
const CHAPTER_TEN: Copy = (
    "Damodaran, A., ",
    "chapter 10, \"Dividend Policy\", the author's own copy, \
     https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch10.pdf, 27 sheets, \
     sha256 48ee94e4a9f200d5afc5ae51a0d9c876068c715aebd3992360ca136b648117d6",
);
const CHAPTER_ELEVEN: Copy = (
    "Damodaran, A., ",
    "chapter 11, \"Analyzing Cash Returned to Stockholders\", the author's own copy, \
     https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch11.pdf, 35 sheets, \
     sha256 f88a8666d5234ed45dc8854264a8382808b54dc967c3be39e30bed548fa9c7b9",
);
const CHAPTER_TWELVE: Copy = (
    "Damodaran, A., ",
    "chapter 12, \"Valuation: Principles and Practice\", the author's own copy, \
     https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch12.pdf, 52 sheets, \
     sha256 e74b1e24a2033b8f96bd4321fbb65ba2d169860f751a8207d23ff610cce55fa5",
);
const COMMISSION: Copy = (
    "Securities and Exchange Commission, ",
    "Question 102.07, May 17, 2016, https://www.sec.gov/corpfin/non-gaap-financial-measures",
);
const RECORD: Copy = (
    "The tool's own accepted record of which filings may set a value, ",
    "docs/adr/which-filings-may-set-a-value.md",
);

struct Expected {
    name: &'static str,
    explanation: &'static str,
    /// The source, each passage quoted in it between angled brackets.
    source: &'static str,
    /// The copy each passage stands in, and its row or its page there, in
    /// order.
    places: &'static [(Copy, &'static str)],
    named: &'static [ExplainedBy],
}

const EXPECTED: &[Expected] = &[
    Expected {
        name: "balance_sheet",
        explanation: "A balance sheet sets out what a company owns, what it owes and what is left \
          for its owners. It is a picture of one day, and not of what came in and went out over a \
          year.",
        source: "Damodaran's appendix on financial statements, which says it <summarizes the \
          assets owned by a firm> and how they were paid for, <at a point in time>. That what is \
          left is the owners', and that one day is not a year, are the tool's own reading.",
        places: &[
            (APPENDIX, "printed page A2-1"),
            (APPENDIX, "printed page A2-1"),
        ],
        named: &[],
    },
    Expected {
        name: "receivables",
        explanation: "Receivables are money owed to a company, such as what its customers have \
          been billed for and have not paid yet. Some of it may never be paid.",
        source: "Damodaran's appendix on financial statements, which has them as <moneys owed to \
          the firm> and says that some can be <not collectible>.",
        places: &[
            (APPENDIX, "printed page A2-6"),
            (APPENDIX, "printed page A2-6"),
        ],
        named: &[],
    },
    Expected {
        name: "at_book",
        explanation: "At book means at the amount a company's accounts carry. For what a company \
          owns, that amount mostly starts from what was paid for it, changed since for \
          improvements and for age. So it can differ from what the same thing would sell for \
          today.",
        source: "Damodaran's appendix on financial statements, which writes of what was first \
          paid, so changed: <This historical cost is called the book value>. That at book means \
          at that value, for whatever is counted so, is the tool's own reading.",
        places: &[(APPENDIX, "printed page A2-4")],
        named: &[
            ExplainedBy::Term("accounts"),
            ExplainedBy::Term("book_value"),
        ],
    },
    Expected {
        name: "debt",
        explanation: "Debt is money a company has borrowed and has to pay back. It is one way to \
          pay for what the company owns, and its owners' own money is another. Now and then the \
          word is used more widely, for anything a company owes.",
        source: "Damodaran's appendix on financial statements, which has it as <borrowed money>. \
          The wider use is the tool's own reading of how its sentences use the word.",
        places: &[(APPENDIX, "printed page A2-1")],
        named: &[],
    },
    Expected {
        name: "margin",
        explanation: "A margin is the part of a company's sales that is left once costs are taken \
          off. Which costs are taken off depends on which margin it is. In a margin of safety, or \
          a margin for error, the word means something else: room to spare.",
        source: "Damodaran's table of financial ratios, which has a row for each kind and gives \
          the net one as <Net Income/ Sales>. What is said here of every kind at once, and the \
          other meaning, are the tool's own reading.",
        places: &[(TABLE, "row \"Net Margin\"")],
        named: &[
            ExplainedBy::Concept(Concept::Revenue),
            ExplainedBy::Term("margin_of_safety"),
            ExplainedBy::Concept(Concept::NetIncome),
        ],
    },
    Expected {
        name: "profit",
        explanation: "Profit is what a business brings in over a period, less its costs. There is \
          more than one kind, because some take off only part of the costs. A sale counts when it \
          is made and not when it is paid for, so a profit is not the same as cash.",
        source: "Damodaran's appendix on financial statements, where <Operating expenses are \
          subtracted from revenues>, and other costs after them. That a profit is not the same as \
          cash is the tool's own reading of when it says a sale is counted.",
        places: &[(APPENDIX, "printed page A2-12")],
        named: &[
            ExplainedBy::Term("operating_expenses"),
            ExplainedBy::Concept(Concept::Revenue),
        ],
    },
    Expected {
        name: "loss",
        explanation: "A loss is the opposite of a profit: the costs came to more than what was \
          brought in. Unless something else makes up for it, it leaves the owners with a smaller \
          stake in the company.",
        source: "Damodaran's appendix on financial statements, which says the owners' stake is \
          <reduced by losses, if any>. That a loss is costs above what was brought in is the \
          tool's own reading of how it works out a profit.",
        places: &[(APPENDIX, "printed page A2-10")],
        named: &[ExplainedBy::Term("profit")],
    },
    Expected {
        name: "earnings",
        explanation: "Earnings are a company's profit. Said alone, the word usually means what is \
          left for the owners once every cost is met, the cost of borrowed money among them. \
          Where the words say earnings before some cost, that cost has not been taken off.",
        source: "Damodaran's appendix on financial statements, which takes off the cost of \
          borrowed money to estimate <earnings to equity investors>. What the word usually means \
          when it stands alone is the tool's own reading.",
        places: &[(APPENDIX, "printed page A2-12")],
        named: &[ExplainedBy::Term("profit"), ExplainedBy::Term("equity")],
    },
    Expected {
        name: "dividend",
        explanation: "A dividend is what a company hands out to its shareholders, those who own a \
          part of it. It is cash, unless the words beside it say otherwise. A company can choose \
          to pay none.",
        source: "Damodaran's table of financial ratios, which has it as <Cash returned to \
          stockholders> and calls it <discretionary>. That words beside it can say it is not cash \
          is the tool's own reading.",
        places: &[(TABLE, "row \"Dividends\""), (TABLE, "row \"Dividends\"")],
        named: &[ExplainedBy::Term("shareholder")],
    },
    Expected {
        name: "payout",
        explanation: "Payout is the part of a company's earnings that it pays out as dividends. \
          Where a payout is said to be of something else, such as free cash flow, it is the part \
          of that.",
        source: "Damodaran's table of financial ratios, which says it measures <the proportion of \
          earnings paid out>. A payout of something else is the tool's own reading.",
        places: &[(TABLE, "row \"Dividend Payout\"")],
        named: &[
            ExplainedBy::Term("earnings"),
            ExplainedBy::Term("dividend"),
            ExplainedBy::Term("free_cash_flow"),
        ],
    },
    Expected {
        name: "equity",
        explanation: "Equity is the owners' stake in a company, as against the money it has \
          borrowed. The company's accounts measure it as what the company owns, less what it \
          owes. It can also be measured by what the company's shares sell for.",
        source: "Damodaran's appendix on financial statements, which has it as <the funds of the \
          owners>. The two ways to measure it are the tool's own reading of what it says of each \
          side of a company's books.",
        places: &[(APPENDIX, "printed page A2-1")],
        named: &[ExplainedBy::Term("accounts"), ExplainedBy::Term("share")],
    },
    Expected {
        name: "share",
        explanation: "A share is one of the parts that the ownership of a company is divided \
          into. Shares of one kind are alike: each has the same claim on what the company pays \
          out to its owners, and the same say in its votes, if that kind has any. A company can \
          have more than one kind.",
        source: "Damodaran's book on corporate finance, which says that where they are all alike \
          each one has <a proportional share> of what is paid out and of <the voting rights>, \
          and that there can be <different classes>. That a share is a part of the ownership, \
          and that the shares of any one kind are alike, are the tool's own reading.",
        places: &[
            (CHAPTER_SEVEN, "printed page 5"),
            (CHAPTER_SEVEN, "printed page 5"),
            (CHAPTER_SEVEN, "printed page 5"),
        ],
        named: &[],
    },
    Expected {
        name: "common",
        explanation: "Common is said of a company's ordinary shares, and of what belongs to them, \
          as against its preferred ones. The preferred ones are promised a set payment, which \
          comes first. The common ones have a claim on what is left.",
        source: "Damodaran's book on corporate finance, which says that <preferred stockholders \
          have a different type of claim on the firm than common stockholders>, that the \
          preferred ones have <a promised payment> and that an owner's claim is on what is left \
          <after meeting all other promised claims>. That common means ordinary, and that the \
          promise to the preferred ones is among those claims, are the tool's own reading.",
        places: &[
            (APPENDIX, "printed page A2-16"),
            (CHAPTER_SEVEN, "printed page 14"),
            (CHAPTER_SEVEN, "printed page 2"),
        ],
        named: &[ExplainedBy::Term("share")],
    },
    Expected {
        name: "shareholder",
        explanation: "A shareholder is whoever owns at least one share of a company, be it a \
          person or another company. Together, the shareholders are the company's owners.",
        source: "Damodaran's book on corporate finance, which calls them stockholders too. It has \
          <the owners of the company (stockholders)>, and says that one of them <may be another \
          company>. That owning one is enough is the tool's own reading.",
        places: &[
            (CHAPTER_TWO, "printed page 14"),
            (CHAPTER_TWO, "printed page 13"),
        ],
        named: &[ExplainedBy::Term("share")],
    },
    Expected {
        name: "accounts",
        explanation: "A company's accounts are the statements that sum up its money. One sets out \
          what it owns and what it owes on one day. Others set out its sales and its costs over \
          a period, and where its cash came from and went.",
        source: "Damodaran's appendix on financial statements, which names the basic ones and \
          says that they <summarize information about a firm>, and that one of them gives the \
          <sources and uses of cash>. That a company's accounts are these statements is the \
          tool's own reading.",
        places: &[
            (APPENDIX, "printed page A2-1"),
            (APPENDIX, "printed page A2-3"),
        ],
        named: &[ExplainedBy::Concept(Concept::Revenue)],
    },
    Expected {
        name: "free_cash_flow",
        explanation: "Free cash flow is the cash a company's business brings in over a period, \
          its operating cash flow, less what it spends on property, equipment and software, its \
          capital expenditure. It is below zero when the spending is the larger of the two.",
        source: "The United States Securities and Exchange Commission, which says it is typically \
          worked out as the cash from <operating activities>, <less capital expenditures>. What \
          that spending is on, and that the amount can be below zero, are the tool's own \
          reading.",
        places: &[
            (
                COMMISSION,
                "as the tool's own record of its cash flow method quotes it",
            ),
            (
                COMMISSION,
                "as the tool's own record of its cash flow method quotes it",
            ),
        ],
        named: &[
            ExplainedBy::Concept(Concept::OperatingCashFlow),
            ExplainedBy::Concept(Concept::CapitalExpenditure),
        ],
    },
    Expected {
        name: "declared",
        explanation: "A dividend is declared when a company's board says that it will be paid, \
          and how much it will be. The money usually follows some weeks later. So what is \
          declared in a period can differ from the cash paid in it.",
        source: "Damodaran's chapter on dividend policy, which has <the date on which the board \
          of directors declares the dollar dividend that will be paid>, and has it paid out <a \
          few weeks later>. That what is declared in a period can differ from the cash paid in \
          it is the tool's own reading.",
        places: &[
            (CHAPTER_TEN, "printed page 2"),
            (CHAPTER_TEN, "printed page 2"),
        ],
        named: &[ExplainedBy::Term("dividend"), ExplainedBy::Term("board")],
    },
    Expected {
        name: "board",
        explanation: "The board, or board of directors, is the group of people a company's \
          shareholders elect to watch over those who run it. It is usually the board that sets \
          the dividend.",
        source: "Damodaran's book on corporate finance, which says that the board <oversees the \
          management>, calls its members <elected representatives of the stockholders> and has \
          dividends <usually set by the board of directors>.",
        places: &[
            (CHAPTER_TWO, "printed page 10"),
            (CHAPTER_TWO, "printed page 10"),
            (CHAPTER_TEN, "printed page 2"),
        ],
        named: &[
            ExplainedBy::Term("shareholder"),
            ExplainedBy::Term("dividend"),
        ],
    },
    Expected {
        name: "regular",
        explanation: "A regular dividend is one a company pays at even intervals, such as once a \
          year or several times a year. Paying one usually commits a company to go on paying it, \
          though it can still stop.",
        source: "Damodaran's book on corporate finance, which says that it is <paid at regular \
          intervals> and that such ones <typically commit the firm to continue payment in \
          future periods>. That a company can still stop is the tool's own reading.",
        places: &[
            (CHAPTER_TEN, "printed page 3"),
            (CHAPTER_ELEVEN, "printed page 6"),
        ],
        named: &[ExplainedBy::Term("dividend")],
    },
    Expected {
        name: "special_dividend",
        explanation: "A special dividend is a dividend a company pays apart from any regular one, \
          and at no set times. Paying one does not bind the company to pay as much again, so a \
          year with one can be followed by a year without.",
        source: "Damodaran's book on corporate finance, which says that it is paid <in addition \
          to the regular dividend> and <at irregular intervals>, and that such ones <do not \
          commit the firm to making similar payments in the future>. That a company with no \
          regular dividend can pay one too, and that a year without can follow, are the tool's \
          own reading.",
        places: &[
            (CHAPTER_TEN, "printed page 3"),
            (CHAPTER_TEN, "printed page 3"),
            (CHAPTER_ELEVEN, "printed page 6"),
        ],
        named: &[ExplainedBy::Term("dividend"), ExplainedBy::Term("regular")],
    },
    Expected {
        name: "buying_back_shares",
        explanation: "Buying back shares is a company paying for shares of its own. Like a \
          dividend, it hands cash to shareholders, but only to those who choose to sell. Unless \
          the company also sells new ones, fewer shares are left, and each stands for a larger \
          part of the company.",
        source: "Damodaran's chapter on cash handed to stockholders, which says that it goes to \
          <those stockholders who choose to sell their stock to the firm>, that it <reduces the \
          number of shares outstanding> and that those who do not sell end up with <a larger \
          proportion of the firm>. The last is said there of those who run the company. That it \
          holds of everyone who does not sell, and that selling new ones can undo it, are the \
          tool's own reading.",
        places: &[
            (CHAPTER_ELEVEN, "printed page 3"),
            (CHAPTER_ELEVEN, "printed page 2"),
            (CHAPTER_ELEVEN, "printed page 7"),
        ],
        named: &[
            ExplainedBy::Term("share"),
            ExplainedBy::Term("dividend"),
            ExplainedBy::Term("shareholder"),
            ExplainedBy::Term("stock"),
            ExplainedBy::Concept(Concept::SharesOutstanding),
        ],
    },
    Expected {
        name: "discounted",
        explanation: "An amount due later is discounted when it is worked back to what it is worth \
          today, which is less. People would rather have money now than later, prices may have \
          risen by the time it comes, and it may not come at all. The longer the wait, and the \
          higher the rate used, the less it is worth today.",
        source: "Damodaran's appendix on the time value of money, which calls this <discounting> \
          and gives three reasons for it: people <prefer present consumption to future \
          consumption>, prices rise, and what is promised <might not be delivered>. It says that \
          what an amount is worth today falls as the rate rises, and continues <to decrease the \
          further into the future> the amount is.",
        places: &[
            (APPENDIX_THREE, "printed page A3-3"),
            (APPENDIX_THREE, "printed page A3-2"),
            (APPENDIX_THREE, "printed page A3-3"),
            (APPENDIX_THREE, "printed page A3-4"),
        ],
        named: &[],
    },
    Expected {
        name: "perpetuity",
        explanation: "A perpetuity is an amount of money that comes at even intervals, such as \
          once a year, for ever. It can stay the same each time, or it can grow at one steady \
          rate. As long as it does not grow too fast, all of it together is worth a limited amount \
          today, because what comes very late counts for almost nothing once it is discounted.",
        source: "Damodaran's appendix on the time value of money, which has one that is constant, \
          at even <intervals forever>, and one that is <expected to grow at a constant rate \
          forever>. Of that one's growth it says that it <has to be less than> the rate it is \
          discounted at. Why the whole is then worth a limited amount is the tool's own reading.",
        places: &[
            (APPENDIX_THREE, "printed page A3-14"),
            (APPENDIX_THREE, "printed page A3-15"),
            (APPENDIX_THREE, "printed page A3-15"),
        ],
        named: &[ExplainedBy::Term("discounted")],
    },
    Expected {
        name: "terminal_value",
        explanation: "Terminal value stands for all the cash a business is expected to bring in \
          after the years that are worked out one by one. It is what that cash is reckoned to be \
          worth at the end of those years, taken as a perpetuity that grows at one steady rate. \
          That day is still to come, so the terminal value is then discounted to what it is worth \
          today.",
        source: "Damodaran's book on corporate finance, which puts one figure <at a point in time> \
          in the place of every year beyond it, takes those years as <a growing perpetuity> and \
          has the reader <Discount the cashflows and terminal value to the present>.",
        places: &[
            (CHAPTER_TWELVE, "printed page 5"),
            (CHAPTER_TWELVE, "printed page 5"),
            (CHAPTER_TWELVE, "printed page 6"),
        ],
        named: &[
            ExplainedBy::Term("perpetuity"),
            ExplainedBy::Term("discounted"),
        ],
    },
    Expected {
        name: "cost_of_equity",
        explanation: "The cost of equity is what investors ask to earn in a year, as a rate on \
          their money, before they put it into a company's shares. No one sends the company a bill \
          for it: it is what they could expect to earn on something else with about the same risk. \
          It is the cost of the shareholders' money alone, and not of what the company has \
          borrowed.",
        source: "Damodaran's chapter on measuring risk, which has it as what <investors require to \
          invest in the equity of a firm> and as <the cost of just equity funding>. His table of \
          financial ratios has it as what one would expect to make <on other investments with \
          similar risk>. That it is for a year, and that no bill is sent, are the tool's own \
          reading.",
        places: &[
            (CHAPTER_FOUR, "printed page 1"),
            (CHAPTER_FOUR, "printed page 90"),
            (TABLE_READ_LATER, "row \"Cost of Equity\""),
        ],
        named: &[
            ExplainedBy::Term("share"),
            ExplainedBy::Term("shareholder"),
            ExplainedBy::Term("equity"),
        ],
    },
    Expected {
        name: "cost_of_capital",
        explanation: "The cost of capital is what it costs a company, as a rate for each year, to \
          have the money it runs on: its debt and its owners' own money, taken together. It is an \
          average of what each kind of money costs, in which the kind the company uses more of \
          counts for more. What the owners' money costs by itself is the cost of equity.",
        source: "Damodaran's chapter on measuring risk, which has it as an average of <the costs \
          of the different components of financing>, each counted <in proportion to their use>, \
          and sets it against the cost of equity, <the cost of just equity funding>. That it is a \
          rate for each year is the tool's own reading.",
        places: &[
            (CHAPTER_FOUR, "printed page 71"),
            (CHAPTER_FOUR, "printed page 71"),
            (CHAPTER_FOUR, "printed page 90"),
        ],
        named: &[
            ExplainedBy::Term("debt"),
            ExplainedBy::Term("cost_of_equity"),
            ExplainedBy::Term("equity"),
        ],
    },
    Expected {
        name: "book_value",
        explanation: "Book value is the value a company's accounts give to something: what the \
          company owns, what it owes, or its owners' stake. Said of a whole company, it usually \
          means that stake, its equity. It comes from the rules that accounts follow, so it need \
          not be what a buyer would pay.",
        source: "Damodaran's appendix on financial statements, which says it of a thing a company \
          owns and has what that would sell for as able to be <different from the book value>. It \
          also has <the book value of debt> and <the book value of equity>. That it is said of \
          everything a company owes, and what it usually means of a whole company, are the tool's \
          own reading.",
        places: &[
            (APPENDIX, "printed page A2-5"),
            (APPENDIX, "printed page A2-9"),
            (APPENDIX, "printed page A2-10"),
        ],
        named: &[
            ExplainedBy::Term("accounts"),
            ExplainedBy::Term("equity"),
            ExplainedBy::Term("debt"),
        ],
    },
    Expected {
        name: "depreciation",
        explanation: "Depreciation is a cost that a company's accounts charge as the things it \
          owns that can be touched, such as buildings and machines, get older. It spreads what was \
          paid for a thing over the years it is used, and does not take it all off at once. No \
          cash goes out when it is charged, since the thing was bought before.",
        source: "Damodaran's appendix on financial statements, which has what was paid for a thing \
          changed as it ages, and says that <these adjustments are called depreciation>. His table \
          of financial ratios has it <for tangible> things, as a cost <from previous years> that \
          is <not a cash expense>. That what was paid is spread over the years of use is the \
          tool's own reading.",
        places: &[
            (APPENDIX, "printed page A2-5"),
            (TABLE_READ_LATER, "row \"Depreciation and Amortization\""),
            (TABLE_READ_LATER, "row \"Depreciation and Amortization\""),
            (TABLE_READ_LATER, "row \"Depreciation and Amortization\""),
        ],
        named: &[ExplainedBy::Term("accounts")],
    },
    Expected {
        name: "ebitda",
        explanation: "EBITDA is short for earnings before interest, taxes, depreciation and \
          amortization: what a business made before any of these was taken off. The tool works it \
          out as operating income with depreciation and amortization added back. It is not the \
          cash that is left over, since interest and taxes still have to be paid, and worn-out \
          things replaced.",
        source: "Damodaran's table of financial ratios, which has it as earnings before interest, \
          <taxes, depreciation and amortization>. It says that firms where these charges are large \
          often need to spend a lot on new things and <still have to pay taxes>, and can have <no \
          cash available> for what they have borrowed. How the tool works it out is its own.",
        places: &[
            (TABLE_READ_LATER, "row \"EBITDA\""),
            (TABLE_READ_LATER, "row \"EBITDA\""),
            (TABLE_READ_LATER, "row \"EBITDA\""),
        ],
        named: &[
            ExplainedBy::Term("earnings"),
            ExplainedBy::Concept(Concept::InterestExpense),
            ExplainedBy::Concept(Concept::IncomeTaxExpense),
            ExplainedBy::Concept(Concept::DepreciationAndAmortization),
            ExplainedBy::Concept(Concept::OperatingIncome),
        ],
    },
    Expected {
        name: "operating_lease",
        explanation: "Under an operating lease, a company pays to use something that belongs to \
          someone else, such as a shop or a machine, and gives it back at the end. It does not \
          take on the risk of owning the thing. What it pays is taken off as a cost of running the \
          business, and the tool does not count what is still owed on the lease as debt.",
        source: "Damodaran's appendix on financial statements, which says that the owner \
          <transfers only the right to use the property>, that the one who uses it <does not \
          assume the risk of ownership> and that what is paid is <treated as an operating \
          expense>. Leaving what is still owed out of debt is how the tool counts it.",
        places: &[
            (APPENDIX, "printed page A2-9"),
            (APPENDIX, "printed page A2-9"),
            (APPENDIX, "printed page A2-9"),
        ],
        named: &[
            ExplainedBy::Term("debt"),
            ExplainedBy::Term("operating_expenses"),
        ],
    },
    Expected {
        name: "geometric_average",
        explanation: "The geometric average of growth is the one steady rate that, kept up every \
          year, takes the first amount to the last. A simple average of each year's growth can say \
          something else: in it, a rise and then a fall at the same rate cancel out, though the \
          amount ends up smaller than it began.",
        source: "Damodaran's book on corporate finance, which calls it <compounded> growth and \
          sets it against <simple averages>. It works out the like for an investment from <the \
          value of the investment at the start of the period> and <the value at the end>. The rise \
          and the fall that cancel out are the tool's own reading.",
        places: &[
            (CHAPTER_TWELVE, "printed page 13"),
            (CHAPTER_TWELVE, "printed page 13"),
            (CHAPTER_FOUR, "printed page 12"),
            (CHAPTER_FOUR, "printed page 12"),
        ],
        named: &[],
    },
    Expected {
        name: "beta",
        explanation: "A beta is a number for how risky one investment, such as a company's \
          shares, is beside the average one, judged only by how much it rises and falls along \
          with all the others taken together. The average investment has a beta of 1, a riskier \
          one has more, a safer one has less, and one with no risk at all has 0. To work out \
          what investors ask of that one investment, the risk premium is multiplied by its beta \
          and added to the riskless rate.",
        source: "Damodaran's chapter on the basics of risk, which judges an investment by what \
          it adds to all the risky ones taken together. It says that those that move more with \
          the rest <will tend to be riskier>, and that the riskier ones <will have betas that \
          exceed one>, the safer ones <betas that are lower than one> and the riskless one <a \
          beta of zero>. His table of financial ratios has the risk premium <multiplied by the \
          beta>.",
        places: &[
            (CHAPTER_THREE, "printed page 27"),
            (CHAPTER_THREE, "printed page 28"),
            (CHAPTER_THREE, "printed page 28"),
            (CHAPTER_THREE, "printed page 28"),
            (TABLE_READ_LAST, "row \"Equity Risk Premium (ERP)\""),
        ],
        named: &[
            ExplainedBy::Term("share"),
            ExplainedBy::Term("risk_premium"),
            ExplainedBy::Term("riskless_rate"),
        ],
    },
    Expected {
        name: "riskless_rate",
        explanation: "The riskless rate is what money earns in a year, as a rate, where there is \
          no doubt about what will be paid. It is usually taken from what a government pays to \
          borrow, if that government is trusted to pay all of it back. Since this much can be \
          had without taking a risk, investors ask for more than this before they take one.",
        source: "Damodaran's book on corporate finance, which calls it the risk-free rate too. \
          It is for an investment <where the actual return is always equal to the expected \
          return>. There can be <no default risk> in it, which he says generally means lending \
          to a government, though not to every one. What is asked of risky investments is then \
          <measured relative to the risk-free rate>. That it is for a year, and why investors \
          ask for more, are the tool's own reading.",
        places: &[
            (CHAPTER_THREE, "printed page 26"),
            (CHAPTER_FOUR, "printed page 2"),
            (CHAPTER_FOUR, "printed page 2"),
        ],
        named: &[ExplainedBy::Term("return")],
    },
    Expected {
        name: "risk_premium",
        explanation: "The risk premium is how much more than the riskless rate investors ask to \
          earn in a year before they put their money into something that carries a risk, such as \
          shares. It is the extra for taking a risk, and not the whole of what they ask. It is \
          one rate for risky investments taken together, and not for any one of them.",
        source: "Damodaran's chapter on the basics of risk, which has it as what is <demanded by \
          investors> for choosing risky investments <instead of investing in a riskless asset>, \
          and says that it is not of any one of them but of <risky assets as a class>. His table \
          of financial ratios has the one for shares as what is asked <over the riskfree rate>. \
          That it is for a year is the tool's own reading.",
        places: &[
            (CHAPTER_THREE, "printed page 29"),
            (CHAPTER_THREE, "printed page 29"),
            (CHAPTER_THREE, "printed page 29"),
            (TABLE_READ_LAST, "row \"Equity Risk Premium (ERP)\""),
        ],
        named: &[
            ExplainedBy::Term("riskless_rate"),
            ExplainedBy::Term("share"),
        ],
    },
    Expected {
        name: "inflation",
        explanation: "Inflation is prices in general going up over time, so that the same money \
          buys less later than it does today. It is usually given as a rate for a year. An \
          amount that grows at just that rate can buy as much each year as the year before, and \
          no more.",
        source: "Damodaran's appendix on the time value of money, which says that with inflation \
          the value of money <decreases over time>, and that the more of it there is, <the \
          greater the difference in value> between an amount today and the same amount later. \
          That this is prices going up, that it is given for a year, and what an amount that \
          grows as fast can buy, are the tool's own reading.",
        places: &[
            (APPENDIX_THREE, "printed page A3-3"),
            (APPENDIX_THREE, "printed page A3-3"),
        ],
        named: &[],
    },
    Expected {
        name: "compounding",
        explanation: "Growth compounds when each year's growth is worked out on the amount the \
          year before ended with, and not on the amount it all began with. So at one steady rate \
          above 0, more is added every year than the year before. A compound rate is the one \
          steady rate that takes the first amount to the last in this way.",
        source: "Damodaran's appendix on the time value of money, where what is earned in a year \
          is worked out <based on the balance at the beginning of the year>, and the effect of \
          it <increases with both> the rate and the time. His chapter on measuring risk works \
          out a compounded rate from <the value of the investment at the start of the period> \
          and its value at the end. He writes of money put to use. That the same holds of \
          anything that grows is the tool's own reading.",
        places: &[
            (APPENDIX_THREE, "printed page A3-6"),
            (APPENDIX_THREE, "printed page A3-5"),
            (CHAPTER_FOUR, "printed page 12"),
        ],
        named: &[],
    },
    Expected {
        name: "market_capitalisation",
        explanation: "Market capitalisation is what all of a company's common shares together \
          are worth at the price one of them sells for: that price, times the number of them \
          that shareholders hold. It goes up and down with the price, and can be far from the \
          company's book value, which comes from its accounts.",
        source: "Damodaran's table of financial ratios, which has it worked out by <multiplying \
          the number of shares outstanding by the share price> and calls it an estimate <of what \
          the common stock in a firm is worth>. That it can be far from book value is the tool's \
          own reading.",
        places: &[
            (TABLE_READ_LAST, "row \"Market Capitalization\""),
            (TABLE_READ_LAST, "row \"Market Capitalization\""),
        ],
        named: &[
            ExplainedBy::Term("common"),
            ExplainedBy::Term("shareholder"),
            ExplainedBy::Term("book_value"),
            ExplainedBy::Term("accounts"),
            ExplainedBy::Concept(Concept::SharesOutstanding),
            ExplainedBy::Term("share_price"),
        ],
    },
    Expected {
        name: "amortization",
        explanation: "Amortization is a cost that a company's accounts charge for things it owns \
          that cannot be touched, such as a patent it has bought. It spreads what was paid for a \
          thing over the years it is of use, as depreciation does for things that can be \
          touched, such as buildings and machines. No cash goes out when it is charged, since \
          the thing was bought before.",
        source: "Damodaran's table of financial ratios, which has <depreciation for tangible and \
          amortization for intangible> things. His appendix on financial statements counts \
          <patents and trademarks> among the intangible ones, and has what was paid <written off \
          over their useful life>. That no cash goes out when it is charged is the tool's own \
          reading.",
        places: &[
            (TABLE_READ_LAST, "row \"Depreciation and Amortization\""),
            (APPENDIX, "printed page A2-7"),
            (APPENDIX, "printed page A2-12"),
        ],
        named: &[
            ExplainedBy::Term("accounts"),
            ExplainedBy::Term("depreciation"),
        ],
    },
    Expected {
        name: "income_statement",
        explanation: "An income statement is the part of a company's accounts that sets out its \
          sales and its costs over a period, such as a year, and the profit or loss they leave. \
          The costs are taken off in steps: those of running the business come off first, which \
          gives operating income, and others, such as the cost of borrowed money, come off after \
          that.",
        source: "Damodaran's appendix on financial statements, which says that it has <the \
          revenues and expenses of the firm and the resulting income> of a period. It has the \
          costs of running the business <subtracted from revenues>, and then those of borrowing \
          <subtracted from operating earnings>. That what is left can be a loss is the tool's \
          own reading.",
        places: &[
            (APPENDIX, "printed page A2-2"),
            (APPENDIX, "printed page A2-12"),
            (APPENDIX, "printed page A2-12"),
        ],
        named: &[
            ExplainedBy::Term("accounts"),
            ExplainedBy::Concept(Concept::Revenue),
            ExplainedBy::Term("profit"),
            ExplainedBy::Term("loss"),
            ExplainedBy::Concept(Concept::OperatingIncome),
            ExplainedBy::Term("earnings"),
        ],
    },
    Expected {
        name: "operating_expenses",
        explanation: "Operating expenses are the costs of running a business, such as the pay \
          and the materials that go into what it sells. They are meant to be costs that help the \
          business only in the period they are charged to, but a company's accounts count some \
          that help it for longer too, such as research. The cost of borrowed money is not one \
          of them.",
        source: "Damodaran's appendix on financial statements, which says that they <at least in \
          theory provide benefits only for the current period> and gives <the cost of labor and \
          materials> as an example. It says that some <do not meet this test>, research among \
          them under the rules of the United States, and it counts the cost of borrowed money as \
          another kind.",
        places: &[
            (APPENDIX, "printed page A2-12"),
            (APPENDIX, "printed page A2-12"),
            (APPENDIX, "printed page A2-13"),
        ],
        named: &[ExplainedBy::Term("accounts")],
    },
    Expected {
        name: "options",
        explanation: "An option, as the tool uses the word, is a right to buy a company's own \
          shares from the company, at a price fixed beforehand. Companies often give options to \
          the people who run them or work for them. When options are used the number of shares \
          can go up, and each share is then a smaller part of the company.",
        source: "Damodaran's book on corporate finance, which has one kind of option as <the \
          right to buy the underlying asset at a fixed price>, whatever the thing is. It has \
          companies giving options on their own shares <to management> and <to their employees>, \
          and says that when these are used there is an <increase in the number of shares \
          outstanding>. Its other kind is a right to sell, which the tool's sentences do not \
          mean. That, and that each share is then a smaller part, are the tool's own reading.",
        places: &[
            (APPENDIX_FOUR, "printed page A4-1"),
            (APPENDIX, "printed page A2-11"),
            (CHAPTER_TWELVE, "printed page 52"),
            (APPENDIX, "printed page A2-11"),
        ],
        named: &[
            ExplainedBy::Term("share"),
            ExplainedBy::Concept(Concept::SharesOutstanding),
        ],
    },
    Expected {
        name: "gaap",
        explanation: "GAAP stands for generally accepted accounting principles, which are the \
          rules that a company's accounts are drawn up by in the United States. They say, for \
          example, that a sale counts when it is made and not when it is paid for, and that a \
          building is put down at what it cost, changed since for improvements and for age.",
        source: "Damodaran's appendix on financial statements, which has <Generally accepted \
          accounting principles (GAAPs) in the United States> ask for things such as buildings to \
          be put down at <historical cost>, so changed. Of companies that anyone can buy a part \
          of, it says that <Accounting principles require> a way of counting in which a sale \
          belongs to <the period in which the good is sold>. That they are the rules accounts are \
          drawn up by is the tool's own reading of what it says they ask for.",
        places: &[
            (APPENDIX, "printed page A2-5"),
            (APPENDIX, "printed page A2-5"),
            (APPENDIX, "printed page A2-12"),
            (APPENDIX, "printed page A2-11"),
        ],
        named: &[ExplainedBy::Term("accounts")],
    },
    Expected {
        name: "statement_of_cash_flows",
        explanation: "The statement of cash flows is the part of a company's accounts that shows \
          the cash that came in and the cash that went out over a period, such as a year. It keeps \
          apart the cash from running the business, which is the operating cash flow, the cash \
          from buying and selling things such as buildings and other companies, and the cash \
          put in by owners and by those who lend to it, or paid back to them. Added together, \
          these say why the company ended the period with more cash, or less, than it began with.",
        source: "Damodaran's appendix on financial statements, which says that it gives the \
          <sources and uses of cash> from <operating, investing, and financing activities> and \
          explains <why the cash balance changed during the period>. That the first of these is \
          what the tool calls operating cash flow is its own reading.",
        places: &[
            (APPENDIX, "printed page A2-3"),
            (APPENDIX, "printed page A2-3"),
            (APPENDIX, "printed page A2-4"),
        ],
        named: &[
            ExplainedBy::Term("accounts"),
            ExplainedBy::Concept(Concept::OperatingCashFlow),
        ],
    },
    Expected {
        name: "cash_flow",
        explanation: "Cash flow is the cash that comes into a business over a period, less the \
          cash that goes out, so it is above zero when more came in and below zero when more went \
          out. It is not the same as profit, which counts a sale when it is made and not when it \
          is paid for. Operating cash flow takes in only the cash from running the business, and \
          free cash flow is that cash less what the company spends on property, equipment and \
          software.",
        source: "Damodaran's appendix on the time value of money, which says that <positive cash \
          flows are called cash inflows and negative cash flows are called cash outflows>. His \
          appendix on financial statements adds up <the cash flows during a period> to find how \
          much more or less cash there is at its end. How it differs from profit, from operating \
          cash flow and from free cash flow is the tool's own reading, and is what its entries for \
          those say.",
        places: &[
            (APPENDIX_THREE, "printed page A3-2"),
            (APPENDIX, "printed page A2-4"),
        ],
        named: &[
            ExplainedBy::Term("profit"),
            ExplainedBy::Concept(Concept::OperatingCashFlow),
            ExplainedBy::Term("free_cash_flow"),
        ],
    },
    Expected {
        name: "return",
        explanation: "A return is what money put into something earns, measured against how much \
          was put in. It can be what a company makes on the money in its business, what a \
          shareholder gets from dividends and from a rise in the price of the shares, or what \
          someone is paid for lending. It is below zero when money is lost.",
        source: "Damodaran's table of financial ratios, which counts both a rise in the price and \
          <dividends or cash flow generated by an investment>, set against what was put in <at the \
          start of the period>, and has one fall below zero when money is lost. His appendix on \
          financial statements writes of <the returns being made> on what a company has put its \
          money into. That what is paid for lending is one too is the tool's own reading.",
        places: &[
            (TABLE_READ_LAST, "row \"Annual Returns\""),
            (TABLE_READ_LAST, "row \"Annual Returns\""),
            (APPENDIX, "printed page A2-1"),
        ],
        named: &[
            ExplainedBy::Term("shareholder"),
            ExplainedBy::Term("dividend"),
            ExplainedBy::Term("share"),
            ExplainedBy::Term("cash_flow"),
        ],
    },
    Expected {
        name: "convertibles",
        explanation: "Convertibles are a company's debt, or its preferred stock, of a kind that \
          whoever holds it can choose to swap for a set number of the company's ordinary shares. \
          Once it is swapped there are more shares, and each of them is a smaller part of the \
          company. An option is different: whoever uses one pays for the shares then, while the \
          money for a convertible was handed over at the start.",
        source: "Damodaran's book on corporate finance, which says that the kind that is debt can \
          be <converted into a predetermined number of shares, at the discretion of the \
          bondholder>, and is <treated as debt until conversion>. It writes of <a \
          convertible preferred stock> too. That this is swapped in the same way, that each share is then a \
          smaller part, and how the two differ from an option, are the tool's own reading.",
        places: &[
            (CHAPTER_SEVEN, "printed page 12"),
            (APPENDIX, "printed page A2-11"),
            (CHAPTER_SEVEN, "printed page 83"),
        ],
        named: &[
            ExplainedBy::Term("debt"),
            ExplainedBy::Concept(Concept::PreferredEquity),
            ExplainedBy::Term("share"),
            ExplainedBy::Term("options"),
        ],
    },
    Expected {
        name: "estimate_of_value",
        explanation: "An estimate of value is what a company, or one of its shares, is worked out \
          to be worth, which need not be the price it sells for. The tool makes one from the cash \
          a company's business brings in and another from its dividends, and in both, money that \
          comes later is discounted, so that it counts for less. Each rests on what is supposed \
          about years still to come, so it can turn out to be far off.",
        source: "Damodaran's chapter on valuing companies, which says that <we estimate the value \
          of any asset by discounting the expected cash flows on that asset>, and has one way to \
          value a company's shares from <the present value of expected future dividends>. That the \
          price can be another, and that an estimate can turn out to be far off, are the tool's \
          own reading.",
        places: &[
            (CHAPTER_TWELVE, "printed page 1"),
            (CHAPTER_TWELVE, "printed page 3"),
        ],
        named: &[
            ExplainedBy::Term("share"),
            ExplainedBy::Term("dividend"),
            ExplainedBy::Term("discounted"),
            ExplainedBy::Term("cash_flow"),
        ],
    },
    Expected {
        name: "report",
        explanation: "A report, as the tool uses the word, is a document that gives a company's \
          accounts to the Securities and Exchange Commission of the United States, for a year, for \
          a quarter, or for the time in between when the company changes the day its year ends on. \
          A corrected copy of one is a report too. A later report can give the amounts of an \
          earlier period again, and some of them may have changed.",
        source: "The tool's own record of which of the documents a company sends to the Commission \
          may give its figures. Besides the yearly ones it has <quarterly reports, transition \
          reports> and <corrections of those>, and it says that <next year's report still corrects \
          last year's figure>. What time the report of a company that changes its year is for is \
          the tool's own reading.",
        places: &[
            (RECORD, "\"In plain words\""),
            (RECORD, "\"In plain words\""),
            (RECORD, "\"In plain words\""),
        ],
        named: &[ExplainedBy::Term("accounts"), ExplainedBy::Term("quarter")],
    },
];

/// `words`, which are written and hold no place.
fn read(words: &Words, of: &str) -> String {
    let Words::Written(runs) = words else {
        panic!("{of} is not yet written");
    };
    runs.iter()
        .map(|run| match run {
            Run::Said(text) | Run::Term { words: text, .. } => text.to_string(),
            Run::Quoted { words, .. } => format!("<{words}>"),
            Run::Place(place) => panic!("{of} holds {place:?}"),
        })
        .collect()
}

fn cited(words: &Words) -> Vec<&str> {
    let runs = match words {
        Words::NotYetWritten => &[][..],
        Words::Written(runs) => runs,
    };
    runs.iter()
        .filter_map(|run| match run {
            Run::Quoted { cited, .. } => Some(&**cited),
            Run::Said(_) | Run::Term { .. } | Run::Place(_) => None,
        })
        .collect()
}

fn entry<'a>(terms: &'a [TermSaid], name: &str) -> &'a TermSaid {
    terms
        .iter()
        .find(|term| term.name == name)
        .unwrap_or_else(|| panic!("no term is named {name}"))
}

#[test]
fn each_term_is_explained_in_these_words_from_this_source_and_leads_to_these_entries() {
    let terms = catalogue().terms;
    for expected in EXPECTED {
        let name = expected.name;
        let held = entry(&terms, name);
        assert_eq!(read(&held.explanation, name), expected.explanation);
        assert_eq!(read(&held.source, name), expected.source);
        assert_eq!(held.terms_named, expected.named, "{name}");

        let cited = cited(&held.source);
        assert_eq!(cited.len(), expected.places.len(), "{name}");
        for (cited, place) in cited.iter().zip(expected.places) {
            let ((whose, copy), place) = place;
            assert!(cited.starts_with(whose), "{name}: {cited}");
            assert!(cited.contains(copy), "{name}: {cited}");
            assert!(cited.ends_with(place), "{name}: {cited}");
        }
    }
}

#[test]
fn a_term_has_an_explanation_and_a_source_or_neither() {
    for term in catalogue().terms {
        assert_eq!(
            term.explanation == Words::NotYetWritten,
            term.source == Words::NotYetWritten,
            "{} has one of the two and not the other",
            term.name
        );
    }
}

/// The passage is quoted by the metrics that read free cash flow, and its
/// citation is stated in two places.
#[test]
fn free_cash_flow_rests_on_the_passage_the_metrics_that_read_it_quote() {
    let catalogue = catalogue();
    let quoted = |words: &Words| -> Vec<(String, String)> {
        let Words::Written(runs) = words else {
            panic!("the source is written");
        };
        runs.iter()
            .filter_map(|run| match run {
                Run::Quoted { words, cited, .. } => Some((words.to_string(), cited.to_string())),
                Run::Said(_) | Run::Term { .. } | Run::Place(_) => None,
            })
            .collect()
    };
    let held = quoted(&entry(&catalogue.terms, "free_cash_flow").source);
    assert!(!held.is_empty());
    for name in [
        "dividend_payout_on_free_cash_flow",
        "price_to_free_cash_flow",
        "discounted_cash_flow_value_per_share",
    ] {
        let metric = catalogue
            .metrics
            .iter()
            .find(|metric| metric.name == name)
            .expect("the metric is in the catalogue");
        let passages = quoted(&metric.source);
        for (words, cited) in &held {
            assert!(
                passages
                    .iter()
                    .any(|(whole, at)| whole.contains(words) && at == cited),
                "{name} does not quote {words:?} from {cited:?}"
            );
        }
    }
}
