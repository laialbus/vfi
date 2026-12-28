//! The store as a SQLite file at a path the caller names.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use miniz_oxide::deflate::compress_to_vec;
use miniz_oxide::inflate::decompress_to_vec;
use rusqlite::types::{Value, ValueRef};
use rusqlite::{
    Connection, ErrorCode, OpenFlags, OptionalExtension, Transaction, TransactionBehavior,
    params_from_iter,
};
use vfi_contracts::analyze_store::{HandOver, Metric, Outcome, Premises, Prices};
use vfi_contracts::canonical_concepts::Period;

use crate::encoding;
use crate::order;
use crate::{
    Answer, Chosen, Condition, Direction, Filers, Found, Held, HeldAt, Kept, Periods, Query, Reads,
    Refusal, Row, Under, Unopened, Unread, Unwritten, Writes,
};

/// Every table and index a store holds: the bytes of `schema/v2.sql`, which a
/// test holds this to. `create` runs these, and nothing else makes a store.
/// They are written out here because the engine reads no file at compile time
/// (`docs/adr/no-key-read-by-the-engine.md`).
pub(crate) const SCHEMA: &str = r#"-- A VFI store at schema version 2: every table and index it holds.
-- `LocalStore::create` runs exactly these bytes, and nothing else makes a
-- store. Why it is shaped this way is
-- docs/adr/what-store-keeps-and-its-interface.md, and why a value's cell
-- holds its notes' shapes is
-- docs/adr/what-a-reader-is-told-where-a-filers-own-tags-disagree.md.

-- Kept in the file, and outside the transaction, because a transaction
-- cannot change it.
PRAGMA journal_mode = WAL;

BEGIN;

-- One per filer held, from its last hand-over alone.
CREATE TABLE filer (
    -- As the hand-over's history names it.
    cik TEXT NOT NULL PRIMARY KEY,
    -- The time of the write, as the caller's characters.
    written TEXT NOT NULL,
    method_version INTEGER NOT NULL CHECK (method_version > 0),
    -- One `setting "<name>" "<value>"` line per setting, in the hand-over's
    -- encoding and in the order of their names, so one set of settings is
    -- spelled one way.
    settings TEXT NOT NULL,
    prices TEXT NOT NULL CHECK (prices IN ('asked', 'not_asked')),
    -- The date the crossing names as the valuation date, where prices were
    -- asked.
    valuation_date TEXT CHECK ((prices = 'asked') = (valuation_date IS NOT NULL)),
    -- The hand-over, whole, in the encoding v2.handover shows, compressed by
    -- raw DEFLATE: each figure kept beside a value read and each note of a
    -- figure among it. The rows below are read off it, and reading the filer
    -- checks that they agree.
    handover BLOB NOT NULL
) STRICT;

CREATE INDEX filer_premises ON filer (method_version, settings);

-- One per filer and period its hand-over holds results at. An instant and a
-- duration are two periods, whatever dates they share.
CREATE TABLE period (
    id INTEGER PRIMARY KEY,
    cik TEXT NOT NULL REFERENCES filer (cik),
    shape TEXT NOT NULL CHECK (shape IN ('instant', 'duration')),
    -- A duration's start. An instant has none.
    starts TEXT CHECK ((shape = 'duration') = (starts IS NOT NULL)),
    -- An instant's date, or a duration's end.
    ends TEXT NOT NULL
) STRICT;

CREATE INDEX period_filer ON period (cik);
CREATE UNIQUE INDEX period_instant ON period (cik, ends) WHERE starts IS NULL;
CREATE UNIQUE INDEX period_duration ON period (cik, starts, ends) WHERE starts IS NOT NULL;
CREATE INDEX period_ending ON period (ends, starts);
CREATE INDEX period_starting ON period (starts) WHERE starts IS NOT NULL;

-- One per period and metric its hand-over computed there. A metric with no
-- cell is not held, which is not an absence.
CREATE TABLE cell (
    period INTEGER NOT NULL REFERENCES period (id),
    metric TEXT NOT NULL,
    -- A value's characters, exactly as written. These are what is read back.
    figure TEXT,
    -- A value's order key, read off its characters. Compared byte by byte,
    -- two keys order their figures' numbers.
    order_key BLOB,
    -- An absence's reason shapes: each reason's name, and for a reason with a
    -- shape of its own, the name and shape joined by `.`, each once, in byte
    -- order, separated by one space. The reasons in full are in the kept
    -- hand-over.
    reasons TEXT,
    -- The note shapes of a value that carries a note: each note's name, and
    -- the name and the note's shape joined by `.`, each once, in byte order,
    -- separated by one space. A value with no note holds none here, and
    -- neither does an absence. The notes in full are in the kept hand-over.
    notes TEXT,
    PRIMARY KEY (period, metric),
    CHECK ((figure IS NULL) = (order_key IS NULL)),
    CHECK ((figure IS NULL) = (reasons IS NOT NULL)),
    CHECK (notes IS NULL OR (figure IS NOT NULL AND notes <> ''))
) STRICT, WITHOUT ROWID;

