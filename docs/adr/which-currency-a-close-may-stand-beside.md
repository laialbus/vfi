# A close stands only beside figures shown to be in its currency: normalize carries the currency code of each fact a figure was read from; fetch reads the close's currency from the ticker list Tiingo publishes, and answers it stated or unstated; analyze compares the two under a new reason, `currency_unproven`; `canonical-concepts` v3, `fetch-analyze` v4 and `analyze-store` v4 and v5 follow M5-102

- **Status:** Accepted
- **Authority:** Structural
- **Proposed:** 2026-12-16, by `M5-101`
- **Decided:** 2026-12-17, by the decider
- **Touches:** three contracts, each at a new version with every earlier
  file left frozen: `canonical-concepts` v3, `fetch-analyze` v4, and
  `analyze-store` v4 then v5. All of them follow the v3 that M5-102 publishes
  under `how-old-a-close-may-be.md`, which this record does not reopen. A
  read `Value` carries one more thing, the crossing one more field, and
  analyze's closed reason set a seventh reason. Fetch gains a host,
  `apimedia.tiingo.com`, and a way to read a zip archive. `METHOD_VERSION`
  moves to 2.

  **Applied, not superseded:** `price-provider.md`'s "The implementing task
  reads where the source states the currency. Until it does, a price for such
  a filer is not assumed to match." The source states it in its ticker list,
  and the task reading it is task 1 below.

  **Superseded in part:**
  - `price-provider.md`, under "What it gets back": "Beside those comes the
    list of split factors inside the covered range, or that list's own absence
    with the same reason." The close's currency now comes beside them too.
  - `which-crate-asks-for-prices-and-calls-analyze.md`: "Within one call it
    reads EDGAR's map once, opens the journal once, and builds one provider
    and one pace". It also reads the ticker list once. Its list after "The
    reasons are:" gains an eighth reason, `currencies_unretrieved`.
  - `what-analyze-takes-and-returns.md`: the list after "v1 states this, for
    one ask:" gains a sixth item, and the list under "**The reasons are a
    closed set.**" gains a seventh. The items already there stand.
  - `what-normalize-emits.md`, the `read` way in its row "`Value` carries":
    "each source tag it was read from, the filing it was reported in, and the
    rule as the pair of registry version and rule id". Each source tag now
    carries its fact's currency code where the concept is measured in
    currency.
  - The sentence each price record gives under what it cannot catch: "The
    close's currency and the filer's reporting currency are not compared,
    which `price-provider.md` already leaves open." It stands in
    `dividend-yield.md`, `market-capitalisation-and-the-equity-multiples.md`
    and `discounted-cash-flow-and-margin-of-safety.md`. It stands as "The
    close's and the filer's reporting currency are not compared" in
    `dividend-discount-valuation-and-margin-of-safety.md`. In
    `relative-dividend-yield.md` it stands as "The closes' currency and the
    filer's reporting currency are not compared", together with "A wrong
    currency in every close cancels in the quotient of yields, and one in some
    closes does not." `altman-z-score.md` and
    `enterprise-value-and-its-multiples.md` take it by reference: "The class
    of a share, the count's date and the currency, each as the market
    capitalisation record states it of its own term." Only the currency part
    of that sentence is superseded. After task 4 below, the currencies are
    compared.

  No anchor, gate, edge, setting, constant or schema moves. The protected
  path touched is `contracts/`, by tasks 2 and 3. Nothing here is
  implemented.

## Context

**The rule nothing applies yet.** `price-provider.md` (Accepted), under
"Open, for the implementing task, to read and not assume":

> A filer reporting in a currency other than the price's is a wrong number of
> the same kind as an adjusted close. The implementing task reads where the
> source states the currency. Until it does, a price for such a filer is not
> assumed to match.

M5-90 was that task. `sessions/2026-12-14-lead.md` records that "neither the
prices nor the ticker's metadata answer states a currency, so the record's
rule stands and no match is assumed". Nothing on main applies the rule. Every
accepted price record leaves the comparison open, in the words the Touches
line quotes. `how-old-a-close-may-be.md` says of the currency: "This record
does nothing about it."

**The case is real.** Imperial Oil Limited files a 10-K. Its filing for 2018,
<https://www.sec.gov/Archives/edgar/data/49938/000119312519054202/d643211d10k.htm>,
says, as the task that asked for this record quotes it: "All dollar amounts
set forth in this report are in Canadian dollars, except where otherwise
indicated." **This record did not open that sentence.** One request for the
page, made on 2026-12-16 under a generic client name with no contact, was
answered 403, and no other way to it was tried. No fixture in the repository
holds Imperial Oil's facts.

