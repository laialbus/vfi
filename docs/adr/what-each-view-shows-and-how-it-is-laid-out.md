# The window has six views, each showing what one named operation of the engine hands it and changing none of it; a trend is one column for each year from a zero line, placed by analyze; a view orders, counts and checks nothing; and every number of the look stands in one file

- **Status:** Accepted
- **Authority:** Routine for layout and look. Structural for the two functions
  analyze would gain and for what the catalogue would gain. Each reading of
  `ANCHORS.md` and of `GOALS.md` is the owner's, whatever the tier, and the
  decider does not accept those alone (see "The tier, part by part")
- **Proposed:** 2026-12-28, by `M7-27`
- **Decided:** 2026-12-28, by the owner for each reading of `ANCHORS.md` and
  of `GOALS.md` and the choices put to the owner, and by the decider for the
  rest
- **Touches:** the layout and look of every view; two new public functions of
  `vfi-analyze`, one that names a history's years in order and one that places
  a series of figures on a scale; entries the catalogue analyze gives would
  gain, for a statement's line and for a refusal; and the row of
  `docs/layout.md` that has "The views, one QML file apiece." Six readings of
  `ANCHORS.md` and four of `GOALS.md`, each put to the owner. No anchor's
  words, contract, schema, gate, edge, dependency, package or import list
  moves. `METHOD_VERSION` and `RANKING_VERSION` stay. Nothing is implemented.

  **Superseded in part, by addition, if the owner answers question 10 yes,** in
  `where-the-plain-words-of-a-figure-are-kept.md` (the plain-words record,
  Structural): its row "A concept's name for a reader", kept as "one entry for
  each concept of the vocabulary". An entry would also say what the line is,
  and the catalogue would gain an entry for each state of a concept and each
  way a value is set. Nothing that record decides is removed.

  **Met, and ended by their own words.** Each of these left a question to this
  record, and "What earlier records left" answers it:
  - `gui-toolkit.md` (ADR-001): "**How views are laid out,** and who turns a
    value into a position on a trend".
  - `how-the-shell-reaches-the-engine.md` (the shell record), of its task 3:
    "If that turns out to be more than a function beside the year test, it is
    a record of its own." It is more, and this is that record.
  - The plain-words record, four things "Left to the views' record or one of
    its own".
  - `how-a-figure-is-written-shorter-for-a-reader.md` (the shorter-form
    record): "How that looks is the record on the views'"; "Whether a statement
    shows amounts in thousands or millions is the record on the views'"; and
    "The record on the views reads that".
  - `what-a-reader-is-told-where-a-filers-own-tags-disagree.md` (the tags
    record), task 6: "**The views** show the mark, the two amounts and the
    words."

  **Read, and standing:** ADR-001's Decision, "a trend is drawn with Qt Quick's
  own shapes". A column is one of Qt Quick's own, a `Rectangle`. Whether that
  reading holds is the decider's question 2. The row for `docs/adr/README.md`
  is placed by the first implementing task.

## Context

ADR-001 lists this among "What this leaves to later records", and its task 5
is "**The records on the key and on the views.** One file each in `docs/adr/`."
This is the second. The record on the key is not written here.

**What asks for it.** `GOALS.md`, M7, "Done when":

- "The landing view is a ranked list over the full corpus, and scrolling stays
  smooth at that size."
- "Selecting a company opens statements, trends, scores, valuation, and
  dividend safety."
- "No long operation ever blocks the interface."
- "Absent data is shown as absence, with the reason."
- "Every figure can explain itself in plain words: what it measures, how to
  read a high and a low value, where it misleads, and the source it comes
  from."
- "The shell contains no analysis logic."
- "The look follows the Chadō aesthetic: restraint, asymmetry, space, quiet
  color, deliberate pace."

From ADR-001, the row this record answers: "QML files under `shell/`. Scaling
a value to a pixel is drawing; choosing a range that says something is not".
From the plain-words record: "**A word is the engine's when it says what a
number is, how it is read, where it misleads, where it comes from, or why it
is absent or a company unscored; every other word on a screen is the
view's.**"

**Fixed, and not reopened.** Each is rested on as main holds it at `2870c6d`.

- **The toolkit.** ADR-001, Accepted: PySide6 with Qt Quick,
  `PySide6_Essentials` alone, and "Python holds every model and every call to
  the engine, and QML holds layout, look and motion alone."
- **The module.** The shell record, Accepted: one module, operations and "no
  piece of one"; "A figure is the characters analyze wrote, never a Python
  number. An absence is its reason, never an empty text"; "Anything that
  ranks, reads the network or writes is a job"; "The list comes over whole,
  once"; "It keeps nothing between calls." The owner's fifth answer: "The
  window also runs a pass and values a shortlist, after the list and the
  company page work."
- **The shorter form.** Accepted: "**The shell shows the characters it is
  handed and changes none.** It does not cut, round, group, scale or compare
  them", and "**A view orders rows as the engine ordered them,** and never by
  the characters shown. If a view lets a reader sort by a column, the order is
  asked of the engine." The owner's second answer: "the shell changes no
  character of a number."
- **The words.** Accepted: kept in analyze, reaching a view "only through the
  catalogue analyze gives".
- **The trial.** `sessions/2026-12-28-decider-8.md`: "**The trial list is
  smooth,** by the owner, who opened it and scrolled."

### What main holds, checked at `2870c6d`

- **`shell/`** holds a manifest, a lock, four Python files, two QML files and
  three test files. The window opens on a trial list of 5,028 invented rows,
  made in `shell/vfi_shell/trial_rows.py`. No view reads the engine, and
  `crates/boundary/` does not exist: M7-26, which makes it, is queued.
- **`docs/adr/`** holds no record on the views, on the look or on where the
  key is kept.
- **The gates read the shell four ways** (`scripts/gates.sh`). Its Python may
  import four modules of `PySide6`, `QtCore`, `QtGui`, `QtQml` and `QtQuick`,
  then `sys`, `time`, `unittest` and `vfi_shell`. Its QML may import `QtQuick`
  and `QtQuick.Shapes` and nothing else, under "A new entry here loosens a
  gate." **So no view can use Qt Quick Controls:** every scroll track, field
  and thing to press is the shell's own, made of `QtQuick`'s items, as the
  trial's track is. `sessions/2026-12-28-M7-15.md`: "The QML list holds no
  scroll bar, so the view draws its own track".
- **The trial's QML sets `elide: Text.ElideRight` on every cell,** a figure's
  among them, names no text format, and holds its sizes and colours as
  properties of its own. It "Settles nothing of the look, the columns or the
  layout of any view."
- **`DERIVATIONS`** in `crates/analyze/src/metrics/mod.rs` lists 57 entries.
  An entry's `stated_at` is `Shape::Instant` for eight and `Shape::Duration`
  for forty-nine. `rank::table` marks thirteen of them `Use::Priced`.
- **`contracts/canonical-concepts/v4.toml`** states twenty-eight concepts under
  four comments: "Income statement — flows over a period." (nine), "Shares and
  per-share amounts." (four), "Balance sheet — balances at an instant."
  (twelve) and "Cash flow — flows over a period." (three). The comments are no
  field: a concept states `measure`, `unit` and `sign`, and not which statement
  it stands in.
- **A period has no label.** The same contract names one by its dates alone:
  "no year, no quarter, no fiscal label, no length, no ordinal."
- **The year test is private.** `year` in
  `crates/analyze/src/metrics/reading/year.rs` is `pub(in crate::metrics)`.
- **A ranking of one criterion is already a request.** `Ranking::criteria` in
  `crates/analyze/src/rank.rs` is "One or more, each metric once."

### What was read, and what was run

Every statement about Qt below is from a page opened in this run on
2026-12-28, quoted as found and cited by a tag that "Sources" resolves. A
statement marked *inferred* is the worker's reasoning and was not read.
**Nothing was run:** no window, no view, no drawing and no trial. No page of
PySide6's own was opened, and nothing is said of PySide6 beyond what the
repository holds.

