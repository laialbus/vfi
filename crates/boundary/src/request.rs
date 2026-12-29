//! A ranking's request, read from the named record the shell hands in and
//! written back as the same record, so that what an answer was made under
//! can be shown or asked again as it stands.
//!
//! A part a request may be without is a name the record is without: no
//! `ranking` is a screen alone, no `valuation_date` is none named, no
//! `lower` or `upper` is that end left open, and no `reason` is an absence
//! for any reason.
//!
//! What a person types is taken as text and judged by nothing here: a date, a
//! weight, a bound and a metric's name go to analyze as typed, which refuses
//! in words. What is refused here is a record of another shape than the one
//! above, which is an error of the caller and no end of a job.

use std::num::NonZeroU32;

use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use vfi_analyze::rank::{self, Better, Condition, Criterion, Ranking, ReasonName, Request};
use vfi_contracts::analyze_store::{Premises, Setting};

use crate::plain::Plain;

const HIGHER: &str = "higher";
const LOWER: &str = "lower";
const WITHIN: &str = "within";
const ABSENT: &str = "absent";
const NOT_HELD: &str = "not_held";

/// Every reason analyze names, for one to be found by the name it gives.
const REASONS: [ReasonName; 7] = [
    ReasonName::InputNotApplicable,
    ReasonName::InputUnknown,
    ReasonName::NoPeriod,
    ReasonName::NoPrice,
    ReasonName::BasisUnproven,
    ReasonName::Declined,
    ReasonName::CurrencyUnproven,
];

/// A named record as Python handed it in, read by its names.
struct Record<'a, 'py> {
    what: &'static str,
    held: &'a Bound<'py, PyDict>,
}

impl<'a, 'py> Record<'a, 'py> {
    /// `value` as `what`, a record that holds no name outside `names`.
    fn of(value: &'a Bound<'py, PyAny>, what: &'static str, names: &[&str]) -> PyResult<Self> {
        let Ok(held) = value.cast::<PyDict>() else {
            return Err(PyTypeError::new_err(format!("{what} is a named record")));
        };
        for name in held.keys() {
            let known = name
                .extract::<String>()
                .is_ok_and(|name| names.contains(&name.as_str()));
            if !known {
                return Err(PyValueError::new_err(format!(
                    "{what} holds the names {names:?}, and was handed {name}"
                )));
            }
        }
        Ok(Record { what, held })
    }

    fn named(&self, name: &str) -> PyResult<Option<Bound<'py, PyAny>>> {
        self.held.get_item(name)
    }

    fn needed(&self, name: &str) -> PyResult<Bound<'py, PyAny>> {
        self.named(name)?
            .ok_or_else(|| PyValueError::new_err(format!("{} names no {name}", self.what)))
    }

    fn text(&self, name: &str) -> PyResult<Box<str>> {
        self.as_text(name, &self.needed(name)?)
    }

    fn text_if_named(&self, name: &str) -> PyResult<Option<Box<str>>> {
        self.named(name)?
            .map(|value| self.as_text(name, &value))
            .transpose()
    }

    fn as_text(&self, name: &str, value: &Bound<'py, PyAny>) -> PyResult<Box<str>> {
        value
            .extract::<String>()
            .map(String::into_boxed_str)
            .map_err(|_| PyTypeError::new_err(format!("{name} of {} is text", self.what)))
    }

    /// Each item of the list under `name`, read by `each`.
    fn each<T>(
        &self,
        name: &str,
        each: impl Fn(&Bound<'py, PyAny>) -> PyResult<T>,
    ) -> PyResult<Vec<T>> {
        let value = self.needed(name)?;
        let Ok(list) = value.cast::<PyList>() else {
            return Err(PyTypeError::new_err(format!(
                "{name} of {} is a list",
                self.what
            )));
        };
        list.iter().map(|item| each(&item)).collect()
    }
}

/// The request `asked` states.
pub(crate) fn asked(asked: &Bound<'_, PyAny>) -> PyResult<Request> {
    let record = Record::of(
        asked,
        "a request",
        &["as_of", "premises", "screen", "ranking"],
    )?;
    Ok(Request {
        as_of: record.text("as_of")?,
        premises: premises_asked(&record.needed("premises")?)?,
        screen: record.each("screen", condition_asked)?,
        ranking: record
            .named("ranking")?
            .map(|ranking| ranking_asked(&ranking))
            .transpose()?,
    })
}

fn premises_asked(asked: &Bound<'_, PyAny>) -> PyResult<Premises> {
    let record = Record::of(asked, "premises", &["method_version", "settings"])?;
    let method_version = record
        .needed("method_version")?
        .extract::<u32>()
        .ok()
        .and_then(NonZeroU32::new)
        .ok_or_else(|| {
            PyTypeError::new_err("method_version of premises is a whole number above zero")
        })?;
    let settings = record.each("settings", |setting| {
        let setting = Record::of(setting, "a setting", &["name", "value"])?;
        Ok(Setting {
            name: setting.text("name")?,
            value: setting.text("value")?,
        })
    })?;
    Premises::under(method_version, settings)
        .ok_or_else(|| PyValueError::new_err("premises name a setting twice"))
}

