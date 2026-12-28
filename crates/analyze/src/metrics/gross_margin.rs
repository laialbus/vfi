//! Gross margin: gross profit as a fraction of revenue, over one period.
//!
//! Both are flows `canonical-concepts` v2 states at a duration, so the metric
//! reads one row and no other period. A filer whose kind `gross_profit` does
//! not apply to is absent with `input_not_applicable`, and a negative gross
//! profit is a value that gives a negative figure.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Shape, Unit, ZERO_REVENUE, declined, read};
use crate::arithmetic::Number;
use crate::words::Part;

pub(super) const GROSS_MARGIN: Derivation = Derivation {
    entry: Entry {
        name: "gross_margin",
        meaning: "Gross profit over revenue for the period: the fraction of each unit of \
                  revenue left once the cost of producing what was sold is met.",
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::GrossProfit, Concept::Revenue],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_REVENUE],
    },
    readings: &[None, None],
    derived: gross_margin,
};

fn gross_margin(computing: &Computing) -> Result<Number, Reasons> {
    let [gross_profit, revenue] = read(computing, &GROSS_MARGIN)?;
    in_one_currency(&[&read_at(computing, &GROSS_MARGIN)])?;
    gross_profit
        .divided(&revenue)
        .ok_or_else(|| declined(ZERO_REVENUE))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::GROSS_MARGIN;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &GROSS_MARGIN.entry;
        assert_eq!(entry.name, "gross_margin");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::GrossProfit, Concept::Revenue]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            ["not_in_one_currency", "zero_revenue", INPUT_NOT_A_DECIMAL]
        );
    }
}
