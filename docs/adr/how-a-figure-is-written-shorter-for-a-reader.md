# A figure is shown shorter by a function of analyze's that is handed the written figure and how many digits to show, and keeps nothing; the figure of thirty-four digits stays the figure, every comparison is made on it, and a reader can always reach it

- **Status:** Accepted
- **Authority:** Structural for the function, its preset and the superseded
  sentences. The readings of `ANCHORS.md` are the owner's, as a Constitutional
  part is, and the decider does not accept them alone (see "For the owner").
  No anchor's words change and no gate is weakened (see "The tier, part by
  part")
- **Proposed:** 2026-12-28, by `M7-19`
- **Decided:** 2026-12-28, by the owner for the readings of `ANCHORS.md` and
  the choices put to the owner, and by the decider for the rest
- **Touches:** a new public function of `vfi-analyze` that derives nothing; a
  preset in analyze's settings layer that is no field of `Settings`; two named
  constants in `crates/analyze/src/constants/figure.rs`; and one statement
  added to each catalogue entry whose unit is `FractionOfOne`. No anchor's
  words, contract, schema, edge, dependency or allowlist moves.
  `METHOD_VERSION` and `RANKING_VERSION` stay. One implementing task would add
  a check to `scripts/gates.sh`, a protected path. Nothing is implemented.

  **Superseded in part,** in `how-analyze-computes-and-writes-a-figure.md` (the
  figure record, Structural):
  - Under Consequences: "The shell shows a figure as written." The shell shows
    the shorter form analyze hands it, and the figure as written wherever a
    reader asks for the whole.
  - Under Consequences: "If one is wanted, it is a second written form from
    analyze, decided by the shell-boundary record under a method version." One
    is wanted. It is decided here and not by `how-the-shell-reaches-the-engine.md`,
    which has "**This record does not decide it.** It is a question of analysis
    and not of how a call crosses". So this record does not meet the words
    "decided by the shell-boundary record": it supersedes them. And "under a
    method version" is superseded for the way chosen: the form is written by
    analyze from the written figure when a view is made, and kept nowhere, so
    no stored result holds one and no version tells two apart.
  - Under "A scale between units": "Whether the shell shows a fraction as a
    percentage belongs to the shell boundary", and "If a percentage is wanted,
    that record decides it, and analyze writes no second, scaled figure in the
    meantime." It is decided here. Analyze still writes no second, scaled
    figure: the figure stays a fraction of one, and only its shorter form may
    be written per hundred.
  - Under Enforcement: "**Gap:** whether the shell shows a percentage, or a
    shorter figure, is left to the shell-boundary record." The gap is closed
    here.

  **Superseded in part, by addition,** in `what-analyze-takes-and-returns.md`:
  "Analyze has one entry point, a function in `vfi-analyze`", which the ranking
  record already made two. Analyze gains a third public function. It derives
  no metric and reads no history.

  **Read, and standing,** of the figure record: "Rounding happens once"; "A
  metric that writes a figure and reads it back to continue rounds twice, and
  that is a defect"; the eight rules under "How a figure is written", which go
  on holding for the full figure; "equal numbers give equal characters";
  `SIGNIFICANT_DIGITS` with its source; "One function writes every figure and
  every numeric setting's value"; and of a catalogue entry, "No precision of
  its own" and "The unit as a scale. An entry whose figure is a ratio states
  its unit as a fraction of one, so nothing presenting it can read it as a
  percentage."

  The rows for `docs/adr/README.md` are placed by the first implementing task.

## Context

`GOALS.md`, M7: "The shell contains no analysis logic", "The landing view is a
ranked list over the full corpus", and "Every figure can explain itself in
plain words". Analyze writes a figure to 34 significant digits, and the figure
record's own Consequences begin "Figures are long." A row of such figures is
no list a person reads, and the shell may not shorten one.

This is the record the figure record leaves. Its three places are quoted in the
Touches line above. The shell record, `how-the-shell-reaches-the-engine.md`,
is **Accepted** on main at `83c1e7e`, where this task was claimed. It handed
the question on: "Until a record of its own decides it, a list would show each
figure at full length", and its review has "**The record on a shorter form of a
figure is queued now,** by the planner, before the views."

### What is fixed, and not reopened

From `ANCHORS.md`:

- **Anchor 1,** whole: "All data work and computation live in the compiled Rust
  engine. The Python shell only displays what the engine produces. The shell
  holds no analysis logic and never touches raw filings — it reads engine
  output and nothing else." Enforced by: "the shell has no dependency path to
  filings or computation code. Any numeric or analytic logic found in the shell
  is a review-blocking defect."
- **Anchor 4:** "The analyze stage takes financial data in and returns results
  out. No network, no disk, no clock, no randomness, no logging with effects.
  Same input, same output, every time."
- **Anchor 5,** its four points: "Every constant is named, defined in one
  place, and carries its source", with "A bare literal with no citation is a
  defect"; "Every free parameter arrives as a setting, passed in. Analyze never
  invents a value for one"; "A default is an assumption with a preset value. It
  lives in the settings layer with its own stated reason, never as a literal
  buried in the derivation"; and "Each result records the premises it used —
  the settings and the method version — so the derivation can be replayed and
  checked".
- **Anchor 6:** "Every number the user sees comes from the analyze stage."
- "One source of truth per value"; "Ranking is composed late, over stored
  results", with "A new screen never triggers recomputation from filings"; and
  "The engine holds no per-user state", with "Every operation takes its inputs
  explicitly."

From the figure record: everything listed above as read and standing. From the
shell record, Accepted: "It computes nothing: it calls, joins by CIK, and hands
over", and "A figure is the characters analyze wrote, never a Python number.
An absence is its reason, never an empty text." The owner's answers there: the
window's program may contain the engine, and the line between engine and shell
needs no versioned contract.

### What main holds, checked at `83c1e7e`

- **The figure.** `SIGNIFICANT_DIGITS` is 34, in
  `crates/analyze/src/constants/figure.rs`, under its citation: "the precision
  `p` of the decimal128 format. IEEE Computer Society, *IEEE Standard for
  Floating-Point Arithmetic*, IEEE Std 754-2008". `Number::written` in
  `crates/analyze/src/arithmetic/mod.rs` is the one function that writes a
  figure. `Number::read` is the one reader.
- **The catalogue holds 57 entries, not 62.** `DERIVATIONS` in
  `crates/analyze/src/metrics/mod.rs` lists 57. The task's count of 62 took in
  five stand-in entries that tests build, in the test modules of `ebitda.rs`,
  `enterprise_value.rs`, `free_cash_flow.rs`, `market_capitalisation.rs` and
  `reading.rs`. By unit the 57 are: `FractionOfOne` 26, `Multiple` 13,
  `Signals` 10, `CurrencyPerShare` 4, `Years` 3, `DiscriminantScore` 1. `Unit`
  has those six cases and no amount of currency. `Entry` is private and read by
  tests alone: "the catalogue that reads the rest is not built yet".
