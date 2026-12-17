# A ranking reads each company at its latest year and scores each criterion as the share of the other companies it beats, a tie counting half, weighted by the user; a company is scored only where every criterion has a figure that can be placed, and is otherwise listed apart with the reason; analyze computes the screen and the score over stored rows a caller hands it

- **Status:** Accepted
- **Authority:** Structural, with one part set apart for the owner (see "For
  the owner")
- **Proposed:** 2026-12-17, by `M6-05`
- **Decided:** 2026-12-17, by the decider, and by the owner for the part set
  apart
- **Touches:** a second entry point in `vfi-analyze`, and the rules a screen
  and a ranking follow. No contract, schema, gate, edge, setting or protected
  path moves, and no stored outcome changes.

  **Superseded in part:**
  - `what-analyze-takes-and-returns.md`: "Analyze has one entry point, a
    function in `vfi-analyze`." It gains a second, `rank`. The rest of "The
    call" stands for the first.
  - `share-basis-rule-dates.md`, the ordering's sentence: "and by nothing
    else" and "It picks no period, row or date of the history." The ordering
    gains a third use: picking each company's latest year and comparing it
    with the ranking's date. "It never seeks a row and never sorts" still
    holds.

  **Applied, not superseded:** the storage record's "How a ranking scores
  companies is M6-05's, and store computes no score." and "A bound in a screen
  never matches an absence, whichever side it is on."; the capital record's
  "Whether M6 reads it alone is M6's."; the Altman record's rule for where a
  cut-off stands. Nothing here is implemented.

## Context

GOALS.md's M6 asks: "Ranking and screening are queries over stored results.",
"The user chooses the criteria and their weights; the composite is not
fixed.", "Adding a new screen recomputes nothing from filings." and "A default
composite works with no price data, using filing-derived metrics only."

What is fixed, and not reopened:

- **Store** (`what-store-keeps-and-its-interface.md`, Accepted) keeps one row
  per filer and period, every period of the filer's last hand-over. A cell is a
  figure or an absence with its reason shapes, or the metric is not held. "An
  instant and a duration are two rows", and "deciding which duration a balance
  belongs with is a choice, and the ranking record makes it." A query asks
  metrics, periods, premises, filers, conditions on one row, and one order.
  "How a ranking scores companies is M6-05's, and store computes no score."
- **Two currencies** (`figures-in-two-currencies-without-a-price.md`,
  Accepted): "Every task that shows, ranks or screens on a metric the table
  marks Joins, or on 25 or 28, depends on task 3."
- **A year** is the accepted test of `which-duration-precedes-a-duration.md`,
  in `crates/analyze/src/metrics/reading/year.rs`. A history holds quarters
  and parts of years beside years, and "A ranking that mixes them misleads."
  (`which-other-period-a-metric-reads.md`).
- **A threshold is no setting.** "A threshold the user applies to stored
  metrics when screening or ranking is not a setting. It is a ranking
  criterion, which is M6's, because it changes no number analyze computes."
  (`what-analyze-takes-and-returns.md`).

## Decision

### What a user hands in, and what comes back

**A screen** is a list of conditions, all of which must hold at a company's
row (below). Each is one of:

- a metric's figure within bounds, each bound any figure in the grammar and
  inclusive or exclusive;
- a metric absent, optionally under one of the seven reasons of
  `analyze-store` v5 by name;
- a metric not held.

As in store, a bound never matches an absence, on either side.

**A ranking** is a screen, which may be empty, and one or more **criteria**.
A criterion names a stored metric, which way is better (`higher` or `lower`),
and a weight: a decimal above zero, read as a setting's rate is read.

**Both** also name the date the ranking is made at, its **as-of date**, as
RFC 3339 `full-date`, and the premises they read: one method version and one
set of settings. A ranking with a price criterion also names one valuation
date. Analyze reads no clock, so the as-of date is the caller's, like store's
`written`.

**Refused before anything is read,** naming the cause:

- a ranking with no criterion;
- a metric name not in analyze's catalogue;
- a metric the table below does not let a ranking or a screen use, named there;
- a weight of zero or below, or outside the grammar. A zero weight would be a
  screen in disguise, since a company lacking that criterion would still be
  left out. A negative weight says what `lower` says;
- the same metric twice among the criteria;
- a bound outside the grammar, or a lower bound above the upper;
- an as-of date outside the grammar.

**Refused after the read:** a metric no stored row holds, which store's answer
names ("Each metric asked that no stored row holds is named").

**What comes back:**

- **Scored companies,** in order. Each has its place, its CIK, the year read
  and its year end, its score, and per criterion its figure and its share.
- **Companies listed apart,** each with every reason it was not scored (below).
- **Companies screened out,** each with the first condition it failed.
- **The premises of the ranking:** the request, the as-of date, the premises
  read, `RANKING_VERSION`, how many companies were scored, and for every
  company the time store says its filer was written.

A screen alone returns the passing companies in CIK order. A list ordered by
one metric is a ranking of one criterion.

### Which row each company is read at

- **Its latest year.** Of a filer's durations, the years are those the
  accepted year test passes, over every duration store holds for that filer.
  The latest is the year whose end is latest and on or before the as-of date,
  through `Date::on_or_before`. Quarters and parts of years are never read, so
  no ranking mixes them.
- **A balance is read at that year's end.** A metric stated at an instant is
  read at the instant whose date equals the year's end, character for
  character, the closing seek of `which-other-period-a-metric-reads.md`. With
  no such row, an instant criterion has no figure there.
- **Years ending in different months are compared as they stand,** and each
  row shows its year end. Asness, Frazzini and Pedersen do the same, page 42:
  "align accounting variables at the end of the firm’s fiscal year ending
  anywhere in calendar year t-1 to June of calendar year t."
- **How old a latest year may be.** On that convention, from June a
  cross-section reads years ending in the calendar year before, and before
  June the year before that. This record reads "June" as from its first
  day. A company whose latest year ends earlier than that is listed apart as
  out of date, with its year end. At an as-of date of 2026-12-17 the latest
  year must end on or after 2025-01-01. At 2026-03-01, on or after 2024-01-01,
  since a December year's report may not yet be in.
  June is `ALIGNMENT_MONTH` in `crates/analyze/src/constants/ranking.rs`,
  citing page 42. No other number enters.
- **No earlier year stands in.** Where the latest year lacks a figure, the
  company is not read at an older one.

### How figures of different units become one score

**Recommended: the share of the other companies each company beats, a tie
counting half, averaged by the weights.** For one criterion, among the `n`
companies scored:

- order the figures, `higher` or `lower` first as the criterion says;
- a company's **rank** is its position, 1 the worst. Tied companies each take
  the mean of the positions they fill;
- its **share** is `(rank − 1) / (n − 1)`, from 0 to 1. That is the share of
  the other companies it beats, counting each one it ties as half.

The **score** is the weighted mean of its shares: the sum of weight times
share over the sum of the weights. It is a fraction of one. Everything is
exact rational arithmetic, under `how-analyze-computes-and-writes-a-figure.md`,
and written once. With fewer than two companies scored, no share is defined,
and that one company comes back unscored, as the only company.

**The two sources disagree.**

- MSCI, *MSCI Quality Indexes Methodology*, May 2025, page 4:
  "outlier fundamental variable values are winsorized". "for securities that
  lie below the 5th percentile rank or above the 95th percentile rank, their
  value is set equal to the value of the 5th percentile ranked or 95th
  percentile ranked security, as applicable." Then a z-score of the figure.
- Asness, Frazzini and Pedersen, "Quality Minus Junk", *Review of Accounting
  Studies* 24(1), 2019, page 43: "we convert each variable into ranks and
  standardize to obtain a z-score". Page 45: "Using ranked z-scores as our
  explanatory variable limits the effect of outliers".

**Worked through.** *Every company and figure here is invented.* Ten
companies, three criteria: return on assets (`higher`, weight 2), debt to
equity (`lower`, weight 1) and the current ratio (`higher`, weight 1).

| Company | Return on assets | Debt to equity | Current ratio | What it shows |
| :--- | ---: | ---: | ---: | :--- |
| Alder | 0.09 | 0.40 | 1.6 | |
| Birch | 0.06 | 0.90 | 1.2 | ties Cedar on return on assets |
| Cedar | 0.06 | 0.30 | 2.1 | |
| Dune | −0.05 | −3.00 | 0.8 | equity below zero: a negative denominator |
| Elm | 0.04 | 0.20 | 40 | an extreme figure, a cash-rich shell |
| Fir | 0.07 | 1.50 | 1.1 | |
| Gorse | 0.011 | 1.10 | `input_not_applicable` | a bank, which has no current assets |
| Hazel | 0.10 | `input_unknown` | 1.4 | its debt could not be read |
| Ivy | 0.03 | 0.10 | 3.0 | |
| Juniper | −0.02 | 0.70 | 0.9 | |

Under the rules below, Dune, Gorse and Hazel are listed apart, and seven are
scored. Each method's score, with its place:

| Company | Shares (recommended) | z of the figure, as MSCI at this size | z of the figure, one pulled in each side | z of the rank |
| :--- | ---: | ---: | ---: | ---: |
| Alder | 0.750 (1) | 0.652 (2) | 0.578 (1) | 0.757 (1) |
| Cedar | 0.625 (2) | 0.259 (3) | 0.519 (2) | 0.376 (2) |
| Elm | 0.625 (2) | 0.715 (1) | 0.282 (3) | 0.373 (3) |
| Ivy | 0.542 (4) | −0.071 (4) | −0.022 (5) | 0.120 (4) |
| Fir | 0.458 (5) | −0.266 (6) | −0.012 (4) | −0.120 (5) |
| Birch | 0.417 (6) | −0.087 (5) | −0.285 (6) | −0.249 (6) |
| Juniper | 0.083 (7) | −1.201 (7) | −1.059 (7) | −1.257 (7) |

A z-score here is (figure − mean) / standard deviation, both taken over the
seven as a whole and not as a sample, and negated for `lower`. Tied figures
take the mean of their ranks wherever a rank is used. Standardizing each
composite again, as Asness, Frazzini and Pedersen do, or MSCI's mapping of it
to a quality score on page 5, would not change its order.

What comes apart:

- **The extreme figure.** By MSCI's example, "The 5th percentile security is
  the 10th ranked security" of 200, so of seven, or of any twenty or fewer,
  nothing is pulled in. Elm's current ratio of 40 then scores +2.446, and the
  six others all fall between −0.464 and −0.307. The criterion tells only Elm
  from the rest, and Elm comes first. Pulled in to its neighbour, as MSCI's
  rule would do in a set of 21 to 40, Elm falls to third. Under shares, 40 is
  one place above 3.0, as 3.0 is one above 2.1.
- **The tie.** Under shares, Cedar and Elm both score exactly 5/8. Under the
  z of the rank, the tie on return on assets narrows that criterion's spread
  of ranks from 2 to 1.982. Every one of its z-scores grows by about 1%, so
  it weighs a little more than the 2 of 4 the user gave it, and Cedar edges
  Elm, 0.376 to 0.373.
- **The z of the rank** gives the shares' order wherever no tie moves it,
  since with the same companies on every criterion it is the share, shifted
  and stretched. It differs where ties or unequal counts stretch one
  criterion more than another: a weight the user did not set.

**Why shares.** They are exact, with no root. A weight means what the user
set, whatever the ties or the count. An extreme figure is one place, with no
cut-off chosen. And the share reads in plain words: "beats three quarters of
the others". What they cost is distance. A company far ahead counts the same
as one just ahead, which is the cost Asness, Frazzini and Pedersen accept for
limiting outliers.

### A missing figure

The two sources disagree here too. MSCI, Appendix II, page 10: "If ROE is
missing, Composite Quality Z Score is not calculated and the security will not
be part of the MSCI Quality Index". Asness, Frazzini and Pedersen, page 44:
"if a particular measure is missing due lack of data availability, we simply
average the remaining ones".

**Recommended: a company is scored only where every criterion has a figure
that can be placed at its row.** Otherwise it is listed apart with every
reason. Averaging the rest is a guess: it puts the missing share at the
company's own average of the others. Worked over the same ten with that rule,
and with no figure set apart for its sign, Hazel comes first under all four
methods (0.833 by shares), on two criteria. Dune's debt to equity of −3.00 is
the best of the ten, or tied best, under every method. Gorse is ninth.

What the user is told, by reason:

- **`input_not_applicable`.** "The current ratio does not apply to a company
  of this kind: a bank has no current assets." Choosing criteria that apply to
  it ranks it. A screen for `current_ratio` absent under
  `input_not_applicable` picks out the banks and insurers, so they can be
  ranked among themselves.
- **`input_unknown`.** "The tool could not read debt from this company's
  filings, so debt to equity has no figure. It is left out rather than
  guessed."
- **A missing price:** `no_price`, `basis_unproven` or `currency_unproven`, or
  priced at a valuation date other than the one named. "No price was found
  for this company at the valuation date, so its price criteria have no
  figure." A ranking on a price criterion ranks the valued shortlist, since
  "**Screening makes no price call.**" (`price-provider.md`).
- **Anything else:** `declined` ("the figure is undefined for this company
  this year"), `no_period`, not held, no instant at the year's end, no year,
  out of date, or outside the metric's range (below). Each is named with the
  criterion it struck.

### Which metrics a ranking or a screen can use

Numbered as in `DERIVATIONS`. A figure **outside its range** neither matches a
bound nor gets a place, and the company is listed apart: "reads the wrong
way".

| # | Metrics | Ranked and screened | Why |
| :--- | :--- | :--- | :--- |
| 1–4, 6–9 | margins, interest coverage, liabilities to assets, the three liquidity ratios | yes | ratios whose denominators are not below zero, read with their sign |
| 5 | `debt_to_equity` | yes, at zero or above | below zero, equity is below zero, and the most indebted reads as the least |
| 10, 11, 13 | the three payouts | yes, above zero | below zero is a dividend paid out of a loss or negative free cash flow. Zero is a company that paid nothing, or one whose dividend read zero by silence, and "a composite that rewards a low payout would rank such a filer well" (`canonical-concepts-open-questions.md`) |
| 12, 14 | the two coverages | yes | a loss gives a coverage below zero, which reads the right way |
| 15, 16 | `return_on_assets`, `asset_turnover` | yes | total assets are not below zero |
| 17–20 | the returns on equity, common equity, capital employed and invested capital | **not yet** | over a capital below zero, "an operating loss reads as a positive return" (`capital-employed-invested-capital-and-nopat.md`), and the stored figure does not show the capital's sign |
| 21, 22 | `retention_per_share`, `sustainable_growth_on_common_equity` | **not yet** | a loss gives a retention of one or more, which reads as keeping everything, and 22 also carries 18's capital |
| 23, 52, 53 | the streak and the two increase counts | yes | counts, capped, so many tie at the top |
| 26 | `dividend_growth_rate` | yes | a rate |
| 24, 27, 54, 56 | the four values per share | **no** | an amount per share compares share counts and currencies, not companies. Its price ratio, 25, 28, 55 or 57, is the form that compares |
| 25, 28, 29–36, 50, 51, 55, 57 | margins of safety, price ratios, yields, Altman's X4 and score | yes, with a price | each declines at a denominator of zero or below already |
| 37–45 | Piotroski's nine signals | screened, not ranked | a yes or a no gives two places, so its weight only decides how far every yes jumps. 46 is the author's count of them |
| 46 | `piotroski_f_score` | yes | a count from 0 to 9 |
| 47–49 | Altman's X1, X2 and X3 | yes | over total assets, which decline at zero or below |

Each range's only bound is zero, and its reason is the row's. Every metric
the table marks yes that joins amounts lands only after the two-currency
record's task 3.

**What lets 17 to 22 in.** The ranking needs to know that a return's capital
is above zero, and that earnings are. No stored cell shows it, and a query
cannot ask it. Reading it from the kept history would be recomputing from
filings. Damodaran, "Return on Capital (ROC), Return on Invested Capital
(ROIC) and Return on Equity (ROE): Measurement and Implications", 2007, page
12, <https://pages.stern.nyu.edu/~adamodar/pdfiles/papers/returnmeasures.pdf>,
says many firms have a book value of equity below zero, and "When this
occurs, the return on equity becomes a meaningless number". The capital
record read no such source. So a record of analyze's own should decide
whether these metrics are absent at a capital of zero or below, or at a loss
for 21 (task A below). Once it lands, a task moves them into the table.

### Ties, order and the set a score is relative to

- **Ties in the score** share a place: one more than the number of companies
  scoring higher. Within a place, companies are listed by CIK, character for
  character, as store orders ties. No criterion breaks a tie, since that would
  be a weight the user did not set. MSCI breaks ties by "a higher weight in the
  Parent Index", page 5, which needs a price.
- **The same every time.** The same stored rows and the same request give the
  same places and figures. Shares and scores are exact, the order is of exact
  numbers, and nothing reads a clock, a random number or a hash's order. Input
  order does not matter.
- **Relative to the companies scored.** The set is every company held under
  the premises named, passing the screen, read at an up-to-date year, with a
  figure in range for every criterion. Adding or removing one company, or a
  filer written again, can move every other company's share. The answer says
  how many were scored.

### A published cut-off

A published cut-off the tool offers stands as a named constant in
`crates/analyze/src/constants/`, in its method's file, quoting its page, as
`altman-z-score.md` says: "A later record that makes a metric of the score's
side of a cut-off puts that cut-off in `constants/altman.rs` as a named
constant quoting its page, and nowhere else." The tool offers it as a bound
the user can pick, and the user still chooses the side and whether the bound
is inclusive.

- **Altman's `1.81`** becomes `ALTMAN_ZONE_OF_IGNORANCE_LOWER_BOUND`, quoting
  page 18 of the copy that file cites, as `altman-z-score.md` quotes it: "I
  advocate using the lower bond of the zone-of-ignorance (1.81) as a more
  realistic cutoff Z-Score than the score 2.675." The pages that record
  quotes do not say whether 1.81 itself lies in the zone, so the bound's side
  and inclusion stay the user's.
- **Every number the method needs:** 0 and 1, on the literals allowlist; the
  ranges' bound, zero; `ALIGNMENT_MONTH`, June, citing page 42; and
  `RANKING_VERSION`, beside `METHOD_VERSION`, which moves when a rule here
  changes. The tie's half is a mean of positions and needs no literal, as the
  averaged balance needs none.

### Anchor 6 and the invariant, and what is recorded

**Why the score breaks neither.**

- **Anchor 6:** "Every number the user sees comes from the analyze stage."
  The score and each share are computed in `vfi-analyze`, by its arithmetic,
  and written by its one writer. Their inputs are figures analyze wrote and
  the user's request. Nothing from the AI layer can reach them.
- **The invariant:** "Ranking and screening are queries and combinations over
  that table." The rows come from one store query. The score is a combination
  of their figures. Nothing is read from a filing or recomputed, so a new
  screen recomputes nothing.

**Where it runs.** `rank` is a pure function in `vfi-analyze`. A caller above
the stages reads store through `Reads::query` and `Reads::held` and hands
`rank` the rows. Which crate calls it is M6-04's, and this record adds no edge.

- Store's query cannot ask for a filer's latest year, since the year test is
  analyze's. Nor can it ask a condition that joins an instant row to its
  year's row. So the caller asks the metrics named, at every period, with no
  condition, and `rank` applies the screen to the row it reads. Nothing new is
  asked of store.
- The read is about 24 cells per metric per filer, from the storage record's
  measure of 6,895 cells over five filers and 57 metrics. Five metrics over
  7,997 filers is about a million cells. Task 1's benchmark holds the cost.

**Recorded with each ranking,** so it can be made again: the request, the
as-of date, the premises read, `RANKING_VERSION`, and each company's period
read and the time its filer was written. The same rows and the same request
give the same answer. Store keeps no earlier rows, so a ranking can be made
again only while its filers' written times are unchanged, and the times show
whether they are. The ranking itself is not stored.

### The default composite is not chosen here

The next record chooses it under this method. It must state:

- each criterion, its direction and its weight, each with a reason, as a
  preset in the settings layer, as anchor 5 asks of a default;
- that it reads no price, since GOALS.md asks for one that works "with no
  price data, using filing-derived metrics only". So it draws only on metrics
  the table marks yes with no price;
- which kinds of company it can score. A criterion a bank or an insurer lacks
  by its nature lists them apart. `canonical-concepts.md` says the default
  "must either work with fewer inputs for financials or exclude them". Under
  this record that means choosing criteria every kind has, or saying that they
  are listed apart;
- which of its criteria wait on the two-currency record's task 3, or on task
  A.

### In plain words

**What a score says.** A score says how a company compares with the other
companies in the same list, on the measures you chose. For each measure, the
tool counts how many of the others the company does better than. 0.75 means
it beats three quarters of them. The overall score is the average of those
counts, with each measure counted as much as you weighted it. The figures come
from each company's most recent annual report.

**What it does not say.** It does not say a company is good, only that it
looks better than the others in this list on these measures. The best of a
weak group still looks good. It is not a forecast, and it is not advice to buy
or sell. The tool never gives that.

**Reading a high and a low score.** A high score means the company beat most
of the others on the measures you weighted most. A low one means most of the
others beat it. A middling score can hide two very different companies. One is
average on everything. The other is excellent on one measure and poor on
another. Look at each measure's count beside the score.

**Why a weight is a judgement.** Giving debt twice the weight of profit says
that debt matters twice as much to you. No fact in a company's accounts says
that. Two careful people can weight differently and both be reasonable. The
tool does what you choose and records it with the result.

**Where a ranking misleads.**

- **It only compares.** Add or remove one company and every other score can
  move.
- **It hides distance.** A company just ahead and one far ahead count the
  same.
- **One year can be unusual.** A one-off sale or loss moves that year's
  figures.
- **Industries differ.** A shop and a utility have different normal debt and
  liquidity. A ranking across industries rewards the industry as much as the
  company. You can screen to one kind of company first.
- **Left out is not bad.** A company listed apart, such as a bank on a
  measure banks do not have, has not been measured. It has not failed.
- **Some figures read the wrong way.** A company with debts larger than
  everything it owns shows a negative debt-to-equity figure. That looks like
  no debt at all. Such a figure is listed apart, never ranked.

### For the owner

**A reading of anchors 2 and 3.** The score is computed in analyze, from rows
store kept, which a caller above the stages reads and hands back.

- **Anchor 2:** "A later stage never calls an earlier one." No stage calls
  another. The caller is above the stages, as the owner accepted for
  `vfi-valuation` on 2026-12-15. One item goes round: stored figures go back
  into analyze. They are analyze's own output. The analyze record already
  sends the stored history back to analyze: replaying "a stored result means
  running analyze over the stored history and price crossing, under the
  stored settings, at the stored method version".
- **Anchor 3:** "Every boundary between stages is a typed, versioned
  contract." What goes back is written in `analyze-store` v5's own terms:
  figures in its grammar, metric names, its reason names, periods and
  premises. `rank`'s input type is built from those, so no new contract is
  needed.

No design avoids a reading. Computed after store, the score needs a reading
of anchor 6 instead. *Recommendation: accept this reading. It keeps anchor 6
as written and keeps the score under analyze's gates.*

### The tier: Structural

- **Not Routine.** It adds an entry point to analyze, supersedes sentences of
  two accepted Structural records, and sets what every screen and ranking
  does.
- **Not Constitutional.** No anchor, gate, tier, protected path, scope or
  contract moves. The reading of anchors 2 and 3 is set apart for the owner.

### The implementing tasks, in order

Every figure in their tests is invented.

1. **The screen and the ranking in analyze.**
   - **Owns:** a new `crates/analyze/src/rank.rs` and
     `crates/analyze/src/rank/`; `crates/analyze/src/lib.rs`;
     `crates/analyze/src/date.rs`, for its module comment and any field
     reader; `crates/analyze/src/metrics/reading/year.rs`, so the test reads
     periods; `crates/analyze/src/metrics/mod.rs`, to list the catalogue's
     names; `crates/analyze/src/method.rs`, for `RANKING_VERSION`; a new
     `crates/analyze/src/constants/ranking.rs` and
     `constants/mod.rs`; `constants/altman.rs`, for the one bound;
     `crates/analyze/tests/rank.rs` and `crates/analyze/tests/bench.rs`; a new
     `benchmarks/analyze/`; `benchmarks/thresholds`; and the
     `docs/adr/README.md` rows for the two superseded sentences.
   - **Exclusive:** no. **Protected:** none. The benchmark gate finds a new
     stage under `benchmarks/` without a change to `scripts/gates.sh`.
   - **Order:** after the two-currency record's task 3, since it ranks and
     screens on metrics that record marks Joins. After the storage record's
     task 2, which also writes `benchmarks/thresholds`.
   - **Tests:**
     - the worked set's shares, scores, places and the three listed apart;
     - the Cedar and Elm tie sharing second place, listed by CIK;
     - the same answer for every order of the input rows;
     - every refusal above;
     - the latest year over a quarter ending later, an overlapping year, an
       instant missing at the year's end, and the out-of-date limit either
       side of the first of June;
     - each range, at zero and either side of it;
     - every name in `DERIVATIONS` placed in the table exactly once, so that a
       new metric turns it red until it is placed;
     - one company scored, with no share.
2. **The caller.**
   - **Owns:** the ranking call in the crate M6-04 names, and its test, which
     writes invented hand-overs to a store in a temporary directory, ranks
     them, and gets task 1's worked answer.
   - **Exclusive:** no. **Protected:** none, if M6-04's tasks have given that
     crate its edges onto store and analyze. Adding them is M6-04's.
   - **Order:** after task 1, and so after the two-currency record's task 3,
     and after the storage record's task 2 and the M6-04 task that builds
     that crate.

**Also queued, not this record's to decide:**

- **Task A:** a record, `docs/adr/` under a slug of its own, proposing whether
  returns 17 to 20 are absent at a capital of zero or below and retention 21
  at a loss, from Damodaran's page 12. Not exclusive, and no protected path.
  Its own tasks then change those metrics, and a last one moves them into the
  table, owning `crates/analyze/src/rank/`.
- **The default composite's record,** after task 1.

## Alternatives

- **The z-score of the figure, winsorized (MSCI).** It keeps distance.
  Rejected: below 21 companies its pull-in moves nothing, so one extreme
  figure decides a criterion, as Elm shows. Its own example is a set of 200.
  It needs a square root, and a figure over a negative denominator becomes a
  large z the wrong way: Dune's −3.00, not set apart, scores +2.647.
- **The z-score of the rank (Asness, Frazzini and Pedersen).** It is the close
  second, and gives the same order wherever ties and counts are equal.
  Rejected because ties and unequal counts change the weights, and because it
  needs a root and reads less plainly.
- **Plain ranks, 1 to n.** Rejected: a rank of 5 means different things in a
  list of 7 and of 700. The share is the rank put on one scale.
- **Averaging the remaining criteria (page 44).** Rejected above: it guesses,
  and in the worked set it puts Hazel, whose debt could not be read, first.
- **A missing figure as the worst, or as the middle.** Rejected: either places
  a company high or low because a figure is missing.
- **Every company at its year ending in one calendar year,** exactly as page
  42 aligns them. It is the most comparable. Rejected because it can read a
  company's year before last when a later year is already filed. Kept as the
  limit on age.
- **The score computed after store, in a crate of its own.** Anchor 2 would
  hold without a reading. Rejected: a number the user sees would not come from
  the analyze stage, so anchor 6 would need the reading instead. The year test
  would need a second copy, and the literals and purity gates would need
  extending to that crate.
- **The score in store's SQL.** Rejected: the accepted record says store
  computes no score, and anchor 6 would not hold.
- **Ranking returns over a capital below zero, with a mark.** Rejected: the
  number is still wrong, and a ranking reads the number, not the mark.

## Consequences

**Easier:**

- A new screen or ranking reads store only and recomputes nothing.
- Every score is exact and can be made again from what it records.
- A missing figure always shows, with its reason, and never moves a score.

**Harder:**

- Strict scoring lists apart every company missing any criterion. Many
  debt-free filers read their debt as `Unknown`, so debt to equity leaves them
  out. A default composite has to choose with that in mind.
- The four returns, retention and sustainable growth cannot be criteria until
  task A and the task after it land.
- A ranking reads every period of the metrics it names. The benchmark watches
  the cost.
- Shares lose distance.

**Expensive to reverse:** little, since no ranking is stored. If rankings are
ever kept, `RANKING_VERSION` says which rules made each one.

## Enforcement

This applies anchors 4, 5 and 6, and the ranking invariant. It edits none.

- **Anchors 4 and 5.** `rank` is in `vfi-analyze`, so `purity`, `ambient` and
  `literals` read it as they read every metric. `ALIGNMENT_MONTH` and the
  Altman bound stand in `constants/` with their pages.
  - **Gap:** nothing checks that a citation says what it is cited for.
- **Anchor 6.** Every score and share is written by analyze's writer.
  - **Gap:** nothing stops a caller or the shell combining figures itself.
    Only review sees it.
- **Every metric placed.** Task 1's test fails on a metric the table does not
  place.
  - **Gap:** a range the table does not know. A margin over a revenue below
    zero reads the wrong way, and nothing marks it or counts how often it
    happens.
- **The same answer every time.** The test that permutes the input holds it.
- **A ranking made again.** The written times show when its filers changed.
  - **Gap:** store keeps no earlier rows, so a changed filer's old ranking
    cannot be made again.
- **What the caller hands.** Nothing checks that the caller hands `rank`
  every duration of each filer. A filer missing one could pass the
  year test it should fail. Task 2's test hands a filer whose overlapping
  year must be refused.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach, for the score, the screen and
  the second entry point. The part under "For the owner" is not the decider's.
  The owner approved it on 2026-12-17: stored figures go back to analyze to be
  scored, read and handed over by a caller above the stages.
- **Checked:**
  - The worked example, computed again from its invented figures: every score
    and place, the z-scores of the current ratio, the tied spread, and what
    averaging the remaining criteria does.
  - The quotations, against the repository and against MSCI, *Quality Minus
    Junk* and Damodaran as served, each on the page given.
  - That each price ratio declines at a denominator of zero or below, and both
    enterprise value multiples at an enterprise value of zero or below, against
    their conditions in the code.
- **Verdict and why:** Accepted. The strongest rival is the z-score, which the
  published indexes use and which keeps how far apart two companies are. It
  loses because one extreme figure moves every other company's score, and
  because a share of companies beaten can be explained in one sentence. Listing
  a company apart when a criterion has no figure is strict, but averaging what
  is left puts a company first for the figure it lacks.
- **What would have changed it:** a source showing that distance matters to
  these criteria more than outliers harm them; or a first real pass in which so
  many companies are listed apart that a ranking says little.
- **For task 1 to settle in its tests:** a company whose newest year-long
  duration fails the year test because another overlaps it is read at an older
  year. The answer shows the year read, and should also say a newer one was
  passed over.
- **Flagged for the human:** many debt-free companies will be listed apart when
  debt is a criterion, because their filings do not mention debt and the tool
  does not read silence as zero. The default composite's record has to weigh
  that.
