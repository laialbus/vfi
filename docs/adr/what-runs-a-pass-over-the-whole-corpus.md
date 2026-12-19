# A development tool, `crates/corpus/src/bin/pass.rs`, runs a pass over the whole corpus when the owner types it: it asks who is asking at the terminal, keeps its store and journal outside the repository, stops on a typed line or after a second's worth of requests in a row that brought no document, and prints what the pass and the default ranking came to; it adds no edge and no dependency, and supersedes two sentences of the corpus record

- **Status:** Accepted
- **Authority:** Structural, with four questions set apart for the owner (see
  "For the owner")
- **Proposed:** 2026-12-18, by `M6-27`
- **Decided:** 2026-12-18, by the decider, and the four questions by the owner
  (see "Decision review"; the fourth is answered otherwise than recommended
  here)
- **Touches:** the layout's development entry points, whose "There is one
  today" would no longer hold, and how the corpus pass meets its first caller.
  No edge, no dependency, no gate, contract, schema, anchor, setting, constant
  or protected path moves. `pass`, `value_shortlist` and `rank_stored` are not
  changed. Nothing is implemented.

  **Superseded in part,** both in
  `who-runs-the-corpus-pass-and-writes-to-store.md` (the corpus record):
  - "**As a job.** The caller runs it through `vfi_jobs::start`, handing
    `link.stopping()` as the stop check and `link.reached` for progress".
    The application's caller, M7's, still does. The development tool calls
    `pass` in the foreground of its own process, with a stop check and a
    progress line of its own. "No edge to `vfi-jobs`" stands, and so does
    "(the step and filers finished; detail is the ledger's)".
  - Under Enforcement: "The crate names no `ApiKey` and opens no transport. It
    is handed its transports". The library still is. Its binary builds the one
    transport it hands `pass`, `Https`, and EDGAR's `Egress` around it. It opens
    no connection itself: every connection is still opened under
    `crates/fetch/src/egress/`, which `egress` holds. "Names no `ApiKey`"
    stands.

  **Applied, not superseded:** the corpus record's "None reads a key, an
  environment variable or a clock of its own, and none keeps anything between
  calls", "A `Pass` number, chosen by the caller (recommended: the run's start
  in seconds since the epoch, so nothing keeps a counter)", "**One writer** per
  journal is the caller's to hold", "A caller that lost the run number starts
  a new pass." and its rules for stop, kill, resume and removal; the ledger
  record's "at a path the caller supplies — never in the repository, and never
  in the metrics store that the analyze → store edge writes."; the storage
  record's "Keeping the two apart means a mistyped path never quietly makes an
  empty store."; the key record's "argv is its caller's parameter"; the
  layout's "is a binary of the crate whose work it does:
  `crates/<stage>/src/bin/`, one file per tool"; GOALS.md's "The command line
  is for development only." The corpus record's plain words, "It runs in the
  background: the tool stays usable", describe M7's application and are read
  as its, not superseded.

## Context

The owner's ruling, in `sessions/2026-12-18-decider-2.md`: "M6 is not done
until a pass over the whole corpus has run". The same entry: "Nothing outside a
test calls `pass` today, so the next plan needs a way to run one." And: "It
waits for the owner's word each time, and no agent starts it." What the run is
expected to show: "how many operating filers state no total for liabilities,
how long a pass takes, and what a ranking of real filers lists apart and why."

What is fixed and not reopened:

- **The corpus record, as accepted,** and `pass`, `value_shortlist` and
  `rank_stored` as they stand in `crates/corpus/src/lib.rs`. A pass is handed
  EDGAR's `Egress`, the ledger, the store as a `Writes`, the registry's place,
  the settings, the run, a `Calendar`, a stop check and a progress callback.
- **The crate's edges.** `vfi-corpus` depends on fetch, normalize, analyze,
  valuation, store and contracts, and `allowed_edges` in `scripts/gates.sh`
  holds those six lines. The corpus record: "No edge to `vfi-jobs`".
- **A tool's home.** `docs/layout.md`: a tool a person runs by hand "is a
  binary of the crate whose work it does: `crates/<stage>/src/bin/`, one file
  per tool". There is one, `crates/fetch/src/bin/record.rs`.
- **The kind half of the registry.** `tag-concept-registry.md`: "A filer has
  the kind its file gives it; a filer with no file has none." `registry/filers/`
  holds five files. Normalize, in `crates/normalize/src/history.rs`: "a filer
  it holds none for is run with none — which Rule 1 admits no period for."
  `canonical-concepts-open-questions.md`: "And there is no default kind."

The planner left four points open, each settled below: the two sentences of
the corpus record a binary reads around; what a pass does when EDGAR refuses
or cannot be reached for filer after filer; what "operating" can mean with five
filer files; and whether a small first run is possible.

## Decision

### What calls `pass`, and where it lives

**A binary of `vfi-corpus`, `crates/corpus/src/bin/pass.rs`,** run as
`cargo run --release -p vfi-corpus --bin pass -- <arguments>`. It is the
layout's home for a tool a person runs by hand, and the corpus pass is
`vfi-corpus`'s work. Cargo finds it under `src/bin/` with no manifest line, so
`crates/corpus/Cargo.toml` does not change.

