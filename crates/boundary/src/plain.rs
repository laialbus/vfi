//! Everything the module hands to Python, as the one type it is made of:
//! "text, whole numbers that count or place, true or false, and lists and
//! named records of these"
//! (`docs/adr/how-the-shell-reaches-the-engine.md`).
//!
//! The type has no case for a number with a fraction and none for nothing at
//! all, so a figure can cross only as its characters and an absence only as
//! a record that says what it is. A job makes one of these on its own
//! thread, which holds no lock of Python's, and only [`Plain::handed`] turns
//! it into Python's values.

use pyo3::prelude::*;
use pyo3::types::{PyBool, PyDict, PyList, PyString};

pub(crate) enum Plain {
    Text(Box<str>),
    /// A count or a place.
    Whole(u64),
    Truth(bool),
    List(Vec<Plain>),
    /// Each name once, in the order given.
    Record(Vec<(&'static str, Plain)>),
}

impl Plain {
    pub(crate) fn text(text: &str) -> Plain {
        Plain::Text(text.into())
    }

    /// The length of a list, or a place in one.
    pub(crate) fn place(place: usize) -> Plain {
        Plain::Whole(u64::try_from(place).expect("a list in memory is no longer than a u64 counts"))
    }

    pub(crate) fn list<T>(
        items: impl IntoIterator<Item = T>,
        each: impl FnMut(T) -> Plain,
    ) -> Plain {
        Plain::List(items.into_iter().map(each).collect())
    }

    /// A record that says which of several it is, by the name `state`.
    pub(crate) fn state(state: &'static str) -> Plain {
        Plain::Record(vec![("state", Plain::text(state))])
    }

    /// The value as Python's: a `str`, an `int`, a `bool`, a `list` or a
    /// `dict` whose names are `str`.
    pub(crate) fn handed<'py>(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.handed_under(py, &mut Vec::new())
    }

    /// `names` holds each record name already made into a `str` of
    /// Python's, so that a list of thousands of records makes each of its
    /// names once.
    fn handed_under<'py>(
        self,
        py: Python<'py>,
        names: &mut Vec<(&'static str, Bound<'py, PyString>)>,
    ) -> PyResult<Bound<'py, PyAny>> {
        Ok(match self {
            Plain::Text(text) => PyString::new(py, &text).into_any(),
            Plain::Whole(whole) => whole.into_pyobject(py)?.into_any(),
            Plain::Truth(truth) => PyBool::new(py, truth).to_owned().into_any(),
            Plain::List(items) => {
                let list = PyList::empty(py);
                for item in items {
                    list.append(item.handed_under(py, names)?)?;
                }
                list.into_any()
            }
            Plain::Record(fields) => {
                let record = PyDict::new(py);
                for (name, value) in fields {
                    let value = value.handed_under(py, names)?;
                    let made = match names.iter().find(|(held, _)| *held == name) {
                        Some((_, made)) => made.clone(),
                        None => {
                            let made = PyString::new(py, name);
                            names.push((name, made.clone()));
                            made
                        }
                    };
                    record.set_item(made, value)?;
                }
                record.into_any()
            }
        })
    }
}
