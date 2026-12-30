# A name a contract states is offered once, by the contracts crate, made from the type's own declaration; analyze offers the names of its own cases; `vfi-boundary` types neither; and what store keeps stays spelled as its schema spells it, held to the offered name by a test

- **Status:** Accepted
- **Authority:** Structural, for the names `vfi-contracts` would offer in
  public. Each reading of `ANCHORS.md` is the owner's, whatever the tier, and
  the decider does not accept those alone. Nothing is Constitutional in the
  form recommended (see "The tier, part by part")
- **Proposed:** 2026-12-30, by `M7-46`
- **Decided:** 2026-12-30, by the owner for each reading of `ANCHORS.md`, in
  the session; by the decider for the rest
- **Touches:** the public interface of `vfi-contracts`, the crate every stage
  compiles against. It would gain, for each set of names a contract closes,
  the name of each case as text and the set's names in order. That is a new
  interface of a shared component with more than one consumer, which
  `ANCHORS.md` puts behind "an ADR first". Two readings of `ANCHORS.md`, of
  anchor 3 and of "One source of truth per value", each put to the owner. No
  anchor's words, published contract, contract version, schema, kept byte,
  gate, edge, dependency, package, setting, metric or figure moves. Nothing
  is implemented.

  **Superseded in part: nothing, in the form recommended.** Three accepted
  sentences are met and left standing:
  - `where-the-plain-words-of-a-figure-are-kept.md` (the plain-words record,
    Structural), of a reason's entry: "The name the contract states, or the
    condition's constant". It stands. This record says where that name is
    read from.
  - The same record, under Enforcement: "The reasons are matched with no
    catch-all, so a reason added to the contract and given no words does not
    build." It stands. The test beside it would read the names the contracts
    crate offers and no longer each case's `Debug` form.
  - `how-the-shell-reaches-the-engine.md` (the shell record, Structural in
    this part): "**What it hands over is finished and plain:** text, whole
    numbers that count or place, true or false, and lists and named records
    of these". It stands. A name is text.

  So it calls for no row in `docs/adr/README.md`. Two ways weighed below
  would move a protected path, and each is said there to do so.

## Context

### What asks for it

- **The decider, of the contracts crate.** `sessions/2026-12-29-decider-1.md`,
  from the review of #624: "**A new public interface of a shared crate,
  offered to a second consumer, needs a record first,** by `ANCHORS.md`. So
  the contracts crate offering its names is asked for as a record, not as a
  task."
- **`ANCHORS.md`, of a shared component.** "**A component that many stages
  depend on is reached only through an explicit interface.**" and "Adding a
  second consumer to a component that has no such interface requires an ADR
  first".
- **`ANCHORS.md`, of a value kept twice.** "**One source of truth per
  value.**" and "Where two representations must exist, one is generated from
  the other, and CI fails if the generated copy drifts from its source."
- **The decider, of analyze's own names.** The same entry, from the review of
  #631: "**Ten kinds typed as analyze's catalogue spells them, and a place
  named by its `Debug` form, are a word kept twice.** Analyze is to offer a
  public name for each, which the crate then calls."
- **The decider, of a test.** `sessions/2026-12-28-decider-9.md`: "**The test
  of names in the catalogue reads each case off the type.** A case given a
  sentence but left out of both lists is not seen. Closing it needs the
  contracts crate to offer its names, which is a task of its own."

### What waits on it, and is not reopened

`GOALS.md`, M7: "Selecting a company opens statements, trends, scores,
valuation, and dividend safety", and "Every figure can explain itself in plain
words".

- **The shell record's task 3,** "**One company, whole.**", and its task 4,
  "**The catalogues,** of metrics and of settings, generated in analyze and
  handed over." A company's hand-over holds each concept at each period, each
  in one of three states, each reason with what it carries and each note. The
  catalogue holds each concept with its name for a reader, and each metric's
  unit, shape of period and inputs.
- **The views record's test.**
  `what-each-view-shows-and-how-it-is-laid-out.md`: "every metric the
  catalogue gives stands under exactly one heading, and every concept under
  exactly one statement." With the shell record's two tasks wait the views
  record's tasks 4 to 6.

So the module must spell each of these as text, and no crate offers the
spelling of a concept. **The module, the plain values, the views and the
catalogue are decided,** and this record rests on each as main holds it. It
decides one thing: where the text of a name comes from.

### What is fixed

- **The published file is the original.** `crates/contracts/src/lib.rs`: "The
  published bytes stay the single source, and a transcription nothing compares
  is the unchecked duplication the one-source-of-truth invariant bans. So each
  module carries the comparison as its own test".
- **The crate is the code beside a contract, and no contract.**
  `docs/layout.md`: "So the Rust type the stages compile against is not a
  contract but the code beside one, and it lives under `crates/` like any
  other crate".
- **The module may depend on the contracts crate.** The owner's fourth answer
  in the shell record: "`vfi-boundary` may depend on `vfi-corpus`,
  `vfi-jobs`, `vfi-store`, `vfi-analyze`, `vfi-contracts` and `vfi-fetch`."
- **The line to the shell is no contract.** The owner's third answer there:
  "**No.** The line between the engine and the shell needs no versioned
  contract. Anchor 3 speaks of stages, and the shell is not one."
- **What store keeps is store's.** `crates/store/src/lib.rs`: "What lies
  beneath the traits is this crate's own". `crates/store/src/encoding.rs`:
  "Every change to what this reads or writes is a new schema version."
- **Store cannot ask analyze.** `scripts/gates.sh`, of the pipeline's edges:
  "each points forward: the dependent is the earlier stage." `allowed_edges`
  holds `vfi-analyze>vfi-store` and no `vfi-store>vfi-analyze`.

### What main holds, place by place

Read at `935fd27`. **A copy** here is a place where a name is written out, as
a literal or as a case in a type's declaration, in a file that is not a test.
A name made when the program runs from another copy is not counted, and is
named.

**How the contracts crate declares a closed set.** `crates/contracts/src/lib.rs`
has two macros for one.

