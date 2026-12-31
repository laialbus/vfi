//! The catalogue analyze gives of its metrics, settings, reasons and ranking,
//! handed over whole, beside the ranking it is preset to and what its table
//! lets a ranking or a screen do with each metric. What is shown of it is
//! views 3 and 4 of
//! `docs/adr/what-each-view-shows-and-how-it-is-laid-out.md`.
//!
//! It writes no word and types no name but those of its own records' fields:
//! a unit, a shape, a way to read a figure, a use, a range and a place are
//! named by analyze, and a concept by the contracts crate. Every list stands
//! in the order analyze gives it.
//!
//! Beside each thing stand the entries that explain the terms of the trade its
//! parts use, as analyze names them.
//!
//! The structs a catalogue is made of are `#[non_exhaustive]`, so a field one
//! gains does not stop the build here. It is handed over only once a line
//! here hands it.

use pyo3::prelude::*;
use vfi_analyze::catalogue::{
    Beside, Catalogue, Explained, Input, Metric, Place, Ranking, Setting, ShapeSaid, Shaped, Shown,
    TermSaid, Told, UnitSaid, place_named, range_named, read_as_named, shape_named, unit_named,
    use_named,
};
use vfi_analyze::rank::{self, Use};
use vfi_analyze::settings::default_composite;

use crate::job::Job;
use crate::plain::Plain;
use crate::request;
use crate::said::{name_if_any, sentence, sentence_if_any, terms_named};

