# The dividend quality heuristics are the six criteria Investment Quality Trends publishes for its Select Blue Chips; filings form three of them, two as twelve-year counts of years that rose and one as the share count v2 already carries, and the tool names the other three as unread and never forms the source's five of six

- **Status:** Accepted
- **Authority:** Structural
- **Proposed:** 2026-12-15, by `M5-92`
- **Decided:** 2026-12-15, by the decider
- **Touches:** the "quality heuristics" of GOALS.md's fifth M5 criterion,
  which no record defines. It applies the owner's ruling of 2026-12-15 on what
  those words mean, and sets no scope of its own. It fixes the names and
  meanings of two metrics, which cross `analyze-store` as characters, at v1
  and at the v2 `M5-88` publishes, and no byte of either moves. It puts one
  number in `constants/`, reaches two existing conditions from their one
  definitions, and adds no setting, no condition and no reason. Each metric
  is a new consumer of a concept that already lists consumers in
  `canonical-concepts.md` (Accepted): `dividends_declared_per_share` and
  `earnings_per_share_diluted`. No accepted sentence is superseded. No
  contract's bytes, no schema, no edge, no gate and no dependency move.
  Nothing here is implemented.

## Context

GOALS.md's fifth M5 criterion lists "growth rate and streak, retention and
sustainable growth, quality heuristics, and dividend-based valuation". Every
item but "quality heuristics" has a record. Deciders carried it from
2026-10-14 onward as having "no reading in any record".

**The owner's ruling.** `sessions/2026-12-15-lead.md`, in pull request #472:

> **Dividend quality heuristics (M5-92).** Ruled: the six blue chip criteria
> Investment Quality Trends publishes are what GOALS.md's "quality
> heuristics" means, as a starting point. Two of the six read data no source
> here supplies, so the tool never shows the source's own verdict, "at least
> five of the six". It shows the criteria it can read, each by itself, and
> names the ones it cannot.

And for this record and the one on Graham's screens: "Each says in plain
words what every figure it proposes measures, how to read a high and a low
one, and where it misleads." GOALS.md's M7 asks the same of every figure.

**What this record takes the words to cover.** The ruling fixes the six. Which
of them filings can form, how, and what the tool shows for the rest are this
record's own reading, and it is offered as that. What it leaves for the owner
is listed at the end of Consequences.

Some things are already fixed, and this record restates them as fixed:

- **The series.** `which-duration-precedes-a-duration.md` (Accepted): a metric
  "is stated over a year when its source states it over a fiscal year"; a
  series is the year-before seek repeated; a gap gives `no_period` with
  `preceding_year`, "Every read is made, and none stops another", "Identical
  reasons are not merged". It rejected "The streak as a lower bound where the
  history runs out", because the figure would mean exactly k for one filer
  and at least k for another, "under one name". It rejected an uncapped
  streak because "structured histories start in 2009 to 2011". And it said
  "A raising streak is another metric, under a record of its own."
- **The readings.** `crates/analyze/src/metrics/reading.rs` holds
  `over_years`, which reads a concept at each of n years ending at the year
  computed at and gives every number or a reason for each read that gives
  none: "The window is `years` reads whatever they give: it is never
  shortened to the years found." `Year::series` has no bound of its own. The
  history is the only limit.
- **Which filing sets a value.** `which-filing-sets-the-value.md` (Accepted):
  "Among the filings that answer a period, the one filed last sets the value".
- **A split across years of per-share figures.** The share-basis rule of
  `what-analyze-takes-and-returns.md` (Accepted) governs when "A price can be
  put beside a figure whose unit is `currency_per_share` or `shares`", and no
  other comparison. For a window of per-share figures with no price,
  `dividend-discount-valuation-and-margin-of-safety.md` (Accepted) says what
  holds: "Each was set by the last filing that quoted its period. A split at
  year S restates the years the filings after S still quote, and the older
  ones keep the old basis." It leaves that exposure open and names the one
  way to close it, "The basis date through `canonical-concepts` v3", and adds
  that "`dividend_growth_rate` reads two years across the same exposure, and
  its record does not name it."
- **Settings, constants and screens.** The analyze record: a methodology
  constant is "a value the metric's cited source fixes"; "A threshold the
  user applies to stored metrics when screening or ranking is not a setting.
  It is a ranking criterion, which is M6's, because it changes no number
  analyze computes." `altman-z-score.md` (Accepted) read that as "No cut-off
  enters analyze" where no derivation reads one.
- **The silence test.** `canonical-concepts-open-questions.md` (Accepted):
  "silence reads as zero only where a wrongly-read zero cannot flatter the
  company on any metric that consumes the concept". v2 gives
  `dividends_declared_per_share` a conditional silence, zero when "the
  period's facts are silent on this concept and on dividends_paid alike".
  `earnings_per_share_diluted` and `shares_outstanding` are silent as
  `Unknown`.
- **The existing dividend metrics.** `dividend_streak` counts consecutive
  years above zero, "counted to at most dividend_streak_years years", preset
  10. `dividend_growth_rate` is the compound rate between the year computed
  at and the year `dividend_growth_years` before it, preset 5, and "Every
  year between is found as a year and none is read".
- **The site, cited already.** `relative-dividend-yield.md` (Accepted) cites
  these pages beside Weiss and Lowe, *Dividends Don't Lie*, 1988, which it
  names as not read.

## Decision

### The six, and which filings form

