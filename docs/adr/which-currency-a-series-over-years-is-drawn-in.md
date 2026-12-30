# A line of years shares one scale where one currency code holds every figure in it that is not zero; a zero never keeps a line from being drawn; and analyze says a figure per share's code from the amounts at the figure's own period

- **Status:** Accepted
- **Authority:** Structural for the rule and for what analyze would offer in
  public. Two readings of `GOALS.md` and one of `ANCHORS.md` are the owner's,
  whatever the tier (see "The tier, part by part")
- **Proposed:** 2026-12-30, by `M7-88`
- **Decided:** 2026-12-31, by the owner for the three questions under "For
  the owner" and by the decider for the rest (see "Decision review")
- **Touches:** which series `vfi_analyze::places` places; one new public
  function of `vfi-analyze`; and what the placing hands back, by addition. No
  anchor's words, contract, storage schema, gate, dependency, setting,
  constant or stored figure moves. `METHOD_VERSION` and `RANKING_VERSION`
  stay, and no store is filled again. Nothing is implemented.

  **Superseded in part,** each sentence only as said here:
  - `what-each-view-shows-and-how-it-is-laid-out.md` (the views record;
    Structural in this part), under "A trend": "**A series in more than one
    currency is not placed.**" and "where the years differ it hands back a
    reason and no place." Both stand for figures that are not zero. A zero is
    no longer a year that differs.
  - `sessions/2026-12-29-decider-1.md`, the lead's ruling on that Structural
    part: "**A figure handed no currency code, beside figures handed one,
    differs from them,**" stands for a figure that is not zero and ends for a
    zero. "A series none of whose figures is handed a code is placed." stands
    for figures that have no currency, such as a ratio, and for zeros. It ends
    for amounts of money whose currency is not known.

  **Met, and ended by their own words:**
  - The views record: "How a figure per share is shown to be in one currency
    across years is the implementing task's to show from the history, or to
    stop on."
  - `sessions/2026-12-30-decider-6.md`: "**The four per-share metrics are left
    unplaced,** as the task allows, since analyze's written figure carries no
    currency for them." The written figure still carries none.
  - `figures-in-two-currencies-without-a-price.md` (the two-currencies
    record), under "Left open": "Over a change, two years of one metric are in
    two currencies." and "labelling it is M7's". It is not superseded. This
    record applies its rule to a drawing.

## Context

**What asks for it.** The first sentence above from the views record; and from
`sessions/2026-12-30-decider-6.md`: "a year set by silence beside years read
leaves a series undrawn, so a company that began to pay a dividend has no
drawing of it, which goes with the proposal on a figure per share".

**Two different things are undrawn today,** and they are easily taken for one.

- **Four figures analyze works out,** each written in a currency per share:
  `discounted_cash_flow_value_per_share`, `dividend_discount_value_per_share`,
  `graham_earnings_buying_point` and `graham_working_capital_buying_point`.
  They are undrawn for every company. `crates/boundary/src/company.rs` does
  not ask: "`places` was not asked for this series, since nothing held says
  which currency each of its figures is in."
- **The dividend per share itself is not one of the four.** It is a line of a
  statement, `dividends_declared_per_share`, read from a filing with its code.
  It is drawn today for a company whose every year was read in one code. It is
  undrawn where any year was set by silence and another was read.

**Why the second happens.** In `company.rs`, `amount` hands back the tags a
value was read from, "of which there are none where it was set another way":

```rust
SetBy::Asserted { .. } | SetBy::Silence { .. } => &[],
```

With no tag there is no code, and `placed` in
`crates/analyze/src/arithmetic/places.rs` asks `codes.any(|code| code != first)`
of every figure, a zero among them.

**The two sentences that disagree.** The two-currencies record, Accepted:
"**A zero** is the same amount in every currency, so no code is needed. A
`Value` a silence reading supplied is always zero, so it passes." The ruling of
2026-12-29: "Not known is not the same." The first was written for metrics and
the second for drawings. For a zero they give opposite answers.

**What a silence zero is.** `contracts/canonical-concepts/v4.toml` has, of a
silence reading of zero: "the period's facts carry nothing this concept
resolves from, and the concept is a Value of zero". For
`dividends_declared_per_share` it applies when "the period's facts are silent
on this concept and on dividends_paid alike".
`canonical-concepts-open-questions.md` says what it costs when wrong: "a filer
that pays, and for which neither member resolves, reads as a filer that pays
nothing." So such a zero is a rule's answer and not a filing's statement.

