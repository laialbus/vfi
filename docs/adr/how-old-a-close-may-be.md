# A close may be at most seven calendar days older than the date it answers; an older one is an absence, `close_too_old`, carrying the day the security last traded; the provider in fetch holds the limit, which is one value with the request's lookback, so `fetch-analyze` and `analyze-store` move to v3 and analyze does not change

- **Status:** Accepted
- **Authority:** Structural
- **Proposed:** 2026-12-16, by `M5-96`
- **Decided:** 2026-12-16, by the decider
- **Touches:** two contracts, `fetch-analyze` and `analyze-store`, each at a
  new v3, with both v2 files left frozen. One reason is added to the
  provider's closed set, and no reason, witness or condition is added to
  analyze's. One constant in `vfi-fetch` takes a second use. Four accepted
  sentences are superseded in part:
  - `price-provider.md`: "The price is the close on the last trading day on or
    before that date." It now reads "and no more than the limit before it".
  - the same record: "The price is the close on the last trading day on or
    before each period end." The same addition.
  - the same record's list under "**The reasons are closed:**", which gains
    an eighth reason. The seven stand as written.
  - `how-a-price-date-reaches-analyze.md`, of the crossing `analyze-store`
    carries: "It is now as v2 does." It is now as v3 does, under the same
    rule, that a store version carries a crossing version.

  No anchor, schema, gate, edge, setting, metric or protected path other than
  `contracts/` moves. `METHOD_VERSION` stays 1. The currency of a close is left
  open, as `price-provider.md` left it. Nothing here is implemented.

## Context

**The owner's ruling,** in `sessions/2026-12-15-lead.md`, under "The age of a
close": "there is a limit. A close older than it is an absence with a reason,
and never a figure. How many days, counted from what, under which reason, and
whether fetch or analyze holds it are a record's to settle." The ruling is not
argued again here. This record answers its four questions:

| Question | Answer |
| :--- | :--- |
| How many days | Seven calendar days. A close exactly seven days old is used. |
| Counted from what | From the close's trading date forward to the date asked, for each date asked on its own. |
| Under which reason | A new provider reason, `close_too_old`, carrying `last_traded`. Analyze meets it as `no_price` with `answered_absent`, as it meets every provider absence. |
| Fetch or analyze | Fetch, where the provider chooses the close for a date asked. |

### What a close is, and what "too old" means

A share's **close** is the price of the last trade on a trading day. The
exchange is shut on weekends and holidays, so nobody trades and there is no
close on those days. `price-provider.md` therefore answers a date with "the
close on the last trading day on or before that date". Ask about a Sunday and
you get Friday's close, two days old. That is normal, and the Friday close
really is the market's last word on the share as of that Sunday.

A close that is weeks or years old is different. It means nobody has traded
the share since. Usually the company has **stopped trading** under that ticker:

- **It was bought.** The buyer paid shareholders cash or its own shares, and
  the old shares ceased to exist. Their last close is roughly the deal price,
  and it says nothing about the company after the deal.
- **It failed.** In bankruptcy, or after failing an exchange's listing rules,
  the shares are removed from the exchange. They may trade elsewhere at a
  fraction of the old price, or not at all.
- **It went private,** or **changed its ticker,** so the old symbol stops while
  the company carries on under another name.
- **Trading was halted,** by the exchange or a regulator, while news is
  pending. A halt can last days or months, and the share may resume at a very
  different price.

In each case the old close is not the share's price on the date asked. Put
beside a filing's earnings, it gives a price/earnings ratio that looks like
any other ratio. That is the wrong number that looks right, which the ruling
says must never be a figure.

### How an old close gets through today

`price-provider.md` (Accepted) says, at the valuation date: "The price is the
close on the last trading day on or before that date." At each past period
end: "The price is the close on the last trading day on or before each period
end." Neither sentence bounds how far before.

In `crates/fetch/src/price/tiingo.rs` on main, the one request for an ask
starts `LOOKBACK_DAYS` (7) before the earliest date asked, and no earlier than
`LONGEST_RANGE_YEARS` (30) before the valuation date. The provider record
gives the reason: "less a short lookback, so that a period ending on a
non-trading day still finds its close". So:

- **An ask for the valuation date alone** reaches back only seven days. A
  company that stopped trading before that gets an answer with no row in
  range, which the 2026-12-14 lead entry records as "200 and `[]`", and so
  `no_close`.
