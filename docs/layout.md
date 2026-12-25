# LAYOUT

Where everything goes. One kind of artifact, one home, no exceptions.

This is the single source of truth for placement. If you are about to create a
file and cannot find its home below, that is an escalation, not an invitation to
pick somewhere sensible — a home invented mid-run is a home the next agent will
not find.

Some paths here are fixed elsewhere and only recorded here: anything in
`.claude/hooks/protected-paths.txt` has its location set by that list, and
changing it needs human sign-off. This document does not grant itself authority
over those. Where a row below says "protected", that list is what makes it so;
if the two ever disagree, the list wins and this file is the one with the bug.

## The repository

`vfi/` is the repository. Its root holds the constitution, the entry points a
newcomer needs, the Rust workspace manifest, and the tree-wide ignore list.
Nothing else.

| Path | What lives there |
| :--- | :--- |
| `ANCHORS.md`, `AGENTS.md`, `GOALS.md`, `WORKPLAN.md`, `CLAUDE.md` | The constitution. Protected. |
| `README.md` | The front door: what VFI is, and where to read next. |
| `Cargo.toml`, `Cargo.lock` | The Rust workspace manifest and its lockfile. |
| `.gitignore` | What git never tracks, for the whole tree. At the root and nowhere else: git honours an ignore file in any directory, so a second one would make "is this ignored?" a question with more than one answer. |
| `crates/` | The engine. One directory per crate — see naming below. |
| `crates/store/schema/` | The storage format, private to `vfi-store`: `v<N>.sql`, every table and index of a store at schema version N, which creating a store runs byte for byte; and `v<N>.handover`, an invented hand-over in the encoding a store keeps one in, which its tests decode and encode again byte for byte. Protected. Why is `docs/adr/what-store-keeps-and-its-interface.md`. |
| `contracts/` | The typed, versioned contracts between stages (anchor 3), as data. Protected. One directory per contract and nothing else — see below. |
| `registry/` | The mapping from filing tags to canonical concepts, as data. `registry/concepts/` holds the general mapping, one file per published concept; `registry/filers/` holds the per-company half, one file per filer — its overrides, its assertions, and the kind it is assigned. `registry/filings.toml` lists the forms whose facts may answer a period, each with its source; why is `docs/adr/which-filings-may-set-a-value.md`. Not protected, deliberately — see below. |
| `shell/` | The Python presentation shell, including its `pyproject.toml`. |
| `scripts/` | Every operational script. See below. |
| `scripts/tests/` | What those scripts must do, as data: one directory per script under test, named for it, holding one file per case. The harness that runs a corpus is code and lives with the gate that reads it, exactly as the fixture harness lives with the crate it exercises. Nothing here is a script, so nothing here is an exception to the rule below. A guard subsumed by a wider rule may stay uncovered when the property it protected is still pinned by a case and the guard says so in place. |
| `fixtures/` | Golden fixture inputs and their expected results, as data. The harness that runs them is code and lives with the crate it exercises. |
| `benchmarks/` | Benchmark workloads, the committed baseline each one costs, and the thresholds a measurement may drift by, as data. The harness that measures is code and lives with the crate it exercises, exactly as with `fixtures/`. Separate from `fixtures/` because a baseline is not an expected result: a fixture that no longer matches is wrong, and a measurement that no longer matches may be either a regression or a stage that legitimately costs more, which is a judgement the gate reports rather than makes. |
| `tasks/` | The task queue, one file per task. |
| `sessions/` | Session entries, one file per run. |
| `escalations/` | Escalations, one file per stop. |
| `docs/` | Everything written for a reader rather than a machine. |
| `docs/adr/` | Decision records, plus `TEMPLATE.md` (protected). |
| `docs/proposals/` | Drafts an agent cannot install itself, because the destination is protected or outside the repository. |
| `docs/layout.md` | This file. |
| `.claude/` | Agent configuration. `settings.json` and `hooks/` are protected; `rules/` is not — it is the per-language style guidance, owned and edited like any other file. `settings.local.json` is per-machine, untracked, and ignored. |
| `.claude/worktrees/` | Teammate worktrees. Created by the tooling, ignored by git. |
| `.github/workflows/` | CI. Protected. |