CREATE INDEX cell_order ON cell (metric, order_key);

PRAGMA user_version = 2;
-- `VFIS` in ASCII.
PRAGMA application_id = 1447446867;

COMMIT;
"#;

/// The `user_version` `SCHEMA` sets. A store at any other is refused, newer or
/// older, until a migration is written.
const VERSION: i32 = 2;

/// The `application_id` `SCHEMA` sets: `VFIS` in ASCII.
const APPLICATION_ID: i32 = 0x5646_4953;

/// How long a write waits for another writer to finish before it is `Busy`.
/// One filer's write is short, so another that runs past this is held up, not
/// merely slow.
const WAIT: Duration = Duration::from_secs(5);

/// The DEFLATE level the kept hand-over is compressed at: the level of
/// `gzip -6`, which the record's size estimate measured.
const LEVEL: u8 = 6;

/// Set on every connection, since none of them is kept in the file.
/// `temp_store` keeps SQLite's temporary files in memory, so nothing is
/// written outside the store's own path and the two files WAL keeps beside it.
const EVERY_CONNECTION: &str =
    "PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON; PRAGMA temp_store = MEMORY;";

/// A store in one SQLite file.
pub struct LocalStore {
    connection: Connection,
}

impl LocalStore {
    /// A new store at `path`, where nothing may be yet.
    pub fn create(path: &Path) -> Result<Self, Unopened> {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|why| match why.kind() {
                io::ErrorKind::AlreadyExists => Unopened::Exists,
                _ => Unopened::Io(why),
            })?;
        let made = connect(path).and_then(|connection| {
            connection.execute_batch(SCHEMA).map_err(unopened)?;
            Self::checked(connection)
        });
        if made.is_err() {
            let _ = fs::remove_file(path);
        }
        made
    }

    /// The store at `path`, which must be one at this schema version.
    pub fn open(path: &Path) -> Result<Self, Unopened> {
        match fs::metadata(path) {
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Err(Unopened::Missing),
            Err(why) => return Err(Unopened::Io(why)),
            Ok(_) => {}
        }
        Self::checked(connect(path)?)
    }

    /// The handle, once the file is shown to be a store at this version. Only
    /// reads before then, so a file refused is a file unchanged.
    fn checked(connection: Connection) -> Result<Self, Unopened> {
        let read = |pragma: &str| -> Result<i32, Unopened> {
            connection
                .query_row(&format!("PRAGMA {pragma}"), [], |row| row.get(0))
                .map_err(unopened)
        };
        if read("application_id")? != APPLICATION_ID {
            return Err(Unopened::NotAStore);
        }
        let found = read("user_version")?;
        if found != VERSION {
            return Err(Unopened::OtherVersion {
                found,
                expected: VERSION,
            });
        }
        connection
            .execute_batch(EVERY_CONNECTION)
            .map_err(unopened)?;
        connection.busy_timeout(WAIT).map_err(unopened)?;
        Ok(LocalStore { connection })
    }

    /// Sets how long this handle's writes wait for another writer, so that a
    /// test of `Busy` need not wait the whole of `WAIT`.
    #[cfg(test)]
    pub(crate) fn waiting(&self, wait: Duration) {
        self.connection.busy_timeout(wait).expect("the wait is set");
    }

    /// How SQLite plans to answer `query`: each line of `EXPLAIN QUERY PLAN`
    /// for the statement `query` runs, under the statement's own bindings, as
    /// its id, the id of the line it stands under, and what it says.
    #[cfg(test)]
    pub(crate) fn plan(&self, query: &Query) -> Result<Vec<(i64, i64, String)>, Unread> {
        let statement = Statement::of(query)?;
        let mut explained = self
            .connection
            .prepare(&format!("EXPLAIN QUERY PLAN {}", statement.text))
            .map_err(unread)?;
        explained
            .query_map(params_from_iter(&statement.values), |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(3)?))
            })
            .map_err(unread)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(unread)
    }

    /// `write`, calling `midway` once every change is made and before any is
    /// committed.
    pub(crate) fn write_then(
        &mut self,
        handover: &HandOver,
        written: &str,
        midway: impl FnOnce(),
    ) -> Result<(), Unwritten> {
        let cik = handover.filer();
        let filer = Filer::of(handover);
        let kept = compress_to_vec(encoding::encode(handover).as_bytes(), LEVEL);

        let transaction = self.writing()?;
        erase(&transaction, cik)?;
        transaction
            .execute(
                "INSERT INTO filer \
                 (cik, written, method_version, settings, prices, valuation_date, handover) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![
                    cik,
                    written,
                    filer.method_version,
                    filer.settings,
                    filer.prices,
                    filer.valuation_date,
                    kept
                ],
            )
            .map_err(unwritten)?;
        for results in handover.results() {
            let (shape, starts, ends) = columns(results.period());
            transaction
                .execute(
                    "INSERT INTO period (cik, shape, starts, ends) VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![cik, shape, starts, ends],
                )
                .map_err(unwritten)?;
            let period = transaction.last_insert_rowid();
            for metric in results.metrics() {
                let cell = Cell::of(results.period(), metric).map_err(Unwritten::Refused)?;
                transaction
                    .execute(
                        "INSERT INTO cell (period, metric, figure, order_key, reasons, notes) \
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        rusqlite::params![
                            period,
                            cell.metric,
                            cell.figure,
                            cell.order_key,
                            cell.reasons,
                            cell.notes
                        ],
                    )
                    .map_err(unwritten)?;
            }
        }
        midway();
        transaction.commit().map_err(unwritten)
    }

    /// A transaction that holds the write lock from its start, so a second
    /// writer waits at the start rather than failing part way.
    fn writing(&mut self) -> Result<Transaction<'_>, Unwritten> {
        self.connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(unwritten)
    }

    /// The periods and cells `cik` holds, as `Stated` reads them.
    fn stated(transaction: &Transaction<'_>, cik: &str) -> Result<Vec<Stated>, rusqlite::Error> {
        let mut statement = transaction.prepare(
            "SELECT period.id, period.shape, period.starts, period.ends, \
             cell.metric, cell.figure, cell.order_key, cell.reasons, cell.notes \
             FROM period LEFT JOIN cell ON cell.period = period.id \
             WHERE period.cik = ?1",
        )?;
        let mut rows = statement.query([cik])?;
        let mut periods: BTreeMap<i64, Stated> = BTreeMap::new();
        while let Some(row) = rows.next()? {
            let stated = periods.entry(row.get(0)?).or_insert(Stated {
                shape: row.get(1)?,
                starts: row.get(2)?,
                ends: row.get(3)?,
                cells: Vec::new(),
            });
            if let Some(metric) = row.get::<_, Option<String>>(4)? {
                stated.cells.push(Cell {
                    metric,
                    figure: row.get(5)?,
                    order_key: row.get(6)?,
                    reasons: row.get(7)?,
                    notes: row.get(8)?,
                });
            }
        }
        let mut stated: Vec<Stated> = periods.into_values().collect();
        for period in &mut stated {
            period.cells.sort();
        }
        stated.sort();
        Ok(stated)
    }
}

