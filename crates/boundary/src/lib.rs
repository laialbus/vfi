//! The one door between the shell and the engine: the Python module
//! `vfi_boundary`, which is the only piece of the engine the shell loads.
//!
//! This is not a pipeline stage. It sits above `vfi-corpus`, and nothing
//! depends on it but the shell. Why, and what may cross, is
//! `docs/adr/how-the-shell-reaches-the-engine.md`.
//!
//! It offers whole operations and no piece of one, and it computes nothing.
//! What it hands over is plain: text, whole numbers that count or place, true
//! or false, and lists and named records of these. A figure is the characters
//! analyze wrote, never a number of Python's.
//!
//! Anything long is a job. Starting one returns a [`Job`] at once, which the
//! shell holds and hands back at each call. The crate keeps nothing between
//! calls and has no `static` that names a job.
//!
//! It asks nothing of the Python it is loaded into. No module of Python's is
//! brought in from here, by name or as source, since one would put the
//! environment, and any key in it, within the engine's reach.
//!
//! It has no Rust tests, because a test target would have to link a Python and
//! a build of the workspace asks for none. Its tests are Python's, under
//! `shell/tests/`, and they hold every name offered below to a committed list.

mod job;
mod stand_in;

pub use job::Job;

/// The engine, as the shell reaches it.
#[pyo3::pymodule]
mod vfi_boundary {
    #[pymodule_export]
    use crate::job::Job;
    #[pymodule_export]
    use crate::stand_in::stand_in;
}
