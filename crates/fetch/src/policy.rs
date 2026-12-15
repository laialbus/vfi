//! What each source publishes about being accessed, and the one place this crate
//! says it.
//!
//! No limit here is this crate's decision. EDGAR's rate and declaration are read
//! off the page it publishes them on —
//! <https://www.sec.gov/search-filings/edgar-search-assistance/accessing-edgar-data>
//! — and Tiingo's limits off <https://www.tiingo.com/about/pricing>, read
//! 2026-09-30 and recorded in `docs/adr/price-provider.md`. A rate that is nearly
//! right reads exactly like one that is right until the source starts refusing,
//! and by then the run that guessed is long over.

use std::fmt;
use std::time::Duration;

/// The maximum access rate EDGAR publishes: ten requests a second, "regardless
/// of the number of machines used to submit requests".
///
/// That clause is the whole reason [`crate::Pace`] is one shared thing rather
/// than one per caller. The source counts what arrives at it, not who sent it,
/// so a bound each caller keeps for itself is ten bounds and ten times the rate.
pub const MAX_REQUESTS_PER_SECOND: u32 = 10;

/// The least time between two requests leaving, which is the rate above said
/// the other way round. Derived rather than written down beside it: two
/// spellings of one number is how the two come apart.
pub const MINIMUM_SPACING: Duration = spacing(MAX_REQUESTS_PER_SECOND, Duration::from_secs(1));

/// The free tier's "Max Requests Per Hour".
pub const TIINGO_REQUESTS_PER_HOUR: u32 = 50;

/// The free tier's "Max Requests Per Day", counted over [`TIINGO_DAILY_WINDOW`].
pub const TIINGO_REQUESTS_PER_DAY: usize = 1000;

/// The free tier's "Unique Symbols per Month", counted over
/// [`TIINGO_MONTHLY_WINDOW`].
pub const TIINGO_SYMBOLS_PER_MONTH: usize = 500;

/// The least time between two requests to Tiingo.
pub const TIINGO_MINIMUM_SPACING: Duration = spacing(TIINGO_REQUESTS_PER_HOUR, HOUR);

/// The trailing window the daily limit is counted over.
///
/// The page does not say whether a day is a calendar day or a rolling one. Every
/// calendar day, in any time zone, is a 24-hour window, so this holds either way.
pub const TIINGO_DAILY_WINDOW: Duration = HOUR.saturating_mul(24);

/// The trailing window the monthly limit is counted over.
///
/// The page does not say which kind of month it means either. Every calendar
/// month, and every 30-day rolling window, fits inside 31 days.
pub const TIINGO_MONTHLY_WINDOW: Duration = HOUR.saturating_mul(24 * 31);

const HOUR: Duration = Duration::from_secs(60 * 60);

/// The least time between two requests that keeps `requests` to a `window`.
const fn spacing(requests: u32, window: Duration) -> Duration {
    // Rounded up where the division does not come out even. A spacing rounded
    // down is a rate above the published one, and slower is the direction to be
    // wrong in.
    Duration::from_nanos((window.as_nanos() as u64).div_ceil(requests as u64))
}

/// The header a client declares itself in, spelled once.
pub const DECLARATION_HEADER: &str = "User-Agent";

/// Who is asking, as the source requires it be told.
///
/// EDGAR asks a client to "declare your traffic by updating your user agent to
/// include company specific information". Company specific information is the
/// user's and not the engine's — it names them and carries a way to reach them
/// — so it arrives as a parameter and is never a literal here.
///
/// What this type adds is that the two values which would be a declaration in
/// name only cannot be made into one. Both are refused where they are given
/// rather than where they are sent, because the answer to either is a 403 from
/// the source, which reads like a filing that is not there.
#[derive(Clone, Debug)]
pub struct Declaration(String);

impl Declaration {
    /// Take `who` as the declaration every request will carry, if it is one.
    pub fn new(who: &str) -> Result<Self, Undeclared> {
        if who.trim().is_empty() {
            return Err(Undeclared {
                why: "it names nobody, and an undeclared tool is what this exists to avoid being",
            });
        }
        if !who.is_ascii() {
            return Err(Undeclared {
                why: "a header value outside ASCII is one no two clients agree on the bytes of",
            });
        }
        if who.bytes().any(|byte| byte.is_ascii_control()) {
            return Err(Undeclared {
                why: "a control character in a header value is where a second header would begin",
            });
        }

        Ok(Self(who.to_owned()))
    }

    /// The declaration, as the user wrote it.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Why a declaration was refused. Nothing was sent under it, because an
/// [`crate::Egress`] is not built without one.
#[derive(Debug)]
pub struct Undeclared {
    /// What was wrong with it.
    pub why: &'static str,
}

impl fmt::Display for Undeclared {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a declaration to send, because {}", self.why)
    }
}

impl std::error::Error for Undeclared {}

#[cfg(test)]
mod tests {
    use super::{
        Declaration, HOUR, MAX_REQUESTS_PER_SECOND, MINIMUM_SPACING, TIINGO_MINIMUM_SPACING,
        TIINGO_REQUESTS_PER_HOUR,
    };
    use std::time::Duration;

    /// The spacing against the rate it comes from, in the terms the source
    /// publishes: whatever the rate is set to, that many requests spaced this
    /// far apart take at least a second.
    #[test]
    fn the_spacing_is_the_published_rate_said_the_other_way() {
        assert!(
            MINIMUM_SPACING * MAX_REQUESTS_PER_SECOND >= Duration::from_secs(1),
            "{MAX_REQUESTS_PER_SECOND} requests {MINIMUM_SPACING:?} apart fit inside a second"
        );
    }

    #[test]
    fn tiingos_spacing_is_its_hourly_limit_said_the_other_way() {
        assert!(
            TIINGO_MINIMUM_SPACING * TIINGO_REQUESTS_PER_HOUR >= HOUR,
            "{TIINGO_REQUESTS_PER_HOUR} requests {TIINGO_MINIMUM_SPACING:?} apart fit inside an hour"
        );
        assert_eq!(TIINGO_MINIMUM_SPACING, Duration::from_secs(72));
    }

    #[test]
    fn a_declaration_is_carried_as_it_was_given() {
        let who = "VFI vfi@example.invalid";

        assert_eq!(Declaration::new(who).expect("names somebody").as_str(), who);
    }

    /// Each of these would be sent as a declaration and is one in name only.
    /// The first two name nobody. The third is two headers, the second of them
    /// written by whoever supplied the value rather than by this crate. The last
    /// is bytes the transport underneath decides the meaning of.
    #[test]
    fn what_would_not_declare_anybody_is_not_a_declaration() {
        for who in [
            "",
            "   ",
            "VFI\r\nX-Forwarded-For: 10.0.0.1",
            "VFI Café vfi@example.invalid",
        ] {
            assert!(
                Declaration::new(who).is_err(),
                "{who:?} was taken as a declaration"
            );
        }
    }
}