## Decision

**The window has six views. Each asks one operation of `vfi_boundary`, shows
what it is handed, and changes none of it.** A view lays out, styles and
moves. It does not order, count, compare, shorten, check or explain.

Where a part below rests on a reading of `ANCHORS.md` or of `GOALS.md`, it is
what is proposed and no more. It names the owner's question, and stands only
on the owner's answer.

### The views

The operation is named by the shell record's task. "Running", "refused" and
"failed" are the three states that record gives a job: `take` "hands back a
refusal as a value, with the cause the engine named", and a panic comes back as
"a third state, *failed*, with the panic's words".

| View | What a person does | What it shows, by the engine's names | Operation | Running | Refused | Failed |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **1. The list** | Scrolls; types a word to find a company; picks a row; picks a column's heading to rank by it | `rank::Answer`: under `Order::Scored` each `place`, `score` and, per criterion, `figure`; then `apart` with each `Why`; then `screened_out` with the condition `failed`. Each row's name and ticker, from `FilerLedger::verdicts`. Each figure in its shorter form, and its note where it has one | Task 2, "The list, with names." A job | The last list stays, quieter, under words that a list is being made. A ranking tells no progress and "never asks" to stop, so none is shown | The engine's sentence for the `Refusal` or the `Unranked`. The last list stays | The words handed, that no list was made, and a way to ask again |
| **2. The company** | Reads; moves between five parts; picks a figure or a line to have it explained and drawn | The filer's `HandOver`: `history`, `prices`, `premises` and `results`, and when it was written. Its years in order, and each series placed (see "A trend") | Task 3, "One company, whole." | The row picked is shown at once, from the list the shell holds; the parts say they are being read | The engine's sentence, the company being one store no longer holds among them | As the list |
| **3. A figure's account** | Reads, beside the figure, without leaving the view; copies the full figure | From the catalogue: the name a person reads, what it measures, a high figure, a low figure, where it misleads, the source, and `meaning` beneath. The figure as written, and whether the form shown states another number. For an absence, each reason's sentence. For a note, its sentence | Task 4, "The catalogues" | Read once when the window opens. Until then the place says so | The engine's sentence | As the list |
| **4. What the list is made under** | Reads; changes a criterion, a direction, a weight, a condition, the date or the count of digits, and asks for the list again | `made.request`: `as_of`, `screen`, and `ranking` with each `metric`, `better` and `weight`; `default_composite` with its reasons; `rank::table`, for which metrics may rank; the eleven fields of `Settings`, each with its name and meaning, unit, domain, preset, the preset's reason and the value used; `METHOD_VERSION` and `RANKING_VERSION` | Tasks 2 and 4 | As the list, which it changes | The engine's sentence beside the field it names. Nothing typed is lost | As the list |
| **5. The update** | Starts a pass, watches it, stops it, carries it on | The step and the count the handle names; `Ended`, and what `Halt` stopped it | Task 5, the pass. A job of hours | The step and count, read on the timer. Every other view stays usable | `Unpassed` or `Unresumable`, in the engine's words | The words handed; what was written stays, and it can be carried on |
| **6. The shortlist** | Picks at most `SHORTLIST_MOST` companies and asks their prices | What `value_shortlist` answers, and each company's valuation as view 2 shows it | Task 5, the shortlist. A job. It waits on the record on the key | That prices are being asked | The engine's sentence, a missing key among them | As the list |

**Which M7 needs.** Views 1 to 4 meet the seven lines under "Done when", and
those lines can be checked without 5 and 6. Views 5 and 6 are brought in by
the owner's fifth answer, "after the list and the company page work", and
follow in that order. Until view 6 exists, every figure that reads a price is
an absence that says no price was asked. Those are the thirteen `rank::table`
marks `Use::Priced`: ten of the fourteen under "valuation" below, the two
yields, and `altman_z_score`. Whether M7 is called finished before views 5 and
6 is a reading of `GOALS.md`, and the owner's (question 12).

**Rules every view keeps.**

1. **It shows the characters handed.** A number is the text the model was
   given. No view sets `elide`, a wrap, a line limit or `clip` on a text that
   shows a number (see "A figure cut to fit").
2. **It shows text as plain text.** Every text the engine handed is shown with
   `textFormat: Text.PlainText`. A company's name is EDGAR's, and Qt's default
   is "Text.AutoText", "detected via the Qt::mightBeRichText() heuristic";
   any other format than plain "will support rich text features such as
   changing colors, font styles and inline images. This includes loading
   images remotely over the network" [S9].
3. **It orders nothing.** Rows, years, lines of a statement and figures under
   a heading stand in the order handed.
4. **It checks nothing a person types.** What is typed goes to the engine as
   typed, and the engine refuses in words. A field names no validator: Qt's
   are "IntValidator, DoubleValidator and RegularExpressionValidator" [S11],
   and the first two read a number.
5. **No colour, size or place depends on what a figure is worth.** A view
   styles by what kind of thing it was handed: a figure, an absence, a note.
   Telling a good figure from a poor one is a comparison, and a judgement
   `GOALS.md` leaves out as "advice framed as a recommendation to buy or sell".
6. **It types no word of a figure.** A heading, the name of a group, a word of
   progress and a word of the look are the view's. A column that shows a
   figure is headed with the figure's name from the catalogue.
7. **An absence is words.** A cell shows the reason's sentence, which the
   catalogue keeps "short enough to stand in a cell", and never a zero, a dash
   or a blank.
8. **It keeps nothing when the window closes,** in this version. What a person
   set in view 4 is gone, and the window opens on the preset. Keeping it would
   have the shell write a file, where `ANCHORS.md` has "Local persistence,
   written only by the engine" and "The engine holds no per-user state". The
   owner's (question 8), and settled with the record on the key.

### What a company opens to

One page, five parts, reached without leaving it. Above them: the name, the
ticker, the CIK, the year the list read, the place and score the list gave,
and when the filer was written.

**What the store holds, and what is missing.** Each cell can be checked by
opening the file named.

| Part | What the store holds, and where it is stated | Missing |
| :--- | :--- | :--- |
| **Statements** | `history` of the hand-over (`contracts/analyze-store/v6.toml`): at each period, each of the twenty-eight concepts of `contracts/canonical-concepts/v4.toml` as a `Value`, `NotApplicable` or `Unknown`. By the concepts' contract a `Value` carries its amount, "the way it was set, one of three", its source tags, its filing and its rule, and each figure kept beside it | **Every line no metric reads.** The contract's `operating` kind names an income statement "running revenue to cost of revenue to operating expenses to operating income"; the set holds the first and the last and neither between. Which statement a concept stands in: a comment, and no field. Which periods are years. Words for a line beyond its name, for a state and for a way |
| **Trends** | `results`: "each metric the method version computes at that period", as a `value` with its `figure` and `notes`, or `absent` with its `reasons` | Which periods are years, and in what order. A place for each figure on a scale. Whether a series is in one currency |
| **Scores** | `results`, for metrics 37 to 51 of `DERIVATIONS`. In the list's answer, not the store: `Scored::score`, `place` and `Placed::share` | Nothing but words |
| **Valuation** | `results`, for the fourteen metrics below; `prices`, as `asked` with its crossing or `not_asked`; `premises`, with each setting's value used | A price, until view 6: `value_shortlist` is the one call that asks one |
| **Dividend safety** | `results`, for the thirteen metrics below | **A measure of safety.** No accepted record defines one, and no metric states one |

**Statements show the lines the tool reads, by year.** The view shows each
concept at each year the engine names, the amount "as published, with its
whole part grouped", under the four headings the contract's comments give.
It says once, in the view's own words, that these are the lines the tool reads
and not the whole statement. Quarters and other durations are held and not
shown in this version. Whether that meets "statements" is the owner's
(question 9).