- `gross_margin`, `return_on_equity` and `current_ratio` are each
  `FractionOfOne`. `interest_coverage` is `Multiple`.
- **The ranking.** In `crates/analyze/src/rank.rs`, `Scored::score` is "a
  fraction of one, as analyze writes a figure", `Placed::share` is "as analyze
  writes a figure", and `Placed::figure` is "As stored." `rank` reads each
  stored figure back as a number with `Number::read` and scores on that.
- **Versions.** `METHOD_VERSION` is 7. `RANKING_VERSION` is 2. The contracts
  are `analyze-store` v5, `canonical-concepts` v3, `fetch-analyze` v4 and
  `fetch-normalize` v2. The storage schema is version 1.
- `contracts/analyze-store/v5.toml` carries a value as "the figure, carried as
  figure, as the characters analyze writes", and has
  `how_a_figure_is_written = "analyze, under the method version"`.
- `crates/store/schema/v1.sql` keeps a cell's `figure` as "A value's
  characters, exactly as written. These are what is read back", beside "A
  value's order key, read off its characters."
- **The shell exists.** M7-14 merged as #608, so the tree holds `shell/` and
  four gates over it: `shell_packages`, `shell_imports`, `shell_qml` and
  `shell_tests`. `scripts/gates.sh` says what none of them sees: "arithmetic
  written in plain Python or in a QML expression. Nothing here reads for it,
  and ANCHORS.md leaves it to the reviewer". `crates/boundary/` does not exist
  yet.
- **Queued and unclaimed:** M7-18, which publishes `canonical-concepts` v4,
  `analyze-store` v6 and schema version 2, with "`METHOD_VERSION` stays 7".

### Which numbers a view shows

None is left out without being named in the last row.

| Kind of number | Shorter form? |
| :--- | :--- |
| A metric's figure whose unit is `FractionOfOne` (26 entries) | **Yes.** Written per hundred where its entry says so |
| A metric's figure whose unit is `Multiple` (13), `CurrencyPerShare` (4) or `DiscriminantScore` (1) | **Yes** |
| A metric's figure whose unit is `Signals` (10) or `Years` (3) | **No.** It is a whole number that counts, and is shown as written |
| A ranking's `score` and a criterion's `share` | **Yes,** each as a fraction of one |
| A numeric setting's value, a criterion's weight, a bound of a request | **No.** Each is a premise, and a premise is shown as the characters used. The figure record: "The written value must be the value used" |
| An amount read from a filing, which crosses as the characters the filing published | **No.** It is shown whole, as published, with its whole part grouped. Normalize keeps "a published amount's scale because the filing stated it", and so does a view |
| A close, and a split factor, each as its source published it | **No.** As published, the whole part grouped |
| A whole number that counts or places: a place, how many were scored | **No.** Never rounded. Grouped from four digits |
| An amount of currency as a metric's unit | **Not decided.** No metric on main states one. Whether a statement shows amounts in thousands or millions is the record on the views', and the first metric with such a unit brings its own statement. Either would be done by the engine, as below |
| A date, a CIK, an accession, a version | Not numbers here. Never cut or grouped |

### What was read, and what was tried

Every statement about a convention is from a page opened on 2026-12-28, cited
by a tag that "Sources" resolves, and quoted as found. What could not be read
is called *inferred*.

**No page read says how many digits a ratio, a multiple or an amount per share
is shown to in financial reporting.** The planner found none and neither did
this run. So the count of digits is no convention here. It is a setting.

**Tried, outside the repository, and removed.** A script in Python's standard
library, in exact fractions, over invented numbers only. It is not the
engine's code. It ran: the worked case under "Two roundings" below; the forms
in the table under "The shorter form, whole"; 20,000 invented quotients with
numerators and denominators of up to thirteen digits; and 533,600 quotients
with denominators up to 400. In none of the 553,600 did two roundings differ
from one, was a number that is not zero shown as zero, was `-0` written, or
did one number get two spellings. **Not tried:** the engine's own arithmetic;
how long shortening a list takes; anything under Qt.

## Decision

**A shorter form is written by analyze, from the written figure, when a view
is made, and is kept nowhere.** This is way (b) of the four weighed.

1. **The figure does not change.** It is still written once, to
   `SIGNIFICANT_DIGITS`, by the eight rules. It is what store keeps and what
   every comparison reads.
2. **Analyze gains one function,** beside the one writer in its arithmetic
   module. It is handed three things: the characters of a written figure; what
   the figure is, as a metric's name, a ranking's score or a criterion's share;
   and the count of digits to show. It hands back the shorter form's
   characters, and whether they state another number than the figure does.
3. **It is pure and keeps nothing.** It reads no store, file or clock. The same
   three things in give the same characters out.
4. **`vfi-boundary` calls it** when it builds what a view is handed, on the
   figures store returned and on the scores and shares `rank` just wrote. For
   every figure it hands over three things: the figure as written, the shorter
   form, and the mark that says whether the two state different numbers. It
   states once, with them, the count they were made to.
5. **The shell shows the characters it is handed and changes none.** It does
   not cut, round, group, scale or compare them.
6. **The count of digits is an argument of that call,** with a preset in
   analyze's settings layer. It is no field of `Settings`, so no stored result
   records it or depends on it.
7. **Nothing the engine computes reads a shorter form.** A rank, a score, a
   condition of a request and every comparison is made on the full figure.

### The shorter form, whole

`n` is the count of digits handed in.

1. **Read.** The figure's characters are read by the one reader, as the exact
   number they state. So `0.50` and `0.5` give the same shorter form.
   Characters outside the reading grammar have no shorter form, and a view
   shows them as kept.
2. **Per hundred.** Where the figure's own statement says so (below), the
   number is multiplied by `PER_HUNDRED`, exactly, before anything else, and
   `%` is written after the digits with no space.
3. **Digits.** The number is rounded to `n` significant digits. It is never
   rounded to the left of the point: a number whose whole part has `n` digits
   or more is rounded to a whole number.
4. **Rounding.** To the nearest, with a tie going away from zero. This is the
   figure's own rule, through the same helper, so it needs no half and no two.
5. **Trailing zeros.** The form is written with all `n` significant digits, so
   zeros after the point are kept to make up `n`. None is added to the whole
   part.
6. **Sign.** `-` stands before a negative number and nothing before any other.
   Never `+`, never `-0`.
7. **Zero, and nearly zero.** Zero is written `0`. A number that is not zero
   is never shown as zero, because rounding to significant digits keeps its
   first digit.
8. **Far above and far below one.** Always positional, with no exponent, and no
   scale named in words. A magnitude below one has exactly one `0` before the
   point and its zeros after it. A very large number is written whole, and is
   then not short.
