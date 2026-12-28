# The plain words of a figure, a setting and a reason are kept in analyze, beside the thing each describes, and reach a view only through the catalogue analyze gives; a sentence holds no number of its own, and the shell types none of them

- **Status:** Accepted
- **Authority:** Structural, with each reading of `ANCHORS.md` the owner's
  (see "The tier, part by part")
- **Proposed:** 2026-12-28, by `M7-20`
- **Decided:** 2026-12-28, by the owner for the readings of `ANCHORS.md` and
  the choices put to the owner, and by the decider for the rest
- **Touches:** a new interface, the catalogue analyze gives of its metrics,
  settings and reasons, which `what-analyze-takes-and-returns.md` foresees as
  "a catalogue the engine generates from this one definition"; and the shape
  of a metric's catalogue entry, which `common-shareholder-forms.md` puts
  behind "a record of its own". Four readings of `ANCHORS.md`, of anchors 1, 5
  and 6, each put to the owner. No anchor's words, contract, schema, gate,
  layout row, setting, constant, figure or version moves. Nothing is
  implemented, and no word is added to any entry.

  **Met, and ended by their own words.** No sentence of an accepted record is
  superseded. Each of these left a question to M7, and this record answers it:
  - `dividend-quality-heuristics.md`: "Where the catalogue or the shell will
    carry these words is M7's. Until a record gives them a home, this section
    is their one source." And: "Where that text is written, once, with the
    page cited, is M7's."
  - `how-old-a-close-may-be.md`: "Where the shell carries these words is
    M7's." And, of the limit: "If it does, the number comes from the one
    definition, never a copy. M7's."
  - `graham-simple-criteria.md`: "Where the engine carries these words for the
    shell is not decided here, and no catalogue field is added."
  - `what-a-reader-is-told-where-a-filers-own-tags-disagree.md`: "**The words
    are M7's to set.**"
  - `how-the-shell-reaches-the-engine.md`, of its task 4: "Where the plain
    words live is settled first, by the record on the views or one of its
    own."

  A reader of the first three should be able to find this record. Their rows
  in `docs/adr/README.md` are placed by the first implementing task, since
  M7-18 owns that file now.

  **Checked and left standing:** every `meaning` an accepted record states for
  an entry; the five things `what-analyze-takes-and-returns.md` lists for a
  setting; the two tests `gui-toolkit.md` names under Enforcement; and
  `contracts/analyze-store/v5.toml`, whose `[elsewhere]` already puts a
  figure's unit and each `declined` condition in "the metric's catalogue
  entry".

## Context

**What asks for it.**

- `GOALS.md`, M7: "Every figure can explain itself in plain words: what it
  measures, how to read a high and a low value, where it misleads, and the
  source it comes from", and "Absent data is shown as absence, with the
  reason."
- `dividend-quality-heuristics.md` and `how-old-a-close-may-be.md`, as quoted
  above.
- `what-analyze-takes-and-returns.md`: "The shell shows each setting's name,
  meaning, domain, preset and reason. It reads them from a catalogue the
  engine generates from this one definition, and never from a copy in
  Python", and "Metric names are the method's, defined beside each metric in
  analyze and exposed to the shell through the same generated catalogue as the
  settings."
- `gui-toolkit.md` (ADR-001), under Enforcement: "A test walks every metric's
  name and holds that the four parts and the source are there", and "A test
  walks every reason the engine can give, and holds that each cell shows words
  and never a zero or a blank."

None of these is reopened.

**Fixed, and not reopened.** From `ANCHORS.md`: "One source of truth per
value", and "Where two representations must exist, one is generated from the
other, and CI fails if the generated copy drifts from its source." Anchor 1,
anchor 4, anchor 5 and anchor 6, as quoted where each is read below. From
`docs/adr/README.md`: "An accepted record is never edited." From
`sources-a-task-can-read.md`: "Learning the subject through the tool is one of
the project's purposes".

**The neighbours, as main holds them at `c10e680`,** where this task was
claimed.

| Record or task | Status then | What this record takes from it |
| :--- | :--- | :--- |
| `gui-toolkit.md` (ADR-001) | Accepted | The two tests, and "the look, and whether the words are plain: the owner" |
| `how-the-shell-reaches-the-engine.md` | Accepted, with the owner's five answers | That the shell asks one module for finished text, and that the line needs no versioned contract (answer 3). The task file read it as Proposed, at `cd0140a` |
| `how-a-figure-is-written-shorter-for-a-reader.md` (M7-19) | Not on main. Its branch is claimed | Nothing. See "Where this meets the shorter form" |
| M7-14, the shell's first files and gates | Merged, #608 | `shell/` exists, with four gates over it |
| M7-18, the tags record's task 2 | Queued, not merged. It owns `crates/analyze/` whole | The order of the tasks below |

### What exists on main

Everything here was read at `c10e680`. A place is given by file and heading
so that it can be opened and checked.

**There are 57 metrics, not 62.** `DERIVATIONS` in
`crates/analyze/src/metrics/mod.rs` lists 57, on lines 93 to 149, and
`metric_names` gave 57 names when run (see "What was read and run").
`figures-in-two-currencies-without-a-price.md` has "38 of the 57 metrics".
Sixty-two files under `crates/analyze/src/metrics/` hold an entry: the 57, and
five stand-ins that a test module builds for itself, in `ebitda.rs`,
`enterprise_value.rs`, `free_cash_flow.rs`, `market_capitalisation.rs` and
`reading.rs`. The planner's 62 counted those. By unit the 57 are
`FractionOfOne` 26, `Multiple` 13, `Signals` 10, `CurrencyPerShare` 4, `Years`
3 and `DiscriminantScore` 1.

**`Entry` holds six things and no more:** `name`, `meaning`, `unit`,
`stated_at`, `inputs` and `conditions`. It is private and read by tests alone:
"the catalogue that reads the rest is not built yet". `metric_names` in
`crates/analyze/src/lib.rs` is public and gives the names alone. A test,
`every_entry_lists_an_input_and_a_meaning`, holds that no `meaning` is empty.

**Fourteen records have a section headed for plain words,** as the planner
counted: one "Plain words for each figure" and thirteen "In plain words". Six
of the fourteen say something of a metric, and each has a letter below. The
other eight speak of a rule, a reason or the tool.

