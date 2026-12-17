//! Tiingo's side of a price request: the key, the transport and the clock its
//! pace reads. This is the crate's one file that names the key's type.

use vfi_fetch::price::{TickerList, Tiingo};
use vfi_fetch::{ApiKey, Clock, Pace, Transport};

/// What a call asks Tiingo with. One provider and one pace are built from it
/// per call, and dropped at return.
pub struct Quotes<T, C> {
    transport: T,
    key: Option<ApiKey>,
    clock: C,
}

impl<T: Transport, C: Clock + 'static> Quotes<T, C> {
    /// Ask through `transport` under `key`, which the shell holds, at a pace
    /// against `clock`.
    pub fn new(transport: T, key: Option<ApiKey>, clock: C) -> Self {
        Self {
            transport,
            key,
            clock,
        }
    }

    /// The call's provider, over a fresh pace, reading the closes' currency
    /// from `tickers`. The provider seeds that pace from the spent record on
    /// each ask.
    pub(crate) fn provider(self, tickers: TickerList) -> Tiingo<T> {
        Tiingo::new(self.transport, self.key, Pace::tiingo(self.clock), tickers)
    }
}
