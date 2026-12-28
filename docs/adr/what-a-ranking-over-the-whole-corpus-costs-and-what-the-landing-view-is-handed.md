# A ranking counts the days of a duration instead of stepping through them, and asks store only for the rows it reads; nothing is kept between rankings, the answer keeps its shape, and the benchmark takes a real filer's spread of periods

- **Status:** Accepted
- **Authority:** Structural, for the new question the storage interface can be
  asked, the function analyze gains beside `rank`, the benchmark, and the
  superseded sentences. The change to the year test is Routine (see "The tier,
  part by part")
- **Proposed:** 2026-12-28, by `M7-13`
- **Decided:** 2026-12-28, by the decider, and by the owner for the reading
  of anchor 2 the new read's form rests on (see the Decision review)
- **Touches:** the storage interface, by one read added to `Reads`; the
  benchmark's workload and baseline for `corpus`; and sentences of three
  accepted records. No anchor, contract, schema, registry file, setting, gate,
  dependency, edge or protected path moves. `METHOD_VERSION` and
  `RANKING_VERSION` stay. Nothing is implemented.

  **Superseded in part,** in `how-a-ranking-scores-and-orders-companies.md`
  (the ranking record, Structural):
  - "So the caller asks the metrics named, at every period, with no condition,
    and `rank` applies the screen to the row it reads. Nothing new is asked of
    store." The metrics are asked at the periods `rank` reads, by a new read.
    There is still no condition, and `rank` still applies the screen.
  - "A caller above the stages reads store through `Reads::query` and
    `Reads::held` and hands `rank` the rows." It reads through the new read.
  - "The rows come from one store query." They come from one call of store,
    which is not a `Query`.
  - "The read is about 24 cells per metric per filer", with "Five metrics over
    7,997 filers is about a million cells." It becomes one cell per metric per
    filer.
  - "A ranking reads every period of the metrics it names."

  **Superseded in part,** in `what-store-keeps-and-its-interface.md` (the
  storage record, Structural): "M6's queries and M7's list over the whole
  corpus are SQL over two indexes, and not a query engine written here." The
  list is still SQL. It goes by the index over a filer's durations and by the
  cell's own key, and not over the index on the metric and the order key.

  **Superseded as a statement of what the code holds,** in
  `how-old-a-close-may-be.md` (Structural): "It counts no days between two
  dates" and "`date.rs` counts no days between two dates." It will, for the
  year test alone. That record's decision, and its other reasons, stand.

  **Checked and left standing:** "The ranking itself is not stored."; of the
  corpus's three calls, "none keeps anything between calls: no `static`, cache
  or thread-local."; "Each call is its own transaction, and no read transaction
  stays open between calls"; and, of the series record's year,
  "Stepping the end back one day 364 times, or 371 times, gives the opening
  date", which defines the answer that the count must equal.

## Context

`GOALS.md`, M7: "The landing view is a ranked list over the full corpus, and
scrolling stays smooth at that size" and "No long operation ever blocks the
interface." Two entries left the cost of that list to M7:

- `sessions/2026-12-18-decider-2.md`: "The read hands `rank` every period of
  every filer, where a ranking reads one year and the instants it opens and
  closes at. Whether that comes down before a view ranks on each change is M7's
  question."
- `sessions/2026-12-24-decider-2.md`: "The benchmark's invented filers are not
  shaped like real ones: the 33 s and the store's size above."

This record decides nothing of the shell: not its toolkit, not how it reaches
the engine, and no view. `gui-toolkit.md` is Accepted on main. It is quoted
here for what a row shows, and nothing in the Decision rests on it.

### What is known of the real stores

All of it is the decider's, and none is derived here.

- **The time.** "One ranking took 33 s in a release build, where the benchmark
  measures about 4.5 s at 8,000 invented filers."
  (`sessions/2026-12-24-decider-2.md`). It is of the **first** pass's store:
  5,035 filers in 3,165,179,904 bytes. `sessions/2026-12-28-decider-3.md`
  confirms that, and adds that no ranking of the second pass's store has been
  timed and that nobody recorded whether the copy's pages were in memory.
- **The shape,** of the **second** pass's store, is in that same entry, and in
  the review of `what-a-run-times-at-the-facts-step.md`. The table below has
  it.

### What one ranking asks today, read from the code

`vfi_corpus::rank_stored` is `ranked` in `crates/corpus/src/ranking.rs`. The
planner's reading was right, and this adds to it.

1. **`Reads::held`, once.** `LocalStore::held` in `crates/store/src/local.rs`
   runs one statement over `filer`, in CIK order through the key's own index.
   It reads the CIK, the written time, the method version, the settings and the
   valuation date. It decodes the settings of every filer. It does not read
   `handover`.
2. **`Reads::query`, once,** with each metric named once, `Periods::Any`, and
   no condition or order. `LocalStore::query` first asks, per metric, whether
   any cell holds it, through `cell_order`. Then one statement joins `period`
   to `filer`, left-joins `cell`, and orders by CIK, shape, start and end.
   SQLite explains it as: `filer` by `filer_premises`, `period` by
   `period_filer`, `cell` by its primary key, and a temporary B-tree for the
   order. The settings text comes back beside every cell. No hand-over is read
   or inflated.
3. **The copy.** `ranked` copies every row and cell into analyze's own types,
   with the CIK written on every row and the metric's name on every cell.
4. **`rank::rank`** in `crates/analyze/src/rank.rs`. For each filer,
   `Reading::latest` in `rank/read.rs` runs the year test over every duration
   and takes the latest year. It then reads the cells of **two rows**: that
   year, and the instant at its end.

**What is handed and never read.** Over the store below, `rank` is handed
626,983 rows and 866,417 cells. It reads the cells of 4,875 years and of the
instants at their ends, which is at most 14,625 cells, or 1.7%. It does need
the dates of every duration, since a year must not overlap another.

The two calls are two transactions. A filer written between them would be
listed at one written time with another's rows. Nothing writes and ranks at
once today.

### The invented store

It was built in the run through `Writes::write` into a `LocalStore`, in a
scratch directory. **Every filer, date and figure in it is invented and stands
for nobody.** Histories were generated from a constant and handed to the real
`vfi_analyze::analyze` under the preset settings. So each period holds the 57
metrics at their own shapes, and an absence is one analyze gave. Filers were
written in an order that is not their CIKs'. It took 404 s to build.

| | The second pass's store | The invented store | Apart |
| :--- | ---: | ---: | ---: |
| Filers | 5,028 | 5,028 | 0 |
| Periods | 633,658 | 626,983 | −1.1% |
| Periods a filer: a quarter under, half, three quarters, 90%, 99% | 68, 146, 182, 195, 215 | 68, 146, 182, 195, 215 | 0 |
| Filers with none | 9 | 9 | 0 |
| Cells | 21,069,596 | 20,905,373 | −0.8% |
| Hand-overs as stored, bytes | 831,842,927 | 826,303,044 | −0.7% |
| A quarter of them under | 88,449 | 90,256 | +2.0% |
| Half | 182,940 | 189,514 | +3.6% |
| Three quarters | 240,223 | 237,862 | −1.0% |
| 90% | 270,241 | 258,484 | −4.4% |
| The file, bytes | 3,148,550,144 | 3,368,599,552 | +7.0% |
| The default ranking: scored, and apart | 3,158 and 1,870 | 3,158 and 1,870 | 0 |

The last row of the real store is from `sessions/2026-12-27-decider-1.md`. The
invented filers were set to reach it.

**Known to differ:** the file is 7% larger, and it was filled in minutes.
**Not known,** of the real store:

- how many cells a period holds metric by metric, and how many are values. The
  invented store holds 4,668,239 values, 22.3% of its cells;
- how many sets of premises it holds. The invented one holds one;
- how its pages lie after a pass of hours;
- how many different dates its filers' latest years end on. The invented
  filers' end on 20.

### Where the time goes

An Apple M5 with 10 cores and 24 GB, an internal SSD, release builds. The
request is `default_composite()`, no screen, as of 2026-12-28. "In memory"
means the system already held the file's pages. "From disk" is a first ranking
of a fresh copy of the file, made so that none of its pages were in memory; the
bytes read from disk were counted, and show it. Load is the system's
one-minute average. Other agents may have been working on the machine.

| Main, open to answer | Runs | Seconds | Read from disk |
| :--- | ---: | ---: | ---: |
| In memory, load 1.6 to 2.2 | 5 | 11.6 to 11.7 | 7 MB |
| From disk, load under 3 | 4 | 20.8 to 21.2 | 2.65 GB |
| From disk, load 4.2 | 1 | 28.8 | 2.66 GB |
| Just written, first ranking, load above 13 | 1 | 19.0 | 1.58 GB |

By part, in memory, five runs at a load of 2.2:

| Part | Seconds | Allocations | Bytes asked |
| :--- | ---: | ---: | ---: |
| Opening the store | under 0.004 | | |
| `Reads::held` | 0.017 to 0.026 | 502,812 | 29,356,584 |
| Copying the filers | 0.002 | 125,700 | 3,771,000 |
| `Reads::query` | 1.5 to 2.6 | 4,497,835 | 584,713,016 |
| of it, SQLite stepping the statement | 1.30 to 1.33 | not Rust's | |
| Copying the rows | 0.050 to 0.055 | 5,124,673 | 198,187,962 |
| **`rank::rank`** | **10.0 to 10.2** | **151,948,716** | **2,914,097,297** |
| The report's text, as the pass tool writes it | 0.002 | 63,469 | 7,472,034 |
| Freeing it all | 0.044 to 0.047 | | |

The whole asks for 162,441,109 allocations and 3,740,876,778 bytes. The pass
tool's report also reads the hand-over of each filer read at a year, to count
liabilities. That is not part of the ranking and was not timed.

**Inside SQLite.** Of the 1.30 s, ordering the rows is about 0.65 s and finding
the cells about 0.6 s. The same statement asking no cells and no order takes
0.07 s. The statement reads 372,644 pages of the file, and without the cells
20,857. So 94% of the pages are read to reach cells. The `cell` table is
349,497 pages, and a ranking of three metrics reads about all of it, because
each period's 33 or so cells lie together and every period is asked.

**Inside `rank`,** by a clock put into a scratch copy, three runs:

| | Seconds |
| :--- | ---: |
| Putting each filer's rows together | 0.08 to 0.09 |
| **Reading each company at its row** | **9.7 to 9.8** |
| of it, reading figures as exact numbers | 0.74 to 0.76 |
| Shares and scores | 0.40 |
| Ordering by score | 0.003 |
| Writing scores and shares | 0.06 |

**So almost all of a ranking in memory is the year test.** `whole_weeks` in
`crates/analyze/src/metrics/reading/year.rs` asks whether a duration is 52 or
53 weeks long by stepping its end back one day at a time, 364 times and then
371 times. It does so for every duration that is not twelve months to a
month's end: every quarter, half and nine months. And for each year a filer
holds, `test` works out the length of every other duration again.

**Not timed:** building the query's rows apart from SQLite, but as the
difference of two series; decoding the settings apart from the rest of `held`;
and time by table, for which the pages above stand.

### Why the real store was so much slower than the benchmark

Measured, over stores of 7,997 filers that differ from the benchmark's in one
thing at a time. Three criteria, seconds, four runs, load 1.7 to 2.9.

| Store | Main, in memory | `rank` alone | From disk, one run | The file |
| :--- | ---: | ---: | ---: | ---: |
| The benchmark's shape | 1.59 | 1.32 to 1.33 | 1.9 | 124 MB |
| With a real filer's **periods** | **13.4 to 13.7** | **11.8** | 16.4 | 700 MB |
| With a real period's **cells** | 1.66 to 1.67 | 1.29 to 1.33 | 5.0 | 840 MB |
| With a real filer's **kept hand-over** | 1.61 to 1.64 | 1.31 to 1.40 | 2.1 | 1,187 MB |

- **The periods are the reason, and through the year test.** Every duration of
  the benchmark is a calendar year, which the first clause of the test answers
  at once. So the benchmark has never run the slow clause.
- **The cells matter only from disk,** where the file has to be read to pass
  over them. The kept hand-overs hardly matter.
- Under the benchmark's five criteria its shape takes 2.3 to 2.4 s here, where
  the ranking's baseline says "about four and a half seconds" on its machine
  and load.
- **Of the 33 s,** the invented store accounts for about 21 s if the file was
  not in memory and about 12 s if it was. **The rest, 12 to 21 s, is
  unaccounted for.** That the machine was busy or short of memory is an
  inference: a loaded run here took 28.8 s.

## Decision

Two changes, in this order, and nothing kept between rankings.

1. **The year test counts the days.** In `vfi-analyze`, whether a duration is
   52 or 53 weeks is asked by the number of days between its two dates, counted
   from the calendar constants already there. And over one filer, each
   duration's own length is worked out once and not once for every year. The
   rule is the accepted one, and no answer moves.
2. **A ranking asks store for the rows it reads.** `Reads` gains one read. It
   is handed the metrics, the premises, and a function that is given one
   filer's durations and says which of its periods are wanted. It returns each
   filer held under those premises, with its written time, its valuation date,
   all its durations, and the cells at the wanted periods alone, in one
   transaction. It names each metric no stored row holds, as `query` does. The
   function is analyze's: a new one beside `rank`, over the same
   `Reading::latest`. So store still knows nothing of years, and `rank` is
   still handed every duration and tests it itself.
3. **`rank_stored` keeps its signature and its answer.** It stays a plain
   function that keeps nothing. Whoever calls it for a view runs it as a job
   of `vfi-jobs`, since one to three seconds would still block an interface.
4. **The benchmark takes a real filer's spread of periods** (see below).

**The time.** Over the invented store on this machine: a first list in **3.6 s
or less with none of the file in memory, and 1.7 s or less after that**, for
the default and for each change of request tried. **The bound proposed** is 5 s
for the first list and 2 s for a list after a change, on the owner's machine
over a store of a pass. It is judged by one timing over a copy, by the decider,
once task 2 merges. No gate holds it. "How long a ranking may take is M7's"
(`sessions/2026-12-24-planner-2.md`), and this is the answer proposed.

### What the landing view would wait for

Seconds from opening the store to the answer, over the invented store. In
memory: three runs for main and five for the Decision.

| Request | What changes | Main | The Decision |
| :--- | :--- | ---: | ---: |
| The default, from disk (four runs each) | | 20.8 to 21.2 | 3.21 to 3.24 |
| `net_margin` added, from disk (one run each) | | 21.5 | 3.4 |
| Another as-of date, from disk (one run each) | | 20.8 | 3.6 |
| The default, in memory | | 11.6 to 11.7 | 1.45 to 1.52 |
| Weights alone | the same cells are read again | 11.7 to 12.8 | 1.46 to 1.48 |
| A criterion added, its metric not read before (`net_margin`) | one more cell a filer | 13.7 to 14.1 | 1.62 to 1.65 |
| A screen added on a metric already read (`current_ratio`) | the same cells | 11.0 to 11.1 | 1.02 to 1.03 |
| A screen added on one not read (`operating_margin`) | one more cell a filer | 12.2 to 13.1 | 0.91 to 0.93 |
| Another as-of date, a year earlier | another year's cells | 11.5 to 11.7 | 1.36 to 1.37 |

Main's five changed requests were timed over the store built a second time from
the same constant. Memory was shorter then, and main read some of the file from
disk again. Its default took 12.6 to 13.7 s in that series.

A criterion added whose metric a screen already read asks store for nothing
more, since each metric is named once. It was not timed by itself.

Store is read again each time, for 0.15 to 0.16 s. The rest is `rank`: about
0.75 s reading figures into exact numbers and 0.46 s scoring. A list with a
screen is faster because fewer companies are scored.

### What the call hands back

`rank::Answer`, unchanged by this Decision:

- **`order`**, one of three: `Scored`, `Only` (one company, unscored) or
  `Passing` (a screen alone). Each scored company has its `place`, its
  `company` (`cik`, the `year` read, any newer years `passed_over`), its
  `score`, and for each criterion the `metric`, `figure` and `share`.
- **`apart`:** the CIK, the year read if any, and each reason with what it
  struck.
- **`screened_out`:** the company and the first condition it failed.
- **`made`:** the request, `RANKING_VERSION`, how many were scored, and each
  filer's written time.

Over the invented store the default answer's `Debug` text is 2,643,299
characters, and the pass tool's report of it 1,279,119.

**Missing for a row, and not decided here.** `gui-toolkit.md` has a row as "a
rank, a name and several figures". The answer holds a CIK and no name, and
neither does store's `held`. Which condition a declined metric met is not in it
either: it says `declined`, and the condition is in the stored hand-over.

### The answers are the same

Whole answers were compared, by their `Debug` text, between main's code and
each way:

| Compared | Stores | Requests | Differing |
| :--- | ---: | ---: | ---: |
| The invented store at the real shape, seven requests | 1 | 7 | 0 |
| The store with a real filer's periods | 1 | 7 | 0 |
| Small random stores | 3,000 | 60,000 | 0 |

- The small stores hold overlapping years, 52 and 53-week years, missing
  instants, metrics no row holds, two sets of premises, ties, screens and
  as-of dates at the edges. 11,686 of the requests were refused, each with
  main's refusal. In 20,780 listings a newer year was passed over.
- **The day count alone** was compared with main's stepping over 3,194,497
  pairs of dates, in years 0 to 4, 1890 to 2110 and 9995 to 9999. None
  differed; 168,007 were 52 or 53 weeks.
- **The trial's one shortcut.** Where a metric is held at none of the rows
  read, the trial went back to main's read, to refuse exactly where main does.
  22,111 of the 60,000 did, so at most 37,889 tested the new read by itself. The
  Decision has store name such metrics instead, and task 2 must show it equal.
- **The repository's tests, in the scratch copy.** Every test of `vfi-analyze`
  and `vfi-corpus` passes with the day count. With the new read as well, six
  of the seven tests of `crates/corpus/tests/rank.rs` pass. The seventh,
  `the_one_query_binds_as_many_values_at_ten_filers_as_at_one`, holds that a
  ranking asks one `Query` at `Periods::Any`. It pins what this Decision
  changes, and is restated: what it guards is that a request's size does not
  grow with the filers.

**What holds a ranking's answer today.** The `tests` gate, by
`crates/analyze/tests/rank.rs` (the worked example, every order of the input,
overlaps, screens, refusals), `crates/corpus/tests/rank.rs` (the same through
a store), the tests in `metrics/reading/year.rs` (a day count off by one fails
four of them) and those in `crates/corpus/src/bin/pass.rs`. The benchmark
compares no answer. **None reads** a store of thousands of filers, a filer of a
hundred periods, or a filer rewritten between the two calls.

### What the benchmark becomes

- **`benchmarks/corpus/workload`** becomes 1,000 filers with the spread of
  periods in the table above, quarters and halves among them, and keeps three
  or four cells a period and an empty history. Cells and hand-overs move the
  counts by under 1%, as the one-at-a-time stores show, so they are left out.
- **Trial numbers over such a store,** three criteria:

| | Allocations | Bytes | Seconds |
| :--- | ---: | ---: | ---: |
| Main | 26,125,241 | 492,921,905 | 2.00 to 2.04 |
| After change 1 | 8,350,234 | 298,059,199 | 0.36 to 0.37 |
| After both | 6,729,792 | 254,764,050 | 0.18 to 0.19 |

- **Main's code would fail the new baseline,** at 3.1 times its allocations
  against a limit of 1.05. Over today's workload it would not: it holds
  no quarter, so the day count moves its allocations by under 0.1%. That is how
  this went unseen.
- **The baseline is recorded again** with each of the two changes, as
  `how-a-filers-history-is-made-faster-and-shown-unchanged.md` allows where a
  stage does the same work for less. `benchmarks/thresholds` stays.
- **`benchmarks/store/workload` stays.** It guards `Reads::query`, which no
  longer serves the ranking. The header of `crates/store/tests/bench.rs` that
  calls it the ranking read is corrected. The new read is measured through
  `rank_stored`.
- **The gates' time.** The harness runs three times in a whole run. A store of
  the new workload took 12 s to build here and of today's 17 s, and each
  ranking falls from 2.3 s to under 1. So a whole run gets shorter, by about
  a minute: an inference. A store at the whole real shape would take 404 s to
  build each time, and is refused for that.
- **`scripts/gates.sh` does not change.** The gate runs every stage under
  `benchmarks/`. Its proof slows the first one-line `pub fn` of `corpus` by a
  tenth of the baseline's bytes, and needs `bytes` and `passes` in the
  baseline. Both stay.

### Which anchors bear

- **"Ranking is composed late, over stored results"** and "A new screen never
  triggers recomputation from filings." Both changes keep it: a ranking is
  still made from stored cells when asked. An answer kept, or a year chosen at
  the write, leans against it.
- **"Storage sits behind an interface"** and "No stage depends on how storage
  works inside." It allows a new read in `Reads` and any statement beneath it.
  It forbids the caller sending SQL. The function handed in names periods, not
  tables, and it is a value `vfi-corpus` passes: store gains no edge to
  analyze, so "A later stage never calls an earlier one" holds in the graph.
- **"The engine holds no per-user state"** and "Every operation takes its
  inputs explicitly." Nothing is kept, so nothing is implicit. Rows or answers
  kept inside the engine would need this read anew.
- **Anchor 1, "The shell holds no analysis logic".** The shell may hold an
  answer it was given. It may not hold rows and weigh them itself.
- **Anchor 4.** The new function is pure, and the day count uses no clock.
- **Anchor 6, "Every number the user sees comes from the analyze stage."**
  Unmoved.
- **"One source of truth per value".** The year test stays in one place, asked
  twice. A year stored at the write would be a second copy of it.

No part needs a word of `ANCHORS.md` read anew.

### The tier, part by part

- **The year test inside analyze: Routine.** An implementation behind an
  existing function, with no answer moved.
- **The new read in `Reads`, and the function analyze gains: Structural.** The
  tier names "new interfaces". No schema moves beneath them, and a store
  already filled opens as it is.
- **The benchmark: Structural,** the tier of the record it stands in. No gate
  is weakened: no multiple moves, and the new baseline refuses what the old one
  let through.
- **The superseded sentences: Structural,** the tier of all three records.
- **The schema, `contracts/`, anything kept between calls: not touched.**
- **Protected paths: none.** So neither task needs the owner's
  `human-approved` label or a session rooted at its own checkout, by ruling 1
  of `sessions/2026-12-25-decider-1.md`.
- **Constitutional: nothing.**

### The implementing tasks, in order

None is queued here.

1. **The year test counts days, and the benchmark gets real periods.**
   - **Owns:** `crates/analyze/src/date.rs`,
     `crates/analyze/src/metrics/reading/year.rs`,
     `crates/analyze/src/metrics/mod.rs`, `crates/analyze/src/rank/read.rs`,
     `crates/corpus/tests/bench.rs`, `benchmarks/corpus/`, and
     `docs/adr/README.md` for the rows on `how-old-a-close-may-be.md`.
   - **Exclusive:** no. **Protected:** none.
   - It adds a test that the count equals the stepping over the days around 364
     and 371, and shows the old code failing the new baseline.
2. **The ranking asks for the rows it reads.**
   - **Owns:** `crates/store/src/`, `crates/store/tests/`,
     `crates/analyze/src/rank.rs`, `crates/analyze/src/rank/read.rs`,
     `crates/analyze/tests/rank.rs`, `crates/corpus/src/ranking.rs`,
     `crates/corpus/tests/rank.rs`, `crates/corpus/tests/bench.rs`,
     `benchmarks/corpus/baseline`, and `docs/adr/README.md` for the ranking and
     storage records' rows.
   - **Exclusive:** no. **Protected:** none.
   - It compares whole answers with main's outside the tree, as here, and gives
     the counts in its pull request.

**The order against other work:**

- **M7-08** is merged (#599). Nothing waits on it.
- **The tags record's task 2** (exclusive; `crates/store/`, schema v2, "any
  benchmark baseline that moves"). **Task 1 goes before it.** It is small,
  shares only `crates/analyze/` and a baseline, and after it every later
  baseline is recorded once at the right shape. The other order costs a second
  recording.
- **The tags record's tasks 2 and 3 go before task 2 here.** They change what a
  cell carries, up through `ranking.rs`. After them the new read is written
  once, with the note in it. Before them, the exclusive task would have a
  second read to change. The cost of waiting is that a first list takes about
  12 s and not 3 until then, and no view exists yet to wait for it.
- **The tags record's task 4** owns `pass.rs` alone, and either order costs
  nothing.
- **The tasks `gui-toolkit.md` lists.** Its tasks 1 to 3 share no file with
  these and can run beside them, except that task 1 is exclusive. Its task 3,
  how the shell reaches the engine, should read this record for the time and
  the size of an answer. Task 2 here goes before its views, task 6; the other
  order costs only a slow first list.

No schema moves here, so nothing rides the tags record's version 2, and this
record asks the owner for no store filled anew.

### For the owner

**What this is.** The first thing you will see in the tool is a list of
companies, ranked by the measures you choose. This is about how long you wait
for that list.

**Today.** Nobody has timed it in a window, because there is no window yet. The
one time taken on your own data was 33 seconds. On a made-up set of companies
of the same size it takes about 21 seconds the first time and about 12 seconds
after that.

**Why.** To rank a company the tool needs one thing first: which of its
reporting periods is its latest full year. It decided that by counting back
through the calendar one day at a time, for every quarter of every company. It
also fetched every year's figures for every company, and then used only the
latest.

**After this.** On the made-up set, the first list takes about 3 seconds and
every list after it about a second and a half. If you change how much a measure
counts, add a measure, or ask only for companies above some level, you wait one
to two seconds, and the window stays usable meanwhile. Your own data may take
longer: some of the 33 seconds is not explained.

**Do the rankings change?** They must not. The old and new ways were compared
on about 60,000 requests over made-up companies, and every list was the same.

**Questions for you: none.** Nothing here needs you to run anything or fill the
store again. If waiting a second or two after each change feels too long once
there is a window to try, say so, and the next step would be to speed up the
scoring itself.

### For the decider

1. **May `Reads` be handed a function that chooses periods?** Recommended: yes.
   The other form is two calls, one for all durations and one for named
   periods. It needs no function, but holds two transactions, or a list of
   thousands of periods sent back.
2. **Is the bound right,** 5 s for a first list and 2 s after a change, with no
   gate to hold it? Recommended: yes, judged once over a copy.
3. **One count and two times, reading only, from a copy of the second pass's
   store.** Recommended, and nothing waits on them:
   - on how many different dates the filers' latest years end;
   - one ranking by today's code of a copy just made, and one straight after,
     with the machine's load. That would place what of the 33 s is unaccounted
     for;
   - how many sets of premises the store holds.

## Alternatives

Times are over the invented store, from disk and then in memory. Each is with
the year test mended, unless it says otherwise.

- **Leave main as it is, and run it as a job.** 21 s and 12 s. It risks nothing
  and the interface stays live. But the list is the first thing a reader sees,
  and each change of a weight would cost 12 s. Rejected. The job is kept.
- **Mend the year test alone.** 12.3 s and 2.9 to 3.1 s, measured. It is most
  of the gain in memory and none of the disk's. Taken as the first step.
  Rejected as the whole, since the first list of a day would take 12 s.
- **Narrow the read alone,** with main's year test. 18.9 s, measured
  once with most of the file in memory: it tests every year twice. Rejected.
- **Ask for the narrow rows with store's query as it is.** `Query` can ask the
  durations with no metrics, and then every period ending on a date. So a
  ranking can ask one query for each date some filer's year ends on: 20 here.
  6.0 s and 2.3 s, measured, and the answer was equal. It changes no
  interface. Its cost grows with the number of such dates, which nobody has
  counted for real filers. It makes 22 transactions that a write could fall
  between. This is the closest rival, and the one to take if question 1 is
  answered no.
- **A cheaper statement beneath the interface.** Measured in memory for the
  statement alone, which takes 1.30 to 1.33 s: a larger cache changed nothing
  (1.33 to 1.75); mapping the file gave 1.12 to 1.28; not sending the settings
  beside each cell gave 0.95 to 1.42. Rejected: none touches the pages read
  from disk.
- **An index holding each metric's cells together.** The statement made to use
  it reads 0.31 GB from disk and takes 2.5 s cold, or 1.2 s in memory. SQLite
  does not choose it unless told. It took 26 s to make and adds 1.08 GB, a
  third, to the file. It changes `crates/store/schema/`, which is protected:
  "Until one exists, the user's path is a new store filled by a pass".
  Rejected: the narrower read is faster and changes no file.
- **Write at each filer's write which row a ranking reads it at.** The read
  would fall below 0.15 s: an inference. But which year is latest depends on
  the as-of date, and the year test is analyze's, so the store would hold a
  second copy of a rule. It moves the contract or the schema. Rejected.
- **Keep the rows between rankings,** so a change of weights reads store not at
  all. It saves at most the read's 0.15 to 0.16 s of 1.5 (inferred from the
  parts), for 46 MB held. It supersedes "none keeps anything between calls" or
  makes the caller hold them, and has to notice a store that has changed.
  Rejected. With main's read it would have saved about 2 s of 12.
- **Keep the last answer until the store or the request changes.** It would
  open the list at once: an inference. Kept in the store it is a schema change
  and contradicts "The ranking itself is not stored." Kept by the shell in
  memory it needs no record, and is the shell's to decide. That the store had
  changed can be told in 0.02 s by comparing `held`'s written times with the
  answer's `made.written`; SQLite's own change counter reads faster and is
  beneath the interface. Not proposed: at 3 s the first list does not need it.
- **Make the exact arithmetic faster.** Reading figures and scoring them is
  about 1.2 s of the 1.5 that remain, since each digit is held by itself. It
  touches every figure analyze writes, for one second. Not proposed; it is
  where to look next.

## Consequences

**Easier:**

- A first list in about 3 s and a changed one in about 1.5 s, over a store
  shaped like the corpus's.
- Memory: `rank` is handed 46 MB and not 202 MB.
- The benchmark sees quarters, so a slow year test cannot return unseen.
- `analyze` uses the same year test at every year metric, so a pass gets faster
  too: an inference, and not measured.
- The filers and their rows are read in one transaction.

**Harder:**

- `Reads` has a fourth read to keep, and any second store must offer it.
- `date.rs` holds a day count. Its comment must name its one use, or a later
  rule will reach for a window of days.
- A ranking still cannot say how far along it is, or stop midway.

**Expensive to reverse:** little. Nothing stored changes, and either change can
be taken out alone.

## Enforcement

It touches no anchor's words. What holds it:

- **`tests`:** the answers, by the files named above, with the new test of the
  day count and the restated test of what store is asked.
- **`benchmark`:** the work a ranking does over filers with quarters. Main's
  code would fail it.
- **`purity`, `ambient` and `literals`** read the day count and the new
  function as they read all of analyze. **`deps`** holds that store gains no
  edge to analyze.

**What no gate sees:**

- that the invented store is like the real one;
- what a ranking of a real store takes, or the bound proposed;
- a first read from a disk that holds none of the file in memory. The benchmark
  counts what Rust allocates, and neither pages nor time from disk;
- that a caller hands `rank` every duration. The ranking record's gap stands;
- that answers stay equal at the size of the corpus. That was compared once,
  outside the tree. The stores it was compared over are removed.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach, for all but one point. It adds
  one read to the storage interface, changes a benchmark's workload and
  baseline, and supersedes in part sentences of three Structural records,
  each named. No contract, schema, registry file, setting, gate, multiple or
  protected path moves. **One point is the owner's:** whether store may be
  handed a function that analyze defines is a reading of anchor 2, and the
  decider does not read an anchor for the owner. It is put to the owner
  below, and nothing waits on the answer. The review is merged by the
  decider on the owner's word of 2026-12-28 that the decider merge its
  reviews of Routine and Structural records, and the owner is told it in
  plain words.
- **Checked:**
  - **The cause, in the code.** `whole_weeks` in
    `crates/analyze/src/metrics/reading/year.rs` steps back from a
    duration's end a day at a time, 364 times and then 371, and `test` works
    out the length of every other duration of the filer again for each year
    it tries. It is as the record says.
  - **Every sentence it supersedes or leaves standing** is in the record
    named. "It counts no days between two dates" stands in the close-age
    record's Context as a description of `date.rs`; nothing that record
    decides rests on it.
  - **The count and the times the record asks for, taken from a copy of the
    second pass's store,** by a program outside the repository that calls
    `rank_stored` and the calls it is made of, reading only. The copy is
    removed. Main's code at `b3169e0`, a release build, `default_composite()`
    with no screen, as of 2026-12-28, the machine's load 1.8 to 2.2:

    | | |
    | :--- | ---: |
    | Filers held | 5,028 |
    | Sets of premises | 1 |
    | Rows the query hands back | 633,658 |
    | Scored, and listed apart | 3,158 and 1,870 |
    | Listed apart and read at a year | 1,717 |
    | **Different dates the 4,875 years read end on** | **115** |
    | One ranking, the copy just made | 18.4 s |
    | One ranking straight after, and a third | 12.8 s and 11.2 s |
    | of it, `Reads::held` | 0.02 to 0.04 s |
    | of it, `Reads::query` | 2.7 to 2.8 s |
    | of it, the copy into analyze's types | 0.06 s |
    | of it, **`rank::rank`** | **9.5 to 9.6 s** |

    As of a year earlier the years read end on 112 dates, `rank` takes 9.5 s
    and the query 1.4 s.
  - **So the invented store stands for the real one where it matters.** In
    memory the record has 11.6 to 11.7 s with `rank` at 10.0 to 10.2; the
    real store has 11.2 to 12.8 s with `rank` at 9.5 to 9.6. The time is the
    year test in both.
  - **And the closest rival is worse on the real store than the record could
    know.** It asks one query for each date a year ends on. The invented
    filers' years end on 20 dates and the real ones on 115.
  - **The first pass's 33 s stays unexplained.** The second pass's store
    takes 18.4 s on a copy just made. What the machine was doing on
    2026-12-24 was not recorded.
- **Verdict and why:** Accepted. The year test counts days; a ranking asks
  store for the rows it reads, in one read and one transaction; nothing is
  kept between rankings; `rank_stored` keeps its signature and its answer;
  and the benchmark takes a real filer's spread of periods.
  - **Why.** The cause is one function doing by steps what a subtraction
    does, and it is 9.5 of 12 seconds on the owner's own data. Mending it
    moves no rule and no answer. The narrower read takes the first list of a
    day from about twelve seconds to about three by the record's
    measurement, changes nothing stored, and puts the filers and their rows
    in one transaction, which matters once a pass can run while a list is
    shown. Keeping an answer or a row between rankings is refused for what
    it would cost: a second copy of a rule, or state the engine holds.
  - **The form of the new read is held for the owner.** The record has
    `Reads` handed a function that is given one filer's durations and names
    the periods wanted; `vfi-corpus` passes analyze's. Store gains no edge
    to analyze, and the `deps` gate would stay green. But anchor 2 says "A
    later stage never calls an earlier one", and here store's code would run
    a function analyze wrote. The decider reads that as within the anchor:
    its enforcement is the dependency graph, store names only its own types,
    and the same choice of periods flows back into store in every other
    form. That is a reading, and it is the owner's to make. **If the owner
    says no,** the read takes the periods wanted as a list, after a first
    read of the durations: two transactions, as `held` and `query` are
    today. Either form is this Decision, and task 2 is queued only once the
    owner has answered.
  - **The owner's answer, 2026-12-28, in the session: yes.** Store may be
    handed a function analyze defines, where store names only its own types
    and gains no edge to analyze. Anchor 2 is read so. The read is built in
    the record's form, and task 2 waits only on the tags record's tasks 2
    and 3.
  - **The bound, 5 s for a first list and 2 s after a change, is taken as a
    target and not a gate.** The decider times one ranking over a copy of
    the owner's store once task 2 merges and enters it. If the owner finds
    the wait too long with a window to try, the exact arithmetic is where
    to look, as the record says.
  - **Conditions on task 1.**
    1. Its test compares the count with the stepping, kept in the test
       alone, over every pair of dates whose length is 360 to 375 days and
       whose end falls in a span of years the test states, leap years and
       the years 1900, 2000 and 2100 among them.
    2. No `expected` under `fixtures/` moves and `METHOD_VERSION` stays. If
       either would move, the task ends as an escalation.
    3. Its pull request gives the benchmark's numbers over the new workload
       for the code before and after, and the code before fails the new
       baseline.
    4. Before it merges, the decider ranks a copy of the second pass's store
       by the code after it, as of 2026-12-28 and as of 2025-12-28, and
       compares each whole answer with main's by a fingerprint and its
       length, taken today. Counts and times only are entered.
  - **Conditions on task 2.** It compares whole answers with main's outside
    the tree with no fall back to main's read, since 22,111 of the record's
    60,000 requests took one; and the decider repeats condition 4 above.
  - **The order stands as the record gives it.** Task 1 goes before the tags
    record's task 2, so that each later baseline is recorded once. Task 2
    goes after the tags record's tasks 2 and 3.
- **What would have changed it:** a real store whose time lay somewhere
  other than the year test, which the copy rules out; years ending on a
  handful of dates, which would have let the rival stand with no change to
  the interface, and they end on 115; or any answer differing from main's.
- **Not checked:** the record's measurements and its comparison over 60,014
  requests were made outside the tree and are removed, so none was made
  again. No ranking of a real store was timed with none of its file in
  memory; this machine's cache could not be emptied.
- **For the planner:**
  - Task 1 may be queued now. Task 2 waits for the owner's answer and for
    the tags record's tasks 2 and 3.
  - **A row has no name.** The answer holds a CIK, and neither it nor
    `held` holds a company's name or ticker. A list of numbers is no list
    for the owner. Where a row's name comes from is put to M7-16's record,
    or to one of its own, before a view is built.
