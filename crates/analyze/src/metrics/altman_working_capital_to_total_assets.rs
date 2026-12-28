//! Altman's first ratio: working capital, which is current assets less current
//! liabilities, as a fraction of total assets, each balance at the instant a
//! year closes at. The ratio is formed in `altman.rs`, which cites its source,
//! and is stated over a year as `docs/adr/altman-z-score.md` fixes it.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::altman::{NEGATIVE_TOTAL_ASSETS, over_a_year, working_capital_to_total_assets};
use super::liabilities_to_assets::ZERO_TOTAL_ASSETS;
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::words::Part;

pub(super) const ALTMAN_WORKING_CAPITAL_TO_TOTAL_ASSETS: Derivation = Derivation {
    entry: Entry {
        name: "altman_working_capital_to_total_assets",
        meaning: "Altman's first ratio, as a fraction of one: current assets less current \
                  liabilities, over total assets, each at the instant the year closes at.",
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[
            Concept::CurrentAssets,
            Concept::CurrentLiabilities,
            Concept::TotalAssets,
        ],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            ZERO_TOTAL_ASSETS,
            NEGATIVE_TOTAL_ASSETS,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
        ],
    },
    readings: &[
        Some(Reading::Closing),
        Some(Reading::Closing),
        Some(Reading::Closing),
    ],
    derived: altman_working_capital_to_total_assets,
};

fn altman_working_capital_to_total_assets(computing: &Computing) -> Result<Number, Reasons> {
    let [current_assets, current_liabilities, total_assets] =
        over_a_year(computing, &ALTMAN_WORKING_CAPITAL_TO_TOTAL_ASSETS)?;
    in_one_currency(&[&read_at(computing, &ALTMAN_WORKING_CAPITAL_TO_TOTAL_ASSETS)])?;
    working_capital_to_total_assets(&current_assets, &current_liabilities, &total_assets)
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::ALTMAN_WORKING_CAPITAL_TO_TOTAL_ASSETS;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &ALTMAN_WORKING_CAPITAL_TO_TOTAL_ASSETS.entry;
        assert_eq!(entry.name, "altman_working_capital_to_total_assets");
        assert!(!entry.name.contains("common"));
        assert!(!entry.name.contains("per_share"));
        assert_eq!(
            entry.meaning,
            "Altman's first ratio, as a fraction of one: current assets less current \
             liabilities, over total assets, each at the instant the year closes at."
        );
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [
                Concept::CurrentAssets,
                Concept::CurrentLiabilities,
                Concept::TotalAssets
            ]
        );
        assert_eq!(
            ALTMAN_WORKING_CAPITAL_TO_TOTAL_ASSETS.readings,
            [
                Some(Reading::Closing),
                Some(Reading::Closing),
                Some(Reading::Closing)
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_total_assets",
                "negative_total_assets",
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
