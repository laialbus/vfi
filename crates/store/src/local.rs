//! The store as a SQLite file at a path the caller names.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::num::NonZeroU32;
use std::path::Path;
use std::time::Duration;

use miniz_oxide::deflate::compress_to_vec;
use miniz_oxide::inflate::decompress_to_vec;
use rusqlite::{
    Connection, ErrorCode, OpenFlags, OptionalExtension, Transaction, TransactionBehavior,
};
use vfi_contracts::analyze_store::{HandOver, Metric, Outcome, Premises, Prices};
use vfi_contracts::canonical_concepts::Period;

use crate::encoding;
use crate::order;
use crate::{Held, Kept, Reads, Refusal, Unopened, Unread, Unwritten, Writes};

/// Every table and index a store holds: the bytes of `schema/v1.sql`, which a
/// test holds this to. `create` runs these, and nothing else makes a store.
/// They are written out here because the engine reads no file at compile time
/// (`docs/adr/no-key-read-by-the-engine.md`).
pub(crate) const SCHEMA: &str = r#"-- A VFI store at schema version 1: every table and index it holds.
-- `LocalStore::create` runs exactly these bytes, and nothing else makes a
-- store. Why it is shaped this way is
-- docs/adr/what-store-keeps-and-its-interface.md.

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
    -- The hand-over, whole, in the encoding v1.handover shows, compressed by
    -- raw DEFLATE. The rows below are read off it, and reading the filer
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
    PRIMARY KEY (period, metric),
    CHECK ((figure IS NULL) = (order_key IS NULL)),
    CHECK ((figure IS NULL) = (reasons IS NOT NULL))
) STRICT, WITHOUT ROWID;

CREATE INDEX cell_order ON cell (metric, order_key);

PRAGMA user_version = 1;
-- `VFIS` in ASCII.
PRAGMA application_id = 1447446867;

COMMIT;
"#;

/// The `user_version` `SCHEMA` sets. A store at any other is refused, newer or
/// older, until a migration is written.
const VERSION: i32 = 1;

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
                        "INSERT INTO cell (period, metric, figure, order_key, reasons) \
                         VALUES (?1, ?2, ?3, ?4, ?5)",
                        rusqlite::params![
                            period,
                            cell.metric,
                            cell.figure,
                            cell.order_key,
                            cell.reasons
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
             cell.metric, cell.figure, cell.order_key, cell.reasons \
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
}

impl Cell {
    fn of(period: &Period, metric: &Metric) -> Result<Self, Refusal> {
        let (figure, order_key, reasons) = match &metric.outcome {
            Outcome::Value { figure } => {
                let key = order::key(figure).ok_or_else(|| Refusal::Figure {
                    metric: metric.name.clone(),
                    period: period.clone(),
                    figure: figure.clone(),
                })?;
                (Some(figure.to_string()), Some(key), None)
            }
            Outcome::Absent { reasons } => (None, None, Some(encoding::shapes(reasons))),
        };
        Ok(Cell {
            metric: metric.name.to_string(),
            figure,
            order_key,
            reasons,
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
