# A new crate above the pipeline, `vfi-corpus`, runs the corpus pass from each filer's facts through normalize and analyze into store, rewrites a filer only when its history or premises changed and keeps its stored prices while its history reads the same, writes a priced shortlist through `vfi-valuation`, and calls the ranking; every write it makes or declines leaves a verdict on the ledger

- **Status:** Accepted
- **Authority:** Constitutional for the crate and its six edges, set apart for
  the owner; Structural for the rest (see "The tier")
- **Proposed:** 2026-12-17, by `M6-04`
- **Decided:** 2026-12-17, by the owner for the two questions set apart, and by
  the decider for the rest
- **Touches:** the dependency gate and the layout: six lines enter
  `allowed_edges` for a new crate that is not a stage, and `docs/layout.md`
  gains it. The ledger gains a step, `stored`, recorded by a crate outside
  fetch: its second consumer, which `filer-decision-ledger.md` says is "an ADR
  of its own". Two accepted sentences are superseded:
  `which-crate-asks-for-prices-and-calls-analyze.md`, "No crate depends on
  it." (`vfi-corpus` will; no stage does), and `filer-decision-ledger.md`,
  "seed, metadata, or history. The funnel has three" (the ledger also holds
  `facts`, and now `stored`, which no funnel step records). Normalize gains a
  function. No contract, anchor, schema, setting or metric moves, and the
  storage record and the facts step are not reopened. Nothing is implemented.

## Context

Three accepted records leave this open by name. The caller record:
"Producing histories is the corpus pass, and keeping them is store's.", and
"whether this crate hands store the hand-over: M6's. So is where histories come
from." Of the reason no price was asked: "Whether store keeps it is M6's." The
storage record: "Which crate calls store is left to M6-04.", and "Whether a pass
skips a filer whose stored history and premises are unchanged is the corpus
pass's choice (M6-04)." Its review flags for the human that a pass with no price
replaces priced rows unless the pass avoids it. The ranking record, merged as
#508 and not yet decided: "Which crate calls it is M6-04's, and this record
adds no edge."

What is fixed and not reopened:

- **The funnel** (`crates/fetch/src/funnel/`, as #507 merged it) runs seed,
  metadata gate, history and facts, each over the whole set before the next,
  and hands each admitted filer's facts, and its filing history, to callbacks.
- **Store** (`what-store-keeps-and-its-interface.md`) keeps per filer its last
  hand-over whole, crossing included, and the time of the write "as the caller
  states it". A write replaces the filer whole; `held` lists every filer's
  premises and valuation date, without the history.
- **Prices.** `price-provider.md`: "**Screening makes no price call.**" Only
  `vfi-valuation` asks prices. **The gate** holds nine edges;
  `vfi-store>vfi-contracts` enters with store's first task.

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
- **normalize:** `Registry::read_from`, `history::history` with `Undated`,
  and `history::likeness`, which task 2 adds.
- **analyze:** `analyze`, `Settings`, and the ranking record's `rank`.
- **valuation:** `value`, `PriceRequest` and what it returns.
- **store:** `Reads` and `Writes`, `query` and `held` among them.
- **contracts:** its functions name the boundary values (facts, a history, a
  hand-over), which Rust allows only through a direct dependency. No cycle.

### Three calls, each handed everything

None reads a key, an environment variable or a clock of its own, and none
keeps anything between calls: no `static`, cache or thread-local.

**`pass`, the corpus pass.** Handed: EDGAR's `Egress` (its transport, the
declaration EDGAR asks for, and the pace); the ledger; the store, as a
`Writes`; the registry's place, read once per call through normalize; the
settings; the run (below); a `Calendar`; a stop check; a progress callback. No
price transport, key or spent record is handed, so it cannot ask a price.

**`value_shortlist`.** Handed at most ten CIKs, the store, the ledger, the
settings, a `PriceRequest`, the run, the `Calendar` and the stop check.

**The ranking.** `vfi-corpus` is the ranking record's caller: it reads store
through `query` and `held` and hands `rank` the rows and the user's request.
The edges onto analyze and store cover it, so the ranking adds none. That
record's task 2 owns the call.

**The run.** A `Pass` number, chosen by the caller (recommended: the run's
start in seconds since the epoch, so nothing keeps a counter), and whether it
resumes that pass. Store's `written` is `pass <n> at <RFC 3339 time>`.

### What the pass does for one filer

