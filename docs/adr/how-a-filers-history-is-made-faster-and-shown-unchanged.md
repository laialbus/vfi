# Normalize gathers a filer's facts by filing and by period once and not at every asking; four tests written first hold what no test holds today, and the benchmark runs an invented filer of the corpus's middle size

- **Status:** Accepted
- **Authority:** Structural, for the benchmark alone. The change to the code is
  Routine (see "The tier")
- **Proposed:** 2026-12-28, by `M7-09`
- **Decided:** 2026-12-28, by the decider, without the narrowing of what an
  attempt is handed (see "Decision review")
- **Touches:** the benchmark's workload and baseline, and sentences of two
  accepted records. No anchor, contract, schema, registry file, rule, setting,
  gate, dependency or protected path moves, and no `expected` or `claims`.
  Nothing is implemented.

  **Superseded in part,** in `golden-claims-and-baseline-re-recording.md` (the
  baseline record, Structural):
  - "the workload becomes what the stage now reads, which for normalize is one
    filer's facts as the fetch boundary publishes them, taken from a merged
    fetch fixture so that its size is a fixed thing in the tree". The facts
    are still shaped as the boundary publishes them and the size is still
    fixed in the tree. The filer is invented, from a merged fixture's shape.
  - "When a task changes what the measured stage does by design" it re-records,
    and "Re-recording with no such change, or loosening a multiple, is"
    moving the gate. A task that makes the stage do the same work for less, by
    an accepted record, also re-records. Loosening a multiple is still moving
    the gate.

  **Superseded in part,** in `what-a-run-times-at-the-facts-step.md` (the
  facts-step record, Structural):
  - "**A committed benchmark over invented filers.** It would time the code and
    not the corpus, which is the question. Rejected." It was rejected as an
    answer to where a pass's time goes, and that stands. As a guard on
    normalize's speed it is what that record's own review asks for.

  **Read, and standing:** every rule normalize applies, in
  `period-alignment.md`, `which-filings-may-set-a-value.md`,
  `which-filing-sets-the-value.md`, `silence-beside-a-read-figure.md`,
  `silence-zero-supplied-once-per-period.md`,
  `silence-zero-only-at-the-concepts-own-shape.md`,
  `tie-and-undated-cross-into-v2.md` and `candidate-choice.md`; and
  `benchmark-proof-scales-to-the-baseline.md`.

## Context

### What the accepted record measured and counted

All of this is the facts-step record's, and its review's. It is Accepted on
main. The worker derived none of it.

- The owner's last pass spent 12,929 s of its facts step outside the wire and
  the store's writes.
- `history::history` "goes as facts times periods, 0.77 to 1.63 microseconds
  for each fact at each admitted period over the invented filers and 0.52 to
  1.89 over the fixtures". `periods::admitted` called alone "is 35% to 56% of
  `history::history`".
- 5,028 filers hold 71,802,661 facts over 633,658 admitted periods. "A quarter
  of filers have under 68 periods, half under 146, three quarters under 182,
  90% under 195 and 99% under 215." "The sum of facts times periods is
  11,735,964,199", spread so:

| Facts in the filer | Filers | Facts times periods |
| :--- | ---: | ---: |
| under 5,000 | 1,106 | 133,054,589 |
| 5,000 to 10,000 | 1,008 | 708,479,026 |
| 10,000 to 20,000 | 1,405 | 3,278,504,079 |
| 20,000 to 30,000 | 1,142 | 5,135,705,171 |
| 30,000 to 40,000 | 321 | 2,069,431,765 |
| 40,000 and above | 46 | 410,789,569 |

- For the planner: "A task on the speed of `history::history` need not wait for
  the try: inside `crates/normalize/`, with every golden's `expected` and the
  hand-over unchanged, it is Routine. Its benchmark wants a filer shaped like
  the corpus's middle, about 12,700 facts over 146 periods, since the largest
  fixture has 83."

### What is worked out again at each asking

Read from the code. An asking is one concept at one period, over every filing
that answers it: one call of `standing::standing`. `history::history` makes
them in two rounds. `periods::admitted` asks concept after concept at each
period the facts carry, until one resolves. Then every concept of
`Concept::ALL`, 28 of them, is asked at each admitted period.

| Worked out again | Where | Depends on the concept | On the period |
| :--- | :--- | :--- | :--- |
| Every fact of the filer put under its accession, in a new map | `filings::answering` | no | no |
| Each filing searched for a fact at the period on a listed form | `filings::answering` | no | yes |
| Each answering filing's facts reduced to those on listed forms | `filings::answering` | no | no |
| Every fact of the filing read for one period of report | `Filing::admits` | no | no |
| Every fact of the filing read for its one `filed`, and again for its one `form` | `standing::filed`, `standing::form` | no | no |
| Every fact of the filing looked over, once for each element a rule names, though only those at the period can answer all but the cover-page entry | `answering::ask` | yes | yes |
| The rules that may reach the concept, looked up and sorted once per filing | `Registry::answer` | yes | only for an assertion |
| The registry's version spelled in 64 characters for each candidate declined | `settling::named` | no | no |

The planner's readings hold. The last four rows are added to them. Two more
were found:

- `periods::admitted` looks each fact's period up in a list. That is under
  0.1% of the time at the middle size.
