# The shell keeps nothing between runs in this version: the price key and the EDGAR declaration are typed into the window when an operation first needs one, held in its memory until it closes and handed over as arguments; the paths it hands the engine follow one convention, the folder `vfi-data` beside the repository, worked out at each start and stored nowhere; and the engine reads the day, makes every file and folder, and refuses a path inside the repository

- **Status:** Accepted
- **Authority:** Routine for where the shell learns its paths and for the
  fields it shows. Structural for what `vfi-boundary` would gain: an operation
  that hands back the day, a refusal, and the making of two folders. Each
  reading of `ANCHORS.md` is the owner's, whatever the tier, and so is where
  the owner's own key is kept. Constitutional only if the owner chooses the
  system's store of secrets, which needs packages and an import the shell's
  lists do not hold (see "The tier, part by part")
- **Proposed:** 2026-12-29, by `M7-32`
- **Decided:** 2026-12-29, by the owner for where the key is kept and for each
  reading of `ANCHORS.md`, in the session; by the decider for the rest
- **Touches:** the invariant "Secrets live in the shell, never the engine", by
  saying where in the shell; three readings of `ANCHORS.md`, each put to the
  owner; what the operations of `vfi-boundary` are handed, and one operation
  it would gain; and the `vfi-data/` row of "Around the repository" in
  `docs/layout.md`, which would gain one file. In the form recommended no
  anchor's words, contract, schema, gate, edge, package or import list moves.
  Nothing is implemented.

  **Superseded in part: nothing, in the form recommended.** One sentence would
  be on another answer, and it is named so that the answer's cost is seen:
  - `how-the-shell-reaches-the-engine.md` (the shell record, Structural in
    this part), of the key: "It is in no argument list of a process, no
    environment and no file." If the owner has the key kept in a file of the
    shell's own (question 1), the last three words would hold of how the key
    crosses and no longer of where it rests.

  **Met, and ended by their own words.** Each of these left a question here:
  - `gui-toolkit.md` (ADR-001), under "What this leaves to later records":
    "**Where the key is kept**".
  - The shell record: "The shell reads it from wherever a later record puts
    it and passes it as an argument to the one operation that asks prices."
  - `no-key-read-by-the-engine.md` (the key record): "How the shell stores
    the key is the shell's, and is not decided here."
  - `what-each-view-shows-and-how-it-is-laid-out.md` (the views record),
    under "Left by this record": "Where the store and the journal stand on a
    person's machine, and how the shell learns the paths it hands every
    operation." And the owner's eighth answer there: "It is asked again with
    the record on the key."
  - `price-allowance-between-sessions.md` (the allowance record), of a
    caller that holds no spent record: "Which one the shell does is the
    shell's call."

  Their rows in `docs/adr/README.md` are placed by the first implementing
  task.

  **Read, and standing:** the views record's rule 8, "**It keeps nothing when
  the window closes,** in this version", which this record extends from a
  person's choices to everything; `what-runs-a-pass-over-the-whole-corpus.md`
  (the pass record), "The person makes the folder once. The tool makes no
  folder", and `what-a-pass-keeps-of-what-it-retrieves.md` (the kept record),
  "It refuses a kept folder that does not exist: the person makes it", both of
  the development tool, which is not changed. Whether they stand beside what
  is proposed for the window is the decider's question 2.

## Context

ADR-001's task 5 is "**The records on the key and on the views.** One file
each in `docs/adr/`." The record on the views is Accepted. This is the other.

**What asks for it.**

- `ANCHORS.md`: "**Secrets live in the shell, never the engine.** The engine
  receives an API key as a parameter. It never reads a keychain, config file,
  or environment for one. Key storage is the shell's job, because it is
  desktop-specific and a service would do it differently."
- `ANCHORS.md`: "**The engine holds no per-user state.** Every operation takes
  its inputs explicitly. Nothing about "the current user" is carried
  implicitly."
- `ANCHORS.md`, under "Fixed technical decisions": "Local persistence, written
  only by the engine" and "Market data uses a user-supplied API key (bring
  your own key)."
- ADR-001's row: of the key Qt requires "nothing: no part of Qt read here
  stores secrets. The shell reads the key and passes it as a parameter", and
  the decision would be "the shell's own, and perhaps one dependency; no
  contract".
- The shell record, under "How the key crosses": the two sentences quoted
  above, and "the EDGAR declaration crosses the same way."
- The views record, of the order of its tasks: "It should also say where the
  shell learns its paths, which views 1 and 2 need before they open a real
  store; until then a test hands them."
- `GOALS.md`, M5: "The key reaches the engine only as a parameter, and without
  one every price-dependent metric is absent with a reason." M7: "All user
  interaction is graphical. The command line is for development only."

**Fixed, and not reopened.** Each is rested on as main holds it at `8ac1f00`:
the toolkit (ADR-001); the module, its operations and "It keeps nothing
between calls" (the shell record); the six views and their rules (the views
record); the `secrets` gate (the key record); and the owner's answers to the
pass record: the declaration "is typed when the tool starts, and is never an
argument", "The store and the journal live in a folder named `vfi-data`
beside the repository, inside the folder that holds it", and "Counts and
times only may go from a real run into the repository". ADR-001's review:
"The tool is built for the owner's Mac first, and nothing is done to prevent
the other systems", and "It is planned for the owner alone."

### What main holds, checked at `8ac1f00`

The planner's four statements were checked and hold. Beside them:

- **A fifth path.** The allowance record keeps what was spent of the price
  source's allowance "In the engine's local data directory, in a file of
  their own. The path is a parameter of the journal's constructor, supplied
  by the caller". `PriceRequest` in `crates/valuation/src/lib.rs` holds it:
  "The spent record's path and the wall clock its entries are stamped from."
  No record names the file.
- **View 6 needs the declaration as well as the key.** The same type holds
  `edgar`, "Where EDGAR's ticker map is asked for, carrying the declaration."
- **A second date.** `valuation_date`: "The caller names it, and nothing here
  reads a clock for it."
- **No key is already a value the engine takes.** `Quotes::new` in
  `crates/valuation/src/key.rs` takes `key: Option<ApiKey>`, "which the shell
  holds". With none, the provider in `crates/fetch/src/price/` answers
  `Reason::NoKey {}`, and analyze's catalogue holds the reason `no_key` with
  its sentence (`crates/analyze/src/reasons.rs`).
