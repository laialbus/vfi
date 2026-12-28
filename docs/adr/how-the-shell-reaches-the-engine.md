# The shell reaches the engine through one Python module, built from a new crate, `vfi-boundary`, that offers named operations and hands back finished text; a long operation is a job the shell polls, and a row's name comes from the filer ledger

- **Status:** Accepted
- **Authority:** Constitutional for the new crate's six edges, and for the
  readings of `ANCHORS.md`, both the owner's; Structural for the rest (see
  "The tier, part by part")
- **Proposed:** 2026-12-28, by `M7-16`
- **Decided:** 2026-12-28, by the owner for the edges and the readings of
  `ANCHORS.md`, and by the decider for the rest
- **Touches:** a new interface between the engine and the shell; a new crate
  that is no stage, with its row in `docs/layout.md` and six lines in
  `allowed_edges`; a new dependency, PyO3; the filer ledger, by a new consumer,
  which `filer-decision-ledger.md` puts behind "an ADR of its own". No
  anchor's words, contract, schema, setting or metric moves. Nothing is
  implemented.

  **Superseded in part:**
  - `who-runs-the-corpus-pass-and-writes-to-store.md`, of `vfi-corpus`: "and
    nothing depends on it at all." `vfi-boundary` will. The first half of that
    sentence, "No stage depends on it", stands.
  - `docs/layout.md`, of `corpus`: "and nothing depends on it", and of the
    crates that are no stage: "There are four today". There are five.

  **Checked and left standing:** `docs/layout.md`, of `jobs`: "no stage
  depends on it and it depends on none", since the new crate is no stage; the
  manifest of `vfi-corpus`: "`vfi-jobs` never enters"; the corpus record's "No
  edge to `vfi-jobs`", which is of `vfi-corpus`; and "none keeps anything
  between calls", of that crate's calls. The comments in `scripts/gates.sh` and
  `crates/corpus/src/lib.rs` that say nothing depends on `vfi-corpus` are
  corrected by task 1.

## Context

This is the first row of "What this leaves to later records" in
`gui-toolkit.md` (ADR-001), and its task 3: "**The record on how the shell
reaches the engine.** Owns one file in `docs/adr/`." That row asks for
"progress readable from a timer without waiting; the list handed over whole and
ready to show; no call that holds Python's lock for long", and says the
decision would be "a new interface; a new crate if a module; a versioned
contract if a process".

**Fixed, and not reopened.**

- ADR-001 and its review: PySide6 with Qt Quick, and "Python holds every model
  and every call to the engine, and QML holds layout, look and motion alone."
- Anchor 1: "All data work and computation live in the compiled Rust engine.
  The Python shell only displays what the engine produces. The shell holds no
  analysis logic and never touches raw filings — it reads engine output and
  nothing else." Enforced by: "the shell has no dependency path to filings or
  computation code. Any numeric or analytic logic found in the shell is a
  review-blocking defect."
- Anchor 3: "Every boundary between stages is a typed, versioned contract."
  This record reads the shell as no stage, and asks (question 3).
- Anchor 6: "Every number the user sees comes from the analyze stage."
- "Local desktop application. No web, no separate server to run"; "Local
  persistence, written only by the engine"; "Secrets live in the shell, never
  the engine", with "The engine receives an API key as a parameter"; "The
  engine holds no per-user state", with "Every operation takes its inputs
  explicitly"; "Storage sits behind an interface"; and "Adding a second
  consumer to a component that has no such interface requires an ADR first."

**The ranking's record,**
`what-a-ranking-over-the-whole-corpus-costs-and-what-the-landing-view-is-handed.md`,
is **Accepted** on main at `ee6315a`. From it: over an invented store at the
corpus's size, a first list in 3.6 s or less and a later one in 1.7 s or less,
once its two tasks are built; "`rank_stored` keeps its signature and its
answer"; "Whoever calls it for a view runs it as a job of `vfi-jobs`"; and an
answer of 2,643,299 characters. Its review holds one point for the owner:
whether store may be handed a function that analyze defines. **Nothing here
rests on that point.** Either form sits beneath `rank_stored`.

### What the shell asks, line by line

"Offered" is what the code has at `ee6315a`. "Missing" is named, not designed.
"Long" means longer than a view may wait.

