//! Why a price was requested for a filer and none was asked.
//!
//! Analyze's `not_asked` carries no reason, so this is the one place a user can
//! learn why. The set is closed: the seven
//! `docs/adr/which-crate-asks-for-prices-and-calls-analyze.md` lists, and the
//! eighth `docs/adr/which-currency-a-close-may-stand-beside.md` adds.

use std::sync::Arc;

use vfi_fetch::price::Unaskable;
use vfi_fetch::price::spent::Unkept;
use vfi_fetch::{Cik, Ticker, Unretrieved};

/// Why no price was asked for a filer where one was requested.
///
/// The three that fetch answered for the whole call are shared by every filer
/// in it, so they are held behind an [`Arc`] rather than copied.
#[derive(Clone, Debug)]
pub enum Unpriced {
    /// `no_ticker`: nothing was chosen, and the map lists no ticker for the
    /// filer.
    NoTicker,
    /// `several_tickers`: nothing was chosen, and the map lists more than one.
    SeveralTickers {
        /// Every ticker the map lists for the filer, in the map's order.
        listed: Vec<Ticker>,
    },
    /// `ticker_not_listed`: the chosen ticker is not one the map lists for the
    /// filer.
    TickerNotListed {
        /// The ticker chosen.
        chosen: Ticker,
        /// The ones the map does list for the filer, in its order.
        listed: Vec<Ticker>,
    },
    /// `ticker_shared`: the ticker also names another filer, chosen or not.
    TickerShared {
        /// The ticker.
        ticker: Ticker,
        /// The other filers it names, in the map's order.
        filers: Vec<Cik>,
    },
    /// `map_unretrieved`: EDGAR's map could not be read, so no price was asked
    /// in the call.
    MapUnretrieved(Arc<Unretrieved>),
    /// `record_unread`: the spent record could not be opened, so no price was
    /// asked in the call. Fetch answers an open with [`Unkept::Unread`], which
    /// names the path and the byte.
    RecordUnread(Arc<Unkept>),
    /// `unaskable`: the ask could not be made.
    Unaskable(Unaskable),
    /// `currencies_unretrieved`: Tiingo's ticker list could not be read, so no
    /// price was asked in the call.
    CurrenciesUnretrieved(Arc<Unretrieved>),
}
