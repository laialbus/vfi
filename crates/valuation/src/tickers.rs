//! The ticker list's side of a price request: the transport it is asked
//! through and the pace that request takes its turn from. The list is asked for
//! with no key, so the key never reaches this file.

use std::sync::Arc;

use vfi_fetch::price::{TickerList, ticker_list};
use vfi_fetch::{Clock, Pace, Transport, Unnamed};

use crate::reason::Unpriced;

/// Where Tiingo's ticker list is asked for. It is read once per call that asks
/// prices, and dropped at return.
pub struct Tickers<L> {
    transport: L,
    pace: Pace<Unnamed>,
}

impl<L: Transport> Tickers<L> {
    /// Ask through `transport`, at a pace of the list's own against `clock`.
    pub fn new(transport: L, clock: impl Clock + 'static) -> Self {
        Self {
            transport,
            pace: Pace::tiingo_media(clock),
        }
    }

    /// The list, read for this call, or why no price is asked in it.
    pub(crate) fn read(self) -> Result<TickerList, Unpriced> {
        ticker_list(self.transport, self.pace)
            .map_err(|unretrieved| Unpriced::CurrenciesUnretrieved(Arc::new(unretrieved)))
    }
}