- `names!`, for a set whose cases carry nothing. It offers, in public,
  `pub const ALL`, "Every member, in the order this type declares them." It
  offers each case's name to the crate's tests alone: `fn declared(&self)`
  stands under `#[cfg(test)]` and gives the case as the type spells it,
  `stringify!($member)`.
- `shapes!`, for a set whose cases carry fields. Its list of names,
  `pub(crate) const SHAPES`, stands under `#[cfg(test)]` too.
- The published spelling is made in the tests, by `published::as_published`,
  under `#[cfg(test)]`: "A declared name as the published bytes spell it:
  `AllowanceSpent` is `allowance_spent`, and that is the whole of the
  translation between the two spellings."

**So the crate offers no name as text to any other crate.** The planner's note
says the same, and it is right. Six sets are made by `names!` and fifteen by
`shapes!` in the three modules a hand-over is made of; one more,
`fetch_normalize`'s own `Period`, is handed to nothing above the stages.

**The rule that turns a declared name into the published one is written
three times:** `published::as_published` above, for tests;
`crates/normalize/src/registry.rs`, `pub(crate) fn spelled`, in the library;
and a private `as_published` in the tests of
`crates/analyze/src/catalogue.rs`. Nothing holds the three to one another.

| Names | The published file | Declared | Written out again, outside tests | Copies | What holds them together |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **The concepts,** 28 | `contracts/canonical-concepts/v4.toml`, `[[concept]]` | `Concept`, by `names!` | `crates/store/src/encoding.rs`, `concept_word`, private. The 28 file names under `registry/concepts/` | 3, and the file names | Published to declared: the test `the_concepts_are_the_ones_the_published_bytes_name`. Declared to store: the compiler for a case added, since the match has no catch-all, and **nothing for the spelling** |
| **A filer's kind,** 5 | The same file, `[[kind]]` | `Kind`, by `names!` | `encoding.rs`, `kind_word`, private | 3 | `the_kinds_are_the_ones_the_published_bytes_name`; then as the concepts |
| **The three states of a value** | The same file, `[[state]]`: `Value`, `NotApplicable`, `Unknown` | `Resolution`, by `shapes!` | `encoding.rs` twice, as `value`, `not_applicable` and `unknown`: the writer and the reader each type them. `crates/normalize/src/rendering.rs`, as the contract spells them | 2 in the contract's spelling, 2 in store's, 1 in normalize | `the_states_are_the_ones_the_published_bytes_name`, which compares with no translation. Store's two: its own tests, below |
| **The ways a value was set,** 3 | Inside one sentence of the same file, the `carries` of `Value`: `read`, `asserted`, `silence`. No table names them | `SetBy`, a plain enum made by no macro | `encoding.rs` twice. `rendering.rs` once | 5 | `only_a_read_value_holds_a_figure_beside_it` finds the three words in the sentence, in order. The words are typed in the test, and **nothing compares the declared names with them** |
| **A concept's four readings** | The same file, as table names: `[measure.flow]`, `[silence.zero]` and so on | `Measure`, `Unit`, `Sign`, `Silence`, by `names!` | `encoding.rs`, `silence_word`, for the three of `Silence` | 2, and 3 for `Silence` | `the_readings_are_the_ones_the_published_bytes_define` |
| **The two shapes of a period** | `canonical-concepts` v4, `[[period.shape]]`, restated by `analyze-store` v6 and `fetch-normalize` v2 | `Period`, by `shapes!` | `encoding.rs` twice: `period_shape`, which is `pub(crate)`, and the reader. `crates/store/src/local.rs` twice: the schema's `CHECK (shape IN ('instant', 'duration'))` and the match that reads a row back. `crates/boundary/src/list.rs`, `fn period` | 7 | `a_period_takes_the_shapes_the_published_bytes_name`. Store's: its own tests. **The boundary's: only the shell's tests of a list,** which type the word again |
| **The seven reasons** | `contracts/analyze-store/v6.toml`, `[[reason]]` | `Names`, by `shapes!` | `encoding.rs` twice: `reason_shape` and the reader. `crates/analyze/src/reasons.rs`, one entry apiece. `crates/analyze/src/rank.rs`, `ReasonName::name`, public | 6 | `each_shape_and_reason_carries_what_the_published_bytes_name`. Analyze's entries: the test of names, below. `ReasonName::name`: `the_seven_reasons_are_named_as_the_contract_names_them` in `crates/analyze/tests/rank.rs`, against a list typed in the test |
| **The nine shapes of three reasons** | The same file: `[[no_price.shape]]`, `[[basis_unproven.shape]]`, `[[currency_unproven.shape]]` | `NoPrice`, `BasisUnproven`, `CurrencyUnproven`, by `shapes!` | `encoding.rs` twice. `reasons.rs` | 5 | As the reasons |
| **The note and its two shapes** | The same file, `[[note]]` and `[[stated_otherwise.shape]]` | `Noted`, `StatedOtherwise`, by `shapes!` | `encoding.rs` twice: `note_shape` and the reader. `crates/analyze/src/metrics/stated_otherwise.rs`. `crates/corpus/src/bin/pass.rs`, two constants | 6 | As the reasons. **The pass tool's: nothing found** |
| **Whether prices were asked, and a metric's outcome** | The same file, `[[prices.shape]]`: `asked`, `not_asked`; `[[outcome.shape]]`: `value`, `absent` | `Prices`, `Outcome`, by `shapes!` | `encoding.rs` twice. `local.rs`, the schema's `CHECK (prices IN ('asked', 'not_asked'))` | 4, and 5 for `Prices` | As the reasons |
| **What a price crossing states** | `contracts/fetch-analyze/v4.toml`: `[[answer.shape]]` `price`, `absence`; `[[splits.shape]]` `listed`, `absence`; `[[close_currency.shape]]` `stated`, `unstated`; `[[unstated_reason]]`, 2; `[[reason]]`, 8 | `Answer`, `Splits`, `CloseCurrency`, `Unstated`, `Reason`, by `shapes!` | `encoding.rs`, twice for all but the two, with **`absent` where the contract has `absence`**. `reasons.rs`, for the eight and the two. `crates/corpus/src/shortlist.rs`, a `Display` that types the eight | 4 to 6 | The tests of `crates/contracts/src/fetch_analyze.rs`. Analyze's entries: the test of names. **The shortlist's: its own tests, which type the words again** |
| **The rules that sought a period,** 4, and each `declined` condition | Closed by no contract. v6 has a reason carry "the name of the rule that sought the other period, as sought_by", and a condition "as the metric's catalogue entry names it" | None: each crosses as text | `crates/analyze/src/metrics/reading.rs` and `reading/year.rs`, one constant apiece, read by the reason and by the sentence. Public as the `name` of an entry of `Catalogue.rules` | 1 | `every_rule_a_read_seeks_another_period_by_has_its_one_sentence` |

