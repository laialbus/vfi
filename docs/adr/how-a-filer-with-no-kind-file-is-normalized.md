# A filer with no file under `registry/filers/` gets the periods at which any concept resolves through the attempt, and no kind; kinds stay hand-written for the first pass, and a kind read from a filer's facts or from EDGAR's classification is left to a later record

- **Status:** Accepted
- **Authority:** Structural, with three questions set apart for the owner (see
  "For the owner"), the first of which undoes half of an owner's ruling
- **Proposed:** 2026-12-18, by `M6-29`
- **Decided:** 2026-12-18, by the decider, and the three questions by the
  owner (see "Decision review")
- **Touches:** which periods Rule 1 admits for a filer whose kind is not
  established, in `crates/normalize/src/periods.rs`. No contract, schema, gate,
  edge, registry field, setting, constant, method version or protected path
  moves, and no fixture `expected` or benchmark baseline. Nothing is
  implemented.

  **Superseded:**
  - The owner's ruling on the 2026-09-18 M4-36 stop (PR #209), its second half,
    in the message of commit `90df9b9`: "The same ruling confirms that a filer
    with no kind established has no periods." With it, the sentence that
    commit wrote into `tasks/M4-36.md`: "The filer with no kind has no periods
    by the same ruling, whatever `applicability::ask` lets such a filer
    proceed on elsewhere in the crate: no concept is one its kind admits, so
    nothing can make a period its." `docs/adr/README.md` lists only the
    ruling's first half. Its first half, "A `Value` a silence reading supplied
    makes no period exist", stands.
  - In part, `canonical-concepts-open-questions.md`'s "A short kind set is a
    loss of precision and never a wrong answer", and the same claim in the
    comment above `[kind_set]` in `contracts/canonical-concepts/v3.toml`,
    "which costs precision and never produces a wrong answer". Both hold as
    the code stands only because a filer with no kind has no row. Under this
    record a filer of another shape with no kind can hold a `Value` at a
    concept its kind would exclude (see "What the run showed"). The
    contract's bytes do not change.

  **Made to hold, not superseded:** every sentence listed under "What the
  accepted records say of a filer with no kind" as "made to hold".

  **Left as they stand:** `tag-concept-registry.md`'s "At v1 that half is
  assertion-only. A filer has the kind its file gives it; a filer with no file
  has none." and its refusal to decide derivation; the vocabulary's "there is
  no default kind" and "established before any concept is looked up and never
  re-derived per filing"; the 2026-09-29 owner's ruling that "CIK 0001715819
  needs no kind".

## Context

The owner's ruling, in `sessions/2026-12-18-decider-2.md`: "M6 is not done
until a pass over the whole corpus has run". What that run is expected to
show: "how many operating filers state no total for liabilities, how long a
pass takes, and what a ranking of real filers lists apart and why."

M6-27 found that a pass today keeps rows only for filers `registry/filers/`
assigns a kind. There are five files. Its record,
`what-runs-a-pass-over-the-whole-corpus.md` (Proposed), says of the gap: "That
is a record of its own and not this one's." This is that record. Nothing here
rests on that record's acceptance.

### Where today's answer comes from

**Rule 1 says nothing of a filer with no kind.** `period-alignment.md`: "Of
those, a period is the filer's when at least one concept its kind admits
resolves to a `Value` at it, through entries that answer the period asked
for." The record was written when no filer had a kind.

