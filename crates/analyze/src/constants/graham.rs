//! The numbers Graham's two rules cannot do without: for the earnings rule,
//! how many times the AAA yield an earnings yield must be, and the ceiling and
//! floor of the multiple the rule pays; for the working capital rule, the
//! fraction of working capital it pays. Why these, and where each enters its
//! buying point, is `docs/adr/graham-simple-criteria.md`'s, under the method
//! version.
//!
//! Each is held as characters and read through `Number::read`, as Altman's
//! coefficients are; two-thirds, which the copy prints in words, is held as
//! two and three, so no decimal of it is ever written. No rate is a constant: the
//! page's five and seven percent are where the ceiling and the floor meet the
//! doubling, and enter nowhere.
//!
//! Source: the origin and the copy `cited` names, once, for these comments
//! and for the source a reader is shown. The copy is 58 sheets, 2,666,500
//! bytes, sha256
//! `47f459fc38e1418e7b998494eb08dc4250de1d976ae3aa88d27fe5a0adb02bc1`.
//! Printed page *n* of the interview is sheet *n* + 8. The text layer is an
//! old scan with errors, so each quotation was read on the page image and is
//! given as printed.

/// Where a passage of the interview stands: the origin as its record names
/// it, the printed page, and the open copy it was read from.
macro_rules! cited {
    ($page:literal) => {
        concat!(
            "Kahn, I. and Milne, R. D., Benjamin Graham: The Father of Financial Analysis, ",
            "Occasional Paper Number 5, The Financial Analysts Research Foundation, 1977, its ",
            "section \"An Hour with Mr. Graham\", Hartman L. Butler's conversation with Graham ",
            "at La Jolla on March 6, 1976, printed page ",
            $page,
            ", read from ",
            "https://rpc.cfainstitute.org/sites/default/files/-/media/documents/book/",
            "rf-publication/1977/rf-v1977-n1-4731-pdf.pdf",
        )
    };
}

/// Where Graham says whom the rules are for: groups of stocks, and no one
/// company.
pub(crate) const GRAHAM_METHOD_CITED: &str = cited!("36");

/// Where the earnings rule stands.
pub(crate) const GRAHAM_EARNINGS_RULE_CITED: &str = cited!("37");

/// Where the working capital rule stands.
pub(crate) const GRAHAM_WORKING_CAPITAL_RULE_CITED: &str = cited!("38");

/// How many times the AAA yield the earnings yield must be, so that the most
/// the rule pays for a unit of earnings is one over this many times the
/// yield, before the ceiling and the floor.
///
/// Source: the copy's printed page 37, "I want to double the interest rate in
/// terms of earnings return".
pub(crate) const GRAHAM_YIELD_MULTIPLE: &str = "2";

/// The most the rule pays for a unit of earnings, at any yield.
///
/// Source: the copy's printed page 37, "A maximum multiple of 10 even when
/// interest rates are under five percent".
pub(crate) const GRAHAM_MULTIPLE_CEILING: &str = "10";

/// The least the rule pays for a unit of earnings, at any yield.
///
/// Source: the copy's printed page 37, "a maximum multiple of 7 times even
/// when interest rates are above seven percent".
pub(crate) const GRAHAM_MULTIPLE_FLOOR: &str = "7";

/// The fraction of working capital the working capital rule pays, over
/// [`GRAHAM_WORKING_CAPITAL_DENOMINATOR`]. Two-thirds is held exactly, as two
/// and three, and never as a decimal.
///
/// Source: the copy's printed page 38, "if you buy stocks at two-thirds of the
/// working capital value".
pub(crate) const GRAHAM_WORKING_CAPITAL_NUMERATOR: &str = "2";

/// The fraction of working capital the working capital rule pays, under
/// [`GRAHAM_WORKING_CAPITAL_NUMERATOR`].
///
/// Source: the copy's printed page 38, "if you buy stocks at two-thirds of the
/// working capital value".
pub(crate) const GRAHAM_WORKING_CAPITAL_DENOMINATOR: &str = "3";