**Store's own tests,** in `encoding.rs`: `v2_decodes_and_encodes_again_byte_for_byte`,
over `crates/store/schema/v2.handover`; `every_name_reads_back_as_the_member_it_names`;
and `any_other_spelling_fails_to_decode`. They hold what store writes to what
store reads and to its own kept example. **None compares a word with a
published contract.** No crate but `vfi-contracts` reads a published contract
file: a search of `crates/` for a path under `contracts/` in code found none.

**The 28 words `concept_word` types are today the 28 names the published
file states, in the same order.** Both lists were read out in this run and
compared. It is so by care and by nothing else.

**Analyze's test of names,** in `crates/analyze/src/catalogue.rs`. Its helper
`named` reads "The name the contracts crate's own type gives the case `value`
is, as the contract publishes it" off the case's `Debug` form, through the
private copy of the rule. The cases it walks are lists typed in the test,
each followed by a match with "No catch-all: a shape the contract gains does
not build here until it is added to the cases above". The match must name a
new case. Nothing makes the list above it hold one. That is the ninth entry's
"left out of both lists": the test's list, and the list in `reasons.rs` the
catalogue is made from.

**Normalize types no name of a concept or a kind.** It makes each when it
runs, `spelled(&format!("{concept:?}"))`, in `registry.rs` and `rendering.rs`.
`crates/normalize/src/settling.rs`, `operand_named`, names a concept by its
`Debug` form with no rule. What holds a file name under `registry/concepts/`
to its concept was not read.

**Analyze's own enumerations,** which no contract states:

| Enumeration | Cases | A public name as text today | Who types one |
| :--- | :--- | :--- | :--- |
| `Unit`, of a metric | `FractionOfOne`, `Multiple`, `Years`, `CurrencyPerShare`, `Signals`, `DiscriminantScore` | None | Nobody. A search of `crates/` and `shell/` for `fraction_of_one` found nothing |
| `Shape`, of the period a metric is stated at | `Instant`, `Duration` | None | Nobody, as a `Shape` |
| `ReadAs` | `Fraction`, `PerHundred` | None | Nobody |
| `Use` | `Ranked`, `Priced`, `Screened`, `No` | None | Nobody |
| `Range` | `Any`, `AtZeroOrAbove`, `AboveZero` | `catalogue::range_named` | Analyze, once, in `rank/table.rs` |
| `Better` | `Higher`, `Lower` | None | `crates/boundary/src/request.rs`: `higher`, `lower` |
| `Condition` | `Within`, `Absent`, `NotHeld` | None | `request.rs`: `within`, `absent`, `not_held` |
| `Order` | `Passing`, `Scored`, `Only` | None | `crates/boundary/src/list.rs`: `passing`, `scored`, `only` |
| `Words` | `NotYetWritten`, `Written` | None | `crates/boundary/src/said.rs`: `not_yet_written`, `written` |
| `Run` | `Said`, `Quoted`, `Place` | None | `said.rs`: `said`, `quoted`, `place` |
| `Unheld` | `Condition`, `Rule`, `Metric` | None | Not read to the end. `said.rs` types `unheld` |
| `Why`, `Struck`, `Place` | Read, not listed here | `apart_named`, `struck_named`, `place_named`, from #638 | Analyze, once each |

`catalogue::Input` holds "`pub concept: Concept`" and a name for a reader, and
`catalogue::Metric` a `Unit`, a `Shape` and an `Option<ReadAs>`, as the
planner read. Analyze offers no name as text for a case of any of the four.

**Seen by name and not read:** analyze's `Found`, `Refusal`, `Places`,
`RefusedSeries`, `SeriesOf`, `Figure` and `NoShorterForm`, each a public
`enum`. Whether a hand-over must spell a case of one is the task's that hands
it over.

**The module hands over no concept today.** The surface test's list,
`shell/tests/test_boundary_surface.py`, holds `premises_held`, `ranked_list`,
`stand_in`, `stand_in_corpus`, `today` and `Job`. The planner's note says the
module types three kinds of an order. It also types the two shapes of a
period, which are a contract's, as the table has it.

**One name already reaches the shell from two places.** A ranking's absent
cell carries "Each reason's name, and for a reason with a shape of its own
the name and shape joined by `.`, as store keeps them"
(`crates/analyze/src/rank.rs`, `Found::Absent`), and the module looks the
name up in analyze's catalogue. So store's word for a reason and analyze's
entry for it must already agree, and no test compares the two directly.

### What was read, and what was run

Every statement about the code above is from the file it names, read in this
run on `935fd27`. A statement marked *inferred* was reasoned and not read. No
page outside the repository was opened. Two things were run, both outside the
tree, and both removed:

- **A trial of the macro.** One Rust file of 120 lines in a scratch folder,
  holding a copy of the rule written as a `const fn`, and a `names!` and a
  `shapes!` that each offer a public `const fn name` made from
  `stringify!` of the case. It was built with `rustc --edition 2024 -D
  warnings` at rustc 1.97.1 and run. It printed the three names of an
  invented set in the published spelling, and a name was read into a `const`.
  The trial used no crate. It shows the thing can be written with what the
  crate has today, and nothing about how it should be.