| Letter | Record, and its heading |
| :--- | :--- |
| D | `dividend-quality-heuristics.md`, "Plain words for each figure" |
| G | `graham-simple-criteria.md`, "In plain words" |
| C | `which-criteria-the-default-composite-weighs.md`, "In plain words" |
| R | `returns-over-a-negative-capital-and-retention-at-a-loss.md`, "In plain words" |
| K | `how-a-ranking-scores-and-orders-companies.md`, "In plain words" |
| T | `figures-in-two-currencies-without-a-price.md`, "In plain words" |

**The metrics.** The numbers are the metrics' places in `DERIVATIONS`. In the
table:

- **m** is the entry's `meaning`, in the metric's own file,
  `crates/analyze/src/metrics/<name>.rs`.
- **c** is the citation on a constant, in a file of
  `crates/analyze/src/constants/`.
- **f** is a source named in the comment at the head of the metric's own file.
- **t** is a source named beside the term the metric reads, in the file given
  under `crates/analyze/src/metrics/`.
- A letter is the section above. A dash is nothing written in any of the three
  places.

A part counts as written where a sentence says it of the figure as the tool
shows it today. A sentence that explains a case the tool now leaves blank is
counted under the reasons, further down.

| Metrics | Measures | High | Low | Misleads | Source |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 1 `gross_margin`, 2 `operating_margin`, 3 `net_margin`, 4 `interest_coverage`, 8 `quick_ratio`, 9 `cash_ratio`, 10 `dividend_payout_on_earnings`, 11 `dividend_payout_on_free_cash_flow`, 12 `dividend_coverage`, 13 `dividend_payout_per_share`, 14 `dividend_coverage_per_share`, 23 `dividend_streak` | m | – | – | – | – |
| 5 `debt_to_equity` | m | – | – | K, "Some figures read the wrong way" | – |
| 6 `liabilities_to_assets` | m, C | C | C | – | – |
| 7 `current_ratio` | m, C | C | C | C, one sentence | – |
| 15 `return_on_assets` | m, C | C | C | – | f |
| 16 `asset_turnover`, 18 `return_on_common_equity`, 22 `sustainable_growth_on_common_equity` | m | – | – | – | f |
| 17 `return_on_equity` | m, R | – | – | – | f |
| 19 `return_on_capital_employed`, 20 `return_on_invested_capital` | m | – | – | – | t, `capital.rs` |
| 21 `retention_per_share` | m, R | – | R | – | f |
| 24 `discounted_cash_flow_value_per_share`, 27 `dividend_discount_value_per_share`, 29 `price_to_earnings_per_share`, 30 `price_to_common_book`, 31 `price_to_sales`, 33 `dividend_yield_per_share`, 34 `enterprise_value_to_ebit`, 35 `enterprise_value_to_ebitda`, 36 `relative_dividend_yield_per_share` | m | – | – | – | f |
| 25 `discounted_cash_flow_margin_of_safety`, 28 `dividend_discount_margin_of_safety`, 32 `price_to_free_cash_flow` | m | – | – | – | f, which says the form is the record's own and names what it borrows |
| 26 `dividend_growth_rate` | m, T | – | – | – | f |
| 37 `piotroski_f_roa`, 38 `piotroski_f_cfo`, 39 `piotroski_f_accrual`, 40 `piotroski_f_delta_roa`, 41 `piotroski_f_delta_margin`, 42 `piotroski_f_delta_turn`, 44 `piotroski_f_delta_lever`, 45 `piotroski_f_delta_liquid` | m | – | – | – | t, `piotroski.rs` |
| 43 `piotroski_eq_offer` | m | – | – | m | t, `piotroski.rs` |
| 46 `piotroski_f_score` | m | – | – | – | f; c, `piotroski.rs` |
| 47 `altman_working_capital_to_total_assets`, 48 `altman_retained_earnings_to_total_assets`, 49 `altman_ebit_to_total_assets`, 50 `altman_market_value_of_equity_to_total_liabilities` | m | – | – | – | t, `altman.rs` |
| 51 `altman_z_score` | m | – | m, "A lower score is nearer distress." | – | t, `altman.rs`; c, `altman.rs` |
| 52 `dividend_per_share_increase_years` | m, D | D | D | m, D | c, `select_blue_chip.rs`; D |
| 53 `earnings_per_share_increase_years` | m, D | D | D | D | c, `select_blue_chip.rs`; f; D |
| 54 `graham_earnings_buying_point`, 56 `graham_working_capital_buying_point` | m, G | G | G | G | c, `graham.rs` |
| 55 `price_to_graham_earnings_buying_point`, 57 `price_to_graham_working_capital_buying_point` | m, G | G | m, G | G | c, `graham.rs` |

**The counts.**

- **All five: 6,** the metrics 52 to 57.
- **Some: 51.** Of these, 12 have what the figure measures and nothing else,
  the first row. 32 have that and a source. 7 have one or more of the other
  three: 5, 6, 7, 15, 21, 43 and 51.
- **None: 0,** because every entry has a `meaning`.
- **By part:** a high figure is said for 9, a low one for 11, where it
  misleads for 9, and a source for 42.
- **Fifteen name no source at all:** 1 to 14, and 23. No accepted record
  defines any of the fifteen, so for them no page on main says where the
  figure misleads either. That is what the planner could not settle.

**What the table does not show.** Every `meaning` is the form in words,
written to be exact: the meaning of metric 20 runs to 73 words and reads
eight amounts. Whether one is plain is the owner's to say. Sixteen records
hold a section "What no check can see", and the comments in the method files
quote their sources on how a figure is read. Both are written for a reviewer. They
are where most of the missing words would come from, and they are not those
words.

**A name a person reads.** An entry's `name` is the name the hand-over
carries, such as `dividend_per_share_increase_years`. Five metrics have
another in an accepted record: D gives "Dividend raises in twelve years" and
"Earnings improvement in twelve years", and C leads with "Return on assets",
"Liabilities to assets" and "The current ratio". No file a program reads holds
one.

**The settings.** There are eleven, the fields of `Settings` in
`crates/analyze/src/settings/mod.rs`. The analyze record lists five things for
each: "a name and a meaning", "a unit", "the domain of values it admits", "its
preset value", and "the preset's stated reason, with a source wherever one
exists".

