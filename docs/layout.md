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
| `shell/` | The Python presentation shell: its manifest and lock, its Python, its QML and its tests, and the engine's one module where a build puts it. See below. |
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
layout change: amend this file in the same diff. There are five today, and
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
shortlist, and no stage depends on it
(`docs/adr/who-runs-the-corpus-pass-and-writes-to-store.md`). `boundary`,
package `vfi-boundary`, sits above `corpus`: it is the one door the shell
reaches the engine through, built as the Python module `vfi_boundary`, and
nothing depends on it but the shell. It may depend on `corpus`, `jobs`,
store, analyze, `contracts` and fetch, and its manifest lists the ones it
uses (`docs/adr/how-the-shell-reaches-the-engine.md`). It has no Rust tests,
since a test target would have to link a Python; its tests are the shell's.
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

| Path | What lives there |
| :--- | :--- |
| `shell/pyproject.toml` | The manifest: the one package the shell requires, at one exact version, and the versions of Python it runs under. Why that package is `docs/adr/gui-toolkit.md`. |
| `shell/requirements.lock` | The lock: every package an install brings, each at one exact version, with the digest of every file the index offers for it, whatever the system. Generated from the manifest and never edited by hand. |
| `shell/vfi_shell/` | The Python, one package: it starts the application, and it is where every model and every call to the engine will live. `python -m vfi_shell` runs its `__main__.py`. |
| `shell/vfi_shell/qml/` | Every QML file of the shell, in this one folder. `Main.qml` is the frame that holds the six views. Each view has a file of its own here, `View*.qml`, over a model in `shell/vfi_shell/view_*.py` and under a test in `shell/tests/test_view_*.py`. `Look.qml` is the look: every size, colour, family and length of time a view may use, each named once. No other file here states one, which `shell/tests/test_look.py` holds. `Field.qml`, `Press.qml`, `Track.qml` and `Place.qml` are the shell's own items that views share: a field, a thing to press, a scroll track, and the place a view is shown in. `Samples.qml` is the page of samples of the look. It types no word: its text, all of it invented, stands in `shell/tests/test_samples.py` beside the tests that hold the page, and `(cd shell && .venv/bin/python -m tests.test_samples)` opens it. `ViewList.qml` is the ranked list, the first view built. The window opens on it with no list. `shell/tests/test_view_list_over_the_engine.py` opens it over invented companies, by the command at its head. `ViewCompany.qml` is one company's page, which a row picked in the list opens, and `CompanyFigures.qml` is its table of figures by year. `shell/tests/test_view_company.py` opens both over invented companies, by the command at its head. |
| `shell/tests/` | The tests, in files named `test_*.py`. Each runs with no screen, in a process of its own. The `shell_tests` gate finds them by that name and place, so a test is added with no change to the gates, and a file of that name anywhere else under `shell/` is refused. A test that loads the engine's module stands in a file that names it, `vfi_boundary`, apart from the tests that load none: the gate runs those files last and builds the module when it reaches them. |
| `shell/.venv/` | The environment the lock is installed into. Made by the gates or by a person, ignored by git, and never committed. |
| `shell/vfi_boundary.so` | The engine, as the one module the shell loads: the library `cargo` builds from `crates/boundary/`, copied here under the name Python looks for. Made by the gates or by a person, ignored by git, and never committed. No other compiled file stands under `shell/`. |

The views are QML, and QML is held to what the review of
`docs/adr/gui-toolkit.md` allows it: "for how things look and never for working
anything out". In its words, "Python holds every model and every call to the
engine, and QML holds layout, look and motion alone." So no QML file holds a
function, and `shell/` holds no JavaScript file.

What the shell may install, what its Python may import and what its QML may
import are three lists in `scripts/gates.sh`, which is the only place any of
them is written down. Adding to one is a change to a protected file. Of the
engine the shell imports `vfi_boundary` and nothing else, and what that module
offers is held to the list in `shell/tests/test_boundary_surface.py`.

To make the environment and start the shell, from the repository's root, where
`python3` is a Python the manifest allows:

```sh
python3 -m venv --without-pip shell/.venv
python3 -m pip --python shell/.venv/bin/python install \
    --use-deprecated=legacy-certs --no-cache-dir --require-hashes \
    --only-binary=:all: -r shell/requirements.lock
PYO3_NO_PYTHON=1 PYO3_BUILD_EXTENSION_MODULE=1 \
    cargo build --release -p vfi-boundary
rm -f shell/vfi_boundary.so
cp target/release/libvfi_boundary.dylib shell/vfi_boundary.so
(cd shell && .venv/bin/python -m vfi_shell)
```