- **An ask that also names earlier dates** reaches back to the earliest of
  them. Every row from there on is in the answer, so a company that stopped
  trading anywhere in that span gets its last close for every later date
  asked, however old, up to the thirty-year cut.

Which of the two happens depends on what else was asked. The caller the owner
accepted in `which-crate-asks-for-prices-and-calls-analyze.md` asks "every
period end the history holds", so it is the second case that real asks meet.
M5-90 builds the reading as `price-provider.md` states it and, by its task,
adds no bound.

**An invented example.** Every name, ticker, date and price here is invented.
No real price appears in this record.

Example Mills, ticker `VFIQ`, last trades on Friday 2027-03-12 at a close of
14.20 and is then bought. Its history holds the years ending 2024-12-31,
2025-12-31 and 2026-12-31. A user values it at 2030-06-28.

- **Asked as the caller asks**, with the three period ends, the request runs
  from 2024-12-24 to 2030-06-28. Suppose the source answers the rows it holds
  for the ticker, the last dated 2027-03-12. The answer at 2030-06-28 is then
  the close of 14.20, traded 2027-03-12, which is 1,204 days old. Price/earnings
  at 2030-06-28 is 14.20 over the 2026 earnings, and nothing marks it.
- **Asked at 2030-06-28 alone**, the request runs from 2030-06-21, finds no
  row and answers `no_close`.

What Tiingo answers for a ticker that has stopped trading has not been read
off a real answer. The 2026-12-14 entry records only that "An unknown ticker
is 404". If the source answers 404 for such a ticker, the provider answers
`refused` with that status, and this limit never meets the case. The example
is the case the limit exists for: the source still answering the old rows.

### What is fixed around it

- `contracts/fetch-analyze/v2.toml` closes its reasons: "The set is closed: no
  eighth reason". Its `no_close` means "the answer holds no close on or before
  the date asked", which is not true of an old close: the answer holds one.
- The same contract's `[elsewhere]` gives
  `how_a_price_is_retrieved = "the price provider in fetch"` and
  `whether_a_price_may_stand_beside_a_figure = "analyze"`.
- `analyze-store` v2 carries the crossing "as fetch-analyze v2 publishes it",
  so a new fetch-analyze version is a new analyze-store version, as
  `how-a-price-date-reaches-analyze.md` argued under "Why the two move
  together".
- `crates/analyze/src/date.rs` is "The one reader of a date in the
  derivation". Of its ordering it says it "is used by that record's alone
  clause and by the share-basis rule with its covered range, and by nothing
  else". It reads a date, steps back one day, and tests month ends and years.
  It counts no days between two dates.
- Fetch's own `price::Date` reads `YYYY-MM-DD`, orders dates, and counts days
  back with `days_before`, which the request range already uses.
- `what-analyze-takes-and-returns.md` (Accepted) defines a methodology
  constant as "a value the metric's cited source fixes", and a setting as "a
  value a metric needs that neither the filings nor the metric's cited source
  fixes".

## Decision

### The number

**Seven calendar days.** For a date asked D, the provider takes the close on
the last trading day on or before D, as now. If that close's trading date T
is on or after the day seven days before D, it is the answer. If T is earlier,
the answer is an absence, `close_too_old`. A close exactly seven days old is
used; one eight days old is not.

- **Calendar days, not trading days.** Counting trading days needs a calendar
  of the exchange's holidays and closings. No source a run opens supplies one,
  and building one is a list of dates to keep true forever. Calendar days are
  counted from the two dates alone, with the `days_before` fetch already has.
  The argument below is made in calendar days too, so nothing is converted.
- **From the close to the date asked.** For the valuation date, the count runs
  from the valuation close to the valuation date. For a past period end, from
  that period end's close to the period end, and never to the valuation date:
  a 2026 year-end close is years before a 2030 valuation date and is still the
  right close for 2026-12-31. The question is always whether this close is
  the market's price *on the date it answers*. It is never whether the close
  is old compared with today.
- **One limit for both kinds of date.** A close at a past period end answers
  the same question as the valuation date's, for another day: did the market
  price the share then? A company halted across a year end has no market
  price at that year end, exactly as one halted at the valuation date has none
  then.

### Why seven: the closings of the market

