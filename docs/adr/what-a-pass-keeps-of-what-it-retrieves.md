# A pass that asks EDGAR keeps every document it retrieves, compressed, one file each in a folder beside the store, through a transport of fetch's own; a later run reads them through a second one in place of EDGAR, sends nothing, and claims results only as of the day each was retrieved; it adds no edge, dependency, schema or contract, and supersedes sentences of the corpus and pass records

- **Status:** Accepted
- **Authority:** Structural, with three questions set apart for the owner (see
  "For the owner")
- **Proposed:** 2026-12-24, by `M6-36`
- **Decided:** 2026-12-24, by the decider, and the three questions by the
  owner (see "Decision review")
- **Touches:** a new persistence, the kept folder, written only by fetch, and
  two new public types in fetch that reach it through the `Transport` trait.
  No edge, no dependency, no gate, contract, schema, anchor, setting, constant
  or protected path moves. `pass`, the funnel and `rank_stored` are not
  changed. Nothing is implemented.

  **Superseded in part,** in `who-runs-the-corpus-pass-and-writes-to-store.md`
  (the corpus record):
  - Under Alternatives, of "**Skip the requests for a filer that looks
    unchanged,** by its newest accession": "The facts are not kept". The
    company facts documents are kept, and every other document a pass
    retrieves. The rest of that sentence stands: "no source read says company
    facts change only with a new accession: stale facts would look current".
    So a pass that asks EDGAR still asks for every filer, and the alternative
    stays rejected.

  **Superseded in part,** in `what-runs-a-pass-over-the-whole-corpus.md` (the
  pass record):
  - "**To the terminal only.** The tool keeps nothing but the journal and the
    store, and writes no report." It also keeps, through fetch, the documents
    a pass that asks EDGAR retrieves. "writes no report" stands.
  - "**The only files it makes** are the journal, the store and the two files
    SQLite's WAL keeps beside the store". It also makes, inside the kept
    folder the person names, one file per document, the folders their URLs
    spell, a document's file while it is being written, and the folder's lock
    file.
  - "The person makes the folder once. The tool makes no folder." The tool
    makes no folder but those inside the kept folder the person made.
  - "It names `vfi-corpus`'s own library and what that library already
    depends on: `Https`, `Egress`, `Declaration`, `Pace`, `Journal` and
    `SystemCalendar` from fetch; … Nothing else." It also names `Keeping` and
    `Rereading` from fetch. Fetch is already among what the library depends
    on, so no edge is added.
  - In its Touches line, of the corpus record's Enforcement: "Its binary
    builds the one transport it hands `pass`, `Https`, and EDGAR's `Egress`
    around it." On a run that asks EDGAR it builds `Https` wrapped in
    `Keeping`; on a run over kept documents it builds no transport that can
    send and hands `pass` the `Egress` fetch's `Rereading` builds. "It opens
    no connection itself" and "Names no `ApiKey`" stand.
  - "Only after `Complete`. Everything is read from the store, the journal and
    the registry; EDGAR is not asked again." The kept folder is read too, for
    what it holds; EDGAR is still not asked again.

  **Read, and standing:** the corpus record's review, "a source saying EDGAR's
  company facts change only with a new filing, which would let a pass skip
  unchanged companies"; its "A failure is never stored as an absence of data",
  "Removal happens only at the end of a complete pass" and its rules for stop,
  kill and resume, which this record applies to the folder; its "**Every update
  asks for everything again,**", which holds of every pass that asks EDGAR;
  and its Enforcement sentence above, which holds of the library. The pass
  record's rejected report file ("A third file of real data, which a person
  could copy into the repository by mistake."), weighed under "Where the
  folder lives"; its "**What it cannot check:**", "the disk's free space"
  among it, which holds of the folder too; its table of what the person hands
  the tool, whose six rows stand and which a seventh joins; its "It is typed
  at a prompt, once per start", which holds of every run that sends a request;
  its as-of date, "the day the pass completed, in UTC"; and its "**Expensive
  to reverse:** nothing", which holds of its own decision. The default
  composite record's "Its as-of date is the caller's, the day the list is
  made". The `fetch-normalize` contract's `retrieved_from`. The layout's
  `vfi-data/` row is not an accepted record; task 2 changes it.

## Context

The decider's third ruling in `sessions/2026-12-24-decider-2.md`: "A record on
keeping what the pass retrieves is queued now, as a proposal. Each correction
to a normalization rule costs the owner a whole pass, because nothing retrieved
is kept; the next pass is already owed." It is owed for the correction M6-35's
record proposes. This record does not rest on that record's acceptance.

**What the owner's pass of 2026-12-24 showed,** as counts and times only. They
are the decider's, from that entry; this record derives none of them:

- **Time:** 27,413 s from the first verdict to the last, a pause of 516 s
  included. The metadata step 3,584 s, history 3,051 s, facts with `stored`
  20,773 s. The three sum to 27,408 s, so the pause lies inside one of them;
  the entry does not say which. Without the pause, 26,897 s.
- **Seeded:** 7,935. **At the gate:** 5,078 admitted, 1,146 rejected, 1,711
  unjudged (1,710 whose metadata names no annual report, 1 whose metadata did
  not arrive). **At history:** 5,078 admitted. **At facts:** 5,035 admitted,
  2 rejected (the document held no fact), 41 unjudged, each an answer of 404.
  **Written:** 5,035.