**The groups.** A group's name is the view's, by the plain-words record. Which
figures stand under it is drawn here from `GOALS.md`, M5, which names the
families: "profitability, returns on capital, valuation multiples, liquidity,
leverage, financial health and bankruptcy scoring, the established screens,
and discounted cash flow with margin of safety", and "yield and relative
yield, payout on earnings and on free cash flow, coverage, growth rate and
streak, retention and sustainable growth, quality heuristics, and
dividend-based valuation." Numbers are places in `DERIVATIONS`. The record
given is the one that defines the metric, among those the metric's own file
names. A record a file names for a condition, or for the period it reads, is
left out; `figures-in-two-currencies-without-a-price.md`, which most name, is
the first of those.

| Heading | Metrics | The accepted record each comes from |
| :--- | :--- | :--- |
| **Scores** (15) | 37 to 46, the nine signals and `piotroski_f_score` | `piotroski-signals-and-score.md` |
| | 47 to 51, the four ratios and `altman_z_score` | `altman-z-score.md` |
| **Valuation** (14) | 24 `discounted_cash_flow_value_per_share`, 25 `discounted_cash_flow_margin_of_safety` | `discounted-cash-flow-and-margin-of-safety.md` |
| | 27 `dividend_discount_value_per_share`, 28 `dividend_discount_margin_of_safety` | `dividend-discount-valuation-and-margin-of-safety.md` |
| | 29 `price_to_earnings_per_share`, 30 `price_to_common_book`, 31 `price_to_sales`, 32 `price_to_free_cash_flow` | `market-capitalisation-and-the-equity-multiples.md` |
| | 34 `enterprise_value_to_ebit`, 35 `enterprise_value_to_ebitda` | `enterprise-value-and-its-multiples.md` |
| | 54 to 57, the two buying points and the price against each | `graham-simple-criteria.md` |
| **Dividend safety** (13) | 10 to 14, the three payouts and the two coverages | None. The plain-words record, of metrics 1 to 14 and 23: "No accepted record defines any of the fifteen" |
| | 21 `retention_per_share`, 22 `sustainable_growth_on_common_equity` | `common-shareholder-forms.md`; for 21 also `returns-over-a-negative-capital-and-retention-at-a-loss.md` |
| | 23 `dividend_streak` | None defines it. Its file names `which-duration-precedes-a-duration.md` for the years it reads |
| | 26 `dividend_growth_rate` | `dividend-growth-rate.md` |
| | 33 `dividend_yield_per_share`, 36 `relative_dividend_yield_per_share` | `dividend-yield.md`, `relative-dividend-yield.md` |
| | 52 `dividend_per_share_increase_years`, 53 `earnings_per_share_increase_years` | `dividend-quality-heuristics.md` |
| **Trends** (15) | 1 to 9, the margins, interest coverage, debt and liquidity | None: among the fifteen |
| | 15 to 20, the returns and `asset_turnover` | `which-other-period-a-metric-reads.md`, all six; 17 to 20 also the returns record; 17 `common-shareholder-forms.md`; 19 and 20 `capital-employed-invested-capital-and-nopat.md` |

Fifteen, fourteen, thirteen and fifteen make the 57, each once.

- **"Scores"** are the two the method computes for one company. The list's own
  score and place stand in the page's head, since they are of a ranking and
  not of the company alone.
- **"Valuation"** takes every figure that sets a value on a share or holds a
  price against one, the dividend-based ones among them.
- **"Dividend safety" is every other dividend measure M5 names, side by side,
  and no verdict.** Drawing a narrower group, or one figure that says a
  dividend is safe, needs a method no accepted record gives. That is left as
  a question (11) and not chosen here.
- **"Trends"** holds what the other three do not, each drawn over the years.
  Every other figure, and every line of a statement, opens its own drawing in
  its account.

**Where the groups are written down.** Which name stands under which heading
is a table in one Python file of the company view's. A test holds it to the
catalogue: every metric the catalogue gives stands under exactly one heading,
and every concept under exactly one statement. Whether such a table is layout
or "analysis logic" is the owner's (question 7).

### A trend

**The engine decides everything that says something; the shell turns a count
of steps into a height.**

Analyze gains two functions, and `vfi-boundary` calls both when it builds what
view 2 is handed.

1. **The years of a history.** Handed one filer's periods, it hands back each
   duration the year test finds a year, earliest first, each with the instant
   it closes at. It is the test `year.rs` already holds, asked a third time,
   and the ranking's `Reading::latest` is the second. A duration that "shares
   a day with another of them" is no year to that test, and is none here.
2. **The places of a series.** Handed the written figures of one thing at
   those years, each a figure or an absence, and a count of steps, it hands
   back:
   - **the range:** its least and its greatest, each as a figure with its
     shorter form. **The range always holds zero:** the least is zero or the
     lowest figure, the greatest zero or the highest;
   - **for each figure, its place:** a whole number of steps from the zero
     line, above or below, rounded as a figure is, to the nearest with a tie
     away from zero. A figure that is not zero is at least one step from the
     line, as a shorter form never shows such a figure as zero;
   - **where the zero line stands,** in steps from the foot;
   - **for an absence, no place.** It keeps its reasons.

   It is pure and keeps nothing. It brings no constant of method: its rounding
   is the shorter form's own. A count of steps below one is refused, never
   clamped.

**What the shell does.** One column for each year, in the order handed, from
the zero line to the place handed: a `Rectangle` whose height is the plot's
height shared out by the steps. That is ADR-001's "Scaling a value to a pixel
is drawing". Beside each column stands the figure in its shorter form, and
under it the year's closing date as kept. The shell never holds a figure as a
number, never finds a least or a greatest, and never compares two years.

- **Which periods, in what order:** function 1. No view sorts dates.
- **The least and the greatest, and zero:** function 2. The range holds zero
  always, so a column twice as tall is a figure twice as large.
- **An absent year** has no column. Its place on the line of years is kept, a
  quiet mark stands on the zero line, and its reason is in the account.
  **Nothing is drawn through it,** because no line is drawn at all.
- **A year the history lacks** is no period, so function 1 names none and no
  place is kept for it. The dates under the columns show the gap.
- **A ratio is drawn; a count is not.** The four units that have a shorter
  form, `FractionOfOne`, `Multiple`, `CurrencyPerShare` and
  `DiscriminantScore`, and an amount of a statement, are placed and drawn.
  `Signals` and `Years` are whole numbers that count: they are shown as their
  numbers under the years, and get no column. *Inferred:* a column's height
  between two counts suggests a quantity where there is a tally. The owner may
  choose otherwise (question 13).
- **A series in more than one currency is not placed.** A filer's amounts may
  change currency between years, and two currencies share no scale. Function 2
  is handed, with each amount, the currency code of the fact it was read from,
  which the history carries, and where the years differ it hands back a reason
  and no place. The years' amounts are still shown as numbers. How a figure
  per share is shown to be in one currency across years is the implementing
  task's to show from the history, or to stop on.

**Why zero, and why columns.** [A] has: "Breaking the numerical axis is when
you make the axis start from a number other than zero. This can allow you to
“zoom” into the data to see trends more clearly, but it is not always
appropriate"; "In bar charts you perceive the bars being proportional to each
other – breaking the numerical axis distorts these relative proportions"; and
of a line, "it is acceptable to break a numerical y-axis on a line chart, when
necessary", with the advice to "ensure the break is from a rounded number –
for example, break to focus on 50% to 90% rather than 54.3% to 93.5%." A range
that holds zero needs no number but zero. A range that starts elsewhere needs
a rule that picks the rounded number, and no source read gives one: under
anchor 5 it would be a constant with no citation. So the range holds zero, and
the drawing that is read by proportion is the one drawn.

**The count of steps** is an argument of function 2. It is how fine the
drawing is, a length of the look, and the view hands the one its look names.
It is recorded with no result and moves no version. Whether its preset stands
under `shell/` or in analyze's settings layer is the decider's (question 4).

