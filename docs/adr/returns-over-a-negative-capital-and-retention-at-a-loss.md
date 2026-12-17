# A return is absent where the average capital it divides by is below zero, and the per-share payout and retention are absent at a loss; sustainable growth carries both, debt to equity keeps its signed figure, and `METHOD_VERSION` moves to 7

- **Status:** Accepted
- **Authority:** Structural, with three choices set apart for the owner (see
  "For the owner")
- **Proposed:** 2026-12-17, by `M6-10`
- **Decided:** 2026-12-17, by the decider
- **Touches:** a rule of absence in analyze for seven accepted metrics, and
  the ranking record's table. Three `declined` conditions are added and two
  are reached where they stand. No contract, schema, anchor, gate, setting,
  constant or protected path moves.

  **Superseded in part:**
  - `capital-employed-invested-capital-and-nopat.md`:
    - "**A negative capital is a value.** A negative average capital employed
      or invested capital gives a figure, with its sign. It is never
      `declined`. This is what `return_on_equity` does under M5-30". The rest
      of that sentence, "and what `debt_to_equity` does today", still holds.
    - "So the order for return on invested capital is the two rate
      conditions, then `zero_invested_capital`." `negative_invested_capital`
      follows it.
    - Under its method version, "the rate's edges and the four conditions".
      There are six.
    - Under Consequences: "**A negative invested capital gives a figure with
      its sign.** A filer holding more cash than its equity and debt combined
      reads a negative return on a profit and a positive return on a loss. A
      ranking that reads the figure alone misleads. Whether M6 reads it alone
      is M6's."
    - Of the alternative "Declining at a negative capital": "Rejected here: no
      source this record reads makes the return undefined there. The quotient
      is defined, and `return_on_equity` and `debt_to_equity` give a figure at
      a negative denominator."
  - `common-shareholder-forms.md`:
    - "Its one `declined` condition is `zero_earnings_per_share_diluted`."
    - "A loss gives a figure above one, as the payout gives a negative
      figure. No condition is added for a loss."
    - "**`retention_per_share`** adds none, and shares M5-23's." It shares
      `negative_earnings_per_share_diluted` too.
    - "The conditions each common form adds," for `return_on_common_equity`,
      which also asks `negative_common_equity`.
  - `market-capitalisation-and-the-equity-multiples.md`: "and
    `return_on_common_equity` does not decline at a negative common equity. So
    the sign belongs to the multiple". Each condition still stands beside the
    multiple that defined it.
  - `how-a-ranking-scores-and-orders-companies.md`, its table: the rows for
    17–20 and for 21, 22, each "**not yet**". They become "yes" when task 2
    lands.

  **Applied, not superseded:** the capital record's "One family of returns
  keeps one rule." and "A record that finds such a source supersedes this one
  and bumps the method for the whole family."; the common-shareholder record's
  "A retention that declined where its own complement did not would make two
  entries disagree over one pair of inputs." and "Its `declined` conditions
  are theirs, and it adds none."; the equity-multiples record's "A later metric
  that wants one reaches it there."; the ranking record's "Once it lands, a
  task moves them into the table." Nothing here is implemented.

## Context

This is task A of `how-a-ranking-scores-and-orders-companies.md`. Metrics 17
to 22 cannot be ranked or screened until it is decided, because the stored
figure does not show the sign of what it was divided by. A return's profit
can take either sign, so a positive figure is a profit over a positive capital
or a loss over a negative one, and a ranking reads only the figure.

What is fixed:

- **Absence.** `declined` means "every input was present, and the metric's
  definition states it is undefined at those inputs", under a condition the
  catalogue entry names (`analyze-store` v5). A new condition moves no
  contract.
- **The reading.** The four returns divide by the mean of the capital at the
  instants the duration opens and closes at
  (`which-other-period-a-metric-reads.md`).
- **The pattern for a sign.** Price/earnings and price/book ask a zero
  condition and then a negative one, by one match on the denominator's sign,
  and both negatives already exist:
  `negative_earnings_per_share_diluted` and `negative_common_equity`.
- **The method version** is at 2 on main. The two-currency line of work moves
  it to 3, 4, 5 and 6, once per task, since its task 2 was split
  (`tasks/M6-09.md`, `sessions/2026-12-17-planner-3.md`).

