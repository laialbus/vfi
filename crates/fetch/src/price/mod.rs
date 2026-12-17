//! Market prices: what the source is asked, and what asking has cost.
//!
//! An [`Ask`] names a ticker and the dates wanted of it, and a
//! [`PriceProvider`] answers it with a price or an absence for each date and
//! with the split list, in the fetch → analyze contract's own types. [`Tiingo`]
//! is the one provider: it sends an ask as one request and reads the answer.
//! [`spent`] is the record of every request sent, kept so that a free
//! tier's allowance holds by count across sessions rather than by the source
//! refusing. [`ticker_list`] reads the list of every ticker the source prices,
//! which is where [`TickerList::currency`] finds the currency of its closes.
//!
//! Code here sits where a key is held, and the `secrets` gate reads it as
//! such. [`spent`] is the one directory under it that keeps a file, and it
//! never names the key's type.

mod ask;
mod close;
mod date;
mod provider;
pub mod spent;
mod tickers;
mod tiingo;

pub use ask::{Ask, Unaskable};
pub use date::Date;
pub use provider::{Answers, PriceProvider};
pub use tickers::{CloseCurrency, TickerList, Unstated, ticker_list};
pub use tiingo::{REQUESTS_PER_DAY, SYMBOLS_PER_MONTH, Tiingo};
