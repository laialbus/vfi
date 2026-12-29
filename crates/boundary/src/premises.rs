//! How the shell learns the premises to rank under: each set a store's
//! filers are held under, as `vfi_corpus::premises_held` reads them. The
//! shell hands one back in a ranking's request. Nothing here picks one, and
//! no setting is named that store does not hold.

use std::path::Path;

use pyo3::prelude::*;
use vfi_store::LocalStore;

use crate::job::{Job, Refusal};
use crate::place;
use crate::plain::Plain;
use crate::request;

/// Starts the reading of a store's premises and hands back its job at once.
///
/// `store` is where the store stands, as text. The job ends "done" with
/// `premises`, each set once in the order store's filers first show it,
/// which is CIK order; or "refused", in `vfi-corpus`'s words where the
/// store's real place is inside the repository, and in store's where it
/// cannot be opened or read.
#[pyfunction]
pub(crate) fn premises_held(store: String) -> Job {
    Job::over(vfi_jobs::start(move |_| {
        let store = Path::new(&store);
        place::outside("store", store)?;
        let store = LocalStore::open(store).map_err(Refusal::of)?;
        let held = vfi_corpus::premises_held(&store).map_err(Refusal::of)?;
        Ok(vec![(
            "premises",
            Plain::list(&held, request::premises_told),
        )])
    }))
}
