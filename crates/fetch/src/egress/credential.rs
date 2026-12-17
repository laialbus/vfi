//! What a request carries to its source, and the one place a key's characters
//! can be read.
//!
//! This module is private to the chokepoint, and so is [`Credential`]. Code
//! elsewhere in the crate can hold an [`ApiKey`] and pass it on, and cannot get
//! at what is in it: a URL or an error with the key in it does not compile
//! outside this directory.

use std::fmt;

use crate::hosts::Upstream;
use crate::policy::{DECLARATION_HEADER, Declaration};

/// What identifies the caller to one source. The type decides the source, so a
/// chokepoint holding one cannot be asked to send it anywhere else.
pub trait Credential {
    /// The only source this is ever sent to.
    const SOURCE: Upstream;

    /// The header it travels in and what that says, or `None` where a request
    /// carries no header of the source's own.
    fn header(&self) -> Option<(&'static str, &str)>;
}

impl Credential for Declaration {
    const SOURCE: Upstream = Upstream::Edgar;

    fn header(&self) -> Option<(&'static str, &str)> {
        Some((DECLARATION_HEADER, self.as_str()))
    }
}

/// The user's key to Tiingo, from the characters a caller passes.
///
/// Any characters make one, so that a key which cannot be sent stays a thing a
/// caller holds, apart from holding none. [`crate::price::Tiingo::new`] is
/// where such a key is refused.
///
/// There is no `Display`, no accessor and no comparison, and `Debug` prints the
/// type's name alone.
pub struct ApiKey {
    /// The whole header value, in the form
    /// <https://www.tiingo.com/documentation/general/connecting> gives:
    /// "Token " and the key.
    authorization: String,
}

impl ApiKey {
    /// Take `key` as the user gave it.
    pub fn new(key: &str) -> Self {
        Self {
            authorization: format!("Token {key}"),
        }
    }

    /// This key, if a header can carry it.
    pub(super) fn sendable(self) -> Result<Self, KeyNotAHeaderValue> {
        let sendable = self
            .authorization
            .bytes()
            .all(|byte| byte.is_ascii() && !byte.is_ascii_control());

        if sendable {
            Ok(self)
        } else {
            Err(KeyNotAHeaderValue)
        }
    }
}

impl Credential for ApiKey {
    const SOURCE: Upstream = Upstream::Tiingo;

    fn header(&self) -> Option<(&'static str, &str)> {
        Some(("Authorization", &self.authorization))
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApiKey").finish_non_exhaustive()
    }
}

/// The key holds a character outside ASCII or a control character, so nothing
/// was sent under it. Which character is not said: it is part of the key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyNotAHeaderValue;

impl fmt::Display for KeyNotAHeaderValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the key cannot be sent, because it is not a header value")
    }
}

impl std::error::Error for KeyNotAHeaderValue {}

/// What a request for Tiingo's published files carries: nothing. Those files
/// are served with no key, so the user's key is not sent where it buys
/// nothing, and the declaration, which names the user, is EDGAR's alone.
#[derive(Debug)]
pub struct Unnamed(());

impl Unnamed {
    pub(super) fn new() -> Self {
        Self(())
    }
}

impl Credential for Unnamed {
    const SOURCE: Upstream = Upstream::TiingoMedia;

    fn header(&self) -> Option<(&'static str, &str)> {
        None
    }
}