- **Two rules the window needs are private to the pass tool.**
  `crates/corpus/src/bin/pass.rs` holds `repository()`, "The repository this
  tool was built from, as the operating system resolves it", and `day_of`,
  "The day `moment` falls on in UTC". The shell record already has "the
  checks on paths" among what is "private to
  `crates/corpus/src/bin/pass.rs`".
- **The shell can already write a file and read the environment, with no
  import off its list.** `shell_imports` refuses `QProcess` by that exact
  name. It lets in every other name of `PySide6.QtCore`, and that module
  holds `QSettings`, `QStandardPaths`, `QSaveFile`, `QFile`, `QDir` and
  `QProcessEnvironment` [S1]. Python's `open` is no import at all: it is
  among the functions "built into" the interpreter "that are always
  available" [Y4]. No gate reads for either.
- **`sys` is on the list** for "The arguments the application is started
  with, and its exit status."
- **A test under `shell/tests/` is held to the same list** as the shell: the
  gate reads "The imports of every Python file under `shell/`" (ADR-001).

### What was read, and what was run

Every statement below about Qt, about Python or about a system's store of
secrets is from a page opened in this run on 2026-12-29, quoted as found and
cited by a tag that "Sources" resolves. A statement marked *inferred* is the
worker's reasoning and was not read. *Unread* means no page was opened for
it.

**Nothing was run.** No window, no field and no trial. No keychain was
asked for anything, the owner's or an invented one. No store, journal, kept
document, configuration or key of the owner's was read, looked for or named.

## The three ways to keep a key, weighed

The system's store is the Mac's keychain here, since the tool is built for
a Mac first. The stores of other systems are *unread*, beyond what [P1] lists.

| | The system's own store of secrets | A file of the shell's own | Typed when first needed, each time the window is opened |
| :--- | :--- | :--- | :--- |
| **The first time** | The person pastes the key into a field of the window, once | The same | The person pastes the key into a field, the first time prices are asked |
| **Each time after** | Nothing. The window asks the store when prices are first asked. Of a dialog the Mac may show, "Always Allow" lets a program "retrieve the password from your keychain without any further authorization or notice from you" [K2]. Whether a Python program is shown that dialog is *unread* | Nothing | The same paste, once after each opening |
| **While the tool is closed, the characters stand** | In the person's keychain. "The keychain is implemented as a SQLite database, stored on the file system", and "Keychain items are encrypted" [K1]. "When you create a user, their keychain password is set to match their login password" [K3] | In a file under the home folder, as typed. Qt's own store of settings writes, on a Mac, a property list such as "$HOME/Library/Preferences/com.MySoft.Star Runner.plist", which is Qt's example [Q1]; the place Qt names for an application's configuration is "~/Library/Preferences/<APPNAME>" [Q2]. No sentence of [Q1] says such a file is encrypted | Nowhere the tool knows. The person keeps the key wherever they keep it today |
| **While it runs** | In the window's memory | The same | The same, and in the field while it is typed, shown as dots: "Displays the passwordCharacter instead of the actual characters" [Q6] |
| **What else on the machine can read them there** | "the securityd daemon determines which keychain items each process or app can access" [K1]. For a Python program the library's own page says: "Any Python script or application can access secrets created by `keyring` from that same Python executable without the operating system prompting the user for a password" [P1]. So until the tool is an application of its own, what the Mac knows it as is Python, *inferred* | *Inferred:* every program the person runs, with no question asked; and a backup or a synced folder copies it. A file's permissions can be narrowed to its owner, but "This function does not manipulate ACLs, which may limit its effectiveness" [Q4], and a narrowing to the owner stops another person's account, not another program of the same person, *inferred* | At rest, nothing: there is no copy. While pasting, the system's clipboard holds it: `paste()` "Replaces the currently selected text by the contents of the system clipboard" [Q6]. That another program can read the clipboard is *inferred* |
| **What the shell must import or install** | The package `keyring`, 25.7.0, MIT. It requires `jaraco.classes`, `jaraco.functools` and `jaraco.context` on every system, and those require `more-itertools`; `importlib_metadata` under Python before 3.12, which the manifest's range reaches; `pywin32-ctypes` on Windows; `SecretStorage` and `jeepney` on Linux [P1] [P2]. The lock holds "every package an install brings", "whatever the system" (`docs/layout.md`), so all of these and whatever the last four require, which is *unread*. And the import `keyring` | Nothing. `QSettings`, `QStandardPaths` and `QSaveFile` are classes of `PySide6.QtCore` [S1], which the list allows | Nothing. `TextInput` is of `import QtQuick` [Q6], the first of the two the QML list allows |
| **What it needs of a protected file** | **`scripts/gates.sh`, twice.** `shell_packages_allowed` (lines 3639 to 3647) holds two names and would hold seven or more. `shell_imports_allowed` (lines 3983 to 4007) would gain `keyring`. Of each list the script says "A new entry here loosens a gate." | None | None |
| **Tier** | **Constitutional,** by the views record's "a wider import list or allowlist". The owner's, in a task that is exclusive and labelled | Routine to build. It rests on the owner's reading in question 5, and supersedes in part the sentence named in the Touches line | Routine |

**What the library does once it is imported** is seen by no gate, by
`scripts/gates.sh`'s own words: "what the package does once it is imported".
Its file for a Mac loads the system's own library by `ctypes`:
`_sec = ctypes.CDLL(find_library('Security'))` [P3]. The shell record set
`ctypes` aside for the shell itself because it "can load any library on the
machine, so no import list could hold anchor 1". The package would do, inside
itself, what the shell's own list refuses the shell.

**The other roads to the same store are closed, each by something that is
not this record's to open.**

- **The keychain's own tool, started as a process.** The key record names it:
  "the keychain's own command-line tool (`security`, `secret-tool`)".
  `shell_imports` refuses `QProcess`, "which sits in PySide6.QtCore and
  starts another process", and `subprocess` is off the list. Lifting either
  weakens a gate.
- **`ctypes` in the shell.** Off the list, for the reason above.
- **The engine asks the keychain.** The anchor's words: "It never reads a
  keychain". `secrets` refuses the packages of its `keychain` group to every
  crate it reads. It would change an anchor's words, and is not proposed.
- **A library named QtKeychain.** It "is a Qt API to store passwords and
  other secret data securely" [P4]. It is not part of Qt: Qt's list of the
  classes of Qt Core holds none whose name or summary speaks of a keychain, a
  secret, a password or a credential [Q5], which agrees with ADR-001's "no
  part of Qt read here stores secrets". Its readme names no binding for
  Python [P4], and whether one exists is *unread*.

