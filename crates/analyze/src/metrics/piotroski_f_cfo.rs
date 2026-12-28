//! Piotroski's F_CFO: one where cash flow from operations over a year, scaled
//! by total assets at the instant the year opens at, is above zero, and zero
//! otherwise. The signal is formed in `piotroski.rs`, which cites its source,
//! and is stated over a year as `docs/adr/piotroski-signals-and-score.md`
//! fixes it. It reads the year alone, and nothing of the year before.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::piotroski::{ZERO_OPENING_TOTAL_ASSETS, f_cfo, over_a_year};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::words::Part;

pub(super) const PIOTROSKI_F_CFO: Derivation = Derivation {
    entry: Entry {
        name: "piotroski_f_cfo",
        meaning: "One where cash flow from operations over a year divided by total assets at \
                  the instant it opens at is above zero; zero otherwise.",
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::Signals,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::OperatingCashFlow, Concept::TotalAssets],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            ZERO_OPENING_TOTAL_ASSETS,
        ],
    },
    readings: &[None, Some(Reading::Opening)],
    derived: piotroski_f_cfo,
};

fn piotroski_f_cfo(computing: &Computing) -> Result<Number, Reasons> {
    let [operating_cash_flow, opening_total_assets] = over_a_year(computing, &PIOTROSKI_F_CFO)?;
    f_cfo(&operating_cash_flow, &opening_total_assets)
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::PIOTROSKI_F_CFO;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PIOTROSKI_F_CFO.entry;
        assert_eq!(entry.name, "piotroski_f_cfo");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "One where cash flow from operations over a year divided by total assets at the \
             instant it opens at is above zero; zero otherwise."
        );
        assert_eq!(entry.unit, Unit::Signals);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [Concept::OperatingCashFlow, Concept::TotalAssets]
        );
        assert_eq!(PIOTROSKI_F_CFO.readings, [None, Some(Reading::Opening)]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "zero_opening_total_assets",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
