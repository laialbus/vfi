//! Analyze stage: derives metrics from facts and settings. Pure.
//!
//! There are two entry points. [`analyze`] derives one filer's metrics; why it
//! takes and returns what it does is `docs/adr/what-analyze-takes-and-returns.md`.
//! [`rank`] screens and scores companies over the rows store keeps; why is
//! `docs/adr/how-a-ranking-scores-and-orders-companies.md`. Everything either
//! reads is handed to it on the call, and nothing outlives the call.
//!
//! Beside [`rank`] stand [`rank::read_at`], which says which of one filer's
//! periods a ranking reads, and [`rank::rank_read`], which gives [`rank`]'s
//! answer over the cells of those rows alone and the metrics store says no
//! row holds. Why is
//! `docs/adr/what-a-ranking-over-the-whole-corpus-costs-and-what-the-landing-view-is-handed.md`.
//!
//! Beside them stand two functions that derive nothing and read no history.
//! [`shorter`] writes the shorter form a reader is shown in place of a
//! figure, from the figure as written, what the figure is and the count of
//! digits to show, and says whether the form states another number.
//! [`grouped`] groups the whole part of a number that has no shorter form
//! and changes no digit of it. Why is
//! `docs/adr/how-a-figure-is-written-shorter-for-a-reader.md`. Neither keeps
//! anything, and nothing analyze computes reads what either writes: a rank, a
//! score and every comparison is made on the figure as written.
//!
//! Beside those two stands [`places`], for a trend. It is handed the written
//! figures of one thing in order, each a figure or an absence, what they are
//! figures of, and a count of steps, and hands back how many whole steps
//! from a zero line each figure is drawn, the range, which always holds
//! zero, where the line stands and how many steps tall the plot is. A series
//! of a whole number that counts, or in more than one currency, is handed
//! back as that and not placed: an amount is handed in with every tag it was
//! read from, a figure analyze wrote with its one code or none, and the
//! currencies they carry are judged here. A zero is the same in every
//! currency and never keeps a series from being placed, and a series placed
//! says which one currency it is in, or that it is in none. Why is
//! `docs/adr/which-currency-a-series-over-years-is-drawn-in.md`.
//! [`catalogue::series_named`] names what a series is handed back as, and
//! [`catalogue::undrawn_said`] says why one is not drawn. Why is
//! `docs/adr/what-each-view-shows-and-how-it-is-laid-out.md`. It keeps
//! nothing, and nothing analyze computes reads a place.
//!
//! With it stands [`currency_at`], which says which currency a figure per
//! share is in, so that the figure is handed to [`places`] with its one code
//! or none. It is handed a metric's name and the row of the history at the
//! period the figure is stated at, and asks of the amounts there the one rule
//! that says when amounts share a currency. Why is
//! `docs/adr/which-currency-a-series-over-years-is-drawn-in.md`. It derives no
//! figure, reads no setting and keeps nothing.
//!
//! With them stands [`years`], for a statement and a trend, which each show a
//! company by year. Handed the periods one filer holds, it hands back each
//! duration that is a year, earliest first by the day it ends, and with each
//! the instant it closes at, whether or not the filer holds a period there.
//! A year is what the one year test finds one: the test a metric stated over
//! a year asks of the duration it computes at, and a ranking for each filer's
//! latest year. Why is
//! `docs/adr/what-each-view-shows-and-how-it-is-laid-out.md`, under "A
//! trend". It keeps nothing, and nothing analyze computes reads what it hands
//! back.
//!
//! Analyze also says, for a reader, what each figure, setting and reason
//! is. [`catalogue()`] makes the catalogue from the definitions each time it
//! is asked: every metric with its parts, every setting, unit, shape of
//! period and concept, and the sentence of every reason, condition and note,
//! under the method version and the ranking version it describes. A part is
//! its words, or it says that they are not yet written. It also holds one
//! entry for each term of the trade, and says of everything else which
//! entries explain the terms its parts use. Why is
//! `docs/adr/where-a-term-of-the-trade-is-explained-once.md`.
//! [`catalogue::reason_said`], [`catalogue::note_said`],
//! [`catalogue::price_reason_said`], [`catalogue::unstated_said`] and
//! [`catalogue::apart_said`] are handed one reason, note or reason a company
//! is listed apart and hand back its sentence whole, every place filled.
//! Why the words stand here, each beside the thing it describes, is
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`. They are read
//! by nothing a figure, a score or a place is worked out from.

use std::fmt;
use std::num::NonZeroU32;

use vfi_contracts::analyze_store::{HandOver, Premises, Prices, Results};
use vfi_contracts::canonical_concepts::History;
use vfi_contracts::fetch_analyze::Crossing;

mod arithmetic;
pub mod catalogue;
mod concepts;
mod constants;
mod date;
mod method;
mod metrics;
pub mod rank;
mod reasons;
pub mod settings;
mod terms;
mod words;
mod years;

pub use arithmetic::places::{
    Codes, End, Place, Places, Plot, RefusedSeries, SeriesOf, Written, places,
};
pub use arithmetic::shorter::{Figure, Grouped, NoShorterForm, Shorter, grouped, shorter};
pub use catalogue::catalogue;
pub use metrics::{NoSuchMetric, currency_at};
pub use rank::rank;
pub use settings::Settings;
pub use years::{HeldYear, years};

const VERSION: NonZeroU32 =
    NonZeroU32::new(method::METHOD_VERSION).expect("the method version is a positive integer");

/// The crossing names a filer other than the history's. That is a broken call,
/// so it stops here rather than crossing as a state of the data.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnotherFiler {
    history: Box<str>,
    crossing: Box<str>,
}

impl AnotherFiler {
    /// The filer the history is for, as its ten digits.
    pub fn history(&self) -> &str {
        &self.history
    }

    /// The filer the crossing names, as its ten digits.
    pub fn crossing(&self) -> &str {
        &self.crossing
    }
}

impl fmt::Display for AnotherFiler {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "the price crossing names filer {}, and the history is filer {}",
            self.crossing, self.history
        )
    }
}

impl std::error::Error for AnotherFiler {}

/// Every metric the method computes, by name, in the catalogue's order.
pub fn metric_names() -> impl Iterator<Item = &'static str> {
    metrics::names()
}

/// `history`'s filer's hand-over to store, from that filer's `prices`, or none
/// where no price was asked, under `settings`.
///
/// It records the premises every result was computed under: the method
/// version and every setting by name with the value used.
pub fn analyze(
    history: History,
    prices: Option<Crossing>,
    settings: &Settings,
) -> Result<HandOver, AnotherFiler> {
    if let Some(crossing) = &prices
        && *crossing.cik != *history.filer()
    {
        return Err(AnotherFiler {
            history: history.filer().into(),
            crossing: crossing.cik.clone(),
        });
    }

    let premises =
        Premises::under(VERSION, settings.used()).expect("a field is declared once in a struct");
    let results = results(&history, prices.as_ref(), settings);
    let prices = match prices {
        Some(crossing) => Prices::Asked { crossing },
        None => Prices::NotAsked {},
    };

    Ok(HandOver::of(history, prices, premises, results)
        .expect("the filer is checked above and each period is taken once"))
}

/// The results at each period the history holds, each once, holding every
/// metric stated at that period, beside `crossing`, under `settings`.
///
/// The history states each period once. A period it repeated would still be
/// one period, and is taken at its first row.
fn results(history: &History, crossing: Option<&Crossing>, settings: &Settings) -> Vec<Results> {
    let rows = history.periods();
    rows.iter()
        .enumerate()
        .filter(|(at, row)| !rows[..*at].iter().any(|seen| seen.period() == row.period()))
        .map(|(_, row)| {
            Results::at(
                row.period().clone(),
                metrics::at(row, rows, crossing, settings),
            )
            .expect("no two entries share a name")
        })
        .collect()
}