**Where the declaration differs.** "A declaration names a person and how to
reach them" (the pass record). It is no secret from the SEC: it goes out with
every request. It is a person's contact, and the repository is public. The
three ways are the same three, with the same costs. Two things differ. It is
typed and not pasted, so the person must see it: the field shows it as typed.
And the pass tool already takes it the third way: "It is typed at a prompt,
once per start, and is not an argument."

## Decision

Where a part below rests on a reading of `ANCHORS.md` or on the owner's
choice about their own key, it is what is proposed and no more. It names the
owner's question, and stands only on the owner's answer.

**The shell keeps nothing between runs, in this version.** It writes no file
of its own, uses no store of settings and asks no store of secrets. What it
holds, it holds in memory while the window is open, and hands to the engine
as arguments.

1. **The key is typed, and not kept** (question 1). View 6 shows a field the
   first time prices are asked after the window opens. The person pastes the
   key. The shell holds it in one Python object until the window closes, and
   hands it, as plain text, to the one operation that asks prices. It is
   handed to nothing else: no other operation, no model a view reads, no
   text a person is shown, no line printed. The field shows dots and is
   emptied once its text is taken. This is the third way above, moved from
   each start to first need, so that a person who asks no price is asked
   for no key.
2. **With no key held, the shell hands the engine no key, and shows what the
   engine answers.** By the invariant "a missing price is a state, not an
   error": the operation is handed the lack of a key as a value, each figure
   that reads a price comes back absent with the reason `no_key`, and the view
   shows that reason's sentence from the catalogue, as the views record has
   view 6 show "The engine's sentence, a missing key among them". Before any
   price is asked, such a figure shows the absence the store holds, which
   says no price was asked. The shell does not test the key, shorten it or
   say whether it looks like one: "What is typed goes to the engine as typed,
   and the engine refuses in words."
3. **The declaration is typed, and not kept** (question 2). A field asks for
   it the first time after the window opens that an operation sends a
   request to EDGAR: a pass in view 5, or a shortlist in view 6. It is held
   and handed as the key is, to those operations alone. It "ends up nowhere
   else": in no file, no model, no line printed and no message of the
   window's own. A declaration the engine refuses is answered "with the
   refusal's reason and without the line", as the pass record has the tool
   do.
