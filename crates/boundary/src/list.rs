//! The ranked list, made as a job and handed over whole: everything
//! `vfi_analyze::rank::Answer` holds, in the order analyze gave it, each
//! company with its name. Why it is one operation and comes over once is
//! `docs/adr/how-the-shell-reaches-the-engine.md`'s task 2.
//!
//! It ranks through `vfi_corpus::rank_stored` and by no way of its own, and
//! it works nothing out: it reorders nothing, compares no two figures and
//! counts nothing but the length analyze gave. What it adds to the answer is
//! joined to it: a name and a ticker by CIK, a figure's shorter form from
//! analyze's `shorter`, and a sentence from analyze's catalogue.
//!
//! The job's thread opens the store and the journal for the one call, holds
//! no lock of Python's, and is never asked to stop: "A ranking never asks".
//! It says nothing of how far it has got, since a ranking is made whole.

use std::path::Path;

use pyo3::prelude::*;
use vfi_analyze::Figure;
use vfi_analyze::catalogue::{apart_said, catalogue};
use vfi_analyze::rank::{
    Answer, Apart, Company, Made, Only, Order, Placed, Range, Request, Scored, ScreenedOut, Struck,
    Unplaced, Why,
};
use vfi_analyze::settings::ShownDigits;
use vfi_contracts::canonical_concepts::Period;
use vfi_corpus::rank_stored;
use vfi_store::LocalStore;

use crate::job::{self, Job, Refusal};
use crate::names::Names;
use crate::plain::Plain;
use crate::request;
use crate::said::{self, Sentences};

/// Starts the ranked list and hands back its job at once.
///
/// `store` and `journal` are where each stands, as text. `request` is the
/// named record `vfi_analyze::rank::Request` is, under the premises one of
/// `premises_held`'s records states. `digits` is how many significant digits
/// a figure's shorter form is shown to.
///
/// The job ends "done" with the answer whole, or "refused" in the words of
/// what refused: store, where it cannot be opened or read; analyze, for a
/// request it refuses and for a count of digits it does not admit; the
/// ledger, where a journal that is there cannot be read. Where no file is at
/// `journal`, none is made, and every company says that no name is held.
#[pyfunction]
pub(crate) fn ranked_list(
    store: String,
    journal: String,
    request: &Bound<'_, PyAny>,
    digits: u32,
) -> PyResult<Job> {
    let request = request::asked(request)?;
    Ok(Job::over(vfi_jobs::start(move |_| {
        listed(Path::new(&store), Path::new(&journal), &request, digits)
    })))
}

fn listed(store: &Path, journal: &Path, request: &Request, digits: u32) -> job::Answer {
    let digits = ShownDigits::of(digits).map_err(Refusal::of)?;
    let store = LocalStore::open(store).map_err(Refusal::of)?;
    let answer = rank_stored(&store, request).map_err(Refusal::of)?;
    let handing = Handing {
        names: Names::at(journal).map_err(Refusal::of)?,
        sentences: Sentences::of(catalogue()),
        digits,
    };
    handing.answer(&answer)
}

/// What an answer is joined to as it is handed over.
struct Handing {
    names: Names,
    sentences: Sentences,
    digits: ShownDigits,
}

type Handed = Result<Plain, Refusal>;

impl Handing {
    fn answer(&self, answer: &Answer) -> job::Answer {
        Ok(vec![
            ("digits", Plain::Whole(self.digits.count().into())),
            ("order", self.order(&answer.order)?),
            ("apart", self.each(&answer.apart, Self::apart)?),
            (
                "screened_out",
                self.each(&answer.screened_out, Self::screened_out)?,
            ),
            ("made", made(&answer.made)),
        ])
    }

    fn each<T>(&self, items: &[T], one: impl Fn(&Self, &T) -> Handed) -> Handed {
        items
            .iter()
            .map(|item| one(self, item))
            .collect::<Result<_, _>>()
            .map(Plain::List)
    }

    fn order(&self, order: &Order) -> Handed {
        Ok(Plain::Record(match order {
            Order::Passing(passing) => vec![
                ("kind", Plain::text("passing")),
                ("companies", self.each(passing, Self::company)?),
            ],
            Order::Scored(scored) => vec![
                ("kind", Plain::text("scored")),
                ("companies", self.each(scored, Self::scored)?),
            ],
            Order::Only(Only { company, figures }) => vec![
                ("kind", Plain::text("only")),
                ("company", self.company(company)?),
                ("figures", self.each(figures, Self::unplaced)?),
            ],
        }))
    }

    /// The CIK, and the name and ticker the ledger holds for it.
    fn filer(&self, cik: &str) -> Result<Vec<(&'static str, Plain)>, Refusal> {
        let mut filer = vec![("cik", Plain::text(cik))];
        filer.extend(self.names.of(cik).map_err(Refusal::of)?);
        Ok(filer)
    }

    fn company(&self, company: &Company) -> Handed {
        let mut record = self.filer(&company.cik)?;
        record.extend(read(company));
        Ok(Plain::Record(record))
    }

