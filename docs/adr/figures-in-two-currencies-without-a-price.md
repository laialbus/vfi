# A metric that reads no price stands only where each group of amounts it joins is in one currency, and is otherwise absent as `declined` with `not_in_one_currency`; no contract moves, and `METHOD_VERSION` moves to 3, 4 and 5 in three tasks

- **Status:** Accepted
- **Authority:** Structural
- **Proposed:** 2026-12-17, by `M6-02`
- **Decided:** 2026-12-17, by the decider
- **Touches:** a rule of absence in analyze, asked by 38 of the 57 metrics. No
  contract, schema, anchor, gate, setting, constant or protected path moves.
  `METHOD_VERSION` moves three times, once per implementing task.

  **Applied, not superseded:** `which-currency-a-close-may-stand-beside.md`,
  under "Left open": "Growth across a change of currency. This needs a record
  of its own. It can read the codes this record carries."

  **Superseded in part.** Each list below of a metric's `declined` conditions,
  or of the order they are asked in, gains `not_in_one_currency` for every
  metric the table marks **Joins**, asked before the others. Every condition
  already listed stands, in its order.
  - `which-currency-a-close-may-stand-beside.md`:
    - "Every metric that reads no price is untouched and loses no figure. That
      includes margins, returns, leverage, Piotroski's signals, payout,
      coverage, growth and the streaks."
    - "This rule does not touch it, and the figure is wrong." The rule there
      still does not touch it. The figure becomes absent.
    - Of its task 4's tests: "the two-currency history at 2022, 2027 and 2029,
      with the growth rate at 2026 unchanged, which pins the gap". The rate at
      2026 becomes absent.
    - "Everything worked out from the filings alone is still shown, because a
      ratio of two Canadian dollar amounts is the same in any currency. That
      includes margins, returns, debt ratios, Piotroski's score and dividend
      growth."
    - "Growth across a change of currency. It is wrong, and still shown."
    - "Gap: growth across a change of currency. Still wrong, and nothing
      checks it."
    - Under its Decision review: "growth rates across a change of reporting
      currency stay wrong and are still shown".
  - `dividend-growth-rate.md`: "The conditions are asked only once both reads
    give a number. There is one reason, the first that holds:", and its list.
  - `dividend-discount-valuation-and-margin-of-safety.md`: "Each is asked only
    when every read gives a number, in the order below, and the first that
    holds is the one reason.", and its table.
  - `dividend-quality-heuristics.md`: "Conditions, in the order the entry
    lists them", for the dividend count; and "The conditions are the four year
    conditions and then `input_not_a_decimal`.", for the earnings count.
  - `piotroski-signals-and-score.md`: "They are asked in formula order, which
    is §2.3.4's order of the sum.", and its table; "The score asks all eight,
    in the table's order."; and "the ten names, the eight conditions and their
    order".
  - `altman-z-score.md`: "They are asked in formula order, and the first that
    holds is the one reason.", for X1, X2 and X3; "X1, X2 and X3:
    `zero_total_assets`, `negative_total_assets`."; and "the six conditions
    and their order".
  - `capital-employed-invested-capital-and-nopat.md`: "They are asked only
    when every read gave a number, and in this order:"; "They are asked in
    formula order, numerator first, and the first that holds is the one
    reason."; and "So the order for return on invested capital is the two rate
    conditions, then `zero_invested_capital`."
  - `common-shareholder-forms.md`: "The conditions each common form adds,"
    for `return_on_common_equity`; and "`retention_per_share` adds none, and
    shares M5-23's."
  - `discounted-cash-flow-and-margin-of-safety.md`: "They are asked in formula
    order, and the first that holds is the one reason.", and its table; and
    "the five conditions".
  - `graham-simple-criteria.md`: "The buying point's conditions:
    `non_positive_shares_outstanding`, `zero_working_capital`,
    `negative_working_capital`." The ratio's list stands.

  These are every such sentence this record found. The rule in the first
  sentence governs any it missed. Nothing here is implemented.

## Context

**The gap.** `which-currency-a-close-may-stand-beside.md` (Accepted) keeps a
close away from figures in another currency. Of a filer that changed its
reporting currency, it says: "The dividend growth rate at 2026 over five years
divides a US dollar dividend by a Canadian dollar one." It leaves that open:
"This needs a record of its own." The owner's ruling, in
`sessions/2026-12-17-decider-2.md`: "It is fixed before the tool shows anyone
those growth rates." The same entry asks what happens to the dividend
discount value, the means of opening and closing balances, and Piotroski's
changes. This record answers for every metric.