9. **Grouping.** The whole part is grouped in threes, counted leftward from the
   point, by a comma, where it has four digits or more. Digits after the point
   are not grouped.
10. **One spelling.** For one number, one kind of figure and one `n`, there is
    one string. Equal numbers still give equal characters.

**The mark.** Beside the form the function says whether it states the number
the figure states. For a form written per hundred, the number compared is the
one before it was multiplied.

**Grouping alone.** Rule 9 is also applied by itself, by analyze and with no
digit changed, to the three kinds that have no shorter form and can be long:
an amount as published, a close, and a whole number that counts. So every
group mark a reader sees was put there by analyze.

**The domain of `n`** is the whole numbers from 1 to `SIGNIFICANT_DIGITS`. A
value outside it is refused, as a setting's constructor refuses, and never
clamped.

Every figure below is invented. `n` is three.

| Figure, as written | Shorter form | Per hundred | States another number? |
| :--- | ---: | ---: | :--- |
| `0` | `0` | `0%` | no |
| `0.87` | `0.870` | `87.0%` | no |
| `4.2` | `4.20` | | no |
| `0.1841236` | `0.184` | `18.4%` | yes |
| `-0.4567` | `-0.457` | `-45.7%` | yes |
| `1.5234` | `1.52` | `152%` | yes |
| `14.3127` | `14.3` | | yes |
| `143.7` | `144` | | yes |
| `1437.2` | `1,437` | | yes |
| `99.96` | `100` | | yes |
| `9.996` | `10.0` | | yes |
| `0.1235`, a tie | `0.124` | `12.4%` | yes |
| `-0.1235`, a tie | `-0.124` | `-12.4%` | yes |
| `0.00004123` | `0.0000412` | `0.00412%` | yes |
| `1234567.891` | `1,234,568` | | yes |

### Which fractions are written per hundred

The unit alone does not decide. A margin and the current ratio are both
`FractionOfOne` on main.

**Each catalogue entry whose unit is `FractionOfOne` states one of two things:
its figure is read as a fraction, or per hundred.** The statement stands in the
entry, beside the unit, defined once. An entry states "per hundred" only where
its own cited source writes the figure with a percent sign, and the task that
writes the statement quotes the passage. An entry whose source does not, or
cannot be opened, states "as a fraction", which is what its unit already says.
Two entries' files already quote such passages: Altman's ratios "should be
included as 10.0% and not 0.10", and a dividend yield that its source prints
with a percent sign.

A ranking's score and a criterion's share are shown as fractions. The ranking
record has the score as "a fraction of one", and no source read writes either
per hundred.

The figure itself never changes. `0.184` is what is stored, ranked and copied.
The shell is handed `18.4%` as finished characters and moves no point.

### Where each number and each choice comes from

Under anchor 5 each is one of two things: a convention from a page opened in
this run, or a setting with a preset and its reason, handed in.

| Choice | Which | Source |
| :--- | :--- | :--- |
| The count of digits, `n` | **Setting.** Preset three | Its reason is below. No convention read fixes it. The owner's question 5 |
| Significant digits, not places after the point | Convention, and the figure record's own reasoning | [U] has "two ways of controlling how many digits are shown: (a) significant digits counts, or (b) integer and fraction digit counts". The figure record rejected a fixed count of places: "A count small enough not to pad the first rounds the second to nothing." A yield and a multiple share one list |
| Never rounded to the left of the point | Convention | [E] §16.5.2 rounds by fraction digits and by significant digits and, under `more-precision`, keeps the more precise. Its compact notation sets "[[MaximumFractionDigits]] to 0" and "[[MaximumSignificantDigits]] to 2" with that type. [N7] §7.9 says why: "In the expression l = 1200 m, it is not possible to tell whether the last two zeroes are significant". [U]'s own example of plain significant digits gives `12345` as `12300` |
| A tie goes away from zero | Convention | The figure record's rule: `roundTiesToAway` of IEEE 754-2008 §4.3.1, named as that record names it and not opened here. Opened: [G], `round-half-up`, "If the discarded digits represent greater than or equal to half (0.5) of the value of a one in the next left position then the result coefficient should be incremented by 1"; and [E], whose default rounding mode is `"halfExpand"`, "Ties away from zero" |
| Trailing zeros kept to `n` digits | Convention | [NB] §B.7.1: "6.974 951 5 rounded to 2 digits is 7.0" and "rounded to 5 digits is 6.9750". [N7] §7.9: in "l = 1.200 km" the zeroes "are assumed to be significant because if they were not, the value of l would have been written l = 1.2 km" |
| Per hundred: times a hundred, then `%` | Convention, and a named constant | [U], of the percent sign: "symbol used to indicate a percentage (1/100th) amount. (If present, the value is also multiplied by 100 before formatting. That way 1.23 → 123%)". [N7] §7.10.2: "the internationally recognized symbol % (percent) for the number 0.01". `PER_HUNDRED` stands in `constants/figure.rs` under these |
| No space before `%` | Convention | [U]'s example above, `123%`. **[N7] says otherwise** (below) |
| Which fractions are per hundred | Each entry's own cited source | As above |
| Groups of three, in the whole part | Convention, and a named constant | [U]: the group mark "separates clusters of integer digits to make large numbers more legible; commonly used for thousands (grouping size 3, e.g. "100,000,000")". [N10] §10.5.3: "groups of three". The three stands in `constants/figure.rs` |
| A comma | Convention | [U]: "in the U.S. locale, the ',' grouping character is replaced by ','". **[N10] says otherwise** (below). The owner's question 7 |
| Grouped from four digits | Convention | [U]'s table: a minimum of 1 gives `1000` as `1,000`. [N10] leaves four digits ungrouped "except when uniformity in a table is desired", and a list is a table |
| The point, the minus, the digits, no exponent | The figure record's rules 2, 3 and 5 | Not reopened |
| No scale named in words | Convention | [N7] §7.10.3: "Because the names of numbers 10⁹ and larger are not uniform worldwide, it is best that they be avoided entirely" |

**Conventions opened that say otherwise.**

- **On a tie.** [NB] §B.7.1, rule 3: where the digits dropped are a 5 followed
  by zeros alone, "the digit preceding the 5 is unchanged if it is even and
  increased by 1 if it is odd." [U]: "the default is to round "half-even"",
  which "minimizes cumulative error when applied repeatedly over a sequence of
  calculations". The shorter form takes the figure's rule and not these, for
  the figure record's three reasons, which hold here more strongly: a shorter
  form is rounded once and "is never summed after", since nothing takes one
  in; a tie is rare; and testing for an even digit needs a two with nothing to
  cite. One rule in one helper also means a reader learns one rule.
