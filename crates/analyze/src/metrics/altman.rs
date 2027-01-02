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
//! Source: the origin and the copy `constants/altman.rs` names, and pages
//! below are that copy's. It is an archive's capture and not the live page,
//! which has answered no run.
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
//!
//! The fifth ratio, sales to total assets, is a term of the score and no
//! metric: it has no catalogue entry, and no name crosses `analyze-store`
//! for it. Stored, the record says, it "would be computed for a `bank` and an
//! `insurer`", against `docs/adr/canonical-concepts-open-questions.md`'s
//! "Altman's X₅ is unreached for both kinds.", and "The kind does not cross
//! v2, so a metric cannot decline a kind." What it costs: "The score's figure
//! cannot be re-added from the stored table". Whether it is a metric is left
//! open there by name. The copy does not show it standing alone either. Page
//! 12: "In fact, based on the univariate statistical significance test, it
//! would not have appeared at all." and "Still, there is a wide variation
//! among industries in asset turnover, and we will specify an alternative
//! model (Z”), without X5 at a later point." Page 14: "Variable X5 does not
//! show a significant difference among groups".

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;

use super::liabilities_to_assets::ZERO_TOTAL_ASSETS;
use super::market_capitalisation::market_capitalisation;
use super::reading::Reads;
use super::reading::year::year;
use super::working_capital::working_capital;
use super::{Computing, Derivation, declined, read};
use crate::arithmetic::Number;
use crate::constants::altman::{
    ALTMAN_EBIT_COEFFICIENT, ALTMAN_MARKET_VALUE_OF_EQUITY_COEFFICIENT, ALTMAN_PERCENT,
    ALTMAN_RETAINED_EARNINGS_COEFFICIENT, ALTMAN_SALES_COEFFICIENT,
    ALTMAN_WORKING_CAPITAL_COEFFICIENT,
};
use crate::terms::Term;
use crate::words::{Part, Piece, Sentence};

/// How a high figure of a ratio is read, where no passage the record quotes
/// reads one. It says what the tool holds and not what the paper says: the
/// record quotes the paper in part.
pub(super) const HIGH_NOT_KNOWN: Part = Part::Written(&[Piece::Said(
    "The passages of Altman's paper that the tool goes by do not say how to read a high figure \
     here on its own, so the tool does not know.",
)]);

/// The same of a low figure.
pub(super) const LOW_NOT_KNOWN: Part = Part::Written(&[Piece::Said(
    "The passages of Altman's paper that the tool goes by do not say how to read a low figure \
     here on its own, so the tool does not know.",
)]);

/// The copy's page 7, and the record, "What no check can see", on the sample.
pub(super) const FITTED_ON_MANUFACTURERS: Piece = Piece::Said(
    "Altman used it in a score he worked out from manufacturers, and the tool works it out for \
     companies of other trades too. ",
);

/// The record, "Sources", on the origin.
pub(super) const ONE_AUTHORS_METHOD: Piece = Piece::Said(
    ". It is one author's method. The paper that first set it out has not been opened for this \
     tool.",
);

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

pub(super) const NEGATIVE_TOTAL_ASSETS_SAID: Sentence = Sentence {
    name: NEGATIVE_TOTAL_ASSETS,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Total assets",
            of: Term::TotalAssets,
        },
        Piece::Said(" are below zero, which is no total to measure against."),
    ]),
    // The record, "The `declined` conditions".
    account: Some(Part::Written(&[
        Piece::Said(
            "What a company owns cannot add up to less than nothing, so a total below zero is no \
             total. Measured against it, a ",
        ),
        Piece::Term {
            words: "loss",
            of: Term::Loss,
        },
        Piece::Said(
            " or a shortfall would read as a surplus. The tool leaves the figure blank instead.",
        ),
    ])),
};

/// Total liabilities at the instant the year closes at are zero, and no ratio
/// to zero is defined.
pub(super) const ZERO_TOTAL_LIABILITIES: &str = "zero_total_liabilities";