| Setting | File under `crates/analyze/src/settings/` | The preset's reason |
| :--- | :--- | :--- |
| `dividend_streak_years` | `dividend_streak.rs` | the record's own |
| `discounted_cash_flow_discount_rate` | `discounted_cash_flow.rs` | a source |
| `discounted_cash_flow_growth_rate` | `discounted_cash_flow.rs` | the record's own |
| `discounted_cash_flow_years` | `discounted_cash_flow.rs` | the record's own |
| `discounted_cash_flow_terminal_growth_rate` | `discounted_cash_flow.rs` | a source |
| `dividend_growth_years` | `dividend_growth_rate.rs` | the record's own |
| `dividend_discount_required_return` | `dividend_discount.rs` | a source |
| `dividend_discount_growth_rate` | `dividend_discount.rs` | a source |
| `dividend_discount_base_years` | `dividend_discount.rs` | the record's own |
| `relative_dividend_yield_years` | `relative_dividend_yield.rs` | the record's own |
| `graham_aaa_bond_yield` | `graham.rs` | the record's own |

- **All five are written for all eleven,** in the comment above the setting's
  type.
- **No program can read three of the five.** The meaning, the unit and the
  reason stand in comments alone. The name and the preset's value come out of
  `Settings::preset` and `used`. The domain is a string, and a caller sees it
  only when a value is refused.
- **Four presets cite a source and seven give the record's own reason.**
- **One has words written for the owner:** `graham_aaa_bond_yield`, in G.
- **No catalogue of settings is built.**

**The reasons an absence can carry.** `contracts/analyze-store/v5.toml` closes
the set at seven, three of them with three shapes each. Each has a `means`
line there, written in the contract's own terms.

| Reason, and its shapes | Words for a reader, in an accepted record |
| :--- | :--- |
| `input_not_applicable` | C, of banks and others: "they have no current ratio"; `how-a-filer-with-no-kind-file-is-normalized.md`, "In plain words": "does not apply" |
| `input_unknown` | The same section: "its current assets could not be read"; `which-filings-may-set-a-value.md`, "In plain words": "could not be read" |
| `no_period`, with four names for the rule that sought the period: `opening_instant`, `closing_instant`, `preceding_year`, `preceding_opening_instant` | None |
| `no_price`: `not_asked`, `date_not_asked`, `answered_absent` | None |
| `basis_unproven`: `splits_absent`, `not_covered`, `split_within` | None |
| `declined`, with its condition | By condition, below |
| `currency_unproven`: `currency_differs`, `currency_unstated`, `close_currency_unstated` | `which-currency-a-close-may-stand-beside.md`, "In plain words": "the figures are in a different currency from the price" |

`answered_absent` leads on to the price source's own reason, of which
`contracts/fetch-analyze/v4.toml` closes a set of eight, and two more for a
currency the source's list does not state. One of the ten has words:
`close_too_old`, in `how-old-a-close-may-be.md`, "In plain words".

**The `declined` conditions.** The 57 entries name 55 between them, and every
metric also meets `input_not_a_decimal`, so there are 56. Each is one constant
with a comment beside it that says why the figure is undefined there. The
comments are written for whoever reads the code. Three have words for a
reader: `not_in_one_currency`, in T, and
`negative_average_shareholders_equity` and
`negative_earnings_per_share_diluted`, in R, where one sentence under "What
you see instead" covers both. The other 53 have none, the same record's
`negative_capital_employed` and `negative_invested_capital` among them. A reason that names a concept also needs that concept's
name for a reader. The 28 concepts have a name and a `meaning` in
`contracts/canonical-concepts/v3.toml`, and no other.

**A ranking.** In `crates/analyze/src/rank.rs`:

| What | Words for a reader |
| :--- | :--- |
| `Scored::score` | K, whole: what a score says, what it does not, a high and a low score, and where a ranking misleads |
| `Placed::share` | K: "0.75 means it beats three quarters of them", and "Look at each measure's count beside the score" |
| `Why::NoYear` | None |
| `Why::OutOfDate` | C: "Companies whose latest annual report is too old" |
| `Why::Struck`, by `Struck::Absent` | The absence's own reasons, above |
| `Struck::OutsideRange` | K: "Some figures read the wrong way" |
| `Struck::NotHeld`, `NoInstant`, `NotAFigure`, `OtherValuationDate` | None |
| `ScreenedOut` | None |
| `Refusal`, fourteen cases | A sentence each in its `Display`, written for a caller |

**The note the tags record adds.** `stated_otherwise`, with `other_sign` and
`other_size`, is in no contract on main: M7-18 publishes it and is not merged.
That record shows a pattern over invented facts, and has: "They say what a
difference may mean and never that a filing is wrong." No word is written.

**Under `shell/`** stand a manifest, a lock, three Python files, one QML file
and one test. The QML holds two texts of its own, neither of a figure.

## Decision

**The words of a figure, a setting and a reason are kept in the engine, in
analyze, each beside the one thing it describes.** Analyze gives them to its
caller as one catalogue, made from those definitions each time it is asked.
The shell shows what the catalogue gives and types no word of a figure.

1. **One place for each kind of words.**

   | Words of | Kept |
   | :--- | :--- |
   | A metric | In its entry, in the metric's own file |
   | A unit, and a shape of period | Beside that case of `Unit` and of `Shape`, once, and never per metric |
   | A setting | Beside the setting, in its file under `crates/analyze/src/settings/`, as values and no longer as a comment alone |
   | A `declined` condition | Beside its one constant |
   | A reason, a shape of one, and a rule that sought a period | In analyze, one entry for each name the contracts state |
   | A price source's reason | The same, one entry for each name `fetch-analyze` states |
   | A concept's name for a reader | The same, one entry for each concept of the vocabulary |
   | A ranking's score, a criterion's share, and each reason a company is listed apart | Beside the type, in `crates/analyze/src/rank.rs` |
   | The note | Beside where analyze writes it, once the tags record's task 3 has |

2. **Nothing else holds them.** No contract, no stored result, no file under
   `shell/`, no file of data and no second list. A record's section stays as
   it was written.
3. **The catalogue is made, not kept.** It is what a function of analyze's
   returns, built from the entries when asked. There is one representation in
   the repository, so there is no copy to drift.
4. **A part is words, or it is "not yet written".** Until every part is
   written, a part can say that it is not. A view shows that in words, as an
   absence is shown, and never a blank. The last task removes the state, and
   from then on an entry without its words does not build.
5. **A sentence for a reason is finished in the engine.** The catalogue gives
   each reason's sentence with a named place for each thing the reason
   carries, such as a concept or a date. The engine fills them. The shell is
   handed the sentence whole.