**What an assertion is.** A value that a rule of the registry states for one
filer and period. By the same contract it carries "no tag". No file under
`registry/` holds one today: every `form` of a rule there is `tag`, `sum` or
`difference`.

### The four, read from their files

Each file is under `crates/analyze/src/metrics/`.

| Metric | The amounts of money its figure is made of | Asks that they share a currency? | What the history can hold of each one's currency |
| :--- | :--- | :--- | :--- |
| `discounted_cash_flow_value_per_share` | Operating cash flow and capital expenditure of the year; short-term debt, long-term debt, cash and short-term investments at the year's open and close | **Yes:** `in_one_currency(&[&read_at(computing, &DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE)])?;` | Read, with a code for each tag, or asserted, with none. Short-term investments alone can also be set by silence, as zero |
| `dividend_discount_value_per_share` | The dividend per share of each year of the window, five at the preset | **Yes:** `in_one_currency(&[&read_at(&year)])?;` | Read, asserted, or set by silence as zero |
| `graham_earnings_buying_point` | One: diluted earnings per share of the year | **No. It reads one amount and asks nothing.** The two-currencies record: "**Cannot.** One amount times a multiple from a setting." | Read or asserted. Silence gives no amount here. An amount read from tags of two codes is not refused |
| `graham_working_capital_buying_point` | Current assets and current liabilities at the instant | **Yes:** `in_one_currency(&[&read_at(computing, &GRAHAM_WORKING_CAPITAL_BUYING_POINT)])?;` | Read or asserted. Silence gives no amount here |

The first and the last also read a count of shares, which has no currency.
That silence gives a zero for the two dividend lines and short-term
investments alone is from the `silence` field of each concept in the contract.

## Decision

### The rule for any line of years

Drawing years on one scale compares them, and the two-currencies record has
"Adding, subtracting, averaging or comparing two amounts joins them". So the
accepted rule for a group of amounts is the rule for a drawing:

> A series of amounts of money is placed where one code holds every figure in
> it that is not zero. A code holds a figure where the figure carries at least
> one currency code and every code it carries is that one, character for
> character. A zero is asked nothing, however it was set. Otherwise the series
> is in more than one currency, or not shown to be in one, and is not placed.
> A figure with no currency, a ratio or a count of shares, is asked nothing.

| A figure in the series | Which sentence stands | What follows |
| :--- | :--- | :--- |
| A zero set by silence | "**A zero** is the same amount in every currency, so no code is needed." | Placed on the zero line, beside figures in any one code |
| A zero read in another currency, or asserted | The same | The same |
| An amount asserted that is not zero | "Not known is not the same.", and the two-currencies record's "**An asserted non-zero `Value`** states no code. A group that holds it fails" | The series is not placed, even where every year is asserted |
| An amount that is not zero, read from tags of two codes | "is held by no code" | The series is not placed |

**Why a zero passes.** No rate of exchange changes nothing into something, so
its place, on the line, is right in any currency. "Not known is not the same"
guards against drawing an amount at a wrong height. A zero has one height.

**What is still told.** A zero that no filing states is drawn on the line and
**marked as not stated**, with the engine's words for a value set by silence,
which M7-86 has queued. A year with a stated zero, a year taken as zero and a
year with no amount are three things a reader can tell apart. The
history handed beside the drawing already says which way each amount was set,
so nothing new crosses for it. Whether such a year is drawn as zero at all is
a reading of `GOALS.md`, and the owner's (question 1).

**What the drawing says of its currency.** A placed series hands back the one
code that holds it, or that it has none, so a view can name the money its bars
are in and choose nothing.

### Where a figure per share gets its currency

**Analyze says it from the history.** One new public function is handed a
metric's name and the row of the history at the period its figure is stated
at. It answers with the one code that holds every amount of money, not zero,
that the metric's entry lists among its inputs at that row; or that none does.
`vfi-boundary` hands that answer to the placing with the figure, and the rule
above does the rest. The boundary already finds that row for a statement's
line, by equality of periods.

**One row is enough,** though two of the four read other rows. A figure of
theirs exists only if the amounts at its own period include one that is not
zero, and only if the whole group shares that one's code:

