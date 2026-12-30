# A term of the trade is explained once, in an entry of its own in the catalogue analyze gives; a part that uses the term names that entry, and a view shows the explanation beside the part; which terms have one is the owner's pick

- **Status:** Accepted
- **Authority:** Structural, with each reading of `ANCHORS.md` and of
  `GOALS.md` the owner's, and so is which terms are explained (see "The tier,
  part by part")
- **Proposed:** 2026-12-30, by `M7-52`
- **Decided:** 2026-12-30, by the owner for the six questions under "For
  the owner", and by the decider for the rest, on the owner's word of
  2026-12-28 for a Structural record. The owner's answer to question 6
  departs from the Decision's point 8: see the Decision review
- **Touches:** the catalogue analyze gives, the interface
  `where-the-plain-words-of-a-figure-are-kept.md` (the plain-words record)
  made. It would gain a kind of entry, for a term; a part would gain a way to
  name one; and each entry would say which terms its parts name. Three
  readings of `ANCHORS.md`, of anchor 1, of anchor 5 and of "One source of
  truth per value", and one of `GOALS.md`, each put to the owner. No anchor's
  words, contract, schema, gate, edge, setting, constant, figure or version
  moves. Nothing is implemented, no explanation is written and no term is
  picked.

  **Superseded in part,** in the plain-words record (Structural), under "What
  plain means": "**A term of the trade is explained where it first stands, or
  not used.**" Its second half stands. Its first half would read: a term of
  the trade the owner picked is explained once, in an entry of the catalogue,
  and each part that uses the term names that entry.

  **By addition,** with no sentence removed:
  - the plain-words record's table "One place for each kind of words" would
    gain a row, for a term;
  - `what-each-view-shows-and-how-it-is-laid-out.md` (the views record), its
    rows for view 3 and view 4: each would also show, beside a part, the
    terms that part names and the explanation of each.

  **Checked and left standing:** that the words are kept in analyze and the
  shell types none; the six parts of an entry; `meaning`, word for word; the
  rule on numbers; that a passage quoted is given "as the source's"; the three
  origins of a sentence and the five conditions of that record's review; and
  the views record's rules for a view.

  The rows of `docs/adr/README.md` are placed by the first implementing task.
  This task does not own that file.

## Context

**What asks for it.**

- `sessions/2026-12-30-decider-1.md`, "For the planner": "**Words that are
  true and not plain.** The reviews of #627, #630 and #637 each carry a list
  of finance terms left unexplained. The owner reads the tool to learn
  finance. A task under the plain-words record says where such a term is
  explained once, and the owner picks which."
- The plain-words record, "What plain means": "The reader is the owner, who
  is no finance reader and uses the tool to learn the subject.", and "**A
  term of the trade is explained where it first stands, or not used.** R does
  it: "Equity is the owners' stake in a company: what it owns, less what it
  owes.""
- `GOALS.md`, M7: "Every figure can explain itself in plain words: what it
  measures, how to read a high and a low value, where it misleads, and the
  source it comes from."
- `sessions/2026-12-29-decider-1.md`, of the first words written: "G's words
  were moved as written, and terms of the trade stand in them unexplained."

**Fixed, and not reopened.**

- The plain-words record, its Decision: "The words of a figure, a setting and
  a reason are kept in the engine, in analyze, each beside the one thing it
  describes.", and "The shell shows what the catalogue gives and types no
  word of a figure." The views record's sixth rule: "**It types no word of a
  figure.**"
- The same record: "**`Entry` gains six parts:** a name a person reads, what
  the figure measures, how to read a high figure, how to read a low one,
  where it misleads, and its source.", and "**`meaning` stays as it is.**"
- "A sentence holds no number of its own but zero and one, the two the
  `literals` gate already allows."
- Of a number in a source's words: "**Inside a quotation from the source,**
  given as the source's and cited." `crates/analyze/src/words.rs` holds such
  a passage as "A source's own words, given as the source's, and where they
  stand."
- "**It says what a figure may mean, and never what to do.**"
- The three origins of a sentence, and from that record's review: "The
  decider merges no sentence it could not hold to the place given."
- The views record: "A view lays out, styles and moves. It does not order,
  count, compare, shorten, check or explain."
- `ANCHORS.md`: anchor 1, anchor 5, anchor 6 and "One source of truth per
  value", each quoted where it is read below.

### Why a record, and not a task

**The rule says "where it first stands", and no part stands first for a
reader.**

- The catalogue gives each thing its own parts. In
  `crates/analyze/src/catalogue.rs`, a `Metric` holds `plain_name`,
  `measures`, `high`, `low`, `misleads` and `source`; a `Setting` holds five;
  a reason, a condition or a range holds `said` and `account`.
- A view shows the parts of the one thing a person opened. The views record
  has view 3 show "From the catalogue: the name a person reads, what it
  measures, a high figure, a low figure, where it misleads, the source, and
  `meaning` beneath."
- **Inside one entry a part does stand first.** The parts are shown in one
  order, so a term's first standing there is a place.
- **Across entries none does.** A person may open any figure first. Nothing
  orders the entries for a reader.
- **A sentence in a cell stands alone.** The views record: "A cell shows the
  reason's sentence, which the catalogue keeps "short enough to stand in a
  cell"". It is read before any account is opened.

**What the rule then asks, read to the letter:** an explanation in every
entry a term stands in, at its first standing there, or the term not used.
For the 122 terms gathered below that is 276 explanations. The rule does not
say what holds two explanations of one term to the same words.

**Three kinds of place cannot hold an explanation at all.** Of the 356 places
a term stands in:

- 25 are in a name a person reads, such as the head of a column;
- 9 are in a sentence kept short for a cell;
- 40 are inside a passage quoted, where no word of the tool's can be put.

**Any way out changes the shape of an entry or of a part.** The plain-words
record's tier table has "The six parts an entry gains" as "**Structural,** as
part of that interface. The common-shareholder record calls a change to the
shape "a record of its own"". So a task cannot settle it.

### What an accepted record already says

No accepted record says where a term of the trade is explained once. The
plain-words record's sentence is the only one that speaks of a term, and it
says "where it first stands". The search is under "What was read and run".

**Three kinds of name already have an entry that says what the thing is.**
For a term that is one of these names, the explanation has a home:

| A term that is the name of | Its entry says | By |
| :--- | :--- | :--- |
| A concept of the vocabulary | What the line is | The views record, on the owner's tenth answer: "**Yes, in its own way.** A statement's line says what it is and where its amount was read, and has no "high" or "low"." The index row: "An entry would also say what the line is" |
| A metric | What the figure measures | The plain-words record: "what the figure measures", one of the six parts |
| A setting | Its meaning | `what-analyze-takes-and-returns.md`, as the plain-words record quotes it: "a name and a meaning" |

So this record decides only what is left:

- how a part that uses such a name leads a reader to that entry;
- where a term that is none of the three is explained;
- which terms the owner wants explained at all.

### What main holds, read at `1ec5fd1`

- **`Catalogue` has no entry for a term.** It holds `method_version`,
  `ranking_version`, `shown`, `metrics`, `settings`, `units`, `shapes`,
  `concepts`, `reasons`, `rules`, `conditions`, `price_reasons`,
  `unstated_currencies`, `notes` and `ranking`.
- **A part is finished as runs of three kinds:** `Run::Said`, `Run::Quoted`
  and `Run::Place`. None names a term.
- **A concept's entry holds a name alone.** `Input` has `concept` and
  `plain_name`. What the line is has no place yet, and all 28 names are "not
  yet written".
- **131 parts are written, of 34 entries.** They are the six parts of metrics
  52 to 57, five parts of each of the eleven settings, the sentence and the
  account of two conditions, the six parts of the score and of the share, and
  24 sentences and accounts of a company listed apart, a figure that cannot be
  placed and a range. Every other part says it is not yet written.
- **Which tasks wrote them.** The plain-words record's task 1 is #621. Its
  task 12 is #627, part of its task 6 is #630, its task 13 is #637, and most
  of its task 15 is #641, with one account reworded by #653.
  `sessions/2026-12-30-planner.md` has the rest: "**The plain words' tasks 2
  to 11, 14 and 16.**" are "the next batch's, with the terms each leaves
  going to M7-52's table."
- **No view shows a part yet.** View 3 is not built.
  `crates/boundary/src/said.rs` hands a sentence over run by run, and matches
  the three kinds of run with no catch-all.

**The terms.** 122 stand unexplained in those 131 parts, in 95 of them and in
31 of the 34 entries. 85 were carried by a list in #627, #630, #637 or #641,
and 37 were found by this reading. 10 are a source's own alone, inside a
passage quoted. For 22, some sentence on main already says something of what
the term is. Another 43 stand only in a `meaning`. Both tables are under "For
the owner", beside the question they belong to.

## Decision

**A term of the trade is explained once, in the catalogue analyze gives. A
part that uses the term names the entry that explains it. A view shows the
explanation beside the part.**

1. **One entry for each term the owner picked.** The entry holds the term as
   a person reads it, its explanation, and where the explanation came from.
   It is kept in analyze, in a place of its own for terms: a term describes
   no one figure, setting or reason, so it has no thing to stand beside.
   Nothing else holds it, as the plain-words record has it for every other
   word.
2. **A name the catalogue already explains is not explained twice.** Where a
   term is the name of one concept, one metric or one setting, its
   explanation is that entry's own part: what the line is, what the figure
   measures, the setting's meaning. No entry for a term is made beside it.
