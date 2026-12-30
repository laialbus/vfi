//! The numbers Altman's Z-score cannot do without: the coefficient of each of
//! his five ratios, and the hundred that makes a percentage of each of the
//! first four. Why these, and where each enters the score, is
//! `docs/adr/altman-z-score.md`'s, under the method version.
//!
//! Each is held as the characters the copy prints and read through
//! `Number::read`, as a setting's preset is, so each is exactly the number on
//! the page and can be compared with its citation by eye. The `literals` gate
//! does not read a string's contents, so a coefficient written as characters
//! anywhere else is seen by review alone.
//!
//! Source: the origin and the copy `cited` names, once, for these comments and
//! for the source a reader is shown. The origin is not read from the
//! workspace. The copy is the author's own restatement, and the source of
//! every constant here, read from the Internet Archive's capture of the
//! author's page taken 2024-07-17: 54 pages, 134,818 bytes, sha256
//! `cc9acbf25f3618afcd39820689d5950eeebaec478fea71e4d8d513fd7f763074`. A
//! quotation is located by its page's place in the file, the title page being
//! page 1. Subscripts are extracted on the line, so the copy's X₁ reads `X1`.
//!
//! The copy prints the function twice, and these are page 9's, which it calls
//! final. The specification not taken is page 13's: "Over the years many
//! individuals have found that a more convenient specification of the model is
//! of the form: Z = 1.2X1 + 1.4X2 + 3.3X3 + 0.6X4 + 1.0X5.", "Using this
//! formula, one inserts the more commonly written percentage, for example,
//! 0.10 for 10%, for the first four variables (X1-X4) and rounds the last
//! coefficient off to equal 1.0 (from 0.99)." and "The last variable continues
//! to be written in terms of number of times." Page 13 says of the two: "The
//! scores for individual firms and related group classification and cutoff
//! scores remain identical." They do not, wherever sales are not zero: page
//! 13's score is higher by one thousandth of the fifth ratio. Both statements
//! are recorded, and neither is corrected.
//!
//! Page 25 prints the fourth coefficient a third way, in page 13's scale:
//! "note, for instance, the coefficient for X1 went from 1.2 to 0.7", and X4
//! "showed a coefficient change to 0.42 from 0.6001". So the printed
//! coefficients may be rounded from an estimate the copy does not print, and
//! the score is exact over what is printed. Whether the restatement prints
//! what the paper of 1968 printed is seen by nobody here.

/// Where a passage of the restatement stands: the open copy it was read from,
/// its page, and the origin as its record names it.
macro_rules! cited {
    ($page:literal) => {
        concat!(
            "Altman, E. I., \"Predicting Financial Distress of Companies: Revisiting the Z-Score ",
            "and ZETA® Models\", Stern School of Business, New York University, July 2000, page ",
            $page,
            " of the file, read from ",
            "https://web.archive.org/web/20240717121208id_/",
            "https://pages.stern.nyu.edu/~ealtman/Zscores.pdf",
            "; his own restatement of \"Financial Ratios, Discriminant Analysis and the ",
            "Prediction of Corporate Bankruptcy\", The Journal of Finance 23(4), 1968, pp. ",
            "589–609, which has not been opened for this tool",
        )
    };
}

/// Where the sample the function was fitted on is described.
pub(crate) const ALTMAN_SAMPLE_CITED: &str = cited!("7");

/// Where the function and its five ratios are defined.
pub(crate) const ALTMAN_FUNCTION_CITED: &str = cited!("9");

/// Where the caution on retained earnings stands.
pub(crate) const ALTMAN_RETAINED_EARNINGS_CITED: &str = cited!("10");

/// Where what the fourth ratio shows is said.
pub(crate) const ALTMAN_MARKET_VALUE_OF_EQUITY_CITED: &str = cited!("11");

/// Where the score's direction is said.
pub(crate) const ALTMAN_DIRECTION_CITED: &str = cited!("14");

/// Where the cut-off the author advocates, and how often the score was right,
/// are said.
pub(crate) const ALTMAN_CUT_OFF_CITED: &str = cited!("18");

/// Where the zone of ignorance is defined.
pub(crate) const ALTMAN_ZONE_OF_IGNORANCE_CITED: &str = cited!("20");

/// What the first ratio, working capital to total assets as a percentage, is
/// multiplied by.
///
/// Source: the copy's page 9, "Z = 0.012X1 + 0.014X2 + 0.033X3 + 0.006X4
/// +0.999X5", and "X1 = working capital/total assets,".
pub(crate) const ALTMAN_WORKING_CAPITAL_COEFFICIENT: &str = "0.012";

/// What the second ratio, retained earnings to total assets as a percentage,
/// is multiplied by.
///
/// Source: the copy's page 9, "Z = 0.012X1 + 0.014X2 + 0.033X3 + 0.006X4
/// +0.999X5", and "X2 = retained earnings/total assets,".
pub(crate) const ALTMAN_RETAINED_EARNINGS_COEFFICIENT: &str = "0.014";

