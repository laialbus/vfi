# Only a filer's annual, quarterly and transition reports and their amendments answer a period; a fact carried under any other form sets no value, and Rule 3 stands as accepted over what is left

- **Status:** Accepted
- **Authority:** Structural, with four questions set apart for the owner (see
  "For the owner"), and one protected path, `scripts/gates.sh`, that a person
  reviews when the implementing task opens it
- **Proposed:** 2026-12-24, by `M6-35`
- **Decided:** 2026-12-24, by the decider, and the four questions by the
  owner (see "Decision review")
- **Touches:** which facts make a filing answer a period (Rule 2 of the
  accepted `period-alignment.md`), and what `registry/` may hold. No contract
  version, no storage schema, no anchor, no setting, no method version and no
  fixture `expected` moves. The registry gains one file and the `registry`
  gate one check over it. Nothing is implemented.

  **Superseded:**
  - `period-alignment.md`, Rule 2: "A filing answers a period when it carries
    at least one fact whose own period is exactly that period." Restated whole
    below.
  - `which-filing-sets-the-value.md`, in part: "`form` is read once, to break
    a tie on `filed`." Rule 3 still reads it once. The ruleset now reads it
    twice: once here, and once for that tie.
  - `fetch-normalize-contract.md`, in part, as a description of the document
    it retrieves: "They are **reported** in the filer's own periodic filings —
    the XBRL exhibit of each 10-K and 10-Q." With it, the same claim in the
    comment above `[retrieval]` in `contracts/fetch-normalize/v2.toml`: "The
    document is EDGAR's collation of the XBRL exhibits of the filer's own
    periodic filings". The contract's bytes do not change. What the sentence
    says of where a filer's statements are reported stands, and the list below
    rests on it.
  - `tag-concept-registry.md`, in part, by addition: the layout, "one file per
    concept at `registry/concepts/<concept>.toml` and one file per filer at
    `registry/filers/<cik>.toml`"; "The registry is asked one question, per
    filer and per concept"; and the gate's "every file parses, and carries only
    the declared fields and the four forms". The registry gains one file at its
    root, is asked one more question, whether a form is listed, and the gate
    checks the file.

  **Left as they stand:** every other sentence listed under "What the accepted
  records say, and what this does to each".

## Context

### What the owner's pass showed

These counts are the decider's, from `sessions/2026-12-24-decider-2.md` and
from the request M6-35 was planned on. The worker derived none of them and has
no access to the store they came from. The owner ran the pass on 2026-12-24
with `crates/corpus/src/bin/pass.rs` at main `4123226`, preset settings and a
new store. The decider read the journal and a private copy of the store.

Among the 3,190 filers the default ranking scored, at the year the ranking
read:

- 2,703 hold both `net_income` and `pretax_income`; 487 hold no
  `pretax_income` to compare.
- For 1,256 of the 2,703, `net_income` was read from another filing than
  `pretax_income`, one filed later.
- For 35 of those, `net_income` is above zero while `pretax_income` less
  `income_tax_expense` is below zero and of like size, within a factor of two.
  In most the two are equal in size to the unit. In some `net_income` is the
  same figure rounded to thousands. 8 of the 35 are among the first 100 places
  of the default ranking.
- In one further filer `net_income`, read from a later filing, is about 1,000
  times what the rest of its statements allow. That filer is at a loss, and
  the default ranking scored it.
- In each of the 36 the figure was read from `us-gaap:NetIncomeLoss` in a
  filing filed some months after the annual report, and the same later filing
  set `net_income` for the two years before as well.

Rule 3 of `which-filing-sets-the-value.md` chose each of them, as written:
"The value that stands is the one produced by the attempt in the filing with
the greatest `filed`."

**The form of those later filings is known for three and for no other.** The
decider's entry: "The owner opened the filing index of three of the 35 and
reported the form: DEF 14A", and "Three of three is what is known; the other 33
were not looked at." Nothing is known of the form behind the rest of the
1,256. The kept hand-over cannot say: `contracts/canonical-concepts/v3.toml`
gives a read `Value` "the filing it was reported in", an accession, and
neither that file nor `contracts/analyze-store/v5.toml` carries a `form` or a
`filed`.

One more thing is not known, and the rule below turns on it. The three forms
were read off EDGAR's filing index. A rule in normalize reads the `form` the
company facts document publishes on each fact, which `fetch-normalize` v2
carries as `form`, "that filing's form type". Nothing in the repository shows
that the two agree for those filings. Question 2 asks the owner to look.

### What the repository shows of forms

Re-derived in this run from the committed fixtures, with a script over the
JSON under `fixtures/fetch/` and nothing else. The planner's counts are
confirmed, with additions.

- **Every fact in the seven company facts documents has the form 10-K, 10-Q,
  10-KT, 10-K/A or 10-Q/A.** Two of the seven are one filer, CIK 0002003750,
  so they cover six filers. Within each document every accession carries one
  form and one `filed`.
- **The submissions documents beside them name filings of other forms that
  EDGAR marks `isXBRL` 1, and no fact in any facts document names one of their
  accessions.** Filed before the last fact of the same filer's facts document:
  - CIK 0001778784, last fact filed 2025-11-07: a DEF 14A filed 2025-04-15, a
    PRE 14A filed 2025-04-03, an S-1 and an S-1/A, a 425, 64 8-K and one 8-K/A;
  - CIK 0002033615, last fact filed 2026-08-11: DEF 14A filed 2025-08-14 and
    2026-04-23, an S-8, and 8 8-K;
  - CIK 0001859199, last fact filed 2026-08-14: an S-1, an S-8, two S-11/A,
    90 8-K and one 8-K/A;
  - CIK 0002011954, last fact filed 2025-11-12: an S-1 and 15 8-K. Its one DEF
    14A was filed 2025-11-13, the day after, so it shows nothing either way;
  - CIK 0002003750: 6 8-K; CIK 0001715819: 14 8-K and one 8-K/A.

  The planner named the DEF 14A, PRE 14A, S-1, S-8 and S-11/A filings. The 8-K,
  8-K/A and 425 filings, and CIK 0002011954's S-1, are added here.