**Which of this is a function analyze would gain:** both. Function 1 is the
one the shell record's task 3 foresees. Function 2 is new here. The shell
record has "If that turns out to be more than a function beside the year test,
it is a record of its own", and this record is the one ADR-001 names for "who
turns a value into a position on a trend".

**Two readings, both the owner's.** That the line between the engine and the
shell is drawn rightly here is a reading of anchor 1, whose enforcement has
"Any numeric or analytic logic found in the shell is a review-blocking defect"
(question 3). That analyze may be handed stored figures back, to place them,
is a reading of anchor 2, as the shorter form was (question 4). Bars or a line
is a plain choice (question 13).

**What a trend may be drawn with.** A column is a `Rectangle`, of the
`QtQuick` import: "Rectangle items are used to fill areas with solid color or
gradients" [S6]. One is made for each year by a `Repeater`, where "for each
entry in the model, the delegate is instantiated in a context seeded with data
from the model" [S7]. **So a trend needs no module beyond the four the Python
import list allows,** and of the two the QML list allows it needs the first
alone: `QtQuick.Shapes` is not imported by any view of this record.

**The licence line of the shapes,** which
`sessions/2026-12-28-decider-7.md` leaves "inferred":

- **Qt's page for the module states none.** [S1] says what the module does and
  carries one licence sentence, of the documentation itself.
- **Qt's page for Qt Quick** [S2] lists "Shapes - provides types for rendering
  vector shapes in a Qt Quick scene" among its parts, and has: "Qt Quick is
  available under commercial licenses from The Qt Company. In addition, it is
  available under free software licenses. Since Qt 5.4, these free software
  licenses are GNU Lesser General Public License, version 3, or the GNU General
  Public License, version 2."
- **Qt's licensing page** [S3] lists fourteen "Modules available under GNU
  General Public License v3". Qt Quick Shapes is not among them.
- **The module's own source,** on Qt's code host at the tag `v6.12.1`, the
  version the shell's manifest pins [S4]. Each of the thirteen C++ sources and
  headers in `src/quickshapes` carries the line "SPDX-License-Identifier:
  LicenseRef-Qt-Commercial OR LGPL-3.0-only OR GPL-2.0-only OR GPL-3.0-only".
  Its two build files state "SPDX-License-Identifier: BSD-3-Clause". Its two
  folders, `designhelpers` and `shaders_ng`, were not opened.

So the line is read, in the source and not on the documentation's page.
Whether that is the line the decider's entry asks for is the decider's
(question 1). If a later record draws a line, it finds the shapes can break
one: "Shape's currently supported subset is: PathMove, PathLine, PathQuad,
PathCubic, PathArc, PathText and PathSvg" [S5].

### What earlier records left

| Left by | What | Here |
| :--- | :--- | :--- |
| The plain-words record | "the words for why a company is not in the tool at all, which the filer ledger holds" | **Not shown in this version, and not decided.** No line of M7 asks for a company the store does not hold. The words would stand beside each verdict in `vfi-fetch`, which analyze cannot name, so they need a record of their own: `filer-decision-ledger.md` has "presentation reading verdicts back at M7" as "an ADR of its own", and the shell record took that for a name alone. Question 15 |
| The same | "the words for a pass or a price request that stopped" | **The engine's.** Each is kept beside the case it describes, in `vfi-corpus`. `Unpassed`, `Unresumable`, `Unshortlisted` and `NoPrice` state a `Display` there today; `Ended` and `Halt` state none, and gain one. The task that brings view 5 or 6 rewords them for a reader and lists them at the top of its pull request, as a words task does. A word of progress stays the view's |
| The same | "a refusal of a request, which the engine's own `Display` says today" | **The engine's.** A view types no sentence on why a request was refused, and checks nothing that would spare one. A sentence for a reader is kept beside each case of `Refusal` in `crates/analyze/src/rank.rs` and given through the catalogue. Who writes them is the decider's (question 6) |
| The same | "whether an amount read from a filing explains itself as a figure does" | **In part.** An amount says what its line is, where it was read, by tag, filing and rule as the `Value` carries them, and how it was set. It has no high, low or "where it misleads": those are said of the figures worked out from it. The owner's, question 10 |
| The shorter-form record | How the full figure stays reachable: "How that looks is the record on the views'" | **In the figure's account,** view 3, "a quiet panel beside the figure" in ADR-001's words. Picking a figure shows it there as written, in a text that cannot be edited and can be copied: "If this property is set to true the text cannot be edited by user interaction", and "Clipboard support is provided by the cut(), copy(), and paste() functions" [S12]. The account says, in words, whether the form shown states another number. In a cell, a form that is not the whole figure carries the engine's mark, as that record has a reader see "the mark that each form is rounded, and each full figure one step away"; how quiet the mark is, is the look's. The view says once, from the catalogue, how many digits it shows |
| The same | "Whether a statement shows amounts in thousands or millions" | **Neither.** An amount is shown whole, as published, grouped by analyze, as that record's table already has it. The concept's unit is "at a scale of one, never a figure left implicitly in thousands", and that record's convention is "No scale named in words". A scaled amount would be a rounding and a division, the engine's by the owner's second answer there, and a record of its own. Question 14 |
| The same | "**A view that cuts a figure to fit its column.**", inferred "with no page opened" | **Read, and true.** See "A figure cut to fit" |
| The tags record, task 6 | "**The views** show the mark, the two amounts and the words." | **The list** shows a mark beside a figure that carries `stated_otherwise`, one for each shape, told apart by more than colour. **The account** gives the note's sentence. **The statement** shows, at `net_income`, the amount used and each amount kept beside it, both as published. Every word is analyze's, by the plain-words record's task 16 |

**A figure cut to fit.** Qt's `Text` can shorten what it shows: "Set this
property to elide parts of the text fit to the Text item's width. The text
will only elide if an explicit width has been set"; the default is
"Text.ElideNone"; and with `clip`, "if the text does not fit in the bounding
rectangle, it will be abruptly chopped" [S9]. A text made to shrink is no
escape: "If the text does not fit within the item bounds with the minimum font
size the text will be elided as per the elide property" [S9]. So rule 1
above. A cell too narrow for a number is a defect of the layout, and a name
may be elided where its whole text is in the account. Two things can be read
with no screen: `truncated`, which "Returns true if the text has been
truncated due to maximumLineCount or elide", and `contentWidth`, which without
wrapping "will exceed a set width" [S9].

**Not asked.** The shorter-form review has "The record on the views may ask
for another count for a kind of figure, and that is then a record of its own."
This record asks for none.

**Left by this record.** Where the store and the journal stand on a person's
machine, and how the shell learns the paths it hands every operation. No
record says. It belongs with the record on the key, which must settle where
the shell keeps anything.

### How a view may order, filter and count

- **Ordering by a column is a ranking.** Picking a column's heading asks the
  engine for a list ranked by that one metric: a `Request` whose `ranking`
  holds one criterion. The engine orders, on the full figures; the shell is
  handed a new list and keeps the old one until it lands. A metric
  `rank::table` does not let rank is refused in the engine's words. No
  function is added. The shell names no way to sort: Qt's own, the
  `QSortFilterProxyModel`, sorts "on the sortRole() (Qt::DisplayRole by
  default) of the items" [S10], which here is the characters shown.
- **Narrowing by a word typed is the shell's, over names alone.** It hides the
  rows whose name, ticker and CIK do not hold the characters typed. It reads
  no figure, moves no row and changes no place: a row left showing keeps the
  place the engine gave it. A condition on a figure is a `Condition` of the
  request, and the engine's.
- **A count a person sees is the engine's.** How many were scored is
  `made.scored`. The shell shows no count of its own making, so a narrowed list
  says nothing of how many rows are left.
- **A view may not:** reorder what it was handed; hide a row for what a figure
  is worth; show a count, a total, an average, a difference or a rank it made;
  or mark the best or the worst of anything.