Two rules about the root, both load-bearing:

- **No script at the root, and none outside `scripts/`.** One entry point per
  purpose. `scripts/tasks.sh` reads the queue, `scripts/ci-status.sh` checks a
  branch, `scripts/escalate.sh` writes an escalation, `scripts/gates.sh` runs
  every gate (M2, protected). A second script for a job one of these already
  does is a defect, not a convenience. Every script here is covered by the
  gates, so one that declares no shell to parse it under is a defect as well.
- **No new top-level directory without amending this file.** The root is small
  on purpose; it is the first thing anyone reads.

Build output — `target/`, `__pycache__/`, virtualenvs — is never committed and
belongs to whichever tool made it. Its patterns go in `.gitignore`, added by the
change that first produces the output.

## Crate naming

One crate per pipeline stage, because the dependency graph is what enforces
one-way flow (anchor 2). Three names for each crate, mechanically derived from
the stage:

| | Form | Example |
| :--- | :--- | :--- |
| Directory | `crates/<stage>/` | `crates/normalize/` |
| Package | `vfi-<stage>` | `vfi-normalize` |
| Library target and import path | `vfi_<stage>` | `use vfi_normalize::…` |

The directory is bare because its parent already says these are VFI crates. The
package carries the `vfi-` prefix because package names are global and a crate
called `analyze` says nothing about whose it is. The underscore form is Cargo's
own translation of the package name; do not set it by hand.

The stages are `fetch`, `normalize`, `analyze`, and `store`.

A crate that is not a pipeline stage still follows the pattern. Adding one is a
layout change: amend this file in the same diff. There are four today, and
none adds an edge between stages. `jobs`, package `vfi-jobs`, runs a long job
without holding up whoever started it; it sits beside the pipeline rather than
in it, since no stage depends on it and it depends on none. `contracts`,
package `vfi-contracts`, is the code beside the contract files — see below —
and it is a leaf: the stages on either side of a boundary depend on it and it
depends on nothing, which is an edge apiece onto something that is not a stage
and none between stages. `valuation`, package `vfi-valuation`, sits above the
pipeline: it asks fetch for a shortlist's prices and hands each company to
analyze, depending on fetch, analyze and `contracts`, and no stage depends on
it (`docs/adr/which-crate-asks-for-prices-and-calls-analyze.md`). `corpus`,
package `vfi-corpus`, sits above the pipeline beside it: it runs the corpus
pass, handing each filer from fetch through normalize and analyze into store,
and is the one crate that writes to store, depending on fetch, normalize,
analyze, store and `contracts`, and on `valuation` once it prices a
shortlist, and nothing depends on it
(`docs/adr/who-runs-the-corpus-pass-and-writes-to-store.md`).
`scripts/gates.sh` names those edges with the pipeline's own, and is the only
place any of them is written down.

## Contracts

A directory under `contracts/` is one contract, and `contracts/` holds nothing
else. What a contract presents at version N is the single file
`contracts/<name>/v<N>.<ext>`, and `contracts/<name>/versions` records one
`v<N> <sha256>` line per published version, consecutive from v1. That rule
belongs to `scripts/gates.sh` and is stated there; it is repeated here only as
far as placement needs it, and if the two ever disagree the gate is the one that
is read.

A contract is data — bytes a gate digests and freezes, and nothing about one
needs compiling to be read. That is the shape `fixtures/`, `benchmarks/`, and
`scripts/tests/` already have: the data sits at the root, and the code that reads
it lives with the crate that uses it. So the Rust type the stages compile against
is not a contract but the code beside one, and it lives under `crates/` like any
other crate — `crates/contracts/`, package `vfi-contracts`, import path
`vfi_contracts`. One module per contract inside it, named for the contract.

