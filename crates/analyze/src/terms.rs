//! The terms of the trade a reader is shown: one entry for each, and which
//! entry explains each. A term is explained once, here, and a part that uses
//! it names it. Why is
//! `docs/adr/where-a-term-of-the-trade-is-explained-once.md`'s.
//!
//! A term that is the name of one concept, one metric or one setting has no
//! entry here. It is led to that thing's own, so that nothing is explained
//! twice.
//!
//! The writer of a sentence names the term. Nothing here searches a sentence
//! for a reader: the forms a term is written in are read by a test alone,
//! which holds that a part that uses one names it.

use vfi_contracts::canonical_concepts::Concept;

use crate::catalogue;
use crate::words::{Fault, HELD, Part, named_in, plain};

/// The entry of the catalogue that explains a term.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExplainedBy {
    /// The entry of the term's own, by its name.
    Term(&'static str),
    /// The concept's entry.
    Concept(Concept),
    /// The metric's entry, by the name the hand-over carries the metric by.
    Metric(&'static str),
    /// The setting's entry, by the name a result records the setting by.
    Setting(&'static str),
}

/// Where a term is explained.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Explained {
    /// In an entry of its own.
    Here(Explanation),
    /// In the entry of the one thing it is the name of.
    There(ExplainedBy),
}

/// What an entry for a term holds beside the term itself.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Explanation {
    /// The name the hand-over carries the entry by.
    name: &'static str,
    explanation: Part,
    /// Where the explanation came from.
    source: Part,
}

/// What is stated of a term.
struct Defined {
    /// The forms the term is written in. The first is the term as a person
    /// reads it.
    forms: &'static [&'static str],
    explained: Explained,
    /// Where a form stands in another sense than the term's.
    #[cfg(test)]
    excused: &'static [Excused],
}

/// A part that holds a form of a term in another sense, and so does not name
/// the term.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Excused {
    form: &'static str,
    /// The entry and the part, as the walk of every part names them.
    of: &'static str,
    part: &'static str,
    reason: &'static str,
}

/// An entry whose explanation is not yet written.
const fn unexplained(name: &'static str) -> Explained {
    Explained::Here(Explanation {
        name,
        explanation: Part::NotYetWritten,
        source: Part::NotYetWritten,
    })
}

const fn concept(concept: Concept) -> Explained {
    Explained::There(ExplainedBy::Concept(concept))
}

const fn metric(name: &'static str) -> Explained {
    Explained::There(ExplainedBy::Metric(name))
}

const fn setting(name: &'static str) -> Explained {
    Explained::There(ExplainedBy::Setting(name))
}

/// Declares [`Term`] and, from the same rows, every term there is and what is
/// stated of each, so that a term with nothing stated of it does not build.
macro_rules! terms {
    ($(
        $term:ident: $explained:expr, [$($form:literal),+ $(,)?]
        $(, excused [$($excused:expr),+ $(,)?])?;
    )+) => {
        /// A term of the trade the owner picked.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(crate) enum Term {
            $( $term, )+
        }

        impl Term {
            /// Every term, each once.
            const ALL: &[Term] = &[$( Term::$term, )+];

            fn defined(self) -> Defined {
                match self {
                    $( Term::$term => Defined {
                        forms: &[$( $form, )+],
                        explained: $explained,
                        #[cfg(test)]
                        excused: &[$( $( $excused, )+ )?],
                    }, )+
                }
            }
        }
    };
}

