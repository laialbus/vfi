//! The spent record's side of a price request: where its journal is, and the
//! wall clock its entries are stamped from. The key never reaches this file.

use std::path::PathBuf;
use std::sync::Arc;

use vfi_fetch::TIINGO_HOST;
use vfi_fetch::funnel::Calendar;
use vfi_fetch::price::spent::Journal;

use crate::reason::Unpriced;

/// Where Tiingo's spent record is kept, and what time it is by the wall.
pub struct Spent<W> {
    path: PathBuf,
    wall: W,
}

impl<W: Calendar> Spent<W> {
    /// The record at `path`, stamped from `wall`. One writer per record is the
    /// caller's to hold.
    pub fn at(path: impl Into<PathBuf>, wall: W) -> Self {
        Self {
            path: path.into(),
            wall,
        }
    }

    /// The journal, opened for this call, or why no price is asked in it.
    pub(crate) fn open(&self) -> Result<Journal, Unpriced> {
        Journal::at(&self.path, TIINGO_HOST)
            .map_err(|unkept| Unpriced::RecordUnread(Arc::new(unkept)))
    }

    pub(crate) fn wall(&self) -> &W {
        &self.wall
    }
}