- **What that shows, and what it does not.** It shows that, for these six
  filers, the documents as retrieved carry no fact of any of those filings. It
  does not show why, nor that another filer's document carries none. And the
  run shows a document that does: each of the 36 figures came out of a company
  facts document stamped with the accession of a filing filed after the annual
  report, three of them DEF 14A by the filing index. Nothing in the repository
  shows which forms the company facts document carries facts from.
- **The submissions documents publish a report date for every DEF 14A and PRE
  14A they mark `isXBRL` 1.** `reportDate` is 2025-05-15 for both of CIK
  0001778784's; 2025-09-18 and 2025-12-31 for CIK 0002033615's, filed
  2025-08-14 and 2026-04-23; and 2024-12-31 for CIK 0002011954's. The DEF 14A
  of CIK 0002033615 filed 2026-04-23 publishes the same `reportDate`,
  2025-12-31, as that filer's 10-K filed 2026-03-16. The fourth way below turns
  on it.
- **No test puts a fact of another form through normalize.** Every `form`
  literal in a test or a test's facts under `crates/` is 10-K, 10-Q, 10-K/A,
  10-Q/A or 10-KT, except the 20-F, 40-F and 8-K of fetch's gate and the corpus
  pass's foreign filer, which reach no normalize.

This record states nothing of what a filing of any form holds, or how it is
tagged. The repository holds no source on either and the worker opened none.

## Decision

### The rule

**A fact whose `form` is not on the registry's list of answering forms is no
part of any filing's answer. A filing answers a period when it carries at least
one fact on a listed form whose own period is exactly that period.** That is
Rule 2, restated whole. Resolution then runs, as before, "once per period, per
concept, per answering filing, over that filing's facts and no other's".

**The list names three forms: 10-K, 10-Q and 10-KT.** A form that is a listed
form with `/A` appended is listed too.

**Rule 3 stands as `which-filing-sets-the-value.md` states it, over the
filings that answer.** The greatest `filed` wins; `form` breaks a tie on
`filed` by the `/A` clause; silence displaces nothing; an amendment is a
filing. Among the listed forms nothing is preferred: a 10-Q filed later still
beats the 10-K, and a 10-K/A still beats what it amends, because it was filed
later.

It is for every concept, not for `net_income` alone. Why is argued below.

The rule is read per fact, not per accession, so a document that stamped one
accession with two forms would need no new stop. No fixture holds such an
accession.

### Why this list, and where its source is

**The source is an accepted record's own words, and the fixtures.**
`fetch-normalize-contract.md` says where a filer's facts are reported: "in the
filer's own periodic filings — the XBRL exhibit of each 10-K and 10-Q". That
names 10-K and 10-Q. The 10-KT is the form `which-filing-sets-the-value.md`
tables as answering the transition period 2023-05-01 to 2023-12-31 of CIK
0001859199 ("the 10-KT filed 2024-03-12"), and the fixture
`a-filer-that-changed-its-fiscal-year` carries 350 facts on it. The amendments
come from the accepted clause "An amendment is a filing": its facts carry
"their own `form` ending in `/A`". The fixtures carry facts on all five forms
and on no other.

**What the list does not name, and why.** 10-QT, and any other form, has no
source in the repository: no record names it and no fixture carries a fact on
it. A source on what forms a filer's own reports are filed under is missing,
and this record names none. A form enters the list by a registry edit, with
its source written beside it, and the edit is itself the record of the change.

**The list is an allow list, not a deny list.** A deny list would have to name
the forms that are wrong to read, and the repository knows of one, DEF 14A, by
three looks at a filing index. An allow list needs to know only which forms are
right to read, and the accepted records already say. So the rule cures every
one of the 36 whose figure the facts document stamps with any form not on the
list, whether DEF 14A or another, and fails only where it stamps one of the
five.

**What it costs, said once.** If a listed filer files under a form the list
lacks, say a 10-QT, that filing answers nothing. Where it restated a figure an
earlier listed filing stated, the earlier figure stands, and that is a wrong
answer that looks right. Where it alone states a period, the period has no
value and shows as absent. Task 3 makes every pass print how many filings of
each form the list turned away, so a form the list lacks shows up in the first
pass after the change, as a count.

### Where the list lives, and how it is versioned

**In one file, `registry/filings.toml`, defined once.** Each listed form is one
entry: the form as the facts document spells it, and its source as above. The
`/A` rule is not written there. It is the accepted amendment clause, and the
constant that already spells it, `AMENDS` in `crates/normalize/src/standing.rs`,
is the one place both rules read it from.

**Versioned by the registry's digest, which every value already carries.** The
registry's version is "the digest of every file under `registry/`"
(`who-runs-the-corpus-pass-and-writes-to-store.md`). Every read `Value` carries
"the rule as the pair of registry version and rule id", and a silence value
"the registry version under which no filing answering the period reached the
concept" (`canonical-concepts` v3). So a value written under the list names
bytes that contain it, and one written before names bytes that do not.

**What a resolved `Value` records of it: nothing new.** The accession it
already names is the filing it was read out of, and that filing's form is in
the facts, recomputed rather than remembered, as both accepted records answer
for the losing attempts. No field is added to `canonical-concepts`.

**Why the registry and not a constant in code.** Anchor 5 and "Normalization
is data, not code" both admit either: the list is a value with a source, and
it names no filer, tag or concept. The registry wins on two things only it
gives. First, a stored row then says which rule wrote it, by the version it
already carries (see "Rows before and after"). Second, a resume across the
change is refused, because the corpus pass refuses a resume under another
registry and does not see a code change. The cost is a change to what a
registry file may hold, and to the `registry` gate in `scripts/gates.sh`, a
protected path.

**What the registry may then hold.** Today: one file per concept under
`registry/concepts/`, one per filer under `registry/filers/`. After: those, and
`registry/filings.toml`, whose declared fields are the list's entries, each a
form and a source. The gate checks that the file parses, carries only those
fields, names each form once, names no form ending in `/A`, and gives every
form a source. The registry loader refuses a registry without the file, so no
build reads a registry and silently admits every form. A file under
`registry/` in neither half is today "left alone" by both the loader and the
gate (`crates/normalize/src/registry/tree.rs`); this one is read.