The funnel runs as it does today, with two changes in fetch (task 1): the
steps call the stop check between filers, and the filing-history hand-off is
removed. Inside the facts callback, for each filer:

1. **Normalize** the facts under the registry. `Undated` goes to step 5.
2. **Liken** the new history to the stored one, if store holds the filer,
   through normalize's `history::likeness` (task 2): `Equal`, `OtherRegistry`
   or `Unlike`.
3. **Analyze** the history under the settings, handed the stored crossing,
   if one is kept, where the likeness is `Equal` or `OtherRegistry`, and no
   crossing otherwise. Nothing is asked.
4. **Write** unless the likeness is `Equal` and the premises (method version,
   and the settings as a set) equal store's. Then nothing is written, and the
   rows, `written` and any crossing stand.
5. **Record** a verdict at the ledger's `stored` step (below).

**The likeness.** The registry's version is the digest of every file under
`registry/` (`crates/normalize/src/registry/tree.rs`), and a history names it
in every `Rule.registry`, `SetBy::Silence` and declined pair, all under derived
`PartialEq`. So any registry edit, even a comment, makes every history
unequal. Normalize compares, since the version and its spelling in a pair are
its own:

- `Equal`: the same filer and rows, the rows "as a set whose order means
  nothing", as the contract says.
- `OtherRegistry`: equal once each history's own version, the one it names
  throughout, is set aside, as `rendering` writes it as one word. `rendering`
  itself does not serve: it omits a source tag's currency, and no `Version`
  can be built from stored characters.
- `Unlike`: anything else. A history naming two versions is never
  `OtherRegistry`.

The write test is `Equal`, so stored provenance names the registry that set
it, and a registry edit rewrites every filer in the next pass: about 7,997
store writes beside the pass's usual cost, unmeasured. The carry test admits
`OtherRegistry` too, so the edit drops a crossing only where it reads the filer
differently. No contract moves: the function takes `vfi-contracts` types.

