# Where the filing that sets a filer's net income also states the figure the registry ranks second, that second figure is kept beside the first, and every figure computed from it carries a note that the two differ; no value, state, score or place moves

- **Status:** Accepted
- **Authority:** Structural, with four questions set apart for the owner (see
  "For the owner"), and three protected paths that a person reviews when the
  implementing tasks open them
- **Proposed:** 2026-12-27, by `M7-03`
- **Decided:** 2026-12-28, by the decider, and the four questions by the lead
  on the owner's word of 2026-12-27 (see "Decision review")
- **Touches:** the next versions of `contracts/canonical-concepts/` (v4) and
  `contracts/analyze-store/` (v6), the storage schema (v2), and one new field
  on a registry entry with the gate over it. No anchor, setting, concept
  meaning, `reading`, resolution rule or ranking rule moves. Nothing is
  implemented.

  **Superseded in part, if accepted:**
  - `candidate-choice.md`: "Nothing more is needed, and this record adds no
    field to the contract" and "every candidate that lost is recomputed, not
    remembered." A candidate the registry marks is remembered. The four steps
    stand.
  - `what-normalize-emits.md`, the `read` way in its row "`Value` carries", as
    `which-currency-a-close-may-stand-beside.md` left it. It gains what is
    kept beside.
  - `tag-concept-registry.md`, by addition: "every file parses, and carries
    only the declared fields and the four forms". An entry gains one declared
    field.
  - `what-analyze-takes-and-returns.md`, of an outcome: "**`Value`.** The
    figure, as the characters analyze writes." It also carries its notes.
  - `what-store-keeps-and-its-interface.md`, of a cell: "**a value**, the
    figure's characters and its order key". It also holds the notes' shapes.
  - `how-a-ranking-scores-and-orders-companies.md`, of a scored company: "per
    criterion its figure and its share." And that figure's notes.

  **Read, and standing:** Rule 3 of `which-filing-sets-the-value.md`; the
  meaning of `net_income`; the default composite.

## Context

GOALS.md's M7 asks that "Every figure can explain itself in plain words: what
it measures, how to read a high and a low value, where it misleads, and the
source it comes from", and that "Absent data is shown as absence, with the
reason." This record decides whether a reader is told where a filer's own two
tags give different net incomes, and how. It decides nothing else.

**What the second whole pass showed.** These counts are the decider's, from
`sessions/2026-12-27-decider-1.md`. The worker derived none of them. Among the
3,158 filers the default ranking scored, `net_income` is read from
`IncomeLossFromContinuingOperations` for 302 and from `NetIncomeLoss` for
2,819. For the 302, against `NetIncomeLoss` in the same filing for the same
year:

| Against `NetIncomeLoss` | Filers |
| :--- | ---: |
| equal | 90 |
| within 10% | 92 |
| 10% or more apart | 75 |
| of the opposite sign | 21 |
| ten times apart or more | 8 |
| the filing carries none | 16 |

18 scored filers hold a `return_on_assets` above 1. The entry: "The first pass
hid this wherever a later proxy statement carried `NetIncomeLoss` alone." It
heads this "Found, and not a defect of the rule", and leaves it here: "What the
reader is told is a record's."

**Three more counts,** the decider's, given to the worker with the task, to be
entered in the decider's next entry. Of the 18, 5 have `net_income` read from
`IncomeLossFromContinuingOperations`; 1 of the 18 is among the 21, and 1 among
the 8. So 13 of the 18 have another cause, which nobody has read.

**The rule was followed.** `contracts/canonical-concepts/v3.toml` gives
`net_income` as "income before discontinued operations and extraordinary items,
after tax and after the share attributable to non-controlling interests: income
from continuing operations belonging to the parent's shareholders."
`registry/concepts/net_income.toml` holds two entries:
`IncomeLossFromContinuingOperations`, `exact`, and `NetIncomeLoss`, `stand_in`,
"The same figure for a filer presenting no discontinued operations to
separate." Step 2 of `candidate-choice.md`, "**Exact before stand-in.** If any
candidate reads the concept exactly, the candidates that only stand in for it
are dropped." Of this concept that record says: "Both tagged: step 2 takes the
continuing figure. Only `NetIncomeLoss` tagged: it is the sole candidate and
resolves". And of what nothing checks: "A stand-in wrongly marked `exact`
silently outranks the entry that was right. Only a fixture whose expected value
disagrees will catch it."