- The planner's note that the benchmark's proof of catch slows `normalize` is
  no longer so. See "The gate".

### How it was measured

A throwaway release binary outside the repository, on this worktree's crates by
path, and scratch copies of `crates/normalize/src`. An Apple M5, 10 cores,
24 GB, a load average of 1.8 to 2.5, no other build running. No request was
sent. Whole times are five runs of main's code as committed and twenty of the
trial's. Times by part come from copies that read the clock around each part,
five runs of main's and twenty of the trial's. Figures are the lowest to the
highest, in milliseconds. One earlier run was thrown away because a build
overlapped it.

**The invented filers.** Built from three fixtures' shapes: tags, units, dates,
forms and filings, under an invented key, invented accession numbers and
invented digits. The registry gives the key no kind, as it gives none to nearly
every real filer. Copies of the whole document are moved back by years, and the
oldest filings are dropped until the periods wanted are left. Then elements the
registry does not name are dropped, or elements are copied under other names,
until the facts wanted are left. They stand for nobody.

| Name | Built from | Facts | Periods admitted | Filings | Facts in a filing: least, middle, most |
| :--- | :--- | ---: | ---: | ---: | :--- |
| middle 1 | `a-filer-whose-key-is-a-bare-number` | 12,578 | 144 | 68 | 2, 199, 248 |
| middle 2 | `a-filer-that-suspended-its-dividend` | 12,618 | 144 | 49 | 186, 266, 310 |
| middle 3 | `a-filer-that-changed-its-fiscal-year` | 12,682 | 144 | 51 | 150, 265, 309 |
| workload | as middle 1, by the plainer rule given in the Decision | 12,582 | 152 | 60 | 2, 221, 285 |
| three quarters 1 | `a-filer-whose-key-is-a-bare-number` | 21,783 | 182 | 85 | 3, 270, 360 |
| three quarters 2 | `a-filer-that-suspended-its-dividend` | 21,639 | 180 | 65 | 248, 346, 399 |
| 90% | the same | 27,899 | 192 | 69 | 305, 420, 478 |

**Known to differ from a real filer:** the same few years come again and again,
so its tags never change over time; a copy never restates another copy; its
digits mean nothing. **Not known:** how many filings a real filer of that size
has, how many facts each holds, and how many filings state each period. The
corpus's counts say nothing of filings, and the time goes partly by them.

### Where the time goes on main

The six fixtures under `fixtures/fetch/` whose `expected` holds facts.
`a-filer-the-gate-admits` holds the same company facts document as
`every-fact-a-filer-reported` and is not measured twice. The names begin
`a-filer-that-`, or `a-filer-whose-`, but the last.

| | `changed-its-fiscal-year` | `suspended-its-dividend` | `key-is-a-bare-number` | `shape-has-no-gross-profit` | `shareholders-equity-is-negative` | `every-fact-a-filer-reported` |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Facts, periods admitted, filings | 4,232, 43, 14 | 12,083, 83, 25 | 4,461, 60, 21 | 2,591, 32, 8 | 1,157, 21, 4 | 1,643, 32, 10 |
| **Whole, as committed** | **186–187** | **526–528** | **284–286** | **45–46** | **14.4–14.9** | **48–49** |
| Finding the periods the facts carry | 0.17–0.26 | 0.78–0.80 | 0.20–0.21 | 0.06–0.07 | 0.02 | 0.05 |
| Rule 1's askings | 105–106 | 189–191 | 153–154 | 16–17 | 5.3–5.5 | 21 |
| The run's askings | 81–82 | 328–331 | 129 | 28–35 | 9.4–9.6 | 28 |
| Gathering by filing, both rounds | 137–138 | 418–421 | 223–224 | 31–36 | 6.6–6.8 | 30–31 |
| Finding the filings that answer | 20 | 61–62 | 28 | 5.1–6.4 | 2.2–2.3 | 5.1–5.3 |
| The attempts, first round | 26–27 | 34–35 | 27–28 | 7.0–8.5 | 5.2–5.4 | 11–12 |
| The attempts, second round, for a condition | 0.9–1.0 | 1.1–1.2 | 1.7 | 0.4 | 0.2 | 0.5 |
| Rule 3 | 1.0–1.1 | 2.7–2.8 | 1.2 | 0.4–0.5 | 0.2–0.3 | 0.4–0.5 |