- **The data folder** holds the journal and the store and nothing else. The
  store file is 3,165,179,904 bytes.

No company, ticker, CIK, accession, figure, score or place of that run, no
contact and no path of the owner's machine is in this record, and none was
asked for.

What is fixed and not reopened: the owner's rulings in the pass record's
review, that the data lives in a folder named `vfi-data` beside the
repository and that only counts and times of a real run enter the repository;
the corpus record's pass, its verdicts and its rules for stop, kill, resume and
removal; and `sources-a-task-can-read.md`: nothing is said here of how EDGAR
serves or changes a document that was not read in the repository. No source on
that was opened in this run.

## Decision

### What a pass retrieves, and what of it is kept

Read from `crates/fetch/src/edgar/` and `crates/fetch/src/funnel/`. A pass
asks prices of nobody, so these four are all:

| Request | Step | Kept | Why |
| :--- | :--- | :--- | :--- |
| EDGAR's list of filers, `https://www.sec.gov/files/company_tickers.json` | seed | yes | a run over kept documents seeds from it; without it, it reads nothing |
| A filer's submissions document, `https://data.sec.gov/submissions/CIK##########.json` | gate, history, facts | yes, one copy | the gate judges on it, history reads it, and the facts step joins `report_period_end` from it |
| Its overflow pages, `https://data.sec.gov/submissions/<name>` | history, facts | yes, one copy each | the history and the join read every page |
| An admitted filer's company facts, `https://data.sec.gov/api/xbrl/companyfacts/CIK##########.json` | facts | yes | it is what normalize reads |

**One copy per request.** The corpus record: "A pass reads a filer's
submissions document at the gate, the history step and the facts step, and its
overflow pages at the last two." Each answer that is a document replaces the
kept copy whole, so a pass that asks EDGAR keeps one copy of each: for a filer
the facts step reached, the copy from the facts step; for any other, the last
step's that reached it. A run over kept documents hands that one copy to every
step that asks for it. In the pass that asked, the gate judged on an earlier
answer than the copy kept; where EDGAR answered differently hours apart, a run
over kept documents can judge that filer otherwise at the gate.

**An answer that is no document keeps nothing.** A 404, any status other than
200, and a request with no answer write nothing to the folder. The journal
already holds the verdict and its reason, "answered 404", as the funnel
records it. An earlier copy for that request stands until the run completes
(below).

**Only EDGAR's.** `Keeping` keeps only a request whose host `hosts.rs` gives
to EDGAR, so a price or Tiingo's published files are never kept, whatever
transport they pass through.

### In what form

**The body, as `Response` holds it.** `Response` in
`crates/fetch/src/egress/mod.rs` holds "The body, as it arrived and
undecoded". `record.rs` says what stands between that and the wire: "Between
the bytes on the wire and the body a case holds sit the decodings [`Https`]
undoes, the redirect it refuses to follow, and the answers it will not read as
a document at all". The body is kept: what the funnel reads, and byte for
byte what `record.rs` writes into a fixture. The wire's bytes, the chunked
framing and the headers, are not kept.

