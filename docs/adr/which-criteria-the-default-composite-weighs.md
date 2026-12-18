# The default ranking weighs return on assets at 2 and liabilities to assets and the current ratio at 1 each, reads no price, scores operating companies and lists every other kind apart, and stands as a preset in `crates/analyze/src/settings/` that is not a setting

- **Status:** Accepted
- **Authority:** Structural, with four choices set apart for the owner (see
  "For the owner")
- **Proposed:** 2026-12-17, by `M6-22`
- **Decided:** 2026-12-18, by the decider, and the four choices by the owner
- **Touches:** a preset ranking in `crates/analyze/src/settings/`, which is
  not a field of `Settings`, and what a first-time user's list shows. No
  contract, schema, gate, edge, setting, constant, method version, ranking
  version or protected path moves, and no stored outcome changes.

  **Superseded:** none.

  **Applied, not superseded:** anchor 5's "A default is an assumption with a
  preset value. It lives in the settings layer with its own stated reason,
  never as a literal buried in the derivation."; the analyze record's "A
  threshold the user applies to stored metrics when screening or ranking is
  not a setting. It is a ranking criterion"; the ranking record's "each
  criterion, its direction and its weight, each with a reason, as a preset in
  the settings layer, as anchor 5 asks of a default"; `canonical-concepts.md`'s
  "M6's default composite must either work with fewer inputs for financials or
  exclude them". Nothing here is implemented.

## Context

