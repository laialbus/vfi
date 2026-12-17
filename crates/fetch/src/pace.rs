//! How fast requests may leave, and the clock that says when.
//!
//! [`Pace`] holds one source's turn queue. Every request takes a turn before it
//! is sent and turns are handed out that source's spacing apart, so the rate the
//! source sees is the rate it publishes however many callers there are — which
//! is the point, since the published limit is over the source and not over any
//! one of them. Callers share a `Pace` by cloning it: a clone is another handle
//! on the same queue, and a second `Pace` for one source is a second allowance
//! nobody granted.
//!
//! Which source is in the type, as what that source's requests carry: a
//! `Pace<ApiKey>` is Tiingo's prices', a `Pace<Unnamed>` Tiingo's published
//! files' and a `Pace` EDGAR's, so the chokepoint of one cannot be built over
//! the pace of another.
//!
//! The clock is a parameter for the same reason storage is an interface: a
//! bound that can only be watched by waiting for it can only be proved by
//! spending the time, and a proof that costs real seconds is one somebody later
//! deletes rather than waits for.

use std::marker::PhantomData;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::egress::{ApiKey, Unnamed};
use crate::policy::{self, Declaration};

/// What time it is, to whatever this is a pace against.
///
/// Monotonic by contract, in both methods: [`Clock::now`] never goes backward,
/// and [`Clock::wait_until`] returns no sooner than the moment it is given. A
/// clock that broke either would hand out turns in the past, which is a rate
/// without a bound.
pub trait Clock: Send + Sync {
    /// What time it is now.
    fn now(&self) -> Instant;

    /// Return no sooner than `moment`, and at once if it has passed.
    fn wait_until(&self, moment: Instant);
}

/// The clock the machine has, and the one every pace uses that is not a test.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn wait_until(&self, moment: Instant) {
        let remaining = moment.saturating_duration_since(Instant::now());
        if !remaining.is_zero() {
            thread::sleep(remaining);
        }
    }
}

/// One source's rate limit, as one thing several callers hold at once.
///
/// Cloning shares it. Everything a clone knows lives behind the one `Arc`, so
/// two handles cannot each think they are first.
pub struct Pace<C = Declaration>(Arc<Turns>, PhantomData<fn() -> C>);

// Written out because a derived one would ask that `C` be `Clone`, and a key is
// not.
impl<C> Clone for Pace<C> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0), PhantomData)
    }
}

struct Turns {
    clock: Box<dyn Clock>,
    spacing: Duration,
    /// The moment the next turn may be taken, or `None` while none has been and
    /// nothing holds the first. Nothing is owed before the first request: a pace
    /// built at startup and used an hour later does not hold that request back.
    next: Mutex<Option<Instant>>,
}

impl Pace {
    /// EDGAR's pace against `clock`.
    pub fn new(clock: impl Clock + 'static) -> Self {
        Self::spaced(clock, policy::MINIMUM_SPACING)
    }

    /// EDGAR's pace against the machine's clock.
    pub fn system() -> Self {
        Self::new(SystemClock)
    }
}

impl Pace<ApiKey> {
    /// Tiingo's pace against `clock`.
    pub fn tiingo(clock: impl Clock + 'static) -> Self {
        Self::spaced(clock, policy::TIINGO_MINIMUM_SPACING)
    }
}

impl Pace<Unnamed> {
    /// The pace of Tiingo's published files against `clock`.
    ///
    /// No page read gives a rate for that host, so it takes the one Tiingo
    /// states for its prices. It is a pace of its own, so a request for a file
    /// takes no turn a price request is owed.
    pub fn tiingo_media(clock: impl Clock + 'static) -> Self {
        Self::spaced(clock, policy::TIINGO_MINIMUM_SPACING)
    }
}

impl<C> Pace<C> {
    /// Private, so that no caller makes a pace at a rate no source published.
    fn spaced(clock: impl Clock + 'static, spacing: Duration) -> Self {
        let turns = Turns {
            clock: Box::new(clock),
            spacing,
            next: Mutex::new(None),
        };
        Self(Arc::new(turns), PhantomData)
    }

    /// Let no turn come before `moment`, which is on this pace's own clock.
    ///
    /// It only ever holds back: a turn already owed later than `moment` stays
    /// where it is.
    pub fn hold_until(&self, moment: Instant) {
        let mut next = self.next();
        *next = (*next).max(Some(moment));
    }