| | middle 1 | middle 2 | middle 3 | workload | three quarters 1 | three quarters 2 | 90% |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| **Whole, as committed** | **2,711–2,723** | **1,651–1,726** | **2,307–2,317** | **2,591–2,609** | **6,437–6,478** | **3,845–3,863** | **5,438–5,452** |
| Askings that reached the facts: Rule 1's, the run's | 5,754, 4,032 | 2,677, 4,032 | 5,398, 4,032 | 5,850, 4,256 | 7,702, 5,096 | 3,462, 5,040 | 3,666, 5,376 |
| Finding the periods the facts carry | 1.3–1.4 | 1.3 | 1.4–1.5 | 1.3–1.4 | 2.9–3.0 | 2.9–3.0 | 4.1–4.2 |
| Rule 1's askings | 1,541–1,734 | 643–653 | 1,282–1,285 | 1,458–1,463 | 3,792–3,803 | 1,533–1,539 | 2,149–2,164 |
| The run's askings | 1,108–1,117 | 988–992 | 992–994 | 1,089–1,092 | 2,560–2,572 | 2,269–2,284 | 3,194–3,217 |
| **Gathering by filing, both rounds** | **2,357–2,522** | **1,429–1,442** | **2,014–2,019** | **2,241–2,248** | **5,715–5,738** | **3,387–3,406** | **4,783–4,817** |
| Finding the filings that answer | 206–238 | 149–151 | 190–192 | 212–213 | 476–478 | 330–334 | 455–456 |
| The attempts, first round | 76–79 | 46–47 | 60–61 | 83–84 | 140–142 | 74–75 | 94–95 |
| The attempts, second round | 4.8–4.9 | 1.4 | 2.9 | 4.8–4.9 | 8.0–8.1 | 2.2 | 2.5–2.6 |
| Rule 3 | 3.6–3.9 | 3.2–3.3 | 3.3–3.4 | 3.6–3.7 | 6.1–6.3 | 5.3–5.4 | 6.7–6.8 |

- **The gathering is nearly all of it:** 87% to 90% at the middle and upper
  sizes, 45% to 80% over the fixtures. Finding the filings that answer is 7% to
  9%, and the attempts 2% to 3%.
- **It is the planner's open question, answered.** The gathering depends on
  neither the concept nor the period, and at the middle size it is done between
  6,700 and 10,100 times for one filer.
- **The rate agrees with the accepted one:** 0.91 to 1.62 microseconds for each
  fact at each admitted period over the invented filers, 0.52 to 1.06 over the
  fixtures.

**Not timed apart:** kinds and applicability; freeing what an asking built;
asking `Filing::admits`, which falls in the attempts. Writing the answers into
the contract's types was timed, at 0.1 to 4 ms.

## Decision

**A filer's facts are gathered once, by filing and by period, and every asking
reads what was gathered.** Inside `crates/normalize/src/` alone:

- **`filings.rs`.** One value, private to the crate, built once from the
  registry and the filer's facts. It holds each filing with its facts on listed
  forms, in the order accessions sort in; and beside each filing the one
  `filed`, the one `form` and the one period of report's end its facts state,
  or none where they disagree. It holds each period a fact carries, in the
  order first met over **every** fact, one on an unlisted form included. And
  under each period it holds the filings that answer it, each with its facts
  stated for that period.
- **What an attempt is handed.** Where the filing's own period of report admits
  every entry, the whole filing, as now. Everywhere else, only the filing's
  facts stated for the period. `answering::falls_at` refuses every other fact
  there, so the attempt reads the same facts and looks over fewer. It is the
  one step here that rests on an argument and not only on doing a thing once.
- **`standing.rs`, `periods.rs`, `history.rs`.** They read the gathered value.
  Rule 3 reads the `filed` and `form` already found. `history::history` builds
  the value once and hands it to both rounds.

**Not touched:** `answering.rs`, `applicability.rs`, `registry.rs`,
`registry/`, `rendering.rs`, `settling.rs` and `settling/`, `lib.rs`,
`Cargo.toml` and `Cargo.lock`. No rule, no order of steps and no reading of the
registry changes. The lookups use `BTreeMap`, as main's do, so nothing is
seeded at random.

**The public functions.** Every signature and every answer stays, and no test
file moves with the change:

- called by the crate's tests: `answering::ask`, `answering::currency_of`,
  `applicability::ask`, `filings::answering`, `filings::attempted`,
  `history::history`, `history::likeness`, `periods::periods`, `Registry`'s,
  `rendering::history`, `settling::settle`, `settling::named`,
  `standing::stands`, `normalize`, and the readers on the types they return;
- called by `vfi-corpus`: `history::history`, `history::likeness`, with
  `Likeness`, `Undated` and the registry.

`filings::answering`, `periods::periods` and `standing::stands` still take a
filer's facts, and each builds the gathered value for its one question.
`normalize` stays the first public function `lib.rs` states on one line.

### What was tried, and what it gave

The whole of the above was written in a scratch copy: four files, 201 lines
added and 106 removed. In milliseconds, `history::history`:

| | Main | The trial | Main over the trial |
| :--- | ---: | ---: | ---: |
| `changed-its-fiscal-year` | 186–187 | 8.4–8.7 | 22 |
| `suspended-its-dividend` | 526–528 | 9.8–10.2 | 54 |
| `key-is-a-bare-number` | 284–286 | 9.8–10.0 | 29 |
| `shape-has-no-gross-profit` | 45–46 | 2.5–2.7 | 18 |
| `shareholders-equity-is-negative` | 14.4–14.9 | 1.9–2.0 | 7.5 |
| `every-fact-a-filer-reported` | 48–49 | 4.7–5.0 | 10 |
| middle 1 | 2,711–2,723 | 27.9–29.0 | 97 |
| middle 2 | 1,651–1,726 | 17.1–17.5 | 97 |
| middle 3 | 2,307–2,317 | 20.5–21.1 | 112 |
| workload | 2,591–2,609 | 27.6–28.7 | 94 |
| three quarters 1 | 6,437–6,478 | 42.0–43.2 | 153 |
| three quarters 2 | 3,845–3,863 | 24.2–25.1 | 159 |
| 90% | 5,438–5,452 | 28.7–29.2 | 190 |

