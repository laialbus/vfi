//! The earlier dates a filer's prices are asked at.

use vfi_contracts::canonical_concepts::{History, Period};
use vfi_fetch::price::Date;

/// Every period end `history` holds that reads as a date no later than
/// `valuation`: an instant's date or a duration's end, as written.
///
/// An end after the valuation date is left out because an ask refuses it as an
/// earlier date, and an end that does not read because an ask refuses that too.
/// Analyze answers either with `date_not_asked`.
pub(crate) fn earlier(history: &History, valuation: Date) -> Vec<&str> {
    history
        .periods()
        .iter()
        .map(|row| match row.period() {
            Period::Instant { at } => &**at,
            Period::Duration { end, .. } => &**end,
        })
        .filter(|end| Date::read(end).is_some_and(|date| date <= valuation))
        .collect()
}
