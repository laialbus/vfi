# The pass tool times each part of a step from the calls `pass` already makes on what it is handed, and prints them when a run stops as well as when it completes; `vfi-corpus`'s library is not touched

- **Status:** Accepted
- **Authority:** Structural
- **Proposed:** 2026-12-28, by `M7-04`
- **Decided:** 2026-12-28, by the decider, and the question for the owner by the
  lead on the owner's word of 2026-12-27 (see "Decision review")
- **Touches:** sentences of two accepted Structural records. No anchor,
  contract, schema, edge, dependency, gate, setting or protected path moves.
  `pass` and what it is handed do not change. Nothing is implemented.

  **Superseded in part,** in `what-a-pass-keeps-of-what-it-retrieves.md` (the
  kept record):
  - "Task 3 prints the three when a pass or a run over kept documents
    completes." The tool prints more than three, and prints them on a stop too.
  - "Normalize and analyze apart would need `vfi-corpus`'s library to time
    them, which no task here owns." The tool can tell them apart from outside,
    but for `history::likeness`, which falls with analyze.
  - "**What a run would have to print to tell the rest,** per step: the time
    spent inside the transport (on the wire, or reading the folder), the time
    in the store's writes, and the rest (the pace's waits, normalize,
    analyze)". The rest is split as set out below.

  **Superseded in part,** in `what-runs-a-pass-over-the-whole-corpus.md` (the
  pass record):
  - "It names `vfi-corpus`'s own library and what that library already depends
    on: `Https`, `Egress`, `Declaration`, `Pace`, `Journal` and
    `SystemCalendar` from fetch; … Nothing else." It also names `Clock` and
    `SystemClock` from fetch, both already public.
  - "`Egress::new(transport, declaration, Pace::system())`". The pace is built
    by `Pace::new` over a clock that times the machine's.

  **Read, and standing:** in `who-runs-the-corpus-pass-and-writes-to-store.md`
  (the corpus record), "None reads a key, an environment variable or a clock of
  its own", and the list of what `pass` is handed, ending "a `Calendar`; a stop
  check; a progress callback". The three readings in
  `sessions/2026-12-24-decider-4.md`. Anchor 4: analyze reads no clock, and is
  timed from outside.

## Context

### What the owner's pass printed

The decider's counts and times, from `sessions/2026-12-27-decider-1.md`:

- **The facts step:** 21,531 s, of which 8,329 s on the wire, 273 s in the
  store's writes, and **12,929 s the rest**.
- **Documents:** 5,028 company facts documents retrieved. The kept folder holds
  15,430 files, 5,033 of them company facts, 11.9 GB as received and 917 MB on
  disk. The entry gives bytes for the folder, not for each kind.

Further counts are the decider's, given to the worker with the task, to be
entered in `sessions/2026-12-27-decider-2.md`. The 5,033 company facts
documents hold 71,831,071 facts in 10,817,000,832 bytes as received:

| Documents under | A quarter | Half | Three quarters | 90% | 99% |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Bytes | 897,485 | 1,920,092 | 3,242,375 | 4,181,384 | 5,878,058 |
| Facts | 5,742 | 12,733 | 21,692 | 27,916 | 39,619 |

**The estimate this replaces.** The kept record: "Normalize and analyze alone
are at least about 911 s over 5,035 filers". It came from the corpus record's
181 ms a filer over five golden filers, "a floor, since their company facts are
229 KB to 1.8 MB and normalize's time per fact grows (0.012 ms at 1,157 facts,
0.043 at 12,083)". The rest came to 2.57 s a filer, fourteen times that. More
than half of the corpus's documents are larger than the largest in the
repository.

### What "the rest" holds

Read from the code. A step's time runs from the end line of the step before to
its own; the wire alone is the transport; the store's writes are
`Writes::write` and `Writes::remove`. Everything else is the rest:

