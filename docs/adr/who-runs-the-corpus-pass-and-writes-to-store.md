# A new crate above the pipeline, `vfi-corpus`, runs the corpus pass from each filer's facts through normalize and analyze into store, rewrites a filer only when its history or premises changed, and writes a priced shortlist through `vfi-valuation`; every write it makes or declines leaves a verdict on the ledger

- **Status:** Proposed
- **Authority:** Constitutional for the crate and its six edges, set apart for
  the owner; Structural for the rest (see "The tier")
- **Proposed:** 2026-12-17, by `M6-04`
- **Decided:**
- **Touches:** the dependency gate and the layout: six lines enter
  `allowed_edges` for a new crate that is not a stage, and `docs/layout.md`
  gains it. The ledger gains a step, `stored`, recorded by a crate outside
  fetch: its second consumer, which `filer-decision-ledger.md` says is "an ADR
  of its own". Two accepted sentences are superseded:
  `which-crate-asks-for-prices-and-calls-analyze.md`, "No crate depends on
  it." (`vfi-corpus` will; no stage does), and `filer-decision-ledger.md`,
  "seed, metadata, or history. The funnel has three" (the ledger also holds
  `facts`, which `fetch-normalize-contract.md` added, and now `stored`, which
  no funnel step records). No contract, anchor, schema, setting or metric
  moves. The storage record and the facts step are built on and not reopened.
  Nothing here is implemented.

## Context

Three accepted records leave this open by name. The caller record:
"Producing histories is the corpus pass, and keeping them is store's.", and
"whether this crate hands store the hand-over: M6's. So is where histories come
from." Of the reason no price was asked: "Whether store keeps it is M6's." The
storage record: "Which crate calls store is left to M6-04.", and "Whether a pass
skips a filer whose stored history and premises are unchanged is the corpus
pass's choice (M6-04)." Its review flags for the human that a pass with no price
replaces priced rows unless the pass avoids it.

What is fixed and not reopened:

