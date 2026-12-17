//! Valuing a shortlist: each filer's history handed to analyze, beside the
//! closes of a ticker EDGAR's map lists for it where a price is requested.
//!
//! This is not a pipeline stage. It sits above the pipeline, calls fetch and
//! then analyze, and no stage depends on it. Why, and everything it does for a
//! filer, is `docs/adr/which-crate-asks-for-prices-and-calls-analyze.md`.
//!
//! [`value`] is the one entry point, called once per shortlist. It keeps
//! nothing: what it reads, opens and builds for one call is dropped when the
//! call returns.
//!
//! The key and the spent record's path are held apart, the key by [`Quotes`]
//! and the path by [`Spent`], because the `secrets` gate refuses the disk in
//! any file that names the key's type. The ticker list, asked for with no key,
//! is [`Tickers`]'s.

mod dates;
mod key;
mod pairing;
mod reason;
mod record;
mod tickers;

use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::sync::Arc;

use vfi_analyze::{AnotherFiler, Settings, analyze};
use vfi_contracts::analyze_store::HandOver;
use vfi_contracts::canonical_concepts::History;
use vfi_contracts::fetch_analyze::Crossing;
use vfi_fetch::funnel::Calendar;
use vfi_fetch::price::spent::Journal;
use vfi_fetch::price::{Ask, Date, PriceProvider};
use vfi_fetch::{Cik, Clock, Egress, Ticker, Transport, seed_set};

pub use key::Quotes;
pub use reason::Unpriced;
pub use record::Spent;
pub use tickers::Tickers;

/// What a call that asks prices is handed beside the histories and settings.
pub struct PriceRequest<E, T, C, W, L> {
    /// The date the valuation is for, written `YYYY-MM-DD`. The caller names
    /// it, and nothing here reads a clock for it.
    pub valuation_date: Box<str>,
    /// For a filer, the ticker the user chose to price it at.
    pub chosen: BTreeMap<Cik, Ticker>,
    /// Where EDGAR's ticker map is asked for, carrying the declaration.
    pub edgar: Egress<E>,
    /// The key, Tiingo's transport and the clock its pace reads.
    pub quotes: Quotes<T, C>,
    /// Where Tiingo's ticker list is asked for, which states the closes'
    /// currency.
    pub tickers: Tickers<L>,
    /// The spent record's path and the wall clock its entries are stamped from.
    pub spent: Spent<W>,
}

/// What one call gives back.
#[derive(Debug)]
pub struct Valuation {
    /// One per history, in the order handed.
    pub filers: Vec<Valued>,
    /// Why each entry the spent record took did not land in its file, oldest
    /// first. Empty where no record was opened.
    pub unwritten: Vec<io::Error>,
}

/// What came of one history.
#[derive(Debug)]
pub enum Valued {
    /// Analyze's hand-over, unchanged, and what came of pricing it.
    Reached {
        /// What analyze returned.
        hand_over: HandOver,
        /// Whether a price was asked, and if not why.
        price: Priced,
    },
    /// The stop check cut the call off before this history, handed back as it
    /// came.
    NotReached {
        /// The history.
        history: History,
    },
}

/// Whether a price was asked for a filer.
#[derive(Clone, Debug)]
pub enum Priced {
    /// The call made no price request.
    NotRequested,
    /// A price was asked. The crossing in the hand-over names the ticker.
    Asked {
        /// Where the user chose the ticker and the map lists others for the
        /// filer, those others, in the map's order. Otherwise none.
        chosen_among: Option<Vec<Ticker>>,
    },
    /// A price was requested and none was asked, for this reason.
    NotAsked {
        /// Why.
        reason: Unpriced,
    },
}

/// Why a call gave back nothing.
#[derive(Debug)]
pub enum Unvalued {
    /// The valuation date is not a calendar date written `YYYY-MM-DD`. Nothing
    /// was sent.
    NotADate {
        /// The date as it was handed.
        written: Box<str>,
    },
    /// Analyze refused a crossing as another filer's. The crossing's filer is
    /// copied from its history, so this is a defect here.
    AnotherFiler(AnotherFiler),
}

impl fmt::Display for Unvalued {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unvalued::NotADate { written } => write!(
                f,
                "the valuation date {written:?} is not a calendar date written YYYY-MM-DD"
            ),
            Unvalued::AnotherFiler(another) => another.fmt(f),
        }
    }
}

impl std::error::Error for Unvalued {}

impl From<AnotherFiler> for Unvalued {
    fn from(another: AnotherFiler) -> Self {
        Unvalued::AnotherFiler(another)
    }
}