Each of the first three is a reading of `ANCHORS.md`, and the owner's
(questions 5 and 6).

### The look

No claim is made here about taste. What a view may set is what ADR-001 lists
for Qt Quick under "What the look can and cannot be": "type (family, weight,
letter spacing, line height), colour, spacing, and motion with its duration
and easing". What it cannot: "What stays the system's: the window frame,
*inferred*." That record also has "Any control can be replaced", of a module
the QML import list does not allow, so here every control is made and none
replaced.

**One file.** Every number and colour of the look is a named, read-only
property of one QML file under `shell/vfi_shell/qml/`: each size of type, each
colour, each spacing, each width and height of a row or a column, the count of
steps of a trend and each length of a motion. `Main.qml` makes it once and
hands it to each view, as it hands the trial its rows today. No other QML file
holds a colour, a family, or a number but zero and one. All QML stays in that
one folder: the `shell_qml` gate refuses "an import by a quoted path", and a
type is "automatically made available to other QML files within the same local
directory" [S13].

**The gates do not read it.** No gate reads a number in a QML file. A test
under `shell/tests/` can: it reads each QML file as text and holds that none
but the look's file states a colour or a number other than zero and one.
`shell_tests` runs it.

**What the five words are taken to ask of a layout.** A proposal, for the
owner to correct (question 1).

| Word | What it is taken to ask |
| :--- | :--- |
| **Restraint** | One family of type and few sizes. A rule or a mark only where two things must be told apart. Nothing shown twice in one view. No picture, shadow or border that carries no meaning |
| **Asymmetry** | The main matter stands to one side and its account to the other, and the two are not equal in width. Headings begin at the left edge of what they head, and nothing is centred for its own sake |
| **Space** | Margins and the gaps between rows are wider than the text needs, from a short named scale. Where there is nothing to show, nothing is drawn |
| **Quiet colour** | One ground, one ink, one quieter ink, and one further colour for what is absent or noted. Colour is never the only sign of a meaning, and never depends on what a figure is worth |
| **Deliberate pace** | A change of view takes one named length of time, with one easing. Nothing moves unless the person acted or a job changed its state. A wait is said in words and not by a thing that spins |

**How the owner sees a view before it is built on.** As the trial list was
seen. The first task makes the look's file and one page of samples over
invented text: each size of type, a row, an absence, a noted figure, a column
of a trend and one change of view. Its pull request gives the commands, and
the owner opens it and corrects it. Each view is then built over invented
values first, and its pull request gives the same. ADR-001 has "the look, and
whether the words are plain: the owner".

### What becomes of what `shell/` holds

- **The trial list goes with view 1.** `sessions/2026-12-28-M7-15.md` has "it
  goes when the engine is reached". The task that builds the list removes
  `trial_rows.py`, `TrialList.qml` and their two test files, and its own tests
  take over what they held: the row count at the corpus's size, the last row
  reached, and words in every absent cell.
- **The window stays.** `window.py`, `__main__.py`, `Main.qml` and
  `test_window.py` become the frame that holds the views.
- **No invented company stays in the package.** A view's model takes the plain
  values the module hands, so a test hands it invented ones with no engine.
  Invented values stand under `shell/tests/` alone. Tests that load the module
  stay in files of their own, as the shell record has it.

**Which of ADR-001's tests each view's task makes.**

| ADR-001, under Enforcement | Made by |
| :--- | :--- |
| "A test walks every reason the engine can give, and holds that each cell shows words and never a zero or a blank" | View 1, the first to show an absence |
| "A test walks every metric's name and holds that the four parts and the source are there" | View 3 |
| "**"Selecting a company opens […]"** and the list's row count: a test with no screen, over invented rows" | The count, view 1. The five parts, view 2 |
| "A test starts a stand-in that runs until stopped" | The shell record's task 1. Views 1, 5 and 6 each add that the view shows its three states |

And of the shorter-form record, for views 1 and 2: "the text each cell shows
is, character for character, the form it was handed, and the rows stand in the
order handed."

## Alternatives

**A line and not columns, with a range fitted to the figures.** A small change
then fills the plot and is easy to see. Rejected: [A] allows a line's axis to
start elsewhere only "from a rounded number", which needs a rule nobody
sourced; a line must be broken at each absent year, which the shell would be
told by one more thing handed; and it needs `QtQuick.Shapes`. It is the answer
if the owner prefers it (question 13), and then a record of its own for the
rule.

**The shell scales a figure itself.** The least work: no function in analyze.
Rejected: finding the least and the greatest of a series compares figures, and
the shell holds a figure only as characters.

**Qt's `Canvas`.** It "allows drawing of straight and curved lines", but
"Rendering to the Canvas is done using a Context2D object, usually as a result
of the paint signal" [S8]: statements of JavaScript in a handler, which is
where arithmetic on a figure would be hardest to see.

**Sorting in the shell, by a place the engine hands for every column.** No
wait after a click. Rejected: it is "A view that re-sorts rows itself", which
the shorter-form record lists among what no gate sees; the list would carry a
place for every column; and analyze would gain a function where a ranking of
one criterion already answers.

**No ordering by a column at all.** Nothing to build or check. Not chosen: a
reader learning what a measure is will want to see who leads on it, and the
request already says it.

**Qt Quick Controls for fields, scroll bars and tips.** Less to make. Not
weighed: it is off the QML import list, and adding it "loosens a gate", which
is Constitutional and not asked for.

**Groups stated in the catalogue.** Each entry would name its heading, so the
shell would hold no table. Rejected for now: a heading is "the name of a
group", the view's by the plain-words record, and an entry's shape is that
record's. It is the answer if question 7 is answered no.

**One view to a window, or tabs.** Not weighed. How the six are reached from
one another is the frame's layout, corrected by the owner on the page of
samples.

## The tier, part by part

| Part | Tier, and whose |
| :--- | :--- |
| Which views there are, what each shows, the look and its one file, the rules a view keeps | **Routine:** "Naming, layout, library choice within a crate, implementation approach". The decider's |
| Each reading of `ANCHORS.md` (questions 3 to 8) and of `GOALS.md` (9 to 12) | **The owner's,** whatever the tier |
| The years of a history, a public function in `crates/analyze/` | **Structural:** "new interfaces". Foreseen by the shell record's task 3 |
| The places of a series, a public function in `crates/analyze/` | **Structural:** "new interfaces" |
| What the catalogue gains: a refusal's sentence; and, on a yes to question 10, a line's own words, a state's and a way's | **Structural,** the tier of the plain-words record, in part superseded by addition |
| A field of a contract, the storage schema, an edge | **None.** The hand-over already holds what view 2 shows; the line between engine and shell has no contract, by the owner's third answer to the shell record; and `vfi-boundary` may already depend on `vfi-analyze`, by the fourth |
| ADR-001's "a trend is drawn with Qt Quick's own shapes" | **Read as standing.** If the decider holds it superseded in part, that is the owner's, since ADR-001 is |
| The row of `docs/layout.md`, "The views, one QML file apiece." | **Routine.** A view has several files; the first implementing task rewords it |
| A change to an anchor's words, a weakened or removed gate, a wider import list or allowlist | **None.** Any would be Constitutional, and this record asks for none |

## The implementing tasks, in order

None is queued here. All QML is in one folder, so a view's files are told
apart by name, and the planner lists them.

1. **The frame, the look and the page of samples.**
   - **Owns:** `window.py`, `__main__.py`, `Main.qml`, the look's file, the
     shell's own shared items (a scroll track, a field, a thing to press),
     `test_window.py`, a stand-in Python file, QML file and test for each of
     the six views, `docs/layout.md` for its row, and `docs/adr/README.md`.
   - **Exclusive:** no. **Protected:** none.
   - **These are what all views share, and this task makes them first.** After
     it each view owns its own three kinds of file and no other.