**The two figures may part with nothing wrong.**
`canonical-concepts-open-questions.md` says of the two readings: "For a filer
that sold a division at a gain, the bottom-line reading raises `net_income` by
the after-tax gain for one year". So a difference is not evidence of an error.

**What is not known.** Nobody has read one of those filings, so why the two
tags part in any of them is not known. The worker opened no source, so this
record says nothing of how filers tag, or of how the taxonomy defines either
element beyond what the registry and the accepted records say. It proposes no
cure for a figure that is wrong, since none has been shown to be.

**What the repository shows.** The planner's count is confirmed, by a script
over the committed JSON. Of the seven company facts documents under
`fixtures/fetch/`, only that of `a-filer-that-changed-its-fiscal-year` carries
`IncomeLossFromContinuingOperations`: 24 facts over 8 filings, each beside a
`NetIncomeLoss` fact of the same filing and period. None are equal, 19 are
within 10% and 5 are 10% or more apart. None is of opposite sign or ten times
apart. **So no fixture holds the case the pass found.** One correction: the
planner's "16 golden fixtures" are 17 `expected` files, 12 under
`fixtures/fetch/` and 5 under `fixtures/normalize/`.

**What a reader can be shown today.** Store keeps, for each value, "each source
tag it was read from". So a view could already say which element net income came
from. The dropped figure is kept nowhere after normalize, and analyze, store
and the shell may not read a filing to find it.

## Decision

**The reader is told, in three steps, by facts and never by a judgement.**

1. **Normalize keeps the dropped figure.** Where step 2 drops a stand-in that
   the registry marks to be kept, the resolved `Value` carries it beside: its
   amount, its source tags and its rule, from the same filing at the same
   period. It is kept whether or not it equals the value. Normalize compares
   nothing.
2. **Analyze notes the difference.** Where a metric has a figure and a `Value`
   it read carries a figure beside it that is another number, the outcome
   carries the note `stated_otherwise`, naming the concept and period. It has
   one of two shapes:
   - **`other_sign`**: one figure is above zero and the other below;
   - **`other_size`**: the two differ in any other way.
3. **The note travels with the figure.** Store keeps it with the cell, a query
   returns it, and the ranking's answer hands it on beside the figure it scored.
   The list shows a mark, and an opened company shows both amounts.

**Only `net_income`'s `NetIncomeLoss` entry is marked.** Any other entry is a
later registry edit, made on a count (below).

**What does not move:** `net_income` and its meaning, every metric's figure,
every absence, every score, share and place. A noted company stays where it is.

**The words are M7's to set.** They say what a difference may mean and never
that a filing is wrong. Beside them, `net_income` explains itself for every
filer alike: it leaves out businesses sold or closed where the company reports
that separately, and where the company gives only a total, the total is used.

### The comparison, and why it needs no threshold

The two amounts are compared as exact numbers, so `0` and `0.0000` are one
number. Any difference is a difference: there is no tolerance. The only number
in the rule is zero, for the sign.

**Ten times apart gets no shape of its own.** Neither does 10%. Each would be a
constant with a source or a setting with a reason, and anchor 5's words for one
with neither are "a smuggled assumption". The worker read no source for either.
The reader sees both amounts and judges the size.

### How it stands to what is decided

- **`which-filing-sets-the-value.md`:** "a rule that reads the number to decide
  which filing a value names prefers by the number." Nothing here decides which
  filing, which value, which state or which place. The numbers are read after
  all four are settled, to report. Its "no rule in the stage compares two
  values" also stands, since analyze compares and normalize does not. It
  warned that a later comparison must say whether two spellings of one number
  are one value. They are.
- **Anchor 5:** no constant, no setting and no unsourced value enters. The kept
  figure enters no formula.
- **Anchors 1 and 6:** the comparison is analyze's. The shell reads a shape and
  two amounts, and computes nothing.