- **The hook, asked.** `.claude/hooks/protect_paths.py` was handed, on its
  input, the description of an edit by a file tool to each of three paths,
  and its answer read. Nothing was edited. `crates/contracts/src/lib.rs`:
  passed. `contracts/canonical-concepts/v4.toml`: refused, "is a protected
  path (matches 'contracts/')". `crates/store/src/encoding.rs`: passed.

## Decision

**A name has one place, and which place depends on whose name it is.**

1. **A name a contract states is offered by the contracts crate, beside its
   type, in public.** For each set of names a contract closes, the crate
   offers two things: the name of a case, as text, handed the case; and every
   name of the set, in the order the type declares them. Every other crate
   that needs the text asks for it there.
2. **The name is made, not typed.** It is made from the type's own
   declaration by the macro that already reads it, under the rule the crate's
   tests already hold to the published bytes. No name is written out in the
   crate a second time, and the crate goes on depending on no other.
3. **What is offered is the published file's own spelling,** in every set.
   The crate's tests compare what is offered, and nothing beside it, with the
   published bytes. For the three states the published spelling is `Value`,
   `NotApplicable` and `Unknown`, and that is what is offered (the decider's
   question 2).
4. **Analyze offers the names of its own cases,** as it offers a place's. The
   ruling on #631 is read to cover them (the decider's question 1). They are
   listed under "Which names are whose", and this record offers none.
5. **`vfi-boundary` types no name of either kind.** It calls the contracts
   crate for a contract's name and analyze for one of analyze's. The names of
   the keys of its own records, and the states that are its own, such as
   whether a company was read, stay its own.
6. **What store keeps stays spelled as store's schema spells it.**
   `encoding.rs` goes on typing its words. One test in store holds each word
   it types for a contract's case to the name the contracts crate offers, and
   lists by name the cases where store's word differs: the three states, and
   `absent` for an answer and for a split list, where the contract has
   `absence`. No kept byte moves.
7. **Analyze's entries keep the names they type,** as the plain-words record
   has them, and analyze's test of names compares each entry with the name
   the contracts crate offers, over the whole set the crate gives. A case
   left out of a list is then seen.

**It moves no contract.** No published file under `contracts/` changes, no
contract's version moves, and what store keeps and reads back is as on main:
a store already filled opens and reads the same.

### Which names are whose

**The contract's,** offered by `vfi-contracts`: the concepts; a filer's kind;
the three states; the three ways a value was set; a concept's measure, unit,
sign and silence; the two shapes of a period; whether prices were asked; a
metric's outcome; the seven reasons and their nine shapes; the note and its
two shapes; and of a price crossing, the shapes of an answer, of the split
list and of the close's currency, the eight reasons and the two for a
currency unstated.

**Analyze's own,** offered by analyze:

- **Already named as text, and public:** a metric and a setting, by its
  entry; a rule that sought a period and a `declined` condition, by its
  entry; a reason a company is listed apart, a way a figure is struck, a
  range and a place, by the four functions of #638.
- **Not yet named, for a task to name:** `Unit`, `Shape`, `ReadAs`, `Use`,
  `Better`, `Condition`, `Order`, `Words`, `Run` and `Unheld`, with the cases
  the table above gives. `Shape` has the two words a contract has for a
  period's shapes. A task may have analyze give the contract's name for the
  shape of period each holds, so that the word is typed nowhere.
- **A rule and a condition are analyze's though a contract carries them.**
  The contract closes no set of them. It says each is named as analyze names
  it.

**Does the ruling on #631 cover the second list with no record?** Yes, as
this record reads it, and the decider is asked (question 1). The ruling is
"Analyze is to offer a public name for each, which the crate then calls." It
was given for names analyze alone defines, typed a second time in the module,
and #638 met it for four of them with no record. Each name in the second list
is of the same kind: analyze alone defines the case, and the catalogue is
already the public interface it would stand in.

## Alternatives

Each way is tried against the code as it stands. "Typed" counts as "a copy"
does above.

### The contracts crate offers each name, made from the declaration (chosen)

- **Changes:** `crates/contracts/src/lib.rs`, the macros `names!` and
  `shapes!`; `canonical_concepts.rs` for `SetBy`, which no macro makes, and
  for the states; the tests of the three modules, so that each compares what
  is offered. Then the readers: `crates/boundary/src/list.rs`;
  `crates/analyze/src/catalogue.rs` and `rank.rs`; a test in
  `crates/store/src/`.
- **A name is typed** no more often than today, and less: a concept's stays
  at 3; a reason's goes from 6 to 5 once `ReasonName::name` reads the offer;
  a period's shape goes from 7 to 6 once the module asks. The module types
  none.
- **A case added to a contract.** The declaration that does not match the
  published file fails the crate's own test, under `tests`. The name exists
  the moment the case is declared, so no reader of the name needs telling.
  Analyze does not build until the case has a sentence, and its test of names
  fails until the case has an entry. Store does not build until the case has
  a word, and a change to what it writes is a new schema version by its own
  rule.
- **Public names gained:** `vfi-contracts`, and no other crate, for a
  contract's names.
- **The published spelling?** Yes. This crate's tests are the only ones that
  read the published bytes.
- **Contract, schema, anchor:** none moves. Two readings of `ANCHORS.md` are
  put to the owner.
- **Held by:** `tests`, through the crate's own comparisons; `contracts`,
  which holds the published file frozen; `deps`, which holds that the crate
  gains no edge.
- **Its cost.** The crate every stage compiles against gains a public
  surface, and a name once offered is hard to take back. The three states are
  handed to the shell in another case than every other name.

### The same crate, with each name typed as a literal beside its case

As above, but the macro is handed `Revenue => "revenue"`. Every name is typed
once more in Rust, 28 for the concepts alone, and the test must hold each
literal to the published file. It buys freedom from the rule: a name the rule
cannot make could be spelled. Every published name today is made by the rule
but the three states, and those are published as declared. **Not chosen:** it
adds the copy the question is about.

### Analyze offers each name, as `catalogue::place_named` does

- **Changes:** `crates/analyze/src/catalogue.rs`, which gains a public
  function for each set; a match of literals for every set analyze does not
  spell today: the 28 concepts, the kinds, the states, the ways, the shapes
  of a period and of a crossing.
