//! A job the shell holds: the four calls of `vfi_jobs::Running`, as Python
//! reads them, and the three ways a job ends, each handed back as a value.

use std::any::Any;
use std::fmt::Display;
use std::panic::{self, AssertUnwindSafe};

use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use vfi_jobs::Running;

use crate::plain::Plain;

/// What a job's own thread returns: its result, as the names and values of
/// the record `take` hands over under "done", or the engine's refusal.
pub(crate) type Answer = Result<Vec<(&'static str, Plain)>, Refusal>;

/// An end the engine refused, with the cause it names and, where analyze
/// refused a request, what it tells a reader.
pub(crate) struct Refusal {
    cause: Box<str>,
    told: Option<Told>,
}

/// A refusal of analyze's as a reader is told of it.
struct Told {
    kind: &'static str,
    said: Plain,
}

impl Refusal {
    /// The refusal, in the words `cause` is written in.
    pub(crate) fn of(cause: impl Display) -> Self {
        Refusal {
            cause: cause.to_string().into(),
            told: None,
        }
    }

    /// The refusal with `kind`, the name the catalogue holds its entry under,
    /// and `said`, its finished sentence.
    pub(crate) fn told(self, kind: &'static str, said: Plain) -> Self {
        Refusal {
            told: Some(Told { kind, said }),
            ..self
        }
    }

    /// The names a refusal is handed over with beside its `state`.
    fn own(self) -> Vec<(&'static str, Plain)> {
        let mut own = vec![("cause", Plain::Text(self.cause))];
        if let Some(Told { kind, said }) = self.told {
            own.extend([("kind", Plain::text(kind)), ("said", said)]);
        }
        own
    }
}

/// A job that is already running. The shell holds it, reads it from a timer,
/// and takes its result once it has finished. No call here waits.
#[pyclass(module = "vfi_boundary")]
pub struct Job {
    /// The job, until its result is taken.
    running: Option<Running<Answer>>,
    /// How far the job had got when its result was taken.
    reached: u64,
}

impl Job {
    pub(crate) fn over(running: Running<Answer>) -> Self {
        Job {
            running: Some(running),
            // Never read while `running` is held, and set when it is taken.
            reached: 0,
        }
    }
}

#[pymethods]
impl Job {
    /// How far the job says it has got.
    fn steps(&self) -> u64 {
        match &self.running {
            Some(running) => running.steps(),
            None => self.reached,
        }
    }

    /// Whether the job has reached its end. True does not hand the result over.
    fn is_finished(&self) -> bool {
        self.running.as_ref().is_none_or(Running::is_finished)
    }

    /// Asks the job to stop. It stops where it next asks, so this returns
    /// while the job is very likely still running.
    fn stop(&self) {
        if let Some(running) = &self.running {
            running.stop();
        }
    }

    /// Hands over how the job ended, once.
    ///
    /// It refuses while the job is running, so it cannot wait, and refuses
    /// again once the result has been taken. Both are errors of the caller.
    /// How the job ended is never one: an end the engine refused and a job
    /// that panicked each come back as a value, as a result does.
    fn take<'py>(&mut self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let Some(running) = self.running.take_if(|running| running.is_finished()) else {
            return Err(PyRuntimeError::new_err(match self.running {
                Some(_) => "the job is still running, and its result is taken once it has finished",
                None => "the job's result was taken already, and it is handed over once",
            }));
        };
        self.reached = running.steps();

        // `Running::wait` panics its caller where the job panicked. Left to
        // reach Python, that would be an exception made to end the interpreter.
        let ended = match panic::catch_unwind(AssertUnwindSafe(|| running.wait())) {
            Ok(Ok(result)) => ended("done", result),
            Ok(Err(refusal)) => ended("refused", refusal.own()),
            Err(panic) => ended(
                "failed",
                vec![("words", Plain::Text(words(panic.as_ref()).into()))],
            ),
        };
        ended.handed(py)
    }
}

/// A job the shell let go of is asked to stop, since nothing can ask it later.
impl Drop for Job {
    fn drop(&mut self) {
        self.stop();
    }
}

/// How a job ended, as the named record Python is handed. `state` says which
/// of the three it is, and the other names are that state's own.
fn ended(state: &'static str, own: Vec<(&'static str, Plain)>) -> Plain {
    Plain::Record(
        std::iter::once(("state", Plain::text(state)))
            .chain(own)
            .collect(),
    )
}

/// The words a panic was raised with, where it was raised with words.
fn words(panic: &(dyn Any + Send)) -> String {
    if let Some(words) = panic.downcast_ref::<String>() {
        words.clone()
    } else if let Some(words) = panic.downcast_ref::<&str>() {
        (*words).to_owned()
    } else {
        "the job panicked with no words".to_owned()
    }
}