- **GOALS.md, M4: "Nothing is ever guessed."** The tool does not say which tag
  is right, nor why they part.
- **`candidate-choice.md`, on recomputing rather than remembering a loser.**
  That holds for a replay, which has the filer's facts. A reader has only what
  store kept, and no stage after normalize may read the facts.

### Which contracts and schema change

| Surface | Change |
| :--- | :--- |
| `canonical-concepts` v4 | a `read` `Value` also carries each marked stand-in step 2 dropped: amount, source tags with currency, rule pair |
| `analyze-store` v6 | carries the history as v4 publishes it; a `value` outcome also carries its notes, a closed set of one note with two shapes, naming concept and period and copying no amount |
| storage schema v2 | the kept hand-over's encoding holds both, and a value's cell holds its notes' shapes |
| `registry/` | an entry may state `kept_beside = true`, on a `stand_in` entry alone |

The field's spelling is the task's. It stands in the registry because it is a
fact about one entry, as `reading` is, and because the resolution code may then
name no concept.

**The method version moves once,** in the task that makes analyze write the
note. `what-analyze-takes-and-returns.md` moves it when "an outcome that a
stored result could already hold would come out differently from the same
history". A store filled after the contracts move and before the note is
written could hold such an outcome, so the version tells the two apart.
`RANKING_VERSION` stands, since no rule of the ranking changes.

### Rows before and after, and what reaches the stored results

- **Told apart** by the registry version each value names, since the mark
  changes the registry's digest; by the method version its results name; and by
  the store itself, since `open` refuses a store of another schema version. A
  ranking reads one method version, so within one list a missing note never
  means "written before".
- **Reached** only by filling a new store, by a run over the kept documents or
  by a pass. Each is the owner's to start. The kept documents hold everything
  the change needs. The decider's entry puts such a run at "hours, not
  minutes", unmeasured.
- **Until then,** today's code reads today's store and nothing is told.

### Whether it can happen to another concept

**Yes.** 17 files under `registry/concepts/` hold both an `exact` and a
`stand_in` entry: `capital_expenditure`, `depreciation_and_amortization`,
`dividends_paid`, `earnings_per_share_diluted`, `gross_profit`,
`income_tax_expense`, `interest_expense`, `long_term_debt`, `net_income`,
`operating_cash_flow`, `preferred_dividends`, `pretax_income`, `revenue`,
`shareholders_equity`, `shares_outstanding`, `short_term_debt` and
`short_term_investments`. Nothing in the registry stops one filing carrying
both. For `revenue`, both must be scoped to the filer's kind.

In the golden histories the worker's script finds step 2 dropping a stand-in
for `gross_profit`, `income_tax_expense`, `depreciation_and_amortization`,
`dividends_paid`, `interest_expense`, `short_term_debt`, `shares_outstanding`,
`revenue`, `earnings_per_share_diluted` and `net_income`.

**Why they are not marked now.** For many, the stand-in is a part of the whole,
and a difference says nothing: in `a-filer-that-suspended-its-dividend`,
`interest_expense` differs from its stand-in all 11 times. A mark on every such
figure would teach a reader to ignore marks. `earnings_per_share_diluted` is
the closest to `net_income`, its stand-in resting on the same words. In the one
fixture that shows it, the two agree 11 times and differ twice. No default
criterion reads it, or any other concept on the list but `net_income`.

**What a pass would have to count,** per concept, at the year the ranking
reads: how many filers have both an exact figure and a stand-in in the filing
that set the value, and of those how many are equal, differ, and differ in
sign.

### What a reader sees, over invented facts

*Every company, filing and figure here is invented.* Each company has one
annual report, stating both tags for one year, in one currency. Average total
assets are 1,000,000. The figures are worked by hand.

| | Continuing operations | `NetIncomeLoss` | Return on assets, today and proposed | Today | Proposed: the list | Proposed: the company opened |
| :--- | ---: | ---: | ---: | :--- | :--- | :--- |
| Example Ash, opposite sign | 60,000 | −45,000 | 0.06 | 6%, no remark | 6%, marked `other_sign` | "Profit used: 60,000. The same report also gives −45,000." |
| Example Bay, ten times apart | 900,000 | 90,000 | 0.9 | 90%, no remark | 90%, marked `other_size` | "Profit used: 900,000. The same report also gives 90,000." |
| Example Cob, as the fixture's differ | −700,000 | −720,000 | −0.7 | −70%, no remark | −70%, marked `other_size` | "Loss used: −700,000. The same report also gives −720,000." |

