//! The premises store's filers are held under, which is how a ranking's
//! caller learns the premises to rank under: a request names one method
//! version and one set of settings, and `rank_stored` reads only the filers
//! held under them. Why a caller is told what store holds and chooses nothing
//! here is `docs/adr/how-the-shell-reaches-the-engine.md`'s task 2.
//!
//! It reads what store keeps beside each filer and nothing else: no history,
//! no result and no ledger. It names no setting store does not hold, and it
//! picks none: a store whose filers are held under two sets gives both.

use vfi_contracts::analyze_store::Premises;
use vfi_store::{Reads, Unread};

/// Each set of premises a filer of `store` is held under, once, in the order
/// store's filers first show it, which is CIK order. Empty where store holds
/// no filer.
///
/// Two filers are held under one set where their method versions are equal
/// and their settings are, each by name and value. Store hands a filer's
/// settings in the order of their names, so one set reads one way.
pub fn premises_held<S: Reads>(store: &S) -> Result<Vec<Premises>, Unread> {
    let mut each: Vec<Premises> = Vec::new();
    for held in store.held()? {
        if !each.contains(held.premises()) {
            each.push(held.premises().clone());
        }
    }
    Ok(each)
}