Here is how such a filer gets through main today:

1. **The seed.** EDGAR's recorded map,
   `fixtures/fetch/a-ticker-resolves-to-its-history/www.sec.gov/files/company_tickers.json`,
   holds one row for CIK 49938: ticker `IMO`, "IMPERIAL OIL LTD".
2. **The gate.** `crates/fetch/src/funnel/gate.rs` rejects only "foreign
   private issuers filing 20-F". A filer whose newest annual report is a 10-K
   "files its annual report as a domestic filer" and goes on.
3. **The facts.** `fetch-normalize` v2 carries each fact's `unit`, "the unit
   key: USD, shares, USD/shares", as published. A fact in another currency
   crosses under that currency's code. The fixture
   `fixtures/fetch/every-fact-a-filer-reported/` shows one:
   `OperatingLeasePayments` for CIK 0002003750 crosses under both `CNY` and
   `USD`. That Imperial Oil's facts cross under `CAD` is what its sentence
   implies. This record did not read them.
4. **Normalize.** `crates/normalize/src/answering.rs` lets any key of three
   capital letters answer a concept measured in currency: "Which currency is
   not asked and cannot be". The resulting `Value` carries its tag, its filing
   and its rule, but not the unit. The currency stops here.
5. **The caller.** `vfi-valuation` "is handed histories and does not make
   them". The map lists one ticker, so it asks the provider for `IMO`.
6. **The provider.** Tiingo answers a close, and its answer states no
   currency. The source does publish the currency, in its ticker list (below),
   but nothing reads it.
7. **Analyze.** Price/earnings is the close divided by earnings per share. The
   two currencies are never compared.

**An invented example.** Every figure and the exchange rate are invented. A
filer reports diluted earnings per share of 3.00 Canadian dollars and a
dividend of 0.90 Canadian dollars a share. Its close is 45.00 US dollars. One
Canadian dollar buys 0.75 US dollars.

| Metric | What the tool shows today | In one currency |
| :--- | :--- | :--- |
| Price/earnings | 45.00 ÷ 3.00 = **15.0** | 45.00 ÷ 2.25 = **20.0** |
| Dividend yield | 0.90 ÷ 45.00 = **2.0%** | 0.675 ÷ 45.00 = **1.5%** |

The company looks a quarter cheaper than it is, and its dividend looks a
third richer. Both numbers look right.

**What is fixed around it.**
- `fetch-analyze` v2's `[elsewhere]` gives
  `whether_a_price_may_stand_beside_a_figure = "analyze"`.
- `analyze-store` v2 carries the history "as canonical-concepts v2 publishes
  it" and the crossing "as fetch-analyze v2 publishes it". So a new version of
  either contract is a new version of `analyze-store`.
- `candidate-choice.md`: where one entry answers a period under two currency
  keys, "the concept is `Unknown` rather than one of them". So no read `Value`
  takes two currencies through one entry.
- A silence `Value` is always zero. `canonical-concepts` v2 publishes
  `silence.zero` as "a Value of zero" and `silence.conditional` as either
  zero or `Unknown`.

## Decision

| Question | Answer |
| :--- | :--- |
| What states the filer's currency to whoever compares | The unit key of each fact a figure was read from. Normalize carries the key's currency code beside each source tag of a read `Value`, in `canonical-concepts` v3. |
| What states the close's currency | The source's ticker list, column `priceCurrency`. Fetch reads it and answers the close's currency **stated**, with the code, or **unstated**, with why. This crosses in `fetch-analyze` v4. |
| What happens where they differ, or either is not stated | The price metric is absent. That covers a figure in another currency, a non-zero figure that states no currency, and a close whose currency is unstated. A zero needs no currency. |
| Under which reason the user sees it | A new reason, `currency_unproven`, with three shapes: `currency_differs`, `currency_unstated` and `close_currency_unstated`. |
| Which crate compares | Analyze, in the same place it applies the share-basis rule. |

### The figure's currency

Each figure carries the currency of its own facts. There is no single
currency per filer. A filing states its currency in prose, and its XBRL facts
state it again as a unit key on every amount. Normalize already reads that
key to decide whether a fact is money.

- **What crosses.** In `canonical-concepts` v3, each source tag of a `read`
  `Value` also carries the currency code its fact's unit key names, where the
  concept's unit is `currency` or `currency_per_share`. The key `CAD` gives
  `CAD`, and so does `CAD/shares`. A count of shares carries no code. In Rust,
  `SourceTag` gains `currency: Option<Box<str>>`.