3. **A part names the term and does not explain it.** The words of the part
   stay as written. Of those words the part says which entry explains them.
   The writer of the sentence names the entry. Nothing searches a sentence
   for a word.
   - A passage quoted is not cut. The terms it uses are named beside it, and
     its words stay the source's.
   - A part that explains a term in its own words, as R does, hands that
     explanation to the term's entry and names it.
   - A `meaning` is not reworded. The terms it uses are named beside it, if
     the owner picks any (question 1).
4. **The catalogue says, for each entry, which terms its parts name,** each
   once, in the order they first stand there. A sentence finished for one
   reason says the same of itself. So the engine says what stands first, and
   a view is handed a list.
5. **A view shows the explanation beside the part.** In view 3 and view 4,
   under the parts of the thing opened, each term handed is shown with its
   explanation. A cell shows its sentence alone, and the terms of that
   sentence are in the account. The view searches no text, orders nothing and
   types no word. Whether a term is also marked where it stands in the
   sentence, and how quietly, is the look's, which the owner corrects on the
   page of samples.
6. **The owner says one of three things of a term.**
   - **Explain it.** It gains an entry, or is led to the one it names.
   - **Replace it.** The part is reworded so that the term is not used, which
     is the rule's "or not used". A term inside a passage quoted cannot be
     replaced.
   - **Leave it.** The plain-words record's last test is "**The owner
     understands it.**" A term the owner follows needs nothing.

   A term that a later family of words uses and the table lacks is listed at
   the top of that family's pull request, and picked the same way.
7. **Where an explanation's words come from** depends on what the term is.

   | The term is | Its explanation is | Never |
   | :--- | :--- | :--- |
   | The name of a concept, a metric or a setting | That entry's own part, with the origin its own task gives it | A second text |
   | A term of the trade in general use | From an accepted record that explains it, or from a source opened in the run that writes it, by `sources-a-task-can-read.md` | The tool's own, or from memory |
   | A turn of phrase of the tool's own | The tool's own, and said to be: what follows from the definition the phrase stands for | Given as the trade's |

   **Where no record and no source that can be opened explains a term of the
   trade, no explanation is written.** The term is replaced. Where it is a
   source's own, inside a passage quoted, its entry says in words that the
   tool has no explanation it can give a source for. This is the third
   condition of the plain-words record's review, kept for a term: "A reader
   is told the tool does not know."
8. **Who writes it, and who reads it.** A task writes each explanation, with
   its origin in a comment beside it and in a list at the top of the pull
   request. The decider holds each to its origin. **The owner reads each
   explanation before it merges.** This is more than the owner's seventh
   answer in the plain-words record asks of a family's sentences: "Each batch
   lists its sentences plainly at the top of its pull request. The owner may
   ask for a change at any time, and no wording waits for the owner's
   signature." That answer stands for a family's sentences. Whether an
   explanation waits is put to the owner (question 6).
9. **An explanation is a part like any other.** It is held to "What plain
   means", holds no number of its own but zero and one, holds no name from
   the code, and says "what a figure may mean, and never what to do". It is
   finished by the function that finishes every part. Where it uses another
   picked term it names that term, and no two entries name each other in a
   circle.
10. **Nothing a figure is worked out from moves.** Naming a term changes no
    word a reader is shown and no outcome, so by the plain-words record's
    "What a change of a word moves" no version, contract or stored result
    moves.

**Not decided here:** which terms are explained, which is the owner's; the
words of any explanation; the names of the new parts in code and the file the
terms are kept in, which are the implementing task's; how a term is marked in
a sentence, which is the look's; and whether a page lists every term, which
is the owner's (question 2).

### Where the anchors stand

- **Anchor 1,** "The shell holds no analysis logic and never touches raw
  filings — it reads engine output and nothing else." The explanation is
  engine output, and the view shows it. Whether an explanation typed under
  `shell/` would break the anchor is the owner's (question 5).
- **Anchor 5,** "Every value in the proof must be traceable to a source."
  Whether an explanation is such a value is the owner's (question 3). The
  Decision is written as if it were: no explanation without an origin.
- **"One source of truth per value."** One entry is one source. Whether two
  explanations of one term would break the invariant is the owner's
  (question 4).
- **Anchor 6,** "AI annotates; it never computes." No new reading is asked.
  The owner's fourth answer in the plain-words record already covers
  "Sentences written ahead of time, the same for every company, checked
  against where each came from and kept with the method". An explanation
  here is each of those four things. One made for a reader when asked would
  not be, and is set aside under Alternatives.

## Alternatives

Six ways were weighed. The third is chosen. Where a count is given, it is of
the 122 terms in the 131 parts written at `1ec5fd1`.

| Way | Where the explanation lives | How many times a term is explained | What holds two explanations of one term together | What a view must do that it does not do now | Does a part read whole when shown alone? | What it costs each family still unwritten |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **1. In the part, typed each time** | In analyze, in each part's own words | Once in every entry it stands in: 276 | Nothing. Two sentences worded for two places cannot be compared by a test. Review | Nothing | Yes, where one fits. Not in a name, a cell or a passage quoted | It writes every explanation it needs again, each with an origin, and the owner reads one term many times |
| **2. In the part, filled in each time from one definition** | In analyze, one entry, written into each part by the catalogue | Once | It is one text. This is the anchor's "one is generated from the other" | Nothing | Yes, and at a cost: `S10r` would carry 20 explanations and `R1m` 13. Not in a name, a cell or a passage quoted | It names each term, as in way 3 |
| **3. One entry; a part names it; the view shows it beside** (chosen) | In analyze, one entry | Once, and not at all where the term names a concept, a metric or a setting | There is one | Show, under the parts, the terms it is handed with their explanations | The sentence reads as written. The explanation is beneath it, and for a cell it is in the account | It names each picked term where it uses one, and lists any new one for the owner |
| **4. A page of terms, typed in the view** | Under `shell/` | Once | Nothing ties the page to a part, and no gate reads a sentence under `shell/` | A seventh view, with words of its own | The part is unchanged. The reader leaves it to look a word up | Nothing in analyze. Someone adds to the page by hand |
| **5. A page of terms from the catalogue, and a part names nothing** | In analyze, one entry | Once | There is one | A seventh view, or a part of one | The part is unchanged. Nothing tells the reader which words have an explanation | Nothing. No test can hold that a term a part uses has an entry |
| **6. The term not used, every part reworded** | Nowhere | Never | Nothing to hold | Nothing | Yes | It rewords each sentence it moves from a record, and each rewording needs an origin and a reader |

**Which ways change a shape.** Ways 1, 4 and 6 change none: the catalogue,
a part and what the module hands over stay as they are. Ways 2, 3 and 5 give
the catalogue a kind of entry, and ways 2 and 3 give a part a way to name
one. Each of those is Structural, by the plain-words record's tier table, as
"The tier, part by part" argues.

**Why not way 1.** It is the rule as written, and it gives 276 explanations
where 122 would do. Nothing holds them equal. `ANCHORS.md` has "This does not
ban duplication; it bans unchecked duplication", and this is unchecked
(question 4). It meets anchor 1, since the words stay in the engine.

**Why not way 2.** It keeps one source and makes a part read whole. But a
part then grows with every term it uses, and the engine would decide where in
a sentence an explanation is put, which is the look's. It cannot serve a
name, a cell or a passage quoted, so a second way would still be needed for
74 of the 356 places.

**Why not way 4.** It is what is decided against. The plain-words record:
"The shell shows what the catalogue gives and types no word of a figure." The
views record: a view does not "explain". An explanation under `shell/` has no
origin anyone holds it to, and "**None reads a sentence.**" there, by the
plain-words record's own count of the shell's gates. A second shell would
need the words again. It strains anchor 1 and does not meet anchor 5 as the
owner already read it for a number in a sentence.

**Why not way 5 alone.** It keeps one source in the right place and loses the
link. A reader new to the subject does not know which word to look up. It can
be added to way 3 at the cost of a view (question 2). The views record opens
its Decision with "The window has six views", so a seventh would add to that
sentence, in a record or in this one's review.

**Why not way 6 alone.** The owner "uses the tool to learn the subject", and
a word never used is never learned. Ten of the terms stand only in a passage
quoted, which is not reworded. A method's own name cannot be avoided where a
setting is named for it, as four are for the discounted cash flow. Way 6
stays, as the rule's "or not used", for each term the owner asks to have
replaced.

**Inside way 3: the catalogue finds a term by searching the words.** Then no
writer names anything. Rejected, because one word has two senses in the parts
on main, and a search cannot tell them apart:

- "share" is a part of a company's stock, and in `R2n` it is "Share of the
  other companies beaten";
- "yield" is what a bond pays in `54w` and what a dividend pays in `S10w`;
- "real" is said of a rate in `S5r`, and `Cna` has "would sort below every
  real one";
- "split" is a split of shares in `52m`, and `R2w` has "a tie is split evenly
  between them".

A wrong link would teach the owner the wrong meaning, and it would look
right.

**Set aside without weighing.**

- **An explanation made by a model when a reader asks.** `GOALS.md`:
  "Deferred — AI annotation", "Not built now."
- **A link to a page outside the tool.** A figure would not explain itself,
  and `ANCHORS.md` has "Local desktop application. No web".
- **The accepted records alone.** The plain-words record already rejected it
  for a figure's words: "It does not meet M7."

## The tier, part by part