impl Reads for LocalStore {
    fn read(&self, cik: &str) -> Result<Option<Kept>, Unread> {
        let transaction = self.connection.unchecked_transaction().map_err(unread)?;
        let found = transaction
            .query_row(
                "SELECT written, method_version, settings, prices, valuation_date, handover \
                 FROM filer WHERE cik = ?1",
                [cik],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        Filer {
                            method_version: row.get(1)?,
                            settings: row.get(2)?,
                            prices: row.get(3)?,
                            valuation_date: row.get(4)?,
                        },
                        row.get::<_, Vec<u8>>(5)?,
                    ))
                },
            )
            .optional()
            .map_err(unread)?;
        let Some((written, filer, kept)) = found else {
            return Ok(None);
        };
        let damaged = |what: String| Unread::Damaged {
            cik: cik.into(),
            what: what.into(),
        };

        let text = decompress_to_vec(&kept)
            .ok()
            .and_then(|text| String::from_utf8(text).ok())
            .ok_or_else(|| damaged("the kept hand-over does not inflate to text".to_owned()))?;
        let handover = encoding::decode(&text)
            .map_err(|fault| damaged(format!("the kept hand-over does not decode: {fault}")))?;

        if handover.filer() != cik {
            return Err(damaged(format!(
                "the kept hand-over is {}'s",
                handover.filer()
            )));
        }
        if filer != Filer::of(&handover) {
            return Err(damaged(
                "its premises or prices disagree with its kept hand-over".to_owned(),
            ));
        }
        let expected = Stated::of(&handover).map_err(|refusal| {
            damaged(format!(
                "the kept hand-over holds what a write refuses: {refusal}"
            ))
        })?;
        if Self::stated(&transaction, cik).map_err(unread)? != expected {
            return Err(damaged(
                "its periods or cells disagree with its kept hand-over".to_owned(),
            ));
        }
        Ok(Some(Kept {
            handover,
            written: written.into(),
        }))
    }

    fn held(&self) -> Result<Vec<Held>, Unread> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT cik, written, method_version, settings, valuation_date \
                 FROM filer ORDER BY cik",
            )
            .map_err(unread)?;
        let mut rows = statement.query([]).map_err(unread)?;
        let mut held = Vec::new();
        while let Some(row) = rows.next().map_err(unread)? {
            let cik: String = row.get(0).map_err(unread)?;
            let damaged = |what: &str| Unread::Damaged {
                cik: cik.as_str().into(),
                what: what.into(),
            };
            let method_version = u32::try_from(row.get::<_, i64>(2).map_err(unread)?)
                .ok()
                .and_then(NonZeroU32::new)
                .ok_or_else(|| damaged("a method version that is no count above zero"))?;
            let settings = encoding::decode_settings(&row.get::<_, String>(3).map_err(unread)?)
                .map_err(|fault| damaged(&format!("its settings do not decode: {fault}")))?;
            let premises = Premises::under(method_version, settings)
                .ok_or_else(|| damaged("two settings that share a name"))?;
            held.push(Held {
                written: row.get::<_, String>(1).map_err(unread)?.into(),
                valuation_date: row
                    .get::<_, Option<String>>(4)
                    .map_err(unread)?
                    .map(Into::into),
                premises,
                cik: cik.into(),
            });
        }
        Ok(held)
    }

    fn query(&self, query: &Query) -> Result<Answer, Unread> {
        let statement = Statement::of(query)?;
        let transaction = self.connection.unchecked_transaction().map_err(unread)?;

        let mut named: BTreeSet<&str> = query.metrics.iter().map(|name| &**name).collect();
        named.extend(query.conditions.iter().map(|condition| match condition {
            Condition::Within { metric, .. }
            | Condition::Absent { metric, .. }
            | Condition::NotHeld { metric } => &**metric,
        }));
        named.extend(query.order.iter().map(|order| &*order.metric));
        let mut answer = Answer::default();
        for name in named {
            let held: bool = transaction
                .query_row(
                    "SELECT EXISTS (SELECT 1 FROM cell WHERE metric = ?1)",
                    [name],
                    |row| row.get(0),
                )
                .map_err(unread)?;
            if !held {
                answer.unheld.push(name.into());
            }
        }

        let mut prepared = transaction.prepare(&statement.text).map_err(unread)?;
        let mut found = prepared
            .query(params_from_iter(&statement.values))
            .map_err(unread)?;
        let mut premises: BTreeMap<(i64, String), Arc<Premises>> = BTreeMap::new();
        let mut current: Option<(i64, Row, bool)> = None;
        while let Some(at) = found.next().map_err(unread)? {
            let id: i64 = at.get(0).map_err(unread)?;
            if current.as_ref().is_none_or(|(held, ..)| *held != id) {
                if let Some((_, row, valued)) = current.take() {
                    answer.place(row, valued, query.order.is_some());
                }
                current = Some((
                    id,
                    begun(at, query, &mut premises)?,
                    at.get(7).map_err(unread)?,
                ));
            }
            let Some((_, row, _)) = current.as_mut() else {
                unreachable!("a row was begun above");
            };
            let ValueRef::Text(metric) = at.get_ref(8).map_err(unread)? else {
                continue;
            };
            let cell = cell_of(at, 9, &row.cik)?;
            place(&mut row.cells, &query.metrics, metric, cell);
        }
        if let Some((_, row, valued)) = current.take() {
            answer.place(row, valued, query.order.is_some());
        }
        Ok(answer)
    }

    fn chosen(
        &self,
        metrics: &[Box<str>],
        premises: &Premises,
        wanted: &dyn Fn(&[Period]) -> Vec<Period>,
    ) -> Result<Chosen, Unread> {
        let transaction = self.connection.unchecked_transaction().map_err(unread)?;
        let version = i64::from(premises.method_version().get());
        let settings = encoding::encode_settings(premises.settings());
        let mut in_name_order = premises.settings().to_vec();
        in_name_order.sort_by(|one, other| one.name.cmp(&other.name));
        let under = Arc::new(
            Premises::under(premises.method_version(), in_name_order)
                .expect("premises name each setting once"),
        );

        let mut filers = transaction
            .prepare(
                "SELECT cik, written, valuation_date FROM filer \
                 WHERE method_version = ?1 AND settings = ?2 ORDER BY cik",
            )
            .map_err(unread)?;
        let mut durations = transaction.prepare(DURATIONS).map_err(unread)?;
        let mut instant = transaction.prepare(INSTANT).map_err(unread)?;
        // With no metric to read, no cell is asked for.
        let mut cells = match metrics {
            [] => None,
            metrics => Some(
                transaction
                    .prepare(&cells_at(metrics.len()))
                    .map_err(unread)?,
            ),
        };
        let mut bound: Vec<Value> = std::iter::once(Value::Integer(0))
            .chain(metrics.iter().map(Bindable::value))
            .collect();
        let mut read = vec![false; metrics.len()];

        let mut answer = Chosen::default();
        let mut held = filers
            .query(rusqlite::params![version, settings])
            .map_err(unread)?;
        while let Some(at) = held.next().map_err(unread)? {
            let cik: String = at.get(0).map_err(unread)?;

            let mut ids: Vec<i64> = Vec::new();
            let mut own: Vec<Period> = Vec::new();
            let mut found_durations = durations.query([&cik]).map_err(unread)?;
            while let Some(at) = found_durations.next().map_err(unread)? {
                ids.push(at.get(0).map_err(unread)?);
                own.push(Period::Duration {
                    start: at.get::<_, String>(1).map_err(unread)?.into(),
                    end: at.get::<_, String>(2).map_err(unread)?.into(),
                });
            }
            drop(found_durations);

            let mut picked: Vec<(Period, i64)> = Vec::new();
            for period in wanted(&own) {
                let id = match &period {
                    Period::Duration { .. } => own
                        .iter()
                        .position(|held| *held == period)
                        .map(|place| ids[place]),
                    Period::Instant { at } => instant
                        .query_row(rusqlite::params![cik, &**at], |row| row.get(0))
                        .optional()
                        .map_err(unread)?,
                };
                if let Some(id) = id
                    && !picked.iter().any(|(_, taken)| *taken == id)
                {
                    picked.push((period, id));
                }
            }
            picked.sort_by(|(one, _), (other, _)| columns(one).cmp(&columns(other)));

            let mut rows = Vec::with_capacity(picked.len());
            for (period, id) in picked {
                let mut row = Row {
                    cik: cik.as_str().into(),
                    period,
                    premises: Arc::clone(&under),
                    cells: vec![Found::NotHeld; metrics.len()],
                };
                if let Some(cells) = cells.as_mut() {
                    bound[0] = Value::Integer(id);
                    let mut held = cells.query(params_from_iter(&bound)).map_err(unread)?;
                    while let Some(at) = held.next().map_err(unread)? {
                        let ValueRef::Text(metric) = at.get_ref(0).map_err(unread)? else {
                            return Err(damaged(&cik, "a cell whose metric is not text"));
                        };
                        for (seen, name) in read.iter_mut().zip(metrics) {
                            *seen |= name.as_bytes() == metric;
                        }
                        let cell = cell_of(at, 1, &cik)?;
                        place(&mut row.cells, metrics, metric, cell);
                    }
                }
                rows.push(row);
            }

            answer.filers.push(HeldAt {
                written: at.get::<_, String>(1).map_err(unread)?.into(),
                valuation_date: at
                    .get::<_, Option<String>>(2)
                    .map_err(unread)?
                    .map(Into::into),
                durations: own,
                rows,
                cik: cik.into(),
            });
        }

        // A metric read at a row chosen is held. Any other is looked for at
        // every period of these filers, and first anywhere at all, which the
        // index on the metric answers at once.
        let not_read: BTreeSet<&str> = metrics
            .iter()
            .zip(&read)
            .filter(|(_, read)| !**read)
            .map(|(name, _)| &**name)
            .collect();
        for name in not_read {
            let held = |statement: &str, values: &[&dyn rusqlite::ToSql]| {
                transaction
                    .query_row(statement, values, |row| row.get::<_, bool>(0))
                    .map_err(unread)
            };
            if !held(HELD_ANYWHERE, &[&name])? || !held(HELD_UNDER, &[&name, &version, &settings])?
            {
                answer.unheld.push(name.into());
            }
        }
        Ok(answer)
    }
}

