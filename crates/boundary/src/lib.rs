//! The one door between the shell and the engine: the Python module
//! `vfi_boundary`, which is the only piece of the engine the shell loads.
//!
//! This is not a pipeline stage. It sits above `vfi-corpus`, and nothing
//! depends on it but the shell. Why, and what may cross, is
//! `docs/adr/how-the-shell-reaches-the-engine.md`.
//!
//! It offers whole operations and no piece of one, and it computes nothing:
//! it calls, joins by CIK, and hands over. What it hands over is plain: text,
//! whole numbers that count or place, true or false, and lists and named
//! records of these, which [`plain`] is the one type of. A figure is the
//! characters analyze wrote, never a number of Python's, and an absence is a
//! record that says what it is, never an empty text.
//!
//! The operations are the ranked list ([`list`]), the premises a store's
//! filers are held under ([`premises`]), which a list's request names one
//! of, one company whole ([`company`]), the catalogue of what a reader is
//! told ([`catalogue`]), the day ([`day`]), and two stand-ins that read
//! nothing of anyone's: one for a long operation ([`stand_in`]) and one that
//! writes an invented store and journal for the tests of the list and of a
//! company ([`stand_in_corpus`]).
//!
//! Each but the day is a job. Starting one returns a [`Job`] at once, which
//! the shell holds and hands back at each call. A job's thread makes its
//! whole result without Python's lock, and only `take` turns it into
//! Python's values. The day is a plain call, which reads the machine's
//! calendar and nothing else. The crate keeps nothing between calls and has
//! no `static` that names a job, a store or a journal: each call is handed
//! where they stand, and opens them for that call.
//!
//! An operation handed where a store, a journal or a folder stands refuses
//! one whose real place is inside the repository the module was built from,
//! before it opens or makes anything ([`place`]).
//!
//! It asks nothing of the Python it is loaded into. No module of Python's is
//! brought in from here, by name or as source, since one would put the
//! environment, and any key in it, within the engine's reach.
//!
//! It has no Rust tests, because a test target would have to link a Python and
//! a build of the workspace asks for none. Its tests are Python's, under
//! `shell/tests/`, and they hold every name offered below to a committed list.

mod catalogue;
mod company;
mod day;
mod job;
mod list;
mod names;
mod place;
mod plain;
mod premises;
mod request;
mod said;
mod stand_in;
mod stand_in_corpus;

pub use job::Job;

/// The engine, as the shell reaches it.
#[pyo3::pymodule]
mod vfi_boundary {
    #[pymodule_export]
    use crate::catalogue::catalogue;
    #[pymodule_export]
    use crate::company::company;
    #[pymodule_export]
    use crate::day::today;
    #[pymodule_export]
    use crate::job::Job;
    #[pymodule_export]
    use crate::list::ranked_list;
    #[pymodule_export]
    use crate::premises::premises_held;
    #[pymodule_export]
    use crate::stand_in::stand_in;
    #[pymodule_export]
    use crate::stand_in_corpus::stand_in_corpus;
}
