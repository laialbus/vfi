//! Liabilities to assets: total liabilities as a fraction of total assets, at
//! one instant.
//!
//! Both are balances `canonical-concepts` v2 states at an instant and applies
//! to every kind, so the metric reads one row and no other period.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::words::{Part, Sentence};

/// Total assets are zero, and no fraction of zero is defined.
pub(super) const ZERO_TOTAL_ASSETS: &str = "zero_total_assets";

pub(super) const ZERO_TOTAL_ASSETS_SAID: Sentence = Sentence {
    name: ZERO_TOTAL_ASSETS,
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

pub(super) const LIABILITIES_TO_ASSETS: Derivation = Derivation {
    entry: Entry {
        name: "liabilities_to_assets",
        meaning: "Total liabilities over total assets at the period's end: the fraction of \
                  what the business holds that is owed to others.",
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Instant,
        inputs: &[Concept::TotalLiabilities, Concept::TotalAssets],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_TOTAL_ASSETS],
    },
    readings: &[None, None],
    derived: liabilities_to_assets,
};

fn liabilities_to_assets(computing: &Computing) -> Result<Number, Reasons> {
    let [total_liabilities, total_assets] = read(computing, &LIABILITIES_TO_ASSETS)?;
    in_one_currency(&[&read_at(computing, &LIABILITIES_TO_ASSETS)])?;
    total_liabilities
        .divided(&total_assets)
        .ok_or_else(|| declined(ZERO_TOTAL_ASSETS))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::LIABILITIES_TO_ASSETS;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &LIABILITIES_TO_ASSETS.entry;
        assert_eq!(entry.name, "liabilities_to_assets");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Instant);
        assert_eq!(
            entry.inputs,
            [Concept::TotalLiabilities, Concept::TotalAssets]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_total_assets",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