| M7's line, quoted | Offered: in, and back | Long? | Missing |
| :--- | :--- | :--- | :--- |
| "The landing view is a ranked list over the full corpus, and scrolling stays smooth at that size." | `LocalStore::open` (`crates/store/src/local.rs`): a path; a store. `rank_stored` (`crates/corpus/src/lib.rs`): the store and a `Request`; `rank::Answer` or `Unranked`. `default_composite` (`crates/analyze/src/settings/`): the preset criteria. `rank::table`: which metrics may rank | Yes, seconds | **A row's name.** The `Premises` a `Request` must carry: today they are read off some held filer, by code private to `pass.rs`. Progress within a ranking, or a stop midway |
| "Selecting a company opens statements, trends, scores, valuation, and dividend safety." | `Reads::read`: a CIK; the filer's `HandOver`, with its history, prices, premises and every metric at every period, and when it was written | No: 7 ms for an invented filer of 144 periods | Which of a company's periods are its years, for a trend. Analyze's year test is private, and the shell may not write its own. Which metrics make up "dividend safety" |
| "No long operation ever blocks the interface." | `vfi_jobs::start` (`crates/jobs/src/lib.rs`) and `Running`'s `steps`, `stop`, `is_finished`, `wait` | | `steps` is one number, and a pass tells a step and a count |
| "Absent data is shown as absence, with the reason." | In the answer, `Apart` and its `Why`, by name. In the hand-over, each reason in full | No | Words for a reason. In the answer, which condition a `declined` metric met |
| "Every figure can explain itself in plain words: […]" | `metric_names`. Each metric's `Entry` in `crates/analyze/src/metrics/mod.rs` holds a meaning, a unit and conditions, and is private: "the catalogue that reads the rest is not built yet" | No | That catalogue, the settings' one, and the words themselves. **Whether the words are kept in the engine or the shell decides whether they cross. It is left open here** |
| "The shell contains no analysis logic." | Everything above comes back finished | | See "A figure of 34 digits" |
| "The look follows the Chadō aesthetic: […]" | Nothing is asked of the engine | | |

The planner's reading was right as far as it went. The missing column adds to
it.

**What M7's first words imply and no line states.** "All user interaction is
graphical. The command line is for development only." Read whole, two more
operations belong to the window. Whether either is M7's is question 5's.

- **A pass started, stopped and carried on.** Offered: `pass` takes EDGAR's
  `Egress` with the declaration, the ledger, the store, the registry's path,
  the settings, the `Run`, a calendar, a `stopping` and a `progress`. It takes
  hours. Of this way it asks a job whose handle also names the step, the
  declaration as an argument, and one writer to the journal. Missing: the lock on the journal, the checks on paths and the keeping
  of documents are private to `crates/corpus/src/bin/pass.rs`, and the
  declaration comes from a prompt.
- **A shortlist valued with the key.** Offered: `value_shortlist` takes at most
  ten CIKs and a `PriceRequest` that holds the key. A price can wait its turn,
  so it is long. Of this way it asks a job, the key as an
  argument, and a seventh edge. Missing: progress of any kind.

**A figure of 34 digits.** Analyze writes up to 34 significant digits.
`how-analyze-computes-and-writes-a-figure.md` has "The shell shows a figure as
written. A shorter display is a rounding, and anchor 1 keeps rounding out of the
shell", and leaves a shorter form, and a percentage, to "the shell-boundary
record under a method version". **This record does not decide it.** It is a
question of analysis and not of how a call crosses. Until a record of its own
decides it, a list would show each figure at full length (decider's question
3).

### Where a company's name is

The review of the ranking's record puts this here: "A row has no name."

- **Not in the answer, the store or any contract.** `rank::Answer`, `Held`, the
  `filer` table and the hand-over each name a filer by its CIK alone.
- **In EDGAR's list of tickers,** the seed list, which only fetch reads
  (`seed_set`). Each entry has a CIK, a ticker and a title.
- **In the filer ledger, the pass's journal.** The seed step records each filer
  `seen_as` its ticker and `named` its title
  (`crates/fetch/src/funnel/seed.rs`). Every later verdict copies the filer
  whole, `stored` among them (`crates/corpus/src/stored.rs`). A filer listed
  under several tickers keeps the first.

`FilerLedger::verdicts` gives a CIK's records, and `Record::filer` the name and
ticker. The code needs no change to answer. Over an invented journal of 79,400
records in 28 MB, opening it took 0.05 s and reading the latest name of 5,028
filers 0.10 s. The size of the owner's journal is not known here.

### What was tried

A throwaway outside the repository, removed since. An Apple M5 with 10 cores,
macOS 27.3, release builds, a load near 2.3, Python 3.12.13 unless said. **The
engine code was real and every company in it invented:** `vfi-analyze`'s `rank`
over 5,028 filers of one year each, 3,158 scored and 1,870 apart, figures of 34
digits, a name and ticker added to each. One such ranking took about 1.5 s.
Python's main thread, or a second one, stood in for the window's timer.

| | A module (PyO3 0.30.1) | A standing process | A process per list | A C library through `ctypes` |
| :--- | :--- | :--- | :--- | :--- |
| Is another Python thread held up for a 1.5 s call? | Held for the whole 1.5 s, unless the call lets the lock go; then 8 ms at most | Nothing runs in Python | Nothing runs in Python | 8 ms at most |
| The whole list, ready in Python | 2.7 ms, worst 3.2, as lists of text | 5.3 ms, worst 5.7: 3.0 to write and carry, the rest to read back | About 1.6 s, nearly all of it the ranking | 1.7 MB of JSON, then 2.1 ms to read back |
| Bytes | 4.7 MB held in Python | 1,701,378 carried, then as the first | the same | the same |
| Polling a job on one thread | 200 polls 10 ms apart, each under 0.01 ms | Not tried: messages | Not tried | Not tried |
| The engine panics | An exception the crate can turn into a state | Not tried | Not tried | Python ends |
| The engine aborts | **Python ends, and the window with it** | The process ends with code −6, and Python goes on | as the standing one | Python ends |

