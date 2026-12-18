//! The method version: how analyze derives each metric from its inputs, named
//! once so that every result records it and a replay runs under it.
//!
//! When it moves and when it does not is
//! `docs/adr/what-analyze-takes-and-returns.md`'s. The ranking version stands
//! beside it, where that ranking's record puts it.

pub const METHOD_VERSION: u32 = 7;

/// The ranking version: how a screen and a ranking read stored rows and
/// score companies, named once so that every answer records it. When it moves
/// is `docs/adr/how-a-ranking-scores-and-orders-companies.md`'s: when a rule
/// of that record changes.
pub const RANKING_VERSION: u32 = 1;