/// One filer's durations, by the index over them, in byte order of start and
/// then end.
pub(crate) const DURATIONS: &str = "SELECT id, starts, ends FROM period \
                         WHERE cik = ?1 AND starts IS NOT NULL ORDER BY starts, ends";

/// One filer's instant at a date, by the index over its instants.
pub(crate) const INSTANT: &str =
    "SELECT id FROM period WHERE cik = ?1 AND starts IS NULL AND ends = ?2";

/// Whether any row holds the metric.
const HELD_ANYWHERE: &str = "SELECT EXISTS (SELECT 1 FROM cell WHERE metric = ?1)";

/// Whether a row of a filer held under a method version and settings holds
/// the metric.
const HELD_UNDER: &str = "SELECT EXISTS (SELECT 1 FROM filer \
                          JOIN period ON period.cik = filer.cik \
                          JOIN cell ON cell.period = period.id AND cell.metric = ?1 \
                          WHERE filer.method_version = ?2 AND filer.settings = ?3)";

/// The statement that reads one period's cells for `metrics` metrics, by the
/// cell's own key: the period is the first value bound and each metric one
/// after it. Its text is written from this function's own words and the
/// numbers of the parameters alone.
pub(crate) fn cells_at(metrics: usize) -> String {
    let named: Vec<String> = (0..metrics).map(|at| format!("?{}", at + 2)).collect();
    format!(
        "SELECT metric, figure, reasons, notes FROM cell \
         WHERE period = ?1 AND metric IN ({})",
        named.join(", ")
    )
}