**The code agrees with the records.** Each of the four returns declines at a
zero average and gives a signed figure below it. `retention_per_share` and
`dividend_payout_per_share` decline only at zero earnings per share.
`sustainable_growth_on_common_equity` gives the two metrics' reasons in order.
`debt_to_equity` declines only at a zero equity. One comment states today's
behaviour and will need changing: `price_to_common_book.rs` says
`return_on_common_equity` "keeps giving a figure there". Task 1 corrects it.

## Decision

| # | Metric | Absent where | Condition, where it is defined |
| ---: | :--- | :--- | :--- |
| 17 | `return_on_equity` | the average shareholders' equity is below zero | `negative_average_shareholders_equity`, new, beside its zero twin in `return_on_equity.rs` |
| 18 | `return_on_common_equity` | the average common equity is below zero | `negative_common_equity`, reached in `price_to_common_book.rs` |
| 19 | `return_on_capital_employed` | the average capital employed is below zero | `negative_capital_employed`, new, beside its zero twin in `capital.rs` |
| 20 | `return_on_invested_capital` | the average invested capital is below zero | `negative_invested_capital`, new, beside its zero twin in `capital.rs` |
| 21 | `retention_per_share` | diluted earnings per share are below zero | `negative_earnings_per_share_diluted`, reached in `price_to_earnings_per_share.rs` |
| 13 | `dividend_payout_per_share` | the same | the same |
| 22 | `sustainable_growth_on_common_equity` | 18 or 21 is absent | none of its own: it carries 18's and 21's reasons, in that order |
| 5 | `debt_to_equity` | unchanged | none |

**Where each is asked.** Once every read gave a number, after
`not_in_one_currency` where the two-currency record places it, and after every
condition asked before the zero one today. The zero condition and its twin are
one match on the sign of the number divided by: zero gives the zero
condition, below zero the new one. So for return on invested capital the order
is the two rate conditions, `zero_invested_capital`, then
`negative_invested_capital`. Each entry lists the twin immediately after its
zero condition. Sustainable growth's list stays 18's followed by 21's.

**The conditions for zero stand,** with their names, meanings and places. One
`non_positive_` condition in their stead was weighed and is rejected below.

**The average, not each balance.** The condition asks the average, the number
the figure divides by. A capital below zero at one instant, whose average is
above zero, gives a figure. Over a positive divisor the figure's sign is the
profit's, so a loss reads as a loss. *Invented:* equity of 60 at the opening
and −20 at the closing, after a loss of 80, averages 20, and the return is
−80 / 20 = −4. Damodaran's definitions page allows the average (below), and the
accepted period record reads it. No source says which of the two balances
must be above zero, so this rests on that reason alone. Damodaran's paper
divides by the opening balance, and a reading of it alone is weighed below.

**Retention below zero stands.** A company that pays out more than it earns
has a payout above one and a retention below zero. Over a profit that sign
reads the right way: it kept less than nothing. Damodaran's payout entry
allows a payout above 100%, and his retention entry says retention "cannot be
less than 0%". The two cannot both hold over one pair of inputs. The record
keeps the figure, since clamping it would put a number no filing states, and
declining it alone would part retention from its complement. Retention is then
above one only where a dividend per share is below zero (Left open).

**Sustainable growth** is return on common equity times retention. Today a
loss over a negative common equity gives a positive return, and so a positive
growth rate, for a company losing money and owing more than it owns. Now it is
absent wherever either is, with both reasons where both are.

**Debt to equity keeps its signed figure.** Its numerator is two borrowings,
neither below zero, so a figure below zero says that the equity is below zero.
The ranking record already reads that, "yes, at zero or above". A return's
numerator takes either sign, so its figure cannot show the capital's. That is
the difference, and the reason one ratio keeps its figure and the four do not.

### What the sources say, and do not