4. **The paths follow one convention, and are stored nowhere** (question 3).
   - The data folder is `vfi-data/`, in the folder that holds the repository,
     which is where the owner's answer to the pass record puts it and where
     `docs/layout.md` lists it.
   - In it: `store`, `journal` and `kept/`, as the pass record and the kept
     record name them, and one new file, `spent`, for the allowance record's
     journal (the decider's question 4).
   - The registry a pass reads is `registry/` in the repository.
   - **The shell works these five out at each start,** from where its own
     package stands, as `window.py` finds its QML today. One Python file
     states the convention, each name once. It needs no import the list does
     not hold: `QUrl.fromLocalFile`, then `resolved`, by which "the paths of
     the two URLs are merged", then `toLocalFile`, which "Returns the path of
     this URL formatted as a local file path" [Q7]. That no disk is read to
     work a path out this way is *inferred*.
   - It reads no file, no environment variable and no argument to learn
     them. A test hands a view's model other paths, as the views record has
     it.
   - The shell looks for nothing at those paths. Whether a store is there is
     the engine's answer to the operation that was handed the path.
5. **The engine makes every file and every folder; the shell makes none.**
   "Local persistence, written only by the engine" holds with nothing to
   read into it. The store, the journal, the kept documents and the spent
   record are made by the code that makes them today. On a machine with no
   data folder, the operation that starts the first pass makes the folder
   the store is to stand in and the kept folder, from the paths it was
   handed, before it makes the store (the decider's question 2). It is told
   to make a store only by a thing the person presses that says so, so that
   the storage record's rule stays:
   "Keeping the two apart means a mistyped path never quietly makes an empty
   store."
6. **Every operation refuses a path inside the repository.** An operation of
   `vfi_boundary` that is handed where a store, a journal, a kept folder or
   a spent record stands refuses one whose real place is inside the
   repository the module was built from, whether it would read there or
   write. The check is the pass tool's, "each path's folder is resolved to
   its real place and compared with the repository's", standing once in
   `vfi-corpus`'s library, where the tool then calls it. The shell checks no
   path.
7. **The engine reads the day** (the decider's question 1).
   `which-criteria-the-default-composite-weighs.md` has "Its as-of date is
   the caller's, the day the list is made", and the pass tool reads it as
   "the day the pass completed, in UTC, read from the machine's clock".
   `vfi_boundary` gains one short operation that hands back the day, in UTC,
   as the text a request carries, by that one rule. The shell shows it in
   view 4 as the date the list is made under, lets the person change it,
   and hands the characters back. The valuation date of a shortlist is
   learned the same way. The shell reads no clock for a date: `time` stays
   on its list for what the list says, a length of time.

### What else an operation is handed, and where the shell learns it

The shell record: "Every operation is handed the paths, the date, the
settings, the request and, where it needs one, the key."

| What | Where the shell learns it | Here |
| :--- | :--- | :--- |
| The paths | The convention | Decided, item 4 |
| The as-of date, and a shortlist's valuation date | The engine's operation, or what the person typed in its place | Decided, item 7 |
| The key, the declaration | A field, once after each opening | Decided, items 1 and 3 |
| The settings and their presets | The catalogue, by the shell record's task 4 | Given by that record |
| The request, and the premises to rank under | View 4 and `default_composite`; the shell record's task 2 "settles how a caller learns the premises to rank under" | Given by those records |
| The count of digits, the count of steps | View 4; the look's file | Given by the shorter-form and views records |
| Whether to make a store or open one | A thing the person presses | Decided, item 5 |
| **The number of a run to carry on,** after the window was closed | No record says. The corpus record has "A caller that lost the run number starts a new pass", and the shell record told the owner a stopped update "can be carried on" | **Left by name** to the shell record's task 5. One thing is fixed here: it is not learned from a file of the shell's. Every verdict in the journal holds the run's number, so the engine can be asked |
| **The ticker a person chose to price a company at,** `chosen` of `PriceRequest` | No record says | **Left by name** to view 6's task |

### If the owner answers otherwise

- **The key in the system's store** (question 1, the first way). Items 2 to
  7 stand. Item 1 becomes: asked of the store when prices are first asked.
  It costs one task on `scripts/gates.sh`, exclusive and labelled, and needs
  question 7 answered yes.
- **The key in a file** (the second way). Items 2 to 7 stand. It needs
  question 5 answered no, and the shell record's sentence is superseded in
  part. Not recommended on any answer.
- **A folder the person chooses** (question 3, no). The choice must be told
  to the window at each start or kept. Kept, it is a file of the shell's
  own, and needs question 5 answered no. Told, a path is typed or pasted
  into a field. The system's own window for picking a folder is
  `FolderDialog`, of `import QtQuick.Dialogs` [Q10], which is off the QML
  list. Whether a folder dragged from the system's file manager reaches a
  `DropArea` is *unread*: its page has "receives events when other items are
  dragged over it", and the event holds `urls`, "a list of urls, if any"
  [Q11].
- **A file of the shell's own, for anything.** One file, at the place Qt
  names for an application's configuration [Q2], written whole each time:
  `QSaveFile` writes "to a temporary file, and if no error happened,
  commit() will move it to the final file" [Q3]. That place "may not exist;
  that is, it may need to be created by the system or the user" [Q2], so the
  shell would make a folder as well. It never holds the key unless question
  1 says so. A test hands it another place.

## Alternatives

The three ways to keep a key are weighed above, and the third is chosen. For
the rest:

**The shell asks for the key at every start.** It is what the task names, and
what the pass tool does for the declaration. Not chosen: the window opens on
a list that reads no price, and most openings would ask for a secret they
never use.

**An argument when the tool is started,** for the key, the declaration or a
path. `sys` is on the list for it. Rejected for the first two by the pass
record's own reason: "An argument stays in the shell's history file in the
home folder and shows in the machine's process list". For a path it is the
command line, which `GOALS.md` keeps "for development only".

**An environment variable.** The shell could read one with no import off its
list, through `QProcessEnvironment::systemEnvironment`, which "returns the
environment of the calling process" [Q9]; Python's own way, `os.environ`, "A
mapping object where keys and values are strings that represent the process
environment" [Y3], is off the list. Rejected: a person who uses no terminal
sets a variable in a file under the home folder, so it is the second way
with one more step, and the shell record has the key in "no environment".

**The engine works the paths out.** It knows where the repository it was
built from is. Rejected: the shell record's operations are "handed the
paths", and where a person's data stands on a desktop is the shell's to say,
for the reason the anchor gives of the key: "it is desktop-specific and a
service would do it differently". The engine's own knowledge is used for
what it is good for, the refusal in item 6.

**The shell reads the day,** by `QDateTime::currentDateTimeUtc`, which
"Returns the system clock's current datetime, expressed in terms of UTC"
[Q8]. No operation to add. Not chosen: which day "today" is decides which
filers a ranking calls out of date, the pass tool already holds that rule,
and a second copy in Python would be a rule about analysis kept in the
shell.

**The person makes the data folder by hand,** as for the pass tool today.
Nothing to build. Not chosen for the window: the shell record's fifth
question promised the owner "you never need the terminal", and such a person
would have to make two folders with exact names in an exact place before the
first press. A misspelt one is a tool that says it has no data. It is the
answer if the decider's question 2 is a no.

**A QML `Settings` item.** It "provides persistent platform-independent
application settings", and is of `import QtCore` [Q12], which is off the QML
list. It is the second way reached from QML, and would widen a list to do
what Python can do without.

**Set aside without weighing:** a second secret that unlocks a file of the
shell's own, which is a key to keep in place of a key; the stores of Linux
and Windows, on which no page was opened but [P1]; and any store on another
machine, against "No web, no separate server to run".

## The tier, part by part

| Part | Tier, and whose |
| :--- | :--- |
| Where the key is kept: typed, and not kept | **Routine** to build, "implementation approach". **The owner's to choose** (question 1), since it is the owner's key and machine |
| The declaration: typed, and not kept | The same (question 2) |
| Each reading of `ANCHORS.md` (questions 5 to 7) | **The owner's,** whatever the tier |
| The convention for the paths, and the shell's one file that states it | **Routine:** "Naming, layout". Whether one fixed folder is enough is the owner's (question 3) |
| `vfi-data/spent`, and its words in the layout's row | **Routine** |
| The operation that hands back the day | **Structural:** "new interfaces" |
| The refusal of a path inside the repository, by every operation handed one | **Structural,** as part of that interface |
| The first pass making `vfi-data/` and `kept/` | **Structural,** the tier of the pass and kept records, whose sentences of the tool are read as standing |
| What an operation is handed: the key and the declaration as text, the lack of a key as a value, the spent record's path, a valuation date | **Structural,** and foreseen by the shell record's "Every operation is handed" |
| An edge, a contract, a schema, a package, an import | **None.** The seventh edge, onto `vfi-valuation`, is the shell record's, "asked of the owner when that task is written" |
| A sentence of an accepted record superseded in part | **None** as recommended. On a file for the key: one of the shell record, Structural, the decider's |
| `keyring` and what it requires on `shell_packages_allowed`; `keyring` on `shell_imports_allowed` | **Not asked.** It would be **Constitutional:** "a wider import list or allowlist" |
| The names a later gate could refuse (see Enforcement) | **Not asked here.** They refuse more and let in nothing, on a protected path |
| A change to an anchor's words, a weakened or removed gate | **None.** The engine asking a keychain, or `QProcess` let back in, would be one, and neither is proposed |

## The implementing tasks, in order

None is queued here.

1. **The day, and the refusal of a path inside the repository.**
   - **Owns:** `crates/boundary/`; `crates/corpus/src/` and
     `crates/corpus/tests/`, where the pass tool's check on a path and its
     rule for the day come to stand once in the library and the tool calls
     them there; a test file of its own under `shell/tests/`;
     `shell/tests/test_boundary_surface.py`; and `docs/adr/README.md`, for
     the rows this record calls for.
   - **Exclusive:** no. **Protected:** none.
   - It goes after the shell record's task 2 (queued as M7-34), which owns
     the same folders and makes the first operation that is handed a path.
2. **The shell's places.**
   - **Owns:** one Python file under `shell/vfi_shell/` and its test under
     `shell/tests/`, and `docs/layout.md` for the `vfi-data/` row.
   - **Exclusive:** no. **Protected:** none.
   - It goes after the views record's task 1, the frame, which owns
     `shell/vfi_shell/` whole.
3. **What the window holds while it is open.**
   - **Owns:** one Python file for the object that holds the key and the
     declaration, one QML file for the two fields, and their tests.
   - **Exclusive:** no. **Protected:** none.
   - It goes after the views record's task 1, which makes "a field" among
     the shell's shared items.
4. **Conditions on the shell record's task 5, the pass.** No new task. The
   operation takes the declaration as text; makes `vfi-data/` and `kept/`
   where it is told to make a store; and is handed five paths.
5. **Conditions on the shell record's task 5, the shortlist.** No new task.
   The operation takes the key as text, or no key; the declaration; the
   spent record's path; and a valuation date. The key has "a file of its
   own" in the crate. That task is exclusive and labelled already, for its
   edge.

**The order against the other two records' tasks.**

| Before | What must be merged |
| :--- | :--- |
| View 1 or view 2 is joined to a real store (the views record's tasks 3 and 6, over the shell record's tasks 2 and 3) | Tasks 1 and 2 here. Until then "a test hands them" |
| View 5 runs a pass (the views record's task 7, first half) | Tasks 1 to 3 here, and item 4 within the shell record's task 5 |
| View 6 asks a price (its second half) | The same, and item 5 |
| Views 3 and 4 (the views record's tasks 4 and 5, over the shell record's task 4) | Nothing here, but that view 4 shows the day once task 1 is merged |

Tasks 2 and 3 here own different files and can run beside one another. Task
1 is not in flight with any task that owns `crates/boundary/` or
`crates/corpus/src/`.

**Only on another answer:**

- **The system's store.** One task that owns `scripts/gates.sh`,
  `shell/pyproject.toml`, `shell/requirements.lock` and the shell's file
  that asks the store. **Exclusive, and labelled by the owner.** Before it
  the owner settles how a run installs the packages, as for ADR-001's task
  1.
- **A file of the shell's own.** One task that owns the file's Python and
  its test. Not exclusive, nothing protected.

## For the owner

This decides three things you will meet: what you type when you open the
tool, where your price key is while the tool is closed, and where the tool
looks for its saved data. The short of it: **as proposed, the window
remembers nothing.** It asks for your key only when you ask for prices,
forgets it when you close it, and always looks for its data in one folder.

**What you would do, as proposed.** *Every name, folder and key in this
telling is invented, or is the project's own name for a folder.*

*On a computer that has never run the tool:*

1. You open the tool. The list says, in words, that there is no saved data
   yet, and points you to the update.
2. You press the button that starts the first update. A field asks who is
   asking, because the SEC wants every program to say. You type *an
   invented* `Example Person person@example.invalid` and press Enter.
3. The tool makes a folder named `vfi-data` beside the project's folder and
   saves everything there. The update takes hours, and the other screens
   stay usable.
4. The list appears.

*On your computer today,* the folder is already there with your data. You
open the tool and the list appears. Nothing is asked.

*Each time after:*

- **To look at the list or a company:** nothing to type.
- **To run an update:** your name and email, once after opening.
- **To fetch prices:** your name and email if you have not typed them since
  opening, and your key. You paste *an invented* `EXAMPLE-KEY-0000`. The
  field shows dots.
- **When you close the window,** both are forgotten.

**Your key, under each way.**

| | What you do | Where your key sits while the tool is closed | What else on your computer could read it there | What it costs |
| :--- | :--- | :--- | :--- | :--- |
| **Typed when you ask for prices** (recommended) | Paste it once each time you open the tool and want prices | The tool has no copy. It is wherever you keep it now | Nothing, since there is nothing. While you paste, it passes through the clipboard | A paste each time. Nothing to install, and none of the project's safety lists changes |
| **Kept by your Mac's keychain,** where the Mac keeps passwords | Paste it once, ever | In your keychain, which your Mac encrypts and unlocks with your login password | The Mac decides which programs may read each item. But the tool is, to the Mac, a Python program, and the library's own makers say any other program run by that same Python can read the key without the Mac asking you | At least five more free libraries from outside, added to the window's two safety lists. Only you can widen those, in one piece of work run alone with your signature |
| **Kept in a small file by the window** | Paste it once, ever | In an ordinary file in your home folder, readable as text | Any program you run, without asking. A backup or a synced folder would copy it | Nothing to install. It is the weakest protection of the three |

**Recommendation: typed, for now.** Your key is then nowhere the tool can
leak it from, and nothing has to be added or loosened to do it. The keychain
is the better home once the tool is a program of its own, with its own name
to the Mac. That waits on packing the tool, which your earlier answer put
off until someone else is to use it. If pasting proves tiresome before then,
the keychain is the next choice, and its cost is known.

**Questions for you.** The first four are plain choices. The last three ask
how your own rules are to be read.

1. **Where should your price key be while the tool is closed?**
   *Recommendation: nowhere. You paste it when you first ask for prices
   after opening.*
   - *Typed:* as the first row of the table.
   - *The keychain:* as the second row. It needs a yes to question 7.
   - *A file:* as the third row. It needs a no to question 5, and is not
     recommended.
2. **And your name and email for the SEC?** *Recommendation: typed once each
   time you open the tool and start an update or ask for prices.* It is what
   you do today in the terminal.
   - *Typed:* nothing is saved anywhere.
   - *Kept:* in the keychain or a file, with what that row of the table
     costs. A file would hold your name and email as plain text. They are no
     secret from the SEC, but the project has kept them out of every file so
     far.
3. **Is one fixed folder enough for the tool's saved data: `vfi-data`,
   beside the project's folder, where your data already is?**
   *Recommendation: yes.*
   - *Yes:* nothing to choose and nothing to remember. The tool looks there
     and nowhere else.
   - *No, I want to choose the folder:* the window must then be told the
     folder each time it opens, or keep it in a small file of its own, which
     needs a no to question 5.
4. **Should the measures and weights you choose be remembered when you close
   the tool?** You answered "not in this version" before, to be asked again
   here. *Recommendation: still not in this version.*
   - **Is it the same thing as keeping a key or a folder?** In one way yes:
     each would be the window writing a small file of its own, and each
     needs the same answer to question 5. In another way no. A key is a
     secret, and a folder is only where things are. Your measures and
     weights are part of how a list is worked out. Kept ones would be handed
     to the engine each time, exactly as ones you had just set, so no rule
     about the working-out changes. But the tool would then open on your
     choices and not on the preset, and would have to say so on the screen.
   - *Not kept:* the tool opens on the preset each time, and you set your
     choices again. Nothing to build.
   - *Kept:* convenient. One piece of work, and a no to question 5. A choice
     saved under an older version of the tool may name a measure the newer
     one no longer has; the engine would refuse it in words, and the tool
     would open on the preset.
5. **Your rule says "Local persistence, written only by the engine." Does
   that forbid the window writing a small file of its own, which holds no
   company's data: a folder's place, or your choices?** *Recommendation:
   yes, it forbids it, in this version.* Nothing proposed here needs such a
   file.
   - *Yes, it forbids it:* the window writes nothing, ever. The rule stays
     as plain as its words. Questions 3 and 4 must then be answered as
     recommended.
   - *No, the rule is about the tool's data and not about notes of your
     preferences:* the window may keep one small file. It is one more place
     on your computer where something of yours is written, and no automatic
     check reads what the window puts in it.
6. **Your rule says "The engine holds no per-user state." While the window
   is open it holds your key, your name and your choices, and hands them to
   the engine with each request. Is it right that these are the window's,
   and that the engine is only handed them and keeps none?**
   *Recommendation: yes.* The same rule goes on: "Every operation takes its
   inputs explicitly."
   - *Yes:* everything here works as described.
   - *No, anything about one person that reaches the engine is such state:*
     then nothing you type could reach the engine, your settings included,
     and the rule's words would have to change. That would be a decision of
     its own, and is not proposed.
7. **Your rule says "Secrets live in the shell, never the engine", and "Key
   storage is the shell's job". If the key were kept by your Mac's keychain,
   which is a program of Apple's that the window asks, is it still "in the
   shell"?** *Recommendation: yes.* The rule draws its line between the
   window and the engine, and the keychain is on the window's side of it:
   the engine never learns where the key came from. It matters only if
   question 1 is answered with the keychain, now or later.
   - *Yes:* the keychain stays open as a later choice.
   - *No:* the keychain is closed to this tool for good. Typing, or a file,
     are what remain.

### For the decider

1. **Is the day rightly the engine's to read, through one operation of
   `vfi-boundary`?** Recommended: yes. The rule for which day it is stands
   once, where the pass tool's stands. If not, the shell reads it from
   `PySide6.QtCore`, and the rule stands in Python.
2. **May the operation that starts the first pass make `vfi-data/` and
   `kept/`?** Recommended: yes. The two sentences of the pass and kept
   records are of the development tool, which still makes no folder. If the
   decider reads them as superseded in part, they are Structural and the
   decider's. If the answer is no, the person makes both by hand and the
   view says, in the engine's words, which is missing.
3. **Is a path inside the repository refused for reading as well as for
   writing?** Recommended: yes. A store that came to stand there is then
   not used quietly.
4. **Is the spent record's place decided here, as `vfi-data/spent`?**
   Recommended: yes. The allowance record gives the folder and no name.
5. **Does the shell record's "no environment and no file" stand untouched?**
   Recommended: yes, as proposed. It is touched only by a file for the key.
6. **Should the names in Enforcement be added to the shell's gate,** with
   the additions the views record and the shorter-form record already name
   for the task that next opens it? Recommended: yes. They hold that the shell
   writes no file, where today only review does.
7. **Is the number of a run to carry on rightly left to the shell record's
   task 5?** Recommended: yes, with the one thing fixed: not a file of the
   shell's.
8. **For the planner:** task 1 here shares its folders with M7-34 and with
   the shell record's task 3, and is in flight with neither.

## Consequences

**Easier:**

- No secret of the owner's is at rest anywhere the tool put it.
- Nothing is installed, and no list is widened.
- The shell has no file to keep in step, to move between versions or to
  explain to a person.
- "Local persistence, written only by the engine" needs no reading: it is
  true as written.
- Views 1 and 2 can be joined to the owner's store with nothing asked of the
  owner.

**Harder:**

- A paste of the key each time prices are wanted, and the declaration typed
  each time an update is run.
- The key passes through the clipboard at each paste, where one paste, ever,
  would pass it once.
- The data folder cannot be moved or renamed without the tool losing it.
- The convention speaks of a repository. A tool packed as an application has
  none, so the record on packing must replace it, most likely with the place
  Qt names for an application's data, "~/Library/Application
  Support/<APPNAME>" [Q2]. *Inferred.*
- A run stopped by closing the window can be carried on only if the engine
  can be asked its number.

**Expensive to reverse:** nothing. Keeping something later adds a file or a
store and moves nothing that exists. The names inside `vfi-data/` are the
owner's already.

## Enforcement

It applies the invariants quoted and anchor 1, and edits none.

**Which gate reads what,** by `scripts/gates.sh` as main holds it.

| Gate | Reads | Of this Decision |
| :--- | :--- | :--- |
| `secrets` | Every Rust file of every crate but analyze; in a crate that lists PyO3, also the names that bring a module of Python's in | That `vfi-boundary` reads no environment variable, finds no home folder and starts no process; that the file naming `ApiKey` names no file and no path; and that the crate brings no Python module in. So the key reaches the engine "only as a parameter". **It reads no Python,** and so nothing of what the shell does with the key under any of the three ways |
| `shell_packages` | The manifest and the lock, against a list of two | That nothing is installed for a keychain or for anything else |
| `shell_imports` | The imports of each Python file under `shell/` | That the shell imports no `keyring`, `subprocess`, `ctypes`, `os`, `pathlib`, `getpass` or `logging`. It does not read for `open`, `print`, or a class of `PySide6.QtCore` other than `QProcess` |
| `shell_qml` | Each QML file's imports, against a list of two | That no view uses the QML `Settings` item or the system's folder window, both off the list |
| `deps` | The crate's edges | That none of this adds one |
| `tests` | The Rust tests | The check on a path and the rule for the day, where they stand in `vfi-corpus`'s library |
| `shell_tests` | Runs each test with no screen | What follows |

**What the crate gains, and what `secrets` reads of it.** One operation for
the day; a refusal; the making of two folders; and, with the shortlist, one
file that names `ApiKey`, which the shell record already gives it. That file
"becomes one of the key's places, where a path or a file may not be named",
so the operation's paths are taken in another file. **The key is handed as
plain text and never as an object.** The gate's own words on what it cannot
see: "a Python object the shell hands in and the crate then asks for an
attribute or calls, by which Python's own builtins can be reached with no
module named."

**What `secrets` would miss, way by way.**

- *The system's store:* everything. The package is Python's, and the gate's
  `keychain` group is read in Cargo's manifests alone.
- *A file of the shell's:* everything. It is the gap the key record names,
  "a key read from a file outside the key's places and handed in", with the
  shell as the reader.
- *Typed:* nothing at rest, since nothing is at rest. What is left is under
  "What no gate sees".

**What a test under `shell/tests/` can hold, with no screen and no real
secret.** Each over an invented key and an invented declaration, with the
imports the shell's list allows. That Qt behaves under `offscreen` as on a
screen is *inferred*, as the views record has it.

- An invented key typed into the field reaches a stand-in operation's
  argument character for character, and reaches nothing else the test can
  read: no model's role and no property a view reads.
- The field's `echoMode` is `TextInput.Password`, the text it shows is not
  the key, and the field is empty once the key is taken.
- With no key typed, the operation is handed no key, and the view shows the
  sentence the catalogue gives for `no_key`.
- Nothing printed while a key and a declaration are typed and handed holds
  either: the test stands in for where the shell's Python prints.
- The five paths are the convention's: four in a folder named `vfi-data`
  that is beside the repository and not inside it, and the registry inside
  it. The test reads the paths as text and opens nothing at them. **No test
  opens the convention's own place.**
- A model handed other paths hands those on, and not the convention's.
- No Python file under `shell/vfi_shell/` names `open`, `QSettings`,
  `QSaveFile`, `QFile`, `QDir`, `QStandardPaths`, `QLockFile` or
  `QProcessEnvironment`: the test reads each file as text, as the views
  record's test reads QML for a colour.
- Over the module: an operation handed a store's place inside the
  repository refuses, in the engine's words, and makes nothing there; and
  the day comes back as a full date.

**What the task that next opens the gate for the shell could add.** Named,
not queued. Beside the lists of the views and shorter-form records: in
Python, the names of the test before the last, refused under
`shell/vfi_shell/` as `QProcess` is refused everywhere. Each refuses more
and lets in nothing. It is on a protected path, so that task is exclusive
and the owner labels it.

**What no gate sees.**

- **A key written to a log or shown in full.** `print` is no import. A test
  sees only what it stands in for, and a field set to show its text is a
  line of QML that no gate reads. Review.
- **A key left in a variable after the call that used it.** As proposed it
  is held on purpose until the window closes. That it cannot be wiped
  sooner is *inferred* from two sentences of Python's own:
  "Strings are immutable" [Y2], and "Objects are never explicitly destroyed;
  however, when they become unreachable they may be garbage-collected. An
  implementation is allowed to postpone garbage collection or omit it
  altogether" [Y1]. How many copies Qt keeps of a text typed into a field is
  *unread*.
- **A path typed that points inside the repository.** As proposed no path
  is typed. The engine's refusal in item 6 is a test's to hold, and no
  gate's. The module knows the repository it was built from; a shell
  started from another checkout works its paths out from its own. Where the
  two differ, the engine's answer is all that says so.
- **The clipboard,** and whatever else the person pasted the key from.
- **A key or a declaration in a report the system writes when a program
  ends badly,** or in a picture of the screen. *Inferred.*
- **The environment, read through `QProcessEnvironment`,** until the gate
  refuses the name.
- **That `vfi-data` is the folder beside the repository and holds the
  owner's store,** that it is not backed up or synced elsewhere, and the
  disk's free space. The pass record has the same gaps.
- **Two windows on one store.** The journal's lock is the engine's, and the
  pass record's gap for two writers on one store stands.
- **That a declaration typed is a true one.** The SEC.

## Sources

Opened on 2026-12-29, each as the page's own text, and each quotation found
in it. No request named this project, its owner or anything of theirs.

**Qt**

- [Q1] <https://doc.qt.io/qt-6/qsettings.html>
- [Q2] <https://doc.qt.io/qt-6/qstandardpaths.html>
- [Q3] <https://doc.qt.io/qt-6/qsavefile.html>
- [Q4] <https://doc.qt.io/qt-6/qfiledevice.html>, `setPermissions`
- [Q5] <https://doc.qt.io/qt-6/qtcore-module.html>
- [Q6] <https://doc.qt.io/qt-6/qml-qtquick-textinput.html>
- [Q7] <https://doc.qt.io/qt-6/qurl.html>
- [Q8] <https://doc.qt.io/qt-6/qdatetime.html>
- [Q9] <https://doc.qt.io/qt-6/qprocessenvironment.html>
- [Q10] <https://doc.qt.io/qt-6/qml-qtquick-dialogs-folderdialog.html>
- [Q11] <https://doc.qt.io/qt-6/qml-qtquick-droparea.html>;
  <https://doc.qt.io/qt-6/qml-qtquick-dragevent.html>
- [Q12] <https://doc.qt.io/qt-6/qml-qtcore-settings.html>
- [S1] PySide6's own list of the classes of `PySide6.QtCore`,
  <https://doc.qt.io/qtforpython-6/PySide6/QtCore/index.html>, and its pages
  for `QSettings`, `QStandardPaths`, `QSaveFile` and `QProcessEnvironment`
  under the same address

**Python**

- [Y1] <https://docs.python.org/3/reference/datamodel.html>
- [Y2] <https://docs.python.org/3/library/stdtypes.html>
- [Y3] <https://docs.python.org/3/library/os.html>
- [Y4] <https://docs.python.org/3/library/functions.html>

**A system's store of secrets**

- [K1] Apple, *Keychain data protection*, published 2024-12-19,
  <https://support.apple.com/guide/security/keychain-data-protection-secb0694df1a/web>
- [K2] Apple, *If you're asked for access to your keychain on Mac*,
  <https://support.apple.com/guide/keychain-access/if-youre-asked-for-access-to-your-keychain-kyca1243/mac>
- [K3] Apple, *About your keychain password*,
  <https://support.apple.com/guide/keychain-access/about-your-keychain-password-mchlp1086/mac>
- [P1] The package index's entry for `keyring`, with the library's own
  description and what it requires, <https://pypi.org/pypi/keyring/json>
- [P2] The same for `jaraco.classes`, `jaraco.functools` and
  `jaraco.context`, under `https://pypi.org/pypi/<name>/json`
- [P3] `keyring/backends/macOS/api.py` at the tag `v25.7.0`,
  <https://raw.githubusercontent.com/jaraco/keyring/v25.7.0/keyring/backends/macOS/api.py>
- [P4] <https://raw.githubusercontent.com/frankosterfeld/qtkeychain/main/ReadMe.md>

**Opened, and nothing taken from them:** Qt's pages for `QFile`, `QDir`,
`QDate`, `QLockFile`, `QCoreApplication`, the QML `StandardPaths` item, Qt
Quick Dialogs, and its two pages on the environment; Python's page for
`sys`; Apple's *What is Keychain Access on Mac?*, *If your Mac keeps asking
for your keychain password* and *If a Mac app you've already trusted asks
for keychain access*; and the index's entries for `more-itertools` and
`backports.tarfile`.

**No page could not be opened.**

**Unread, and so not stated:**

- Any page of Apple's for a programmer, on how a program is given or
  refused a keychain item. What is said above of other programs is the
  library's sentence [P1] and Apple's general one [K1].
- Whether the Mac shows its dialog to a Python program that asks for an
  item another program made.
- That a tool packed and signed as an application of its own is told apart
  from other programs by the keychain. The recommendation leans on it as
  likely, and the record that packs the tool must read it.
- The stores of Linux and of Windows. The library's own page says of each:
  "No analysis has been performed" [P1].
- What `SecretStorage`, `jeepney`, `pywin32-ctypes` and `importlib_metadata`
  require, and so the full count of packages the lock would gain.
- Whether a binding of QtKeychain for Python exists.
- How a backup or a synced folder treats a file under the home folder.

**Inferred, not read or run:** each statement marked so above. The chief
ones: that any program a person runs can read a file that person can read;
that another program can read the clipboard; that working a path out with
`QUrl` reads no disk; and that a packed tool would keep its data where Qt
names.

**Not checked, and needed by an implementing task:**

- That a `TextInput` reports its `echoMode` and the text it shows under
  `offscreen`.
- That a test can stand in for where Python prints with the imports the
  shell's list allows.
- That the pass tool's check on a path and its rule for the day move into
  the library with no test of the tool changing what it holds.
- How a test under `shell/tests/` comes by a folder to hand an operation.
  M7-34 settles that for a store and a journal.

## Decision review

By the decider, not the proposer.

- **Authority:** the owner's for where the owner's key, name and email are
  kept and for the plain choices (questions 1 to 4), and for each reading of
  `ANCHORS.md` (5 to 7); the decider's for the rest, which is Routine and
  Structural. The owner answered the seven questions in the session on
  2026-12-29, "accept all", to the decider's recommendation on each, which
  was the record's. This review is merged by the owner, and that merge is
  the signature on the readings.
- **The owner's answers:**
  1. **Typed.** The key is nowhere while the tool is closed. It is pasted
     when prices are first asked after the window opens.
  2. **Typed,** once after each opening, when an update is started or prices
     are asked.
  3. **Yes.** One fixed folder, `vfi-data` beside the repository.
  4. **Still not in this version.** The tool opens on the preset each time.
  5. **Yes, it forbids it, in this version.** "Local persistence, written
     only by the engine" is read so that the shell writes no file of its
     own, whatever the file would hold.
  6. **Yes.** What the window holds while it is open is the window's. The
     engine is handed it with each request and keeps none. "The engine holds
     no per-user state" is read so.
  7. **Yes.** A key kept by the system's store of secrets, which the shell
     asks, is still "in the shell". Nothing is built on this reading now: it
     keeps that way open as a later choice, which is then Constitutional for
     the packages and the import it needs, and the owner's.
- **The decider's answers:**
  1. **Yes.** The day is the engine's to read, through one operation of
     `vfi-boundary`, by the rule `vfi-corpus` already reads the clock under.
     The shell reads no clock for it. Analyze is handed the day as text, as
     it is today, and still reads none.
  2. **Yes.** The operation that starts the first pass may make `vfi-data/`
     and `kept/`, those two and no folder above them, and only at the places
     the convention gives. The pass record's "The person makes the folder
     once. The tool makes no folder." stands for the tool a person runs by
     hand, which goes on making none. Nothing is superseded.
  3. **Yes.** A path inside the repository is refused for reading as for
     writing.
  4. **Yes.** The spent record stands at `vfi-data/spent`.
  5. **Yes.** The shell record's "no environment and no file" stands
     untouched.
  6. **Yes.** The names in Enforcement go to the task that next opens the
     shell's gate, with those the views record, the shorter-form record and
     the review of #608 name for it. That task opens a protected path and
     waits for the owner's label.
  7. **Yes.** The number of a run to carry on is left to the shell record's
     task 5, with the one thing fixed: it is not kept in a file of the
     shell's.
  8. **For the planner:** M7-34 is merged, so task 1 here waits only on not
     being in flight with a task that owns `crates/boundary/` or
     `crates/corpus/src/`.
- **Conditions on the tasks:**
  - **Task 1.** The check on a path stands once, in `vfi-corpus`'s library,
    and the pass tool calls it there. What the tool refuses and the words it
    refuses in do not change, and its tests pass as they stand. Every test
    of an operation hands it paths outside the repository, as those of
    M7-34 do.
  - **Task 3, and the shell record's task 5.** A test hands an invented key
    and an invented declaration, and looks for each in everything the module
    hands back, in every refusal's words and in what is printed. Neither is
    found. A refusal names that a key or a declaration was refused, and
    never repeats it.
  - **The refusal of a path inside the repository** rests on where the
    engine was built from. It is asked again by the record on packing the
    tool, when the engine no longer stands in a repository.
- **Checked:**
  - **The Context, the three ways weighed, the Decision, the tier, the
    tasks, both lists of questions and Consequences** were read whole, and
    the head of Enforcement.
  - **What it says of the shell's gates** was read against
    `scripts/gates.sh`: the list of two packages, the list of imports, and
    `QProcess` refused by name.
  - **The five sentences of `ANCHORS.md`** the owner's questions quote stand
    there as quoted.
  - **Three facts the decider's answers rest on,** each in the file: the
    pass tool's check on a path stands in `crates/corpus/src/bin/pass.rs`
    and not yet in the library; `vfi-corpus`'s library reads the clock
    today; the allowance record names no place for the spent record.
  - **Not checked:** no outside page was opened, Qt's or Apple's, so what
    the record says of the system's store of secrets rests on the worker's
    reading. Nothing in what is accepted is built on it. No gate or test was
    run, the record changing no code.
- **Verdict and why:** accepted as proposed. It is the one way that adds no
  package, no import and no file, so nothing is loosened to keep a secret,
  and the key is nowhere the tool could leak it from while it is closed.
  Each thing left out can be added later without undoing this: the system's
  store by question 7's reading, a remembered choice by a later answer to
  question 5. The cost is the owner's: the key is pasted each time prices
  are wanted after opening, and the name and email typed.
- **What would have changed it:** a way of typing the key that needed an
  import off the shell's list, or a gate loosened; a finding that the shell
  must keep something between runs for an operation to work, which the run
  number came nearest to and does not need; the owner choosing the system's
  store now, which would have made this Constitutional and put a task on the
  gates before any other; or another reading of any of those sentences of
  `ANCHORS.md`.