The bytes stay the single source, and the gate that freezes them digests the
file rather than reading it — so a type that drifted from the surface it states
would go unnoticed by every gate that reads `contracts/`. Each module therefore
carries the comparison as its own test: the type's fields read off its own
declaration, the published names read out of `contracts/<name>/v<N>.<ext>`, and
both printed when they part. `cargo test` runs it, so it is the tests gate that
carries it and no gate was added for it.

This settles a collision the first contract was always going to hit, and which
`docs/adr/fetch-normalize-contract.md` and `docs/adr/canonical-concepts.md` both
record and leave to whoever writes it. This file used to call `contracts/` a
workspace member with a `src/`, while the gate reads every directory under
`contracts/` as a contract — so `src` would be a contract with no `versions`
file, and the gate would fail. The layout gives, for three reasons. The
protected-path list puts `contracts/` at the root and never asked for a crate
there, so moving the crate costs nothing the list wanted. The gate is the only
place the shape of a contract is written down, and this keeps it that way. And
the other direction costs a check: a gate that passed over `src` would pass over
it by name, and what would have to go with it is the missing-`versions` report,
which is the one thing that catches a contract published with no record of what
it published.

## The registry

`registry/` holds the tag mapping, in the shape
`docs/adr/tag-concept-registry.md` fixes. Two halves, and both are data:
`registry/concepts/<concept>.toml` says which rules may reach that canonical
concept for any filer, and `registry/filers/<cik>.toml` says what one filer
changes about that — a rule added, a general rule excluded, a value asserted,
and the kind the filer is assigned. Nothing is read from a filer file that is
not about that filer.

Beside the two halves it holds one more file, `registry/filings.toml`: the list
of answering forms, which `docs/adr/which-filings-may-set-a-value.md` fixes. Each
entry is a form whose facts may answer a period and the source that says so.

Data at the root, with the code that reads it in the crate that uses it, exactly
as `fixtures/`, `benchmarks/` and `scripts/tests/` sit. The reader is one
interface owned by `vfi-normalize`, and the registry is reached through it and
no other way.

Not under `contracts/`, and the difference is not cosmetic. A contract is a
boundary between two stages, published whole, one file per version, and frozen;
this has one reader, no producing stage, and changes whenever a filer uses a tag
not yet listed. Its version is the digest of its own bytes rather than a
hand-written sequence, so two runs adding tags collide over nothing.

Not protected, and that is the load-bearing part: adding a tag and writing an
override are ordinary per-filer work, and a signature at that rate would not
slow the registry down, it would stop it — and push the mapping back toward the
branching code the anchor bans. What stands in for protection is the `registry`
gate, which refuses a registry the next change would corrupt.

## Development entry points

A tool a person runs by hand — not part of the shipped application, and not a
test — is a binary of the crate whose work it does: `crates/<stage>/src/bin/`,
one file per tool, run as `cargo run -p vfi-<stage> --bin <name>`. That is
Cargo's own home for one, so nothing is declared anywhere for it to be found and
the build gate compiles it with everything else.

Inside the crate rather than under `scripts/`, because a tool of this kind does
the stage's work and must do it the way the stage does — through the same
interfaces, under the same gates. One that reached around them would be a second
implementation of the stage, and the day the two disagreed the tool would be
believed.

There are two today: `crates/fetch/src/bin/record.rs`, which records a golden
fixture from the live source through the fetch stage's own chokepoint; and
`crates/corpus/src/bin/pass.rs`, which runs a pass over the whole corpus when a
person types it, stops it, and carries it on.

## The shell

All Python lives under `shell/`. The shell displays what the engine produces and
holds no analysis logic (anchor 1), so nothing under `shell/` reads a filing,
computes a metric, or reaches storage directly. Secrets are the shell's job and
are read here, never in the engine.

`shell/` is also the path the Python style rules scope to, and `crates/` is the
path the Rust rules scope to. `.claude/rules/rust.md` names `contracts/` as well,
left from when that directory was a crate; it now matches no Rust, and correcting
it belongs to a run that owns `.claude/rules/`.

## One file per item

