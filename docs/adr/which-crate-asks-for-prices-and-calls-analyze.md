# A new crate beside the pipeline, `vfi-valuation`, takes a shortlist's histories, pairs each filer with a ticker EDGAR's map lists for it, the user's choice where it lists several, asks the price provider at the history's period ends, assembles the crossing and calls analyze, through three new edges onto fetch, analyze and the contracts crate

- **Status:** Accepted
- **Authority:** Constitutional
- **Proposed:** 2026-12-15, by `M5-91`
- **Decided:** 2026-12-15, by the owner (human), on the decider's deferral
- **Touches:** the dependency gate and the layout. Three lines enter
  `allowed_edges`, the first edges from a crate onto the stages. A third crate
  that is not a stage enters `docs/layout.md`. The record also settles a
  reading of anchor 2 for a case the anchor does not name, a crate that calls
  the stages, and edits no anchor. No contract, schema, setting or metric
  moves. No accepted sentence is superseded: the question
  `what-analyze-takes-and-returns.md` leaves open is answered, not reversed.
  It leaves open how results are written (M6) and how the shell reaches the
  engine (M7). Nothing here is implemented.

## Context

The analyze record (Accepted) leaves the caller open:

> Under `allowed_edges` only `vfi-normalize` may depend on `vfi-analyze`. A
> caller that holds settings and asks for prices is not normalize. Giving that
> caller a crate and its edges is a layout and gate decision of its own.

It also fixes the caller's work: "Whoever asks the provider assembles the
crossing from its own ask and the provider's answer." What the caller must ask
is fixed there too: "Asking every period end the history holds does that". And
it leaves the pairing to the caller: "**The pairing is the caller's claim.**"

`price-provider.md` (Accepted) rules out three places: "Neither store nor
normalize nor the funnel holds a provider, so none of them can reach one."
`how-a-price-date-reaches-analyze.md` (Accepted) leaves one test to this crate:
"An invented answer goes through the provider and analyze and gives a figure."

The gate as it stands (`scripts/gates.sh`) holds six edges:

```
vfi-fetch>vfi-normalize
vfi-normalize>vfi-analyze
vfi-analyze>vfi-store
vfi-fetch>vfi-contracts
vfi-normalize>vfi-contracts
vfi-analyze>vfi-contracts
```

The manifests use only the last three. No stage depends on another stage
today. `vfi-jobs` and `vfi-store` depend on nothing, and nothing calls analyze.
`vfi-store>vfi-contracts`, which the analyze record accepted, is not yet in the
list; it lands with the task that first uses it.

## Decision

A new crate, `vfi-valuation`, sits above the pipeline. You hand it a
shortlist of companies, already turned into histories, and your settings. It
looks each company's ticker up on the SEC's own list, asks Tiingo for the
closes on the dates each history needs, and hands each history and its prices
to analyze. Where the SEC lists several tickers for one company, such as a
common stock beside its preferreds, the tool shows you the list and prices the
one you choose. It never guesses. For the tool, this is the piece that turns
"value this shortlist" into results with their price metrics. No stage
changes, and because it widens the dependency gate, a human decides it.

### The crate and its edges

- **Name.** Directory `crates/valuation/`, package `vfi-valuation`, import path
  `vfi_valuation`, following `docs/layout.md`'s pattern for a crate that is not
  a stage.
- **Edges**, as `allowed_edges` would hold them:

  ```
  vfi-valuation>vfi-fetch
  vfi-valuation>vfi-analyze
  vfi-valuation>vfi-contracts
  ```

  `vfi-fetch` gives the provider, the ask, the spent journal, the key's type
  and EDGAR's ticker map. `vfi-analyze` gives `analyze` and `Settings`.
  `vfi-contracts` gives `History`, which it reads, `Crossing`, which it
  assembles, and `HandOver`, which it returns. Rust names a type only through a
  crate it depends on directly, so the third edge is needed even though fetch
  and analyze both reach the contracts crate.