| Part | Where | In a run over kept documents |
| :--- | :--- | :--- |
| The pace's waits | `crates/fetch/src/pace.rs`, from `egress/mod.rs` | none: its clock does not wait |
| Deflating and writing each kept document: company facts, submissions, overflow pages | `crates/fetch/src/kept/` | none |
| Clearing documents of other runs, before the step's end line | `kept::remove_other_runs`, called in `crates/corpus/src/bin/pass.rs` | none |
| Reading documents into facts, the report dates joined from submissions and pages | `crates/fetch/src/edgar/facts.rs` | yes |
| `history::history` | `crates/normalize/src/history.rs` | yes |
| The store's read of what it keeps for the filer | `crates/corpus/src/lib.rs`, `one` | yes |
| `history::likeness`, only where the store holds the filer | the same | yes, over a store that holds filers |
| `analyze` | the same | yes |
| The ledger's records, and its readings back per filer, at the step's start and end, and at removal | `crates/fetch/src/funnel/facts.rs`, `crates/corpus/src/stored.rs`, `lib.rs` | yes |
| Freeing the facts, the history and the hand-over | the same | yes |
| Finding whom to remove (`store.held()`) | `lib.rs`, `remove` | yes |
| The tool's own counting and progress lines | `pass.rs` | yes |

The planner's list held seven of these. Added: clearing other runs' documents,
the submissions documents and pages kept again, freeing memory, the ledger's
readings back, finding whom to remove, and the tool's own lines. The owner's
pass wrote a new store, so its store reads found nothing and `likeness` never
ran. A run over kept documents into that store does both.

### What was measured, and how

**Measured:** a throwaway release binary outside the repository, on this
worktree's crates by path, calling each part apart. Four runs; each figure is a
mean per call, 3 to 200 calls a run, given from the lowest run to the highest.
An Apple M5, 10 cores, 24 GB, with a load average of 1.3 to 3.9 and no other
build running. No request was sent. Whether the owner's pass ran on this
machine is not known here.

The documents under `fixtures/fetch/`, seven in number. Two are one filer's
document twice (`a-filer-the-gate-admits`, `every-fact-a-filer-reported`), and
their times agree but for `history::history`'s spread, 47.3 to 55.0 ms over
both. In milliseconds:

| | `changed-its-fiscal-year` | `suspended-its-dividend` | `the-gate-admits` | `key-is-a-bare-number` | `shape-has-no-gross-profit` | `shareholders-equity-is-negative` |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Bytes | 729,113 | 1,843,423 | 269,954 | 698,533 | 427,028 | 229,361 |
| Facts | 4,232 | 12,083 | 1,643 | 4,461 | 2,591 | 1,157 |
| Periods admitted | 43 | 83 | 32 | 60 | 32 | 21 |
| Reading into facts | 1.43–1.45 | 3.59–3.69 | 0.51–0.65 | 1.36–1.49 | 0.81–0.86 | 0.41–0.42 |
| **`history::history`** | **184–345** | **523–526** | **47–55** | **281–283** | **45–51** | **14.5–14.7** |
| `analyze` | 16.9–22.9 | 62.9–68.3 | 12.3–12.7 | 31.8–32.7 | 8.1–8.3 | 5.5–5.6 |
| `likeness`, registry changed | 0.67–0.68 | 1.04–1.48 | 0.52–0.53 | 1.18–1.20 | 0.32–0.33 | 0.19 |
| Store read, filer held | 5.0–5.1 | 8.4–10.0 | 3.8–3.9 | 8.4–8.6 | 2.8–3.0 | 1.7 |
| Store write (not in the rest) | 8.7–13.7 | 14.3–25.0 | 6.4–6.5 | 12.9–13.5 | 4.9–5.0 | 2.9 |
| Keeping the company facts | 3.6–3.7 | 8.4–8.5 | 1.1–1.2 | 3.3–5.2 | 1.8–2.3 | 1.0 |
| Keeping the submissions | 0.77–0.80 | 0.65–0.67 | 0.16–0.17 | 0.29–0.30 | 0.17–0.18 | 0.21 |
| Freeing facts, history, hand-over | 0.49–0.69 | 1.03–1.12 | 0.29–0.34 | 0.71–0.74 | 0.27–0.29 | 0.14–0.16 |
| Reading again for the count | 2.2–2.5 | 5.3–5.6 | 0.75–0.77 | 2.0–2.2 | 1.2 | 0.62–0.64 |

