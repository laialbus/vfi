//! Altman's fourth ratio: market capitalisation as a fraction of total
//! liabilities, the count and the liabilities each at the instant the year
//! closes at. The ratio is formed in `altman.rs`, which names its source and
//! cites its form, and is stated over a year as `docs/adr/altman-z-score.md`
//! fixes it. Pages below are that source's, as `altman.rs` locates them.
//!
//! The one ratio of Altman's that reads a price. Page 18: "The majority of
//! increase in average Z-Scores was due to the dramatic climb in stock prices
//! and its impact on X4." Page 22 says "the original model is only applicable
//! to publicly traded entities (since X1 requires stock price data)", which
//! the record calls a slip: by page 9's definitions the ratio that needs a
//! price is X4.
//!
//! The price is the close at the valuation date, which is the record's own
//! decision, the copy stating no date. Where it is absent nothing stands in
//! for it, a book value of equity included: the sentence that opens at the
//! foot of page 22, "And, to be perfectly correct, the Z-Score model is a
//! publicly traded firm model and ad hoc", runs on at the head of page 25,
//! "adjustments are not scientifically valid.", page 23 holding a table and
//! page 24 nothing the extraction gives.
//!
//! A fraction of one and no multiple: the copy writes the ratio as a
//! percentage. Page 13, Table 1, gives the two groups' means for X4 as
//! `40.1%` and `247.7%`.
//!
//! What no check can see:
//!
//! - The count is the closing instant's and the close the valuation date's,
//!   so the market value of equity is no value the market stated at the
//!   balance sheet's date. The figure moves with the close, as page 18 says
//!   above, and an old year's ratio stands beside today's close with nothing
//!   to mark it.
//! - The operating lease obligation is inside `total_liabilities`, which the
//!   copy's sample predates.
//! - The ratio is computed for a `bank`, an `insurer` and an
//!   `investment_company`, whose liabilities are mostly deposits or reserves
//!   and which have no score.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::altman::{
    NEGATIVE_TOTAL_LIABILITIES, ZERO_TOTAL_LIABILITIES, market_value_of_equity_to_total_liabilities,
};
use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::reading::{read_at, reads};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::words::Part;

pub(super) const ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES: Derivation = Derivation {
    entry: Entry {
        name: "altman_market_value_of_equity_to_total_liabilities",
        meaning: "Altman's fourth ratio, as a fraction of one: market capitalisation, the \
                  unadjusted close at the valuation date times common shares outstanding at the \
                  instant the year closes at, over total liabilities at that instant. The \
                  preferred claim is not counted.",
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::SharesOutstanding, Concept::TotalLiabilities],
        conditions: &[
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
    readings: &[Some(Reading::Closing), Some(Reading::Closing)],
    derived: altman_market_value_of_equity_to_total_liabilities,
};

fn altman_market_value_of_equity_to_total_liabilities(
    computing: &Computing,
) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let ([shares_outstanding, total_liabilities], close) = beside_the_close(
        reads(
            computing,
            &ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES,
        ),
        computing.close_at_valuation_date_beside(&read_at(
            computing,
            &ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES,
        )),
    )?;
    market_value_of_equity_to_total_liabilities(
        &close,
        &shares_outstanding,
        &total_liabilities.mean(),
    )
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES.entry;
        assert_eq!(
            entry.name,
            "altman_market_value_of_equity_to_total_liabilities"
        );
        assert!(!entry.name.contains("common"));
        assert!(!entry.name.contains("per_share"));
        assert_eq!(
            entry.meaning,
            "Altman's fourth ratio, as a fraction of one: market capitalisation, the unadjusted \
             close at the valuation date times common shares outstanding at the instant the year \
             closes at, over total liabilities at that instant. The preferred claim is not \
             counted."
        );
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [Concept::SharesOutstanding, Concept::TotalLiabilities]
        );
        assert_eq!(
            ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES.readings,
            [Some(Reading::Closing), Some(Reading::Closing)]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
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

    #[test]
    fn it_reads_neither_the_preferred_claim_nor_debt_nor_total_assets() {
        let entry = &ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES.entry;
        for unread in [
            Concept::PreferredEquity,
            Concept::ShortTermDebt,
            Concept::LongTermDebt,
            Concept::TotalAssets,
        ] {
            assert!(!entry.inputs.contains(&unread), "{unread:?}");
        }
        for unasked in ["zero_total_assets", "negative_total_assets"] {
            assert!(!entry.conditions.contains(&unasked), "{unasked}");
        }
    }
}