**The reading that such a filer has no period is a ruling.** M4-36 as first
queued already asked for it: "Hand-written cases cover a filer with no kind
established, … each of which is out of the set". Its worker stopped on another
question and added: "The task's reading is workable, but the ruling should
confirm it, since it departs from how the rest of the crate treats `None`."
The owner confirmed it, taken "as the worker and the decider recommend", in
the message of commit `90df9b9` (#209): "The same ruling confirms that a filer
with no kind established has no periods." Only fixture filers existed then.
The row for #209 in `docs/adr/README.md` lists only the silence half.

**The code is that ruling.** `periods::admitted` in
`crates/normalize/src/periods.rs` returns no period where the kind is `None`.
The header of `crates/normalize/src/history.rs`: "a filer it holds none for is
run with none — which Rule 1 admits no period for." Two tests pin it:
`a_filer_with_no_kind_has_no_periods` in `crates/normalize/tests/periods.rs`,
and `a_filer_the_registry_holds_no_kind_for_is_run_with_none_and_has_no_period`
in `crates/normalize/tests/history.rs`. The corpus tests lean on it too: the
registry `crates/corpus/tests/support/mod.rs` builds gives every invented filer
but `THIRD` a kind, "without which normalize finds no period", and
`unheld_with_no_period_is_written_held_with_no_rows` in
`crates/corpus/tests/no_row.rs` relies on that.

So today's answer is ruled, not a defect, and undoing it is the owner's.

### What the accepted records say of a filer with no kind

Each speaks of such a filer as having states or figures. As the code stands,
each holds at one concept asked at one period, since `applicability::ask`
lets a filer with no kind proceed on every concept. None holds at the
boundary, since normalize hands over no period for that filer, so no concept
of it is ever resolved in a history.

| Sentence | Record | As the code stands | This decision |
| :--- | :--- | :--- | :--- |
| "a filer whose kind has not been established resolves every concept through the attempt, to Value or Unknown, and never to a correct absence nobody established" | `contracts/canonical-concepts/v3.toml`, the property "no kind, no NotApplicable" | at one concept only | made to hold |
| "No kind, no `NotApplicable`. … A filer whose kind has not been established resolves every concept through the attempt, to `Value` or `Unknown`, and never to a correct absence nobody established." | `canonical-concepts.md` | at one concept only | made to hold |
| "a filer whose shape fits no kind is assigned none, resolves every concept through the attempt, and reaches `Unknown`" | `canonical-concepts-open-questions.md` | at one concept only | made to hold, save for the six concepts below |
| "A short kind set is a loss of precision and never a wrong answer" | the same | vacuously | superseded in part |
| "which costs precision and never produces a wrong answer" (a comment) | `contracts/canonical-concepts/v3.toml` | vacuously | superseded in part |
| "an unassigned filer resolves everything through the attempt, which is safe and imprecise" | `canonical-concepts-open-questions.md` | at one concept only | made to hold |
| "What an unassigned filer gets is already fixed by the vocabulary and not reopened here" | `tag-concept-registry.md` | at one concept only | made to hold |
| "a filer with no kind resolves it `Unknown`" (of `revenue`) | the same | at one concept only | made to hold |
| "until a filer has one its `revenue` is `Unknown` and every metric consuming revenue is absent" | the same | the metrics are absent, for no period rather than for `Unknown` | made to hold |
| "on the three merged filers with no kind no rule is eligible and `revenue` is `Unknown` at every admitted period" | `what-normalize-emits.md` | those filers now have kinds; with the kind withheld there is no admitted period | made to hold: with the kind withheld it re-derives, CIK 0001778784's year 2023 five filings attempted and no candidate. The README's row for #243 stands for that filer under `bank`. |
| "a filer with no kind resolves through the attempt to `Value` or `Unknown` by design" | the owner's ruling, `sessions/2026-09-29-lead.md` | at one concept only | made to hold |
| "A filer with no kind resolves every concept through the attempt, so a concept not found is `Unknown` and gives `input_unknown`, never `input_not_applicable`." | `altman-z-score.md` | vacuously: no period, no metric | made to hold |
| "A filer with no kind resolves every concept through the attempt. So where a bank's `current_assets` is not found, it gives `input_unknown`, never `input_not_applicable`." | `piotroski-signals-and-score.md` | vacuously | made to hold |
| "A filer with no kind resolves every concept through the attempt. So where a bank's `current_liabilities` is not found, it gives `input_unknown`, never `input_not_applicable`." | `capital-employed-invested-capital-and-nopat.md` | vacuously | made to hold |
| "A filer with no kind resolves its current assets through the attempt, and is listed apart under `input_unknown` where that fails." | `which-criteria-the-default-composite-weighs.md` | no: such a filer is listed apart with no year read | made to hold |

The planner's list is confirmed, and two are added: the `v3.toml` comment,
and the owner's 2026-09-29 ruling, which came ten days after #209 and reads
the other way at the boundary. `what-runs-a-pass-over-the-whole-corpus.md`
says the opposite of several of these ("Rule 1 admits no period for a filer
with none"), but it is Proposed, so nothing of it is superseded.

## Decision

### What a filer with no kind gets

**Periods, and no kind.** Rule 1 reads "a concept its kind admits", for a
filer whose kind is not established, as every concept: no clause excludes
anything where there is no kind to exclude. So such a filer's periods are the
periods its facts carry at which at least one concept resolves to a `Value`,
through entries that answer the period asked for.
Everything else in Rule 1 and in #209's first half stands: a silence zero
makes no period, nor does the cover-page entry. At each admitted period every
concept resolves through the attempt to `Value` or `Unknown`, as the
vocabulary's property already says. Nothing is ever `NotApplicable` for it.

In code this is one change: `periods::admitted` no longer returns early on
`None`, and asks `applicability::ask` and `standing::standing` with the kind as
given. No other module changes. `applicability` already answers `Proceeds`
for every concept with no kind, and `standing` already runs the attempt.

**No kind is given.** Kinds stay what `tag-concept-registry.md` made them: "A
filer has the kind its file gives it; a filer with no file has none."

### Which ways, for the first pass and for later

| Way | First pass | Later |
| :--- | :--- | :--- |
| 1. A filer with no kind is given periods | **Proposed here** | stands |
| 2. A kind read from a filer's own facts | no | a record of its own after the first pass, for `operating` and `bank` only, if the first pass's counts ask for it |
| 3. A kind read from EDGAR's classification of the filer | no | not proposed. The source is missing (below) |
| 4. More filer files written by hand | as it stands: the ordinary per-filer work the registry record allows, with no new record | the only way an insurer, a REIT or an investment company gets its kind until the repository holds a fixture of each |

The ways are not exclusive. A file always wins over anything a later rule
would read. Way 1 is what any other way leaves behind: whatever establishes
kinds leaves some filer unassigned, and this record says what that filer gets.

### Why the first way, and why alone

- **It keeps the mistakes visible.** Every `revenue` entry is kind-scoped, so a
  filer with no kind never has a revenue read under a meaning that is not its
  own. It has an `Unknown`, and every metric consuming revenue is absent with
  that reason. A kind read wrongly from facts reads a revenue that looks right.
  Bank 0002033615 tags `RevenueFromContractWithCustomerExcludingAssessedTax` at
  24 facts, and its file reads that element as "a part of
  NoninterestIncome, not a top line". Read as `operating`, that part would
  be its revenue.
- **The default ranking needs no kind.** Its three metrics read net income,
  total assets, total liabilities, current assets and current liabilities.
  Every entry for those five concepts is unscoped. So a filer with no kind
  that tags them is ranked exactly as it would be under `operating`, and the
  run below shows it.
- **It touches no protected path.** Ways 2 and 3 each need a gate or a contract
  changed (below).
- **It is the reading the vocabulary already publishes.** "no kind, no
  NotApplicable" describes a filer with no kind that has rows.

### What it costs, and what holds it

**Six concepts apply to `operating` alone, or to `operating` and `reit`:**
`gross_profit`, `operating_income`, `current_assets`, `inventory`,
`short_term_investments` and `current_liabilities`. A filer of another shape
with a kind has `NotApplicable` there. With no kind it runs the attempt. It
gets `Unknown` where it tags none of the elements, and a `Value` where it tags
one. For `short_term_investments`, whose silence reading is `zero`, it gets a
`Value` of zero where no filing answering an instant reaches the concept.

**What a ranking tells a person about a real bank, insurer, REIT or fund with
no kind.** The default ranking lists it apart where its current assets or
current liabilities fail, under `input_unknown`. That is the reason a mapping
that failed also carries, so the person cannot tell "a bank" from "could not
be read". The screen the ranking record offers, "`current_ratio` absent under
`input_not_applicable`", finds only filers with a file. Nothing in a ranking
can say that a filer has no kind. `what-analyze-takes-and-returns.md`: "The
kind does not cross. At v2 only a `NotApplicable` carries one."

**What keeps such a filer that does tag current assets and current
liabilities from being scored among operating companies: nothing but its own
tags.** The vocabulary's clauses describe a bank, an insurer and a REIT as
presenting an unclassified balance sheet, and an investment company a
statement of assets and liabilities. The two banks here tag neither element in
any filing (0 of 25 filings, 0 of 8). The repository holds no fact of an
insurer, a REIT or an investment company, so how such a filer tags is not
known here. Where one does tag both, it is scored among operating companies,
and the default composite record's accepted "lists every other kind apart"
then holds only for filers with a file. How often this happens is a count a
real pass can give (below).

**The registry's scope.** Of the 79 entries under `registry/concepts/`, 67
carry no kind scope, across 27 of the 28 concepts. The 12 that carry one are
`revenue`'s. A filer with no kind is read through the 67. Of them, 54 sit under
concepts every kind admits, so a filer of any kind already reads them as a
filer with no kind does, and this record adds no exposure there. The other 13
sit under the six concepts above (`gross_profit` 5, `short_term_investments`
4, and one each for the other four). These are what a filer of another shape
reads with no kind and would never reach under its own. The registry record
asks for a scope "where the tag's meaning *under that concept* depends on the
kind". For a bank, the two bank fixtures' hand-derived claims check the
entries under the concepts a bank admits. For an insurer, a REIT or a fund, nothing
checks it. What holds it is the registry record's method: each list "was
therefore written against the concept's own meaning clause in the published
vocabulary and against nothing else".

### A row under one reading of Rule 1, and a row under another

`period-alignment.md`: "nothing on the value says which revision of these
three rules produced it", and "the moment there is a second revision that
changes a number, a method version on the `Value` is a `canonical-concepts`
version bump and a decision".

**This changes which periods a filer with no kind has, from none to some.** It
changes no `Value` of any filer with a kind. The only branch is on `None`, and
the run below gives the five filers with a file the same periods and the same
ranking under both readings. No filer with no kind had a `Value` to change. So
no figure that was stored reads otherwise, and this record takes no method
version and no vocabulary bump.

**What tells the two apart: nothing on a row.** A filer with no kind held with
no rows looks the same whether it was written under today's reading or found
no period under this one. `period-alignment.md` names the gap already: "the
*set of periods* is a per-filer artefact of that version and is stored nowhere
with a version on it."

**A resume and the likeness.** The corpus record refuses a resume under other
settings, another method version or another registry. A change to normalize's
code moves none of these. A resume across this change would leave the filers
written before it with no rows, and those written after it with rows. A new
pass heals the store. The likeness finds each such filer's history `Unlike`
(no rows against some) and rewrites it.

**Deciding before a first real pass costs nothing.** No store of real filers
exists. Deciding after one costs a whole new pass to rewrite nearly every
filer, at the corpus record's cost: at least 53 min 19 s of requests to
EDGAR, and the computing beside them. So task 1 lands
before the owner's first run, and the person does not carry a run across an
update of the repository. `what-runs-a-pass-over-the-whole-corpus.md` already
asks that of the person, though its check does not see a code change.

### The ruling's three expectations, and the pass's length

| Way | How long a pass takes | What a ranking of real filers lists apart, and why | How many operating filers state no total for liabilities |
| :--- | :--- | :--- | :--- |
| As it stands | yes | nearly every filer, with no year read, because it has no kind | over the at most three filers whose file says `operating` |
| 1 | yes | each filer with its own reason: out of date, a figure absent and why. A financial filer with no kind is under `input_unknown`. | over filers the default ranking could score: those with a file saying `operating`, and those with no kind whose current ratio has a figure at the year read. "Operating" means "presents current subtotals" there, not a kind. |
| 2 | yes | as 1, with derived banks under `input_not_applicable` | over derived `operating` filers, a kind no gate checks |
| 3 | not available: nothing crosses | — | — |
| 4 | yes | as it stands, with a handful more | over a handful more |

**Length.** Requests do not change under any way. As the code stands, a filer
with no kind is normalized and analyzed over nothing. Under the first way
every admitted filer is normalized and analyzed in full. That is what the
corpus record timed over the golden filers, all of which have a kind: "about
181 ms a filer, 7,997 filers take about 24 min: a floor", and "at least about
53 min and up to about 77 min" before download time. So the first way brings a
pass's computing back to that estimate, and no further. Normalizing a filer
with no kind asks the six concepts a bank would skip, and the run did not time
it.

**The store.** As the code stands, the store holds rows for five filers at
most. Under the first way it holds them for every admitted filer with a
period. No accepted record estimates the store's size on disk (the corpus
record: "Store's read and write are unmeasured"). The nearest measure is the
decider's, over the ranking benchmark's invented corpus of 7,997 filers and
twelve years: "One ranking of five criteria over 7,997 filers and twelve years
takes about four and a half seconds and asks the allocator for 2.4 GB." A
ranking over a real store comes back toward that.

**Nothing this record decides waits on a count.** The later record for the
second way does wait on counts. A real pass can give them:

- how many held filers with no kind hold rows;
- how many of those the default ranking scores;
- how many it lists apart with `current_ratio` `input_unknown`, the
  population in which a financial filer with no kind would show.

### Of a kind read from a filer's own facts (way 2)

**The rule, in full, as it would have to be read from what the repository
holds.** A filer is:

- `operating` where at least one of its filings tags `us-gaap:AssetsCurrent`
  and `us-gaap:LiabilitiesCurrent` at one instant, and none tags
  `us-gaap:Deposits`;
- `bank` where at least one filing tags `us-gaap:Deposits` at an instant, and
  none tags that pair;
- assigned none otherwise: where its facts fit both clauses or neither.

It reads all of a filer's facts at each pass, so it is per filer, not per
filing. It assigns no `insurer`, `reit` or `investment_company`: the
repository holds no fact of any of them, so no clause for those kinds can be
checked. A filer of one of those kinds gets whatever its tags make it, which
cannot be known here: `operating` if it tags the pair, `bank` if it tags
`Deposits`, and otherwise none, so the first way.

**Over the six filers** (counted from the six company-facts documents under
`fixtures/fetch/*/data.sec.gov/api/xbrl/companyfacts/`):

| CIK | File | Filings tagging the pair at one instant | Facts of `Deposits` at an instant (distinct instants) | The rule gives |
| :--- | :--- | ---: | ---: | :--- |
| 0002003750 | `operating` | 10 of 10 | 0 | `operating` |
| 0001859199 | `operating` | 14 of 14 | 0 | `operating` |
| 0002011954 | `operating` | 4 of 4 | 0 | `operating` |
| 0001778784 | `bank` | 0 of 25 | 50 (26) | `bank` |
| 0002033615 | `bank` | 0 of 8 | 16 (9) | `bank` |
| 0001715819 | none | 20 of 20 | 0 | `operating` |

It gives the five the kind their file gives. The sixth gets `operating`. Its
facts carry `AssetsCurrent`, `LiabilitiesCurrent`, `GrossProfit`,
`CostOfRevenue`, `OperatingIncomeLoss` and `InventoryNet`, and nothing here was
read further. Under a throwaway file saying `operating`, it keeps the same 60
periods, and `revenue` turns from `Unknown` to a `Value` at 34 of its 35
durations.

**What the rule does not read.** Each clause is wider than its tags. The
operating clause asks for "a non-financial filer" and an income statement
"running revenue to cost of revenue to operating expenses to operating
income". No tag says "non-financial". 0002011954 tags neither `GrossProfit`
nor `CostOfRevenue`, and its file reads its cost of revenue from another
element. The bank clause asks for net interest income and "an unclassified
balance sheet ordered by liquidity", and both bank files say of the order:
"which the facts do not carry". Interest tags alone would not separate the
kinds either: 0001859199, `operating` by its file, tags
`InterestIncomeExpenseNet` at four facts. So the rule reads one half of each
clause, and a filer that fits that half and not the other gets a kind it does
not have.

**What "Normalization is data, not code" asks of it.**

- **Where it lives.** As data under `registry/`, naming the elements whose
  presence is the evidence. It is not a branch in normalize. That is a new
  kind of file beside the four forms: the registry record says "adding a fifth
  form is an ADR". The `registry` gate checks that each file "carries only the
  declared fields and the four forms", and refuses a file under `registry/`
  that is not a concept file or a filer file. The gate is in
  `scripts/gates.sh`, a protected path.
- **How it is versioned.** By the registry's digest, which already covers
  every byte under `registry/`.
- **What a resolved state records.** Today, nothing says how a kind was
  established. The kind does not cross on a history, and only a
  `NotApplicable` carries one. To record "read by this rule under this
  version", and not "asserted by a file", the history must carry it. That is a
  `canonical-concepts` version under `contracts/`, a protected path.
- **What it supersedes.** `tag-concept-registry.md`'s "At v1 that half is
  assertion-only", and the decision that record withheld: whether a kind may be
  derived "is a judgement about accounting shape rather than about tags, and
  this record does not decide it."

**What a wrong kind does, and what would catch it.** The registry record: "a
wrong kind is a wrong `revenue` reading and a wrong set of `NotApplicable`s,
and no gate can see it." A bank read as `operating` has a component of its
non-interest income as its revenue, as above. An operating filer read as
`bank` has its current ratio, gross profit and operating income
`NotApplicable`, and drops out of the default ranking as if it were a bank.
Only a golden fixture of a filer of that kind, with claims derived by hand,
would catch either. A hand-written file overrides it. A cross-check against
EDGAR's classification would flag a disagreement but would not settle it
(way 3).

**What a later filing does.** A filer whose newest filing first tags the pair,
or `Deposits`, moves to another kind or to none at the next pass, at every
period at once. Every `NotApplicable` and its revenue reading change. The
likeness finds the history `Unlike` and rewrites it. The vocabulary reads this
as an event: "a concept not applicable in one period and a value in the next
means the kind changed". It is kept, since the kind is never re-derived per
filing, but nothing marks the event either.

**Why not for the first pass.** It changes a protected gate and a protected
contract. It supersedes an accepted record's refusal. Its rule is checkable for
two kinds only. Its benefit over the first way is the revenue reading of
operating filers and the right absence reason for banks. Neither moves the
default ranking. Its risk is a revenue that looks right and is not. The first
pass's counts above say whether the benefit is worth a record.

### Of a kind read from what EDGAR publishes (way 3)

**What crosses today: nothing.** `fetch-normalize-contract.md` left the
classification out: "No rule that reads a SIC code exists. Carried now it is a
field with no consumer; wanted later it is a version bump with one." Carrying
it is a new version of the fetch → normalize contract, under `contracts/`.

**What the repository holds of it** is the `sic`, `sicDescription`,
`entityType` and `ownerOrg` fields of the submissions documents under
`fixtures/fetch/`. The planner's reading is confirmed:

- 0001859199 carries `sic` 6500, "Real Estate", and `ownerOrg` "05 Real Estate
  & Construction", and its file reads it `operating` from its facts.
- The two banks carry 6036 and 6035, savings institutions, and `ownerOrg` "02
  Finance".
- `entityType` is "operating" for all six, the banks included, so it is not
  the vocabulary's kind.

An industry code names what a company does, not how it presents its
statements. The open-questions record refused "a kind added because an
industry exists", and 0001859199 is the case in point.

**The source is missing.** A table from codes to kinds needs a published
statement, for each SIC code, of the accounting shape a filer under it
presents. The repository holds none. The worker opened none, `sec.gov` is not
among the hosts a run reaches, and no table is written here. As
`sources-a-task-can-read.md` requires, this record names that source as what
is missing and proposes nothing that rests on it.

### What the run showed

**How every figure here was got.** A throwaway crate under `$TMPDIR`, outside
the repository, on this branch's crates at `803e453` by path, deleted after.
Nothing of it is committed. In its copy of the tree, `periods::admitted` took
the first way when an environment variable was set, and today's way when it
was not. Each of the six filers' facts was read from
`fixtures/fetch/<case>/expected`, as normalize's golden harness reads them.
Each filer was run through `history::history` twice: under the committed
registry, and under a copy with `registry/filers/` emptied ("kind withheld").
Then each history went through `analyze` with no price under
`Settings::preset()`, into a `LocalStore` in a temporary directory, and
through `rank_stored` with `default_composite()` as of 2026-12-18 (the day of
the run), 2025-06-30 and 2024-06-30. The tag counts above come from the
company-facts documents themselves. One more registry copy gave 0001715819 a
throwaway file saying `operating`. Figures are rounded to four places.

**Periods.** Under today's reading, every filer with its kind withheld has 0
periods, and 0001715819 has 0 either way. Under the first way:

| CIK | File | Periods under the file | Periods, kind withheld | States that differ, kind → withheld, at the same periods |
| :--- | :--- | :--- | :--- | :--- |
| 0002003750 | `operating` | 32 (19 durations, 13 instants) | the same 32 | `revenue` `Value` → `Unknown` at 17 durations |
| 0001859199 | `operating` | 43 (28, 15) | the same 43 | `revenue`, at 27 durations |
| 0002011954 | `operating` | 21 (12, 9) | the same 21 | `revenue`, at 12 durations |
| 0001778784 | `bank` | 83 (50, 33) | the same 83 | `revenue`, at 50 durations; `current_assets`, `current_liabilities`, `gross_profit`, `inventory` and `operating_income` `NotApplicable` → `Unknown` at all 83; `short_term_investments` `NotApplicable` → a read `Value` at 26 instants, a silence zero at 7 instants, `Unknown` at 50 durations |
| 0002033615 | `bank` | 32 (18, 14) | the same 32 | `revenue`, at 18 durations; the same five `NotApplicable` → `Unknown` at all 32; `short_term_investments` `NotApplicable` → a silence zero at all 14 instants, `Unknown` at 18 durations |
| 0001715819 | none | 0 today; 60 (35, 25) under the first way | the same 60 | — |

No concept but those listed differs. No `Value` of a filer with a file
changed. With the kind withheld, no filer has a `revenue` `Value` at any
period. At CIK 0001778784's year 2023, `revenue` is `Unknown` with five filings
attempted and no candidate, as `what-normalize-emits.md` counted it.

**Every `Value` that stands with no kind where the kind gives
`NotApplicable`.** All are `short_term_investments`, at the two banks:

- **0001778784:** 26 read under `us-gaap:ShortTermInvestments`, at each of
  the 26 instants from 2018-12-31 to 2025-09-30 the filer tags it
  (198,132,000 at 2023-12-31, the figure `what-normalize-emits.md` named), and
  a zero by silence at the other 7 instants.
- **0002033615:** a zero by silence at each of its 14 instants.

**So a bank with no kind is given a `Value` of zero at `short_term_investments`**
wherever no filing answering an instant reaches the concept: at all 14
instants of one bank, and 7 of 33 of the other. The other bank's 26 read
figures are the larger difference.

**Which metrics read it.** Four, through net debt:
`return_on_invested_capital`, `discounted_cash_flow_value_per_share`, and
`enterprise_value_to_ebit` and `enterprise_value_to_ebitda` through
enterprise value. The last two need a price.
`crates/analyze/src/metrics/enterprise_value.rs`: "Inside net debt a
`NotApplicable` `short_term_investments` contributes nothing".
So a silence zero gives the same figure as the bank's kind would give. A read
figure lowers net debt where the kind would have added nothing. In this run no
figure read any of it. Both banks' `return_on_invested_capital` is absent for
`operating_income` `Unknown`, where it was `input_not_applicable`.
`discounted_cash_flow_value_per_share` is absent for debt or cash `Unknown`,
or not a year. The two multiples are absent for no price. With a price, and
the debts and cash resolved, the read figures would move those three. No
default ranking reads any of the four.

**The default ranking.** The five filers with a file get the same places and
scores under both readings, and the same as the default composite record's
tables, taken as of 2026-12-17 and 2025-06-30.

- **As of 2026-12-18.** Scored: 0001859199 and 0002003750, tied first at 0.5.
  Listed apart:
  - 0002011954, out of date;
  - 0001778784, out of date, and its current ratio absent;
  - 0002033615, its current ratio absent;
  - 0001715819: today "no year" with nothing read; under the first way out of
    date, its latest year ending 2023-12-31.
- **As of 2025-06-30.** Scored: 0002003750 at 0.875, 0001859199 at 0.375,
  0002011954 at 0.25. Listed apart: the two banks, each for its current ratio,
  and 0001715819 as above.
- **As of 2024-06-30.** Under the first way, 0001715819 is the only filer
  with all three figures in date: return on assets −2.5135, liabilities to
  assets 4.8387, current ratio 0.1338. With no second company to compare
  with, it is `Only`, unscored. Today it is listed apart with no year. Listed
  apart in both: 0002003750 and 0002011954, return on assets `input_unknown`;
  0001859199, out of date and return on assets `no_period`; the two banks,
  each for its current ratio, and 0002033615 also for return on assets
  `input_unknown`.

**What changes with the kind withheld from all six:** only the banks' reason.
Their current ratio is absent under `input_not_applicable` under their file,
and under `input_unknown` with the kind withheld. Every place and score is the
same. So with no kind, a bank stays out of the default list here, under the
reason a failed mapping carries.

**Five filers and one without a file are a check that the rule runs, not a
measure of the corpus.**

### In plain words

**What a "kind" is.** Companies lay out their accounts in different shapes. An
ordinary company (a shop, a factory, a software firm) splits what it owns and
owes into "due within a year" and "later". It reports sales, then the cost of
what it sold, then its running costs. A bank does not split its balance sheet
that way. Most of what it owes is its customers' deposits, and its income is
mostly interest. Insurers, property trusts (REITs) and investment funds have
shapes of their own too. The tool calls each shape a kind. The kind tells it
two things: which figures make sense for the company at all (a bank has no
"current assets"), and what "revenue" means for it.

**Today the tool knows the kind of five companies,** because someone read each
one's accounts and wrote a file. For every other company it works out no
figures at all. So a first full run would keep figures for five companies out
of about 8,000, and the list would leave out almost everyone "for no year".

**What this record proposes.** Let the tool work out figures for a company
whose kind it does not know. It reads every figure it can find. It never says
"does not apply", because it does not know the shape. And it leaves "revenue"
blank, because what revenue means depends on the kind. The default list needs
no revenue. It reads profit, what a company owns, what it owes, and what is
due within a year. So ordinary companies get ranked whether or not anyone has
written a file for them.

**What a first run keeps, under each choice.**

- **As things are:** figures for at most five companies.
- **This record:** figures for every company the run reaches whose filings
  carry something the tool reads. Ordinary companies that are up to date are
  ranked.
- **Guessing the kind from the company's own figures:** the same companies,
  with revenue too. But a wrong guess gives a wrong revenue that looks right.
  The guess could only be checked for ordinary companies and banks.
- **Using the industry code the SEC publishes:** the tool has no list that says
  which code means which shape. One test company is coded "Real Estate" and is
  an ordinary company.
- **Writing more files by hand:** a handful more. Each takes a careful read of
  one company's accounts.

**What the list then tells you about a bank the tool has no kind for.** It is
left out, with the reason "its current assets could not be read". That is the
same reason a company gets when the tool failed to read its figures. So the
list will not tell you "this is a bank". A bank with a file is left out as
"does not apply". If some bank, insurer, property trust or fund does report
figures "due within a year", it could be ranked among ordinary companies, and
nothing but its own reports stops that. The first run will count how many
companies with no kind are ranked, so you can see how big that is.

**One more small thing.** For a bank with no kind, the tool may record its
"short-term investments" as zero, or as the figure the bank reports, where a
bank with a file has "does not apply". No figure on the default list reads it.

### For the owner

The first question is yours because it undoes half of a ruling you made. The
other two are yours as judgements about your ruling and about requests only a
person sends. Nothing else here needs your authority: no anchor, gate,
contract, schema or protected path moves.

1. **Should the tool work out figures for a company whose kind it does not
   know?** In September you ruled that it should not (#209). You made that
   ruling on the worker's and the decider's recommendation, when only test
   companies existed. It kept the rule that decides which dates a company
   has from counting anything for a shape nobody had established. Today it
   means a full run keeps figures for five companies out of about 8,000. If
   you say yes, a bank or insurer the tool has no kind for is left out of the
   default list as "could not be read" rather than as "does not apply". In
   the rare case one reports "due within a year" figures, it could be ranked
   among ordinary companies. *Recommendation: yes.* It is the only way a
   first run ranks real companies. Its mistakes mostly show as blanks with a
   reason, not as wrong numbers. It also makes true what several accepted
   records already say about such a company.
2. **In your count of "operating companies that state no total for
   liabilities", may "operating" mean "reports current assets and current
   liabilities", for companies without a file?** *Recommendation: yes, for the
   first run, with the meaning printed beside the count.* It is exactly the
   group the default list can rank. A truer "operating" needs a kind for every
   company, which no way here gives for a first run.
3. **Should someone record the accounts of an insurer, a property trust and an
   investment fund from the SEC before the tool ever guesses kinds?** Only you
   can send those requests. *Recommendation: not before the first run; yes
   before any record lets the tool assign kinds from figures.* Without them, a
   rule for those three shapes can be checked against nothing.

### The tier: Structural

- **Rule 1 for a filer with no kind: Routine as code, the owner's as a ruling.**
  It is one early return in normalize's own ruleset, inside its crate, with
  no contract, field or gate. But it undoes the second half of #209, so it
  waits on question 1.
- **Superseding the "never a wrong answer" claim in part: Structural.** The
  claim stands in an accepted record, and as a comment in the published
  vocabulary. No byte of the contract changes. The README row records it.
- **Ways 2 and 3 are not proposed.** A later record for either is Structural
  at least, and touches protected paths: `scripts/gates.sh` and
  `contracts/canonical-concepts/` for way 2, `contracts/fetch-normalize/` for
  way 3. A protected path needs a person's review, so each is the owner's
to merge. A request to EDGAR for a fixture
  of an insurer, a REIT or a fund is the owner's (question 3).
- **Not Constitutional.** "Normalization is data, not code" holds: no tag,
  concept or filer is named in the change, the mapping stays the registry's,
  and the alignment ruleset stays the code `period-alignment.md` placed under
  the anchor's sentence that keeps it "a separate ruleset". "One source of
  truth per value" holds: a kind comes from one place, a filer's file. No
  anchor, gate, tier, protected path or scope moves.

### The implementing tasks, in order

0. **The owner** answers the three questions. Task 1 waits on question 1.
   Question 2 decides only what a pass tool prints beside its count. Question
   3 decides nothing a task here builds.
1. **A filer with no kind has the periods any concept resolves at.**
   - **Owns:**
     - `crates/normalize/src/periods.rs`: `admitted` asks every concept for a
       filer with no kind; the function's and the module's documentation;
     - `crates/normalize/src/history.rs`: the header's sentence on a filer
       with no kind;
     - `crates/normalize/tests/periods.rs` and
       `crates/normalize/tests/history.rs`: the two tests that pin today's
       answer, and the new cases below;
     - `crates/corpus/tests/support/mod.rs`: the registry it builds, and a
       filer whose facts carry no element any rule reads;
     - `crates/corpus/tests/no_row.rs` and `crates/corpus/tests/resume.rs`;
     - `docs/adr/README.md`: three rows. First, #209's second half, which it
       does not list today: "A filer with no kind established has no
       periods." Second, that half superseded by this record. Third, the
       "never a wrong answer" claim in `canonical-concepts-open-questions.md`
       and the `v3.toml` comment, superseded in part by this record.
   - **Exclusive:** no. The planner orders it before any task that owns these
     files. **Protected:** none.
   - **Lands before the owner's first pass over the corpus.**
   - **Moves nothing else:** no fixture `expected` and no benchmark baseline.
     The five normalize fixtures and normalize's benchmark are filers with a
     file, the corpus and store benchmarks write invented hand-overs, and the
     fetch fixture of 0001715819 is fetch's. If any moves, the task stops.
   - **Tests:**
     - 0002003750's facts under a copy of the registry without its file: the
       same 32 periods the record counts under `operating`, `revenue`
       `Unknown` at every duration;
     - with no kind, a period only a silence reading supplies and a period
       only the cover-page entry reaches are still not the filer's;
     - the invented filer the registry holds no kind for, with `Assets` alone,
       has one period;
     - bank 0002033615's facts under a copy of the registry without its file:
       the same 32 periods; `revenue` `Unknown` at every duration;
       `current_assets`, `current_liabilities`, `gross_profit`, `inventory`
       and `operating_income` `Unknown` at every period;
       `short_term_investments` a silence zero at each of its 14 instants; no
       `NotApplicable` anywhere;
     - in corpus, "held with no rows" taken by a filer whose facts no rule
       reads, in place of a filer with no kind; and a filer with no kind
       written with rows.

`what-runs-a-pass-over-the-whole-corpus.md` is Proposed. If it is accepted,
its task 2's test "an invented filer with no kind is counted as held with no
rows" no longer holds after task 1. Its count of "operating" filers could then
range as question 2 says. That is for its planner, and nothing here waits on
it.

## Alternatives

- **Leave it as it stands.** A pass keeps rows for at most five filers, and
  two of the ruling's three expectations go unanswered. Rejected: the owner
  ruled that M6 waits on a pass that shows a ranking of real filers.
- **The second way alone, or with the first.** Rejected for the first pass,
  above. It needs a protected gate and a protected contract. It is checkable
  for two kinds. Its error is a revenue that looks right, and it changes no
  place in the default ranking.
- **The third way.** Rejected: nothing crosses, the source that would map a
  code to an accounting shape is missing, and a code names an industry. One
  filer here is coded "Real Estate" and is `operating`.
- **The fourth way at scale.** Each file here is a reading over many
  elements, its file 30 to 190 lines long. About 8,000 such readings is not
  a first pass. It stays the ordinary way to assign a kind one filer at a
  time.
- **A default kind of `operating`.** Rejected by the vocabulary: "there is no
  default kind". The open-questions record: "a default would produce exactly
  the four wrong clauses this check just found for REITs". It would also read
  every bank's revenue under the operating meaning.
- **The first way, with the six operating-only concepts' 13 entries scoped to
  `operating`.** A filer of another shape with no kind would then never read a
  current subtotal or a short-term investment through a tag. Rejected: an
  operating filer with no kind would lose its current ratio and drop out of
  the default ranking, which takes back what the first way gives. And the
  `short_term_investments` silence zero would stand anyway, since "nothing
  matched" goes to the silence reading.
- **Marking a filer with no kind in the ranking.** The ranking reads only
  what analyze hands store, and "The kind does not cross". Carrying it is a
  `canonical-concepts` version, a protected path, for a mark a pass tool can
  print from `Registry::kind_of` instead. Not proposed here.

## Consequences

**Easier:**

- A first pass keeps rows for every admitted filer whose facts resolve a
  concept, and ranks real operating companies with no file written for them.
- The accepted sentences listed above about a filer with no kind hold at
  the boundary, not only at one concept.
- The default ranking needs no kind, so its first real answer does not wait on
  a decision about kinds.

**Harder:**

- Every filer with no kind has `revenue` `Unknown`, so every metric consuming
  revenue is absent for it. Until it has a kind, that is most of the corpus.
- A bank, insurer, REIT or fund with no kind is listed apart under
  `input_unknown`, indistinguishable in a ranking from a failed mapping. One
  that tags both current subtotals is scored among operating companies.
- A filer of another shape with no kind can hold a `Value` at one of six
  concepts its kind would exclude, `short_term_investments` most of all. In
  four metrics a read figure moves net debt.
- A pass computes as much as the corpus record estimated, where today it
  computes far less, and the store and its ranking grow with it.
- A resume carried across this change mixes rows of both readings, and
  nothing on a row tells them apart.

**Expensive to reverse:** after a real pass has stored rows for filers with
no kind, taking them back is a new pass that writes each of them with no rows.
Before one, nothing.

## Enforcement

This applies "Normalization is data, not code" and "One source of truth per
value", and edits no anchor.

- **`tests`** runs task 1's cases: an operating filer's facts and a bank's
  facts with their files withheld with its file withheld, the silence and
  cover-page cases with no kind, and the corpus cases. They pin that a filer
  with no kind has rows, that it never holds a `NotApplicable`, and that its
  `revenue` is `Unknown`.
- **`fixtures`** reads nothing new. The golden fixtures are filers with a
  file, and their `expected` must not move. The gate holds that the first way
  leaves filers with a kind as they were.
- **`registry`** is untouched, and still refuses anything under `registry/`
  that is not a concept file or a filer file. That is what would stop way 2
  from arriving as data without its record.
- **`contracts`** holds the vocabulary's bytes, the superseded comment
  included.
- **What no gate sees:**
  - whether a filer with no kind is of another shape. Nothing can tell, and
    the ranking cannot show it;
  - that a financial filer with no kind is scored among operating companies.
    Only a count from a real pass shows how often;
  - that an unscoped entry means the same for an insurer, a REIT or a fund as
    for an operating filer. No fixture of those kinds exists;
  - which reading of Rule 1 a stored row was written under;
  - a resume carried across a change to normalize's code.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach for all but the first question,
  which is the owner's because it undoes the second half of a ruling of
  theirs. No anchor, gate, edge, contract, schema, registry field or
  protected path moves, and the vocabulary's bytes stay as they are. The
  three questions under "For the owner" were put to the owner in plain words,
  each with what it costs, and the owner answered each:
  - A filer whose kind is not established has figures worked out for it, and
    the second half of the ruling of #209 is undone: accepted. The owner was
    told that revenue stays blank for such a filer, that a bank with no kind
    is listed apart as not read rather than as not applicable, and that a
    filer of another shape that reports both current subtotals can be scored
    among operating companies.
  - In the count of operating filers that state no total for liabilities,
    "operating" may mean "reports current assets and current liabilities" for
    a filer with no file, for the first run, with that meaning printed beside
    the count: accepted.
  - No fixture of an insurer, a REIT or an investment company is asked of
    EDGAR now. One of each is recorded before any record lets a kind be read
    from a filer's figures: accepted.
- **Checked:**
  - On a copy of the proposing commit, with the early return on no kind taken
    out of `periods::admitted` and the kind handed on as given: each of the
    six real filers has, with its kind withheld, exactly the periods it has
    under its kind, in the counts the record gives (32, 43, 21, 83, 32), and
    CIK 0001715819 has 60 where it has none today.
  - Under that change the golden fixtures hold, 16 of 16, so no filer with a
    kind moves. Four tests fail and no other in normalize or corpus: the two
    that pin today's answer in normalize, and the two in
    `crates/corpus/tests/no_row.rs` that lean on it. All four are in files
    task 1 owns.
  - `registry/concepts/` holds 79 entries, and the 12 with a kind scope are
    `revenue`'s. `applicability::ask` proceeds on every concept where the
    kind is `None`.
  - The tag counts over the six company-facts documents. One differs: for
    CIK 0001715819 the decider counts 21 filings across every namespace, 20
    tagging the pair, where the record has 20 of 20. The rule those counts
    illustrate is not proposed.
  - The message of `90df9b9`, Rule 1's sentence, and the owner's ruling of
    2026-09-29, each word for word.
  - "Normalization is data, not code": the change names no tag, concept or
    filer, and the mapping stays the registry's.
  - Not run again: the histories with `registry/filers/` emptied, the
    concept states that differ, and `analyze` and the default ranking over
    the six. Those figures are the proposer's.
- **Verdict and why:** Accepted. The ruling it undoes was made for a question
  about fixture filers, and read against the corpus it leaves a pass with
  five filers. Of the ways through, this is the one whose mistakes show.
  Where it cannot read a figure it says so with a reason, and it reads no
  revenue at all for a filer whose shape nobody established, which is where a
  guessed kind would have put a figure that looks right. It moves no filer
  that has a kind, which the fixtures hold. It makes a dozen accepted
  sentences true that were true only of a filer that had no rows. What it
  gives up is stated and countable: a bank with no kind reads as not read,
  and a first pass will say how many filers of another shape are scored
  among operating companies.
- **What would have changed it:**
  - Any golden fixture moving under the change. A filer with a kind would
    then be read otherwise, and the record's "no method version and no
    vocabulary bump" would not stand.
  - A `Value` of revenue reaching a filer with no kind through an unscoped
    entry. The first way's safety rests on every `revenue` entry carrying a
    kind scope.
  - A fixture of a bank, an insurer, a REIT or a fund that tags both current
    subtotals. The record would then have to say what keeps it out of the
    default ranking before a pass, not after one.
- **Left open, for the tasks and for later:**
  - M6-31 is queued to count "operating" by the registry's kind and to hold
    that a filer with no kind is held with no rows. The owner's second answer
    and task 1 change both. The planner orders the two and says which owns
    the test.
  - A first pass's counts of filers with no kind that are scored, and of
    those listed apart with `current_ratio` `input_unknown`, are what a later
    record on reading a kind from a filer's figures waits on.