| # | As the basics page prints it | Formed from filings? | What the tool shows |
| :--- | :--- | :--- | :--- |
| 1 | "Dividend increases 5 times in the last 12 years" | in part: years whose declared total rose, not raises | `dividend_per_share_increase_years`, new |
| 2 | "S&P Quality Ranking in the “A” category" | no | named as unread |
| 3 | "At least 5,000,000 shares outstanding" | yes | `shares_outstanding`, the concept as it stands |
| 4 | "At least 80 institutional investors" | no | named as unread |
| 5 | "At least 25 years of uninterrupted dividends" | no, not from the structured history | named as unread, beside `dividend_streak` under its own name |
| 6 | "Earnings improved in at least 7 of the last 12 years." | yes, under this record's reading of "earnings" | `earnings_per_share_increase_years`, new |

**The source's verdict is never formed.** The basics page says a stock
qualifies "after it has met at least five of the six following
qualifications and may remain with four criterion." Three of the six are
unread, so at most three can be shown. Three can never be five, and a
four-to-remain cannot be told either. No metric, no screen and no view
counts criteria met. The ruling says so, and the arithmetic leaves no other
answer.

**No single criterion is judged either.** No metric states that a filer
meets or fails one criterion. The numbers the pages print, 5, 7, 5,000,000,
80, 25 and the "A" category, enter analyze nowhere: no constant, no setting
and no metric. The reasons:

- Two of the three readable criteria are this record's readings and not the
  source's measures (below). A pass at the source's number on a reading that
  runs above the source's count would be a pass the source did not give.
- Which side of a number a stored figure falls on is a comparison of a stored
  figure with a threshold, which the analyze record gives to M6. Altman's
  cut-offs and Piotroski's portfolio cut-offs were kept out of analyze for
  the same reason.
- **Showing a number is not judging by it.** Beside each figure, the tool may
  print the source's own words, as the source's, with this record's account
  of how the figure differs. Where that text is written, once, with the page
  cited, is M7's. A screen a user sets at any number, the source's included,
  is M6's.

### What a metric is here, and what a screen is

- **Metrics, in analyze, M5:** the two counts. Each is a figure analyze
  derives from the history and nothing else, computed for every filer at
  every year it can be, with or without a price.
- **Not a metric:** the share count. Criterion 3 asks for a filing fact as
  it stands. Analyze would derive nothing, so it adds no metric. The history
  goes to store with every result. Whether M6 screens on a concept as store
  holds it, or needs it in the metric table, is M6's to decide and is named
  open below.
- **Screens, M6:** any threshold over either count or over the share count.
  M6 has no screen for five of six, by the ruling.
- **Neither:** the three unread criteria. Each is named, with this record's
  reason, wherever the tool shows the others. No metric that is always
  absent stands in for one. The six reasons are closed, and none means "no
  source exists". A figure absent at every filer forever would be no figure.

### Where the pages differ from each other

Both pages were opened again in this run (see Source). They do not say one
thing:

- **Criterion 1.** The basics page counts events, "Dividend increases 5
  times". The explanations page counts years, "dividend increases in five of
  the last 12 years". Filings hold a declared total per year, so only years
  can be read. This record reads the explanations page's wording, and still
  differs from it (below).
- **Criterion 2.** The basics page asks for "the “A” category". The
  explanations page says a company "must initially have at minimum an A-
  Quality Ranking" and "may remain in the roster if its Quality Ranking
  declines to a B+". Neither enters analyze.
- **Criterion 4.** The explanations page says "there is nothing magical about
  the number 80", and that they "prefer to find that 80 or more institutions
  hold 50 percent of the common shares outstanding".
- **Criterion 6.** Neither page says whether "earnings" is per share or a
  total. The explanations page speaks of "a proven ability to grow the net
  earnings of its company". It quotes Standard & Poor's ranking as "based on
  per-share earnings and dividend records". This record's choice is below.
- **Criterion 3** reads "At least 5,000,000 shares outstanding" and is headed
  "At Least 5 Million Shares Outstanding". These agree.
- **Criterion 5's** explanation is printed twice on the explanations page,
  word for word.

### The window: twelve years, compared each with the year before

Both counts are stated over a year Y, under the series record's test: the
source states each criterion over years.

- **"The last 12 years" are the twelve years ending at Y.** Each of them is
  compared with the year before it. So the metric reads thirteen years: Y
  and the twelve before it. A rise in the earliest of the twelve needs the
  year before it, so twelve comparisons need thirteen reads. The count runs
  from 0 to 12.
- **The twelve is a constant.** The source fixes it and gives its reason. The
  explanations page: "Both Criterions 1 and 6 reference 12 years", and "The
  average business/economic cycle lasts approximately four years. Over the
  course of 12 years then, the economy and markets will go through three
  complete cycles." Under the analyze record that is "a value the metric's
  cited source fixes". A user who wants a different window wants a different
  metric. So it is not a setting.

| Constant | Value | File | Source |
| :--- | :--- | :--- | :--- |
| `SELECT_BLUE_CHIP_YEARS` | `12` | `crates/analyze/src/constants/select_blue_chip.rs`, new, the one file for the method | the basics page's criteria 1 and 6, and the explanations page's "Both Criterions 1 and 6 reference 12 years" |

It is a `usize`, as `PIOTROSKI_SIGNALS` and `MOST_WEEKS` are. The reads are
`SELECT_BLUE_CHIP_YEARS` plus one. One is on the literal allowlist as "a
count's step". No other number enters the derivation.

- **The reads are `over_years`,** the one function that reads n years and
  never shortens the window. Every read is made. The reasons stand in series
  order, the year computed at first.
- **A count over fewer than twelve comparisons is not a figure.** Where any
  of the thirteen reads gives a reason, the metric is `Absent` with those
  reasons, one for each read that gave one.
  - A filer whose structured history holds eight years has not failed a
    twelve-year test. It has not been tested. A count of 4 over 7
    comparisons, beside a source that asks for 5 of 12, would read as a fail
    the source did not give. Counting the missing years as no rise would
    make that fail.
  - Counting over the years found would make the same name mean "of 12"
    for one filer and "of 7" for another. The series record rejected the
    streak as a lower bound for that reason.
  - Scaling the count to twelve would invent five years.
