//! One company, made as a job and handed over whole: everything store keeps
//! of one filer, with its years in analyze's order and each series placed by
//! analyze. What view 2 shows of it is
//! `docs/adr/what-each-view-shows-and-how-it-is-laid-out.md`'s, and why it is
//! one operation is `docs/adr/how-the-shell-reaches-the-engine.md`'s, task 3.
//!
//! It works nothing out. Which periods are years and in what order is
//! `vfi_analyze::years`'s, where a figure stands is `vfi_analyze::places`'s,
//! which currency a figure per share is in is `vfi_analyze::currency_at`'s,
//! and every form and sentence is analyze's. What is done here is a join: a
//! name to a CIK, and to each year what is held at the very period analyze
//! names, by its dates' characters.
//!
//! It types no name of a concept, a state, a way, a reason, a shape or a
//! unit. A contract's is asked of the contracts crate and analyze's of
//! analyze. The words it types are its records' own field names, and the few
//! states below, none of which is a case of analyze's or of a contract's.

use std::error::Error;
use std::path::Path;

use pyo3::prelude::*;
use vfi_analyze::catalogue::{
    Metric as Entry, Shape, Unit, note_said, price_reason_said, reason_said, series_named,
    shape_named, undrawn_said, unstated_said,
};
use vfi_analyze::settings::ShownDigits;
use vfi_analyze::{
    Codes, End, Figure, HeldYear, NoSuchMetric, Place, Places, Plot, SeriesOf, Written, catalogue,
    currency_at, places, years,
};
use vfi_contracts::analyze_store::{
    BasisUnproven, CurrencyUnproven, HandOver, Metric, Names as Named, NoPrice, Note, Noted,
    Outcome, Prices, Reason, Results, StatedOtherwise,
};
use vfi_contracts::canonical_concepts::{
    Attempted, Concept, KeptBeside, Measure, Period, Resolution, Row, Rule, SetBy, SourceTag, Tie,
};
use vfi_contracts::fetch_analyze::{self, Answer, CloseCurrency, Crossing, SplitFactor, Splits};
use vfi_store::{LocalStore, Reads};

use crate::job::{self, Job, Refusal};
use crate::list::period;
use crate::names::Names;
use crate::place;
use crate::plain::Plain;
use crate::request;
use crate::said::{self, finished, name_if_any, published, sentence};

/// Analyze refused the series, in the words beside this.
const REFUSED: &str = "refused";
/// A year's figure has a place.
const STANDS: &str = "stands";
/// Nothing is held at a year's period, not even an absence.
const NOT_HELD: &str = "not_held";
/// The filings an unknown was left undecided between.
const TIED: &str = "tied";