- **A name is typed** once more for each of those: a concept's goes from 3 to
  4.
- **A case added.** Analyze does not build, since each match has no
  catch-all. That is as strong as the chosen way.
- **Public names gained:** `vfi-analyze`.
- **The published spelling?** **Not by any check.** Analyze's tests cannot
  read the published file: the `ambient` gate reads "every Rust file under
  the crate — its tests, benches and build script as much as its library" for
  the names that reach the filesystem. So the test would compare each literal
  with the case's `Debug` form through a third copy of the rule, which is the
  thing the ninth entry found wanting.
- **Store cannot use it.** The edge `vfi-store>vfi-analyze` is not allowed,
  so store's spelling stays held to nothing.
- **Contract, schema, anchor:** none moves.
- **Not chosen.** It types more, it is held to less, and the decider has
  already named the contracts crate as the place.

### `vfi-boundary` types each name

- **Changes:** files under `crates/boundary/src/` alone.
- **A name is typed** once more for every set: a concept's goes from 3 to 4.
- **A case added.** A match with no catch-all would not build. A wrong
  spelling is seen by nothing in Rust: the crate "has no Rust tests", by its
  own manifest. The shell's tests see only the names an invented corpus
  reaches.
- **Public names gained:** none.
- **The published spelling?** By care alone.
- **Not chosen.** It is what the ruling on #631 has as "a word kept twice".

### Store reads the one place

Store's `concept_word`, `kind_word`, `silence_word`, `unstated_word`,
`reason_shape`, `note_shape` and `period_shape` would be removed, and
`encoding.rs` would write the name the contracts crate offers.

- **A name is typed** once less: a concept's goes from 3 to 2. No crate
  gains a public name beyond the chosen way's, and what store writes is the
  published spelling wherever it asks.
- **Where the two spell alike,** no kept byte moves today. But what store
  writes would then follow a contract's next version with no line of store's
  changed, and a store already filled would stop reading: `encoding.rs` has
  "anything else fails to decode". Its own rule, "Every change to what this
  reads or writes is a new schema version", would be broken by a change made
  somewhere else.
- **Where the two differ,** the three states and `absent` for `absence`, it
  moves kept bytes. **That is a new schema version: a task on the protected path
  `crates/store/schema/`, exclusive, with the owner's label,** and every
  store already filled is written again.
- **Not chosen.** The kept spelling is a value of store's own, with its own
  source, the schema. A test that holds it to the offered name gives the
  check and none of the coupling.

### Store's spelling left as it is, and held to nothing

What main has. A name is typed as often as today. A case added to a contract
does not build in store until it has a word; a word spelled otherwise than
the contract's fails nothing. **Not chosen,** because a company's page would
then show a reason by the name the contracts crate offers while a list shows
it by the word store kept, and only care holds the two alike.

### Set aside

- **A new version of `canonical-concepts` that spells the states in lower
  case.** It would make every offered name one case. It moves a contract: a
  task on the protected path `contracts/`, exclusive, with the owner's label.
  Nothing here needs it.
- **A crate of its own for names.** A second place for what the contracts
  crate already declares, and a new edge for every reader, which widens a
  gate.
- **The published file read when the engine is built,** so that the type is
  written by a program. `crates/store/src/local.rs` has "the engine reads no
  file at compile time (`docs/adr/no-key-read-by-the-engine.md`)", and that
  record has its gate, `secrets`, read engine-wide for `include!`,
  `include_str!` and `include_bytes!`. *Inferred:* a build that writes code
  from a file brings it in by one of the three. So this way needs that gate
  loosened, which is Constitutional, or a copy written out and committed with
  a new gate to compare it, which is Structural and opens `scripts/gates.sh`.
  It is the "no" of the owner's second question.

## The tier, part by part