    /// What time it is on this pace's own clock, the one [`Pace::hold_until`]
    /// takes a moment on.
    pub(crate) fn now(&self) -> Instant {
        self.0.clock.now()
    }

    /// Take the next turn, and hold the caller until it comes.
    ///
    /// The turn is taken under the lock and waited out from outside it. That
    /// order is what makes the bound hold under callers arriving at once: each
    /// one leaves with a turn nobody else has, in the order they arrived, and
    /// the waits then overlap instead of queueing behind each other.
    pub(crate) fn release(&self) {
        self.0.clock.wait_until(self.take_turn());
    }

    fn take_turn(&self) -> Instant {
        let mut next = self.next();

        let now = self.0.clock.now();
        let turn = match *next {
            Some(owed) if owed > now => owed,
            _ => now,
        };
        *next = Some(turn + self.0.spacing);

        turn
    }

    fn next(&self) -> MutexGuard<'_, Option<Instant>> {
        // A panic under this lock cannot leave half an instant behind, so a
        // poisoned lock is still a lock over a good value. Refusing here would
        // stop every later request over a panic somewhere else.
        self.0.next.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::{Clock, Pace};
    use crate::policy::{MINIMUM_SPACING, TIINGO_MINIMUM_SPACING};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    /// A clock that stands still until something waits on it. What a turn is
    /// worth is proved from outside the crate, over the seam a caller uses;
    /// this is here for the one thing that seam cannot show, which is what a
    /// pace does with time that passed while nobody was asking.
    #[derive(Clone)]
    struct Held(Arc<Mutex<Instant>>);

    impl Clock for Held {
        fn now(&self) -> Instant {
            *self.0.lock().expect("no case here panics under this lock")
        }

        fn wait_until(&self, moment: Instant) {
            let mut now = self.0.lock().expect("no case here panics under this lock");
            if moment > *now {
                *now = moment;
            }
        }
    }

    /// Time passing is not a turn saved up. A pace that went an hour unused
    /// owes the next request nothing, and owes the one after it the spacing
    /// from then rather than from an hour ago — otherwise an idle stretch buys
    /// a burst, and a burst is what the source is counting.
    #[test]
    fn a_turn_nobody_took_is_not_saved_up() {
        let held = Held(Arc::new(Mutex::new(Instant::now())));
        let pace = Pace::new(held.clone());

        pace.take_turn();
        let later = held.now() + MINIMUM_SPACING * 100;
        held.wait_until(later);

        assert_eq!(pace.take_turn(), later);
        assert_eq!(pace.take_turn(), later + MINIMUM_SPACING);
    }

    #[test]
    fn a_turn_from_one_source_costs_the_others_nothing() {
        let held = Held(Arc::new(Mutex::new(Instant::now())));
        let start = held.now();
        let edgar = Pace::new(held.clone());
        let tiingo = Pace::tiingo(held.clone());
        let media = Pace::tiingo_media(held);

        for nth in 0..3 {
            assert_eq!(media.take_turn(), start + TIINGO_MINIMUM_SPACING * nth);
            assert_eq!(tiingo.take_turn(), start + TIINGO_MINIMUM_SPACING * nth);
            assert_eq!(edgar.take_turn(), start + MINIMUM_SPACING * nth);
        }
    }

    #[test]
    fn a_fresh_pace_is_held_until_the_moment_it_is_told() {
        let held = Held(Arc::new(Mutex::new(Instant::now())));
        let moment = held.now() + Duration::from_secs(42);
        let pace = Pace::tiingo(held.clone());

        pace.hold_until(moment);
        pace.release();

        assert_eq!(held.now(), moment);
        assert_eq!(pace.take_turn(), moment + TIINGO_MINIMUM_SPACING);
    }

    #[test]
    fn a_moment_already_past_holds_nothing() {
        let held = Held(Arc::new(Mutex::new(Instant::now())));
        let past = held.now();
        let now = past + Duration::from_secs(1);
        held.wait_until(now);
        let pace = Pace::tiingo(held);

        pace.hold_until(past);

        assert_eq!(pace.take_turn(), now);
    }

    #[test]
    fn a_moment_before_the_owed_turn_brings_it_no_closer() {
        let held = Held(Arc::new(Mutex::new(Instant::now())));
        let start = held.now();
        let pace = Pace::tiingo(held);
        pace.take_turn();

        pace.hold_until(start + Duration::from_secs(1));

        assert_eq!(pace.take_turn(), start + TIINGO_MINIMUM_SPACING);
    }
}