type Fields = Vec<(&'static str, Plain)>;
type Handed = Result<Plain, Refusal>;

/// Starts the reading of one company and hands back its job at once.
///
/// `store` and `journal` are where each stands, as text. `cik` is the filer
/// as store keeps it, ten digits, and is asked of store as handed. `digits`
/// is how many significant digits a figure's shorter form is shown to, and
/// `steps` how many steps the figure farthest from zero stands from the zero
/// line of its series.
///
/// The job ends "done" with the company whole, or "refused" in the words of
/// what refused: `vfi-corpus`, for a store or a journal inside the
/// repository, before either is opened; analyze, for a count of digits or of
/// steps it does not admit, before either is opened; store, where it cannot
/// be opened or read; the ledger, where a journal that is there cannot be
/// read; and this operation, where store holds no such filer. Where no file
/// is at `journal`, none is made, and the company says that no name is held.
#[pyfunction]
pub(crate) fn company(store: String, journal: String, cik: String, digits: u32, steps: u32) -> Job {
    Job::over(vfi_jobs::start(move |_| {
        read(Path::new(&store), Path::new(&journal), &cik, digits, steps)
    }))
}

fn read(store: &Path, journal: &Path, cik: &str, digits: u32, steps: u32) -> job::Answer {
    place::outside("store", store)?;
    place::outside("journal", journal)?;
    let showing = Showing {
        digits: ShownDigits::of(digits).map_err(Refusal::of)?,
        steps,
    };
    // A series of nothing can be refused for its steps alone.
    places(&[], SeriesOf::Figure(Figure::Score), steps, showing.digits).map_err(Refusal::of)?;

    let kept = LocalStore::open(store)
        .map_err(Refusal::of)?
        .read(cik)
        .map_err(Refusal::of)?
        .ok_or_else(|| Refusal::of(format!("the store holds no company under the CIK {cik:?}")))?;
    let names = Names::at(journal).map_err(Refusal::of)?;
    let handover = kept.handover();

    let mut record = vec![("cik", Plain::text(handover.filer()))];
    record.extend(names.of(handover.filer()).map_err(Refusal::of)?);
    record.push(("written", Plain::text(kept.written())));
    record.extend(showing.whole(handover)?);
    Ok(record)
}

/// How figures are shown and how fine a series is drawn.
struct Showing {
    digits: ShownDigits,
    steps: u32,
}

impl Showing {
    fn whole(&self, handover: &HandOver) -> Result<Fields, Refusal> {
        let rows = handover.history().periods();
        let periods: Vec<Period> = rows.iter().map(|row| row.period().clone()).collect();
        let years = years(&periods);
        let results = handover
            .results()
            .iter()
            .map(|results| self.results(results))
            .collect::<Result<_, _>>()?;
        let series = Plain::Record(vec![
            (
                "metrics",
                Plain::list(&catalogue().metrics, |entry| {
                    self.metric_series(entry, handover.results(), rows, &years)
                }),
            ),
            (
                "concepts",
                Plain::list(Concept::ALL, |concept| {
                    self.concept_series(*concept, rows, &years)
                }),
            ),
        ]);
        Ok(vec![
            ("digits", Plain::Whole(self.digits.count().into())),
            ("steps", Plain::Whole(self.steps.into())),
            ("years", Plain::list(&years, year)),
            ("history", Plain::list(rows, row)),
            ("prices", prices(handover.prices())),
            ("premises", request::premises_told(handover.premises())),
            ("results", Plain::List(results)),
            ("series", series),
        ])
    }

    fn results(&self, results: &Results) -> Handed {
        let metrics = results
            .metrics()
            .iter()
            .map(|metric| self.metric(metric))
            .collect::<Result<_, _>>()?;
        Ok(Plain::Record(vec![
            ("period", period(results.period())),
            ("metrics", Plain::List(metrics)),
        ]))
    }

    fn metric(&self, metric: &Metric) -> Handed {
        let mut record = vec![
            ("metric", Plain::text(&metric.name)),
            ("state", Plain::text(metric.outcome.published_name())),
        ];
        match &metric.outcome {
            Outcome::Value { figure, notes } => {
                let what = Figure::Metric(&metric.name);
                let figure = said::figure(figure, what, self.digits).map_err(Refusal::of)?;
                record.extend([
                    ("figure", figure),
                    ("notes", Plain::list(notes.each(), note)),
                ]);
            }
            Outcome::Absent { reasons } => {
                record.push(("reasons", Plain::list(reasons.each(), reason)));
            }
        }
        Ok(Plain::Record(record))
    }

    /// A metric's figures over the years, each at the one of its year's two
    /// periods that has the shape the metric is stated at.
    fn metric_series(
        &self,
        entry: &Entry,
        results: &[Results],
        rows: &[Row],
        years: &[HeldYear],
    ) -> Plain {
        let stated: Vec<(&Period, Option<&Outcome>)> = years
            .iter()
            .map(|year| at_shape(year, entry.stated_at))
            .map(|at| (at, outcome_at(results, at, entry.name)))
            .collect();
        let series: Result<Vec<Option<Written<'_>>>, NoSuchMetric> = stated
            .iter()
            .map(|(at, outcome)| match outcome {
                Some(Outcome::Value { figure, .. }) => Ok(Some(Written {
                    figure,
                    codes: Codes::One(currency(entry, rows, at)?),
                })),
                Some(Outcome::Absent { .. }) | None => Ok(None),
            })
            .collect();
        let held: Vec<Option<&Outcome>> = stated.iter().map(|(_, outcome)| *outcome).collect();
        let drawn = match series {
            Ok(series) => self.drawn(&series, SeriesOf::Figure(Figure::Metric(entry.name)), &held),
            Err(why) => refused(&why),
        };
        Plain::Record(vec![
            ("metric", Plain::text(entry.name)),
            ("stated_at", Plain::text(shape_named(entry.stated_at))),
            ("drawn", drawn),
        ])
    }

    /// A concept's amounts over the years, each at the one of its year's two
    /// periods the concept is measured at.
    fn concept_series(&self, concept: Concept, rows: &[Row], years: &[HeldYear]) -> Plain {
        let stated_at = match concept.definition().measure {
            Measure::Flow => Shape::Duration,
            Measure::Balance => Shape::Instant,
        };
        let held: Vec<Option<&Resolution>> = years
            .iter()
            .map(|year| Some(row_at(rows, at_shape(year, stated_at))?.of(concept)))
            .collect();

        let series: Vec<Option<Written<'_>>> =
            held.iter().map(|state| state.and_then(amount)).collect();

        Plain::Record(vec![
            ("concept", Plain::text(concept.published_name())),
            ("stated_at", Plain::text(shape_named(stated_at))),
            (
                "drawn",
                self.drawn(&series, SeriesOf::Amount(concept), &held),
            ),
        ])
    }

    /// What `places` hands back of `series`, the figures of `held`, one for
    /// each year: its case by analyze's name, with the plot of a series that is
    /// placed and analyze's sentence for one that is not drawn.
    fn drawn<T>(
        &self,
        series: &[Option<Written<'_>>],
        of: SeriesOf<'_>,
        held: &[Option<T>],
    ) -> Plain {
        match places(series, of, self.steps, self.digits) {
            Ok(series) => {
                let mut record = vec![("state", Plain::text(series_named(&series)))];
                match &series {
                    Places::Placed(plot) => record.extend(plotted(plot, held)),
                    Places::ACount | Places::InMoreThanOneCurrency => {}
                }
                record.extend(undrawn_said(&series).map(|said| ("said", sentence(&said))));
                Plain::Record(record)
            }
            Err(why) => refused(&why),
        }
    }
}

fn refused(why: &dyn Error) -> Plain {
    Plain::Record(vec![
        ("state", Plain::text(REFUSED)),
        ("cause", Plain::text(&why.to_string())),
    ])
}

fn year(year: &HeldYear) -> Plain {
    Plain::Record(vec![
        ("year", period(year.year())),
        ("closes_at", period(year.closes_at())),
    ])
}

fn at_shape(year: &HeldYear, shape: Shape) -> &Period {
    match shape {
        Shape::Duration => year.year(),
        Shape::Instant => year.closes_at(),
    }
}

fn row_at<'a>(rows: &'a [Row], at: &Period) -> Option<&'a Row> {
    rows.iter().find(|row| row.period() == at)
}