| Part | Tier, and whose |
| :--- | :--- |
| Each reading of `ANCHORS.md` (the owner's questions 1 and 2) | **The owner's,** whatever the tier |
| The names `vfi-contracts` offers in public: a case's name, and a set's names in order | **Structural:** "new interfaces". It is the interface of a component many stages depend on, and `ANCHORS.md` asks "an ADR first" |
| The names analyze offers for its own cases | **None beyond the ruling on #631,** if the decider reads it so (question 1). If not, Structural, as part of the catalogue's interface, and this record carries the list |
| The test in store | **Routine:** a test found by `tests`. No schema moves |
| The module calling for a name it typed | **Routine:** an implementation behind an interface that stands. What crosses is character for character as on main |
| The sentences met, in the Touches line | Each record is Structural in that part, and **none is superseded** |
| A published contract, a contract's version, the storage schema | **None** |
| A gate, an edge, a package, the protected-path list | **None** |

No anchor's words change and no gate is weakened or removed, so nothing here
is Constitutional.

**Does a task that edits `crates/contracts/src/` touch a shared surface?**
Yes, and it is exclusive. No, it opens no protected path and needs no label.
Part by part:

- **The list.** `.claude/hooks/protected-paths.txt` holds `contracts/`. It
  holds no `crates/contracts/`.
- **The hook, for a file tool.** It matches the path from the root of the
  checkout: `rel == bare or rel.startswith(bare + os.sep)`
  (`.claude/hooks/protect_paths.py`). `crates/contracts/src/lib.rs` begins
  with `crates/`, so **an edit there is not refused, as it stands.** Asked in
  this run, the hook passed it.
- **The hook, for a shell command.** `docs/adr/protect-paths-hook-matching.md`:
  "The hook refuses any write-capable Bash command whose *text* contains a
  protected path as a substring." `contracts` stands inside
  `crates/contracts`, so a command that names the crate beside a word that
  can write is refused. This run met it once, on a listing. A worker there
  edits with the file tools and reads with plain commands.
- **The server.** `.github/workflows/protected-paths.yml` matches each
  changed file by `"$bare"|"$bare"/*)`. `crates/contracts/src/lib.rs` does
  not match `contracts`, so **the owner's `human-approved` label is not
  asked for.** #148 and #284 changed files under `crates/contracts/src/` and
  nothing under `contracts/`, and carry no label.
- **`WORKPLAN.md`.** "Anything touching anchors, contracts, canonical concept
  definitions, storage schemas, or the gates themselves is marked exclusive
  and runs alone." The crate is not a contract by `docs/layout.md`, but it is
  what every stage compiles against, and three earlier tasks that owned it,
  M4-06, M4-15 and M5-10, read from the history, were each `exclusive: yes`.
  **The task that owns `crates/contracts/` is exclusive.**

## The implementing tasks, in order

None is queued here.

1. **The contracts crate offers its names.**
   - **Owns:** `crates/contracts/`.
   - **Exclusive:** yes. **Protected:** none. No file under `contracts/`
     changes, and the crate gains no dependency.
   - A case's name and a set's names in order, in public, for every set the
     three modules of a hand-over close, `SetBy` among them. Each test that
     compares with the published bytes compares what is offered.
2. **The module asks for a period's shape,** and analyze names its own cases.
   - **Owns:** `crates/analyze/src/catalogue.rs`, the files that hold the
     enumerations named under "Which names are whose", and
     `crates/boundary/src/request.rs`, `list.rs` and `said.rs`.
   - **Exclusive:** no. **Protected:** none. After task 1 for the period's
     shape. A list crosses character for character as on main.
3. **Analyze's test of names reads the offered names,** and
   `ReasonName::name` asks for the reason's.
   - **Owns:** `crates/analyze/src/catalogue.rs`, `rank.rs` and
     `crates/analyze/tests/rank.rs`.
   - **Exclusive:** no. **Protected:** none. After task 1. It closes what the
     ninth entry asks, and the private copy of the rule in analyze's tests
     goes.
4. **Store's words are held to the offered names.**
   - **Owns:** `crates/store/src/encoding.rs`, or `crates/store/src/tests.rs`.
   - **Exclusive:** no. **Protected:** none: nothing under
     `crates/store/schema/` changes. After task 1. A test alone, with the
     cases that differ listed in it.
5. **Normalize and the pass tool ask too.** Not needed by the shell.
   - **Owns:** `crates/normalize/src/registry.rs`, `rendering.rs` and
     `settling.rs`; `crates/corpus/src/shortlist.rs` and `bin/pass.rs`.
   - **Exclusive:** no. **Protected:** none. After task 1. Every fixture of
     normalize renders byte for byte, and each report reads as before. The
     second copy of the rule goes.

**The order against other work.**

- **The shell record's task 3, one company whole.** After task 1 here, which
  **must merge first:** a company cannot be handed over without the text of a
  concept, a state, a way and a reason. Task 4 here is recommended first too,
  so that a company's page and a list cannot differ on a reason.
- **The shell record's task 4, the catalogues.** After task 1 here, which
  **must merge first** for the name of each concept, and after task 2 for the
  name of a unit, a shape of period and a way to read a figure. That task
  owns `crates/analyze/` and `crates/boundary/`, so the planner may fold task
  2 here into it. Task 3 here need not come first.
- **The plain-words record's task 14,** which holds "the concepts' names".
  Those are the words a person reads, kept in
  `crates/analyze/src/concepts.rs`. This record is of the name a hand-over
  carries. They meet in no file, and either may go first. On main each of
  the 28 is still "not yet written".
- **The test of names the ninth entry asks to be closed** is task 3 here.
- **M7-47 and M7-48,** queued, own `crates/analyze/src/rank.rs`, and M7-48
  `catalogue.rs`. Tasks 2 and 3 here go after both. M7-47 owns
  `crates/boundary/src/request.rs`, so task 2 goes after it.
- **Tasks 2 and 3 here** share `catalogue.rs` and `rank.rs`, and are not in
  flight together.

## For the owner

Two questions. Each is a reading of one of your rules. A yes to both is what
the record recommends, and nothing you see in the window changes on either
answer: these names are labels the parts pass to one another, and a view
shows the plain words beside them, never the label.

1. **May the part that hands results to the window take the agreed names
   straight from the one place the agreed forms are written in code?**
   *Recommendation: yes.*

   The engine works in steps. Each step hands the next a form whose every
   name is agreed and published. Your rule 3 says: "A stage knows the
   contract on either side of it and nothing else about its neighbors." The
   part that hands results to the window is not one of the steps. You said so
   on 2026-12-28: "Anchor 3 speaks of stages, and the shell is not one." To
   label what it hands over, such as each line of a statement, it needs the
   agreed names.
   - **Yes:** each name is written in one place, and every part that needs
     one asks there. That part already takes the forms themselves from that
     place, by your fourth answer the same day.
   - **No:** one of the steps must repeat each name so that the handing-over
     part can ask the step. Every name is then typed once more, and the check
     on the copy can compare it with the code only, not with the published
     form.

2. **Is a copy written by hand good enough, when a check on every change
   fails if it differs from the original?** *Recommendation: yes.*

   Each agreed name is written in a published file, and that file is the
   original. The code repeats each name once, as it has since M4, and a check
   that runs on every change fails if the two differ. Your rule says: "Where
   two representations must exist, one is generated from the other, and CI
   fails if the generated copy drifts from its source." The code's copy is
   written by a person, not by a program. The same rule also says it "does
   not ban duplication; it bans unchecked duplication."
   - **Yes:** the names stay kept as they are. This record adds no copy: the
     text handed over is made by the machine from the copy the code already
     holds.
   - **No:** a program must write the code's copy from the published file.
     The engine is not allowed to read a file while it is being built, so
     that needs a change to one of the checks, which only you can approve, or
     a new check on a path that needs your label. Every form the steps share
     would be made again, not only the names.

### For the decider

1. **Does the ruling on #631 cover analyze's remaining enumerations with no
   record?** Recommended: yes, for `Unit`, `Shape`, `ReadAs`, `Use`,
   `Better`, `Condition`, `Order`, `Words`, `Run` and `Unheld`. The other
   answer makes them Structural, and this record then carries them as listed.
2. **For the three states, is the name offered the published `Value`,
   `NotApplicable` and `Unknown`?** Recommended: yes, so that what is offered
   is the published spelling in every set and one test holds it. The other
   answer offers `value`, `not_applicable` and `unknown`, which no published
   file states, and the crate's test must then translate before it compares.
   Store's kept word stays its own on either answer.
3. **Are the three ways a value was set offered, though the contract names
   them only inside a sentence?** Recommended: yes. `SetBy` is declared so
   that its names can be read off it, and the test that finds the three
   words in the sentence compares them with the names offered. A view needs
   them: the views record has a statement's line say "where its amount was
   read".
4. **Is the name made by the macro at compile time, or by a function that
   runs?** Recommended: at compile time, so that a constant can hold it, as
   an entry of analyze's is one, should a later task have an entry read its
   name and type none. The trial shows it can be written. It is the
   implementing task's to choose how, and the names of the two things offered
   are that task's too.
5. **Does store's test list the cases that differ, or is store's word for a
   state and for `absent` left unheld?** Recommended: listed, by name, in the
   test, so that a difference is a line someone wrote.
6. **Is task 5 wanted now?** Recommended: queued after the hand-overs. It
   removes a copy of the rule and two unheld lists, and no view waits on it.
7. **Is the task that owns `crates/contracts/` exclusive though it opens no
   protected path?** Recommended: yes, as M4-06, M4-15 and M5-10 were.

## Consequences

**Easier.**

- The shell record's tasks 3 and 4 can be scoped: a concept, a state, a way,
  a reason and a shape each have one place to be asked.
- A case added to a contract has its name everywhere the moment it is
  declared, and three checks say who has not caught up: the crate's own test,
  the compiler in analyze and in store, and analyze's test of names.
- The views record's test compares its Python table with the contract's own
  spelling, since the catalogue handed over carries it.
- Two of the three copies of the rule can go, and the third stops being
  private to tests.

**Harder.**

- `vfi-contracts` has a public surface beyond its types. A change to how a
  name is made is seen by every reader at once.
- The task on the crate runs alone.
- The shell is handed three names in another case than the rest, unless the
  decider answers question 2 otherwise.

**Expensive to reverse.**

- Once the module hands a name to the shell, a view's Python holds it. A
  later change of a published spelling is a new contract version and a change
  in every view that names the case.
- Store's kept words stay a second spelling of some names for as long as
  schema 2 is read.

**Left as it is.**

- The shell types a name wherever its Python must tell one case from another.
  Nothing makes that copy from the engine's.
- The 28 file names under `registry/concepts/`.

## Enforcement

It applies anchor 3 and the two invariants quoted, and edits none.

**A contract gains a case that a reader does not spell.**

- **The declaration lags the published file, or leads it:** the crate's own
  test, under `tests`. `contracts` holds a published file frozen, so the case
  arrives as a new version.
- **A reader of the offered name:** nothing to fail. It asks, and is given
  the name.
- **Analyze has no sentence for it:** the build, since the match from a case
  to its sentence has no catch-all.
- **Analyze's catalogue has no entry for it:** the test of names, under
  `tests`, from task 3, which walks the whole set the crate gives. Until
  then, nothing.
- **Store has no word for it:** the build.

**Two spellings of one name differ.**

- **The declaration and the published file:** the crate's own test, as today.
- **What is offered and the published file:** the same test, from task 1,
  since it compares what is offered.
- **An entry of analyze's and the offered name:** the test of names, from
  task 3.
- **Store's word and the offered name:** store's test, under `tests`, from
  task 4, but for the cases it lists.
- **A name the shell's Python types and the name handed over:** the shell's
  own tests, under `shell_tests`, for what an invented corpus reaches.

**The module hands over a name no contract and no entry of analyze's
states.**

- **By calling:** it cannot. A name comes from a case, and a case is the
  contract's or analyze's.
- **By typing one:** no gate reads `crates/boundary/src/` for a literal, and
  the crate has no Rust tests. From the shell record's tasks 3 and 4, a test
  under `shell/tests/` can hold that every name of a concept, a reason, a
  shape and a unit in a company handed over is a name the catalogue handed
  over holds. That is this record's to ask of those tasks, and it sees what
  the invented corpus reaches. Past that, review.

**What no gate sees.**

- **That the module called and did not type.** Review, in the diff.
- **That the rule makes the right name for a case no test builds.** The
  crate's tests walk every case of every set, so this is a gap only for a set
  the crate declares and no test compares. `SetBy` is one today, and task 1
  closes it.
- **The shell's Python.** A view that tells cases apart by a typed name is
  held by its own tests and no more.
- **That a kept store written under an earlier schema spells as this one
  does.** Store's record and its versions hold that, not this.
- **The registry's file names.**
- **`ambient`, `literals`, `purity`, `egress` and `secrets`** are untouched: a
  name is a constant and links nothing. *Inferred:* the trial's `const fn`
  names no file, clock or environment, and so would pass `secrets`, which
  reads `vfi-contracts`.

## Sources

No page outside the repository was opened, and no request was sent but to
GitHub: for the claim, for this pull request, and for the files and labels of
#148 and #284.

**Read on `935fd27`,** besides the files named where they are quoted:

- `ANCHORS.md`, `AGENTS.md`, `WORKPLAN.md`, `GOALS.md` at M7, `docs/layout.md`
  under "Contracts", `docs/adr/sources-a-task-can-read.md`,
  `docs/adr/no-key-read-by-the-engine.md` for what `secrets` reads.
- `crates/contracts/src/`, whole for `lib.rs`, and the declarations and tests
  of the three modules; the four published files under `contracts/` for the
  names each states.
- `crates/store/src/encoding.rs`, `local.rs`, `query.rs` and `lib.rs`.
- `crates/analyze/src/catalogue.rs`, `reasons.rs`, `rank.rs`, `rank/table.rs`,
  `concepts.rs`, `words.rs`, `metrics/mod.rs` and `metrics/reading.rs`, each
  in the parts quoted.
- `crates/boundary/src/`, for every name it types, and its manifest.
- `crates/normalize/src/registry.rs`, `rendering.rs` and `settling.rs`, and
  `crates/corpus/src/shortlist.rs` and `bin/pass.rs`, for the names each
  types or makes.
- `scripts/gates.sh`, for `allowed_edges`, the gates' names, `ambient` and
  `contracts`.

**Not found, or not read.**

- No record in which the owner reads "One source of truth per value" for the
  type beside a published file. `docs/layout.md` and the crate state it, and
  the tasks that built it were accepted.
- No sentence of an accepted record that says what `vfi-contracts` may or may
  not offer beyond its types.
- The shell's views were searched for a name compared as text, and none was
  found; they were not read whole.
- What an `Unknown` carries was not read case by case.

## Decision review

By the decider, not the proposer.

- **Authority:** the owner's for each reading of `ANCHORS.md` (the two
  questions under "For the owner"); the decider's for the rest, which is
  Structural for what `vfi-contracts` offers in public and Routine beyond it.
  The owner answered in the session on 2026-12-30: "Accept all for the two
  questions.", to the record's recommendation on each, which was the
  decider's too. This review is merged by the owner, and that merge is the
  signature on the readings.
