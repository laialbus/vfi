# 10-QT joins the forms whose facts may answer a period, as the transition report on Form 10-Q, and 10-QT/A follows with it; no rule changes, and no other form is added

- **Status:** Accepted
- **Authority:** Structural, with three questions set apart for the owner (see
  "For the owner")
- **Proposed:** 2026-12-28, by `M7-02`
- **Decided:** 2026-12-28, by the decider, and the three questions by the
  lead on the owner's word of 2026-12-27 (see "Decision review")
- **Touches:** the list of answering forms, `registry/filings.toml`, and
  sentences of the accepted `which-filings-may-set-a-value.md`. No anchor,
  contract, storage schema, setting, method version, gate or protected path
  moves. Nothing is implemented.

  **Superseded,** all in `which-filings-may-set-a-value.md`:
  - "**The list names three forms: 10-K, 10-Q and 10-KT.**" It names four.
  - In part, "10-QT, and any other form, has no source in the repository: no
    record names it and no fixture carries a fact on it." 10-QT has the source
    below. That no fixture carries a fact on it stands, and so does the
    sentence for any other form.
  - In part, "A source on what forms a filer's own reports are filed under is
    missing, and this record names none." For Form 10-Q's transition reports
    it is given below. For any other form it is still missing.
  - In part, "and fails only where it stamps one of the five". The rule now
    also fails to cure a wrong figure stamped 10-QT or 10-QT/A.
  - The example in "If a listed filer files under a form the list lacks, say a
    10-QT, that filing answers nothing." The sentence stands for any form the
    list lacks.
  - In its review, "10-QT is not listed, for want of a source."

  **Left as they stand:** its rule, Rule 2 restated; its `/A` clause; "Rule 3
  stands"; and every sentence of `period-alignment.md`,
  `which-filing-sets-the-value.md` and
  `which-duration-precedes-a-duration.md`.

## Context

`which-filings-may-set-a-value.md` lets only facts on listed forms answer a
period. It left 10-QT out and said why: "10-QT, and any other form, has no
source in the repository: no record names it and no fixture carries a fact on
it". It said how a form comes in: "A form enters the list by a registry edit,
with its source written beside it". Its review left the matter open: "10-QT is
not listed, for want of a source. Task 3's count shows whether any filer files
under it."

**The count.** It is the decider's, from `sessions/2026-12-27-decider-1.md`,
and the worker derived none of it. Over 5,030 company facts documents, 10-QT
was turned away in 25 filings of 25 filers, and 10-QT/A in 1 of 1. One more
count is the decider's, given to the worker with the task and in no entry on
main: of the 25 filers carrying a fact on 10-QT or 10-QT/A, 17 are scored by
the default ranking.

**The ruling,** from the same entry: "10-QT is put to a record. It is the
quarter's counterpart of 10-KT, which the list holds. The planner queues the
amendment as a proposal." That is a ruling and not a source. The count shows
that filers file under the form, and not what the form is.

### The source

Opened and read on 2026-12-28, as `sources-a-task-can-read.md` asks. Each was
read as the printed page.

1. **17 CFR 249.308a(b)**, 4-1-25 edition, pages 297 to 298,
   <https://www.govinfo.gov/content/pkg/CFR-2025-title17-vol5/pdf/CFR-2025-title17-vol5-part249-subpartD.pdf>.
   The section is headed "Form 10–Q, for quarterly and transition reports".
   Paragraph (b): "Form 10–Q also shall be used for transition and quarterly
   reports filed pursuant to §240.13a–10 or §240.15d–10 of this chapter."
2. **17 CFR 240.13a-10**, 4-1-25 edition, pages 174 to 175,
   <https://www.govinfo.gov/content/pkg/CFR-2025-title17-vol4/pdf/CFR-2025-title17-vol4-sec240-13a-10.pdf>.
   - (a): "Every issuer that changes its fiscal closing date shall file a
     report covering the resulting transition period".
   - (c): "If the transition period covers a period of less than six months,
     in lieu of the report required by paragraph (b) of this section, a report
     may be filed for the transition period on Form 10–Q". It "shall cover the
     period from the close of the last fiscal year end". Its statements "need
     not be audited but, if they are not audited, the issuer shall file with
     the first annual report for the newly adopted fiscal year separate
     audited statements of income and cash flows covering the transition
     period."