- **Damodaran, A., "Return on Capital (ROC), Return on Invested Capital
  (ROIC) and Return on Equity (ROE): Measurement and Implications", Stern
  School of Business, July 2007,
  <https://pages.stern.nyu.edu/~adamodar/pdfiles/papers/returnmeasures.pdf>,
  page 12:** "While invested capital is almost always a positive number, there
  are a significant number of firms with negative book values for equity. When
  this occurs, the return on equity becomes a meaningless number and you may
  have to revert back to a return on invested capital." It covers a return on
  equity. Of invested capital it says only that it is almost always positive.
  Page 11 divides net income by the book value of equity at t−1, the opening
  balance: "The net income from the current year is assumed to be generated by
  the equity investment at the start of the year". Pages 10 and 11 add: "there
  are some analysts who prefer to use the average of the capital invested
  during the year".
- **Damodaran, A., "Financial Ratios and Measures",
  <https://pages.stern.nyu.edu/~adamodar/New_Home_Page/definitions.html>,**
  undated, by row:
  - "Return on Equity (ROE)": "the numbers in the denominator are either from
    the start of that period or an average value over the period", and
    "Cannot be computed if book equity is negative."
  - "Book Value of Equity": "Does not include preferred stock." So the
    source's equity is 18's common equity. A preferred claim is not below
    zero, so a total equity below zero has a common equity below zero too.
    Wherever 17 is absent, the source's own case holds. 18 can be absent
    where 17 stands.
  - "Return on Capital (ROC)", which "Return on Invested Capital (ROIC)"
    refers to: nothing at a negative capital.
  - "Dividend Payout": "Usually cannot be compute for money losing companies
    and can be greater than 100%."
  - "Retention Ratio": "The retention ratio cannot be less than 0% or greater
    than 100%."
  - "Fundamental growth in EPS", "Retention Ratio * Return on Equity": "Since
    the retention ratio cannot exceed 100%, this caps the growth in earnings
    per share at the return on equity".
  - "Debt/Equity Ratio": nothing at a negative equity.

**What 19 and 20 rest on.** No source covers a return on capital employed or
on invested capital over a negative capital. Atrill and McLaney cannot be
read from the workspace. Page 12 and the ROE row conclude for equity and give
no reason. The reason is this record's, and it applies it to all four as its
own decision, as the equity-multiples record did for price/sales and
price/free cash flow where no source spoke. A return is profit per unit of
capital put in. Below zero there is no unit, the figure's sign is the
capital's, and a loss reads as a gain. The capital record's "One family of
returns keeps one rule." then holds the four together. Page 12's advice, to
revert to invested capital when equity is negative, still works under this
rule: 20 stands wherever its own capital is above zero.

**What retention rests on.** The payout row says a payout at a loss usually
cannot be computed, and gives no reason. The growth row needs retention at
most 100% for the product to be capped at the return. Retention is one less
the payout, so it follows the payout. The reason is the record's own: at a
loss there are no earnings for a dividend to be a share of.

### What it costs on the golden filers

Run with the code at `937e49d` and the preset settings, by a throwaway program
outside the repository over each normalize fixture's history, with no price:

**CIK 0002011954, whose shareholders' equity is negative,** at its twelve
durations and nine instants:

| Metric | Figures today | Absent under this record |
| :--- | ---: | ---: |
| `return_on_equity` | 12 | 11, each over a negative average. The year 2024 reads 0.962 today: a loss of 48,170,000 over an average equity of −50,060,000. |
| `return_on_common_equity`, `return_on_invested_capital`, `sustainable_growth_on_common_equity` | 0 | 0. Each is already absent, on an `Unknown` input. |
| `return_on_capital_employed` | 6 | 0. Capital employed is above zero at every instant. |
| `retention_per_share` | 7, each 1 | 7. Each is a loss, with no dividend. |
| `dividend_payout_per_share` | 7, each 0 | 7, the same periods |
| `debt_to_equity` | 5, each below zero | 0 |

The twelfth return on equity, over the year to 2023-12-31, stands. Equity went
from 60,176,000 to −15,511,000, the average is 22,332,500, and the figure is
−0.620, a loss read as a loss.

**The other four:** CIK 0002003750 loses 11 returns on equity, 8 returns on
capital employed and 13 retentions and payouts. Of its returns on equity, two
today read a profit as a loss, −8.33 and −6.35. CIK 0001859199 loses 1 return
on equity and 22 retentions and payouts. CIK 0001778784 loses 4 retentions and
payouts. CIK 0002033615 loses none.

### The method version