terms! {
    // The accounts.
    AnnualReport: unexplained("annual_report"), ["annual report", "annual reports"];
    Accounts: unexplained("accounts"), ["accounts"];
    Filing: unexplained("filing"), ["filing", "filings", "filed"];
    BalanceSheet: unexplained("balance_sheet"), ["balance sheet", "balance sheets"];
    CurrentAssets: concept(Concept::CurrentAssets), ["current assets"];
    CurrentLiabilities: concept(Concept::CurrentLiabilities), ["current liabilities"];
    CurrentSubtotals: unexplained("current_subtotals"), ["current subtotals"];
    WorkingCapital: unexplained("working_capital"), ["working capital"];
    Inventory: concept(Concept::Inventory), ["inventory", "seasonal inventory"];
    Receivables: unexplained("receivables"), ["receivables"];
    AtBook: unexplained("at_book"), ["at book"];
    LongTermDebt: concept(Concept::LongTermDebt), ["long-term debt"];
    Debt: unexplained("debt"), ["debt", "debts"];
    DebtToEquity: metric("debt_to_equity"), ["debt-to-equity", "debt to equity"];
    Lender: unexplained("lender"), ["lender", "lenders"];
    PreferredStock: concept(Concept::PreferredEquity), ["preferred stock", "preferred equity"];
    Plant: unexplained("plant"), ["plant"];
    Revenue: concept(Concept::Revenue), ["revenue", "revenues"];
    Margin: unexplained("margin"), ["margin", "margins"];
    Profit: unexplained("profit"), ["profit", "profits"];
    Loss: unexplained("loss"), ["loss", "losses", "losing money"];
    Earnings: unexplained("earnings"), ["earnings"];
    EarningsPerShare: unexplained("earnings_per_share"), ["earnings per share"];
    Diluted: unexplained("diluted"), ["diluted"];
    ContinuingOperations: unexplained("continuing_operations"), ["continuing operations"];
    DiscontinuedBusiness: unexplained("discontinued_business"),
        ["discontinued business", "businesses discontinued"];
    OneTimeGain: unexplained("one_time_gain"),
        ["one-time gain", "one-off sale", "one-off sale or loss", "one-off loss"];
    Restated: unexplained("restated"), ["restated"];
    AsReported: unexplained("as_reported"), ["as reported"];
    FreeCashFlow: unexplained("free_cash_flow"), ["free cash flow", "free cash flows"];
    Liquidity: unexplained("liquidity"), ["liquidity"];
    Capital: unexplained("capital"), ["capital"];
    CapitalExpenditure: concept(Concept::CapitalExpenditure),
        ["capital expenditure", "capital expenditures"];

    // Dividends.
    Dividend: unexplained("dividend"), ["dividend", "dividends"];
    DividendPerShare: unexplained("dividend_per_share"),
        ["dividend per share", "dividends per share"];
    Declared: unexplained("declared"), ["declared"];
    Board: unexplained("board"), ["the board", "board", "boards"];
    SpecialDividend: unexplained("special_dividend"), ["special dividend", "special dividends"];
    Raise: unexplained("raise"), ["raise", "raises", "raised"],
        excused [
            Excused {
                form: "raises",
                of: "metric earnings_per_share_increase_years",
                part: "misleads",
                reason: "said of earnings per share, which buying back shares makes higher",
            },
            Excused {
                form: "raises",
                of: "metric graham_earnings_buying_point",
                part: "misleads",
                reason: "said of the buying point, which a gain or a peak year makes higher",
            },
        ];
    SkippedRaise: unexplained("skipped_raise"), ["skipped raise", "skipped raises"];
    Cut: unexplained("cut"), ["cut", "cuts"];
    DividendDecision: unexplained("dividend_decision"),
        ["dividend decision", "dividend decisions"];
    ConsecutivePayingYears: unexplained("consecutive_paying_years"),
        ["consecutive paying years"];
    Payout: unexplained("payout"), ["payout", "payouts"];
    Coverage: unexplained("coverage"), ["coverage"];
    DividendGrowthRate: metric("dividend_growth_rate"), ["dividend growth rate", "growth rate"];
    DividendStreak: metric("dividend_streak"), ["dividend streak"];
    BaseDividend: unexplained("base_dividend"), ["base dividend", "the base"];
    DividendYield: metric("dividend_yield_per_share"),
        ["dividend yield", "dividend yields", "current yield", "yield", "yields"];
    RelativeDividendYield: metric("relative_dividend_yield_per_share"),
        ["relative dividend yield"];

    // Shares, prices and bonds.
    Share: unexplained("share"), ["share", "shares", "per share"],
        excused [Excused {
            form: "share",
            of: "share",
            part: "plain_name",
            reason: "a part of the other companies, and not of a company's stock",
        }];
    SharePrice: unexplained("share_price"), ["share price", "share prices", "price per share"];
    Stock: unexplained("stock"), ["stock", "stocks"];
    BuyingBackShares: unexplained("buying_back_shares"),
        ["buying back shares", "repurchase", "repurchases"];
    Split: unexplained("split"),
        ["split", "splits", "forward split", "forward splits", "reverse split", "reverse splits"],
        excused [Excused {
            form: "split",
            of: "share",
            part: "measures",
            reason: "said of a tie, which is shared evenly between the companies in it",
        }];
    SplitExposure: unexplained("split_exposure"), ["split exposure"];
    PriceToEarnings: metric("price_to_earnings_per_share"),
        ["price/earnings ratio", "price/earnings multiple"];
    Multiple: unexplained("multiple"), ["multiple", "multiples", "multiplier"];
    BondYield: unexplained("bond_yield"), ["bond yield", "bond yields", "yield", "yields"];
    Bond: unexplained("bond"), ["bond", "bonds", "corporate bond", "corporate bonds"];
    Aaa: unexplained("aaa"), ["AAA"];
    InterestRate: unexplained("interest_rate"), ["interest rate", "interest rates"];
    Equity: unexplained("equity"), ["equity"];
    Undervaluation: unexplained("undervaluation"), ["undervaluation"];

    // Valuation and rates.
    DiscountedCashFlow: unexplained("discounted_cash_flow"), ["discounted cash flow"];
    Flow: unexplained("flow"),
        ["flow", "flows", "base flow", "flow to equity", "flow to the firm"];
    Discounted: unexplained("discounted"), ["discounted", "discounts"];
    DiscountRate: setting("discounted_cash_flow_discount_rate"),
        ["discount rate", "discount rates"];
    RequiredReturn: setting("dividend_discount_required_return"),
        ["required return", "return required"];
    TerminalValue: unexplained("terminal_value"), ["terminal value"];
    TerminalGrowthRate: setting("discounted_cash_flow_terminal_growth_rate"),
        ["terminal growth rate", "terminal rate"];
    Perpetuity: unexplained("perpetuity"), ["perpetuity"];
    Forecast: unexplained("forecast"), ["forecast", "forecasts"];
    ExcessGrowth: unexplained("excess_growth"), ["excess growth"];
    CostOfCapital: unexplained("cost_of_capital"), ["cost of capital"];
    CostOfEquity: unexplained("cost_of_equity"), ["cost of equity"];
    Beta: unexplained("beta"), ["beta", "betas"];
    RisklessRate: unexplained("riskless_rate"), ["riskless rate"];
    RiskPremium: unexplained("risk_premium"), ["risk premium"];
    Nominal: unexplained("nominal"), ["nominal"];
    Real: unexplained("real"), ["real"],
        excused [Excused {
            form: "real",
            of: "condition negative_working_capital",
            part: "account",
            reason: "a ratio that means what it says, and no rate with inflation taken off",
        }];
    Inflation: unexplained("inflation"), ["inflation", "expected inflation"];
    PurchasingPower: unexplained("purchasing_power"), ["purchasing power"];
    Compounding: unexplained("compounding"), ["compounds", "compound rate"];
    Mean: unexplained("mean"), ["the mean"];
    DividendDiscount: unexplained("dividend_discount"),
        ["dividend discount", "dividend discount model"];
    Valuation: unexplained("valuation"), ["valuation", "valued"];
    Market: unexplained("market"), ["the market", "market"];
    FinancialFirm: unexplained("financial_firm"),
        [
            "financial firm",
            "financial firms",
            "non-financial firm",
            "non-financial firms",
            "financial service companies",
            "financials",
        ];
    BusinessCycle: unexplained("business_cycle"), ["business cycle"];
    Downturn: unexplained("downturn"), ["downturn", "downturns"];
    MarketCycle: unexplained("market_cycle"), ["market cycle", "market cycles"];
    UndervalueArea: unexplained("undervalue_area"), ["Undervalue area"];
    ConsumptionPriceIndex: unexplained("consumption_price_index"),
        ["price index for personal consumption expenditures"];
    FederalReserveMandates: unexplained("federal_reserve_mandates"),
        ["maximum employment and price stability mandates"];

    // Periods and filings.
    FiscalYear: unexplained("fiscal_year"), ["fiscal year", "fiscal years"];
    CalendarYear: unexplained("calendar_year"), ["calendar year", "calendar years"];
    Quarter: unexplained("quarter"), ["quarter", "quarters"];
    PeriodEnd: unexplained("period_end"), ["period end", "period ends", "period's end"];
    YearEnd: unexplained("year_end"), ["year-end", "year's end"];
    Filer: unexplained("filer"), ["filer", "filers"];
    StructuredHistory: unexplained("structured_history"), ["structured history"];
    Xbrl: unexplained("xbrl"), ["XBRL"];
    PhaseIn: unexplained("phase_in"), ["phase-in"];

    // Kinds of company and of business.
    Utility: unexplained("utility"), ["utility", "utilities"];
    Bank: unexplained("bank"), ["bank", "banks"];
    InvestmentBank: unexplained("investment_bank"), ["investment bank", "investment banks"];
    Insurer: unexplained("insurer"),
        ["insurer", "insurers", "insurance company", "insurance companies"];
    InvestmentCompany: unexplained("investment_company"),
        ["investment company", "investment companies"];
    Reit: unexplained("reit"), ["REIT", "REITs"];
    Cyclical: unexplained("cyclical"), ["cyclical"];
    MatureBusiness: unexplained("mature_business"), ["mature business", "mature businesses"];
    Industry: unexplained("industry"), ["industry", "industries"];
    BlueChip: unexplained("blue_chip"), ["Blue Chip", "Blue Chips"];

    // A ranking, and counting.
    Screen: unexplained("screen"), ["screen", "screens"];
    Weight: unexplained("weight"), ["weight", "weights", "weighted"];
    StandardizedScore: unexplained("standardized_score"), ["z-score", "z-scores"];
    Standardize: unexplained("standardize"), ["standardize", "standardized"];
    AccountingVariable: unexplained("accounting_variable"),
        ["accounting variable", "accounting variables", "variable", "variables"];

    // The tool's own turns of phrase.
    YearComputedAt: unexplained("year_computed_at"),
        ["the year computed at", "year computed at", "computed at"];
    YearStatedAt: unexplained("year_stated_at"),
        ["the year stated at", "year stated at"];
    MeasuredRatherThanAbsent: unexplained("measured_rather_than_absent"),
        ["measured rather than absent"];
    AbsentFigure: unexplained("absent_figure"),
        ["makes the figure absent", "figure absent", "makes more filers absent"];
    FractionOfOne: unexplained("fraction_of_one"), ["a fraction of one", "fraction of one"];

    // What stands in a form in words alone.
    GrossProfit: concept(Concept::GrossProfit), ["gross profit"];
    OperatingIncome: concept(Concept::OperatingIncome), ["operating income"];
    NetIncome: concept(Concept::NetIncome), ["net income"];
    InterestExpense: concept(Concept::InterestExpense), ["interest expense", "interest"];
    IncomeTaxExpense: concept(Concept::IncomeTaxExpense),
        ["income tax expense", "tax", "taxes"];
    PretaxIncome: concept(Concept::PretaxIncome), ["pretax income", "profit before tax"];
    EffectiveTaxRate: unexplained("effective_tax_rate"), ["effective tax rate"];
    Shareholder: unexplained("shareholder"), ["shareholder", "shareholders"];
    ShareholdersEquity: concept(Concept::ShareholdersEquity), ["shareholders' equity"];
    Common: unexplained("common"),
        ["common", "common share", "common shares", "common stock", "common equity"];
    IncomeAvailableToCommon: unexplained("income_available_to_common"),
        ["income available to common"];
    PreferredClaim: unexplained("preferred_claim"), ["preferred claim"];
    PreferredDividends: concept(Concept::PreferredDividends), ["preferred dividends"];
    TotalLiabilities: concept(Concept::TotalLiabilities),
        ["total liabilities", "liabilities", "liability"];
    TotalAssets: concept(Concept::TotalAssets), ["total assets"];
    CashAndEquivalents: concept(Concept::CashAndEquivalents),
        ["cash and equivalents", "cash and cash equivalents"];
    ShortTermDebt: concept(Concept::ShortTermDebt), ["short-term debt", "short-term"];
    ShortTermInvestments: concept(Concept::ShortTermInvestments), ["short-term investments"];
    DividendsPaid: concept(Concept::DividendsPaid), ["dividends paid"];
    OperatingCashFlow: concept(Concept::OperatingCashFlow),
        ["operating cash flow", "cash flow from operations", "cash from operations"];
    CapitalEmployed: unexplained("capital_employed"), ["capital employed"];
    InvestedCapital: unexplained("invested_capital"), ["invested capital", "invested"];
    Netted: unexplained("netted"), ["netted"];
    NetDebt: unexplained("net_debt"), ["net debt"];
    NonControllingInterests: unexplained("non_controlling_interests"),
        ["non-controlling interests"];
    EquityValue: unexplained("equity_value"), ["equity value"];
    DilutedShares: concept(Concept::DilutedSharesWeightedAverage),
        [
            "weighted average diluted shares",
            "diluted share",
            "diluted shares",
            "diluted weighted average share count",
        ];
    WeightedAverage: unexplained("weighted_average"), ["weighted average", "weighted over the year"];
    UnadjustedClose: unexplained("unadjusted_close"), ["unadjusted close"];
    ValuationDate: unexplained("valuation_date"), ["valuation date"];
    TradingDay: unexplained("trading_day"), ["trading day", "trading days"];
    MarketCapitalisation: unexplained("market_capitalisation"), ["market capitalisation"];
    SharesOutstanding: concept(Concept::SharesOutstanding),
        ["shares outstanding", "common shares outstanding"];
    EnterpriseValue: unexplained("enterprise_value"), ["enterprise value"];
    DepreciationAndAmortisation: concept(Concept::DepreciationAndAmortization),
        ["depreciation and amortization", "depreciation and amortisation"];
    EarningsBeforeInterestAndTax: unexplained("earnings_before_interest_and_tax"),
        ["earnings before interest and tax", "earnings before interest and taxes"];
    RetainedEarnings: concept(Concept::RetainedEarnings), ["retained earnings"];
    Regular: unexplained("regular"), ["regular"];
    Retention: metric("retention_per_share"), ["retention rate", "retention"];
    Return: unexplained("return"), ["return", "returns"];
    Signal: unexplained("signal"), ["signal", "signals"];
    ScaledBy: unexplained("scaled_by"), ["scaled by"];
    Issue: unexplained("issue"), ["issue", "issued", "issues"];
    CurrentPortion: unexplained("current_portion"), ["current portion"];
    DiscriminantFunction: unexplained("discriminant_function"), ["discriminant function"];
    AltmanZScore: metric("altman_z_score"), ["Altman's Z-score", "Z-score"];
    Distress: unexplained("distress"), ["distress"];
    Instant: unexplained("instant"), ["instant", "instants"];
    Duration: unexplained("duration"), ["duration", "stated over a year"];
}