- **The funnel** (`crates/fetch/src/funnel/`, as #507 merged it) runs four
  steps, each over the whole set before the next: seed, metadata gate, history,
  facts. `run` hands each admitted filer's facts to a callback once its verdict
  is on record, and its filing history to another.
- **Store** (`what-store-keeps-and-its-interface.md`) keeps per filer its last
  hand-over whole and the time of the write "as the caller states it". A write
  replaces the filer whole; `remove` takes it out; `held` lists every filer with
  its premises and whether prices were asked, without the history.
- **Prices.** `price-provider.md`: "**Screening makes no price call.**" Only
  `vfi-valuation` asks prices, and it is handed histories.
- **The gate** holds nine edges; `vfi-store>vfi-contracts` enters with store's
  first task.

## Decision

### The crate and its edges

A new crate, `crates/corpus/`, package `vfi-corpus`, sits above the pipeline
beside `vfi-valuation`. It is the one crate that writes to store. No stage
depends on it, and nothing depends on it at all. Its edges, as
`allowed_edges` would hold them:

```
vfi-corpus>vfi-fetch
vfi-corpus>vfi-normalize
vfi-corpus>vfi-analyze
vfi-corpus>vfi-valuation
vfi-corpus>vfi-store
vfi-corpus>vfi-contracts
```

- **fetch:** the funnel's steps, `Egress`, `Sweep`, `Calendar`, the ledger's
  trait and its records.
- **normalize:** `Registry::read_from` and `history::history`, with `Undated`.
- **analyze:** `analyze` and `Settings`. The pass calls analyze with no
  crossing, exactly as `vfi-valuation` does for a call with no price request.
- **valuation:** `value`, `PriceRequest` and what it returns. The shortlist is
  priced there and nowhere else.
- **store:** `Reads` and `Writes`.
- **contracts:** the crate's own functions take and return the boundary values
  by name (a filer's facts, a history, a hand-over), and Rust names a type only
  through a crate it depends on directly. `vfi-contracts` depends on nothing,
  so the edge closes no cycle.

### Two functions, each handed everything

Neither reads a key, an environment variable or a clock of its own, and
neither keeps anything between calls: no `static`, cache or thread-local.

**`pass`, the corpus pass.** Handed: EDGAR's `Egress` (its transport, the
declaration EDGAR asks for, and the pace); the ledger; the store, as a
`Writes`; the registry's place, read once per call through normalize; the
settings; the run (below); a `Calendar`; a stop check; a progress callback. No
price transport, key or spent record is handed, so it cannot ask a price.

**`value_shortlist`.** Handed: at most ten CIKs; the store; the ledger; the
settings; a `vfi-valuation` `PriceRequest`; the run; the `Calendar`; the stop
check. The caller calls it once per ten.

**The run.** A `Pass` number, chosen by the caller, and whether it resumes
that pass. The record recommends the caller use the run's start in seconds
since the epoch, so numbers grow and nothing keeps a counter. The `written`
characters store keeps are `pass <n> at <RFC 3339 time>` from the `Calendar`.

### What the pass does for one filer

The funnel runs as it does today, with two changes in fetch (task 1): the
steps call the stop check between filers, and the filing-history hand-off is
removed. Inside the facts callback, for each filer:

1. **Normalize** the facts under the registry. `Undated` goes to step 5.
2. **Analyze** the history with no crossing, under the settings.
3. **Compare** with what store holds for the CIK, if anything: the history
   equal, and the premises equal (method version, and the settings as a set).
4. **Write** only if they differ or store holds nothing. A filer whose history
   and premises are unchanged is not written, so its rows, its `written` and,
   if it was priced, its crossing all stand.
5. **Record** a verdict at the ledger's `stored` step (below).

**Nothing reads the filing histories.** Normalize reads the facts, whose
`report_period_end` the facts step already joins from the submissions document
it reads itself. Analyze reads normalize's history, store the hand-over.
`filing_history`, the one other way to a filing history, does not go through
the funnel, and only fetch's tests call it. So `run` stops handing histories on
(task 1). The history step stays:
its verdict, "EDGAR publishes no filing for this filer", is still its own.

### The `stored` step

The ledger gains a fifth `Step`, spelled `stored` in the journal, recorded by
`vfi-corpus` and by nothing in fetch. One verdict per filer per run, after the
store call or the decision not to make one, under the corpus's own ruleset:

| Verdict | Rule | Evidence |
| :--- | :--- | :--- |
| Admitted | written | periods written; where store held a priced hand-over, the valuation date replaced; where a shortlist wrote without a price, the reason |
| Admitted | unchanged | the run whose rows stand |
| Rejected | removed | the step and rule that rejected the filer this pass, or that the seed set no longer names it |
| Unjudged | kept | why nothing was written: the step that did not judge it, normalize's `Undated` with its accessions, store's refusal, or a price failure |

**What fetch does with it: nothing.** The funnel's `admitted` reads only the
step it is asked about, and no funnel step asks about `stored`. Task 1 pins
this with a test.

**The reason no price was asked** is kept here, as the `written` verdict's
evidence. Store does not keep it: the storage record keeps the hand-over whole
and the write's time, and `not_asked` carries no reason. This answers the
caller record's "Whether store keeps it is M6's."

### What becomes of a filer that yields no row

A failure is never stored as an absence of data: nothing is removed or blanked
for a filer the run could not judge. Removal happens only at the end of a
complete pass. The pass then reads `held`, and for each CIK with no `stored`
verdict in this pass reads its verdicts for this pass.

| What happened this pass | If store held the filer | If it did not |
| :--- | :--- | :--- |
| Facts not retrieved, or any step `Unjudged` | rows kept as they were; `stored` Unjudged, naming the step | the step's own verdict says why |
| Normalize stopped on `Undated` | rows kept; `stored` Unjudged with the accessions | `stored` Unjudged with the accessions, so the reason is on record |
| The gate rejected it (`20-F`), the history step found no filing, or the facts document held no fact | removed; `stored` Rejected, naming the step's rule | nothing more |
| The seed set no longer names it | removed; `stored` Rejected | — |
| Store refused the write (`Refused`) | rows kept; `stored` Unjudged; the pass goes on | the same, nothing held |
| Store `Busy` or `Io` | the pass stops (below) | the same |
| Normalize found no period | written: held, with no rows | the same |
| Not reached: stopped or killed | rows kept; no verdict | nothing |

**Old rows are told from new.** Every row read back names the run that wrote
it in `written`. A row from an earlier run than the last complete pass is one
this pass kept, and the `stored` verdict of that pass says why: unchanged, or
kept for a named failure.

### One filer through four runs

*The filer, its CIK, its ticker, its dates, its run numbers and its counts are
invented.* Example Holdings, CIK 9999999901, ticker `EXHD`, has one page of
filings. Each pass costs it, beside its share of the one map request: the gate
1, the history step 1, the facts step 2 (company facts, then the submissions
document it joins), as `sessions/2026-12-17-M6-03.md` counted.

| Run | Asked | Recomputed | Written | `stored` verdict |
| :--- | :--- | :--- | :--- | :--- |
| Pass 100, the first | EDGAR 4, no price | normalize, analyze with no crossing | the filer whole, prices `not_asked`, `written` naming pass 100 | Admitted, written |
| Shortlist run 120, valued at 2030-03-02 | EDGAR's map and Tiingo's list once per ten filers; Tiingo once for `EXHD` | nothing in normalize; the stored history read from store, analyzed by `vfi-valuation` with the crossing | the filer whole, priced | Admitted, written |
| Pass 150, nothing filed since | EDGAR 4 | normalize, analyze; history and premises equal store's | nothing: the priced rows of run 120 stand | Admitted, unchanged since run 120 |
| Pass 200, after a new 10-K | EDGAR 4 | normalize gives the new year; analyze with no crossing | the filer whole, unpriced: the price metrics are `not_asked` | Admitted, written, replacing prices valued at 2030-03-02 |

### The priced shortlist

`value_shortlist` reads each CIK's kept hand-over from store, takes its
history, and hands the ten to `vfi-valuation`'s `value` with the price request.
It writes each `Reached` hand-over, except:

- **A failure for the whole call** (`map_unretrieved`, `record_unread`,
  `currencies_unretrieved`), or a crossing whose valuation-date answer is an
  absence for `no_key`, `key_not_a_header_value`, `allowance_spent`, `refused`,
  `unreachable` or `unreadable`: nothing is written, the stored rows stand,
  and `stored` is Unjudged, kept, with the reason.
- **An answer** (`no_ticker`, `several_tickers`, `ticker_not_listed`,
  `ticker_shared`, `unaskable`, or a close absent for `no_close` or
  `close_too_old`): written, and the reason is the verdict's evidence.
- **Not reached:** nothing, no verdict.

A CIK store does not hold is returned as not held, and nothing is asked for it.
Ten at a time bounds memory to ten histories, and bounds what a kill loses to
ten asks already paid for. Each call reads EDGAR's map once and Tiingo's list
once, which is one of each per twelve minutes at Tiingo's 72 s pace.

### Interrupted, resumed, watched

- **Stop.** The funnel's steps call the stop check between filers (task 1),
  and stop with a new `Unswept::Stopped`. The pass also stops itself when store
  answers `Busy` or `Io`, since every later write would fail. The pass returns
  `Stopped` with its run, and removes nothing.
- **Kill.** A record costs at most the line being written (the journal), and a
  write at most itself (SQLite). A filer whose facts verdict landed and whose
  write did not has no `stored` verdict in the run.
- **Resume.** Handed the same run marked as resuming, the pass sends the seed
  request again and hands each step only the filers with no verdict at that
  step in this run. The facts step also gets those with an admitting facts
  verdict and no `stored` verdict. Nothing done is asked again. A caller that
  has lost the run number starts a new pass: every request again, nothing
  stored wrong.
- **As a job.** The caller runs it through `vfi_jobs::start`, handing
  `link.stopping()` as the stop check and publishing progress through
  `link.reached`. No edge to `vfi-jobs`. Progress is the step and the filers
  it has finished; the per-filer detail is the ledger's, not a list returned.
- **One writer.** One run at a time holds the journal, as one writer per
  journal is the caller's to hold today. Store answers a second writer `Busy`.
- **Memory.** One filer's facts, its history, its new hand-over and its stored
  one, at a time. Beside that, the funnel's own key and verdict per filer of
  the corpus, and `held`'s one entry per stored filer, all short strings. The
  shortlist holds ten histories.

### The submissions document, read three times

A pass reads a filer's submissions document at the gate, the history step and
the facts step, and its overflow pages at the last two. With `p` overflow pages,
an admitted filer costs `4 + 2p` requests where `2 + p` would do.

- **What it costs.** Folding the history step into the facts step saves `1 + p`
  per admitted filer: at most 7,997 requests a pass, 13 min 20 s at ten a
  second, plus 13 min 20 s per average overflow page. Removing the gate's read
  too would mean a step holding a document for the next, and the steps run over
  the whole corpus in turn, so that is the corpus in memory.
- **What would give way.** `fetch-normalize-contract.md`: "This becomes the
  funnel's fourth step. It runs after the history step, for the filers that
  step admitted and for nobody else". The ledger would stop gaining `history`
  verdicts.
- **Recommendation: leave it in M6.** The saving is a sixth to a quarter of a
  pass before download time (below). How many filers the gate admits, and how
  many overflow pages they have, is unknown until a real pass. If that pass
  shows requests dominate, the fold is a record of its own. Nothing here
  depends on it.

### What a pass costs

**Requests.** 1 map request; 1 per filer at the gate; `3 + 2p` per admitted
filer. The recorded map holds 7,997 filers (the caller record's count). If every
filer is admitted and none has an overflow page, that is
1 + 4 × 7,997 = 31,989 requests, which `MAX_REQUESTS_PER_SECOND` (10, in
`crates/fetch/src/policy.rs`) holds to no less than 3,199 s, 53 min 19 s.
Fewer admitted means fewer; each overflow page adds two per filer, about 27 min.
Download time is on top and is not counted: no request went to EDGAR. The
gate and history steps finish before the facts step starts, so the first row
is written after about 27 min.

**Normalize and analyze.** Measured in release over the five golden fixtures'
filers, under the preset settings and no price. A throwaway binary outside the
repository, built with `cargo build --release` against this worktree's
`vfi-normalize`, `vfi-analyze` and `vfi-contracts` by path, read each filer's
facts from `fixtures/fetch/<case>/expected` the way the normalize golden
harness reads them, and timed `history::history` and `analyze(history, None,
&Settings::preset())` apart, 20 times per filer per run. Six runs, on a
10-core machine with other workers building (load average 2.2 to 2.7). Means
per call, lowest to highest run:

| Fixture | Facts | Periods | Normalize, ms | Analyze, ms |
| :--- | ---: | ---: | :--- | :--- |
| `a-filer-that-changed-its-fiscal-year` | 4,232 | 43 | 179.1 to 186.8 | 15.3 to 15.9 |
| `a-filer-that-suspended-its-dividend` | 12,083 | 83 | 512.4 to 546.4 | 56.1 to 58.1 |
| `a-filer-whose-shape-has-no-gross-profit` | 2,591 | 32 | 42.0 to 43.7 | 7.6 to 8.0 |
| `a-filer-whose-shareholders-equity-is-negative` | 1,157 | 21 | 13.4 to 15.1 | 5.1 to 5.8 |
| `every-fact-a-filer-reported` | 1,643 | 32 | 45.1 to 47.9 | 11.0 to 11.7 |
| All five | | | 792.9 to 828.1 | 95.2 to 99.4 |

Reading the registry took 0.8 to 1.0 ms, and 4.8 ms the first, cold time. At
the five's mean, about 181 ms a filer, 7,997 filers take about 24 min. That is
a floor: the five's company facts are 229 KB to 1.8 MB, and normalize's time
grows faster than its facts (about 0.012 ms a fact at 1,157 facts, 0.043 at
12,083), so a large filer's will be several times theirs. The store's read and
write were not measured, because store is not built.

**Together**, before any download time, a pass takes at least about 53 min and
up to about 77 min. The two do not simply add, since a filer's computing uses
up the pace's wait before the next request.

### In plain words

**The first time the tool gathers every company.** It asks the SEC about each
of roughly 8,000 listed companies, no faster than the ten requests a second
the SEC allows. About half an hour in, the first companies' results appear,
and the rest fill in after. Expect an hour and a half or more, longer on a slow
connection and for large companies. It runs in the background: the tool stays
usable, and you can stop it and carry on later without losing what is done. It
never asks for share prices.

**An update after that.** It asks the SEC about every company again, so it
takes about as long. Only a company whose results would change is rewritten.
One with nothing new keeps its results, and its share-price figures if you
valued it. A company the tool can no longer read keeps its old results, marked
with when they were made and why they were not refreshed. A company that has
left the tool's scope (it now files as a foreign issuer, files nothing, or the
SEC no longer lists it) is taken off the list once a whole update has run,
and the reason is kept.

**Valuing a shortlist** reads the companies from what the tool already holds,
asks for their share prices, and saves the results. If a price could not be
fetched at all, the earlier results stay.

### The tier, and what only the owner can accept

- **The crate and its six edges: Constitutional.** The caller record's reason
  holds for these: lines that let `allowed_edges` accept more widen a gate.
  The record also supersedes "No crate depends on it.", from a record the
  owner accepted.
- **The `stored` step, the ledger's second consumer: Structural.** A new use of
  an existing interface and one added spelling in its journal. Supersedes the
  ledger record's list of steps.
- **The funnel's stop check and the removed hand-off: Routine,** inside fetch.
- **The pass's rules (skip, keep, remove, resume) and the shortlist's: Routine,**
  inside the new crate, except the one below.

**For the owner, two questions.**

1. **A new part of the engine runs the whole update.** It reads each company's
   filings, works the figures out, saves them, and saves share prices for a
   shortlist. To do that it must be allowed to call every other part, which the
   project's safety check does not allow today, so six lines are added to it.
   Nothing it calls can call it back, so the one-way order still holds.
   *Recommendation: accept.*
2. **When a company files something new, its share-price figures go blank
   until you value it again.** The update has no prices and must not ask for
   them, so the company's new results have no price figures. The list can say
   when it was last valued and that a newer filing replaced it. The other way
   keeps the old prices beside the new filing, but every price figure would
   then rest on prices asked for older filings, and the newest year would show
   blank anyway. *Recommendation: accept the blanking.*

### Anchor 2

"Data flows one way" and "A later stage never calls an earlier one." Both hold
as written, under the reading the owner accepted for `vfi-valuation`: a crate
that calls the stages, and that no stage depends on, keeps the anchor.

**The calls.** No stage calls another and no stage gains an edge. `vfi-corpus`
calls fetch, then normalize, then analyze, then store, per filer, and
`vfi-valuation` (which calls fetch, then analyze). Nothing depends on
`vfi-corpus`.

**The data.** Each item moves forward only: the facts from fetch to normalize;
the history from normalize to analyze and, inside the hand-over, to store; the
hand-over from analyze to store; the prices from fetch to analyze; the verdicts
from fetch, and from `vfi-corpus`, to the ledger. Four things go round, each
named:

1. **A stored history reaches analyze** in the shortlist. Store hands back
   normalize's history unchanged. This is the movement the analyze record
   already requires: "**Replaying** a stored result means running analyze over
   the stored history and price crossing, under the stored settings, at the
   stored method version."
2. **The stored hand-over decides whether store is written.** Store's output
   meets store's own input and reaches no earlier stage.
3. **On resume, `stored` verdicts decide which filers fetch is asked about.**
   Fetch receives its own `FilerKey` list, the one any caller hands it, and
   learns nothing of normalize or store. That is a question put to the source,
   the same kind as the dates the caller record sends round.
4. **A `stored` verdict sits in fetch's ledger.** Fetch never reads it, and a
   test holds that.

**The strict reading,** that no value a later stage produced reaches an
earlier stage's input, is the one the caller record set aside: under it the
price dates read off a history and sent to fetch, which two accepted records
require, already break the anchor. Items 1, 2 and 4 hold even under it: item 1
moves normalize's own output to a later stage, item 2 reaches only store, and
item 4 reaches no stage's input. Item 3 is the only one this record adds that
does not. If the owner holds the strict line for it, drop resume: a stopped
pass then restarts as a new one, and costs its requests again.

**What the gate turns red.** A stage depending on `vfi-corpus` or
`vfi-valuation`: `deps`, and `build` where it closes a cycle. A stage reaching
store or fetch for this work itself: `deps`. Analyze linking any of it:
`purity` would see `rusqlite` and `native-tls`.

### The implementing tasks, in order

0. **The owner** accepts or declines the edges. Not a worker's task.
1. **Give the funnel a stop check, drop the history hand-off, and add the
   `stored` step.**
   - **Owns:** `crates/fetch/src/funnel/`, `crates/fetch/src/ledger/`,
     `crates/fetch/tests/funnel.rs`, `crates/fetch/tests/golden.rs`,
     `fixtures/fetch/a-filer-the-gate-admits/expected`.
   - **Exclusive:** no. **Protected:** none.
   - **What it does:** `run` and `funnel::history` stop handing histories on,
     and the golden case loses its `retrieved` line. Each step calls a stop
     check between filers and answers `Unswept::Stopped`. `Step::Stored`,
     spelled `stored`; a journal from before refuses the line, as with `facts`.
   - **Tests:** a gate-rejected filer's history is never asked, shown by the
     requests sent, as the hand-off showed it; a stop leaves the filers after it
     with no verdict in the pass; a ledger holding `stored` verdicts changes no
     request a pass sends and no filer it admits.
2. **Build `vfi-corpus` and admit its edges.**
   - **Owns:** `crates/corpus/`, `Cargo.toml`, `Cargo.lock`, `docs/layout.md`,
     `scripts/gates.sh`.
   - **Exclusive:** yes: the gates and the root manifest.
   - **Protected:** `scripts/gates.sh`, grantable; the pull request merges under
     `human-approved`.
   - **Order:** after the owner accepts, after task 1, and after the storage
     record's task 1, which builds `Writes` and admits `vfi-store>vfi-contracts`.
   - **What it does:** `pass` and `value_shortlist` as above; the six lines and
     the comment above them; the layout's paragraph on crates that are not
     stages, whose "There are three today" becomes four. Its "none adds an edge
     between stages" stays true.
   - **Tests, over answering transports and invented answers, the store in a
     temporary directory:** a first pass writes every admitted filer; a second
     over the same answers writes nothing and records `unchanged`, and a priced
     hand-over stored between them stands; a changed facts answer rewrites and
     records the valuation date replaced; each row of the table above; a
     stopped pass removes nothing, and its resume asks nothing already done;
     `Busy` stops the pass; the shortlist's failures write nothing and its
     answers write with the reason; every figure analyze writes over the five
     golden filers goes through store and reads back equal, the test the storage
     record leaves to "the first crate that depends on both".

## Alternatives

- **`vfi-valuation` takes both.**
  - *The case:* two edges, `vfi-valuation>vfi-normalize` and
    `vfi-valuation>vfi-store`, instead of six, and one crate above the stages.
  - *Why not:* the reach is the same, a crate that calls every stage, so the
    gate protects nothing more. It would supersede more of an owner-accepted
    record ("It takes no edge to `vfi-normalize`", "It takes none to
    `vfi-store`", "The crate is handed histories and does not make them"), and
    a crate built to price a shortlist would hold the funnel, the registry's
    place and the store beside the key.
- **The shell calls each stage.** Anchor 1: the shell "has no dependency path to
  filings or computation code". It also may not write persistence, which "Local
  persistence, written only by the engine" fixes.
- **Fetch or store runs the pass.** Each needs an edge back across the order;
  `deps` refuses them, as the caller record and the ledger record found.
- **`vfi-jobs` runs it.** Every job would link the whole pipeline. The caller
  runs the pass as a job instead.
- **Price the shortlist from fresh facts** rather than from store.
  - *Why not:* `3 + 2p` EDGAR requests and a normalize per filer, and the
    prices could stand beside a history newer than the one the list shows.
- **Skip the requests for a filer that looks unchanged,** by the newest
  accession its submissions document names.
  - *Why not:* the facts are not kept, so a new registry, method version or
    settings needs them again; and no source read says the company facts
    document changes only with a new accession. A filer skipped on that
    guess would keep stale facts that look current.
- **Keep the old crossing with a new filing.** See the owner's second question.
- **Keep the rows of a filer that left the scope.** A company that now files as
  a foreign issuer would stay in every ranking.
- **Keep `Undated` nowhere, or in store.** Nowhere loses the reason a filer was
  not refreshed. Store's schema has no place for a filer with no hand-over, and
  giving it one reopens the storage record.
- **No resume.** Simpler, and it is the fallback above. A kill near the end of
  a first pass would cost the whole pass again.

## Consequences

**Easier:**

- The pipeline has its composition root, and every write to store goes through
  one crate, each with a verdict that says why.
- An unchanged filer keeps its prices across passes, and costs no write.
- A stopped pass resumes without asking again for what it has.
- The figure test the storage record leaves has a home.

**Harder:**

- **A new filing blanks a company's price figures** until it is valued again.
- **Every update asks for everything again,** about as long as the first pass.
- **Two crates sit above the stages,** and the ledger is written from outside
  fetch, so its step list names one step fetch never makes.
- **Normalize's cost on large filers is unknown;** the five are small.

**Expensive to reverse:** the `stored` spelling, once journals hold it, and the
`written` format, once stores do.

## Enforcement

This applies anchors 1, 2 and 4 and the secrets, per-user-state and
walled-component invariants. It edits none.

- **No stage depends on `vfi-corpus`.** `deps` holds the six lines and no
  others, and `build` catches cycles. `violate_deps` already shows the catch.
- **Analyze stays pure.** `purity`, unchanged; analyze gains no edge.
- **No key, no connection.** `secrets` and `egress` read every member. The
  crate names no `ApiKey` and opens no transport. It is handed its transports,
  and a key only inside `vfi-valuation`'s price request.
- **Fetch never acts on `stored`.** Task 1's test.
- **Gap: the order of calls, and computation in the crate.** `literals` and
  `ambient` read only `crates/analyze/`. The crate's own work is comparing
  values, choosing among closed reason sets, and moving values between calls.
  Review holds it.
- **Gap: one writer per journal.** The caller's to hold, as today.
- **Gap: memory.** Nothing measures it. The bound is by construction: the
  funnel hands one filer's facts at a time, and the shortlist takes ten.
- **Gap: no per-user state.** As for analyze and valuation, nothing reads the
  crate for a `static` or `thread_local!`.

## Decision review

By the decider, not the proposer.