- **How far the readings reach.** Nothing in `Year::series` or `over_years`
  bounds the window. The history does: the series stops at the first year it
  cannot find, at a gap, at a fiscal-year change it cannot bridge, or at the
  history's start. Structured histories start in fiscal 2009 to 2011, so the
  first year with thirteen years behind it is fiscal 2021 to 2023. With
  fiscal 2025 the latest year most histories hold, a filer whose history runs
  unbroken has a figure at three to five of its years, and is absent at
  every earlier one. The count gains one year each year. No committed fixture
  holds thirteen years: the suspension fixture's calendar years run 2018 to
  2024, which is seven. The proof is built through `History::of`.

### `dividend_per_share_increase_years`

**What it counts.** The number of years among the twelve ending at Y whose
`dividends_declared_per_share` is above the year before's, while the year
before's is above zero.

Let D₀ be the figure at Y and Dₖ the figure k years before Y, for k from 1
to 12. Year k, for k from 0 to 11, counts one when Dₖ > Dₖ₊₁ > 0.

| Year k against year k + 1 | Counts |
| :--- | :--- |
| above it, and year k + 1 above zero | one |
| equal to it, flat | nothing |
| below it, a cut | nothing |
| above it, and year k + 1 zero: a start, or a restart after a year of nothing | nothing |
| zero, after a year above zero: a suspension | nothing |

- **A start is not a raise.** A dividend that begins, or returns after a year
  of nothing, has risen from zero. That is not a board raising a dividend it
  already pays, which is what the criterion counts. The streak shows the
  break.
- **It keeps the silence test.** A wrongly-read zero at year k removes the
  rise into year k and, by the rule above, the rise out of it. It can only
  remove a rise, never add one. So it cannot flatter, and v2's silence zero
  stays true of this consumer as `canonical-concepts-open-questions.md`
  requires. Counting a rise out of zero would break that: a filer silent one
  year by a registry miss would gain a raise it never made.
- **A zero at Y is not a condition.** The year counts nothing, and the figure
  counts the years before it. It is the unflattering direction.
- **A negative dividend declines,** with `negative_dividends_declared_per_share`,
  reached from its one definition beside the streak. The streak, the growth
  rate, the yield and the dividend discount value decline on it already. No
  rise or fall is defined across a dividend no share received.
- **It compares by value,** exactly, through the arithmetic record's
  comparison and sign. A one-cent rise counts as much as a doubling.
- **D is the total,** regular and special together, as v2 carries it.

**How it differs from the two that exist.**

| | `dividend_streak` | `dividend_growth_rate` | `dividend_per_share_increase_years` |
| :--- | :--- | :--- | :--- |
| Asks | did each year pay? | how fast did it grow, end to end? | in how many years did it rise? |
| Years read | back from Y until a year that did not pay, at most `dividend_streak_years` (10) | two: Y and the year `dividend_growth_years` (5) before | thirteen, every one |
| A year between | read, and a zero ends the run | found as a year and never read | compared, each with its neighbour |
| A flat dividend for ten years | 10 | `0` | 0 |
| A cut and a recovery | the run is unbroken if no year reached zero | only the two ends matter | each rise after the cut counts |
| Magnitude | none | the whole of it | none |
| Window | a setting | a setting | the source's constant |

A filer can show a streak of 10, a growth rate of `0` and a count of 0: it
paid every year and never raised. Or a count of 6 and a negative growth rate:
it raised six times and then cut deeply. The three answer different
questions, and none stands in for another.

**Conditions,** in the order the entry lists them: `start_not_a_date`,
`end_not_a_date`, `not_a_year`, `overlaps_another_year`, by their constants;
`negative_dividends_declared_per_share`; then `input_not_a_decimal`, generated
from its one definition. The year test comes first, and at a duration that is
not a year it is the one reason and no read is made. The negative condition
is asked only where all thirteen reads gave a number, as the series record
fixes, so an `Unknown` year beside a negative one gives the `input_unknown`
alone.

### `earnings_per_share_increase_years`

**What it counts.** The number of years among the twelve ending at Y whose
`earnings_per_share_diluted` is above the year before's. Let Eₖ be the
figure k years before Y. Year k, for k from 0 to 11, counts one when
Eₖ > Eₖ₊₁.

| Year k against year k + 1 | Counts |
| :--- | :--- |
| above it, whatever either sign | one |
| equal to it | nothing |
| below it | nothing |

- **"Earnings" is diluted earnings per share, from continuing operations.**
  This is the record's reading, and the owner may rule otherwise. The
  reasons:
  - The figure a shareholder holds is a share. Net income grows when a
    company issues shares to buy another, while each share earns no more.
    Per share, an acquisition paid in stock improves the count only if each
    share earns more.
  - The page's ranking, which criterion 2 uses, is described as "based on
    per-share earnings and dividend records". Criterion 1's dividend is per
    share too.
  - v2's concept is from continuing operations, so a sale of a business does
    not count as improved earnings.
  - The cost is the split exposure, which net income would not carry. It is
    stated below, with the direction of each case.
- **A loss is a value.** A loss that narrows counts as improved, since the
  figure rose. A year of profit after a year of loss counts. v2 says
  "negative is a value", and the page does not say a loss year is treated
  otherwise. The plain words below say where this misleads.
- **No condition but the year's.** A zero, a negative and a flat year are
  each a number to compare. No division is made. The conditions are the four
  year conditions and then `input_not_a_decimal`.
- **The silence test does not arise.** `earnings_per_share_diluted` is silent
  as `Unknown`, so a missing year is `input_unknown` and the metric is absent.