The 5 ms sleep between ticks is inside the 8 ms.

**Not tried:** any of it under Qt, on Linux, over a real store, or with a real
pass or price; `maturin`; and progress, a stop or a refusal sent as messages
between two processes.

## Decision

**The shell reaches the engine through one Python module, `vfi_boundary`,
built with PyO3 from one new crate, `crates/boundary/`, package
`vfi-boundary`.** The crate sits above `vfi-corpus`, and nothing depends on it
but the shell. The shell imports no other piece of the engine.

1. **It offers operations, and no piece of one.** Each is a whole thing a view
   asks: make the list, open a company, read the catalogues. It exposes no
   stage, no store, no query and no function that takes two figures. It
   computes nothing: it calls, joins by CIK, and hands over.
2. **What it hands over is finished and plain:** text, whole numbers that count
   or place, true or false, and lists and named records of these. A figure is
   the characters analyze wrote, never a Python number. An absence is its
   reason, never an empty text.
3. **Anything that ranks, reads the network or writes is a job.** Starting one
   returns at once with a handle over `vfi_jobs::Running`. A short read may be
   a plain call.
4. **The list comes over whole, once,** with each row's name, when its job is
   taken. No cell asks the engine for anything.
5. **It keeps nothing between calls.** Every operation is handed the paths, the
   date, the settings, the request and, where it needs one, the key.
6. **A row's name and ticker come from the filer ledger,** through
   `FilerLedger::verdicts`, from the filer's latest record that has them. They
   are shown as EDGAR's list had them when that pass ran. A filer with none
   shows its CIK and says that no name is held. No contract or schema moves.
7. **It is built for Python's stable interface** (`abi3-py310`), and pinned.

**If the owner answers question 1 no,** the engine is a process the shell starts
and speaks to while the window is open. The operations, the plain values, the
jobs and the names stay as above. What changes is under "A standing process"
below: messages, a contract under `contracts/`, and question 2 to be answered
yes.

### How it meets ADR-001's three

- **"progress readable from a timer without waiting":** `steps` and
  `is_finished` read one shared number and ask whether a thread has ended. 200
  polls took under 0.01 ms each while a job ran.
- **"the list handed over whole and ready to show":** one call hands over all
  5,028 rows as text in about 3 ms. ADR-001: "The text must therefore be in
  memory before the scroll, and never fetched from the engine per cell."
- **"no call that holds Python's lock for long":** Python's page has "only a
  thread that holds the GIL may operate on Python objects or invoke Python's C
  API", and says that letting it go is "useful […] over long-running native
  code" [Y1]. A job runs on a thread that never holds it. A plain call that
  touches the disk lets it go with PyO3's `detach` [B1]. What holds it is the
  turning of rows into Python objects: about 3 ms, once a list. That is over
  the "couple of milliseconds per frame" ADR-001 quotes, so a frame may come
  late when a list lands. It is not while scrolling. The time Qt itself takes
  to show the rows was not measured here.

### The four calls of `Running`, on the Python side

| In Rust | In Python |
| :--- | :--- |
| `start` | The operation itself, returning a handle at once |
| `steps`, `is_finished` | The same, read by a timer. For a pass the handle also names the step |
| `stop` | The same: a request. The job stops where it next asks. `pass` asks between filers. **A ranking never asks,** so a list no longer wanted runs out its seconds and is dropped |
| `wait` | `take`, which refuses unless `is_finished` is true, so it cannot block. It hands the result over once |

**When the engine refuses,** `take` hands back a refusal as a value, with the
cause the engine named. It is not an error of the program. **When it panics,**
`Running::wait` "panics its caller". The crate catches that and hands back a
third state, *failed*, with the panic's words. Left uncaught, PyO3 raises an
exception that "is derived from BaseException so that it will typically
propagate all the way through the stack and cause the Python interpreter to
exit" [B2]. Both were run. **What cannot be caught** is an abort, a stack
overflow, or a fault in SQLite's C: the window closes. A panic can be caught
only while the release profile unwinds, as today's does.

### What is held, and by whom

| | Held by | Between calls |
| :--- | :--- | :--- |
| An open store | nobody: opened for the call, in under 0.004 s by the ranking's record | nothing |
| The journal | nobody for a list. The pass's own job, for as long as it runs | nothing |
| A running job | the handle, which the shell holds and hands back at each call | the job, until taken or dropped |
| The list, once taken | the shell, as text | all of it |

So each entry point still "is handed everything it reads and keeps nothing
between calls", in the corpus crate's words. "The engine holds no per-user
state" holds because the handle is a value the shell owns. The crate has no
`static` that names one. One writer to a journal at a time stays the caller's to
hold, and the crate is that caller.

**If something were kept between rankings,** or the answer narrowed, which the
ranking's record weighed and refused: under this way the shell would hold one
more handle, over the open store or the rows, and hand it back. A standing
process would have to keep it itself, which needs "no per-user state" read
anew. A process per operation could not keep it. A narrower answer changes no
way, and would have to reach the model before the scroll as the whole one does.