/// The one currency analyze says a figure of `entry`'s metric at `at` is in,
/// or none: where analyze says none, where no row is held at `at`, and where
/// the metric is stated in no currency.
fn currency<'a>(
    entry: &Entry,
    rows: &'a [Row],
    at: &Period,
) -> Result<Option<&'a str>, NoSuchMetric> {
    match entry.unit {
        Unit::CurrencyPerShare => match row_at(rows, at) {
            Some(row) => currency_at(entry.name, row),
            None => Ok(None),
        },
        Unit::FractionOfOne
        | Unit::Multiple
        | Unit::Years
        | Unit::Signals
        | Unit::DiscriminantScore => Ok(None),
    }
}

fn outcome_at<'a>(results: &'a [Results], at: &Period, name: &str) -> Option<&'a Outcome> {
    let results = results.iter().find(|results| results.period() == at)?;
    let metric = results
        .metrics()
        .iter()
        .find(|metric| *metric.name == *name)?;
    Some(&metric.outcome)
}

/// The amount a concept resolved to with every tag it was read from, of which
/// there are none where it was set another way.
fn amount(state: &Resolution) -> Option<Written<'_>> {
    match state {
        Resolution::Value { amount, set_by } => Some(Written {
            figure: amount,
            codes: Codes::OfTags(match set_by {
                SetBy::Read { source_tags, .. } => source_tags,
                SetBy::Asserted { .. } | SetBy::Silence { .. } => &[],
            }),
        }),
        Resolution::NotApplicable { .. } | Resolution::Unknown { .. } => None,
    }
}

