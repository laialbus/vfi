# A price's trading date and a split's date cross to analyze as RFC 3339 `full-date`, which `fetch-analyze` v2 states and the provider in fetch writes; a source date it cannot read as one day makes the answer `unreadable`

- **Status:** Accepted
- **Authority:** Structural
- **Proposed:** 2026-12-14, by `M5-84`
- **Decided:** 2026-12-14, by the decider
- **Touches:** two contracts, `fetch-analyze` and `analyze-store`, each at a
  new v2. Both v1 files stay frozen. Four accepted sentences are superseded:
  - `price-provider.md`: "So every answer also carries the split factors the
    source publishes inside the range the request covered, each with its date,
    as published." The factor still crosses as published. The date crosses in
    `full-date`.
  - `what-analyze-takes-and-returns.md`: "**The price crossing it read,** as
    `fetch-analyze` v1 publishes it, or `not_asked`." It is now as v2 does.
  - the same record, of `split_within`: "It names the split's date and factor
    as published, the figure's period end and the price's trading date." The
    date and factor are now named as the crossing carries them.
  - `share-basis-rule-dates.md`: "A trading date or a split's date can be
    outside the grammar, and nothing upstream checks it." The provider now
    checks it. The rule's own check stays.

## Context

Three texts cannot all hold:

- **The source.** Tiingo's `date` "reads `2030-01-02T00:00:00.000Z`"
  (`sessions/2026-12-14-lead.md`, whose example answer is invented).
- **The contract.** `contracts/fetch-analyze/v1.toml` gives `trading_date` as
  "the trading date the close is for, as the characters the source published",
  and a split's `date` as "the date the factor is published for, as the
  characters the source published". Its property "nothing is parsed" holds
  that "dates, closes and factors cross as characters: a date asked as the
  caller named it, everything else as the source published it".
- **The reader.** `Date::read` in `crates/analyze/src/date.rs` gives "The date
  the characters state in RFC 3339's `full-date`, or none where they are
  outside it".

Crossed verbatim, the date makes every metric that reaches the share-basis
rule's date clauses `declined` under `share_basis_date_not_a_date`, for every
filer, with every gate green. `share-basis-rule-dates.md` (Accepted) foresaw
it: "If the price source writes its dates outside the grammar, every
price-dependent metric is absent until a contract version carries them in it."

No provider is written and nothing is stored, so no crossing exists yet.

## Decision

**`fetch-analyze` v2 states the trading date and a split's date in RFC 3339's
`full-date`, `YYYY-MM-DD`, and the provider in fetch writes them so.**
`analyze-store` v2 is published in the same change, because it carries the
crossing by version. Analyze does not change.

### The bytes that move

Each v2 is its v1 whole, with its header comment brought up to date and the
changes below. Each `versions` file gains one line. No v1 byte or line moves,
as the contracts gate requires.

| `fetch-analyze` v2 | Becomes |
| :--- | :--- |
| `[[price.field]]` `trading_date` | "the trading date the close is for, in RFC 3339's full-date, YYYY-MM-DD, whatever spelling the source published it in" |
| `[[split.field]]` `date` | "the date the factor is published for, in RFC 3339's full-date, YYYY-MM-DD, whatever spelling the source published it in" |
| property "nothing is parsed" | named "no amount is parsed": "closes and factors cross as the characters the source published, and a date asked as the caller named it. A trading date and a split's date are the source's own, respelled in full-date where the source spells them otherwise" |
| `[elsewhere]`, one line added | `how_a_source_spells_a_date = "the price provider in fetch"` |

| `analyze-store` v2 | Becomes |
| :--- | :--- |
| `[[prices.shape]]` `asked` | "as fetch-analyze v2 publishes it" |
| `[[covered_range.field]]` `from` and `through` | "as the crossing carries it", for "as the characters the source published" |
| `[[basis_unproven.shape]]` `split_within` | "by its date and factor as the crossing carries them", for "as published" |

No field, shape or reason is added, dropped or renamed, so the Rust types keep
their shape. Only their comments and the two paths they are compared against
change.

**Why the two move together.** `analyze-store` v1 says the crossing is carried
"as fetch-analyze v1 publishes it", and in Rust its `Prices` holds the one
`fetch_analyze::Crossing`. Once that type states v2, a hand-over carries a v2
crossing, and v1's sentence is false of it. `what-analyze-takes-and-returns.md`
says the same of its other input: "A `canonical-concepts` v3 forces an
`analyze-store` v2, because the latter carries the former by version."