- **The owner's answers:**
  1. **Yes.** `vfi-boundary`, which is no stage, may take a name a contract
     states from `vfi-contracts`, where it already takes the types. Anchor
     3's "A stage knows the contract on either side of it and nothing else
     about its neighbors" is read of stages, as the owner read it on
     2026-12-28.
  2. **Yes.** A copy written by hand, which a check on every change fails
     where it differs from the published file, meets "One source of truth
     per value". The rule "does not ban duplication; it bans unchecked
     duplication". It is read so for the type beside a published contract,
     as the crate has stood since M4, and no further: a copy that nothing
     compares is still the defect.
- **The decider's answers:**
  1. **Yes.** The ruling on #631 covers `Unit`, `Shape`, `ReadAs`, `Use`,
     `Better`, `Condition`, `Order`, `Words`, `Run` and `Unheld` with no
     record. Analyze alone defines each case, and the catalogue is the
     interface it already offers the one crate that asks.
  2. **Yes.** The three states are offered as published, `Value`,
     `NotApplicable` and `Unknown`. One rule then holds in every set: what
     is offered is what the published file spells, and one test compares
     the two with nothing between. That the shell holds three names in
     another case costs a reader nothing, since no view shows a name.
  3. **Yes.** The three ways a value was set are offered, held by the test
     that finds the three words in the contract's sentence.
  4. **Yes,** at compile time, and how is the implementing task's, with the
     names of the two things offered.
  5. **Yes.** Store's test lists, by name, each case where store's word
     differs from the name offered.
  6. **Yes.** Task 5 is queued after the hand-overs.
  7. **Yes.** The task that owns `crates/contracts/` is exclusive, and opens
     no protected path.