fn plotted<T>(plot: &Plot, held: &[Option<T>]) -> Fields {
    vec![
        ("least", end(plot.least())),
        ("greatest", end(plot.greatest())),
        ("line", Plain::Whole(plot.line().into())),
        ("height", Plain::Whole(plot.height())),
        ("currency", name_if_any(plot.currency())),
        (
            "places",
            Plain::list(held.iter().zip(plot.places()), |at| match at {
                (_, Some(place)) => stands(place),
                (Some(_), None) => said::none(),
                (None, None) => Plain::state(NOT_HELD),
            }),
        ),
    ]
}

fn end(end: &End) -> Plain {
    Plain::Record(vec![
        ("written", Plain::text(end.written())),
        ("shown", Plain::text(end.shown())),
        (
            "states_another_number",
            Plain::Truth(end.states_another_number()),
        ),
    ])
}

fn stands(place: &Place) -> Plain {
    Plain::Record(vec![
        ("state", Plain::text(STANDS)),
        ("steps", Plain::Whole(place.steps().into())),
        ("below", Plain::Truth(place.below())),
    ])
}

fn row(row: &Row) -> Plain {
    Plain::Record(vec![
        ("period", period(row.period())),
        (
            "concepts",
            Plain::list(row.concepts(), |(concept, state)| line(concept, state)),
        ),
    ])
}

fn line(concept: Concept, state: &Resolution) -> Plain {
    let mut record = vec![
        ("concept", Plain::text(concept.published_name())),
        ("state", Plain::text(state.published_name())),
    ];
    match state {
        Resolution::Value { amount, set_by } => {
            record.extend([("amount", published(amount)), ("set_by", way(set_by))]);
        }
        Resolution::NotApplicable { excluded } => record.extend([
            ("kind", Plain::text(excluded.kind().published_name())),
            (
                "applies_to",
                Plain::list(excluded.clause().kinds(), |kind| {
                    Plain::text(kind.published_name())
                }),
            ),
        ]),
        Resolution::Unknown { attempted } => record.extend([
            (
                "attempted",
                Plain::list(attempted.in_each_filing(), attempt),
            ),
            ("tie", attempted.tie().map_or_else(said::none, tie)),
        ]),
    }
    Plain::Record(record)
}

fn way(set_by: &SetBy) -> Plain {
    let mut record = vec![("way", Plain::text(set_by.published_name()))];
    match set_by {
        SetBy::Read {
            source_tags,
            filing,
            rule: read_by,
            kept_beside,
        } => record.extend([
            ("source_tags", Plain::list(source_tags, tag)),
            ("filing", Plain::text(filing)),
            ("rule", rule(read_by)),
            ("kept_beside", Plain::list(kept_beside, beside)),
        ]),
        SetBy::Asserted {
            rule: stated_by,
            filing,
        } => record.extend([("filing", Plain::text(filing)), ("rule", rule(stated_by))]),
        SetBy::Silence { reading, registry } => record.extend([
            ("reading", Plain::text(reading.published_name())),
            ("registry", Plain::text(registry)),
        ]),
    }
    Plain::Record(record)
}

fn beside(kept: &KeptBeside) -> Plain {
    Plain::Record(vec![
        ("amount", published(&kept.amount)),
        ("source_tags", Plain::list(&kept.source_tags, tag)),
        ("rule", rule(&kept.rule)),
    ])
}