| Part | Tier, and whose |
| :--- | :--- |
| Each reading of `ANCHORS.md` (questions 3, 4 and 5) and of `GOALS.md` (question 2) | **The owner's,** whatever the tier |
| Which terms are explained, replaced or left (question 1), and when the owner reads an explanation (question 6) | **The owner's.** The plain-words record has whether words are plain as the owner's |
| A kind of entry the catalogue gains, for a term | **Structural.** The plain-words record's tier table has "The catalogue analyze gives: a new public interface" as "**Structural:** "new interfaces"", and a part an entry gains as "**Structural,** as part of that interface" |
| What a part gains: a way to name a term, and for each entry the terms its parts name | **Structural,** by the same two rows. It changes the shape of a part, of an entry and of what the catalogue hands over |
| What a concept's entry gains is not this record's. The views record gave it "what the line is" | **None here** |
| The plain-words record's sentence on a term, superseded in part | **Structural,** the tier of that record. Named in the Touches line |
| What view 3 and view 4 gain | **Routine.** The views record's tier table has "Which views there are, what each shows, the look and its one file, the rules a view keeps" as "**Routine:**" |
| A seventh view, only if the owner asks for a page of terms | **Routine,** by the same row, and it adds to "The window has six views" |
| What `vfi_boundary` hands over | **Structural,** as the shell record has "The interface: operations, plain values, jobs, states". No contract: the plain-words record has "The list of what the boundary offers" gain "Only a new part" |
| A field of a contract, the storage schema, a version | **None.** No word is in any of them |
| The tests under Enforcement | **Routine.** Each is found by a gate that exists, `tests` or `shell_tests`, and neither gate changes |

No anchor's words change and no gate is weakened or removed, so nothing here
is Constitutional. No task below opens a protected path.

## The implementing tasks, in order

None is queued here. None is exclusive.

1. **The entry for a term, and the way a part names one.**
   - **Owns:** `crates/analyze/src/words.rs`,
     `crates/analyze/src/catalogue.rs`, a new file under
     `crates/analyze/src/` for the terms, what reads a run in
     `crates/boundary/` and in the shell's tests of it, and
     `docs/adr/README.md` for the rows.
   - It makes an entry for each term the owner picked, each "not yet
     written", and the tests under Enforcement. It writes no explanation and
     changes no word a reader is shown.
   - **Follows:** this record's review, with the owner's picks. It is never
     in flight with a task that owns `words.rs` or `catalogue.rs`, which
     M7-48 does today.
2. **The explanations,** one task for each group of terms that one origin
   serves, as the planner groups them by the copy it opened. Each owns the
   terms it writes. Each lists its explanations plainly at the top of its
   pull request, and the owner reads them before it merges.
   - **Follows:** task 1.