### Which parts hold whatever the form, and which wait on a count

**No session entry on main gives a count by form** beyond the three. So:

**Hold whatever the form is:**

- the rule, and that Rule 3 is unchanged over the filings that answer;
- that no committed fixture, golden `expected` or test moves (shown below);
- that the restatement and the transition period resolve as the accepted
  record tables them;
- that any of the 36 whose figure the facts document stamps with an unlisted
  form is cured;
- the cost: the change reaches stored results only through another whole pass.

**Wait on a count:**

- **How many of the 36 it cures.** All of them, unless the facts document
  stamps some of those figures with 10-K, 10-Q, 10-KT or an amendment of one.
  The three DEF 14A by the filing index are cured if the facts document gives
  the same form. That is question 2.
- **How many of the 1,256 change.** Exactly those whose `net_income` was set by
  a fact on an unlisted form. The rest were set by a later listed filing, and
  stand, which is Rule 3 doing what it is for.

The count that would settle both is: **of the 36 filers, and of the 1,256, how
many had `net_income` set by a filing of each form, as the facts document
stamps it.** It is a count and may enter the repository. Only the owner asks
EDGAR for anything, so it is the owner's to take. The record does not wait
for it.

If the count shows a listed form set some of the 36, nothing here cures those,
and this record proposes no rule that would. A rule that could tell one listed
filing's `NetIncomeLoss` from another's would have to read the figures, which
the fifth way below shows is refused.

### `net_income` alone, or every concept

**Every concept.** The defect the run shows is the filing, not the element:
`us-gaap:NetIncomeLoss` is the element `registry/concepts/net_income.toml`
reads as a stand-in, and the golden fixtures pin values it reads out of the
filer's own reports, such as CIK 0001859199's year to 2022-04-30, out of its
10-KT. A rule naming a
concept
would also be the first concept named in the reconciliation ruleset, which
`period-alignment.md` keeps to "three rules with no filer, tag, concept or
number in any of them".

**Which other entries the same later filing could reach, as far as the
repository shows: it does not show.** The run compared one concept, and the
repository holds no fact of such a filing. Any entry under
`registry/concepts/` whose element such a filing tags at a period the filer
has would be reached. The 28 concept files name 78 elements, and the worker
has no source on which of them such a filing carries.

**What a first pass after the change would have to count to know.** For every
concept, at the year the ranking reads, how many filers' values differ from the
store before the change. That comes from comparing the decider's private copy
of today's store with the next. It is the decider's comparison, as the counts
above were, and only counts enter the repository. Under this rule a value can
move only where a fact on an unlisted form took part: it set the value, made the
period, or, by reaching a concept, held back a silence zero. So that comparison
counts what the list did, all forms together, less whatever changed because a
filer filed something new between the passes.

### Rows before and after

`period-alignment.md`: "nothing on the value says which revision of these
three rules produced it", and "the moment there is a second revision that
changes a number, a method version on the `Value` is a `canonical-concepts`
version bump and a decision".

**This is a revision that changes a number, and the decision is: no method
version and no vocabulary bump.** The revision's content is the list, and the
list is registry bytes. So the registry version every value already carries
tells a value written under it from one written before. The sentence stands:
it says what a method version would cost, and this record does not take one.

**What a pass after the change makes of a store written before it,** by the
likeness and the write test of `who-runs-the-corpus-pass-and-writes-to-store.md`:

- The registry's digest changes, so every history is unequal to the stored one
  ("any registry edit, even a comment, makes every history unequal"). The write
  test is `Equal`, so **every filer the pass reaches is written again**, naming
  the new registry, whether or not its figures moved.
- A resume of a pass started before the change is refused, because the
  registry differs. The owner starts a new pass.
- **A filer the pass does not reach keeps its old rows**, each value naming the
  old registry version, with `written` naming the old run. That is every filer
  whose facts were not retrieved, whose step went unjudged, that stopped on an
  unreadable `filed`, that store refused, or that a stopped pass never reached.
  The pass's own `stored` verdict says why each stands. A pass into a new store
  leaves no old rows at all.

**A gap no check closes.** A build of today's code ignores
`registry/filings.toml`, as it ignores any file in neither half. So a binary
built before the change, run over a registry after it, writes values under the
old rule naming the new version. The pass binary and the registry come from
one checkout, so this needs someone to build one commit and point it at
another. Nothing sees it.

### What the change costs, from the run's times

The change adds no request to EDGAR and no step to a pass. The rule is one
comparison per fact in normalize, beside the work normalize already does.

**It reaches the stored results only through another whole pass, which is the
owner's to start.** The owner's data folder holds the journal and the store,
and no document a pass downloaded. So no figure can be recomputed in place.
The last pass took 27,413 s, about 7 h 37 min, from its first verdict to its
last, a pause of 516 s between the owner's short try and its resume included:
3,584 s at the metadata step, 3,051 s at history, and 20,773 s at facts with
`stored`. Of 7,935 filers seeded, 5,078 were admitted at the gate, 5,035 at
facts, and 5,035 were written. A pass after the change writes every filer it
reaches again, by the write test above, so about 5,000 writes, as the last pass
made into its new store.

Whether a pass keeps what it downloads is M6-36's record to propose. Nothing
here rests on it.

### What stands under the proposal, over invented facts

*Every filer, CIK, accession, date and figure in this section is invented.*
The rule reads `form`, so the later filing needs one. **This record chose DEF
14A,** because it is the form of the three the owner looked at. Of the forms
the run met, that count supports only this: three of three, by the filing
index, and no other looked at.

The filers are CIK 9999999901 (A), 9999999902 (B) and 9999999903 (C), and
each accession is the filer's CIK followed by the suffix given. None has a
file under `registry/filers/`. Each one's 10-K, accession `-26-000010`, filed
2026-03-02, report period end 2025-12-31, states for each of 2023, 2024 and
2025 (each a calendar year) `NetIncomeLoss`, `IncomeLossFromContinuingOperationsBeforeIncomeTaxesExtraordinaryItemsNoncontrollingInterest`
and `IncomeTaxExpenseBenefit`. Pretax income is −690,000, −880,000 and
−1,180,000, and tax 10,000, 20,000 and 20,000. Its DEF 14A, accession
`-26-000020`, filed 2026-04-20, report period end 2026-06-10, states
`NetIncomeLoss` for the same three years. Every figure is in `USD`.