### How the key crosses

The shell reads it from wherever a later record puts it and passes it as an
argument to the one operation that asks prices. The crate builds
`ApiKey` from it at once and hands it on. It is in no argument list of a
process, no environment and no file. "It never reads a keychain, config file, or
environment for one" holds, and the EDGAR declaration crosses the same way.

The `secrets` gate reads the crate "from its first commit", since it reads every
member of the workspace. A file that names `ApiKey` becomes one of the key's
places, where a path or a file may not be named, so the key gets a file of its
own, as in `crates/valuation/src/key.rs`. **What that gate would miss:** Rust
code can ask the Python it sits in for `os.environ`, by names the gate does not
read. The rule is that the crate imports no Python module. Review holds it.

`no-key-read-by-the-engine.md` left a key type "constructible only at the
boundary the shell calls" as "Rejected for now". It stays rejected, though its reason, "the boundary crate does not exist until the
shell's binding is decided", would lapse: the constructor must be public for a crate outside fetch to call it, so any other
crate could too. That is reasoning, and was not tried.

## Alternatives

What becomes of each part of the work, way by way. The first is chosen. What
was run is in "What was tried"; the rest of the second and third columns is an
inference from the pages cited and from `vfi-jobs` as it stands.

| | A module | A standing process | A process per operation |
| :--- | :--- | :--- | :--- |
| Started | a call that returns a handle | a message, answered with a job's number | the process itself |
| Progress, on a timer | `steps` | lines the process sends, read when they arrive | lines it prints |
| Stopped | `stop` | a message | a message, or ending the process, which costs a pass the filer it was on |
| Result taken | `take`, once finished | a message, read back from JSON | its output, read back from JSON |
| Refusal | a value | a message | a message |
| Panic | caught, a value | caught and sent, or the process ends and the shell sees a code | the process ends and the shell sees a code |
| Python's lock | held for about 3 ms a list | held only while reading back, about 2 ms | the same |
| The list, whole before the scroll | copied once in memory | written out, carried, read back | the same |
| Held between calls | the handle, by the shell | jobs, by the process | nothing |
| The key | an argument in memory | in a message | in a message on its input, never an argument or the environment |


### A module built from the engine, in the shell's own process (chosen)

- **Gains.** The handle that exists is used as it is. No messages to design, no
  second program to start, watch and end. The list is a copy in memory. A type
  that changes in the engine breaks the build of the one crate that hands it
  over.
- **Risks.** A crash in the engine is a crash of the window. A call written
  without care holds the lock, and no compiler says so. A module built for one
  Python and loaded into another ended that Python with a segmentation fault in
  the trial. The stable interface removes that: one build loaded into 3.12.13
  and 3.14.2. Python's page warns that "Python does not necessarily check that
  extensions it loads have compatible ABI" [Y2]. And it needs question 1.

### A standing process

- **Gains.** The engine's crash is not the window's. Python's lock never
  matters. The shell links nothing, which is the strictest reading of anchor 1.
  A change of toolkit, or of Python, touches nothing.
- **Risks.** `steps`, `stop`, `is_finished`, `take`, refusals and failures all
  become messages, with an order, a version and tests on both sides. They are a
  boundary two programs are built against, so a contract under `contracts/`:
  every new view that asks something new would open a protected path, run alone
  and need the owner's label. The key crosses in a message. The shell must
  start another process, which M7-14's import list is told to refuse. Pipes
  bring their own traps: a wait "will deadlock when using stdout=PIPE" if the
  pipe fills [Y4], and Qt's waiting calls on the main thread "may cause your
  user interface to freeze" [Q1]. And it needs question 2.
- **On size and time it loses nothing.** 5 ms against 3 ms is not a reason.

### A process for one operation, as a person starts the pass tool

- **Gains.** The simplest process: one question, one answer, an end. It keeps
  nothing by construction. A crash costs one operation.
- **Risks.** As the standing one, for the contract and the key. Progress and a
  stop still need messages for any long operation, so it is not simpler where
  it matters. It suits a pass, and is worth coming back to for that alone if a
  pass is ever seen to bring the window down.

### Leave it open, and build the views over invented rows

