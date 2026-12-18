//! What a pass tells store of a write's time: `pass <n> at <RFC 3339 time>`,
//! which names the run that wrote the rows.

use std::time::{SystemTime, UNIX_EPOCH};

use vfi_fetch::ledger::Pass;

const SECONDS_PER_DAY: i64 = 86_400;

/// `pass <n> at` the moment, in UTC to the second, as RFC 3339 §5.6's
/// `date-time` writes it.
pub(crate) fn at(pass: Pass, moment: SystemTime) -> String {
    let seconds = match moment.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_secs()).unwrap_or(i64::MAX),
        Err(before) => {
            let before = before.duration();
            let whole = i64::try_from(before.as_secs()).unwrap_or(i64::MAX);
            -whole - i64::from(before.subsec_nanos() > 0)
        }
    };
    let (year, month, day) = civil(seconds.div_euclid(SECONDS_PER_DAY));
    let of_day = seconds.rem_euclid(SECONDS_PER_DAY);
    format!(
        "pass {} at {year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        pass.as_number(),
        of_day / 3600,
        of_day % 3600 / 60,
        of_day % 60,
    )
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

#[cfg(test)]
mod tests {
    use std::time::{Duration, UNIX_EPOCH};

    use super::at;
    use vfi_fetch::ledger::Pass;

    #[test]
    fn a_write_is_named_by_its_pass_and_its_moment_in_utc() {
        let cases = [
            (0, "pass 7 at 1970-01-01T00:00:00Z"),
            (951_782_400, "pass 7 at 2000-02-29T00:00:00Z"),
            (1_767_225_599, "pass 7 at 2025-12-31T23:59:59Z"),
            (1_898_553_600, "pass 7 at 2030-03-01T00:00:00Z"),
        ];
        for (seconds, written) in cases {
            assert_eq!(
                at(Pass::new(7), UNIX_EPOCH + Duration::from_secs(seconds)),
                written
            );
        }
        assert_eq!(
            at(Pass::new(7), UNIX_EPOCH - Duration::from_millis(1)),
            "pass 7 at 1969-12-31T23:59:59Z"
        );
    }
}