pub(super) const ZERO_TOTAL_LIABILITIES_SAID: Sentence = Sentence {
    name: ZERO_TOTAL_LIABILITIES,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Total liabilities",
            of: Term::TotalLiabilities,
        },
        Piece::Said(" are zero, so there is nothing owed to measure against."),
    ]),
    // The same. For the score, the record, "The score": "No score is formed
    // over fewer than five ratios."
    account: Some(Part::Written(&[
        Piece::Said("The figure compares what a company's "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(" are worth with what the company owes, and this company's "),
        Piece::Term {
            words: "balance sheet",
            of: Term::BalanceSheet,
        },
        Piece::Said(" shows nothing owed. The blank is not a low figure. "),
        Piece::Term {
            words: "Altman's Z-score",
            of: Term::AltmanZScore,
        },
        Piece::Said(" is blank too, because it needs this comparison."),
    ])),
};

/// Total liabilities at the instant the year closes at are below zero.
///
/// The condition is the record's own decision: "a total below zero is no
/// total, and X4 over it would be a market value over no claim, with the
/// divisor's sign."
pub(super) const NEGATIVE_TOTAL_LIABILITIES: &str = "negative_total_liabilities";

pub(super) const NEGATIVE_TOTAL_LIABILITIES_SAID: Sentence = Sentence {
    name: NEGATIVE_TOTAL_LIABILITIES,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Total liabilities",
            of: Term::TotalLiabilities,
        },
        Piece::Said(" are below zero, which is no total to measure against."),
    ]),
    // The record, "The `declined` conditions", and for the score "The score".
    account: Some(Part::Written(&[
        Piece::Said(
            "What a company owes cannot add up to less than nothing, so a total below zero is no \
             total. Measured against it, the figure would come out below zero whatever the ",
        ),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(" are worth. The tool leaves it blank instead, and "),
        Piece::Term {
            words: "Altman's Z-score",
            of: Term::AltmanZScore,
        },
        Piece::Said(" with it, because the score needs this comparison."),
    ])),
};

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

/// The fifth ratio: sales, which are revenue, over total assets. Revenue of
/// zero or below is a value, and no condition is asked of it.
///
/// Source: the copy's page 9, "X5 = sales/total assets, and".
pub(super) fn sales_to_total_assets(
    revenue: &Number,
    total_assets: &Number,
) -> Result<Number, Reasons> {
    over_total_assets(revenue, total_assets)
}