It has no existing neighbour among the dividend metrics. Piotroski's ΔROA
compares one year's return on assets with the year before's, once. Graham's earnings rule
is `M5-93`'s record, and nothing here decides it.

### Missing, flat, negative and restated years, for both

| Year read | `dividend_per_share_increase_years` | `earnings_per_share_increase_years` |
| :--- | :--- | :--- |
| not found: a gap, the history's start, a fiscal-year change not bridged | `no_period` with `preceding_year`, for it and each year beyond; no figure | the same |
| `Unknown` | `input_unknown`, naming the concept and the year; no figure | the same |
| `NotApplicable` | cannot arise: the concept applies to every kind | the same |
| flat against the year before | counts nothing | counts nothing |
| zero | counts nothing, and the year after it counts nothing | a number like any other |
| negative | `declined` with `negative_dividends_declared_per_share` | a number like any other |
| restated by a later filing | the figure the last filing to quote it states, as v2 resolves it | the same |

**A restated year.** The count reads each year as v2 resolved it, which is
the last filing's figure. Most restatements reach every year a later filing
quotes, and those years stay comparable with each other. The risk is the
boundary between the years a later filing restated and the older years it
no longer quotes. Two kinds of restatement do that:

- **A split.** Below.
- **A business discontinued.** Later filings re-present the years they quote
  without it, so continuing-operations earnings per share falls for those
  years if the business made money, and rises if it lost money. The older
  years keep it. At the boundary the comparison sets two scopes against each
  other. A profitable business sold makes a spurious fall. A loss-making one
  closed makes a spurious rise, which flatters. Nothing in v2 marks the
  boundary.

### Splits

The accepted records say this, and this record follows them:

- **The share-basis rule does not apply.** Neither count reads a price, so no
  pair of a figure and a close is formed. Neither metric reads the crossing,
  and each is computed with no key.
- **The exposure is open,** as the dividend discount record leaves it. Each
  year's figure is on the basis of the last filing that quoted it. A split
  restates the years later filings quote and leaves the older ones. So a
  window that holds a split can hold two bases, and the comparison across the
  boundary compares them.
- **Which way it moves the count.**
  - **A forward split,** two for one or more, makes the old-basis year read
    higher than the new-basis year after it. The comparison across the
    boundary reads a fall. A true rise there is lost. The count can only go
    down. This is the common case among dividend payers, and it does not
    flatter.
  - **A reverse split,** one for eight say, makes the old-basis year read
    lower. The comparison reads a rise where there may have been none. The
    count can go up. This flatters, and nothing marks it.
- **Why the crossing's split list is not used.** It is there only when the
  caller asked for prices with a key. A count that declined on a split with
  a key and gave a number without one would differ by whether a key exists,
  for a figure that reads no price. And the list cannot say where the
  filings' basis boundary falls, only that a split happened.
- **What would close it** is the one route the accepted records name: each
  value's basis through `canonical-concepts` v3. This record does not propose
  it. It is named for the owner below.

### By kind

Both concepts apply to every kind, so every kind is computed where every
read gives a number: `operating`, `bank`, `insurer`, `reit` and
`investment_company`. The dividend metric does not read `dividends_paid`.
v2's conditional silence reaches it as the table above says: the zero arm is
a year of nothing, and the `Unknown` arm is `input_unknown`.

### The three unread criteria

- **2, the Standard & Poor's ranking.** It is Standard & Poor's own grade.
  The page quotes S&P: "The rankings are generated by a computerized system".
  No filing states it and the price source does not carry it. The tool does
  not approximate it. A grade this record built from earnings and dividends
  would be presented as S&P's when it is not.
- **4, the count of institutional investors.** No filing of the filer's
  states it, and the price source does not carry it. The page says "Most
  full-service brokers and investor databases can provide information on the
  number of institutional investors". EDGAR does carry Form 13F holdings
  reports, filed by investment managers and not by the filer. Reading them
  would be a new source for fetch, which no record admits. Whether a count of
  13F filers is the page's count of institutions has not been read. It is
  named for the owner below.
- **5, twenty-five years of uninterrupted dividends.** A run of 25 fiscal
  years ending at fiscal 2025 begins at fiscal 2001, eight years or more
  before any structured history starts.
  - `dividend_streak` is the nearest figure, and it is not this criterion.
    At its preset it counts to ten. Set to 25, it is absent with `no_period`
    at every filer, because the series stops at the history's start.
  - A metric of "paid in every year the history holds" would count from the
    year the SEC phased a filer into XBRL, not from anything the filer did.
    The series record rejected that shape for the streak.
  - The tool shows the streak under its own name and meaning, and names
    criterion 5 as unread. A streak of 10 says ten years. It says nothing of
    twenty-five.

The owner's ruling counted two criteria as unread. This record finds a third.
The ruling's own words, "names the ones it cannot", cover it, and it is
flagged below.

### Plain words for each figure

GOALS.md's M7 asks every figure to explain itself, and the ruling asks this
record to say it. Where the catalogue or the shell will carry these words is
M7's. Until a record gives them a home, this section is their one source.

**Dividend raises in twelve years** (`dividend_per_share_increase_years`).

- **What it measures.** In how many of the last twelve fiscal years the
  company declared more dividend per share than the year before. It runs from
  0 to 12.
- **A high figure,** 9 to 12, means the board raised the dividend in most
  years, through good years and bad. A habit of raising is a policy, and
  boards are slow to break it.
- **A low figure,** 0 to 3, means the dividend was flat, cut, irregular or
  new. A flat dividend is not a cut. A utility may hold its dividend flat for
  years and still pay it safely.