| Metric | Why an amount at its own row is not zero | Why its code is the whole figure's |
| :--- | :--- | :--- |
| `discounted_cash_flow_value_per_share` | It declines unless operating cash flow less capital expenditure is above zero (`NON_POSITIVE_FREE_CASH_FLOW`), so the two are not both zero | It declined already if any balance at either instant was in another code |
| `dividend_discount_value_per_share` | It declines where the computing year's dividend is zero (`ZERO_DIVIDENDS_DECLARED_PER_SHARE`) or any is negative | It declined already if any year of the window was in another code |
| `graham_earnings_buying_point` | It declines at zero and at a loss | It is the only amount. If it was asserted, or read in two codes, the answer is that no code holds it |
| `graham_working_capital_buying_point` | It declines unless current assets less current liabilities is above zero | It declined already if the two disagreed |

So no window, no setting and no second derivation is needed to say it. A test
holds that this is so (see Enforcement). The rule of declining came with
method versions 3 and 4, `METHOD_VERSION` is 8, and the storage schema in use
was published under 7. *Inferred* from the history of `method.rs` and of the
schema: no store today's code opens holds a figure from before the rule.

**Nothing arbitrary enters.** No rate, constant, preset or rule of thumb is
used. The one comparison is of codes the filings state. The answer is worked
out when the drawing is, and is kept with no result.

### Worked by hand

Every company and amount here is invented. A drawing is 20 steps fine, so one
step is worth the greatest amount divided by 20, and a bar's height is its
amount divided by that, to the nearest whole step with a tie away from zero.
"Silent" is a zero no filing states. The three ways for the four figures per
share are **H**, analyze says it from the history; **C**, the contract carries
it; and **U**, they stay undrawn. For a zero, **Z** is the rule above, and
**G** leaves a gap at a silent year, as though it were an absence, and keeps
the rest of the rule. "Drawn today" means that the engine places the line: no
view shows a trend yet.

**1. A company that began to pay.** Dividend per share, read in USD.

| Year | 2020 | 2021 | 2022 | 2023 | 2024 |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Dividend | 0, silent | 0, silent | 0.20 | 0.30 | 0.50 |
| Today | undrawn | undrawn | undrawn | undrawn | undrawn |
| Z | 0, marked | 0, marked | 8 | 12 | 20 |
| G | gap | gap | 8 | 12 | 20 |

A step is 0.50 / 20 = 0.025. Then 0.20 / 0.025 = 8, 0.30 / 0.025 = 12 and
0.50 / 0.025 = 20. H, C and U are about the four figures alone: they change
nothing here, nor for the dividends of cases 2 and 4.

*Its dividend discount value,* with every year from 2016 to 2021 silent. At
the presets the value is the mean of five dividends × 1.02 / (0.0802 − 0.02),
which is the mean × 16.9435. 2020 and 2021 have no value, their own dividend
being zero.

| Year | Mean of five | Value | Steps under H or C with Z |
| :--- | :--- | ---: | ---: |
| 2022 | (0 + 0 + 0 + 0 + 0.20) / 5 = 0.04 | 0.678 | 0.04 / 0.20 × 20 = 4 |
| 2023 | (0 + 0 + 0 + 0.20 + 0.30) / 5 = 0.10 | 1.694 | 0.10 / 0.20 × 20 = 10 |
| 2024 | (0 + 0 + 0.20 + 0.30 + 0.50) / 5 = 0.20 | 3.389 | 20 |

Each year's code is that of its own dividend, USD. Today, and under U, none is
drawn.

**2. A company that stopped.** 0.50, 0.40 and 0.10, read in USD, then two
silent years. A step is 0.025. Today: undrawn. Z: 20, 16, 4, 0 and 0, the last
two marked. G: 20, 16, 4 and two gaps. If filings state the two zeros in USD,
the line is drawn today and under every way: 20, 16, 4, 0 and 0, with no mark.
Of its dividend discount value, the two years with no dividend have none under
any way.

**3. A company that changed its reporting currency.** C$1.00 and C$1.00, then
US$0.80, US$0.84 and US$0.88. Undrawn today and under every way, for the
dividend and for the four figures. The amounts are still shown as numbers. The
rule must refuse this: drawn as though one currency, a step would be 0.05 and
the bars 20, 20, 16, 17 and 18, a cut. Say one Canadian dollar always bought
0.75 US dollars. The first two years are then US$0.75, and the dividend rose
every time it moved.