**The stored crossing, carried.** So a new method version, a changed setting
or a registry edit that reads the filer alike keeps it priced, from the closes
already asked. `vfi-valuation` asked every period end of this very history up
to the valuation date (`crates/valuation/src/dates.rs`), and no setting adds a
period end. Any date the crossing lacks is `date_not_asked` from analyze's own
reader (`close_at_past_period_end` in
`crates/analyze/src/metrics/reading/price.rs`), never a near date's close. No
accepted sentence stands against it: the crossing is still assembled "from its
own ask and the provider's answer", and the analyze record's replay already
hands a stored crossing back. The cost is age: the figures stay at the kept
valuation date, as for a filer a pass leaves unchanged. Analyze reads no clock
and a close's age limit is against the date asked, so an old date is a stated
premise, not an error. Where the likeness is `Unlike`, nothing is carried (the
owner's second question).

**Nothing reads the filing histories.** Normalize reads the facts, which the
facts step already joins to `report_period_end`; analyze reads normalize's
history. `filing_history` bypasses the funnel and only fetch's tests call it. So
`run` stops handing histories on (task 1). The history step stays: its verdict,
"EDGAR publishes no filing for this filer", is still its own.

### The `stored` step

The ledger gains a fifth `Step`, spelled `stored` in the journal, recorded by
`vfi-corpus` and by nothing in fetch. One verdict per filer per run, after the
store call or the decision not to make one, under the corpus's own ruleset:

| Verdict | Rule | Evidence |
| :--- | :--- | :--- |
| Admitted | written | periods written; the likeness; the valuation date of a crossing carried, or of one replaced; where a shortlist wrote without a price, the reason |
| Admitted | unchanged | the run whose rows stand |
| Rejected | removed | the step and rule that rejected the filer this pass, or that the seed set no longer names it |
| Unjudged | kept | why nothing was written: the step that did not judge it, normalize's `Undated` with its accessions, store's refusal, or a price failure |

A pass's Admitted verdicts also record the registry version it read.

**What fetch does with it: nothing.** The funnel's `admitted` reads only the
step it is asked about, and no funnel step asks about `stored`. Task 1 pins
this with a test.

**The reason no price was asked** is kept here, as evidence; store keeps only
the hand-over and the write's time, and `not_asked` carries no reason. This
answers the caller record's "Whether store keeps it is M6's."

### What becomes of a filer that yields no row

A failure is never stored as an absence of data: nothing is removed or blanked
for a filer the run could not judge. Removal happens only at the end of a
complete pass, which reads `held` and the verdicts of each CIK without one.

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

**Old rows are told from new** by `written`, which names the run that wrote
them; the last complete pass's `stored` verdict says why older rows stand.

### One filer through five runs

*The filer, its CIK, ticker, dates, runs and counts are invented.* Example
Holdings, CIK 9999999901, ticker `EXHD`, has one page of filings. A pass costs
it 4 requests beside its share of the map: gate 1, history 1, facts 2, as
`sessions/2026-12-17-M6-03.md` counted.

| Run | Asked | Recomputed | Written | `stored` verdict |
| :--- | :--- | :--- | :--- | :--- |
| Pass 100, the first | EDGAR 4, no price | normalize, analyze with no crossing | the filer whole, prices `not_asked`, `written` naming pass 100 | Admitted, written |
| Shortlist run 120, valued at 2030-03-02 | EDGAR's map and Tiingo's list once per ten filers; Tiingo once for `EXHD` | nothing in normalize; the stored history read from store, analyzed by `vfi-valuation` with the crossing | the filer whole, priced | Admitted, written |
| Pass 150, nothing filed since | EDGAR 4 | normalize; `Equal`; analyze with run 120's crossing; premises equal store's | nothing: the priced rows of run 120 stand | Admitted, unchanged since run 120 |
| Pass 180, nothing filed; a new method version, and another filer's override edited | EDGAR 4, no price | normalize; `OtherRegistry`; analyze with run 120's crossing under the new premises | the filer whole, naming the new registry, still priced at 2030-03-02 | Admitted, written, `OtherRegistry`, crossing of 2030-03-02 carried |
| Pass 200, after a new 10-K | EDGAR 4 | normalize gives the new year; `Unlike`; analyze with no crossing | the filer whole, unpriced: the price metrics are `not_asked` | Admitted, written, `Unlike`, replacing prices valued at 2030-03-02 |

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
Ten at a time bounds memory, and what a kill loses, to ten; each call reads
EDGAR's map and Tiingo's list once, one of each per twelve minutes at 72 s.

### Interrupted, resumed, watched

- **Stop.** The funnel's steps call the stop check between filers (task 1),
  answering a new `Unswept::Stopped`; store's `Busy` or `Io` stops the pass
  too. It returns `Stopped` with its run and removes nothing. **Kill:** a
  record costs at most its line, a write itself; a filer whose write did not
  land has no `stored` verdict in the run.
- **Resume.** Handed the same run marked as resuming, the pass sends the seed
  request again and hands each step only the filers with no verdict at that
  step in this run, and the facts step those admitted with no `stored`
  verdict. A caller that lost the run number starts a new pass.
- **Resume only under the same premises.** A complete pass holds one method
  version, one set of settings and one registry, and a ranking reads one set.
  Before any request, a resuming pass reads one filer whose latest `stored`
  verdict is an Admitted one of this run, so its kept hand-over is under the
  run's premises and no shortlist has rewritten it since. It analyzes that
  stored history under its own settings and compares the two premises, and
  compares the registry version that verdict records with its own. If either
  differs, or the run has Admitted verdicts and none can be compared, it
  answers `Unresumable`, naming which, and sends and writes nothing. A run with
  no Admitted verdict has stored nothing.
- **What the check cannot see.** A shortlist run under other settings while a
  pass is stopped writes its ten under those settings, so store holds two sets
  of premises however the pass ends. A ranking reads "one method version and
  one set of settings", and "The set is every company held under the premises
  named" (the ranking record): those ten drop out of a ranking under the
  pass's premises until a pass or shortlist rewrites them.
- **As a job.** The caller runs it through `vfi_jobs::start`, handing
  `link.stopping()` as the stop check and `link.reached` for progress (the
  step and filers finished; detail is the ledger's). No edge to `vfi-jobs`.
- **One writer** per journal is the caller's to hold, as today; store answers
  a second writer `Busy`. **Memory:** one filer's values at a time, beside the
  funnel's key per filer and `held`'s short entries; the shortlist holds ten.

### The submissions document, read three times

A pass reads a filer's submissions document at the gate, the history step and
the facts step, and its overflow pages at the last two. With `p` overflow pages,
an admitted filer costs `4 + 2p` requests where `2 + p` would do.

Folding the history step into the facts step saves `1 + p` per admitted filer:
at most 7,997 requests, 13 min 20 s, plus as much per average overflow page.
It would give way `fetch-normalize-contract.md`'s "It runs after the history
step, for the filers that step admitted and for nobody else". *Recommendation:
leave it in M6.* The saving is a sixth to a quarter of a pass before download
time, and admissions and pages are unknown until a real pass; if requests then
dominate, the fold is a record of its own. Nothing here depends on it.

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

**Normalize and analyze.** A throwaway release binary outside the repository,
on this worktree's crates by path, read each golden filer's facts from
`fixtures/fetch/<case>/expected` as the normalize golden harness does, and
timed `history::history` and `analyze(history, None, &Settings::preset())`
apart, 20 times per filer per run, six runs, on 10 cores at load 2.2 to 2.7.
Means per call, lowest to highest run:

| Fixture | Facts | Periods | Normalize, ms | Analyze, ms |
| :--- | ---: | ---: | :--- | :--- |
| `a-filer-that-changed-its-fiscal-year` | 4,232 | 43 | 179.1 to 186.8 | 15.3 to 15.9 |
| `a-filer-that-suspended-its-dividend` | 12,083 | 83 | 512.4 to 546.4 | 56.1 to 58.1 |
| `a-filer-whose-shape-has-no-gross-profit` | 2,591 | 32 | 42.0 to 43.7 | 7.6 to 8.0 |
| `a-filer-whose-shareholders-equity-is-negative` | 1,157 | 21 | 13.4 to 15.1 | 5.1 to 5.8 |
| `every-fact-a-filer-reported` | 1,643 | 32 | 45.1 to 47.9 | 11.0 to 11.7 |
| All five | | | 792.9 to 828.1 | 95.2 to 99.4 |

The registry read took 0.8 to 1.0 ms (4.8 ms cold). At the five's mean, about
181 ms a filer, 7,997 filers take about 24 min: a floor, since their company
facts are 229 KB to 1.8 MB and normalize's time per fact grows (0.012 ms at
1,157 facts, 0.043 at 12,083). Store's read and write are unmeasured: it is not
built.

**Together**, before any download time, a pass takes at least about 53 min and
up to about 77 min. The two do not simply add, since a filer's computing uses
up the pace's wait before the next request.

### In plain words

**The first time the tool gathers every company.** It asks the SEC about each
of roughly 8,000 listed companies, no faster than the ten requests a second
the SEC allows. About half an hour in, the first companies' results appear,
and the rest fill in after. Expect an hour and a half or more, longer on a slow
connection and for large companies. It runs in the background: the tool stays
usable, and you can stop it and carry on later without losing what is done,
unless a setting or the tool changed meanwhile: then it starts over. It never
asks for share prices.

**An update after that.** It asks the SEC about every company again, so it
takes about as long. Only a company whose results would change is rewritten,
and any change in how the tool reads filings rewrites them all. A company you
valued keeps its share-price figures, at the date you valued it, unless a new
filing, or a new reading of its filings, changes what it reported; a changed
setting or a new way of working figures out recomputes them from the same
prices. A company the tool can no longer read keeps its old results, marked
with when and why. One that has left the tool's scope (a foreign issuer now,
filing nothing, or no longer listed by the SEC) is taken off once a whole
update has run, and the reason is kept.

