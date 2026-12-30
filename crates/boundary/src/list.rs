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
//! It opens neither where either's real place is inside the repository.
//! It says nothing of how far it has got, since a ranking is made whole.

use std::path::Path;

use pyo3::prelude::*;
use vfi_analyze::Figure;
use vfi_analyze::catalogue::{
    apart_named, apart_said, catalogue, order_named, range_named, refusal_named, refusal_said,
    struck_named,
};
use vfi_analyze::rank::{
    Answer, Apart, Company, Made, Only, Order, Placed, Request, Scored, ScreenedOut, Struck,
    Unplaced, Why,
};
use vfi_analyze::settings::ShownDigits;
use vfi_contracts::canonical_concepts::Period;
use vfi_corpus::{Unranked, rank_stored};
use vfi_store::LocalStore;

use crate::job::{self, Job, Refusal};
use crate::names::Names;
use crate::place;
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
/// what refused: `vfi-corpus`, for a store or a journal inside the
/// repository, before either is opened; store, where it cannot be opened or
/// read; analyze, for a request it refuses and for a count of digits it does
/// not admit; the ledger, where a journal that is there cannot be read.
/// A request analyze refuses comes with two names more: `kind`, the name the
/// catalogue holds the refusal's entry under, and `said`, its sentence.
/// Where no file is at `journal`, none is made, and every company says that
/// no name is held.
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
    place::outside("store", store)?;
    place::outside("journal", journal)?;
    let digits = ShownDigits::of(digits).map_err(Refusal::of)?;
    let store = LocalStore::open(store).map_err(Refusal::of)?;
    let answer = rank_stored(&store, request).map_err(unranked)?;
    let handing = Handing {
        names: Names::at(journal).map_err(Refusal::of)?,
        sentences: Sentences::of(catalogue()),
        digits,
    };
    handing.answer(&answer)
}

/// Why nothing was ranked. Only what analyze refused has an entry in its
/// catalogue.
fn unranked(why: Unranked) -> Refusal {
    let refusal = Refusal::of(&why);
    match why {
        Unranked::Unread(_) => refusal,
        Unranked::Refused(refused) => refusal.told(
            refusal_named(&refused),
            said::finished(refusal_said(&refused)),
        ),
    }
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
        let kind = ("kind", Plain::text(order_named(order)));
        Ok(Plain::Record(match order {
            Order::Passing(passing) => {
                vec![kind, ("companies", self.each(passing, Self::company)?)]
            }
            Order::Scored(scored) => vec![kind, ("companies", self.each(scored, Self::scored)?)],
            Order::Only(Only { company, figures }) => vec![
                kind,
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

    /// A reason a company is listed apart, its kind the name analyze's
    /// catalogue holds its entry under.
    fn why(&self, why: &Why) -> Plain {
        let kind = ("kind", Plain::text(apart_named(why)));
        let said = ("said", said::finished(apart_said(why)));
        Plain::Record(match why {
            Why::NoYear { passed_over } => vec![
                kind,
                said,
                ("passed_over", Plain::list(passed_over, period)),
            ],
            Why::OutOfDate { year_end } => vec![kind, said, ("year_end", Plain::text(year_end))],
            Why::Struck { metric, struck } => vec![
                kind,
                said,
                ("metric", Plain::text(metric)),
                ("struck", self.struck(struck)),
            ],
        })
    }

    /// A way a metric's figure cannot be placed, its kind and its range each
    /// the name analyze's catalogue holds its entry under.
    fn struck(&self, struck: &Struck) -> Plain {
        let kind = ("kind", Plain::text(struck_named(struck)));
        Plain::Record(match struck {
            Struck::Absent { reasons } => vec![
                kind,
                (
                    "reasons",
                    Plain::list(reasons, |reason| self.sentences.reason(reason)),
                ),
            ],
            Struck::NotHeld
            | Struck::OtherValuationDate {
                valuation_date: None,
            } => vec![kind],
            Struck::NoInstant { at } => vec![kind, ("at", Plain::text(at))],
            Struck::OutsideRange { range } => {
                vec![kind, ("range", Plain::text(range_named(*range)))]
            }
            Struck::NotAFigure { figure } => vec![kind, ("characters", Plain::text(figure))],
            Struck::OtherValuationDate {
                valuation_date: Some(valuation_date),
            } => vec![kind, ("valuation_date", Plain::text(valuation_date))],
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

pub(crate) fn period(period: &Period) -> Plain {
    let shape = ("shape", Plain::text(period.published_name()));
    Plain::Record(match period {
        Period::Duration { start, end } => vec![
            shape,
            ("start", Plain::text(start)),
            ("end", Plain::text(end)),
        ],
        Period::Instant { at } => vec![shape, ("at", Plain::text(at))],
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
