-- A VFI store at schema version 2: every table and index it holds.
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
