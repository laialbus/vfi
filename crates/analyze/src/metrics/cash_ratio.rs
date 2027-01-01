//! Cash ratio: cash and equivalents as a ratio to current liabilities, at one
//! instant.
//!
//! Both are balances `canonical-concepts` v2 states at an instant, so the
//! metric reads one row and no other period. It reads the narrow figure alone:
//! the open-questions record leaves `short_term_investments` to net debt.
//! `cash_and_equivalents` applies to every kind and `current_liabilities` to
//! an operating filer alone, so any other kind carries the metric absent
//! naming `current_liabilities` only.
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

pub(super) const CASH_RATIO: Derivation = Derivation {
    entry: Entry {
        name: "cash_ratio",
        meaning: "Cash and cash equivalents over current liabilities at the period's end: \
                  the cash on hand for each unit the business owes within a year.",
        meaning_terms: &[
            Term::CashAndEquivalents,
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
        inputs: &[Concept::CashAndEquivalents, Concept::CurrentLiabilities],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_CURRENT_LIABILITIES],
    },
    readings: &[None, None],
    derived: cash_ratio,
};

fn cash_ratio(computing: &Computing) -> Result<Number, Reasons> {
    let [cash_and_equivalents, current_liabilities] = read(computing, &CASH_RATIO)?;
    in_one_currency(&[&read_at(computing, &CASH_RATIO)])?;
    cash_and_equivalents
        .divided(&current_liabilities)
        .ok_or_else(|| declined(ZERO_CURRENT_LIABILITIES))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::CASH_RATIO;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &CASH_RATIO.entry;
        assert_eq!(entry.name, "cash_ratio");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Instant);
        assert_eq!(
            entry.inputs,
            [Concept::CashAndEquivalents, Concept::CurrentLiabilities]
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
        let entry = &CASH_RATIO.entry;
        let used = [
            ("Cash and cash equivalents", Term::CashAndEquivalents),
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
