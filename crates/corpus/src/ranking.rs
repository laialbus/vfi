//! The ranking's caller, under "The ranking" of
//! `docs/adr/who-runs-the-corpus-pass-and-writes-to-store.md`: it reads store
//! through `held` and `query` and hands `vfi-analyze`'s `rank` the rows and
//! the user's request. The screen, the year read, the shares and the score are
//! `rank`'s, under `docs/adr/how-a-ranking-scores-and-orders-companies.md`.

use std::collections::BTreeSet;
use std::fmt;

use vfi_analyze::rank::{self, Answer, Cell, Filer, Found, Refusal, Request, Row, Stored};
use vfi_store::{Filers, Periods, Query, Reads, Under, Unread};

use crate::alike;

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

/// `rank`'s answer to `request` over every filer `store` holds under the
/// request's premises, each with every row store holds for it.
///
/// The one query asks the metrics the request names, at every period, under
/// its premises, of any filer, with no condition and no order. It binds the
/// method version, the settings and one value per metric named, whatever the
/// number of filers held.
pub fn rank_stored<S: Reads>(store: &S, request: &Request) -> Result<Answer, Unranked> {
    let filers: Vec<Filer> = store
        .held()
        .map_err(Unranked::Unread)?
        .into_iter()
        .filter(|held| alike(held.premises(), &request.premises))
        .map(|held| Filer {
            cik: held.cik().into(),
            written: held.written().into(),
            premises: held.premises().clone(),
            valuation_date: held.valuation_date().map(Box::from),
        })
        .collect();

    let query = query(request);
    let answer = store.query(&query).map_err(Unranked::Unread)?;
    let rows = answer
        .rows()
        .iter()
        .map(|row| Row {
            cik: row.cik().into(),
            period: row.period().clone(),
            cells: query
                .metrics
                .iter()
                .zip(row.cells())
                .map(|(metric, found)| Cell {
                    metric: metric.clone(),
                    found: found_of(found),
                })
                .collect(),
        })
        .collect();

    rank::rank(&Stored { filers, rows }, request).map_err(Unranked::Refused)
}

/// The metrics `request` names, each once, at every period, under its
/// premises.
fn query(request: &Request) -> Query {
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
    Query {
        metrics: named.into_iter().map(Box::from).collect(),
        periods: Periods::Any,
        premises: Under::Premises(request.premises.clone()),
        filers: Filers::Any,
        conditions: Vec::new(),
        order: None,
    }
}

/// Store's cell in `rank`'s terms. An absence's shapes are already the names
/// `rank` reads: each reason's name, or its name and shape joined by `.`.
fn found_of(found: &vfi_store::Found) -> Found {
    match found {
        vfi_store::Found::Value { figure } => Found::Value {
            figure: figure.clone(),
        },
        vfi_store::Found::Absent { shapes } => Found::Absent {
            reasons: shapes.clone(),
        },
        vfi_store::Found::NotHeld => Found::NotHeld,
    }
}