By part, from the copy that reads the clock. The clock itself adds 2 to 7 ms to
the trial's whole at these sizes, since the parts are now small. The last three
rows lie inside the attempts:

| | middle 1, main | middle 1, trial | middle 2, main | middle 2, trial | 90%, main | 90%, trial |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Gathering, and finding what answers | 2,563–2,760 | 0.93–1.02 | 1,578–1,592 | 0.80–0.93 | 5,238–5,273 | 1.8–2.0 |
| Rule 1's askings | 1,541–1,734 | 12.3–12.8 | 643–653 | 4.1–4.6 | 2,149–2,164 | 6.3–6.4 |
| The run's askings | 1,108–1,117 | 18.3–19.3 | 988–992 | 13.0–14.6 | 3,194–3,217 | 21.9–22.7 |
| The attempts, first round | 76–79 | 26–28 | 46–47 | 15–17 | 94–95 | 25–26 |
| The attempts, second round | 4.8–4.9 | 1.7–1.8 | 1.4 | 0.5 | 2.5–2.6 | 0.7–0.8 |
| Rule 3 | 3.6–3.9 | 1.0–1.1 | 3.2–3.3 | 0.6–0.7 | 6.7–6.8 | 0.9 |
| Facts looked over | 54–56 | 6.1–6.9 | 33–34 | 5.0–5.9 | 75–76 | 11 |
| The registry asked | 2.0–2.3 | 1.7–1.8 | 1.1 | 0.8–0.9 | 1.6 | 1.2 |
| Rules named | 10–11 | 8.7–9.0 | 5.0 | 4.1–4.6 | 7.4–7.5 | 6.0–6.3 |

Rule 1 finds the periods the facts carry in the gathering now, so that part has
no time of its own.

### What "the same" is, and what holds it

For the same registry and filer, `history::history` returns an equal value: an
`Ok` with the same rows in the same order and every resolution equal, or an
`Err` naming the same accessions.

- **The golden fixtures read,** for five filers under `fixtures/normalize/`,
  every period, state, amount, way, filing, rule and declined candidate, as
  `rendering::history` writes them. They do not read the order of the rows,
  which it sorts by date, nor a source tag's currency, which it omits. None of
  the five is a stop, a tie or an assertion, and none holds a fact on an
  unlisted form.
- **The crate's tests hold:** the currencies, a tie, a stop, an assertion, a
  filer with no kind, no period admitted, and an unlisted form, in
  `crates/normalize/tests/history.rs`; the stop through the stage in
  `tests/rendering.rs`; the filings and the cover-page entry in
  `tests/filings.rs`; Rule 1 in `tests/periods.rs`; silence and Rule 3 in
  `tests/standing.rs`.
- **`vfi-corpus`'s tests hold:** that a stop crosses naming its accessions, in
  `crates/corpus/tests/no_row.rs` and the tests in `src/bin/pass.rs`.

The trial passes every one of these, unedited, and every golden.

**That is not enough, and this was measured.** The trial was then broken on
purpose, six ways, each a slip such a rewrite could make:

| Broken so that | Small invented filers it changed, of 21,000 | Seen by a test or golden on main |
| :--- | ---: | :--- |
| a fact on an unlisted form does not count towards the order of the periods | 1,297 | **by none** |
| the cover-page entry sees only facts of the period | 974 | yes |
| one fact speaks for its filing, on `filed`, `form` and period of report | 2,703 | **by none** |
| a fact on an unlisted form is the filing's | 8,250 | yes |
| Rule 1 asks with the cover-page entry too | 102 | **by none** |
| an unreadable `filed` that Rule 1 meets is dropped | 2,906 | yes |

So four tests are written first, on main's code, in
`crates/normalize/tests/history.rs`:

1. the rows come in the order the facts first carry their periods, where the
   first such fact is on an unlisted form;
2. a filing whose facts state two dates of `filed` is a stop naming it;
3. a filing whose facts state two ends of its period of report admits no
   cover-page count, the agreeing fact standing first;
4. a period an earlier filing's own count admits is the filer's, though a later
   filing's cover-page count sets the value there.

All four were tried. They pass on main's code and on the trial's, and each of
the three breaks no test sees today fails at least one of them. The order of
the rows is held as it is and not made a rule: `periods::periods` says it
"carries no meaning".

### The comparison, and what was found

What the trial returns was compared with what main returns, whole values and
not renderings. **No filer differed.**

| Filers | How many | Differing |
| :--- | ---: | ---: |
| The fixtures, as recorded | 6 | 0 |
| The fixtures' facts shuffled, three times with their kind and three with none | 36 | 0 |
| The invented filers above | 7 | 0 |
| Small invented filers, 1 to 6 filings of 1 to 10 facts, a few repeated, drawn from a constant seed | 21,000 | 0 |
| The same, a longer run from the same seed, its cases not all counted | 420,000 | 0 |