`METHOD_VERSION` moves to 7, in task 1. The analyze record's rule: "It changes
when an outcome that a stored result could already hold would come out
differently from the same history, prices and settings". It names "a rule of
absence or composition". The return on equity of CIK 0002011954 for 2024 is a
figure under 6 and absent under 7.

7 rests on the two-currency line ending at 6, after the split the planner
recorded. If that line ends at another number when task 1 is claimed, task 1
takes the next number after it. What this record decides does not change.

`RANKING_VERSION` moves once, in task 2. The ranking record says it "moves
when a rule here changes", and the table is one of its rules.

### In plain words

**What a return on equity is.** Equity is the owners' stake in a company: what
it owns, less what it owes. A return on equity is the year's profit for each
dollar of that stake. *An invented example:* a company owns 1,000 and owes
600, so the stake is 400. A profit of 40 is a return of 40 / 400, 10%.

**Why one over a negative equity misleads.** A company that owes more than it
owns has a stake below zero. Dividing by a number below zero flips the sign,
so a loss comes out as a gain.

*Invented:* Example Fern Ltd's stake starts the year at −225, it loses 50, and
the stake ends at −275. The average stake is −250. Its return is −50 / −250,
which is +20%. Example Gorse Ltd's stake goes from 225 to 275 on a profit of
50, and its return is 50 / 250, also +20%. One company made money and one lost
it, and the two figures are the same. A list sorted by return puts them side
by side.

The returns on capital employed and on invested capital divide by other
measures of the money put into the business, and go wrong the same way.

**Retention at a loss.** Retention is the part of each share's earnings the
company keeps rather than pays out. *Invented:* Example Hazel Inc loses 2.00
a share and pays a dividend of 0.50. Its payout is 0.50 / −2.00, which is −25%,
and its retention one less that, 125%. It looks as if it kept more than
everything it earned. It earned nothing.

**What you see instead.** A blank, with a reason that says the owners' stake
was below zero on average over the period, or that the company made a loss,
so no share of earnings was kept or paid out. The profit or loss itself, the
dividend, and debt measures such as liabilities to assets are still shown. A
ranking lists the company apart under the reason and does not score it.

**What still shows a sign.** If equity was below zero at the start of the
year but above zero on average, the return is shown, and a loss reads as a
loss. A company that paid out more than it earned shows a retention below
zero, meaning it kept less than nothing.

### For the owner

None of this needs the owner's authority: no anchor, contract, gate or
protected path moves. Three choices rest on reasoning, not on a source, and
the owner will see what they do.

- **The returns on capital employed and invested capital are blanked too,
  with no source saying so.** The one source speaks of equity alone. The same
  sign flip happens for the other two. *Recommendation: accept.* A wrong
  figure that looks right is worse than a blank with a reason.
- **The per-share payout is blanked at a loss as well as retention.** The two
  always add up to one, and blanking one alone would make them disagree. The
  cost: a company that lost money and paid nothing used to show a payout of 0,
  and now shows a blank. Its dividend of zero is still shown. *Recommendation:
  accept.* The source says a payout usually cannot be computed at a loss.
- **A retention below zero is kept, although the source's retention entry
  says it cannot be below zero.** The same page says a payout can be above
  100%, and retention is one less the payout. *Recommendation: accept.* The
  figure reads the right way, and the alternative is a number no filing
  states.

### The tier: Structural

- **Not Routine.** It changes what seven accepted metrics give, supersedes
  sentences in four accepted Structural records, and moves the method
  version.
- **Not Constitutional.** No anchor, gate, tier, protected path, scope or
  contract moves. A `declined` condition is the catalogue's, so `analyze-store`
  v5 stands.

### The implementing tasks, in order

Neither is exclusive, and neither touches a protected path. Every figure in
their tests is invented.