fn tag(tag: &SourceTag) -> Plain {
    Plain::Record(vec![
        ("taxonomy", Plain::text(&tag.taxonomy)),
        ("tag", Plain::text(&tag.tag)),
        ("currency", name_if_any(tag.currency.as_deref())),
    ])
}

fn rule(rule: &Rule) -> Plain {
    Plain::Record(vec![
        ("registry", Plain::text(&rule.registry)),
        ("id", Plain::text(&rule.id)),
    ])
}

fn attempt(attempted: &Attempted) -> Plain {
    Plain::Record(vec![
        ("filing", Plain::text(attempted.accession())),
        (
            "declined",
            Plain::list(attempted.attempt().declined(), |declined| {
                Plain::Record(vec![
                    ("candidate", Plain::text(&declined.candidate)),
                    ("rule", Plain::text(&declined.rule)),
                ])
            }),
        ),
    ])
}

fn tie(tie: &Tie) -> Plain {
    Plain::Record(vec![
        ("state", Plain::text(TIED)),
        (
            "filings",
            Plain::list(tie.accessions(), |filing| Plain::text(filing)),
        ),
    ])
}

fn note(note: &Note) -> Plain {
    let names = note.names();
    let Noted::StatedOtherwise { stated_otherwise } = names;
    let (StatedOtherwise::OtherSign {
        concept,
        period: at,
    }
    | StatedOtherwise::OtherSize {
        concept,
        period: at,
    }) = stated_otherwise;
    let mut record = vec![
        ("note", Plain::text(names.published_name())),
        ("shape", Plain::text(stated_otherwise.published_name())),
    ];
    record.extend(input(*concept, at));
    record.push(("said", sentence(&note_said(note))));
    Plain::Record(record)
}

/// A reason of an absence: its name, its shape's where it takes one, what it
/// carries, and its sentence as analyze finished it.
fn reason(reason: &Reason) -> Plain {
    let names = reason.names();
    let mut record = vec![("reason", Plain::text(names.published_name()))];
    match names {
        Named::InputNotApplicable {
            concept,
            period: at,
        }
        | Named::InputUnknown {
            concept,
            period: at,
        } => record.extend(input(*concept, at)),
        Named::NoPeriod {
            computing_at,
            sought_by,
        } => record.extend([
            ("computing_at", period(computing_at)),
            ("sought_by", Plain::text(sought_by)),
        ]),
        Named::NoPrice { no_price } => {
            record.push(("shape", Plain::text(no_price.published_name())));
            match no_price {
                NoPrice::NotAsked {} => {}
                NoPrice::DateNotAsked { date } => record.push(("date", Plain::text(date))),
                NoPrice::AnsweredAbsent { date_asked } => {
                    record.push(("date_asked", Plain::text(date_asked)));
                }
            }
        }
        Named::BasisUnproven { basis_unproven } => {
            record.push(("shape", Plain::text(basis_unproven.published_name())));
            record.extend(basis(basis_unproven));
        }
        Named::Declined { condition } => record.push(("condition", Plain::text(condition))),
        Named::CurrencyUnproven { currency_unproven } => {
            record.push(("shape", Plain::text(currency_unproven.published_name())));
            match currency_unproven {
                CurrencyUnproven::CurrencyDiffers {
                    concept,
                    period: at,
                }
                | CurrencyUnproven::CurrencyUnstated {
                    concept,
                    period: at,
                } => record.extend(input(*concept, at)),
                CurrencyUnproven::CloseCurrencyUnstated {} => {}
            }
        }
    }
    record.push(("said", finished(reason_said(reason))));
    Plain::Record(record)
}

