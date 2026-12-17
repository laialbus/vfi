//! Which close answers a date asked, whichever source published the rows.
//!
//! Why a close may be only so old, and why the limit is fetch's, is
//! `docs/adr/how-old-a-close-may-be.md`.

use std::collections::BTreeMap;

use vfi_contracts::fetch_analyze::Reason;

use super::date::Date;

/// The most calendar days a close may be older than the date it answers.
///
/// No source fixes this number. It is sized by when the New York exchanges
/// shut, so that no ordinary closing trips it: a weekend leaves a close two
/// days old, and a holiday beside one three. The longest they have closed
/// inside [`LONGEST_RANGE_YEARS`](super::tiingo::LONGEST_RANGE_YEARS) is 11 to
/// 16 September 2001, whose last day is six days after the close before it.
/// An older close means no trade for at least eight days
/// in a row, five weekdays running, which is a stopped or halted share and not
/// a closed market.
///
/// It is one value for two uses: a request starts this far before the
/// earliest date asked, and [`last_close`] refuses a close older than this. So
/// every close the limit allows is in range, and whether a date gets a price
/// does not depend on what else was asked.
pub(super) const LONGEST_CLOSE_AGE_DAYS: u32 = 7;

/// The last trading day on or before `asked` and what `days` holds for it, if
/// that day is no more than [`LONGEST_CLOSE_AGE_DAYS`] before `asked`, or why
/// `asked` has no close.
pub(super) fn last_close<D>(days: &BTreeMap<Date, D>, asked: Date) -> Result<(Date, &D), Reason> {
    let Some((&traded, day)) = days.range(..=asked).next_back() else {
        return Err(Reason::NoClose {});
    };
    if traded < asked.days_before(LONGEST_CLOSE_AGE_DAYS) {
        return Err(Reason::CloseTooOld {
            last_traded: traded.to_string().into(),
        });
    }
    Ok((traded, day))
}