/// The score: the sum of the five ratios, given in formula order, each times
/// its coefficient, the first four first made percentages and the fifth left
/// as times. Every operation is exact, and a score below zero is a value.
///
/// Source: the copy's page 9, "The final discriminant function is as follows:"
/// and "Z = 0.012X1 + 0.014X2 + 0.033X3 + 0.006X4 +0.999X5", where, page 10,
/// "Z = overall index." Nothing is added to the sum, page 10: "Note that the
/// model does not contain a constant (Y-intercept) term."
///
/// For the percentages, page 12: "Due to the original computer format
/// arrangement, variables X1 through X4 must be calculated as absolute
/// percentage values." The sentence that opens at the foot of that page, "For
/// instance, the firm whose net working capital to total assets (X1) is 10%",
/// runs on at the head of page 13, "should be included as 10.0% and not 0.10."
/// For the fifth, page 13: "Only variable X5 (sales to total assets) should be
/// expressed in a different manner: that is, a S/TA ratio of 200% should be
/// included as 2.0."
pub(super) fn z_score(
    working_capital_ratio: &Number,
    retained_earnings_ratio: &Number,
    ebit_ratio: &Number,
    market_value_of_equity_ratio: &Number,
    sales_ratio: &Number,
) -> Number {
    let constant =
        |characters| Number::read(characters).expect("a constant is in the reading grammar");
    let percent = constant(ALTMAN_PERCENT);
    let weighted = |coefficient, ratio: &Number| constant(coefficient).times(ratio);
    let weighted_percentage =
        |coefficient, ratio: &Number| weighted(coefficient, &percent.times(ratio));

    weighted_percentage(ALTMAN_WORKING_CAPITAL_COEFFICIENT, working_capital_ratio)
        .plus(&weighted_percentage(
            ALTMAN_RETAINED_EARNINGS_COEFFICIENT,
            retained_earnings_ratio,
        ))
        .plus(&weighted_percentage(ALTMAN_EBIT_COEFFICIENT, ebit_ratio))
        .plus(&weighted_percentage(
            ALTMAN_MARKET_VALUE_OF_EQUITY_COEFFICIENT,
            market_value_of_equity_ratio,
        ))
        .plus(&weighted(ALTMAN_SALES_COEFFICIENT, sales_ratio))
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
    use vfi_contracts::canonical_concepts::Concept;

    use super::{NEGATIVE_TOTAL_ASSETS, NEGATIVE_TOTAL_LIABILITIES, ZERO_TOTAL_LIABILITIES};
    use super::{sales_to_total_assets, z_score};
    use crate::arithmetic::Number;
    use crate::metrics::DERIVATIONS;
    use crate::metrics::{Unit, declined};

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
                "altman_market_value_of_equity_to_total_liabilities",
                "altman_z_score"
            ]
        );
    }

    fn number(characters: &str) -> Number {
        Number::read(characters).expect("a decimal")
    }

    /// 1500 over 1000 is 1.5, and −1500 over it −1.5.
    #[test]
    fn the_fifth_ratio_is_revenue_over_total_assets_at_zero_and_below_too() {
        for (revenue, ratio) in [("1500", "1.5"), ("0", "0"), ("-1500", "-1.5")] {
            assert_eq!(
                sales_to_total_assets(&number(revenue), &number("1000")),
                Ok(number(ratio)),
                "{revenue}"
            );
        }
    }

    #[test]
    fn the_fifth_ratio_asks_the_two_conditions_of_its_divisor() {
        for (total_assets, condition) in [
            ("0", "zero_total_assets"),
            ("-1000", "negative_total_assets"),
        ] {
            assert_eq!(
                sales_to_total_assets(&number("0"), &number(total_assets)),
                Err(declined(condition)),
                "{total_assets}"
            );
        }
    }

    /// Each ratio at one beside four at zero gives its own weight, which is a
    /// hundred times its coefficient for the first four alone.
    #[test]
    fn each_ratio_has_its_own_weight_and_nothing_is_added_to_the_sum() {
        for (ratios, score) in [
            (["0", "0", "0", "0", "0"], "0"),
            (["1", "0", "0", "0", "0"], "1.2"),
            (["0", "1", "0", "0", "0"], "1.4"),
            (["0", "0", "1", "0", "0"], "3.3"),
            (["0", "0", "0", "1", "0"], "0.6"),
            (["0", "0", "0", "0", "1"], "0.999"),
        ] {
            let [first, second, third, fourth, fifth] = ratios.map(number);
            assert_eq!(
                z_score(&first, &second, &third, &fourth, &fifth),
                number(score),
                "{ratios:?}"
            );
        }
    }

    #[test]
    fn the_four_ratios_are_fractions_of_one_and_the_score_alone_is_a_discriminant_score() {
        let stating = |unit: Unit| -> Vec<&str> {
            DERIVATIONS
                .iter()
                .filter(|derivation| derivation.entry.unit == unit)
                .map(|derivation| derivation.entry.name)
                .collect()
        };
        assert_eq!(stating(Unit::DiscriminantScore), ["altman_z_score"]);
        let fractions = stating(Unit::FractionOfOne);
        for ratio in [
            "altman_working_capital_to_total_assets",
            "altman_retained_earnings_to_total_assets",
            "altman_ebit_to_total_assets",
            "altman_market_value_of_equity_to_total_liabilities",
        ] {
            assert!(fractions.contains(&ratio), "{ratio}");
        }
    }

    #[test]
    fn no_altman_entry_is_named_for_a_common_claim_or_reads_the_preferred_one() {
        for derivation in DERIVATIONS {
            let entry = &derivation.entry;
            if entry.name.contains("altman") {
                assert!(!entry.name.contains("common"), "{}", entry.name);
                assert!(!entry.name.contains("per_share"), "{}", entry.name);
                assert!(
                    !entry.inputs.contains(&Concept::PreferredEquity),
                    "{}",
                    entry.name
                );
            }
        }
    }

    #[test]
    fn no_entry_is_named_for_working_capital_or_for_sales_to_total_assets() {
        for derivation in DERIVATIONS {
            let name = derivation.entry.name;
            assert_ne!(name, "working_capital");
            assert!(!name.contains("sales_to_total_assets"), "{name}");
        }
    }
}