Each keeps its score and place. Where the two are equal nothing is marked, and
the opened company may still show both.

## For the owner

**What the list shows today.** Some annual reports give two profit figures.
One is the profit from the businesses the company still runs. The other is the
final profit, which can also include businesses it sold or closed that year.
The tool uses the first where it finds it, because you want to know what the
company earns from what it still has. Usually the two are the same or close.
For 21 companies in the last run, one was a profit and the other a loss.

Today the list does not say so. *Invented:* a company reports 60,000 from the
businesses it kept and a final loss of 45,000. The list shows a 6% return on
assets, ranks it as a profitable company, and says nothing of the loss.

**What the list would show.** The same 6%, in the same place, with a mark:
"This report also gives a second profit figure, and one of the two is a loss."
Opening the company shows both amounts and what a difference may mean.

**What the mark does not mean.** It does not say the report is wrong or the
company is bad. A company that closed a losing business can have both figures,
and both can be true. The tool does not know why they differ. The mark says:
look here before you trust this figure.

**What it will not catch.** Of the 18 companies whose return on assets is above
100%, at most 5 could carry the mark. The other 13 have some other cause, not
yet looked into. A company that gives only the final figure is not marked
either, even if it sold a business that year.

**Questions for you:**

1. **Should the list itself carry the mark, or only the company's own page?**
   *Recommendation: the list.* Yes means you see it before you pick a company,
   and at most 196 of the 3,158 companies ranked last time would have carried
   one, 21 of them for a profit beside a loss. No keeps the list cleaner, and
   you learn of it only on companies you open.
2. **Should a marked company stay in its place?** *Recommendation: yes.* Yes
   means a company with a second figure showing a loss can still rank well,
   marked. No would list it apart, and would also remove companies whose two
   figures are both correct.
3. **Will you start one run over the documents already kept, into a new store,
   once this is built?** *Recommendation: yes, and one run for this and any
   other change waiting then.* It asks the SEC for nothing and takes hours. No
   means the marks appear only after your next full pass.
4. **Should a real company that shows the opposite-sign case be recorded as a
   test?** *Recommendation: not now.* Yes would test the rule on a real report
   but put that company's name in a public repository. No leaves that case
   tested on invented figures only.

## Questions for the decider

Each is a count from the kept documents and the store, with no request. This
record does not wait for any.

1. **The overlap** of the 18 with the 21 and the 8 is answered above. Of the
   other 13, which concept or which period makes the figure large?
2. **For the 21 and the 8,** how often does the figure under
   `IncomeLossFromContinuingOperations` equal another figure of the same filing
   and period that the registry reads for another concept, `pretax_income` and
   `operating_income` first? Many matches would suggest that entry's `exact`
   needs a record of its own. This one would only report the symptom.
3. **How many would be told something?** From the entry's counts:

   | Way | Scored filers told, or moved |
   | :--- | :--- |
   | 1, nothing | none |
   | 2, a printed count | no reader |
   | 3, proposed | 286 with a second figure kept; at most 196 marked, 21 of them `other_sign` |
   | 4, `Unknown` | at most 196 lose their score |
   | 5, set apart by sign | 21 lose their score; ten times or more would add 8 |
   | 6, by hand | as many as someone writes |
   | 7, `NetIncomeLoss` first | at most 196 change figure, and none is told |
   | 8, words alone | all 3,158, alike |

   The 196 is 92 + 75 + 21 + 8. It is exact only if the entry's "equal" means
   equal to the digit.
4. **The 37 left over.** 302 and 2,819 make 3,121 of 3,158. The registry has
   two entries for the concept and no filer file asserts it. What set the other
   37?
5. **Per concept,** the counts under "Whether it can happen to another
   concept".

*Recommendation: take 2 and 4 before task 1 is claimed.* Either could show a
defect that ought to be cured rather than noted.