**Valuing a shortlist** reads the companies from what the tool already holds,
asks for their share prices, and saves the results. If a price could not be
fetched at all, the earlier results stay.

### The tier, and what only the owner can accept

- **The crate and its six edges: Constitutional.** Lines that let
  `allowed_edges` accept more widen a gate, as the caller record found, and
  "No crate depends on it." is from a record the owner accepted.
- **The `stored` step, the ledger's second consumer: Structural.** A new use of
  an existing interface and one added spelling in its journal. Supersedes the
  ledger record's list of steps.
- **The funnel's stop check and the removed hand-off: Routine,** inside fetch.
- **The pass's rules (skip, carry, keep, remove, resume) and the shortlist's:
  Routine,** inside the new crate, except the one below; **normalize's
  `likeness`: Routine,** inside normalize.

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
   blank anyway. The same holds when a new reading of filings changes this
   company's figures. One that leaves them as they were (a correction for
   another company, say), a new way of working figures out, or a changed
   setting blanks nothing: the prices already fetched are reused.
   *Recommendation: accept the blanking.*

### Anchor 2

"Data flows one way" and "A later stage never calls an earlier one." Both hold
as written, under the reading the owner accepted for `vfi-valuation`: a crate
that calls the stages, and that no stage depends on, keeps the anchor.

