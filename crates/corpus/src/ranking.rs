//! The ranking's caller, under "The ranking" of
//! `docs/adr/who-runs-the-corpus-pass-and-writes-to-store.md`: it reads store
//! through `chosen` alone, handing it `vfi-analyze`'s `read_at` to say which
//! periods of a filer a ranking reads, and hands `rank_read` what store
//! answers and the user's request. The filers and their rows are of one
//! transaction. The year read, the screen, the shares and the score are
//! analyze's, under `docs/adr/how-a-ranking-scores-and-orders-companies.md`.

use std::collections::BTreeSet;
use std::fmt;

use vfi_analyze::rank::{self, Answer, Cell, Filer, Found, Refusal, Request, Row, Stored};
use vfi_contracts::canonical_concepts::Period;
use vfi_store::{Reads, Unread};

/// Why a ranking gave back no answer.
#[derive(Debug)]
pub enum Unranked {
    /// Store could not be read. Nothing was ranked.
    Unread(Unread),
    /// `rank` refused the request, naming its cause.
    Refused(Refusal),
}

impl fmt::Display for Unranked {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unranked::Unread(why) => write!(out, "store could not be read: {why}"),
            Unranked::Refused(refusal) => write!(out, "the ranking was refused: {refusal}"),
        }
    }
}

impl std::error::Error for Unranked {}

/// [`rank_stored`](crate::rank_stored)'s work.
pub(crate) fn ranked<S: Reads>(store: &S, request: &Request) -> Result<Answer, Unranked> {
    let metrics = named(request);
    let chosen = store
        .chosen(&metrics, &request.premises, &|durations| {
            rank::read_at(durations, &request.as_of)
        })
        .map_err(Unranked::Unread)?;

    let row = |cik: &str, period: &Period, read: Option<&vfi_store::Row>| Row {
        cik: cik.into(),
        period: period.clone(),
        cells: read.map_or_else(Vec::new, |read| {
            metrics
                .iter()
                .zip(read.cells())
                .map(|(metric, found)| Cell {
                    metric: metric.clone(),
                    found: found_of(found),
                })
                .collect()
        }),
    };
    let mut filers = Vec::with_capacity(chosen.filers().len());
    let mut rows = Vec::new();
    for held in chosen.filers() {
        filers.push(Filer {
            cik: held.cik().into(),
            written: held.written().into(),
            premises: request.premises.clone(),
            valuation_date: held.valuation_date().map(Box::from),
        });
        // The durations in store's order and then the instants, which is the
        // order `rank` reads a filer's rows in where two years end on one
        // day.
        rows.extend(held.durations().iter().map(|duration| {
            let read = held.rows().iter().find(|read| read.period() == duration);
            row(held.cik(), duration, read)
        }));
        rows.extend(
            held.rows()
                .iter()
                .filter(|read| matches!(read.period(), Period::Instant { .. }))
                .map(|read| row(held.cik(), read.period(), Some(read))),
        );
    }

    rank::rank_read(&Stored { filers, rows }, chosen.unheld(), request).map_err(Unranked::Refused)
}

/// The metrics `request` names, each once, in byte order.
fn named(request: &Request) -> Vec<Box<str>> {
    let named: BTreeSet<&str> = request
        .screen
        .iter()
        .map(|condition| condition.metric())
        .chain(
            request
                .ranking
                .iter()
                .flat_map(|ranking| &ranking.criteria)
                .map(|criterion| &*criterion.metric),
        )
        .collect();
    named.into_iter().map(Box::from).collect()
}

/// Store's cell in `rank`'s terms. An absence's shapes are already the names
/// `rank` reads: each reason's name, or its name and shape joined by `.`. A
/// figure's notes are handed on as store keeps them, for the answer to carry
/// beside the figure.
fn found_of(found: &vfi_store::Found) -> Found {
    match found {
        vfi_store::Found::Value { figure, notes } => Found::Value {
            figure: figure.clone(),
            notes: notes.clone(),
        },
        vfi_store::Found::Absent { shapes } => Found::Absent {
            reasons: shapes.clone(),
        },
        vfi_store::Found::NotHeld => Found::NotHeld,
    }
}