**No source a run can open fixes this number.** No paper, standard or data
vendor read for this record says how old a close may be before it stops being
the price. The number is this record's own decision, argued from when the
market is shut. It is not a citation and is not written as one.

The argument has one aim: **no ordinary closing of the market trips the
limit.** A close is too old only when the market has been shut, for that
share, for more than seven days in a row.

- **A weekend.** Asked on a Saturday or Sunday, the close is Friday's: one or
  two days.
- **A holiday beside a weekend.** Asked on a Monday holiday, the close is the
  Friday before: three days.
- **The longest closing on record here.** The comment on `LOOKBACK_DAYS` says:
  "The longest the New York exchanges have closed inside
  [`LONGEST_RANGE_YEARS`] is 11 to 16 September 2001, whose last day is six
  days after the close before it. A week covers that." Asked on 16 September
  2001, the close was six days old. That is inside seven. This record relies
  on the comment for the fact and has not read a source for it again.
- **What it takes to trip it.** A close more than seven days old means at
  least eight days in a row with no close, and any eight days in a row hold at
  least five weekdays. So the market must have been shut for five weekdays
  running, a whole working week. By the calendar, 11 September 2001 was a
  Tuesday and the 16th a Sunday, so the closing the comment names was four
  weekdays and a weekend. Nothing in the comment's thirty years reached five,
  and the longest gap, six days, sits one day inside the limit.

If the whole market ever shuts for longer, every company's close for a date
inside the closing is `close_too_old`. That is the true state: nobody had a
price that week.

**Why not longer.** A longer limit, of thirty days say, would let a share
halted for three weeks keep its pre-halt close as a figure. The halt is
exactly when that close is least likely to be the price, since a halt is
usually called because news is about to move it. Every day added past the
longest closing buys no ordinary case and lets more old closes through.

**Why not shorter.** Six would still pass 2001, with no day to spare. Below
six, the September 2001 closing would make every company absent for dates in
it. Seven is the lookback already accepted, which leads to the next point.

### The limit and the lookback are one value

The request's lookback and the limit answer one question: how long can the
market be shut with the last close still standing for a date. The lookback
exists so a date "still finds its close"; the limit says how far back a found
close may be. Sized by the same closings, they are one value, defined once.

That gives a property today's code lacks: **whether a date asked gets a
price, and which close, depends on that date and the source's rows, and not
on what else was asked.** The request always reaches at least seven days
before every date asked, so every close the limit allows is in range whatever
else the ask names. The one exception is the thirty-year cut, which depends
on the valuation date alone.

The reason for an absence can still differ. Asked at 2030-06-28 alone,
Example Mills has no row in range and gets `no_close`. Asked with its period
ends, it gets `close_too_old` with `last_traded` 2027-03-12. Both are
absences and neither is a figure. Only the second can say when the share
stopped, which is one more reason the caller asks every period end.

As two values, they could part:

- **A limit longer than the lookback** brings back today's split. A close
  between the two would be a figure when earlier dates were asked, and
  `no_close` when they were not.
- **A limit shorter than the lookback** fetches rows no answer may use. That
  costs bytes and nothing else, but it leaves two numbers to keep apart for no
  gain.

What one value costs: the lookback can no longer be tuned for bandwidth
without moving the limit. The eight days from the limit through the date
asked hold at most six rows, at about the 255 bytes a row the 2026-12-14 entry
measured, so there is nothing to tune.

### Where the number is defined, and what it is under anchor 5

**It is a limit of the provider's own,** like `LOOKBACK_DAYS` and
`LONGEST_RANGE_YEARS` beside it today. It is not a setting and not a
methodology constant.

- **Not a methodology constant.** That is "a value the metric's cited source
  fixes". No metric's source fixes it; no source fixes it at all.
- **Not a setting.** A setting is the user's to change. A user who set it to a
  thousand days would get back the old figures the owner ruled must never
  appear. A domain capping it would need a second number, with no more source
  than the first.
- **A fact about the market the source prices.** How long the New York
  exchanges shut is a fact about the market, which is the provider's domain.
  It is the same fact that sizes the lookback, which an accepted record left
  in fetch and which no one has read as a breach of anchor 5. Anchor 5 is
  about the analyze stage as a proof, and this number never enters analyze.
  What enters is the absence it produces, which names itself (below).