- **Gains.** Costs nothing now. The trial list (ADR-001's task 2) needs no
  engine.
- **Risks.** Each view would invent a shape for what the engine hands over, and
  all would be reworked. Missing names and missing years would be found late.
  Rejected. The trial list still goes ahead beside this.

### Set aside

- **A C library loaded through `ctypes`.** Tried, since it adds no dependency.
  Python lets the lock go around each call [Y3]. Rejected: the shell would
  import `ctypes`, which can load any library on the machine, so no import
  list could hold anchor 1. A wrong declaration "can corrupt memory or crash
  Python" [Y3], and a panic ended Python.
- **Not weighed:** other binding libraries and packaging tools, on which no
  source was opened; the engine as the main program with Python inside it,
  against ADR-001's "the shell is a Python program"; an HTTP or socket server
  on the machine, against "no separate server to run"; and the shell reading
  the store's file, against `docs/layout.md`, which has nothing under `shell/`
  that "reaches storage directly".

### Other ways to a row's name

- **In the hand-over.** The name would pass from fetch through normalize and
  analyze: three contracts, the schema, the owner's label and a store filled
  again. Two stages would carry a field neither reads.
- **A column in store.** A change of schema, which is protected, and of
  `Writes`, and a second copy of what the ledger holds.
- **In `rank::Answer`.** Analyze would be handed a name to hand back. It has no
  use for one.
- **The shell reads EDGAR's list.** Anchor 1 forbids it.

## What it adds to a build and to the gates

- **A crate and six edges:** `vfi-boundary` onto `vfi-corpus`, `vfi-jobs`,
  `vfi-store`, `vfi-analyze`, `vfi-contracts` and `vfi-fetch`. The last is for
  the ledger, and for `Cik`, the declaration and the transport. A seventh, onto
  `vfi-valuation`, comes only if question 5 brings the shortlist in. None onto
  `vfi-normalize`.
- **A dependency:** PyO3 0.30.1, under "MIT OR Apache-2.0" [B4]. `Cargo.lock`
  gains 8 packages: `pyo3` and four of its own (`-ffi`, `-macros`,
  `-macros-backend`, `-build-config`), `heck`, `target-lexicon` and
  `portable-atomic`. It enters neither analyze's tree nor any stage's.
- **A contract under `contracts/`:** none.
- **Python at build time.** PyO3 runs a Python to ask how to build, and stops
  if there is none. With the stable interface, `PYO3_NO_PYTHON` and
  `PYO3_BUILD_EXTENSION_MODULE` set, it built with none asked. Rust tests inside
  such a crate then do not link. So the crate's own test target is off, and its
  tests are Python's, under `shell/`. With it off, `cargo test` over the
  trial's workspace passed with no Python asked.
- **Reaching the shell's environment.** `cargo build` makes the library. The
  PyO3 guide's manual way is to copy and rename it (on a Mac,
  `libvfi_boundary.dylib` to `vfi_boundary.so`) [B3], which is what the trial
  did. The script that makes the shell's environment does it, in a worker's run
  and in CI alike, so there is no packaging tool and no package added to the
  shell's lock. The file is ignored by git. A proof's copy of the tree carries
  neither `target/` nor the module, so a proof that needs it builds it there.
  Tests that load the module are kept to files of their own, so that the
  shell's other proofs do not pay for it.
- **Fetching PyO3 in a worker's run.** In the sandbox `cargo fetch` failed on
  the machine's own cargo folder ("Operation not permitted") and passed with
  `CARGO_HOME` in the scratch folder. The implementing task does the same.
- **Time in one whole run of `scripts/gates.sh`.** *Measured:* a debug build of
  the trial's workspace took 5.2 s, PyO3 and some of the engine included.
  *Inferred:* four copies build the whole workspace (the tree, the control, and
  the proofs of `build` and `tests`), so about 20 s; and each proof that loads
  the module adds one build of the engine, which was not measured.

**The standing process, for comparison:** a crate or a binary with the same
edges, no PyO3, a contract directory and its version, and a JSON reader for the
messages, which `Cargo.lock` already holds. The program must be built and found
by the shell in each of the same places. *Inferred:* about the same time.

## The tier, part by part

| Part | Tier, and whose |
| :--- | :--- |
| The six lines in `allowed_edges` | **Constitutional, the owner's.** The corpus record has it: "Lines that let `allowed_edges` accept more widen a gate" |
| Each reading of `ANCHORS.md` (questions 1 to 3) | **The owner's,** whatever the tier |
| The interface: operations, plain values, jobs, states | **Structural:** "new interfaces" |
| The crate, and its row in `docs/layout.md` | **Routine** as layout, and carried by the edges |
| PyO3 | **Routine,** "library choice within a crate". Its lock lines come with the crate |
| The ledger's new consumer, for a name | **Structural,** the tier of the ledger's record. Its edge is among the six |
| The superseded sentence of the corpus record | **The owner's,** since it is of the part the owner accepted |
| The superseded words of `docs/layout.md` | **Routine** |
| `vfi_boundary` on the shell's import list | It is what ADR-001 names, "no engine crate but the one interface", and widens nothing past that. It opens `scripts/gates.sh` |
| A contract under `contracts/` | **None,** unless question 3 is answered yes, or question 1 no. Then Structural, on a protected path |

**Protected paths:** `scripts/gates.sh`, for the edges, the import list and the
build. A task that opens it is exclusive, is worked "from a session whose root
is the task's own checkout" by ruling 1 of `sessions/2026-12-25-decider-1.md`,
and needs the owner's `human-approved` label. No anchor's words change, and no
gate is weakened or removed.

## The implementing tasks, in order

None is queued here.

1. **The crate, loaded by the shell, with one stand-in job.**
   - **Owns:** `crates/boundary/`, `Cargo.toml`, `Cargo.lock`,
     `docs/layout.md`, `scripts/gates.sh`, `shell/`, `.gitignore`, the header
     of `crates/corpus/src/lib.rs`, and `docs/adr/README.md` for the superseded
     sentences. `.github/workflows/ci.yml` too, if CI lacks something.
   - **Exclusive:** yes. **Protected:** `scripts/gates.sh`, and
     `.github/workflows/ci.yml` if owned.
   - Start, poll, stop, take, refuse, fail, over `slow_job` and invented
     results. ADR-001's test that a timer keeps firing is made here.