**The calls.** No stage calls another or gains an edge. `vfi-corpus` calls
fetch, normalize, analyze and store, per filer, and `vfi-valuation`. Nothing
depends on `vfi-corpus`.

**The data** moves forward: facts to normalize, the history to analyze and,
inside the hand-over, to store; prices from fetch to analyze; verdicts to the
ledger. Five things go round:

1. **A stored history and crossing reach analyze,** in the shortlist, a
   carrying pass and the resume check, and the history reaches normalize's
   `likeness`. Store hands them back unchanged, each to the stage that made it
   or a later one. The analyze record already requires it: "**Replaying** a
   stored result means running analyze over the stored history and price
   crossing, under the stored settings, at the stored method version." A
   carried crossing is that replay under new premises.
2. **Stored figures reach analyze's `rank`.** Settled: the owner approved it
   on 2026-12-17 for the ranking record, whose decision review is not yet on
   main.
3. **The stored hand-over decides whether store is written.** Store's output
   meets store's own input and reaches no earlier stage.
4. **On resume, `stored` verdicts decide which filers fetch is asked about.**
   Fetch receives its own `FilerKey` list and learns nothing of normalize or
   store: a question put to the source, like the caller record's dates.
5. **A `stored` verdict sits in fetch's ledger.** Fetch never reads it, and a
   test holds that.

**The strict reading,** that no value a later stage produced reaches an
earlier stage's input, is the one the caller record set aside: under it the
price dates sent to fetch, which two accepted records require, already break
the anchor. Items 1, 3 and 5 hold even under it: 1 hands each value only to
the stage that made it or a later one, 3 reaches only store, 5 no stage's
input. Item 2 is settled under the ranking record. Item 4 alone is this
record's and does not hold. If the owner holds the strict line for it, drop
resume: a stopped pass restarts as a new one and costs its requests again.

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
     `fixtures/fetch/a-filer-the-gate-admits/expected`, and the
     `docs/adr/README.md` row for the ledger record's list of steps.
   - **Exclusive:** no. **Protected:** none.
   - **What it does:** `run` and `funnel::history` stop handing histories on,
     and the golden case loses its `retrieved` line. Each step calls a stop
     check between filers and answers `Unswept::Stopped`. `Step::Stored`,
     spelled `stored`; a journal from before refuses the line, as with `facts`.
   - **Tests:** a gate-rejected filer's history is never asked, shown by the
     requests sent, as the hand-off showed it; a stop leaves the filers after it
     with no verdict in the pass; a ledger holding `stored` verdicts changes no
     request a pass sends and no filer it admits.
2. **Give normalize `history::likeness`.**
   - **Owns:** `crates/normalize/src/history.rs`,
     `crates/normalize/tests/history.rs`. Not exclusive; nothing protected.
   - **Tests, over invented histories:** the same rows in another order are
     `Equal`; the same rows under another version, in a rule, a silence and a
     declined pair, are `OtherRegistry`; another amount, filing or source tag
     currency, under either version, is `Unlike`; a history naming two
     versions is never `OtherRegistry`.
3. **Build `vfi-corpus` and admit its edges.**
   - **Owns:** `crates/corpus/`, `Cargo.toml`, `Cargo.lock`, `docs/layout.md`,
     `scripts/gates.sh`, and the `docs/adr/README.md` row for "No crate depends
     on it.", which its edges make untrue.
   - **Exclusive:** yes: the gates and the root manifest.
   - **Protected:** `scripts/gates.sh`, grantable; the pull request merges under
     `human-approved`.
   - **Order:** after the owner accepts, after tasks 1 and 2, and after the
     storage record's task 1, which builds `Writes` and admits
     `vfi-store>vfi-contracts`.
   - **What it does:** `pass`, `value_shortlist` and the resume check as
     above; the six lines and their comment; the layout's paragraph on crates
     that are not stages, whose "There are three today" becomes four.
   - **Tests, over answering transports, invented answers and a store in a
     temporary directory:** the five runs above, with a priced filer kept
     priced, unwritten, by a second pass, and rewritten still priced, with no
     price transport handed, under a changed setting and after an edit to
     another filer's override; each row of the table above; a stopped pass
     removes nothing, and its resume asks nothing already done; that resume
     after a changed setting or registry file, or after a shortlist rewrote
     every filer it stored, is `Unresumable`, sending and writing nothing;
     `Busy` stops the pass; the shortlist's failures write nothing and its
     answers write with the reason; every figure analyze writes over the five
     golden filers reads back equal from store, as the storage record leaves to
     "the first crate that depends on both".

