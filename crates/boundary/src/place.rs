//! The refusal of a place inside the repository the module was built from,
//! which every operation handed a path makes before it opens or makes
//! anything: `docs/adr/where-the-shell-keeps-the-key-and-learns-its-paths.md`,
//! item 6, "whether it would read there or write".
//!
//! The check and every word of the refusal are `vfi_corpus::Repository`'s,
//! where the pass tool asks too. Nothing here resolves a path, compares one
//! or writes a sentence, and the shell checks no path.

use std::path::Path;

use vfi_corpus::Repository;

use crate::job::Refusal;

/// Refuses `path` where its real place is not shown to be outside the
/// repository. `what` names what stands there, for the library's words.
///
/// It reads the disk to resolve the path, so it is called on a job's own
/// thread. The operation then opens `path` as it was handed it.
pub(crate) fn outside(what: &str, path: &Path) -> Result<(), Refusal> {
    Repository::built_from()
        .and_then(|repository| repository.outside(what, path))
        .map(drop)
        .map_err(Refusal::of)
}