/// The cell whose figure, reasons and notes are the three columns of `at`
/// from `from` on.
fn cell_of(at: &rusqlite::Row<'_>, from: usize, cik: &str) -> Result<Found, Unread> {
    Ok(
        match (
            at.get_ref(from).map_err(unread)?,
            at.get_ref(from + 1).map_err(unread)?,
            at.get_ref(from + 2).map_err(unread)?,
        ) {
            (ValueRef::Text(figure), ValueRef::Null, notes) => Found::Value {
                figure: text(figure, cik)?.into(),
                notes: match notes {
                    ValueRef::Null => Vec::new(),
                    ValueRef::Text(notes) => shapes(text(notes, cik)?),
                    _ => return Err(damaged(cik, "a cell whose notes are not text")),
                },
            },
            (ValueRef::Null, ValueRef::Text(reasons), ValueRef::Null) => Found::Absent {
                shapes: shapes(text(reasons, cik)?),
            },
            _ => {
                return Err(damaged(
                    cik,
                    "a cell that is neither a value nor an absence",
                ));
            }
        },
    )
}

/// Puts `cell` at every place `metrics` names `metric`.
fn place(cells: &mut [Found], metrics: &[Box<str>], metric: &[u8], cell: Found) {
    let mut slots = metrics
        .iter()
        .enumerate()
        .filter(|(_, name)| name.as_bytes() == metric)
        .map(|(slot, _)| slot);
    if let Some(first) = slots.next() {
        for other in slots {
            cells[other] = cell.clone();
        }
        cells[first] = cell;
    }
}