3. **76 FR 73506, at 73507**, 29 November 2011, the Commission's "Adoption of
   Updated EDGAR Filer Manual",
   <https://www.govinfo.gov/content/pkg/FR-2011-11-29/pdf/2011-30591.pdf>:
   "Submission form types 10–KT, 10–KT/A, 10–QT, 10–QT/A and POS AM can now be
   filed with XBRL documents."

**What the three say, and the one step they leave.** The first two say that a
transition report may be a report on Form 10-Q. The third says that 10-QT is
the name of a form type EDGAR takes, listed beside 10-KT, and that it can carry
XBRL. **None says in a sentence that EDGAR's 10-QT is the transition report on
Form 10-Q.** That is this record's reading, and it rests on:

- the pair 10-KT and 10-QT in the third source, beside the two forms, 10-K and
  10-Q, that the regulations give transition reports;
- the fixture `a-filer-that-changed-its-fiscal-year`, whose 10-KT reports a
  transition period, one of eight months, as the regulation has a report on
  the annual form do.

Two public pages of data vendors say it outright. They are secondary, so by
`sources-a-task-can-read.md` they are not cited. The EDGAR Filer Manual is
where a primary statement would be. It is on the SEC's own site, which a worker
does not ask. Count 4 below would test the reading from what the decider
already holds.

## Decision

**10-QT is added to `registry/filings.toml` as the fourth listed form, with
the source above written beside it.** 10-QT/A is then listed by the accepted
clause, "A form that is a listed form with `/A` appended is listed too", with
no entry of its own. Rule 2, Rule 3 and all code stay as they are. A fact on
10-QT is read as a fact on 10-Q is read: nothing prefers it and nothing
discounts it.

The entry:

```toml
[[entry]]
form = "10-QT"
source = "17 CFR 249.308a(b): 'Form 10–Q also shall be used for transition and quarterly reports filed pursuant to §240.13a–10 or §240.15d–10 of this chapter'; 17 CFR 240.13a-10(c): 'a report may be filed for the transition period on Form 10–Q'; 76 FR 73507 names 10-QT beside 10-KT as a submission form type that 'can now be filed with XBRL documents'; read as docs/adr/whether-10-qt-may-answer-a-period.md says"
```

**Why.** The accepted record's own decision, in its title, is that "Only a
filer's annual, quarterly and transition reports and their amendments answer a
period". The owner accepted its first question in the same words, for a figure
"in a filing other than an annual, quarterly or transition report, or a
correction of one". A transition report on Form 10-Q is inside that decision.
Only its source was missing.

### What a fact on 10-QT would answer

This follows from the accepted rules and the code as built. It assumes nothing
of what a 10-QT holds.

- **Which periods.** Rule 2: a filing answers a period "when it carries at
  least one fact on a listed form whose own period is exactly that period". So
  a 10-QT would answer every instant and every duration its facts are dated
  by: the transition period, a comparative period, the last year's closing
  balance, and a whole year, if a fact of it is dated so.
- **A duration that is neither a quarter nor a year.** `period-alignment.md`
  labels none. A fiscal-year change asks for no clause, and the transition
  period "sits in the table at its own length". Under
  `which-duration-precedes-a-duration.md` such a duration is `not_a_year`. It
  is never the year before a year and never enters a series. The default
  ranking reads each company at its latest year, so it never reads one.
- **Where the 10-QT is the latest filing.** Rule 3: the greatest `filed` wins,
  concept by concept, and silence displaces nothing. So its figure replaces an
  earlier 10-K's at every period both state, and a later 10-K's replaces its.
- **The three smaller effects of being listed,** each pinned today by a test
  over unlisted forms in `crates/normalize/tests/history.rs`. The filing's
  cover-page share count is admitted at the instant its period of report ends.
  A concept it reaches no longer takes a silence zero at that period. An
  unreadable `filed` on it stops the filer.

### The cases

