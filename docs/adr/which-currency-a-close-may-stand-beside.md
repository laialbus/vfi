# A close stands only beside figures shown to be in its currency: normalize carries the currency code of each fact a figure was read from, the provider gives the close's currency as stated, declared or unstated, and analyze compares the two under a new reason, `currency_unproven`; Tiingo states none, so its provider declares US dollars and every crossing says so; `canonical-concepts` v3, `fetch-analyze` v4 and `analyze-store` v4 follow M5-102

- **Status:** Proposed
- **Authority:** Structural
- **Proposed:** 2026-12-16, by `M5-101`
- **Decided:**
- **Touches:** three contracts, each at a new version with every earlier
  file left frozen: `canonical-concepts` v3, `fetch-analyze` v4 and
  `analyze-store` v4. The last two come after the v3 that M5-102 publishes
  under `how-old-a-close-may-be.md`, which this record does not reopen. A read
  `Value` carries one more thing, the crossing one more field, and analyze's
  closed reason set a seventh reason. `METHOD_VERSION` moves to 2. Accepted
  sentences superseded in part:
  - `price-provider.md`, under "Open": "Until it does, a price for such a
    filer is not assumed to match." It holds for every filer whose figures
    name a currency other than the one the close is stated or declared in.
    Where the declaration is itself wrong, a match is assumed, and every
    crossing says the currency was declared and not stated (below).
  - the same record, under "What it gets back": "Beside those comes the list
    of split factors inside the covered range, or that list's own absence with
    the same reason." The close's currency now comes beside them too.
  - `what-analyze-takes-and-returns.md`, the list after "v1 states this, for
    one ask:", which gains a sixth item; and its list under "**The reasons
    are a closed set.**", which gains a seventh. The items stand as written.
  - `what-normalize-emits.md`, the `read` way in its table row "`Value`
    carries": "each source tag it was read from, the filing it was reported
    in, and the rule as the pair of registry version and rule id". Each
    source tag now carries its fact's currency code where the concept is
    measured in currency.
  - The sentence each price record gives under what it cannot catch: "The
    close's currency and the filer's reporting currency are not compared,
    which `price-provider.md` already leaves open." It stands in
    `dividend-yield.md`, `market-capitalisation-and-the-equity-multiples.md`
    and `discounted-cash-flow-and-margin-of-safety.md`; in
    `dividend-discount-valuation-and-margin-of-safety.md` as "The close's and
    the filer's reporting currency are not compared"; and in
    `relative-dividend-yield.md` as "The closes' currency and the filer's
    reporting currency are not compared", with "A wrong currency in every
    close cancels in the quotient of yields, and one in some closes does
    not." `altman-z-score.md` and `enterprise-value-and-its-multiples.md`
    take it by reference: "The class of a share, the count's date and the
    currency, each as the market capitalisation record states it of its own
    term." The currency part is superseded; the rest stands. After the second
    task below, the currencies are compared.

  No anchor, gate, edge, setting, constant or schema moves. The protected
  path touched is `contracts/`, by the first task. Nothing here is
  implemented.

## Context

### The rule nothing applies yet

`price-provider.md` (Accepted) left this open, under "Open, for the
implementing task, to read and not assume":

> A filer reporting in a currency other than the price's is a wrong number of
> the same kind as an adjusted close. The implementing task reads where the
> source states the currency. Until it does, a price for such a filer is not
> assumed to match.

M5-90 was that task. `sessions/2026-12-14-lead.md`, which read eight real
answers with the owner's key, records that "neither the prices nor the
ticker's metadata answer states a currency, so the record's rule stands and no
match is assumed". But nothing on main applies the rule. Every accepted price
record leaves the comparison open, in the words the Touches line quotes, and
`how-old-a-close-may-be.md` says of the currency "This record does nothing
about it."

### The case is real, and how it gets through