6. **The catalogue says which method it describes.** It carries
   `METHOD_VERSION` and `RANKING_VERSION`, from their one definition each. A
   view can then tell a stored result worked out under another version, and
   say that the words are of a later one.
7. **The words are in English,** the language of every record, of `GOALS.md`
   and of every word the engine already holds. A second language is left out:
   nothing is built to hold one.

### What the catalogues state, part by part

As far as deciding where the words live needs, and no further.

| Part | Of a metric | Of a setting | Of a reason, a shape or a condition |
| :--- | :--- | :--- | :--- |
| The name the hand-over carries | `name`, as today | The field's name, as today | The name the contract states, or the condition's constant |
| A name a person reads | New. In the entry | New. Beside the setting | Not needed: the sentence is what is read |
| The meaning | `meaning`, as today and unchanged: the form in words | Its meaning, as the analyze record lists it | Its sentence, new: short enough to stand in a cell |
| The unit | `unit`, as today. The words for a unit are kept once | Its unit | None |
| The shape of period | `stated_at`, as today | None | None |
| The inputs | `inputs`, as today, each with its name for a reader | None | What it carries, as named places in the sentence |
| The conditions | `conditions`, as today, each with its sentence | Its domain | None |
| What M7 asks | New: what it measures, a high figure, a low figure, where it misleads | Its preset and the preset's reason | A longer account, where one is written: what it usually means |
| The source | New: the origin, named as its record names it, and the open copy where one was read | The preset's source, where one exists | None |

**`Entry` gains six parts:** a name a person reads, what the figure measures,
how to read a high figure, how to read a low one, where it misleads, and its
source. It loses nothing.

**`meaning` stays as it is.** Accepted records state it word for word for
most metrics, as the form: "**`meaning`** says the form in words". It is how the
figure is worked out. What the figure measures, said plainly, is a part of its
own. A view shows that first, and the form beneath it.

**The source is named once.** Where a file of constants already names a
method's origin, the entry's source reads that naming and types no second.

**The words for a setting are the five the analyze record lists,** and no
sixth is added.

**Not decided here:** how the catalogue crosses to the shell, which is the
shell record's task 4; how a figure is shortened or shown as a percentage,
which is M7-19's; and the names of the parts in code, which are the
implementing task's.

### What plain means

The reader is the owner, who is no finance reader and uses the tool to learn
the subject. A part is plain when:

- **A term of the trade is explained where it first stands, or not used.** R
  does it: "Equity is the owners' stake in a company: what it owns, less what
  it owes."
- **It says what the figure tells a person, and not how it is worked out.**
  The formula is the `meaning`.
- **It holds no name from the code:** no metric's, concept's or condition's
  name, and nothing in backticks.
- **It says what a figure may mean, and never what to do.** `GOALS.md` leaves
  out "advice framed as a recommendation to buy or sell".
- **The owner understands it.** A sentence the owner does not follow is not
  plain, whatever else holds. The sections D, G, C, R, K and T are the
  standard: the owner has read them.

### A number in a sentence

Anchor 5 has "A bare literal with no citation is a defect", said of the
analyze stage. Anchor 6 has "Every number the user sees comes from the analyze
stage." Whether either binds a sentence a reader is shown is a reading of the
anchor, and it is the owner's (questions 3 and 5). **The rule proposed:**

A sentence holds no number of its own but zero and one, the two the `literals`
gate already allows. Any other number in it is one of four things:

1. **A constant of the method,** filled in from its one cited definition and
   never typed a second time. `how-old-a-close-may-be.md` already asks this:
   "the number comes from the one definition, never a copy."
2. **A setting's preset,** filled in the same way.
3. **Inside a quotation from the source,** given as the source's and cited.
   The dividend record: "the tool may print the source's own words, as the
   source's".
4. **In an example that says it is invented.** Its inputs are invented and
   typed. Its result is what the metric's own derivation gives for them,
   filled in, so that an example cannot disagree with the method.

So a level above which a figure is "usually read as sound" may stand only as a
source's own words, quoted and cited. The tool states no level of its own. How
a filled number is written, long or short, is M7-19's.

### What a change of a word moves

Rewording a part, or adding where a figure misleads, moves no figure.

| | Moves? | Why |
| :--- | :--- | :--- |
| `METHOD_VERSION` | No | The analyze record: "It changes when an outcome that a stored result could already hold would come out differently from the same history, prices and settings." A word is no outcome |
| `RANKING_VERSION` | No | It moves "when a rule of that record changes". No rule does |
| A contract | No | None carries a word. `analyze-store` v5 leaves a unit and a condition to "the metric's catalogue entry" |
| The storage schema | No | Store keeps no word |
| A store already filled | Read on, unchanged | Nothing it holds is touched |
| The list of what the boundary offers | Only a new part | The shell record's "test of the surface" sees a new name, and not a new sentence |

- **A stored result does not record the words it was shown with.** Anchor 5
  has "Each result records the premises it used". This record reads a premise
  as what the figure is derived from: the data, the settings and the method
  version. A sentence about the figure is none of them. The reading is the
  owner's (question 6).
- **A rename is not a rewording.** A metric's or a condition's name is what
  the hand-over carries, and the analyze record already moves the method
  version for "a metric's removal or rename". A name a person reads may change
  freely.
- **When the method moves, the words move with it.** The task that moves
  `METHOD_VERSION` owns the words of each metric it changes, in the same diff,
  and its pull request says for each that they still hold or changes them.
  That they sit beside the derivation is what makes this one diff.
- **Who reviews a word before it is shown.** The decider holds each sentence
  to the place it came from, as a citation is held. Whether it is plain is the
  owner's: ADR-001 has "the look, and whether the words are plain: the owner".
  When the owner reads them is question 7.

### How the missing words come to be written

This record writes none. What a figure measures and where it misleads are
statements about a method, so each sentence has one of three origins, said in
a comment beside it:

1. **The accepted record that defines the metric,** by its section. Where a
   section already holds the words, D, G, C, R, K or T, they are moved as
   written, and changed only where the rule on numbers asks, each change shown
   in the pull request.
2. **A source opened in the run that writes it,** under
   `sources-a-task-can-read.md`: by its address and the day, quoted as found,
   and "A locator from memory, from a study guide or from a second-hand
   quotation is not written."