The first two names begin `a-filer-that-`, the third `a-filer-`, and the last
three `a-filer-whose-`. A
store read that finds nothing took 0.002 to 0.004 ms. Finding the periods a
filer has, `periods::admitted` called alone, is 35% to 56% of
`history::history`.

**Once per run or per filer,** at the corpus's counts, over invented records
and files, three runs: a filer's two ledger records with one reading back,
0.018 ms; reading back 5,074 filers' verdicts, 0.064 s; clearing a folder of
15,430 files with nothing to remove, 0.17 to 0.18 s.

**The parts against the whole.** `pass` itself, over 25 filers (these six and
19 invented) from a kept folder, three runs: the rest was 100.3 to 101.9 s into
a new store. The parts above sum to 100.2 to 103.1 s. So no part of any size is
missing from the list.

**Not timed apart:** the pace's waits; overflow pages; finding whom to remove;
the tool's own lines; the gate and history steps over kept documents; the
default ranking.

### How each part grows

**Invented filers,** built from three fixtures' shapes (tags, units, periods,
forms, filings) under invented keys, amounts and accession numbers, with no
kind assigned, as nearly every filer has none. They grow two ways. *Longer:*
copies of the whole document, each moved back by years, so facts, periods and
filings grow together. *Broader:* copies of every element under other names at
the same periods, so only facts grow. The longest have more years than a real
filer could; they show the shape of the growth and stand for nobody. Milliseconds:

| Built from | Facts | Periods admitted | Bytes | `history::history` | per fact | `analyze` |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `suspended-its-dividend`, as is | 12,083 | 83 | 1,843,415 | 780–791 | 0.065 | 62–63 |
| longer | 24,166 | 166 | 3,531,373 | 3,595–3,657 | 0.15 | 218–226 |
| longer | 48,332 | 332 | 6,907,289 | 18,612–18,694 | 0.39 | 834–850 |
| broader | 48,332 | 83 | 7,386,107 | 3,071–3,123 | 0.064 | 62–65 |
| `changed-its-fiscal-year`, as is | 4,232 | 43 | 729,110 | 185–187 | 0.044 | 14–15 |
| longer | 16,928 | 172 | 2,507,771 | 3,949–4,023 | 0.24 | 134–138 |
| longer | 33,856 | 344 | 4,879,319 | 17,473–18,981 | 0.54 | 474–481 |
| broader | 33,856 | 43 | 5,857,450 | 1,478–1,496 | 0.044 | 14–15 |
| `every-fact-a-filer-reported`, as is | 1,643 | 32 | 269,919 | 50–61 | 0.034 | 11 |
| longer | 26,288 | 512 | 3,685,644 | 15,037–15,294 | 0.58 | 1,448–1,494 |

Over 1,157 to 48,332 facts:

- **`history::history`: time per fact grows with a longer history and holds
  with a broader one.** It goes as facts times periods, 0.77 to 1.63
  microseconds for each fact at each admitted period over the invented filers
  and 0.52 to 1.89 over the fixtures. The code says why: `periods::admitted`
  and `history` ask each concept at each period, and each asking goes over all
  the filer's facts by filing (`crates/normalize/src/filings.rs`).
- **`analyze`: time per fact grows with a longer history and falls with a
  broader one.** It goes about as the square of the periods.
- **Reading into facts, freeing facts, inflating:** per fact, they hold.
- **Keeping company facts:** 0.33 to 1.1 microseconds a fact, with no one
  direction.
- **Store read, store write, `likeness`, freeing the history and hand-over:**
  they go with periods, so per fact they hold when longer and fall when
  broader.

Not measured: any part above 48,332 facts, a real filer above 12,083, or how a
real filer's facts and periods grow together. That last is what decides the
corpus's time.

### How much of the 12,929 s this accounts for

**Every figure here is an inference.** Two ways, from different counts:

1. **From the decider's spread of facts.** Each of the 5,033 documents is given
   a size between the decider's quarters, and the time an invented family has
   at that size.