impl Answer {
    fn place(&mut self, row: Row, valued: bool, ordered: bool) {
        if valued || !ordered {
            self.rows.push(row);
        } else {
            self.apart.push(row);
        }
    }
}

/// A row as its period and filer columns state it, with every metric asked not
/// held until its cell is read.
fn begun(
    at: &rusqlite::Row<'_>,
    query: &Query,
    premises: &mut BTreeMap<(i64, String), Arc<Premises>>,
) -> Result<Row, Unread> {
    let cik: String = at.get(1).map_err(unread)?;
    let shape: String = at.get(2).map_err(unread)?;
    let starts: Option<String> = at.get(3).map_err(unread)?;
    let ends: String = at.get(4).map_err(unread)?;
    let period = match (shape.as_str(), starts) {
        ("instant", None) => Period::Instant { at: ends.into() },
        ("duration", Some(start)) => Period::Duration {
            start: start.into(),
            end: ends.into(),
        },
        _ => return Err(damaged(&cik, "a period whose shape and dates disagree")),
    };
    let key: (i64, String) = (at.get(5).map_err(unread)?, at.get(6).map_err(unread)?);
    let under = match premises.get(&key) {
        Some(under) => Arc::clone(under),
        None => {
            let method_version = u32::try_from(key.0)
                .ok()
                .and_then(NonZeroU32::new)
                .ok_or_else(|| damaged(&cik, "a method version that is no count above zero"))?;
            let settings = encoding::decode_settings(&key.1)
                .map_err(|fault| damaged(&cik, &format!("its settings do not decode: {fault}")))?;
            let under = Arc::new(
                Premises::under(method_version, settings)
                    .ok_or_else(|| damaged(&cik, "two settings that share a name"))?,
            );
            premises.insert(key, Arc::clone(&under));
            under
        }
    };
    Ok(Row {
        cik: cik.into(),
        period,
        premises: under,
        cells: vec![Found::NotHeld; query.metrics.len()],
    })
}

/// The shapes a cell keeps in one text, each as its own.
fn shapes(kept: &str) -> Vec<Box<str>> {
    kept.split(' ')
        .filter(|shape| !shape.is_empty())
        .map(Into::into)
        .collect()
}

fn text<'a>(bytes: &'a [u8], cik: &str) -> Result<&'a str, Unread> {
    std::str::from_utf8(bytes).map_err(|_| damaged(cik, "a cell that is not text"))
}

fn damaged(cik: &str, what: &str) -> Unread {
    Unread::Damaged {
        cik: cik.into(),
        what: what.into(),
    }
}

/// A query as one SQL statement and the values bound to it. Everything the
/// caller gives reaches the statement as a bound value, never as its text:
/// the text is written only from this function's own words and the numbers
/// of the parameters.
///
/// Each result row is one period and one of its cells for a metric asked, or
/// the period alone where it holds none. Its columns are the period's id,
/// CIK, shape, start and end, the filer's method version and settings,
/// whether the order's metric has a value there, and the cell's metric,
/// figure, reasons and notes. A period's rows come together, in the answer's
/// order.
struct Statement {
    text: String,
    values: Vec<Value>,
}

