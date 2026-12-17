//! The one test file that names the key's type. The path of the spent record
//! is handled in the module above, never here.

use vfi_fetch::{ApiKey, Transport};
use vfi_valuation::Quotes;

use super::Time;

/// Invented, and belonging to nobody.
const KEY: &str = "INVENTED0KEY0FOR0TESTS";

/// Tiingo's side of a request through `transport` under the invented key.
pub fn quotes<T: Transport>(transport: T, clock: Time) -> Quotes<T, Time> {
    Quotes::new(transport, Some(ApiKey::new(KEY)), clock)
}