- **On the percent sign.** [N7] §7.10.2: "a space is left between the symbol %
  and the number by which it is multiplied". Its example ends "= 0.25 %", and
  goes on "but not" to one that ends "= 0.25%". [U] is the standard written for
  showing numbers in software, and [N7] for scientific writing in SI units, so
  [U] is followed.
- **On the group mark.** [N10] §10.5.3: the comma "should not be used to
  separate digits into groups of three. Instead, digits should be separated
  into groups of three … by the use of a thin, fixed space", and its own note:
  "The practice of using a space to group digits is not usually followed in
  certain specialized applications, such as engineering drawings and financial
  statements."

**Named constants and character literals.** `PER_HUNDRED` and the group of
three are the only numbers the function needs beyond zero, one and `RADIX`.
The comma, the percent sign, the minus and the point are character literals.

### The count of digits

It is a setting in anchor 5's sense: a free parameter, handed in, with a preset
that has a stated reason. Its type, domain, preset and reason are defined once
in `crates/analyze/src/settings/`, in a file of its own. It is **not** a field
of `Settings`, as `default_composite` is not: `settings/mod.rs` has "It is no
field of `Settings`, so no result's premises name it."

**Preset: three.** [NB] §B.7.2 measures a rounded number by its "relative
maximum possible rounding error", and works it for two digits: "± 0.5/36 = ±
1.4 %". By that measure a form of two digits can be as much as 5 % from its
figure (0.5 in 10), one of three digits 0.5 % (0.5 in 100), and one of four
0.05 %. Three is the fewest at which no shown form is more than half of one
percent from its figure. Whether a reader needs finer than that, no source read
says. That is why it is a setting and not a constant.

**What a principled count would need.** [NB] §B.7.2 has a rounded value keep
"the number of significant digits that is consistent with the maximum possible
rounding error" of what it was made from. A filing states that of each amount:
[X] §4.6.5 has the `decimals` attribute give "the number of decimal places to
which the value of the fact represented may be considered accurate". No
contract on main carries it. So the tool cannot yet show a figure to the digits
its inputs warrant, and this record does not pretend to.

**An argument, not a recorded setting.** No stored result depends on it, so:

- `METHOD_VERSION` does not move, now or when the preset changes. The analyze
  record moves it when "an outcome that a stored result could already hold
  would come out differently", and none does.
- A replay of a stored result is untouched. A shorter form is replayed by
  calling the function again with the figure and the count, and what a view is
  handed states the count.
- Changing the count takes effect at the next list. Nothing is run again.

Under way (a) it would have to be a field of `Settings`, or a constant, since a
kept form is a result. Either changes every hand-over's premises, and each
change of the count would be a run over the corpus.

### Every comparison is made on the full figure

- **A rank, a score, a share and a screen** read stored figures through
  `Number::read`, as on main. The order key store sorts by is "read off its
  characters", the full ones.
- **No function of the engine takes a shorter form in.** The function returns
  a type of its own, which offers its characters for showing and which no
  parameter of any engine function names. A form written per hundred or with a
  group mark is outside the reading grammar, so the one reader refuses it.
- **A view orders rows as the engine ordered them,** and never by the
  characters shown. If a view lets a reader sort by a column, the order is
  asked of the engine.
- **Two rows that look alike.** Invented: two companies score `0.62183` and
  `0.62178`. Both show `0.622`, at places 17 and 18. The reader sees the two
  places, which the engine set on the full numbers, the mark that each form is
  rounded, and each full figure one step away. Two companies with the same
  full score share a place, as `rank` already has it.

**How this is held:** by the type; by tests in analyze that the forms the
reader refuses are refused, which the `tests` gate runs; by the boundary's
test of the values and the shell's test of its rows, which `shell_tests` runs;
and by review. Only the last sees a caller that takes the characters of a
plain form such as `0.622` and hands them back as a bound.

### What a reader is told

- **That shown figures are rounded.** Each view that shows shorter forms says
  once, from the catalogue, how many digits they are shown to. Each form
  carries the engine's mark, so a view can tell a form that is the whole
  figure from one that is not.
- **How the full figure stays reachable.** It is handed over with the shorter
  form, in the same row, so no call is needed to show it. A reader reaches it
  from where the shorter one is shown, without leaving the view. How that
  looks is the record on the views'.
- **What is copied.** The figure as analyze wrote it: no group mark, no
  percent sign, a fraction of one. It is the form that reads back as the
  number and that every comparison used.
- **An absence stays an absence.** `GOALS.md`: "Absent data is shown as
  absence, with the reason." The function is handed a figure and nothing else,
  so an absence never reaches it. What a view is handed is either a figure
  with its two forms, or reasons. No shorter form turns one into a zero or a
  blank.
- **What the catalogue says.** Once, for every figure: the count in use, the
  rule in a sentence, and that the full figure has `SIGNIFICANT_DIGITS` digits.
  Per entry: whether its figure is shortened at all, and whether it is read
  per hundred. All of it is generated from the definitions in analyze. The
  words themselves are left to `where-the-plain-words-of-a-figure-are-kept.md`,
  which M7-20 proposes.

### Two roundings

Rounding a figure that was already rounded to 34 digits is a second rounding.

**Is it the defect the figure record names?** By its words, no: "A metric that
writes a figure and reads it back to continue rounds twice", and nothing
continues from a shorter form. By its reason, in part yes. That record wants
every figure to be "the exact result of its formula, rounded once", and two
roundings can give another answer than one.

**Worked by hand, on an invented number,** with three digits shown. The exact
number is `0.1235` less one part in ten to the fortieth: `0.1234` followed by
thirty-six 9s.

- *One rounding,* of the exact number to three digits. The digits dropped
  begin `4 9 9`, which is less than half. The answer is `0.123`.
- *Two roundings.* Analyze writes the figure to 34 digits. The six digits
  dropped are all 9s, more than half, so the last digit kept goes up and the
  carry runs to the fourth place. The figure is `0.1235`. Rounded to three
  digits that is a tie, and a tie goes away from zero. The answer is `0.124`.

They differ by one in the last digit shown. With `0.1235` plus the same amount,
both give `0.124`.

**When it can happen.** Only where all three hold: the figure was itself
rounded when written; the figure as written is exactly a tie of the shorter
form; and the exact number lay below it in magnitude.

Take the exact number as a quotient p/q of two whole numbers, in lowest terms,
and the tie as t. Below ten to the `n`, t is a decimal, and p/q differs from it
by at least one part in q times a power of ten. Above, t ends in a half, and
they differ by at least one part in 2q. For analyze to have written t, they may
differ by no more than half a unit of the figure's 34th digit. Worked through,
that needs q to be at least 2 × 10^(33 − `n`), or p to be at least 10^33. At
three digits shown: a denominator of 2 × 10^30 or a numerator of 10^33.

So a ratio of two amounts of fewer than fifteen digits each cannot show it. A
value discounted over many years multiplies denominators and can. So can a
figure built on a root.