*Every filer, accession, date and figure here is invented.* The filer is CIK
9999999904, and an accession is that CIK followed by the suffix given. Its
fiscal year ended on 31 August and now ends on 31 December. The transition
period, 2025-09-01 to 2025-12-31, is 122 days. Figures are in `USD`.

- **10-K**, `-25-000010`, filed 2025-11-14. For the year 2024-09-01 to
  2025-08-31 it states net income 1,000,000. At 2025-08-31 it states assets
  5,000,000 and liabilities 2,000,000. It also states the year before, with
  assets 4,000,000 at 2024-08-31.
- **10-QT**, `-26-000020`, filed 2026-02-13. It states net income 300,000 for
  the transition period and 250,000 for the same months a year before. At
  2025-12-31 it states assets 5,200,000 and liabilities 2,100,000. It repeats
  the 10-K's balances at 2025-08-31.

Each filing also states current assets and current liabilities wherever it
states assets, so that the default ranking can score the filer. At the last
year's end they are the same in every filing.

**A. Only the 10-QT states the transition period.**

| what | today | under the proposal |
| --- | --- | --- |
| net income, 2025-09-01 to 2025-12-31 | no such period | 300,000, the 10-QT |
| net income, 2024-09-01 to 2024-12-31 | no such period | 250,000, the 10-QT |
| assets, 2025-12-31 | no such period | 5,200,000, the 10-QT |
| assets, 2025-08-31 | 5,000,000, the 10-K | 5,000,000, the 10-QT |
| the year the ranking reads, and its three figures | the year to 2025-08-31 | the same |

In the fourth row the figure stands and the filing it names moves. The
transition period also gets a `return_on_assets` of its own, 300,000 over
5,100,000. It is four months' profit over a full balance. It is stored at a
four-month duration, and the ranking never reads it.

**B. The 10-QT restates the last year.** As A, but the 10-QT states
liabilities 2,500,000 at 2025-08-31, and net income 950,000 for the year to
that day.

| what | today | under the proposal |
| --- | --- | --- |
| net income, the year to 2025-08-31 | 1,000,000, the 10-K | 950,000, the 10-QT |
| liabilities, 2025-08-31 | 2,000,000, the 10-K | 2,500,000, the 10-QT |
| `return_on_assets` at that year | 0.222… | 0.211… |
| `liabilities_to_assets` at that year | 0.4 | 0.5 |

Today's figures here are the wrong answer that looks right which the accepted
record named as the cost of a missing form.

**C. The next annual report follows.** As A, and a 10-K, `-27-000040`, filed
2027-02-26, states net income 1,200,000 for the year 2026 and 310,000 for the
transition period, with assets 6,000,000 at 2026-12-31. It states no balance at
2025-12-31. The source lets a filer do that: under 240.13a-10(c) a separate
balance sheet at the end of the transition period goes in that report "only if
the audited balance sheet as of the end of the fiscal year prior to the
transition period is not filed".

| what | today | under the proposal |
| --- | --- | --- |
| net income, the transition period | 310,000, the later 10-K | 310,000, the later 10-K |
| assets, 2025-12-31 | no such period | 5,200,000, the 10-QT |
| `return_on_assets` at the year 2026 | absent: its opening balance is missing | 0.214… |
| the default ranking | listed apart, over `return_on_assets` | scored |

If the 10-K, or any later 10-Q, states the balance at 2025-12-31, the filer is
scored today too.

**D. The amendment.** As A, and a 10-QT/A, `-26-000030`, filed 2026-03-20,
states net income 305,000 for the transition period.

| what | today | under the proposal |
| --- | --- | --- |
| net income, the transition period | no such period | 305,000, the 10-QT/A |
| assets, 2025-12-31 | no such period | 5,200,000, the 10-QT |

**E. The 10-QT dates a second year. This costs the filer its place.** As A, and
the 10-QT also states net income 1,050,000 for 2025-01-01 to 2025-12-31.

| what | today | under the proposal |
| --- | --- | --- |
| the year to 2025-08-31 | a year | `overlaps_another_year` |
| 2025-01-01 to 2025-12-31 | no such period | `overlaps_another_year` |
| the default ranking, as of 2026-06-30 | scored at the year to 2025-08-31 | listed apart: read at the year to 2024-08-31, out of date |