2. **The places of a series, in analyze.**
   - **Owns:** `crates/analyze/src/arithmetic/`, `crates/analyze/src/lib.rs`
     and a test file under `crates/analyze/tests/`.
   - **Exclusive:** no. **Protected:** none. It moves no `expected` and no
     version; if one would move, it stops. It goes after M7-23, which owns
     the same folder for the shorter form.
3. **View 1, the list.** Owns its own files and the trial's four, to remove.
4. **View 3, a figure's account.** Owns its own files.
5. **View 4, what the list is made under.** Owns its own files.
6. **View 2, the company:** the head and the three tables; the statements; the
   trends. One task, or three with files of their own, as the planner sizes
   them.
7. **View 5, the update,** then **view 6, the shortlist.** Each owns its own
   files.

None of 3 to 7 is exclusive and none opens a protected path. Tasks 3, 4 and 5
can run beside one another, and so can the parts of 6.

**The order against other work.**

- **The shell record's tasks 1 to 5.** Its task 1 is M7-26, exclusive, and owns
  `shell/`: task 1 here goes after it. Task 3 here follows its task 2, tasks 4
  and 5 its task 4, task 6 its task 3, and task 7 its task 5. Its task 3 owns
  `crates/analyze/` for the years, so it and task 2 here are not in flight
  together, and task 2 goes first so that a company is handed over once.
- **The plain-words record's tasks 2 to 17.** A view need not wait for them:
  "a part not yet written crosses as that." A view's tests are written to pass
  with a part not yet written and with it written. Its task 15 owns `rank.rs`,
  where a refusal's sentence would stand (the decider's question 6). Its task
  17 removes the state, and no view changes.
- **The shorter-form record's tasks 2 and 3.** Task 2, which fractions are per
  hundred, changes what a cell is handed and no view. Task 3, the check over
  the shell, opens `scripts/gates.sh`; what this record would add to it is
  under Enforcement. It goes after task 1 here, so that it reads the frame,
  or before it: either order holds, and no view's task is in flight with it.
- **The ranking record's two tasks.** Its task 1 is merged (#606). Its task 2
  is M7-25. The shell record has "A view over a real store should follow
  both": task 3 here does.
- **The tags record's task 3,** M7-21, goes before task 3 here, so that a note
  is in the answer the list is built over.
- **The record on the key.** Only view 6 needs it. It should also say where the
  shell learns its paths, which views 1 and 2 need before they open a real
  store; until then a test hands them.

## For the owner

This decides what you see when you open the tool, and what the window is
allowed to do with the numbers it is given. The short of it: the window shows
and never works anything out. Everything it shows, down to the height of a bar,
is handed to it finished.

**What you would see.** One company is carried through. *The company, Example
Birch Ltd, and every number about it are invented.*

- **On opening: the list.** Companies in order, best first by the measures in
  use. A row reads: place 17, Example Birch Ltd, its ticker, a score of
  `0.622`, and one figure for each measure, `0.0841`, `0.433` and `1.52`. Below
  the ranked companies come the ones that could not be ranked, each with the
  reason in words, such as that its latest annual report is too old. You can
  type part of a name to find a company. You can pick a column's heading to
  rank by that measure alone; the tool takes a few seconds at most and the
  window stays usable.
- **Beside it: a figure's account.** Pick `0.0841` and a quiet panel says what
  the figure is called, what it measures, how to read a high and a low one,
  where it misleads and where the method comes from. It shows the full figure,
  all 34 digits, which you can copy, and says that `0.0841` is rounded.
- **What the list is made under.** The measures in use, which way each counts
  and how much, with the reason for each preset. You can change them and ask
  for the list again. The deeper settings, such as the rate used to value
  future cash, are shown with their reasons; changing one of those means
  working every company out again, so it is done where an update is started.
- **On picking Example Birch Ltd: its page,** in five parts.
  - *Statements.* Its yearly figures as filed, such as revenue of
    `41,250,000`, year by year. Only the lines the tool reads: 28 of them.
  - *Trends.* Small drawings, one bar for each year, for margins, returns,
    debt and liquidity.
  - *Scores.* The two health scores and the signals each is built from.
  - *Valuation.* What the methods say a share is worth, and the price held
    against it. Blank, with the reason, until prices have been fetched.
  - *Dividend safety.* How much of its profit it pays out, how well the
    dividend is covered, how long it has been paid and raised.
- **Later: the update and the shortlist,** so that you never need the
  terminal.

**What is yours to choose.** The look first, then how your rules are read,
then a few plain choices.

**The look.**

1. **Are the five words of your goal read rightly?** The table under "The look"
   says what each is taken to ask. *Recommendation: accept it as a start and
   correct it on a page of samples.*
   - *Yes:* the first piece of work makes that page for you to open.
   - *No, or in part:* say which line. It costs nothing to change now.
2. **Do you want to see each screen over made-up companies before it is joined
   to your data?** *Recommendation: yes.*
   - *Yes:* each screen waits for you to look once. A screen you dislike is
     changed before anything is built on it.
   - *No:* faster, and a change later costs more.

**How your rules are read.**

3. **Your first rule says the window "holds no analysis logic". For a trend,
   is it right that the engine decides which years are shown, the scale, and
   how tall each bar is, and the window only draws a bar that tall?**
   *Recommendation: yes.*
   - *Yes:* the engine gains two small parts. The window cannot make a trend
     look steeper or flatter than it is.
   - *No:* the window would work out the scale itself, from numbers it is
     today not allowed to hold.
4. **May the engine be handed stored figures back to place them on a scale, as
   you allowed for shortening and ranking them?** Your second rule says a
   later stage never calls an earlier one. *Recommendation: yes.*
   - *Yes:* trends can be built this way.
   - *No:* the heights would have to be stored with every figure, which means
     a run of hours and your signature.
5. **May the window hide rows as you type a company's name, and must a count
   of rows come from the engine?** Your first rule has the window hold no
   analysis, and your sixth says "Every number the user sees comes from the
   analyze stage." *Recommendation: the window may narrow by name alone, and
   shows no count of its own.*
   - *Yes:* finding a company is instant. A row keeps the place the engine
     gave it. The window never says how many rows are left.
   - *No:* each letter typed is asked of the engine, with a wait; or there is
     no finding by name.
6. **Is putting the list in order by a column "analysis"?** Your rules say
   "Ranking and screening are queries and combinations over that table".
   *Recommendation: yes, it is the engine's.* Picking a column asks the engine
   for a new list.
   - *Yes:* a few seconds at most each time. The order is always made on the
     full figures.
   - *No:* the window reorders at once, by the rounded figures it shows, and
     nothing checks it.
   - *No sorting at all* costs nothing and is the least useful.
7. **Is deciding which figure stands under which heading layout, which the
   window may do?** *Recommendation: yes.* A check holds that every figure
   stands under exactly one heading.
   - *Yes:* headings can be moved without touching the engine.
   - *No:* each figure's heading is kept in the engine, beside its words.
8. **Should the measures and weights you choose be remembered when you close
   the tool?** Your rules say "The engine holds no per-user state" and "Local
   persistence, written only by the engine". *Recommendation: not in this
   version.* The tool opens on the preset each time.
   - *Not kept:* nothing to build, and you set your choice again each time.
   - *Kept by the window:* convenient. The window would write a small file of
     its own, which needs "written only by the engine" read as being about
     data and not about preferences.

**How your goals are read.**

9. **Is "statements" met by the 28 lines the tool reads?** *Recommendation:
   yes, with the page saying so.* Your fourth goal has the tool normalize only
   what a measure uses.
   - *Yes:* nothing more is gathered.
   - *No:* whole statements mean reading far more from every filing. That
     changes an earlier goal, and is a decision of its own.