- **Where it misleads.**
  - It reads each year's total declared, not the raises announced. A raise
    in the middle of a year shows in that year's total and again in the next,
    so one raise can count twice. Two raises in one year count once. So it can
    run above the source's count of raises, and reaching the source's 5 here
    is not the source's pass.
  - A special dividend counts as a raise in its year, and the year after
    reads as a cut.
  - A forward split can hide a raise, and a reverse split can show one that
    never happened.
  - A 1% raise counts the same as a 20% raise. The growth rate shows size.
  - It says nothing of whether the dividend is affordable. Payout and
    coverage do.
  - A dividend that starts, or restarts after a year of nothing, is not
    counted as a raise.
  - With fewer than thirteen years of history it is absent, not low.
- **Source.** Criterion 1 of the Criteria for Select Blue Chips, Investment
  Quality Trends. The source asks for increases "5 times in the last 12
  years". This figure is this record's reading of it, not the source's count.

**Earnings improvement in twelve years** (`earnings_per_share_increase_years`).

- **What it measures.** In how many of the last twelve fiscal years diluted
  earnings per share, from continuing operations, were higher than the year
  before. It runs from 0 to 12.
- **A high figure,** 9 to 12, means earnings per share rose in most years,
  including through downturns. That is rare, and the page reads it as
  "evidence of strong and capable management".
- **A low figure,** 0 to 4, means earnings were flat, cyclical or falling. A
  mature business with steady, flat earnings scores low and may still pay a
  safe dividend.
- **Where it misleads.**
  - A one-off bad year followed by a normal one adds a rise. The recovery is
    counted as improvement.
  - A loss that narrows counts as improvement.
  - A one-cent rise counts the same as a doubling, and it says nothing of the
    level: a company can rise seven years and fall far in the other five.
  - Buying back shares raises earnings per share without the business
    earning more.
  - Splits and businesses discontinued are restated only for the years later
    filings quote, so the comparison at that boundary can be wrong in either
    direction.
  - With fewer than thirteen years of history it is absent, not low.
- **Source.** Criterion 6 of the same criteria: "Earnings improved in at
  least 7 of the last 12 years." Whether "earnings" means per share is this
  record's reading.

**Shares outstanding,** for criterion 3. Not a new figure: `shares_outstanding`
as the filing states it.

- **What it measures.** How many common shares existed at a date at or near
  the period end.
- **A high or low count** says how the ownership is divided, not what it is
  worth. The page's reason for the criterion is liquidity: "With enough
  common shares outstanding, a stock is assured of liquidity".
- **Where it misleads.** It counts shares, not trades. A company with many
  shares can still be thinly traded if a few holders own most of them.
  Almost every listed company has more than the source's 5,000,000. A reverse
  split cuts the count without changing anything else.
- **Source.** Criterion 3, "At least 5,000,000 shares outstanding".

### The names, and what each catalogue entry says

The names follow `common-shareholder-forms.md` (Accepted): "`per_share`
appears in the name of a form that reads per-common-share concepts". Neither
forms common equity or income available to common, so neither carries
`common`. "increase" says what is counted, a figure above the year before's,
and the source's own words, "improved" and "increases", stay in the meaning.

- **`dividend_per_share_increase_years`**
  - **`meaning`:** "The number of years, among the 12 years ending at this
    year, whose dividends declared per common share, regular and special
    together, are above the year before's while the year before's are above
    zero. It is stated over a year, reads this year and the 12 years before
    it, and is absent unless every one of the 13 is read. It reads the
    criterion 'Dividend increases 5 times in the last 12 years' of Investment
    Quality Trends' Criteria for Select Blue Chips, and is not that
    criterion's count."
  - **`unit`:** `Years`, as the streak's. **`stated_at`:** `Duration`.
  - **`inputs`:** `dividends_declared_per_share`.
  - **`conditions`:** as listed above.
- **`earnings_per_share_increase_years`**
  - **`meaning`:** "The number of years, among the 12 years ending at this
    year, whose diluted earnings per common share from continuing operations
    are above the year before's, a loss that narrows included. It is stated
    over a year, reads this year and the 12 years before it, and is absent
    unless every one of the 13 is read. It reads the criterion 'Earnings
    improved in at least 7 of the last 12 years' of Investment Quality
    Trends' Criteria for Select Blue Chips."
  - **`unit`:** `Years`. **`stated_at`:** `Duration`.
  - **`inputs`:** `earnings_per_share_diluted`.
  - **`conditions`:** the four year conditions, then `input_not_a_decimal`.

No value of `unit` and no field is added to the entry shape.

### Where it is formed

The count of years above the year before is formed once, in a new module
`crates/analyze/src/metrics/select_blue_chip.rs`, from the numbers read to
the count. Both metrics reach it, and neither compares years in its own
file. How the dividend's rule on a year before of zero reaches the one
function is the implementing task's to decide. Each metric's entry and
derivation stand in a file of its own under `crates/analyze/src/metrics/`.

### The method version

Part of the method `METHOD_VERSION` names: the twelve comparisons over
thirteen years; the rise as a strict comparison; a start not counted as a
raise; the negative dividend as a condition; the concept each reads; the
names and meanings. A later change to any of them is a bump and a
superseding record. Both land at version 1: neither is computed yet, and
adding a metric is not a bump.

### Source

Under `sources-a-task-can-read.md` (Accepted). Both pages are live HTML with
no stable digest. Each was fetched whole and read on 2026-12-15, and each
quotation is as printed there, whitespace collapsed. `www.iqtrends.com` is
not in the sandbox's allowed domains, and was read under a per-command
allowance.

**The origin.** Weiss and Lowe, *Dividends Don't Lie*, 1988, as
`relative-dividend-yield.md` names it. It is not read from the workspace, and
no page or quotation of it is written here.