The small filers were a seventh with no kind, five sevenths with each of the
five kinds, and a seventh under a filer's file that asserts, includes and
excludes. The kinds and that file were planted in a scratch copy of the
registry. Among the 21,000: 259 came to a tie, 3,648 stopped on a `filed` that
does not read as a date or that a filing's facts disagree on, 4,753 had no
period admitted, 6,924 had a concept not applicable, 608 read a cover-page
count, 1,716 an asserted value, 12 a sum. An outright silence zero was supplied
in 2,715 and withheld in 6; a conditional one was supplied in 8,217 and
withheld in 3,768. Forms were drawn from listed and unlisted ones.

The table of breaks above is the proof that the comparison can see a
difference.

**Not built, or not counted:** a real filer beyond the six; a filer above 27,899
facts; a value set by a `difference`, whose tags were drawn but which was not
counted; a registry with other general rules than the committed ones.

### What of the comparison is committed

**The four tests. Main's old code is not.** The worker of task 2 makes the
comparison again, outside the repository, against main's crate by path, and
gives its counts in the pull request.

- **Kept as a test's own copy:** the baseline record rejected "An independent
  second implementation as oracle. A second normalization to keep in step with
  the first, which is the unchecked duplication the one-source-of-truth
  invariant bans". Checked in every gate run, the copy would not be unchecked.
  But every later change to these four files would have to be made twice, and
  they are about 1,170 lines with their comments. Rejected.
- **Kept until one gate run has passed, then removed:** it puts the comparison
  on the record of a gate. It costs a third task and a window in which the
  crate holds two normalizations. What it proves can be had without either.
  Rejected.
- **What no gate sees once the old code is gone:** that the two ever agreed.
  From then on the goldens and the tests are what hold normalize, as they were
  before, with four tests more.

### The benchmark

**The workload is one invented filer of the corpus's middle size, built by the
harness.** 12,582 facts over 152 admitted periods in 60 filings, against the
12,700 over 146 asked for. The rule: take
`a-filer-whose-key-is-a-bare-number`, set copies of it back by five years each,
keep the newest 60 filings, and give them an invented key, invented accession
numbers and invented digits from a constant. `benchmarks/normalize/workload`
states the fixture's name, the five years and the 60 filings.
`crates/normalize/tests/bench.rs` builds it, as the store's and corpus's
harnesses build theirs. The characters the reference copies are the facts
written out in the lines a fetch fixture's `expected` uses.

- **Not a committed file.** It would be about 2.1 MB of invented facts to keep,
  where three lines and a rule say the same.
- **No larger one beside it.** The gain grows with size, so what fails at the
  middle fails above it. A second workload would add its own time and catch
  nothing more that is known.
- **The baseline is recorded again, not a second added.** Left as it is, it
  would let the old slowness back: main's own numbers stand inside it.
- **`benchmarks/thresholds` is left where it is.** "The threshold is the gate."

Measured, one pass, three runs or more each:

| | Main's code | The trial |
| :--- | ---: | ---: |
| Today's workload: allocations | 284,877 | 172,741 |
| — bytes | 77,376,109 | 17,779,501 |
| — cost | 10,080–10,393 | 1,883–2,059 |
| — one measurement | 0.57 s | 0.09 s |
| **The proposed workload:** allocations | 5,223,536 | 989,414 |
| — bytes | 2,861,604,993 | 111,907,985 |
| — cost | 54,085–55,387 | 992–1,073 |
| — one measurement | 28.5–28.7 s | 0.52–0.54 s |

**What it catches.** With the trial's numbers as the baseline, main's code was
put back and the harness run. It fails on all three: 5.3 times the allocations
and 25.6 times the bytes, where 1.05 is allowed, and 54 times the cost, where
10 is. **What it does not:** the narrowing of what an attempt is handed. Taken
out, the counts do not move and the cost doubles, so the gate passes.

**What it costs.** `benchmarks/thresholds` says a whole run of
`scripts/gates.sh` "measures this ten times over, once in the control copy and
once inside every proof". Read from the runner, that is no longer so: a proof
runs only the gate it is about. Normalize's benchmark runs twice, once in the
tree and once in the control. In the benchmark's own proof corpus's comes first
and fails, and the gate stops there. So the proposed workload adds nothing to a
run under the change, 1.1 s for the 1.1 s of today. On main's code it would add
about 56 s.

### The gate

**Neither the `benchmark` gate nor its proof of catch needs to change.** The
gate reads its stages off the directories under `benchmarks/` and runs each
one's `bench` target, whatever it builds. The proof reads `bytes` and `passes`
from a baseline, which keeps both.

One thing found there, which this record does not change. The proof slows the
first benched stage by name, and since `benchmarks/corpus/` that is `corpus`
and not `normalize`, as `sessions/2026-12-17-decider-7.md` foresaw. So no gate
shows that normalize's benchmark goes red. The comment above `normalize` in
`crates/normalize/src/lib.rs`, that the proof slows that function, is out of
date, and so is the sentence in `benchmarks/thresholds` quoted above.

### What it would make of the corpus

**An inference. No run over the corpus has timed any of it.**

- **What the time goes as now.** Gathering goes as the facts, and is a small
  part. The rest goes as the filings answering each period, summed over the
  periods the facts carry, times the rules asked. Over the thirteen filers it
  is 25 to 48 microseconds for each such pair of a filing and a period. The
  corpus's count of those pairs is not known.
