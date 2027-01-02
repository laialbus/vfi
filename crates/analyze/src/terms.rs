//! The terms of the trade a reader is shown: one entry for each, and which
//! entry explains each. A term is explained once, and a part that uses it names
//! it. Why is
//! `docs/adr/where-a-term-of-the-trade-is-explained-once.md`'s.
//!
//! A term that is the name of one concept, one metric or one setting has no
//! entry here. It is led to that thing's own, so that nothing is explained
//! twice.
//!
//! The writer of a sentence names the term. Nothing here searches a sentence
//! for a reader: the forms a term is written in are read by a test alone,
//! which holds that a part that uses one names it.
//!
//! This file keeps the list and the tests over it. The words of an entry stand
//! in `explained`, one file for each group of the list, and what is excused
//! from naming a term stands in `awaiting`, one file for each family.

use vfi_contracts::canonical_concepts::Concept;

use crate::catalogue;
use crate::words::{Fault, HELD, Part, named_in, plain};

#[cfg(test)]
mod awaiting;
mod explained;

use explained::{
    accounts, added, dividends, forms_in_words, kinds_of_company, periods_and_filings,
    ranking_and_counting, shares_prices_and_bonds, turns_of_phrase, valuation_and_rates,
};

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
}

/// An entry whose explanation is not yet written.
const fn unexplained(name: &'static str) -> Explanation {
    Explanation {
        name,
        explanation: Part::NotYetWritten,
        source: Part::NotYetWritten,
    }
}

const fn here(entry: Explanation) -> Explained {
    Explained::Here(entry)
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
        $term:ident: $explained:expr, [$($form:literal),+ $(,)?];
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
                    }, )+
                }
            }
        }
    };
}

