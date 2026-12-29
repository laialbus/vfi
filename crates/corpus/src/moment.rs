//! A moment of the machine's calendar as the text this crate writes it in:
//! the day it falls on in UTC, and the moment to the second. The arithmetic
//! from a moment to a date stands here and nowhere else in the crate.
//!
//! Nothing here reads a clock. A caller hands in the moment it read, so the
//! rule can be held over stated moments.

use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_DAY: i64 = 86_400;
const SECONDS_PER_HOUR: i64 = 3_600;
const SECONDS_PER_MINUTE: i64 = 60;

/// The day `moment` falls on in UTC, as RFC 3339 §5.6's `full-date`.
///
/// This is the rule for the day a list is made, which a ranking's request
/// carries as its as-of date: "the day the pass completed, in UTC, read from
/// the machine's clock". The pass tool and the shell's door both read the day
/// through it.
pub fn day_of(moment: SystemTime) -> String {
    let (year, month, day) = civil(seconds_of(moment).div_euclid(SECONDS_PER_DAY));
    format!("{year:04}-{month:02}-{day:02}")
}

/// `moment` in UTC to the second, as RFC 3339 §5.6's `date-time`.
pub fn moment_of(moment: SystemTime) -> String {
    let seconds = seconds_of(moment);
    let (year, month, day) = civil(seconds.div_euclid(SECONDS_PER_DAY));
    let of_day = seconds.rem_euclid(SECONDS_PER_DAY);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        of_day / SECONDS_PER_HOUR,
        of_day % SECONDS_PER_HOUR / SECONDS_PER_MINUTE,
        of_day % SECONDS_PER_MINUTE
    )
}

/// The whole seconds from the epoch to `moment`, rounded down.
fn seconds_of(moment: SystemTime) -> i64 {
    match moment.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
        Err(before) => {
            let before = before.duration();
            let whole = i64::try_from(before.as_secs()).unwrap_or(i64::MAX);
            -whole - i64::from(before.subsec_nanos() > 0)
        }
    }
}

/// The proleptic Gregorian date `days` after 1970-01-01: `civil_from_days`
/// from Howard Hinnant, "chrono-Compatible Low-Level Date Algorithms".
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}