**<https://www.iqtrends.com/value_identification_basics.php>,** headed "Value
Identification Basics", under "Criteria for Select Blue Chips":

- "According to our method, a stock will achieve the designation of Select
  Blue Chip after it has met at least five of the six following
  qualifications and may remain with four criterion."
- The six, as listed: "Dividend increases 5 times in the last 12 years";
  "S&P Quality Ranking in the “A” category"; "At least 5,000,000 shares
  outstanding"; "At least 80 institutional investors"; "At least 25 years of
  uninterrupted dividends"; "Earnings improved in at least 7 of the last 12
  years."
- That the six are a first filter: they are used "as a starting place for our
  investment considerations".

**<https://www.iqtrends.com/blue_chip_criterion_explanations.php>,** headed
"Blue Chip Criterion Explained":

- Criteria 1 and 6: "Both Criterions 1 and 6 reference 12 years; dividend
  increases in five of the last 12 years and earnings improvement in seven of
  the last 12 years." And: "The average business/economic cycle lasts
  approximately four years. Over the course of 12 years then, the economy and
  markets will go through three complete cycles." And: "Steady and improving
  earnings and dividend performance over the course of 12 years is not luck;
  it is evidence of strong and capable management." And: "a proven ability to
  grow the net earnings of its company and maintain a rising trend of
  increased dividends".
- Criterion 2, "S&P Quality Ranking in the “A” Category". The page's
  quotation of Standard & Poor's: "The rankings are generated by a
  computerized system and are based on per-share earnings and dividend
  records of the most recent 10 years". And the page's own: "For inclusion in
  the universe of Select Blue Chip Stocks, a company must initially have at
  minimum an A- Quality Ranking. The company may remain in the roster if its
  Quality Ranking declines to a B+, but will be removed from the listing if
  it is downgraded further."
- Criterion 3, "At Least 5 Million Shares Outstanding": "With enough common
  shares outstanding, a stock is assured of liquidity".
- Criterion 4, "At Least 80 Institutional Investors": "Of the six criterions
  for Select Blue Chips, the number of institutional sponsors is the least
  rigid, which is to say there is nothing magical about the number 80." And:
  "we prefer to find that 80 or more institutions hold 50 percent of the
  common shares outstanding". And: "Most full-service brokers and investor
  databases can provide information on the number of institutional investors
  and their percentage of holdings in any individual stock."
- Criterion 5, "At Least 25 Years of Uninterrupted Dividends": "We are often
  asked if there is really a meaningful difference between a company that has
  paid uninterrupted dividends for 25 years and one with 10, 15, or 20. The
  short answer is absolutely."

**What the pages do not state.** How a dividend increase is counted, by
event, by year or by annual total. Whether "earnings" is per share, diluted,
or a total. What a loss year, a flat year, a special dividend or a split does.
Whether the twelve years include the current one. Each answer above is this
record's own, with its reason.

### The proof the implementing tasks bring

Built through `History::of` and `Row::at`, with no crossing. They read no
file.

**The worked dividend history.** Thirteen calendar years, each 01-01 to
12-31, computing at 2024:

| Year | 2012 | 2013 | 2014 | 2015 | 2016 | 2017 | 2018 | 2019 | 2020 | 2021 | 2022 | 2023 | 2024 |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| D | 1 | 1 | 1.1 | 1.2 | 1.2 | 1.15 | 1.25 | 0 | 0.5 | 0.6 | 0.6 | 0.65 | 0.7 |
| Counts | read only | flat | rise | rise | flat | cut | rise | zero | restart | rise | flat | rise | rise |

At the least:

- **The figure, by hand:** 2014, 2015, 2018, 2021, 2023 and 2024 rose, so
  `6`. It is never `7`, which would count the restart in 2020.
- **The thirteenth year is read.** A 2012 dividend of 0.9 makes 2013 a rise,
  and the figure `7`.
- **A history of twelve years,** 2013 to 2024: one `no_period` with
  `preceding_year` and `computing_at` 2024, and no figure. It is never `5`
  or `6` over eleven comparisons.
- **A gap.** The history without 2018: seven `no_period`, for 2018 back to
  2012, and no figure.
- **An `Unknown` year.** 2016 `Unknown` beside `dividends_paid` 300:
  `input_unknown`, naming the concept and 2016, alone.
- **A negative year.** 2016 at -1: `negative_dividends_declared_per_share`.
  The same beside 2017 `Unknown`: `input_unknown` alone.
- **A zero at Y.** 2024 at 0: `5`, a figure.
- **The silence zero at a paying year** flatters nothing: 2014 set to 0 by
  silence gives `4`, since 2014 and 2015 each lose their count. It is never
  above `6`.
- **A flat run.** Thirteen years of 1: `0`.
- **A split, pinned as the open exposure, and not hidden.**
  - A two-for-one split: 2012 to 2017 on the old basis, each twice its
    worked figure (2, 2, 2.2, 2.4, 2.4 and 2.3), beside 2018's 1.25 on the
    new. 2018 counts nothing, and the figure is `5`.
  - A one-for-ten reverse split: 2012 to 2017 each a tenth of its worked
    figure, and 2018 at 1.1, a true cut from 1.15. 2018 counts, and the
    figure is `6` where the filer raised in five of the years.
- **Unreadable characters.** 2019 at `1e2`: `declined` with
  `input_not_a_decimal`.
- **Not a year.** The quarter 2024-10-01 to 2024-12-31: `not_a_year` alone,
  and no read.
- **Every kind.** For each of the five, the worked history gives `6`.
- **No price.** No crossing: `6`, and no `no_price`.

**The worked earnings history,** the same years:

| Year | 2012 | 2013 | 2014 | 2015 | 2016 | 2017 | 2018 | 2019 | 2020 | 2021 | 2022 | 2023 | 2024 |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| E | 2 | 2.1 | 2.1 | -0.5 | -0.2 | 1.9 | 2.2 | 2.3 | 2.25 | 2.4 | 2.41 | 2.41 | 2.6 |

- **The figure, by hand:** 2013, 2016, 2017, 2018, 2019, 2021, 2022 and 2024
  rose, so `8`. 2016's narrowing loss is among them.
- **A rise of one cent counts:** 2022 over 2021.
- **The thirteenth year is read:** a 2012 figure of 2.2 makes 2013 a fall,
  and the figure `7`.
- **The same gap, `Unknown`, quarter, kind and no-price cases** as the
  dividend's, each with this concept named.
- **The catalogue.** Each entry's name, meaning, unit, `Duration`, one input
  and conditions as listed above, `input_not_a_decimal` last. Neither name
  holds `common`.
- **The constant.** `SELECT_BLUE_CHIP_YEARS` is `12`, documented with the
  quotations above, and the metrics read thirteen years by it.

### What no check can see

- **Whether the pages still say this.** They are live, and were quoted as
  they stood on 2026-12-15. Each implementing task opens them again. A page
  that no longer carries a sentence quoted here is a stop for that task.
- **That the dividend count is not the source's count.** A mid-year raise
  counts twice, two raises in a year count once, and a special counts as a
  raise. The meaning says so. Only the words beside the figure can say it to
  a user.
- **A reverse split, or a loss-making business discontinued,** inside the
  window. Each can add one rise the filer never had, and nothing marks it.
- **A filer whose kind or fiscal year changed** inside the window is absent
  where the series cannot bridge it, and present where it can, as the series
  record finds them.
- **A wrong silence zero** removes up to two rises from the dividend count. It
  never adds one.
- **A metric that compares years in its own file,** or reads fewer than
  thirteen years. Only review sees it.

### What stands

Nothing proved gets narrower. No entry leaves `denied_packages`,
`allowed_edges`, `ambient_names` or the expected gate set. No place, form or
allowlist entry of `bare-literal-lint.md` moves: the one number is in
`constants/`, and the derivation needs only zero and one. `vfi-analyze` takes
no dependency.

These stay as accepted: the analyze record's outcome, reasons, settings and
constants sections and its share-basis rule; the series record's year test,
series, order of reads and its streak; the growth rate, streak, yield,
relative yield and dividend discount records, their metrics, settings and
conditions; `negative_dividends_declared_per_share`, reached and not moved;
the common-shareholder naming rule; the frozen bytes of `canonical-concepts`
v2 and `analyze-store` v1. The consumers `canonical-concepts.md` lists are
not edited. Two more stand beside them, and the dividend count keeps the
silence test.

**No accepted sentence is superseded.** The series record's "A raising streak
is another metric, under a record of its own" is not answered here: the
dividend count is not a streak, and a raising streak is still unproposed.

### The implementing tasks, in order

1. **The constant, the one count, and the dividend metric.** Owns
   `crates/analyze/`. Not exclusive. Depends on nothing. Adds
   `constants/select_blue_chip.rs` with `SELECT_BLUE_CHIP_YEARS`,
   `metrics/select_blue_chip.rs` with the one count, and
   `dividend_per_share_increase_years` in a file of its own, with the
   dividend half of the proof. It touches the two `mod.rs` files and the
   tests that pin the catalogue, all under its owns.
2. **The earnings metric.** Owns `crates/analyze/`. Not exclusive. Depends on
   task 1, whose count and constant it reaches and whose `mod.rs` lines it
   follows. Adds `earnings_per_share_increase_years` with the earnings half
   of the proof.

No other task follows from this record. What M6 does with either count, and
how M7 writes the words above and names the three unread criteria, are
theirs.

**Why Structural.** It fixes the names and meanings of two metrics that cross
`analyze-store` as characters, which store and M6 will read, and one
constant under the method version. That is the tier `relative-dividend-yield.md`
and `altman-z-score.md` were accepted at. Deciders have carried this item as
Structural since 2026-10-14. It is not Routine, since stored figures and a
methodology constant move with it. It is not Constitutional: no anchor, gate,
protected path or tier moves, and the scope of GOALS.md's words is the
owner's ruling, which this record applies and does not set. Whether the
criterion is met when these land is left to the owner, below.

## Alternatives

- **Forming the source's verdict, at least five of the six.** Refused by the
  ruling. Three criteria are unread, so it could never be formed honestly.
- **Counting the criteria met among those readable,** "3 of 3". Rejected: it
  would read as a step toward five of six, over three criteria whose thresholds
  this record does not apply.
- **A pass or fail per criterion, at the source's number, in analyze.**
  Rejected: two readings run above or beside the source's measure, so a pass
  could be one the source did not give. A threshold over a stored figure is
  M6's. Altman's cut-offs were kept out for the same reason.
- **The window as a setting with a preset of 12.** Rejected: the source fixes
  twelve and gives its reason. A different window is a different metric, and
  a setting would let the source's name sit on a count the source never made.
- **Twelve years read, eleven comparisons.** Rejected: a rise in the earliest
  of the "last 12 years" needs the year before it. Eleven comparisons would
  lose one year of the source's window.
- **A count over the years found,** or a lower bound where the history runs
  out. Rejected: the series record refused both shapes for the streak, and a
  short count beside the source's number reads as a fail never tested.
- **Counting a restart as a raise.** Rejected: a wrong silence zero would add
  a raise, against the silence test this concept was published under.
- **Declining the dividend count wherever a year of nothing falls in the
  window,** as relative yield declines on a past zero. Rejected: here a zero
  can only remove a rise, so the figure stays unflattering without the
  absence. Every filer that suspended once would lose the figure for twelve
  years.