- **No other edge.** It takes no edge to `vfi-normalize`, since it is handed
  histories (see "Where a history comes from"). It takes none to `vfi-store`,
  since writing is M6's, and none to `vfi-jobs`, since its caller runs it as a
  job. No crate depends on it.
- **Of today's six, three are used by nothing,** before or after this record:
  `vfi-fetch>vfi-normalize`, `vfi-normalize>vfi-analyze` and
  `vfi-analyze>vfi-store`. This record keeps them. Taking them out would change
  how anchor 2's enforcement clause reads ("The dependency graph encodes the
  direction"), which is not this record's to do. The analyze record already
  asks whether to keep `vfi-analyze>vfi-store`. Under this record it stays
  unused, for the reason that record gives (a write would put store's database
  in analyze's tree).

### One call

The entry point is one function, called once per shortlist. It is handed all
of the following on every call, and keeps none of it:

- **The histories**, one per filer, as `canonical-concepts` v2 publishes them
  (`vfi_contracts::canonical_concepts::History`). Each carries its filer's CIK.
- **The settings**, analyze's `Settings`, built by the caller from the preset
  or from the user's choices.
- **Either no price request, or one.** A price request holds:
  - **The valuation date**, as `YYYY-MM-DD`, named by the caller. The crate
    never reads a clock for it. A date that does not read is the caller's
    error, refused before anything is sent.
  - **The key**, `Option<ApiKey>`, which the shell holds and hands in.
  - **The spent record's path.** The crate opens the journal there for this
    call and drops it at return.
  - **The EDGAR declaration**, which the request for EDGAR's ticker map must
    carry.
  - **The chosen tickers**, which may be none. For any CIK, this is the
    ticker the user chose to price it at. The shell keeps the choices between
    sessions, and the crate keeps none.
  - **The two transports**, EDGAR's and Tiingo's, and the clocks the pace and
    the spent record read. These are `Https` and the system clocks in use, and
    recording transports and driven clocks in tests.
- **A stop check**, a plain function it calls between filers, so a job can
  stop a run of hours part way. This needs no edge to `vfi-jobs`.

**It keeps nothing.** It has no `static`, cache or thread-local. Within one
call it reads EDGAR's map once, opens the journal once, and builds one
provider and one pace, seeded from the record as
`price-allowance-between-sessions.md` says. All of that is dropped at return.
The next call starts again from what it is handed. One writer per spent
record stays the caller's to hold, as that record says.

**Per filer, in the order handed:**

1. **Pair.** The CIK is the history's own. The ticker is one that EDGAR's
   map (`company_tickers.json`, read through fetch's `seed_set`) lists for
   that CIK, and that names no other filer:
   - **A ticker was chosen for the CIK.** It is asked if the map lists it for
     that CIK. Otherwise, no price is asked.
   - **None was chosen, and the map lists exactly one.** That one is asked.
   - **None was chosen, and the map lists several.** No price is asked, and
     the reason names them all, so the shell can offer them.
2. **Collect the dates.** The valuation date, and every period end the
   history holds: an instant's date or a duration's end. Ends after the
   valuation date are left out, because the provider's ask refuses them as
   earlier dates. Ends that do not read as a date are also left out. Analyze
   then answers both with `date_not_asked`, and never with a number. The crate
   reads dates with fetch's own `price::Date` reader, and with no second one.
3. **Ask** the provider once, with the ticker and those dates, handing it the
   spent record and the wall clock.
4. **Assemble** the crossing: the history's CIK, the ticker asked, the answer
   at the valuation date, the answers at the earlier dates and the split list,
   each exactly as the provider answered it.
5. **Call** `analyze(history, Some(crossing), settings)`.

**A filer no price is asked for.** This covers a call with no price request,
such as screening, and also a filer whose pairing fails. The crate calls
`analyze(history, None, settings)`. Every price-dependent metric is then
`Absent` with `no_price`, through `not_asked`. Nothing is sent and nothing is
spent. A call with no price request reads no map and opens no journal.

**A record that cannot be opened** (`Unkept::Unread`) means no price is asked
for any filer in the call, and the reason is returned. The crate never
substitutes an empty record. `price-allowance-between-sessions.md` makes that
choice the shell's, so the shell makes it by calling again with a new path,
written out at its own call site.

**A map that cannot be read** (`Unretrieved`) likewise means no price is asked
in the call, and the reason is returned.

### What its caller gets back

- **Per filer, in the order handed:** analyze's `HandOver`, unchanged. Where a
  price request was made but no price was asked for this filer, one closed
  reason sits beside it. The reasons are:
  - `no_ticker`: the map lists none for the CIK.
  - `several_tickers`: no ticker was chosen, the map lists more than one, and
    the reason names them in the map's order.
  - `ticker_not_listed`: the chosen ticker is not one the map lists for the
    CIK. The reason names the choice and the ones the map does list.
  - `ticker_shared`: the ticker also names another filer.
  - `map_unretrieved`: fetch's `Unretrieved`.
  - `record_unread`: fetch's `Unkept::Unread`, with its path and byte.
  - `unaskable`: fetch's `Unaskable`.

  `not_asked` in the hand-over carries no reason, so this one is the only
  place the user can learn why. Whether store keeps it is M6's.
- **Where a chosen ticker was asked and the map lists others for the CIK:**
  a note, `chosen_among`, naming the others. It is not a reason for an
  absence, since a price was asked. It is what lets the shell say beside every
  figure that it was priced at one of several securities.
- **Filers the stop check cut off** come back as not reached, with no
  hand-over.
- **For the call:** the journal's unwritten entries (`Journal::unwritten`).
  The crate is the record's holder, and `price-allowance-between-sessions.md`
  leaves the failure "for its holder to read".
- **Analyze's one error, `AnotherFiler`,** cannot arise, because the crossing's
  CIK is copied from the history it is handed with. If it did arise, it would
  be a defect, so the call stops with it rather than hiding it.

### What pairs the CIK with the ticker

EDGAR's map, read in the same call. Where the map lists several tickers for a
filer, the user's choice among them decides. This is the official pairing the
engine already reads, from the same document the funnel's seed step reads. A
ticker the map does not list for the filer on that day is never asked,
whoever named it. So a typo or a reassigned ticker is refused rather than
priced. The claim analyze records becomes "EDGAR listed this ticker for this
filer on the day the call ran". Where the user chose, it adds "and the user
chose it among those listed".

**How often a filer has several.** The repository holds a recording of
EDGAR's own map,
`fixtures/fetch/a-ticker-resolves-to-its-history/www.sec.gov/files/company_tickers.json`,
committed on 2026-08-11. The counts below are read from it, with lists given
in the map's own row order.
- **The counts.** The map holds 10,387 rows for 7,997 filers. Of those, 1,443
  filers, 18.0%, have more than one ticker. Of the first 500 filers in the
  map's order, 147 do. No ticker names two filers, and no row has the key
  zero.
- **Who has several.** Many are one common stock beside listed preferreds or
  notes, and many of those are large dividend payers, which is who this tool
  is for. SO lists SO, SOJC, SOJD, SOJF, SOJE and SOMN. T lists T, TBB, T-PC
  and T-PA. DUK lists DUK, DUKB and DUK-PA. SPG lists SPG and SPG-PJ. JPM
  lists nine tickers and BAC seventeen. WFC, USB, NEE, MET, ALL, PRU and PSA
  are the same.
- **Real classes.** Some are share classes in fact. Berkshire Hathaway's CIK
  lists BRK-B and BRK-A. Alphabet's lists GOOGL, GOOG, GOOGM and GOOGN.

**Why the engine does not choose.** Nothing in the map says which ticker is
the common stock. SOJC, TBB and DUKB carry no suffix that marks them as notes,
and no source read for this record states that the map's order puts the
common stock first. In the recording it happens to come first in every
example above, but nothing published promises that, so a rule built on it
would rest on nothing. Any rule that picked one would be a guess, and in
exactly the case it gets wrong it would price a filer at a preferred. So with no
choice, a filer with several tickers gets `several_tickers` naming them all,
and the shell can offer them.

**What a choice can still get wrong.** Both cases below give a wrong figure,
not an absence, and no check can tell them apart from a right one.
- **A filer with real classes.** The chosen class's close meets an all-class
  `shares_outstanding`. The same happens with a per-share figure the filing
  states for one class, beside another class's close, for example BRK-A
  against BRK-B. This is the gap
  `market-capitalisation-and-the-equity-multiples.md` already accepts under
  "The class of a share", and the kind of error is the same. Its reach is
  wider, though. Under a rule of exactly one ticker, a filer EDGAR lists
  under several classes would have been declined. Under this record, it is
  priced once the user chooses. That gap closes only once the class a count
  or a per-share figure is stated for crosses with it, which no record yet
  carries.
- **A preferred chosen by mistake.** JPM-PC's close set beside JPM's
  earnings per share gives a P/E, a yield and a market capitalisation that
  are all wrong, and all look like numbers. GOALS.md's M5 criterion says a
  metric with no price "never shows a wrong number". This case is a price
  that is present but of the wrong security, which that sentence does not
  reach. It does, however, run against its intent.

  **What makes it visible.** The ticker is a premise of the result, the way
  anchor 5 asks: "Each result records the premises it used". The crossing
  already records the ticker asked, and the crossing goes to store with the
  results, so every figure can say which security it was priced at. Where
  the user chose among several tickers, `chosen_among` names the others, so
  the shell can show that a choice was made and which ones were passed over.
  This is something a user can see, and not a check. Showing it is M7's.

**Why a ticker that names two filers is not asked.** The map would then be
saying two things, which `Directory::fetch` already refuses to answer. The
recording holds none.

### Where a history comes from

The crate is handed histories and does not make them. A history is normalize's
output from the facts the funnel retrieved, and
`fetch-normalize-contract.md` makes that retrieval a funnel step that "leaves
a verdict per filer on the ledger exactly as they do". Producing histories is
the corpus pass, and keeping them is store's. Both belong with M6's "how
results are written", and neither is decided here. Until then, only tests hand
this crate a history.

### Anchor 2

Anchor 2 says "Data flows one way" and "A later stage never calls an earlier
one." This record proposes that a crate which calls the stages, and which no
stage depends on, keeps both. It needs no anchor to change. That is a reading
of the anchor, though, and it is why the decision is not the decider's (see
the tier below).

- **"A later stage never calls an earlier one" holds as written.** No stage
  calls any other stage. `vfi-valuation` is not a stage, and it is not in the
  order fetch → normalize → analyze → store. It calls fetch, then analyze. No
  stage gains an edge.
- **"Data flows one way" holds for every piece of data.** Each item moves
  forward only:
  - the facts move from fetch to normalize;
  - the history moves from normalize to analyze;
  - the prices move from fetch to analyze;
  - the results move from analyze to the caller.

  One thing does go round. The dates asked are read off normalize's output and
  handed to fetch, and they come back in the crossing as "the date asked". That
  value is a question put to the price source. It is not data a stage
  transforms: the close for a date is the same fact whoever asks for it. Fetch
  receives its own `Ask` type, the same one any caller hands it, and learns
  nothing about normalize. This is the order the accepted records already
  require: `price-provider.md` prices "each past fiscal period end the history
  holds", and the analyze record says to ask "every period end the history
  holds".
- **The strict reading.** Under the strict reading, no value a later stage
  produced may reach an earlier stage's input at all. Under it, those two
  accepted records already break the anchor, and this crate cannot repair
  them. The only design that keeps the strict reading is the last alternative
  below, and it breaks an accepted record of its own. If the owner holds the
  strict reading, anchor 2 would have to change before any price reaches
  analyze. This record stops there and proposes no change.

**What the gate turns red if the anchor were not kept:**

- **A stage depending on `vfi-valuation`.** For example, normalize might use
  it to get prices for itself. `deps` refuses the edge, since no line allows
  it. If the stage is fetch or analyze, the edge also closes a cycle, and
  `build` fails first.
- **A stage reaching back for this work itself.** `normalize>fetch`,
  `analyze>fetch` and `store>fetch` are each refused by `deps`.
  `analyze>fetch` also turns `purity` red, because fetch links `native-tls`.
- **Analyze linking the crate.** That is a cycle, and `purity` would also see
  fetch in analyze's tree.

The gate cannot see the order the crate calls things in, and it cannot see
computation creeping into the crate. Both are listed under Enforcement.

### The tier: Constitutional

Three accepted records do not read alike:

- `filer-decision-ledger.md`: "widening a gate is Constitutional, so it is a
  human's decision and not the decider's". It said this of edges onto a shared
  crate.
- `price-allowance-between-sessions.md`, of `vfi-fetch>vfi-store`: "Adding it
  means widening `allowed_edges`, which is Constitutional."
- `what-analyze-takes-and-returns.md` added `vfi-analyze>vfi-contracts` and
  `vfi-store>vfi-contracts` as Structural. Its review called them "two edges
  onto the leaf crate, which is the tier's own example of a new interface".

The first and third disagree outright: both concern edges onto a crate both
sides share. The only reading that reconciles them is the analyze record's own
reason: "`vfi-contracts` depends on nothing, so no edge onto it can close a
cycle or order two stages." That reason is what made its edges Structural, and
it does not reach these. These edges point onto three stages, and they put a
crate above the order anchor 2 fixes. The gate's own comment says "Adding an
edge here changes the shape anchor 2 fixes". Under any of the three readings,
then, these edges are a widening of a gate. The template lists "weakening or
removing a gate" as Constitutional. A list of edges the gate accepts is
weakened when it accepts more. On top of that, the record settles how anchor 2
reads for a case it does not name, and ANCHORS.md says an agent may not
"reinterpret" it. So the honest reading is Constitutional: the decider marks
it Deferred, needs a human.

### The implementing task

One task, in one diff. Between a manifest naming the stages and the
`allowed_edges` lines that admit them, `deps` is red.

1. **Build `vfi-valuation` and admit its edges.**
   - **Owns:** `crates/valuation/`, `Cargo.toml`, `Cargo.lock`,
     `docs/layout.md`, `scripts/gates.sh`, `crates/fetch/src/price/date.rs`.
   - **Exclusive:** yes. It touches the gates and the root manifest.
   - **Protected:** `scripts/gates.sh` is on `.claude/hooks/protected-paths.txt`.
     It is a grantable path (`protect-paths-owns-grant.md`), so the planner
     lists it under `owns` and the pull request merges only under the owner's
     `human-approved` label. `Cargo.toml`, `Cargo.lock`, `docs/layout.md` and
     `crates/` are not protected.
   - **Order:** after this record is accepted by a human, and after M5-90.
     M5-90 makes `PriceProvider` answer in the contract's types and owns
     `crates/fetch/`; M5-90 itself waits on M5-88.
   - **What it does:**
     - Adds the member to the root manifest.
     - Adds the three edge lines to `allowed_edges`, and updates the comment
       above the list. That comment's "The last two are not the pipeline's" is
       already stale, and it will now have a crate above the stages to
       describe.
     - Amends `docs/layout.md`'s paragraph on crates that are not stages,
       whose "There are two today, and neither adds an edge to the order anchor
       2 fixes" would otherwise be false.
     - Makes fetch's `price::Date` reader public, if M5-90 has not, and
       changes nothing else in fetch.
   - **Tests, in `crates/valuation/tests/`, all over invented answers through
     answering transports:**
     - **The test `how-a-price-date-reaches-analyze.md` leaves here.** An
       invented EDGAR map lists one ticker for the filer. An invented Tiingo
       answer, dated `2030-01-02T00:00:00.000Z`, goes through the provider and
       analyze and gives a figure for `price_to_earnings_per_share`.
     - **No price request.** Nothing is sent, no journal is opened, and every
       price metric is `not_asked`.
     - **Each pairing failure.** Each of these sends nothing to Tiingo and
       returns its reason:
       - no ticker;
       - several tickers with no choice, where the reason lists them all in
         the map's order;
       - a chosen ticker the map lists for another CIK, or for none, which
         gives `ticker_not_listed`;
       - a shared ticker.
     - **A choice among several.** An invented map lists JPM and JPM-PC for
       one CIK. Choosing JPM-PC asks Tiingo for JPM-PC. The crossing records
       JPM-PC, and `chosen_among` names JPM. Choosing JPM is the same with the
       two swapped. This shows the engine takes the choice as given and
       prefers neither.
     - **An unreadable record.** No price is asked for any filer, and the
       path is named.
     - **Ends after the valuation date.** They are not asked, and come back as
       `date_not_asked`.
     - **The stop check.** Filers it cuts off come back as not reached.

### Left open

- **How results are written,** and whether this crate hands store the
  hand-over: M6's. So is where histories come from.
- **How the shell reaches the engine,** and so who calls this crate and how
  the key's string becomes an `ApiKey`: M7's.
- **The shape of the per-filer reason and the `chosen_among` note** as the
  shell shows them, and where the user's ticker choices are kept between
  sessions: M7's.

## Alternatives

- **The shell calls each stage itself.**
  - *The case:* no new crate and no new edge. The shell already holds the key
    and the user's settings, and it is the only thing above the stages today.
  - *Why not:* anchor 1 says the shell "has no dependency path to filings or
    computation code", and this alternative is that path to fetch, normalize
    and analyze at once. The shell would carry Rust contract types from one
    stage into the next, attach the CIK, and choose the dates from the
    history. That is the plumbing of the derivation, living in the one place
    the anchor keeps it out of. It would also wait on M7, and the test above
    would become a Python test across an undecided binding.
- **Fetch takes the work.**
  - *The case:* this is the strongest of the existing stages.
    `price-provider.md` rejected a separate price crate because "Retrieving
    from an outside source is what the fetch stage is". Fetch already holds
    the provider, the key, the pace, the spent record and EDGAR's map. It
    would need one edge, `vfi-fetch>vfi-analyze`, which points forward.
  - *Why not:* fetch would be handed normalize's output and then run
    analyze. That is a later stage's output going into an earlier stage, which
    is the one reading of "data flows one way" nobody disputes breaking. Fetch
    would also know analyze's own `Settings` and entry point. Anchor 3 lets a
    stage know the contract on each side of it "and nothing else about its
    neighbors". And the gate's comment says a forward edge that skips a stage
    "is left out on purpose".
- **Normalize, analyze or store takes the work.**
  - *The case:* normalize already has the one edge onto analyze. Store is
    where the results end up.
  - *Why not:* `price-provider.md` bars normalize and store from holding a
    provider. Each would also need an edge back to fetch, which `deps` refuses.
    Analyze cannot link fetch at all under `purity`.
- **`vfi-jobs` takes the work.**
  - *The case:* `price-provider.md` already says "Each such valuation runs as
    a job (`vfi-jobs`)". Jobs is beside the pipeline already, so no new member
    and no layout change would be needed.
  - *Why not:* jobs is a generic thread seam that depends on nothing. Giving
    it the stages makes every future job link the whole pipeline. The crate
    stays a plain function, and its caller runs it as a job.
- **The crate is handed CIKs and makes the histories itself.**
  - *The case:* this is the full composition root `filer-decision-ledger.md`
    calls "the right answer on the day the engine has a composition root". Its
    input would be nothing but CIKs, and it would need one more edge,
    `vfi-valuation>vfi-normalize`.
  - *Why not:* the facts are a funnel step that leaves a ledger verdict per
    filer (`fetch-normalize-contract.md`). So the crate would either retrieve
    outside the funnel, or run the funnel. That is the corpus pass, and it is
    M6's. It would also be an edge M5 has no use for.
- **Ask the dates read off fetch's own output**, every period end in the
  filer's facts, before normalize runs.
  - *The case:* this keeps even the strict reading of anchor 2, because no
    value normalize produced would reach fetch.
  - *Why not:* the crate would read the `fetch-normalize` surface, which "serves
    exactly one edge and nothing else reads it" (`fetch-normalize-contract.md`).
    It would need the facts, and so the previous alternative. Every stored
    crossing would also carry every odd date a filer ever tagged.
- **The caller hands the ticker, unchecked.**
  - *The case:* this is the analyze record's "caller's claim" read literally.
    It needs no EDGAR request or declaration.
  - *Why not:* the claim would rest on whatever the shell was told, which
    could be a typo or a ticker since reassigned. Under this record the
    caller may still choose, but only among the tickers EDGAR lists for that
    filer on the day.
- **Decline every filer with several tickers.** This was this record's first
  draft.
  - *The case:* it never prices the wrong security. Every multi-ticker filer
    is an absence with a reason, which GOALS.md's M5 criterion prefers to a
    wrong number. It needs no choice, so the shell has nothing to keep.
  - *Why not:* in the recording counted above, it takes price metrics away
    from 1,443 of 7,997 filers, 18.0%. Among them are JPM, BAC, WFC, T, SO, DUK,
    NEE and PSA, the dividend payers this tool exists for. For almost all of
    them, the user knows which ticker is the common stock, and the record
    makes that knowledge, and nothing else, decide. The wrong figure it would
    avoid comes only from a choice the user made and can see.
- **The engine picks the common stock itself:** the ticker without a suffix,
  or the first row the map gives for the CIK.
  - *The case:* it needs no choice and prices most filers with no effort from
    the user.
  - *Why not:* SOJC, TBB and DUKB carry no suffix, and no source read for this
    record states an order. A rule that picks one guesses, and in the cases
    it misses it prices a preferred without anyone having chosen it.
- **The ticker the ledger recorded at the seed step.**
  - *The case:* the funnel already saw it under that ticker.
  - *Why not:* that makes this crate a second consumer of the ledger, which
    `filer-decision-ledger.md` says is "an ADR of its own". The recording is
    also as old as the last sweep.

## Consequences

**Easier:**

- Every accepted price record has its caller. The one test that runs both
  stages' date grammars together, which `how-a-price-date-reaches-analyze.md`
  lists as a gap, can be written.
- The pairing rests on EDGAR's map at the time of asking. A typed ticker the
  map does not list for the filer is refused.
- A filer with a common stock beside preferreds or notes, 18.0% of filers in
  the recording counted, is priced once the user names which ticker to use.
- Fetch, normalize, analyze and store each stay as they are. The only change
  to fetch is a reader made public.

**Harder:**

- **A filer EDGAR lists under several tickers** gets no price metrics until
  the user chooses. In the recording counted, that is 1,443 of 7,997 filers,
  including JPM, BAC, T, SO and DUK. Keeping the choices between sessions
  falls to the shell, which M7 builds.
- **A choice can be wrong.** A preferred chosen by mistake, or one class of a
  filer with real classes, gives wrong figures that look right. The crossing
  records the ticker and `chosen_among` records that a choice was made, but
  no check catches either case. For real classes, this widens the reach of
  the class-of-a-share gap that the market capitalisation record accepts.
- **A ticker Tiingo spells differently from EDGAR** gets no price metrics. It
  shows as the source's refusal, an absence carrying a status.
- Every call that asks a price makes one EDGAR request for the map, beside
  one Tiingo request per filer.
- The engine has a crate that knows several stages. Anything added to it is
  added to the one place where the stages meet.

**Expensive to reverse:** little while nothing calls it. Once M6 and M7 call
it, moving the composition elsewhere moves their callers too.

## Enforcement

This applies anchor 2 and the per-user-state and secrets invariants, and
settles a reading of anchor 2. It edits no anchor.

- **No stage depends on the crate, and no stage reaches back.** `deps` holds
  this through the three lines and no others, and `build` catches the cycles.
  Nothing new needs proving: `violate_deps` already shows a stage reaching an
  earlier one is caught.
- **Analyze stays pure.** `purity` holds it, unchanged. Analyze gains no edge,
  and the crate does not enter its tree.
- **The key is read from nowhere.** `secrets` reads every workspace member
  from its first commit, so it reads this crate with no change. A file that
  names `ApiKey` becomes one of the key's places, where `std::path` and
  `std::fs` are refused. So the journal's path is handled in a file that does
  not name the key.
- **No connection is opened here.** `egress` reads the whole workspace. The
  crate is handed transports and opens nothing.
- **Gap: the order of calls.** Nothing checks that the crate asks prices after
  it is handed the history and calls analyze last. Types hold most of it,
  since analyze needs a `Crossing` and only the provider's answers fill one.
  The rest is review.
- **Gap: computation in the crate.** `literals` and `ambient` read only
  `crates/analyze/`. Nothing mechanical stops the crate from doing arithmetic.
  Its only data work is copying the CIK, collecting dates and comparing them
  through fetch's reader, and finding a ticker among the map's rows for a
  CIK. Review holds it.
- **Gap: the security chosen.** Nothing checks that a chosen ticker is the
  common stock. That is a fact neither EDGAR's map nor the price answer
  carries. A preferred chosen by mistake gives wrong figures. What stands in
  for a check is that the ticker is recorded with every result, and
  `chosen_among` records that it was one of several.
- **Gap: the class of a share, wider.** A filer with real classes is now
  priced at the class the user chose, beside a count or a per-share figure
  whose class nothing names. This is the gap
  `market-capitalisation-and-the-equity-multiples.md` accepts, reaching more
  filers than a rule of exactly one ticker would have let it.
- **Gap: no per-user state.** As with analyze, nothing reads the crate for a
  `static` or `thread_local!`.
- **Gap: the ticker across time.** EDGAR's map is the day's. A ticker
  reassigned inside the covered range, or after a past valuation date, is not
  seen. This narrows the analyze record's open gap, and does not close it.

## Decision review

By the decider, not the proposer.

- **Authority:** Constitutional, so not the decider's. `allowed_edges` is the
  gate that holds anchor 2, and three lines more let it accept more. The record
  also settles how the anchor reads for a crate that calls the stages, which
  the anchor does not name. The owner's delegation of technical decisions does
  not reach this tier.
- **Checked:** the six edges in the gate and the three that no manifest uses;
  every quotation; the counts of tickers, again, from the recorded map; the
  alternatives as argued. The first version asked no price for a filer with
  several tickers, 1,443 of 7,997 in that map. It was sent back, and now the
  user chooses among the tickers EDGAR lists.
- **Verdict and why:** Deferred, with a recommendation to accept. Something has
  to ask for prices and call analyze. Each place that exists today breaks an
  accepted record or an anchor by doing it, and a crate that no stage depends on
  does not. No stage gains an edge, so a stage reaching backward is still
  refused. The one value that goes round, the dates asked, is a question put to
  the price source, and two accepted records already require it.
- **What would have changed it:** a stage that had to depend on the new crate;
  an existing crate that could do the work with no edge the gate refuses; a
  reading of anchor 2 by its owner under which no date taken from a history may
  reach fetch.
- **For the human:** accepting means agreeing that a crate above the stages may
  call them, and that the gate may list its three edges. The task that builds it
  then changes `scripts/gates.sh` and needs the `human-approved` label.
- **The owner's decision:** Accepted on 2026-12-15, as proposed: the crate above
  the stages, its three edges in the gate, and the user's choice among the
  tickers EDGAR lists. The owner was told that a preferred chosen by mistake
  gives wrong figures that look right, and that the ticker used should always
  show beside them. The pull request that builds it still needs the
  `human-approved` label.