**What is fixed around it.**
- Each source tag of a read `Value` carries its fact's currency code
  (`canonical-concepts` v3). The code is per figure, not per filer or per
  period, because two figures of one period can disagree.
- The price rule: "A `Value` is in it when its amount is zero, or when it was
  read and each source tag's code is the close's code, character for
  character." "A silence `Value` is always zero." An asserted `Value` "states
  no currency, since the registry's assertion has no unit."
- `analyze-store` v5 is frozen. Its `declined` means "every input was present,
  and the metric's definition states it is undefined at those inputs, named
  as condition, as the metric's catalogue entry names it". Its `[elsewhere]`
  gives `each_declined_condition = "the metric's catalogue entry"`.
- `which-filing-sets-the-value.md` (Accepted), Rule 3: "The value that stands
  is the one produced by the attempt in the filing with the greatest
  `filed`."

## Decision

| Question | Answer |
| :--- | :--- |
| Which metrics | Every metric that joins amounts with no price: 38 of the 57. Five cannot, and fourteen are held by the price rule already. |
| What it does | The figure stands only where each group of amounts it joins is in one currency. |
| What the user sees | Absent, `declined` with a new condition, `not_in_one_currency`. No contract moves. |
| Where it is asked | In `crates/analyze/src/metrics/reading/`, once every read gave a number, before any other `declined` condition. |
| Conversion | None. A filer's own restatement is the only conversion with a source, and Rule 3 already takes it. |

### The rule

> A metric's figure stands only where each group of amounts it joins is in
> one currency. A **group** is the smallest set of amounts that must share a
> currency for the figure to come out the same at every exchange rate. A group
> is in one currency where one code holds every non-zero `Value` in it. A code
> holds a `Value` that was read where each of its source tags carries that
> code, character for character. Where a group is not in one currency, the
> metric is absent: `declined`, with `not_in_one_currency`.

The test an implementer holds it to: put one non-zero `Value` of a group in
another code, and the metric is absent; put a whole group in another code,
where the metric has two or more groups, and the figure is unchanged.

- **What joins.** Adding, subtracting, averaging or comparing two amounts joins
  them, and so does dividing one by the other where the quotient is used for
  more than its sign. An amount joined to any amount of a group is in that
  group. An
  exchange rate is positive, so a sign survives any rate, and a share count
  has no currency.
- **A zero** is the same amount in every currency, so no code is needed. A
  `Value` a silence reading supplied is always zero, so it passes.
- **An asserted non-zero `Value`** states no code. A group that holds it fails,
  as the price rule's `currency_unstated` does.
- **One `Value` read from source tags of two codes** is held by no code, so
  any group that holds it fails. Where a metric reads it alone, or only for its
  sign, nothing is asked. The amount was already summed across two currencies
  in normalize, and that is normalize's to refuse (Left open).
- **A year the metric finds and does not read** is in no group. The growth
  rate finds every year between its two ends and reads none, so their codes
  are never asked.
- **Two ratios, each whole in its own currency,** are not affected. Piotroski's
  change in margin compares gross profit over revenue at Y with the same at
  Y−1. Each margin is a group of its own, and the comparison of two pure
  numbers joins nothing.
- **Two figures of one period in two codes** are caught the same way. The rule
  is per `Value`, not per period. A gross margin whose gross profit was read in
  one code and revenue in another is absent, and so is a debt ratio whose debt
  and equity disagree. Such a period arises under Rule 3 (below).

### Where it is asked

- **The place.** A new `crates/analyze/src/metrics/reading/currency.rs`, beside
  `price.rs`. `reading` is "the one place the derivation reaches the history",
  and the check reads rows' source tags. It defines `not_in_one_currency`
  once.
- **Who asks.** Each metric the table marks **Joins** names its groups as rows
  and concepts, as a price metric names its figure through `read_at`. It asks
  once every read gave a number, since `declined` presumes "every input was
  present". It asks before any other `declined` condition, which is asked of
  the figures and would be asked of a wrong number. The year test still comes
  first. Piotroski's score asks for all its groups at once, before its eight
  conditions.