- **Counting raises from quarters,** nearer the basics page's "5 times".
  Rejected: the series record says quarters never enter a series. The
  suspension fixture's last quarter of 2021 reads 0 by silence inside a
  paying year.
- **Net income for criterion 6,** nearer the page's "net earnings" and free of
  splits. Not chosen: it rises with every acquisition paid in shares, the
  common flattering case, where earnings per share does not. It stays the
  owner's to rule.
- **Using the crossing's split list** to decline across a split. Rejected:
  the figure would depend on whether a key exists, and the list cannot place
  the filings' basis boundary.
- **A metric for the share count.** Rejected: it would copy a concept and
  derive nothing. Whether M6 needs it in the metric table is M6's.
- **Approximating the S&P ranking from earnings and dividends.** Rejected: it
  would be shown as S&P's grade when it is not. The page's quotation of S&P
  says its scores are "adjusted as indicated by a set of predetermined
  modifiers", which neither page states.
- **Counting institutions from Form 13F.** Not rejected on its merits: it is
  a new fetch source and a new record, and whether it is the page's count is
  unread. Named for the owner.
- **`dividend_streak` with its setting at 25** for criterion 5. Rejected: it
  is absent at every filer today, since every series stops at the history's
  start.

## Consequences

**Easier:**

- GOALS.md's "quality heuristics" has a reading: three of six criteria have a
  figure, and three are named with their reasons.
- Both counts read no price, so a user with no key sees them.
- The record says, in plain words, what each figure measures, how to read it
  and where it misleads, ready for M7.

**Harder:**

- **Most years are absent.** A count needs thirteen unbroken years, so a
  filer has a figure only at its latest few years, and one with a gap or a
  short history has none.
- **The dividend count overstates raises** where a raise falls mid-year or a
  special is declared. The figure's words say it, and no check can.
- **A reverse split inside the window can add a rise,** in both counts, and a
  loss-making business discontinued can add one to the earnings count.
- **Three criteria are never shown,** and the strictest, twenty-five years,
  is the one the page calls the one "that separates the big dogs from the
  pups".

**Expensive to reverse:**

- The names, and the count's rules, once stored figures are ranked on.
- Diluted earnings per share for criterion 6. Moving to net income is a new
  metric or a bump.

**Left for the owner to rule:**

1. **Whether the criterion is met.** Whether GOALS.md's "quality heuristics"
   is done for M5 when the two counts land, with the share count shown and
   three criteria named as unread.
2. **The third unread criterion.** The ruling counted two. Twenty-five years
   of dividends cannot be read from structured history for years yet.
3. **"Earnings".** Diluted earnings per share, as proposed, or net income.
4. **The split exposure.** Left open, as the dividend discount record left
   it, with the reverse split the flattering case. Closing it is the basis
   date through `canonical-concepts` v3, a frozen M4 surface.
5. **Form 13F** as a later source for criterion 4.
6. **Whether M6 screens on a concept as store holds it,** such as the share
   count, or only on metrics.

## Enforcement

This applies anchor 5 and the one-source-of-truth invariant, and edits
neither.

- **The constant is named and cited.** `literals` keeps every number but zero
  and one out of the derivation, so `12` can stand only in `constants/`.
  - **Gap:** nothing checks that its documentation quotes the page truly, and
    the page can change.
- **No threshold of the source enters analyze.** `literals` holds it for 5,
  7, 25, 80 and 5,000,000 in the derivation.
  - **Gap:** nothing stops a later constant file from adding one, except
    review against this record.
- **One count.** The comparison of years is formed in one module.
  - **Gap:** nothing stops a second comparison in a metric's own file, except
    review.
- **No count over fewer years.** The proof's twelve-year and gap tests hold
  it.
- **The words beside each figure.** Nothing yet carries them, and nothing
  checks that the shell shows them or names the unread criteria. That is
  M7's.
- **The method version moves when it must.**
  - **Gap:** nothing forces a bump, as the analyze record already says.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach: two metric names and meanings
  that cross `analyze-store` as characters, and one constant under the method
  version. No anchor, gate, protected path, schema or contract byte moves. What
  "quality heuristics" means was the owner's to say, and the owner said it
  (`sessions/2026-12-15-lead.md`). Flagged for later human review.
- **Checked:**
  - Both pages, opened on 2026-12-15, and the record's quotations against them,
    the accepted records and the ruling.
  - The proof, worked again: 6 for the dividend history and 8 for the earnings
    history, and the variants with an early year changed, a zero at Y, a silent
    zero, a flat run and each split.
  - The code it builds on. `over_years` never shortens its window, and a series
    that ends gives `no_period` for each year beyond it.
  - The alternatives as argued: a verdict, a pass or fail per criterion, the
    window as a setting, eleven comparisons, a count over the years found, net
    income.
- **Verdict and why:** Accepted. The danger was a figure that reads as a
  failure the source never gave. A count stated only over twelve full
  comparisons cannot do that. Two readings can run high, a raise that falls
  mid-year and a loss that narrows, and the plain words name both.
  Earnings per share over net income is right for a shareholder: buying a
  company with new shares raises net income and need not raise what a share
  earns. The cost is the split exposure, which is stated and pinned by a test.
- **What would have changed it:** a page that says how an increase is counted,
  or that earnings means the total; a wrong silence zero that could add a
  raise; a record that bars a per-share series across a split.
- **Flagged for the human:** criterion 5 as a third that cannot be read, where
  the ruling counted two; earnings read per share; a reverse split, or a
  loss-making business discontinued, can add a rise and nothing marks it. The
  record takes structured histories to start in fiscal 2009 to 2011. A first
  structured filing also quotes earlier years, so some filers may have a figure
  sooner than it says. Nobody has measured that.