3. **What follows from the definition alone,** said to follow: what the figure
   leaves out, which period it reads, and for which kind of company it is
   blank. Every figure has at least these, so no figure is left with nothing
   under "where it misleads".

Nothing is written from memory. A sentence that is none of the three is not
written.

**The fifteen with no source on main** (1 to 14, and 23). The planner opens a
copy that can be read and names it in the task, as that record asks: "the
planner has opened it before writing the task". If the form in the copy
differs from the entry's, the task stops. Where no copy defines the figure,
the source part says so, and that the form is the tool's own.

**A sentence that says what the figure does is held to a test.** "A loss gives
a figure below zero" is true of some metrics and not of others, where a loss
is now a blank. The pull request names the test of the metric that shows each
such sentence.

**Seventeen tasks,** grouped so that one worker reads one record or one source
(see "The implementing tasks, in order").

### Which words are not a figure's

**A word is the engine's when it says what a number is, how it is read, where
it misleads, where it comes from, or why it is absent or a company unscored;
every other word on a screen is the view's.**

So the views' record keeps a heading, a label of something that is no figure,
the name of a group such as "dividend safety", every word of progress and
every word of the look. A column that shows a figure is headed with the
figure's own name from the catalogue. If a view needs a shorter one, the entry
gains it and the view types none.

Left to the views' record or one of its own, and named so that none is lost:

- the words for why a company is not in the tool at all, which the filer
  ledger holds;
- the words for a pass or a price request that stopped;
- a refusal of a request, which the engine's own `Display` says today;
- whether an amount read from a filing explains itself as a figure does. Only
  a concept's name is given a home here, because a reason cannot be said
  without it.

### Where this meets the shorter form

M7-19's record is not on main, and nothing here rests on it. The two meet in
four places:

- **The entry.** If that record has an entry say how its figure is shown, both
  records change the entry's shape. Their first tasks are ordered and never in
  flight together.
- **A number filled into a sentence.** Whether it is written in full or
  shorter is that record's.
- **The sentence that tells a reader a shown figure is rounded.** It is a word
  about how a number is read, so by the line above it is kept in the
  catalogue, once, and not per metric. What it must say is that record's.
- **An example's result.** It is a figure analyze writes, so whatever that
  record decides for a figure holds for it.

### What would change under the neighbours

- **The shell record is Accepted,** so the catalogue crosses as finished text
  through the one module. Had the owner answered its question 1 no, the parts
  above would be a contract under `contracts/`, and each new part a new
  version on a protected path. Where the words are kept would not move.
- **Whichever way M7-19's record goes,** the words stay where they are. Only
  the four meetings above change.
- **If the owner lets a function of analyze's be called on what store
  returns,** which M7-19's task asks of its own way (b), analyze may fill a
  reason's sentence itself. Until then the boundary crate does, which that
  crate's record allows: "it calls, joins by CIK, and hands over". Either way
  the sentence and its places stand in analyze.

## Alternatives

Four ways were weighed. The first is chosen.

### Beside each thing, in the engine's own source (chosen)

- **Gains.**
  - It is what the accepted records already say of two of the parts: a
    setting's meaning and reason come from "this one definition", and a
    metric's name, meaning and unit stand "beside each metric in analyze".
  - A change to a method and to its words is one diff, read by one reviewer.
  - The words are compiled in, so there is no file to find when the tool is
    packed, and nothing to read from disk, which analyze may not do.
  - A number in a sentence can be filled from the constant it names.
  - A metric cannot be added without its words, once the last task is done.
- **Risks.**
  - Rewording a sentence is a change to the engine: the whole gates run, about
    eight minutes.
  - The words are in Rust files, which the owner does not read. They must be
    shown to the owner some other way.
  - Seventeen tasks own files under `crates/analyze/`, behind M7-18.

### A file of data the engine reads, as the tag registry is

- **Gains.** A wording change is a change to data and not to code. The owner
  could open the file and read every word. A words task would own no file of
  analyze's.
- **Risks.**
  - Analyze cannot read it. Anchor 4: "No network, no disk, no clock". So
    another crate reads it and joins it to analyze's names, and the path
    crosses on every call.
  - There are then two lists of names, the entries and the file, and a gate
    must hold them equal, which is a change to `scripts/gates.sh`.
  - A setting's meaning and reason would leave the "one definition" the
    analyze record gives them, and a metric's five parts would stand apart
    from its `meaning`.
  - "Normalization is data, not code" is said of a mapping with "per-company
    overrides". Words have none.
  - Where the file sits in a packed application is a question for a record
    not yet written.
- **Why not.** It buys an easier edit at the price of a second list, a new
  gate and a split definition.

### Text kept under `shell/`

- **Gains.** The words sit beside the look. A reword needs no build of the
  engine.
- **Risks.**
  - For a setting it is what the analyze record forbids: "never from a copy in
    Python".
  - A second list of names in Python, which no gate reads: of a file of data
    under `shell/`, `scripts/gates.sh` says "None is read".
  - A sentence on how to read a figure, and any number in it, would be
    written in the shell. Whether that is "analysis logic" is the owner's
    (question 2). Anchor 6's "Every number the user sees comes from the
    analyze stage" would not hold for such a number.
  - A second shell, which `ANCHORS.md` foresees where it says "a service would
    do it differently", would need the words again.
- **Why not.** It puts statements about the method in the one place the
  anchors keep the method out of.

### The accepted records alone, read by no program

- **Gains.** Nothing to build. The words stay where each was argued.
- **Risks.** A figure does not explain itself: a reader leaves the tool and
  opens a file. "An accepted record is never edited", so a sentence could be
  bettered only by a new record. Neither of ADR-001's tests has anything to
  walk. Fifty-one metrics would stay short of M7's line.
- **Why not.** It does not meet M7.

### Set aside without weighing

- **Words in a contract, or kept with each stored result.** A reword would
  cost a version, a label and a store filled again. Question 6 asks the owner
  the one thing it could buy.
- **A page of every word, generated and held against drift.** It would let the
  owner read the words outside the tool. Every words task would own it, so
  none could run beside another. It can be added in one task after the last of
  them.
- **Words drawn from the comments by a tool.** The comments are written for a
  reviewer, and a program that reads them would be a second place a word can
  stand.
- **Words made when a figure is shown, by a model.** `GOALS.md`: "Deferred —
  AI annotation", "Not built now."

## The tier, part by part