- **Normalize decides nothing new.** It copies the code as it already copies
  the tag. It does not choose between currencies and keeps no list of codes.
- **An asserted `Value`** states no currency, since the registry's assertion
  has no unit. **A silence `Value`** is zero.

**Why per figure.** A filer can change its reporting currency, so one
currency per filer would be wrong for some of its years. One currency per
period would make normalize choose wherever two figures of a period disagree,
and choosing is the step it refuses. A currency per figure needs no choice. It
also sits where provenance already lives: "Every resolved fact records where
it came from" (ANCHORS.md).

### The close's currency: what Tiingo states

**The pages.** Read on 2026-12-16, with no key and no price asked. The
documentation pages under <https://www.tiingo.com/documentation/> are a script
application. Their text was read from the public script file that serves it,
`src_app_api_documentation_documentation_module_ts-es2015.e6f17092611a7375b61d.js`
on `apimedia.tiingo.com` (sha256
`a1c8ad33e55bc9ff57e19e434fba4ecd24a330deb75bcbcddcc268527942daee`). Reading it
needed no browser and no login.
- **"2.1.2 End-of-Day Endpoint"** lists every field of a daily row, and
  **"2.1.3 Meta Endpoint"** every field of the metadata. Neither has a
  currency.
- **"1.1.5 Symbology"** says that "a full list of tickers can be found in
  supported_tickers.zip, which is updated daily". It spells a preferred share
  as "SPG-P-J".

**The list.** It is published at
<https://apimedia.tiingo.com/docs/tiingo/daily/supported_tickers.zip>, with no
key and no login. It was read as served on 2026-12-16: 817,415 bytes, sha256
`8f8901b4569c662c8b4ce58560d82fba465977b93d82b4e4938cfd5a7fc04cb0`, last
modified 2026-12-17 04:05 GMT. Its rows are Tiingo's, so none of them is
committed here. What this record relies on:
- **The shape.** The archive holds one deflated CSV with a plain header,
  `ticker,exchange,assetType,priceCurrency,startDate,endDate`. No field is
  quoted.
- **The currencies.** There are 109,695 rows, and every row states a
  `priceCurrency`: USD 102,454, CNY 7,184, HKD 52, AUD 5.
- **Repeated tickers.** 2,352 tickers have more than one row, because a
  symbol is reused over time. Three of them have rows in two currencies: AYA,
  CSF and MPG.
- **IMO** has one row, exchange `AMEX`, `USD`, from 1986-07-16 to 2026-12-16.
- **Against the 10,387 entries of EDGAR's recorded map:**
  - 920 entries have no row.
  - Of those 920:
    - 381 are spelled as preferreds, `X-PY`. 376 of them have a row once
      spelled `X-P-Y`, the symbology's spelling of a preferred.
    - 134 are spelled as warrants, units or rights: `-WT`, `-WTA`, `-UN`,
      `-RI`.
    - 405 have no hyphen, among them EQR and BKH. Their cause was not found.
      The map was recorded on 2026-08-11 and the list is from 2026-12-16, so
      delistings and renamings in between may explain some of them. That was
      not checked.
  - **By filer.** The pairing prices a filer the map lists with exactly one
    ticker without asking the user. Of the 7,997 filers in the map, 6,554 are
    such filers, and 225 of those have no row: about one in thirty.
  - Exactly one entry has a non-USD row: AYA, "Aya Gold & Silver Inc.". Its
    row from 2026-05-04 to 2026-12-16 says AUD, and its row from 2010-10-15 to
    2017-09-18 says USD. A blanket assumption of US dollars would have been
    wrong for AYA, at least by what the source itself says.

The review of the first draft counted these first. This record counted them
again from the same bytes.

**Which row answers.** These are the rows whose `ticker` equals the ask's
ticker, character for character. Fetch's `Ticker` is already upper case, as
the list is.
- **The rows state one code.** The close's currency is `stated` with that
  code. The rows' dates are not consulted: the source names no other currency
  for the symbol.
- **The rows state two codes.** Each close the answer holds must trade inside
  some row's `startDate` to `endDate`. If every such row states one code, the
  currency is `stated` with that code. If they state two, or a close falls
  inside no row, it is `unstated` with `rows_disagree`. A close after the
  list's last `endDate`, such as one traded after the list was written, is
  inside no row. That never matters for a ticker of one code.
- **There is no row.** The currency is `unstated` with `no_row`.