**4. A year of zero read in the other currency.** A filing states C$0 for
2021. Later filings state US$0.25, US$0.40 and US$0.50. Today: undrawn, as two
currencies. Z and G: C$0 is US$0 at any rate, so 0, 10, 16 and 20, with a step
of 0.025. The zero carries no mark, since a filing states it. If 2021 were
C$0.01, the series would be undrawn, as in case 3.

**5. One figure per share over five years.** Graham's earnings buying point,
at the preset, where his multiple is 7. Diluted earnings per share, read in
USD: 2.00, 2.50, 1.25, 3.00 and 4.00. The points are 7 times each.

| Year | 2020 | 2021 | 2022 | 2023 | 2024 |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Point | 14.00 | 17.50 | 8.75 | 21.00 | 28.00 |
| Today, and under U | undrawn | undrawn | undrawn | undrawn | undrawn |
| H or C: point / 1.40 | 10 | 12.5, so 13 | 6.25, so 6 | 15 | 20 |

A step is 28.00 / 20 = 1.40. *With one year a loss,* that year has no point
and leaves a gap, and the other four are drawn. *With one year's earnings
asserted,* no code holds that year and the series is undrawn under H and C.

**6. The other two figures, for one year.**

- *Working capital buying point.* Current assets of US$900, current
  liabilities of US$400, 10 shares: 500 × 2 / 3 / 10 = 33.33. Both amounts are
  at its own row, and its code is USD. With the liabilities in C$ it is
  already absent, and leaves a gap.
- *Discounted cash flow value.* Operating cash flow of US$1,000 and capital
  expenditure of US$200 leave 800, above zero, so the year's own row gives
  USD. With one debt in C$ the figure is already absent.

**7. What no way catches: a share split.** A dividend of 1.00 a share in 2020
and in 2021. In 2022 each share becomes two, and 0.50 is paid on each: the
same money to every owner. Where no later filing restates 2020 and 2021, the
history holds 1.00, 1.00, 0.50, 0.50 and 0.50, all in USD, and the bars are
20, 20, 10, 10 and 10. It looks like a cut by half and is none. The engine
places it so today. `dividend-discount-valuation-and-margin-of-safety.md` has the cause:
"A split at year S restates the years the filings after S still quote, and the
older ones keep the old basis." Currency is one condition of a shared scale,
and a share's size is another. This record settles only the first (the
owner's question 3).

## For the owner

**What this is about.** The tool draws a company's history as bars, one for
each year. Bars can be compared only if they are in the same money. The engine
is so strict about this today that it refuses some drawings it could safely
make. A company that began paying a dividend three years ago has no drawing of
its dividend at all, and four estimates of what a share is worth are never
drawn for anyone. This record gives both their drawings and still refuses to
draw Canadian dollars beside US dollars.

1. **When no report says anything about a dividend in a year, may the drawing
   show that year as zero, with a mark that no report states it?**
   *Recommendation: yes.*

   Companies that pay no dividend rarely say so. The tool already takes such a
   year as zero, and already counts it as a year without a dividend. Your goal
   says: "Absent data is shown as absence, with the reason." The question is
   whether this zero is missing data or an answer.
   - **Yes:** you see two marked years at zero and then the bars begin. It is
     the story of a company that started paying. The risk is that the tool
     missed a dividend that was paid. The mark is there to say so.
   - **No:** those years are left as gaps, with the reason. The other years
     are still drawn. A gap claims less, and the drawing no longer shows that
     the tool counts those years as years without a dividend.
2. **May the engine be handed a company's stored amounts back, to say which
   currency a drawing is in?** *Recommendation: yes.*

   Your second rule says: "A later stage never calls an earlier one." You have
   allowed the engine to be handed stored figures back to shorten them, rank
   them and place them in a drawing. This asks the same for the amounts a
   figure was made from. Nothing is worked out again and no number changes.
   - **Yes:** the four estimates can be drawn, with nothing to run again.
   - **No:** they stay undrawn, or every figure is stored with its currency.
     That needs your sign-off and a run over every company, which takes hours.