**Defined once:** one `const` in `crates/fetch/src/price/`, in a module file
that every source's reading can reach and not in `tiingo.rs`. A second source
for the same market then meets the same limit without copying it. Its name is
`LONGEST_CLOSE_AGE_DAYS`, a `u32` of `7`. It replaces `LOOKBACK_DAYS`, which
goes; the request range reads the new name. Its documentation carries the
argument above in short: the closings, the longest from the comment it
replaces, that no source fixes it, and its two uses. A source for another
market brings its own argument.

### The stage: fetch

The question is where "the close on the last trading day on or before that
date" gains "and no more than seven days before it". Both stages can do it.
They are weighed here on their merits.

**For fetch:**

- **It is the same choice, made once.** The provider already reads every
  row's date to pick the last trading day on or before each date asked. The
  limit is one more test on the row it picked, made with the date type and
  `days_before` fetch already has. `how-a-price-date-reaches-analyze.md` put
  the reading of a source's dates in fetch for the same reason: "Fetch must
  read the date anyway".
- **It is knowledge about the market.** The limit is sized by when the
  exchange shuts, the fact that sizes the lookback. Analyze knows nothing of
  exchanges. Anchor 3 lets it know the contract and nothing else about its
  neighbour.
- **Only here can the limit be one value with the lookback.** The lookback
  is fetch's, and the property above needs the limit to be no longer than it.
  In analyze, as a setting, the limit and the lookback are two values in two
  crates, and a user who sets the limit above seven brings back today's
  split: an old close is a figure when earlier dates were asked, and
  `no_close` when they were not.
- **Analyze does not move.** No metric, reading, entry or test in
  `crates/analyze/` changes, and `METHOD_VERSION` stays 1 (below).
- **The owner's "never a figure" holds by construction.** The old close does
  not cross, so no later code can show it.

**For analyze, at its strongest:**

- **No contract byte moves.** Analyze can decline under a condition of its
  own. A `declined` condition crosses `analyze-store` as an open string, as
  `share_basis_date_not_a_date` did, so no v3, no exclusive task and no
  protected path. The fetch choice costs two contract versions under the
  owner's label.
- **The contract already puts this question in analyze.** `fetch-analyze` v2's
  `[elsewhere]` gives `whether_a_price_may_stand_beside_a_figure` to
  analyze. Whether an old close may stand beside earnings reads like exactly
  that question.
- **The evidence survives.** The crossing keeps every close the source
  answered. A stored result can be replayed under another limit, because the
  old close is in storage. The limit would be a setting recorded in each
  result's premises, as anchor 5 asks: "Each result records the premises it
  used". Under fetch, the old close is gone before the proof sees it, and the
  limit applied is recorded nowhere in the result.
- **No other metric loses its figure.** The old close still counts toward the
  covered range, so the narrowing described below cannot happen.

**Why fetch wins.**

- **Anchor 5 has no place for the number in analyze.** In analyze it must be a
  setting or a constant. No source fixes it, so it cannot be a methodology
  constant under the accepted definition. As a setting, the user can widen it
  until the old figures return, which undoes the ruling. The argument for
  analyze depends on recording the limit as a premise, and the only kind of
  premise it could be is one the ruling cannot allow.
- **The `[elsewhere]` line is read as what it was written for.** The same
  table gives `how_a_price_is_retrieved = "the price provider in fetch"`.
  Whether a price may stand beside a figure is the share-basis rule: a price
  that exists, set beside a figure on a basis. Whether an old close is a
  price for the date at all is a question about retrieval, the step that
  already chose "the last trading day on or before". v3 adds a line saying
  so, `how_old_a_close_may_be = "the price provider in fetch"`, so the two
  lines do not overlap.
- **`declined` does not fit.** It means "every input was present, and the
  metric's definition states it is undefined at those inputs". Price/earnings,
  as its source defines it, is not undefined at an old close; it is computed
  at the wrong price. The condition would be the tool's judgement wearing a
  metric's definition. `share_basis_date_not_a_date` fitted because the rule
  is part of each metric's definition and a date that states no day cannot
  be compared.
- **Analyze would need a calendar it does not have.** `date.rs` counts no days
  between two dates. Counting them adds arithmetic and constants to the one
  date reader, a third use of the ordering, and a superseded sentence of
  `share-basis-rule-dates.md`. Every price-dependent metric's entry would list
  the new condition, every price reading would change, and `METHOD_VERSION`
  would move to 2 (below). That is a chain of tasks on `crates/analyze/`
  against two contract files in one exclusive task.
