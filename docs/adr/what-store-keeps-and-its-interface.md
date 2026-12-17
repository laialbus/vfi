# Store keeps one row per filer and period, all from the filer's last hand-over, which it keeps whole beside them; a write replaces a filer whole in one transaction; the premises are recorded with the rows and are not part of the key; a figure is ordered by a byte key read exactly off its characters; and the store is a SQLite file reached through two traits, one that reads and one that writes

- **Status:** Accepted
- **Authority:** Structural, with two parts set apart for the owner (see "The
  tier")
- **Proposed:** 2026-12-17, by `M6-01`
- **Decided:** 2026-12-17, by the decider, and by the owner for the two parts set
  apart
- **Touches:** a new interface, the storage traits, and the first storage
  schema. One dependency enters `vfi-store`. The edge `vfi-store>vfi-contracts`,
  which `what-analyze-takes-and-returns.md` accepted, enters `allowed_edges`.
  One line is proposed for `.claude/hooks/protected-paths.txt` and one entry
  for the hook's grantable list, both the owner's alone. No contract, anchor,
  setting or metric moves, and no gate is weakened. No accepted sentence is
  superseded: this answers what the analyze record and the caller record leave
  to M6 by name. Nothing here is implemented.

## Context

What is fixed, and not reopened here:

- GOALS.md, M6: "Metrics are written through the storage interface, one row
  per company and period."
- ANCHORS.md: "Analysis emits primitive metrics per company and period into a
  wide table." and "The engine writes through a storage trait, not to a
  concrete database."
- `what-analyze-takes-and-returns.md` fixes what crosses to store, the
  `analyze-store` contract, now at v5. It leaves "The storage schema and row
  keys, including whether the premises are part of a row's key. Those are
  M6's." and "Whether store keeps one copy is M6's."
- `analyze-store` v5 hands store, per filer, the history analyze read, the
  price crossing or `not_asked`, the premises (method version and every
  setting), and per period each metric's outcome. "This surface names no
  metric." An instant and a duration are never one period.
- A figure is the characters analyze writes: a plain decimal of up to 34
  significant digits, with one spelling per number
  (`how-analyze-computes-and-writes-a-figure.md`).
- `vfi-contracts` holds the types and no way to encode them. `crates/store/` is
  one comment and depends on nothing.

## Decision

### What a row is

A row is one filer at one period, keyed by the filer's CIK and the period. A
period is its shape and its dates, and two periods are one only when their
dates are equal character for character, as v5 says.

**An instant and a duration are two rows.** A filer's current ratio at the
instant 2023-12-31 and its net margin over 2023-01-01 to 2023-12-31 are stated
at two periods, so they sit in two rows. Store does not merge them, since
deciding which duration a balance belongs with is a choice, and the ranking
record makes it. A query joining them has the filer and each row's period: the
instant's date equals the duration's end, character for character, and the
duration's start says whether it is a year or a quarter.

**The table is wide at the interface.** A row read through the interface
carries every metric held for it, each by name, with its outcome. Beneath the
interface, store keeps one cell per row and metric name, so a metric name the
surface does not list needs no new column. Each cell is one of:

- **a value**, the figure's characters and its order key (below);
- **an absence**, with the set of reason shapes it holds, so a query can ask
  for it by reason. The full reasons, each naming its concept and period, are
  in the kept hand-over (below).

A metric with no cell in a row is **not held**. That is not an absence. It
means the hand-over that wrote the row did not compute it, for example
because it predates the metric.

**Metrics added, renamed or removed.** Store never maps one name onto another.

- **Added**, with no version bump (as the analyze record allows): rows written
  earlier have no cell for it, so it reads as not held there until that filer
  is written again.
- **Renamed or removed**, which bumps the method version: rows written under
  the old version keep the old names. A query by the new name reads those rows
  as not held, and each row says which method version wrote it.

### The key, and what a write replaces

**The key is CIK and period. The premises are not part of it.** They are
recorded with the filer, and every row read back names them. All of a filer's
rows come from one hand-over, the last one written for it.

**A write replaces the filer whole, in one transaction.** It deletes every row,
cell and kept hand-over of that CIK and writes the new ones. A reader sees all
of the old or all of the new, never a mix. A period the new hand-over does not
hold has no row afterwards. A write that fails changes nothing.

*Worked through. The filer, its CIK, its periods, its figures and the
setting's value are invented.* Example Holdings, CIK 9999999901, has a
history with instants 2022-12-31 and 2023-12-31 and the duration 2023-01-01 to
2023-12-31. Under the
preset settings at method version 2, with no price, the hand-over gives three
rows. At the instant 2023-12-31, `current_ratio` is `1.5`. Over 2023,
`net_margin` is `0.08`, and `price_to_earnings_per_share` is absent with
`no_price`, `not_asked`.

| Then | Rows that stand | Rows replaced | Whole? | A period the new hand-over lacks |
| :--- | :--- | :--- | :--- | :--- |
| Analyzed again with `discounted_cash_flow_discount_rate` chosen at `0.12` | none of this filer's | all three, now under the new settings. The discounted cash flow figures change and the rest are rewritten unchanged. The earlier settings are recorded nowhere | yes | none here |
| Analyzed at a later method version 3 | none of this filer's | all three, under version 3. A metric version 3 removed has no cell, and a renamed one appears under its new name | yes | none here |
| A new 10-K adds 2024 | none of this filer's | all three, plus two new rows for the instant 2024-12-31 and the year 2024 | yes | if the new history no longer held, say, the instant 2022-12-31, its row would be gone, with nothing of it kept |
| A pass with no price, then a valuation that asked one | none of this filer's | all rows, by the priced hand-over. `price_to_earnings_per_share` over 2023 is now a figure, or absent with a price reason. The crossing is kept | yes | none here |

Other filers' rows never move when one filer is written.

The reverse also holds. A pass with no price written after a priced one
replaces the priced rows. Whether a pass skips a filer whose stored history and
premises are unchanged is the corpus pass's choice (M6-04). Store lets it read
what it holds for a filer without reading the history.

### What is kept beside the rows

**The hand-over, kept whole.** For each filer, store keeps the last hand-over
written for it: the history, the crossing or `not_asked`, the premises, and
the results. That is everything a replay needs, and a replay "means running
analyze over the stored history and price crossing, under the stored settings,
at the stored method version". Beside it is the time of the write, as the
caller states it.

**One copy.** Store keeps one history per filer: the last hand-over's. It is
never copied per row or per period, and no earlier history is kept. This
answers "Whether store keeps one copy is M6's".

**Encoded by store and compressed.** `vfi-contracts` has no encoding, so store
writes the hand-over in a text encoding of its own and compresses it with
DEFLATE through `miniz_oxide`. Fetch already depends on it, so it adds no
package to `Cargo.lock`. Reading back decodes it into the contract's own types
through their public constructors. Each reason is rebuilt from its witness in
the decoded history or crossing, so a stored reason that names a state the
history does not hold fails to read.

**The cells are an index over it.** They are written from the same hand-over in
the same transaction. Reading one filer back checks its cells against its kept
hand-over and reports the store damaged if they disagree.

**The size of the corpus.** This is an estimate built from measurements.

- **Histories.** The five rendered histories under
  `fixtures/normalize/*/expected` hold 305,830 to 1,733,768 bytes, 892,854 on
  average. Uncompressed, at 7,997 filers, that is about 7.1 GB. Compressed by
  `gzip -6`, the same DEFLATE, they hold 10,647 to 53,902 bytes, 30,141 on
  average, which is about 241 MB at 7,997 filers. Store's own encoding is not
  written yet, so the rendering stands in for it.
- **Results.** For the measurement, a test that is not committed ran
  normalize's `history` and analyze's `analyze` on the same five filers,
  under the preset settings and with no price. They hold 21 to 83 periods,
  6,895 cells (1,262 values and 5,633 absences) and 8,827 reasons. Those cells
  were loaded into a SQLite 3.54.0 file through macOS's `sqlite3`, laid out as
  above, with random order keys of about the right length. After `VACUUM` the
  file held 294,912 bytes, about 59 KB a filer. The reasons, written out in
  full and compressed by `gzip -6`, held 50,047 bytes, about 10 KB a filer.
- **Together.** That is about 44 KB to 189 KB a filer, 99 KB on average, so
  about 0.8 GB for the 7,997 filers in the recorded map. A third of that is
  the histories. Keeping the reasons as indexed rows of their own measured
  757,760 bytes for the five, about 1.45 GB with the histories, so they are
  kept in the hand-over and the cells carry only their shapes.

### How a figure is ordered and compared

SQLite offers three ways to hold a figure, and two of them can reorder
figures.

- **As a float.** "an IEEE 754 double only holds about 15.95 significant
  digits" (<https://www.sqlite.org/floatingpoint.html>). A figure carries up to
  34, so two figures that differ past the sixteenth digit could compare equal
  or swap.
- **As text.** "When two TEXT values are compared an appropriate collating
  sequence is used to determine the result," and the default, "BINARY -
  Compares string data using memcmp(), regardless of text encoding"
  (<https://www.sqlite.org/datatype3.html>). That puts `10` before `9` and
  `-1` before `-2`. A column of numeric affinity is worse: "When text data is
  inserted into a NUMERIC column, the storage class of the text is converted to
  INTEGER or REAL (in order of preference) if the text is a well-formed integer
  or real literal" (same page).
- **As a blob.** "When two BLOB values are compared, the result is determined
  using memcmp()" (same page).

**So each value cell holds the figure twice:** its characters exactly, in a
`TEXT` column of a `STRICT` table, which are the truth and are what is read
back; and an order key, a blob store reads off those characters. The key is
built like this:

- **The sign comes first:** one byte for negative, a higher one for zero, and a
  higher one again for positive.
- **The magnitude follows,** as the power of ten of the first significant
  digit, in four bytes, and then the significant digits with trailing zeros
  dropped.
- **For a negative,** those bytes are complemented and a terminator is added,
  so a larger magnitude sorts first.

Reading is in the grammar that record fixes and never rounds. So equal numbers
get equal keys, and memcmp on two keys orders them as their numbers. **No two
figures ever change places because of how they are held.** That holds for any
number of digits and any magnitude whose power of ten fits in four bytes, so
for any figure shorter than two thousand million characters. A figure outside
the grammar is refused at write, and the write changes nothing. Ties are
ordered by CIK and then by period, character for character, so the same rows
give the same order every time.

**An absence is never read as zero or as the lowest.** Its order key is
`NULL`, and SQLite says "values with storage class NULL come first" (same
page). So store never sorts a column that holds an absence. An ordered answer
holds only values. Absent and not-held rows come back in a list of their own,
ordered by CIK and then by period. A bound in a screen never matches an
absence, whichever side it is on. An absence can be asked for by its reasons'
shapes.

### The interface

Two traits in `vfi-store`. `Reads` reads, and `Writes`, which extends it,
writes. Anything handed only a `Reads` cannot write.

```rust
pub trait Reads {
    /// One filer's kept hand-over, as written, and when.
    fn read(&self, cik: &str) -> Result<Option<Kept>, Unread>;
    /// Every filer held: CIK, when written, method version, settings,
    /// and whether prices were asked and at which valuation date. No history.
    fn held(&self) -> Result<Vec<Held>, Unread>;
    /// A query over every company's rows.
    fn query(&self, query: &Query) -> Result<Answer, Unread>;
}

pub trait Writes: Reads {
    /// Replaces the filer the hand-over names, whole, in one transaction.
    fn write(&mut self, handover: &HandOver, written: &str) -> Result<(), Unwritten>;
    /// Removes a filer whole. Returns whether it was held.
    fn remove(&mut self, cik: &str) -> Result<bool, Unwritten>;
}
```

**What a query can ask.**

- **The metrics** whose cells come back, by name.
- **The periods:** instants, at a date or at any; durations, by start or end
  or any; or every period ending on a date, either shape.
- **The premises:** any, or one method version, or one method version and one
  set of settings. Every answer row names its own.
- **The filers:** any, or a list of CIKs.
- **Conditions, all of which must hold:**
  - a metric's value within bounds, each given as a figure and as inclusive or
    exclusive;
  - a metric absent, optionally under a given reason or shape;
  - a metric not held.
- **An order:** one metric, up or down.

**What comes back.**

- The rows, each with its CIK, period, premises, and per metric asked a value,
  an absence with its reason shapes, or not held.
- Where an order was asked, the rows with a value come first, in order, and
  the rest come in their own list.
- Each metric asked that no stored row holds is named.

How a ranking scores companies is M6-05's, and store computes no score.

**How it fails.** Every failure leaves the store as it was.

- **`Unopened`:**
  - `Missing`: `open` on a path where nothing is.
  - `Exists`: `create` on a path where something is.
  - `NotAStore`: the file is not SQLite, or its application id is not this
    one's.
  - `OtherVersion { found, expected }`: the schema version differs.
  - `Io`, with the operating system's error.
- **`Unwritten`:**
  - `Refused`, naming why: for example a figure outside the grammar.
  - `Busy`: another writer holds the file past the wait.
  - `Io`.
- **`Unread`:**
  - `Refused`: a query whose bound is outside the grammar.
  - `Damaged`, naming the CIK and what failed to decode or to agree.
  - `Io`.

**The implementations.** There is one, `LocalStore`, a SQLite file. It is
built only by `LocalStore::create(path)`, which refuses an existing file, and
`LocalStore::open(path)`, which refuses a missing one. Keeping the two apart
means a mistyped path never quietly makes an empty store. Tests use a file in
a temporary directory. A second implementation, such as a service, is added
behind the same traits when one is needed.

**Nothing ambient.** The path is the caller's. Store reads no environment
variable, no key and no clock. `written` is the caller's characters, kept and
returned. A handle holds the open file and nothing about who is using it, so
the same file serves any caller that is handed its path. Each call is its own
transaction, and no read transaction stays open between calls.

### What is beneath the interface

Three candidates were weighed: SQLite through `rusqlite`, `redb`, and a
hand-written file. The manifests and sources quoted were opened from the
published crates, as resolved on 2026-12-17.

| | SQLite, `rusqlite` 0.44.0 | `redb` 5.0.1 | Hand-written files |
| :--- | :--- | :--- | :--- |
| **What it brings into the build** | With `default-features = false` and `bundled`: `rusqlite` (MIT), `libsqlite3-sys` 0.41.0 (MIT), `fallible-iterator`, `fallible-streaming-iterator` and `smallvec` (each MIT or Apache-2.0) are new to `Cargo.lock`, and `bitflags` is already there. `libsqlite3-sys` has a build script that compiles SQLite 3.55.0's single C file, 276,609 lines, whose header says "The author disclaims copyright to this source code". The build needs `cc`, `pkg-config`, `vcpkg`, `shlex` and `find-msvc-tools`, all already in `Cargo.lock`, and a C compiler. On macOS that is Apple's `clang`, which Rust's toolchain already calls to link. A clean release build of the crate alone took 26 s on this machine, once, with other builds running | `redb` (MIT or Apache-2.0), pure Rust, 43,582 lines, needing only `libc`, already in `Cargo.lock`. Its build script acts only under fuzzing. 6.7 s, measured the same way | Nothing beyond `miniz_oxide` |
| **Does it open a connection** | No. No socket in either crate's source or in the C file. Its handle is called a connection, but it is a file. It is compiled with extension loading available, which stays off unless a caller turns it on, and store never does | No | No |
| **What a kill during a write costs** | That write only. "SQLite has the important property that transactions appear to be atomic even if the transaction is interrupted by an operating system crash or power failure" (<https://www.sqlite.org/atomiccommit.html>). The next open discards it, and the filer's old rows stand | That write only. Its README: "Crash-safe by default" | A file renamed into place per filer is atomic for that filer. But an index over every company is a second file, and a kill between the two leaves them disagreeing until it is rebuilt from every filer |
| **Does a long write stop a reader** | Not in WAL mode: "WAL provides more concurrency as readers do not block writers and a writer does not block readers" (<https://www.sqlite.org/wal.html>). And each write is one filer, so no write is long | No. Its README: "MVCC support for concurrent readers & writer, without blocking" | Readers see the old file or the new one, but the index has to be written by hand to work the same way |
| **A query over every company** | SQL over indexes on the metric and the order key | Written by hand, as secondary tables kept in step | Written by hand, including the index |

**The choice is SQLite, bundled, in WAL mode, with `synchronous = FULL` and
`STRICT` tables.**

- **Queries.** M6's queries and M7's list over the whole corpus are SQL over
  two indexes, and not a query engine written here.
- **The schema can be read.** It is a file of SQL that the protected list can
  hold.
- **A number can be checked by hand.** Anyone can open the store with the
  `sqlite3` shell that macOS ships and read a figure back.
- **The purity gate already names it.** `scripts/gates.sh` lists
  `rusqlite filesystem` among the packages analyze may not link. If anything
  ever used the unused `vfi-analyze>vfi-store` edge, `purity` would go red.
  It does not list `redb`.

**What SQLite costs.**

- **A C compile.** This is the first C compiled in a macOS build of this
  workspace, and it adds about twenty seconds to a clean build.
- **Settings read at build time.** The build script reads build-time
  environment variables, `LIBSQLITE3_FLAGS` and `SQLITE_MAX_COLUMN` among
  them, which can change the compiled library. Nothing pins them (see
  Enforcement).
- **The WAL can grow.** It can "grow without bound" if a reader is always
  open (<https://www.sqlite.org/wal.html>). Store holds no read open between
  calls.
- **It needs a local disk.** "WAL does not work over a network filesystem"
  (same page). The store is a local desktop file, and the tool has no other
  kind.

`redb` is the close second. It is smaller, pure Rust and quick to build, but
every query and index would be hand-written over keys, and its schema would
be Rust code. The hand-written file would mean writing a database.

### The schema

- **Where.** `crates/store/schema/`. `v1.sql` holds every table and index, and
  `create` runs exactly those bytes. Beside it, `v1.handover` is an invented
  hand-over in store's encoding, uncompressed, which tests decode and encode
  again byte for byte. Together the two files write the storage format down.
  The directory is store's own, because the format beneath the interface is
  private to it.
- **The version.** `PRAGMA user_version`: "The user_version pragma will get or
  set the value of the user-version integer at offset 60 in the database
  header" (<https://www.sqlite.org/pragma.html>). `create` sets it to the
  schema version, and sets `application_id` to mark the file as a VFI store.
- **Another version.** `open` refuses a store at another version with
  `OtherVersion`, naming both, and changes nothing. A schema version that wants
  older stores kept brings their migration in its own task, run in one
  transaction on open. Until one exists, the user's path is a new store filled
  by a pass. A store newer than the engine is always refused.
- **Protection.** GOALS.md's M0 lists "the storage schemas" among the
  protected paths, and `.claude/hooks/protected-paths.txt` names none today.
  This record proposes the line

  ```
  crates/store/schema/
  ```

  and the same path in the hook's `GRANTABLE`, so that the task that writes it
  can deliver it under the `human-approved` label. **Adding either is the
  owner's alone.** `protect-paths-owns-grant.md` makes everything under
  `.claude/hooks/` never grantable.
- **A new metric changes no schema.** Metric names are cell data, so the
  forty-odd metric tasks the analyze record lets run in parallel never touch a
  protected path.

### The annotation stub

GOALS.md's standing requirement: "a throwaway stub that reads analysis output
and attaches a comment can be written without changing anything upstream of
it, and deleted again."

**It holds.** The stub is one new test file, `crates/store/tests/annotation_stub.rs`:

1. It creates a store in a temporary directory and writes an invented
   hand-over.
2. It hands a function only `&dyn Reads`.
3. The function reads one filer back and writes a sentence quoting a figure.
4. It keeps that sentence in a file of its own, at a path the test hands it.

The comment is never kept in store: under anchor 6 the AI layer "has no write
path into the metric table", and with only `Reads` it has no way to write. No
existing file changes, and deleting the one file leaves the tree as it was.
Where a real annotation layer keeps its comments is that layer's own record.

### In plain words

**What the tool remembers about a company.** For each company it keeps one set
of results: every figure for every year and date its filings cover. Each
figure is kept exactly as it was worked out, digit for digit. A figure that
could not be worked out is kept as a blank with its reasons. Beside the
results it keeps everything they were worked out from: the cleaned-up filing
data, the share prices if any were fetched, which version of the method was
used, and every setting. It also keeps when this was done. For every company
the tool covers, this should come to somewhere under a gigabyte on disk.

**What it forgets when something is recomputed.** Each time a company is
worked out again, because of a new filing, new settings, a newer method or
prices, the old results for that company are replaced all at once. The tool
does not keep earlier versions, so you cannot look back at the results from
last month's settings. A blank is never shown as zero, and it never sinks to
the bottom of a list as if it were the lowest number. It is listed apart, with
its reason.

**How a stored number can be checked again.** The inputs are stored with the
result. So the same version of the method can be run again on exactly those
inputs, and it should give exactly the same figures. The file is an ordinary
SQLite database, so anyone can open it with a standard tool and read a number
for themselves.

### The tier, and what only the owner can accept

**Structural.** A new interface and a schema are the tier's own examples.
`vfi-store>vfi-contracts` was accepted as Structural by the analyze record,
and admitting it is that record's decision carried out. The choice of library
inside `vfi-store` is Routine.

**Set apart for the owner:**

1. **The protected line and the grantable entry** for `crates/store/schema/`.
   The protected list is Constitutional. *Recommendation: add both before
   task 1, so the schema is protected from the day it exists and the task can
   still deliver it.*
2. **The anchor's "wide table".** This record reads it as the shape a row has
   through the interface: one row per company and period, carrying every
   metric. Beneath, it keeps one cell per metric, which ANCHORS.md's "No stage
   depends on how storage works inside" leaves private. If the owner reads
   "wide table" as the file's own layout, every metric task would add a column
   to a protected schema. *Recommendation: accept this reading.*

### The implementing tasks, in order

Which crate calls store is left to M6-04.

0. **The owner** adds the line above and the grantable entry. That is not a
   worker's task.
1. **Build the store: create, open, write, read, held and remove.**
   - **Owns:** `crates/store/`, `Cargo.lock`, `scripts/gates.sh`,
     `docs/layout.md`.
   - **Exclusive:** yes. It touches the gates and the lockfile.
   - **Protected:** `scripts/gates.sh`, and `crates/store/schema/` once
     protected. Both are grantable, and the pull request merges under the
     `human-approved` label.
   - **What it does:**
     - adds `vfi-store>vfi-contracts` to `allowed_edges`, and makes the
       comment's "The next three are onto vfi-contracts" four;
     - adds `rusqlite` with `bundled` and no default features;
     - adds `crates/store/schema/` to `docs/layout.md`;
     - writes `v1.sql`, `v1.handover`, the encoding, the order key, and both
       traits for `LocalStore`.
   - **Tests, on invented hand-overs:**
     - a write read back is equal to what was written;
     - a second write replaces every row, and a period it lacks is gone;
     - a write refused part way changes nothing;
     - a reader during a write sees the old filer whole;
     - `create` refuses an existing path, and `open` refuses a missing one,
       another version and a file that is not a store;
     - the file `create` makes holds exactly the schema `v1.sql` makes;
     - `v1.handover` decodes and encodes again byte for byte;
     - a reason whose witness is missing reads as `Damaged`.
2. **The query.**
   - **Owns:** `crates/store/src/`, `crates/store/tests/`,
     `benchmarks/store/`.
   - **Exclusive:** no. **Protected:** none.
   - **Order:** after task 1.
   - **What it does:** the query above, with a benchmark over an invented
     corpus of 8,000 filers, in the shape `benchmarks/normalize/` has.
   - **Tests:**
     - order keys sort exactly as the figures' numbers over generated pairs,
       including 34 digits, signs, zero, and magnitudes far above and below one;
     - a bound never matches an absence, on either side;
     - ties fall by CIK and then period;
     - not held is told apart from absent;
     - a name no row holds is named.
3. **The annotation stub,** on its own branch.
   - **Owns:** `crates/store/tests/annotation_stub.rs`.
   - **Exclusive:** no. **Protected:** none.
   - **Order:** after task 2.
   - **What it does:** writes the stub with the gates green, then deletes it
     in a second commit. The pull request shows both, which is the check
     GOALS.md asks for at M6.

## Alternatives

- **The premises in the key, keeping a result per settings tried.**
  - *The case:* nothing computed is lost, and two settings can be compared
    side by side.
  - *Why not:* a company and period would have as many rows as settings
    tried, against "one row per company and period". Every query would have
    to choose among them, and the store would grow with every experiment.
    Replay needs only the last result's premises.
- **A write merges metric by metric into the stored row.**
  - *Why not:* one row would hold figures from two histories or two
    settings, under premises true of neither. A period the history dropped
    would linger.
- **A column per metric in the file.**
  - *The case:* the file itself is wide. At 57 metrics it is far from SQLite's
    "The default setting for SQLITE_MAX_COLUMN is 2000"
    (<https://www.sqlite.org/limits.html>).
  - *Why not:* every metric added or renamed would change a protected schema
    and need the owner's label. The analyze record let metric tasks run in
    parallel precisely because they change nothing shared.
- **The figure as a float, or as text sorted by a custom collation.**
  - *Why not:* a float holds "about 15.95" digits. A collation has to be
    registered on every connection, so the `sqlite3` shell could not order
    figures, and an index built under one would be unreadable without it.
- **The history uncompressed, or as rows of its own.**
  - *Why not:* about 7.1 GB at 7,997 filers, as measured above, for data that
    is only ever read one filer at a time.
- **Each reason as an indexed row.**
  - *Why not:* about 80% more disk, as measured above, to answer queries by
    concept that no M6 criterion asks for. Read back, every concept is still
    there.
- **`redb`, or a hand-written file.** See the table above.

## Consequences

**Easier:**

- **Ranking and screening** are queries over stored rows, and adding a screen
  recomputes nothing.
- **Replay** needs nothing outside the file.
- **Metric tasks** never touch the schema.
- **An outside check.** The file can be checked by hand with a standard tool.
- **The AI layer** can be handed a reader that cannot write.

**Harder:**

- **Earlier results are not kept.** Comparing two settings means computing
  both and holding one outside store.
- **A pass with no price replaces priced rows,** unless the corpus pass skips
  unchanged filers (M6-04).
- **A store from another schema version is refused** until a migration is
  written. Refilling it is a full pass.
- **The build compiles C** and takes about twenty seconds longer from clean.
- **Replay needs one more constructor.** Analyze has no constructor that
  builds `Settings` from stored names and values. The first task that
  replays adds it, as analyze's.
- **Old method versions cannot be replayed** by a newer engine. A replay at
  method version 2 needs version 2's engine. Store records the version, so the
  mismatch shows.

**Expensive to reverse:**

- **The key and replace-whole,** once stores exist.
- **The encoding of the kept hand-over.** Every change to it is a schema
  version.

## Enforcement

This touches anchors 2, 4, 5 and 6 and three invariants. It edits none of
them.

- **Anchor 2.** `deps` holds it once the edge is listed. No stage gains an
  edge onto store from here.
- **Anchor 4.** `purity` stays green while analyze does not link store. If
  anything used `vfi-analyze>vfi-store`, `purity` would name `rusqlite`.
- **Anchor 5, each result records its premises.** The kept hand-over carries
  them, and the round-trip test holds them.
- **Anchor 6.** `Reads` has no write method. The stub task shows a reader
  cannot write.
  - **Gap:** nothing stops a later crate from being handed a `Writes`. That is
    for the annotation layer's own record.
- **Storage behind an interface.** Callers name only the traits and the two
  constructors.
  - **Gap:** nothing checks that a caller does not open the file with SQL of
    its own.
- **One source of truth.** The cells are generated from the kept hand-over in
  one transaction, and reading one filer back checks they agree. The schema
  is one file that `create` runs, and a test holds that the made file matches
  it.
  - **Gap:** a whole-store check over every filer is not built. A query reads
    the cells without consulting the hand-over.
- **No per-user state, no key, no environment.** `secrets` reads every
  workspace member, `vfi-store` included.
  - **Gap:** as for analyze, nothing reads store for a `static`.
- **Figures never reorder.** Task 2's tests hold the order key against exact
  comparison.
  - **Gap:** store reads the figure grammar with a reader of its own, since it
    cannot reach analyze's. A test that feeds every figure analyze writes over
    the fixtures through store belongs to the first crate that depends on
    both, which M6-04 names.
- **Gap: the compiled SQLite.** Build-time variables such as
  `LIBSQLITE3_FLAGS` can change the library `libsqlite3-sys` compiles.
  Nothing pins them. A test could read `sqlite_version()` and the compile
  options it depends on, such as WAL and `STRICT`.
- **The schema is protected** only once the owner adds the line. Until then,
  it is not.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach, for the interface, the schema and
  the library. The two parts under "Set apart for the owner" are not the
  decider's. The owner approved both on 2026-12-17: the protected line with its
  grantable entry, and the reading of the anchor's "wide table" as the row the
  interface returns.
- **Checked:**
  - Every quotation from the repository and from the six SQLite pages, against
    its source. SQLite's licence line and `redb`'s README were not opened again.
  - Both library versions, and `rusqlite`'s direct dependencies, against
    crates.io. Nothing in a macOS build of this workspace compiles C today.
  - The order key, by hand, for signs, zero and figures that differ only in
    length.
  - The size estimate and the build times were not measured again.
- **Verdict and why:** Accepted. The strongest rival is `redb`: smaller, with no
  C to compile. It loses because M6 and M7 are mostly queries over every
  company, which SQLite already answers, and because anyone can open the file
  and check a number by hand. Replacing a company whole is the simplest rule
  under which no row mixes two sets of premises. Its cost, that earlier results
  are gone, is real and is stated to the user.
- **What would have changed it:** a criterion that compares results across
  settings or over time, which would put the premises in the key; or a corpus
  many times the estimate.
- **For task 1 to state:** the power of ten in the order key is signed, so its
  four bytes need an offset before `memcmp` can order them.
- **Flagged for the human:** a pass with no price replaces priced rows unless the
  corpus pass avoids it, which M6-04 settles; and the engine's build needs a C
  compiler from task 1 on.