It is one currency per crossing, not one per close. A crossing is one ticker
asked once, and the only tickers whose rows disagree are reused ones, whose
old closes belong to another security anyway. One code also gives analyze one
thing to compare against.

**No row is a blank, not an assumption.** For the 920 entries, assuming US
dollars would almost always be right: of the 9,467 entries that do have rows,
only AYA states another currency. Even so, an assumption is what the accepted
rule forbids: "not assumed to match". A ticker missing from what the source
calls "a full list of tickers" is a doubtful close in any case, and AYA shows
that the rare exception is exactly the case the assumption would hide. What it
costs:
- **The 515 hyphenated tickers** are preferreds, warrants, units and rights.
  These are rarely the security the tool should price:
  `which-crate-asks-for-prices-and-calls-analyze.md` wants the common stock.
- **The 405 without a hyphen are an unknown loss.** If the price endpoint
  answers a ticker the list omits, such as EQR, its price figures go blank
  with `no_row`. Whether it does was not read, because that needs a key.
- **By filer, the loss is at most one in thirty:** 225 of the 6,554 filers
  priced without a choice. The reason makes the gap visible. Closing it takes
  a record that finds the cause, not an assumption.

**How fetch gets the list.**
- **When.** Once per call to `value` that asks prices, after EDGAR's map and
  before the first filer. It is held for the call and dropped at return, as
  the map is. The engine keeps no state, so nothing is cached between calls.
  Each call reads the list as it is served that day.
- **The allowances.** The pricing page counts requests made with the key. The
  list sits on another host and is fetched with no key. The pages read do not
  say whether it counts, and with no key it cannot be charged to one. It is
  one request per call, about 0.8 MB, so even one call a day is about 25 MB a
  month.
- **The host.** `apimedia.tiingo.com` gets its own entry in `hosts.rs`, with
  its own pace and no key header, so the key never reaches it.
- **When it cannot be had.** That covers refused, unreachable, or an archive
  or CSV that cannot be read. Then no price is asked in that call, under an
  eighth `Unpriced` reason, `currencies_unretrieved`, which carries fetch's
  why. This is what `map_unretrieved` already does: a request whose answer
  cannot be used is not spent.
- **Reading a zip.** No crate in the workspace does today. It needs inflate:
  either a small pure-Rust inflate crate with the one-entry archive read by
  hand, as fetch already writes its HTTP by hand, or a zip crate. That is a
  library choice inside fetch and a Routine one. No gate moves. `deps` reads
  only workspace edges, and `purity` reads only analyze. `egress` reads this
  repository's sources for wire names, so it cannot see inside a dependency.
  Whichever crate is chosen must open no connection, and only review checks
  that.

### The currency rule

It sits beside the share-basis rule, in the same place, applied to the same
pairs:

> A price, or anything derived from one, can be put beside a figure whose
> unit is `currency` or `currency_per_share`, or beside anything derived from
> one, only when the crossing states the close's currency and every `Value`
> the figure reads is in it. A `Value` is in it when its amount is zero, or
> when it was read and each source tag's code is the close's code, character
> for character.

- **Zero passes.** Zero is the same amount in every currency. That covers
  every silence `Value`. This is arithmetic, not an assumption.
- **A count of shares** carries no currency and is never asked about. Market
  capitalisation, which is a close times a share count, is in the close's
  currency. Any book equity or debt set beside it is asked about.
- **Which metrics.** At the valuation date's close: price/earnings,
  price/book, price/sales, price/free cash flow, enterprise value over EBIT
  and over EBITDA, Altman's market value ratio and his score, dividend yield,
  both margins of safety, and the price over each of Graham's buying points.
  At each past year's own close: relative yield. Every metric that reads no
  price is untouched and loses no figure. That includes margins, returns,
  leverage, Piotroski's signals, payout, coverage, growth and the streaks.

| `analyze-store` v5 reason | Means | Carries |
| :--- | :--- | :--- |
| `currency_unproven` | a price was answered, and a figure the metric puts it beside cannot be shown to be in the close's currency, carried as currency_unproven: exactly one of the shapes below | `currency_unproven` |

| Shape | Means | Carries |
| :--- | :--- | :--- |
| `currency_differs` | a Value the figure reads was read from a fact whose currency code is not the one the crossing states for the close, named as concept and period | `concept`, `period` |
| `currency_unstated` | a Value the figure reads is non-zero and was set by assertion, which states no currency, named as concept and period | `concept`, `period` |
| `close_currency_unstated` | the crossing states no currency for its closes; its own reason says why | nothing |