fn condition_asked(asked: &Bound<'_, PyAny>) -> PyResult<Condition> {
    let record = Record::of(
        asked,
        "a condition",
        &["kind", "metric", "lower", "upper", "reason"],
    )?;
    let metric = record.text("metric")?;
    let kind = record.text("kind")?;
    let own = |names: &[&str]| Record::of(asked, "a condition of its kind", names).map(|_| ());
    match &*kind {
        WITHIN => {
            own(&["kind", "metric", "lower", "upper"])?;
            let end = |name: &str| record.named(name)?.map(|end| bound_asked(&end)).transpose();
            Ok(Condition::Within {
                metric,
                lower: end("lower")?,
                upper: end("upper")?,
            })
        }
        ABSENT => {
            own(&["kind", "metric", "reason"])?;
            let reason = record
                .text_if_named("reason")?
                .map(|name| {
                    REASONS
                        .into_iter()
                        .find(|reason| *reason.name() == *name)
                        .ok_or_else(|| {
                            PyValueError::new_err(format!("analyze names no reason {name:?}"))
                        })
                })
                .transpose()?;
            Ok(Condition::Absent { metric, reason })
        }
        NOT_HELD => {
            own(&["kind", "metric"])?;
            Ok(Condition::NotHeld { metric })
        }
        other => Err(PyValueError::new_err(format!(
            "a condition is of kind {WITHIN:?}, {ABSENT:?} or {NOT_HELD:?}, and was handed {other:?}"
        ))),
    }
}

fn bound_asked(asked: &Bound<'_, PyAny>) -> PyResult<rank::Bound> {
    let record = Record::of(asked, "a bound", &["figure", "inclusive"])?;
    Ok(rank::Bound {
        figure: record.text("figure")?,
        inclusive: record
            .needed("inclusive")?
            .extract::<bool>()
            .map_err(|_| PyTypeError::new_err("inclusive of a bound is true or false"))?,
    })
}

fn ranking_asked(asked: &Bound<'_, PyAny>) -> PyResult<Ranking> {
    let record = Record::of(asked, "a ranking", &["criteria", "valuation_date"])?;
    Ok(Ranking {
        criteria: record.each("criteria", |criterion| {
            let criterion = Record::of(criterion, "a criterion", &["metric", "better", "weight"])?;
            Ok(Criterion {
                metric: criterion.text("metric")?,
                better: match &*criterion.text("better")? {
                    HIGHER => Better::Higher,
                    LOWER => Better::Lower,
                    other => {
                        return Err(PyValueError::new_err(format!(
                            "better of a criterion is {HIGHER:?} or {LOWER:?}, and was handed {other:?}"
                        )));
                    }
                },
                weight: criterion.text("weight")?,
            })
        })?,
        valuation_date: record.text_if_named("valuation_date")?,
    })
}

/// `request`, as the record [`asked`] reads.
pub(crate) fn told(request: &Request) -> Plain {
    let mut record = vec![
        ("as_of", Plain::text(&request.as_of)),
        ("premises", premises_told(&request.premises)),
        ("screen", Plain::list(&request.screen, condition_told)),
    ];
    if let Some(ranking) = &request.ranking {
        record.push(("ranking", ranking_told(ranking)));
    }
    Plain::Record(record)
}

pub(crate) fn premises_told(premises: &Premises) -> Plain {
    Plain::Record(vec![
        (
            "method_version",
            Plain::Whole(premises.method_version().get().into()),
        ),
        (
            "settings",
            Plain::list(premises.settings(), |setting| {
                Plain::Record(vec![
                    ("name", Plain::text(&setting.name)),
                    ("value", Plain::text(&setting.value)),
                ])
            }),
        ),
    ])
}

pub(crate) fn condition_told(condition: &Condition) -> Plain {
    let mut record = Vec::new();
    match condition {
        Condition::Within {
            metric,
            lower,
            upper,
        } => {
            record.push(("kind", Plain::text(WITHIN)));
            record.push(("metric", Plain::text(metric)));
            for (name, end) in [("lower", lower), ("upper", upper)] {
                if let Some(end) = end {
                    record.push((
                        name,
                        Plain::Record(vec![
                            ("figure", Plain::text(&end.figure)),
                            ("inclusive", Plain::Truth(end.inclusive)),
                        ]),
                    ));
                }
            }
        }
        Condition::Absent { metric, reason } => {
            record.push(("kind", Plain::text(ABSENT)));
            record.push(("metric", Plain::text(metric)));
            if let Some(reason) = reason {
                record.push(("reason", Plain::text(reason.name())));
            }
        }
        Condition::NotHeld { metric } => {
            record.push(("kind", Plain::text(NOT_HELD)));
            record.push(("metric", Plain::text(metric)));
        }
    }
    Plain::Record(record)
}

fn ranking_told(ranking: &Ranking) -> Plain {
    let mut record = vec![(
        "criteria",
        Plain::list(&ranking.criteria, |criterion| {
            Plain::Record(vec![
                ("metric", Plain::text(&criterion.metric)),
                (
                    "better",
                    Plain::text(match criterion.better {
                        Better::Higher => HIGHER,
                        Better::Lower => LOWER,
                    }),
                ),
                ("weight", Plain::text(&criterion.weight)),
            ])
        }),
    )];
    if let Some(valuation_date) = &ranking.valuation_date {
        record.push(("valuation_date", Plain::text(valuation_date)));
    }
    Plain::Record(record)
}