**It adds no edge and no dependency.** It names `vfi-corpus`'s own library and
what that library already depends on: `Https`, `Egress`, `Declaration`, `Pace`,
`Journal` and `SystemCalendar` from fetch; `LocalStore` from store; `Settings`,
`default_composite` and `rank::Request` from analyze; `Registry` from
normalize, read for `kind_of`, which is public; and the contracts' types for
the hand-over it reads back. Nothing else. It parses its arguments by hand from
`std::env::args`, as `record.rs` does, and adopts no argument library: the key
record says "a bin adopting `clap`" needs a record. `allowed_edges` gains no
line and `scripts/gates.sh` is not touched.

**It is the caller, and the three calls stay as they are.** The corpus record:
"None reads a key, an environment variable or a clock of its own, and none
keeps anything between calls". The tool is what hands them those: it reads the
machine's clock for the run's number and through `SystemCalendar`, and it
reads its arguments and one line typed at the terminal. It reads no
environment variable.

### What the person hands it, and what each rests on

None has a default. A missing one is refused before anything is sent, opened
or made, with a message naming what is missing.

| What | How it is handed | What it rests on |
| :--- | :--- | :--- |
| The declaration EDGAR asks for | typed at a prompt when the tool starts (below) | `policy.rs`: it "arrives as a parameter and is never a literal here"; `record.rs`: "there is no default to fall back on when it is missing" |
| The store's path | `--store <path>`; `--new-store` to make one | the storage record: `create` "refuses an existing file", `open` "refuses a missing one" |
| The journal's path | `--journal <path>` | the ledger record: "at a path the caller supplies — never in the repository, and never in the metrics store" |
| The registry's place | `--registry <path>`, `registry` from the repository's folder | the corpus record: "the registry's place, read once per call through normalize" |
| The settings | `--settings preset`, the one value accepted | anchor 5: the first-time user's assumptions "are simply pre-filled"; `Settings::preset()`: "The caller calls this, and the derivation never does." |
| The run | `--new`, or `--resume <number>` | the corpus record: "A `Pass` number, chosen by the caller (recommended: the run's start in seconds since the epoch, so nothing keeps a counter)" |

`--new` takes the start of the run in seconds since the epoch, as the record
recommends. `--settings preset` is required so that the premises a pass runs
under are stated by whoever runs it, never fallen into. Settings other than the
preset are a later task's: each `with_` constructor in
`crates/analyze/src/settings/` refuses a value outside its domain, and the
tool would hand it on.

Arguments are argv, "its caller's parameter", which the `secrets` gate lets
through. The tool reads `env::args` only, and never a grouped or glob import
from `std::env`, which `secrets` refuses.

### The declaration

"A declaration names a person and how to reach them", in `record.rs`'s words,
and the repository is public. So:

- **It is typed at a prompt, once per start, and is not an argument.** An
  argument stays in the shell's history file in the home folder and shows in
  the machine's process list for the hours a pass runs. A line read from the
  terminal does neither. This is a question for the owner below. The secrets
  record names argv and not the terminal; a line typed at the prompt is a
  parameter in the same sense, handed by whoever runs the process, and the tool
  reads nothing else for it.
- **It reaches `Egress` one way:** `Declaration::new(line)`, then
  `Egress::new(transport, declaration, Pace::system())`, which puts it on
  every request as the `User-Agent` header. A line `Declaration::new` refuses
  is answered with the refusal's reason and without the line.
- **It ends up nowhere else.** The tool prints no part of it, a refusal
  included, unlike `record.rs`, which prints the value it refused. The journal
  holds each verdict's source, a URL, and its reason, whose values are a step's
  own evidence and, where a request failed, the failure's text: `Cleared`'s
  `Debug` leaves the header's value out, and of a header's value the
  chokepoint says "A transport writes it to the cleared host and puts it
  nowhere else, an error it returns included." The store holds hand-overs,
  which carry no request. So neither the journal nor the store can hold it as
  the code stands, and the tool's test holds that (task 1). It is in no committed file, test, fixture or example.
  Every example of one is invented, under `example.invalid`, and says so.

### Where the store and the journal live

**In a folder of their own beside the repository, inside the workspace folder
that holds it,** as `docs/layout.md` already calls the directory containing
`vfi/`. Recommended: `vfi-data/` there, holding `store` and `journal`. Outside
the repository, so nothing from a real filer can be committed by accident;
inside the workspace folder, so nothing is scattered through the home folder.
The person makes the folder once. The tool makes no folder. `Journal::at`:
"The file is created and the directory holding it is not." `LocalStore::create`
opens its file with `create_new` only.

**What the tool does to keep them there:**

- It refuses a store or journal path inside the repository it was built from:
  each path's folder is resolved to its real place and compared with the
  repository's, found through `env!("CARGO_MANIFEST_DIR")`, which `secrets`
  lets through by name.