**Imperial Oil Limited** is a Canadian company that files a 10-K, as the task
that asked for this record states. Its filing for 2018,
<https://www.sec.gov/Archives/edgar/data/49938/000119312519054202/d643211d10k.htm>,
says, as the task quotes it: "All dollar amounts set forth in this report are
in Canadian dollars, except where otherwise indicated." **This record did not
open that sentence.** One request for the page, made on 2026-12-16 under a
generic client name and no contact, was answered 403, and no other way to
the page was tried. The repository's fixtures hold no fact of Imperial Oil's,
so the sentence could not be checked there either. What the fixtures do hold
is below.

Follow such a filer through main, step by step:

1. **The seed.** EDGAR's recorded map,
   `fixtures/fetch/a-ticker-resolves-to-its-history/www.sec.gov/files/company_tickers.json`,
   holds one row for CIK 49938: ticker `IMO`, title "IMPERIAL OIL LTD".
2. **The gate.** `crates/fetch/src/funnel/gate.rs` rejects one kind of filer:
   "no foreign private issuers filing 20-F". A filer whose newest annual
   report is a 10-K "files its annual report as a domestic filer" and goes
   on. Being Canadian is not a reason, and none is written.
3. **The facts.** `fetch-normalize` v2 carries each fact's `unit`, "the unit
   key: USD, shares, USD/shares", `as_published`. `fetch-normalize-contract.md`
   gave the reason: "without the unit a figure in another currency is
   indistinguishable from one in dollars." A fact in another currency crosses
   under that currency's code. The fixture
   `fixtures/fetch/every-fact-a-filer-reported/` shows one:
   `OperatingLeasePayments` for CIK 0002003750 crosses under both `CNY` and
   `USD`. That Imperial Oil's own facts cross under `CAD` is what its sentence
   above implies. This record did not read them.
4. **Normalize.** `crates/normalize/src/answering.rs` lets a fact answer a
   concept measured in currency when its unit key is three capital letters,
   any three: "Which currency is not asked and cannot be". A `CAD/shares`
   earnings per share becomes a `Value`. Under `canonical-concepts` v2 the
   `Value` carries its tag, its filing and its rule. It does not carry the
   unit, so the currency stops here.
5. **The caller.** `vfi-valuation` "is handed histories and does not make
   them". The map lists one ticker for the filer, so `crates/valuation/src/pairing.rs`
   pairs it with `IMO` and asks the provider.
6. **The provider.** Tiingo answers a close. Neither the answer nor the
   crossing says what currency it is in.
7. **Analyze.** Price/earnings is the close over earnings per share. Nothing
   compares the two currencies, and the figure comes out looking like any
   other.

**An invented example.** Every figure here, and the exchange rate, is
invented. No real price, rate or reported amount appears in this record.

A filer reports diluted earnings per share of 3.00 Canadian dollars and a
dividend of 0.90 Canadian dollars a share. Its close is 45.00, in US dollars.
Suppose one Canadian dollar buys 0.75 US dollars.

| Metric | What the tool shows today | In one currency |
| :--- | :--- | :--- |
| Price/earnings | 45.00 ÷ 3.00 = **15.0** | 45.00 ÷ 2.25 = **20.0** |
| Dividend yield | 0.90 ÷ 45.00 = **2.0%** | 0.675 ÷ 45.00 = **1.5%** |

The company looks a quarter cheaper than it is, and its dividend a third
richer. Both numbers look right.

### What is fixed around it

- `fetch-analyze` v2's `[elsewhere]` gives
  `whether_a_price_may_stand_beside_a_figure = "analyze"`, and
  `how_a_price_is_retrieved = "the price provider in fetch"`.
- `analyze-store` v2 carries the history "as canonical-concepts v2 publishes
  it" and the crossing "as fetch-analyze v2 publishes it". So a new version of
  either is a new version of `analyze-store`, as
  `how-a-price-date-reaches-analyze.md` argued.
- `candidate-choice.md`: where two facts under one entry answer one period
  under two currency keys, "nothing on the surface says which currency the
  filing reports in and the concept is `Unknown` rather than one of them".
  So a read `Value` never holds two currencies through one entry.
- A `Value` set by a silence reading is always zero:
  `canonical-concepts` v2 publishes `silence.zero` as "a Value of zero", and
  `silence.conditional` as one of zero or `Unknown`.