3. **May a figure per share be drawn over years when the tool cannot tell
   whether the company split its shares in between?** *Recommendation: yes,
   with one sentence beside every such drawing.*

   When a company splits each share in two, the dividend on each share halves
   and nobody is paid less. Older years may still be counted in the old, larger
   shares. The bars then drop by half and look like a cut. The tool cannot see
   this today. The bars the engine already prepares for dividends and earnings
   per share have the same fault, though no screen shows them yet. Your goal asks that every figure explain "where it misleads".
   - **Yes:** you get the drawings, and the sentence says that a sudden halving
     may be a split and not a cut.
   - **No:** no figure per share is drawn, the dividend among them, until the
     tool can see splits. That is a decision of its own.

### For the decider

1. **Is the narrowing of the ruling of 2026-12-29 rightly read, a zero passing
   and an unknown amount not?** Recommended: yes. It keeps "Not known is not
   the same" for every amount that could stand at a wrong height.
2. **Is a series whose every amount is asserted, and not zero, left undrawn?**
   Recommended: yes. It is placed today, as a series handed no code. The
   accepted rule fails such a group, and one rule is better than two. No
   registry file asserts anything, so no company loses a drawing.
3. **Is a figure's code read from its own row, and not by deriving the figure
   again?** Recommended: yes. Deriving again reads the whole group, but needs
   the settings built back from the premises, and no public function does
   that. The table above and a test stand in its place.
4. **Does `graham_earnings_buying_point` stay as it is, asking nothing?**
   Recommended: yes. The two-currencies record has "Where a metric reads it
   alone, or only for its sign, nothing is asked." Asking would move
   `METHOD_VERSION`. The drawing refuses what the metric does not.
5. **Does a placed series hand back its code?** Recommended: yes. Otherwise
   a view would pick one from the tags, which is a choice.
6. **Does no drawing of these reach a person before the words for a silent
   zero do?** Recommended: yes. The task that draws the trends then waits on
   M7-86 as well as on M7-83.

## Alternatives

**The hand-over between stages carries the currency (C).** The strongest
statement: each figure would be stored with its code, and any reader of the
store would have it. It draws exactly what H draws. Rejected for its cost, as
the last contract change shows. An `outcome` of `value` in
`contracts/analyze-store/v6.toml` carries `figure` and `notes`. A third field
is a v7, and the kept hand-over a new schema version; both paths are
protected, so the task is exclusive and needs the owner's label. Its effect on
`METHOD_VERSION` would follow the notes', which moved it. Every store is then
filled again, a run that
`what-a-reader-is-told-where-a-filers-own-tags-disagree.md` puts at "hours, not
minutes", unmeasured. It would store what the history beside it already says.
It is the answer if a ranking comes to need the code, since a ranking reads
stored rows and no history.

**The four stay undrawn (U).** Nothing to build, and nothing wrong is drawn.
The years stand as numbers. Rejected: the history does say the currency, so
the reason a reader is given would not be true.

**A silent year is a gap (G).** It also gives the company that began to pay
its drawing. Not recommended: the vocabulary makes it a `Value` and not an
absence, and the streak counts it. It is the answer if the owner's question 1
is no.

**A silent zero takes its neighbours' code.** Rejected: it states of a filing
what no filing states, and it needs a rule for a zero between two currencies.

**Only the years in the latest currency are drawn, or two drawings side by
side.** This would give case 3 a drawing. Not weighed to an end: the views
record has the series undrawn and the owner accepted that record, and either
way needs a rule for which years are left out. A record of its own if wanted.

**The years are converted.** Rejected in the two-currencies record: "It needs a
rate, a date for the rate, and a source for it".

**The boundary finds the code.** Fewest lines. Rejected: which amounts a figure
is made of is analyze's to know, and `company.rs` says of itself "It works
nothing out."

## The tier, part by part

| Part | Tier, and whose |
| :--- | :--- |
| Which series is placed: a zero asked nothing, an unknown amount refused | **Structural.** It narrows a Structural part of an accepted record and the ruling on it |
| The code of a figure per share, a public function in `crates/analyze/` | **Structural:** "new interfaces" |
| The code a placed series hands back | **Structural,** with the interface it adds to |
| Drawing a silent year as zero; drawing across a split nobody can see | **The owner's:** readings of `GOALS.md` (questions 1 and 3) |
| Handing the history back to analyze | **The owner's:** a reading of anchor 2 (question 2) |
| How a marked zero looks | **Routine,** the view's |
| A contract, the storage schema, a version, a store filled again | **None** as recommended. **Under C, all four:** Structural, on protected paths, with the owner's label |
| An anchor's words, a gate, an allowlist | **None** under any way weighed |