## Alternatives

The ways are numbered as the task lists them.

- **1. Nothing is told.** The rule is right by the meaning, and nothing is
  built or rerun. Rejected: a reader sees a profit where the same report also
  gives a loss, and M7 asks each figure to say "where it misleads".
- **2. The tool prints a count when a pass completes.** Cheap, and it touches
  no contract. Rejected alone: no reader of the list sees it. Taken with the
  proposal: once the note is stored, the tool can count it.
- **3. Something is kept beside the value.** Proposed. Its narrower forms fall:
  - **Only the element's name, already stored.** No contract moves. Rejected
    alone: it says the same to the 90 whose figures are equal as to the 21, and
    cannot give the second amount. A view may use it until the run.
  - **Kept beside, with no note.** One company's page could show both amounts.
    Rejected: the list could not mark a row without reading every kept history,
    or without the shell comparing figures, which anchor 1 forbids. Question 1
    answered no would leave this form.
  - **Every dropped stand-in kept.** No registry field. Rejected for the noise
    shown under "Whether it can happen to another concept".
- **4. `Unknown` where the two disagree.** The most cautious look, and an
  absence with a reason. Rejected: `candidate-choice.md` weighed "`Unknown`
  only where they differ" and refused it, since the two "differ exactly for the
  filer the choice is about". It would blank a correct figure for every filer
  that sold a business. It also reads two figures to decide a state.
- **5. Analyze or the ranking sets such a filer apart.** A condition on "ten
  times", or on a return above 1, needs a threshold, and the worker has no
  source for one, so it falls under anchor 5. A condition on the sign needs
  none. It is rejected because it reads a figure to decide a place, and removes
  a filer whose two figures may both be true. Question 2 puts it to the owner.
- **6. A per-filer `exclude` or `assert` by hand.** It changes no rule.
  Rejected: a file under `registry/filers/` is named for its CIK, so it would
  put a filer of the run into a public repository. It also has to be repeated
  for each filer.
- **7. The registry reads another element first.** `NetIncomeLoss` marked
  `exact` would give the final figure for all. The meaning would not hold word
  for word: it says "before discontinued operations", and the accepted record
  says this element "includes what the meaning excludes" for a filer that has
  them. **Making it hold means changing the contract's meaning, which is
  Constitutional and the owner's.** This record does not propose it and decides
  nothing else on it. Marking both `exact` would leave the meaning alone and
  make every filer that tags both `Unknown`, by step 4. No third element is
  weighed, since the worker read a source for none.
- **8. Words alone, for every filer alike.** True, cheap, and part of the
  proposal. Rejected alone: the same sentence on all 3,158 rows does not tell a
  reader which 21 to look at.
- **Together.** 3 with 2 and 8 is what is proposed. 4 or 5 with 3 would tell
  the reader and take the figure or the place away as well, for a difference
  that may be right.

## The tier, part by part

| Part | Tier |
| :--- | :--- |
| `canonical-concepts` v4 and `analyze-store` v6 | Structural: "Contract fields". `contracts/` is protected, so a person reviews the pull request |
| Storage schema v2 | Structural: "schema additions". `crates/store/schema/` is protected |
| A declared field on a registry entry, and its check | Structural. `scripts/gates.sh` is protected. The gate gains a check and loses none |
| Two sentences of `candidate-choice.md`, and one each of five other records | Structural: each is a Structural record |
| The method version | moves by its own record's rule, in an unprotected file; the ranking version stands |
| The meaning of `net_income` | not proposed; Constitutional if it were |
| A file naming a filer of the run | not proposed; none may exist |
| What the list shows, whether a place is kept, a run, a recording | the owner's: the four questions |

## Consequences

**Easier.** A reader sees where a filing contradicts the figure on the screen,
in the list and on the page. The note follows every metric that reads
`net_income`, with no list of metrics to maintain. A second concept is one
registry line and a run.

**Harder.** Two contracts, a schema and a registry field move for at most 196
marks at the last pass. Every existing store is refused, and a new one takes
hours to fill. A mark can worry a reader about a figure that is right, so its
words matter.