- **So two rates stand in for it,** over the invented filers. For each fact, 1.0
  to 2.2 microseconds: 74 to 159 s over 71,802,661 facts. For each fact at each
  admitted period, 5.3 to 15.4 nanoseconds: 63 to 181 s over 11,735,964,199.
- **Normalize over the corpus: about 60 to 180 s.** By the same filers main's
  code would take 10,700 to 19,000 s, and by the accepted record's rates 9,037
  to 19,130 s.
- **The 12,929 s would come to about 530 to 4,100 s.** The low end is 60 s with
  the least the accepted record gives analyze and the small parts, 399 s and
  65 s. The high end supposes normalize took only 9,037 s of the 12,929, so
  that 3,892 s was something else and stays.

**Counts that would narrow it,** each the decider's to take with no request:

1. For each filer, the filings and, summed over its periods, how many filings
   carry a fact on a listed form at that period. From the kept documents. It is
   what the time goes as.
2. For each filer, how many facts each filing holds: the middle and the most.
   From the kept documents. It says whether the invented filers are like real
   ones.
3. The seconds in normalize by size of filer, which the pass tool now prints,
   from the half-hour try. It would settle how much of the 12,929 s was
   normalize.

None is waited for.

### The tier, part by part

- **The change inside the crate: Routine.** The review's two conditions hold in
  the trial: every golden's `expected` and the hand-over unchanged.
- **The four tests: Routine.** They add and take nothing away.
- **The benchmark's workload and baseline, and the three sentences superseded:
  Structural,** the tier of the two records they stand in. This alone sets the
  record's tier.
- **Is a gate weakened? No.** No multiple moves and no check is dropped. The
  new baseline refuses what the old one lets through. Its counts are larger
  because its filer is larger. One thing the old workload ran and the new does
  not: a filer with a kind assigned. The goldens run five.
- **Protected paths: none.** `benchmarks/`, `crates/normalize/` and
  `docs/adr/README.md` are not on the list.
- **Constitutional: nothing. The owner's alone: nothing.**

### For the owner

**What this is.** When a rule is corrected, the tool works every company's
history out again from the filings it kept. On your last pass that working-out
took about 3 hours 40 minutes, not counting the download.

**Why it is slow.** For every question about a company, such as "what was
revenue in this quarter?", the tool sorts all of that company's figures into
their filings again. It asks thousands of questions per company. The answer to
the sorting never changes. This record proposes to sort once and keep it.

**What to expect.** The step was tried on real and made-up companies. A
middle-sized one took about two seconds, and in the trial about three
hundredths of one. A run over the kept filings, saving included, would then
take somewhere between a quarter of an hour and an hour and a quarter. The
range is wide because nobody has yet timed what else is in those hours. This
is worked out, not timed.

**Do the answers change?** They must not. The old way and the new were compared
on more than 400,000 companies, six real and the rest made up to hold awkward
cases, and every answer was the same.

**Questions for you: none.** Nothing here needs a choice of yours. When to
start a run stays yours, as it is now. Waiting for this change before the next
full run would save most of that run's time.

### For the decider

1. **May the benchmark run an invented filer, and its baseline be recorded
   again because the stage got cheaper?** Recommended: yes. Otherwise the gate
   lets the old slowness return.
2. **Is a comparison made outside the repository, with its counts in the pull
   request, enough beside the four tests?** Recommended: yes. The alternative
   that puts it in a gate run is the second above.
3. **Take counts 1 and 2 above?** Recommended: yes, before task 2 merges, by
   one reading of the kept documents. They decide only how the workload is
   judged, and hold nothing up.
4. **Who corrects the two sentences out of date, and does normalize's benchmark
   want a proof of its own?** Recommended: the comment in `lib.rs` by whichever
   task next owns that file, and the rest left. A proof for each benched stage
   would write `scripts/gates.sh`, so it would be its own exclusive task from
   its own checkout, with the owner's `human-approved` label.

### The implementing tasks, in order

None is queued here.

1. **The four tests, on main's code.**
   - **Owns:** `crates/normalize/tests/history.rs`.
   - **Exclusive:** no. **Protected:** none.
2. **The facts gathered once, and the benchmark.** After task 1.
   - **Owns:** `crates/normalize/src/filings.rs`, `standing.rs`, `periods.rs`
     and `history.rs`, all under `crates/normalize/src/`;
     `crates/normalize/tests/bench.rs`; `benchmarks/normalize/`;
     `docs/adr/README.md`, a row for each sentence superseded above, three.
   - **Exclusive:** no. **Protected:** none.
   - It edits no test but the benchmark, and makes the comparison again. The
     pull request states its counts, and the benchmark's numbers under the old
     code and the new over the new workload. Any answer that differs from
     main's ends the task as an escalation.

The two are apart so that the tests are seen green on the old code by a gate
run before the code moves.

**Against M7-08.** It shares no file with either task, and as its file describes it
moves no count of the baseline. But it is exclusive, so none can be in flight
with it. Either order costs the other nothing but the wait. Neither depends on
the other.

**Against task 2 of
`what-a-reader-is-told-where-a-filers-own-tags-disagree.md`.** It owns
`crates/normalize/` whole and "any benchmark baseline that moves".
Recommended: both tasks here go first, and that task depends on task 2.