**A. The sign turned.** The 10-K states net income −700,000, −900,000 and
−1,200,000. The DEF 14A states 700,000, 900,000 and 1,200,000.

| year | today | under the proposal |
| --- | --- | --- |
| 2025 | 1,200,000, the DEF 14A | −1,200,000, the 10-K |
| 2024 | 900,000, the DEF 14A | −900,000, the 10-K |
| 2023 | 700,000, the DEF 14A | −700,000, the 10-K |

**B. A thousand times.** The 10-K states 2025 net income −850,000. The DEF 14A
states −850,000,000 for 2025, and the 10-K's own −900,000 and −700,000 for the
two years before. The sign is this record's choice; the run's filer was at a
loss and its figure "about 1,000 times" what its statements allow.

| year | today | under the proposal |
| --- | --- | --- |
| 2025 | −850,000,000, the DEF 14A | −850,000, the 10-K |
| 2024 | −900,000, the DEF 14A | −900,000, the 10-K |
| 2023 | −700,000, the DEF 14A | −700,000, the 10-K |

In 2024 and 2023 the figure does not move and the filing it names does.

**C. A later filing the proposal lets set the value.** Filer A's facts, and a 10-K/A,
accession `-26-000030`, filed 2026-06-15, report period end 2025-12-31,
stating 2025 net income −1,150,000.

| year | today | under the proposal |
| --- | --- | --- |
| 2025 | −1,150,000, the 10-K/A | −1,150,000, the 10-K/A |
| 2024 | 900,000, the DEF 14A | −900,000, the 10-K |
| 2023 | 700,000, the DEF 14A | −700,000, the 10-K |

The amendment wins under both, because it was filed last. Today the DEF 14A
still sets the two years before.

In every case pretax income and tax read from the 10-K and do not move, and
every `net_income` reads by the `NetIncomeLoss` stand-in entry.

**How the figures were got.** A scratch program outside the repository,
linked against `vfi-normalize` at main `44563f4`, built these facts and ran
`normalize` under the committed registry twice: once over all the facts, once
over the facts less those on a form not listed. The second is the proposal:
a fact on an unlisted form reaches no filing's answer, so dropping it before
the stage drops it from Rule 1, Rule 2, Rule 3, the silence reading and the
cover-page condition at once. Nothing run is committed. Each figure above is
the program's output as it printed it.

### Rule 3's own cases, over the six real filers

The same program read each of the seven company facts fixtures the way the
golden harness does, out of `fixtures/fetch/<name>/expected`, and ran
`normalize` under the committed registry both ways.

- **For all seven the two outputs are equal byte for byte,** because no fact
  in any of them carries an unlisted form: CIK 0001859199's 4,232 facts,
  0001778784's 12,083, 0001715819's 4,461, 0002033615's 2,591, 0002011954's
  1,157, and 0002003750's 1,643 in each of its two copies.
- **The five normalize golden fixtures' `expected` hold byte for byte under
  both.** CIK 0001715819 has no normalize fixture, and its two outputs are
  equal. The registry digest does not appear in `expected`: the rendering
  writes the history's own version as the word `registry`. So the new file
  moves no `expected` either.
- **The restatement, CIK 0002003750.** At the half-year 2023-10-01 to
  2024-03-31, `earnings_per_share_diluted` −0.0015 and `net_income` −77,402,
  each naming `0001213900-25-042964`. At the quarter 2024-01-01 to 2024-03-31,
  `earnings_per_share_diluted` −0.0004 naming `0001213900-25-042964`, and
  `net_income` −24,908 naming `0001213900-25-078735`. As the accepted record
  tables them.
- **The transition period, CIK 0001859199, 2023-05-01 to 2023-12-31.**
  `operating_income` −6,032,735, `depreciation_and_amortization` 30,029,
  `net_income` −949,130 under `IncomeLossFromContinuingOperations`, `revenue`
  121,690, `pretax_income` −1,046,973, `operating_cash_flow` −2,828,634, every
  one naming `0001213900-25-042783`, the 10-K/A filed 2025-05-13. As tabled.

No golden fixture's `expected` would move, and nothing the golden fixtures
prove gets narrower: every fact they hold still reaches the stage, every
filing they hold still answers what it answered. The normalize benchmark runs
the same facts; its counted allocations move only if the implementation
allocates in the comparison, and if they do, task 2 re-records under
`golden-claims-and-baseline-re-recording.md`.

### What the accepted records say, and what this does to each

"Holds as the run found things" asks whether the sentence is true of what the
run met.

**`which-filing-sets-the-value.md`**

- Rule 3, "The value that stands is the one produced by the attempt in the
  filing with the greatest `filed`." **Holds**: it did exactly that, over the
  filings Rule 2 let answer. **Left.** What changes is which filings answer.
- "Nothing else enters", with "no preference for an annual report over an
  interim one, for an original over an amendment, or for a filing that reports
  the period as its own over one quoting it in a comparative column".
  **Holds**, and **left.** The list orders no two filings that answer, and
  every listed pair is ordered by `filed` as before. It is not a rank: a fact
  on an unlisted form is not beaten in Rule 3's contest, it never enters it.
- "`form` is read once, to break a tie on `filed`." **Holds** of Rule 3 as the
  run found it. **Superseded in part**: Rule 3 still reads `form` once, and
  the ruleset now reads it a second time, in Rule 2.
- Under Enforcement, "That `filed` is when the filer's statement became
  current." **Does not hold** as the run found things: a DEF 14A's `filed` made
  its figure current. The sentence is a gap stated, not a claim, and the run is
  the gap met. **Left**, narrowed in range: it now ranges over the listed forms
  only, and nothing checks it there either.