- It refuses a store and a journal at one path.
- **What makes a store:** `--new-store`, through `LocalStore::create`, which
  refuses where something already is. **What opens one:** its absence, through
  `LocalStore::open`, which refuses a missing file and a file that is not a
  store at this schema version.
- **A journal on a resume must already exist.** `Journal::at` makes one where
  none is, so a mistyped path on `--resume` would start an empty journal, find
  no verdict of the run, and ask EDGAR for everything again. The tool checks
  that the file is there first. On `--new`, a missing journal is made.
- **The only files it makes** are the journal, the store and the two files
  SQLite's WAL keeps beside the store, as `local.rs` notes ("nothing is
  written outside the store's own path and the two files WAL keeps beside it").
  Cargo's build goes to the repository's `target/`, which git ignores.

**What it cannot check:** that the folder is the one beside the repository
rather than anywhere else outside it; that the journal is the one the store was
written with; that a backup or a synced folder copies the data elsewhere; the
disk's free space.

### Stopping, killing, carrying on

**The stop check is two things, asked between filers:** a line typed at the
terminal, read by a thread of the tool's own once the declaration has been
read; and the refusal count below. Pressing Enter stops the pass at the next
filer. `pass` returns `Stopped` with its run, removes nothing, and the tool
prints how to carry on. The end of input never stops it.

**The run is named on screen:** in the first line, in every progress line, and
in the stop message, with the command that carries it on. Its number is also
in every verdict the journal holds and in store's `written`, `pass <n> at …`,
for every filer that run wrote.

**A kill** (Ctrl-C, a closed window, the machine shutting down) costs what the
corpus record says: "a record costs at most its line, a write itself; a filer
whose write did not land has no `stored` verdict in the run." Each store write
is one transaction, and a journal record one append. A filer killed between its
facts and its write is handed its facts step again on resume, costing its
`2 + p` facts and page requests again. Nothing on screen says the run ended;
the last progress line names it.

**Carrying on** is the same command with `--resume <number>` in place of
`--new` (and without `--new-store`). The corpus record's rules apply and none
changes: the seed request is sent again, each step is handed only the filers
with no verdict at it in this run, and a resume under other settings, another
method version or another registry is refused as `Unresumable`, sending and
writing nothing. So the person must not update the repository or change the
settings between a stop and its resume; if they do, the tool says which
changed and the pass starts over as a new one.

**A person who lost the run number** starts a new pass, as the corpus record
says. It costs the requests the lost run had already sent, and changes nothing
else: the lost run removed nothing, and the new one judges every filer again.

**One writer per journal is held by a lock.** The tool takes an exclusive
lock on the journal's file (`File::try_lock`) before it sends anything and
holds it for the call. A second tool on the same journal is refused, naming the
journal, with nothing sent. The operating system releases the lock when the
process ends, a kill included, so there is nothing to clear by hand. The store's
own file cannot carry the lock: with the store open, a lock on its file was
refused (see "What was run"). **A second tool on the same store with another
journal is not caught:** store answers `Busy` only where a write waits past
five seconds (`WAIT` in `crates/store/src/local.rs`), and two passes' short
writes can interleave. That is a gap, stated under Enforcement.

### What a person sees while a pass runs

The corpus record hands progress "the step and filers finished". The tool hands
`pass` its journal wrapped in a `FilerLedger` of its own that passes every
record through and counts each step's verdicts by kind. It prints a line at
most every half minute and at each step's end:

*Invented:* `pass 1798000000 · gate: 1,240 of 7,997 judged (1,100 go on, 40
left out, 100 not judged) · 1,241 requests, none refused in a row · 2 min 4 s`.

The seed step's count is how many entries EDGAR's list named, and each later
step's count is of the filers judged at it in this run, a resumed call's
earlier verdicts included. The request count and the refusal count come from
the transport the tool hands `Egress` (below). The time is since this call
started.

### When EDGAR refuses, or cannot be reached, filer after filer

**As the code stands,** checked with stand-in transports (see "What was run"):

- The gate records "the metadata did not arrive" as `Unjudged` and goes on;
  the history and facts steps do the same with their own rules. Nothing waits
  or asks again. Each filer costs its one request and its turn of the pace.
- A pass where every filer was refused after the map arrived ended
  `Complete`, one request per filer, each filer `Unjudged` at the gate. A filer
  store held was kept, its `stored` verdict "kept", "unjudged at" the gate.
  Nothing was removed.
- A resume of that run sent the map and nothing else: a filer refused once has
  its verdict at the step and is not handed it again in the run. Only a new
  pass asks it again.
- A wire down from the first request ended at once, with the map not
  arrived: one request.
- Over `Https`, a request that hangs costs up to 30 seconds of silence
  (`ANSWER_WITHIN` in `crates/fetch/src/egress/https.rs`), and a connection
  that is never accepted waits as long as the operating system lets it, since
  no connect timeout is set there.

So a source that started refusing in the gate step would be sent one request
per remaining filer, up to about 8,000 at ten a second, and the pass would
report itself complete with nothing learned. `record.rs` stops at its first
refusal: "the run that keeps asking is the one that gets the address blocked."
No accepted record decides this for the pass, and `crates/fetch/src/policy.rs`
holds no rule for how long to wait or whether to ask again.