### Fetch converts

How a source spells a date is a fact about that source, and
`price-provider.md` puts one implementation per source in fetch. Fetch must
read the date anyway, to find the last trading day on or before each date
asked. Analyze is two steps from the source, and anchor 3 lets it know the
contract and nothing else about its neighbour. The caller that assembles the
crossing is handed the contract's types, so it is too late there.

### What Tiingo's provider accepts

**One form, the one the recorded answers showed:** a `full-date` that names a
real calendar day, followed by exactly `T00:00:00.000Z`. What crosses is the
`full-date`.

**Anything else is `unreadable`**, the reason v1 already has for "the answer
could not be read, with why". The `why` quotes the date as published. That
covers a time other than midnight, an offset other than `Z` (`+00:00` and
`-05:00` alike), no time part, other fractional digits, and a day the calendar
lacks.

- **Why not keep the first ten characters regardless.** `T05:00:00.000Z` and
  `T00:00:00.000-05:00` leave open whether the day meant is the source's, the
  market's or UTC's. A day wrong by one can put a split on the wrong side of a
  period end, and the result is a wrong number that looks right.
- **The whole answer is unreadable, not one row.** A row with no readable day
  may be the close sought, or a split. So every date asked and the split list
  are absences with that reason. A metric then shows `no_price` through
  `answered_absent`, and the crossing beside it holds the `why`.
- **No new reason.** `unreadable` says what happened, and a new one would
  change both closed sets for nothing.
- **Accepting another form later** is fetch's own change, made when a source
  is seen to publish it. The contract states only what crosses.

### What does not move

- **`METHOD_VERSION` stays 1.** `what-analyze-takes-and-returns.md`: "**It
  changes** when an outcome that a stored result could already hold would come
  out differently from the same history, prices and settings." Analyze's code
  is untouched, so the same crossing gives the same outcome.
- **`share_basis_date_not_a_date` stays**, with its tests and its place in
  each entry. It still covers a figure's period end, and it catches a crossing
  that breaks v2. The Rust field is still a string, so one can be built.
- **The date asked** still crosses as the caller named it. Analyze matches it
  to a period end "character for character", and nothing here touches that.

## Alternatives

- **Cross the ten characters under v1 as it stands.** The strongest rival. RFC
  3339 builds a `date-time` as a `full-date`, then a `T`, then a time, so the
  ten characters are the source's own, none added. The field is a trading
  *date*, and a time is no part of one. `tie-and-undated-cross-into-v2.md`
  settled a published line by a reading, with no byte moved. It needs no
  exclusive task and no human label, and the provider's code would be the same.
  Rejected for three reasons:
  - **It makes a frozen sentence false.** The source published twenty-four
    characters, and v1 says "everything else as the source published it".
    Choosing ten, and refusing when the rest is not midnight, is parsing.
  - **An accepted record rejected this move.** `fetch-normalize-v2.md`, on
    "Pad inside fetch under v1, with no version bump": "What crosses changing
    is a version, whether or not a type changed." Padding added characters and
    this drops them, but the reason given is the same: a surface that
    misdescribes what crosses, which no gate reads.
  - **It leaves the cause in place.** v1 promises analyze no form at all. A
    second source could cross its own spelling, conform to v1, and make every
    price-dependent metric absent again.
- **Analyze reads the date-time.** Its case is provenance: the source's
  characters reach storage untouched, all date reading stays in `date.rs`, and
  `fetch-analyze` v1 stands. Rejected:
  - Analyze would know one source's spelling, and a second source's would be a
    change to the method.
  - `Date::read` also reads the history's period dates. Widening it would
    accept a date-time there, and a second reader beside it breaks the rule
    `date.rs` states of itself, "The one reader of a date in the derivation".
  - `METHOD_VERSION` would move under the sentence quoted above: a crossing
    that gives `declined` today would give a figure.
  - It would wait behind the `crates/analyze/` chain, M5-71 to M5-83.
- **v2 carries both the source's characters and the `full-date`.** Keeps the
  provenance. Rejected: two fields for one day can disagree, and nothing
  downstream would read the first. `retrieved_from` already names the request.