- Its review's "What would have changed it: a fixture in which the reading
  taken changed a number the other reading would not". **Not met**, and
  **left.** The other reading was latest-that-changed, and the two "never
  differ about a number": under either, the DEF 14A's figure is the latest
  figure. The run's case is about which filings answer, not about which of the
  answering filings' agreeing values a value names.

**`period-alignment.md`**

- Rule 2, "A filing answers a period when it carries at least one fact whose
  own period is exactly that period". **Holds** as written: the DEF 14A
  carried such facts and so answered. **Superseded**, by the rule above.
- Rule 1, "a period is the filer's when at least one concept its kind admits
  resolves to a `Value` at it", with the row of `docs/adr/README.md` for a
  filer with no kind ("such a filer has the periods at which any concept
  resolves to a `Value` through entries that answer the period asked for").
  **Holds**, and **left.** A fact on an unlisted form makes no filing answer,
  so it resolves nothing and makes no period, for a filer with a kind or
  without. A filing that may set no value may not make a period.
- Its rejection of "Prefer the annual report over the quarterly", with "an
  ordering over forms with unanswerable pairs is a rank nothing can check".
  **Holds**, and **left.** The list is membership, not an order: it has no pair
  to answer. Its argument, that a later 10-Q's comparative column is the
  filer's current statement and must beat the 10-K, is kept: both are listed.
- Of `form` and `filed`, "Those two fields have no other consumer". **Holds**,
  and **left.** The consumer is still the alignment ruleset.
- "None of them reaches the facts document", of CIK 0002003750's 20 filings
  with no report date. **Holds** of that fixture, and **left.**
- "Reconciling amendments, restatements, and periods is a separate ruleset",
  and that ruleset is "code with no name in it". **Holds**, and **left.** Rule
  2's reading of the list is code naming no filer, tag or concept; the list is
  a value, so it is data.

**`fetch-normalize-contract.md`, and `contracts/fetch-normalize/v2.toml`**

- "They are **reported** in the filer's own periodic filings — the XBRL
  exhibit of each 10-K and 10-Q", and the v2 comment, "The document is EDGAR's
  collation of the XBRL exhibits of the filer's own periodic filings".
  **Do not hold** as descriptions of the document, as the run found it: three
  of the 36 figures it carried were stamped with accessions of DEF 14A filings
  by the filing index. **Superseded in part**, as descriptions. As a statement
  of where a filer's statements are reported, the sentence stands and is the
  list's source. The contract's bytes do not change.
- "Fetch filters nothing", "not filtered by tag, not by taxonomy, not by
  form", and the v2 property of the same words. **Hold**, and **left.**
  Normalize turns the facts away, not fetch. So the argument for the property
  still holds: normalize still holds "everything the filer reported", and a
  later rule can read the turned-away facts without a new retrieval.

**`silence-beside-a-read-figure.md`**

- The zero "is supplied only where no filing answering the period reached the
  concept". **Holds**, and **left.** "Answering" now excludes a filing whose
  only facts at the period are on unlisted forms, so such a filing no longer
  holds a silence zero back.

**`tag-concept-registry.md`**

- The layout, "one file per concept at `registry/concepts/<concept>.toml` and
  one file per filer at `registry/filers/<cik>.toml`", and the gate's "every
  file parses, and carries only the declared fields and the four forms".
  "Forms" there are the four entry forms, not filing forms. **Hold** as the run
  found things. **Superseded in part**, by addition, as above.
- "The registry is asked one question, per filer and per concept: which rules
  may reach this concept for this filer". **Holds** as the run found things.
  **Superseded in part**: it is also asked, by the alignment ruleset, whether
  a form is listed, a question that names no filer and no concept. "It is never
  asked about a tag" **holds**, and is **left.**

**`tie-and-undated-cross-into-v2.md`**

- "an unreadable `filed` is a stop". **Holds**, and **left.** A fact on an
  unlisted form is in no filing that answers, so its `filed` is never read, and
  an unreadable one there no longer stops a filer. Named so the change is not
  found by surprise.

**Code headers the implementing task rewrites**, not accepted records:
`crates/normalize/src/filings.rs`, "Nothing else is read: not the form, not
`filed`"; `crates/normalize/src/standing.rs`, "`form` is read once, to break a
tie on `filed`"; `crates/normalize/src/registry/tree.rs`, on a file "in neither
half"; and `crates/normalize/src/registry.rs`'s header, which names the
registry's two halves.

### In plain words

**What went wrong.** A company sends the SEC many filings. Its annual report
and its quarterly reports hold its accounts. Some other filings carry figures
too, in the form the tool reads. When two filings give a figure for the same
year, the tool takes the one filed last, because a company's latest word is
its current word. For at least 36 companies, the last filing to give "net
income" came a few months after the annual report, and the tool took its
figure. For the three you looked at, that filing was a "DEF 14A", which is not
an annual or quarterly report. Its figure disagreed with the annual report: a
profit where the annual report shows a loss of the same size, or a figure
about 1,000 times too big.

**What this record proposes.** Only annual reports, quarterly reports,
transition reports (filed when a company changes its year end) and
corrections of those may give a company's figures. A figure that arrives in a
filing of any other kind is not used. Among the filings that may, the latest
still wins. So a corrected annual report still replaces the original, and
next year's report still corrects last year's figure.

**What the default list shows for a company whose stored net income is
wrong:**

- **Today:** the wrong figure. A company that lost money can be ranked as if
  it made the same amount, and 8 such companies sit among the first 100.
- **After the code lands, before your next full run:** the same. The list
  reads what the last run stored, and nothing rewrites stored figures but a
  full run.
- **During the next full run,** if you stop it partway: companies it has
  reached show the corrected figure; the rest still show the old one.
- **After the next full run:** the figure from its annual report. Those
  companies move down the list. A company whose only figure for a year came
  from another kind of filing shows that year blank, with the reason "could
  not be read", rather than a figure.

**What it does not fix.** If some of the 36 wrong figures came from a
corrected annual or quarterly report, this rule keeps them. Nothing here can
tell those apart without reading the numbers, which the rules forbid.
Question 2 tells you whether there are any.

### For the owner

Each question is yours because it is about requests only you send, a run only
you start, or what the list may leave out. The decider can accept the rest.

1. **May a figure that appears only in a filing other than an annual,
   quarterly or transition report, or a correction of one, be shown as blank
   rather than used?** *Recommendation: yes.* Yes cures every one of the 36
   whose filing has another form, without anyone writing a file per company,
   and costs a blank where such a filing was a company's only statement of a
   figure, which the next run counts. No keeps today's wrong figures in the
   list until some other rule is found; the other ways weighed here each fall
   short (see Alternatives).
2. **Before the code is written, will you look up the form the SEC's company
   facts document gives for the filing that set net income, for the 36?** The
   rule reads that document, not the filing index you opened. The decider
   holds a private copy of the store that names the filing behind each of the
   36, and can hand you their accession numbers outside the repository.
   One request per company. Report back counts only: how many of each form.
   *Recommendation: yes, the 36; at the least, the three you already opened.*
   Yes costs minutes, and tells whether the rule cures all 36 before a run is
   spent on it. No: the code goes ahead anyway, and if the document gives some
   of those filings the form of an annual, quarterly or transition report, or
   of a correction of one, the next 7 h 37 min run will not
   cure them and only shows it afterwards. The same count over all 1,256 is not
   asked: after the next run, the decider's comparison of the two stores gives
   how many of them the rule changed.
3. **When will you run the next full pass, and into what?** The fix reaches the
   list only through a new full run started after the code lands; a resume of
   an older run is refused. *Recommendation: one new run into a new store,
   after this record's code and M6-36's (if that record is accepted) have both
   landed, so one run serves both.* Running as soon as this code lands fixes the
   list sooner, and if M6-36 then lands, its first run is another 7 h 37 min. A
   new store leaves no figure written under today's rule; the existing store
   keeps old figures for any company the run does not reach, each marked by
   the registry it was read under.
4. **Should someone record a real company's filings that show the case, as a
   test the project keeps?** Only you can send the requests and choose the
   company. *Recommendation: not now.* The rule can be built and tested on
   invented filings, and a recorded company is needed only if the next run's
   counts show the case is wider than the 36. If you do: choose a company that
   is not one of the run's 36, so the repository names none of them. Record its
   company facts document and its submissions document, by the two address
   shapes `fixtures/fetch/` already holds
   (`https://data.sec.gov/api/xbrl/companyfacts/CIK##########.json` and
   `https://data.sec.gov/submissions/CIK##########.json`), into a new directory
   under `fixtures/fetch/`. For the case to be held, the facts must carry a
   fact on a form not on the list, at a period a fact on a listed form also
   carries, under an element the registry reads, filed later. `expected` in a
   new normalize fixture would then pin, at that period, the value and the
   accession of the listed filing. No such fixture is written here.

### The tier, part by part

- **Superseding Rule 2 of a Structural record: Structural.** A record of the
  same kind, naming every sentence it supersedes.
- **No contract version.** `fetch-normalize` v2 already carries `form` on every
  fact; nothing crosses that does not cross today, and fetch still filters
  nothing. `canonical-concepts` v3 already carries the registry version on
  every value; no field is added. The v2 comment is superseded in part as a
  description and its bytes do not move. `contracts/` is not opened.
- **A new registry file and a new `registry` gate check: Structural** — the
  tier's "new gates" and "schema additions". It weakens no check: it adds one.
  It touches `scripts/gates.sh`, a protected path, so the owner reviews task
  1's pull request.
- **A recording asked of EDGAR: the owner's alone** (questions 2 and 4).
- **A file naming a filer of the run: none is proposed.** Question 4 asks that
  any recording name a filer outside the 36. A per-filer file for a filer of
  the run is rejected below.
- **Not Constitutional.** "Normalization is data, not code" holds: the list is
  versioned data in the registry, Rule 2's reading of it is code that names no
  filer, tag or concept, and reconciling stays the separate ruleset. Anchor 5
  holds: every listed form carries its source, and nothing in the rule reads a
  figure. One source of truth holds: the list once, `/A` once. Anchor 2 holds:
  normalize turns the facts away, and fetch learns nothing of normalize. No
  anchor, tier, protected-path entry or scope moves.

### The implementing tasks, in order

0. **The owner** answers the four questions. Tasks 1 and 2 wait on question 1.
   Question 2 is best answered before task 2 merges. Questions 3 and 4 decide
   nothing a task builds.
1. **The list in the registry.**
   - **Owns:** `registry/filings.toml` (new: 10-K, 10-Q, 10-KT, each with its
     source as above); `crates/normalize/src/registry.rs`,
     `crates/normalize/src/registry/read.rs` and
     `crates/normalize/src/registry/tree.rs`: read the file, refuse a registry
     without it or with a defect in it, and answer whether a form is listed
     (the `/A` rule read through `AMENDS`, moved where both rules reach it);
     their headers; `crates/normalize/tests/registry.rs`; `scripts/gates.sh`:
     the `registry` gate's reader and its proof-of-catch cases.
   - **Exclusive: yes**, it touches a gate. **Protected:** `scripts/gates.sh`.
   - **Tests:** the committed file loads; a registry without it, with an
     undeclared field, with a form twice, with a form ending in `/A`, or with a
     form with no source, is refused, each by the gate and by the loader;
     `10-K/A` and `10-KT/A` are listed and `DEF 14A` is not.
   - **Moves nothing else.** No fixture `expected` (the rendering writes the
     version as a word) and no normalize output, since nothing reads the answer
     yet. If any moves, the task stops.
2. **Rule 2 reads the list.** Depends on 1.
   - **Owns:** `crates/normalize/src/filings.rs` (Rule 2, and its header);
     `crates/normalize/src/standing.rs` (its header's sentence on `form`);
     `crates/normalize/tests/filings.rs`, `crates/normalize/tests/standing.rs`
     and `crates/normalize/tests/history.rs`: the cases below, and any test
     that pins today's answer for a fact on an unlisted form (the worker found
     none); `benchmarks/normalize/baseline`, only if it moves;
     `docs/adr/README.md`: the rows for every sentence this record's Touches
     line supersedes, one per superseded record, four.
   - **Exclusive:** no. The planner orders it after 1 and before any task
     owning these files. **Protected:** none.
   - **Tests:** the three invented cases above, figure and accession; a period
     only a fact on an unlisted form dates is not the filer's; a fact on an
     unlisted form at an instant does not admit the cover-page entry; an
     unreadable `filed` on an unlisted form does not stop the filer; a silence
     zero is supplied where only an unlisted filing reached the concept.
   - **Moves nothing else:** the five normalize `expected` hold byte for byte,
     as shown above. If one moves, the task stops.
3. **The pass counts what the list turned away.** Depends on 2.
   - **Owns:** `crates/corpus/src/bin/pass.rs` and its own tests: after a completed
     pass, per unlisted form, how many filings of it the facts documents
     carried, and how many filers had one; read through the registry
     interface `vfi-corpus` already holds, so no consumer is added.
   - **Exclusive:** no. **Protected:** none.
4. **The owner** runs a new whole pass (question 3). **The decider** reads it:
   the count by form from task 3; the 35-shape and the one at 1,000 times,
   counted again; and, per concept at the year the ranking reads, how many
   values differ from the store before.

## Alternatives

Weighed alone and together, against leaving Rule 3 as it stands.

- **Leave Rule 3 and Rule 2 as they stand.** Nothing to build and no pass
  owed. Rejected: the stored `net_income` is wrong for at least 36 scored
  filers, 8 of them among the first 100 places, and every pass would store it
  again.
- **Second way: every filing still answers, and only filings of listed forms
  enter Rule 3's contest.** Its merit is that it keeps a visible record of what
  was barred. Rejected on what a concept comes to where only a barred filing
  states it. It cannot be a `Value`; it must be `Unknown`, and v3's `Unknown`
  carries candidates "and the rule that declined each", which a barred filing
  is not. So it needs a vocabulary version. And the barred filing still answers
  elsewhere: its `Value` makes a period under Rule 1, and, having reached the
  concept, holds back a silence zero, so a filing that may set nothing still
  changes what stands. Three knock-on decisions, each a reading the first way
  never needs. Task 3's count gives the visibility, at the corpus level.
- **Third way: the forms an entry may be read from, stated per entry or per
  concept in the registry.** Its merit is precision: a concept could admit a
  form another does not. Rejected: the defect is the filing, not the element,
  and `NetIncomeLoss` is right in every 10-K the fixtures hold. A list per
  entry is the same list 74 times, which is duplication nothing checks, or a
  default with exceptions nobody has a source for. And a concept without the
  list stays open to the same filing.
- **Fourth way: the period a filing reports as its own decides, by
  `report_period_end`.** The accepted record rejected it on the two fixtures
  that hold a restatement, because "in both cases the restatement arrives in a
  filing about a later period". **The run does not change that argument, and
  the fixtures make the way weaker.** The DEF 14A that CIK 0002033615 filed
  2026-04-23 publishes the same `reportDate`, 2025-12-31, as its 10-K filed
  2026-03-16. So, as far as the repository shows, a test on the report date
  would treat such a filing as reporting the year as its own, and Rule 3 would
  then still pick it, filed later. Nor is the report date empty for any DEF 14A
  or PRE 14A the fixtures name, so "no report date" turns none of them away.
- **Fifth way: check a figure against the others of its period, `net_income`
  against `pretax_income` less `income_tax_expense`.** Its merit is that it
  needs no form and would catch the 35 by their shape. Rejected:
  it prefers by the number, which `which-filing-sets-the-value.md` refuses —
  "a rule that reads the number to decide which filing a value names prefers by
  the number" — and anchor 5 refuses generally. "Within a factor of two" is a
  window with no source. And net income need not equal pretax income less tax:
  `registry/concepts/net_income.toml` itself notes an element that "includes
  the non-controlling interest the meaning removes". **One form of the check
  escapes:** a count that changes no value and chooses nothing — what the
  decider ran over the store. It reads figures to report, not to decide, so
  nothing enters the proof. It cures nothing, and it is how step 4 above
  checks the change.
- **Sixth way: the recovery the accepted record names, "a per-filer `exclude`
  or `assert`", written by hand.** Its merit is that it changes no rule.
  Rejected: a file under `registry/filers/` is named for its CIK, so one for a
  filer of the run puts that CIK in a public repository, which
  `what-runs-a-pass-over-the-whole-corpus.md` forbids. It also cannot reach
  the 1,256 nobody has looked at, an `exclude` removes an element for every
  filing of the filer, the 10-K's included, and an `assert` is a figure typed by
  hand, 36 times, again after every new filing.
- **Together.** The fourth with the first adds nothing the first does not do,
  on the fixtures' evidence. The fifth as a cure joins nothing, since it is
  refused alone; as a count it is step 4. The sixth with the first is the one
  pairing worth keeping in mind: if question 2 shows a listed form set some of
  the 36, a per-filer file is the only recovery left, and it would need a
  filer outside the run, or a record that changes the rule on naming.
- **The list as a named constant in `vfi-normalize`, beside `AMENDS`.** Its
  merit is that it needs no gate change and no protected path. Rejected: a
  stored row could not say which rule wrote it, a resume across the change
  would not be refused, and a later edit of the list would change numbers with
  nothing on any value to show it. If the owner declines the gate change, this
  is the fallback, at that cost.

## Consequences

**Easier.** The 36 are cured to the extent question 2 says, and so is any
filer whose figures came from a filing on an unlisted form, without anyone
looking at it. Rule 3 keeps its whole meaning among the filings it now
weighs. Nothing in the rule reads a figure, so replay is still a comparison. A
row says which rule wrote it, by the registry version it already carries.

**Harder.** A filer whose only statement of a figure is a filing on an
unlisted form loses that figure, which shows as absent. A periodic form the
list lacks is turned away until someone adds it with a source, and until then
an earlier figure it restated stands; task 3's count is the only thing that
sees it. Normalize reads `form` in two places. The registry holds one thing that
is not a tag mapping.

**The pass is owed, and costs what a pass costs.** The change reaches the list
only through a new whole pass, about 7 h 37 min as last measured, which is the
owner's to start. Every filer it reaches is written again.

**Expensive to reverse.** Once a pass has stored under the list, reversing it
means another whole pass. Adding a form later is cheap: a registry edit, and
the next pass rewrites what it touches.

## Enforcement

This changes no anchor. It applies three: anchor 5, which is why the list
carries a source per form and why no figure is read; "Normalization is data,
not code", which is why the list is registry data; and one source of truth,
which is why `/A` stays in one constant and the list in one file.

**What reads it.**

- **The `registry` gate** (task 1): the file's shape, with a proof-of-catch per
  refusal.
- **Normalize's tests** (task 2): the invented cases above, figure and
  accession, and the knock-on cases for Rule 1, the cover-page entry, an
  unreadable `filed` and the silence zero.
- **The five normalize golden fixtures:** they must not move, and they show
  that the restatement and the transition period resolve as before. They
  cannot show the rule doing anything.
- **The pass's count** (task 3): filings turned away, by form, over the real
  corpus.

**What no gate sees, said plainly.**

- **Nothing recorded holds a fact of a form the rule turns away.** Not one of
  the seven company facts fixtures, nor any test over a recorded filer. The rule
  is checked only on invented facts until question 4 is answered yes.
- **That the facts document's `form` is the filing's form.** The rule reads
  the field; question 2 checks it for 36 filings, once.
- **That the list names every form a filer's own reports are filed under.** No
  source in the repository says, and only task 3's count shows a miss.
- **That a figure on a listed form is right.** Rule 3's case as before: a wrong
  figure in a later 10-Q or 10-K/A still wins.
- **That the pass binary and the registry come from one commit** (see "Rows
  before and after").

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach. It supersedes Rule 2 of a
  Structural record and sentences of three others, each named, and moves no
  anchor, contract version, schema or method version. Task 1 opens one
  protected path, `scripts/gates.sh`, and the owner reviews that pull request
  when it comes; accepting this record does not stand for that review. The
  four questions under "For the owner" were put to the owner in plain words,
  each with a recommendation and what it costs, and the owner accepted the
  recommendation on each:
  - A figure that appears only in a filing on a form the list lacks is shown
    as absent rather than used: accepted.
  - The owner looks up the form the company facts document gives for the
    three filings whose index they opened: accepted. The decider asked for
    the three and not the 36. The answer had not come when this was written,
    and a decider's entry records it when it does. Nothing waits on it, as
    the record says.
  - One new pass into a new store, started after this record's tasks and
    those of `what-a-pass-keeps-of-what-it-retrieves.md` have merged:
    accepted.
  - No recording of a real filer that shows the case is asked of EDGAR now:
    accepted.
- **Checked:**
  - On a copy of main at `d18b08d`, with every fact on a form outside the
    list dropped where `history` takes a filer's facts in: the golden
    fixtures of normalize hold, 16 of 16, and the tests of normalize and of
    corpus pass, 136 and 122. That placement is the decider's, for the check
    alone, and is not what task 2 builds. Tests that call Rule 2 directly do
    not pass through it; by a search of normalize's sources, the forms their
    invented facts name are 10-Q, 10-K and 10-Q/A.
  - Every `form` in the seven committed company facts documents is one of
    five: 10-K 6,364, 10-K/A 373, 10-KT 350, 10-Q 19,311, 10-Q/A 1,412. So
    the fixtures cannot show the rule turning a fact away, as the record
    says.
  - Word for word against the files they are quoted from: Rule 2's sentence,
    the two of Rule 3, the contract record's sentence, the comment in
    `contracts/fetch-normalize/v2.toml`, and the three of the registry
    record.
  - `form` is a field of every `Fact` in the contracts crate. `AMENDS` is one
    constant in `crates/normalize/src/standing.rs`.
    `crates/normalize/src/registry/tree.rs` leaves alone a file under
    `registry/` that is in neither half.
  - The counts under "What the owner's pass showed" are those of
    `sessions/2026-12-24-decider-2.md`.
  - The record names no filer of the run: every CIK and accession in it is a
    committed fixture's, or invented and said to be.
  - Not run again: the six real filers with and without the list as the
    proposer compared them, the three invented cases, and the gates outside
    CI.
- **Verdict and why:** Accepted. The pass stored a loss as a profit for at
  least 35 scored filers, and Rule 3 chose each as written, so the fault is in
  which filings Rule 2 lets answer. Of the ways weighed, this is the one that
  reads no figure. It turns a fact away by the form the document stamps on
  it, from a list with a source per form, and leaves Rule 3 whole over what
  remains. Its mistakes show: a figure only an unlisted filing states reads
  as absent, and every pass counts what the list turned away, by form. It
  moves no recorded filer. What it does not promise is said: it cures the 36
  only where the facts document gives their filings an unlisted form, and a
  later 10-Q or 10-K/A with a wrong figure still wins.
- **What would have changed it:**
  - A golden fixture or a test moving under the rule. A filer the project
    has recorded would then be read otherwise, and "no fixture `expected`
    moves" would not stand.
  - The company facts document giving a proxy statement's facts the form of
    the annual report. The rule would then cure none of those, and the record
    would need a way that does not read `form`. The owner's second answer is
    the first evidence either way.
  - A recorded filer whose only statement of a figure the default ranking
    reads is on an unlisted form. What the rule costs in absent figures would
    then be something a fixture shows, not something a pass counts later.
- **Left open, for the tasks and for later:**
  - The owner's second answer, when it comes.
  - Once documents are kept, the form behind all 36 and behind the 1,256 can
    be read from the kept company facts documents with no request. That
    count replaces a look by hand.
  - 10-QT is not listed, for want of a source. Task 3's count shows whether
    any filer files under it.
  - Task 3 here and tasks 2 and 3 of the kept-documents record own
    `crates/corpus/src/bin/pass.rs`, and task 2 of each owns
    `docs/adr/README.md`. The planner orders them.
  - The 487 scored filers with no `pretax_income`, and every concept other
    than `net_income`, were not counted. The comparison of the two stores
    after the next pass covers them.
