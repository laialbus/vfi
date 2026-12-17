//! Tiingo's end-of-day prices: one ask as one request, inside the free tier's
//! allowance, and the answer read.
//!
//! The order a request goes through is "One ask, in order" in
//! `docs/adr/price-allowance-between-sessions.md`, and the limits it is held to
//! are the ones [`crate::policy`] states.

mod answer;

use std::collections::BTreeSet;
use std::fmt::Write;
use std::time::{Duration, SystemTime};

use vfi_contracts::fetch_analyze::Reason;

use super::ask::Ask;
use super::close::LONGEST_CLOSE_AGE_DAYS;
use super::date::Date;
use super::provider::{Answers, PriceProvider};
use super::spent::{Entry, SpentRecord};
use super::tickers::TickerList;
use crate::egress::{ApiKey, Egress, Response, Transport};
use crate::funnel::Calendar;
use crate::hosts::TIINGO_HOST;
use crate::pace::Pace;
use crate::policy::{
    TIINGO_DAILY_WINDOW, TIINGO_MINIMUM_SPACING, TIINGO_MONTHLY_WINDOW, TIINGO_REQUESTS_PER_DAY,
    TIINGO_SYMBOLS_PER_MONTH,
};
use crate::source::Source;

/// What [`Reason::AllowanceSpent`] calls the daily limit on requests.
pub const REQUESTS_PER_DAY: &str = "requests_per_day";

/// What [`Reason::AllowanceSpent`] calls the monthly limit on distinct tickers.
pub const SYMBOLS_PER_MONTH: &str = "symbols_per_month";

/// How far back from the valuation date a request may reach.
///
/// `docs/adr/price-provider.md` budgets about 2 MB for a company in a month.
/// Thirty years of 252 trading days, at the 255 bytes a row
/// `sessions/2026-12-14-lead.md` measured, is about 1.9 MB.
const LONGEST_RANGE_YEARS: u16 = 30;

/// The one status whose body is prices.
const OK: u16 = 200;

/// Tiingo, asked under one user's key.
pub struct Tiingo<T> {
    /// Where requests leave, or why there is no key to send one under.
    egress: Result<Egress<T, ApiKey>, Reason>,
    /// The list the closes' currency is read from.
    tickers: TickerList,
}

/// What came of sending one ask.
enum Reply {
    /// The source answered 200.
    Answered {
        /// The body, unread.
        body: Vec<u8>,
        /// The request it answers.
        source: Source,
    },
    /// There is no body, for this reason.
    Absent(Reason),
}

impl<T: Transport> Tiingo<T> {
    /// Ask through `transport` under `key`, at `pace`, which is the one shared
    /// by everything asking under that key, and read the closes' currency from
    /// `tickers`.
    ///
    /// This is the one public way to Tiingo's chokepoint, so a request sent
    /// there is on a spent record before it leaves. The chokepoint cannot be
    /// built around it:
    ///
    /// ```compile_fail,E0624
    /// # use vfi_fetch::price::{TickerList, Tiingo};
    /// # use vfi_fetch::{ApiKey, Egress, Pace, SystemClock, Transport};
    /// fn built<T: Transport>(transport: T, key: ApiKey, tickers: TickerList) {
    ///     let _ = Egress::tiingo(transport, key, Pace::tiingo(SystemClock));
    /// }
    /// ```
    ///
    /// Nor can this be built over EDGAR's pace:
    ///
    /// ```compile_fail,E0308
    /// # use vfi_fetch::price::{TickerList, Tiingo};
    /// # use vfi_fetch::{ApiKey, Egress, Pace, SystemClock, Transport};
    /// fn built<T: Transport>(transport: T, key: ApiKey, tickers: TickerList) {
    ///     let _ = Tiingo::new(transport, Some(key), Pace::system(), tickers);
    /// }
    /// ```
    ///
    /// What compiles differs from each only in the call:
    ///
    /// ```
    /// # use vfi_fetch::price::{TickerList, Tiingo};
    /// # use vfi_fetch::{ApiKey, Egress, Pace, SystemClock, Transport};
    /// fn built<T: Transport>(transport: T, key: ApiKey, tickers: TickerList) {
    ///     let _ = Tiingo::new(transport, Some(key), Pace::tiingo(SystemClock), tickers);
    /// }
    /// ```
    pub fn new(transport: T, key: Option<ApiKey>, pace: Pace<ApiKey>, tickers: TickerList) -> Self {
        let egress = match key {
            None => Err(Reason::NoKey {}),
            Some(key) => {
                Egress::tiingo(transport, key, pace).map_err(|_| Reason::KeyNotAHeaderValue {})
            }
        };
        Self { egress, tickers }
    }
}