- **Entries.** Each joining entry lists `not_in_one_currency` among its
  conditions. A metric built on a joining metric lists it where it carries
  that metric's reasons: `sustainable_growth_on_common_equity` and the two
  margins of safety.
- **One reason.** However many groups fail, the outcome is one `declined`.

### Every metric

Read from each derivation in `DERIVATIONS`, in its order. Y is the period
computed at: a year, or an instant for a metric stated at one. *Open* and
*close* are the instants Y opens and closes at. Flows are read at Y unless
named. Braces hold one group.

- **Joins:** it can join amounts in two currencies with no price, as shown.
- **Cannot:** it cannot, for the reason given.
- **Price side:** only its price side can join, and the accepted rule already
  holds every amount it sets beside the close to the close's code. With no
  price it is absent with `no_price`.

| # | Metric | With no price |
| ---: | :--- | :--- |
| 1 | `gross_margin` | **Joins** {gross profit, revenue} |
| 2 | `operating_margin` | **Joins** {operating income, revenue} |
| 3 | `net_margin` | **Joins** {net income, revenue} |
| 4 | `interest_coverage` | **Joins** {operating income, interest expense} |
| 5 | `debt_to_equity` | **Joins** {short-term debt, long-term debt, equity} at the instant |
| 6 | `liabilities_to_assets` | **Joins** {liabilities, assets} at the instant |
| 7 | `current_ratio` | **Joins** {current assets, current liabilities} at the instant |
| 8 | `quick_ratio` | **Joins** {current assets, inventory, current liabilities} at the instant |
| 9 | `cash_ratio` | **Joins** {cash, current liabilities} at the instant |
| 10 | `dividend_payout_on_earnings` | **Joins** {dividends paid, net income} |
| 11 | `dividend_payout_on_free_cash_flow` | **Joins** {dividends paid, operating cash flow, capital expenditure} |
| 12 | `dividend_coverage` | **Joins** {net income, dividends paid} |
| 13 | `dividend_payout_per_share` | **Joins** {dividend per share, diluted EPS} |
| 14 | `dividend_coverage_per_share` | **Joins** {diluted EPS, dividend per share} |
| 15 | `return_on_assets` | **Joins** {net income, total assets at open and close}: a mean of two balances |
| 16 | `asset_turnover` | **Joins** {revenue, total assets at open and close} |
| 17 | `return_on_equity` | **Joins** {net income, equity at open and close} |
| 18 | `return_on_common_equity` | **Joins** {net income, preferred dividends, equity and preferred equity at open and close} |
| 19 | `return_on_capital_employed` | **Joins** {operating income, total assets and current liabilities at open and close} |
| 20 | `return_on_invested_capital` | **Joins** two groups: {tax, pretax income}, the rate; {operating income, equity, both debts, cash, short-term investments at open and close} |
| 21 | `retention_per_share` | **Joins** {dividend per share, diluted EPS} |
| 22 | `sustainable_growth_on_common_equity` | **Joins** the groups of 18 and 21, carried from the two metrics it is built on |
| 23 | `dividend_streak` | **Cannot.** It reads each year's dividend for its sign alone. |
| 24 | `discounted_cash_flow_value_per_share` | **Joins** {operating cash flow, capital expenditure, both debts, cash and short-term investments at open and close} |
| 25 | `discounted_cash_flow_margin_of_safety` | **Price side.** Built on 24, it carries 24's reasons, the new condition among them. |
| 26 | `dividend_growth_rate` | **Joins** {dividend per share at Y, at Y−n}. Every year between is found and not read. |
| 27 | `dividend_discount_value_per_share` | **Joins** {dividend per share at each of the n years}: a mean |
| 28 | `dividend_discount_margin_of_safety` | **Price side.** Built on 27, it carries 27's reasons. |
| 29 | `price_to_earnings_per_share` | **Price side** |
| 30 | `price_to_common_book` | **Price side** |
| 31 | `price_to_sales` | **Price side** |
| 32 | `price_to_free_cash_flow` | **Price side** |
| 33 | `dividend_yield_per_share` | **Price side** |
| 34 | `enterprise_value_to_ebit` | **Price side** |
| 35 | `enterprise_value_to_ebitda` | **Price side** |
| 36 | `relative_dividend_yield_per_share` | **Price side.** Each year's dividend stands beside its own close. |
| 37 | `piotroski_f_roa` | **Cannot.** It reads the sign of net income over total assets at open. |
| 38 | `piotroski_f_cfo` | **Cannot.** It reads the sign of operating cash flow over the same. |
| 39 | `piotroski_f_accrual` | **Joins** {operating cash flow, net income}. Both terms are over one total assets, which scales both sides and joins nothing. |
| 40 | `piotroski_f_delta_roa` | **Joins** two groups: {net income, total assets at open}; {net income at Y−1, total assets at Y−1's open} |
| 41 | `piotroski_f_delta_margin` | **Joins** two groups: {gross profit, revenue}; the same at Y−1 |
| 42 | `piotroski_f_delta_turn` | **Joins** two groups: {revenue, total assets at open}; the same at Y−1 |
| 43 | `piotroski_eq_offer` | **Cannot.** It reads share counts alone. |
| 44 | `piotroski_f_delta_lever` | **Joins** one group: {long-term debt at close and at Y−1's close, total assets at Y−1's open, open and close}. The balance at open stands in both years' means and ties them. |
| 45 | `piotroski_f_delta_liquid` | **Joins** two groups: {current assets, current liabilities at close}; the same at Y−1's close |
| 46 | `piotroski_f_score` | **Joins** the groups of 39 to 42, 44 and 45, each as its signal forms it |
| 47 | `altman_working_capital_to_total_assets` | **Joins** {current assets, current liabilities, total assets at close} |
| 48 | `altman_retained_earnings_to_total_assets` | **Joins** {retained earnings, total assets at close} |
| 49 | `altman_ebit_to_total_assets` | **Joins** {operating income, total assets at close} |
| 50 | `altman_market_value_of_equity_to_total_liabilities` | **Price side** |
| 51 | `altman_z_score` | **Price side** |
| 52 | `dividend_per_share_increase_years` | **Joins** {dividend per share at Y and each of the 12 years before}. Each year is compared with the one before, so the chain is one group. |
| 53 | `earnings_per_share_increase_years` | **Joins** {diluted EPS at the same 13 years} |
| 54 | `graham_earnings_buying_point` | **Cannot.** One amount times a multiple from a setting. |
| 55 | `price_to_graham_earnings_buying_point` | **Price side** |
| 56 | `graham_working_capital_buying_point` | **Joins** {current assets, current liabilities} at the instant. The share count has no currency. |
| 57 | `price_to_graham_working_capital_buying_point` | **Price side.** Its buying point's conditions are asked only beside an answered close, where both balances already hold its code. |

**Count.** 38 Joins, 5 Cannot, 14 Price side: 57. The fourteen are the
`PRICE_METRICS` of `crates/analyze/tests/currency.rs`.

**Answered by name.** The dividend discount value is 27, a mean of five years
at the preset, and one group. The means of opening and closing balances are
in 15 to 20, 22, 24, 44 and 46: each joins its two instants with the rest of
its group. Piotroski's changes are 40 to 45. F_ΔROA, F_ΔMARGIN, F_ΔTURN and
F_ΔLIQUID compare two ratios, each its own group. Only F_ΔLEVER is one group
across both years.

### Under which reason the user sees it

**Recommended: `declined`, with `not_in_one_currency`.** Each joining metric's
definition is a sum, quotient, mean or comparison of amounts in one currency,
and it is undefined at amounts in two. That is what `declined` says, and its
conditions are the catalogue's, so no contract moves. The cost is that the
reason names no figure or year. A group has no reference currency, unlike the
close, so no single `Value` is *the* one that differs. The history beside the
result carries every code.

Weighed against it:
- **`currency_unproven`.** In `analyze-store` v5 it means "a price was
  answered, and a figure the metric puts it beside cannot be shown to be in
  the close's currency". Here nothing is answered. Using it changes its
  meaning, and the bytes are frozen, so it would be a v6.
- **A new reason** that names the `Value`s, in `analyze-store` v6. This means
  a contract version, an exclusive task and the owner's label. It has no
  principled witness, since naming one of a group of thirteen would mean
  choosing among them.
- **The figure left as it is, and marked.** This needs a v6 field on a
  `Value` outcome. The number would still be wrong, and a screen or ranking
  reads the number, not the mark. The accepted record rejected keeping the gap
  because "it leaves a number that looks right and is wrong".
- **A conversion.** As the accepted record says, "It needs a rate, a date for
  the rate, and a source for it". It would need a second priced input, a rule
  for flows against balances, and a choice of which currency growth is
  measured in. None of these has a source here. The filer's own restatement is
  the one conversion with a source, and Rule 3 already takes it (below).

### A restating filing, and how long each metric is blank

Under Rule 3, a later report that restates earlier years in its new currency
is filed last for those years. So its restated figures stand, with their new
codes. The change moves back by as many years as it restates, and the blank
years move back with it. Where the restating report does not state a concept
for an earlier year, the older figure stands in the old code: "Silence in a
later filing is not a restatement." This is how one period's figures come to
carry two codes.

*Invented.* Example Maple Ltd reports in Canadian dollars through 2023. Its
2024 report is in US dollars and restates its 2022 and 2023 flows, and its
balances at 2023-12-31. The history then holds flows in CAD to 2021 and in
USD from 2022, and balances in CAD to 2022-12-31 and in USD from 2023-12-31.

| Metric, at the presets | Blank at | Blank years from 2024 |
| :--- | :--- | ---: |
| `dividend_growth_rate`, five years | 2022 to 2026 | 3 |
| `dividend_discount_value_per_share`, five years, and its margin | 2022 to 2025 | 2 |
| the two increase counts, twelve comparisons | 2022 to 2033 | 10 |
| 15 to 20, 22, and 24 with its margin | 2022, 2023 | 0 |
| `altman_ebit_to_total_assets` | 2022 | 0 |
| `piotroski_f_delta_roa`, `piotroski_f_delta_turn`, `piotroski_f_score` | 2022 to 2024 | 1 |
| `piotroski_f_delta_lever` | 2023, 2024 | 1 |
| every other joining metric | only at a period whose own figures disagree | 0 |

These spans were worked year by year from each metric's groups. A metric that
reads a flow back m years before Y is blank for m years. The blank starts at
the first year the history holds in the new currency, and each year restated
moves one blank year before the change. Without the restatement, the growth
rate would be blank from 2024 to 2028. `dividend_growth_years` and
`dividend_discount_base_years` are settings, and a shorter window shortens
the blank. The increase counts' window is a cited constant.

### Anchor 5 and the method version

- **Nothing enters analyze.** No number, list of codes, rate or setting is
  added. The comparison is equality of characters between codes the filings
  state. `not_in_one_currency` is a name, defined once.
- **`METHOD_VERSION` moves** to 3, 4 and 5, once in each implementing task.
  `what-analyze-takes-and-returns.md` says: "It changes when an outcome that a
  stored result could already hold would come out differently from the same
  history, prices and settings." It names "a rule of absence or composition".
  The growth rate at 2026 in the accepted record's test is a figure under 2,
  and it is absent under 3. No result is stored yet, so the extra numbers cost
  nothing.

### In plain words

**What a growth rate is.** It says how fast a company's dividend grew each
year on average. In an invented case, if the dividend was 1.00 a share five
years ago and is 1.25 now, it grew by a quarter in five years. That is about 4.6% a year, because
growing by 4.6% five times over gives 1.25.

**Why across a change of currency is wrong.** The rate divides this year's
dividend by the old one. If the company kept its accounts in Canadian dollars
then and US dollars now, the tool divides US dollars by Canadian dollars, as if
they were the same money.

*An invented example.* Example Maple paid C$1.00 a share in 2019 and US$0.80 in
2024. Say one Canadian dollar always bought 0.75 US dollars. In US dollars the
2019 dividend was 0.75, so the dividend rose from 0.75 to 0.80: about 1.3% a
year. In Canadian dollars it rose from 1.00 to about 1.07, which is the same
1.3%. The tool divides 0.80 by 1.00 and shows about **−4.4% a year**. A dividend
that grew looks like one being cut. The counts of years a dividend or earnings
rose go wrong the same way, at the one year that compares across the change.

**What fixing it means here.** The tool will not show a corrected rate. It
shows a blank, with the reason that the figures it reads are in two
currencies. Converting would need an exchange rate for each date, from a
source the tool does not have. Companies often restate recent years in their
new currency, and the tool already uses those restated figures, so the blank
covers only years no report restated. For Example Maple, the rate is blank
from 2022 to 2026 and shown again from 2027. The same check covers any figure
that mixes two currencies, such as a margin whose two parts disagree.

**What you can still look at.**
- Each year's dividend, as filed. The history keeps each figure's currency.
- The dividend streak: a year paid or did not, in any currency.
- Payout and coverage, margins, returns and debt ratios, in any year whose
  figures share one currency.
- The growth rate over a shorter window, through the `dividend_growth_years`
  setting, once both ends are in the new currency. For Example Maple at 2026,
  set to four years, it reads 2026 over 2022, both in US dollars, and is
  shown.

### For the owner

- **A blank, not a converted figure.** Recommended: accept. A blank says what
  is missing. A conversion needs a rate source the tool does not have, and
  such a source may cost money.
- **The increase counts stay blank for twelve years around a change.** For
  Example Maple that is 2022 to 2033, ten of them after the change.
  Recommended: accept. The criterion counts twelve comparisons, and a count
  over fewer is a different criterion.
- **The reason names no figure or year.** Recommended: accept for now. How
  the shell words it is M7's. A reason that names them is a later contract
  version, if wanted.

### The tier: Structural

- **Not Routine.** It adds a rule of absence to 38 metrics, which changes what
  the user sees across most of the catalogue. It supersedes sentences in ten
  accepted Structural records.
- **Not Constitutional.** No anchor, gate, tier, protected path, scope or
  contract moves. It applies anchor 5 and edits none.

### The implementing tasks, in order

None is exclusive, and none touches a protected path. They share files, so
each depends on the one before. Each owns the tests under
`crates/analyze/tests/` for the metrics it changes, `crates/analyze/tests/the_call.rs`
for the version it pins, `crates/analyze/src/method.rs`, and the
`docs/adr/README.md` rows for the sentences it makes untrue. Every figure in
their tests is invented.

1. **The rule, and the metrics that join years.**
   - **Owns:** `crates/analyze/src/metrics/reading.rs`, a new
     `crates/analyze/src/metrics/reading/currency.rs`,
     `dividend_growth_rate.rs`, `dividend_discount_value_per_share.rs`,
     `dividend_discount_margin_of_safety.rs`,
     `dividend_per_share_increase_years.rs`,
     `earnings_per_share_increase_years.rs` and `select_blue_chip.rs`, all
     under `crates/analyze/src/metrics/`, and `crates/analyze/tests/currency.rs`.
   - **Order:** after this record is accepted. The planner orders it against
     any open task on `crates/analyze/`.
   - **Does:** the check and its condition; its use in 26, 27, 52 and 53, and
     the entry of 28. `METHOD_VERSION` 3. README rows for the growth sentences
     of `which-currency-a-close-may-stand-beside.md` (the second, third, fifth,
     sixth and seventh above), `dividend-growth-rate.md`,
     `dividend-discount-valuation-and-margin-of-safety.md` and
     `dividend-quality-heuristics.md`.
   - **Tests:** Example Maple's spans for these metrics; the accepted test's
     rate at 2026 absent; a zero at either end passes, giving
     `zero_base_year_dividends_declared_per_share` or `-1`; an asserted
     non-zero end fails; a `Value` of two codes fails; a year between in
     another code leaves the rate unchanged.
2. **One year and its two instants.**
   - **Owns:** under `crates/analyze/src/metrics/`, the files of 1 to 22, 24,
     25, 47 to 49 and 56, and `altman.rs`, `capital.rs`,
     `common_shareholder.rs`, `free_cash_flow.rs` and `working_capital.rs`
     where a group is formed there.
   - **Order:** after task 1.
   - **Does:** its use in each, with 20's two groups. `METHOD_VERSION` 4.
     README rows for `capital-employed-invested-capital-and-nopat.md`,
     `common-shareholder-forms.md`, `discounted-cash-flow-and-margin-of-safety.md`,
     `altman-z-score.md` and `graham-simple-criteria.md`.
   - **Tests:** per group, as the rule's test says; a margin of one period
     whose two figures disagree; Example Maple's spans for these.
3. **Piotroski's signals and score.**
   - **Owns:** `piotroski.rs` and the files of 39 to 42 and 44 to 46, under
     `crates/analyze/src/metrics/`.
   - **Order:** after task 2.
   - **Does:** its use in each, and the score asking all its groups before its
     conditions. `METHOD_VERSION` 5. README rows for
     `piotroski-signals-and-score.md`, and for the first and fourth sentences
     of `which-currency-a-close-may-stand-beside.md`, which only now stop
     holding.
   - **Tests:** per group; F_ΔMARGIN unchanged with each year whole in its
     own code; F_ROA and F_CFO unchanged with total assets alone in another
     code; and the catalogue test under Enforcement.

**Every task that shows, ranks or screens on a metric the table marks Joins,
or on 25 or 28, depends on task 3.** That includes the three the ruling names.
M6-05's ranking record should know it.

### Left open

- **A sum across two currencies in normalize.** A `Value` of two codes is
  already wrong whoever reads it. Whether normalize should refuse it, as
  `candidate-choice.md` refuses one entry under two keys, is normalize's
  record.
- **A figure stated in currency per share carries no code beside it.** This
  covers 24, 27, 54 and 56. Over a change, two years of one metric are in two
  currencies. Ranking such a figure across companies is M6-05's, and labelling
  it is M7's.
- **Graham's bond yield** for a filer in another currency, which
  `graham-simple-criteria.md` names.

## Alternatives

- **One group per metric:** every currency `Value` it reads. This is simpler
  to write. Rejected because it blanks figures that are provably right: the
  streak for up to ten years, F_ROA, F_CFO, and the Piotroski changes of two
  whole ratios.
- **Count only the comparisons in one currency,** or shorten a window to the
  years in one currency. Rejected because each gives another metric than the
  one its record cites: twelve comparisons, n years.
- **One currency per filer, decided in normalize.** Rejected by the accepted
  record: it is wrong for a filer that changes currency.
- **`currency_unproven`, a new reason, a marked figure, a conversion.**
  Weighed above.
- **One implementing task.** That would be about forty files in one diff.
  Rejected for three smaller ones, at the cost of two extra version numbers.

## Consequences

**Easier:**
- No figure that reads no price mixes two currencies, and the growth rates
  may be shown.
- A filer's restatement shrinks its blank years without any rule here.

**Harder:**
- 38 metrics ask one more check, and each names its groups.
- Around a change, the increase counts are blank for twelve years at most.
- A non-zero asserted figure blanks any metric that joins it.
- `METHOD_VERSION` 5.

**Expensive to reverse:** once results are stored, the condition's name and
the groups.

## Enforcement

This applies anchor 5 and edits none.
- **The rule holds per metric.** Each task's tests put one `Value` of each
  group in another code and find the metric absent. Where a metric has two or
  more groups, a whole group in another code leaves the figure unchanged.
- **The catalogue holds.** Task 3 adds one test over a history in which every
  `Value` carries a code of its own and no price is asked. Every metric marked
  Joins, and 25 and 28, is absent with `not_in_one_currency` among its
  reasons. The five marked
  Cannot give the figure they give in one code. A new metric that joins
  amounts and asks nothing turns it red.
- **Gap: a missed group.** A metric that names one of its two groups is still
  absent in the catalogue test. Only its own tests and review find the other.
- **Gap: the tags.** If a filing tags amounts in one code that it states in
  another, the tool believes the tags, as the accepted record says.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach: a rule of absence in analyze,
  and accepted sentences superseded in part. No contract, anchor, gate, tier or
  protected path moves.
- **Checked:**
  - The table against `DERIVATIONS`: 57 rows in its order, and the fourteen
    marked Price side are exactly `PRICE_METRICS`. Seventeen of the rows most
    likely to be wrong were read against their code, F_ΔLEVER's single group
    among them.
  - The blank years of the restatement example, worked again from the groups,
    and the arithmetic of the worked example.
  - Every quotation, against its file. That the Touches line finds every
    superseded sentence was not checked. Its last paragraph covers a missed one.
- **Verdict and why:** Accepted. The strongest rival is to convert, since it
  would show a rate where this shows a blank. It loses because no source here
  states an exchange rate, and a rate chosen without one would be an unsourced
  number inside the proof. Naming groups costs more code than one set per
  metric, and it is worth it: the simpler rule would blank figures that are
  right at every exchange rate, the dividend streak among them.
- **What would have changed it:** a cited source of exchange rates by date that
  the tool may use; or evidence that companies change currency often enough for
  ten blank years in the increase counts to hide much of the corpus.
- **Flagged for the human:** the three points under "For the owner", each
  accepted as recommended and each open to being overruled. The increase counts
  stay blank longest, for up to twelve years around a change.
