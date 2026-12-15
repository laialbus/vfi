//! Market prices: what the source is asked, and what asking has cost.
//!
//! An [`Ask`] names a ticker and the dates wanted of it, and [`Tiingo`] sends it
//! as one request and hands back the answer's body unread, or the reason there
//! is none. [`spent`] is the record of every request sent, kept so that a free
//! tier's allowance holds by count across sessions rather than by the source
//! refusing.
//!
//! Code here sits where a key is held, and the `secrets` gate reads it as
//! such. [`spent`] is the one directory under it that keeps a file, and it
//! never names the key's type.

mod ask;
mod date;
pub mod spent;
mod tiingo;

pub use ask::{Ask, Unaskable};
pub use date::Date;
pub use tiingo::{REQUESTS_PER_DAY, Reply, SYMBOLS_PER_MONTH, Tiingo};
