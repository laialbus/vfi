//! What explains each term under "Valuation and rates" that has an entry of its own.

use crate::terms::{Explanation, unexplained};

pub(in crate::terms) const DISCOUNTED_CASH_FLOW: Explanation = unexplained("discounted_cash_flow");
pub(in crate::terms) const FLOW: Explanation = unexplained("flow");
pub(in crate::terms) const DISCOUNTED: Explanation = unexplained("discounted");
pub(in crate::terms) const TERMINAL_VALUE: Explanation = unexplained("terminal_value");
pub(in crate::terms) const PERPETUITY: Explanation = unexplained("perpetuity");
pub(in crate::terms) const FORECAST: Explanation = unexplained("forecast");
pub(in crate::terms) const EXCESS_GROWTH: Explanation = unexplained("excess_growth");
pub(in crate::terms) const COST_OF_CAPITAL: Explanation = unexplained("cost_of_capital");
pub(in crate::terms) const COST_OF_EQUITY: Explanation = unexplained("cost_of_equity");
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