2. **The list, with names.**
   - **Owns:** `crates/boundary/`, and the shell's tests of it under `shell/`.
     Not exclusive, nothing protected.
   - It settles how a caller learns the premises to rank under. If that needs a
     new function of `vfi-corpus`, it owns that file as well.
3. **One company, whole.** Owns as 2. The periods that are its years are asked
   of analyze, by a function analyze gains, so also `crates/analyze/`. If that
   turns out to be more than a function beside the year test, it is a record of
   its own.
4. **The catalogues,** of metrics and of settings, generated in analyze and
   handed over. Owns `crates/analyze/` and `crates/boundary/`. Where the plain
   words live is settled first, by the record on the views or one of its own.
5. **Only on a yes to question 5:** the pass, whose private parts move out of
   `pass.rs` into the library first; then the shortlist, with its edge onto
   `vfi-valuation`, which makes that task exclusive and labelled as task 1 is.

**The order against other work:**

- **ADR-001's tasks.** Task 1 here goes after its task 1 (queued as M7-14),
  which makes `shell/`, its environment and the import list. It is ADR-001's
  task 4. It can go before or after the trial list (its task 2, M7-15), but not
  beside it, since both own `shell/`. If the list is not smooth and the toolkit
  changes, nothing here moves: no type of Qt's crosses. ADR-001's views, task
  6, come after tasks 2 and 3 here.
- **The tags record's tasks 2 to 4**
  (`what-a-reader-is-told-where-a-filers-own-tags-disagree.md`). Its task 2
  changes the hand-over and its task 3 the ranking's answer. Tasks 2 and 3 here
  go after both, so each handing over is written once. Its task 4 owns
  `pass.rs` alone, so it goes before task 5 here.
- **The ranking record's two tasks.** Neither changes what crosses. Its task 2
  owns `crates/corpus/src/ranking.rs` and shares nothing with task 2 here
  unless that needs a function there; then one waits. A view over a real store
  should follow both, or it waits 12 s and more for a list.

## For the owner

You will never see this choice named in the tool. It decides how the window
gets its answers from the part that does the work, which this project calls the
engine. Today the two have no connection at all.

**What you would notice of each way.**

| | Using the tool | What it costs |
| :--- | :--- | :--- |
| **The engine built into the window's own program** (recommended) | One program to open. A list appears as soon as it is worked out. If the engine ever broke badly, the window would close with it. What was already saved stays saved | One part added to the engine, and one free library from outside |
| **The engine as a helper program,** started by the window and ended with it | The same speed: you could not tell them apart. If the engine broke badly, the window would stay and could say so | More to build and keep in step. Each new thing the window asks would need your signature first |
| **A helper started afresh for each question** | The same again | As above |
| **Decide later** | Screens with made-up companies for longer | Work done twice |

In all of them the window stays usable while a list is made: you would see that
it is working. A list takes a few seconds, and moving a finished list into the
window takes a few thousandths of one.

**Company names.** The list the tool makes today knows each company only by the
SEC's number for it. The names are already on your computer, in the record the
tool keeps of every company it looked at. This uses them. A company that
changed its name shows the old one until your next update, and one with several
share tickers shows the first the SEC lists.

**Long numbers.** The tool keeps figures to 34 digits. A row showing all of
them would be hard to read. How to show a shorter one without the window doing
arithmetic needs a decision of its own, before you see the first real list.

**Questions for you.** The first three ask how your own rules are to be read.

1. **Your rule says the window must have no path to the filings or to the code
   that computes. May the window's program contain the engine, if all it can
   ask for is finished answers, through one door?** *Recommendation: yes.* The
   rule is there so that no analysis is ever done by the window, and one door
   with finished answers behind it keeps that.
   - *Yes:* the simplest way is built. A bad crash in the engine closes the
     window.
   - *No:* the engine becomes a helper program. It is safer in a crash, takes
     longer to build, and needs a yes to question 2 and your signature more
     often.
2. **Your rule says "no separate server to run". Is a helper program that the
   window starts and ends by itself, that you never see and nothing else can
   reach, such a server?** *Recommendation: no, it is not.* You would not be
   running it. It matters only if question 1 is a no, or if we later want a long
   update kept apart from the window.
   - *It is not one:* the second way stays open.
   - *It is one:* the first way is the only one left, so question 1 would have
     to be yes.
3. **Between the engine's own stages, your rules ask for a published, numbered
   description that cannot change without your signature. Must the line between
   the engine and the window have one too?** *Recommendation: no.* The rule
   speaks of stages, and the window is not one. The two are built together from
   the same files and nothing is stored in between, so an old and a new side
   never meet.
   - *No:* a new thing on a screen needs no signature. A test notices if the
     two sides disagree.
   - *Yes:* a firmer promise, and your signature each time a screen asks for
     something new.
