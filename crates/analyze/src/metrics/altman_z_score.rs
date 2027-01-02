//! Altman's Z-score: his final discriminant function over a year, the first
//! four of his ratios as percentages and the fifth as times. The five ratios
//! and the score are formed in `altman.rs`, which names the source and cites
//! the form, and the six constants stand in `constants/altman.rs`. It is
//! stated over a year as `docs/adr/altman-z-score.md` fixes it. Pages below
//! are that source's, as `altman.rs` locates them.
//!
//! A lower score is nearer distress. Page 14: "Therefore, the greater a firm’s
//! distress potential, the lower its discriminant score."
//!
//! Its reads are the ratios' reads, each made once: total assets divide four
//! ratios and are read once, so they give one reason and not four. Each reason
//! is the one a ratio gives for the same read, and no outcome says a term was
//! absent. "No score is formed over fewer than five ratios.": the copy states
//! no term that contributes nothing, so a `reit`, a `bank`, an `insurer` and
//! an `investment_company` have none.
//!
//! The cut-offs the copy prints are thresholds a user applies to the stored
//! score under M6. They enter analyze nowhere, as no constant, no setting and
//! no metric:
//!
//! - Page 18: "I found that the Z-Score model, using a cutoff score of 2.675,
//!   was between 82% and 94% accurate." and "I advocate using the lower bond
//!   of the zone-of-ignorance (1.81) as a more realistic cutoff Z-Score than
//!   the score 2.675. The latter resulted in the lowest overall error in the
//!   original tests."
//! - Page 20: "The zone of ignorance is that range of Z-Scores where
//!   misclassification can be observed." and "Of the 14 misclassified firms in
//!   this secondary sample, 10 have Z-Scores between 1.81 and 2.67".
//! - Page 21: "just under one-third of the 66 firms in this last sample have
//!   Z-Scores within the entire overlap area".
//! - Page 22: "In each test, the Type I accuracy using a cutoff score of 2.67
//!   ranged from 82-94%".
//! - Page 23: "* Using 2.67 as cutoff score (1.81 cutoff accuracy in
//!   parenthesis)".
//!
//! The copy prints no upper bound of that zone for this model, and no `2.99`
//! on any page.
//!
//! Its two re-estimations are other scores, and neither stands in for this one
//! where a price is missing. Page 12: "At a later point, we will substitute
//! the book value of net worth for the market value in order to derive a
//! discriminant function for privately held firms (Z’) and for
//! non-manufacturers (Z”)."
//!
//! - Page 25: "Z’ = 0.717(X1) + 0.847(X2) + 3.107(X3) + 0.420(X4) +
//!   0.998(X5)". Its zone's upper bound is printed, on page 26: "Z'>2.90 =
//!   Zone II (no errors in nonbankruptcy classification):".
//! - Page 27: "Z" = 6.56 (X1)+ 3.26 (X2) + 6.72 (X3) + 1.05 (X4)" and "In the
//!   emerging market model, we added a constant term of +3.25". Page 26 calls
//!   it "a model without X1 - sales/total assets.", a slip: by page 9 that
//!   ratio is X5.
//!
//! What no page of the copy fixes, and the record decides: page 9's
//! specification over page 13's; `revenue` as v2's concept for the copy's
//! sales; the fifth ratio as a term; no cut-off in analyze; every `operating`
//! filer scored; and the unit.
//!
//! What no check can see:
//!
//! - The function was fitted on 66 manufacturers and scores an `operating`
//!   filer of any trade and size. Beside the sentences of page 7 that
//!   `altman.rs` quotes: "Group 2 consists of a paired sample of manufacturing
//!   firms chosen on a stratified random basis." and "The firms are stratified
//!   by industry and by size, with the asset size range restricted to between
//!   $1 and $25 million."
//! - The score is exact over the printed coefficients, which
//!   `constants/altman.rs` says may themselves be rounded.
//! - Each year's score is that year's statements beside today's close.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::altman::{
    NEGATIVE_TOTAL_ASSETS, NEGATIVE_TOTAL_LIABILITIES, ONE_AUTHORS_METHOD, ZERO_TOTAL_LIABILITIES,
    ebit_to_total_assets, market_value_of_equity_to_total_liabilities,
    retained_earnings_to_total_assets, sales_to_total_assets, working_capital_to_total_assets,
    z_score,
};
use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::liabilities_to_assets::ZERO_TOTAL_ASSETS;
use super::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::reading::{read_at, reads};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::constants::altman::{
    ALTMAN_CUT_OFF_CITED, ALTMAN_DIRECTION_CITED, ALTMAN_FUNCTION_CITED, ALTMAN_SAMPLE_CITED,
    ALTMAN_ZONE_OF_IGNORANCE_CITED, ALTMAN_ZONE_OF_IGNORANCE_LOWER_BOUND,
};
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece, Stated};