**Left as it is.** A filer with discontinued operations that tags only
`NetIncomeLoss` is still read as if it had none, as `candidate-choice.md`
already says. Two tags that disagree across two filings are not noted, since
only the filing that set the value is read.

**Expensive to reverse.** The contract versions are frozen once published, and
removing the note is another schema version and another run. The mark in the
registry is one line.

### What the fixtures hold

**One golden `expected` moves:**
`fixtures/normalize/a-filer-that-changed-its-fiscal-year/expected`, in 13
`net_income` lines, each gaining what is kept beside it. No amount, rule or
accession on them moves.

| Line | Period | The value | Kept beside |
| ---: | :--- | ---: | ---: |
| 527 | 2022-05-01 to 2023-04-30 | −5437607 | −5453109 |
| 2015 | 2023-05-01 to 2023-12-31 | −949130 | −1251723 |
| 3298 | 2024-01-01 to 2024-03-31 | −1418206 | −1418980 |
| 3691 | 2024-01-01 to 2024-06-30 | −2895647 | −2897309 |
| 3876 | 2024-01-01 to 2024-09-30 | −4792265 | −4995857 |
| 4005 | 2024-01-01 to 2024-12-31 | −7682714 | −26023028 |
| 4861 | 2024-04-01 to 2024-06-30 | −1477441 | −1478329 |
| 5615 | 2024-07-01 to 2024-09-30 | −2034144 | −2098548 |
| 6671 | 2025-01-01 to 2025-03-31 | −2850167 | −2849758 |
| 7149 | 2025-01-01 to 2025-09-30 | −12741692 | −12744638 |
| 7226 | 2025-01-01 to 2025-12-31 | −17590392 | −17593968 |
| 8407 | 2025-07-01 to 2025-09-30 | −5781324 | −5782641 |
| 8875 | 2026-01-01 to 2026-03-31 | −4338495 | −4338500 |

Its `claims` file quotes line 2015 twice, and both quotations move with it. The
claims are written first, by hand. The other 16 `expected` files hold: no other
company facts document carries the exact element, and the registry version
renders as a word.

## Enforcement

This changes no anchor. It applies anchors 1, 3 and 5, and "Every resolved fact
records where it came from and which rule set it."

**What would read it:**

- **`contracts`** freezes v4 and v6, and the contracts crate's tests compare
  its names with them.
- **`registry`** refuses `kept_beside` on an `exact` entry, stated twice, or
  other than a bare true, with a planted case for each.
- **`fixtures`:** the 13 lines above.
- **Normalize's tests:** a marked stand-in kept; an unmarked one not; nothing
  kept where the stand-in set the value or the concept is `Unknown`.
- **Analyze's tests,** over the three invented companies: each shape; equal
  figures, and one number spelled two ways, with no note; no figure moved.
- **Store's tests:** the note round-trips, and a store at v1 is refused.
- **The ranking's tests:** the same places and shares with and without notes.
- **`literals` and `purity`,** unchanged: zero is allowed and nothing is
  linked.

**What no gate sees:**

- **Opposite sign and ten times apart on a real filer.** No fixture holds
  either, unless question 4 is answered yes.
- **That `exact` is the right mark** for `IncomeLossFromContinuingOperations`.
  Still a judgement no gate reads. The decider's question 2 is the nearest
  check.
- **Why two figures differ,** and whether either is right.
- **That a view shows the note, and in fair words.** M7's views have no gate
  yet.

## The implementing tasks, in order

None is queued here. Each is claimable only after the one before it merges.

1. **The mark in the registry.**
   - **Owns:** `registry/concepts/net_income.toml`,
     `crates/normalize/src/registry.rs`, `crates/normalize/src/registry/`,
     `crates/normalize/tests/registry.rs`, `scripts/gates.sh`.
   - **Exclusive:** yes. **Protected:** `scripts/gates.sh`.
   - Nothing reads the mark yet, so no `expected` moves.