4. **May the engine gain this new part, allowed to call six of its others?**
   The project's safety check lists which part may call which, and only you add
   to that list. *Recommendation: yes.* Nothing it calls can call it back.
   - *Yes:* work can begin once the window's first files exist.
   - *No:* no screen can show a real figure by this way.
5. **Should the first version of the window also run the update that gathers
   every company, and fetch share prices for a few you pick?** Your goals say
   the command line is for development only, but no line of this milestone names
   either. *Recommendation: yes to both, after the list and the company page
   work.*
   - *Yes:* you never need the terminal. It adds two pieces of work. Closing the
     window would stop an update that is running; what it had done is kept, and
     it can be carried on.
   - *No:* you go on typing the update's command, and price figures stay blank
     in the window until a later milestone. Nothing here has to be redone
     later.
   - You may say yes to one and no to the other.

### For the decider

1. **Is a row's name rightly decided here?** Recommended: yes. It moves no
   contract and no schema, it is the consumer the ledger's record foresaw
   ("presentation reading verdicts back at M7"), and it needs no edge that the
   crate would lack without it. If not, item 6 of the Decision falls alone and
   the list waits for a record of its own.
2. **Is it right to ask for all six edges at once?** Recommended: yes. Tasks 1
   and 2 use them all, and asking twice costs the owner twice.
3. **Who writes the record on a figure's shorter form?** Recommended: the
   planner queues it now, before ADR-001's views. It would add a second written
   form in analyze, and so a method version and perhaps the hand-over's
   contract.
4. **May the crate keep its tests in Python alone?** Recommended: yes. Its Rust
   tests would need a Python to link to on every machine that runs the gates.

## Consequences

**Easier:**

- Every view has one place to ask, and one shape of answer.
- A long operation is started, watched and stopped the same way each time.
- The operations and plain values survive a change to a process, or of toolkit.
- A row can be read by a person.

**Harder:**

- A crash in the engine ends the window. A pass is the longest exposure: hours.
- Every build of the workspace compiles PyO3, and a new Rust dependency must be
  followed as Python moves.
- What is missing from the engine becomes visible, and must be built before the
  views that need it.
- The ledger's fields are now read for display. Its record called them the
  part expensive to reverse, once journals exist.

**Expensive to reverse:** little at first. The crate is thin, and the shell's
calls to it are named operations. Later, the number of views that call it.

## Enforcement

It applies anchors 1, 3 and 6 and the invariants quoted, and edits none.

**What holds anchor 1 at this line:**

- **The shell's import gate,** which M7-14 adds. Its list gains `vfi_boundary`
  and nothing else of the engine: ADR-001's "no engine crate but the one
  interface". It goes on refusing `ctypes`, `sqlite3`, `subprocess` and
  anything imported by a string. **It should also refuse `QProcess`,** which
  sits in `PySide6.QtCore`, a module that list allows [Q1]. An import list
  alone does not see it unless it reads the names imported.
- **`deps`:** no stage depends on the crate, and it depends on no more than the
  edges listed.
- **A test of the surface,** in task 1: every name the module offers, against a
  list committed beside the test, so that a new one is a line in a diff.
- **A test of the values,** in tasks 2 and 3: whatever is handed over holds no
  Python `float`, and each absence holds a reason.
- **`secrets` and `egress`** read the crate from its first commit. `literals`
  and `ambient` do not: they read analyze alone.

**What holds the interface live:** task 1's test that a timer keeps firing while
a job runs, and that `take` refuses before the end.

**What no gate sees:**

- Arithmetic in the crate itself, or a figure picked there by a rule of its own.
  The corpus record has the same gap for `vfi-corpus`. Review holds it.
- The gap of `how-a-ranking-scores-and-orders-companies.md`: "nothing stops a
  caller or the shell combining figures itself. Only review sees it." Handing
  over text and never a number makes it harder to do by accident, and does not
  stop it.
- A new operation written as a plain call that is in fact long, or that forgets
  to let the lock go. The timer's test sees only the operations it is given.
- The crate importing a Python module, by which it could read the environment.
- That a name shown is still the company's name today.

## Sources

Opened on 2026-12-28. Quoted sentences from [Y] and [Q1] were found in the page
as fetched.

- [Y1] <https://docs.python.org/3/c-api/threads.html>
- [Y2] <https://docs.python.org/3/c-api/stable.html>
- [Y3] <https://docs.python.org/3/library/ctypes.html>
- [Y4] <https://docs.python.org/3/library/subprocess.html>
- [Q1] <https://doc.qt.io/qt-6/qprocess.html>
- [B1] `src/marker.rs` of the PyO3 0.30.1 crate, as cargo fetched it, and
  <https://pyo3.rs/main/parallelism.html>
- [B2] `src/panic.rs` of the same crate
- [B3] `guide/src/building-and-distribution.md` and `guide/src/faq.md` of the
  same crate
- [B4] `Cargo.toml` of the same crate

**Unread:** any other binding library; `maturin`'s own pages; how PyO3 is kept
up between versions of Python. **Inferred, not run:** that a journal can be read
for names while a pass appends to it, from `Journal::at`, which passes over a
last line cut short; and that all of this behaves the same on Linux. `Journal::at`
makes an empty file where there is none, so the crate looks for the file first.