| Part | Tier, and whose |
| :--- | :--- |
| Each reading of `ANCHORS.md` (questions 2, 3, 5 and 6, and 4 on anchor 6) | **The owner's,** whatever the tier |
| The catalogue analyze gives: a new public interface | **Structural:** "new interfaces" |
| The six parts an entry gains | **Structural,** as part of that interface. The common-shareholder record calls a change to the shape "a record of its own" |
| A field of a contract | **None.** No contract carries a word |
| The storage schema | **None** |
| The sentences met, in the Touches line | Each record is Structural, and none is superseded. Their rows in `docs/adr/README.md` are Routine |
| The rule on numbers | The owner's, as a reading of anchors 5 and 6 |
| A test in analyze, and ADR-001's two under `shell/tests/` | **Routine:** each is found by a gate that exists, `tests` and `shell_tests`, and neither gate changes |

No anchor's words change, and no gate is weakened or removed, so nothing here
is Constitutional. No protected path is opened by any task below.

## The implementing tasks, in order

None is queued here. None is exclusive and none opens a protected path.

1. **The parts, and the catalogue analyze gives.**
   - **Owns:** `crates/analyze/` whole, and `docs/adr/README.md` for the three
     rows.
   - The six parts of an entry, each "not yet written"; the entries for
     reasons, conditions, units, shapes and concepts; the settings' parts as
     values; the one function; and the tests under Enforcement. It writes no
     word and moves none.
2. **to 12. The metrics' words, by family,** each owning its metrics' own
   files and the term files the planner gives it. Each moves what an accepted
   section holds and writes what is missing, with the conditions whose
   constants stand in its files.

   | | Metrics | What it reads |
   | :--- | :--- | :--- |
   | 2 | 1 to 4, margins and interest coverage | A copy the planner names |
   | 3 | 5 to 9, debt and liquidity | C and K, and a copy the planner names |
   | 4 | 10 to 14, payout and coverage | A copy the planner names |
   | 5 | 15 to 22, returns, turnover, retention and growth | C and R; the period, capital and common-shareholder records |
   | 6 | 23, 26, 52 and 53, the dividend's history | D and T; the series, growth-rate and dividend-quality records |
   | 7 | 24, 25, 27 and 28, the two valuations and their margins | The two valuation records |
   | 8 | 29 to 32, 34 and 35, the multiples | The market-capitalisation and enterprise-value records |
   | 9 | 33 and 36, the yields | The two yield records |
   | 10 | 37 to 46 | The Piotroski record |
   | 11 | 47 to 51 | The Altman record |
   | 12 | 54 to 57, and `graham_aaa_bond_yield` | G |

13. **The settings' words,** the other ten. Owns the files under
    `crates/analyze/src/settings/` but `graham.rs`.
14. **The reasons' words:** the seven and their shapes, the four rules that
    seek a period, the price source's ten, the concepts' names, the units, the
    shapes, and each condition whose constant stands in a file no family
    owns.
15. **The ranking's words.** Owns `crates/analyze/src/rank.rs` and
    `crates/analyze/src/rank/`. K and C.
16. **The note's words,** after the tags record's task 3.
17. **The state "not yet written" is removed.** Owns `crates/analyze/` whole.
    After every task above.

**The order against other work.**

- **M7-18** owns `crates/analyze/` and `docs/adr/README.md`, and is exclusive.
  Task 1 goes after it.
- **The tags record's task 3** owns `crates/analyze/`, and moves
  `METHOD_VERSION`. It and task 1 are never in flight together. Task 3 first
  is recommended, so that the note has its place when task 1 builds the
  entries. Its task 4 owns `pass.rs` alone and meets nothing here.
- **Tasks 2 to 16** follow task 1 and can run beside one another: the planner
  gives each file under `crates/analyze/src/` to exactly one of them.
- **The shell record's tasks.** Its task 1 makes the crate. Its task 4, "The
  catalogues", hands over what task 1 here builds, so it follows both. It need
  not wait for the words: a part not yet written crosses as that. Its tasks 2
  and 3 meet nothing here.
- **ADR-001's tasks 4 to 6.** Its task 4, "What that record decides", is the
  shell record's task 1. Its
  task 5, the record on the views, takes the line under "Which words are not a
  figure's". Its task 6, the views, follows the shell record's task 4. The
  first view that shows an explanation makes ADR-001's first test, and the
  first that shows an absence its second.
- **M7-19's record** is not on main. If it is accepted, its first task and
  task 1 here are ordered by the planner, since both change the entry.

## For the owner

Beside every number in the tool there should be a few sentences: what it
measures, what a high and a low number mean, where it can mislead, and where
the method comes from. Today those sentences exist for six of the tool's 57
figures. Most of the rest are written only as formulas. This record decides
where the sentences are kept, and asks you eight things.

**What you would see beside a figure, under each way.** Take an invented
company, Example Alder Ltd, with a current ratio of 1.3. *The company and the
number are invented.* The sentences in quotation marks are an example of the
shape. They are copied from a record you have already accepted, and are not
yet the words the tool will show.

| Way | Beside the figure | What it costs |
| :--- | :--- | :--- |
| **Kept in the engine, beside each figure** (recommended) | **Current ratio 1.3.** *What it measures:* "What the company has that will turn into cash within a year, divided by the bills due within a year." *A high figure:* "higher is better". *A low figure:* "Below 1, the bills due soon are more than what will come in to pay them." *Where it misleads:* "A very high figure can just mean idle cash". *Where it comes from:* not yet written. Beneath, how it is worked out | Changing a sentence takes about as long as changing the method: some minutes of checks. You read the words in the tool or in a list we show you, not in a file |
| **Kept in a separate file of words** | The same | A second list that has to be kept in step with the engine, and a new check to hold it. You could open the file yourself |
| **Kept in the window's own files** | The same at first | Nothing holds the sentences to the method. One could go on saying something the engine no longer does, and a number in a sentence would not come from the engine |
| **Left in the project's records** | **Current ratio 1.3,** and nothing else. To learn what it means you would open a document outside the tool | Nothing to build. The tool does not explain itself |

**Who writes the words, and when you read them.** The agents write them, one
family of figures at a time. Each sentence is taken from a record you or the
decider accepted, from a source the agent opened and names, or from the
formula itself. None is written from memory. The decider checks each against
where it came from. You judge whether it is plain.