That is the accepted year rule doing what it says: "A stray year-long span that
reaches a history costs the real years it overlaps." It treats a 10-Q the same
way today. It gives an absence and never a wrong figure. Whether a real 10-QT
dates such a year is not known (count 3).

**F. A listed filing of the same day.** As B, with net income for the year left
out, and a 10-K/A, `-26-000050`, also filed 2026-02-13, states assets
5,000,000 and liabilities 2,100,000 at 2025-08-31. Today the 10-K/A sets both.
Under the proposal the two filings tie on `filed`, and neither form is the
other's with `/A` appended. So neither concept has a value there, and the filer
is listed apart.

**How the figures were got.** A scratch test in a copy of main at `962ec27`,
outside the repository, built these facts. It ran `normalize`, `analyze` and
`rank` under the committed registry, and under a copy holding the entry. Two
invented filers with the same facts were ranked, since a ranking of one scores
nobody. Nothing of it is committed.

### What pins today's answer

- **One test:** `a_form_is_listed_where_an_entry_or_its_amendment_names_it` in
  `crates/normalize/tests/registry.rs`, which holds that 10-QT and 10-QT/A are
  not listed. In the copy, with the entry written, every other test of
  `vfi-normalize` and `vfi-corpus` passed and this one failed.
- **No other test, comment or header names 10-QT.** A search of `crates/`,
  `scripts/`, `registry/`, `benchmarks/` and `docs/layout.md` finds that test
  alone. The list's own header in `registry/filings.toml` stays true.
- **No golden `expected` moves.** In the copy, the golden target of normalize
  passed, 16 tests of 16. Sixteen is its count of tests: the fixtures are 5
  under `fixtures/normalize/` and 12 under `fixtures/fetch/`. Fetch reads no
  registry. The accepted record says why nothing could move: every `form` in
  the committed facts is 10-K, 10-K/A, 10-KT, 10-Q or 10-Q/A, and the
  registry's digest is rendered as a word.
- **No baseline moves.** In the copy, the benchmarks of normalize and corpus
  stayed inside their committed baselines. Store's was not run: `vfi-store`
  reads no registry.
- **The `registry` gate** passed in the copy with the entry as written above.

### What it costs, and what reaches the stored results

**The registry's digest changes, so every value names other bytes.** By the
accepted record every history is then unequal to the stored one, and every
filer a run reaches is written again, moved or not. A resume across the change
is refused. No request to EDGAR is added.

**It reaches the store through a run over the kept documents.** The decider's
entry counts 5,033 company facts documents kept, so a pass that asks EDGAR
would work too but is not needed. Either is the owner's to start.

- **What such a run may claim,** from "Stale, and what a run over kept
  documents may claim" of `what-a-pass-keeps-of-what-it-retrieves.md`:
  "results as of the day each document was retrieved, and nothing newer." The
  documents are those of the pass of 2026-12-25 to 2026-12-27.
- **Its time is not measured.** This record estimates none.

### What is not known, and what would tell it

Each is a count the decider can take from the kept documents and the two
stores, with no request to anyone. They are put to the decider, and this record
does not wait for them.

1. Of the 25 filers, and of the 17 scored, for how many would a figure at the
   year the ranking reads change?
2. Of the 25, for how many would a period appear that has no value today?
3. How many of the 17 would leave the ranking, by case E or case F? How many of
   the other 8 would enter it, by case C?
4. In how many of the 25 filings is the period the filing reports, the one
   ending on its `report_period_end`, under six months long? The reading of
   the source expects all of them. A filing that is not is a filing to look at
   before the entry merges.

Nothing recorded holds a fact on 10-QT, so its rule is shown on invented facts
alone.

### The forms this does not add

The decider's entry counts two other periodic forms turned away: 20-F, 288
filings of 71 filers, and 40-F, 80 of 20. Where a company the gate admits once
filed its annual reports under one of them, those filings answer nothing. The
years only they state have no value in the tool, and its history starts later
than its filings do.

`GOALS.md` puts out of scope "no foreign private issuers filing 20-F". Whether
a company that has since moved to 10-K should keep its earlier years is scope,
and so the owner's. This record decides nothing on it and proposes no change to
`GOALS.md`.