1. **The conditions.**
   - **Owns:** under `crates/analyze/src/metrics/`: `return_on_equity.rs`,
     `return_on_common_equity.rs`, `return_on_capital_employed.rs`,
     `return_on_invested_capital.rs`, `capital.rs`, `retention_per_share.rs`,
     `dividend_payout_per_share.rs`, `sustainable_growth_on_common_equity.rs`;
     `price_to_common_book.rs` and `price_to_earnings_per_share.rs`, each for
     one constant's visibility and its comment, with no outcome changed;
     `crates/analyze/src/method.rs`; under `crates/analyze/tests/`, the files
     of these metrics and every file that pins the version; and the
     `docs/adr/README.md` rows for the sentences above, except the ranking
     table's, which task 2 adds.
   - **Order:** after the two-currency record's last implementing task, at
     `METHOD_VERSION` 6, which owns the same metric files and `method.rs`.
   - **Does:** the three new conditions, the two reached ones, each twin
     listed after its zero condition, and `METHOD_VERSION` 7. A test that pins
     a signed figure over a negative capital, or a retention above one at a
     loss, is changed to pin the absence. No other expectation changes.
   - **Tests, at the least:**
     - Return on equity: net income 10 over equity −40/−60 gives
       `negative_average_shareholders_equity`. Net income −80 over 60/−20
       gives `-4`. A zero average still gives its zero condition.
     - Return on capital employed: total assets 300/300 and current
       liabilities 400/500 give `negative_capital_employed`. Total assets
       600/400, current liabilities 500/450 and operating income 5 give
       capital employed 100/−50, an average of 25, and `0.2`.
     - Return on invested capital: an average invested capital below zero
       gives `negative_invested_capital`. With pretax income 0 as well, it
       gives `non_positive_pretax_income` alone.
     - Common equity below zero with total equity above it: shareholders'
       equity 100 and preferred equity 150 at both instants, net income 10
       and preferred dividends 0. `return_on_common_equity` gives
       `negative_common_equity`, and `return_on_equity` gives `0.1`.
     - Retention and payout: a dividend of 0.5 over earnings per share of −2
       gives `negative_earnings_per_share_diluted` for both. 0 over −1 gives
       the same. 1.2 over 1 gives a payout of `1.2` and a retention of `-0.2`.
     - Sustainable growth: a negative common equity and a loss give two
       reasons, 18's first.
     - `debt_to_equity` gives its signed figure at a negative equity, as now.
     - The catalogue: every entry that lists one of the five zero conditions
       lists its twin immediately after it.
2. **Into the ranking's table.**
   - **Owns:** `crates/analyze/src/rank/`, `crates/analyze/tests/rank.rs`, the
     `RANKING_VERSION` line in `crates/analyze/src/method.rs`, and the
     `docs/adr/README.md` row for the ranking table's rows.
   - **Order:** after the ranking record's task 1, which builds
     `crates/analyze/src/rank/`, and after task 1 here.
   - **Does:** 17 to 22 become "yes", read with their sign, since a capital
     below zero and a loss are now absences. `RANKING_VERSION` moves once.
   - **Tests:** a return over a positive capital, profit and loss, placed with
     its sign; a company whose return is `declined` under a new condition
     listed apart with it; every name in `DERIVATIONS` still placed once.

### Left open

- **`dividend_payout_on_earnings`**, the total form, still gives a negative
  figure at a net loss. It is not retention's complement, and the ranking
  record already reads only payouts above zero. Damodaran's payout row covers
  it as well. Bringing it into line is a later record, and is recommended.
- **A dividend per share below zero** gives a retention above one and a
  payout below zero over a profit. `dividend_streak` already has a condition
  for it. This record does not decide it for these two.
- **A capital just above zero** gives a very large return of the right sign,
  as it always has. That is a question of size, not of sign.

## Alternatives

- **The figure kept, with the capital's sign shown some other way.** A field
  beside the figure would be an `analyze-store` v6, an exclusive task and the
  owner's label. Storing each average capital as a metric of its own needs no
  contract, and a screen could ask that it be above zero. Rejected both ways.
  The figure shown alone is still wrong, and every reader must remember to
  pair it. The ranking record rejected ranking returns "with a mark" because
  "a ranking reads the number, not the mark".
- **Absent where either balance is below zero.** It follows the paper's
  opening balance more closely. Rejected: the figure divides by the average,
  and over a positive average a loss reads as a loss. The definitions page
  allows the average, and asking each balance would be a second reading of a
  capital the period record reads once. On the golden filers it blanks 10
  more returns on equity and 6 more on capital employed, each signed
  correctly.