## The implementing tasks, in order

None is queued here. None is exclusive, and none opens a protected path.

M7-83 goes first. It changes what the placing function is handed, every code
an amount's tags carry, and says "Which series is placed does not change".
Task 1 changes that, on the same files.

1. **The rule, in the placing.**
   - **Owns:** `crates/analyze/src/arithmetic/places.rs`,
     `crates/analyze/src/lib.rs`, `crates/analyze/tests/places.rs`,
     `crates/boundary/src/company.rs`,
     `crates/boundary/src/stand_in_corpus.rs`,
     `shell/tests/test_boundary_company.py` and `docs/adr/README.md` for the
     rows this record calls for.
   - **After:** M7-83.
   - **Does:** a zero asked nothing; an amount of money with no code told
     apart from a figure that has no currency; the code handed back. The
     invented corpus gains a company that began to pay, one that stopped and
     one with a zero in the other currency.
2. **The four figures per share.**
   - **Owns:** `crates/analyze/src/metrics/reading/currency.rs`,
     `crates/analyze/src/metrics/mod.rs`, `crates/analyze/src/lib.rs`, a new
     test file under `crates/analyze/tests/`, and the boundary's and the
     shell's three files of task 1.
   - **After:** task 1; M7-82, which owns `reading/currency.rs`; and a yes to
     the owner's question 2.
   - **Does:** the function, its use in `company.rs`, and the end of the state
     `currency_not_shown`.
3. **The sentence about splits.**
   - **Owns:** `crates/analyze/src/catalogue.rs`,
     `crates/analyze/tests/catalogue.rs`, `crates/boundary/src/catalogue.rs`
     and `shell/tests/test_boundary_catalogue.py`.
   - **After:** M7-86, which owns the four, and a yes to the owner's
     question 3.
   - **Does:** one entry, for any series per share, its words from the passage
     on splits quoted in case 7.

**The drawing itself is the views record's task 6.** It would wait on tasks 1
and 3 and on M7-86, show the mark on a silent zero and name the currency. It
need not wait on task 2: the four stay undrawn, with their reason, until then.

## Consequences

**Easier:**

- A company that began or stopped paying a dividend has a drawing of it.
- Four estimates of value can be followed over the years.
- One rule says when amounts share a currency, for a figure and for a drawing.

**Harder:**

- A zero on the line can be one of two things, and a view must mark which.
- Analyze gains a public function that derives no metric.
- A new metric in a currency per share must be shown to have its code at its
  own row, or stays undrawn.

**Expensive to reverse:** little. Nothing is stored. A reader who has learned
to read a marked zero would have to learn a gap.

## Enforcement

It applies anchors 1, 2 and 5 and edits none.

**Which test fails where two currencies come to share a scale.**

- `a_series_in_more_than_one_currency_is_not_placed` and
  `a_figure_handed_no_code_beside_one_handed_a_code_differs_from_it`, in
  `crates/analyze/tests/places.rs`. Neither holds a zero, so both stay as they
  are and neither is loosened. Task 1 adds beside them: a zero of each way of
  being set, in no code and in another, at each place in a series; 0.01 in
  another code, still refused; and amounts of money with no code, refused.
- `test_a_series_in_two_currencies_has_no_place`, over the built module, in
  `shell/tests/test_boundary_company.py`. Task 2 adds the four figures over a
  company that changed currency.

**Which test fails where a figure's code is wrong.** Task 2's goes through
every metric the catalogue states in a currency per share, a later one among
them. For each it works a history in one code and then in another, and holds
that the answer follows. It then puts each amount the figure read, at any
row, in another code alone, and holds that either the figure is absent or the
answer changes. A metric whose code cannot be told from its own row turns it
red.

**What no gate sees.**

- **A split between two years** (case 7).
- **A silent zero that is wrong,** the company having paid. Only the mark says
  that no filing states it.
- **A figure worked out from silent zeros,** as the dividend discount value of
  case 1 is. Its bar carries no mark. Its inputs say so, in the statements.