2. **From periods.** The first pass's store was 3,165,179,904 bytes over 5,035
   filers (the kept record). A stored filer took 3,705 to 4,864 bytes per
   admitted period, measured over the 26. So a filer has about 129 to 170
   periods in the mean. Each fact at each period is given the invented
   filers' time below, 0.77 to 1.63 microseconds. The low end supposes that
   filers with more facts have no more periods; the high end, that the two
   grow together.

| Seconds over the corpus | From the spread of facts | From periods |
| :--- | ---: | ---: |
| `history::history` | 3,140 to 33,923 | 7,103 to 29,890 |
| `analyze` | 72 to 3,372 | 337 to 2,371 |
| Keeping, reading, freeing, ledger, clearing | 65 to 110 | the same |
| **Together** | **about 3,300 to 37,400** | **about 7,500 to 32,400** |

- **Accounted for:** by the narrower way, at least about 7,500 s of the 12,929,
  or 58%; by the wider, at least about 3,300 s, or 25%. Both ranges run past
  the whole of it.
- **Left unexplained:** nothing at the top of either range, up to about 5,400 s
  at the bottom of the narrower and 9,600 s at the bottom of the wider.
- **What fits:** the whole 12,929 s would follow if normalize took about 0.65 to
  1.3 microseconds for each fact at each period. That overlaps the 0.77 to 1.63
  measured. It is consistent, and is not a proof.
- **What it most likely is.** For every invented filer above 4,000 facts,
  `history::history` with `analyze` is 97% to 99.8% of the measured rest, and
  `history::history` alone 86% to 97%. So the rest is most likely nearly all
  normalize.
- **What could yet hide in it.** The pace's waits are at most a tenth of a
  second a request, about 1,260 s over some 12,560 requests, that count itself
  inferred. They are likely near nothing, since a request took about 0.66 s on
  the wire in the mean. A slower or busier machine, or one that slept, would
  also show in the rest.

### Counts that would close the gap

Put to the decider, not waited for. Each needs no request:

1. The spread by bytes and by facts: given above, taken.
2. **For each filer, facts times periods, and its sum over the corpus.** Both
   are in the journal of the owner's pass: `facts` in the `facts` verdict,
   `periods` in the `stored` one. This alone replaces the widest guess above.
3. The sum over filers of periods squared, which is analyze's.
4. Whether the pass ran on the machine measured here, and what else that
   machine was doing.

## Decision

**The tool times more, through what it already wraps and hands `pass`. The
library is not touched.** `pass` calls what it is handed in a fixed order for
each filer: the stop check, the transport, the `facts` verdict, the store's
read, the store's write, the `stored` verdict. The work between two of those
calls is one part, so the tool reads its clock at each.

**What it prints, for each step** (seed, gate, history, facts):

| Part | From | To |
| :--- | :--- | :--- |
| On the wire, or reading the kept folder | as now | |
| The pace's waits | inside `wait_until` of the clock handed to `Pace::new` | |
| Keeping documents | the time in `Keeping`'s send, less the wire | |
| Reading documents into facts or verdicts | the stop check, or the step's start | the step's verdict, less the three above |
| Normalize | the end of the `facts` verdict's record | the store's read, or the ledger's next call for a filer normalize could not date |
| The store's reads | inside `Reads::read` and `held` | |
| Likeness and analyze | the end of the store's read | the store's write, or the ledger's next call for a filer left unchanged |
| The store's writes | as now | |
| The ledger | inside `record` and `verdicts` | |
| All else | what is left: freeing memory, clearing the folder, the tool's lines | |

They sum to the step's time as printed. A step with no normalize prints zero.
The three readings of 2026-12-24 stand: the first request of a step still falls
in the step before.

**When: on a stop as well as on completion.** On a stop, the step it stopped
in is marked unfinished. A carried-on call prints its own times alone, as now.

**By size of filer, for the facts step.** A short try reaches the first filers
of EDGAR's list, which are not known to be like the others. So the tool also
prints, for filers under 5,000, 10,000, 20,000, 30,000 and 40,000 facts, and
above: how many filers, their facts, their periods, the sum of facts times
periods, and the seconds in normalize and in likeness and analyze. The facts
and periods are read from the two verdicts. A filer left unchanged has no
periods in its verdict, and is counted apart.