/// Each of `histories` analyzed under `settings`, priced where `prices` is a
/// request and a ticker pairs with the filer.
///
/// `stop` is called between one history and the next, and never before the
/// first. Once it answers true, every history not yet reached is handed back
/// as not reached, and it is not called again.
pub fn value<E, T, C, W, L>(
    histories: Vec<History>,
    settings: &Settings,
    prices: Option<PriceRequest<E, T, C, W, L>>,
    stop: impl FnMut() -> bool,
) -> Result<Valuation, Unvalued>
where
    E: Transport,
    T: Transport,
    C: Clock + 'static,
    W: Calendar,
    L: Transport,
{
    let Some(request) = prices else {
        let filers = each(histories, stop, |history| {
            unpriced(history, settings, Priced::NotRequested)
        })?;
        return Ok(Valuation {
            filers,
            unwritten: Vec::new(),
        });
    };

    let PriceRequest {
        valuation_date,
        chosen,
        mut edgar,
        quotes,
        tickers,
        spent,
    } = request;
    let Some(valuation) = Date::read(&valuation_date) else {
        return Err(Unvalued::NotADate {
            written: valuation_date,
        });
    };

    let mut journal = match spent.open() {
        Ok(journal) => journal,
        Err(reason) => return none_asked(histories, settings, stop, &reason, Vec::new()),
    };
    let unwritten = |journal: &Journal| {
        journal
            .unwritten()
            .iter()
            .map(|why| io::Error::new(why.kind(), why.to_string()))
            .collect()
    };

    let map = match seed_set(&mut edgar) {
        Ok(seeds) => pairing::Map::of(&seeds),
        Err(unretrieved) => {
            let reason = Unpriced::MapUnretrieved(Arc::new(unretrieved));
            return none_asked(histories, settings, stop, &reason, unwritten(&journal));
        }
    };
    let tickers = match tickers.read() {
        Ok(tickers) => tickers,
        Err(reason) => return none_asked(histories, settings, stop, &reason, unwritten(&journal)),
    };
    let mut provider = quotes.provider(tickers);

    let filers = each(histories, stop, |history| {
        let choice = chosen
            .iter()
            .find(|(cik, _)| cik.to_string() == history.filer())
            .map(|(_, ticker)| ticker);
        let paired = map.pair(history.filer(), choice).and_then(|paired| {
            let earlier = dates::earlier(&history, valuation);
            Ask::new(&paired.ticker, &valuation_date, &earlier)
                .map(|ask| (ask, paired.chosen_among))
                .map_err(Unpriced::Unaskable)
        });
        let (ask, chosen_among) = match paired {
            Ok(asked) => asked,
            Err(reason) => return unpriced(history, settings, Priced::NotAsked { reason }),
        };

        let answers = provider.ask(&ask, &mut journal, spent.wall());
        let crossing = Crossing {
            cik: history.filer().into(),
            ticker: ask.ticker().as_str().into(),
            at_valuation_date: answers.at_valuation_date,
            at_earlier_dates: answers.at_earlier_dates,
            splits: answers.splits,
            close_currency: answers.close_currency,
        };
        Ok(Valued::Reached {
            hand_over: analyze(history, Some(crossing), settings)?,
            price: Priced::Asked { chosen_among },
        })
    })?;

    Ok(Valuation {
        filers,
        unwritten: unwritten(&journal),
    })
}

/// Every history, through `reach` until `stop` answers true between two of
/// them, and handed back as not reached from then on.
fn each(
    histories: Vec<History>,
    mut stop: impl FnMut() -> bool,
    mut reach: impl FnMut(History) -> Result<Valued, AnotherFiler>,
) -> Result<Vec<Valued>, AnotherFiler> {
    let mut filers = Vec::with_capacity(histories.len());
    let mut stopped = false;
    for (at, history) in histories.into_iter().enumerate() {
        if at > 0 && !stopped {
            stopped = stop();
        }
        if stopped {
            filers.push(Valued::NotReached { history });
        } else {
            filers.push(reach(history)?);
        }
    }
    Ok(filers)
}

/// Every history analyzed with no crossing, each beside `reason`.
fn none_asked(
    histories: Vec<History>,
    settings: &Settings,
    stop: impl FnMut() -> bool,
    reason: &Unpriced,
    unwritten: Vec<io::Error>,
) -> Result<Valuation, Unvalued> {
    let filers = each(histories, stop, |history| {
        let reason = reason.clone();
        unpriced(history, settings, Priced::NotAsked { reason })
    })?;
    Ok(Valuation { filers, unwritten })
}

fn unpriced(history: History, settings: &Settings, price: Priced) -> Result<Valued, AnotherFiler> {
    Ok(Valued::Reached {
        hand_over: analyze(history, None, settings)?,
        price,
    })
}