impl<T: Transport> PriceProvider for Tiingo<T> {
    /// The one request `ask` is sent as, and its body read, or the reason there
    /// is no body for every date and for the split list. Either way, beside
    /// them, the currency the list states for the closes answered.
    fn ask(&mut self, ask: &Ask, spent: &mut dyn SpentRecord, wall: &dyn Calendar) -> Answers {
        match self.send(ask, spent, wall) {
            Reply::Answered { body, source } => {
                answer::read(&body, ask, start(ask), &source, &self.tickers)
            }
            Reply::Absent(reason) => Answers::absent(ask, &reason, &self.tickers),
        }
    }
}

impl<T: Transport> Tiingo<T> {
    /// Send `ask` as one request once its turn comes, if what `spent` holds
    /// leaves the allowance room for it.
    ///
    /// The request's entry is in `spent` before the request leaves. `wall` is
    /// what that entry is stamped from and what `spent` is counted against.
    fn send(&mut self, ask: &Ask, spent: &mut dyn SpentRecord, wall: &dyn Calendar) -> Reply {
        let egress = match &mut self.egress {
            Ok(egress) => egress,
            Err(reason) => return Reply::Absent(reason.clone()),
        };

        let ticker = one_segment(ask.ticker().as_str());
        let now = wall.now();
        let month = spent.after(now - TIINGO_MONTHLY_WINDOW);

        if let Some(allowance) = exhausted(&month, &ticker, now) {
            return Reply::Absent(Reason::AllowanceSpent {
                allowance: Box::from(allowance),
            });
        }

        let pace = egress.pace();
        pace.hold_until(pace.now() + owed(&month, now));

        let url = url(&ticker, ask);
        let response = egress.fetch_noting(&url, || {
            // An entry that did not land still counts in the record's own view,
            // and the request is sent all the same.
            let _ = spent.record(Entry::new(wall.now(), &ticker, TIINGO_HOST));
        });

        match response {
            Ok(Response { status: OK, body }) => Reply::Answered {
                body,
                source: Source::new(&url),
            },
            Ok(Response { status, .. }) => Reply::Absent(Reason::Refused { status }),
            Err(error) => Reply::Absent(Reason::Unreachable {
                why: error.to_string().into(),
            }),
        }
    }
}

/// The allowance with no room at `now` for a request for `ticker`, where `month`
/// is every entry inside the monthly window.
fn exhausted(month: &[Entry], ticker: &str, now: SystemTime) -> Option<&'static str> {
    let day_began = now - TIINGO_DAILY_WINDOW;
    let in_day = month.iter().filter(|entry| entry.left() > day_began);
    if in_day.count() >= TIINGO_REQUESTS_PER_DAY {
        return Some(REQUESTS_PER_DAY);
    }

    let tickers: BTreeSet<_> = month.iter().map(Entry::ticker).collect();
    if tickers.len() >= TIINGO_SYMBOLS_PER_MONTH && !tickers.contains(ticker) {
        return Some(SYMBOLS_PER_MONTH);
    }

    None
}

/// How long after `now` the next request may leave, going by the newest of
/// `entries`.
fn owed(entries: &[Entry], now: SystemTime) -> Duration {
    let Some(newest) = entries.iter().map(Entry::left).max() else {
        return Duration::ZERO;
    };
    match now.duration_since(newest) {
        Ok(passed) => TIINGO_MINIMUM_SPACING.saturating_sub(passed),
        // Stamped later than now: the clock was set back, so how long ago that
        // request left is unknown, and one spacing is the most it can owe.
        Err(_) => TIINGO_MINIMUM_SPACING,
    }
}

/// The one request whose range covers the dates `ask` names.
fn url(ticker: &str, ask: &Ask) -> String {
    let start = start(ask);
    let end = ask.valuation_date();
    format!("https://{TIINGO_HOST}/tiingo/daily/{ticker}/prices?startDate={start}&endDate={end}")
}

/// The first day of the range asked for `ask`. The last is its valuation date.
fn start(ask: &Ask) -> Date {
    let end = ask.valuation_date();
    let earliest = ask.earlier_dates().next().unwrap_or(end);
    earliest
        .days_before(LONGEST_CLOSE_AGE_DAYS)
        .max(end.years_before(LONGEST_RANGE_YEARS))
}

/// `ticker` with everything but RFC 3986's unreserved characters
/// percent-encoded, so that nothing in it ends the path segment it is put in.
fn one_segment(ticker: &str) -> String {
    let mut segment = String::with_capacity(ticker.len());
    for byte in ticker.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            segment.push(char::from(byte));
        } else {
            write!(segment, "%{byte:02X}").expect("a String takes what is written to it");
        }
    }
    segment
}