**The smallest safe change is at the caller, and changes no rule of the funnel
or the pass.** The tool hands `Egress` its `Https` wrapped in a `Transport` of
its own that passes every request through and counts the requests in a row
that brought no document: an answer other than 200, or no answer. A 200 sets
the count back to nothing. When the count reaches `MAX_REQUESTS_PER_SECOND`
(10, in `crates/fetch/src/policy.rs`), one second of requests at the published
rate, the stop check says stop. The pass returns `Stopped`, removes nothing,
and the tool prints:

*Invented:* `pass 1798000000 stopped: 10 requests in a row brought no
document. The last: https://data.sec.gov/submissions/CIK9999999901.json
answered 403. Nothing was removed. To carry on later: …`

No source sets the count. It is this record's reasoning: one second's worth
bounds what a refusing source is sent to what the source already allows in a
second, and no single answer stops a pass, since `facts.rs` holds that "no
answer this repository holds shows what EDGAR sends for such a filer". The
wrapper reads only the status and whether an answer came; it names no wire and
opens nothing, so `egress` still holds.

**What it costs:** the filers judged `Unjudged` in the streak, ten at most,
are not asked again when the run is carried on, by the corpus record's resume
rule, which this record does not change. They stay as store held them, with a
"kept" verdict, until the next new pass. A wire down costs up to ten waits of
up to 30 seconds each before the stop, more where connections are never
accepted. The change is task 1's.

### A first try

**There is no pass over a few filers, and none is proposed.** `pass` seeds from
EDGAR's whole list; the corpus record describes no pass over part of the seed
set; and at the end of a complete pass a held filer "the seed set no longer
names" is removed, so a partial seed completed would remove every filer it left
out.

**The whole pass is its own first try.** Its first request is EDGAR's list. A
declaration EDGAR refuses, or no network, ends the run there, one request sent
(shown with a stand-in wire down from the first request). If the list arrives,
the gate's first filers are judged within seconds, at ten requests a second.
The first minutes show the list's size, and how many filers the gate lets on,
leaves out as filing 20-F, or could not judge, with requests and refusals
counted. The corpus record: "The gate and history steps finish before the
facts step starts, so the first row is written after about 27 min." The person
can press Enter at any point, look, and carry the run on.

### What it prints when a pass completes

Only after `Complete`. Everything is read from the store, the journal and the
registry; EDGAR is not asked again.

1. **The run:** its number, the time this call took, the requests it sent and
   how many brought no document. Where the run was carried on, each call
   prints its own time, and the run's time is their sum.
2. **The funnel's verdicts,** by step, kind and rule name, as this call
   recorded them through the wrapper. A carried-on run's earlier calls printed
   theirs when they stopped.
3. **The store:** filers held; how many hold rows and how many none; how many
   this run wrote, and how many it left unchanged.
4. **The default ranking,** through `rank_stored` with `default_composite()`:
   how many were scored and each scored company with its place, score and
   figures; how many were listed apart, counted by reason (no year, out of
   date, and each criterion with each absence reason); and the count below.

**The as-of date** is the day the pass completed, in UTC, read from the
machine's clock, and printed with the answer. The default composite record:
its "as-of date is the caller's, the day the list is made".

**The premises** come from a hand-over, since `Settings::used()` is not public.
The tool takes, from `held` in CIK order, the first filer whose latest `stored`
verdict in the journal is an Admitted one of this run, and asks the ranking
under that filer's premises. That filer's kept hand-over is under the run's
premises, written or left unchanged, and no shortlist has rewritten it since:
the resume check's own reasoning. Where no filer has one, the tool says so and
ranks nothing.

**How a filer with no total for liabilities is told from the rest.** A
ranking's answer names the reason, not the input: a filer listed apart carries
`Struck { metric: "liabilities_to_assets", struck: Absent { reasons:
["input_unknown"] } }`, as store's shapes give it, and the same reason would
follow from total assets unknown. The tool reads that filer's kept hand-over
through `Reads::read` and takes the outcome of `liabilities_to_assets` at the
instant the year read ends at (`Company::year_end`). It counts the filer where
that is `InputUnknown` naming `TotalLiabilities`. Shown with invented filers
(see "What was run").

**What "operating" means in that count:** a filer the registry assigns
`operating`, read through normalize's `Registry::kind_of` over the registry
the pass read. The tool prints the count beside how many such filers were held
with rows, and how many held filers have no kind.

**What the count cannot tell.** With five files under `registry/filers/`,
nearly every filer has no kind, and Rule 1 admits no period for a filer with
none. Such a filer is written "held, with no rows", and a ranking lists it
apart with no year read, so no liabilities figure is ever asked of it. Shown
with an invented filer (see "What was run"). The count therefore ranges over
the filers the registry assigns `operating` and nothing else: three of the
five, by the default composite record's tables, and only those the pass
admits. It says nothing of the corpus. It cannot say either whether a filer
counted states its liabilities under a tag the registry does not map. The
default composite record says "A filer with no kind resolves its current assets
through the attempt, and is listed apart under `input_unknown` where that
fails"; as normalize stands, such a filer has no period for the attempt to run
at.