2. **The two contracts, and the kept figure.**
   - **Owns:** `contracts/canonical-concepts/`, `contracts/analyze-store/`,
     `crates/contracts/`, `crates/normalize/`, the one golden fixture's
     `claims` and `expected`, `crates/store/` with its schema v2, every place in
     `crates/analyze/`, `crates/corpus/` and `crates/valuation/` that builds or
     matches a read `Value` or an outcome, any benchmark baseline that moves,
     and `docs/adr/README.md` for the superseded sentences.
   - **Exclusive:** yes. **Protected:** `contracts/`, `crates/store/schema/`.
   - Every outcome carries an empty set of notes. The schema moves here because
     store must encode what the contracts carry. One schema version serves both
     this task and the next.
3. **The note in analyze, and on through the ranking.**
   - **Owns:** `crates/analyze/`, `METHOD_VERSION` among it;
     `crates/corpus/src/ranking.rs`; and any test under `crates/corpus/` that
     pins the method version or a ranking's answer.
   - **Exclusive:** no. **Protected:** none.
4. **The tool prints how many scored companies carry each shape.**
   - **Owns:** `crates/corpus/src/bin/pass.rs`.
   - **Exclusive:** no. **Protected:** none.
5. **The owner** starts the run, if question 3 is answered yes.
6. **The views** show the mark, the two amounts and the words. They wait on
   ADR-001 and the shell, and belong to M7's own tasks.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach. It adds a version to two
  contracts and to the schema, each by addition, and changes no anchor, no
  concept's meaning, and no value, state, score or place. Three implementing
  tasks open protected paths, `scripts/gates.sh`, `contracts/` and
  `crates/store/schema/`, and the owner reviews each pull request when it
  comes; accepting this record does not stand for those reviews.
- **The four questions under "For the owner"** were answered by the lead. The
  owner's word of 2026-12-27 is "could you assess the proposals for me and
  make the decisions?", recorded in `sessions/2026-12-27-decider-2.md`, and
  the owner was told each answer in plain words:
  - The list itself carries the mark: yes. A reader choosing from the list is
    the one the figure can mislead.
  - A marked company keeps its place: yes. Setting it apart would remove
    companies whose two figures are both right, and the tool cannot tell
    which those are.
  - One run over the kept documents, into a new store, once this is built:
    yes, planned for, together with any other change waiting then. Starting
    it stays the owner's, on their word at the time.
  - No real filer that shows the case is recorded: not now. It would put a
    filer's name in a public repository for a case invented facts can show.
- **Checked:**
  - Word for word against the files they are quoted from: the two sentences
    of `candidate-choice.md`, the two of `which-filing-sets-the-value.md`,
    and anchor 5's "a smuggled assumption".
  - `registry/concepts/net_income.toml` holds two entries, one `exact` and
    one `stand_in`, as the record has it.
  - The repository holds 17 golden `expected` files.
  - The record's questions 2 and 4, from the second pass's store, by a script
    outside the repository that wrote nothing in it. Question 4: every
    scored filer's `net_income` is set by one of the registry's two entries.
    The 37 that 302 and 2,819 leave out are years of 52 or 53 weeks, which
    the decider's first script measured as 13 months and passed over; they
    are not a third rule. Question 2: of the 302 read from
    `IncomeLossFromContinuingOperations`, the figure equals `pretax_income`
    of the same period in 40 and `operating_income` in 8. Equal to pretax
    income is what a filer charged no tax shows, so the 40 are not by
    themselves a defect.
  - The "at most 196" holds as the record gives it: "equal" in the decider's
    entry is the two compared as numbers, with no tolerance.
  - Question 1 in part: of the 18 scored filers whose `return_on_assets` is
    above 1, 13 hold liabilities above assets and 5 below.
- **Not checked:**
  - How many of the 40 and the 8 are among the 21 and the 8 the record asks
    about, and whether tax is nil in the 40. The planner has the count taken
    before task 1 is queued, as the record recommends.
  - The record's sections on alternatives, consequences and enforcement
    beyond their headings, and its count over the fixtures.
  - Any of the 21 filings, read by eye.
- **For the planner:** the implementing tasks are queued in the record's
  order. Tasks 1 and 2 each own a protected path and are worked from a
  session whose root is the task's own checkout, as the ruling in
  `sessions/2026-12-25-decider-1.md` has it. Task 6 waits on ADR-001.