**After a run that completes,** two more times: the store's report with the
default ranking, and the reading again of every kept company facts document for
the count of forms turned away. The second is what
`sessions/2026-12-25-decider-2.md` calls unmeasured: "The time a completed pass
spends reading every kept company facts document again, for that count."
Inferred here at 31 to 35 s. The report and the ranking are not measured.

**Who times, and by what clock.** The tool, by the clock `Around` hands it,
which `main` makes the machine's and a test drives. The pace's clock is a
second one handed in the same way: it wraps `SystemClock` and adds up the time
spent waiting. `pass`, normalize, analyze and store read no clock.

**Tried.** The throwaway binary bracketed normalize and analyze this way
around the real `pass`, over the six fixture filers, three runs each of a new
store, a held store under a changed registry, and a held store unchanged.
Normalize came to 1.096 to 1.100 s and likeness with analyze to 0.138 to
0.142 s, of a rest of 1.247 to 1.288 s. Called apart, every part of the rest
summed to 1.24 to 1.43 s.

### The tier: Structural

- **What `pass` is handed:** unchanged, so no sentence of the corpus record
  moves.
- **What the tool prints, and its wrappers:** Routine. One file, inside one
  crate.
- **Sentences of two Structural records superseded:** Structural. This alone
  sets the tier.
- **Contract, schema, protected path, edge, gate, anchor:** none.
- **Only the owner's:** nothing by tier. Whether and when to run a try is
  theirs, as a judgement about their machine.

### For the owner

**What it costs today.** When a rule is corrected, you run the tool over the
filings it kept, and it works everything out again. On your last pass that
working-out took about 3 hours 40 minutes, not counting the download. A run
over the kept filings has that same work to do, so expect it to take about
that long. That is worked out from your last pass. No such run has been timed.

**Where the time goes.** Most likely nearly all in one part: reading each
company's facts by the rules, period by period. It takes longest for companies
with many facts over many years. This is measured on six real companies and on
made-up larger ones, not on yours.

**What you would be asked to run, once the printing is built.** The run over
kept filings, into a new, separate store and journal so your saved results are
not touched. Let it go half an hour, then press Enter. It asks the SEC for
nothing, and prints where the time went. At last pass's speed it would reach
about 700 of 5,000 companies.

```
cargo run --release -p vfi-corpus --bin pass -- --new --new-store --settings preset --registry registry --store ../vfi-data/try-store --journal ../vfi-data/try-journal --from-kept ../vfi-data/kept
```

Afterwards the two `try-` files can be deleted.

**Question: do the half-hour try, or wait for the next full run?**
*Recommendation: do the try.* It costs half an hour of the machine, and tells
us which part to look at before anyone changes anything. Waiting costs nothing
now; the next full run prints the same times, but only after its 3 hours 40
minutes, or whenever you stop it.

### For the decider

1. **Take count 2 above from the journal?** Recommended: yes, before the try.
   It is one reading of one file, and may settle most of the range.
2. **Is it enough that likeness is not told apart from analyze?** Recommended:
   yes. It was at most 1.5 ms a fixture filer, and is inferred at 3 to 23 s
   over the corpus.
3. **Print by size of filer?** Recommended: yes. Without it a short try cannot
   be carried over to the corpus. A size holding very few filers would print
   close to one filer's own counts, so such a line should not be copied into an
   entry.

### The implementing tasks, in order

None is queued.

1. **The tool times the parts of a step.** Owns
   `crates/corpus/src/bin/pass.rs`, with its tests, and
   `docs/adr/README.md`, a row for each sentence superseded above. Does the
   parts, on a stop and on completion.
2. **The tool prints by size of filer, and the two times after a run.** Owns
   `crates/corpus/src/bin/pass.rs`. After task 1.
3. **The owner's try,** if they choose it. Not a worker's task. The decider
   enters the times.

`crates/corpus/src/lib.rs` and the tests under `crates/corpus/tests/` that call
`pass` are owned by neither, since what `pass` is handed does not change.
Neither task is exclusive or touches a protected path. If the times show what
this record infers, a later task would look first at `history::history`, and in
it at `periods::admitted`. This record proposes no change to it.