impl Statement {
    fn of(query: &Query) -> Result<Self, Unread> {
        let mut statement = Statement {
            text: String::new(),
            values: Vec::new(),
        };
        let mut wheres: Vec<String> = Vec::new();

        match &query.periods {
            Periods::Any => {}
            Periods::Instants { at } => {
                wheres.push("period.starts IS NULL".to_owned());
                if let Some(at) = at {
                    let at = statement.bind(at);
                    wheres.push(format!("period.ends = {at}"));
                }
            }
            Periods::Durations { start, end } => {
                wheres.push("period.starts IS NOT NULL".to_owned());
                if let Some(start) = start {
                    let start = statement.bind(start);
                    wheres.push(format!("period.starts = {start}"));
                }
                if let Some(end) = end {
                    let end = statement.bind(end);
                    wheres.push(format!("period.ends = {end}"));
                }
            }
            Periods::Ending { on } => {
                let on = statement.bind(on);
                wheres.push(format!("period.ends = {on}"));
            }
        }

        match &query.premises {
            Under::Any => {}
            Under::MethodVersion(version) => {
                let version = statement.bind(i64::from(version.get()));
                wheres.push(format!("filer.method_version = {version}"));
            }
            Under::Premises(premises) => {
                let version = statement.bind(i64::from(premises.method_version().get()));
                let settings = statement.bind(encoding::encode_settings(premises.settings()));
                wheres.push(format!(
                    "filer.method_version = {version} AND filer.settings = {settings}"
                ));
            }
        }

        if let Filers::Ciks(ciks) = &query.filers {
            let ciks = statement.list(ciks);
            wheres.push(format!("period.cik IN ({ciks})"));
        }

        for condition in &query.conditions {
            wheres.push(statement.condition(condition)?);
        }

        let order = match &query.order {
            Some(order) => {
                let metric = statement.bind(&order.metric);
                let direction = match order.direction {
                    Direction::Up => "ASC",
                    Direction::Down => "DESC",
                };
                Some((metric, direction))
            }
            None => None,
        };
        let metrics = (!query.metrics.is_empty()).then(|| statement.list(&query.metrics));

        let text = &mut statement.text;
        text.push_str(
            "SELECT period.id, period.cik, period.shape, period.starts, period.ends, \
             filer.method_version, filer.settings, ",
        );
        text.push_str(match order {
            Some(_) => "ordered.order_key IS NOT NULL, ",
            None => "0, ",
        });
        text.push_str(match metrics {
            Some(_) => "cell.metric, cell.figure, cell.reasons, cell.notes ",
            None => "NULL, NULL, NULL, NULL ",
        });
        text.push_str("FROM period JOIN filer ON filer.cik = period.cik ");
        if let Some((metric, _)) = &order {
            let _ = write!(
                text,
                "LEFT JOIN cell AS ordered \
                 ON ordered.period = period.id AND ordered.metric = {metric} "
            );
        }
        // With no metric to read, joining `cell` on an empty list reads it
        // whole for every period.
        if let Some(metrics) = &metrics {
            let _ = write!(
                text,
                "LEFT JOIN cell ON cell.period = period.id AND cell.metric IN ({metrics}) "
            );
        }
        if !wheres.is_empty() {
            let _ = write!(text, "WHERE {} ", wheres.join(" AND "));
        }
        text.push_str("ORDER BY ");
        if let Some((_, direction)) = order {
            let _ = write!(
                text,
                "ordered.order_key IS NULL, ordered.order_key {direction}, "
            );
        }
        text.push_str("period.cik, period.shape, period.starts, period.ends");
        Ok(statement)
    }

    /// The parameter `value` is bound to.
    fn bind(&mut self, value: impl Bindable) -> String {
        self.values.push(value.value());
        format!("?{}", self.values.len())
    }

    fn list(&mut self, names: &[Box<str>]) -> String {
        names
            .iter()
            .map(|name| self.bind(name))
            .collect::<Vec<String>>()
            .join(", ")
    }

    /// One condition, as what must hold of the row's period. A bound outside
    /// the grammar refuses the whole query before anything is read.
    ///
    /// Each is a set of periods read once, through `cell_order` where it
    /// can be, and not a subquery per period: correlated to the period, SQLite
    /// would range over a bound's index entries once for every period.
    fn condition(&mut self, condition: &Condition) -> Result<String, Unread> {
        Ok(match condition {
            Condition::Within {
                metric,
                lower,
                upper,
            } => {
                let mut held = format!(
                    "period.id IN (SELECT held.period FROM cell AS held \
                     WHERE held.metric = {} AND held.order_key IS NOT NULL",
                    self.bind(metric)
                );
                for (bound, inclusive, exclusive) in [(lower, ">=", ">"), (upper, "<=", "<")] {
                    let Some(bound) = bound else { continue };
                    let key = order::key(&bound.figure).ok_or_else(|| Unread::Refused {
                        metric: metric.clone(),
                        bound: bound.figure.clone(),
                    })?;
                    let operator = if bound.inclusive {
                        inclusive
                    } else {
                        exclusive
                    };
                    let key = self.bind(key);
                    let _ = write!(held, " AND held.order_key {operator} {key}");
                }
                held.push(')');
                held
            }
            Condition::Absent { metric, reason } => {
                let mut held = format!(
                    "period.id IN (SELECT held.period FROM cell AS held \
                     WHERE held.metric = {} AND held.order_key IS NULL \
                     AND held.reasons IS NOT NULL",
                    self.bind(metric)
                );
                if let Some(reason) = reason {
                    let reason = self.bind(reason);
                    let _ = write!(
                        held,
                        " AND instr({reason}, ' ') = 0 \
                         AND instr(' ' || held.reasons || ' ', ' ' || {reason} || ' ') > 0"
                    );
                }
                held.push(')');
                held
            }
            Condition::NotHeld { metric } => format!(
                "period.id NOT IN (SELECT held.period FROM cell AS held \
                 WHERE held.metric = {})",
                self.bind(metric)
            ),
        })
    }
}

/// What a statement binds: text, a count or an order key.
trait Bindable {
    fn value(self) -> Value;
}

impl Bindable for &Box<str> {
    fn value(self) -> Value {
        Value::Text(self.to_string())
    }
}

impl Bindable for String {
    fn value(self) -> Value {
        Value::Text(self)
    }
}