**One file per document, compressed.** Each file is one line of text, then the
body compressed with DEFLATE in zlib's wrapping, whose check value a reader
tests. The line holds a format word and version, the URL, the status (always
200, since nothing else is kept, and written so the file says it), when it was
retrieved (RFC 3339, UTC, to the second, through the pass's `Calendar`), the
run (`pass <n>`), and the body's length. The file sits at
`<kept folder>/<host>/<path>.kept`, the URL spelled as a path the way
`record.rs` and the golden harness spell one, segment by segment; a URL with a
segment that is empty, `.`, `..` or not plain letters, digits, `-`, `_` and
`.` is not kept. It is written as `<name>.part` and renamed over the old file,
so a kill leaves the old document or the new one whole, never part of one.
Nothing is synced to disk per file: a file a crash left damaged fails its
length or check value and is read as not kept.

**Kept nowhere:** the declaration of who is asking, as the pass record already
has it. `Keeping` reads a request's URL and host and never its headers; the
file holds no header of the request or of the answer.

**No dependency is added.** `std::fs` for the files, and `miniz_oxide` for
DEFLATE, already a dependency of `vfi-fetch` (`crates/fetch/Cargo.toml`, for
the zip around the ticker list) and of `vfi-store`. Fetch's manifest calls it
"Inflate, and only inflate"; task 1 rewrites that comment, since fetch would
now compress too. The same version and features: nothing enters `Cargo.lock`.

### Which crate writes and reads them, and through what

**`vfi-fetch`, in a module of its own, `crates/fetch/src/kept/`,** outside
`crates/fetch/src/egress/`. Two public types, and the folder's format is
private to the module:

- **`Keeping<T: Transport>`**, a `Transport` that hands every request to the
  `T` it wraps and returns the answer unchanged; where the answer is 200 and
  the host EDGAR's, it writes the document first. Built with the kept folder,
  the run and a `Calendar`. Where a document cannot be written (a full disk,
  a refused write), the answer is still returned, and `Keeping` reports it for
  the caller's stop check to read.
- **`Rereading`**, a `Transport` with no wire under it, answering each request
  from the folder: status 200 and the kept body where a file for that URL is
  there, its line names that URL, its check value and length hold, and it was
  retrieved no later than the moment the run began; otherwise an
  `io::Error` saying which ("no document is kept for this request", "the kept
  document was retrieved after this run began", "the kept document fails its
  check"), which `Egress` reports as not reached. `Rereading::egress(folder,
  not_after)` builds EDGAR's `Egress` around it with a pace over a clock that
  does not wait and an invented declaration under `example.invalid`, named
  once in the module, since `Egress::new` takes one and no request leaves.
  Both are private to the module, so no caller can build that `Egress` around
  a transport that sends. `policy.rs`'s "it arrives as a parameter and is
  never a literal here" is about the person's declaration in that file; this
  one names nobody and reaches nobody.

Beside them, one function removes the documents a completed run did not
retrieve (below), and the folder's lock (below).

**Why fetch.** The documents are fetch's input: written where they arrive and
read back by fetch's own funnel through the trait the funnel already takes.
Normalize, analyze and store never see the folder. So:

- **"Local persistence, written only by the engine":** fetch writes it.
- **"Storage sits behind an interface":** the funnel and `pass` reach the
  folder only as a `Transport`, and know nothing of how a document is kept.
  The tool names the two types, as it names `LocalStore` and `Journal`.
- **"Data flows one way":** a document goes from fetch to fetch. No value
  from a later stage reaches an earlier stage's input, so it holds even under
  the strict reading the corpus record set aside.
- **A component many stages depend on:** one module of one stage, with an
  explicit interface from its first day, so a second consumer (M7's caller)
  needs no record for the interface.
- **`deps`:** no workspace edge. `vfi-corpus>vfi-fetch` is already allowed.

**Weighed and not taken:**

- **`vfi-store`.** Its schema under `crates/store/schema/` is a protected
  path, so a table for documents is an exclusive task merging under the
  owner's label. A store holds analyze's output, and handing fetch a document
  from it is a later stage's persistence feeding an earlier stage. And the
  owner's pass used `--new-store`: documents inside the store would go with
  every new store. The store's file would also grow by the folder's whole
  size.
- **The tool alone**, both types in `pass.rs` beside its counting wrapper.
  One file would change and fetch none. But the folder's format would live in
  a binary, M7's caller of `pass` would copy it, and the layout says a tool
  "does the stage's work and must do it the way the stage does — through the
  same interfaces". Keeping what EDGAR sent is fetch's work.
- **`vfi-fetch` but inside `egress/`.** The chokepoint is one of the `secrets`
  gate's key places, where `std::fs` is refused. The module stays outside it,
  where `egress` holds that it opens no connection.

**The corpus record's "The crate names no `ApiKey` and opens no transport. It
is handed its transports".** The library: unchanged, still handed its
transports. Its binary: under the pass record's row in `docs/adr/README.md`,
it builds `Https`; now it wraps it in `Keeping`, or on a run over kept
documents takes `Rereading::egress`, and neither opens a connection outside
`crates/fetch/src/egress/`. Task 2 adds a row for the pass record's sentence
superseded above.

### How a later run reads them in place of EDGAR

**What a person types:** the pass command with `--from-kept <folder>` in place
of `--kept <folder>` (see "In plain words"). A run over kept documents is a
pass by every rule of the corpus record: `--new` gives it a number of its own,
the run's start in seconds since the epoch; it seeds, gates, takes history and
facts, normalizes, analyzes, writes or leaves each filer unchanged, records
`stored`, and at completion removes what the corpus record removes.

**What holds that it sends no request:**

- On `--from-kept` the tool never calls `Https::new` and shows no prompt; it
  takes `Rereading::egress`. Task 2's test hands the tool a transport factory
  that fails the test if called.
- `Egress<Rereading>` has no wire under it: the `egress` gate refuses every
  name that opens a connection outside `crates/fetch/src/egress/`, and it
  reads `crates/fetch/src/kept/`.
- `--kept` and `--from-kept` together are refused, and so is neither.

**Which steps run again:** all four, each reading the folder, and normalize,
analyze and the store write for every filer the facts step admits. The corpus
record's write test decides what is written: a corrected rule changes the
history or the method version, so every filer it changes is rewritten. A
correction that needs a document a pass does not retrieve is not served:
that needs a pass that asks EDGAR, as now.

**The journal:** verdicts as any pass writes them. Each carries `source`, the
URL the kept document answers, the request it came back from; and `when`, the
moment this run judged it. A request with no usable document is `Unjudged`
with the reason `Rereading` gave. `retrieved_from` in the hand-over holds
what `contracts/fetch-normalize/v2.toml` says: "the request the document came
back from, recorded by the retrieval rather than published by the document".
It is the same request, answered on the day the document was retrieved. No
contract moves, and the day does not cross to normalize, which reads none.

**A resume** is `--resume <number>` with the same `--from-kept`. The corpus
record's rules hold: the list is read again, each step is handed only the
filers with no verdict at it in the run, and a change of premises or registry
is `Unresumable`. `Rereading` reads nothing retrieved after the run's number,
its start, so a pass that asked EDGAR between a stop and the resume cannot mix
newer documents into the run: what it replaced reads as not kept, and those
filers stay as the store held them. The tool prints the carry-on command with
`--from-kept`. **It cannot tell** a run over kept documents resumed with
`--kept`: that resume asks EDGAR for the rest. Stated under Enforcement.

**A held filer with no document kept:** `Unjudged` at the step whose request
found none, so `stored` is `Unjudged`, kept, and its rows stand, `written`
naming the run that wrote them. A held filer the kept list does not name is
removed at completion, as "the seed set no longer names it".

**The refusal stop** (ten requests in a row with no document) guards a source,
and no source is asked, so a run over kept documents does not take it. The
tool counts, and prints, the requests that found no document kept.

### Stale, and what a run over kept documents may claim

**Stale** here means: EDGAR would now answer the same request with other
bytes. Nothing in the repository says when that happens, so no run judges it.
A kept document is told from another by its line alone: when it was
retrieved, and by which run.

**What a run over kept documents claims:** results as of the day each document
was retrieved, and nothing newer.

- **What a person reads.** When such a run stops or completes, the tool prints
  how many documents it read, of each kind, the earliest and latest moments
  they were retrieved, and the runs that retrieved them.
- **The ranking's date.** The default ranking is made as of the day the list
  is made, as the default composite record and the pass record have it. Its
  "out of date" is judged against that day. A filer read from an old document
  can be listed apart as out of date where a newer year is filed with EDGAR
  and not kept: true of what the tool holds that day, and the cure is a pass
  that asks EDGAR. A ranking as of the retrieval day was weighed and not
  taken (Alternatives).
- **A store read from documents of different days.** A store holds each
  filer's `written`, the run that wrote it, and not the day its documents
  were retrieved. That day is in the folder while the document stands, and
  nowhere once it is replaced. Within one pass that asked EDGAR, every
  document was retrieved during that pass, 27,413 s last time. Documents of
  earlier days remain only where a pass that asked EDGAR stopped and was not
  carried on, until a later one completes. Stated as a gap.

### A pass that asks EDGAR, over a folder that holds documents

- **A document answer** replaces the kept file whole. Nothing is kept beside
  it.
- **An answer that is no document** writes nothing; the earlier copy stands
  for now.
- **Stopped or killed part-way:** nothing is removed. A file is replaced only
  by its rename, so a kill costs at most the document in flight, which keeps
  its old copy. Filers not reached keep their earlier copies, as they keep
  their rows: the corpus record's "Not reached: stopped or killed | rows kept;
  no verdict".
- **At completion,** after the corpus record's removals, every kept file whose
  line names another run is removed, with any `.part` file. So a completed
  pass leaves the folder holding what it retrieved and nothing else: a copy
  behind a 404 goes, as does a filer the gate now rejects or the list no
  longer names. Its rows stand or go by the corpus record, which never read the
  folder.
- **A run over kept documents** writes and removes nothing in the folder.

### Where the folder lives, and what holds it there

**`vfi-data/kept/`,** beside the store and the journal in the folder
`docs/layout.md` lists, made once by the person. Never in the repository.

**What the tool does, beside what the pass record has it refuse for the store
and the journal:**

- It refuses a kept folder whose real place is inside the repository, by the
  same check it makes of the store and the journal.
- It refuses a kept folder that does not exist: the person makes it.
- It refuses a kept folder inside which the store or the journal lies, since
  completion removes files from the folder. Removal touches only `.kept` and
  `.part` files under the host folders in any case.
- It takes an exclusive lock on `<kept folder>/lock` for the call, as it does
  the journal, so two runs never share a folder.
- An `Io` failure keeping a document stops the pass at the next filer with the
  document named, nothing removed, and the carry-on command, as store's `Io`
  does. The filer in flight has its verdict, so its document is not asked
  again in the run; at completion its older copy goes, and a run over kept
  documents leaves it as the store holds it.

**The pass record's rejected report file:** "A third file of real data, which
a person could copy into the repository by mistake." The kept documents are
not a report: they are what EDGAR publishes to anyone, and `fixtures/fetch/`
already commits seven company facts documents. They are still the data of a
real run, and the owner ruled that only counts and times of one enter the
repository. So they are held where the store and the journal are, by the same
refusal. A report was refused because the terminal showed the same once; the
documents are refused nothing because nothing else can stand in for them.

**What the tool cannot check,** as the pass record says of the store and the
journal: that the folder is the one beside the repository rather than
anywhere else outside it; that a backup or a synced folder copies it
elsewhere; the disk's free space, which a failed write answers only once it is
spent.

### What the folder costs in bytes

**From the repository's files,** confirmed by their sizes on this branch:

- Seven company facts documents of six filers under `fixtures/fetch/` (one
  filer's document twice, the same 269,954 bytes): 229,361 to 1,843,423
  bytes.
- Twelve submissions documents: 800 to 158,506 bytes. The 800 is an overflow
  page, the only one committed, and three are one filer's document (8,585
  twice and 8,779). The smallest document that is not a page is 1,450 bytes.
- EDGAR's list as `fixtures/fetch/` records it whole: 794,753 bytes.

**Compressed:** each file raw DEFLATE at level 6, the level store uses, with
Python's `zlib` standing in for `miniz_oxide`, which was not run; its output
is close but not byte-identical. Company facts: 21,971 to 123,429 bytes (6.7%
to 9.6% of the body, the largest compressing most). Submissions documents:
653 to 25,234 bytes. The list: 218,266 bytes. The zlib wrapping adds 6 bytes a
file and the line about 150.

**Multiplied by the counts above.** The documents a pass of that shape keeps:
7,934 submissions documents (every filer at the gate but the one whose
metadata did not arrive), 5,037 company facts documents (the 5,035 admitted
and the 2 whose document held no fact; the 41 answered 404 keep nothing), and
one list:

| | Least | Most |
| :--- | ---: | ---: |
| Company facts, as received | 1,155,291,357 | 9,285,321,651 |
| Submissions, as received | 11,504,300 | 1,257,586,604 |
| The list, as received | 794,753 | 794,753 |
| **All, as received** | **1,167,590,410** | **10,543,703,008** |
| Company facts, compressed | 110,667,927 | 621,711,873 |
| Submissions, compressed | 5,180,902 | 200,206,556 |
| The list, compressed | 218,266 | 218,266 |
| **All, compressed** | **116,067,095** | **822,136,695** |

Beside the store's 3,165,179,904 bytes: compressed, about 0.04 to 0.26 times
the store; as received, about 0.37 to 3.3 times it. The lines add about
2,000,000 bytes over some 13,000 files.

**What six filers cannot show of five thousand.** They were recorded to show
cases, not drawn to show sizes, and the corpus record counts the facts of five
of them at 1,157 to 12,083; nothing in the repository shows the largest filers'
documents. So the top of the range is the largest of six, not of the corpus,
and the compression measured on six may not hold for the largest. The count of
overflow pages is in no record or entry, and one 800-byte page is committed,
so pages are left out of the range. The list the pass received is taken at the
committed one's size.

**What replaces the estimate:** the bytes kept of each kind (list,
submissions, pages, company facts), as received and on disk, with their file
counts. `Keeping` counts what it wrote in the call, and the tool sums the
folder's files at the end. The tool prints both when a pass completes, and
when it stops (task 3).

### What a run over kept documents costs in time

From the step times above and the corpus record's own figures:

| | Figure | From |
| :--- | ---: | :--- |
| Requests at the seed and metadata steps | 7,936 | the list, and one per seeded filer |
| Requests at the history step | at least 5,078 | `1 + p` per filer admitted at the gate |
| Requests at the facts step | at least 10,113 | 5,078 company facts, and a submissions document for at least the 5,035 admitted |
| Their pace alone, at `MAX_REQUESTS_PER_SECOND` (10) | at least 2,313 s | `crates/fetch/src/policy.rs`, over 23,127 requests |
| One small request on that run | 0.387 to 0.601 s | the metadata step over its filers, without and with the pause; the history step over its filers, at least one request each |
| Normalize and analyze, per filer | about 0.181 s | the corpus record's mean over the five golden filers, "a floor" |
| Deflating the largest company facts document | 0.008 to 0.009 s | Python's `zlib`, ten runs three times, this machine |
| Inflating it | 0.00025 to 0.00031 s | the same, fifty runs three times |

**What a kept folder saves, as far as these figures tell:**

- **The metadata and history steps,** 6,635 s, or 6,119 s should the pause
  lie in them: nothing but requests and the reading of small documents. A run
  over kept documents reads them from disk instead, a time not measured.
- **Of the facts step,** at least its pace, 1,011 s. If a request there cost
  what a small one cost at the other steps, its requests took at least
  3,914 s; that is an inference from the other steps, not a measurement of
  this one. The rest, at most 16,859 s, is the larger document's download,
  normalize, analyze and the store's writes, and the figures do not split it.
  Normalize and analyze alone are at least about 911 s over 5,035 filers.
- **So a run over kept documents takes** at least about 911 s plus the
  store's writes, never measured, plus reading; and at most about 19,767 s
  by the pace alone, or 16,864 s by the inference. Against 26,897 s for the
  pass, it saves at least about 7,130 s, and about 10,033 s by the inference.
  Keeping costs a pass that asks EDGAR about 45 s of deflating at most for
  the company facts documents, at the largest one's time for each; the small
  documents' time and the writes are not measured.

**What a run would have to print to tell the rest,** per step: the time spent
inside the transport (on the wire, or reading the folder), the time in the
store's writes, and the rest (the pace's waits, normalize, analyze); and the
bytes received. The tool can take the first by its counting wrapper and
`Rereading`'s own count, and the second by wrapping the store it hands
`pass`, which `pass` takes as any `Writes`. Normalize and analyze apart would
need `vfi-corpus`'s library to time them, which no task here owns. Task 3
prints the three when a pass or a run over kept documents completes.

### How the tasks stand to the owner's next pass

Nothing is kept today. The first pass after the tool keeps documents still
asks EDGAR for everything, and fills the folder. **For it to be the last pass
a rule change needs, this record must be accepted and tasks 1 and 2 merged
before it runs;** task 3 before it too, so that it prints the bytes and times
that replace this record's estimates. Nothing here waits on M6-35's record or
its tasks: if they merge after that pass, their correction is applied by a run
over kept documents; if before, that pass applies it as it fills the folder.

### In plain words

**What this is.** Today the tool fetches every company's filings from the
SEC, works out the figures, and throws the filings away. So when a rule for
reading filings is corrected, the only way to apply it is to fetch everything
again: about seven and a half hours last time. This keeps the filings it
fetched, squeezed small, in a folder next to the saved results, so a
correction can be applied from them without asking the SEC.

**Before the next pass,** once: make the folder.

```
mkdir ../vfi-data/kept
```

**The next pass** is the command you typed last time, with
`--kept ../vfi-data/kept` at the end (one line):

```
cargo run --release -p vfi-corpus --bin pass -- --new --settings preset --registry registry --store ../vfi-data/store --journal ../vfi-data/journal --kept ../vfi-data/kept
```

It asks your name and email as before and takes as long as before, about
seven and a half hours, plus about a minute at most to squeeze the filings,
by a measurement on the repository's largest one. At
the end it also tells you how much space the folder takes. The estimate: about
0.12 to 0.82 GB, maybe more, since the largest companies' filings have never
been measured.

**After a rule is corrected,** update the repository and type the same
command with `--from-kept` in place of `--kept`:

```
cargo run --release -p vfi-corpus --bin pass -- --new --settings preset --registry registry --store ../vfi-data/store --journal ../vfi-data/journal --from-kept ../vfi-data/kept
```

It does not ask your name and email, and sends nothing to the SEC. It works
the figures out again from the kept filings and saves them. How long it takes
is not known yet: somewhere between about a quarter of an hour, plus the time
to save results, which has never been measured, and about five and a half
hours. The next pass's own report will narrow that. Its results are as of the
day the filings were fetched, and it says which days those were. The longer
ago that was, the more companies the list shows as out of date; the cure is a
pass that asks the SEC. Stopping and carrying on work as before, with the
command it prints.

**A later pass that asks the SEC again** is the first command. It replaces
each kept filing with the new one, and at the end clears out any it did not
fetch again. If you stop it part way, the kept filings it had not reached
stay as they were until a pass completes.

### For the owner

None of this needs the owner's authority by the rules. Three questions are
about your disk, your folders and when to run.

1. **Keep the filings, and squeezed small?**
   - *Squeezed (recommended):* about 0.12 to 0.82 GB on the six companies the
     repository has, maybe more, for a correction then taking somewhere
     between a quarter of an hour plus saving time and about five and a half
     hours, and about a minute more per pass at most.
   - *As they arrived:* about 1.2 to 10.5 GB, for no measured gain in time;
     the one advantage is that a person can open a filing in a text editor.
   - *Keep nothing:* no space, and each correction costs a whole pass that
     asks the SEC: about seven and a half hours, and 23,000 requests or more
     to the SEC.
2. **Where should the filings live?** *Recommendation: `vfi-data/kept`,
   beside the saved results and the journal,* in the folder you already made.
   Any folder outside the repository costs the same bytes and the same hours;
   the tool checks only that it is outside the repository. Like the saved
   results, it is copied wherever a backup or a synced folder copies
   `vfi-data`.
3. **Hold the next pass until this is built?** *Recommendation: yes,* if it is
   accepted. Building it is two small tasks before the pass, and a third for
   its report. Not waiting costs the next correction another whole pass, about
   seven and a half hours and the requests above.

### The tier: Structural

- **The module in fetch, its format, and the tool's arguments: Routine.**
  Inside two crates, with no edge, no dependency new to the workspace or to
  fetch, no gate and no contract.
- **Two new public types in fetch reaching a new persistence: Structural.**
  The template names "new interfaces" Structural.
- **The superseded sentences: Structural.** One is of the corpus record, in
  an alternative of the parts the decider accepted; six are of the pass
  record, which the decider accepted as Structural.
- **No storage schema or contract:** `crates/store/schema/` and `contracts/`
  are not touched; the kept file's format is fetch's own and private.
- **No new dependency:** `miniz_oxide` is already fetch's.
- **No anchor:** anchors 1 to 6 and the invariants above hold as argued under
  "Which crate writes and reads them". Not Constitutional.
- **The three questions** are the owner's as judgements, not by tier.

### The implementing tasks, in order

0. **The owner** answers the three questions. Not a worker's task.
1. **Fetch keeps and rereads documents.**
   - **Owns:** `crates/fetch/src/kept/`, new; `crates/fetch/src/lib.rs`, its
     exports; `crates/fetch/Cargo.toml`, the comment on `miniz_oxide` only;
     `crates/fetch/tests/kept.rs`, new.
   - **Exclusive:** no. Ordered against any task owning
     `crates/fetch/src/lib.rs` or `crates/fetch/Cargo.toml`.
     **Protected:** none.
   - **Tests, over stand-in transports with no wire, invented documents and a
     folder in a temporary directory:** a 200 from an EDGAR host is kept and a
     404, a failure and a Tiingo host are not; the kept body is the answer's
     body byte for byte; an invented declaration appears in no kept file's
     bytes; a second answer replaces the first whole; a `.part` left by a kill
     is ignored; a document under another URL's file, a truncated file, a
     failed check value and one retrieved after `not_after` each read as not
     kept, with its reason; a run of the funnel over `Rereading` gives the
     verdicts and the hand-over the same funnel gave over the documents
     answered directly; completion removal leaves exactly the files of the
     run named and nothing outside `.kept` and `.part` is touched; the lock
     refuses a second holder.
2. **The tool keeps, and runs over kept documents.**
   - **Owns:** `crates/corpus/src/bin/pass.rs` and its tests;
     `docs/layout.md`, its `vfi-data/` row, "The store and the journal of the
     pass tool", which becomes the store, the journal and the kept documents;
     `docs/adr/README.md`, a row for each sentence superseded above.
   - **Order:** after task 1. **Exclusive:** no. Ordered against any task
     owning those three files. **Protected:** none.
   - **Does:** `--kept` and `--from-kept`, exactly one of them required; the
     folder's checks and lock; no prompt and no
     transport factory on `--from-kept`; `Keeping`'s failure as a stop;
     completion removal after `Complete` on `--kept`; the span of retrieval
     times printed on `--from-kept`; the carry-on command naming the flag
     the run used.
   - **Tests:** each refusal, nothing sent, opened or made; a run over kept
     documents never calls the transport factory and prints no prompt; a pass
     that keeps, then a run over its documents under a changed registry
     rewrites the filers and sends nothing; a held filer with no document kept
     stays with its rows; a stop leaves earlier copies, and completion removes
     what the run did not retrieve; the declaration appears in nothing
     printed, in the journal, the store, its WAL or the folder.
3. **What the tool prints of bytes and times.**
   - **Owns:** `crates/corpus/src/bin/pass.rs`.
   - **Order:** after task 2. **Exclusive:** no. **Protected:** none.
   - **Does:** the bytes and file counts kept of each kind, by the call and in
     the folder, when a pass stops or completes; per step, the time inside the
     transport, in the store's writes, and the rest.
   - **Tests, over invented documents:** the counts and bytes match the files
     written; the three times are printed and sum to the step's.

No test or gate runs the tool against a source.

## Alternatives

- **Leave things as they are.** Each correction costs a whole pass that asks
  EDGAR: 27,413 s last time, at least 23,127 requests, and the owner's
  machine kept awake. Rejected by the ruling's own reasoning.
- **Keep the company facts documents alone.** About 111 to 622 MB compressed
  by the table, saving 5 to 200 MB beside the proposal. A run over them would
  still ask EDGAR for every submissions document and page at three steps: at
  least 18,048 requests, more than three quarters of the pass's, and the
  hours of its metadata and history steps. And facts and submissions would be
  of different days. Rejected.
- **Keep every document a pass retrieves.** Proposed.
- **Keep what fetch hands normalize, the `fetch-normalize` value.** The seed,
  gate and history steps could not run again from it, so a run over it would
  need a second path through `pass` that skips the funnel; a correction in
  fetch, the join of `report_period_end` among it, could not be applied from
  it; and the contract has no encoding, so a second representation of a
  contract would need generating and a check against drift, under "One source
  of truth per value". Rejected.
- **Inside the store's file.** A schema change to a protected path, a later
  stage's persistence feeding fetch, the folder's size added to the store, and
  lost with every new store. Rejected (under "Which crate").
- **Apart from the store, in one file** (an archive, or SQLite in fetch).
  SQLite adds `rusqlite` to fetch, a filesystem package; an archive is a
  format to write by hand; and replacing one document inside either is harder
  than a rename. Rejected for a file each.
- **Keeping each document beside the last one.** Bytes grow by a pass each
  time, and no rule reads an older copy. Rejected; replaced whole.
- **Keeping the body as it arrived, uncompressed.** Ten to fifteen times the
  company facts documents' bytes over the six, for a file a person can read.
  The owner's question 1.
- **Reading kept documents another way than `Transport`,** in the funnel
  itself. Changes fetch's steps and `pass`, where a transport keeps every rule
  of both as it stands. Rejected.
- **Asking for the declaration on a run over kept documents.** No request is
  sent; asking would teach that the contact matters where it does not.
  Rejected for an invented one that reaches nobody.
- **The ranking as of the day the documents were retrieved.** It would
  supersede the default composite record's "the day the list is made" and hide
  how old the documents are: a filer read from an old document would look
  current. Rejected; the list is as of its day, and old documents show as out
  of date.
- **A second binary for a run over kept documents.** It would copy the
  tool's arguments, checks, stop and prints. Rejected for a flag.
- **`vfi-store`, the tool alone, or fetch's chokepoint, as the writer.**
  Rejected under "Which crate writes and reads them".

## Consequences

**Easier:**

- After one pass that asks EDGAR, a correction to a rule that reads what the
  pass retrieves is applied without a request, in at least about 7,130 s less
  than a pass.
- The next pass measures what a kept folder costs, and what part of the facts
  step is requests, writes and the rest.
- A kept document is byte for byte what a fixture would hold, so a later case
  can be recorded from what a pass kept, outside the repository first.

**Harder:**

- The tool makes a third kind of file beside the store and the journal, and
  some 13,000 of them, and the disk's free space is still unchecked until a
  write fails.
- A run over kept documents is as of the day they were retrieved, and the
  store does not record that day per filer.
- One more flag on every command, and one more folder to make once.
- A run over kept documents resumed with `--kept` is not caught.

**Expensive to reverse:** the kept file's format, once folders hold it. A
change makes old files read as not kept, and costs one pass that asks EDGAR to
fill the folder again. The folder itself is deleted whole.

## Enforcement

This applies anchor 2, "Local persistence, written only by the engine",
"Storage sits behind an interface" and the secrets and walled-component
invariants, and edits none.

- **`egress`** reads every Rust source outside `crates/fetch/src/egress/` for
  the names that open a connection. It reads `crates/fetch/src/kept/` and the
  tool, and holds that neither `Keeping` nor `Rereading` opens one: a run
  over kept documents has no wire to send on.
- **`secrets`** reads every member. It holds that the module and the tool read
  no environment variable and spawn no process. The module names no `ApiKey`
  and sits outside the chokepoint and `crates/fetch/src/price/`, so it is no
  key place and may use `std::fs`; a file there naming the key's type would be
  drawn in and refused.
- **`deps`** reads direct workspace dependencies against `allowed_edges`, and
  holds that nothing is added. It does not read packages outside the
  workspace: that `miniz_oxide` keeps its version and features is held by
  `Cargo.lock` in review.
- **`build` and `tests`** compile both and run tasks 1 to 3's tests over
  stand-ins. **`fixtures`, `contracts`, `purity`, `ambient`, `literals`,
  `benchmark`:** nothing they read changes.
- **What no gate sees:**
  - that a kept document is what EDGAR sent. The check value catches a file
    damaged on disk, not one replaced: a file written into the folder with a
    good line is read as EDGAR's;
  - that nothing copies the folder elsewhere: a backup, a synced folder, a
    person copying a document into the repository. The tool checks only the
    path it is handed, and its test holds the check;
  - that a run over kept documents is resumed with the flag it began with;
  - which day a stored filer's documents were retrieved, once they are
    replaced;
  - two runs on one folder: the lock, and task 1's test, not a gate.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach: two new public types in fetch
  that reach a new persistence, and sentences of two accepted records
  superseded in part, each named. No anchor, edge, dependency, gate,
  contract, schema or protected path moves. The three questions under "For
  the owner" are the owner's as judgements about their disk and their run.
  Each was put in plain words with what it costs, and the owner accepted the
  recommendation on each:
  - The documents are kept, compressed: accepted. The owner was told the
    range, about 0.1 to 0.8 GB, and that it is an estimate.
  - They live in `vfi-data/kept`, beside the store and the journal: accepted.
  - The next pass waits until this is built: accepted.
- **Checked:**
  - The bytes as received, worked again by hand from the sizes the record
    gives: 1,167,590,410 and 10,543,703,008.
  - The compressed sizes, taken again over the committed documents with
    Python's `zlib`, raw at level 6: company facts 21,971 to 123,429 bytes,
    submissions documents up to 25,234 and 653 for the smallest that is not a
    page, the list 218,266, and the two totals, 116,067,095 and 822,136,695.
    Each is as the record has it. The decider did not run `miniz_oxide`
    either.
  - The document counts follow from `sessions/2026-12-24-decider-2.md`: 7,934
    is the 7,935 seeded less the one whose metadata did not arrive, and 5,037
    is the 5,035 admitted and the 2 whose document held no fact.
  - Word for word against the two records: five of the six sentences of the
    pass record this supersedes in part, and the two of the corpus record.
    The sixth, quoted with an elision, was read and not matched by a search.
  - `miniz_oxide` is already a dependency of fetch, and `Transport` is the
    trait `Egress` sends through, in `crates/fetch/src/egress/mod.rs`.
  - The record names no company, ticker, figure, rank, contact or path of the
    run.
  - Not checked: the estimates of time, and the gates outside CI.
- **Verdict and why:** Accepted. A correction to a normalization rule costs
  the owner a pass of 27,413 s and at least 23,127 requests today, because
  nothing retrieved is kept, and one such correction is already owed. Kept
  documents make the next pass the last one a rule change needs. The folder
  sits behind fetch's own transport, so nothing after fetch learns it exists,
  a run over kept documents has no wire to send on, and the declaration is
  written nowhere. A pass that asks EDGAR still asks for every filer, so a
  stale document cannot look current, and a run over kept documents claims
  results only as of the day each was retrieved. What no gate sees is listed
  under Enforcement, and none of it puts a wrong figure in the store unseen
  except a file someone writes into the folder by hand.
- **What would have changed it:**
  - A new edge, a dependency new to fetch, or a change to the store's schema
    or to a contract. The record would then cost more than the pass it saves.
  - The declaration, or anything else the owner types, reaching a kept file.
  - A pass that asks EDGAR skipping a filer because its document is kept.
    That is the alternative the corpus record rejected, and it stays
    rejected.
  - A top of the range the owner's disk could not hold. The estimate rests
    on six filers, and task 3 prints what replaces it.
- **Left open, for the tasks and for later:**
  - Tasks 2 and 3 share `crates/corpus/src/bin/pass.rs` with task 3 of
    `which-filings-may-set-a-value.md`, and task 2 shares
    `docs/adr/README.md` with that record's task 2. The planner orders them.
  - The disk's free space is unchecked until a write fails. The first pass
    that keeps prints the bytes, and nothing checks before it.
  - A run over kept documents resumed with `--kept` is not caught. It shows
    the prompt for who is asking, which a run over kept documents never does.
  - The kept company facts documents give the form of every filing that set a
    value, with no request. That is the count
    `which-filings-may-set-a-value.md` waits on.
