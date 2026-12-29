//! A stand-in for a long operation, which ends the way it is asked to. It
//! reads no store, journal, registry or network, and every result it hands
//! back is invented.

use std::thread;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

use crate::job::{Answer, Job, Refusal};
use crate::plain::Plain;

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
            // `steps` is how many steps `slow_job` got through.
            Ending::Done => Ok(vec![
                ("steps", Plain::Whole(steps)),
                ("rows", invented_rows()),
            ]),
            Ending::Refused => Err(Refusal::of("the stand-in was asked to refuse")),
            Ending::Failed => panic!("the stand-in was asked to fail"),
        }
    }
}

/// No company, and no figure anything worked out. Each figure is text, as a
/// figure analyze wrote would be.
fn invented_rows() -> Plain {
    Plain::list(
        [
            (
                1,
                "Invented Alder Works",
                "0.1250000000000000000000000000000000",
            ),
            (
                2,
                "Invented Brindle Quay",
                "-3.500000000000000000000000000000000",
            ),
            (
                3,
                "Invented Cinder Vale",
                "1204.000000000000000000000000000000",
            ),
        ],
        |(place, name, figure)| {
            Plain::Record(vec![
                ("place", Plain::Whole(place)),
                ("name", Plain::text(name)),
                ("figure", Plain::text(figure)),
            ])
        },
    )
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