## Alternatives

- **Leave the tool as it is,** and let this measurement with the decider's
  counts stand for the corpus. It costs nothing, and count 2 would narrow it
  much. But every part of the rest stays one figure on every run, the pace's
  waits and the owner's machine stay unknown, and a stopped run still prints no
  times. An inference of 58% to more than all is not where the time goes.
- **The tool alone times more.** Proposed. Still not told apart: likeness from
  analyze; finding the periods from the rest of normalize; freeing memory from
  the tool's own lines. Freeing the facts is not in normalize's figure.
- **The library is handed a clock and reports each part.** Each label would be
  exact and hold through a reorder of `one`, and likeness would stand apart.
  Finding the periods still would not, without a clock in normalize. It
  supersedes the corpus record's list of what `pass` is handed, and changes
  `lib.rs` and every test that calls `pass`: `five_runs.rs`, `resume.rs`,
  `no_row.rs`, `figures.rs`, `shortlist.rs` and `support/mod.rs`. That is a lot
  to pay to split off a part inferred at seconds. Rejected now; it is the way to
  go if the order of calls ever stops telling the parts apart.
- **Print only at completion, as now.** The answer would cost the owner a whole
  run. Rejected.
- **A committed benchmark over invented filers.** It would time the code and
  not the corpus, which is the question. Rejected.

## Consequences

**Easier:** half an hour over kept documents tells where the time goes. Every
later run says what a corrected rule cost, part by part.

**Harder:** the tool now leans on the order in which `pass` makes its calls. A
change to `one` that moves a call can put time under the wrong name, and only
the tests below would tell. The report is longer.

**Expensive to reverse:** nothing. The times are printed and kept nowhere.

## Enforcement

No anchor is changed. Anchor 4 holds: analyze is timed from outside, and
`purity` and `ambient` read what they read today.

**Tests, in `pass.rs`, by a clock the test drives and never the machine's:**

- each call the tool wraps moves the clock by an amount of its own, and each
  amount lands in its own part, at its own step;
- the parts printed sum to the step's time as printed;
- time passed between the `facts` verdict and the store's read is normalize's,
  and between the read and the write analyze's. One case each for a filer
  written, one left unchanged, and one normalize could not date, which has no
  store read;
- a pace over a driven clock that must wait shows the wait, and a run over kept
  documents shows none;
- a stopped run prints its times, its last step marked unfinished;
- the sizes' filers and facts sum to the step's; the two times after a run are
  printed on completion and not on a stop.

**What no gate sees:**

- that a printed time is true of a real run;
- that the work between two calls is still what its label says. The tests drive
  the calls and not the work: a second piece of work put between the same two
  calls falls silently under the old name;
- that a short try's filers are like the rest.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach. It supersedes sentences of two
  Structural records, each named, and changes one file's printing. `pass` and
  what it is handed do not change, and no anchor, contract, schema, gate or
  protected path moves. The question under "For the owner" was answered by
  the lead, on the owner's word of 2026-12-27 that the lead assess the
  proposals and decide (`sessions/2026-12-27-decider-2.md`), and the owner
  was told the answer in plain words:
  - A half-hour try over the kept documents is worth its half hour, once
    tasks 1 and 2 are merged, into a store and journal of its own. Starting
    it stays the owner's, on their word at that time.