- **Most of the provenance survives.** The absence carries the day the share
  last traded. What is lost is the old close's amount, which the ruling says
  is never a figure, and the chance to replay under another limit from stored
  crossings. A changed limit means fetching again, as a changed source would.

**Inside Tiingo's provider alone** is rejected separately: a limit in
`tiingo.rs` binds that source alone, and a second source would answer old
closes again. The constant and the check sit in the price module, outside any
one source's file.

### Under which reason

`fetch-analyze` v3 adds an eighth reason:

| Name | Means | Carries |
| :--- | :--- | :--- |
| `close_too_old` | the answer's last close on or before the date asked traded more than the provider's limit before it, its trading date carried as `last_traded`, in RFC 3339's full-date | `last_traded` |

- **Why a new reason and not `no_close`.** `no_close` says the answer "holds no
  close on or before the date asked". Here it holds one. Reusing it makes a
  frozen sentence false, which `how-a-price-date-reaches-analyze.md` refused
  to do for ten characters of a date. The two also tell the user different
  things. `no_close` usually means the company had not started trading yet;
  `close_too_old` means it stopped.
- **Why it carries `last_traded`.** It is the one fact the user needs: when
  the share last traded. The shell can print "last traded on 12 March 2027"
  with no arithmetic. It is a date, not a figure.
- **Why it carries neither the close nor the limit.** The close is never a
  figure, by the ruling, so it does not cross where something could show it.
  The limit is defined once in fetch. A copy in every absence would be a
  second representation that no check holds to the first.

Analyze meets it as it meets every provider absence: `no_price` with
`answered_absent`, carrying the date asked. Its code reads `Answer::Absence
{ .. }` and does not look at the reason. The crossing beside the result holds
`close_too_old` and `last_traded`, as `analyze-store`'s property "a reason
names its witness" asks.

**The bytes that move.** Each v3 is its v2 whole, with its header comment
brought up to date and these changes. Each `versions` file gains one line.

| `fetch-analyze` v3 | Becomes |
| :--- | :--- |
| `[[answer.shape]]` `price` | "the source published a close on or before the date asked, no more than the provider's limit before it" |
| the `[reason_set]` comment and `resolves_to` | "no ninth reason", "exactly one of the eight reasons below" |
| a new `[[reason]]` | `close_too_old`, as in the table above |
| property "no amount is parsed" | its last sentence names `last_traded` beside a trading date and a split's date, respelled in full-date |
| `[elsewhere]`, one line added | `how_old_a_close_may_be = "the price provider in fetch"` |

| `analyze-store` v3 | Becomes |
| :--- | :--- |
| `[[prices.shape]]` `asked` | "as fetch-analyze v3 publishes it" |

No other field, shape or reason moves. In Rust, `fetch_analyze::Reason` gains
`CloseTooOld { last_traded: Box<str> }`, and the two `PATH` constants and the
comparison tests move to v3.

### What the absence does next

**Relative yield with one old year.** Relative yield sets the current yield
over the mean of the yields at the n past year ends, each at its own close.
Its record never takes "a nearer period end's close for one the crossing
lacks", and it rejected a mean over fewer years than the setting, since "the
figure would stand on fewer years than the setting says". So one past year
whose close is too old makes the whole figure absent, with `no_price` and
`answered_absent` naming that year's end. It stays absent at every year whose
window reads that year: n years, five at the preset.

*Invented example.* Example Holdings, ticker `VFIH`, is halted after Friday
2027-11-19 and resumes on 2028-02-15. Its history runs from 2024 to 2029, and
the valuation date is 2030-06-28. Today the answer at 2027-12-31 is the
2027-11-19 close, 42 days old, and relative yield at 2029 puts it into the
mean as if it were the year-end price. Under this record, 2027-12-31 is
`close_too_old` with `last_traded` 2027-11-19, and relative yield at 2029 is
absent with that one reason. The yields of the other past years, and every
metric that reads only the valuation date's close, are unchanged.

**The share-basis rule's covered range.** The analyze record defines the range
off the prices answered: it "runs from the earliest trading date any price in
the crossing carries, through the latest", and "A date asked whose answer is
an absence proves nothing about the range, so it does not widen it." A
`close_too_old` absence names a real row in `last_traded`, but it is an
absence, so it widens nothing. This record keeps that definition as written.