10. **Your goal says "Every figure can explain itself in plain words". Is a
    line of a statement such a figure?** *Recommendation: yes, in its own
    way:* what the line is, in one plain sentence, and where the amount was
    read. Not "high" and "low", which belong to the measures.
    - *Yes:* 28 more sentences to write, and a few for a line that is missing.
    - *No:* a line shows its name and its amount.
11. **Is "dividend safety" the thirteen dividend measures side by side, with
    no single verdict?** *Recommendation: yes.*
    - *Yes:* you read them together and judge.
    - *No:* one figure that says "safe" needs a method with a source, and a
      decision of its own.
12. **Is this milestone finished before the update and the prices can be run
    from the window?** *Recommendation: no.* You asked for both in the first
    version.
    - *No:* the valuation part stays mostly blank until the last piece.
    - *Yes:* the milestone closes sooner, and you go on using the terminal.

**Plain choices.**

13. **Bars from a zero line, or a line that follows the figures?**
    *Recommendation: bars from zero.* A bar twice as tall is a figure twice as
    large. A count, such as how many of nine signals a company passes, is
    shown as its numbers and not drawn.
    - *Bars:* honest, and a figure that hardly moves looks flat.
    - *A line:* small changes are easier to see and easier to overrate. It
      needs a rule for where the scale starts, which nobody has a source for.
14. **`41,250,000` or `41.25 million`?** *Recommendation: the whole amount.*
    It is what the filing says, and the window may not divide.
    - *Whole:* wide columns.
    - *Shortened:* the engine must do it, by a rule to be decided separately.
15. **Do you want a screen of the companies the tool looked at and left out,
    with why?** *Recommendation: not in this version.*
    - *Not now:* a company that is missing is simply not in the list.
    - *Yes:* a seventh screen, and a decision on where its words are kept.

### For the decider

1. **Is the line in the shapes' source the licence line
   `sessions/2026-12-28-decider-7.md` asks for?** Recommended: yes. It is
   Qt's own, at the pinned version. No view here imports the module, so
   nothing rests on it yet.
2. **Does ADR-001's "a trend is drawn with Qt Quick's own shapes" stand, read
   as a `Rectangle`?** Recommended: yes. If not, it is superseded in part and
   the owner's.
3. **Is the placing of a series decided here, or in a record of its own?**
   Recommended: here. ADR-001 gives this record "who turns a value into a
   position on a trend".
4. **Where does the count of steps stand?** Recommended: in the look's file.
   It is a length on a screen, and analyze knows no screen. The other way is a
   preset in the settings layer that is no field of `Settings`, as the count
   of digits is.
5. **May `vfi-boundary` state how long a list is?** Recommended: yes, for the
   length of a list the engine made. A count by reason, if a view wants one,
   is analyze's.
6. **Who writes a refusal's sentence?** Recommended: the plain-words record's
   task 15, which owns `rank.rs`.
7. **May a view be tested over invented values handed straight to its model?**
   Recommended: yes, with one test apiece that loads the module.
8. **For the planner:** the trial's cells elide, and its QML states sizes and
   colours of its own. Both go with it.

## Consequences

**Easier:**

- Each view has a list of what it shows and one operation to ask.
- A trend cannot be drawn wrongly by the shell: it is handed a height.
- The look is changed in one file, and the owner sees it before it spreads.
- Two views can be worked at once after the frame.

**Harder:**

- Every control is made by hand from `QtQuick`'s items.
- Ranking by a column waits a few seconds at most.
- A statement is wide, and is not the whole statement.
- Analyze gains two public functions that derive no metric.
- A figure that hardly moves draws flat.

**Expensive to reverse:** the frame, once views stand in it, and the rule that
a range holds zero, once a reader has learned to read the bars.

## Enforcement

It applies anchors 1, 2, 5 and 6 and the invariants quoted, and edits none.

**What the shell's four gates read,** by `scripts/gates.sh` as main holds it.

| Gate | Reads | Of a view |
| :--- | :--- | :--- |
| `shell_packages` | The manifest and the lock, against one list | No numeric library and no chart library can be installed |
| `shell_imports` | The imports of each Python file, against one list | A model cannot reach a database, the network or the engine but through the one module |
| `shell_qml` | Each QML file, for `function`, `=>`, an import off its list, an import by a quoted path, and a JavaScript file | No Qt Quick Controls. No script file |
| `shell_tests` | Runs each `test_*.py` under `shell/tests/` with no screen | Whatever a view's tests hold |

**What a test under `shell/tests/` can hold with no screen.** That Qt lays a
view out under `offscreen` as it does on a screen is *inferred*; the trial's
tests find an item and read its rows that way today.

- Every cell's text is the characters handed, and the rows, years and lines
  stand in the order handed.
- No text that shows a number is `truncated`, and its `contentWidth` is
  within its cell, over rows that hold the longest form the engine can hand.
- Every text handed by the engine is shown as plain text.
- A typed word hides rows and moves none.
- Each column's height is the steps handed, and an absent year has none.
- Every name the catalogue gives stands under exactly one heading.
- No QML file but the look's states a colour or a number other than zero and
  one.
- Each view shows its three states over a stand-in.

**What the task that opens the gate runner for the shell could add.** Named
here, and not queued. Beside the shorter-form record's list, and the three
things of `sessions/2026-12-28-decider-7.md`:

- in Python, the names by which rows are ordered: `sorted`, `sort` and
  `QSortFilterProxyModel`;
- in QML, `elide`, `clip` and a wrap outside a list of files that show names
  alone; a validator; and any `textFormat` but plain;
- a colour or a number in a QML file other than the look's, which would move
  the test above into the gate.

Each refuses more and lets in nothing. It is on a protected path, so the task
is exclusive and the owner labels it.

**What no gate sees.**

- **Smoothness,** which ADR-001 leaves to "the owner, by scrolling". The
  company page has not been scrolled by anyone.
- **Whether a layout is quiet,** or meets any of the five words. The owner.
- **Arithmetic in a QML expression.** A layout needs some, as the trial's
  track does, and nothing tells a width worked out from a width from a figure
  worked out from a figure. `scripts/gates.sh` says of such arithmetic that
  nothing "reads for it, and ANCHORS.md leaves it to the reviewer".
- **A view that cuts or re-orders what it was handed.** A test sees only the
  views and the rows it is given.
- **A colour that depends on what a figure is worth,** set by a comparison of
  characters. Review.
- **A word of a figure typed into a view.** The plain-words record has the
  same gap.
- **That a table of groups puts a figure under a fair heading.** The test
  holds that each stands under one, not which.
- **That the owner saw a view before it was built on.**

## Sources

Opened on 2026-12-28, each as the page's own text, and each quotation found in
it.

- [S1] <https://doc.qt.io/qt-6/qtquick-shapes-qmlmodule.html>
- [S2] <https://doc.qt.io/qt-6/qtquick-index.html>
- [S3] <https://doc.qt.io/qt-6/licensing.html>
- [S4] <https://code.qt.io/cgit/qt/qtdeclarative.git/tree/src/quickshapes?h=v6.12.1>,
  and each of the fifteen files it lists, at that tag, under
  `https://code.qt.io/cgit/qt/qtdeclarative.git/plain/src/quickshapes/`
- [S5] <https://doc.qt.io/qt-6/qml-qtquick-shapes-shape.html>
- [S6] <https://doc.qt.io/qt-6/qml-qtquick-rectangle.html>
- [S7] <https://doc.qt.io/qt-6/qml-qtquick-repeater.html>
- [S8] <https://doc.qt.io/qt-6/qml-qtquick-canvas.html>
- [S9] <https://doc.qt.io/qt-6/qml-qtquick-text.html>
- [S10] <https://doc.qt.io/qt-6/qsortfilterproxymodel.html>
- [S11] <https://doc.qt.io/qt-6/qml-qtquick-textinput.html>
- [S12] <https://doc.qt.io/qt-6/qml-qtquick-textedit.html>
- [S13] <https://doc.qt.io/qt-6/qtqml-documents-definetypes.html>
- [A] Government Analysis Function, *Data visualisation: charts*,
  <https://analysisfunction.civilservice.gov.uk/policy-store/data-visualisation-charts/>