impl Bindable for i64 {
    fn value(self) -> Value {
        Value::Integer(self)
    }
}

impl Bindable for Vec<u8> {
    fn value(self) -> Value {
        Value::Blob(self)
    }
}

impl Writes for LocalStore {
    fn write(&mut self, handover: &HandOver, written: &str) -> Result<(), Unwritten> {
        self.write_then(handover, written, || {})
    }

    fn remove(&mut self, cik: &str) -> Result<bool, Unwritten> {
        let transaction = self.writing()?;
        let held = erase(&transaction, cik)?;
        transaction.commit().map_err(unwritten)?;
        Ok(held)
    }
}

/// Deletes every cell, period and filer row of `cik`. Whether it was held.
fn erase(transaction: &Transaction<'_>, cik: &str) -> Result<bool, Unwritten> {
    transaction
        .execute(
            "DELETE FROM cell WHERE period IN (SELECT id FROM period WHERE cik = ?1)",
            [cik],
        )
        .map_err(unwritten)?;
    transaction
        .execute("DELETE FROM period WHERE cik = ?1", [cik])
        .map_err(unwritten)?;
    let filers = transaction
        .execute("DELETE FROM filer WHERE cik = ?1", [cik])
        .map_err(unwritten)?;
    Ok(filers > 0)
}

/// What a filer row holds beside its CIK, the time of the write and the kept
/// hand-over, read off the hand-over.
#[derive(Debug, Eq, PartialEq)]
struct Filer {
    method_version: i64,
    settings: String,
    prices: String,
    valuation_date: Option<String>,
}

impl Filer {
    fn of(handover: &HandOver) -> Self {
        let premises = handover.premises();
        let (prices, valuation_date) = match handover.prices() {
            Prices::Asked { crossing } => ("asked", Some(crossing.valuation_date().to_owned())),
            Prices::NotAsked {} => ("not_asked", None),
        };
        Filer {
            method_version: i64::from(premises.method_version().get()),
            settings: encoding::encode_settings(premises.settings()),
            prices: prices.to_owned(),
            valuation_date,
        }
    }
}

/// One period row and its cells, as the columns hold them, in an order that
/// does not depend on the order they were written in.
#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Stated {
    shape: String,
    starts: Option<String>,
    ends: String,
    cells: Vec<Cell>,
}

impl Stated {
    fn of(handover: &HandOver) -> Result<Vec<Self>, Refusal> {
        let mut stated = Vec::new();
        for results in handover.results() {
            let (shape, starts, ends) = columns(results.period());
            let mut cells = results
                .metrics()
                .iter()
                .map(|metric| Cell::of(results.period(), metric))
                .collect::<Result<Vec<Cell>, Refusal>>()?;
            cells.sort();
            stated.push(Stated {
                shape: shape.to_owned(),
                starts: starts.map(str::to_owned),
                ends: ends.to_owned(),
                cells,
            });
        }
        stated.sort();
        Ok(stated)
    }
}

/// A period's shape, its start where it is a duration, and the date it is at
/// or ends.
fn columns(period: &Period) -> (&'static str, Option<&str>, &str) {
    let shape = encoding::period_shape(period);
    match period {
        Period::Instant { at } => (shape, None, at),
        Period::Duration { start, end } => (shape, Some(start), end),
    }
}

/// One cell's columns.
#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Cell {
    metric: String,
    figure: Option<String>,
    order_key: Option<Vec<u8>>,
    reasons: Option<String>,
    notes: Option<String>,
}

impl Cell {
    fn of(period: &Period, metric: &Metric) -> Result<Self, Refusal> {
        let (figure, order_key, reasons, notes) = match &metric.outcome {
            Outcome::Value { figure, notes } => {
                let key = order::key(figure).ok_or_else(|| Refusal::Figure {
                    metric: metric.name.clone(),
                    period: period.clone(),
                    figure: figure.clone(),
                })?;
                let notes = (!notes.is_empty()).then(|| encoding::note_shapes(notes));
                (Some(figure.to_string()), Some(key), None, notes)
            }
            Outcome::Absent { reasons } => (None, None, Some(encoding::shapes(reasons)), None),
        };
        Ok(Cell {
            metric: metric.name.to_string(),
            figure,
            order_key,
            reasons,
            notes,
        })
    }
}

/// The file at `path`, opened as it is: never made, and never read as a URI.
fn connect(path: &Path) -> Result<Connection, Unopened> {
    Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(unopened)
}

fn code(why: &rusqlite::Error) -> Option<ErrorCode> {
    why.sqlite_error_code()
}

fn unopened(why: rusqlite::Error) -> Unopened {
    match code(&why) {
        Some(ErrorCode::NotADatabase) => Unopened::NotAStore,
        _ => Unopened::Io(io::Error::other(why)),
    }
}

fn unwritten(why: rusqlite::Error) -> Unwritten {
    match code(&why) {
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Unwritten::Busy,
        _ => Unwritten::Io(io::Error::other(why)),
    }
}

fn unread(why: rusqlite::Error) -> Unread {
    Unread::Io(io::Error::other(why))
}