    fn scored(&self, scored: &Scored) -> Handed {
        Ok(Plain::Record(vec![
            ("place", Plain::place(scored.place)),
            ("company", self.company(&scored.company)?),
            ("score", self.figure(&scored.score, Figure::Score)?),
            ("criteria", self.each(&scored.criteria, Self::placed)?),
        ]))
    }

    fn placed(&self, placed: &Placed) -> Handed {
        Ok(Plain::Record(vec![
            ("metric", Plain::text(&placed.metric)),
            (
                "figure",
                self.figure(&placed.figure, Figure::Metric(&placed.metric))?,
            ),
            ("notes", self.notes(&placed.notes)),
            ("share", self.figure(&placed.share, Figure::Share)?),
        ]))
    }

    fn unplaced(&self, unplaced: &Unplaced) -> Handed {
        Ok(Plain::Record(vec![
            ("metric", Plain::text(&unplaced.metric)),
            (
                "figure",
                self.figure(&unplaced.figure, Figure::Metric(&unplaced.metric))?,
            ),
            ("notes", self.notes(&unplaced.notes)),
        ]))
    }

    fn figure(&self, written: &str, what: Figure<'_>) -> Handed {
        said::figure(written, what, self.digits).map_err(Refusal::of)
    }

    fn notes(&self, notes: &[Box<str>]) -> Plain {
        Plain::list(notes, |note| self.sentences.note(note))
    }

    fn apart(&self, apart: &Apart) -> Handed {
        let mut record = self.filer(&apart.cik)?;
        record.push((
            "read",
            Plain::Record(match &apart.read {
                Some(company) => std::iter::once(("state", Plain::text("read")))
                    .chain(read(company))
                    .collect(),
                None => vec![("state", Plain::text("not_read"))],
            }),
        ));
        record.push(("reasons", Plain::list(&apart.reasons, |why| self.why(why))));
        Ok(Plain::Record(record))
    }

    fn why(&self, why: &Why) -> Plain {
        let said = ("said", said::finished(apart_said(why)));
        Plain::Record(match why {
            Why::NoYear { passed_over } => vec![
                ("kind", Plain::text("no_year")),
                said,
                ("passed_over", Plain::list(passed_over, period)),
            ],
            Why::OutOfDate { year_end } => vec![
                ("kind", Plain::text("out_of_date")),
                said,
                ("year_end", Plain::text(year_end)),
            ],
            Why::Struck { metric, struck } => vec![
                ("kind", Plain::text("struck")),
                said,
                ("metric", Plain::text(metric)),
                ("struck", self.struck(struck)),
            ],
        })
    }

    fn struck(&self, struck: &Struck) -> Plain {
        Plain::Record(match struck {
            Struck::Absent { reasons } => vec![
                ("kind", Plain::text("absent")),
                (
                    "reasons",
                    Plain::list(reasons, |reason| self.sentences.reason(reason)),
                ),
            ],
            Struck::NotHeld => vec![("kind", Plain::text("not_held"))],
            Struck::NoInstant { at } => {
                vec![("kind", Plain::text("no_instant")), ("at", Plain::text(at))]
            }
            Struck::OutsideRange { range } => vec![
                ("kind", Plain::text("outside_range")),
                (
                    "range",
                    Plain::text(match range {
                        Range::Any => "any",
                        Range::AtZeroOrAbove => "at_zero_or_above",
                        Range::AboveZero => "above_zero",
                    }),
                ),
            ],
            Struck::NotAFigure { figure } => vec![
                ("kind", Plain::text("not_a_figure")),
                ("characters", Plain::text(figure)),
            ],
            Struck::OtherValuationDate {
                valuation_date: Some(valuation_date),
            } => vec![
                ("kind", Plain::text("other_valuation_date")),
                ("valuation_date", Plain::text(valuation_date)),
            ],
            Struck::OtherValuationDate {
                valuation_date: None,
            } => vec![("kind", Plain::text("never_priced"))],
        })
    }

    fn screened_out(&self, out: &ScreenedOut) -> Handed {
        Ok(Plain::Record(vec![
            ("company", self.company(&out.company)?),
            ("failed", request::condition_told(&out.failed)),
        ]))
    }
}

/// The year a company is read at and the durations passed over to reach it.
fn read(company: &Company) -> [(&'static str, Plain); 2] {
    [
        ("year", period(&company.year)),
        ("passed_over", Plain::list(&company.passed_over, period)),
    ]
}

fn period(period: &Period) -> Plain {
    Plain::Record(match period {
        Period::Duration { start, end } => vec![
            ("shape", Plain::text("duration")),
            ("start", Plain::text(start)),
            ("end", Plain::text(end)),
        ],
        Period::Instant { at } => vec![("shape", Plain::text("instant")), ("at", Plain::text(at))],
    })
}

fn made(made: &Made) -> Plain {
    Plain::Record(vec![
        ("request", request::told(&made.request)),
        (
            "ranking_version",
            Plain::Whole(made.ranking_version.get().into()),
        ),
        ("scored", Plain::place(made.scored)),
        (
            "written",
            Plain::list(&made.written, |(cik, written)| {
                Plain::Record(vec![
                    ("cik", Plain::text(cik)),
                    ("written", Plain::text(written)),
                ])
            }),
        ),
    ])
}