**How reasons are listed.**
- There is one reason per failing `Value`, in the metric's input order.
  `close_currency_unstated` appears once, in place of those.
- Where the share-basis rule also fails for the same pair, both reasons are
  listed, the currency one first. It can never clear for this filer at this
  source, while a basis reason may clear with a wider ask.
- With no price at all, the only reason is `no_price`. The currency rule, like
  `basis_unproven`, is asked only of a price that was answered.

**Why analyze.** The contract already gives it this question:
`whether_a_price_may_stand_beside_a_figure = "analyze"`. A currency mismatch
belongs to the pair, as a split does. The close is right for its date and the
figure is right for its period. Only setting the two side by side is wrong.
Which currency a close is in is a fact about retrieval, so fetch answers it.
Whether the close may stand beside a given figure is analyze's to decide.

### Two things wrong at once

**A history in two currencies.** *Invented.* Example Resources reports 2021 to
2023 in Canadian dollars and from 2024 in US dollars. Its history runs to
2029. The close is stated `USD`, and the valuation date is 2030-06-28.
- **Price/earnings** at 2029 is a figure. At 2022 it is absent:
  `currency_differs`, `earnings_per_share_diluted`, 2022.
- **Relative yield** at a year Y reads Y's dividend beside the valuation
  close, and each of the n earlier years' dividends beside that year's own
  close. n is five at the preset. At 2029 those years are 2024 to 2028, and
  the figure stands. At 2027 they are 2022 to 2026, so the figure is absent
  with two `currency_differs` reasons, for 2022 and 2023.
- **The growth rates and increase counts** read several years and no price.
  The dividend growth rate at 2026 over five years divides a US dollar
  dividend by a Canadian dollar one. **This rule does not touch it, and the
  figure is wrong.** The problem there is two figures in two currencies with
  no price, which is another record's. The codes this record carries are what
  that record would need.

**A reused ticker.** *Invented.* A ticker's rows say USD from 2010 to 2017 and
AUD from 2026. Closes asked for 2026 to 2030 all trade inside the AUD row, so
the currency is `stated` AUD. A filer reporting in US dollars then gets
`currency_differs`. If the answer also held a close from 2015, the rows would
disagree and the currency would be `unstated` with `rows_disagree`.

**Another currency and no price.** Every price metric shows `no_price` alone.
The currency still shows in the history the hand-over carries. Once a price
is answered, `currency_differs` appears.

### Anchor 5 and the method version

- **No number and no list enters analyze.** There is no constant, setting or
  literal, and no list of currency codes anywhere: `answering.rs` refuses one
  as "a second source of truth for something published elsewhere". The
  comparison is equality of characters.
- **Both codes are data with a source.** The figure's code comes from the
  filing's fact. The close's code comes from the source's list, and
  `retrieved_from` names the file. Both are stored with the result, so a
  replay meets them again: "Each result records the premises it used".
- **`METHOD_VERSION` moves to 2, in task 4.** The analyze record says: "**It
  changes** when an outcome that a stored result could already hold would come
  out differently from the same history, prices and settings". That includes
  "a rule of absence or composition, the share-basis rule below included". A
  price/earnings figure for a Canadian dollar filer is an outcome version 1
  holds, and under the rule it is absent. Tasks 1 to 3 move nothing, because
  analyze reads none of the new fields until task 4.

### In plain words

**What goes wrong today.** A company keeps its accounts in its own currency.
Imperial Oil's, for one, are in Canadian dollars. Its share price on an
American exchange is in American dollars. The tool divides one by the other
as if they were the same money. The answer looks like a normal ratio, and it
is off by the exchange rate. In the example above, the company looks a
quarter cheaper than it is.

**What you will see.** The price source publishes a list of every share it
covers and the currency its price is quoted in. The tool reads that list.
Wherever a share price would be set beside amounts in another currency, the
figure is blank, with the reason "the figures are in a different currency from
the price". The figures affected are:
- price/earnings, price/book, price/sales and price/free cash flow;
- both enterprise value multiples;
- Altman's market value ratio and his score;
- the dividend yield and relative yield;
- both margins of safety;
- the two Graham price ratios.

Everything worked out from the filings alone is still shown, because a ratio
of two Canadian dollar amounts is the same in any currency. That includes
margins, returns, debt ratios, Piotroski's score and dividend growth. For a
company that switched currency, the blanks fall only on the years that differ
from the price.

**What it costs.**
- If the list does not mention a share at all, its price figures are blank,
  because the tool will not guess the currency. In the copies compared here,
  about one company in thirty that the tool would price was missing from the
  list. Over half of all the missing tickers were preferred shares, warrants
  or similar, which the tool should not price anyway. The rest are ordinary
  companies, and why they are missing is not yet known.
