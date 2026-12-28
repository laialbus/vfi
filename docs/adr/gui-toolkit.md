# ADR-001: the shell is built on PySide6, the official Python bindings of Qt, with its views in Qt Quick and only the `PySide6_Essentials` package installed

- **Status:** Accepted
- **Authority:** Structural, and approved by a person whatever the tier (see
  "Tier")
- **Proposed:** 2026-12-28, by `M7-01`
- **Decided:** 2026-12-28, by the owner (human), in the interactive session;
  merging the pull request that carries the review is the signature
- **Touches:** the open item of `ANCHORS.md` under "Fixed technical
  decisions". No anchor's words, contract, schema, gate, layout row or
  dependency moves here, and no accepted record is superseded. Nothing is
  implemented.

This is the record `ANCHORS.md` calls ADR-001: "The Python GUI toolkit is not
yet fixed. It is decided in ADR-001, which the agent proposes and a human
approves. Until then, treat it as open." Records are named and not numbered,
and `docs/adr/README.md` gives this one its name. The decider reviews it and
does not accept it alone.

## Context

M7 is the active milestone because the pass that
`sessions/2026-12-27-decider-1.md` reports has run. `AGENTS.md` lets no code of
the shell be written before this record is approved.

**Fixed, and not reopened.** From `ANCHORS.md`: "Engine in Rust, shell in
Python"; "Local desktop application. No web, no separate server to run";
"Local persistence, written only by the engine"; anchor 1, by which the shell
"holds no analysis logic and never touches raw filings"; "Secrets live in the
shell, never the engine". From `docs/layout.md`: "All Python lives under
`shell/`", and nothing there "reads a filing, computes a metric, or reaches
storage directly". From `.claude/rules/python.md`: "Long work belongs in the
engine, handed back through a handle the shell polls. The interface must never
block waiting on it."

**Two readings this record takes and does not settle.** Each is a question
below.

- *"Shell in Python" allows views described in QML.* Qt Quick's views are
  written in QML, "a declarative language that allows user interfaces to be
  described in terms of their visual components" [Q13], which also runs
  JavaScript expressions [Q14]. The reading: the shell is a Python program,
  and QML describes what it shows and decides nothing (question 2).
- *"No web" excludes a toolkit that draws through an embedded web view.*
  (Question 3.)

**The sizes,** the decider's counts from that entry: 7,940 filers on the list
of EDGAR, 5,028 held in the store, 3,158 scored by the default ranking and
1,870 listed apart.

**The long operations M7 knows of.** A pass: the entry's last call took 7 h 32
min 56 s. A ranking: 33 s over a real store
(`sessions/2026-12-24-decider-2.md`). The handle that exists is `Running` in
`crates/jobs/src/lib.rs`: `steps`, `is_finished` and `stop` never wait, and
`wait` takes the result and is the one call that blocks.

### What was read, and what was run

Each statement about a toolkit carries a tag, and "Sources" gives the address
and the day. A statement marked *inferred* is the worker's reasoning from what
was read. *Unread* means that no source was opened for it.

**No candidate was run as it would be used.** PySide6, wxPython and pywebview
could not be installed: inside the sandbox `pip` failed to confirm the package
index's certificate, `uv` stopped with an error, and neither was worked around.
One small thing was run: the old Tk 8.5.9 that came with the machine's system
Python 3.9, on macOS 27.3 and an Apple M5. A `ttk` table of eight columns took
invented rows in 14 ms for 3,158, 22 ms for 5,028 and 35 ms for 7,940, once
each, in a window never shown. That says filling such a table is cheap. It says
nothing of scrolling, of the look, or of the current Tk. The machine's
Homebrew Python 3.12 had no Tk at all.

**So nobody has yet seen any of these scroll 5,028 rows.** The recommendation
rests on what the makers document. Task 2 below shows it to the owner before
anything else is built on it.

### Why these toolkits

Four, of three kinds, and one of them in its two forms:

- **Draws its own interface:** PySide6, as Qt Quick and as Qt Widgets.
- **Mostly the system's own controls:** wxPython; and Tkinter, whose themed
  controls "adapt their appearance to the platform's native theme" [T2], and
  which Python itself documents.
- **An embedded web view:** pywebview, because it is the kind that meets a
  fixed rule only under a reading.

**Set aside without weighing,** by name and package summary only [P4]: Kivy
("desktop, mobile and embedded platforms"), Toga ("A Python native, OS native
GUI toolkit") and Dear PyGui ("A simple Python GUI Toolkit"). Each is of a kind
already weighed. None was judged unfit. Others exist and were not looked at.

### Against M7's "Done when"

**R** read in a source; **I** inferred; **U** unread. Nothing in the table was
run.

| M7 line, quoted | PySide6, Qt Quick | PySide6, Qt Widgets | Tkinter | wxPython | pywebview |
| :--- | :--- | :--- | :--- | :--- | :--- |
| "The landing view is a ranked list over the full corpus, and scrolling stays smooth at that size." | **R** loads only the rows in view and reuses them; "models of any size without affecting performance" [Q2]. **I** smooth if each cell's text is ready beforehand | **R** a view over a model that holds the data elsewhere [Q3], scrolled by the pixel [Q4]. **I** smooth enough | **R** every row is an item inserted into the table [T3]. **U** what makes it scroll smoothly | **R** a virtual list asks for a row only when needed, "millions of items" [W2]. **I** smooth enough | **R** a browser can skip drawing rows out of view [V5]. **I** smooth, if the page is written for it |
| "Selecting a company opens statements, trends, scores, valuation, and dividend safety." | **R** tables [Q2]; lines and curves [Q6]. **I** enough for a trend with no second library | **R** tables [Q3]; lines drawn in Python [Q7]. **I** the same | **R** tables [T3]; lines on a canvas [T4]. **I** plain charts, or a second library | **R** tables [W2]; a simple plotting module comes with it [W5] | **R** pages, and SVG for lines [V6]. **I** tables are the shell's own HTML |
| "No long operation ever blocks the interface." | **R** a timer in the interface's event loop [Q5]. **I** the shell polls the handle on it | as Qt Quick | **R** `after`, a timer; handlers "must respond quickly" [T1] | **R** `wx.Timer`, main thread only [W4] | **R** calls from the page run in threads of their own [V4] |
| "Absent data is shown as absence, with the reason." | **I** a cell is any small layout, so a reason can stand in it in its own style | **I** a cell painted by the shell's code [Q8] | **R** current Tk can tag single cells [T5], with colour and font [T3]. **I** text only | **R** a custom cell renderer [W3] | **I** any HTML |
| "Every figure can explain itself in plain words […]" | **R** text with set line height, and pop-up tips [Q9]. **I** a quiet panel beside the figure | **I** labels and panels | **I** labels and panels | **I** labels and panels | **I** any HTML |
| "The shell contains no analysis logic." | **I** checkable in Python; QML's JavaScript is a second place to check | **I** checkable in Python alone, the simplest | **I** as Qt Widgets | **I** as Qt Widgets | **I** hardest: a whole JavaScript program beside the Python |
| "The look follows the Chadō aesthetic: restraint, asymmetry, space, quiet color, deliberate pace." | **R** controls replaceable [Q10], own fonts [Q9], motion with set duration and easing [Q11] | **R** style sheets [Q12] and painted cells [Q8]; animated properties [Q15]. **I** more work for the same freedom | **R** themes and styles [T2]. **I** the least control over motion and spacing | **R** "a 100% native look and feel" [W1], so the look is the system's unless the shell draws its own | **R** everything CSS describes [V6], own fonts [V7] |

### How each shows the list, and what makes it smooth

A row is a rank, a name and several figures, any of which may be an absence
with its reason.

- **Qt Quick.** `TableView`: "The rows and columns that move out are reused for
  building the rows and columns that move into the viewport. As such, the
  TableView support models of any size without affecting performance" [Q2]. What
  can break it is slow work between frames: Qt gives "approximately 16
  milliseconds between each frame" at 60 frames a second, and says to "never
  spend more than a couple of milliseconds per frame within blocking functions"
  [Q1]. *Inferred:* the rows come from a model in Python, so each new cell
  calls Python on the interface's thread. The text must therefore be in memory
  before the scroll, and never fetched from the engine per cell.
- **Qt Widgets.** `QTableView` over the same kind of model, which "does not
  store any data itself" [Q3]. The same caution holds, and a cell painted in
  Python costs more Python per cell. *Inferred.*
- **Tkinter.** `ttk::treeview`: "Each item is identified by a unique name"
  [T3], so all 5,028 rows are put in at once. Filling was quick in the run
  above. Whether it draws only the rows in view is *unread*.
- **wxPython.** `wx.ListCtrl` in virtual mode: the data "is requested by the
  control itself only when needed" [W2]. It styles a whole row and not one
  cell, as read. `DataViewCtrl` takes custom renderers [W3].
- **pywebview.** The page holds the list, and `content-visibility` lets the
  browser "skip an element's rendering work (including layout and painting)
  until it is needed" [V5]. Which browser that is depends on the system.

### How each stays live

All five run an event loop, and all stall if a handler is slow. The pattern is
the same: a timer reads `steps` and `is_finished`, redraws a line of progress,
and calls `wait` only once `is_finished` is true, when it returns at once.
Nothing here separates the toolkits. What matters more is how the shell reaches
the engine: Python lets one thread at a time run Python code, under a lock
[Y1]. *Inferred:* an engine call that holds that lock for 33 s freezes any of
the five.

### What the look can and cannot be

What can be set, and no claim about taste.

- **Qt Quick:** type (family, weight, letter spacing, line height), colour,
  spacing, and motion with its duration and easing [Q9] [Q11]. Any control can
  be replaced: "the default QML implementation of each item can be replaced
  with a custom one" [Q10]. The plain Basic style is the starting point [Q16].
  What stays the system's: the window frame, *inferred*.
- **Qt Widgets:** colour, borders and spacing by style sheet [Q12]. The module
  is for "classic desktop-style user interfaces" [Q17].
- **Tkinter:** colours, fonts and themes [T2]. Python's own page calls it
  "famous for having an outdated look and feel", since "vastly improved" [T6].
  No facility for motion was read.
- **wxPython:** the system's look, by design [W1]. Private fonts [W6] and own
  drawing are possible. No facility for motion was read.
- **pywebview:** as free as Qt Quick, or freer [V6].

### What M7 does not name

| | PySide6 | Tkinter | wxPython | pywebview |
| :--- | :--- | :--- | :--- | :--- |
| **Licence** | LGPL 3, or GPL [P1]; some modules GPL only, Qt Graphs among them [L1] | Tcl/Tk: free to "use, copy, modify, distribute" with its notices kept [L3] | LGPL with an exception: binaries "on the user's own terms" [L4] | BSD 3-Clause [L5] |
| **Systems, from the packages** | macOS 14 or later, Linux, Windows [P1] | macOS, Unix, Windows [T1] | macOS, Windows, and Linux of recent make on x86-64 [P2] | macOS, Windows, Linux, each with its own browser engine [V1] |
| **Python** | 3.10 to 3.15 [P1] | part of Python, "optional" [T1] | 3.11 or later [P2] | 3.8 or later [P3] |
| **Who maintains it, how lately** | the Qt for Python Team; 6.12.1 of 2026-12-01 [P1] | Python, over Tcl/Tk 9.1.0 and 9.0.5 [T7]; dates unread | its author and other maintainers; 4.4.0 of 2026-12-15 [P2] | one listed maintainer; 6.2.1 of 2026-04-15 [P3] |
| **Download, macOS** | about 116 MB for Essentials, 90 MB more for Addons [P5] | none, where Python carries it | about 20 MB [P2] | under 1 MB, and the system's engine [P3] |
| **Started by a person** | its own tool makes an `.app` on macOS and an executable elsewhere [D1] | PyInstaller [D2], *inferred* | PyInstaller [D2], *inferred* | py2app or PyInstaller [V3] |
| **Driven with no screen** | "run the test executable with `-platform offscreen`" [Q18]; the test module is in Essentials [P5] | unread | input can be simulated [W7]; without a screen, unread | unread |

**The licence and a public repository.** The repository holds no licence file.
Publishing the shell's source ships no Qt with it, so a public repository alone
asks nothing: *inferred*. Handing someone a built application does. The LGPL
then asks for a "prominent notice", a copy of the licence, and that the user
can swap in a changed library [L2]. Qt's own page adds that the library's
source, or an offer of it, goes along [L6]. A GPL-only module asks more: the
application must "be licensed under GPL, as well" [L6]. That is why Qt Graphs is
left out. The Essentials package does not list it; Addons does [P5].

**A Mac and an unsigned application.** macOS warns about an application that is
not signed and notarized by its developer [D3]. This holds for all four.

**Which systems.** `GOALS.md` and `ANCHORS.md` name none. The choice does not
turn on it, since all four run on all three. What is built and tested does
(question 4).

## Decision

The shell is built on PySide6. Its views are Qt Quick views in QML, over
models and a timer in Python. It installs `PySide6_Essentials`, pinned to one
version, and not `PySide6` whole. So Qt Graphs and every other GPL-only module
stay out, and a trend is drawn with Qt Quick's own shapes. QML holds layout, look
and motion: no `.js` file and no function that works on a figure. The engine
hands over figures, their order, and the reasons for absences. If the owner
answers no to question 2, the same package is used with Qt Widgets, in Python
alone, and the rest of this record stands.

**Why.** Three lines of M7 separate the toolkits: the list, the look and "no
analysis logic". Qt Quick is the only one weighed that documents all it needs
for the list and the look and does not lean on a reading of "No web". It also
documents how to test with no screen. The price is a second language and a
large download.

### Tier

- **Choosing the toolkit** would be Routine by `TEMPLATE.md`, "library choice
  within a crate". But `AGENTS.md` names it among what "require an ADR", every
  view will depend on it, and it is costly to undo: Structural.
- **Who approves** is fixed by `ANCHORS.md`, "a human approves", and outranks
  the tier. The decider reviews and leaves acceptance to the owner.
- **The two readings of `ANCHORS.md`** are the owner's alone. No word of that
  file is changed: "Until then, treat it as open" ends by itself on approval.
- **A gate over the shell** is a later task's, on protected paths.

### What this leaves to later records

| Decision, in order | What PySide6 requires of it | What it would be |
| :--- | :--- | :--- |
| **How the shell reaches the engine:** a Python module built from the engine, a process the shell starts, or another way | progress readable from a timer without waiting; the list handed over whole and ready to show; no call that holds Python's lock for long | a new interface; a new crate if a module; a versioned contract if a process |
| **Where the key is kept** | nothing: no part of Qt read here stores secrets. The shell reads the key and passes it as a parameter | the shell's own, and perhaps one dependency; no contract |
| **How views are laid out,** and who turns a value into a position on a trend | QML files under `shell/`. Scaling a value to a pixel is drawing; choosing a range that says something is not | layout and style; no contract, unless the engine must send more |
| **How the application is packed and signed** | Qt's tool, and the LGPL's notices | a script and perhaps a CI job |

**What would change with the way chosen.** With a module inside Python, the
finding on the lock governs, and handing 5,028 rows over is a copy in memory.
With a separate process the lock does not matter, but the handle must become
messages, and "no separate server to run" needs reading. A process would also
make it cheaper to change toolkit later. The findings on the list, the look,
licences and tests stay the same either way.

## Alternatives

- **PySide6 with Qt Widgets.** Kept as the answer if QML is refused. One
  language and the simplest check on logic. Not first, because the look is
  further from its "classic desktop-style" start, and each quiet cell is
  painted by hand.
- **Tkinter.** Nothing to license or download, and least to break. Rejected on
  the look: no facility for motion was read, and its table shows text in
  columns. It is also not always there: one Python on this machine lacked it.
- **wxPython.** Sound for the list, with the friendliest licence of the large
  ones. Rejected on the look: its purpose is the system's look, and M7 asks for
  one of its own.
- **pywebview.** The strongest rival on the look. Rejected on the reading of
  "No web", and it would remain second without it. Local files are served by "a
  built-in HTTP server" started automatically [V2]. A way without one exists,
  and "has limitations" [V2]. The browser engine differs by system [V1], so the
  look would be checked on each. And the page is a JavaScript program, the
  hardest place to hold "no analysis logic".
- **Leave it open longer.** It costs nothing today, and the first later record,
  how the shell reaches the engine, could be written first. Rejected: that
  record needs to know what polls the handle, and every line of M7 waits. What
  waiting would buy is a trial, and task 2 gives that with little built.

## Consequences

**Easier:** the list, the look and tests with no screen use documented parts of
one package from one maker. Falling back to Qt Widgets costs the views and not
the package.

**Harder:**

- A second language in the shell, with a style file and a check of its own.
- About 116 MB to download, on every machine and in CI.
- **A run inside today's sandbox may not be able to install it.** This one
  could not. Until that is solved, no worker can run the shell's tests, and
  task 1 stops on it.
- Trends are drawn by hand, without a chart library's axes and labels.
- The shell must run on macOS 14 or later [P1].

**Expensive to reverse:** the views, once there are several. The models and the
polling are Python and would be rewritten in part. The engine is untouched.

## Enforcement

It applies anchor 1 and edits none. **Today nothing checks the shell:** every
gate reads Rust, contracts or data. `AGENTS.md` has a change with no gate stop,
so the gate comes with the first file under `shell/`.

What a gate or a test could read, each with a proof that it catches:

- **"The shell contains no analysis logic",** by anchor 1's "the shell has no
  dependency path to filings or computation code".
  - The packages in `shell/pyproject.toml` and its lock, against a short list.
    `PySide6`, `PySide6_Addons` and any numeric library are refused.
  - The imports of every Python file under `shell/`, against a short list. No
    database, no network, no `PySide6.QtSql` or `PySide6.QtNetwork`, both of
    which Essentials contains [P5]; and no engine crate but the one interface.
  - In QML: no `.js` file, no `function`, no import outside a list.
- **"No long operation ever blocks the interface."** A test starts a stand-in
  that runs until stopped, as `slow_job` does, and holds that the timer keeps
  firing and `wait` is not called before the end.
- **"Absent data is shown as absence, with the reason."** A test walks every
  reason the engine can give, and holds that each cell shows words and never a
  zero or a blank.
- **"Every figure can explain itself in plain words."** A test walks every
  metric's name and holds that the four parts and the source are there.
- **"Selecting a company opens […]"** and the list's row count: a test with no
  screen, over invented rows. That Qt Quick draws under `offscreen` on the CI
  machine is *inferred* and not run.

**What no gate sees, and who judges it:**

- the look, and whether the words are plain: the owner;
- smoothness: the owner, by scrolling. A test can time how long a cell takes
  to answer, but not what an eye sees, and CI has no screen;
- arithmetic written in plain Python or in a QML expression: the reviewer.
  `ANCHORS.md` calls it "a review-blocking defect";
- that the LGPL's notices go with an application handed on: whoever packs it.

## Implementing tasks

In order, and none is queued here.

1. **The shell's first files and the gate over them.** Owns `shell/` with its
   `pyproject.toml` and lock, `scripts/gates.sh`, `.github/workflows/ci.yml`,
   the rows of `docs/layout.md`, `.gitignore`, and a style file for QML in
   `.claude/rules/`. **Exclusive.** `scripts/gates.sh` and `.github/` are
   protected, so the owner labels it. The owner first settles how a run may
   install the package.
2. **The list over invented rows,** 3,158 scored and 1,870 apart, absences and
   reasons included. Owns `shell/`. Not exclusive, no protected path. The owner
   opens it and scrolls. **If it is not smooth, this record is reopened here.**
3. **The record on how the shell reaches the engine.** Owns one file in
   `docs/adr/`. Can run beside 1 and 2.
4. **What that record decides:** a crate and its row in `docs/layout.md`, or a
   contract. Exclusive. It touches `scripts/gates.sh` for the edges, and
   `contracts/` if there is a contract; both are protected.
5. **The records on the key and on the views.** One file each in `docs/adr/`.
6. **The views,** one task each, owning their own files under `shell/`.

## For the owner

You are choosing what the tool's windows are built with. You will not see this
choice named anywhere in the tool, but it sets how far the look can be yours.
All four are free to use. **Nothing here has been tried at full size,** because
the packages could not be installed in this run. The first real step is a trial
list for you to scroll.

| | What it would look and feel like | What it costs | See it for yourself |
| :--- | :--- | :--- | :--- |
| **PySide6 with Qt Quick** (recommended) | A look of our own: our type, spacing, quiet colours, slow gentle motion | A large download, about 116 MB; a second small language for the screens; some notices to include if you give the tool away | <https://doc.qt.io/qt-6/qtquickcontrols-styles.html> |
| **PySide6 with Qt Widgets** | A classic desktop program, which can be restyled with more effort | The same download and notices; one language | <https://doc.qt.io/qt-6/stylesheet-examples.html> |
| **Tkinter** | Plain and a little dated; little motion | Almost nothing | <https://tkdocs.com/tutorial/tree.html> |
| **wxPython** | Like the other programs on your computer, not like itself | A small download | <https://wxpython.org/pages/screenshots/index.html> |
| **pywebview** | Like a well-made web page in a window; as free as the first | It is a web page inside, and the rules say "No web" | <https://pywebview.flowrl.com/examples/> |

The worker opened these pages as text and did not judge their pictures. They
show each maker's examples, not this tool.

**Recommendation: PySide6 with Qt Quick.** It gives the most freedom over the
look without bending a rule, its makers document lists of any size, and one
company maintains all of it.

1. **Do you approve PySide6?** *Recommendation: yes.*
   - *Yes:* work on the interface can begin, with a trial list for you to scroll
     before more is built.
   - *No:* nothing of the interface is built until another is chosen.
2. **May the screens be described in QML, a second small language, beside the
   Python?** Your rule says "shell in Python". *Recommendation: yes, for how
   things look and never for working anything out.*
   - *Yes:* the freest look. One more language to keep and to check.
   - *No:* the same package with Qt Widgets. One language, and more work to
     reach the look you describe.
3. **Does "No web" also rule out a web page shown inside the tool's own window,
   with nothing on the internet?** *Recommendation: yes, it does.*
   - *Yes:* pywebview is out.
   - *No:* it becomes allowed. Qt Quick is still recommended, because a web
     page looks different on each system and makes it harder to keep
     calculations out of the interface.
4. **Which computers must the tool run on?** *Recommendation: a Mac first, and
   nothing done to prevent the others.*
   - *Mac only for now:* one system to try things on. It needs macOS 14 or
     later. The automatic checks still run on Linux.
   - *Windows or Linux too:* the choice stays the same. Each must be built and
     looked at separately.
5. **Will anyone but you use it soon?** *Recommendation: plan for you alone, and
   decide later.*
   - *Only you:* no signing and no licence notices to prepare.
   - *Others too:* the tool must carry Qt's licence notices, and a Mac will warn
     people unless it is signed with Apple. What signing costs was not read. The
     project would also need a licence of its own.

## Sources

Pages were opened on 2026-12-27, but those marked † on 2026-12-28. Most
wxPython pages were its 4.3.2 documentation, one release behind the package.

**PySide6 and Qt**
- [Q1] <https://doc.qt.io/qt-6/qtquick-performance.html>
- [Q2] <https://doc.qt.io/qt-6/qml-qtquick-tableview.html>
- [Q3] <https://doc.qt.io/qt-6/model-view-programming.html>;
  <https://doc.qt.io/qt-6/qtableview.html> †
- [Q4] <https://doc.qt.io/qt-6/qabstractitemview.html> †, `ScrollPerPixel`
- [Q5] <https://doc.qt.io/qt-6/qtimer.html>
- [Q6] <https://doc.qt.io/qt-6/qtquick-shapes-qmlmodule.html>
- [Q7] <https://doc.qt.io/qt-6/qpainter.html> †
- [Q8] <https://doc.qt.io/qt-6/qstyleditemdelegate.html> †
- [Q9] <https://doc.qt.io/qt-6/qml-qtquick-text.html>;
  <https://doc.qt.io/qt-6/qml-qtquick-fontloader.html>;
  <https://doc.qt.io/qt-6/qml-qtquick-controls-tooltip.html>
- [Q10] <https://doc.qt.io/qt-6/qtquickcontrols-customize.html>
- [Q11] <https://doc.qt.io/qt-6/qml-qtquick-propertyanimation.html>
- [Q12] <https://doc.qt.io/qt-6/stylesheet.html>
- [Q13] <https://doc.qt.io/qt-6/qmlapplications.html> †
- [Q14] <https://doc.qt.io/qt-6/qtqml-javascript-expressions.html> †
- [Q15] <https://doc.qt.io/qt-6/qpropertyanimation.html> †
- [Q16] <https://doc.qt.io/qt-6/qtquickcontrols-styles.html>
- [Q17] <https://doc.qt.io/qt-6/qtwidgets-index.html> †
- [Q18] <https://doc.qt.io/qt-6/qtquicktest-index.html>

**Tkinter**
- [T1] <https://docs.python.org/3/library/tkinter.html>
- [T2] <https://docs.python.org/3/library/tkinter.ttk.html>
- [T3] <https://www.tcl-lang.org/man/tcl8.6/TkCmd/ttk_treeview.htm>
- [T4] <https://www.tcl-lang.org/man/tcl8.6/TkCmd/canvas.htm>
- [T5] <https://www.tcl-lang.org/man/tcl9.0/TkCmd/ttk_treeview.html>
- [T6] <https://docs.python.org/3/library/tk.html>
- [T7] <https://www.tcl-lang.org/software/tcltk/>

**wxPython**
- [W1] <https://wxpython.org/pages/overview/index.html>
- [W2] <https://docs.wxpython.org/wx.ListCtrl.html>
- [W3] <https://docs.wxpython.org/wx.dataview.DataViewCtrl.html>
- [W4] <https://docs.wxpython.org/wx.Timer.html>
- [W5] <https://docs.wxpython.org/wx.lib.plot.html>
- [W6] <https://docs.wxpython.org/wx.Font.html>
- [W7] <https://docs.wxpython.org/wx.UIActionSimulator.html>

**pywebview**
- [V1] <https://pywebview.flowrl.com/guide/web_engine.html>
- [V2] <https://pywebview.flowrl.com/guide/architecture.html>
- [V3] <https://pywebview.flowrl.com/guide/freezing.html>
- [V4] <https://pywebview.flowrl.com/guide/interdomain.html>
- [V5] <https://developer.mozilla.org/en-US/docs/Web/CSS/content-visibility>
- [V6] <https://developer.mozilla.org/en-US/docs/Web/CSS>;
  <https://developer.mozilla.org/en-US/docs/Web/SVG>
- [V7] <https://developer.mozilla.org/en-US/docs/Web/CSS/@font-face>

**Packages, licences, packing, Python**
- [P1] <https://pypi.org/project/PySide6/>
- [P2] <https://pypi.org/project/wxPython/>
- [P3] <https://pypi.org/project/pywebview/>
- [P4] <https://pypi.org/pypi/Kivy/json>; <https://pypi.org/pypi/toga/json>;
  <https://pypi.org/pypi/dearpygui/json>
- [P5] <https://pypi.org/pypi/PySide6_Essentials/json>;
  <https://pypi.org/pypi/PySide6_Addons/json>
- [L1] <https://doc.qt.io/qt-6/licensing.html>
- [L2] <https://www.gnu.org/licenses/lgpl-3.0.html>, section 4
- [L3] <https://www.tcl-lang.org/software/tcltk/license.html>
- [L4] <https://wxpython.org/pages/license/index.html>
- [L5] <https://raw.githubusercontent.com/r0x0r/pywebview/master/LICENSE>
- [L6] <https://www.qt.io/licensing/open-source-lgpl-obligations>
- [D1] <https://doc.qt.io/qtforpython-6/deployment/deployment-pyside6-deploy.html>
- [D2] <https://pyinstaller.org/en/stable/operating-mode.html>
- [D3] <https://support.apple.com/en-us/102445>
- [Y1] <https://docs.python.org/3/c-api/threads.html> †

**Not read:** a measured frame rate for any of these at this size; memory in
use; how Tkinter, wxPython or pywebview is tested with no screen; what Apple
charges to sign an application; the licence line of Qt Quick's shapes on its
own page. Qt's licensing page does not list them as GPL only [L1], and that
they come under the LGPL with Qt Quick is inferred. Task 1 confirms it.

## Decision review

By the decider, not the proposer.

- **Authority:** the owner's, as `ANCHORS.md` has it: "which the agent
  proposes and a human approves". The decider reviewed the record and put its
  five questions to the owner in plain words, each with a recommendation and
  what yes and no cost. The owner answered "accept all" on 2026-12-28, in the
  interactive session. Merging the pull request that carries this review is
  the owner's signature; the decider does not merge it.
  1. PySide6 is approved.
  2. The screens may be described in QML, for how things look and never for
     working anything out. "Shell in Python" is read so: Python holds every
     model and every call to the engine, and QML holds layout, look and
     motion alone.
  3. "No web" also rules out a web page shown inside the tool's own window.
     pywebview is out.
  4. The tool is built for the owner's Mac first, and nothing is done to
     prevent the other systems.
  5. It is planned for the owner alone. Signing, licence notices and a
     licence for the project wait until someone else is to use it.
- **Checked:**
  - The record is ADR-001 by its first lines, and changes no word of
    `ANCHORS.md`: "Until then, treat it as open" ends by itself on approval.
  - It decides the toolkit and nothing of how the shell reaches the engine,
    which it names as the first later record.
  - Its Decision keeps anchor 1 in the second language as well: "no `.js`
    file and no function that works on a figure". A gate over that is named
    among the implementing tasks.
  - The decider opened none of the record's sources.
- **Verdict and why:** Accepted, by the owner. Of the ways weighed it is the
  one that documents what the list, the look and "no analysis logic" each
  need without resting on a reading of "No web". What it costs is known and
  small beside that: a second language held to layout, and a large download.
- **What would have changed it:** the one thing not shown. No toolkit was run
  at the corpus's size, so smooth scrolling is unproven. The second
  implementing task is a trial list the owner scrolls, and the record says
  it is reopened there if the list is not smooth. That condition is part of
  what is accepted.
- **For the planner:** task 1 opens `scripts/gates.sh` and `.github/`, and
  is worked from a session whose root is the task's own checkout, with the
  owner's label. Before it, the owner settles how a run may install the
  package: a worker's run could not reach the package index.