**Opened, and nothing taken from them:**
<https://doc.qt.io/qt-6/qml-qtquick-shapes-shapepath.html>,
<https://doc.qt.io/qt-6/qml-qtquick-tableview.html>,
<https://doc.qt.io/qt-6/qml-qtquick-mousearea.html> and
<https://doc.qt.io/qt-6/qtqml-syntax-directoryimports.html>.

**No page could not be opened.**

**Not opened, and nothing stated from them:**

- Any page of PySide6's own.
- The pages ADR-001 cites. What it says of type, colour, spacing and motion is
  rested on as that record holds it.
- Any page of Qt Quick Controls.
- The two folders of the shapes' source, and Qt's bill of materials.
- Any source on how many years a trend should show, on how a statement is laid
  out for a reader, or on the tea aesthetic the goal names.

**Not checked, and needed by an implementing task:**

- That Qt reports `truncated` and `contentWidth` under `offscreen`.
- That text in a read-only `TextEdit` can be copied on the owner's system.
- How long a page of several hundred `Rectangle` items takes to draw.
- That a list ranked by one criterion lands as fast as the ranking record
  measured for the default.
- Whether the engine's sentences for a refusal, a stop and a failure are plain
  today. Which cases state a `Display` was read; no sentence was weighed.

**Inferred, not read or run:** that a column between two counts misleads; that
the window's frame is all that stays the system's, which is ADR-001's own
inference; and that a company's name as EDGAR lists it could be taken for
rich text.

## Decision review

By the decider, not the proposer.

- **Authority:** the owner's for the look (questions 1 and 2), for each
  reading of `ANCHORS.md` (3 to 8) and of `GOALS.md` (9 to 12) and for the
  plain choices (13 to 15); the decider's for the rest, which is Routine and
  Structural. The owner answered the fifteen questions in the session on
  2026-12-28, "accept all", to the decider's recommendation on each, which
  was the record's. This review is merged by the owner, and that merge is
  the signature on the readings.
- **The owner's answers:**
  1. **The five words are read rightly, as a start.** The first task makes a
     page of samples, and the owner corrects the reading on it.
  2. **Yes.** Each view is seen over invented companies before it is joined
     to the owner's data.
  3. **Yes.** For a trend the engine decides which years are shown, the
     scale and how many steps each column stands from the zero line, and the
     shell draws a column that tall. Anchor 1 is read so. With it, put to the
     owner by the decider under this question: the count of steps is an
     instruction about showing, as the count of digits is, and no premise of
     a stored result. Anchor 5 is read so.
  4. **Yes.** The part above the stages may hand stored figures back to
     analyze to be placed, as it does to shorten and to rank them. Anchor 2
     is read so.
  5. **The shell may narrow the rows by a typed name, and shows no count of
     its own.** A row keeps the place the engine gave it.
  6. **Ordering by a column is the engine's.** Picking a column asks for a
     ranking of one criterion.
  7. **Yes.** Which figure stands under which heading is layout, and a test
     holds that each stands under exactly one.
  8. **Not in this version.** The tool opens on the preset each time. It is
     asked again with the record on the key.
  9. **Yes.** "Statements" is the 28 concepts the tool reads, and the page
     says so.
  10. **Yes, in its own way.** A statement's line says what it is and where
      its amount was read, and has no "high" or "low".
  11. **Yes.** Dividend safety is the thirteen measures side by side, with
      no single verdict.
  12. **No.** M7 is not finished before the update and the prices are run
      from the window.
  13. **Columns from a zero line.**
  14. **The whole amount.**
  15. **Not in this version.**
- **The decider's answers:**
  1. **Yes.** The line in Qt's source at the pinned version is the licence
     line asked for. No view imports the module, so nothing rests on it. A
     task that would import it first opens the two folders nobody has
     opened, and stops if either is licensed otherwise.
  2. **It stands, read as a `Rectangle`.** A `Rectangle` is one of Qt
     Quick's own items, and ADR-001's sentence names no module. The owner's
     merge of this review covers the reading, since ADR-001 is the owner's.
  3. **Here.** ADR-001 gives this record "who turns a value into a position
     on a trend".
  4. **In the look's file,** stated once with its reason. It is a length on
     a screen, and analyze is handed it and knows no screen. The function
     refuses a count below one and never clamps it.
  5. **Yes, for the length of a list analyze made, and for nothing else.**
     A count by reason, or of anything a view narrowed, is analyze's or is
     not shown.
  6. **The plain-words record's task 15,** which owns `rank.rs`.
  7. **Yes,** with one test apiece that loads the module, so that a view is
     also read as it is shipped.
  8. **For the planner:** the trial's cells elide, and its QML states sizes
     and colours of its own. Both go with the trial, in task 3.
- **Checked:**
  - **The Decision, the tasks and both lists of questions** were read
    whole, and Consequences and Enforcement before this review was written.
  - **Seventy passages it quotes from the repository** were looked for in
    the files it names and found, ADR-001's sentence on a trend among them.
  - **The table of headings** adds up to the 57 entries the catalogue
    holds: 15, 15, 14 and 13.
  - **What it says of the shell's gates** agrees with what #608 added, read
    then.
  - **Not checked:** no page of Qt's was opened by the decider. Context,
    Alternatives and Sources were not read line by line. The table of
    headings was not checked entry by entry, and nothing checks that a
    figure stands under a fair heading. No view was laid out or run.
- **Verdict and why:** Accepted.
  - **Why the engine places a trend.** A scale is where a drawing can
    mislead: where it starts decides how steep a change looks. Handed a
    whole number of steps, the shell has nothing left to decide, and a test
    can hold that a column's height is the steps handed. A shell that found
    a least and a greatest would hold figures as numbers, which anchor 1
    forbids and no gate could then tell from layout.
  - **Why the range holds zero.** A column twice as tall is then a figure
    twice as large, with no rule to invent for where a scale begins. The
    price is that a figure that hardly moves draws flat, and the owner was
    told so.
  - **Why ordering is the engine's.** The shell holds shorter forms, and an
    order made on them could differ from one made on the figures. Asking a
    ranking of one criterion costs seconds and is always made on the whole
    figure.
  - **Why six views and one file for the look.** Each view asks one
    operation and shows what it is handed, so each can be built and seen
    alone, and a change to the look is made once.
  - **Conditions.**
    1. **Task 1's page of samples is opened by the owner** before a view is
       built on the look, and each view is seen by the owner over invented
       companies before it is joined to a store. The task's pull request
       gives the command.
    2. **Task 2 moves no `expected`, no baseline and no version.** Its
       tests pin that the range holds zero, that a figure that is not zero
       stands at least one step from the line, that an absence has no place,
       that a series in more than one currency is not placed, and that a
       count below one is refused.
    3. **View 1 is joined to a real store only after** M7-25 and the task
       that makes reading a written figure cost little, named in
       `sessions/2026-12-28-decider-9.md`.
    4. **A view's pull request names** every expression in its QML that
       works a length out, so that review can tell layout from arithmetic on
       a figure, which no gate reads for.
  - **Told to the owner, and accepted:** ranking by a column waits a few
    seconds; a statement is 28 lines and not the whole statement; the
    valuation part stays mostly blank until prices are fetched from the
    window; the measures and weights chosen are not remembered on close.
- **What would have changed it:**
  - The owner reading anchor 2 against a call back into analyze. Then the
    places would be stored with every figure, under a method version and a
    run.
  - The owner wanting a line in place of columns. Then a rule for where a
    scale starts is needed, with a source, in a record of its own.
  - A source that says how many steps a reader needs to tell two columns
    apart. Then the count would be a cited constant or a preset in the
    settings layer, and not a length in the look's file.
  - The trial list not being smooth. Then ADR-001 would have been reopened
    before any view was decided.