- A figure someone typed into the tool's registry by hand, other than zero,
  states no currency, so any price beside it is blank.

**What it cannot catch.**
- **Growth across a change of currency.** It is wrong, and still shown.
- **A wrong entry in the source's list.** The tool believes the list. AYA's
  listing on an American exchange is marked in Australian dollars there, and
  that may or may not be right.
- **Tags that disagree with the prose.** If a filing tags its amounts `USD`
  while its text says they are in another currency, the tool believes the
  tags.
- **Graham's bond yield.** For a filer in another currency, the American bond
  yield in Graham's buying point is a mismatch of its own.
  `graham-simple-criteria.md` names it, and this record leaves it alone.

### The tier: Structural

- **Not Routine.** Three contracts move, a reason joins a closed set, and
  several accepted sentences are superseded in part.
- **Not Constitutional.** No anchor, gate, tier, protected-path list or scope
  moves. Every value that enters the proof comes from a filing or a published
  list. Tasks 2 and 3 touch `contracts/`, so a human sees them under the
  `human-approved` label.
- **Flagged for the owner:** a ticker the list omits is blank, not assumed.
  That is 225 of the 6,554 filers priced without a choice, and how many of
  them the source would actually price is not known (above).

### The implementing tasks, in order

All four land before any task that puts a real price in front of a user, and
nothing does yet: no crate on main depends on `vfi-valuation`. The planner
marks any such task as depending on task 4.

**Why four tasks and not one.** The figure side (normalize and
`canonical-concepts`) and the close side (fetch, valuation and
`fetch-analyze`) share only `analyze-store`. Done as one diff, the task spans
five crates and three contracts. Done as two, it costs one more frozen
`analyze-store` file, v4 and then v5, and a second human label. In return,
each contract change is reviewed beside the code that produces it, and
normalize's owners and fetch's owners never wait on each other. Reading the
list touches no contract, so it comes first and on its own.

1. **Read the ticker list.**
   - **Owns:** `crates/fetch/`, `Cargo.lock`. **Exclusive:** no.
     **Protected:** none.
   - **Order:** after M5-103.
   - **What it does:**
     - adds the host entry with no key;
     - adds the inflate dependency;
     - adds a reader that refuses a header other than the six columns, and
       any quoted field;
     - adds the row choice above, in fetch's own types: `stated` with code
       and source, or `unstated` with `no_row` or `rows_disagree`;
     - adds the retrieval as one function a caller asks once.
   - **Tests,** over invented archives and rows only: one code stated; no
     row; two codes, cleared by dates and not cleared; a quoted field, a
     wrong header and a broken archive, each unreadable; the key never sent to
     the list's host.
2. **The figure side.**
   - **Owns:** `contracts/canonical-concepts/`, `contracts/analyze-store/`,
     `crates/contracts/`, `crates/normalize/`, the support under
     `crates/analyze/tests/` that builds a `Value` by hand, and
     `docs/adr/README.md`. **Exclusive:** yes. **Protected:** `contracts/`.
   - **Order:** after this record is accepted, after M5-102, and after any
     open task on `crates/normalize/`. It does not depend on task 1.
   - **What it does:** `canonical-concepts` v3 with the codes; `analyze-store`
     v4, which is v3 carrying the history "as canonical-concepts v3 publishes
     it"; normalize copying each read fact's code. It also adds the README row
     for `what-normalize-emits.md`, the one sentence this task makes true.
   - **Tests:** a `CAD/shares` fact gives `CAD`; a `shares` fact gives none;
     asserted and silence `Value`s give none. No analyze outcome moves.