type Fields = Vec<(&'static str, Plain)>;

/// Starts the making of the catalogue and hands back its job at once.
///
/// It is handed nothing and reads nothing: no store, journal, file or clock.
/// The job ends "done" with everything `vfi_analyze::catalogue` holds;
/// `default_composite`, as the record a request's `ranking` is, so that it
/// can be handed back as one; and `uses`, what may be done with each metric.
/// It refuses nothing.
///
/// Making it works every example in it. That takes milliseconds, and it is a
/// job for its end rather than its length: a panic comes back as a state.
#[pyfunction]
pub(crate) fn catalogue() -> Job {
    Job::over(vfi_jobs::start(|_| {
        let mut record = whole(&vfi_analyze::catalogue());
        record.push((
            "default_composite",
            request::ranking_told(&default_composite()),
        ));
        record.push(("uses", Plain::list(rank::table(), usable)));
        Ok(record)
    }))
}

fn whole(catalogue: &Catalogue) -> Fields {
    vec![
        (
            "method_version",
            Plain::Whole(catalogue.method_version.get().into()),
        ),
        (
            "ranking_version",
            Plain::Whole(catalogue.ranking_version.get().into()),
        ),
        ("shown", shown(&catalogue.shown)),
        ("metrics", Plain::list(&catalogue.metrics, metric)),
        ("settings", Plain::list(&catalogue.settings, setting)),
        ("units", Plain::list(&catalogue.units, unit)),
        ("shapes", Plain::list(&catalogue.shapes, shape)),
        ("concepts", Plain::list(&catalogue.concepts, concept)),
        ("states", Plain::list(&catalogue.states, told)),
        ("ways", Plain::list(&catalogue.ways, told)),
        ("reasons", Plain::list(&catalogue.reasons, shaped)),
        ("rules", Plain::list(&catalogue.rules, told)),
        ("conditions", Plain::list(&catalogue.conditions, told)),
        ("price_reasons", Plain::list(&catalogue.price_reasons, told)),
        (
            "unstated_currencies",
            Plain::list(&catalogue.unstated_currencies, told),
        ),
        ("notes", Plain::list(&catalogue.notes, shaped)),
        ("undrawn", Plain::list(&catalogue.undrawn, told)),
        ("per_share", beside(&catalogue.per_share)),
        ("ranking", ranking(&catalogue.ranking)),
        ("terms", Plain::list(&catalogue.terms, term)),
    ]
}

fn shown(shown: &Shown) -> Plain {
    Plain::Record(vec![
        ("digits", Plain::Whole(shown.digits.count().into())),
        ("full_digits", Plain::Whole(shown.full_digits.into())),
        ("rounded", sentence(&shown.rounded)),
    ])
}

fn metric(metric: &Metric) -> Plain {
    Plain::Record(vec![
        ("name", Plain::text(metric.name)),
        ("plain_name", sentence(&metric.plain_name)),
        ("meaning", Plain::text(metric.meaning)),
        ("measures", sentence(&metric.measures)),
        ("high", sentence(&metric.high)),
        ("low", sentence(&metric.low)),
        ("misleads", sentence(&metric.misleads)),
        ("source", sentence(&metric.source)),
        ("unit", Plain::text(unit_named(metric.unit))),
        ("shortened", Plain::Truth(metric.shortened)),
        ("read_as", name_if_any(metric.read_as.map(read_as_named))),
        ("stated_at", Plain::text(shape_named(metric.stated_at))),
        ("inputs", Plain::list(&metric.inputs, concept)),
        ("conditions", Plain::list(&metric.conditions, told)),
        ("terms_named", terms_named(&metric.terms_named)),
    ])
}

fn concept(input: &Input) -> Plain {
    Plain::Record(vec![
        ("concept", Plain::text(input.concept.published_name())),
        ("plain_name", sentence(&input.plain_name)),
        ("what_it_is", sentence(&input.what_it_is)),
        ("terms_named", terms_named(&input.terms_named)),
    ])
}

fn setting(setting: &Setting) -> Plain {
    Plain::Record(vec![
        ("name", Plain::text(&setting.name)),
        ("plain_name", sentence(&setting.plain_name)),
        ("meaning", sentence(&setting.meaning)),
        ("unit", sentence(&setting.unit)),
        ("domain", Plain::text(setting.domain)),
        ("preset_value", Plain::text(&setting.preset_value)),
        ("reason", sentence(&setting.reason)),
        ("source", sentence_if_any(setting.source.as_ref())),
        ("terms_named", terms_named(&setting.terms_named)),
    ])
}

fn unit(unit: &UnitSaid) -> Plain {
    Plain::Record(vec![
        ("unit", Plain::text(unit_named(unit.unit))),
        ("said", sentence(&unit.said)),
        ("terms_named", terms_named(&unit.terms_named)),
    ])
}

fn shape(shape: &ShapeSaid) -> Plain {
    Plain::Record(vec![
        ("shape", Plain::text(shape_named(shape.shape))),
        ("said", sentence(&shape.said)),
        ("carries", places(shape.carries)),
        ("dated", sentence(&shape.dated)),
        ("terms_named", terms_named(&shape.terms_named)),
    ])
}

fn places(carried: &[Place]) -> Plain {
    Plain::list(carried, |place| Plain::text(place_named(*place)))
}

fn told(told: &Told) -> Plain {
    Plain::Record(told_fields(told))
}

fn told_fields(told: &Told) -> Fields {
    vec![
        ("name", Plain::text(told.name)),
        ("carries", places(told.carries)),
        ("said", sentence(&told.said)),
        ("account", sentence_if_any(told.account.as_ref())),
        ("terms_named", terms_named(&told.terms_named)),
    ]
}

/// An entry as [`told`] gives it, with the shapes it takes beside.
fn shaped(shaped: &Shaped) -> Plain {
    let mut record = told_fields(&shaped.told);
    record.push(("shapes", Plain::list(&shaped.shapes, told)));
    Plain::Record(record)
}

/// An entry as [`told`] gives it, with the metrics and the concepts whose
/// series it stands beside.
fn beside(beside: &Beside) -> Plain {
    let mut record = told_fields(&beside.told);
    record.push((
        "metrics",
        Plain::list(&beside.metrics, |name| Plain::text(name)),
    ));
    record.push((
        "concepts",
        Plain::list(&beside.concepts, |concept| {
            Plain::text(concept.published_name())
        }),
    ));
    Plain::Record(record)
}

fn ranking(ranking: &Ranking) -> Plain {
    Plain::Record(vec![
        ("score", explained(&ranking.score)),
        ("share", explained(&ranking.share)),
        ("apart", Plain::list(&ranking.apart, shaped)),
        ("ranges", Plain::list(&ranking.ranges, told)),
        ("refusals", Plain::list(&ranking.refusals, shaped)),
    ])
}

fn explained(explained: &Explained) -> Plain {
    Plain::Record(vec![
        ("plain_name", sentence(&explained.plain_name)),
        ("measures", sentence(&explained.measures)),
        ("high", sentence(&explained.high)),
        ("low", sentence(&explained.low)),
        ("misleads", sentence(&explained.misleads)),
        ("source", sentence(&explained.source)),
        ("terms_named", terms_named(&explained.terms_named)),
    ])
}

/// A term of the trade that has an entry of its own.
fn term(term: &TermSaid) -> Plain {
    Plain::Record(vec![
        ("name", Plain::text(term.name)),
        ("term", Plain::text(term.term)),
        ("explanation", sentence(&term.explanation)),
        ("source", sentence(&term.source)),
        ("terms_named", terms_named(&term.terms_named)),
    ])
}

/// What the ranking's table says of one metric, its range where the use it
/// is placed under states one.
fn usable((metric, held): &(&'static str, Use)) -> Plain {
    let range = match held {
        Use::Ranked { range } => Some(range_named(*range)),
        Use::Priced | Use::Screened | Use::No => None,
    };
    Plain::Record(vec![
        ("metric", Plain::text(metric)),
        ("use", Plain::text(use_named(*held))),
        ("range", name_if_any(range)),
    ])
}