3. **The parts already written name their terms,** one task for each family
   that is merged, owning the files that family's task owned:
   - Graham's four figures, his setting and the two conditions (#627);
   - the two counts of years of rises (#630);
   - the ten other settings (#637), after M7-50, which owns two of their
     files;
   - the ranking's words (#641 and #653), after M7-48, which owns `rank.rs`.

   Each changes no word a reader is shown, but where the owner asked for a
   term to be replaced. Each such rewording is shown beside the old words and
   given its origin.
   - **Follows:** task 1. The four can run beside one another and beside
     task 2.
4. **The hand-over.** The shell record's task 4, "The catalogues", hands
   over what the catalogue gives, the terms among it. If that task is built
   before task 1 here, a small task on `crates/boundary/` adds them.
5. **The views.** The views record's task 4, "View 3, a figure's account",
   and its task 5, view 4, show the terms they are handed. The test of view 3
   under Enforcement comes with it.
6. **The last state.** The plain-words record's task 17 removes "not yet
   written". It follows task 2 here as well, so that a picked term without
   its explanation does not build.

**Against the plain-words record's tasks still unbuilt,** which are 2 to 11,
14 and 16, the rest of 6 and of 15, and 17:

- **None of them waits for this record.** A family's task owns the files the
  planner gives it, and can run beside task 1 where none of them is
  `words.rs` or `catalogue.rs`. Where one is, as for M7-48 and for that record's
  task 17, which owns `crates/analyze/` whole, the planner
  orders the two.
- **Until this is decided, a task that writes a family's words does as the
  merged ones did.** It moves or writes the words as their origin has them.
  It explains a term in a part only where its origin does. It names nothing
  and makes no entry. It lists the terms left unexplained at the top of its
  pull request, by entry and part, for the owner.
- **After task 1,** such a task names each picked term where it uses one, and
  still lists a term the catalogue has no entry for.
- **Each family written before task 1 costs one more pass over its files,**
  of the kind in task 3. That is four today, and one more for each family
  merged before task 1.

**Against the shell record's task 4, "The catalogues".** It follows task 1
here if this record is accepted first, "so each handing over is written
once", as that record says of its own order. If it is built first, see task 4
above. `sessions/2026-12-30-planner.md` has that task waiting on M7-46's
record in any case.

## For the owner

The sentences the tool shows beside a figure use the words of finance. Some
of those words are never explained, because each sentence was written to be
true first. Four batches of sentences are in the tool, and the reviewer of
each made a list of such words for you. This record puts the four lists in
one table, adds the words a fresh reading found, and asks where the
explanation of a word should live.

**What you would see, under each way.** Take a made-up word, *quorl*, and a
made-up sentence that uses it: "A company with a high quorl can keep paying
its dividend through a bad year." *The word is invented, and so is the
sentence. No real term is explained anywhere in this record.*

| Way | What you see | What it costs |
| :--- | :--- | :--- |
| **One explanation, shown beneath** (recommended) | The sentence as written. Beneath the sentences about that figure, a short list: **quorl**, then one or two sentences saying what it is, and where they came from. The same explanation is beneath every figure whose sentences use the word | The explanation is a glance away, not inside the sentence. Each batch of sentences must mark the words it uses |
| **Explained inside the sentence, every time** | "A company with a high quorl, [what a quorl is], can keep paying its dividend through a bad year." And again in the next sentence that uses it, in other words | The same word is explained many times, 276 times for the words in the table. Nothing keeps the explanations saying the same thing. A column's heading cannot hold one |
| **A separate page of words** | The sentence as written. To learn the word you go to a page that lists every word | You have to know which words to look up. Nothing in the sentence tells you |
| **The word never used** | "A company with [the same thing said in everyday words] can keep paying its dividend through a bad year." | You never meet the word. Words inside a quoted passage cannot be changed, and some methods have no other name |

**Recommendation: one explanation for each word, shown beneath the sentences
that use it.** You pick the words. For each you may say: explain it, replace
it with plainer words, or leave it because you know it.

**Questions for you.**

1. **Which words do you want explained, replaced or left?** The first table
   below has 122, each with a sentence it stands in. The second has 43 more
   that stand only in the formula in words under a figure. *No recommendation
   is made word by word.* A word you do not mark is left as it is.
   - *If you pick from the second table too:* those words gain an
     explanation beneath the formula. The formula itself is not reworded,
     since records you accepted fix its words.
   - *If you pick from the first only:* the formulas stay as they are, with
     their words unexplained.
2. **Your goal says "Every figure can explain itself in plain words". If a
   sentence uses a finance word, is it enough that the word is explained just
   beneath, and not inside the sentence?** *Recommendation: yes.*
   - *Yes:* as the first row of the table above.
   - *No, inside the sentence:* as the second row.
   - *Also a page of every word:* you can read all the words in one place. It
     is one more view to build, and can be added later.
3. **Your rule says "Every value in the proof must be traceable to a source".
   Must an explanation of a finance word also say where it came from?**
   *Recommendation: yes.* You learn the subject from these sentences, so one
   that sounds right and is wrong does the most harm here.
   - *Yes:* each explanation comes from a record you accepted or from a
     source the agent opened and names. Where none can be opened, the word is
     replaced and not explained.
   - *No:* every word can be explained, from what the agent takes to be
     common knowledge. Nobody can check such a sentence against anything.
4. **Your rule says "One source of truth per value". If a word is used
   beside many figures, must it have exactly one explanation?**
   *Recommendation: yes.*
   - *Yes:* one explanation, shown wherever the word is used. Improve it once
     and it is improved everywhere.
   - *No:* each batch may explain the word in its own way. Two explanations
     of one word can come to disagree, and nothing would say so.
5. **Your rule says the window "holds no analysis logic". May an explanation
   of a finance word be typed in the window's own files?** *Recommendation:
   no.* You already answered that a sentence saying how a figure is read is
   kept with the engine. An explanation of a word in that sentence belongs
   with it.
   - *No:* all the words you are shown about a figure stay in one place, with
     where each came from.
   - *Yes:* a page of words could be written quickly. Nothing would check it,
     and it would have to be written again for any other window.
6. **Do you want to read each explanation before it goes into the tool?**
   *Recommendation: yes.* For the sentences so far you chose that nothing
   waits for you. Explanations are fewer, they are what you learn from, and
   only you can say whether one is plain.
   - *Yes:* a batch of explanations waits until you have read it.
   - *No:* as now. Each batch is listed for you, and you ask for a change
     when you find one unclear.

### The terms, for question 1

**How to read the first table.**

- **Term, as written.** The words as a part has them. Two forms of one term
  share a row.
- **Stands in.** Every written part the term stands in. A code is an entry
  and a part.

  | Code | The catalogue's entry | Its words stand in, under `crates/analyze/src/` |
  | :--- | :--- | :--- |
  | `52` | The metric `dividend_per_share_increase_years` | `metrics/dividend_per_share_increase_years.rs` |
  | `53` | The metric `earnings_per_share_increase_years` | `metrics/earnings_per_share_increase_years.rs` |
  | `54` | The metric `graham_earnings_buying_point` | `metrics/graham_earnings_buying_point.rs` |
  | `55` | The metric `price_to_graham_earnings_buying_point` | `metrics/price_to_graham_earnings_buying_point.rs` |
  | `56` | The metric `graham_working_capital_buying_point` | `metrics/graham_working_capital_buying_point.rs` |
  | `57` | The metric `price_to_graham_working_capital_buying_point` | `metrics/price_to_graham_working_capital_buying_point.rs` |
  | `S1` | The setting `dividend_streak_years` | `settings/dividend_streak.rs` |
  | `S2` to `S5` | The settings `discounted_cash_flow_discount_rate`, `discounted_cash_flow_growth_rate`, `discounted_cash_flow_years` and `discounted_cash_flow_terminal_growth_rate` | `settings/discounted_cash_flow.rs` |
  | `S6` | The setting `dividend_growth_years` | `settings/dividend_growth_rate.rs` |
  | `S7` to `S9` | The settings `dividend_discount_required_return`, `dividend_discount_growth_rate` and `dividend_discount_base_years` | `settings/dividend_discount.rs` |
  | `S10` | The setting `relative_dividend_yield_years` | `settings/relative_dividend_yield.rs` |
  | `S11` | The setting `graham_aaa_bond_yield` | `settings/graham.rs` |
  | `Cz`, `Cn` | The conditions `zero_working_capital` and `negative_working_capital` | `metrics/graham_working_capital_buying_point.rs` |
  | `R1`, `R2` | The ranking's score, and a criterion's share | `rank.rs` |
  | `A1` to `A3` | A company listed apart: `no_year`, `out_of_date`, `struck` | `rank.rs` |
  | `W1` to `W7` | A figure that cannot be placed: `absent`, `not_held`, `no_instant`, `outside_range`, `not_a_figure`, `other_valuation_date`, `never_priced` | `rank.rs` |
  | `G1` to `G3` | A range: `any`, `at_zero_or_above`, `above_zero` | `rank/table.rs` |

  The letter after an entry is the part: `n` the name a person reads, `w`
  what it measures or what a setting is, `h` a high figure, `l` a low figure,
  `m` where it misleads, `s` the source, `u` a setting's unit, `r` the
  reason for a preset, `c` the sentence for a cell, `a` the longer account.
- **A sentence it stands in.** The first, in the catalogue's order, taken
  from the tool's own words where the term stands in them. It is quoted as
  the catalogue gives it, with every number filled in. For a term that is a
  source's own alone, the passage quoted is given.
- **A source's own?** Whether the term stands inside a passage quoted, which
  stays as its source has it.
- **Listed by.** `#627` is the list in the review of #627, and `#627b` the
  one in that pull request's body. `#630` and `#637` are the lists in those
  pull requests' bodies, which their reviews hand on to the owner. `#641` is
  the list in that pull request's body. "This reading" is a term no list
  carried.
- **Explained on main?** Whether any sentence a reader is shown says
  something of what the term is, quoted. Where the column says "form", that
  is a figure's `meaning`, which is shown beneath the parts and is not held
  to be plain. Whether a sentence explains is this reading's judgment, and is
  *inferred*.

| Term, as written | Stands in | A sentence it stands in | A source's own? | Listed by | Explained on main? |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **The accounts** | | | | | |
| annual report | `R1w` `A2c` | `R1w`: "The figures come from each company's most recent annual report." | No | #641 | No |
| accounts | `R1m` | `R1m`: "No fact in a company's accounts says that." | No | #641 | No |
| filing, filings; filed | `53m` `S1r` `S3r` `S6r` `S7r` `S9r` `S10r` `W1a` `G3a` | `53m`: "Splits and businesses discontinued are restated only for the years later filings quote, so the comparison at that boundary can be wrong in either direction." | No | #630, #641 | No |
| balance sheet | `56m` | `56m`: "A quarter's balance sheet can differ from the year's, with seasonal inventory." | No | this reading | No |
| current assets | `56w` `56h` `56m` `57w` `Cnc` `Cna` `Czc` | `56w`: "2/3 of what the filer would have left per share if its current assets became cash and paid its current liabilities." | No | this reading | In part, and only in a form: the `meaning` of 7, "what the business expects to turn into cash within a year" |
| current liabilities | `56w` `57w` `Cnc` `Cna` `Czc` | `56w`: "2/3 of what the filer would have left per share if its current assets became cash and paid its current liabilities." | No | this reading | In part: `56h`, "what is due within a year"; the `meaning` of 7, "for each unit it owes within one" |
| current subtotals | `56m` | `56m`: "There is no figure for banks, insurers, investment companies and REITs, for which the tool reads no current subtotals." | No | #627b | No |
| working capital | `56n` `56m` `56s` `57n` `57w` `57h` `57m` `57s` `S2r` `S7r` `Cnc` `Czc` | `56n`: "Graham's working capital buying point" | Also, quoted in `56s` `57w` `57s` `S2r` `S7r` | this reading; #637, as a source's own | In part: `56w`, "what the filer would have left per share if its current assets became cash and paid its current liabilities"; `Czc`, "Current assets equal current liabilities, so working capital is zero." |
| inventory; seasonal inventory | `56m` | `56m`: "Current assets are at book: inventory and receivables may fetch less." | No | #627 | No |
| receivables | `56m` | `56m`: "Current assets are at book: inventory and receivables may fetch less." | No | #627, #627b | No |
| at book | `56m` | `56m`: "Current assets are at book: inventory and receivables may fetch less." | No | #627, #627b | No |
| long-term debt | `56m` | `56m`: "Long-term debt and preferred stock are not subtracted, so a filer whose lenders are owed more than its working capital can show a high point." | No | this reading | No |
| debt, debts | `R1m` `G2a` | `R1m`: "Giving debt more weight than profit says that debt matters more to you." | No | #641 | In part, and only in a form: the `meaning` of 5, "the borrowing the business carries" |
| debt-to-equity | `R1m` `G2a` | `R1m`: "A company with debts larger than everything it owns shows a negative debt-to-equity figure." | No | #641 | Only in the form of the figure it names: the `meaning` of 5, "the borrowing the business carries for each unit of its owners' claim" |
| lenders | `56m` | `56m`: "Long-term debt and preferred stock are not subtracted, so a filer whose lenders are owed more than its working capital can show a high point." | No | this reading | No |
| preferred stock | `56m` | `56m`: "Long-term debt and preferred stock are not subtracted, so a filer whose lenders are owed more than its working capital can show a high point." | No | #627 | No |
| plant | `57h` | `57h`: "Most filers are far above Graham's buying point, and a high figure does not mean overpriced: a business whose value is in its plant, brands or people holds little working capital." | No | this reading | No |
| revenue | `G1a` | `G1a`: "A margin over a revenue below zero reads the wrong way, and nothing marks it." | No | #641 | No |
| margin | `G1a` | `G1a`: "A margin over a revenue below zero reads the wrong way, and nothing marks it." | No | #641 | Only in the form of a figure it names: the `meaning` of 3, "the fraction of each unit of revenue left as profit once every cost, interest and tax is met" |
| profit | `R1m` | `R1m`: "Giving debt more weight than profit says that debt matters more to you." | No | #641 | No |
| a loss; losing money | `53m` `54m` `56m` `R1m` `G3a` | `53m`: "A loss that narrows counts as improvement." | No | this reading | No |
| earnings | `53n` `53l` `53s` `54n` `54w` `54m` `55n` `55w` `55m` `S11w` | `53n`: "Earnings improvement in 12 years" | Also, quoted in `53s` | this reading | No |
| earnings per share | `53w` `53h` `53m` `54h` | `53w`: "In how many of the last 12 fiscal years diluted earnings per share, from continuing operations, were higher than the year before." | No | #630, with "diluted" | No |
| diluted | `53w` | `53w`: "In how many of the last 12 fiscal years diluted earnings per share, from continuing operations, were higher than the year before." | No | #630 | No |
| continuing operations | `53w` | `53w`: "In how many of the last 12 fiscal years diluted earnings per share, from continuing operations, were higher than the year before." | No | #630 | No |
| businesses discontinued | `53m` | `53m`: "Splits and businesses discontinued are restated only for the years later filings quote, so the comparison at that boundary can be wrong in either direction." | No | #630 | No |
| a one-time gain; a one-off sale or loss | `54m` `R1m` | `54m`: "A one-time gain raises it, and a peak year of a cyclical business raises it just before earnings fall." | No | this reading | No |
| restated | `53m` | `53m`: "Splits and businesses discontinued are restated only for the years later filings quote, so the comparison at that boundary can be wrong in either direction." | No | #630 | No |
| as reported | `54m` | `54m`: "It is one year, as reported." | No | this reading | No |
| free cash flow | `G3a` | `G3a`: "Below zero is a dividend paid out of a loss or out of a negative free cash flow." | No | #641 | In part, and only in a form: the `meaning` of 11, "the cash the business generated after investing in itself" |
| liquidity | `R1m` | `R1m`: "A shop and a utility have different normal debt and liquidity." | No | #641 | No |
| capital | `S2w` `S2r` | `S2w`: "The annual rate each year's flow and the terminal value are discounted at, the return required of the capital the flow serves." | No | this reading | No |
| capital expenditures | `S2r` `S7r` | `S2r`, the passage quoted: “estimating capital expenditures and working capital for a bank, an investment bank or an insurance company is difficult to do.” | Yes, and only | #637, as a source's own | No |
| **Dividends** | | | | | |
| dividend | `52n` `52h` `52l` `52m` `53l` `S1r` `S8w` `S8r` `G3a` | `52n`: "Dividend raises in 12 years" | No | #641 | No |
| dividend per share | `52w` | `52w`: "In how many of the last 12 fiscal years the company declared more dividend per share than the year before." | No | #630 | No |
| declared | `52w` `52m` | `52w`: "In how many of the last 12 fiscal years the company declared more dividend per share than the year before." | No | #630 | No |
| the board, boards | `52h` | `52h`: "A high figure means the board raised the dividend in most years, through good years and bad." | No | #630 | No |
| special dividend | `52m` `S6r` `S9r` `S10r` | `52m`: "A special dividend counts as a raise in its year, and the year after reads as a cut." | No | #630, #637 | No |
| a raise, to raise (a dividend) | `52n` `52h` `52m` `S6r` | `52n`: "Dividend raises in 12 years" | No | this reading | In part: what the figure counts as one: `52w`, "declared more dividend per share than the year before" |
| skipped raise | `S6r` | `S6r`: "5 annual steps hold 5 dividend decisions, so one year's special dividend or one skipped raise moves the rate through one step of 5 rather than through the whole rate." | No | #637 | No |
| a cut (of a dividend) | `52l` `52m` `S1r` | `52l`: "A low figure means the dividend was flat, cut, irregular or new." | No | this reading | No |
| dividend decisions | `S6r` `S9r` | `S6r`: "5 annual steps hold 5 dividend decisions, so one year's special dividend or one skipped raise moves the rate through one step of 5 rather than through the whole rate." | No | #637 | No |
| consecutive paying years | `S1w` | `S1w`: "How many consecutive paying years, ending at the year the streak is computed at, the dividend streak counts to at most." | No | #637 | No |
| payout | `52m` `G3a` | `52m`: "Payout and coverage do." | No | #630, #641 | Only in the form of a figure it names: the `meaning` of 10, "the fraction of the period's profit paid out in cash to shareholders of every class" |
| coverage | `52m` | `52m`: "Payout and coverage do." | No | #630 | Only in the form of a figure it names: the `meaning` of 12, "the times the period's profit covers the cash paid to shareholders of every class" |
| the growth rate (of a dividend); dividend growth rate | `52m` `S4r` `S6w` `S9r` `S10r` | `52m`: "The growth rate shows size." | No | #630 | Only in the form of the figure it names: the `meaning` of 26, "The compound rate per year at which the dividend declared per common share grew" |
| dividend streak | `S1n` `S1w` | `S1n`: "Dividend streak years" | No | this reading | Only in the form of the figure it names: the `meaning` of 23, "The number of consecutive years, ending at this year, whose dividend declared per common share is above zero" |
| base dividend; the base | `S8w` `S9n` `S9w` `S9r` `S10r` | `S8w`: "The annual rate the dividend grows at for ever, from the base." | No | #637 | No |
| yield; current yield; relative dividend yield (of a dividend) | `S10n` `S10w` `S10r` | `S10n`: "Relative dividend yield years" | Also, quoted in `S10r` | #637 | Only in the form of a figure it names: the `meaning` of 33, "The dividends declared per common share for a year, regular and special together, over the unadjusted close at the valuation date." |
| **Shares, prices and bonds** | | | | | |
| share, per share, shares | `52w` `53w` `53h` `53m` `53s` `54w` `54h` `54l` `55w` `56w` `56h` `56l` `57w` `S7w` | `52w`: "In how many of the last 12 fiscal years the company declared more dividend per share than the year before." | No | this reading | No |
| share price; price per share | `54w` `W6c` `W7c` | `54w`: "The highest price per share Graham's earnings rule pays for this year's earnings, at the yield set." | No | #641 | No |
| stock, stocks | `56s` `57w` `57m` `57s` `S11w` | `57m`: "One stock this cheap may be cheap for a reason the figure cannot see; the claim is about that many bought together." | Also, quoted in `56s` `57w` `57s` | this reading | No |
| buying back shares | `53m` | `53m`: "Buying back shares raises earnings per share without the business earning more." | No | #630 | No |
| split; forward split; reverse split | `52m` `53m` `S10r` | `52m`: "A forward split can hide a raise, and a reverse split can show one that never happened." | No | #630, #637 | No |
| split exposure | `S10r` | `S10r`: "Each further year widens the split exposure: a split dated after the earliest past period end read makes the figure absent, so a longer window makes more filers absent, for longer." | No | #637 | In part: `S10r`, "a split dated after the earliest past period end read makes the figure absent" |
| price/earnings ratio | `55w` `55h` | `55w`: "Today's price as a multiple of Graham's earnings buying point, which is the price/earnings ratio over the most Graham pays." | No | #627 | Only in the form of the figure it names: the `meaning` of 29, "The unadjusted close at the valuation date over diluted earnings per common share for a year, as the filer reports it." |
| multiple (and the source's "multiplier") | `54w` `54s` `55w` `55s` `57w` | `54w`: "At the preset yield of 0.08, where the multiple is 7, an invented year's earnings of $2 a share give a buying point of $14.0." | Also, quoted in `54s` `55s` | this reading | No |
| yield (of a bond) | `54w` `54h` `54m` `55w` `55h` `S11n` `S11w` `S11r` | `54w`: "The highest price per share Graham's earnings rule pays for this year's earnings, at the yield set." | No | #627 | Yes, of the AAA bond yield, in the setting's own entry: `S11w`, "What the safest corporate bonds pay a year." |
| bond; corporate bonds | `54m` `S11n` `S11w` `S11r` | `54m`: "A filer reporting in another currency is set against a United States bond yield." | No | this reading | No |
| AAA | `54s` `55s` `S11n` `S11r` | `S11n`: "AAA bond yield" | Also, quoted in `54s` `55s` | this reading | In part: `S11w`, "the safest corporate bonds" |
| interest rate | `54s` `55s` | `54s`, the passage quoted: “So typically my buying point would be double the current AAA interest rate with a maximum multiplier between 10 and 7.” | Yes, and only | this reading | No |
| equity (in "equity investors", "a flow to equity") | `S7w` `S7r` | `S7w`: "The annual rate equity investors require of the share, which the perpetuity is divided by after the growth rate is taken from it." | No | this reading | In part, and only in a form: the `meaning` of 17, "its owners' claim" |
| undervaluation | `57m` | `57m`, the passage quoted: “a dependable indication of group undervaluation” | Yes, and only | this reading | No |
| **Valuation and rates** | | | | | |
| discounted cash flow | `S2n` `S2r` `S3n` `S4n` `S5n` `S7r` `S8r` | `S2n`: "Discounted cash flow discount rate" | No | this reading | No |
| flow; base flow; a flow to equity; a flow to the firm | `S2w` `S3w` `S5w` `S7r` `S8r` | `S2w`: "The annual rate each year's flow and the terminal value are discounted at, the return required of the capital the flow serves." | No | #637 | No |
| discounted, discounts (said of a flow) | `S2w` `S7r` | `S2w`: "The annual rate each year's flow and the terminal value are discounted at, the return required of the capital the flow serves." | No | #637 | No |
| discount rate | `S2n` `S5r` | `S2n`: "Discounted cash flow discount rate" | No | #637 | Yes, in the setting's own entry, in other terms of the trade: `S2w`, "The annual rate each year's flow and the terminal value are discounted at, the return required of the capital the flow serves." |
| required return; the return required | `S2w` `S7n` `S8r` | `S2w`: "The annual rate each year's flow and the terminal value are discounted at, the return required of the capital the flow serves." | No | #637 | Yes, in the setting's own entry, in other terms of the trade: `S7w`, "The annual rate equity investors require of the share" |
| terminal value | `S2w` | `S2w`: "The annual rate each year's flow and the terminal value are discounted at, the return required of the capital the flow serves." | No | #637 | No |
| terminal growth rate; the terminal rate | `S3r` `S5n` `S8r` | `S3r`: "Its preset, 0.02, is the terminal growth rate's preset." | No | this reading | Yes, in the setting's own entry: `S5w`, "The annual rate the flow grows at for ever after the forecast." |
| perpetuity | `S3r` `S4w` `S5r` `S7w` | `S3r`: "A preset above the terminal rate would credit every filer with growth it has not shown, so the preset assumes none, and the forecast grows at the rate the perpetuity does." | No | #637 | No |
| forecast | `S3n` `S3w` `S3r` `S4n` `S4w` `S4r` `S5w` `S8r` `R1m` | `S3n`: "Discounted cash flow growth rate over the forecast" | No | #637, #641 | No |
| excess growth | `S3r` `S4r` | `S3r`: "No source fixes a filer's excess growth, and the filings state a past, not a forecast." | No | #637 | No |
| cost of capital | `S2r` `S2s` `S7r` | `S2r`: "Its preset, 0.0772, is the cost of capital of the United States market outside financial firms." | Also, quoted in `S2s` | #637 | No |
| cost of equity | `S7r` `S7s` | `S7r`: "Its preset, 0.0802, is the cost of equity of the United States market, financial firms included." | Also, quoted in `S7s` | #637 | No |
| beta | `S7r` | `S7r`: "It is the market's rate, not the filer's: no filing carries the beta, riskless rate and risk premium a filer's own would be built from." | No | #637 | No |
| riskless rate | `S7r` | `S7r`: "It is the market's rate, not the filer's: no filing carries the beta, riskless rate and risk premium a filer's own would be built from." | No | #637 | No |
| risk premium | `S7r` | `S7r`: "It is the market's rate, not the filer's: no filing carries the beta, riskless rate and risk premium a filer's own would be built from." | No | #637 | No |
| nominal | `S5r` `S8r` | `S5r`: "A perpetuity growing at expected inflation grows at no real rate for ever, which is below the nominal growth of any economy that grows in real terms." | No | #637 | No |
| real (of a rate, of growth) | `S5r` `S8r` | `S5r`: "A perpetuity growing at expected inflation grows at no real rate for ever, which is below the nominal growth of any economy that grows in real terms." | No | #637 | No |
| inflation; expected inflation | `S5r` `S5s` `S8r` `S8s` | `S5r`: "Its preset, 0.02, is the inflation the Federal Reserve takes as its goal." | Also, quoted in `S5s` `S8s` | #637 | No |
| purchasing power | `S8r` | `S8r`: "A dividend growing at expected inflation holds its purchasing power for ever and grows at no real rate, which is below the nominal growth of any economy that grows in real terms." | No | #637 | No |
| compounds | `S6w` `S9r` `S10r` | `S6w`: "How many years the dividend growth rate compounds over, ending at the year it is computed at." | No | #637 | No |
| the mean | `S9w` `S10w` `S10r` | `S9w`: "How many years the base dividend is the mean of, ending at the year computed at." | No | #637 | No |
| dividend discount (valuation); the source's "dividend discount model" | `S7n` `S7r` `S8n` `S9n` `S10r` | `S7n`: "Dividend discount required return" | Also, quoted in `S7r` | this reading; #637, for the source's | No |
| valued; valuation | `S2r` `S7r` | `S2r`: "A filer valued at the preset is asked to earn what the average non-financial firm's capital costs." | No | this reading | No |
| the market | `S2r` `S2s` `S7r` `S7s` | `S2r`: "Its preset, 0.0772, is the cost of capital of the United States market outside financial firms." | Also, quoted in `S2s` `S7s` | this reading | No |
| financial firms; non-financial firm; the source's "financial service companies" and "financials" | `S2r` `S2s` `S7r` | `S2r`: "Its preset, 0.0772, is the cost of capital of the United States market outside financial firms." | Also, quoted in `S2s` `S7r` | #637 | No |
| business cycle | `S1r` | `S1r`: "10 years spans a business cycle with its downturn, which is when a dividend is cut." | No | #637 | No |
| downturn | `53h` `S1r` | `53h`: "A high figure means earnings per share rose in most years, including through downturns." | No | #630, #637 | No |
| market cycles | `S10r` | `S10r`, the passage quoted: “The dividend yields indicating the Undervalue area have been established over multiple market cycles.” | Yes, and only | #637, as a source's own | No |
| "Undervalue area" | `S10r` | `S10r`, the passage quoted: “The dividend yields indicating the Undervalue area have been established over multiple market cycles.” | Yes, and only | #637, as a source's own | No |
| price index for personal consumption expenditures; maximum employment and price stability mandates | `S5s` `S8s` | `S5s`, the passage quoted: “The Committee reaffirms its judgment that inflation at the rate of 2 percent, as measured by the annual change in the price index for personal consumption expenditures, is most consistent over the longer run with the Federal Reserve’s statutory maximum employment and price stability mandates.” | Yes, and only | this reading | No |
| **Periods and filings** | | | | | |
| fiscal year | `52w` `53w` `S1r` `S9r` `A2a` | `52w`: "In how many of the last 12 fiscal years the company declared more dividend per share than the year before." | Also, quoted in `A2a` | #630, #637 | No |
| calendar year | `A2a` | `A2a`: "From the first day of June, a company whose latest year ended before the previous calendar year is left out." | Also, quoted in `A2a` | #641 | No |
| quarter | `56m` `A1a` | `56m`: "A quarter's balance sheet can differ from the year's, with seasonal inventory." | No | this reading | No |
| period end | `S10r` | `S10r`: "Each further year widens the split exposure: a split dated after the earliest past period end read makes the figure absent, so a longer window makes more filers absent, for longer." | No | #637 | No |
| year-end; a year's end | `S10w` `S10r` | `S10w`: "How many years before the year stated at have their yields, each at its own year's end, taken into the mean the current yield is set over." | No | #637 | No |
| filer | `54l` `54m` `55h` `55m` `56w` `56l` `56m` `57w` `57h` `S1r` `S2r` `S3r` `S6r` `S7r` `S8r` `S9r` `S10r` `Cna` | `54l`: "It is per share, so it compares only with the same filer's own price." | No | #637 | No |
| structured history | `S1r` `S6r` `S9r` `S10r` | `S1r`: "And 10 fiscal years are inside the structured history of any filer that has filed XBRL since its phase-in, so most filers are measured rather than absent." | No | #637 | No |
| XBRL | `S1r` `S6r` `S9r` `S10r` | `S1r`: "And 10 fiscal years are inside the structured history of any filer that has filed XBRL since its phase-in, so most filers are measured rather than absent." | No | #637 | No |
| its phase-in | `S1r` `S6r` `S9r` `S10r` | `S1r`: "And 10 fiscal years are inside the structured history of any filer that has filed XBRL since its phase-in, so most filers are measured rather than absent." | No | #637 | No |
| **Kinds of company and of business** | | | | | |
| utility | `52l` `R1m` | `52l`: "A utility may hold its dividend flat for years and still pay it safely." | No | #630, #641 | No |
| bank, banks | `56m` `S2r` `S7r` `R1m` `A3a` | `56m`: "There is no figure for banks, insurers, investment companies and REITs, for which the tool reads no current subtotals." | Also, quoted in `S2r` `S7r` | this reading | No |
| investment bank; insurance company | `S2r` `S7r` | `S2r`, the passage quoted: “estimating capital expenditures and working capital for a bank, an investment bank or an insurance company is difficult to do.” | Yes, and only | this reading | No |
| insurers | `56m` | `56m`: "There is no figure for banks, insurers, investment companies and REITs, for which the tool reads no current subtotals." | No | this reading | No |
| investment companies | `56m` | `56m`: "There is no figure for banks, insurers, investment companies and REITs, for which the tool reads no current subtotals." | No | this reading | No |
| REITs | `56m` | `56m`: "There is no figure for banks, insurers, investment companies and REITs, for which the tool reads no current subtotals." | No | #627 | No |
| cyclical | `53l` `54m` | `53l`: "A low figure means earnings were flat, cyclical or falling." | No | #627, #627b, #630 | No |
| mature business | `53l` | `53l`: "A mature business with steady, flat earnings scores low and may still pay a safe dividend." | No | #630 | No |
| industry, industries | `R1m` | `R1m`: "Industries differ." | No | #641 | No |
| "Blue Chips", in a source's title | `52s` `53s` | `52s`: "Criterion 1 of the Criteria for Select Blue Chips, Investment Quality Trends." | No | this reading | No |
| **A ranking, and counting** | | | | | |
| screen; to screen | `Cna` `R1m` `W4a` | `Cna`: "A price over a negative point is a negative ratio, which would sort below every real one, so a screen for low ratios would pass the filer whose current liabilities exceed its current assets by most." | No | #641 | No |
| weight; to weight | `R1w` `R1h` `R1m` `R1s` | `R1w`: "The overall score is the average of those counts, with each measure counted as much as you weighted it." | No | #641 | In part: `R1w`, "with each measure counted as much as you weighted it" |
| z-score | `R1s` `R2s` | `R1s`, the passage quoted: “we convert each variable into ranks and standardize to obtain a z-score” | Yes, and only | this reading | No |
| standardize | `R1s` `R2s` | `R1s`, the passage quoted: “we convert each variable into ranks and standardize to obtain a z-score” | Yes, and only | this reading | No |
| accounting variables; variable | `R1s` `R2s` `A2a` | `R1s`, the passage quoted: “we convert each variable into ranks and standardize to obtain a z-score” | Yes, and only | this reading | No |
| **The tool's own turns of phrase** | | | | | |
| the year computed at | `S1w` `S6w` `S6r` `S9w` | `S1w`: "How many consecutive paying years, ending at the year the streak is computed at, the dividend streak counts to at most." | No | #637 | No |
| the year stated at | `S10w` `S10r` | `S10w`: "How many years before the year stated at have their yields, each at its own year's end, taken into the mean the current yield is set over." | No | #637 | No |
| measured rather than absent | `S1r` | `S1r`: "And 10 fiscal years are inside the structured history of any filer that has filed XBRL since its phase-in, so most filers are measured rather than absent." | No | #637 | No |
| makes the figure absent; makes more filers absent | `S10r` | `S10r`: "Each further year widens the split exposure: a split dated after the earliest past period end read makes the figure absent, so a longer window makes more filers absent, for longer." | No | #637 | No |
| a fraction of one | `S2u` `S2s` `S3u` `S5u` `S7u` `S7s` `S8u` `S11u` | `S2u`: "A rate per year, a fraction of one." | No | this reading | No |

**Twelve of these are, by this reading, the name of something the catalogue
already has an entry for** (*inferred*; the implementing task settles each
against the names): the concepts `current_assets`, `current_liabilities`,
`inventory`, `long_term_debt` and `revenue`; the metrics `debt_to_equity`,
`price_to_earnings_per_share`, `dividend_growth_rate` and `dividend_streak`;
and the settings `discounted_cash_flow_discount_rate`,
`dividend_discount_required_return` and
`discounted_cash_flow_terminal_growth_rate`.

**Where a term of the first table also stands in a `meaning`.** 41 do. The
number is the metric's place in the catalogue.

| Term, as written | The metrics whose `meaning` also holds it |
| :--- | :--- |
| current assets | 7, 8, 45, 47, 56 |
| current liabilities | 7 to 9, 19, 45, 47, 56 |
| working capital | 51, 56, 57 |
| inventory; seasonal inventory | 8 |
| long-term debt | 5, 20, 34, 35, 44 |
| debt, debts | 4, 24, 25, 34, 35 |
| lenders | 20 |
| revenue | 1 to 3, 16, 31, 41, 42, 51 |
| profit | 1, 3, 10, 12, 15, 17 to 20, 41 |
| a loss; losing money | 53 |
| earnings | 13, 14, 21, 22, 29, 48, 49, 51, 53 to 55 |
| earnings per share | 13, 14, 21, 22 |
| diluted | 13, 14, 21, 22, 24, 25, 29, 43, 53, 54 |
| continuing operations | 53 |
| free cash flow | 24, 25, 32 |
| capital | 19, 20 |
| capital expenditures | 11, 24, 25, 32 |
| dividend | 10 to 14, 18, 21 to 23, 26 to 28, 33, 36, 52 |
| declared | 13, 14, 21 to 23, 26 to 28, 33, 36, 52 |
| payout | 21 |
| yield; current yield; relative dividend yield (of a dividend) | 36, 54 |
| share, per share, shares | 13, 14, 21 to 36, 43, 50 to 54, 56 |
| stock, stocks | 8 |
| multiple (and the source's "multiplier") | 54 |
| yield (of a bond) | 36, 54 |
| bond; corporate bonds | 54 |
| AAA | 54 |
| discounted cash flow | 25 |
| discounted, discounts (said of a flow) | 24, 25 |
| discount rate | 24, 25 |
| terminal growth rate; the terminal rate | 24, 25 |
| forecast | 24, 25 |
| the mean | 27, 28, 36 |
| dividend discount (valuation); the source's "dividend discount model" | 28 |
| valued; valuation | 25, 28 to 36, 50, 51, 55, 57 |
| the market | 30 to 32, 34, 35, 50, 51 |
| filer | 29, 36, 54 |
| "Blue Chips", in a source's title | 52, 53 |
| weight; to weight | 24, 25, 43 |
| z-score | 51 |
| a fraction of one | 47 to 50 |

**The second table: terms that stand only in a `meaning`.** A `meaning` is
"the form in words", shown beneath a figure's parts. The plain-words record
does not hold it to be plain: "The formula is the `meaning`." The number is
the metric's place in the catalogue, and its `meaning` stands in
`crates/analyze/src/metrics/<name>.rs`. A term already in the first table is
not repeated here.

| Term, as written | The metrics whose `meaning` holds it |
| :--- | :--- |
| gross profit | 1, 41 |
| operating income | 2, 4, 19, 20, 34, 35, 49, 51 |
| net income | 3, 10, 12, 15, 17, 18, 22, 37, 39, 40 |
| interest; interest expense | 2 to 4, 49 |
| tax; income tax expense; pretax income; the effective tax rate | 2, 3, 19, 20, 49 |
| shareholders; shareholders' equity | 5, 10 to 12, 17, 18, 20, 22, 30 |
| common (of a share, of equity, of owners); income available to common | 13, 14, 18, 21 to 23, 26 to 36, 43, 50 to 54, 56 |
| the preferred claim; preferred dividends; preferred equity | 17, 18, 20, 22, 24, 25, 30, 34, 35, 50, 51 |
| liabilities; total liabilities; a liability | 6, 50, 51, 56 |
| total assets | 6, 15, 16, 19, 37 to 40, 42, 44, 47 to 49, 51 |
| cash and cash equivalents; cash and equivalents | 9, 34, 35 |
| short-term debt | 5, 20, 34, 35 |
| short-term investments | 20, 34, 35 |
| dividends paid | 10 to 12 |
| operating cash flow; cash flow from operations | 11, 24, 25, 32, 38, 39 |
| capital employed; invested (of capital) | 19, 20 |
| netted | 20 |
| net debt | 24, 25, 34, 35 |
| non-controlling interests | 24, 25, 34, 35 |
| equity value | 24 |
| diluted share; diluted weighted average share count | 24, 25, 43 |
| weighted (of a share count) | 24, 25, 43 |
| the unadjusted close | 25, 28 to 36, 50, 51, 55, 57 |
| the valuation date | 25, 28 to 36, 50, 51, 55, 57 |
| trading day | 36 |
| market capitalisation | 30 to 32, 34, 35, 50, 51 |
| shares outstanding | 30 to 32, 34, 35, 50, 51, 56 |
| enterprise value | 34, 35 |
| depreciation and amortisation | 35 |
| earnings before interest and tax | 49 |
| retained earnings | 48, 51 |
| compound rate | 26 |
| regular (of a dividend) | 27, 28, 33, 36, 52 |
| retention | 22 |
| return (on equity, on capital) | 22 |
| signals (Piotroski's) | 46 |
| scaled by | 39 |
| to issue (equity); a repurchase | 43 |
| the current portion (of a debt) | 44 |
| discriminant function; Z-score | 51 |
| distress | 51 |
| price/earnings multiple | 54 |
| the duration; the instant, the instants it opens and closes at; stated over a year (the tool's own) | 15 to 20, 22 to 26, 30 to 32, 34, 35, 37 to 40, 42, 44, 45, 47 to 53, 56, 57 |

**Words left out as ordinary, which another reader might count:** price,
cash, rate, ratio, average, rank, group, firm, economy, series, policy,
criterion, cost, value, growth, and the tool's own "preset", "measure",
"figure" and "listed apart". The names of bodies and of sources are left out
too.

### For the decider

1. **Is the plain-words record's sentence superseded in part, or only read?**
   Recommended: superseded in part, as the Touches line has it. "Where it
   first stands" puts the explanation in the part, and the Decision does
   not.
2. **Does a term that names one concept, metric or setting take that entry
   as its explanation?** Recommended: yes. The other answer writes two texts
   for one thing.
3. **Does the writer name the term, or does the catalogue search for it?**
   Recommended: the writer. The four words with two senses are under
   Alternatives.
4. **What is a source for a term in general use?**
   `sources-a-task-can-read.md` has "A secondary source, notes or a textbook
   summary by someone else, is not cited", said of a method that a body
   owns. A word such as the ones in the table may have no owner.
   Recommended: the planner names, for each group of terms, a copy it has
   opened from a body that sets or uses the term for the filings the tool
   reads, or from the author of the method the part cites; and where it finds
   none, the term is not explained. This is a reading of an accepted record.
5. **Does the test for a picked term typed as plain words allow an excuse?**
   Recommended: yes, a short list beside the term, each with its reason, for
   a word used in another sense.
6. **Does naming a term move a version?** Recommended: no. No word shown and
   no outcome changes.
7. **Is "the owner reads each before it merges" the decider's to hold?**
   Recommended: yes, on the owner's answer to question 6. The decider merges
   a task of explanations only after the owner has said so in the session.

## Consequences

**Easier:**

- A word is explained once, and bettered once.
- The owner has one list of every term the tool explains: the catalogue's.
- A family's task has a rule for a term: name it, or list it.
- A term in a name, in a cell or in a passage quoted can be explained, which
  the rule as written could not do.

**Harder:**

- Every sentence that uses a picked term is written with the term named, so
  a writer must know the list.
- The four families already merged need a second pass.
- An explanation waits for the owner before it merges.
- A term with no source that can be opened is replaced and not taught.
- The catalogue, the boundary and two views each gain something to carry.

**Expensive to reverse:** the shape of a part, once views read it. The
explanations themselves are text beside a name and move easily.

## Enforcement

It applies anchors 1 and 5 and "One source of truth per value" as the owner
reads them, and edits none. Each test is in analyze under the `tests` gate
unless it says otherwise. None exists yet.

**A part uses a term the owner picked, and nothing explains it.**

- **A part can name only an entry there is.** The term a part names is a
  value of a closed set, matched with no catch-all, as the three kinds of run
  are today.
  A name with no entry does not build.
- **Every entry for a term has its explanation,** as words or as "not yet
  written", and never as an empty text. The test that already walks every
  part, `every_part_the_catalogue_holds_is_words_or_not_yet_written_and_never_a_blank`,
  walks these too. After the plain-words record's task 17 an entry without
  its words does not build.
- **A picked term is not typed as plain words.** A test walks the tool's own
  words of every part for each picked term as written, and fails where one
  stands unnamed and has no stated excuse.
- **Under `shell/tests/`,** under the `shell_tests` gate, from the task that
  builds view 3: for every term the catalogue gives of an entry, the account
  shows its explanation, or the words that it is not yet written.

**Two explanations of one term differ.**

- **There is one to differ from.** A test holds that no two entries for a
  term share a form as written, and that no entry for a term has the name of
  a concept, a metric or a setting, which has its own.
- **No test sees an explanation typed into a part as ordinary words.**
  Review.

**An explanation holds a number or a name from the code.**

- It is finished as every part is, and `crates/analyze/src/words.rs` already
  refuses both there: `Fault::NumberTyped`, "A number other than zero and
  one typed into the words", and `Fault::NameFromTheCode`, "A name from the
  code, or a backtick, typed into the words". The test
  `a_sentence_is_refused_where_it_is_empty_or_holds_what_no_sentence_may`
  holds those refusals.

**What no gate sees.**

- **Whether an explanation is plain.** The owner.
- **Whether it is true.** The decider holds it to its origin.
- **Whether a word is a term of the trade at all.** The owner's pick, and
  each family's list.
- **A new term in a later family's words.** That family's pull request, and
  review.
- **A picked term used in a sense its entry does not explain.** Review.
- **A number spelled in words in an explanation.** Review, as the plain-words
  record has it for every part.
- **That the owner read an explanation before it merged.** The decider's
  entry.

## What was read and run

- **Main moved while this was written,** from `7183954` to `1ec5fd1`, by
  #652 and #653. Everything below was read at the first. The print, the
  search for the terms and the check of every quotation were run again at
  the second. #653 reworded one part, `A2a`, which now says a month by its
  name. One row of the first table changed with it, and no count did.
- **Read whole, on main at `7183954`:** `ANCHORS.md`, `AGENTS.md`,
  `WORKPLAN.md`, `GOALS.md`, the plain-words record, `docs/adr/TEMPLATE.md`,
  `docs/adr/README.md`, `sources-a-task-can-read.md`, the two entries of the
  decider named above, `sessions/2026-12-30-planner.md`, and
  `crates/analyze/src/catalogue.rs` outside its tests. Read in the parts
  quoted: the views record, the shell record, `common-shareholder-forms.md`,
  `returns-over-a-negative-capital-and-retention-at-a-loss.md`,
  `crates/analyze/src/words.rs` and `crates/boundary/src/said.rs`.
- **Read from the pull requests:** the review and the body of #627, #630 and
  #637, and the body of #641. Every term those lists carry is in the first
  table, under one row or another.
- **Run:** a throwaway outside the repository that calls
  `vfi_analyze::catalogue()` and prints every part as its runs. It gave 131
  written parts, the 57 `meaning`s and the eleven domains. Nothing of it is
  committed. No test and no gate was run for the reading.
- **How the terms were looked for.** Every distinct word of the 131 parts was
  listed by a second throwaway, 633 in the tool's own words and 156 inside
  passages quoted, and each was read as a term, as part of one, or as an
  ordinary word. Each term was then searched for, by its forms as written, in
  the tool's own words and in the passages quoted apart. The columns "Stands
  in" and "A source's own?", the sentence and every count come from that
  search.
- **What the search can miss.**
  - **A term this reading took for an ordinary word.** The line between the
    two is a judgment. The words left out are listed above.
  - **A term that is two ordinary words together,** which no list of single
    words shows.
  - **A form the search does not match,** such as a plural it was not given.
    The term would then be in the table with a part missing from "Stands
    in".
  - **A word counted in the wrong sense.** "share", "yield", "real" and
    "split" were told apart by hand, and "raise" was counted only where it is
    said of a dividend.
  - **Anything that is not a part.** A citation's own words, the eleven
    domains and the sentences of a refusal in
    `crates/analyze/src/rank.rs` were not searched. The 57
    `meaning`s were, for the second table, by reading alone and with no list
    of their words, so that table is less sure than the first.
  - **Every part not yet written.** 519 lines of the print say so. The
    families still to come will add terms.
- **Searched for an accepted record on a term:** `docs/adr/`, `sessions/`,
  `crates/`, `shell/` and `scripts/` for "term of the trade", "terms of the
  trade" and "glossary". The plain-words record's sentence and three session
  entries were all that was found.
- **A quotation not found as given.** The task file quotes "**The shell types
  no word of a figure.**" No file on main has those words alone. The
  plain-words record and the views record have the two sentences quoted
  under "Fixed, and not reopened".
- **Names.** Some sentences in the table hold the name of a source or of the
  country a rate is of, as the parts do. `sessions/2026-12-29-decider-1.md`:
  "**A source's name, and the country a rate is of, may stand in a part.**
  The rule against real names is about filers, people of the project and
  machines." No filer, ticker or person of the project is named.
- **Not opened:** any page outside the repository and GitHub. No source for
  any explanation is named here. No store, journal or kept document was
  read.

## Decision review

By the decider, not the proposer.

- **Authority:** the owner's for the six questions under "For the owner":
  the readings of `ANCHORS.md` and of `GOALS.md`, which terms are explained,
  and when the owner reads an explanation. The decider's for the rest, which
  is Structural for what the catalogue and the boundary gain and Routine
  beyond it. The owner answered in the session on 2026-12-30: "accept all.",
  to the decider's recommendation on each as put to them. On questions 2 to
  5 that was the record's recommendation too. On question 1 the record made
  none, and on question 6 the decider's differed from the record's. This
  review is merged by the owner, and that merge is the signature on the
  readings.
- **The owner's answers:**
  1. **Every term in both tables is explained.** The 122 of the first table
     and the 43 that stand only in a formula in words. None is marked to be
     left. A term is replaced only where the Decision's point 7 leaves no
     other way: no accepted record and no source that can be opened explains
     it. A formula in words is not reworded, and its terms are explained
     beneath it.
  2. **Yes.** "Every figure can explain itself in plain words" is met where
     a term is explained just beneath the sentences that use it, and not
     inside each. No page of every term is asked for now.
  3. **Yes.** An explanation of a term is a value in the sense of "Every
     value in the proof must be traceable to a source". Each says where it
     came from.
  4. **Yes.** "One source of truth per value" is read of an explanation: one
     for each term, shown wherever the term is used.
  5. **No.** No explanation of a term is typed in a file under `shell/`.
     Anchor 1 is read as the owner read it for a sentence that says how a
     figure is read.
  6. **No.** No explanation waits for the owner's reading. Each batch lists
     its explanations plainly at the top of its pull request, and the owner
     asks for a change when one is unclear. **This departs from the Decision's
     point 8,** whose sentence "The owner reads each explanation before it
     merges" does not stand. The owner's seventh answer in the plain-words
     record, "no wording waits for the owner's signature", holds for an
     explanation as for a family's sentences. Under Consequences, "An
     explanation waits for the owner before it merges" falls with it, and so
     does the last line of "What no gate sees".
- **The decider's answers:**
  1. **Superseded in part.** The plain-words record's "explained where it
     first stands" becomes "explained once, and shown beside the part".
     "Or not used" stands.
  2. **Yes.** A term that names one concept, one metric or one setting takes
     that entry's own part as its explanation.
  3. **The writer names the term.** Nothing searches a sentence for a word.
  4. **As recommended, with one limit.** The planner names, for each group
     of terms, a copy it has opened from a body that sets or uses the term
     for the filings the tool reads, or from the author of the method the
     part cites. Where it finds none the term is not explained. **No agent
     asks `sec.gov` or EDGAR for such a copy.** Where the only body is the
     SEC, the planner names the page in its entry for the owner to open, and
     until then the term has no explanation.
  5. **Yes.** A short list beside the term, each excuse with its reason.
  6. **No.** Naming a term moves no version.
  7. **No, on the owner's sixth answer.** The decider merges a task of
     explanations on its own review, holding each explanation to its origin,
     and tells the owner after each merge, in plain words, what was
     explained.
- **Conditions on the tasks:**
  - **Task 1** changes no word a reader is shown and moves no version. Its
    pull request shows the catalogue printed from main and from the branch,
    differing only in what is new.
  - **Task 2.** The decider opens each source again and finds each passage
    an explanation rests on. A term replaced for want of a source is shown
    in the pull request with its old words beside the new, and the new words
    have an origin of their own.
  - **Task 3 has grown.** Beside the four families the record lists, the
    words of #657, #658, #661, #663, #664, #665, #666 and #669 are merged.
    Each needs the same pass. The planner lists them
    when it queues task 3.
  - **The order of task 2 is the planner's,** and the terms that stand in
    the most parts go first.
- **Checked:**
  - **The header, Context, the Decision and where the anchors stand, the
    tier part by part, the tasks, both lists of questions, Consequences and
    Enforcement** were read whole. Of the two tables of terms, how each is
    read and its first rows.
  - **Against main:** the sentence superseded stands in the plain-words
    record as quoted, and that record's seventh answer of the owner's is as
    the Decision's point 8 quotes it.
  - **Not checked:** the 165 terms row by row and the parts each is said to
    stand in, which task 1's test will hold; the ways set aside under
    Alternatives beyond the table put to the owner; "What was read and run".
    No gate or test was run, the record changing no code.
- **Verdict and why:** accepted, with the Decision's point 8 changed as the
  owner's sixth answer has it. One explanation in one place is the only way
  weighed in which a term can be bettered once and cannot come to be
  explained two ways. Keeping it with the engine keeps every word a reader
  is shown about a figure where its origin is checked. Nothing a figure is
  worked out from moves. The cost is a second pass over every family already
  written, which grows with each family merged before task 1.
- **What would have changed it:**
  - **A no from the owner to question 3.** Then an explanation could be
    written from what is taken to be common knowledge, and nothing could
    hold it to a place.
  - **A yes to question 6.** Then each task of explanations waits for the
    owner's word in the session before it merges, as the Decision has it.
  - **A term in general use for which no body's copy can be opened by an
    agent, in numbers.** If most of the 165 end so, replacing them all is a
    rewriting of the families' words, and the owner is asked again before it
    is queued.
