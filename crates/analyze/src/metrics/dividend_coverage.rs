//! Dividend coverage: how many times net income covers dividends paid, over
//! one period, in the total form.
//!
//! Both are flows `canonical-concepts` v2 states at a duration and applies to
//! every kind of filer, so the metric reads one row and no other period.
//! `dividends_paid` is cash paid to every class of shareholder, so this is an
//! all-holder measure. A `dividends_paid` a silence reading set to zero is a
//! value of zero, a period in which nothing was paid, and nothing is a
//! multiple of it, so the coverage is then declined. A net loss is a value
//! that gives a negative figure.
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

/// Dividends paid are zero, and nothing is a multiple of zero.
const ZERO_DIVIDENDS_PAID: &str = "zero_dividends_paid";

pub(super) const ZERO_DIVIDENDS_PAID_SAID: Sentence = Sentence {
    name: ZERO_DIVIDENDS_PAID,
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

pub(super) const DIVIDEND_COVERAGE: Derivation = Derivation {
    entry: Entry {
        name: "dividend_coverage",
        meaning: "Net income over dividends paid for the period: the times the period's \
                  profit covers the cash paid to shareholders of every class.",
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::NetIncome, Concept::DividendsPaid],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_DIVIDENDS_PAID],
    },
    readings: &[None, None],
    derived: dividend_coverage,
};

fn dividend_coverage(computing: &Computing) -> Result<Number, Reasons> {
    let [net_income, dividends_paid] = read(computing, &DIVIDEND_COVERAGE)?;
    in_one_currency(&[&read_at(computing, &DIVIDEND_COVERAGE)])?;
    net_income
        .divided(&dividends_paid)
        .ok_or_else(|| declined(ZERO_DIVIDENDS_PAID))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DIVIDEND_COVERAGE;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_COVERAGE.entry;
        assert_eq!(entry.name, "dividend_coverage");
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::NetIncome, Concept::DividendsPaid]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_dividends_paid",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