- **These first:** that task is written over the new code. It changes what a
  value carries, in `settling.rs` and the crossing, which these leave alone. It
  records the baseline once more, which it owns. And the run it is made for is
  then the fast one.
- **That one first:** the change is fitted again to its code, and this record's
  trial and comparison are made again over the new contract. Its run takes the
  hours it takes today. It is also exclusive and waits on M7-08 and the owner's
  label, so these would wait behind both.

## Alternatives

- **Main as it is.** No risk to any answer. It leaves a correction costing
  hours, and grows with every year of filings. Rejected.
- **Gather once, and hand each attempt the whole filing.** Tried. 43 to 82 ms
  at the middle size and 68 to 137 ms at the upper ones: 33 to 63 times faster
  than main, and 2.5 to 3.2 times slower than the trial there. Its merit is
  that it rests on no argument about which facts an attempt reads. Over the
  corpus the narrowing saves minutes, not hours. It is proposed all the same:
  the argument is one match in `answering::falls_at`, and the comparison and
  tests 3 and 4 watch it. If the decider would not lean on it, this is the way
  to accept: the benchmark's counts are the same and its cost 2,084 to 2,098,
  and nothing else in the record's Decision changes.
- **Beside the proposal, keep what Rule 1 answered and do not ask it again.**
  Tried. It is sound only at a period no filing's period of report ends on,
  since Rule 1 asks through fewer entries than the run. It saved at most 6%,
  and at middle 1 nothing. Rejected: another way for an answer to be wrong,
  for nothing.
- **Spell the registry's version once.** Not tried. Naming rules is about a
  third of what is left at middle 1, 9 ms a filer. It would change
  `settling.rs`, which the tags record's task 2 will change. Left.
- **Several filers at once.** Not tried. It is `pass`'s and not normalize's:
  `pass` works one filer after another and writes the store and the ledger in
  that order. It would be another record's, if anyone's. After this change
  normalize would no longer be the reason for it.

## Consequences

**Easier.** A corrected rule costs minutes of normalize and not hours. The
crate's own tests run faster too: `tests/history.rs` took 0.4 s and not 8.3, in
the build the `tests` gate uses.

**Harder.** The facts of a filer now stand in a shape of their own, and a later
rule that reads a fact of another period, as the cover-page entry does, must
say so where the attempt is handed its facts. Otherwise it would read nothing
there, and quietly.

**Expensive to reverse.** Nothing. No answer, contract or stored value moves.

## Enforcement

No anchor is changed. Anchor 2 holds: no edge is added.

- **`fixtures`:** the five goldens, byte for byte, with their claims.
- **`tests`:** the crate's tests and `vfi-corpus`'s, and the four above.
- **`benchmark`:** the counts and the cost over the new workload.
- **`deps`:** normalize still depends on the contracts alone.
- **`secrets` and `egress`:** they read the crate's source. Run over the trial
  with `deps`, all three pass. `purity`, `ambient` and `literals` read analyze
  and not this crate.

**What no gate sees:**

- that the invented workload is like a real filer, its filings above all;
- that the new code and the old ever agreed, beyond what the goldens and the
  tests read;
- a slowing under ten times that allocates nothing, the loss of the narrowing
  among them;
- that normalize's benchmark can go red at all, as "The gate" says;
- how long a run over the corpus takes.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach. It supersedes three sentences
  of two Structural records, each named, and changes a benchmark's workload
  and baseline. No anchor, contract, schema, registry file, rule, gate,
  multiple or protected path moves. The record puts no question to the
  owner. The review is merged by the decider on the owner's word of
  2026-12-28 that the decider merge its reviews of Routine and Structural
  records, and the owner is told it in plain words.
