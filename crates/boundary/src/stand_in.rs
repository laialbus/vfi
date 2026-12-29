//! The one operation the module offers today: a stand-in for the long
//! operations to come. It reads no store, journal, registry or network, and
//! every result it hands back is invented.

use std::thread;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

use crate::job::{Answer, Job};

/// What the stand-in hands back where it ends with a result.
pub(crate) struct Invented {
    /// How many steps `slow_job` got through.
    pub(crate) steps: u64,
    pub(crate) rows: Vec<Row>,
}

/// One invented row. The figure is text, as a figure analyze wrote would be.
#[derive(IntoPyObject)]
pub(crate) struct Row {
    place: u64,
    name: &'static str,
    figure: &'static str,
}

/// An end the engine refused, with the cause it names.
pub(crate) struct Refusal {
    pub(crate) cause: String,
}

/// The way a caller asks the stand-in to end.
#[derive(Clone, Copy)]
enum Ending {
    Done,
    Refused,
    Failed,
}

impl Ending {
    fn named(name: &str) -> Option<Self> {
        match name {
            "done" => Some(Ending::Done),
            "refused" => Some(Ending::Refused),
            "failed" => Some(Ending::Failed),
            _ => None,
        }
    }

    fn end(self, steps: u64) -> Answer {
        match self {
            Ending::Done => Ok(Invented {
                steps,
                rows: invented_rows(),
            }),
            Ending::Refused => Err(Refusal {
                cause: "the stand-in was asked to refuse".to_owned(),
            }),
            Ending::Failed => panic!("the stand-in was asked to fail"),
        }
    }
}

/// No company, and no figure anything worked out.
fn invented_rows() -> Vec<Row> {
    vec![
        Row {
            place: 1,
            name: "Invented Alder Works",
            figure: "0.1250000000000000000000000000000000",
        },
        Row {
            place: 2,
            name: "Invented Brindle Quay",
            figure: "-3.500000000000000000000000000000000",
        },
        Row {
            place: 3,
            name: "Invented Cinder Vale",
            figure: "1204.000000000000000000000000000000",
        },
    ]
}

/// Starts the stand-in and hands back its job at once.
///
/// It runs `vfi_jobs::slow_job` until it is asked to stop, and then ends the
/// way `ending` names: "done", with invented rows; "refused", as the engine
/// refuses; or "failed", by a panic. `ending` is read here and kept nowhere.
#[pyfunction]
pub(crate) fn stand_in(ending: &str) -> PyResult<Job> {
    let Some(ending) = Ending::named(ending) else {
        return Err(PyValueError::new_err(format!(
            "the stand-in ends as \"done\", \"refused\" or \"failed\", and was asked for {ending:?}"
        )));
    };

    Ok(Job::over(vfi_jobs::start(move |link| {
        let work = vfi_jobs::slow_job();
        while !link.stopping() {
            link.reached(work.steps());
            thread::yield_now();
        }
        work.stop();
        let steps = work.wait();
        link.reached(steps);
        ending.end(steps)
    })))
}