fn input(concept: Concept, at: &Period) -> [(&'static str, Plain); 2] {
    [
        ("concept", Plain::text(concept.published_name())),
        ("period", period(at)),
    ]
}

fn basis(unproven: &BasisUnproven) -> Fields {
    let (own, period_end, trading_date) = match unproven {
        BasisUnproven::SplitsAbsent {} => return Vec::new(),
        BasisUnproven::NotCovered {
            covered_range,
            period_end,
            trading_date,
        } => {
            let range = Plain::Record(vec![
                ("from", Plain::text(&covered_range.from)),
                ("through", Plain::text(&covered_range.through)),
            ]);
            (("covered_range", range), period_end, trading_date)
        }
        BasisUnproven::SplitWithin {
            split: within,
            period_end,
            trading_date,
        } => (("split", split(within)), period_end, trading_date),
    };
    vec![
        own,
        ("period_end", Plain::text(period_end)),
        ("trading_date", Plain::text(trading_date)),
    ]
}

fn prices(prices: &Prices) -> Plain {
    let mut record = vec![("state", Plain::text(prices.published_name()))];
    match prices {
        Prices::Asked { crossing } => record.extend(crossed(crossing)),
        Prices::NotAsked {} => {}
    }
    Plain::Record(record)
}

/// The crossing, but for its CIK, which a hand-over holds to be the filer's.
fn crossed(crossing: &Crossing) -> Fields {
    vec![
        ("ticker", Plain::text(&crossing.ticker)),
        ("at_valuation_date", answer(&crossing.at_valuation_date)),
        (
            "at_earlier_dates",
            Plain::list(&crossing.at_earlier_dates, answer),
        ),
        ("splits", splits(&crossing.splits)),
        ("close_currency", close_currency(&crossing.close_currency)),
    ]
}

fn answer(answer: &Answer) -> Plain {
    let mut record = vec![
        ("state", Plain::text(answer.published_name())),
        ("date_asked", Plain::text(answer.date_asked())),
    ];
    match answer {
        Answer::Price {
            trading_date,
            close,
            retrieved_from,
            ..
        } => record.extend([
            ("trading_date", Plain::text(trading_date)),
            ("close", published(close)),
            ("retrieved_from", Plain::text(retrieved_from)),
        ]),
        Answer::Absence { reason, .. } => record.push(("reason", price_reason(reason))),
    }
    Plain::Record(record)
}

fn price_reason(reason: &fetch_analyze::Reason) -> Plain {
    use fetch_analyze::Reason::{
        AllowanceSpent, CloseTooOld, KeyNotAHeaderValue, NoClose, NoKey, Refused, Unreachable,
        Unreadable,
    };
    let mut record = vec![("reason", Plain::text(reason.published_name()))];
    match reason {
        NoKey {} | KeyNotAHeaderValue {} | NoClose {} => {}
        AllowanceSpent { allowance } => record.push(("allowance", Plain::text(allowance))),
        Refused { status } => record.push(("status", Plain::Whole((*status).into()))),
        Unreachable { why } | Unreadable { why } => record.push(("why", Plain::text(why))),
        CloseTooOld { last_traded } => record.push(("last_traded", Plain::text(last_traded))),
    }
    record.push(("said", sentence(&price_reason_said(reason))));
    Plain::Record(record)
}

fn splits(splits: &Splits) -> Plain {
    Plain::Record(vec![
        ("state", Plain::text(splits.published_name())),
        match splits {
            Splits::Listed { factors } => ("factors", Plain::list(factors, split)),
            Splits::Absence { reason } => ("reason", price_reason(reason)),
        },
    ])
}

fn split(split: &SplitFactor) -> Plain {
    Plain::Record(vec![
        ("date", Plain::text(&split.date)),
        ("factor", published(&split.factor)),
    ])
}

fn close_currency(currency: &CloseCurrency) -> Plain {
    let mut record = vec![("state", Plain::text(currency.published_name()))];
    match currency {
        CloseCurrency::Stated {
            code,
            retrieved_from,
        } => record.extend([
            ("code", Plain::text(code)),
            ("retrieved_from", Plain::text(retrieved_from)),
        ]),
        CloseCurrency::Unstated { reason } => record.push((
            "reason",
            Plain::Record(vec![
                ("reason", Plain::text(reason.published_name())),
                ("said", sentence(&unstated_said(*reason))),
            ]),
        )),
    }
    Plain::Record(record)
}
