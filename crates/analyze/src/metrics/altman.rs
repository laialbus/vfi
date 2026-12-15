//! Altman's ratios, each formed once, here. Every metric that states a ratio
//! reaches it through this module, and no metric forms one itself. Each
//! ratio's concepts, its conditions and how its absence composes are
//! `docs/adr/altman-z-score.md`'s, the year each is stated over
//! `docs/adr/which-duration-precedes-a-duration.md`'s, and the closing balance
//! `docs/adr/which-other-period-a-metric-reads.md`'s, under the method
//! version.
//!
//! Each ratio is a function from its numbers to its quotient, held exactly, or
//! to the first of its conditions that holds. None is rounded or scaled where
//! it is formed. Every balance is read at the instant the year closes at: none
//! is averaged and none is read at the opening.
//!
//! Origin, named as the record names it and not read from the workspace:
//! Altman, E. I., "Financial Ratios, Discriminant Analysis and the Prediction
//! of Corporate Bankruptcy", *The Journal of Finance* 23(4), 1968, pp.
//! 589–609.
//!
//! The open primary beside it, the author's own restatement: Altman, E. I.,
//! "Predicting Financial Distress of Companies: Revisiting the Z-Score and
//! ZETA® Models", Stern School of Business, New York University, July 2000,
//! read from the Internet Archive's capture of the author's page taken
//! 2024-07-17, served as the bytes the author's site sent, at
//! <https://web.archive.org/web/20240717121208id_/https://pages.stern.nyu.edu/~ealtman/Zscores.pdf>,
//! 54 pages, 134,818 bytes, sha256
//! `cc9acbf25f3618afcd39820689d5950eeebaec478fea71e4d8d513fd7f763074`. The
//! copy is an archive's capture and not the live page, whose path
//! <https://pages.stern.nyu.edu/~ealtman/Zscores.pdf> has answered no run. It
//! prints no page number the extraction gives, so a quotation is located by
//! its page's place in the file, the title page being page 1. Subscripts are
//! extracted on the line, so the copy's X₁ reads `X1`.
//!
//! Page 1, for whose restatement of which paper the copy is: "PREDICTING
//! FINANCIAL DISTRESS OF COMPANIES: REVISITING THE Z-SCORE AND ZETA® MODELS",
//! "Edward I. Altman*", "July 2000" and "This paper is adapted and updated
//! from E. Altman, “Financial Ratios, Discriminant Analysis and the Prediction
//! of Corporate Bankruptcy,” Journal of Finance, September 1968". Page 8, for
//! the year, and for one report's statements and so the closing balance: "For
//! the initial sample test, the data are derived from financial statements
//! dated one annual reporting period prior to bankruptcy." Page 14, for each
//! of the first four ratios stored as a metric of its own: "Variables X1
//! through X4 are all significant at the 0.001 level".
//!
//! What no page of the copy fixes, and the record decides: `operating_income`
//! as v2's concept for the copy's EBIT, read as
//! `docs/adr/enterprise-value-and-its-multiples.md` reads it; a total below
//! zero as a condition; that each of the first four ratios is a metric beside
//! the score; the names, in words because the copy numbers its ratios and
//! twice misnumbers them; and that the first two ratios are stated over a year
//! though they read balances alone, because "a quarter's balance sheet is not
//! the statement the copy's function reads".
//!
//! What no check can see: the sample the function was fitted on. Page 7: "The
//! initial sample is composed of 66 corporations with 33 firms in each of the
//! two groups." and "The bankrupt (distressed) group (Group 1) are
//! manufacturers that filed a bankruptcy petition under Chapter X of the
//! National Bankruptcy Act from 1946 through 1965." The second ratio is
//! computed for a `bank`, an `insurer` and an `investment_company` too, from
//! that kind's own statements: kinds the function was not fitted on, and that
//! have no score.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;

use super::liabilities_to_assets::ZERO_TOTAL_ASSETS;
use super::market_capitalisation::market_capitalisation;
use super::reading::Reads;
use super::reading::year::year;
use super::working_capital::working_capital;
use super::{Computing, Derivation, declined, read};
use crate::arithmetic::Number;

/// Total assets at the instant the year closes at are below zero.
///
/// "No page of the copy states a ratio there", and the condition is the
/// record's own decision. Over a negative divisor each ratio changes sign: "A
/// deficit in working capital, in retained earnings or in operating income
/// would read as a surplus". That reverses the copy's page 14, "Therefore, the
/// greater a firm’s distress potential, the lower its discriminant score."
/// "A balance sheet that totals below zero is no total. The cost is an absence
/// for a filer no filing describes." And "`liabilities_to_assets` gives a
/// signed figure there, and keeps doing so."
pub(super) const NEGATIVE_TOTAL_ASSETS: &str = "negative_total_assets";

/// Total liabilities at the instant the year closes at are zero, and no ratio
/// to zero is defined.
pub(super) const ZERO_TOTAL_LIABILITIES: &str = "zero_total_liabilities";

/// Total liabilities at the instant the year closes at are below zero.
///
/// The condition is the record's own decision: "a total below zero is no
/// total, and X4 over it would be a market value over no claim, with the
/// divisor's sign."
pub(super) const NEGATIVE_TOTAL_LIABILITIES: &str = "negative_total_liabilities";

/// The numbers `derivation`'s inputs state at the year `computing` is at, each
/// read as the derivation names; or the year test's one reason, and no read
/// made, where the duration is not a year; or a reason for each read that
/// states none, in read order.
pub(super) fn over_a_year<const N: usize>(
    computing: &Computing,
    derivation: &Derivation,
) -> Result<[Number; N], Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    read(computing, derivation)
}