- **Conditions on the tasks:**
  - **Task 1.** No file under `contracts/` changes and no contract's version
    moves. The crate gains no dependency, a proc-macro crate among them, and
    every public item it has on main stands as it is. Each test that
    compares with the published bytes still walks every case of every set,
    now over what is offered; none is narrowed. The pull request names a
    fault planted in scratch for a name made wrongly, in a set of each
    macro and in `SetBy`, and the test that turned red.
  - **Task 1, of the three ways a value was set.** If the contract's
    sentence holds a word more or a word fewer than the three offered, the
    test fails: it compares the sets, and does not only look for each word.
  - **Task 4.** Nothing under `crates/store/schema/` changes and a store
    filled on main opens and reads the same. If a word of store's cannot be
    held without a kept byte moving, the task stops.
  - **The shell record's tasks 3 and 4.** No view shows a reader a name
    offered here: what a reader is shown is the catalogue's plain words. A
    test under `shell/tests/` holds that each name of a concept, a reason, a
    shape and a unit in a company handed over is one the catalogue handed
    over holds, as this record asks of them.
- **Checked:**
  - **The header, the Decision, the six ways weighed and the ways set aside,
    the tier part by part, the tasks, both lists of questions, Consequences
    and Enforcement** were read whole; "What main holds, place by place" by
    its first part.
  - **Against main, by the decider's own reading:**
    `crates/contracts/src/lib.rs` offers `ALL` in public and keeps a case's
    declared name, a set's shapes and the published spelling under
    `#[cfg(test)]`; `contracts/canonical-concepts/v2.toml` names the states
    `Value` and `NotApplicable`; store's `encoding.rs` writes `value`,
    `not_applicable`, `unknown` and `absent`.
  - **The four passages of `ANCHORS.md`** the record quotes stand there as
    quoted, and so do the owner's third and fourth answers in
    `how-the-shell-reaches-the-engine.md`.
  - **That a task on `crates/contracts/` opens no protected path:**
    `.claude/hooks/protected-paths.txt` holds `contracts/` and no path
    under `crates/`, and `.github/workflows/protected-paths.yml` matches
    from the root.
  - **Not checked:** the counts of copies, which are the worker's reading
    and on which no answer rests; the worker's trial of a macro, run outside
    the tree and removed; what an `Unknown` carries case by case; and the
    worker's *inferred* claim that a type written by a program needs a form
    `secrets` refuses, which bears only on the "no" the owner did not give.
    No gate or test was run, the record changing no code.
- **Verdict and why:** accepted as proposed. It is the one way that types no
  name again: every other way adds a copy, or leaves one held to nothing.
  The contracts crate is the only place whose tests read the published
  bytes, so it is the only place a name can be held to them. Nothing a
  figure, a kept store or a published contract rests on moves. The cost is
  a wider public surface on the crate every stage compiles against, which
  is why its task runs alone.
- **What would have changed it:**
  - **A no from the owner to either question.** To the first, analyze or a
    stage repeats each name; to the second, the type is written by a
    program, which opens a gate and is the owner's again.
  - **A published name the rule cannot make.** Then that set takes the
    literal beside its case, the second way weighed, for that set alone.
  - **A word of store's that cannot be held without a kept byte moving.**
    That is a new schema version, on a protected path, with the owner's
    label.