### For the owner

**What this is about.** Most companies close their books on the same day every
year. When one changes that day, a gap of a few months is left between the old
year and the new one, and the company files a report on the gap. If the gap is
under six months, that report may be a short one, on the form used for
quarters. The SEC's system calls it a "10-QT". The tool ignores it today,
because nobody had written down what it is. This record does, and proposes
that the tool read it like any other quarterly report.

**What the default list shows for a company that filed one:**

- **Today:** the company at its latest full year, from its other reports. If
  the 10-QT corrected a figure of that year, the list still shows the old one.
  If only the 10-QT gives a balance the new year starts from, the company is
  left off the scored list.
- **After the change is merged and before a new run:** exactly the same. The
  list shows what the last run saved.
- **During that run, if you stop it partway:** companies it has reached show
  the new reading, the rest the old.
- **After that run:** still the latest full year, never the gap itself, now
  with any correction the 10-QT made. Most such companies may show no
  difference; nobody has counted. A few could move between the scored list and
  the companies listed apart, in either direction.

At most 25 companies of about 5,000 are touched, and 17 of them are on the
scored list now.

**Three questions.** None holds up the code.

1. **When should the run that applies this be started?** *Recommendation: not
   for this alone.* Let it wait for the next correction that needs a run, and
   do both at once. Waiting costs up to 25 companies staying as they are.
   Running now costs time on your machine that nobody has measured, likely
   hours. Working from the reports already saved, it asks the SEC for nothing.
2. **Should a real company's 10-QT be recorded as a test the project keeps?**
   Only you can choose the company and ask the SEC. *Recommendation: not now,*
   as you answered for the last such question. The rule is the one already
   used for quarterly reports. If the decider's counts show a company leaving
   the list, that would be the reason to record one.
3. **Should a company that used to file as a foreign company, and now files as
   an American one, keep its earlier years?** They are blank today.
   *Recommendation: leave it so for now.* Your scope note leaves those reports
   out, and the tool has never been checked on them. Saying yes would need a
   record of its own.

### The tier, part by part

- **A registry entry with its source: Routine by itself.** The accepted record
  lets a form in "by a registry edit", which "is itself the record of the
  change".
- **Superseding sentences of a Structural record: Structural.** This is what
  sets the tier.
- **No protected path is opened.** `scripts/gates.sh` reads the entry as it
  stands. `registry/`, `crates/normalize/tests/` and `docs/adr/README.md` are
  not on the protected list.
- **Not Constitutional.** Anchor 5 holds: the form carries its source.
  "Normalization is data, not code" holds: the change is one entry of data. No
  gate, tier or scope moves.
- **The owner's alone:** starting a run, asking for a recording, and scope.
  Those are the three questions.

### The implementing tasks, in order

None is queued here.

1. **The entry.**
   - **Owns:** `registry/filings.toml`, the entry above;
     `crates/normalize/tests/registry.rs`, where 10-QT and 10-QT/A move to the
     listed forms of the test named above;
     `crates/normalize/tests/history.rs`, cases A to F at the periods and
     concepts normalize settles, figure and accession; `docs/adr/README.md`,
     one row for each sentence superseded in the Touches line, six.
   - **Exclusive:** no, but ordered against any task owning one of those files.
     **Protected:** none.
   - **Moves nothing else.** No `expected` and no baseline. If one moves, the
     task stops.
2. **The owner** starts a run (question 1). **The decider** then compares the
   two stores for the 25.

## Alternatives

- **Leave 10-QT out.** Nothing to build and no run owed. Rejected: the accepted
  decision already admits transition reports, a source now exists, and case B
  leaves a superseded figure standing with nothing on it to show so.
- **Wait for a source that says "10-QT" and "transition report" in one
  sentence.** Its merit is that no step is left to a reading. Not taken: the
  regulation and EDGAR's own list leave one step, and count 4 can test it. If
  the decider holds that a source must say it whole, the record should be
  deferred until someone may open the EDGAR Filer Manual. That is the fact
  missing, and nothing else is.