## Decision review

By the decider, not the proposer.

- **Authority:** the owner's for the six lines in `allowed_edges`, for each
  reading of `ANCHORS.md` and for the superseded sentence of the corpus
  record; the decider's for the rest, which is Structural and Routine. The
  owner answered the record's five questions in the session on 2026-12-28,
  "accept all", to the decider's recommendation on each, which was the
  record's. This review is merged by the owner, and that merge is the
  signature.
- **The owner's answers:**
  1. **Yes.** The window's program may contain the engine, where all it can
     ask for is finished answers, through one door. Anchor 1 is read so.
  2. **It is not one.** A helper program the window starts and ends by
     itself is not "a separate server to run". Nothing is built on this
     now; it leaves the second way open.
  3. **No.** The line between the engine and the shell needs no versioned
     contract. Anchor 3 speaks of stages, and the shell is not one.
  4. **Yes.** `vfi-boundary` may depend on `vfi-corpus`, `vfi-jobs`,
     `vfi-store`, `vfi-analyze`, `vfi-contracts` and `vfi-fetch`.
  5. **Yes to both.** The window also runs a pass and values a shortlist,
     after the list and the company page work. The seventh edge, onto
     `vfi-valuation`, is asked of the owner when that task is written; this
     answer is not that edge.
- **The decider's answers:**
  1. **A row's name is decided here.** It moves no contract and no schema,
     and this record is the one the ledger's record asks for before a new
     consumer.
  2. **All six edges at once.** Tasks 1 and 2 use them all.
  3. **The record on a shorter form of a figure is queued now,** by the
     planner, before the views.
  4. **The crate's tests are Python's alone,** on two conditions under task
     1 below.
- **Checked:**
  - **Every passage it quotes from the repository,** twenty-nine of them,
    is in the file named.
  - **The code it rests on.** `Filer` holds a ticker and a name beside its
    key, the seed step records both, and each later verdict carries the
    filer whole. `FilerLedger::verdicts` and `Record::filer` are public.
    `vfi-jobs` offers `start`, `steps`, `stop`, `is_finished` and `wait`,
    and `wait` "panics its caller".
  - **A row's name, over the owner's journal.** By a program outside the
    repository, over a copy of the second pass's journal, since removed: of
    the 5,028 filers the store holds, 5,028 have a name and 5,028 a ticker
    in a record of the journal. It holds 31,059 records. Opening it took
    0.05 s and reading the names 0.08 s, against the record's 0.05 s and
    0.10 s over an invented one.
- **Verdict and why:** Accepted. The shell reaches the engine through one
  module built from `vfi-boundary`, which offers whole operations, hands
  back finished text, runs anything long as a job and keeps nothing.
  - **Why the module.** The two ways do the same work at the same speed.
    What tells them apart is a crash and a cost. A crash of the engine
    closes the window, and what a pass has written stays written and is
    carried on. Against that, the process makes every new thing a view asks
    a change to a contract, which is a protected path, a task run alone and
    a label. For a tool one person runs on one machine the module is the
    lighter and the more honest: the compiler holds the line between the
    two sides, and no second program has to be started, watched and ended.
  - **Why anchor 1 still holds, as the owner reads it.** The anchor is
    there so that the shell computes nothing. The module offers no stage,
    no query and no function over two figures, and what it hands over is
    text. A test holds its surface to a committed list, so a new name is a
    line in a diff.
  - **Conditions on task 1.**
    1. The Python tests that load the module run in every whole run of the
       gates, and a planted proof shows the gate red where the module
       offers a name its list does not hold.
    2. The crate is still read by `build`, `clippy`, `deps`, `secrets` and
       `egress`, though its own test target is off.
    3. The shell's import gate also refuses `QProcess`, as the record's
       Enforcement has it.
    4. It says whether a check of the crate's source can hold "the crate
       imports no Python module", and adds it if so.
    5. A test fails if the release profile stops unwinding, since a panic
       can be handed back as a state only while it does.
    6. **PyO3 and its packages must be on this machine before its gates can
       build offline.** The task's pull request gives the one command, and
       the owner runs it, as for the two libraries of 2026-12-16. The
       worker's own fetch into scratch is for its run alone.
  - **Conditions on task 2.** The journal is opened for reading only where
    its file exists, and the crate makes none. A test reads names from a
    journal whose last line is cut short, which is how one looks while a
    pass appends to it.
  - **The order stands as the record gives it.** Task 1 after M7-14. Tasks 2
    and 3 after the tags record's tasks 2 and 3. Task 1 owns
    `scripts/gates.sh`, so it is exclusive, is worked from a session rooted
    at its own checkout, and waits on the owner's label.
- **What would have changed it:** names missing from the journal for a
  share of the filers held, which the count rules out; a trial in which
  Python was held for the length of a ranking with no way to let it go; or
  the owner's no to question 1, on which the standing process is this
  Decision with a contract.
- **Not checked:** the trial of the four ways was made outside the tree and
  is removed, and none was run again. The pages cited were not opened here.
  Nothing was tried under Qt or on Linux, by the record or here.