**Recommendation: keep them in the engine.** A sentence about a method belongs
beside the method, so that the two change together.

**Questions for you.**

1. **Where should the words be kept?** *Recommendation: in the engine, beside
   each figure.*
   - *The engine:* as the first row of the table.
   - *Another way:* as its row. The separate file is the nearest second
     choice.
2. **Your rule says the window "holds no analysis logic". Would a sentence
   that tells you how to read a high or a low figure be analysis, if it were
   written in the window's own files?** *Recommendation: yes, treat it as the
   engine's.* Such a sentence is a statement about the method.
   - *Yes:* the words stay with the engine, as recommended. The window only
     shows them.
   - *No:* the third way becomes allowed. It is still not recommended.
3. **Your rule says a number in the calculation with no source is a defect.
   Should a number inside a sentence you are shown be held to the same?**
   *Recommendation: yes.* Then the tool never says a figure is "usually sound
   above" some level unless a named source says so, in the source's own words.
   - *Yes:* fewer rules of thumb, each with its source. A few sentences already
     written change when they are moved. One says "**A high figure,** 9 to 12"; it
     would say something like "in most of the twelve years", *which is an
     example and not a wording*.
   - *No:* sentences are easier to write, and a level nobody sourced can read
     as if it were the method's.
4. **Your rule says "AI annotates; it never computes", and that any AI
   assistance "reads finished results and adds commentary". Are sentences
   that the agents write ahead of time, the same for every company, such AI
   assistance?** *Recommendation: no.* They read no company's results. They are
   part of the method's description, written once, checked against a source
   and kept with the method. The rule is about a helper that comments on a
   company's results while you use the tool, which your goals put off until
   later.
   - *No:* the words can be written in this milestone, as your goals ask.
   - *Yes:* they could not be built now. A person would have to write every
     sentence, or the goals would have to change.
5. **The same rule says "Every number the user sees comes from the analyze
   stage". May a sentence carry a small made-up example with numbers, if it
   says the numbers are invented?** *Recommendation: yes, with the answer
   worked out by the engine.* An example teaches more than a definition.
   - *Yes:* you see examples. The made-up inputs are typed, and the result is
     worked out by the same code that works out the real figure, so it cannot
     be wrong on its own.
   - *No:* no examples. The words are drier and nothing in them is a number of
     the tool's making.
6. **Your rule says each result records what it was worked out from. Should
   each saved result also keep the exact sentences shown with it?**
   *Recommendation: no.* The sentences explain the method. They are not what
   the figure was worked out from.
   - *No:* a sentence can be improved at any time and nothing saved is
     touched. You cannot later see what a sentence said last month, except in
     the project's history.
   - *Yes:* every improved sentence would make the saved results out of date.
     The saved results would have to be worked out again, which takes hours.
7. **When do you want to read the words?** *Recommendation: each batch is shown
   to you as a plain list at the top of its request, and you may ask for a
   change at any time afterwards, in the tool.* No signature of yours is
   needed for a wording.
   - *As recommended:* nothing waits on you. A sentence you find unclear is
     fixed when you say so.
   - *Before each batch is merged:* nothing you have not read is ever shown.
     Seventeen batches wait on you.
8. **Are the words in English only?** *Recommendation: yes.* Nothing would be
   built to hold a second language.
   - *Yes:* the simplest.
   - *No:* every sentence needs a second version and a way to choose. That
     would be a decision of its own.

### For the decider

1. **Does `meaning` stay, with what a figure measures as a part of its own?**
   Recommended: yes. Rewording `meaning` would supersede in part each record
   that states one.
2. **Does rewording a setting's meaning move `METHOD_VERSION`?** The analyze
   record lists "a setting's name, meaning or domain" among the changes that
   move it. Recommended: no, where what the setting is does not change. The
   rule's own sentence governs: an outcome "would come out differently". This
   is a reading of an accepted record.
3. **Are the price source's reasons and the concepts' names for a reader
   rightly kept in analyze?** Recommended: yes. Analyze already knows the
   contract on either side of it, and one catalogue is what the shell reads.
4. **Is the state "not yet written" acceptable while the words are written?**
   Recommended: yes. Without it, either one task writes every word or the
   tests stand red.
5. **Does a words task add a source to a metric that names none?** Recommended:
   yes, from a copy the planner has opened, and it stops where that copy's
   form differs from the entry's.
6. **May the boundary crate fill a reason's sentence?** Recommended: yes. It
   joins text and works nothing out.
7. **Seventeen tasks, or fewer and larger?** Recommended: seventeen. One
   worker then reads one record, and a wrong sentence is cheap to revert.

## Consequences

**Easier:**

- Every word a reader is shown about a number has one place, and a view has
  one place to ask.
- A method and its words change in one diff.
- A number in a sentence cannot disagree with the constant it names.
- The shell holds no statement about a method.

**Harder:**

- Seventeen tasks stand behind M7-18, all in one crate.
- A rewording costs a whole run of the gates.
- The owner cannot read the words where they are kept, so each pull request
  must show them.
- Analyze grows by several thousand words that no derivation reads.

**Expensive to reverse:** the parts' shape, once views read it. The words
themselves move easily: they are text beside a name.

## Enforcement

It applies anchors 1, 4, 5 and 6 and "One source of truth per value", and
edits none.

**What holds the words.**

- **The test ADR-001 names for a figure.** It runs in two places.
  - In analyze, under the `tests` gate, from task 1: every entry holds each of
    the six parts, as words or as "not yet written", and never as an empty
    text. After task 17 the type has no such state, so an entry without its
    words is a build failure.
  - Under `shell/tests/`, under the `shell_tests` gate, from the first view
    that shows an explanation: it walks every name the catalogue gives and
    holds that the view shows the four parts and the source. It reads the
    catalogue through the one module and nothing else.
- **The test ADR-001 names for a reason.**
  - In analyze: every reason, shape and condition has its sentence. The
    reasons are matched with no catch-all, so a reason added to the contract
    and given no words does not build. Every condition an entry names has one.
  - Under `shell/tests/`: for every reason the catalogue gives, the cell shows
    words and never a zero or a blank.
- **Tests of the words themselves,** in analyze: no part holds a name from the
  code; no part holds a digit but zero and one, outside a filled place or a
  quotation; and each example's result is the derivation's.
- **A check that a generated copy has not drifted** is not needed: there is
  one representation, and the catalogue is made from it when asked. If a
  later record commits a copy, the anchor asks for that check then.