- **Checked:**
  - **The cause, in the code.** `filings::answering` puts every fact of the
    filer under its accession in a new map at each call, and
    `standing::standing` calls it at each asking. Nothing in that map
    depends on the concept or the period.
  - **The argument the narrowing rests on, in the code.** A filing's facts
    reach an answer through `answering::ask` alone, which reads them through
    `falls_at` alone, and under `Admits::OnlyThePeriodAskedFor` every arm of
    `falls_at` that takes a fact asks that its period equal the period
    asked. The argument holds today.
  - **The gate, in the runner.** The `benchmark` gate reads its stages off
    the directories under `benchmarks/`. The proof of catch slows whichever
    benched stage comes first, and that is `corpus`.
  - **Every quoted passage** is in the file the record names.
  - **Counts 1 and 2, taken from the kept company facts documents** of the
    second pass, by a script outside the repository that wrote nothing
    there. A filing is an accession, a period is a start and an end as
    written, and the listed forms are the four of `registry/filings.toml`
    with their amendments. 5,031 documents hold facts: 71,831,071 facts in
    245,142 filings, 220,251 of them on a listed form, over 957,450 periods
    the facts carry. **The pairs of a period and a filing that carries a
    fact on a listed form at it are 2,746,090.**

    | In one filer | A quarter under | Half under | Three quarters under | 90% under | 99% under |
    | :--- | ---: | ---: | ---: | ---: | ---: |
    | Filings | 24 | 53 | 65 | 69 | 76 |
    | Periods the facts carry | 102 | 212 | 271 | 300 | 373 |
    | Pairs | 286 | 611 | 779 | 884 | 1,119 |
    | Facts in its middle filing | 210 | 284 | 355 | 427 | 605 |
    | Facts in its largest filing | 323 | 495 | 647 | 786 | 1,083 |

    | Facts in the filer | Filers | Pairs | Filings, the middle filer |
    | :--- | ---: | ---: | ---: |
    | under 5,000 | 1,107 | 177,070 | 12 |
    | 5,000 to 10,000 | 1,009 | 398,747 | 29 |
    | 10,000 to 20,000 | 1,405 | 951,271 | 62 |
    | 20,000 to 30,000 | 1,143 | 908,662 | 66 |
    | 30,000 to 40,000 | 321 | 271,150 | 68 |
    | 40,000 and above | 46 | 39,190 | 71.5 |

  - **Is the workload like a real filer of its size? In its filings, yes.**
    The 275 filers of 11,500 to 13,500 facts have, at the middle, 56
    filings, 224 facts in the middle filing and 397 in the largest. The
    workload has 60, 221 and 285. Its largest filing is smaller than a real
    one's. Those filers carry 233 periods at the middle; the workload's 152
    are the periods admitted, a smaller thing, and the two are not compared.
  - **What the count makes of the inference.** At the record's 25 to 48
    microseconds for each pair, the change as proposed comes to 69 to 132 s
    of normalize over the corpus, inside the record's 60 to 180 s. As
    accepted below, at the 2.5 to 3.2 times the record measured for the
    whole filing handed over, it comes to about 170 to 420 s. Both are
    inferences. No run has timed either.
- **Verdict and why:** Accepted, without the narrowing. A filer's facts are
  gathered once, by filing and by period, and every asking reads what was
  gathered; an attempt is handed the filing's facts on listed forms, whole,
  as it is today. This is the record's second alternative, which it offers
  as the way to accept. The gathering is 87% to 90% of the time, depends on
  nothing asked, and doing it once changes no fact any step reads.
  - **Why not the narrowing.** It is sound today, as checked above. But it
    makes a second place that must know which facts an entry may read, away
    from `falls_at`, and the record says what follows: a later rule that
    reads a fact of another period "would read nothing there, and quietly".
    That is the failure this stage is written to make impossible. Against
    it stand two to five minutes of a run over the corpus, by the count
    above, where hours are already saved. If a timed run shows normalize is
    still a large part, the narrowing may come back as its own record, with
    the choice of facts made beside `falls_at`.
  - **The four tests stand as proposed,** first and on main's code. Tests 3
    and 4 hold things the gathering itself could get wrong, with or without
    the narrowing.
  - **Conditions on task 2.**
    1. Its pull request gives the benchmark's three numbers over the new
       workload for the code before it and the code after, and the code
       before fails the new baseline. No gate shows that normalize's
       benchmark can go red, so this is shown once, here.
    2. It makes the comparison again, outside the repository, and gives the
       counts. Any answer that differs from main's ends the task as an
       escalation.
    3. Before it merges, the decider compares what the code before and the
       code after return for every kept company facts document of the
       second pass: outside the repository, reading only, storing nothing,
       sending nothing. Only the count of filers compared and of filers
       differing is entered. This answers what the record lists as not
       built: a real filer beyond the six, a filer above 27,899 facts, and a
       value set by a `difference`.
  - **The decider's four questions.**
    1. The benchmark may run an invented filer built by the harness, and
       its baseline is recorded again. Read narrowly: a baseline is recorded
       again for a cheaper stage only where an accepted record names it and
       the code before is shown to fail the new one. Loosening a multiple is
       still moving the gate.
    2. A comparison outside the repository, beside the four tests, is
       enough to merge on with condition 3 added. Main's old code is not
       kept in the tree.
    3. Counts 1 and 2 are taken, above. Count 3 waits on the owner's try.
    4. The comment in `crates/normalize/src/lib.rs` is corrected by the
       next task that owns that file, which is the tags record's task 2.
       The sentence in `benchmarks/thresholds` is left until a task owns
       that file. A proof of catch for each benched stage is not queued: it
       would write `scripts/gates.sh` for a thing condition 1 shows once.
  - **The order.** Tasks 1 and 2 go before task 2 of
    `what-a-reader-is-told-where-a-filers-own-tags-disagree.md`, which
    depends on task 2 here. Neither depends on M7-08.
- **What would have changed it:** a filer whose answers differed in the
  worker's comparison; filings in the corpus so unlike the workload's that
  its numbers would guard nothing, which the counts do not show; a change
  that needed `answering.rs`, the registry or a contract to move. For the
  narrowing: a saving of a large part of a run and not of minutes.
- **Not checked:** the worker's measurements and its comparison were made
  outside the repository and are not repeated; the trial's code and the four
  tests are not committed and were not read. The estimate for the whole
  filing handed over rests on the record's one measurement of it. How many
  of the corpus's periods are admitted in each filer was not counted again.
- **For the planner:** tasks 1 and 2 may be queued, as the record lists
  them, task 2 after task 1 and with the verdict and conditions above. Task
  2 builds the record's second alternative: no attempt is handed fewer facts
  than today. The benchmark's cost under it was measured at 2,084 to 2,098.