impl Term {
    /// The entry that explains the term.
    pub(crate) fn explained_by(self) -> ExplainedBy {
        match self.defined().explained {
            Explained::Here(entry) => ExplainedBy::Term(entry.name),
            Explained::There(entry) => entry,
        }
    }
}

/// Every entry for a term, as the catalogue states it. A term led to another
/// thing's entry has none here.
pub(crate) fn catalogued() -> Vec<catalogue::TermSaid> {
    Term::ALL
        .iter()
        .map(|term| term.defined())
        .filter_map(|defined| match defined.explained {
            Explained::Here(entry) => Some(said(defined.forms, &entry).expect(HELD)),
            Explained::There(_) => None,
        })
        .collect()
}

fn said(forms: &[&'static str], entry: &Explanation) -> Result<catalogue::TermSaid, Fault> {
    let explanation = plain(entry.explanation)?;
    let source = plain(entry.source)?;
    Ok(catalogue::TermSaid {
        name: entry.name,
        term: forms.first().ok_or(Fault::Empty)?,
        terms_named: named_in([&explanation, &source]),
        explanation,
        source,
    })
}

/// The parts written before terms had entries, by entry and by the names of
/// its parts. Each is excused for one reason: it has not had its pass yet, in
/// which the terms it uses are named. That pass is the record's task 3, and a
/// part that has had it leaves this list. No part written since joins it.
#[cfg(test)]
const NOT_YET_PASSED: &[(&str, &str)] = &[
    (
        "metric gross_margin",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric operating_margin",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric net_margin",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric interest_coverage",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric debt_to_equity",
        "measures low misleads source meaning",
    ),
    (
        "metric liabilities_to_assets",
        "plain_name measures misleads source meaning",
    ),
    ("metric current_ratio", "misleads source meaning"),
    (
        "metric dividend_payout_on_earnings",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric dividend_payout_on_free_cash_flow",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric dividend_coverage",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric dividend_payout_per_share",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric dividend_coverage_per_share",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric return_on_assets",
        "plain_name measures high low misleads source meaning",
    ),
    ("metric asset_turnover", "high misleads source meaning"),
    (
        "metric return_on_equity",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric return_on_common_equity",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric return_on_capital_employed",
        "plain_name measures high low misleads meaning",
    ),
    (
        "metric return_on_invested_capital",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric retention_per_share",
        "measures high misleads source meaning",
    ),
    (
        "metric sustainable_growth_on_common_equity",
        "plain_name measures low misleads source meaning",
    ),
    (
        "metric dividend_streak",
        "measures high low misleads source meaning",
    ),
    (
        "metric discounted_cash_flow_value_per_share",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric discounted_cash_flow_margin_of_safety",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric dividend_growth_rate",
        "measures high low misleads source meaning",
    ),
    (
        "metric dividend_discount_value_per_share",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric dividend_discount_margin_of_safety",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric price_to_earnings_per_share",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric price_to_common_book",
        "measures high low misleads source meaning",
    ),
    (
        "metric price_to_sales",
        "measures high low misleads source meaning",
    ),
    (
        "metric price_to_free_cash_flow",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric dividend_yield_per_share",
        "measures high low misleads source meaning",
    ),
    (
        "metric enterprise_value_to_ebit",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric enterprise_value_to_ebitda",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric relative_dividend_yield_per_share",
        "measures high low misleads source meaning",
    ),
    (
        "metric piotroski_f_roa",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric piotroski_f_cfo",
        "plain_name high misleads source meaning",
    ),
    (
        "metric piotroski_f_accrual",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric piotroski_f_delta_roa",
        "plain_name measures high misleads source meaning",
    ),
    (
        "metric piotroski_f_delta_margin",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric piotroski_f_delta_turn",
        "plain_name measures misleads source meaning",
    ),
    (
        "metric piotroski_eq_offer",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric piotroski_f_delta_lever",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric piotroski_f_delta_liquid",
        "plain_name high misleads meaning",
    ),
    (
        "metric piotroski_f_score",
        "measures high low misleads source meaning",
    ),
    (
        "metric altman_working_capital_to_total_assets",
        "plain_name measures misleads source meaning",
    ),
    (
        "metric altman_retained_earnings_to_total_assets",
        "plain_name measures misleads source meaning",
    ),
    (
        "metric altman_ebit_to_total_assets",
        "plain_name measures misleads source meaning",
    ),
    (
        "metric altman_market_value_of_equity_to_total_liabilities",
        "plain_name measures misleads source meaning",
    ),
    (
        "metric altman_z_score",
        "measures high low misleads source meaning",
    ),
    (
        "metric dividend_per_share_increase_years",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric earnings_per_share_increase_years",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric graham_earnings_buying_point",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric price_to_graham_earnings_buying_point",
        "plain_name measures high misleads source meaning",
    ),
    (
        "metric graham_working_capital_buying_point",
        "plain_name measures high low misleads source meaning",
    ),
    (
        "metric price_to_graham_working_capital_buying_point",
        "plain_name measures high misleads source meaning",
    ),
    ("setting dividend_streak_years", "plain_name meaning reason"),
    (
        "setting discounted_cash_flow_discount_rate",
        "plain_name meaning unit reason source",
    ),
    (
        "setting discounted_cash_flow_growth_rate",
        "plain_name meaning unit reason",
    ),
    (
        "setting discounted_cash_flow_years",
        "plain_name meaning reason",
    ),
    (
        "setting discounted_cash_flow_terminal_growth_rate",
        "plain_name meaning unit reason source",
    ),
    ("setting dividend_growth_years", "plain_name meaning reason"),
    (
        "setting dividend_discount_required_return",
        "plain_name meaning unit reason source",
    ),
    (
        "setting dividend_discount_growth_rate",
        "plain_name meaning unit reason source",
    ),
    (
        "setting dividend_discount_base_years",
        "plain_name meaning reason",
    ),
    (
        "setting relative_dividend_yield_years",
        "plain_name meaning reason",
    ),
    (
        "setting graham_aaa_bond_yield",
        "plain_name meaning unit reason",
    ),
    ("unit FractionOfOne", "said"),
    ("unit Multiple", "said"),
    ("unit CurrencyPerShare", "said"),
    ("unit Signals", "said"),
    ("concept net_income", "plain_name"),
    ("concept earnings_per_share_diluted", "plain_name"),
    ("concept dividends_declared_per_share", "plain_name"),
    ("concept short_term_debt", "plain_name"),
    (
        "condition discount_rate_not_above_terminal_growth",
        "said account",
    ),
    ("condition negative_average_shareholders_equity", "account"),
    ("condition negative_capital_employed", "account"),
    ("condition negative_common_equity", "said account"),
    (
        "condition negative_dividends_declared_per_share",
        "said account",
    ),
    (
        "condition negative_earnings_per_share_diluted",
        "said account",
    ),
    ("condition negative_ebitda", "said account"),
    ("condition negative_free_cash_flow", "said account"),
    ("condition negative_invested_capital", "said account"),
    ("condition negative_operating_income", "said account"),
    ("condition negative_revenue", "account"),
    ("condition negative_total_assets", "said account"),
    ("condition negative_total_liabilities", "said account"),
    ("condition negative_working_capital", "said account"),
    ("condition non_positive_close", "said account"),
    ("condition non_positive_diluted_shares", "said account"),
    ("condition non_positive_enterprise_value", "said account"),
    ("condition non_positive_free_cash_flow", "said account"),
    ("condition non_positive_pretax_income", "said account"),
    ("condition non_positive_shares_outstanding", "said account"),
    ("condition non_positive_value_per_share", "said account"),
    (
        "condition required_return_not_above_growth_rate",
        "said account",
    ),
    ("condition tax_rate_outside_zero_to_one", "said account"),
    ("condition zero_average_shareholders_equity", "account"),
    ("condition zero_average_total_assets", "said account"),
    (
        "condition zero_base_year_dividends_declared_per_share",
        "said account",
    ),
    ("condition zero_capital_employed", "account"),
    ("condition zero_common_equity", "said account"),
    ("condition zero_current_liabilities", "said account"),
    (
        "condition zero_dividends_declared_per_share",
        "said account",
    ),
    ("condition zero_dividends_paid", "said account"),
    ("condition zero_earnings_per_share_diluted", "said account"),
    ("condition zero_ebitda", "said account"),
    ("condition zero_free_cash_flow", "said account"),
    ("condition zero_interest_expense", "said account"),
    ("condition zero_invested_capital", "said account"),
    ("condition zero_net_income", "said account"),
    ("condition zero_opening_total_assets", "said account"),
    ("condition zero_operating_income", "said account"),
    (
        "condition zero_past_year_dividends_declared_per_share",
        "said account",
    ),
    (
        "condition zero_preceding_average_total_assets",
        "said account",
    ),
    (
        "condition zero_preceding_current_liabilities",
        "said account",
    ),
    (
        "condition zero_preceding_opening_total_assets",
        "said account",
    ),
    ("condition zero_preceding_revenue", "said account"),
    ("condition zero_revenue", "said account"),
    ("condition zero_shareholders_equity", "account"),
    ("condition zero_total_assets", "said account"),
    ("condition zero_total_liabilities", "said account"),
    ("condition zero_working_capital", "said"),
    ("score", "measures high misleads source"),
    ("share", "measures high low misleads source"),
    ("listed apart no_year", "account"),
    ("listed apart out_of_date", "said account"),
    ("listed apart struck", "account"),
    ("listed apart absent", "account"),
    ("listed apart outside_range", "account"),
    ("listed apart other_valuation_date", "said"),
    ("listed apart never_priced", "said"),
    ("range any", "account"),
    ("range at_zero_or_above", "account"),
    ("range above_zero", "account"),
    ("refused valuation_date_not_a_date", "said"),
    ("refused priced", "said"),
    ("refused screened", "account"),
    ("refused no", "account"),
    ("refused weight_not_above_zero", "said account"),
    ("refused no_valuation_date", "said"),
    ("metric quick_ratio", "meaning"),
    ("metric cash_ratio", "meaning"),
];

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use vfi_contracts::canonical_concepts::Concept;

    use super::{Excused, Explained, ExplainedBy, NOT_YET_PASSED, Term};
    use crate::catalogue::tests::{Held, every_part};
    use crate::catalogue::{
        Catalogue, Run, Words, catalogue, explained_by_named, explaining_entry_named,
    };
    use crate::metrics;
    use crate::words::{Fault, Part, Piece, explaining, plain};

    /// A text as a form is looked for in it: in one case, with a hyphen read
    /// as a space.
    fn read_as(text: &str) -> String {
        text.to_lowercase().replace('-', " ")
    }

    /// Every form some term is written in, the longest first.
    fn forms() -> Vec<String> {
        let mut forms: Vec<String> = Term::ALL
            .iter()
            .flat_map(|term| term.defined().forms)
            .map(|form| read_as(form))
            .collect();
        forms.sort_by_key(|form| std::cmp::Reverse(form.len()));
        forms
    }

    /// Each of `forms` that stands in `text` as whole words, the longest where
    /// two begin together, and none inside another.
    fn standing<'a>(text: &str, forms: &'a [String]) -> Vec<&'a str> {
        let text = read_as(text);
        let mut found = Vec::new();
        let mut from = 0;
        while let Some(next) = text[from..].chars().next() {
            let begins = !text[..from].ends_with(char::is_alphanumeric);
            let form = forms.iter().find(|form| {
                begins
                    && text[from..]
                        .strip_prefix(form.as_str())
                        .is_some_and(|after| !after.starts_with(char::is_alphanumeric))
            });
            from += match form {
                Some(form) => {
                    found.push(form.as_str());
                    form.len()
                }
                None => next.len_utf8(),
            };
        }
        found
    }

    fn written_in(form: &str) -> impl Iterator<Item = Term> {
        Term::ALL.iter().copied().filter(move |term| {
            let forms = term.defined().forms;
            forms.iter().any(|held| read_as(held) == form)
        })
    }

    /// A part as it is held to the terms: what a reader is shown of it that
    /// no term names, and the entries of the terms it names.
    struct Shown<'a> {
        of: String,
        part: &'static str,
        unnamed: Vec<&'a str>,
        named: Vec<ExplainedBy>,
    }

    impl<'a> Shown<'a> {
        fn held((of, part, words): Held<'a>) -> Self {
            let runs = match words {
                Words::NotYetWritten => &[][..],
                Words::Written(runs) => runs,
            };
            Shown {
                of,
                part,
                unnamed: runs
                    .iter()
                    .filter_map(|run| match run {
                        Run::Said(text) | Run::Quoted { words: text, .. } => Some(&**text),
                        Run::Term { .. } | Run::Place(_) => None,
                    })
                    .collect(),
                named: words.terms_named(),
            }
        }

        fn is(&self, of: &str, part: &str) -> bool {
            self.of == of && self.part == part
        }

        /// Whether the part names `term`, or is of the very entry that
        /// explains it, which is not sent to itself.
        fn explains(&self, term: Term) -> bool {
            let entry = term.explained_by();
            let (kind, name) = (explained_by_named(entry), explaining_entry_named(entry));
            self.named.contains(&entry) || self.of == format!("{kind} {name}")
        }

        /// Each form that stands in the part, where the part explains no term
        /// written in it and none of `excused` is for it there.
        fn unexplained<'f>(&self, forms: &'f [String], excused: &[Excused]) -> Vec<&'f str> {
            let is_excused = |form: &str| {
                excused
                    .iter()
                    .any(|excuse| self.is(excuse.of, excuse.part) && read_as(excuse.form) == form)
            };
            self.unnamed
                .iter()
                .flat_map(|text| standing(text, forms))
                .filter(|form| !is_excused(form))
                .filter(|form| !written_in(form).any(|term| self.explains(term)))
                .collect()
        }

        fn awaits_its_pass(&self) -> bool {
            NOT_YET_PASSED
                .iter()
                .any(|(of, parts)| parts.split(' ').any(|part| self.is(of, part)))
        }
    }

    /// Every part of `catalogue`, and every form in words with them.
    fn shown(catalogue: &Catalogue) -> Vec<Shown<'_>> {
        let meanings = catalogue.metrics.iter().map(|metric| Shown {
            of: format!("metric {}", metric.name),
            part: "meaning",
            unnamed: vec![metric.meaning],
            named: explaining(metrics::meaning_terms(metric.name)),
        });
        every_part(catalogue)
            .into_iter()
            .map(Shown::held)
            .chain(meanings)
            .collect()
    }

    fn excused() -> Vec<Excused> {
        Term::ALL
            .iter()
            .flat_map(|term| term.defined().excused)
            .copied()
            .collect()
    }

    #[test]
    fn a_part_that_uses_a_term_names_it_or_is_excused() {
        let (catalogue, forms, excused) = (catalogue(), forms(), excused());
        for shown in shown(&catalogue) {
            let unexplained = shown.unexplained(&forms, &excused);
            assert!(
                unexplained.is_empty() || shown.awaits_its_pass(),
                "{}, {} uses {unexplained:?} and names none of them",
                shown.of,
                shown.part
            );
        }
    }

    #[test]
    fn a_part_that_types_a_term_is_told_from_one_that_names_it() {
        let forms = forms();
        let unexplained = |pieces: &[Piece]| {
            let words = plain(Part::Written(Box::leak(pieces.into())))
                .expect("the part holds what a part may");
            Shown::held(("invented".to_string(), "said", &words)).unexplained(&forms, &[])
        };
        let none: [&str; 0] = [];

        assert_eq!(
            unexplained(&[Piece::Said("Working capital, and its Receivables.")]),
            ["working capital", "receivables"]
        );
        assert_eq!(
            unexplained(&[
                Piece::Term {
                    words: "Working capital",
                    of: Term::WorkingCapital,
                },
                Piece::Said(", a shareware capitalist, and more working capital."),
            ]),
            none
        );
        let passage = Piece::Quoted {
            words: "an invented passage on receivables",
            cited: "an invented page",
        };
        assert_eq!(unexplained(&[passage]), ["receivables"]);
        assert_eq!(
            unexplained(&[passage, Piece::Beside(&[Term::Receivables])]),
            none
        );
    }

    #[test]
    fn every_excuse_is_still_needed_and_says_why() {
        let (catalogue, forms, excused) = (catalogue(), forms(), excused());
        let shown = shown(&catalogue);
        for excuse in &excused {
            assert!(!excuse.reason.trim().is_empty(), "{excuse:?}");
            let others: Vec<Excused> = excused
                .iter()
                .copied()
                .filter(|other| other != excuse)
                .collect();
            let needed = shown.iter().any(|shown| {
                shown.is(excuse.of, excuse.part)
                    && shown
                        .unexplained(&forms, &others)
                        .contains(&&*read_as(excuse.form))
            });
            assert!(needed, "the excuse is outlived: {excuse:?}");
        }

        let mut listed = BTreeSet::new();
        for (of, parts) in NOT_YET_PASSED {
            for part in parts.split(' ') {
                assert!(listed.insert((of, part)), "{of}, {part} is listed twice");
                let needed = shown.iter().any(|shown| {
                    shown.is(of, part) && !shown.unexplained(&forms, &excused).is_empty()
                });
                assert!(needed, "the excuse is outlived: {of}, {part}");
            }
        }
    }

    /// A term nothing names and no part uses explains a word no reader meets.
    #[test]
    fn every_term_is_named_or_stands_in_a_part_that_awaits_its_pass() {
        let (catalogue, forms, excused) = (catalogue(), forms(), excused());
        let shown = shown(&catalogue);
        let awaited: BTreeSet<&str> = shown
            .iter()
            .filter(|shown| shown.awaits_its_pass())
            .flat_map(|shown| shown.unexplained(&forms, &excused))
            .collect();
        for term in Term::ALL {
            let entry = term.explained_by();
            let named = shown.iter().any(|shown| shown.named.contains(&entry));
            let mut forms = term.defined().forms.iter();
            let stands = forms.any(|form| awaited.contains(&*read_as(form)));
            assert!(
                named || stands,
                "{term:?} is named by nothing and stands in no part that awaits its pass"
            );
        }
    }

    #[test]
    fn no_two_entries_share_a_form_or_a_name() {
        let mut forms = BTreeMap::new();
        let mut names = BTreeSet::new();
        for term in Term::ALL {
            let defined = term.defined();
            let Explained::Here(entry) = defined.explained else {
                continue;
            };
            assert!(names.insert(entry.name), "{} names two entries", entry.name);
            let spelled = |character: char| character.is_ascii_lowercase() || character == '_';
            assert!(entry.name.chars().all(spelled), "{}", entry.name);
            for form in defined.forms {
                let other = forms.insert(read_as(form), term);
                assert_eq!(other, None, "{form:?} is a form of {term:?} too");
            }
        }
    }

    #[test]
    fn no_entry_has_the_name_of_a_concept_a_metric_or_a_setting() {
        fn whole(words: &Words) -> Option<String> {
            let Words::Written(runs) = words else {
                return None;
            };
            let said = runs.iter().map(|run| match run {
                Run::Said(text)
                | Run::Quoted { words: text, .. }
                | Run::Term { words: text, .. } => &**text,
                Run::Place(place) => panic!("a name holds {place:?}"),
            });
            Some(said.collect())
        }
        let catalogue = catalogue();
        let concepts = catalogue
            .concepts
            .iter()
            .map(|held| (held.concept.published_name(), &held.plain_name));
        let metrics = catalogue
            .metrics
            .iter()
            .map(|held| (held.name, &held.plain_name));
        let settings = catalogue
            .settings
            .iter()
            .map(|held| (&*held.name, &held.plain_name));
        let names: BTreeSet<String> = concepts
            .chain(metrics)
            .chain(settings)
            .flat_map(|(name, plain_name)| [Some(name.replace('_', " ")), whole(plain_name)])
            .flatten()
            .map(|name| read_as(&name))
            .collect();
        for held in ["current assets", "gross margin", "aaa bond yield"] {
            assert!(names.contains(held), "{held}");
        }

        for term in Term::ALL {
            let defined = term.defined();
            if matches!(defined.explained, Explained::Here(_)) {
                for form in defined.forms {
                    assert!(!names.contains(&read_as(form)), "{term:?}: {form:?}");
                }
            }
        }
    }

    #[test]
    fn a_term_is_led_to_an_entry_the_catalogue_holds_and_no_two_to_one() {
        let catalogue = catalogue();
        let mut led = Vec::new();
        for term in Term::ALL {
            let entry = term.explained_by();
            assert!(!led.contains(&entry), "two terms are led to {entry:?}");
            led.push(entry);
            let held = match entry {
                ExplainedBy::Term(name) => catalogue.terms.iter().any(|held| held.name == name),
                ExplainedBy::Concept(concept) => Concept::ALL.contains(&concept),
                ExplainedBy::Metric(name) => catalogue.metrics.iter().any(|held| held.name == name),
                ExplainedBy::Setting(name) => {
                    catalogue.settings.iter().any(|held| *held.name == *name)
                }
            };
            assert!(held, "{term:?} is led to {entry:?}, which there is not");
        }
    }

    #[test]
    fn a_term_is_written_in_words_a_part_may_hold() {
        for term in Term::ALL {
            for form in term.defined().forms {
                let typed = Part::Written(Box::leak(Box::new([Piece::Said(form)])));
                assert!(plain(typed).is_ok(), "{term:?}: {form:?}");
            }
        }
        for (words, fault) in [
            (" ", Fault::Empty),
            ("an invented 2", Fault::NumberTyped),
            ("invented_term", Fault::NameFromTheCode),
        ] {
            let of = Term::Share;
            let refused = Part::Written(Box::leak(Box::new([Piece::Term { words, of }])));
            assert_eq!(plain(refused), Err(fault), "{words:?}");
        }
    }

    /// An entry explained through itself, where `named` gives the entries each
    /// names.
    fn circled<'a>(named: &BTreeMap<&'a str, Vec<&'a str>>) -> Option<&'a str> {
        named.keys().copied().find(|from| {
            let mut reached = named[from].clone();
            let mut at = 0;
            while let Some(entry) = reached.get(at).copied() {
                for next in named.get(entry).into_iter().flatten() {
                    if !reached.contains(next) {
                        reached.push(next);
                    }
                }
                at += 1;
            }
            reached.contains(from)
        })
    }

    #[test]
    fn no_entries_explain_each_other_in_a_circle() {
        let named = catalogue()
            .terms
            .iter()
            .map(|entry| {
                let terms = entry.terms_named.iter().filter_map(|by| match by {
                    ExplainedBy::Term(name) => Some(*name),
                    ExplainedBy::Concept(_) | ExplainedBy::Metric(_) | ExplainedBy::Setting(_) => {
                        None
                    }
                });
                (entry.name, terms.collect())
            })
            .collect();
        assert_eq!(circled(&named), None);

        let line = BTreeMap::from([("a", vec!["b", "c"]), ("b", vec!["c"]), ("c", vec![])]);
        assert_eq!(circled(&line), None);
        let circle = BTreeMap::from([("a", vec!["b"]), ("b", vec!["c"]), ("c", vec!["a"])]);
        assert!(circled(&circle).is_some());
    }
}