- **A date type in `vfi-contracts` that only a `full-date` can build.** The
  compiler would then hold what v2 states. Rejected here: it puts a calendar
  in a crate that computes nothing, and analyze's tests that build a crossing
  with `2025-6-30` would not compile, so the change would reach into the
  analyze chain. It can be added later with no contract change.

## Consequences

**Easier:**

- The task that reads Tiingo's answer knows what to write and what to refuse.
- A second source has a stated form to meet.
- A source that changes its spelling gives an absence that quotes the date,
  not a `declined` in each metric.

**Harder:**

- One exclusive task, under human approval, stands before the reading task.
- One odd date makes a company's whole answer absent.
- The source's own characters are not stored. The `why` keeps them only where
  the date was refused.

**Expensive to reverse:** little now. Once crossings are stored under v2,
changing the form is a v3 of both contracts.

**The tasks, in order:**

1. **Publish both contracts at v2, in one diff.** Owns
   `contracts/fetch-analyze/`, `contracts/analyze-store/` and
   `crates/contracts/`. **Exclusive.** `contracts/` is a protected path, so it
   merges only under the `human-approved` label. In the crate only comments
   and the two `PATH` constants change. It depends on nothing. One diff,
   because between two the hand-over's type and its bytes would disagree.
2. **Read Tiingo's answer.** The reading task the queue already expects after
   M5-87, owning `crates/fetch/` and not exclusive. It depends on M5-87 and on
   task 1. Its tests are over invented answers: the invented
   `2030-01-02T00:00:00.000Z` crosses as `2030-01-02`, on a close and on a
   split, and each refused form above gives `unreadable` for every date asked
   and for the split list.
3. **One test across both stages**, in whichever task builds the crate that
   asks for prices and calls analyze. That crate is still undecided. An
   invented answer goes through the provider and analyze and gives a figure.

No task touches `crates/analyze/`. `docs/adr/README.md`'s table of partial
supersessions needs this record's rows, and that file is outside this task's
owns.

## Enforcement

This applies anchor 3 and edits no anchor.

- **The bytes stay frozen.** The `contracts` gate holds both versions of each.
- **The provider writes `full-date` and refuses the rest.** Task 2's tests
  hold it, under `tests`.
- **Gap: the two stages' grammars.** Nothing goes red if fetch's reading of
  `full-date` and analyze's part, until task 3 exists. Each stage's tests hold
  only its own side, and `allowed_edges` lets neither stage's tests name both.
  If they part, the outcome is an absence: `unreadable` where fetch is the
  stricter, `share_basis_date_not_a_date` where analyze is.
- **Gap: the source itself.** No test or gate would ever go red if Tiingo
  changed its spelling, because no gate asks it. It shows only at run time, as
  `unreadable`.
- **Gap: which day midnight names.** That the `full-date` is the trading day
  rests on the lead's reading of eight responses. Nothing in the repository can
  show it, since no real response is committed.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach: the meaning of two contract
  fields, published as new versions beside frozen ones. It edits no anchor,
  gate, schema or milestone scope, and adds no field and no reason. Flagged
  for later human review, as the tier requires. The task that publishes the
  bytes touches a protected path and merges only under the owner's label.
- **Checked:**
  - Every quotation against the file it names: all found as printed.
  - Both v1 files, for any other line that says "as published" or names the
    v1 crossing. The tables miss none.
  - The recorded answers, which the proposer could not see: all 25 rows carry
    the one form accepted here, and none falls on a weekend. The two splits
    and two dividends among them stand on the days the decider remembers for
    them; no source was opened to confirm those days.
  - Each alternative as argued.
- **Verdict and why:** accepted. The rival, crossing ten characters under v1,
  writes the same code and is cheaper today. It loses because v1 would then
  say something untrue of what crosses, and would still promise analyze no
  form, so the next source could cause the same silent absence. Fetch is the
  right place: how a source spells a day is a fact about the source.
- **Left open:** nothing goes red if the two stages' grammars part until one
  test runs through both, and that waits on the crate that calls analyze. The
  failure until then is an absence and never a wrong number.
- **What would have changed it:** a recorded row whose time was not midnight,
  or whose day was not a trading day. Either would have made the day itself a
  question, and this form could not be read off the source at all.