**What is done about it.**

- The shorter form is defined as a rounding **of the figure**, and the
  catalogue says so. It does not claim to be a rounding of the exact number,
  which analyze no longer has once the figure is written.
- It stays within half a unit of its last digit of the figure, and the figure
  within half a unit of its 34th digit of the exact number.
- A test in analyze pins the worked case, so the behaviour is stated and not
  found.
- The figure is already what every later step computes from. The figure
  record: "It is never recomputed from the exact value", and `rank` reads
  stored figures back as numbers to score.
- If the decider holds that a shorter form must be one rounding of the exact
  number, way (a) is the only way that gives it (decider's question 1).

### What moves, way by way

Main holds `METHOD_VERSION` 7, `RANKING_VERSION` 2, `analyze-store` v5 and
schema version 1.

| | (a) A second form kept with the figure | (b) A function called on stored figures (chosen) | (c) No shorter form | (d) The shell cuts the characters |
| :--- | :--- | :--- | :--- | :--- |
| `METHOD_VERSION` | Moves: "how a figure is written". Structural, the decider's | Stays | Stays | Stays |
| `RANKING_VERSION` | Stays: no rule of the ranking changes, though the answer gains forms | Stays | Stays | Stays |
| `analyze-store` | A new version, with a field on a `value` outcome. Structural | None | None | None |
| Storage schema | A new version: the hand-over's encoding and a cell. Structural | None | None | None |
| A store already filled | **Refused.** "A store from another schema version is refused until a migration is written." It needs a run over the kept documents, or a migration | **Read on unchanged** | Read on unchanged | Read on unchanged |
| Protected paths | `contracts/` and `crates/store/schema/` | None for the form. `scripts/gates.sh` for the added check, task 3 | None | `scripts/gates.sh`, to say what the shell may do |

A task that opens a protected path is exclusive, is worked "from a session
whose root is the task's own checkout" by ruling 1 of
`sessions/2026-12-25-decider-1.md`, and needs the owner's `human-approved`
label.

**Spending a version and a run once.** M7-18 publishes `analyze-store` v6 and
schema version 2 and leaves `METHOD_VERSION` at 7. Task 3 of
`what-a-reader-is-told-where-a-filers-own-tags-disagree.md` (the tags record)
moves the method version once, and its review plans one run over the kept
documents "together with any other change waiting then". Under (b) this record
spends neither. Under (a) the contract and the schema would each move a second
time, after M7-18, unless M7-18 were widened before it is claimed; the method
version would move again unless the same task as the tags record's task 3
moved it; and the run is spent once only if all of it merges before the owner
starts it.

**What (a) adds to a hand-over and a store.** `sessions/2026-12-28-decider-3.md`
counts the second pass's store: 21,069,596 cells, hand-overs of 831,842,927
bytes as stored, and a file of 3,148,550,144 bytes. *Inferred:* at most one
shorter form for each cell, and at five to eight characters each that is 105 to
169 million bytes more in the `cell` table before SQLite's own overhead, and
one more value for each figure in every kept hand-over. How many of those
cells are figures and not absences no entry gives, so this is a ceiling.

### If the shell record were decided otherwise

It is Accepted, so the Decision rests on it: a module in the shell's own
process, and no contract at that line. Where the answer would differ:

- **A process the shell starts** (its question 1 answered no). The same
  function is called inside the engine's process. The figure, the form and the
  mark cross in a message, and the count of digits in the request. Nothing
  else changes.
- **A contract at that line** (its question 3 answered yes). The three things
  handed over for a figure, and the count, are fields of that contract. Adding
  them is a contract change on a protected path.
- **With no contract,** as accepted, a test of the values holds them.

This record decides nothing that is that record's: how a call crosses, which
operations there are, or where a row's name comes from.

## Alternatives

**(a) A second written form, written by analyze beside the full figure when
the figure is written, from the exact number, and kept with it.**

- *Gains.* One rounding of the exact number, so the case under "Two roundings"
  cannot arise. The form is a stored result, recorded with its premises.
- *Risks.* Everything in the table above: two protected paths, a method
  version, every filled store refused, and a run of hours. The count of digits
  becomes a premise of every stored figure, so changing it is another run. It
  does not reach a score or a share, which `rank` writes when a list is made
  and nothing stores, so those need a second mechanism anyway. It stores a
  thing that can be made from what is already stored, against "Ranking is
  composed late, over stored results".
- Not chosen. It is the answer if one rounding of the exact number is held to
  be required.

**(c) No shorter form: a view shows the figure whole.**

- *Gains.* Nothing moves and nothing can be misread as exact.
- *Risks.* A row of four figures is about 140 digits. It fails "Every figure
  can explain itself in plain words" in spirit, and a reader will round by
  eye, which is the one rounding nobody checks.
- Rejected.

**(d) The shell cuts or regroups the characters itself.**

- *Gains.* The least work. No function, no task in analyze.
- *Risks.* The figure record holds "A shorter display is a rounding, and anchor
  1 keeps rounding out of the shell". A correct cut needs a tie rule and a
  carry, so `9.996` becomes `10.0`; that is arithmetic. A second copy of the
  rule would live in Python or QML, where `literals` does not read and no gate
  could tell an allowed rounding from a forbidden one.
- **Not chosen, and not this record's to choose.** It rests on a reading of
  anchor 1, which is the owner's (question 2).

**Set aside, each for one reason.**

- **`vfi-boundary` does the rounding.** The shell record has "It computes
  nothing". And `literals` reads analyze alone.
- **Store does it,** in a query. Store keeps a figure's characters "exactly as
  written" and reads them only for an order key. Rounding there would put the
  rule in a third crate, which `literals` does not read.
- **The toolkit's own number formatting.** It would take a figure as a binary
  number, which the contracts carry characters to avoid, and it is the shell
  rounding. No page of Qt's on it was opened.
- **A count of places after the point for each unit.** No source read gives
  the counts, so each would be a bare choice.
- **A currency's own count of places for an amount per share.** [U] says
  supplemental data sets "the number of decimal places — and the rounding —
  according to the currency". It needs a table of currencies in analyze, and
  belongs with the amounts a statement shows.
- **A scale in letters,** such as [U]'s compact formats. It is for amounts of
  currency, which this record leaves, and [N7] warns against the names.
- **The count as a field of `Settings`,** under way (b). It would change every
  hand-over's premises for something no stored result uses.
- **A version of its own for the rule.** Nothing is kept under the rule, so a
  version has nothing to tell apart (decider's question 2).

**Not weighed at all:** digits and marks for any language but English; a
typographic minus sign; negative figures in brackets or in colour; and how a
reader types a rate into a field, which is entry and not display.

## The tier, part by part

| Part | Tier, and whose |
| :--- | :--- |
| Each reading of `ANCHORS.md` (the owner's questions 2 to 4) | **The owner's,** whatever the tier |
| The new function of analyze's, and what it hands back | **Structural:** "new interfaces". The decider's |
| `METHOD_VERSION` | **Does not move.** Under (a) it would, Structural, by the figure record's tier |
| A field of a contract, an addition to the schema | **None.** Under (a), each Structural, on a protected path |
| The count of digits as a preset in the settings layer | **Structural,** with the function it is an argument of |
| `PER_HUNDRED` and the group of three, in `constants/figure.rs` | Within the three places `bare-literal-lint.md` allows. No fourth place and no allowlist entry |
| The statement added to a `FractionOfOne` entry | **Structural,** the tier of the figure record, which fixed what an entry says of its figure |
| Each superseded sentence of the figure record, and the one of the analyze record | **Structural,** the tier of each record. The decider's |
| A check added to the shell's gates (task 3) | **Structural:** "new gates". It refuses more and lets in nothing. On a protected path, so the owner labels it |
| A change to an anchor's words, a weakened or removed gate, a wider allowlist | **None.** Any of them would be Constitutional, and this record asks for none |

## The implementing tasks, in order

None is queued here.

1. **The shorter form in analyze.**
   - **Owns:** `crates/analyze/src/arithmetic/`,
     `crates/analyze/src/constants/figure.rs`, `crates/analyze/src/settings/`
     for the count's file and `mod.rs`, `crates/analyze/src/metrics/mod.rs`
     for reading an entry's unit by name, `crates/analyze/src/lib.rs`, a test
     file under `crates/analyze/tests/`, and `docs/adr/README.md` for the rows.
   - **Exclusive:** no. **Protected:** none.
   - Until task 2, every `FractionOfOne` entry is read as a fraction.
     `METHOD_VERSION` stays, and no `expected` under `fixtures/` and no
     baseline moves; if one would, the task ends as an escalation. Its pull
     request times the function over the figures of 5,028 invented rows, the
     size `gui-toolkit.md` gives for the list.
2. **Which fractions are read per hundred.**
   - **Owns:** `crates/analyze/src/metrics/`.
   - **Exclusive:** no. **Protected:** none.
   - It reads each of the 26 entries' cited sources and quotes the passage for
     each "per hundred". One it cannot open stays "as a fraction".
3. **A check that the shell names no way to round, format or parse a number.**
   Only if the decider wants it (question 3).
   - **Owns:** `scripts/gates.sh`, and any file under `shell/` that must be
     reworded to pass.
   - **Exclusive:** yes. **Protected:** `scripts/gates.sh`.
   - The names are listed from pages the task opens, with a planted proof for
     each.
4. **No task of this record's:** the boundary hands the three things over.
   That is done in the shell record's tasks 2 and 3, whose "test of the
   values" then also holds that every figure comes with its shorter form and
   its mark, and every absence with neither.
5. **The views** show what they are handed. They are ADR-001's task 6.

**The order against other work.**

- **M7-18** is exclusive and owns `crates/analyze/` and `docs/adr/README.md`.
  Task 1 goes after it.
- **The tags record's tasks 3 and 4.** Its task 3 owns `crates/analyze/`, so it
  and tasks 1 and 2 here never run beside each other. Either order works,
  since no version moves here. Its task 4 owns `pass.rs` alone and shares
  nothing.
- **Task 2 of the ranking-cost record,**
  `what-a-ranking-over-the-whole-corpus-costs-and-what-the-landing-view-is-handed.md`,
  owns `crates/analyze/src/rank.rs` and `rank/read.rs`, which nothing here
  touches. Both name `docs/adr/README.md`, so one waits for the other.
- **ADR-001's tasks 4 to 6** (`gui-toolkit.md`). Its task 4 is the shell
  record's task 1 and shares nothing with task 1 here. Its task 5, the record
  on the views, reads this one. Its task 6, the views, comes after task 1
  here.
- **The shell record's tasks.** Task 1 here goes before its tasks 2 and 3, so
  that each handing over is written once. Task 2 here goes before its task 4,
  the catalogues. Task 3 here goes after its task 1, which also owns
  `scripts/gates.sh`. Its task 5 shares nothing.

## For the owner

The tool works every figure out to 34 digits and keeps it that way, so that
nothing is lost. Nobody can read a list like that. This decides how a figure is
made short enough to read, without the window doing any arithmetic, and how you
can always see the real one.

**What you would see under each way.** The company and every number are
invented.

| Way | A row of the list | A figure on a company's page |
| :--- | :--- | :--- |
| **(a) The engine stores a short copy beside every figure** | `17  Example Company  0.622  0.0841  0.433  1.52` | "Return on assets 0.0841", and the full figure when you ask for it |
| **(b) The engine makes the short form each time a screen is shown** (recommended) | The same | The same |
| **(c) No short form** | `17  Example Company  0.6218487394957983193277310924369748  0.08413461538461538461538461538461538  0.4326923076923076923076923076923077  1.521739130434782608695652173913043` | The same long figure |
| **(d) The window shortens figures itself** | As (a) and (b) | As (a) and (b) |

**What each costs.**

- **(a):** once it is built, the tool cannot open the data you have gathered.
  You would start a new run over the documents you have kept, which takes
  hours. It changes two protected parts of the project, which need your
  signature. Changing how many digits you see would mean another run each
  time.
- **(b):** no new run and nothing to sign for the short form itself. You can
  change how many digits you see at any time. In a very rare case a short
  figure can be off by one in its last digit against a perfect rounding. The
  full figure is never affected.
- **(c):** nothing, and the list stays unreadable.
- **(d):** the least work. It goes against your first rule as it has been read
  so far, and nothing could check it automatically.

**Recommendation: (b).**

**Questions for you.** Questions 2 to 4 ask how your own rules are to be read.

1. **Which way?** *Recommendation: (b).*
   - *(b):* built in two small pieces of work, with nothing to run again.
   - *(a):* choose it if you want every short figure to be a perfect rounding
     of the exact number. It costs a run of hours and your signature.
2. **Your first rule says the window "holds no analysis logic". Is each of
   these analysis, which only the engine may do?** *Recommendation: yes to all
   four, so that the window never changes a single character of a number.*
   1. Cutting a figure down to fewer digits, which is rounding.
   2. Putting commas into a long number.
   3. Turning 0.184 into 18.4%, which is multiplying by a hundred.
   4. Writing a large amount as so many millions, which is dividing. Nothing is
      built on this yet.
   - *Yes:* one rule that is simple to check. The engine does a little more.
   - *No to any:* the window may do that one. It is less work, there are then
     two places to get it wrong, and no automatic check can tell allowed
     arithmetic from forbidden.
3. **Your second rule says a later stage never calls an earlier one. May the
   part that sits above the stages hand stored figures back to the analysis
   stage to be shortened, as it already does to rank them?** *Recommendation:
   yes.* You accepted the same for ranking.
   - *Yes:* way (b) can be built.
   - *No:* only (a) or (c) is left.
4. **Your fifth rule says every result records the settings it was made with.
   Is "how many digits to show" such a setting, to be stored with every figure,
   or only an instruction about how to show it?** *Recommendation: only an
   instruction.* No stored figure depends on it.
   - *An instruction:* you can change it freely.
   - *A stored setting:* every change means a run of hours.
5. **How many digits?** *Recommendation: three,* as in `0.622`, `14.3` and
   `1,437`. A shown figure is then never more than half of one percent from the
   real one. No rule of the trade that we could open gives a number.
   - *Three:* short rows.
   - *Four:* `0.6218`, `14.31`. Finer, and wider rows.
   - You can change it later either way.
6. **Should figures such as a margin show as 18.4% or as 0.184?**
   *Recommendation: as a percentage wherever the measure's own source writes it
   as one, and as a plain number otherwise.* A current ratio would stay `1.52`.
   - *Yes:* one more piece of work, reading each of 26 sources.
   - *No:* every such figure reads like `0.184`.
7. **`1,234,567` or `1 234 567`?** *Recommendation: the comma.* It is what
   the standard for software gives for American English. The space is the
   scientific convention, and that convention itself excepts financial
   statements.
   - *The comma:* familiar beside an American filing.
   - *The space:* cannot be mistaken for a decimal comma by a reader from a
     country that writes one. Either costs the same to build.

### For the decider

1. **Is a rounding of the written figure, from which nothing continues, within
   "Rounding happens once"?** Recommended: yes, with the case under "Two
   roundings" written down and pinned by a test. If no, the Decision is (a).
2. **Does a rule under which nothing is kept need a version?** Recommended: no.
   `METHOD_VERSION` names what a stored result holds, and a version here would
   tell nothing apart. What a view is handed states the count instead.
3. **Is the added check over the shell worth an exclusive task and the owner's
   label?** Recommended: yes, after the shell record's task 1. Without it "the
   shell changes no character of a number" rests on review alone.
4. **May the count's preset stand in the settings layer without being a field
   of `Settings`?** Recommended: yes, as `default_composite` does.
5. **Is task 2 its own task, or part of the catalogues?** Recommended: its own,
   before the shell record's task 4. It reads 26 sources.
6. **For the planner:** the catalogue holds 57 entries. The 62 in this task's
   file counted five that tests build.

## Consequences

**Easier:**

- A list can be read, and no store is filled again for it.
- The count of digits can change at any time and costs nothing.
- One rule shortens every kind of figure, in one module, beside the rule it
  shares a helper with.
- The shell has one instruction that a test can hold: show the characters
  handed, and change none.

**Harder:**

- A shorter form is two roundings from the exact number, and in the case
  worked above it differs from one. That is written down, not removed.
- A reader who screens on a figure they read off the list may be surprised.
  Invented: a row shows `18.4%` and is left out by "at least 0.184", because
  its full figure is `0.18395`. The screen is right, and the full figure shows
  why.
- A very large or very small figure is not short. `0.0000412` and a whole
  number of twenty digits are both shown in full.
- Analyze has a third public function, and every `FractionOfOne` entry one
  more statement that needs a source.
- The boundary hands three things for a figure where it would have handed one.

**Expensive to reverse:** little. Nothing is stored under this rule, so a
changed rule changes the next screen and no data. The per-hundred statements,
once 26 sources are read, are the part worth keeping.

## Enforcement

It applies anchors 1, 4, 5 and 6 and edits none.

**Anchor 1, for a shorter form.**

- **The shell's four gates,** which M7-14 added and main holds. `shell_packages`
  refuses any numeric library. `shell_imports` lets in a short list that holds
  no module for decimals, fractions, mathematics or locales. `shell_qml`
  refuses a JavaScript file, `function` and `=>`. None reads for arithmetic:
  the gate file says so, in the words quoted under Context.
- **Task 3's check,** if taken: the shell's Python and QML name no way to
  round, format or parse a number. It is a list of what is refused, read as
  `ambient` reads a name, with a planted proof for each.
- **The boundary's test of the values,** in the shell record's tasks 2 and 3:
  nothing handed over is a Python `float`; every figure comes with its shorter
  form and its mark; an absence comes with reasons and neither.
- **A test in the shell,** with no screen, over invented rows: the text each
  cell shows is, character for character, the form it was handed, and the rows
  stand in the order handed.

**Anchor 5, for the rule.** `literals` reads the new function as it reads all
of analyze outside tests. So the hundred and the three stand in `constants/`
under their citations, the preset stands in `settings/`, and no literal but
zero and one stands in the function. No allowlist entry is asked for.

**Anchor 4.** `purity` and `ambient` read analyze as today. The function links
and reaches nothing.

**The tests in analyze that hold the form,** in task 1, at the least:

- a tie, positive and negative, and a tie whose kept digit is even, which
  still goes away from zero;
- a negative number; zero; and `-0` read and shown as `0`;
- a number that a count of places would round to zero, shown with its digits;
- one divided by ten to the fortieth, and ten to the fortieth, each positional;
- a carry: `99.96`, `9.996` and `999.6`;
- trailing zeros kept: `4.2` as `4.20`;
- one spelling: `0.50` and `0.5` give the same form;
- each unit: the four that are shortened, per hundred and as a fraction, and
  `Signals` and `Years` handed back as written;
- a score and a share;
- the mark, true and false;
- a count outside 1 to `SIGNIFICANT_DIGITS` refused;
- the worked case under "Two roundings", pinned;
- a form per hundred and a grouped form each refused by `Number::read`;
- every entry of the catalogue has a kind, and every `FractionOfOne` entry a
  statement.

**What no gate sees:**

- **Arithmetic in plain Python or a QML expression** that uses no name on task
  3's list. `ANCHORS.md` leaves it to the reviewer.
- **A view that cuts a figure to fit its column.** *Inferred,* with no page
  opened: a text item can shorten what it shows. The record on the views reads
  that, and a test with no screen cannot see what an eye sees.
- **A view that re-sorts rows itself.** The shell's test sees only the views it
  is given.
- **A caller handing a plain shorter form back** as a bound or a setting.
- **The difference from one rounding of the exact number.** Analyze keeps no
  exact number once a figure is written, so nothing can compare.
- **The marks.** `literals` does not read character literals, so the comma and
  the percent sign are held by tests and review.
- **A precision in a format string** in analyze, which is the figure record's
  own gap and stays.
- **Whether each citation is true,** and whether a source really writes a
  figure per hundred. The worker's reading is the only check, as
  `sources-a-task-can-read.md` has it.
- **That the words a view uses are fair.** They are the owner's to judge.

## Sources

Opened on 2026-12-28, each as the page's own text, and each quotation found in
it.

- [U] Unicode Technical Standard #35, Part 3: Numbers, CLDR version 49,
  <https://unicode.org/reports/tr35/tr35-numbers.html>
- [N7] NIST Special Publication 811, *Guide for the Use of the International
  System of Units (SI)*, chapter 7,
  <https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-7-rules-and-style-conventions-expressing-values>
- [N10] the same, chapter 10,
  <https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-10-more-printing-and-using-symbols-and-numbers>
- [NB] the same, appendix B,
  <https://www.nist.gov/pml/special-publication-811/nist-guide-si-appendix-b-conversion-factors>
- [G] *Decimal Arithmetic Specification*, version 1.70, IBM, 7 April 2009, "The
  Arithmetic Model", <https://speleotrove.com/decimal/damodel.html>
- [E] *ECMAScript 2027 Internationalization API Specification*, the draft of
  26 December 2026, §16.1.2, Table 29 and §16.5.2, <https://tc39.es/ecma402/>
- [X] *Extensible Business Reporting Language (XBRL) 2.1*, the recommendation
  of 31 December 2003 with errata to 20 February 2013, §4.6.5,
  <https://www.xbrl.org/Specification/XBRL-2.1/REC-2003-12-31/XBRL-2.1-REC-2003-12-31+corrected-errata-2013-02-20.html>

**Not opened, and given no clause that was not read:**

- **IEEE Std 754-2008.** It is named as the figure record names it.
- **ISO 31-0,** which [N7], [N10] and [NB] cite for their rules.
- **CLDR's own data files,** with the patterns and marks for English. The
  command that would have fetched them was refused by the hook that guards
  protected paths, because their host's name holds the letters of one. It was
  not got round. So what is said of English rests on [U]'s own examples.
- **Any page of Qt's** on formatting a number or shortening a text.
- **Any page on how many digits a ratio, a multiple or an amount per share is
  shown to in financial reporting.** None was found.

**Inferred, not read or run:** the bytes a second form would add to a store;
that shortening a list's figures takes little beside the ranking, since a
figure is already decimal digits and rounding it reads one digit past the cut;
that a text item can shorten what it shows; and that English data groups from
four digits.

## Decision review

By the decider, not the proposer.

- **Authority:** the owner's for each reading of `ANCHORS.md` (questions 2 to
  4) and for the four choices put to the owner (questions 1, 5, 6 and 7); the
  decider's for the rest, which is Structural. The owner answered the seven
  questions in the session on 2026-12-28, "accept all", to the decider's
  recommendation on each, which was the record's. This review is merged by
  the owner, and that merge is the signature on the readings.
- **The owner's answers:**
  1. **Way (b).** The shorter form is made by analyze when a view is made,
     and kept nowhere.
  2. **Yes to all four.** Cutting a figure to fewer digits, putting group
     marks in, writing a fraction per hundred and naming a scale are each the
     engine's alone. Anchor 1 is read so: the shell changes no character of a
     number.
  3. **Yes.** The part above the stages may hand stored figures back to
     analyze to be shortened, as it does to rank them. Anchor 2 is read so.
  4. **An instruction about showing.** The count of digits is no premise of a
     stored result and is recorded with none. Anchor 5 is read so.
  5. **Three digits.**
  6. **Per hundred where the measure's own source writes it so,** and a
     fraction otherwise.
  7. **The comma.**
- **The decider's answers:**
  1. **It is within "Rounding happens once".** That sentence forbids a
     figure that is written, read back and continued from. Nothing continues
     from a shorter form. The worked case is pinned by a test.
  2. **No version.** Nothing is kept under the rule, so a version would tell
     no two things apart.
  3. **The check over the shell is worth its task.** It also takes the three
     things the shell's gates let through, listed in
     `sessions/2026-12-28-decider-7.md`, so that the gate runner is opened
     once for all of it. It goes after the shell record's task 1.
  4. **Yes.** The preset stands in the settings layer and is no field of
     `Settings`, as `default_composite` stands.
  5. **A task of its own,** with one leave for the planner: where a family's
     words are written from the same source under
     `where-the-plain-words-of-a-figure-are-kept.md`, that task may also
     state which of its entries are read per hundred. No file is owned by two
     tasks in flight.
  6. **For the planner:** the catalogue holds 57 entries.
- **Checked:**
  - **Nineteen of its quotations from the repository** were looked for in
    the files it names, the superseded sentences among them. All stand.
  - **What it says main holds.** `DERIVATIONS` lists 57 entries.
    `SIGNIFICANT_DIGITS` is 34, `METHOD_VERSION` 7 and `RANKING_VERSION` 2.
  - **The worked case under "Two roundings"** was done again by hand. One
    rounding of the invented number gives `0.123`; the figure as written is
    `0.1235`, a tie, and gives `0.124`.
  - **Not checked:** the five pages the worker opened; the bound on when two
    roundings can differ, which was read and not proved again; and the table
    of forms, read by eye and not run.
- **Verdict and why:** Accepted, way (b).
  - **Why this way.** The figure of 34 digits is what the tool knows, and
    nothing a reader is shown should replace it. A shorter form is a way of
    looking at it. Made when it is looked at, it costs no run, no version
    and no second thing in the store to fall out of step, and the count of
    digits stays the reader's to change. Kept beside the figure, every one
    of those would be paid, to buy a rounding that differs from this one
    only in a case no ratio of two filed amounts can reach.
  - **Why the two roundings are borne.** The shorter form is never more than
    half a unit of its last digit from the figure, the catalogue says it is a
    rounding of the figure, and the figure is one step away. A reader who
    needs the exact digit has it.
  - **Why anchor 1 is the stronger for it.** "The shell changes no character
    of a number" is a rule a test can hold. A shell allowed to round a little
    is one no gate can read.
  - **Conditions on task 1.**
    1. Its tests pin the worked case and every row of the table of forms.
    2. Its pull request says how long the function takes over the figures of
       5,028 invented rows.
    3. It moves no `expected` and no baseline. If one would move, it stops.
  - **Condition on the task that states per hundred.** Its pull request
    lists, for the owner, each entry left as a fraction because its source
    could not be opened, so that two like figures shown two ways have their
    reason written down.
  - **Told to the owner, and accepted:** at three digits a value per share
    of `23.47` is shown `23.5`, beside a close shown as published. The record
    on the views may ask for another count for a kind of figure, and that is
    then a record of its own.
- **What would have changed it:**
  - A filled store that had to be run again under (b). It does not: nothing
    stored moves.
  - Two roundings differing for a plain ratio of two filed amounts. Then a
    reader would meet it daily, and (a) would be worth its run.
  - The owner reading anchor 2 against a call back into analyze. Then only
    (a) or no shorter form was left.
