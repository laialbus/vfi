//! The unadjusted close at the valuation date over Graham's working capital
//! buying point at an instant. Its form, its instant and its conditions are
//! `docs/adr/graham-simple-criteria.md`'s, under the method version. It
//! carries no threshold: the 1 a screen compares it with is M6's.
//!
//! It is built on [`GRAHAM_WORKING_CAPITAL_BUYING_POINT`]: it reads the
//! point's three balances as the point reads them, and its divisor is the
//! point [`buying_point`] forms, with the point's reasons where there is none.
//! So two-thirds enters in one place, the point's file.
//!
//! It asks what `price_to_common_book` asks, in that order: the three
//! balances and the price read side by side, neither stopping the other,
//! then the close, then the point's conditions. So the point's conditions are
//! asked only where all four reads gave numbers, and a negative working
//! capital beside no price, or beside a close of zero, gives the price read's
//! reason or `non_positive_close` alone. E is the instant's date.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;

use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::graham_working_capital_buying_point::{
    GRAHAM_WORKING_CAPITAL_BUYING_POINT, NEGATIVE_WORKING_CAPITAL, ZERO_WORKING_CAPITAL,
    buying_point,
};
use super::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::words::Part;

pub(super) const PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT: Derivation = Derivation {
    entry: Entry {
        name: "price_to_graham_working_capital_buying_point",
        meaning: "The unadjusted close at the valuation date over Graham's working capital \
                  buying point at an instant. At 1 or below, the price is at or under the point.",
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Instant,
        inputs: GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry.inputs,
        conditions: &[
            NON_POSITIVE_CLOSE,
            NON_POSITIVE_SHARES_OUTSTANDING,
            ZERO_WORKING_CAPITAL,
            NEGATIVE_WORKING_CAPITAL,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: GRAHAM_WORKING_CAPITAL_BUYING_POINT.readings,
    derived: price_to_graham_working_capital_buying_point,
};

/// The three balances and the price read side by side, then the close, then
/// the point and the one division.
fn price_to_graham_working_capital_buying_point(computing: &Computing) -> Result<Number, Reasons> {
    let ([shares_outstanding, current_assets, current_liabilities], close) = beside_the_close(
        read(computing, &GRAHAM_WORKING_CAPITAL_BUYING_POINT),
        computing.close_at_valuation_date_beside(&read_at(
            computing,
            &GRAHAM_WORKING_CAPITAL_BUYING_POINT,
        )),
    )?;
    if close.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_CLOSE));
    }
    let point = buying_point(&shares_outstanding, &current_assets, &current_liabilities)?;
    Ok(close.divided(&point).expect("the point is above zero"))
}

#[cfg(test)]
mod tests {
    use super::PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::graham_working_capital_buying_point::GRAHAM_WORKING_CAPITAL_BUYING_POINT;
    use crate::metrics::reading::currency::NOT_IN_ONE_CURRENCY;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::{DERIVATIONS, Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry;
        assert_eq!(entry.name, "price_to_graham_working_capital_buying_point");
        assert_eq!(
            entry.meaning,
            "The unadjusted close at the valuation date over Graham's working capital buying \
             point at an instant. At 1 or below, the price is at or under the point."
        );
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Instant);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "non_positive_close",
                "non_positive_shares_outstanding",
                "zero_working_capital",
                "negative_working_capital",
                "share_basis_date_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// The close first, then the point's conditions in the point's order,
    /// then the share-basis rule's. The one-currency rule is the point's
    /// alone: beside an answered close both balances already hold its code.
    #[test]
    fn its_conditions_hold_the_points_in_the_points_order() {
        let ratio = PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT
            .entry
            .conditions;
        let point: Vec<&str> = GRAHAM_WORKING_CAPITAL_BUYING_POINT
            .entry
            .conditions
            .iter()
            .copied()
            .filter(|condition| *condition != NOT_IN_ONE_CURRENCY)
            .collect();
        assert_eq!(ratio[1..=point.len()], point);
        assert!(!ratio.contains(&NOT_IN_ONE_CURRENCY));
    }

    #[test]
    fn its_inputs_and_readings_are_the_points() {
        let ratio = &PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT;
        let point = &GRAHAM_WORKING_CAPITAL_BUYING_POINT;
        assert_eq!(ratio.entry.inputs, point.entry.inputs);
        assert_eq!(ratio.readings, point.readings);
    }

    #[test]
    fn only_the_ratio_asks_the_share_basis_rule() {
        let ratio = &PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry;
        let point = &GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry;
        assert!(ratio.conditions.contains(&SHARE_BASIS_DATE_NOT_A_DATE));
        assert!(!point.conditions.contains(&SHARE_BASIS_DATE_NOT_A_DATE));
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| {
                derivation.entry.name == PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry.name
            })
            .count();
        assert_eq!(named, 1);
    }
}