terms! {
    // The accounts.
    AnnualReport: here(accounts::ANNUAL_REPORT), ["annual report", "annual reports"];
    Accounts: here(accounts::ACCOUNTS), ["accounts"];
    Filing: here(accounts::FILING), ["filing", "filings", "filed"];
    BalanceSheet: here(accounts::BALANCE_SHEET), ["balance sheet", "balance sheets"];
    CurrentAssets: concept(Concept::CurrentAssets), ["current assets"];
    CurrentLiabilities: concept(Concept::CurrentLiabilities), ["current liabilities"];
    CurrentSubtotals: here(accounts::CURRENT_SUBTOTALS), ["current subtotals"];
    WorkingCapital: here(accounts::WORKING_CAPITAL), ["working capital"];
    Inventory: concept(Concept::Inventory), ["inventory", "seasonal inventory"];
    Receivables: here(accounts::RECEIVABLES), ["receivables"];
    AtBook: here(accounts::AT_BOOK), ["at book"];
    LongTermDebt: concept(Concept::LongTermDebt), ["long-term debt"];
    Debt: here(accounts::DEBT), ["debt", "debts"];
    DebtToEquity: metric("debt_to_equity"), ["debt-to-equity", "debt to equity"];
    Lender: here(accounts::LENDER), ["lender", "lenders"];
    PreferredStock: concept(Concept::PreferredEquity), ["preferred stock", "preferred equity"];
    Plant: here(accounts::PLANT), ["plant"];
    Revenue: concept(Concept::Revenue), ["revenue", "revenues", "sales"];
    Margin: here(accounts::MARGIN), ["margin", "margins"];
    Profit: here(accounts::PROFIT), ["profit", "profits"];
    Loss: here(accounts::LOSS), ["loss", "losses", "losing money"];
    Earnings: here(accounts::EARNINGS), ["earnings"];
    EarningsPerShare: here(accounts::EARNINGS_PER_SHARE), ["earnings per share"];
    Diluted: here(accounts::DILUTED), ["diluted"];
    ContinuingOperations: here(accounts::CONTINUING_OPERATIONS), ["continuing operations"];
    DiscontinuedBusiness: here(accounts::DISCONTINUED_BUSINESS),
        ["discontinued business", "businesses discontinued"];
    OneTimeGain: here(accounts::ONE_TIME_GAIN),
        ["one-time gain", "one-off sale", "one-off sale or loss", "one-off loss"];
    Restated: here(accounts::RESTATED), ["restated"];
    AsReported: here(accounts::AS_REPORTED), ["as reported"];
    FreeCashFlow: here(accounts::FREE_CASH_FLOW), ["free cash flow", "free cash flows"];
    Liquidity: here(accounts::LIQUIDITY), ["liquidity"];
    Capital: here(accounts::CAPITAL), ["capital"];
    CapitalExpenditure: concept(Concept::CapitalExpenditure),
        ["capital expenditure", "capital expenditures"];

    // Dividends.
    Dividend: here(dividends::DIVIDEND), ["dividend", "dividends"];
    DividendPerShare: here(dividends::DIVIDEND_PER_SHARE),
        ["dividend per share", "dividends per share"];
    Declared: here(dividends::DECLARED), ["declared"];
    Board: here(dividends::BOARD), ["the board", "board", "boards"];
    SpecialDividend: here(dividends::SPECIAL_DIVIDEND), ["special dividend", "special dividends"];
    Raise: here(dividends::RAISE), ["raise", "raises", "raised"];
    SkippedRaise: here(dividends::SKIPPED_RAISE), ["skipped raise", "skipped raises"];
    Cut: here(dividends::CUT), ["cut", "cuts"];
    DividendDecision: here(dividends::DIVIDEND_DECISION),
        ["dividend decision", "dividend decisions"];
    ConsecutivePayingYears: here(dividends::CONSECUTIVE_PAYING_YEARS),
        ["consecutive paying years"];
    Payout: here(dividends::PAYOUT), ["payout", "payouts"];
    Coverage: here(dividends::COVERAGE), ["coverage"];
    DividendGrowthRate: metric("dividend_growth_rate"), ["dividend growth rate", "growth rate"];
    DividendStreak: metric("dividend_streak"), ["dividend streak"];
    BaseDividend: here(dividends::BASE_DIVIDEND), ["base dividend", "the base"];
    DividendYield: metric("dividend_yield_per_share"),
        ["dividend yield", "dividend yields", "current yield", "yield", "yields"];
    RelativeDividendYield: metric("relative_dividend_yield_per_share"),
        ["relative dividend yield"];

    // Shares, prices and bonds.
    Share: here(shares_prices_and_bonds::SHARE), ["share", "shares", "per share"];
    SharePrice: here(shares_prices_and_bonds::SHARE_PRICE), ["share price", "share prices", "price per share"];
    Stock: here(shares_prices_and_bonds::STOCK), ["stock", "stocks"];
    BuyingBackShares: here(shares_prices_and_bonds::BUYING_BACK_SHARES),
        ["buying back shares", "repurchase", "repurchases"];
    Split: here(shares_prices_and_bonds::SPLIT),
        ["split", "splits", "forward split", "forward splits", "reverse split", "reverse splits"];
    SplitExposure: here(shares_prices_and_bonds::SPLIT_EXPOSURE), ["split exposure"];
    PriceToEarnings: metric("price_to_earnings_per_share"),
        ["price/earnings ratio", "price/earnings multiple", "price to earnings"];
    Multiple: here(shares_prices_and_bonds::MULTIPLE), ["multiple", "multiples", "multiplier"];
    BondYield: here(shares_prices_and_bonds::BOND_YIELD), ["bond yield", "bond yields", "yield", "yields"];
    Bond: here(shares_prices_and_bonds::BOND), ["bond", "bonds", "corporate bond", "corporate bonds"];
    Aaa: here(shares_prices_and_bonds::AAA), ["AAA"];
    InterestRate: here(shares_prices_and_bonds::INTEREST_RATE), ["interest rate", "interest rates"];
    Equity: here(shares_prices_and_bonds::EQUITY), ["equity"];
    Undervaluation: here(shares_prices_and_bonds::UNDERVALUATION), ["undervaluation"];

    // Valuation and rates.
    DiscountedCashFlow: here(valuation_and_rates::DISCOUNTED_CASH_FLOW), ["discounted cash flow"];
    Flow: here(valuation_and_rates::FLOW),
        ["flow", "flows", "base flow", "flow to equity", "flow to the firm"];
    Discounted: here(valuation_and_rates::DISCOUNTED), ["discounted", "discounts"];
    DiscountRate: setting("discounted_cash_flow_discount_rate"),
        ["discount rate", "discount rates"];
    RequiredReturn: setting("dividend_discount_required_return"),
        ["required return", "return required"];
    TerminalValue: here(valuation_and_rates::TERMINAL_VALUE), ["terminal value"];
    TerminalGrowthRate: setting("discounted_cash_flow_terminal_growth_rate"),
        ["terminal growth rate", "terminal rate"];
    Perpetuity: here(valuation_and_rates::PERPETUITY), ["perpetuity"];
    Forecast: here(valuation_and_rates::FORECAST), ["forecast", "forecasts"];
    ExcessGrowth: here(valuation_and_rates::EXCESS_GROWTH), ["excess growth"];
    CostOfCapital: here(valuation_and_rates::COST_OF_CAPITAL), ["cost of capital"];
    CostOfEquity: here(valuation_and_rates::COST_OF_EQUITY), ["cost of equity"];
    Beta: here(valuation_and_rates::BETA), ["beta", "betas"];
    RisklessRate: here(valuation_and_rates::RISKLESS_RATE), ["riskless rate"];
    RiskPremium: here(valuation_and_rates::RISK_PREMIUM), ["risk premium"];
    Nominal: here(valuation_and_rates::NOMINAL), ["nominal"];
    Real: here(valuation_and_rates::REAL), ["real"];
    Inflation: here(valuation_and_rates::INFLATION), ["inflation", "expected inflation"];
    PurchasingPower: here(valuation_and_rates::PURCHASING_POWER), ["purchasing power"];
    Compounding: here(valuation_and_rates::COMPOUNDING), ["compounds", "compound rate"];
    Mean: here(valuation_and_rates::MEAN), ["the mean"];
    DividendDiscount: here(valuation_and_rates::DIVIDEND_DISCOUNT),
        ["dividend discount", "dividend discount model"];
    Valuation: here(valuation_and_rates::VALUATION), ["valuation", "valued"];
    Market: here(valuation_and_rates::MARKET), ["the market", "market"];
    FinancialFirm: here(valuation_and_rates::FINANCIAL_FIRM),
        [
            "financial firm",
            "financial firms",
            "non-financial firm",
            "non-financial firms",
            "financial service companies",
            "financials",
        ];
    BusinessCycle: here(valuation_and_rates::BUSINESS_CYCLE), ["business cycle"];
    Downturn: here(valuation_and_rates::DOWNTURN), ["downturn", "downturns"];
    MarketCycle: here(valuation_and_rates::MARKET_CYCLE), ["market cycle", "market cycles"];
    UndervalueArea: here(valuation_and_rates::UNDERVALUE_AREA), ["Undervalue area"];
    ConsumptionPriceIndex: here(valuation_and_rates::CONSUMPTION_PRICE_INDEX),
        ["price index for personal consumption expenditures"];
    FederalReserveMandates: here(valuation_and_rates::FEDERAL_RESERVE_MANDATES),
        ["maximum employment and price stability mandates"];

    // Periods and filings.
    FiscalYear: here(periods_and_filings::FISCAL_YEAR), ["fiscal year", "fiscal years"];
    CalendarYear: here(periods_and_filings::CALENDAR_YEAR), ["calendar year", "calendar years"];
    Quarter: here(periods_and_filings::QUARTER), ["quarter", "quarters"];
    PeriodEnd: here(periods_and_filings::PERIOD_END), ["period end", "period ends", "period's end"];
    YearEnd: here(periods_and_filings::YEAR_END), ["year-end", "year's end"];
    Filer: here(periods_and_filings::FILER), ["filer", "filers"];
    StructuredHistory: here(periods_and_filings::STRUCTURED_HISTORY), ["structured history"];
    Xbrl: here(periods_and_filings::XBRL), ["XBRL"];
    PhaseIn: here(periods_and_filings::PHASE_IN), ["phase-in"];

    // Kinds of company and of business.
    Utility: here(kinds_of_company::UTILITY), ["utility", "utilities"];
    Bank: here(kinds_of_company::BANK), ["bank", "banks"];
    InvestmentBank: here(kinds_of_company::INVESTMENT_BANK), ["investment bank", "investment banks"];
    Insurer: here(kinds_of_company::INSURER),
        ["insurer", "insurers", "insurance company", "insurance companies"];
    InvestmentCompany: here(kinds_of_company::INVESTMENT_COMPANY),
        ["investment company", "investment companies"];
    Reit: here(kinds_of_company::REIT), ["REIT", "REITs"];
    Cyclical: here(kinds_of_company::CYCLICAL), ["cyclical"];
    MatureBusiness: here(kinds_of_company::MATURE_BUSINESS), ["mature business", "mature businesses"];
    Industry: here(kinds_of_company::INDUSTRY), ["industry", "industries"];
    BlueChip: here(kinds_of_company::BLUE_CHIP), ["Blue Chip", "Blue Chips"];

    // A ranking, and counting.
    Screen: here(ranking_and_counting::SCREEN), ["screen", "screens"];
    Weight: here(ranking_and_counting::WEIGHT), ["weight", "weights", "weighted"];
    StandardizedScore: here(ranking_and_counting::STANDARDIZED_SCORE), ["z-score", "z-scores"];
    Standardize: here(ranking_and_counting::STANDARDIZE), ["standardize", "standardized"];
    AccountingVariable: here(ranking_and_counting::ACCOUNTING_VARIABLE),
        ["accounting variable", "accounting variables", "variable", "variables"];

    // The tool's own turns of phrase.
    YearComputedAt: here(turns_of_phrase::YEAR_COMPUTED_AT),
        ["the year computed at", "year computed at", "computed at"];
    YearStatedAt: here(turns_of_phrase::YEAR_STATED_AT),
        ["the year stated at", "year stated at"];
    MeasuredRatherThanAbsent: here(turns_of_phrase::MEASURED_RATHER_THAN_ABSENT),
        ["measured rather than absent"];
    AbsentFigure: here(turns_of_phrase::ABSENT_FIGURE),
        ["makes the figure absent", "figure absent", "makes more filers absent"];
    FractionOfOne: here(turns_of_phrase::FRACTION_OF_ONE), ["a fraction of one", "fraction of one"];

    // What stands in a form in words alone.
    GrossProfit: concept(Concept::GrossProfit), ["gross profit"];
    OperatingIncome: concept(Concept::OperatingIncome), ["operating income"];
    NetIncome: concept(Concept::NetIncome), ["net income"];
    InterestExpense: concept(Concept::InterestExpense), ["interest expense", "interest"];
    IncomeTaxExpense: concept(Concept::IncomeTaxExpense),
        ["income tax expense", "tax", "taxes"];
    PretaxIncome: concept(Concept::PretaxIncome), ["pretax income", "profit before tax"];
    EffectiveTaxRate: here(forms_in_words::EFFECTIVE_TAX_RATE), ["effective tax rate"];
    Shareholder: here(forms_in_words::SHAREHOLDER), ["shareholder", "shareholders"];
    ShareholdersEquity: concept(Concept::ShareholdersEquity), ["shareholders' equity"];
    Common: here(forms_in_words::COMMON),
        ["common", "common share", "common shares", "common stock", "common equity"];
    IncomeAvailableToCommon: here(forms_in_words::INCOME_AVAILABLE_TO_COMMON),
        ["income available to common"];
    PreferredClaim: here(forms_in_words::PREFERRED_CLAIM), ["preferred claim"];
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
    CapitalEmployed: here(forms_in_words::CAPITAL_EMPLOYED), ["capital employed"];
    InvestedCapital: here(forms_in_words::INVESTED_CAPITAL), ["invested capital", "invested"];
    Netted: here(forms_in_words::NETTED), ["netted"];
    NetDebt: here(forms_in_words::NET_DEBT), ["net debt"];
    NonControllingInterests: here(forms_in_words::NON_CONTROLLING_INTERESTS),
        ["non-controlling interests"];
    EquityValue: here(forms_in_words::EQUITY_VALUE), ["equity value"];
    DilutedShares: concept(Concept::DilutedSharesWeightedAverage),
        [
            "weighted average diluted shares",
            "diluted share",
            "diluted shares",
            "diluted weighted average share count",
        ];
    WeightedAverage: here(forms_in_words::WEIGHTED_AVERAGE), ["weighted average", "weighted over the year"];
    UnadjustedClose: here(forms_in_words::UNADJUSTED_CLOSE), ["unadjusted close"];
    ValuationDate: here(forms_in_words::VALUATION_DATE), ["valuation date"];
    TradingDay: here(forms_in_words::TRADING_DAY), ["trading day", "trading days"];
    MarketCapitalisation: here(forms_in_words::MARKET_CAPITALISATION), ["market capitalisation"];
    SharesOutstanding: concept(Concept::SharesOutstanding),
        ["shares outstanding", "common shares outstanding", "common share outstanding"];
    EnterpriseValue: here(forms_in_words::ENTERPRISE_VALUE), ["enterprise value"];
    DepreciationAndAmortisation: concept(Concept::DepreciationAndAmortization),
        ["depreciation and amortization", "depreciation and amortisation"];
    EarningsBeforeInterestAndTax: here(forms_in_words::EARNINGS_BEFORE_INTEREST_AND_TAX),
        ["earnings before interest and tax", "earnings before interest and taxes"];
    RetainedEarnings: concept(Concept::RetainedEarnings), ["retained earnings"];
    Regular: here(forms_in_words::REGULAR), ["regular"];
    Retention: metric("retention_per_share"), ["retention rate", "retention"];
    Return: here(forms_in_words::RETURN), ["return", "returns"];
    Signal: here(forms_in_words::SIGNAL), ["signal", "signals"];
    ScaledBy: here(forms_in_words::SCALED_BY), ["scaled by"];
    Issue: here(forms_in_words::ISSUE), ["issue", "issued", "issues"];
    CurrentPortion: here(forms_in_words::CURRENT_PORTION), ["current portion"];
    DiscriminantFunction: here(forms_in_words::DISCRIMINANT_FUNCTION), ["discriminant function"];
    AltmanZScore: metric("altman_z_score"), ["Altman's Z-score", "Z-score", "Altman's score"];
    Distress: here(forms_in_words::DISTRESS), ["distress"];
    Instant: here(forms_in_words::INSTANT), ["instant", "instants"];
    Duration: here(forms_in_words::DURATION), ["duration", "stated over a year"];

    // What the owner added once the list stood.
    Currency: here(added::CURRENCY), ["currency", "currencies"];
    ExchangeRate: here(added::EXCHANGE_RATE), ["exchange rate", "exchange rates"];
    PriceSource: here(added::PRICE_SOURCE), ["price source"];
    Key: here(added::KEY), ["key", "keys"];
    Status: here(added::STATUS), ["status"];
    OperatingCycle: here(added::OPERATING_CYCLE), ["operating cycle", "operating cycles"];
    MarketableSecurities: here(added::MARKETABLE_SECURITIES), ["marketable securities"];
    DepositsDrawnOnDemand: here(added::DEPOSITS_DRAWN_ON_DEMAND),
        ["deposits drawn on demand", "deposits that can be drawn on demand"];
    NotesPayable: here(added::NOTES_PAYABLE), ["notes payable"];
    CommercialPaper: here(added::COMMERCIAL_PAPER), ["commercial paper"];
    FinanceLease: here(added::FINANCE_LEASE), ["finance lease", "finance leases"];
    OperatingLease: here(added::OPERATING_LEASE), ["operating lease", "operating leases"];
    Depreciation: here(added::DEPRECIATION), ["depreciation"];
    Amortization: here(added::AMORTIZATION), ["amortization", "amortisation"];
    Overheads: here(added::OVERHEADS), ["overheads"];
    Premiums: here(added::PREMIUMS), ["premiums"];
    Outstanding: here(added::OUTSTANDING), ["outstanding"];
    RedeemableStock: here(added::REDEEMABLE_STOCK),
        ["stock that can be redeemed", "preferred stock that can be redeemed"];
    ExtraordinaryItems: here(added::EXTRAORDINARY_ITEMS),
        ["extraordinary items", "extraordinary"];
    TaggedAmounts: here(added::TAGGED_AMOUNTS),
        ["tagged amounts", "amounts the company tagged", "tagged"];
    Ebitda: here(added::EBITDA), ["EBITDA"];
    MarginOfSafety: here(added::MARGIN_OF_SAFETY),
        ["margin of safety", "margins of safety"];
    StatementOfCashFlows: here(added::STATEMENT_OF_CASH_FLOWS),
        ["statement of cash flows"];
    Gaap: here(added::GAAP), ["GAAP"];
    Levered: here(added::LEVERED), ["levered"];
    TotalReturn: here(added::TOTAL_RETURN), ["total return", "total returns"];
    PriceAppreciation: here(added::PRICE_APPRECIATION), ["price appreciation"];
    PriceVolatility: here(added::PRICE_VOLATILITY), ["price volatility"];
    GeometricAverage: here(added::GEOMETRIC_AVERAGE), ["geometric average"];
    Overvalue: here(added::OVERVALUE), ["Overvalue"];
    Upside: here(added::UPSIDE), ["upside"];
    BookValue: here(added::BOOK_VALUE), ["book value"];
    PeakYear: here(added::PEAK_YEAR), ["peak year", "peak years"];
    Overpriced: here(added::OVERPRICED), ["overpriced"];
    AssumedGrowthRate: here(added::ASSUMED_GROWTH_RATE),
        ["assumed growth rate", "growth rate", "growth rates"];
    FederalReserve: here(added::FEDERAL_RESERVE), ["Federal Reserve"];
    ValueInvesting: here(added::VALUE_INVESTING), ["value investing"];
    Options: here(added::OPTIONS), ["options", "option"];
    GrowthCompany: here(added::GROWTH_COMPANY), ["growth company", "growth companies"];
    CashFlow: here(added::CASH_FLOW), ["cash flow", "cash flows"];
    Profitability: here(added::PROFITABILITY), ["profitability"];
    IncomeStatement: here(added::INCOME_STATEMENT), ["income statement", "income statements"];
    OperatingExpenses: here(added::OPERATING_EXPENSES), ["operating expenses", "operating expense"];
    Principal: here(added::PRINCIPAL), ["principal"];
    Deposits: here(added::DEPOSITS), ["deposits", "deposit"];
    Recession: here(added::RECESSION), ["recession", "recessions"];
    Convertibles: here(added::CONVERTIBLES), ["convertibles", "convertible"];
    EstimateOfValue: here(added::ESTIMATE_OF_VALUE), ["estimate of value", "estimates of value"];
    // "Reports" is no form: it is what a company does, and the noun's plural
    // stands only in "annual reports".
    Report: here(added::REPORT), ["report"];

    // The other figures of the tool that a part of another entry names.
    GrossMargin: metric("gross_margin"), ["gross margin"];
    NetMargin: metric("net_margin"), ["net margin", "net margins"];
    LiabilitiesToAssets: metric("liabilities_to_assets"), ["liabilities to assets"];
    CurrentRatio: metric("current_ratio"), ["current ratio"];
    PayoutOnEarnings: metric("dividend_payout_on_earnings"),
        ["dividend payout on earnings", "payout on earnings"];
    PayoutPerShare: metric("dividend_payout_per_share"),
        ["dividend payout per share", "payout per share", "per-share payout"];
    CoveragePerShare: metric("dividend_coverage_per_share"),
        ["dividend coverage per share", "coverage per share"];
    ReturnOnAssets: metric("return_on_assets"), ["return on assets"];
    AssetTurnover: metric("asset_turnover"), ["asset turnover"];
    ReturnOnEquity: metric("return_on_equity"), ["return on equity", "returns on equity"];
    ReturnOnCommonEquity: metric("return_on_common_equity"), ["return on common equity"];
    ReturnOnInvestedCapital: metric("return_on_invested_capital"),
        ["return on invested capital"];
    DiscountedCashFlowValue: metric("discounted_cash_flow_value_per_share"),
        ["discounted cash flow value per share"];
    DiscountedCashFlowMarginOfSafety: metric("discounted_cash_flow_margin_of_safety"),
        ["discounted cash flow margin of safety"];
    DividendDiscountValue: metric("dividend_discount_value_per_share"),
        ["dividend discount value per share"];
    DividendDiscountMarginOfSafety: metric("dividend_discount_margin_of_safety"),
        ["dividend discount margin of safety"];
    PriceToSales: metric("price_to_sales"), ["price to sales"];
    PriceToFreeCashFlow: metric("price_to_free_cash_flow"), ["price to free cash flow"];
    EnterpriseValueToOperatingIncome: metric("enterprise_value_to_ebit"),
        ["enterprise value to operating income"];
    EnterpriseValueToEbitda: metric("enterprise_value_to_ebitda"),
        ["enterprise value to EBITDA"];
    SignalForGrossMargin: metric("piotroski_f_delta_margin"),
        ["Piotroski's signal for a higher gross margin", "signal for a higher gross margin"];
    SignalForLongTermDebt: metric("piotroski_f_delta_lever"),
        ["Piotroski's signal for less long-term debt", "signal for less long-term debt"];
    SignalForCurrentRatio: metric("piotroski_f_delta_liquid"),
        ["Piotroski's signal for a higher current ratio", "signal for a higher current ratio"];
    PiotroskiScore: metric("piotroski_f_score"), ["Piotroski's score"];
    GrahamEarningsBuyingPoint: metric("graham_earnings_buying_point"),
        ["Graham's earnings buying point"];
    GrahamWorkingCapitalBuyingPoint: metric("graham_working_capital_buying_point"),
        ["Graham's working capital buying point"];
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

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use vfi_contracts::canonical_concepts::Concept;

    use super::awaiting::{Excused, excused, not_yet_passed};
    use super::{Explained, ExplainedBy, Term};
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
            not_yet_passed().any(|(of, parts)| parts.split(' ').any(|part| self.is(of, part)))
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

    #[test]
    fn a_part_that_uses_a_term_names_it_or_is_excused() {
        let (catalogue, forms, excused) = (catalogue(), forms(), excused().collect::<Vec<_>>());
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
        let (catalogue, forms, excused) = (catalogue(), forms(), excused().collect::<Vec<_>>());
        let shown = shown(&catalogue);
        for excuse in &excused {
            assert!(!excuse.reason.trim().is_empty(), "{excuse:?}");
            let forms_of = excuse.term.defined().forms;
            assert!(forms_of.contains(&excuse.form), "{excuse:?}");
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
        for (of, parts) in not_yet_passed() {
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
        let (catalogue, forms, excused) = (catalogue(), forms(), excused().collect::<Vec<_>>());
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

    /// The text of a part, or none where it is not yet written. What fills a
    /// place is no word of the part's own.
    fn joined(words: &Words) -> Option<String> {
        let Words::Written(runs) = words else {
            return None;
        };
        let text = runs.iter().map(|run| match run {
            Run::Said(text) | Run::Quoted { words: text, .. } | Run::Term { words: text, .. } => {
                &**text
            }
            Run::Place(_) => "",
        });
        Some(text.collect())
    }

    /// A figure's name as a sentence says it: what stands in brackets in the
    /// name tells it from another of the tool's, and no sentence repeats it.
    fn said_of(plain_name: &Words) -> Option<String> {
        let whole = joined(plain_name)?;
        whole.split(" (").next().map(read_as)
    }

    #[test]
    fn a_figure_is_led_to_by_its_own_name() {
        let catalogue = catalogue();
        for term in Term::ALL {
            let ExplainedBy::Metric(name) = term.explained_by() else {
                continue;
            };
            let mut metrics = catalogue.metrics.iter();
            let metric = metrics
                .find(|metric| metric.name == name)
                .expect("the catalogue holds the metric");
            let own = said_of(&metric.plain_name).expect("the name is written");
            let mut forms = term.defined().forms.iter();
            assert!(
                forms.any(|form| read_as(form) == own),
                "{term:?} is led to {name}, which is called {own:?}"
            );
        }
    }

    #[test]
    fn a_figure_another_entry_names_is_on_the_list() {
        let catalogue = catalogue();
        let meanings = catalogue.metrics.iter().map(|metric| {
            let of = format!("metric {}", metric.name);
            (of, "meaning", metric.meaning.to_string())
        });
        let texts = every_part(&catalogue)
            .into_iter()
            .filter_map(|(of, part, words)| Some((of, part, joined(words)?)))
            .chain(meanings);

        // Three figures whose names a sentence says without "dividend".
        let shorter = [
            ("payout on earnings", "dividend_payout_on_earnings"),
            ("payout per share", "dividend_payout_per_share"),
            ("coverage per share", "dividend_coverage_per_share"),
        ];
        let called: BTreeMap<String, &str> = catalogue
            .metrics
            .iter()
            .filter_map(|metric| Some((said_of(&metric.plain_name)?, metric.name)))
            .chain(shorter.map(|(said, figure)| (said.to_string(), figure)))
            .collect();
        let mut names: Vec<String> = called.keys().cloned().collect();
        names.sort_by_key(|name| std::cmp::Reverse(name.len()));
        let listed = |figure: &str| {
            let mut led = Term::ALL.iter().map(|term| term.explained_by());
            led.any(|entry| matches!(entry, ExplainedBy::Metric(name) if name == figure))
        };
        for (of, part, text) in texts {
            for name in standing(&text, &names) {
                let figure = called[name];
                assert!(
                    of == format!("metric {figure}") || listed(figure),
                    "{of}, {part} names {figure}, and no term leads there"
                );
            }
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