- **`non_positive_` conditions replacing the four zero ones,** as
  `non_positive_pretax_income` does. Rejected: it renames a stored condition
  whose outcome does not otherwise change. Zero and below zero are different
  statements, an undefined division and a meaningless sign, and price/earnings
  and price/book already keep the two apart.
- **The returns on equity alone, as far as the source reaches.** Rejected:
  the same flip happens over the other capitals, a ranking still could not
  use them, and the family would keep two rules.
- **Retention clamped to between 0 and 1,** as the retention row says.
  Rejected: a clamp puts a number no filing states.
- **Retention absent at a loss, payout kept.** Rejected by the accepted
  sentence this record keeps: two entries would disagree over one pair of
  inputs.
- **Both kept, with the ranking reading retention only up to one.** No metric
  changes. Rejected: sustainable growth would still turn a loss over a
  negative common equity into a positive growth rate, and the figure shown
  alone still reads as keeping more than everything.
- **Debt to equity absent at a negative equity,** as price/book is. Rejected:
  its figure already shows the equity's sign, which the ranking reads, and no
  source read here asks for it.

## Consequences

**Easier:**

- 17 to 22 can enter the ranking with no range, since no figure of theirs
  reads the wrong way, save at a dividend below zero (Left open).
- Every metric that divides by a capital or by earnings per share asks its
  zero condition and its twin together, and a catalogue test holds it.
- A user never sees a loss as a positive return.

**Harder:**

- Companies with negative equity, or a loss, lose these figures. On the
  golden filers that is 23 returns on equity, 8 on capital employed, and 46
  retentions and 46 payouts.
- A loss year now has no per-share payout, where it showed one before.
- Every test that pinned a signed figure over a negative capital changes.

**Expensive to reverse:** once results are stored, the three new condition
names.

## Enforcement

This applies anchor 5 and edits none.

- **Each metric's tests** in task 1 hold its condition, its order and the
  average.
- **The catalogue test** holds every zero condition to its twin. A new metric
  that divides by one of these terms and asks only the zero fails it.
  - **Gap:** a new return over a new capital, with a zero condition of its
    own name, is not caught. Only review sees it.
- **Gap:** nothing checks that a citation says what it is cited for.
- **Gap:** a filer that tags a borrowing below zero gives a debt to equity
  whose sign is not the equity's. Nothing checks it.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach. No anchor, contract, schema,
  gate or protected path moves. The three choices under "For the owner" rest
  on reasoning where no source speaks. They are the decider's to take, and the
  owner is told of each in plain words.
- **Checked:**
  - Both sources, downloaded again and read whole. Each quotation is there
    word for word, on the page or under the row the record names. Neither
    says anything of a return on capital at a negative capital.
  - Every sentence listed as superseded or applied, in the four records named,
    and the method version's rule in `what-analyze-takes-and-returns.md`.
  - The worked figures, the invented examples and the figures task 1's tests
    are given.
  - Against the code: `zero_common_equity` already names the average for
    `return_on_common_equity`, so `negative_common_equity` beside it is the
    same usage. Nothing else in analyze reads the payout, the retention or the
    four returns, apart from sustainable growth.
  - Not run again: the counts over the golden filers. They decide nothing.
- **Verdict and why:** Accepted. A loss over a negative capital reads as a
  gain, and the figure alone cannot show it. The strongest rival keeps the
  figure and stores each average capital beside it, so a screen can ask for a
  capital above zero. It moves no contract and blanks nothing. It loses
  because every reader of the figure would have to remember the pairing, and
  the figure is what the user sees first. For the returns on capital employed
  and invested capital no source speaks. The reasoning that holds for equity
  holds for them unchanged, and the capital record already keeps the family
  under one rule.
- **What would have changed it:** a source that gives a return on capital a
  meaning at a negative capital; or a first real pass in which so many
  companies lose a return that the screens built on returns say little.
- **Flagged for the human:**
  - A company that lost money and paid no dividend used to show a payout of 0
    and a retention of 1. Both are now blank with a reason.
  - `dividend_payout_on_earnings`, the form over total earnings, still shows a
    negative figure at a loss. The record leaves it to a later one and
    recommends bringing it into line.
  - Task 1 waits for the last two-currency task, so a loss over a negative
    equity keeps reading as a gain until then. Nothing shows a figure to a
    user before that.