pub(super) const ALTMAN_Z_SCORE: Derivation = Derivation {
    entry: Entry {
        name: "altman_z_score",
        meaning: "Altman's Z-score, by his final discriminant function: 0.012, 0.014, 0.033 and \
                  0.006 times his first four ratios, each taken as a percentage, plus 0.999 \
                  times revenue for the year over total assets. The ratios are working capital, \
                  retained earnings and operating income, each over total assets, and market \
                  capitalisation, the unadjusted close at the valuation date times common shares \
                  outstanding, over total liabilities, every balance at the instant the year \
                  closes at. The preferred claim is not counted. A lower score is nearer \
                  distress.",
        meaning_terms: &[
            Term::DiscriminantFunction,
            Term::Revenue,
            Term::TotalAssets,
            Term::WorkingCapital,
            Term::RetainedEarnings,
            Term::OperatingIncome,
            Term::MarketCapitalisation,
            Term::UnadjustedClose,
            Term::ValuationDate,
            Term::SharesOutstanding,
            Term::TotalLiabilities,
            Term::Instant,
            Term::PreferredClaim,
            Term::Distress,
        ],
        // The record's own name for it, "Altman's Z-score".
        plain_name: Part::Written(&[Piece::Said("Altman's Z-score")]),
        measures: Part::Written(&[
            // The copy's page 14, "distress potential", and page 7, "The
            // bankrupt (distressed) group".
            Piece::Said("One number Altman built to tell companies near "),
            Piece::Term {
                words: "distress",
                of: Term::Distress,
            },
            Piece::Said(
                " from the rest. The distressed companies he built it from had filed for \
                 bankruptcy. ",
            ),
            // The record, "The five ratios, in formula order" and "The score".
            Piece::Said("It puts together what a company owns, owes, earns and sells, the "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" it has kept, and what its "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(" are worth. "),
            // The record, "What a metric's catalogue entry says", on the unit.
            Piece::Said(
                "It is on a scale of its own and is not a percentage, and it can be below 0.",
            ),
        ]),
        // The copy's page 14, the sentence `low` quotes, read at its other
        // end.
        high: Part::Written(&[
            Piece::Said(
                "By Altman's account, the higher the score, the less a company's potential for ",
            ),
            Piece::Term {
                words: "distress",
                of: Term::Distress,
            },
            Piece::Said("."),
        ]),
        low: Part::Written(&[
            // The copy's page 14.
            Piece::Said("Altman writes: "),
            Piece::Quoted {
                words: "Therefore, the greater a firm’s distress potential, the lower its \
                        discriminant score.",
                cited: ALTMAN_DIRECTION_CITED,
            },
            Piece::Beside(&[Term::Distress]),
            // The copy's page 18.
            Piece::Said(" The cut-off he advocates is a score of "),
            Piece::Constant(Stated::Decimal(ALTMAN_ZONE_OF_IGNORANCE_LOWER_BOUND)),
            Piece::Said(", which he calls "),
            Piece::Quoted {
                words: "the lower bond of the zone-of-ignorance",
                cited: ALTMAN_CUT_OFF_CITED,
            },
            // The copy's page 20.
            Piece::Said(". That zone is "),
            Piece::Quoted {
                words: "that range of Z-Scores where misclassification can be observed",
                cited: ALTMAN_ZONE_OF_IGNORANCE_CITED,
            },
            // The record, "The cut-offs": "For Z it prints none."
            Piece::Said(
                ": scores at which some companies were put in the wrong group. His paper gives no \
                 upper end of that range for this score.",
            ),
        ]),
        misleads: Part::Written(&[
            // The copy's page 18.
            Piece::Said(
                "The score can be wrong about a company. At one cut-off he tried, Altman found \
                 that it ",
            ),
            Piece::Quoted {
                words: "was between 82% and 94% accurate",
                cited: ALTMAN_CUT_OFF_CITED,
            },
            // The copy's page 7.
            Piece::Said(". He built it from manufacturers alone, "),
            Piece::Quoted {
                words: "66 corporations with 33 firms in each of the two groups",
                cited: ALTMAN_SAMPLE_CITED,
            },
            Piece::Said(", with "),
            Piece::Quoted {
                words: "the asset size range restricted to between $1 and $25 million",
                cited: ALTMAN_SAMPLE_CITED,
            },
            // The record, "What no check can see", on the sample.
            Piece::Said(
                ". The tool gives the score to companies of other trades and sizes too, and a \
                 retailer's ",
            ),
            Piece::Term {
                words: "sales",
                of: Term::Revenue,
            },
            Piece::Said(" raise its score for its trade alone. "),
            // The same, on the pair's dates.
            Piece::Said("The number of "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(" is from the last day of the company's year and the "),
            Piece::Term {
                words: "share price",
                of: Term::SharePrice,
            },
            Piece::Said(
                " is from the day chosen for prices, so the score moves with the share price. ",
            ),
            // The same, on the preferred claim.
            Piece::Term {
                words: "Preferred shares",
                of: Term::PreferredStock,
            },
            Piece::Said(
                " are not counted, so for a company that has them the score is lower than Altman's \
                 would be. ",
            ),
            // Follows from the definition: which period it reads, and for
            // which company it is blank.
            Piece::Said(
                "It reads one year alone. There is no score without a share price, for a company \
                 with no ",
            ),
            Piece::Term {
                words: "liabilities",
                of: Term::TotalLiabilities,
            },
            Piece::Said(", or for "),
            Piece::Term {
                words: "banks",
                of: Term::Bank,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "insurers",
                of: Term::Insurer,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "investment companies",
                of: Term::InvestmentCompany,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "real estate investment trusts",
                of: Term::Reit,
            },
            Piece::Said(", for which the tool does not read every amount it needs."),
        ]),
        source: Part::Written(&[
            // The copy's page 9.
            Piece::Said("Altman's own later paper on his score, which calls the form used here "),
            Piece::Quoted {
                words: "The final discriminant function",
                cited: ALTMAN_FUNCTION_CITED,
            },
            Piece::Beside(&[Term::DiscriminantFunction]),
            ONE_AUTHORS_METHOD,
        ]),
        unit: Unit::DiscriminantScore,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[
            Concept::CurrentAssets,
            Concept::CurrentLiabilities,
            Concept::TotalAssets,
            Concept::RetainedEarnings,
            Concept::OperatingIncome,
            Concept::SharesOutstanding,
            Concept::TotalLiabilities,
            Concept::Revenue,
        ],
        conditions: &[
            ZERO_TOTAL_ASSETS,
            NEGATIVE_TOTAL_ASSETS,
            NON_POSITIVE_CLOSE,
            NON_POSITIVE_SHARES_OUTSTANDING,
            ZERO_TOTAL_LIABILITIES,
            NEGATIVE_TOTAL_LIABILITIES,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: &[
        Some(Reading::Closing),
        Some(Reading::Closing),
        Some(Reading::Closing),
        Some(Reading::Closing),
        None,
        Some(Reading::Closing),
        Some(Reading::Closing),
        None,
    ],
    derived: altman_z_score,
};

/// The ratios are asked in formula order, so the first condition any of them
/// declines under is the score's.
fn altman_z_score(computing: &Computing) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let (
        [
            current_assets,
            current_liabilities,
            total_assets,
            retained_earnings,
            operating_income,
            shares_outstanding,
            total_liabilities,
            revenue,
        ],
        close,
    ) = beside_the_close(
        reads(computing, &ALTMAN_Z_SCORE),
        computing.close_at_valuation_date_beside(&read_at(computing, &ALTMAN_Z_SCORE)),
    )?;
    let total_assets = total_assets.mean();
    Ok(z_score(
        &working_capital_to_total_assets(
            &current_assets.mean(),
            &current_liabilities.mean(),
            &total_assets,
        )?,
        &retained_earnings_to_total_assets(&retained_earnings.mean(), &total_assets)?,
        &ebit_to_total_assets(&operating_income.mean(), &total_assets)?,
        &market_value_of_equity_to_total_liabilities(
            &close,
            &shares_outstanding,
            &total_liabilities.mean(),
        )?,
        &sales_to_total_assets(&revenue.mean(), &total_assets)?,
    ))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::ALTMAN_Z_SCORE;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &ALTMAN_Z_SCORE.entry;
        assert_eq!(entry.name, "altman_z_score");
        assert_eq!(
            entry.meaning,
            "Altman's Z-score, by his final discriminant function: 0.012, 0.014, 0.033 and 0.006 \
             times his first four ratios, each taken as a percentage, plus 0.999 times revenue \
             for the year over total assets. The ratios are working capital, retained earnings \
             and operating income, each over total assets, and market capitalisation, the \
             unadjusted close at the valuation date times common shares outstanding, over total \
             liabilities, every balance at the instant the year closes at. The preferred claim \
             is not counted. A lower score is nearer distress."
        );
        assert_eq!(entry.unit, Unit::DiscriminantScore);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [
                Concept::CurrentAssets,
                Concept::CurrentLiabilities,
                Concept::TotalAssets,
                Concept::RetainedEarnings,
                Concept::OperatingIncome,
                Concept::SharesOutstanding,
                Concept::TotalLiabilities,
                Concept::Revenue,
            ]
        );
        assert_eq!(
            ALTMAN_Z_SCORE.readings,
            [
                Some(Reading::Closing),
                Some(Reading::Closing),
                Some(Reading::Closing),
                Some(Reading::Closing),
                None,
                Some(Reading::Closing),
                Some(Reading::Closing),
                None,
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "zero_total_assets",
                "negative_total_assets",
                "non_positive_close",
                "non_positive_shares_outstanding",
                "zero_total_liabilities",
                "negative_total_liabilities",
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "share_basis_date_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &ALTMAN_Z_SCORE.entry;
        let used = [
            ("discriminant function", Term::DiscriminantFunction),
            ("revenue", Term::Revenue),
            ("total assets", Term::TotalAssets),
            ("working capital", Term::WorkingCapital),
            ("retained earnings", Term::RetainedEarnings),
            ("operating income", Term::OperatingIncome),
            ("market capitalisation", Term::MarketCapitalisation),
            ("unadjusted close", Term::UnadjustedClose),
            ("valuation date", Term::ValuationDate),
            ("common shares outstanding", Term::SharesOutstanding),
            ("total liabilities", Term::TotalLiabilities),
            ("instant", Term::Instant),
            ("preferred claim", Term::PreferredClaim),
            ("distress", Term::Distress),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