/// The first ratio: working capital over total assets.
///
/// Source: the copy's page 9, "X1 = working capital/total assets,".
pub(super) fn working_capital_to_total_assets(
    current_assets: &Number,
    current_liabilities: &Number,
    total_assets: &Number,
) -> Result<Number, Reasons> {
    over_total_assets(
        &working_capital(current_assets, current_liabilities),
        total_assets,
    )
}

/// The second ratio: retained earnings over total assets.
///
/// Source: the copy's page 9, "X2 = retained earnings/total assets,", and for
/// v2's `retained_earnings`, page 10: "Retained earnings is the account which
/// reports the total amount of reinvested earnings and/or losses of a firm
/// over its entire life."
///
/// What no check can see: the account, page 10 says, "is subject to
/// "manipulation" via corporate quasi-reorganizations and stock dividend
/// declarations", and nothing here adjusts retained earnings.
pub(super) fn retained_earnings_to_total_assets(
    retained_earnings: &Number,
    total_assets: &Number,
) -> Result<Number, Reasons> {
    over_total_assets(retained_earnings, total_assets)
}

/// The third ratio: EBIT, which is operating income, over total assets.
///
/// Source: the copy's page 9, "X3 = earnings before interest and taxes/total
/// assets,".
pub(super) fn ebit_to_total_assets(
    operating_income: &Number,
    total_assets: &Number,
) -> Result<Number, Reasons> {
    over_total_assets(operating_income, total_assets)
}

/// The fourth ratio: market capitalisation, at `close` and the count read at
/// the instant the year closes at, over total liabilities there; or the first
/// that holds of the market capitalisation term's two conditions,
/// [`ZERO_TOTAL_LIABILITIES`] and [`NEGATIVE_TOTAL_LIABILITIES`]. Total
/// liabilities above total assets are a value.
///
/// Source: the copy's page 9, "X4 = market value equity/book value of total
/// liabilities,", and for what the ratio measures, page 11: "The measure shows
/// how much the firm’s assets can decline in value (measured by market value of
/// equity plus debt) before the liabilities exceed the assets and the firm
/// becomes insolvent." Market capitalisation's own source is cited at
/// [`market_capitalisation`].
///
/// The denominator is v2's `total_liabilities`, and never total debt, which is
/// the record's own decision. Page 11: "Equity is measured by the combined
/// market value of all shares of stock, preferred and common, while
/// liabilities include both current and long term."
/// `docs/adr/which-other-period-a-metric-reads.md` titles the row "the book
/// value of total debt", and its table fixes "only the instant a balance is
/// read at". The copy uses the word "debt" beside this same denominator, on
/// page 12: "It also appears to be a more effective predictor of bankruptcy
/// than a similar, more commonly used ratio; net worth/total debt (book
/// values)."
///
/// The numerator leaves out the preferred claim that page 11 counts, which is
/// the record's own decision: for a filer with preferred outstanding, "X4
/// reads low, and the score reads low".
pub(super) fn market_value_of_equity_to_total_liabilities(
    close: &Number,
    shares_outstanding: &Reads,
    total_liabilities: &Number,
) -> Result<Number, Reasons> {
    let market_value_of_equity = market_capitalisation(close, shares_outstanding)?.mean();
    match total_liabilities.sign() {
        Ordering::Equal => Err(declined(ZERO_TOTAL_LIABILITIES)),
        Ordering::Less => Err(declined(NEGATIVE_TOTAL_LIABILITIES)),
        Ordering::Greater => Ok(market_value_of_equity
            .divided(total_liabilities)
            .expect("total liabilities are above zero")),
    }
}

/// `term` over `total_assets`, or the first of the divisor's two conditions
/// that holds. A negative term is a value, and gives its ratio with its sign:
/// in the copy's Table 1, page 13, "Variable Means and Test Significance", the
/// bankrupt group's means extract as a column, `-6.1%`, `-62.6%`, `-31.8%`,
/// `40.1%` and `1.5X`, in the order of the rows X1 to X5, and the first three
/// are negative.
fn over_total_assets(term: &Number, total_assets: &Number) -> Result<Number, Reasons> {
    match total_assets.sign() {
        Ordering::Equal => Err(declined(ZERO_TOTAL_ASSETS)),
        Ordering::Less => Err(declined(NEGATIVE_TOTAL_ASSETS)),
        Ordering::Greater => Ok(term
            .divided(total_assets)
            .expect("total assets are above zero")),
    }
}

#[cfg(test)]
mod tests {
    use super::{NEGATIVE_TOTAL_ASSETS, NEGATIVE_TOTAL_LIABILITIES, ZERO_TOTAL_LIABILITIES};
    use crate::metrics::DERIVATIONS;

    #[test]
    fn the_condition_on_total_assets_is_named_as_the_record_names_it() {
        assert_eq!(NEGATIVE_TOTAL_ASSETS, "negative_total_assets");
    }

    #[test]
    fn the_conditions_on_total_liabilities_are_named_as_the_record_names_them() {
        assert_eq!(ZERO_TOTAL_LIABILITIES, "zero_total_liabilities");
        assert_eq!(NEGATIVE_TOTAL_LIABILITIES, "negative_total_liabilities");
    }

    #[test]
    fn the_names_that_hold_altman_stand_in_the_order_the_derivations_list_them() {
        let holding: Vec<&str> = DERIVATIONS
            .iter()
            .map(|derivation| derivation.entry.name)
            .filter(|name| name.contains("altman"))
            .collect();
        assert_eq!(
            holding,
            [
                "altman_working_capital_to_total_assets",
                "altman_retained_earnings_to_total_assets",
                "altman_ebit_to_total_assets",
                "altman_market_value_of_equity_to_total_liabilities"
            ]
        );
    }
}