/// What the third ratio, EBIT to total assets as a percentage, is multiplied
/// by.
///
/// Source: the copy's page 9, "Z = 0.012X1 + 0.014X2 + 0.033X3 + 0.006X4
/// +0.999X5", and "X3 = earnings before interest and taxes/total assets,".
pub(crate) const ALTMAN_EBIT_COEFFICIENT: &str = "0.033";

/// What the fourth ratio, the market value of equity to total liabilities as a
/// percentage, is multiplied by.
///
/// Source: the copy's page 9, "Z = 0.012X1 + 0.014X2 + 0.033X3 + 0.006X4
/// +0.999X5", and "X4 = market value equity/book value of total liabilities,".
pub(crate) const ALTMAN_MARKET_VALUE_OF_EQUITY_COEFFICIENT: &str = "0.006";

/// What the fifth ratio, sales to total assets as times and no percentage, is
/// multiplied by.
///
/// Source: the copy's page 9, "Z = 0.012X1 + 0.014X2 + 0.033X3 + 0.006X4
/// +0.999X5", and "X5 = sales/total assets, and".
pub(crate) const ALTMAN_SALES_COEFFICIENT: &str = "0.999";

/// What turns each of the first four ratios from a fraction of one into the
/// percentage the function takes. It is the method's factor and not a scale
/// between units: "no figure is written scaled by it".
///
/// Source: the copy sets ten against a tenth, in the sentence that opens at
/// the foot of page 12, "For instance, the firm whose net working capital to
/// total assets (X1) is 10%", and runs on at the head of page 13, "should be
/// included as 10.0% and not 0.10."; and page 13, "0.10 for 10%".
pub(crate) const ALTMAN_PERCENT: &str = "100";

/// The cut-off the author advocates for the score, which a screen or a
/// ranking may take as a bound. Which side of it a user keeps, and whether
/// the bound is inclusive, is the user's: the pages
/// `docs/adr/altman-z-score.md` quotes do not say whether the number itself
/// lies in the zone. Where a cut-off stands is that record's, and that a
/// ranking offers it is `docs/adr/how-a-ranking-scores-and-orders-companies.md`'s.
///
/// Source: the copy's page 18, "I advocate using the lower bond of the
/// zone-of-ignorance (1.81) as a more realistic cutoff Z-Score than the score
/// 2.675."
pub(crate) const ALTMAN_ZONE_OF_IGNORANCE_LOWER_BOUND: &str = "1.81";

#[cfg(test)]
mod tests {
    use super::{
        ALTMAN_EBIT_COEFFICIENT, ALTMAN_MARKET_VALUE_OF_EQUITY_COEFFICIENT, ALTMAN_PERCENT,
        ALTMAN_RETAINED_EARNINGS_COEFFICIENT, ALTMAN_SALES_COEFFICIENT,
        ALTMAN_WORKING_CAPITAL_COEFFICIENT, ALTMAN_ZONE_OF_IGNORANCE_LOWER_BOUND,
    };
    use crate::arithmetic::Number;

    fn number(characters: &str) -> Number {
        Number::read(characters).expect("a decimal")
    }

    #[test]
    fn each_constant_is_exactly_the_number_its_characters_state() {
        for (constant, thousandths) in [
            (ALTMAN_WORKING_CAPITAL_COEFFICIENT, "12"),
            (ALTMAN_RETAINED_EARNINGS_COEFFICIENT, "14"),
            (ALTMAN_EBIT_COEFFICIENT, "33"),
            (ALTMAN_MARKET_VALUE_OF_EQUITY_COEFFICIENT, "6"),
            (ALTMAN_SALES_COEFFICIENT, "999"),
            (ALTMAN_PERCENT, "100000"),
        ] {
            assert_eq!(
                Some(number(constant)),
                number(thousandths).divided(&number("1000")),
                "{constant}"
            );
        }
    }

    #[test]
    fn a_hundred_times_each_of_the_first_four_is_page_13s_number_and_the_fifth_is_0_999() {
        for (coefficient, product) in [
            (ALTMAN_WORKING_CAPITAL_COEFFICIENT, "1.2"),
            (ALTMAN_RETAINED_EARNINGS_COEFFICIENT, "1.4"),
            (ALTMAN_EBIT_COEFFICIENT, "3.3"),
            (ALTMAN_MARKET_VALUE_OF_EQUITY_COEFFICIENT, "0.6"),
        ] {
            assert_eq!(
                &*number(ALTMAN_PERCENT).times(&number(coefficient)).written(),
                product
            );
        }
        assert_eq!(&*number(ALTMAN_SALES_COEFFICIENT).written(), "0.999");
    }

    #[test]
    fn the_zone_of_ignorances_lower_bound_is_exactly_page_18s_number() {
        assert_eq!(
            Some(number(ALTMAN_ZONE_OF_IGNORANCE_LOWER_BOUND)),
            number("181").divided(&number("100"))
        );
    }
}