**So a pass today answers one of the ruling's three expectations in full.**
How long a pass takes: yes. What a ranking of real filers lists apart and why:
yes, and the answer will be nearly every filer, for no year read, because no
kind is assigned. How many operating filers state no total for liabilities:
only over the registry's few operating filers. Answering it over the corpus
needs kinds for the corpus, which `tag-concept-registry.md` leaves open
("Whether a kind may instead be *derived* from a filer's own facts … this
record does not decide it"). That is a record of its own and not this one's.
Which pass satisfies the ruling is the owner's (below).

### The shortlist is left out

The tool does not call `value_shortlist`. The ruling asks for a pass, a pass
asks no price, and the default composite reads none. A shortlist needs a price
key. A file that names `ApiKey` becomes one of the `secrets` gate's key places,
where `std::fs` and `std::path` are refused, so a tool that named it could not
take a store's path. A priced shortlist from the command line is a tool and a
record of its own.

### Where the answers go

**To the terminal only.** The tool keeps nothing but the journal and the
store, and writes no report. The full ranking is in the store and can be asked
again by a later tool or by M7.

**What a later session entry or pull request may hold:** the counts the tool
prints (filers at each step by verdict and rule, held with and without rows,
scored and listed apart by reason, the liabilities count), the time each call
took, and the requests it sent and refused. **Never** a real company's CIK,
name, ticker, figure, place or score, the contact, or a path on the owner's
machine. The repository is public. The owner relays what they choose.

### Times and costs, and where each comes from

- **First row after about 27 min; requests alone no less than 53 min 19 s for
  31,989 requests; about 53 to 77 min before any download time:** the corpus
  record, from `MAX_REQUESTS_PER_SECOND` and timings over the golden filers.
  Its plain words: "Expect an hour and a half or more". The ruling: "The run
  itself asks EDGAR for several hours."
- **Less computing than that estimate today:** read from the code, not
  measured. `periods::admitted` in `crates/normalize/src/periods.rs` returns
  no period at once for a filer with no kind, so nearly every filer is
  normalized and analyzed over nothing. The requests, and the download of each
  admitted filer's facts, are unchanged.
- **A refusal stop after ten requests, about a second at the pace; a wire
  down, up to ten waits of 30 s:** `policy.rs` and `https.rs`, and the
  stand-in runs.
- **A kill:** the corpus record. **A resume:** one request, the list, before
  the steps go on.
- **Download time, store writes over the corpus, a real pass's length:**
  unknown until one runs. Nothing here was asked of EDGAR.

### In plain words

**What this is.** A command you type in a terminal, in the repository's folder,
that gathers every company's filings from the SEC, works out the figures, saves
them, and at the end shows you what it found. Nothing starts it but you.

**Before the first time.** Make a folder beside the repository, inside the
folder that holds it, for the tool's data:

```
mkdir ../vfi-data
```

**The first time,** type (one line):

```
cargo run --release -p vfi-corpus --bin pass -- --new --new-store --settings preset --registry registry --store ../vfi-data/store --journal ../vfi-data/journal
```

The first time, it builds itself before it starts, which takes some minutes.
Then it asks:

> The SEC asks every program to say who is asking. Type your name and an email
> address, then press Enter:

*Invented:* `Example Person person@example.invalid`. The SEC uses it to reach
whoever is sending the requests. The tool sends it with each request and
nowhere else, and does not show it or save it.

**What you see.** A line every half minute: which stage it is at, how many
companies are done, how many requests went out, and how long it has run. About
half an hour in, it starts saving companies. Expect an hour and a half or more
in all, maybe several hours: it can ask the SEC no faster than ten times a
second, and the download time is unknown until it runs. Keep the computer from
going to sleep while it runs.

**Stopping and carrying on.** Press Enter, and it stops after the company it
is on, and tells you the command to carry on. Ctrl-C stops it at once and is
safe too. The run's number is on every line, *invented:* `pass 1798000000`. To
carry on:

```
cargo run --release -p vfi-corpus --bin pass -- --resume 1798000000 --settings preset --registry registry --store ../vfi-data/store --journal ../vfi-data/journal
```

Do not update the repository or change the settings between stopping and
carrying on: if you do, it tells you, and you start a new run instead. If you
lose the number, start a new run. Nothing is lost but time.

**If the SEC stops answering.** After ten requests in a row bring nothing
back, the tool stops by itself and says what the SEC last answered. Asking on
regardless is how a program gets its address blocked. Carry on later.

**What you read at the end.** How long it took, how many companies were found,
kept, left out or not judged and why, and the default list: who is ranked, who
is left out, and why. Expect the list to leave out almost every company today.
The tool knows the kind of business (an ordinary company, a bank, an insurer)
for only five companies, and it does not work out figures for a company whose
kind it does not know. So this first run tells you how long a run takes, and
shows how large that gap is.

**The next time.** The same as the first, without `--new-store`.

### For the owner

None of this needs the owner's authority by the rules: no anchor, gate, edge,
tier above Structural or protected path moves. Four questions are about your
machine, your contact, what is published and your ruling.

1. **How should the tool take your name and email for the SEC?** Typed when it
   starts, each time, or as part of the command. *Recommendation: typed when it
   starts.* A command is saved in your shell's history file in your home folder
   and is visible to other programs on the machine while the run lasts; a typed
   answer is not.
2. **Where should the saved data live?** *Recommendation: a folder named
   `vfi-data` beside the repository, inside the folder that holds it, named in
   the layout's list of what sits around the repository.* It keeps real
   companies' data out of the public repository and out of the rest of your
   home folder.
3. **What from the run may be written into the repository?** *Recommendation:
   counts and times only,* never a company, its figures or its place on the
   list, your contact or your folders. The repository is public.
4. **Does this first run satisfy your ruling?** It will measure how long a run
   takes and show what the list leaves out and why. It cannot count how many
   ordinary companies lack a total for what they owe, because the tool knows
   the kind of business for only five companies and works out no figures for
   the rest. *Recommendation: run it as soon as the tool exists, and treat that
   count as owed by a second run, after a record decides how kinds are found
   for every company.* The first run's counts are what that record needs to
   plan by.

### The tier: Structural

- **The tool: Routine.** The layout's own home for a development tool, in the
  crate whose work it does, with no edge, dependency, gate or contract. The
  layout's paragraph is amended in the same diff, as the layout asks.
- **The refusal stop, the lock and the path checks: Routine.** Each is the
  caller's, inside the tool, and changes no rule of the funnel, the pass or
  store.
- **The two superseded sentences: Structural.** They are accepted sentences of
  the corpus record, in parts the decider accepted (its tier: "Structural for
  the rest"), and they state how every caller meets the pass and what the
  crate holds under Enforcement.
- **Not Constitutional.** No anchor, gate, tier, protected path, scope,
  contract, schema or edge moves; `allowed_edges` is untouched. The four
  questions above are the owner's as judgements, not by tier.

### The implementing tasks, in order

0. **The owner** answers the four questions. Not a worker's task. Question 4
   decides nothing a task builds.
1. **The tool runs a pass, stops and carries on.**
   - **Owns:** `crates/corpus/src/bin/pass.rs`, new; `docs/layout.md`, its
     development entry points ("There is one today" becomes two, naming this
     tool) and, if the owner accepts question 2, a row of "Around the
     repository" for the data folder; and the `docs/adr/README.md` rows for the
     two sentences superseded above.
   - **Exclusive:** no. The planner orders it against any task owning
     `docs/layout.md` or `docs/adr/README.md`. **Protected:** none.
   - **Does:** the arguments and their refusals; the prompt; the path checks;
     `create` or `open`; the journal's lock; the run's number; the stop line;
     the counting transport and the refusal stop; the counting ledger and the
     progress line; the stop and kill messages. Nothing in `src/lib.rs` or any
     other file of the crate changes.
   - **Tests, in the file, over stand-in transports with no wire, invented
     answers and a store and journal in a temporary directory:** each of the
     six refused when missing, nothing sent, made or opened; a store or journal
     path inside the repository refused; one path for both refused;
     `--resume` with no journal refused; an invented declaration reaches the
     transport as the `User-Agent` header and appears in nothing printed, in
     the journal's bytes, or in the store's and its WAL's; a refused
     declaration's text is not printed; ten requests in a row with no document,
     by status and by a failing wire, stop the pass with the run's number and
     the carry-on command printed and nothing removed, nine do not, and a 200
     between sets the count back; the stop flag stops the pass between filers;
     a resume after either sends the list and asks no filer already judged at
     the step; a second lock on the journal is refused while the first is held
     and taken once it is released.
2. **What the tool prints when a pass completes.**
   - **Owns:** `crates/corpus/src/bin/pass.rs`.
   - **Order:** after task 1. **Exclusive:** no. **Protected:** none.
   - **Does:** the four parts under "What it prints when a pass completes":
     the premises from `held` and the journal, the as-of date, the ranking
     through `rank_stored` and `default_composite()`, its reasons counted, and
     the liabilities count through `Reads::read` and `Registry::kind_of`.
   - **Tests, over invented filers:** an invented operating filer whose facts
     leave out `us-gaap:Liabilities` is counted; one whose total assets are
     unknown is not; an invented filer with no kind is counted as held with no
     rows and listed apart with no year; the premises are those of a filer
     admitted at `stored` in the run, and a run with none ranks nothing and
     says so; nothing is asked of the transport after `Complete`.

No test or gate runs the tool against a source. The tool sends a request only
when a person types its command.

### What was run to check this

A throwaway crate under `$TMPDIR`, outside the repository, on this branch's
crates by path, with a copy of `crates/corpus/tests/support/` (its invented
filers, transports with no wire and driven clock), deleted after:

- **Refused filer after filer.** Pass 100 wrote the invented filer EXHD; pass
  101 answered 403 to every submissions request after the map. Pass 101 ended
  `Complete` after 5 requests, the map and one per filer, 400 ms on the driven
  clock. Every filer was `Unjudged`, "the metadata did not arrive", with "what
  came back" "…answered 403, which is not a document". EXHD stayed held, its
  `stored` verdict `Unjudged`, "kept", "unjudged at" "metadata". A resume of
  101 sent the map alone and ended `Complete`.
- **Unreachable.** A transport answering the map and failing every other
  request: `Complete`, 5 requests, every filer `Unjudged` with "not reached,
  because the stand-in wire is down"; progress was told the seed's count to 4
  and the gate's to 4. A transport failing from the first request: `Err`,
  the map "not fetched", one request.
- **A ranking over kinds and a missing total.** Three invented filers through
  a pass: two assigned `operating` by the support's copy of the registry, one
  of them with `Liabilities` left out of its facts, and one with no kind. The
  two with a kind held four periods; the one with none held 0, its `stored`
  verdict "written", "periods" "0". `rank_stored` with `default_composite()`
  as of 2030-03-04 scored none. The filer missing the tag was listed apart with
  `liabilities_to_assets` and `current_ratio` both `Absent { reasons:
  ["input_unknown"] }` (the invented facts carry no current assets); its kept
  hand-over held `liabilities_to_assets` at 2029-12-31 as `InputUnknown {
  concept: TotalLiabilities }`. The filer with no kind was listed apart with
  `read: None` and `NoYear { passed_over: [] }`.
- **Locks.** With a `LocalStore` open, `File::try_lock` on the store's file
  answered `WouldBlock` for the first handle too. On a journal opened by
  `Journal::at`, a first handle's lock was taken, a second's refused with
  `WouldBlock`, the journal still read under it, and the second's was taken
  once the first was dropped. Across two processes this was not run.

## Alternatives

- **A new crate above `vfi-corpus`.** It would keep both sentences above as
  written and could depend on `vfi-jobs`. It adds up to six lines to
  `allowed_edges` (onto corpus, fetch, store, analyze, normalize and contracts),
  seven if it runs a job through `vfi-jobs`. It changes `scripts/gates.sh`, a
  protected path merging under the owner's label, and the corpus record held
  its own edges Constitutional. The reach is the same as a binary's, so the
  gate would protect nothing more. Rejected for a development tool.
- **Waiting for the shell.** The ruling holds M6 open until a pass runs, and the
  shell is M7, so M6 would wait on M7. The shell is Python and reaches the
  engine by a way not yet decided. GOALS.md: "The command line is for
  development only", and measuring the pass is development. Rejected.
- **A binary of `vfi-fetch`.** Fetch cannot depend on `vfi-corpus`; `deps`
  refuses the edge. **A script under `scripts/`.** The layout puts a tool that
  does a stage's work in the crate, through its interfaces. Rejected.
- **A test marked `#[ignore]` that runs a pass.** A test would hold the contact
  or read it from the environment, which `secrets` refuses, and whatever runs
  tests could run it. Rejected.
- **The declaration as an argument,** as `record.rs` takes it. Question 1.
- **Waiting and asking again on a refusal.** No record or source in the
  repository says how long EDGAR wants a client to wait, and `record.rs`'s
  reasoning is against asking on. Rejected.
- **Re-asking the refused filers on resume.** It changes the corpus record's
  "hands each step only the filers with no verdict at that step in this run",
  for ten filers at most. Rejected; the next pass asks them.
- **Stopping at the first answer with no document,** as `record.rs` does. A
  pass sends thousands of requests, and one answer other than 200 is not known
  to mean a refusal. Rejected for a count of one second's worth.
- **A pass over a few filers.** It needs a seed of part of the list, and its
  completion would remove every held filer it left out. Rejected; the whole pass
  is its own first try.
- **Calling `value_shortlist` too.** Above: it needs a key, and a file naming
  the key's type cannot take a path under `secrets`.
- **A report file beside the store.** A third file of real data, which a person
  could copy into the repository by mistake. The terminal shows the same once.
  Rejected; the store keeps what the ranking reads.

## Consequences

**Easier:**

- The owner can run a pass, stop it and carry it on, with every rule of the
  corpus record as it stands.
- A source that refuses costs a second of requests, not a pass's worth.
- The first run measures a pass's real length, the funnel's counts and how
  large the kind gap is, which every later plan needs.

**Harder:**

- Two of the ruling's three expectations are not met by a pass before kinds
  are found for the corpus. A first run asks EDGAR for every filer's facts and
  keeps rows for almost none.
- Ten filers at most are left unjudged for a run by a refusal stop.
- The contact is typed at every start.
- The development tool and the application meet the pass in two ways, a
  foreground process and a job.

**Expensive to reverse:** nothing. A binary is deleted whole, and the data
folder is outside the repository.

## Enforcement

This applies the secrets invariant and anchors 1 and 2, and edits none.

- **`egress`** reads every Rust source outside `crates/fetch/src/egress/` for
  the names that open a connection, and lets them only there. It reads the
  tool and holds that it opens none: `Https::new()` builds the transport, every
  connection is opened inside the chokepoint, and the counting wrapper names no
  wire.
- **`secrets`** reads every file of `vfi-corpus`, the tool included. It holds
  that the tool reads no environment variable (`env::var`, `env::vars`, and a
  grouped or glob import from `std::env`), finds no home folder
  (`env::home_dir`), spawns no process (`process::Command`, `Command::new`) and
  bakes no file or variable in at compile time, but for
  `env!("CARGO_MANIFEST_DIR")`, which it lets through by name. It lets
  `env::args` through by decision: "argv is its caller's parameter". It does
  not read for the terminal, and a line typed there is not seen by any gate. A
  file naming `ApiKey` would be read as a key's place, where `std::fs` is
  refused.
- **`deps`** reads `vfi-corpus`'s direct dependencies, a binary's included,
  against `allowed_edges`. It holds that the tool adds no workspace edge. It
  does not read packages outside the workspace: an argument library added for
  the tool is held by review and the key record's "a bin adopting `clap`".
- **`build` and `tests`** compile the tool and run its tests over stand-ins.
  No gate runs the tool, and nothing in CI holds a contact.
- **What no gate sees:**
  - that the store and the journal are outside the repository when the tool
    runs. The tool checks, and its test holds the check;
  - that the contact is printed and kept nowhere. Task 1's test;
  - two tools on one store with two journals;
  - that nothing runs the tool unattended. The ruling holds it, and review;
  - what a session entry or pull request says of a real filer. Review.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach. The tool, its refusal stop, its
  lock and its path checks are Routine. The two sentences of the corpus record
  superseded in part are Structural: both are in the parts of that record the
  decider accepted, and neither is an edge. No anchor, gate, edge, contract,
  schema or protected path moves. The four questions under "For the owner"
  were put to the owner in plain words, and the owner answered each:
  - The declaration is typed when the tool starts, and is never an argument:
    accepted.
  - The store and the journal live in a folder named `vfi-data` beside the
    repository, inside the folder that holds it: accepted.
  - Counts and times only may go from a real run into the repository, never a
    company, a figure, a place, the contact or a path: accepted.
  - **The fourth is answered otherwise than this record recommends.** The
    decider put the record's recommendation beside another, and the owner
    took the other. The first use of the tool is a short try: start it, watch
    the first minutes, press Enter. The pass over the whole corpus is run
    once filers of the corpus are kept with rows, which waits on the record
    M6-29 writes. M6 is done by that later pass and not by the short try.
    The reason is in this record's own finding: a whole pass today asks EDGAR
    for every admitted filer's facts and keeps rows for five filers at most.
    The record's text under "For the owner" is left as proposed.
- **Checked:**
  - Forty-seven of the record's quotations, listed by hand, each found word
    for word in the record or code it names.
  - The finding: `periods::admitted` returns no period where the kind is
    `None`, and `registry/filers/` holds five files, three `operating` and two
    `bank`.
  - Against the code: `Registry::kind_of` is public, `Reads::read` gives a
    kept hand-over by CIK, `MAX_REQUESTS_PER_SECOND` is 10, `ANSWER_WITHIN` is
    30 seconds and bounds reads and writes but not the connect,
    `LocalStore::create` opens with `create_new`, and `record.rs` already
    builds `Https` and `Egress` itself.
  - Against the gates: `secrets` lets `env!("CARGO_MANIFEST_DIR")` through by
    name and does not read `env::args` outside a key's place.
  - The secrets invariant: the tool reads no keychain, file or environment
    for the declaration. A line typed at the terminal is handed by whoever
    runs the process, as an argument is.
  - Anchor 1: the tool prints what the engine computed and stored. It is the
    development command line GOALS.md allows, and M7's shell does not go
    through it.
  - The alternatives as argued. A new crate would add up to seven edges for
    the reach a binary already has. A pass over part of the seed set would
    remove every held filer it left out.
  - Not run again: the throwaway runs over stand-in transports. Not checked:
    the lock between two processes, which task 1's test is to hold.
- **Verdict and why:** Accepted. It is the smallest thing that lets a person
  run a pass: one file, in the home the layout already gives such a tool, with
  no edge and no dependency. Every rule of the corpus record for stop, kill,
  resume and removal stands as written. What it adds of its own is at the
  caller and errs toward asking less: it stops after a second's worth of
  requests that brought nothing, where the pass alone would send a request per
  remaining filer and call itself complete. The contact and the data are kept
  out of the repository by what the tool refuses, not by care. Its most
  useful result is one nobody asked it for: a pass keeps rows for five filers.
- **What would have changed it:**
  - A need for an edge, a dependency or a change to `scripts/gates.sh`. The
    tier would then be the owner's, and a new crate would be weighed again.
  - A source in the repository stating how long EDGAR wants a refused client
    to wait. The stop would then follow that source and not a count this
    record reasons to.
  - Real answers other than 200 arriving in runs of ten for ordinary reasons.
    Only a real run shows it, and the count would then be set by a record.
- **Left open, for the tasks and for later:**
  - No connect timeout is set in `https.rs`, so the refusal stop can be slow
    where connections are never accepted.
  - Two tools on one store with two journals are not caught.
  - Task 1 takes the owner's first three answers as given: the prompt, and
    the `vfi-data` row in the layout.
