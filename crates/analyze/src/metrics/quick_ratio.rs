//! Quick ratio: current assets less inventory as a ratio to current
//! liabilities, at one instant.
//!
//! All three are balances `canonical-concepts` v2 states at an instant and
//! applies to an operating filer alone, so the metric reads one row and no
//! other period. Inventory is not a term that contributes nothing where it is
//! absent: an `inventory` a silence reading set to zero is a value of zero,
//! and the ratio then equals the current ratio. A negative difference is a
//! value that gives a negative figure.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Shape, Unit, ZERO_CURRENT_LIABILITIES, declined, read};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::Part;

pub(super) const QUICK_RATIO: Derivation = Derivation {
    entry: Entry {
        name: "quick_ratio",
        meaning: "Current assets less inventory over current liabilities at the period's \
                  end: what the business could turn into cash within a year without \
                  selling its stock, for each unit it owes within one.",
        meaning_terms: &[
            Term::CurrentAssets,
            Term::Inventory,
            Term::CurrentLiabilities,
            Term::PeriodEnd,
        ],
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Instant,
        inputs: &[
            Concept::CurrentAssets,
            Concept::Inventory,
            Concept::CurrentLiabilities,
        ],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_CURRENT_LIABILITIES],
    },
    readings: &[None, None, None],
    derived: quick_ratio,
};

fn quick_ratio(computing: &Computing) -> Result<Number, Reasons> {
    let [current_assets, inventory, current_liabilities] = read(computing, &QUICK_RATIO)?;
    in_one_currency(&[&read_at(computing, &QUICK_RATIO)])?;
    current_assets
        .minus(&inventory)
        .divided(&current_liabilities)
        .ok_or_else(|| declined(ZERO_CURRENT_LIABILITIES))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::QUICK_RATIO;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &QUICK_RATIO.entry;
        assert_eq!(entry.name, "quick_ratio");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Instant);
        assert_eq!(
            entry.inputs,
            [
                Concept::CurrentAssets,
                Concept::Inventory,
                Concept::CurrentLiabilities
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_current_liabilities",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &QUICK_RATIO.entry;
        let used = [
            ("Current assets", Term::CurrentAssets),
            ("inventory", Term::Inventory),
            ("current liabilities", Term::CurrentLiabilities),
            ("period's end", Term::PeriodEnd),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