3. **The close side.**
   - **Owns:** `contracts/fetch-analyze/`, `contracts/analyze-store/`,
     `crates/contracts/`, `crates/fetch/`, `crates/valuation/`, the analyze
     test support that builds a crossing, and `docs/adr/README.md`.
     **Exclusive:** yes. **Protected:** `contracts/`.
   - **Order:** after tasks 1 and 2, and after M5-103.
   - **What it does:**
     - `fetch-analyze` v4: v3 whole, plus the crossing field
       `close_currency`, either `stated` (`code`, `retrieved_from`) or
       `unstated` (`no_row` or `rows_disagree`), and one `[elsewhere]` line,
       `which_currency_a_close_is_in = "the price provider in fetch, from the
       source's ticker list"`;
     - `analyze-store` v5: v4, carrying the crossing "as fetch-analyze v4
       publishes it", plus the reason and its three shapes;
     - in `crates/contracts/src/analyze_store.rs`, the reason's type and one
       constructor per shape, each built from its witness. `currency_differs`
       and `currency_unstated` take a `Row` and a concept, as
       `input_unknown` does. `close_currency_unstated` takes the crossing, as
       `splits_absent` does. Analyze can build a reason only through these;
     - in fetch, the provider answers the currency beside its answers, from
       the list it is handed;
     - in valuation, it reads the list once per call, hands it over, adds
       `currencies_unretrieved`, and copies the currency into the crossing;
     - the README rows for every other sentence the Touches line names:
       `price-provider.md`'s, the caller record's two, the analyze record's
       two lists, and the price records'. These are the sentences this task's
       field and reason make true.
   - **Tests:** a list that cannot be had asks no price for anyone; IMO-shaped
     invented rows give `stated` `USD`; a ticker with no row gives `unstated`.
4. **The rule in analyze.**
   - **Owns:**
     - `crates/analyze/src/metrics/reading/price.rs`;
     - the sixteen files under `crates/analyze/src/metrics/` that call it:
       `altman_market_value_of_equity_to_total_liabilities.rs`,
       `altman_z_score.rs`, `discounted_cash_flow_margin_of_safety.rs`,
       `dividend_discount_margin_of_safety.rs`,
       `dividend_yield_at_own_close.rs`, `dividend_yield_per_share.rs`,
       `enterprise_value.rs`, `enterprise_value_to_ebit.rs`,
       `enterprise_value_to_ebitda.rs`, `market_capitalisation.rs`,
       `price_to_common_book.rs`, `price_to_earnings_per_share.rs`,
       `price_to_free_cash_flow.rs`,
       `price_to_graham_earnings_buying_point.rs`, `price_to_sales.rs` and
       `relative_dividend_yield_per_share.rs`;
     - `price_to_graham_working_capital_buying_point.rs`, which M5-100 adds;
     - `crates/analyze/src/method.rs` and a new
       `crates/analyze/tests/currency.rs`;
     - the tests that pin `METHOD_VERSION` or a price metric's reasons.

     No file under `crates/contracts/`: task 3 has published the reason and
     its constructors.
   - **Exclusive:** no. The planner orders it against the chain on
     `crates/analyze/`. **Protected:** none.
   - **Order:** after task 3 and M5-100.
   - **Why the metric files.** The price read is handed only a period end, and
     `beside_the_close` joins numbers already read. Neither knows which
     `Value`s stand beside the close. So the rule is written once, in
     `price.rs`, as one check that takes the rows and concepts a metric's
     figure reads beside the close. Each price metric passes its own,
     naming the concepts it already reads. A metric whose figure reads no
     currency concept passes none; `market_capitalisation.rs` reads only
     `shares_outstanding`.
   - **What it does:** the rule, its use in each price metric, and
     `METHOD_VERSION` 2.
   - **Tests,** every figure invented:
     - the example above is absent at price/earnings and yield, with its
       margins unchanged;
     - the two-currency history at 2022, 2027 and 2029, with the growth rate
       at 2026 unchanged, which pins the gap;
     - zeros pass, and an asserted non-zero gives `currency_unstated`;
     - an `unstated` close gives `close_currency_unstated` once;
     - no price gives `no_price` alone;
     - a split and another currency give both reasons, the currency first.

### Left open

- **Growth across a change of currency.** This needs a record of its own. It
  can read the codes this record carries.
- **Why 405 unhyphenated map tickers have no row,** and whether the price
  endpoint answers them.
- **Conversion,** if it is ever wanted. It needs a rate, a date for the rate,
  and a source for it.
- **Imperial Oil's own facts and sentence,** which this record did not open.
- **A request spent for nothing.** A filer whose figures are all in another
  currency still costs one request and one of the month's symbols.
- **How the shell words the reason:** M7's.

## Alternatives

- **The provider declares US dollars.** This was this record's first draft,
  written before the list was read. It needs no new host and no zip. It is
  rejected because the source does state the currency, so a declaration would
  be the unsourced assumption the accepted rule forbids. It would also be
  silently wrong for AYA, by the source's own word.
- **Assume US dollars only for a ticker with no row.** This keeps the 920
  priced. Rejected above: it is the same assumption, applied to the tickers
  least likely to be priced correctly.
- **One currency per close, not per crossing.** More exact for a reused
  ticker. Rejected: a reused ticker's old closes belong to another security
  anyway. It would also put a currency on every price shape, where this
  record adds one field.