- **Checked:**
  - **Count 2 and count 3, taken from the journal of the second pass,** by a
    script outside the repository that wrote nothing there. 5,028 filers
    have both a `facts` and a `stored` verdict. They hold 71,802,661 facts
    over 633,658 admitted periods, 126 a filer in the mean. A quarter of
    filers have under 68 periods, half under 146, three quarters under 182,
    90% under 195 and 99% under 215; nine have none. **The sum of facts
    times periods is 11,735,964,199,** and of periods squared 99,843,374.
    Filers with more facts have more periods: the two correlate at 0.84.

    | Facts in the filer | Filers | Facts times periods |
    | :--- | ---: | ---: |
    | under 5,000 | 1,106 | 133,054,589 |
    | 5,000 to 10,000 | 1,008 | 708,479,026 |
    | 10,000 to 20,000 | 1,405 | 3,278,504,079 |
    | 20,000 to 30,000 | 1,142 | 5,135,705,171 |
    | 30,000 to 40,000 | 321 | 2,069,431,765 |
    | 40,000 and above | 46 | 410,789,569 |

  - **What the count makes of the inference.** At the record's 0.77 to 1.63
    microseconds for each fact at each period, normalize comes to 9,037 to
    19,130 s. All 12,929 s would be normalize alone at 1.10 microseconds,
    inside what was measured. Analyze, at the 0.0040 to 0.0125 ms for each
    period squared that the record's two tables give when divided out, comes
    to 399 to 1,248 s. So at least about 9,400 s of the 12,929 are accounted
    for, 73%, where the record could say 58%; the range still runs past the
    whole. These are inferences still. No run has timed the parts.
  - **The record's two rates,** divided out again from its tables: 0.52 to
    1.89 over the fixtures and 0.77 to 1.63 over the invented filers, as
    it says.
  - **Its fixture times against an older measure.** The corpus record's
    0.043 ms a fact at 12,083 facts is 520 ms, and its 0.012 ms at 1,157 is
    13.9 ms. The worker measured 523 to 526 ms and 14.5 to 14.7 ms for the
    same two documents.
  - **The code it leans on.** `one` calls `history::history`, the store's
    read, `history::likeness`, `analyze` and the store's write, in that
    order. `Pace::system()` is `Pace::new(SystemClock)`, and the spacing is
    fetch's own constant, out of the tool's reach. `Clock`, `SystemClock`
    and `Pace::new` are public. The tool already wraps the store and the
    ledger. No gate reads what the tool names from fetch.
  - **Count 4.** The pass and the measurement ran on the same machine. What
    else it was doing through the pass, and whether it ran at full power,
    is not known.
- **Verdict and why:** Accepted, with one condition on task 1. The count
  above already says where the time most likely is, so the printing is no
  longer needed to find it. It is kept for three reasons. The inference
  rests on six real filers and on invented ones, and half an hour over kept
  documents, with no request, turns it into a measurement. It gives the time
  before against which a faster normalize is judged on the corpus, which a
  benchmark over invented filers cannot. And a run that is stopped prints no
  times today, so a run cut short tells nothing. Against that it costs two
  tasks in one file, keeps nothing, and is cheap to take out. The library is
  left alone because timing there changes what `pass` is handed and six test
  files, to split off a part inferred at seconds.
  - **The condition.** The clock task 1 hands to `Pace::new` passes every
    `now` and every `wait_until` to `SystemClock` unchanged, and a test of
    task 1 pins that the clock within is asked to wait until the same
    moment. The pace is what holds the tool to EDGAR's spacing. A wrapper
    that came back early would send faster than the spacing allows, and
    nothing would show it.
  - **The decider's three questions.** Count 2 is taken, above. Likeness
    not told from analyze: enough. Printing by size of filer: yes, and the
    sizes above are the corpus's to carry a short try's rates over. The
    earlier ruling stands for what is entered from a try: a line over many
    filers may be, a line over a few may not.
- **What would have changed it:** a sum of facts times periods that put
  normalize's range clear below the 12,929 s. Then a part of size would be
  hiding in the rest, and the library alternative, which names each part
  exactly, would have been worth its cost. Or an order of calls in `one`
  that did not tell normalize from analyze. Neither was found.
- **Not checked:** the worker's measurements were not repeated, and its
  binary and invented filers are not committed. The inference "from the
  spread of facts" was not re-worked; count 2 replaces it. Whether the first
  filers of the list are like the rest is not known, and the sizes are there
  for that.
- **For the planner:** tasks 1 and 2 may be queued, task 1 with the
  condition. A task on the speed of `history::history` need not wait for the
  try: inside `crates/normalize/`, with every golden's `expected` and the
  hand-over unchanged, it is Routine. Its benchmark wants a filer shaped
  like the corpus's middle, about 12,700 facts over 146 periods, since the
  largest fixture has 83.