- **The start almost never moves.** The request reaches exactly seven days
  before the earliest date asked, so that date's close, if there is one, is
  never too old. The start moves only where the earliest dates asked have no
  close at all, a later one has a close too old, and a later one still has a
  fresh close. That is a company that began trading after the history's first
  period ends and then stopped across a later one before trading again. At a
  period ending before the new start, a metric that sets that period's figure
  beside the valuation date's close gives `not_covered` where today it gives a
  figure. That figure would have been right, since the request covered the
  span and its split list is complete there. So the case costs a right figure,
  rarely, and never lets a wrong one through.
- **The end moves only when the valuation close is too old.** Then every
  metric reading the valuation close is already absent with `answered_absent`.
  A metric that reads past closes too, which today is relative yield alone,
  may list `not_covered` for a past pair as well. It was absent and stays
  absent, with one more reason in its list.
- **Widening the range by `last_traded`** is rejected under Alternatives.

**The split list does not change.** It is every split the source published in
the request's range, as now. The limit judges closes, not splits.

### The method version

`METHOD_VERSION` stays 1. The analyze record: "**It changes** when an outcome
that a stored result could already hold would come out differently from the
same history, prices and settings." Analyze's code does not change, so the
same crossing gives the same outcome. What changes is the crossing fetch hands
it, and that is a change in the data premise, recorded in the stored crossing,
not in the method. `how-a-price-date-reaches-analyze.md` made the same argument
for its v2: "Analyze's code is untouched, so the same crossing gives the same
outcome."

Had analyze held the limit, it would move to 2. A crossing with an old close
gives a figure under the method today and would give `declined` after.

### In plain words

Written for the owner first. Where the shell carries these words is M7's.

**What a stale close is.** A share's closing price is only news on the day it
was made. Over a weekend, Friday's close is still the latest word, and the
tool uses it. When the last close is more than a week before the day you
asked about, nobody has traded the share for over a week. The tool then
refuses to treat that old price as the price on your date.

**What you see.** Every figure that needs the price on that date is absent.
At the valuation date that is price/earnings, price/book, price/sales,
price/free cash flow, market capitalisation, the enterprise value multiples,
Altman's market value of equity and his score, the dividend yield, both
margins of safety and Graham's two price ratios. At a past year end it is
relative yield, at each of the five later years whose window reads that year
end. The reason says when the share last traded. Every figure from the
filings alone, such as margins, returns, debt ratios, Piotroski's score and
dividend growth, is unaffected.

**What it usually means.** The company has stopped trading under that ticker:
it was bought, it failed and was removed from its exchange, it went private,
it changed its ticker, or its trading is halted. The filings still say what
the business earned and owned. What is gone is a market price. Do not read
the last close as today's value: after a sale the holders got the deal price,
and after a failure they may have got nothing. If every company on a list
shows it at once, the valuation date is probably later than the last day the
source has published, and the cause is the date, not the companies.

**What the limit cannot catch.**

- **A halt or a stop of a week or less.** A close six days old passes.
- **A share that is quoted but rarely traded.** If the source writes a row for
  a day on which no share changed hands, carrying the last price forward, the
  row is fresh and the price is not. Whether Tiingo does this has not been
  read.
- **A ticker that now names another company.** Its close is fresh and belongs
  to someone else. That gap is the analyze record's and the caller's, and this
  limit does not close it.
- **A source that answers nothing for a stopped company.** Then the absence is
  `refused` or `no_close`, never `close_too_old`, and the reason says less.
- **Old filings beside a fresh price.** The limit is about the price. A
  company whose latest filing is years old, set against today's close, is a
  different problem that this record does not address.
- **A price that is real but misleading,** such as a close in a panic or in a
  thin market. It is the market's price that day, and the limit has nothing to
  say about it.

### The tier: Structural

- **Not Routine.** It adds a reason to a published contract, publishes two new
  versions, and supersedes four accepted sentences in part. Those are the
  contract changes the Structural tier names, as
  `how-a-price-date-reaches-analyze.md` was.
- **Not Constitutional, on this record's reading.** No anchor, gate, tier,
  protected-path list or milestone scope moves. The task that writes the bytes
  touches `contracts/`, a protected path, so a human sees it under the
  `human-approved` label. One reading is the decider's and the owner's to
  check: this record treats a number in fetch that shapes the data premise as
  outside anchor 5, as `LOOKBACK_DAYS` already stands outside it. If the owner
  reads anchor 5 as reaching fetch's choice of data, the number would need a
  home anchor 5 names. That reading is not this record's to settle, and it
  would make the question Constitutional.

