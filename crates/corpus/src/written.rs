//! What a pass tells store of a write's time: `pass <n> at <RFC 3339 time>`,
//! which names the run that wrote the rows.

use std::time::SystemTime;

use vfi_fetch::ledger::Pass;

use crate::moment::moment_of;

/// `pass <n> at` the moment, in UTC to the second, as RFC 3339 §5.6's
/// `date-time` writes it.
pub(crate) fn at(pass: Pass, moment: SystemTime) -> String {
    format!("pass {} at {}", pass.as_number(), moment_of(moment))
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