- **A filing that tags amounts in one currency and states them in another.**
  The two-currencies record: "the tool believes the tags".
- **That a view shows the mark,** until the task that draws it tests for it.

**What was not checked.** No code was run for this record, and no outside page
opened. No store was read, so how many companies gain a drawing is not known.
The heights above were worked by hand, and then again by a short script
outside the repository.

## Decision review

By the decider, not the proposer.

- **Authority:** the owner's for the three questions under "For the owner":
  two readings of `GOALS.md` and one of anchor 2. The decider's for the
  rest, which is Structural. The owner answered in the session on
  2026-12-31: "I accept your recommendations for all 3 questions", to the
  decider's recommendation on each as put to them, which was the record's.
  This review is merged by the owner, and that merge is the signature on
  the readings.
- **The owner's answers:**
  1. **Yes.** A year in which no report says anything of a dividend is
     drawn as zero, with a mark that no report states it. "Absent data is
     shown as absence, with the reason" is read so: the tool already takes
     such a year as zero and counts it, so it is an answer, and the mark is
     its reason.
  2. **Yes.** Analyze may be handed a company's stored amounts back, to say
     which currency a drawing is in. "A later stage never calls an earlier
     one" is read as the owner read it for shortening, ranking and placing:
     nothing is worked out again and no figure changes.
  3. **Yes, with one sentence beside every such drawing.** A figure per
     share is drawn over years though the tool cannot tell whether the
     shares were split in between. The sentence says that a sudden halving
     may be a split and not a cut. "Where it misleads" is met by it.
- **The decider's answers:**
  1. **Yes.** The ruling of 2026-12-29 is narrowed as the record says: a
     zero passes however it was set, and an amount that is not zero and has
     no known currency does not.
  2. **Yes.** A series whose every amount is asserted and not zero is left
     undrawn. No file under `registry/` asserts a value today: every rule
     there is a tag, a sum or a difference.
  3. **Yes.** A figure's code is read from its own row and the figure is
     not derived again. Task 2's test is what holds it, for the four and
     for any metric added later.
  4. **Yes.** `graham_earnings_buying_point` goes on asking nothing about
     currency, and no version moves. The drawing refuses what the metric
     does not.
  5. **Yes.** A placed series hands back its one code, or that it has none.
     A view names the money its bars are in and chooses nothing.
  6. **Yes.** No drawing of these reaches a person before the words for a
     zero set by silence do, and before the sentence on splits does.
- **What the decider checked:** every worked case by hand, and the presets
  they rest on, read on main; all 29 quoted passages of twenty-five
  characters or more, each found on main outside this record; that the
  rules under `registry/` are of three forms and none asserts; in the four
  metrics' files, that the three that read more than one amount ask
  `in_one_currency` before anything else, that
  `graham_earnings_buying_point` does not, and that each declines at zero
  and below as the table under "One row is enough" says, a working capital
  of exactly zero among them.
- **Not checked:** that no store today's code opens holds a figure from
  before the rule of declining, which the record marks as inferred; how
  many companies gain a drawing, since no store was read; and how a marked
  zero looks, which is the view's and the owner's to see.
- **What would have changed it:** a metric of the four whose figure can
  stand while every amount at its own row is zero. Then one row would not
  be enough, and the second way, the contract carrying the code, would be
  the answer.
- **Conditions on the tasks:**
  - **Task 1** shows that every series placed on main is placed the same
    after it, and lists each series that gains a place in the invented
    corpus. It reads the names of the tests it adds beside from main:
    M7-83 renamed `test_a_series_in_two_currencies_has_no_place` to end
    `_and_says_why`, and gave the sentence for a series not drawn.
  - **That sentence is M7-83's,** and says the amounts "are not all known
    to be in one currency". Task 1 holds it true of what is still refused,
    and changes its account where a zero no longer stops a drawing.
  - **Task 2** moves no stored figure and no version, and its test fails
    for a metric whose code cannot be told from its own row.
  - **Task 3's sentence** is listed at the top of its pull request, with
    its origin. It names the terms it uses.
  - **The task that draws a trend** waits on tasks 1 and 3, on M7-83 and on
    M7-86, and its picture goes to the owner: a marked zero, a gap and the
    currency named.