- `what-analyze-takes-and-returns.md` (Accepted) defines a methodology
  constant as "a value the metric's cited source fixes", and its share-basis
  rule is the pattern for a rule about putting a price beside a figure.

## Decision

### The five questions, answered

| Question | Answer |
| :--- | :--- |
| What states the filer's currency to whoever compares | The unit key of each fact a figure was read from. Normalize carries its currency code beside each source tag of a read `Value`, in `canonical-concepts` v3. |
| What states the close's currency | The provider, beside its answers, as one of three: **stated** by the source, **declared** by the provider where the source states none, or **unstated**. It crosses in `fetch-analyze` v4. Tiingo states none (below), so its provider declares `USD`. |
| What happens where they differ, or either is not stated | The metric is absent. A figure in another currency, a non-zero figure that states no currency, and a close whose currency is unstated each give the metric no figure. A zero needs no currency. |
| Under which reason the user sees it | A new reason, `currency_unproven`, with three shapes: `currency_differs`, `currency_unstated` and `close_currency_unstated`. |
| Which crate compares | Analyze, at the place it already applies the share-basis rule. |

### What states the filer's currency

**Each figure's own facts, not one currency per filer.** The filing states
its reporting currency in prose, as Imperial Oil's does. Its XBRL facts state
it mechanically, as a unit key, on every amount. Normalize already reads that
key to decide the fact is money. Under v3 it also carries the code onward.

- **Where.** A `read` `Value` carries each source tag it was read from. In v3
  each source tag also carries, for a concept measured in `currency` or
  `currency_per_share`, the currency code its fact's unit key names: `CAD`
  for `CAD` and for `CAD/shares`. A concept measured in `shares` carries
  none. In Rust, `SourceTag` gains `currency: Option<Box<str>>`.
- **Normalize decides nothing new.** It does not choose a currency, compare
  two, or keep a list of codes. It copies what the key says, as it already
  copies the tag. `answering.rs`'s "Which currency is not asked and cannot
  be" stays true of choosing.
- **An asserted `Value`** states no currency. The registry's assertion has a
  rule, a concept, a period, a value and a cited filing, and no unit. It
  stays that way here.
- **A silence `Value`** is zero, so it needs none (below).

**Why per figure and not per filer or per period.** A filer can change its
reporting currency. Then its history holds years in two currencies, and one
currency per filer is wrong for some of them. One per period would need
normalize to choose where two figures of one period disagree, and choosing is
the step it refuses. Per figure needs no choice, and it is where provenance
already lives: "Every resolved fact records where it came from" (ANCHORS.md).

### What states the close's currency: Tiingo states none

**What Tiingo's documentation says.** Read on 2026-12-16, with no key and no
price asked. The pages under <https://www.tiingo.com/documentation/> are a
script application: the HTML carries no text. Their text is served in a public
script file, `src_app_api_documentation_documentation_module_ts-es2015.e6f17092611a7375b61d.js`
at `apimedia.tiingo.com` (sha256
`a1c8ad33e55bc9ff57e19e434fba4ecd24a330deb75bcbcddcc268527942daee`). This
record read that file's text, which needs no browser and no login. Headings
are the documentation's own.