- **What the shell's gates read of text under `shell/`.** M7-14 is merged
  (#608). Of its four gates, `shell_packages` reads the manifest and the lock,
  `shell_imports` the imports of each Python file, `shell_qml` each QML file
  for a function, an import off its list and a JavaScript file, and
  `shell_tests` runs the tests. **None reads a sentence.**
- **`literals`** reads no string, by its own record: "A literal inside any
  string, character or byte literal: out." So a number typed into a sentence
  is seen by the test above, and not by that gate.
- **`purity`** is untouched: a word links nothing.

**What no gate sees.**

- **That a sentence is true.** The decider holds it to its source, and the
  sources record already says of a citation that nothing checks it.
- **That it is plain.** The owner.
- **That it still describes the method after the method moves.** Review, in
  the diff that moves it. Sitting beside the derivation makes the diff one,
  and makes nothing certain.
- **A word of a figure typed into a view.** No gate reads a QML text or a
  Python string for one. Review.
- **A number spelled in words,** such as "twelve". Review.
- **That the words a view shows are of the method version the result was
  worked out under.** The catalogue says its version, and a view must compare.
  Review, until a view's test holds it.

## What was read and run

- **Read, at `c10e680`:** every file named above; the 57 entries and the five
  stand-ins; the eleven settings; the two contracts' reasons; the fourteen
  sections headed for plain words, whole.
- **Run:** a throwaway outside the repository, since removed, that called
  `metric_names` and counted 57. Nothing of it is committed.
- **Inferred, not counted by a program:** the table of metrics. Each cell was
  filled by reading the entry, the head of the metric's file and the six
  sections. A part was counted as written by the rule stated above the table,
  and another reader could draw that line differently for metrics 7, 17, 21,
  26 and 51.
- **Not read:** the sixteen sections "What no check can see", beyond their
  headings; any source of any metric; M7-19's record, which is not on main.
- **Not opened:** any page outside the repository. No source for any metric's
  words is named here.

## Decision review

By the decider, not the proposer.

- **Authority:** the owner's for each reading of `ANCHORS.md` (questions 2 to
  6) and for the three choices put to the owner (questions 1, 7 and 8); the
  decider's for the rest, which is Structural. The owner answered the eight
  questions in the session on 2026-12-28, "accept all", to the decider's
  recommendation on each, which was the record's. This review is merged by
  the owner, and that merge is the signature on the readings.
- **The owner's answers:**
  1. **In the engine,** beside each thing the words describe.
  2. **Yes.** A sentence that says how a figure is read is a statement about
     the method, and is not written under `shell/`. Anchor 1 is read so.
  3. **Yes.** A number in a sentence a reader is shown has a source, as a
     constant has. Anchor 5 is read so.
  4. **No.** Sentences written ahead of time, the same for every company,
     checked against where each came from and kept with the method, are not
     the "AI assistance" of anchor 6. That anchor speaks of a helper that
     reads a company's finished results.
  5. **Yes.** A sentence may carry an example that says it is invented, with
     its result worked out by the metric's own derivation.
  6. **No.** A stored result does not keep the sentences shown with it. A
     premise is what a figure is derived from.
  7. **As recommended.** Each batch lists its sentences plainly at the top of
     its pull request. The owner may ask for a change at any time, and no
     wording waits for the owner's signature.
  8. **English only.**
- **The decider's answers:**
  1. **`meaning` stays,** and what a figure measures is a part of its own.
  2. **A rewording that leaves what a setting is unchanged moves no
     version.** The analyze record's list names "a setting's name, meaning or
     domain", and its rule is that an outcome "would come out differently".
     The list is read by the rule. The pull request says so for each setting
     it rewords, and where there is doubt the version moves.
  3. **Yes,** with a test that every name the contracts state, of a reason
     and of a concept, has its entry, so that the second list cannot drift
     from the first.
  4. **Yes.** "Not yet written" stands until the last task removes it.
  5. **Yes,** from a copy the planner opened, stopping where that copy's
     form differs from the entry's.
  6. **Not as recommended. A reason's sentence is filled by a function of
     analyze's, which the boundary calls.** The boundary joins no text of its
     own. A date or a number filled into a sentence is then written by
     analyze as every other is, the shorter form of
     `how-a-figure-is-written-shorter-for-a-reader.md` among them, and the
     shell record's "It computes nothing" stays true to the letter.
  7. **Seventeen tasks.**
- **Checked:**
  - **Fourteen of its quotations from the repository** were looked for in
    the files it names. All stand; one is quoted without the bold its file
    has.
  - **`DERIVATIONS` lists 57 entries,** as the record says.
  - **Each reading of an anchor** is put to the owner in plain words, and
    none is taken as answered in the Decision.
  - **Not checked:** the table of what each of the 57 entries holds today,
    which the record says another reader could draw differently for five of
    them; Alternatives; and "What was read and run".
- **Verdict and why:** Accepted.
  - **Why beside the method.** A sentence that says what a figure measures
    is true only of one way of working it out. Kept in the same file, the
    two are changed in one diff and reviewed by one reader. Kept anywhere
    else, the sentence outlives the method it described, and nothing would
    say so.
  - **Why the agents may write them.** The owner uses the tool to learn the
    subject, so a sentence that is plausible and wrong does the most harm
    here. What makes them safe to write is not who writes them but that
    each has a place it came from that a second reader can open.
  - **Conditions on every task that writes words.**
    1. Its pull request gives, for each sentence, where it came from: the
       section of an accepted record, a source by its address and the day,
       or that it follows from the definition.
    2. **"Follows from the definition" covers three things and no more:**
       what the figure leaves out, which period it reads, and for which kind
       of company it is blank. How a high or a low figure is read is never
       one of them.
    3. **Where no record and no source that could be opened says how a
       figure is read, the part says that in words,** and does not say what
       seems likely. A reader is told the tool does not know.
    4. The decider merges no sentence it could not hold to the place given.
    5. The sentences are listed plainly at the top, for the owner.
- **What would have changed it:**
  - The owner reading anchor 6 as covering sentences written ahead of time.
    Then a person writes every sentence, or the goal waits.
  - A need to keep the words in a second place, a file of data or the
    shell. Then a check that the copy has not drifted comes first.
  - Words that had to be stored with a result. Then every rewording is a run
    over the corpus, and the words would stop being improved.