### The implementing tasks, in order

Neither touches `crates/analyze/`.

1. **Publish both contracts at v3, in one diff.**
   - **Owns:** `contracts/fetch-analyze/`, `contracts/analyze-store/` and
     `crates/contracts/`.
   - **Exclusive:** yes. Both are shared surfaces.
   - **Protected:** `contracts/` is on the protected list, so the pull
     request merges only under the owner's `human-approved` label.
   - **Order:** after this record is accepted, and after M5-90, which is in
     flight on the types this changes. One diff, because between two the
     hand-over's type and its bytes would disagree.
   - **What it does:** the bytes above; `CloseTooOld { last_traded }` in
     `fetch_analyze::Reason`; the two `PATH` constants and the comparison
     tests at v3. Nothing in `crates/fetch/` or `crates/analyze/` changes.
2. **The limit in the provider.**
   - **Owns:** `crates/fetch/`.
   - **Exclusive:** no. **Protected:** none.
   - **Order:** after task 1.
   - **What it does:** `LONGEST_CLOSE_AGE_DAYS` replaces `LOOKBACK_DAYS` as one
     `const` in `crates/fetch/src/price/`, outside `tiingo.rs`, documented as
     above. The request range reads it. Where the provider chooses the close
     for a date asked, a close traded before `days_before` the limit of that
     date gives `close_too_old` with its trading date as `last_traded`.
   - **Tests,** every answer invented and saying so: asked 2030-06-28, a close
     traded 2030-06-21 is a price and one traded 2030-06-20 is
     `close_too_old` carrying `2030-06-20`; a close traded Monday 2030-07-01
     answers Sunday 2030-07-07, the six days of September 2001's shape; the
     Example Mills case answers `close_too_old` at the valuation date when
     earlier dates are asked, and `no_close` when they are not, with the other
     dates' prices unchanged; the split list is the same with and without the
     limit.

**Before any real price reaches a user.** Both land before any task that puts a
real price in front of a user, as the 2026-12-15 lead entry asks of this
record. M5-99, which already waits on this record, puts none there: by its own
task nothing calls `vfi-valuation` yet, and it passes each answer through as
the provider gave it, so it needs no change. The planner marks any later task
that calls that crate from the shell, or otherwise shows a real price, as
depending on task 2.

`docs/adr/README.md`'s table of partial supersessions needs this record's
rows. That file is outside this task's owns.

### Left open

- **The currency of a close.** `price-provider.md` left it open, and the
  2026-12-14 entry found no currency in the answers. This record does nothing
  about it.
- **How the shell words `close_too_old`,** and whether it names the limit.
  If it does, the number comes from the one definition, never a copy. M7's.
- **What Tiingo answers for a ticker that has stopped trading.** Not read
  here, and no real answer is to be committed to find out.

## Alternatives

- **Analyze holds the limit, as a setting.** The strongest rival, argued in
  full under "The stage". It moves no contract byte, keeps every close in
  storage, records the limit as a premise, and narrows no covered range.
  Rejected: as a setting the user can widen it until the old figures return,
  `declined` does not describe a close at the wrong date, and it brings a day
  count into `date.rs`, a condition into every price metric's entry, and
  `METHOD_VERSION` 2.
- **Analyze holds it, as a constant in `constants/`.** The user cannot undo
  the ruling. Rejected: a methodology constant is "a value the metric's cited
  source fixes", and none does. The literal lint would let it stand there, but
  the definition would not.
- **The caller, `vfi-valuation`, drops old closes.** No stage changes.
  Rejected: the accepted record has it assemble each answer "exactly as the
  provider answered it", and the crossing has no reason to give such an
  absence without the same v3.
- **Reuse `no_close`, widened in v3 to "no close within the limit".** One fewer
  reason. Rejected: it loses the difference between a company that had not
  started trading and one that stopped, and it loses `last_traded`, the one
  fact the user needs.
- **Trading days.** Five trading days is a week, and reads more naturally to a
  market reader. Rejected: it needs a holiday calendar no source here
  supplies, kept true forever, and it would still have to be argued from the
  same closings.