- **"2.1.2 End-of-Day Endpoint"** lists every field of a daily row: `date`,
  `open`, `high`, `low`, `close` ("The closing price for the asset on the
  given date"), `volume`, the five adjusted fields, `divCash` and
  `splitFactor`. None is a currency.
- **"2.1.3 Meta Endpoint"** lists `ticker`, `name`, `exchangeCode` ("An
  identifier that maps which Exchange this asset is listed on."),
  `description`, `startDate` and `endDate`. None is a currency. That matches
  what the 2026-12-14 entry read off a real answer.
- **"2.1.1 Overview"** says: "Most US Equity prices are available at 5:30 PM
  EST, however exchanges may send corrections until 8 PM EST." It describes
  the feed in terms of US equities and US hours. It does not say the closes
  are in US dollars, or that every ticker is a US listing.
- **The same section** links `supported_tickers.zip`, "which is updated
  daily", and says it "includes current coverage as well as symbol
  reservations". The pages do not describe its columns. **This record did not
  open it**: it is a data file, not a documentation page.
- **"2.8 REST - Fundamentals"** lists a field `reportingCurrency`: "The
  currency the company reports their SEC statement filings in." That is the
  filer's currency, not the close's, and "Tiingo Fundamental Data API
  Endpoint is as an add-on subscription. The DOW 30 are available for
  free/evaluation." Its FAQ says: "All values are returned in USD. If a
  company reports in a different currency, the values are converted to USD
  using a time-appropriate FX-rate before being served to you via the API."

So the source states no currency for a close, on any page read.

**What the choice then rests on.** The close's currency can be one of three
things, and the crossing says which:

| Shape | Means | Carries |
| :--- | :--- | :--- |
| `stated` | the source published the currency of its closes for this ticker | `code`, `retrieved_from` |
| `declared` | the source publishes none, and the provider declares one, defined once beside that source's provider with its argument | `code` |
| `unstated` | the source publishes none, and the provider declares none | nothing |

**Tiingo's provider declares `USD`.** One `const` in
`crates/fetch/src/price/tiingo.rs`, documented with this argument:

- The documentation describes the end-of-day feed by "US Equity prices" and
  US exchange hours, and names no other currency for an equity close.
- Every ticker this tool asks is one EDGAR's map lists for the filer, as
  `which-crate-asks-for-prices-and-calls-analyze.md` requires.
- **It is an assumption, not a citation, and is written as one.** The source
  could price some ticker in another currency, and this record cannot rule
  that out. That is why the shape is `declared` and not `stated`, and why
  every crossing, and so every stored result, carries it.

It sits in `tiingo.rs` and not beside `LONGEST_CLOSE_AGE_DAYS`, because it is a
claim about this source's coverage rather than a fact about a market. A second
source states or declares its own.

**Why declare at all, rather than answer `unstated`.** Unstated, every price
metric of every filer is absent. That is the price-provider rule's strictest
reading, and it ends M5's price metrics while Tiingo is the source. The
declaration keeps the rule where the rule's own words put it: "a price for
such a filer is not assumed to match." A filer whose figures say `CAD` is
such a filer whatever the close is in, and it gets no figure. What the
declaration assumes is narrower: that a close beside figures in US dollars is
in US dollars too. If the owner reads anchor 5 as ruling that out, the
provider answers `unstated` and no contract moves (see the tier).

**What would make it `stated`.** A page or file the source publishes that
states each ticker's currency. If `supported_tickers.zip` does, a later fetch
task reads it, the provider answers `stated`, and no contract moves.

### What happens: the currency rule

A rule beside the share-basis rule, in the same place, applied to the same
pairs and worded the same way:

> A price, or anything derived from one, can be put beside a figure whose
> unit is `currency` or `currency_per_share`, or beside anything derived from
> one, only when the crossing states or declares the close's currency and
> every `Value` the figure reads is in it. A `Value` is in it when its amount
> is zero, or when it was read and each source tag's code is the close's code,
> character for character.

- **Differ.** A read `Value` with a source tag whose code is not the close's:
  `currency_differs`, naming the concept and period.
- **Figure unstated.** A non-zero asserted `Value`: `currency_unstated`,
  naming the concept and period.
- **Close unstated.** The crossing's close currency is `unstated`:
  `close_currency_unstated`, once.
- **Zero.** A zero is the same amount in every currency, so it passes. That
  covers every silence `Value`, and an asserted or read zero. This is
  arithmetic, not an assumption.
- **A count of shares** carries no currency and is never asked. A close times
  a share count, market capitalisation, is in the close's currency, so it
  needs nothing. The book equity or debt set beside it is asked.

**Which pairs.** Each price-dependent metric, as it reads its inputs:

- the close at the valuation date, beside the year's or instant's figures:
  price/earnings, price/book, price/sales, price/free cash flow, enterprise
  value over EBIT and over EBITDA, Altman's market value of equity over
  total liabilities and his score, dividend yield, the two margins of safety,
  and the price over each of Graham's two buying points;
- each past year's own close beside that year's dividend, in relative yield.

Every metric that reads no price, such as margins, returns, liquidity,
leverage, Piotroski's signals, payout, coverage, growth and the streaks, is
not touched by this rule and loses no figure under it.

**Under which reason.** `analyze-store` v4 adds a seventh reason, parallel to
`basis_unproven`:

| Name | Means | Carries |
| :--- | :--- | :--- |
| `currency_unproven` | a price was answered, and a figure the metric puts it beside cannot be shown to be in the close's currency, carried as currency_unproven: exactly one of the shapes below | `currency_unproven` |

| Shape | Means | Carries |
| :--- | :--- | :--- |
| `currency_differs` | a Value the figure reads was read from a fact whose currency code is not the one the crossing gives the close, named as concept and period | `concept`, `period` |
| `currency_unstated` | a Value the figure reads is non-zero and was set by assertion, which states no currency, named as concept and period | `concept`, `period` |
| `close_currency_unstated` | the crossing gives its closes no currency | nothing |

A reason "names its witness" and copies nothing: the codes stay in the history
and the crossing, which the hand-over holds.

**Order.** One reason per failing `Value`, in the metric's input order.
`close_currency_unstated` stands once, in place of them. Where the share-basis
rule fails for the same pair too, both reasons are listed, the currency's
first: it can never clear for this filer at this source, and a basis reason
may clear with a wider ask.

**Why analyze.** The contract already gives this question to analyze:
`whether_a_price_may_stand_beside_a_figure = "analyze"`. A currency mismatch
is a property of the pair, as a split is. The price is the right close for its
date; the figure is the filer's real figure; only setting them side by side
is wrong. `how-old-a-close-may-be.md` drew the same line the other way: an old
close is not a price for the date, which is retrieval and fetch's. This is not
retrieval.

### Two things wrong at once

**A history with years in two currencies.** *Invented.* Example Resources
reports its years 2021 to 2023 in Canadian dollars and its years from 2024 in
US dollars. Its history runs to 2029. The crossing declares `USD`, and the
valuation date is 2030-06-28.

- **Price/earnings at 2029** sets 2029's US dollar earnings beside the
  valuation close: a figure. **At 2022** it sets 2022's Canadian dollar
  earnings beside the same close: absent, `currency_differs` naming
  `earnings_per_share_diluted` and 2022. Each period is judged on its own
  figures.
- **Relative yield** at a year Y reads Y's dividend beside the valuation
  close, and the dividend of each of the n years before Y beside that year's
  own close; n is five at the preset. **At 2029** those years are 2024 to
  2028, all in US dollars, and the figure stands. **At 2027** they are 2022
  to 2026, and the 2022 and 2023 dividends are in Canadian dollars, so the
  figure is absent with two `currency_differs` reasons, one per year. The
  relative yield record's "A wrong currency in every close cancels in the
  quotient of yields" held only where one rate held for every year; under this
  rule the question does not arise.
- **The growth rates and the increase counts** read several years and no
  price. The dividend growth rate at 2026 over five years divides a 2026 US
  dollar dividend by a 2021 Canadian dollar one. **This rule does not touch
  it, and the figure is wrong.** Its question is two figures in two
  currencies with no price at all, which is not this record's. The currency
  each figure now carries is what a record for it would need; see "Left
  open".

**A filer in another currency that also has no price.** No ticker, a spent
allowance, a close too old or any other absence: every price metric is absent
with `no_price` alone, as `basis_unproven` is asked only of a price that was
answered. The currency shows nowhere in that metric's reasons. It shows in the
history every hand-over carries, so the shell can still say the filer reports
in another currency. Once a price is answered, `currency_differs` appears.

**A filer in another currency with a split between its dates.** Both reasons,
`currency_differs` first.

### Where the new values stand under anchor 5

- **No number and no list enters analyze.** No constant in `constants/`, no
  setting in `settings/`, no literal. The comparison is equality of
  characters. No list of currency codes is kept anywhere, as `answering.rs`
  refuses one: "a copy of it kept in this repository would be a second source
  of truth for something published elsewhere."
- **The codes are data.** A figure's code comes from the filing's own fact,
  which is the credible data premise. The close's comes from the crossing,
  which the hand-over stores. Both are recorded, so a replay meets them again:
  "Each result records the premises it used".
- **The declared `USD`** is one value in fetch, outside the three places the
  lint governs, as `LONGEST_CLOSE_AGE_DAYS` is. Unlike that number it enters
  the proof, as data marked `declared`. Whether that is traceable enough is
  flagged under the tier.

### The method version

`METHOD_VERSION` moves to **2**, in the second task below. The analyze record:
"**It changes** when an outcome that a stored result could already hold would
come out differently from the same history, prices and settings", including
"a rule of absence or composition, the share-basis rule below included". A
price/earnings figure for a Canadian dollar filer is an outcome version 1
holds. From the same facts and the same close it is absent under the new rule.

The first task moves nothing. It carries the codes, and analyze reads none of
them, so the same crossing gives the same outcome, the argument
`how-a-price-date-reaches-analyze.md` made for its own v2.

### In plain words

Written for the owner first. Where the shell carries these words is M7's.

**What goes wrong today.** A company files its accounts in its own currency.
Imperial Oil, for one, says its accounts are in Canadian dollars. The share
price comes from a source that serves American share prices and never says
what currency they are in. The tool divides one by the other as if they were
the same money.
The answer looks like a normal price/earnings ratio or yield, and it is off by
the exchange rate: in the example above, a company looks a quarter cheaper
than it is.

**What you see under this record.** Every figure that would set a share price
beside amounts in another currency is blank, with the reason "the figures are
in a different currency from the price". That is price/earnings, price/book,
price/sales, price/free cash flow, both enterprise value multiples, Altman's
market value ratio and score, the dividend yield and relative yield, both
margins of safety and the two Graham price ratios. Everything worked out from
the filings alone, such as margins, returns, debt ratios, Piotroski's score
and dividend growth, is still shown, because a ratio of two Canadian dollar
amounts is the same in any currency. For a company that switched currency,
the blanks fall only on the years that differ from the price.

**What it rests on.** The price source never says what currency its prices
are in. The tool takes them to be US dollars, says so beside every result,
and calls it an assumption, not a fact.

**What it costs.** A figure someone wrote into the tool's registry by hand,
other than zero, says no currency, so any price beside it is blank too, even
where it was right.

**What it cannot catch.**

- **A price that is not in US dollars.** If the source ever quotes a ticker in
  another currency, a filer reporting in US dollars is priced wrong and
  nothing marks it, beyond the word "declared".
- **Growth across a change of currency.** A dividend growth rate from a
  Canadian dollar year to a US dollar year is wrong, and still shown.
- **Graham's bond yield.** Graham's buying point uses an American bond yield.
  For a filer in another currency that is a mismatch of its own, which
  `graham-simple-criteria.md` names and this record leaves alone.
- **Prose the facts do not follow.** If a filing tags its amounts `USD` while
  its text says they are in another currency, the tool believes the tags.

### The tier: Structural

- **Not Routine.** Three contracts move: a field on a `Value`'s provenance, a
  field on the crossing, and a reason in a closed set. Several accepted
  sentences are superseded in part. Those are the changes the Structural tier
  names.
- **Not Constitutional, on this record's reading.** No anchor, gate, tier,
  protected-path list or milestone scope moves. The first task touches
  `contracts/`, so a human sees it under the `human-approved` label.
- **One reading is the owner's to check.** Anchor 5 says "Every value in the
  proof must be traceable to a source." The declared `USD` traces to the
  provider's declaration and this record's argument, recorded as `declared`
  in every crossing. It does not trace to anything the source published. The
  decider accepted, in `how-old-a-close-may-be.md`, a number in fetch that
  shapes the data premise; this goes one step further, since the value itself
  enters the proof. If the owner reads the anchor as requiring a published
  source, Tiingo's provider answers `unstated` instead. That is a change in
  `tiingo.rs` alone, and it leaves every price metric absent with
  `close_currency_unstated` until a source states a currency.

### The implementing tasks, in order

Both land before any task that puts a real price in front of a user. Nothing
does yet: no crate on main depends on `vfi-valuation`. The planner marks
any task that calls that crate from the shell, or otherwise shows a real
price, as depending on task 2.

1. **Publish the three contracts and carry the new fields where they are
   made, in one diff.**
   - **Owns:** `contracts/canonical-concepts/`, `contracts/fetch-analyze/`,
     `contracts/analyze-store/`, `crates/contracts/`, `crates/normalize/`,
     `crates/fetch/`, `crates/valuation/`, the support under
     `crates/analyze/tests/` that builds a `Value` or a crossing by hand, and
     `docs/adr/README.md`.
   - **Exclusive:** yes. The contracts are shared surfaces, and the task
     reaches four crates.
   - **Protected:** `contracts/`, so the pull request merges only under the
     owner's `human-approved` label.
   - **Order:** after this record is accepted, after M5-102, which publishes
     the v3 this v4 starts from, and after M5-103, which owns `crates/fetch/`
     and `crates/valuation/`. The planner orders it after any open task on
     `crates/normalize/`.
   - **Why one diff.** A new field on `SourceTag` and on `Crossing` does not
     compile at the sites that build them. Between a type and its makers, the
     build is red. Filling a field with a placeholder instead would put a
     wrong answer in normalize's output, which looks right.
   - **What it does:**
     - `canonical-concepts` v3: the `Value`'s `read` way carries, beside each
       source tag, the currency code its fact's unit key names, for a concept
       whose unit is `currency` or `currency_per_share`.
     - `fetch-analyze` v4: v3 whole, with the crossing field `close_currency`
       in the three shapes above, and one `[elsewhere]` line,
       `which_currency_a_close_is_in = "the price provider in fetch"`.
     - `analyze-store` v4: v3 whole, carrying the history "as
       canonical-concepts v3 publishes it", the crossing "as fetch-analyze v4
       publishes it", and the reason and three shapes above.
     - Normalize copies each read fact's code; fetch's price module gives the
       close's currency beside the answers, Tiingo's as `declared` `USD`,
       one `const` with the argument above; valuation copies it into the
       crossing, as it copies the rest "exactly as the provider answered
       it".
     - The rows the Touches line names go into `docs/adr/README.md`'s table.
   - **Tests:** a `CAD/shares` fact's `Value` carries `CAD`; a `shares` fact
     carries none; an asserted and a silence `Value` carry none; every
     Tiingo crossing says `declared` `USD`; with no key, the declaration is
     still given beside the absences. Analyze's outcomes do not move, and
     `METHOD_VERSION` stays 1.
2. **The currency rule in analyze.**
   - **Owns:** the price reading under `crates/analyze/src/metrics/reading/`,
     analyze's reason types, `crates/analyze/src/method.rs`, a new
     `crates/analyze/tests/currency.rs`, and the existing tests that pin
     `METHOD_VERSION` or a price metric's reason list.
   - **Exclusive:** no. **Protected:** none.
   - **Order:** after task 1. It shares files with the chain on
     `crates/analyze/`, so the planner orders it against that chain.
   - **What it does:** the rule, the reason and its three shapes, and
     `METHOD_VERSION` 2. No metric's formula, constant or setting changes.
   - **Tests,** every figure invented: the example above, absent with
     `currency_differs` at price/earnings and the yield, while its margins
     and returns are unchanged; the two-currency history's price/earnings at
     2022 and 2029 and its relative yield at 2027 and 2029; a silence zero and an asserted zero pass; an asserted non-zero
     gives `currency_unstated`; an `unstated` close gives
     `close_currency_unstated` once; no price gives `no_price` alone; a split
     and another currency give both reasons, currency first. The growth rate at 2026 in
     the two-currency history is unchanged, which pins the gap left open.

### Left open

- **Two figures in two currencies with no price.** The growth rates and
  increase counts across a change of reporting currency. A record of its own
  can use the codes this one carries.
- **Conversion.** Pricing a Canadian dollar filer at all would need a rate,
  its date and its source. A record of its own, if wanted.
- **Whether `supported_tickers.zip` states a currency per ticker.** Not
  opened here. If it does, the provider can answer `stated`.
- **Imperial Oil's own facts and sentence.** Not opened here (above).
- **A request spent for nothing.** A filer whose figures are all in another
  currency still costs one request and one of the month's symbols, and then
  gets no price figure.
- **How the shell words the reason,** and whether it shows the codes: M7's.

## Alternatives

- **The caller asks no price for such a filer.** The strongest rival.
  `vfi-valuation` would decline a filer whose figures are in a currency other
  than the provider's, under an eighth `Unpriced` reason. No request is spent,
  analyze does not change, and `METHOD_VERSION` stays 1.
  - *From where it would learn the currency.* It "is handed histories and does
    not make them", so only from the history, which means this record's
    `canonical-concepts` v3 in any case. Reading the facts itself, through
    fetch, would make it a second reader of `fetch-normalize`, which "serves
    exactly one edge and nothing else reads it"; the caller's record rejected
    that for the same reason.
  - *Why not.* The caller decides per filer: ask or not. A filer that
    changed currency is then either declined at every year, its US dollar
    years included, or asked at every year, its Canadian dollar years
    included. Only the pair knows. Its reason also lives beside the hand-over,
    not in it: "`not_asked` in the hand-over carries no reason". And the
    contract already gives the question to analyze. Its one real gain, the
    request saved, is kept under "Left open".
- **Conversion.** Weighed on its merits:
  - It needs a rate, its date and its source, each a premise. A flow over a
    year and a balance at an instant would need different rates, which is an
    accounting method, and no metric's cited source fixes one.
  - It needs a second priced input, with its own absences.
  - It still needs the close's currency, which the source does not state.
  - Tiingo's own fundamentals do it with "a time-appropriate FX-rate", which
    names no rate, date or source. That is the unsourced choice anchor 5
    bans.
  Rejected here; open to a record of its own.
- **Keep the gap and show it.** Moves nothing. Rejected: the shell cannot
  show a currency that never crosses, so even this needs v3; and it leaves a
  number that looks right and is wrong, which `price-provider.md` already
  calls "a wrong number of the same kind as an adjusted close".
- **One currency per filer, or per period.** Rejected above: wrong for a filer
  that changed currency, or a choice normalize does not make.
- **Analyze holds `USD`.** Rejected: no source fixes it, so it is no
  methodology constant, and it is a fact about the price source, which anchor
  3 keeps out of analyze.
- **Read the exchange from the meta endpoint.** `exchangeCode` is stated.
  Rejected: a second request per company halves the hourly throughput
  `price-provider.md` counted, and the map from exchange to currency is a list
  no page read publishes.
- **Tiingo's `reportingCurrency`.** Rejected: it is the filer's currency,
  which the filings state already, and an add-on beyond the DOW 30.
- **Fold this into M5-102's v3.** One version fewer. Not taken: M5-102 is
  fixed by an accepted record, and this one does not reopen it.

## Consequences

**Easier:**

- A close cannot stand beside figures in another currency, and the reason
  names the figure.
- Every stored result says what currency its close was taken to be in, and
  whether that was stated or declared.
- A second source that states its currency needs no contract change.
- Each figure carries its currency, which a later rule for growth across a
  change of currency can read.

**Harder:**

- One exclusive task across four crates and three contracts, under the owner's
  label.
- Every price metric of a filer reporting in another currency is blank, and
  Imperial Oil's among them.
- A non-zero hand-asserted figure blocks any price beside it.
- `METHOD_VERSION` 2.

**Expensive to reverse:** the three shape names and what they carry, once
results are stored under v4. The declared code is cheap to change in fetch,
and changes no contract.

## Enforcement

This applies anchors 3 and 5 and edits none.

- **The bytes stay frozen.** The `contracts` gate holds every version.
- **The rule holds.** Task 2's tests, under `tests`.
- **No list of codes.** Nothing checks it; only review sees one.
- **Gap: the declaration.** Nothing checks that Tiingo's closes are in US
  dollars. The crossing says `declared`, which a user can see. No test can
  check it, since no real answer is committed.
- **Gap: growth across a change of currency.** Wrong, and unchecked.
- **Gap: the tags against the prose.** A filing whose tags say one currency
  and whose text says another is read by its tags.

## Decision review

By the decider, not the proposer.

- **Authority:**
- **Checked:**
- **Verdict and why:**
- **What would have changed it:**