GOALS.md's M6: "A default composite works with no price data, using
filing-derived metrics only." `how-a-ranking-scores-and-orders-companies.md`
(the ranking record) leaves the choice to this record, under its method, and
says what it must state, under "The default composite is not chosen here".
`rank` is merged as M6-18 built it (#529).

What is fixed, and not reopened:

- **The method.** A score is the weighted mean of each criterion's share, the
  share of the other scored companies a company beats, a tie counting half. A
  company is read at its latest year, and is scored only where every criterion
  has a figure that can be placed there. Otherwise it is listed apart with
  every reason.
- **Which metrics a ranking may use** is the ranking record's table, held in
  `crates/analyze/src/rank/table.rs`. Metrics 17 to 22 are "**not yet**" until
  task 2 of `returns-over-a-negative-capital-and-retention-at-a-loss.md`
  lands, and that task is not queued.
- **Where a number may stand.** The `literals` gate lets a number other than
  zero and one stand only under `crates/analyze/src/settings/` or
  `crates/analyze/src/constants/`, beside the one `METHOD_VERSION` line.
- **What analyze records with a result** is "the method version, and every
  setting by name with the value used" (`what-analyze-takes-and-returns.md`),
  read off the fields of the one `Settings` type.
- **A ranking's own record.** The answer carries "the request, the as-of date,
  the premises read, `RANKING_VERSION`", so the criteria, directions and
  weights a ranking used are kept with it.
- **The flag the decider left here:** "many debt-free companies will be listed
  apart when debt is a criterion, because their filings do not mention debt
  and the tool does not read silence as zero. The default composite's record
  has to weigh that."

## Decision

### The composite

| # | Metric, as `DERIVATIONS` names it | Better | Weight | Why it is here |
| ---: | :--- | :--- | ---: | :--- |
| 15 | `return_on_assets` | `higher` | 2 | profit: the year's net income over the mean of the total assets the year opens and closes with |
| 6 | `liabilities_to_assets` | `lower` | 1 | safety: how much of what the company owns it owes to others |
| 7 | `current_ratio` | `higher` | 1 | safety: whether what turns into cash within a year covers what falls due within it |

The default has no screen. Its as-of date is the caller's, the day the list is
made, as for every ranking. It names no valuation date.

**It reads no price.** Each of the three is "yes" in the ranking record's
table, and none is a "yes, with a price" metric. None reads a close, so no
company is listed apart for a missing price.

### The reason for each criterion and its direction

One source was opened in this run: Asness, C. S., Frazzini, A. and Pedersen,
L. H., "Quality Minus Junk", *Review of Accounting Studies* 24(1), 2019, the
publisher's version, read from
<https://research-api.cbs.dk/ws/portalfiles/portal/60211462/lasse_heje_pedersen_et_al_quality_minus_junk_publishersversion.pdf>.
Pages are its printed pages. It is the paper the ranking record already reads
for its method.

- **Return on assets, higher.** The paper measures profitability by six
  measures, return on assets among them (page 43), and page 74 defines it:
  "ROA is net income divided by total assets IB/AT." The tool's metric divides
  by the mean of the opening and closing total assets, as
  `figures-in-two-currencies-without-a-price.md` reads it. Of the paper's six
  profit measures, the table lets a ranking use two today: return on assets
  and gross margin. Gross margin needs a gross profit, and "an operating
  filer presenting neither a gross profit nor a cost of revenue leaves this
  unknown, not zero" (`canonical-concepts.md`). One golden filer's gross
  margin reads `input_unknown`, and every bank's `input_not_applicable`. Net
  income and total assets apply to all five kinds in `canonical-concepts` v3.
  The paper's return on equity is metric 17, which waits (below).
- **Liabilities to assets, lower.** The paper's safety is "low leverage
  (LEV)" among others (page 43), and page 75 defines it: "LEV is minus total
  debt (the sum of long-term debt, short-term debt, minority interest, and
  preferred stock) over total assets". The tool's debt reads `Unknown` where
  a filer's facts are silent on it, so debt to equity lists apart every filer
  whose facts never state its borrowings (below). Total liabilities include debt and
  everything else owed, so a company with no borrowings still has a figure.
  The measure is this record's reasoning, standing in for the paper's; the
  direction is the paper's: less owed for each dollar of assets is safer. A
  figure above one, a company that owes more than it owns, reads the right
  way, as the worst. Debt to equity there reads below zero and is listed
  apart.
- **The current ratio, higher.** The paper's safety includes "low bankruptcy
  risk (O-Score and Z-Score)" (page 43). Its O-Score, on page 75, takes 0.076
  times CLCA, as printed, with its sign reversed so that a higher O is safer,
  and "CLCA is current liabilities divided by current assets LCT/ACT." CLCA is
  the current ratio turned over, so a higher current ratio is the safer side.
  The measure itself is chosen here as the plainest form of short-term
  safety the table allows.

### The weights

**Profit counts as much as safety, and the two safety measures share
safety's half.** The paper: "We then average these three quality components to
compute a single overall quality score." (page 42), the components being
profitability, growth and safety, each the average of its own measures' scores
(equations 3 to 6, page 43). This composite has two of the three components,
so each takes half: return on assets 2 of 4, and liabilities to assets and the
current ratio 1 each.

No source gives these weights for these three measures. Applying the paper's
structure to them, and leaving growth out, is this record's reasoning. What
the structure buys: the number of measures a theme happens to have does not
decide how much the theme counts. With equal weights over the three, safety
would count two thirds because it has two measures, and a third safety
measure added later would push it to three quarters without anyone choosing
that.

**Growth is left out.** The table's growth measures are counts and a rate
over years: `earnings_per_share_increase_years` (53) and
`dividend_per_share_increase_years` (52) compare twelve years with the year
before each, so they need thirteen annual reports
(`crates/analyze/src/constants/select_blue_chip.rs`), and
`dividend_growth_rate` (26) needs dividends. A company with fewer years of
reports in the tool is listed apart. The paper also requires history for
growth: "Our tests require at least a five-year history as some of our
variables are five-year growth measures." (page 42, note 11). Over the five
golden filers, 53 is absent for every one (below).

### Which kinds of company it scores

**It scores `operating` companies and lists every other kind apart.** Current
assets and current liabilities apply only to `operating` in
`canonical-concepts` v3, so a `bank`, an `insurer`, a `reit` and an
`investment_company` have no current ratio, by kind, and are listed apart
under `input_not_applicable`. This is the ranking record's second way,
"saying that they are listed apart", and `canonical-concepts.md`'s "exclude
them". A regulated utility is `operating` and is scored. A filer with no kind
resolves its current assets through the attempt, and is listed apart under
`input_unknown` where that fails.

Why not choose criteria every kind has: the two that pass, return on assets
and liabilities to assets, compare balance sheets of different shapes. A bank
is "funded by deposits and borrowings" (`canonical-concepts.md`). Its
deposits are liabilities, though the same record says of them, under
short-term debt, "none of which is a borrowing in the leverage sense". So its
liabilities to assets reads largely how a bank is funded. Run over the worked
example below, the alternative that keeps only these two puts a profitable
bank behind a company that lost money. A ranking of banks and insurers among
themselves is one screen away, as the ranking record says: "A screen for
`current_ratio` absent under `input_not_applicable` picks out the banks and
insurers, so they can be ranked among themselves."

### Debt, and a payout read zero by silence

**No debt criterion.** The flag is answered by leaving debt out. Over the five
golden filers no company has a debt to equity that a ranking can place, at
either date run: four read their debt `input_unknown`, and one has equity
below zero. Liabilities to assets carries safety instead, and placed all five
at 2025-06-30. What it costs: total liabilities are read from one tag, `us-gaap:Liabilities`
(`registry/concepts/total_liabilities.toml`), so a filer that does not tag
that total is listed apart. How many do is not known until a first pass over
the corpus.

**No payout criterion.** `canonical-concepts-open-questions.md` says a payout
that reads zero by silence means "a composite that rewards a low payout would
rank such a filer well". This composite reads no dividend at all, so a
dividend that failed to map moves no score. A user who adds a payout is held
too: the table places the three payouts only above zero, so a zero, from
silence or from a company that paid nothing, is listed apart and never ranked
well. Leaving dividends out of the default is also set apart for the owner
below.

### Which criteria wait on a task not yet merged

**None.** It names none of 17 to 22. All three are marked **Joins** in the
two-currency record, whose last implementing task is merged (#524), and the
ranking ran on them in this run. Until 17 is in the table, return on assets is
the composite's only profit measure, where the paper reads return on equity
beside it. Whether 17 joins the default once it can is a record of its own.

### Where the preset stands

**In `crates/analyze/src/settings/`, a file of its own, and not a field of
`Settings`.** The analyze record says a ranking criterion "is not a setting",
and the ranking record asks for "a preset in the settings layer". Both hold
where the preset stands in the settings directory, outside the `Settings`
type. There the `literals` gate allows its weights, and each criterion's
reason stands beside it as a setting's preset reason does, citing this record.
A caller reads it as it reads `Settings::preset()`. The derivation never does.

**The premises analyze records with each result do not change.** No field is
added to `Settings`, so `Settings::used()` names the same settings and every
hand-over already stored stays under the premises a ranking asks for. A field
would put the composite, which no metric reads, into every result's premises,
and every stored filer would sit under premises no new request names until it
was written again. `METHOD_VERSION` does not move: no figure analyze
computes changes. `RANKING_VERSION` does not move: no rule of the ranking
record changes. Which criteria a ranking used is kept in its answer's request,
so a later change to the preset shows there.

### At work on the five golden filers, with no price

Run with the code at `c9d10c3`, by a throwaway program outside the
repository: each filer under `fixtures/normalize/` through `normalize` under
the committed registry, then `analyze` with no price under
`Settings::preset()`, method version 6, every result handed to `rank` as rows.
Figures are rounded here to four places. **Five filers are a check that the
composite runs, not a measure of the corpus.** Every company scored made a
loss in the year read, so a high place here is not a profitable company.

**As of 2026-12-17,** the day of the run. A latest year must end on or after
2025-01-01.

| Place | CIK, kind | Year to | Return on assets | Liabilities to assets | Current ratio | Score |
| :--- | :--- | :--- | ---: | ---: | ---: | ---: |
| 1 | 0001859199, operating | 2025-12-31 | −1.0435 (0) | 0.4234 (1) | 2.6961 (1) | 0.5 |
| 1 | 0002003750, operating | 2025-09-30 | −0.0356 (1) | 0.8957 (0) | 0.9216 (0) | 0.5 |

Listed apart:

- 0001778784, bank: out of date, its latest year ending 2024-12-31; and the
  current ratio `input_not_applicable`, for current assets and current
  liabilities.
- 0002011954, operating: out of date, its latest year ending 2024-12-29.
- 0002033615, bank: the current ratio `input_not_applicable`, for both.

**As of 2025-06-30,** a date at which every filer's latest year is in date.

| Place | CIK, kind | Year to | Return on assets | Liabilities to assets | Current ratio | Score |
| :--- | :--- | :--- | ---: | ---: | ---: | ---: |
| 1 | 0002003750, operating | 2024-09-30 | −0.0775 (1) | 1.0102 (0.5) | 0.9780 (1) | 0.875 |
| 2 | 0001859199, operating | 2024-12-31 | −0.3897 (0) | 0.8693 (1) | 0.9753 (0.5) | 0.375 |
| 3 | 0002011954, operating | 2024-12-29 | −0.0869 (0.5) | 1.1559 (0) | 0.5215 (0) | 0.25 |

Listed apart: 0001778784 and 0002033615, both banks, the current ratio
`input_not_applicable` for both inputs.

Each share is in brackets. 0002011954, whose equity is below zero, owes more
than it owns and is placed last on liabilities to assets, where debt to equity
would have listed it apart.

### Worked by hand

*Every company and figure here is invented.* Eight companies, each read at a
year to 2025-12-31, ranked as of 2026-12-17.

| Company | Kind | Return on assets | Liabilities to assets | Current ratio | What it shows |
| :--- | :--- | ---: | ---: | ---: | :--- |
| Example Oak Tools | operating | 0.08 | 0.45 | 1.3 | |
| Example Pine Foods | operating | 0.03 | 0.20 | 3.5 | no debt: its filings never mention a borrowing |
| Example Quarry Retail | operating | 0.14 | 0.72 | 1.6 | the most profitable, and the most indebted |
| Example Reed Steel | operating | −0.04 | 0.60 | 0.8 | a loss |
| Example Sorrel Parts | operating | 0.10 | 0.50 | 1.1 | |
| Example Tansy Bank | bank | 0.011 | 0.91 | `input_not_applicable` | a bank: no current assets |
| Example Umber Mutual | insurer | 0.025 | 0.78 | `input_not_applicable` | an insurer: the same |
| Example Vetch Labs | operating | 0.06 | `input_unknown` | 2.0 | its total liabilities could not be read |

Tansy, Umber and Vetch are listed apart, each with its reason. Five are
scored, so each share is a step of a quarter. Pine is scored: its liabilities
to assets is 0.20, what it owes its suppliers. Under debt to equity it would
be listed apart, its debt `input_unknown`.

| Company | Return on assets (×2) | Liabilities to assets (×1) | Current ratio (×1) | Score | Place |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Quarry | 1 | 0 | 0.75 | 2.75 / 4 = 0.6875 | 1 |
| Pine | 0.25 | 1 | 1 | 2.5 / 4 = 0.625 | 2 |
| Oak | 0.5 | 0.75 | 0.5 | 2.25 / 4 = 0.5625 | 3 |
| Sorrel | 0.75 | 0.5 | 0.25 | 2.25 / 4 = 0.5625 | 3 |
| Reed | 0 | 0.25 | 0 | 0.25 / 4 = 0.0625 | 5 |

Oak and Sorrel share third place and are listed by CIK. The same set run
through `rank` in the throwaway program gave these places and scores.

### In plain words

**What the default list shows.** The first list you see ranks companies on
three measures from their latest annual report: how much profit they made from
what they own, how much of what they own they owe to others, and whether they
can pay the bills due within a year. Profit counts half. The two safety
measures count a quarter each. A company's score says what share of the other
companies on the list it beats, measure by measure. 0.75 means it beats three
quarters of them.

**Return on assets: higher is better.** The year's profit for each dollar the
company owns. *Invented:* a company owns 1,000 and makes a profit of 80. Its
return on assets is 8%. A higher figure means more profit from what it has. A
loss gives a figure below zero.

**Liabilities to assets: lower is better.** For each dollar the company owns,
how much it owes: to lenders, suppliers, staff and tax authorities.
*Invented:* it owns 1,000 and owes 450, so the figure is 0.45. A lower figure
leaves more of what it owns to its owners, and more room to get through a bad
year. Above 1, it owes more than it owns.

**The current ratio: higher is better.** What the company has that will turn
into cash within a year, divided by the bills due within a year. *Invented:*
1,300 against 1,000 due gives 1.3. Below 1, the bills due soon are more than
what will come in to pay them. A very high figure can just mean idle cash, but
the list only counts how many companies a figure beats, so it cannot win on
its own.

**Who is not on the list, and why that is not a verdict.**

- **Banks, insurers, property trusts (REITs) and investment funds.** Their
  balance sheets do not split what is due within a year, so they have no
  current ratio. Most of what a bank owes is its customers' deposits, which is
  how a bank is funded. Comparing these companies with shops and factories on
  these measures would mislead, so they are left out of the default. They can
  be ranked among themselves on measures that suit them.
- **Companies whose latest annual report is too old.** From June, a company
  whose latest year ended before the previous calendar year is left out.
  Before June, the cut-off is a year earlier, since a December year's report
  may not be in yet.
- **Companies whose figures the tool could not read.** The tool leaves a
  company out rather than guess a number.

Each is shown with the reason. Being left out says nothing about whether a
company is good or bad.

**What the list does not tell you.** It does not say whether a share is cheap,
because cheapness needs a share price, and this list uses none. It does not
look at dividends or debt on their own. It reads one year, and one unusual
year can move a company a long way. It compares companies with each other, so
the best of a weak group still comes first: of the test companies the list
scored, every one lost money that year. It is not a forecast. **It is not advice to buy or
sell.** The tool never gives that. You can change every measure and weight.

### For the owner

None of this needs the owner's authority: no anchor, contract, gate or
protected path moves. Four choices are judgements about what a first-time
user sees.

- **Banks, insurers, REITs and investment companies are not in the default
  list.** *Recommendation: accept.* The measures every kind shares compare
  unlike balance sheets, and over the worked example they put a profitable
  bank below a company that lost money.
- **The default has no dividend measure, in a tool for dividend investing.**
  *Recommendation: accept.* Every dividend measure either leaves out or ranks
  last every company that pays none, which decides for the user that a
  dividend is better. A dividend measure is one choice away.
- **Profit counts as much as safety.** The structure is the paper's. Its
  application to these three measures is this record's reasoning, not a
  source's. *Recommendation: accept.*
- **The preset stands in the settings directory and is not a setting.** It is
  where anchor 5 puts a default, and it keeps every stored result's premises
  as they are. *Recommendation: accept.*

### The tier: Structural

- **Not Routine.** It sets what every first-time user sees, settles which
  kinds the default scores, which `canonical-concepts.md` left to M6, and
  adds a public preset to analyze that callers reach.
- **Not Constitutional.** No anchor, gate, tier, protected path, scope,
  contract or schema moves. Nothing accepted is superseded.

### The implementing task

One. It is not exclusive and touches no protected path. Every figure in its
tests is invented.

1. **The preset.**
   - **Owns:** a new `crates/analyze/src/settings/default_composite.rs`, and
     `crates/analyze/src/settings/mod.rs`, for its `mod` line, what it
     exports and its module comment, which now names a preset that is not a
     setting.
   - **Order:** after M6-18, which is merged. Its tests are in the new file,
     since `crates/analyze/tests/` is M6-20's. The planner orders it against
     any other task that owns `settings/mod.rs`.
   - **Does:** a function a caller calls for the default ranking: the three
     criteria in the order above, with their directions and weights, and no
     valuation date. Each criterion's documentation states its reason and
     cites this record and the paper's page. No `Settings` field, no
     `METHOD_VERSION` or `RANKING_VERSION` change.
   - **Tests:**
     - the three criteria, in order, with their directions and weights;
     - each criterion's metric placed `yes` with no price in `rank::table()`;
     - the invented set above ranked through `rank`: its places, scores and
       shares, and Tansy, Umber and Vetch listed apart with their reasons;
     - `Settings::preset().used()` names the same eleven settings.

**Not this record's:** which view shows the default first is M7's. The caller,
M6-21, takes any request, so nothing there changes.

## Alternatives

- **Equal weights over the same three.** Over the invented set: Pine 0.75
  first, Oak and Quarry 0.583 second, Sorrel 0.5, Reed 0.083. Safety counts
  two thirds, because it has two measures, and the most profitable company
  falls behind the safest. Over the golden filers at 2025-06-30 the order is
  the same as the proposal's (0.833, 0.5, 0.167). At 2026-12-17 it breaks the
  tie for 0001859199, 0.667 to 0.333. Rejected: the count of measures in a
  theme becomes a weight no one chose.
- **Only what every kind has: return on assets and liabilities to assets,
  equal.** Over the invented set Tansy Bank, which made a profit, is last at
  0.083, behind Reed, which lost money, at 0.25. Oak, Pine and Sorrel tie
  first at 0.75. Over the golden filers it puts the two banks first at
  2025-06-30, tied at 0.875, and 0002033615 first at 2026-12-17. Rejected:
  across kinds the two measures compare balance sheets of different shapes,
  and the list then says more about the kind than the company.
- **Debt to equity for leverage** (return on assets 2, debt to equity 1, the
  current ratio 1, the ranking record's worked shape). Over the golden filers
  it scores no company at either date: four are listed apart for debt
  `input_unknown`, and 0002011954 for a debt to equity below zero. Rejected
  for the flag above.
- **Adding growth,** `earnings_per_share_increase_years` at 2 beside the
  proposal, as the paper's third component. It scores none of the five at
  either date, each listed apart for `no_period` or `input_unknown`. Rejected:
  it lists apart every company with fewer than thirteen annual reports in the
  tool.
- **Adding the dividend streak** at 2. Every golden filer's streak is 0, so
  all tie and the order is the proposal's, compressed (0.75, 0.417, 0.333 at
  2025-06-30). Rejected for the default: it ranks every company that pays no
  dividend last on a third of the score, and a payout criterion would instead
  list them apart. Either way the default would decide for the user that
  paying a dividend is better. A dividend measure is one choice away.
- **Piotroski's score (46) as the composite.** It is filing-only and the
  author's own count. Rejected: it is absent for all five golden filers, and
  its signals need gross margin and the current ratio, so every bank lacks it
  too.
- **The composite as a field of `Settings`.** Rejected above: it would change
  every result's premises for a value no metric reads.
- **The composite in the shell.** Rejected: the shell holds no analysis logic
  (anchor 1), and the weights would be a second copy outside the engine.
- **The composite in `constants/`.** Rejected: a constant is the source's and
  "not the user's to change". The weights are the user's.

## Consequences

**Easier:**

- A first-time user sees a list with nothing to set, with every reason a
  company is not on it.
- The default reads no price, no debt and no dividend, so a missing price, a
  borrowing the filings never state or a dividend read zero by silence leaves
  no company out of it.
- Changing the default changes one file and no stored result.

**Harder:**

- Banks, insurers, REITs and investment companies are never in the default
  list. A user has to screen for them and choose criteria that apply.
- One year's return on assets moves the profit half. A one-off loss counts in
  full.
- Whether liabilities to assets is held widely is unmeasured. A first pass
  over the corpus says.

**Expensive to reverse:** nothing. No ranking is stored, and each answer keeps
the request it was made under.

## Enforcement

This applies anchor 5 and edits none.

- **The weights stand in `settings/`.** The `literals` gate allows a number
  there and nowhere else in the derivation.
- **It reads no price.** The implementing task's test holds that each
  criterion is placed `yes` with no price in the table. A preset that named a
  priced, screened-only, "not yet" or "no" metric fails it.
- **The worked example.** Its test ranks the invented set and gets this
  record's places and scores.
- **The premises.** Its test holds that `Settings::used()` names the same
  settings as before.
- **Gap:** nothing checks that a reason or a citation says what it is cited
  for.
- **Gap:** nothing checks that the shell shows each criterion's reason. That
  is M7's.
- **Gap:** no version moves when the preset changes. Each answer's request
  shows which criteria it used.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach. No anchor, gate, edge, schema
  or protected path moves, and nothing accepted is superseded. The four
  choices under "For the owner" were put to the owner in plain words, and the
  owner answered each:
  - Banks, insurers, REITs and investment companies out of the default list:
    accepted.
  - No dividend measure in the default: accepted on one condition, that the
    tool still shows a company's dividend analysis. It does. Analyze computes
    and store keeps the twelve dividend metrics for every filer whatever the
    default ranks on, a user can rank or screen on any of them that the table
    allows, and GOALS.md's M7 opens a company onto its "dividend safety". A
    later change that hid a company's dividend figures would break this
    condition.
  - Profit counting as much as safety: accepted.
  - The preset in the settings directory, outside `Settings`: accepted. This
    is a reading of where anchor 5's "settings layer" reaches, and it is the
    owner's.
- **Checked:**
  - The invented set, worked again by hand: every share, the five scores, and
    Oak and Sorrel sharing third. The equal-weights alternative over the same
    set.
  - The two tables over the golden filers: each score follows from the shares
    printed, and each share from the figures printed.
  - The four sentences listed as applied, each in its own record, word for
    word.
  - Against the code: the three metrics are `Ranked` with no range and no
    price in `crates/analyze/src/rank/table.rs`; total liabilities are read
    from the one tag the record names.
  - Not run again: the throwaway program over the golden filers. Not opened:
    the paper. Not checked: which kinds each concept applies to, beyond the
    two golden banks reading `input_not_applicable`.
- **Verdict and why:** Accepted. Each criterion is one every operating company
  can have, reads the right way at its extremes, and needs no price, no debt
  and no dividend to be stated. The weights say what they do: profit half,
  safety half. The strongest rival, equal weights, lets the number of
  measures in a theme set how much the theme counts. The list that scores
  every kind puts a profitable bank behind a company that lost money, which
  would teach a first-time reader the wrong thing about banks.
- **What would have changed it:**
  - A first pass over the corpus showing that a large share of operating
    filers state no total for liabilities. Many filers state only liabilities
    and equity together. The default would then list them apart, and the
    remedy is a registry rule for total liabilities, or another safety
    measure, by a record of its own.
  - A source that gives weights for these three measures.