## Alternatives

- **`vfi-valuation` takes both,** with two edges instead of six. The reach is
  the same, so the gate protects nothing more; it would supersede more of an
  owner-accepted record ("It takes no edge to `vfi-normalize`", "It takes none
  to `vfi-store`", "The crate is handed histories and does not make them"),
  and the crate that holds the key would hold the funnel and the store too.
- **The shell calls each stage.** Anchor 1: the shell "has no dependency path to
  filings or computation code"; and the fixed "Local persistence, written only
  by the engine."
- **Fetch or store runs the pass:** an edge back across the order, which `deps`
  refuses. **`vfi-jobs` runs it:** every job would link the whole pipeline.
- **Price the shortlist from fresh facts:** `3 + 2p` EDGAR requests and a
  normalize per filer, and prices beside a history newer than the list shows.
- **Skip the requests for a filer that looks unchanged,** by its newest
  accession. The facts are not kept, and no source read says company facts
  change only with a new accession: stale facts would look current.
- **Keep the old crossing with a new filing,** or wherever the period ends up
  to the valuation date agree: the owner's second question.
- **Blank prices on new premises, or carry only on plain equality.** Each of
  the two-currency record's three method versions, or any registry edit, would
  unprice every valued company at once with nothing filed, against a tier of
  1,000 requests a day and 500 tickers a month.
- **Keep the rows of a filer that left the scope.** It would stay in every
  ranking. **Keep `Undated` nowhere, or in store:** nowhere loses the reason;
  store has no place for a filer with no hand-over without reopening its record.
- **No resume.** The fallback above; a kill late in a first pass costs it all.

## Consequences

**Easier:**

- The pipeline has its composition root, and every write to store goes through
  one crate, each with a verdict that says why.
- A filer whose history reads the same keeps its prices across passes, a new
  method version, a changed setting and another filer's registry edit.
- A stopped pass resumes without asking again for what it has.
- The figure test the storage record leaves has a home.

**Harder:**

- **A new filing blanks a company's price figures,** and a carried price ages
  at its valuation date, until the company is valued again.
- **Every update asks for everything again,** about as long as the first pass,
  and any registry edit rewrites every filer.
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
- **Fetch never acts on `stored`:** task 1's test. **The likeness:** task 2's.
  **A resume holds one set of premises:** the check and task 3's test. **A
  carried crossing reads no other date:** analyze's `date_not_asked` tests.
- **Gap: the order of calls, and computation in the crate.** `literals` and
  `ambient` read only `crates/analyze/`; the crate compares, chooses among
  closed reason sets and moves values. Review holds it. **Gap: a shortlist
  under other settings beside a stopped pass,** stated above.
- **Gap: one writer per journal,** the caller's to hold; **memory,** bounded by
  construction and unmeasured; **per-user state,** for which nothing reads the
  crate for a `static` or `thread_local!`.

## Decision review

By the decider, not the proposer.

- **Authority:** Constitutional for the crate and its six edges, which is not the
  decider's. The owner approved it on 2026-12-17, and approved that a company's
  price figures go blank after a new filing until it is valued again. They were
  told that a resumed pass uses saved verdicts to choose which companies to
  fetch, that a strict reading of anchor 2 would object, and that the fallback
  is no resume. The `stored` step is Structural and the rest Routine, both
  within reach.
- **Checked:**
  - The request count and its floor, and the arithmetic over the timings. The
    timings were not run again.
  - Against the code: that the registry's version is a digest of every registry
    file and sits inside a history, which dates a valuation asks for, and that a
    date never asked is `date_not_asked`.
  - Both sentences quoted from the ranking record.
- **Verdict and why:** Accepted, after two rounds of changes. The strongest rival
  is `vfi-valuation` taking both jobs, with two edges instead of six. Its reach
  is the same, and it would put the store and the funnel in the crate that
  handles the price key. The first version blanked every price at a changed
  setting, and the second at any registry edit. The likeness closes both.
- **What would have changed it:** a source saying EDGAR's company facts change
  only with a new filing, which would let a pass skip unchanged companies; or an
  owner who holds the strict reading of anchor 2, which would drop resume.
- **Flagged for the human:** companies report about every quarter, so a shortlist
  needs valuing again about that often. A pass's real length is unknown until
  one is run: download time, large filers and the store's writes are all
  unmeasured.