`tasks/`, `sessions/`, `escalations/`, `docs/adr/`, `registry/concepts/` and
`registry/filers/` each hold **one file per item**. Never an index, a log, or a
shared list.

This is not tidiness. Agents run in parallel and unattended; two runs appending
to one file collide, and the loser's record is lost or the merge is a conflict
nobody is awake to resolve. Separate files cannot collide — git merges two new
files without being asked. The same reasoning is why the queue is a directory
and not a list inside WORKPLAN.md, and why nothing anywhere records status: it
is derived from branches and merge history, so it cannot go stale.

Naming:

| Directory | File name | Example |
| :--- | :--- | :--- |
| `tasks/` | `<task-id>.md` | `tasks/M1-04.md` |
| `sessions/` | `<YYYY-MM-DD>-<task-id>.md` | `sessions/2026-07-28-M1-04.md` |
| `escalations/` | `<YYYY-MM-DD>-<task-id>.md` | `escalations/2026-07-28-M1-04.md` |
| `docs/adr/` | `<slug>.md`, named for the decision | `docs/adr/gui-toolkit.md` |
| `registry/concepts/` | `<concept>.toml`, named for the published concept | `registry/concepts/revenue.toml` |
| `registry/filers/` | `<cik>.toml`, ten digits, left-padded with zeros | `registry/filers/0000320193.toml` |

A run with no task id — the lead and the decider claim none — uses a short slug
for the subject instead: `sessions/2026-07-28-lead.md`. If the name is already
taken, append `-2`, then `-3`. ADRs are never numbered, because parallel
proposers collide on numbers but not on names.

A task's own file is deleted by the branch that finishes it, in the same diff.
The queue drains itself.

An escalation is an open item, not history. The change that resolves it deletes
its file in the same diff, exactly as the branch that finishes a task deletes the
task file: `escalations/` holds only what is still waiting, and status is derived
from presence, never from an annotation. A resolution that produces no repository
change — a question answered, a decision recorded elsewhere — is closed by the
human deleting the file, or by the first run that acts on the answer. The record
of what was asked and how it was settled is the file's git history and the
resolving pull request.

Session entries are the opposite case. They are the durable record that makes
deleting task files and escalation files safe, so they are never pruned. The
directory is self-sorting by its date-prefixed names and nothing enumerates it;
growth costs nothing.

## Around the repository

The workspace directory containing `vfi/` holds what an agent must not be able
to edit. The separation is the point: a wrapper an agent can rewrite is not a
wrapper.

| Path | What it is |
| :--- | :--- |
| `run.sh` | The run wrapper. Owns preflight, the lock, the wall-clock limit, and claim release. Outside the repo deliberately. |
| `prompts/` | One file per role: `lead.md`, `decider.md`. Read by `run.sh`. |
| `vfi-work/` | Run scratch, created by `run.sh` and never committed: `worker-<n>/` clones, `logs/`, and the per-worker lock. |
| `com.vfi.agent.<role>.plist` | Reviewed LaunchAgent definitions, staged here before a human installs them to `~/Library/LaunchAgents/`. |
| `vfi-data/` | The store, the journal and the kept documents of the pass tool, `crates/corpus/src/bin/pass.rs`: `kept/` holds one compressed file for each document a pass retrieved from EDGAR, which a later run reads in place of EDGAR. Made by a person, `kept/` included, and never committed: outside the repo so that nothing from a real filer is committed by accident, as `docs/adr/what-runs-a-pass-over-the-whole-corpus.md` and `docs/adr/what-a-pass-keeps-of-what-it-retrieves.md` decide. |

An agent that needs a change out here writes the draft to `docs/proposals/` and
stops. It does not install it, and it does not work around the fact that it
cannot.

## Amending this file

A new kind of artifact gets its home here first and is created second. The
amendment is part of the same diff as the work that needed it, so the map is
never behind the tree.

Placement is a routine decision (see `docs/adr/TEMPLATE.md`) except where it
touches a protected path, a contract, or a schema — then it is an ADR, and the
ADR lands before the move.