Those are the commands the `shell_tests` gate itself runs where the environment
is not there or no longer holds what the lock states, so a whole run of
`scripts/gates.sh` makes it as well. The environment holds no `pip` of its own:
what stands in it is what the lock names. `--use-deprecated=legacy-certs` has
`pip` check the index against the certificates it carries, which is the one way
that works inside an agent's run, and it works outside one too. The tests alone
are `(cd shell && .venv/bin/python -m unittest discover -s tests)`.

The engine's module is made again by every run of that gate, from the tree as
it stands, since one built from older source would answer for what the engine
no longer is. The two variables have the build ask for no Python and link
none: the module is built for Python's stable interface, so one build loads
into every Python the manifest allows. On a Mac the library is
`libvfi_boundary.dylib`, as above, and on Linux `libvfi_boundary.so`; under
`shell/` it is `vfi_boundary.so` on both. It is built under the release
profile, which the workspace's manifest keeps from stripping a library, since
a Mac refuses to load this one stripped.

The lock is made again whenever the manifest changes, by these commands and no
other way, with a `python3` of 3.11 or later. The systems named are those the
index offers a file for at the pinned version:

```sh
work="$(mktemp -d)"
python3 -c 'import sys, tomllib
print(*tomllib.load(open(sys.argv[1], "rb"))["project"]["dependencies"], sep="\n")' \
    shell/pyproject.toml >"$work/requires.txt"
for platform in macosx_14_0_universal2 manylinux_2_34_x86_64 \
    manylinux_2_39_aarch64 win_amd64 win_arm64; do
    python3 -m pip install --use-deprecated=legacy-certs --no-cache-dir \
        --dry-run --ignore-installed --quiet --only-binary=:all: \
        --python-version 3.12 --platform "$platform" --target "$work/unused" \
        --report "$work/$platform.json" -r "$work/requires.txt"
done
python3 - "$work"/*.json >shell/requirements.lock <<'EOF'
import json, re, sys

held = {}
for report in sys.argv[1:]:
    for item in json.load(open(report))["install"]:
        name = re.sub(r"[-_.]+", "-", item["metadata"]["name"]).lower()
        version, digests = held.setdefault(name, (item["metadata"]["version"], set()))
        if version != item["metadata"]["version"]:
            sys.exit(f"{name} resolves to two versions")
        digests.add(item["download_info"]["archive_info"]["hashes"]["sha256"])
print("# Generated from shell/pyproject.toml, and never edited by hand: docs/layout.md")
print("# has the commands. Every package an install brings, each at one version, with")
print("# the sha256 of every file the index offers for it.")
for name in sorted(held):
    version, digests = held[name]
    print(" \\\n    ".join([f"{name}=={version}"] + [f"--hash=sha256:{digest}" for digest in sorted(digests)]))
EOF
```

`pip` resolves the manifest once for each system and downloads no package to
do it; what is written is every package it would install and the digest the
index gives for each file. The `shell_packages` gate then holds the result to
the manifest and to its list.

The Python style rules scope to the `.py` files under `shell/`, the QML rules to
its `.qml` files, and `crates/` is the path the Rust rules scope to.
`.claude/rules/rust.md` names `contracts/` as well, left from when that
directory was a crate; it now matches no Rust, and correcting it belongs to a
run that owns `.claude/rules/`.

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
| `vfi-data/` | The store, the journal and the kept documents of the pass tool, `crates/corpus/src/bin/pass.rs`: `kept/` holds one compressed file for each document a pass retrieved from EDGAR, which a later run reads in place of EDGAR. `spent` is the journal of the requests sent to the price source, one entry for each, which its allowance is counted from, by `docs/adr/price-allowance-between-sessions.md`. The shell works out where this folder stands in `shell/vfi_shell/places.py`, by `docs/adr/where-the-shell-keeps-the-key-and-learns-its-paths.md`. Made by a person, `kept/` included, and never committed: outside the repo so that nothing from a real filer is committed by accident, as `docs/adr/what-runs-a-pass-over-the-whole-corpus.md` and `docs/adr/what-a-pass-keeps-of-what-it-retrieves.md` decide. |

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