- **The caller declines such a filer.** `vfi-valuation` would ask no price
  where the figures are in another currency, so no request is spent and
  analyze does not change. Rejected:
  - It could learn the currency only from the history, which still needs
    v3.
  - It decides per filer, which is wrong for a filer that changed currency.
  - Its reason sits beside the hand-over and not inside it, where
    "`not_asked` in the hand-over carries no reason".
  - The contract gives the question to analyze.
- **Conversion.** Rejected: it needs a rate, a date for the rate and a source
  for it, plus different rates for a year's flows and for a balance at a
  date, which is an accounting choice no metric's source fixes. It also needs
  a second priced input. Tiingo's own fundamentals convert "using a
  time-appropriate FX-rate", which names none of the three.
- **Keep the gap and show it.** Rejected: it leaves a number that looks right
  and is wrong. `price-provider.md` calls that "a wrong number of the same kind
  as an adjusted close".
- **One currency per filer, or per period.** Rejected above: it is wrong for a
  filer that switches currency, or it forces a choice normalize does not make.
- **The meta endpoint's `exchangeCode`, or the fundamentals'
  `reportingCurrency`.** Rejected:
  - the first costs a keyed request per company and a map from exchange to
    currency that no page publishes;
  - the second is the filer's currency, which the filings already state, and
    it is "an add-on subscription".
- **One diff for the contracts.** Weighed above. Rejected for the smaller
  pair.

## Consequences

**Easier:**
- A close can no longer stand beside figures in another currency, and the
  reason names the figure.
- Every stored result records which currency its close is in, and the file
  that stated it.
- Each figure carries its own currency, which a later rule on growth across
  a change of currency can read.

**Harder:**
- Two exclusive tasks under the owner's label, and four contract files.
- One more host, one more request per call, and a decompressor in fetch.
- A ticker the list omits loses every price figure.
- A hand-asserted figure other than zero blocks any price beside it.
- `METHOD_VERSION` 2.

**Expensive to reverse:** the shape names and what they carry, once results
are stored under v5.

## Enforcement

This applies anchors 3 and 5 and edits neither.
- **The bytes stay frozen.** The `contracts` gate holds every version.
- **The rule and the row choice hold.** Tasks 1 and 4 add their tests under
  `tests`.
- **Gap: the dependency.** `egress` cannot see inside the inflate crate.
  Only review checks that it opens no connection.
- **Gap: the list itself.** No real row is committed, so no test can check
  the list against the closes. If the list is wrong, as AYA's row may be, the
  tool is wrong with it.
- **Gap: growth across a change of currency.** Still wrong, and nothing
  checks it.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach: three contracts published at new
  versions, one reason added to a closed set, and several accepted sentences
  superseded in part. No anchor, gate, tier or protected-path list moves.
- **Checked:**
  - Every quotation of an accepted record, a contract or a source file, against
    its file. Tiingo's documentation pages were not read again.
  - The ticker list, counted apart from the proposer: its six columns, a
    currency on all 109,695 rows, the three tickers with two currencies, the
    920 map entries with no row and how they split, and the 225 of 6,554
    filers with one ticker.
  - Analyze's price reading. It is handed a period end and no figure, so the
    rule does need each price metric to name its concepts. The seventeen metric
    files in task 4 are the ones that call it on main.
  - Both cases of two things wrong at once, worked through.
- **Verdict and why:** Accepted. The first draft declared US dollars, believing
  the source stated no currency. The source does state one, in a file that
  draft had left unopened, so `price-provider.md`'s rule can be applied as it
  was written. The strongest rival is to assume US dollars for a ticker the
  list omits, which would keep about one filer in thirty priced and would
  nearly always be right. It loses because a blank says what is missing and a
  wrong currency does not. The comparison belongs in analyze, since a filer can
  change its reporting currency and only the pair shows which years agree.
- **What would have changed it:** a source that states the currency with each
  close; evidence that the list is often wrong; a measured loss from the
  omitted tickers far above one filer in thirty.
- **Read with one correction:** task 3 is given the README rows for the price
  records' "not compared" sentences. Those stop being true only when task 4
  lands, as the Touches line says, so their rows belong with task 4.
- **Flagged for the human:** a company missing from the list has no price
  figure, and why the 405 plain tickers are missing is not known; growth rates
  across a change of reporting currency stay wrong and are still shown; nobody
  opened Imperial Oil's own sentence. Tasks 2 and 3 touch `contracts/`, so each
  needs the owner's label.