- **List 10-QT, but let it answer only the transition period.** It would
  prevent cases E and F. Rejected: it asks which period a filing is about and
  ranks filings by form, both of which `which-filing-sets-the-value.md`
  refuses. It would also throw away case B's correction.
- **Prefer the later audited figure over the 10-QT's.** Not needed: the first
  annual report is filed later, and where it states the period Rule 3 already
  takes it, as in case C.
- **Add every periodic form at once, 20-F and 40-F among them.** Rejected: that
  is scope, and no source for them was sought.

## Consequences

**Easier.** A company that changed its year end by less than six months has its
transition period, as one that changed by more has through 10-KT. A correction
a 10-QT makes to the last year is taken.

**Harder.** A 10-QT can take a company off the scored list, by cases E and F.
A wrong figure in a 10-QT now stands until a later filing states another.
Figures from a 10-QT may be unaudited, as a 10-Q's may, and nothing on a value
says so but the filing it names.

**Expensive to reverse:** little. Taking the entry out is one edit and one more
run over documents that are kept.

## Enforcement

This changes no anchor. It applies anchor 5, since the form carries its source.

**What reads the entry:**

- **The `registry` gate:** that the entry has a form and a source, that the
  form is named once and does not end in `/A`.
- **The registry loader,** the same, before any run.
- **`tests`:** the changed test in `crates/normalize/tests/registry.rs`, and
  the cases in `crates/normalize/tests/history.rs`.
- **`fixtures` and `benchmark`:** they hold that nothing recorded moves. No
  fixture shows the entry doing anything.
- **The pass's count of filings turned away:** 10-QT and 10-QT/A leave it after
  the next run. It is printed, and no gate reads it.

**What no gate sees:**

- that the source says what the entry says it does, or that 10-QT is the
  transition report on Form 10-Q. The gate asks only that a source is written;
- a 10-QT that dates a year overlapping the filer's own (case E), beyond the
  absence it leaves;
- a wrong figure in a 10-QT, as for any listed form;
- that a run has been made since the entry merged. Each stored value names its
  registry version, and nobody is told that it is an old one.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach. It adds one entry to the
  registry's list with its source, and supersedes sentences of one Structural
  record, each named. No anchor, contract, schema, method version, gate or
  protected path moves. The three questions under "For the owner" were
  answered by the lead, on the owner's word of 2026-12-27 that the lead
  assess the proposals and decide, recorded in
  `sessions/2026-12-27-decider-2.md`, and the owner was told each answer in
  plain words:
  - The run that applies this is not started for this alone: it waits for
    the next correction that needs a run. Starting any run stays the
    owner's.
  - No real filer's 10-QT is recorded: not now.
  - A filer that once filed 20-F or 40-F keeps those years blank. Nothing
    changes, and the question stays the owner's to raise, as scope.
- **Checked:** from the kept documents of the second pass and its ranking,
  by scripts outside the repository that wrote nothing there.
  - **Count 4, and the reading holds.** 26 filings carry a duration fact on
    10-QT or 10-QT/A, of 25 filers. Every one of the 26 states a duration of
    183 days or fewer ending at its latest end. Four also state a longer one
    ending the same day, which a count to date beside the period explains
    and no reading of the source forbids.
  - **Count 3 in part.** Five of the 25 filers have a 10-QT that states a
    duration of about a year. In none of the scored ones does that year end
    after the year the ranking read. So no scored filer leaves the ranking by
    a later year the 10-QT alone states.
  - The three passages the entry's source quotes are in the record as the
    worker read them; the decider opened none of the three.
- **Verdict and why:** Accepted. The accepted record already decides that a
  filer's transition reports answer a period, and the owner accepted that in
  those words. Only the source was wanting. The regulations describe the
  report, the notice names the form type beside 10-KT, which the list holds,
  and every one of the 26 filings the corpus holds is dated as the
  regulations have such a report dated. The step the sources leave is small
  and is now tested on what the corpus holds.
- **What would have changed it:** a 10-QT in the corpus whose own period ran
  past six months with no shorter one beside it; or a scored filer that the
  entry would take out of the ranking. Neither was found.
- **Not checked:** counts 1 and 2, which need the rule run both ways; the
  cases after the first; whether any of the eight unscored filers would
  enter the ranking.