- **A longer limit,** thirty days say, so a short halt keeps its close.
  Rejected: a halt is when the old close is least likely to be the price, and
  no ordinary closing needs more than seven.
- **The limit and the lookback as two values.** Each could be tuned alone.
  Rejected: a limit longer than the lookback restores today's ask-dependence,
  and a shorter one fetches rows no answer uses.
- **Widen the covered range by `last_traded`.** It would save the rare figure
  the narrowed start costs. Rejected: it supersedes the analyze record's
  "proves nothing about the range" and changes analyze's code, so
  `METHOD_VERSION` moves, to recover a case that should almost never arise.
- **No limit, and a warning beside the figure.** Rejected by the ruling: "never
  a figure".

## Consequences

**Easier:**

- An old close can no longer appear as a price, by construction, and the
  reason says when the share last traded.
- Whether a date gets a price, and which close, no longer depends on what
  else was asked.
- A second source for the same market meets the same limit through one
  `const`.
- Analyze, its metrics and its tests do not move.

**Harder:**

- One exclusive task under the owner's label, and two more contract versions
  stand before the limit.
- A share halted for more than a week loses every price figure at dates inside
  the halt, and relative yield for up to n years after a halted year end.
- In a rare case, a company that listed after its history began and later
  halted, a right figure becomes `not_covered`.
- The old close's amount is not stored, so a different limit cannot be
  replayed from stored crossings; it needs a new fetch.

**Expensive to reverse:** the reason's name and what it carries, once
crossings are stored under v3. The number itself is cheap to change in fetch,
and moves no contract, since v3 does not state it.

## Enforcement

This applies anchors 3 and 5 and edits none.

- **The bytes stay frozen.** The `contracts` gate holds v2 and v3 of each.
- **The limit holds.** Task 2's tests hold it, at seven days and at eight,
  under `tests`.
- **One value.** The request range and the check read one `const`. A second
  definition is not prevented by any gate; only review sees it.
- **No old close crosses.** The type does not hold one: `close_too_old`
  carries a date and no close.
- **Gap: the source.** If Tiingo carries a price forward on days without
  trades, rows look fresh and no test can see it, since no real answer is
  committed.
- **Gap: the comment's fact.** That no closing in thirty years ran past six
  days rests on the `LOOKBACK_DAYS` comment, which this record did not
  re-read against a source.
- **Gap: the limit is not in the result.** A stored crossing shows
  `close_too_old` and `last_traded`, but not which limit produced it. Nothing
  checks that a stored absence was made under today's seven.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach: one reason added to a closed
  set, two contracts published at a new version, and four accepted sentences
  superseded in part. No anchor, gate, tier or protected-path list moves. The
  record asks whether anchor 5 reaches this number. It does not: the anchor
  says "Read the analyze stage as a proof", and the number stays in fetch,
  where it decides which row answers a date. That reading is flagged below for
  the owner, who can overrule it.
- **Checked:**
  - Every quotation of an accepted record, a contract or a source file, against
    its file.
  - The dates and day counts of both examples and of September 2001, and that
    any eight days in a row hold at least five weekdays and at most six.
  - Analyze's price reading, which meets an absent answer without looking at
    its reason. So no outcome moves for the same crossing, and
    `METHOD_VERSION` stays 1.
  - The covered range, worked through for an old close at the valuation date
    and at a past period end. It can narrow, and never widens.
  - The alternatives as argued, above all the limit held in analyze as a
    setting.
- **Verdict and why:** Accepted. It answers the four questions the ruling left.
  Seven is argued from how long the market has been shut, and the record says
  that no source fixes it. Analyze's case is strong: no contract moves, and the
  limit would stand among the premises. But there it could only be a setting,
  and a user could widen it until the old figures came back, which the ruling
  forbids. Holding the limit and the lookback as one value also ends a fault
  main has today, where whether an old close gets through depends on which
  other dates were asked.
- **What would have changed it:** a source that fixes a number of days; a
  closing of more than seven days inside the thirty years; the owner reading
  anchor 5 as reaching fetch's choice of data.
- **Flagged for the human:** the reading of anchor 5 above; a share halted for
  more than a week has no price figure at a date inside the halt, and no
  relative yield at the years whose window reads such a year end; a stored
  result shows when the share last traded and not which limit was applied. The
  first implementing task touches `contracts/`, so it needs the owner's label.
