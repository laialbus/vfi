#!/usr/bin/env bash
# Usage: scripts/gates.sh              — run every gate, then prove each one catches.
#        scripts/gates.sh --gates-only — run the gates and stop.
#        scripts/gates.sh --gates-only <gate>...
#                                      — run the gates named and stop. This is the
#                                        form a proof runs inside its scratch copy,
#                                        naming the one gate it is a proof about.
#
# Every gate says what it cost, on every form, and the sweep, each proof, and the
# run as a whole do the same.
#
# Exit codes: 0 every gate passed and every proof caught, 1 a gate failed or the
# gates the runner has are not the gates expected, 2 bad invocation, 3 a proof
# did not hold or could not be run.

set -euo pipefail

cd "$(dirname "$0")/.."

prog="$(basename "$0")"
tab="$(printf '\t')"

# Every gate, proof, and sweep says what it cost, on every run, because the last
# time this suite outgrew a worker's turn the number had to be inferred after the
# fact. A mark is a reading of SECONDS, which a subshell carries over from the
# shell that started it, so a step timed inside one measures the same clock.
#
# Whole seconds, from the shell itself: bash 3.2 is what this runs under and it
# has no finer clock that does not cost a process to read, and what this exists to
# expose is measured in minutes.
since() {
	local elapsed
	elapsed=$((SECONDS - $1))
	if [ "$elapsed" -ge 60 ]; then
		printf '%dm%02ds\n' "$((elapsed / 60))" "$((elapsed % 60))"
	else
		printf '%ds\n' "$elapsed"
	fi
}

# How much of the machine this run takes at once, read off the machine rather
# than written down, because the fleet machine and a laptop are not the same
# size. Capped, because several workers share that machine: a run that took all
# of it would cost the others more than it saved itself. A machine that will not
# say how many it has gets a number any machine can carry.
machine_lanes() {
	local count
	count="$(getconf _NPROCESSORS_ONLN 2>/dev/null || true)"
	case "$count" in
	"" | *[!0-9]*) count=4 ;;
	esac
	if [ "$count" -lt 1 ]; then
		count=1
	elif [ "$count" -gt 8 ]; then
		count=8
	fi
	printf '%s\n' "$count"
}

at_once="$(machine_lanes)"

# The gates, in the order they run. Every gate AGENTS.md names now has machinery
# behind it. A gate that has machinery and nothing to check yet still belongs
# here: contracts runs its real check over the contracts that exist, which today
# is none of them. What would not belong is a name stubbed green, because a gate
# that cannot fail reads exactly like a gate that is holding.
#
# Four names here are not on AGENTS.md's list. scripts is over the operational
# scripts themselves, which that list passes over, and it runs first because it
# is the cheapest and because every other gate is reached through a script.
# queue is the one WORKPLAN.md asks for — "the queue gate refuses structural
# collisions" — and it runs second, over the queue this repository holds, once
# the gate above has pinned what reading a queue does. egress is the one GOALS.md
# asks for at M3 — "the fetcher cannot reach a host outside the allowed list.
# This is checked, not intended" — and it sits beside deps and purity, the other
# two that read the tree for a shape an anchor fixes rather than running it.
# registry is the one docs/adr/tag-concept-registry.md asks for, over the tag
# mapping that record makes data; it runs after the gate above it because the
# concepts and kinds it validates against are read out of a published contract.
#
# ambient is not a fifth: it is AGENTS.md's purity read the second way GOALS.md
# asks for at M5 — "analyze's own source cannot name the filesystem, the
# environment, the clock, a process, or a randomized hasher" — so it runs right
# after purity, which is the half no dependency list can reach.
#
# literals is not a fifth either: it is the lint anchor 5's enforcement clause
# names, as docs/adr/bare-literal-lint.md decides it, and it runs right after
# ambient, the other gate that reads analyze's own source.
#
# secrets is not a fifth either: it is ANCHORS.md's "secrets live in the shell,
# never the engine", checked rather than intended, as
# docs/adr/no-key-read-by-the-engine.md decides it. It runs right after egress,
# since both read fetch's source and it reads egress's chokepoint by name.
#
# The four shell_ names are not a fifth either: they are anchor 1's "the shell
# has no dependency path to filings or computation code", read the three ways
# docs/adr/gui-toolkit.md names under Enforcement, the packages the shell may
# install, the imports of its Python and what its QML may hold, and then the
# test that record has start the shell with no screen. They run last and in
# that order: the lock is held to its list before anything is installed from
# it, and the Python is held to its list before any of it is run.
#
# This is the only place the set is written down, and it is checked against the
# gates the file actually defines before any of them runs. Both loops below read
# it — the one that runs the gates and the one that proves them — so a name
# deleted here would take its own proof with it, and the run would end green
# having checked less. The check is what makes removing a gate cost a visible
# line in a file that cannot land without a signature.
expected_gates() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	scripts
	queue
	build
	tests
	fixtures
	deps
	purity
	ambient
	literals
	egress
	secrets
	contracts
	registry
	benchmark
	shell_packages
	shell_imports
	shell_qml
	shell_tests
	EOF
}

gates="$(expected_gates | tr '\n' ' ')"

# Anchor 2: the pipeline runs fetch → normalize → analyze → store, and a later
# stage never calls an earlier one. This is the whole permitted set, and the
# only place the direction is written down. Adding an edge here changes the
# shape anchor 2 fixes, so it belongs to a task that says so, never to a task
# that wants one. The list holds three kinds of edge.
#
# The first three are the pipeline's, and each points forward: the dependent is
# the earlier stage. A forward edge that skips a stage is left out on purpose:
# anchor 3 gives a stage the contract on either side of it and nothing else
# about its neighbours.
#
# The next four are onto vfi-contracts, which is not a stage: it is the code
# beside the contract files, it depends on nothing, and the layout put the types
# the stages compile against there. So the stages on either side of a boundary
# reach the same type without either learning anything about the other, which
# is the shape anchor 3 asks for and the reverse of what a stage-to-stage edge
# would be. A stage not named here does not reach it.
#
# The next three are vfi-valuation's, which is not a stage either. It sits above
# the pipeline: it calls fetch and then analyze, and names the contracts' types
# between them, and no stage depends on it, so no stage calls another through
# it. Why is docs/adr/which-crate-asks-for-prices-and-calls-analyze.md.
#
# The next six are vfi-corpus's, which sits above the pipeline beside it. It
# runs the corpus pass, calling each stage in its order and vfi-valuation for a
# priced shortlist, and it is the one crate that writes to store. No stage
# depends on it, so no stage calls another through it. Why is
# docs/adr/who-runs-the-corpus-pass-and-writes-to-store.md.
#
# The last six are vfi-boundary's, which sits above vfi-corpus. It is the one
# door the shell reaches the engine through, and nothing depends on it but the
# shell, so no stage calls another through it either. Why, and why these six,
# is docs/adr/how-the-shell-reaches-the-engine.md.
allowed_edges="
	vfi-fetch>vfi-normalize
	vfi-normalize>vfi-analyze
	vfi-analyze>vfi-store
	vfi-fetch>vfi-contracts
	vfi-normalize>vfi-contracts
	vfi-analyze>vfi-contracts
	vfi-store>vfi-contracts
	vfi-valuation>vfi-fetch
	vfi-valuation>vfi-analyze
	vfi-valuation>vfi-contracts
	vfi-corpus>vfi-fetch
	vfi-corpus>vfi-normalize
	vfi-corpus>vfi-analyze
	vfi-corpus>vfi-valuation
	vfi-corpus>vfi-store
	vfi-corpus>vfi-contracts
	vfi-boundary>vfi-corpus
	vfi-boundary>vfi-jobs
	vfi-boundary>vfi-store
	vfi-boundary>vfi-analyze
	vfi-boundary>vfi-contracts
	vfi-boundary>vfi-fetch
"

# Anchor 4: analyze takes data in and returns results out — no network, no disk,
# no clock, no randomness, no environment, no logging with effects. A package
# belongs here when linking it puts one of those in analyze's hands; the word
# beside it is which one, and it is what the failure names. This is the only
# place that judgement is written down.
#
# The last group is the floor the others stand on. On a real target every
# capability above bottoms out in one of them, so a wrapper this list has never
# heard of is still caught by what it must link to do the work.
#
# What the list cannot see is std: std::fs, std::net, std::time and std::env
# arrive with every crate and no dependency list can deny them. This gate is the
# mechanism anchor 4's enforcement clause asks for — analyze cannot acquire the
# libraries — and it is not the whole of what anchor 4 says. The ambient gate
# reads analyze's own source for the std half.
denied_packages() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	# Clients, async runtimes — sockets and timers both — and the TLS under them.
	reqwest             network
	ureq                network
	curl                network
	isahc               network
	hyper               network
	tonic               network
	tokio               network
	async-std           network
	smol                network
	mio                 network
	socket2             network
	native-tls          network
	rustls              network
	openssl             network

	# Paths, temp files, watchers, mmap, and the embedded databases that are a
	# file on disk.
	tempfile            filesystem
	walkdir             filesystem
	glob                filesystem
	notify              filesystem
	memmap2             filesystem
	dirs                filesystem
	directories         filesystem
	home                filesystem
	rusqlite            filesystem
	sqlx                filesystem
	diesel              filesystem

	# Reading the current time. Calendar arithmetic over dates that arrived as
	# data would be fine; each of these carries a now() as well.
	chrono              clock
	time                clock
	humantime           clock
	instant             clock
	quanta              clock

	# An unseeded value is not reproducible, and uuid and ulid mint identity
	# from one.
	rand                randomness
	rand_core           randomness
	rand_chacha         randomness
	getrandom           randomness
	fastrand            randomness
	uuid                randomness
	ulid                randomness

	# The process environment, argv, and config files. Settings arrive as
	# arguments (anchor 5); they are never read from around the process.
	dotenv              environment
	dotenvy             environment
	envy                environment
	config              environment
	clap                environment

	# The system's keychain, where a desktop keeps a secret by name. The key
	# reaches the engine only as a parameter, so no crate reaches for one.
	keyring             keychain
	security-framework  keychain
	security-framework-sys keychain
	secret-service      keychain

	# A logger writes somewhere. The effect is what anchor 4 bans, not the
	# message.
	log                 logging
	tracing             logging
	tracing-subscriber  logging
	env_logger          logging
	slog                logging
	fern                logging

	# Direct access to the machine.
	libc                syscalls
	nix                 syscalls
	rustix              syscalls
	windows-sys         syscalls
	winapi              syscalls
	wasi                syscalls
	js-sys              syscalls
	web-sys             syscalls
	EOF
}

# AGENTS.md names seven gates and none of them is over scripts/, which is how
# that directory came to hold the claim protocol with nothing checking it: every
# behaviour verified in review was verified in that review and nowhere after.
# This gate is the one this file adds to AGENTS.md's list, and it has two halves.
#
# Every script under scripts/ parses under the shell it declares. A file there is
# a script when its first line is a shebang, and an executable that declares none
# is refused rather than skipped — otherwise dropping the shebang would drop the
# check with it.
#
# Every corpus under scripts/tests/ runs. A corpus is a directory named for the
# script it pins, holding one <case>.case file apiece, and a case is that script
# run once in a scratch repository with a real bare remote. Which corpora run is
# read off the directory rather than listed here, for the reason fixtures gives:
# a list would be a second place saying which scripts are pinned, and the copy
# that drifts is the one nobody runs.
script_corpora() {
	local dir
	for dir in scripts/tests/*/; do
		if [ -d "$dir" ]; then
			dir="${dir%/}"
			printf '%s\n' "${dir#scripts/tests/}"
		fi
	done
}

# Every file under scripts/, script or not. What makes one a script is read per
# file rather than guessed from its name: a corpus case is a .case and a script
# is a .sh today, and neither of those is what the kernel reads.
script_files() {
	find scripts -type f | sort
}

# The shell a script declares, from its shebang: the interpreter is the word
# after env when the line runs env, and the program itself otherwise. Anything
# else — a flag, a wrapper, a stray carriage return — comes out as a name no
# syntax check matches, which is refused rather than skipped.
declared_shell() {
	local line rest first
	IFS= read -r line <"$1" || return 1
	case "$line" in
	'#!'*) ;;
	*) return 1 ;;
	esac

	rest="${line#\#!}"
	first="${rest%% *}"
	if [ "${first##*/}" = env ]; then
		rest="${rest#* }"
		first="${rest%% *}"
	fi
	printf '%s\n' "${first##*/}"
}

# One script against the shell it declares. Anything wrong prints a line on
# stdout for the gate to collect; a return of 1 means the check could not be made
# at all, which is not the same answer as a script that failed it.
check_script() {
	local file shell output
	file="$1"

	if ! shell="$(declared_shell "$file")"; then
		if [ -x "$file" ]; then
			printf '  %s: is executable and declares no shell to parse it under\n' "$file"
		fi
		return 0
	fi

	case "$shell" in
	bash | sh) ;;
	*)
		printf '  %s: declares %s, and this gate has no syntax check for it\n' "$file" "$shell"
		return 0
		;;
	esac

	if ! command -v "$shell" >/dev/null 2>&1; then
		echo "$prog: no $shell on this machine to parse $file with" >&2
		return 1
	fi

	if ! output="$("$shell" -n "$file" 2>&1)"; then
		printf '  %s: does not parse under %s: %s\n' "$file" "$shell" \
			"$(printf '%s\n' "$output" | head -1)"
	fi
}

# A case is a flat file of directives, one per line, whose body is the
# tab-indented lines under it. The tab is stripped and what is left is content
# byte for byte, which is what lets a case carry a value with a tab inside it or
# whitespace on the end of it — both of which this script has been wrong about
# before. Any other line ends the body above it, so an empty line inside one is
# written as a lone tab.
#
#   run <words>   the arguments the script is run with; none means none
#   exit <code>   the exit code the case pins
#   file <path>   a file the scratch repository holds, its body the content
#   claims <ids>  the branches on origin before the run, one per claim; an id
#                 written <id>@elsewhere is a claim pushed from another commit
#   after <ids>   the branches on origin after it; absent means claims, unmoved
#   stdout        the output pinned, exactly
#   stderr        the script's own stderr, pinned exactly
#   unreachable   origin cannot be reached for the length of this case
#
# stdout belongs to the script alone, so it is compared whole. stderr does not: a
# push the lease refuses prints git's own line before the script says anything,
# and that line carries a path and a git version, neither of which is behaviour
# to pin. So the pinned lines are matched against the tail, and nothing above the
# tail may be the script's own voice — a second message from it is a change even
# when the last line still matches.

# The template scratch repository, built once per corpus and copied per case.
# What a case needs from HEAD is a commit to push, not a tree, so the commit is
# empty.
#
# The same commit is made again inside the remote, so a claim can be planted
# there holding the very commit the run would push — the case git calls a success
# and the script has to tell apart from a claim of its own. The other commit is
# what someone else's claim looks like. Both are made where they are needed,
# because an object no ref names is still an object the repository has, and the
# two repositories agreeing on the first one is checked rather than assumed:
# were they to disagree, the two claim cases would silently become one.
lab_build() {
	local lab script empty here
	lab="$1"
	script="$2"

	git init -q --initial-branch=claimant "$lab/work" || return 1
	git init -q --initial-branch=claimant --bare "$lab/remote.git" || return 1
	git -C "$lab/work" remote add origin "$lab/remote.git" || return 1

	mkdir -p "$lab/work/scripts" || return 1
	cp "scripts/$script" "$lab/work/scripts/$script" || return 1
	chmod +x "$lab/work/scripts/$script" || return 1

	empty="$(git -C "$lab/work" hash-object -t tree /dev/null)" || return 1
	here="$(git -C "$lab/work" commit-tree "$empty" -m base)" || return 1
	git -C "$lab/work" update-ref refs/heads/claimant "$here" || return 1

	git -C "$lab/remote.git" commit-tree "$empty" -m base >"$lab/here" || return 1
	git -C "$lab/remote.git" commit-tree "$empty" -m elsewhere >"$lab/elsewhere" || return 1

	if [ "$here" != "$(cat "$lab/here")" ]; then
		echo "$prog: the scratch repository and its remote do not agree on a commit" >&2
		return 1
	fi
}

# A case's own copy of the template, which is what a case gets instead of one
# repository undone between cases. It carries over nothing by construction rather
# than by remembering to delete, and copies can be made at the same time where
# resets have to take turns.
#
# The remote is repointed because what the template recorded is a path outside
# the copy: left alone, every case would push at the template's remote and see
# every other case's claims.
lab_clone() {
	local template lab
	template="$1"
	lab="$2"

	cp -R "$template" "$lab" || return 1
	git -C "$lab/work" remote set-url origin "$lab/remote.git" || return 1
}

# What a failed comparison shows, so a red case says what happened rather than
# only that something did.
show_lines() {
	if [ -s "$2" ]; then
		sed "s/^/      $1: /" "$2"
	else
		printf '      %s: nothing\n' "$1"
	fi
}

# One case, planted and run. Anything wrong prints a line on stdout for the
# corpus to collect; a return of 1 means the case could not be run at all.
run_corpus_case() {
	local lab script file name line key rest target
	local args pinned_exit claims after has_after unreachable
	local code id ref commit pinned_lines said_lines above

	lab="$1"
	script="$2"
	file="$3"
	name="${file##*/}"
	name="${name%.case}"

	: >"$lab/pinned-stdout"
	: >"$lab/pinned-stderr"

	args=""
	pinned_exit=""
	claims=""
	after=""
	has_after=no
	unreachable=no
	target=""

	while IFS= read -r line || [ -n "$line" ]; do
		case "$line" in
		"$tab"*)
			if [ -z "$target" ]; then
				printf '  %s: a body with no directive above it\n' "$name"
				return 0
			fi
			printf '%s\n' "${line#"$tab"}" >>"$target"
			continue
			;;
		esac

		target=""
		case "$line" in
		"" | "#"*) continue ;;
		esac

		key="${line%% *}"
		case "$line" in
		*" "*) rest="${line#* }" ;;
		*) rest="" ;;
		esac

		case "$key" in
		run) args="$rest" ;;
		exit) pinned_exit="$rest" ;;
		claims) claims="$rest" ;;
		after)
			after="$rest"
			has_after=yes
			;;
		unreachable) unreachable=yes ;;
		stdout) target="$lab/pinned-stdout" ;;
		stderr) target="$lab/pinned-stderr" ;;
		file)
			target="$lab/work/$rest"
			mkdir -p "${target%/*}"
			: >"$target"
			;;
		*)
			printf '  %s: no directive named %s\n' "$name" "$key"
			return 0
			;;
		esac
	done <"$file"

	if [ -z "$pinned_exit" ]; then
		printf '  %s: pins no exit code\n' "$name"
		return 0
	fi

	for id in $claims; do
		case "$id" in
		*@elsewhere)
			ref="${id%@elsewhere}"
			commit="$(cat "$lab/elsewhere")"
			;;
		*)
			ref="$id"
			commit="$(cat "$lab/here")"
			;;
		esac
		git -C "$lab/remote.git" update-ref "refs/heads/$ref" "$commit" || return 1
	done

	if [ "$unreachable" = yes ]; then
		git -C "$lab/work" remote set-url origin "$lab/no-remote-of-this-name.git" || return 1
	fi

	code=0
	"$lab/work/scripts/$script" $args >"$lab/stdout" 2>"$lab/stderr" || code=$?

	if [ "$code" != "$pinned_exit" ]; then
		printf '  %s: exits %s where the case pins %s\n' "$name" "$code" "$pinned_exit"
	fi

	if ! cmp -s "$lab/stdout" "$lab/pinned-stdout"; then
		printf '  %s: says something other than what it pins on stdout\n' "$name"
		show_lines pinned "$lab/pinned-stdout"
		show_lines said "$lab/stdout"
	fi

	pinned_lines="$(awk 'END { print NR }' <"$lab/pinned-stderr")"
	said_lines="$(awk 'END { print NR }' <"$lab/stderr")"
	if [ "$pinned_lines" -gt "$said_lines" ] ||
		! tail -n "$pinned_lines" "$lab/stderr" | cmp -s - "$lab/pinned-stderr"; then
		printf '  %s: says something other than what it pins on stderr\n' "$name"
		show_lines pinned "$lab/pinned-stderr"
		show_lines said "$lab/stderr"
	fi

	above=$((said_lines - pinned_lines))
	if [ "$above" -gt 0 ]; then
		head -n "$above" "$lab/stderr" >"$lab/stderr-above"
		while IFS= read -r line; do
			case "$line" in
			"$script:"* | usage:*)
				printf '  %s: says more on stderr than the case pins: %s\n' "$name" "$line"
				;;
			esac
		done <"$lab/stderr-above"
	fi

	if [ "$has_after" = no ]; then
		after="$claims"
	fi
	: >"$lab/pinned-claims"
	for id in $after; do
		printf '%s\n' "${id%@elsewhere}" >>"$lab/pinned-claims"
	done
	sort -o "$lab/pinned-claims" "$lab/pinned-claims"
	git -C "$lab/remote.git" for-each-ref --format='%(refname:short)' refs/heads |
		sort >"$lab/claims" || return 1

	if ! cmp -s "$lab/claims" "$lab/pinned-claims"; then
		printf '  %s: leaves origin holding claims the case does not pin\n' "$name"
		show_lines pinned "$lab/pinned-claims"
		show_lines held "$lab/claims"
	fi
}

# The corpus for one script. Every case is one run of that script against a
# repository of its own, so no case can see another's, and the order they run in
# was never part of what any of them pins — which is what lets them run at once.
# They did not, once, and the sequential corpus was most of what the whole suite
# cost.
#
# What each case reports is written to a file named for its place in the corpus,
# and the files are read back in that order afterwards. Two cases printing down
# the same pipe would interleave, and a corpus that reported its problems in
# whatever order they finished would say something different every run.
#
# The environment is closed off deliberately, and this runs inside a command
# substitution, which is what keeps the exports below from reaching the rest of
# the run. The machine's git configuration, its identity, and its terminal are
# all outside the repository, and a case whose answer depended on any of them
# would pass or fail by where it ran.
run_corpus() {
	local script root case_file index place marker found

	script="$1"

	export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
	export GIT_AUTHOR_NAME=vfi GIT_AUTHOR_EMAIL=vfi@invalid
	export GIT_COMMITTER_NAME=vfi GIT_COMMITTER_EMAIL=vfi@invalid
	export GIT_AUTHOR_DATE='@0 +0000' GIT_COMMITTER_DATE='@0 +0000'
	export GIT_TERMINAL_PROMPT=0

	root="$(mktemp -d "${TMPDIR:-/tmp}/vfi-corpus.XXXXXX")" || return 1
	if ! lab_build "$root/template" "$script"; then
		rm -rf "$root"
		return 1
	fi

	index=0
	for case_file in "scripts/tests/$script"/*.case; do
		[ -f "$case_file" ] || continue
		index=$((index + 1))
		place="$(printf '%04d' "$index")"
		(
			if lab_clone "$root/template" "$root/case-$place" &&
				run_corpus_case "$root/case-$place" "$script" "$case_file"; then
				exit 0
			fi
			# A case that could not be run at all is a different answer from one
			# that failed, and it has to survive the subshell it ran in.
			: >"$root/broken-$place"
		) >"$root/found-$place" &
		if [ "$((index % at_once))" -eq 0 ]; then
			wait
		fi
	done
	wait

	for marker in "$root"/broken-*; do
		if [ -e "$marker" ]; then
			rm -rf "$root"
			return 1
		fi
	done

	for found in "$root"/found-*; do
		[ -f "$found" ] || continue
		cat "$found"
	done

	rm -rf "$root"
}

gate_scripts() {
	local file corpus corpora found problems parsed corpus_count case_file cases pinned

	# The checker before what it checks: its cases sit with the proofs below.
	check_script_cases || return 1

	problems=""
	parsed=0
	for file in $(script_files); do
		if declared_shell "$file" >/dev/null; then
			parsed=$((parsed + 1))
		fi
		found="$(check_script "$file")" || return 1
		if [ -n "$found" ]; then
			problems="$problems$found
"
		fi
	done

	corpora="$(script_corpora)" || return 1
	corpus_count=0
	cases=0
	for corpus in $corpora; do
		corpus_count=$((corpus_count + 1))
		if [ ! -f "scripts/$corpus" ]; then
			problems="$problems  $corpus: a corpus for a script scripts/ does not have
"
			continue
		fi

		# Counted here rather than inside the run, so that one place says how
		# much was pinned and an empty corpus cannot report itself clean.
		pinned=0
		for case_file in "scripts/tests/$corpus"/*.case; do
			[ -f "$case_file" ] || continue
			pinned=$((pinned + 1))
		done
		if [ "$pinned" -eq 0 ]; then
			problems="$problems  $corpus: the corpus holds no case, so it pins nothing
"
			continue
		fi
		cases=$((cases + pinned))

		found="$(run_corpus "$corpus")" || return 1
		if [ -n "$found" ]; then
			problems="$problems$found
"
		fi
	done

	if [ -n "$problems" ]; then
		echo "$prog: the operational scripts are not what is pinned of them:" >&2
		printf '%s' "$problems" >&2
		return 1
	fi

	# As with fixtures, an empty set here is not an absence: the corpus is
	# committed, so nothing under scripts/tests/ means the corpus was deleted.
	if [ "$corpus_count" -eq 0 ]; then
		echo "$prog: scripts/tests/ holds no corpus, so this gate checks nothing" >&2
		return 1
	fi

	echo "scripts: $parsed parse under the shell they declare, $cases cases pinned"
}

# WORKPLAN.md's "the queue gate refuses structural collisions". The rule is in
# scripts/tasks.sh, because reading the queue is what refuses and every
# subcommand reads it; the gate above pins what that read does, over queues
# planted for the purpose, and this one aims it at the queue this repository is
# actually holding. Two agents claiming tasks that own the same paths is the
# collision, and the moment it can be caught is while the task file is still a
# diff on a branch.
#
# check is the read with nothing else attached, which is what a scratch copy
# with no .git in it can answer. Every other subcommand reaches origin first and
# would fail here for a reason that is not about the queue.
#
# An empty queue is green, and that is not the absence fixtures and contracts
# guard against. A drained queue is what finishing a milestone looks like: the
# branch that completes a task deletes its file, so the last task merging leaves
# tasks/ holding nothing, and a gate that called that a failure would go red on
# the project's best day. What stands in for the missing-baseline check is the
# count, which says out loud how much was read.
gate_queue() {
	local summary
	summary="$(scripts/tasks.sh check)" || return 1
	echo "queue: $summary"
}

gate_build() {
	cargo build --workspace
}

gate_tests() {
	cargo test --workspace
}

# AGENTS.md's "the golden fixtures still produce their expected results". A
# fixture is a directory under fixtures/<stage>/ holding what goes into that
# stage and what must come out, both committed; the harness that runs them is
# code and lives with the crate it exercises (docs/layout.md), as that crate's
# `golden` test target. Anything about the shape of a fixture is written down
# there, with the code that reads it.
#
# Which harnesses run is read off fixtures/ rather than listed here, because a
# list would be a second place saying which stages have fixtures and the copy
# that drifts is the one nobody runs. A stage directory whose crate has no
# `golden` target turns this red, which is the answer that fits: a committed
# fixture nothing runs is worth less than no fixture at all.
fixture_stages() {
	local dir
	for dir in fixtures/*/; do
		if [ -d "$dir" ]; then
			dir="${dir%/}"
			printf '%s\n' "${dir#fixtures/}"
		fi
	done
}

gate_fixtures() {
	local stages stage count
	stages="$(fixture_stages)" || return 1

	count=0
	for stage in $stages; do
		count=$((count + 1))
		cargo test -p "vfi-$stage" --test golden || return 1
	done

	# Unlike contracts, an empty set here is not an absence. The baseline is
	# committed, so nothing under fixtures/ means the baseline was deleted, and
	# a sweep that passes over nothing reads exactly like one that is holding.
	if [ "$count" -eq 0 ]; then
		echo "$prog: fixtures/ holds no stage, so this gate checks nothing" >&2
		return 1
	fi
}

edge_allowed() {
	local edge
	for edge in $allowed_edges; do
		if [ "$edge" = "$1>$2" ]; then
			return 0
		fi
	done
	return 1
}

# `{p}` prints "name version (path)", so the package name is the first field.
# For a single package the root prints first and its direct dependencies follow.
workspace_members() {
	cargo tree --workspace --depth 0 --prefix none --format '{p}' | awk 'NF { print $1 }'
}

direct_dependencies() {
	cargo tree -p "$1" --depth 1 --edges normal,build,dev --prefix none --format '{p}' |
		awk 'NF { print $1 }' | tail -n +2
}

# The compiler already refuses a backward edge whose forward twin exists, because
# that pair is a cycle. It accepts every other wrong-direction edge, and reading
# the graph is the only way to catch those. Dev edges count: a stage that reaches
# backward from its tests still knows a neighbour anchor 2 says it cannot.
gate_deps() {
	local members member deps dep offenders
	members=" $(workspace_members | tr '\n' ' ')" || return 1

	offenders=""
	for member in $members; do
		deps="$(direct_dependencies "$member")" || return 1
		for dep in $deps; do
			# An edge leaving the workspace is some other gate's business.
			# Anchor 2 is about the order of the stages.
			case "$members" in
			*" $dep "*) ;;
			*) continue ;;
			esac
			if ! edge_allowed "$member" "$dep"; then
				offenders="$offenders  $member depends on $dep
"
			fi
		done
	done

	if [ -n "$offenders" ]; then
		echo "$prog: dependency edges anchor 2 does not allow:" >&2
		printf '%s' "$offenders" >&2
		return 1
	fi
}

# The whole resolved tree, not the direct edges: a denied package three levels
# down is linked just the same. Build and dev edges count too — a build script
# runs at compile time with the machine in reach, and a test that reads a clock
# is no longer proving the pure function analyze is supposed to be. A dependency
# that only some feature turns on is not in this tree and not linked either; what
# the build compiles is what this reads.
analyze_dependencies() {
	cargo tree -p vfi-analyze --edges normal,build,dev --prefix none --format '{p}' |
		awk 'NF { print $1 }'
}

gate_purity() {
	local tree package reason offenders
	tree=" $(analyze_dependencies | tr '\n' ' ')" || return 1

	offenders=""
	while read -r package reason; do
		case "$tree" in
		*" $package "*) offenders="$offenders  $package ($reason)
" ;;
		esac
	done <<-EOF
	$(denied_packages)
	EOF

	if [ -n "$offenders" ]; then
		echo "$prog: vfi-analyze links what anchor 4 bans it from reaching:" >&2
		printf '%s' "$offenders" >&2
		return 1
	fi
}

# GOALS.md at M5: analyze's own source cannot name the filesystem, the
# environment, the clock, a process or a randomized hasher, checked rather than
# intended. purity cannot see std; this reads every Rust file under the crate —
# its tests, benches and build script as much as its library, for the reason
# purity counts build and dev edges — for the names that reach one of the five.
#
# A name is matched as text, case and all, wherever it stands: a comment or a
# string naming std::fs goes red the same as a call, and is reworded. A name is
# never matched as the middle of a longer identifier — prefs:: is not fs:: and
# SystemTimes is not SystemTime. The network is not one of the five: it is
# egress's, read over the whole workspace, and nothing here reads for it.
#
# What this cannot see, said here rather than left to be found: an alias
# (`use std::{fs as f}`, `extern crate std as s`), since the name it reads is
# then never written where it is used; a name spelled some other way, such as
# with spaces around its ::; source pulled in from outside the crate by a
# #[path] attribute or a manifest's build key, since it reads files by where
# they sit; a dependency's macro that expands to one of these, which is a
# dependency and purity's question; and Instant named as a type alone, through
# an import nested in a group, for the reason given beside the names. None is
# the case it exists for — analysis
# that reached outside itself because that was the shorter way — and each is
# the kind of thing a reader sees in a diff. Nor does it read for what anchor 4
# bans beyond the five, such as printing to the standard streams.
ambient_crate="crates/analyze"

# The names read, each beside which of the five it reaches; that word is what
# the failure names. This is the only place the judgement is written down.
#
# A module is read both as std's path and as a segment, because a grouped
# import (`use std::{fs, env}`) never writes the first and every use of it
# writes the second. Clock is read through its types instead: std::time
# reaches a clock only through Instant and SystemTime, and a segment time::
# would also refuse core::time::Duration, which is a number and no clock.
#
# Instant is never read as a bare word, because the canonical-concepts
# contract analyze is handed names a period shape Period::Instant, and the only
# way to read a balance's date is to match that variant by name. So the clock
# type is read where the variant cannot stand: qualified by time::, which a
# grouped import (`use std::{time::Instant}`) writes, and followed by ::, which
# every read of the clock writes, since Instant::now() is the only way to get
# one. A glob over std::time is caught on its own line, and the Instant::now()
# it lets in on its own. What this leaves is Instant as a type alone, brought
# in by a group nested inside another (`use std::{time::{Duration, Instant}}`)
# — and a value of that type comes from nowhere but the call that is caught.
#
# The compile-time forms, decided:
#   env!, option_env!     in. They read the environment the build ran in, so
#                         the same source built elsewhere is a different
#                         result. A method version is a constant in source.
#   include!, include_str!, include_bytes!
#                         in, as the filesystem. They read whatever file their
#                         path names, inside the crate or anywhere on the
#                         machine, and what they bake in never appears here.
#   file!, line!, column!, module_path!
#                         out. They name the source's own place and nothing
#                         around it.
#
# Naming a randomized hasher, decided: HashMap and HashSet are in whatever
# their parameters. Both default to RandomState, which seeds afresh on every
# run and so reorders every iteration, and text cannot tell HashMap<K, V> from
# HashMap<K, V, S> with a fixed S without reading the type. BTreeMap and
# BTreeSet order by key and are not refused. DefaultHasher is out: alone it is
# keyed with constants, and it is RandomState that brings the seed.
ambient_names() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	std::fs             filesystem
	fs::                filesystem
	# Path carries methods that read the disk: exists, metadata, read_dir.
	std::path           filesystem
	path::              filesystem
	# The platform extensions: raw descriptors and fs on top of std's.
	std::os             filesystem
	os::                filesystem
	include!            filesystem
	include_str!        filesystem
	include_bytes!      filesystem

	std::env            environment
	env::               environment
	env!                environment
	option_env!         environment

	std::time           clock
	time::Instant       clock
	Instant::           clock
	SystemTime          clock
	UNIX_EPOCH          clock

	# Spawning, exiting, aborting and the process's own id.
	std::process        process
	process::           process

	HashMap             randomized-hasher
	HashSet             randomized-hasher
	RandomState         randomized-hasher
	EOF
}

# Every line of every file named after the first, against the names in the
# first. Each line reports each of the five it reaches once, as
# <file>:<line>: <name> (<which>), by the first name listed for that one.
ambient_reaches() {
	awk '
		function word(c) { return c ~ /[A-Za-z0-9_]/ }
		FILENAME == ARGV[1] { count++; name[count] = $1; which[count] = $2; next }
		{
			split("", reached)
			for (i = 1; i <= count; i++) {
				if (which[i] in reached) continue
				size = length(name[i])
				open = !word(substr(name[i], size, 1))
				from = 0
				while ((at = index(substr($0, from + 1), name[i])) > 0) {
					at += from
					# Not substr at 0: one awk reads that as the first character.
					before = at > 1 ? substr($0, at - 1, 1) : ""
					if (!word(before) &&(open || !word(substr($0, at + size, 1)))) {
						print FILENAME ":" FNR ": " name[i] " (" which[i] ")"
						reached[which[i]] = 1
						break
					}
					from = at
				}
			}
		}
	' "$@"
}

gate_ambient() {
	local sources found

	if [ ! -d "$ambient_crate" ]; then
		echo "$prog: $ambient_crate is gone, so there is no analyze source to read" >&2
		return 1
	fi
	sources="$(find "$ambient_crate" -name '*.rs' | sort)"
	if [ -z "$sources" ]; then
		echo "$prog: no Rust source under $ambient_crate, so this gate checks nothing" >&2
		return 1
	fi

	found="$(ambient_reaches <(ambient_names) $sources)" || return 1
	if [ -n "$found" ]; then
		echo "$prog: $ambient_crate names what anchor 4 keeps out of analyze:" >&2
		printf '%s\n' "$found" | sed 's/^/  /' >&2
		return 1
	fi

	echo "ambient: $(printf '%s\n' "$sources" | awk 'END { print NR }') under $ambient_crate name none of the five"
}

# Anchor 5: nothing arbitrary enters the derivation, held by a lint that bans a
# bare numeric literal from analyze outside a small allowlist. What it reads,
# where a literal may stand, the allowlist and each form are decided in
# docs/adr/bare-literal-lint.md; this is that record built, and decides nothing
# it leaves open.
#
# It reads every .rs file under the crate but its tests/, benches/ and
# examples/, which only cargo test, bench and run --example build, and it reads
# them as tokens: strings, characters, comments and an item standing under
# exactly #[cfg(test)] are passed over, and every other numeric literal is red
# unless it stands in one of the three places or is on the allowlist. A file it
# cannot lex is red rather than skipped, and so is reading no file at all.
#
# It walks the crate on its own and keeps its own lists. ambient reads a
# different set of files a different way, and a walk the two shared would blind
# both with one bug.
#
# What this cannot see, said here rather than left to be found:
#   - a number spelled as a string and parsed, such as "0.15".parse(), and the
#     width or precision in a format string;
#   - a constant in an allowed place whose citation is false or missing, or a
#     stated reason in settings/ that is; it reads no citation;
#   - a value built by arithmetic over what passes, such as 1 + 1, a constant
#     from one method used in another, and the numbers std names for itself,
#     such as f64::EPSILON, u8::MAX or a string's len();
#   - code in an allowed place that is not what the place is for, since each
#     place is allowed whole;
#   - source reaching analyze from outside what it reads: a #[path] to a file
#     elsewhere, a manifest's [lib] path into tests/, and a macro or constant
#     from another crate;
#   - a second route to the presets, such as a Default impl on Settings or a
#     second function in settings/ under another name; it bans one name;
#   - a form the lexer misreads. Two are known. A number straight after a
#     single dot is a tuple index wherever it stands, so a macro handed .15
#     passes it. And an item under #[cfg(test)] is passed over from an item
#     keyword to its first semicolon or closing brace at its own depth, so an
#     item that runs on past either, such as a static whose value is a struct
#     literal with a method called on it, is read from there; that errs red.
literals_crate="crates/analyze"

# The name of the preset constructor, Settings::preset. The derivation never
# calls it, so it may stand only under settings/, and settings/ must still
# define it, or this would be reading for a name nothing has.
literals_preset="preset"

# The only literals the derivation may write, compared after a type suffix and
# one underscore before it are removed. Each is the arithmetic's and no
# method's, so no source fixes it and a file for it in constants/ would carry a
# citation that cites nothing. One spelling apiece: 0x1, 1e0, 1. and 00 are red.
# A new entry here loosens a gate.
literal_allowlist() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	# Zero: the empty sum, the start of a count, and the zero divisor the
	# analyze record's declined reason names.
	0
	0.0
	# One: the empty product, a count's step, the whole a fraction is part of,
	# and the index of the second term.
	1
	1.0
	EOF
}

# Every file this gate reads, found by walking the crate on each run.
literal_sources() {
	find "$literals_crate" -name '*.rs' ! -type d \
		! -path "$literals_crate/tests/*" \
		! -path "$literals_crate/benches/*" \
		! -path "$literals_crate/examples/*" | sort
}

# The files named after the first, read as Rust tokens. The first is how many of
# them stand under settings/, counted by the caller because awk never visits an
# empty file. Each problem is one line, <file>:<line>: <what>.
#
# The lexer splits as rustc's does, as far as the forms the record decides: it
# is narrow on purpose, and what it does not know how to read is refused.
literal_reads() {
	local held="$1"
	shift
	LC_ALL=C awk \
		-v constants="$literals_crate/src/constants/" \
		-v settings="$literals_crate/src/settings/" \
		-v method="$literals_crate/src/method.rs" \
		-v preset="$literals_preset" \
		-v settings_held="$held" \
		-v allowed="$(literal_allowlist | tr '\n' ' ')" '
		BEGIN {
			SQ = "\047"; DQ = "\""; BS = "\\"
			PUNCT = ";,()[]{}@#~?:$=!<>-&|+*/^%"
			count = split(allowed, list, " ")
			for (k = 1; k <= count; k++) allow[list[k]] = 1
			# What an item under #[cfg(test)] can begin with, after its other
			# attributes and its visibility. Anything else there, a field, an
			# arm or a variant, is read: passing over it could pass over what
			# stands after it.
			count = split("fn mod struct enum union trait impl const static type use extern unsafe async auto safe macro_rules", list, " ")
			for (k = 1; k <= count; k++) item[list[k]] = 1
		}

		function ident_start(c) { return c ~ /[A-Za-z_]/ || c >= "\200" }
		function ident_char(c) { return c ~ /[A-Za-z0-9_]/ || c >= "\200" }

		function begin_file() {
			end_file()
			file = FILENAME
			place = "derivation"
			if (index(file, constants) == 1) place = "constants"
			else if (index(file, settings) == 1) place = "settings"
			else if (file == method) place = "method"
			mode = "code"; dead = 0; tokens = 0; pending = 0
			waiting = 0; held = 0; skipping = 0
			split("", text); split("", line); split("", kind)
		}

		function end_file() {
			if (file == "") return
			if (!dead) {
				if (mode == "block") unreadable(opened, "a block comment that never closes")
				else if (mode != "code") unreadable(opened, "a string that never closes")
				else if (skipping) unreadable(skipped_from, "an item under #[cfg(test)] that never ends")
			}
			if (pending) found(pending_line, pending_text)
			pending = 0
			flush()
		}

		function unreadable(at, why) {
			print file ":" at ": cannot be read: " why
			dead = 1
		}

		# While an attribute after #[cfg(test)] has not yet shown whether an
		# item stands under it, what it holds waits on that answer.
		function found(at, what) {
			if (waiting) hold[++held] = at ": " what
			else print file ":" at ": " what
		}

		function flush(   k) {
			for (k = 1; k <= held; k++) print file ":" hold[k]
			held = 0
		}

		function back(k) { return text[tokens - k] }

		# The one line const METHOD_VERSION: <type> = <literal>; with pub or
		# nothing before it, as far as the literal: the semicolon is the next
		# token, and is waited for.
		function method_version(at,   k) {
			if (back(0) != "=" || kind[tokens - 1] != "id" || back(2) != ":" ||
				back(3) != "METHOD_VERSION" || back(4) != "const") return 0
			for (k = 0; k <= 4; k++) if (line[tokens - k] != at) return 0
			if (back(5) == ")") return 0
			if (back(5) == "pub" && line[tokens - 5] != at) return 0
			return 1
		}

		function cfg_test() {
			return tokens >= 7 && back(6) == "#" && back(5) == "[" &&
				back(4) == "cfg" && back(3) == "(" && back(2) == "test" &&
				back(1) == ")" && back(0) == "]"
		}

		# How a token after #[cfg(test)] bears on what stands under it: part
		# of a further attribute or of the visibility, the item keyword, or
		# anything else.
		function under_cfg_test(k, t) {
			if (in_attribute > 0) {
				if (t == "[") in_attribute++
				else if (t == "]") in_attribute--
				return "prelude"
			}
			if (after_hash) {
				after_hash = 0
				if (t == "[") { in_attribute = 1; return "prelude" }
				return "other"
			}
			if (in_visibility > 0) {
				if (t == "(") in_visibility++
				else if (t == ")") in_visibility--
				return "prelude"
			}
			if (t == "#") { after_hash = 1; after_pub = 0; return "prelude" }
			if (after_pub && t == "(") { in_visibility = 1; after_pub = 0; return "prelude" }
			after_pub = 0
			if (t == "pub" && k == "id") { after_pub = 1; return "prelude" }
			if (k == "id" && (t in item)) return "item"
			return "other"
		}

		function push(k, t, at) {
			tokens++
			text[tokens] = t; line[tokens] = at; kind[tokens] = k
			delete text[tokens - 8]; delete line[tokens - 8]; delete kind[tokens - 8]
		}

		# Every token the lexer reads comes through here. ok says a number is
		# on the allowlist.
		function emit(k, t, ok,   at, step) {
			at = FNR
			if (pending) {
				if (!(t == ";" && at == pending_line)) found(pending_line, pending_text)
				pending = 0
			}

			if (skipping) {
				if (k == "punct" && (t == "(" || t == "[" || t == "{")) depth++
				else if (k == "punct" && (t == ")" || t == "]" || t == "}")) {
					if (depth == 0) skipping = 0
					else if (--depth == 0 && t == "}") { skipping = 0; push(k, t, at); return }
				} else if (k == "punct" && t == ";" && depth == 0) { skipping = 0; push(k, t, at); return }
				if (skipping) { push(k, t, at); return }
			}

			if (waiting) {
				step = under_cfg_test(k, t)
				if (step == "item") {
					waiting = 0; held = 0
					skipping = 1; depth = 0; skipped_from = waiting_from
					push(k, t, at)
					return
				}
				if (step == "other") { waiting = 0; flush() }
			}

			if (k == "num" && !ok && place != "constants" && place != "settings") {
				if (place == "method" && !waiting && method_version(at)) {
					pending = 1; pending_line = at; pending_text = t
				} else found(at, t)
			}
			if ((k == "id" || k == "rawid") && t == preset) {
				if (place != "settings") found(at, preset)
				else if (back(0) == "fn") defined = 1
			}
			push(k, t, at)
			if (k == "punct" && t == "]" && cfg_test()) {
				if (!waiting) held = 0
				waiting = 1; waiting_from = line[tokens - 6]
				in_attribute = 0; after_hash = 0; in_visibility = 0; after_pub = 0
			}
		}

		# A character literal, or a lifetime where one may stand. $i is the
		# opening quote; the return is where reading resumes.
		function quote(s, i, lifetime,   c, j, size) {
			c = substr(s, i + 1, 1)
			if (c == BS) {
				j = index(substr(s, i + 3), SQ)
				if (j == 0) { unreadable(FNR, "a character literal that never closes"); return length(s) + 1 }
				emit("lit", SQ)
				return i + 3 + j
			}
			size = 1
			if (c >= "\360") size = 4
			else if (c >= "\340") size = 3
			else if (c >= "\300") size = 2
			if (c != "" && c != SQ && substr(s, i + 1 + size, 1) == SQ) {
				emit("lit", SQ)
				return i + 2 + size
			}
			if (lifetime && ident_start(c)) {
				for (j = i + 1; ident_char(substr(s, j, 1)); j++) ;
				emit("lifetime", substr(s, i, j - i))
				return j
			}
			unreadable(FNR, "a character literal that never closes")
			return length(s) + 1
		}

		function number(s, i,   start, c, d, j, body, key, base) {
			start = i
			# A tuple index: a digit run straight after a single dot.
			if (back(0) == "." && substr(s, i - 1, 1) == ".") {
				while (substr(s, i, 1) ~ /[0-9]/) i++
				emit("tuple", substr(s, start, i - start))
				return i
			}
			if (substr(s, i, 1) == "0" && substr(s, i + 1, 1) ~ /[xob]/) {
				base = substr(s, i + 1, 1) == "x" ? "[0-9a-fA-F_]" : "[0-9_]"
				i += 2
				for (j = i; substr(s, i, 1) ~ base; i++) ;
				if (substr(s, j, i - j) !~ /[0-9a-fA-F]/) {
					unreadable(FNR, "a number with no digits")
					return length(s) + 1
				}
			} else {
				while (substr(s, i, 1) ~ /[0-9_]/) i++
				c = substr(s, i, 1); d = substr(s, i + 1, 1)
				if (c == "." && d != "." && !ident_start(d)) {
					i++
					if (substr(s, i, 1) ~ /[0-9]/) {
						while (substr(s, i, 1) ~ /[0-9_]/) i++
						c = substr(s, i, 1)
					} else c = ""
				}
				if (c ~ /[eE]/) {
					j = i + 1
					if (substr(s, j, 1) ~ /[+-]/) j++
					for (d = j; substr(s, j, 1) ~ /[0-9_]/; j++) ;
					if (substr(s, d, j - d) !~ /[0-9]/) {
						unreadable(FNR, "an exponent with no digits")
						return length(s) + 1
					}
					i = j
				}
			}
			body = substr(s, start, i - start)
			key = body
			if (ident_start(substr(s, i, 1))) {
				while (ident_char(substr(s, i, 1))) i++
				sub(/_$/, "", key)
			}
			emit("num", substr(s, start, i - start), (key in allow))
			return i
		}

		# A word: an identifier, a keyword, or the prefix of a string, a byte
		# character or a raw identifier.
		function word(s, i,   start, w, c, j) {
			for (start = i; ident_char(substr(s, i, 1)); i++) ;
			w = substr(s, start, i - start)
			c = substr(s, i, 1)
			if ((w == "r" || w == "br" || w == "cr") && (c == "#" || c == DQ)) {
				for (j = i; substr(s, j, 1) == "#"; j++) ;
				if (substr(s, j, 1) == DQ) {
					mode = "raw"; closer = DQ substr(s, i, j - i); opened = FNR
					emit("lit", DQ)
					return j + 1
				}
				if (w == "r" && j == i + 1 && ident_start(substr(s, j, 1))) {
					for (start = j; ident_char(substr(s, j, 1)); j++) ;
					emit("rawid", substr(s, start, j - start))
					return j
				}
				unreadable(FNR, "a raw string with no opening quote")
				return length(s) + 1
			}
			if ((w == "b" || w == "c") && c == DQ) {
				mode = "string"; opened = FNR
				emit("lit", DQ)
				return i + 1
			}
			if (w == "b" && c == SQ) return quote(s, i, 0)
			emit("id", w)
			return i
		}

		function lex(s,   n, i, c, j) {
			n = length(s)
			i = 1
			while (i <= n && !dead) {
				if (mode == "block") {
					c = substr(s, i, 2)
					if (c == "/*") { nest++; i += 2 }
					else if (c == "*/") { i += 2; if (--nest == 0) mode = "code" }
					else i++
					continue
				}
				if (mode == "string") {
					c = substr(s, i, 1)
					if (c == BS) i += 2
					else { i++; if (c == DQ) mode = "code" }
					continue
				}
				if (mode == "raw") {
					j = index(substr(s, i), closer)
					if (j == 0) break
					i += j - 1 + length(closer)
					mode = "code"
					continue
				}
				c = substr(s, i, 1)
				if (c == " " || c == "\t" || c == "\r" || c == "\f" || c == "\v") { i++; continue }
				if (substr(s, i, 2) == "//") break
				if (substr(s, i, 2) == "/*") { mode = "block"; nest = 1; opened = FNR; i += 2; continue }
				if (c == DQ) { mode = "string"; opened = FNR; emit("lit", DQ); i++; continue }
				if (c == SQ) { i = quote(s, i, 1); continue }
				if (c ~ /[0-9]/) { i = number(s, i); continue }
				if (ident_start(c)) { i = word(s, i); continue }
				if (c == ".") {
					for (j = i; substr(s, j, 1) == "."; j++) ;
					emit("punct", substr(s, i, j - i))
					i = j
					continue
				}
				if (index(PUNCT, c) > 0) { emit("punct", c); i++; continue }
				unreadable(FNR, "a character outside the grammar")
			}
		}

		FNR == 1 { begin_file() }
		!dead { lex($0) }
		END {
			end_file()
			if (settings_held > 0 && !defined)
				print settings ": no file under it defines fn " preset
		}
	' "$@"
}

gate_literals() {
	local sources file held found
	local -a files

	if [ ! -d "$literals_crate" ]; then
		echo "$prog: $literals_crate is gone, so there is no analyze source to read" >&2
		return 1
	fi
	sources="$(literal_sources)"
	if [ -z "$sources" ]; then
		echo "$prog: no Rust source under $literals_crate outside its tests, benches and examples, so this gate reads nothing" >&2
		return 1
	fi
	while IFS= read -r file; do
		files+=("$file")
	done <<<"$sources"
	held="$(printf '%s\n' "$sources" | awk -v dir="$literals_crate/src/settings/" 'index($0, dir) == 1 { n++ } END { print n + 0 }')"

	if ! found="$(literal_reads "$held" "${files[@]}")"; then
		echo "$prog: the literal reader could not run over $literals_crate" >&2
		return 1
	fi
	if [ -n "$found" ]; then
		echo "$prog: $literals_crate holds what anchor 5 keeps out of the derivation:" >&2
		printf '%s\n' "$found" | sed 's/^/  /' >&2
		return 1
	fi

	echo "literals: ${#files[@]} under $literals_crate hold no bare literal outside the three places"
}

# GOALS.md at M3: the fetcher cannot reach a host outside the allowed list, and
# that is checked rather than intended. The list is one file in vfi-fetch, and
# the chokepoint below is the only code that reads it and the only way out of
# the stage. Which hosts are on the list is not this gate's business; that a
# request can leave without meeting it is.
#
# Two things stand between a call site and a host nobody allowed, and only one
# of them is here. A transport is handed a value the chokepoint alone can
# construct, so a call site that tried to send around the list does not compile
# — the build gate is that half, and it holds without anything being written
# here. What the compiler cannot see is a call site that wants no transport:
# opening a connection directly is in every crate's reach, and a connection
# opened that way is a request that never met the list. So the names that open
# one may appear inside the chokepoint and nowhere else in the workspace.
#
# This reads source rather than the resolved tree, because linking a client is
# not yet a request — that is purity's shape of check, and purity is asking a
# different question about a different crate. What it cannot see is a name it
# has never been told about, and that is why the client packages come from
# denied_packages rather than a second list here: that is where this project
# writes down what reaches the wire, so a new one is added once and both gates
# learn it.
#
# Two things stay out of its sight, said here rather than left to be found: a
# downloader run as a process, which is std::process and not one of the names
# below; and a name spelled some other way, since this reads text and an alias
# would carry a socket past it. Neither is the case it exists for — a call site
# that reached out because reaching out was the shorter way — and both are the
# kind of thing a reader sees in a diff.
chokepoint="crates/fetch/src/egress"

wire_names() {
	printf '%s\n' std::net TcpStream TcpListener UdpSocket ToSocketAddrs
	denied_packages | awk '$2 == "network" { gsub(/-/, "_", $1); print $1 "::" }'
}

# Every Rust source in the tree, wherever a crate sits. target/ is whatever the
# last build left behind rather than anything committed, and .git holds no
# source at all.
rust_sources() {
	find . -name '*.rs' -not -path './target/*' -not -path './.git/*' | sort
}

gate_egress() {
	local file found problems inside outside

	if [ ! -d "$chokepoint" ]; then
		echo "$prog: $chokepoint is gone, so there is no chokepoint for this to hold" >&2
		return 1
	fi

	problems=""
	inside=0
	outside=0
	for file in $(rust_sources); do
		case "$file" in
		"./$chokepoint"/*)
			inside=$((inside + 1))
			continue
			;;
		esac
		outside=$((outside + 1))
		if found="$(grep -Fn -f <(wire_names) "$file")"; then
			problems="$problems$(printf '%s\n' "$found" | sed "s|^|  ${file#./}:|")
"
		fi
	done

	if [ -n "$problems" ]; then
		echo "$prog: these open a connection outside $chokepoint, where no list is read:" >&2
		printf '%s' "$problems" >&2
		return 1
	fi

	# Neither count may be nothing. An empty chokepoint is one that was deleted
	# or moved, and a tree with no source outside it is one this gate swept over
	# without checking anything — both read exactly like a gate that is holding.
	if [ "$inside" -eq 0 ]; then
		echo "$prog: $chokepoint holds no source, so nothing goes through it" >&2
		return 1
	fi
	if [ "$outside" -eq 0 ]; then
		echo "$prog: no source outside $chokepoint, so this gate checks nothing" >&2
		return 1
	fi

	echo "egress: $inside in the chokepoint may reach a host, $outside elsewhere cannot"
}

# ANCHORS.md: secrets live in the shell, never the engine, which receives an API
# key as a parameter and never reads a keychain, config file or environment for
# one. What this reads for and where is decided in
# docs/adr/no-key-read-by-the-engine.md; this is that record built, and decides
# nothing it leaves open.
#
# It reads every workspace member but the crate ambient_crate names, read off
# the workspace so that a crate added later is read from its first commit, and
# in each every Rust file under the crate's directory: a build script and a test
# as much as its library, and no item passed over for a cfg. A build script that
# read a key would bake it into the engine, and a test that read one would make
# CI hold one. Analyze is left out because ambient reads every name below there
# under a stricter rule, and a second gate would print the same failure twice.
# The matcher is ambient's, so a name is matched as text, comments included,
# and never as the middle of a longer identifier.
#
# A name check cannot tell a key file from a journal, so a file is read for what
# reaches the disk, the environment or a process only where the key lives, the
# key's places below. Everywhere else it is read for the forms that locate or
# bake a key, and for a keychain.
#
# What this cannot see, said here rather than left to be found:
#   - a key read from a file outside the key's places and handed in as a
#     string. The ledger journal, the spent journal, the registry reader, a bin
#     and a test all read files, and a name check cannot tell that read from
#     the one each already makes;
#   - a key written out rather than read in, such as the key's text put in a
#     spent entry. That is held by the key printing no part of itself;
#   - an alias (`use std::env as e; e::var(…)`, `use std::process::{Command as
#     C}; C::new(…)`), or a name spelled with spaces around its ::. These are
#     the matcher's blind spots, and an alias of the key's type under spent/ is
#     one of them;
#   - a foreign function block. native-tls already links the macOS keychain
#     library into vfi-fetch, so an extern block declaring its calls needs no
#     new package, and an unsafe extern block is what a reader sees in a diff;
#   - what a dependency does inside, such as a client that falls back to a
#     variable. Such a package belongs in a denied_packages group, which this
#     then learns;
#   - source pulled in from outside the crate's directory by a #[path]
#     attribute or a manifest key, since it reads files by where they sit;
#   - a key passed in argv to a bin, which is not read, by decision.
#
# One more way in opened with the crate the shell loads, and it is read for
# here. docs/adr/how-the-shell-reaches-the-engine.md: "Rust code can ask the
# Python it sits in for `os.environ`, by names the gate does not read. The rule
# is that the crate imports no Python module." So in every read crate that
# lists PyO3 itself, each file is also read for secrets_python_names, the
# names by which such code brings a module of Python's in, runs Python it
# wrote itself, or calls Python's C interface directly. A crate that lists no
# PyO3 has no such call to make, and may use those names for its own.
#
# What that reading cannot see: a Python object the shell hands in and the
# crate then asks for an attribute or calls, by which Python's own builtins
# can be reached with no module named; the matcher's blind spots above; and a
# crate that reaches Python by a package other than PyO3.

# This gate's own names, each beside the way it reaches. A runtime getter is
# read for the call and not the variable, so a key stored under any name is
# caught, and a grouped or glob import from std::env is the form in which a
# getter stands bare, so it is refused whatever it holds. home_dir finds a
# per-user file the caller never named, and the engine holds no per-user state.
# A child process is how a keychain's own tool is reached, and it could read the
# environment or a file for the engine as well.
#
# Not read outside the key's places: env::args and args_os, since a process's
# arguments are what whoever runs it passes, which is a parameter in a
# process's shape; env::temp_dir, current_dir and current_exe, which return a
# place the process stands and never the value of a variable the code names;
# and process::id and process::ExitCode, which spawn nothing and read nothing.
secrets_names() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	env::var            environment
	env::var_os         environment
	env::vars           environment
	env::vars_os        environment
	env::{              environment
	env::*              environment
	env::home_dir       filesystem
	process::Command    keychain
	Command::new        keychain
	EOF
}

# What a crate that lists PyO3 may not write, each beside what it does: bring
# in a module of Python's by its name, run Python given as source, or reach
# Python's C interface, where both can be done by names PyO3 never sees. The
# first two are PyO3's own calls, read with the bracket or the path that
# follows the name, so that a word in a comment is no call.
secrets_python_names() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	import(             python-module
	import::            python-module
	import_exception!   python-module
	from_code(          python-source
	py_run!             python-source
	eval(               python-source
	run(                python-source
	compile(            python-source
	pyo3::ffi           python-c-interface
	ffi::               python-c-interface
	pyo3_ffi            python-c-interface
	EOF
}

# The packages by which a crate links Python: PyO3, and the C interface
# beneath it.
secrets_python_packages="pyo3 pyo3-ffi"

# Engine-wide, ambient's compile-time forms join these: a key read through one
# is baked into every engine built, wherever it is written.
secrets_everywhere() {
	secrets_names
	ambient_names | awk '($2 == "environment" || $2 == "filesystem") && $1 ~ /!$/'
}

# In the key's places, every name ambient reads for the disk, the environment or
# a process, and every filesystem package as a source path, read as wire_names
# reads the network group. Code that holds the key has no reason to touch any of
# them.
secrets_in_key_places() {
	secrets_names
	ambient_names | awk '$2 == "environment" || $2 == "filesystem" || $2 == "process"'
	denied_packages | awk '$2 == "filesystem" { gsub(/-/, "_", $1); print $1 "::", $2 }'
}

# The key's places are the chokepoint; this directory, where the price
# provider's trait and request sit, but for spent/; and any file in a read crate
# that names the key's type, wherever it sits. The directory is a place, and not
# only the files naming the type, because a method in a file of its own reaches
# the key through a field without writing it.
#
# spent/ stands outside by directory only. The spent journal opens and appends
# to the file it is handed, and the key cannot reach it from there: an entry
# holds no key, the record is handed to the provider and never the reverse, and
# the journal is told its host as a string. So nothing there has reason to name
# the type, and a file there that does is drawn back in.
price_place="crates/fetch/src/price"
spent_place="$price_place/spent"

key_type() {
	echo ApiKey key
}

# Cargo sets both itself for each compile, to the package's own directory and
# the integration tests' scratch directory, and neither carries a value a user
# exported. Exactly these two calls are taken out of a line before it is read,
# and nothing else is: a longer macro name ending in env! keeps them.
secrets_unbaked() {
	awk '
		function word(c) { return c ~ /[A-Za-z0-9_]/ }
		{
			rest = $0
			kept = ""
			last = ""
			while (match(rest, /env!\("CARGO_(MANIFEST_DIR|TARGET_TMPDIR)"\)/)) {
				before = RSTART > 1 ? substr(rest, RSTART - 1, 1) : last
				if (word(before)) {
					kept = kept substr(rest, 1, RSTART + RLENGTH - 1)
				} else {
					kept = kept substr(rest, 1, RSTART - 1)
				}
				last = ")"
				rest = substr(rest, RSTART + RLENGTH)
			}
			print kept rest
		}
	' "$1"
}

# A member's directory, relative to the root, off the path cargo prints beside
# it. cargo prints that path as the kernel resolves it, so the root is compared
# the same way.
member_directory() {
	local root printed
	root="$(pwd -P)"
	printed="$(cargo tree -p "$1" --depth 0 --prefix none --format '{p}' |
		sed -n '1s/.*(\(.*\))$/\1/p')" || return 1
	case "$printed" in
	"$root"/*) printf '%s\n' "${printed#"$root"/}" ;;
	*)
		echo "$prog: $1 sits at '$printed', outside $root, where this gate does not read" >&2
		return 1
		;;
	esac
}

gate_secrets() {
	local members member dir sources named file deps package reason \
		everywhere in_place linking unbaked found packages crates files

	members="$(workspace_members)" || return 1

	everywhere=""
	in_place=""
	linking=""
	packages=""
	crates=0
	files=0
	for member in $members; do
		dir="$(member_directory "$member")" || return 1
		if [ "$dir" = "$ambient_crate" ]; then
			continue
		fi
		crates=$((crates + 1))

		sources="$(find "$dir" -name '*.rs' | sort)"
		if [ -z "$sources" ]; then
			echo "$prog: no Rust source under $dir, so this gate reads nothing of $member" >&2
			return 1
		fi
		named=" $(ambient_reaches <(key_type) $sources | awk -F: '{ print $1 }' | sort -u | tr '\n' ' ')" ||
			return 1
		for file in $sources; do
			files=$((files + 1))
			case "$file" in
			"$spent_place"/*) ;;
			"$chokepoint"/* | "$price_place"/*)
				in_place="$in_place $file"
				continue
				;;
			esac
			case "$named" in
			*" $file "*) in_place="$in_place $file" ;;
			*) everywhere="$everywhere $file" ;;
			esac
		done

		deps=" $(direct_dependencies "$member" | tr '\n' ' ')" || return 1
		while read -r package reason; do
			case "$reason" in
			environment | keychain) ;;
			*) continue ;;
			esac
			case "$deps" in
			*" $package "*) packages="$packages  $member lists $package ($reason)
" ;;
			esac
		done <<-EOF
		$(denied_packages)
		EOF
		for package in $secrets_python_packages; do
			case "$deps" in
			*" $package "*)
				linking="$linking $sources"
				break
				;;
			esac
		done
	done

	if [ "$files" -eq 0 ]; then
		echo "$prog: no crate but $ambient_crate in the workspace, so this gate reads nothing" >&2
		return 1
	fi

	# The two calls are taken out of a copy, laid out as the tree is, so what
	# the matcher prints names the file and line as they stand.
	unbaked="$(mktemp -d "${TMPDIR:-/tmp}/vfi-secrets.XXXXXX")" || return 1
	for file in $everywhere $in_place; do
		mkdir -p "$unbaked/$(dirname "$file")"
		secrets_unbaked "$file" >"$unbaked/$file"
	done
	if ! found="$(
		cd "$unbaked" || exit 1
		if [ -n "$everywhere" ]; then
			ambient_reaches <(secrets_everywhere) $everywhere || exit 1
		fi
		if [ -n "$in_place" ]; then
			ambient_reaches <(secrets_in_key_places) $in_place || exit 1
		fi
		if [ -n "$linking" ]; then
			ambient_reaches <(secrets_python_names) $linking || exit 1
		fi
	)"; then
		rm -rf "$unbaked"
		echo "$prog: the matcher could not run over the crates this gate reads" >&2
		return 1
	fi
	rm -rf "$unbaked"

	if [ -n "$found" ] || [ -n "$packages" ]; then
		echo "$prog: these could hand the engine a key it was not given:" >&2
		if [ -n "$found" ]; then
			printf '%s\n' "$found" | sort -t: -k1,1 -k2,2n | sed 's/^/  /' >&2
		fi
		printf '%s' "$packages" >&2
		return 1
	fi

	echo "secrets: $files in $crates crates read, $(printf '%s\n' $in_place | awk 'NF { n++ } END { print n + 0 }') in the key's places, none reaches for a key; $(printf '%s\n' $linking | awk 'NF { n++ } END { print n + 0 }') where Python is linked, none brings a module of Python's in"
}

# Anchor 3: every boundary between stages is a typed, versioned contract, and a
# change that breaks compatibility fails the build. Which changes those are is
# not something this gate can read off a contract — a rename and a new field
# beside a deleted one are the same edit to anything that cannot read the
# meaning — and the format contracts are written in belongs to the task that
# writes the first one. So what is written down here is the rule that holds
# whatever that format turns out to be, and this is the only place it is stated:
#
#   A contract is a directory under contracts/. What it presents at version N
#   is the single file contracts/<name>/v<N>.*, whatever extension the format
#   gives it. contracts/<name>/versions records every version published so far,
#   one "v<N> <sha256>" line apiece, consecutive from v1.
#
#   A published version is frozen, and every change to one counts as breaking.
#   Not because every change is: because the stage on the other side was
#   compiled against the bytes that were there, and nothing mechanical can tell
#   an addition from a removal without reading a format that does not exist yet.
#
#   What a version does about a change is carry it. A change publishes v<N+1>
#   as its own file with its own line in versions. Nothing already published is
#   edited, and nothing versions names is deleted.
#
# That fixes the shape of contracts/ and says nothing about what is inside a
# contract file, which is the ADR-gated decision this gate is waiting for.

# Nothing today. contracts/ is created by the task that writes the first
# contract; until then the glob matches nothing and the gate runs over an empty
# set, which is an absence rather than a gate that cannot fail.
contract_names() {
	local dir
	for dir in contracts/*/; do
		if [ -d "$dir" ]; then
			dir="${dir%/}"
			printf '%s\n' "${dir#contracts/}"
		fi
	done
}

# Whichever of the three the machine has: sha256sum and shasum print the digest
# first, openssl prints it last. A machine with none of them fails the gate
# rather than skipping the check.
contract_digest() {
	local out
	if command -v sha256sum >/dev/null 2>&1; then
		out="$(sha256sum "$1")" || return 1
		printf '%s\n' "${out%% *}"
	elif command -v shasum >/dev/null 2>&1; then
		out="$(shasum -a 256 "$1")" || return 1
		printf '%s\n' "${out%% *}"
	elif command -v openssl >/dev/null 2>&1; then
		out="$(openssl dgst -sha256 "$1")" || return 1
		printf '%s\n' "${out##* }"
	else
		echo "$prog: no sha256 program to digest a contract with" >&2
		return 1
	fi
}

is_sha256() {
	case "$1" in
	"" | *[!0-9a-f]*) return 1 ;;
	esac
	[ "${#1}" -eq 64 ]
}

# One contract against its own record. Anything wrong prints a line on stdout
# for the gate to collect; a return of 1 means the check could not be made at
# all, which is not the same answer as a contract that failed it. A malformed
# record line stops this contract there — what the rest of the file claims is
# not worth reading once the shape is wrong.
check_contract() {
	local name dir record version digest extra number previous surface count
	local expected published match base

	name="$1"
	dir="contracts/$name"
	record="$dir/versions"

	if [ ! -f "$record" ]; then
		printf '  %s: has no versions file, so nothing records what it published\n' "$name"
		return 0
	fi

	previous=0
	published=" "
	while read -r version digest extra; do
		[ -n "$version" ] || continue

		case "$version" in
		v*) number="${version#v}" ;;
		*) number="" ;;
		esac
		case "$number" in
		"" | *[!0-9]* | 0*)
			printf '  %s: versions names "%s", and a published version is a v<N> from v1\n' \
				"$name" "$version"
			return 0
			;;
		esac
		if [ -n "$extra" ]; then
			printf '  %s: the %s line in versions carries more than a version and a digest\n' \
				"$name" "$version"
			return 0
		fi
		if ! is_sha256 "$digest"; then
			printf '  %s: the %s line in versions records no sha256 for it\n' "$name" "$version"
			return 0
		fi
		if [ "$number" -ne "$((previous + 1))" ]; then
			printf '  %s: versions publishes %s where v%s comes next; a bump is the next number\n' \
				"$name" "$version" "$((previous + 1))"
			return 0
		fi
		previous="$number"
		published="$published$version "

		count=0
		surface=""
		for match in "$dir/$version".*; do
			if [ -f "$match" ]; then
				count=$((count + 1))
				surface="$match"
			fi
		done
		if [ "$count" -eq 0 ]; then
			printf '  %s: versions publishes %s and there is no %s.* file\n' \
				"$name" "$version" "$version"
			continue
		fi
		if [ "$count" -gt 1 ]; then
			printf '  %s: %s has more than one file claiming to be its surface\n' "$name" "$version"
			continue
		fi

		expected="$(contract_digest "$surface")" || return 1
		if [ "$expected" != "$digest" ]; then
			printf '  %s: %s changed since it was published; a change publishes v%s instead\n' \
				"$name" "${surface#"$dir/"}" "$((number + 1))"
		fi
	done <"$record"

	if [ "$published" = " " ]; then
		printf '  %s: versions records nothing, so no version of it is published\n' "$name"
		return 0
	fi

	# A version file the record does not name is a surface published by nobody:
	# either a version that skipped the record, or one deleted from it and left
	# on disk. Other files in the directory are not this gate's business.
	for match in "$dir"/v*.*; do
		if [ -f "$match" ]; then
			base="${match##*/}"
			case "$published" in
			*" ${base%%.*} "*) ;;
			*) printf '  %s: %s is a version file versions does not publish\n' "$name" "$base" ;;
			esac
		fi
	done
}

gate_contracts() {
	local names name found problems count

	# The checker before what it checks: its cases sit with the proofs below.
	check_contract_cases || return 1
	names="$(contract_names)" || return 1

	count=0
	problems=""
	for name in $names; do
		count=$((count + 1))
		found="$(check_contract "$name")" || return 1
		if [ -n "$found" ]; then
			problems="$problems$found
"
		fi
	done

	if [ -n "$problems" ]; then
		echo "$prog: contracts that do not match the versions they publish:" >&2
		printf '%s' "$problems" >&2
		return 1
	fi

	if [ "$count" -eq 0 ]; then
		echo "contracts: none to check — contracts/ holds no contract yet"
	else
		echo "contracts: $count checked against the versions they publish"
	fi
}

# ANCHORS.md's "Normalization is data, not code". docs/adr/tag-concept-registry.md
# fixes the shape of that data — TOML under registry/, one file per concept at
# registry/concepts/<concept>.toml — and puts this gate in the same diff as the
# first bytes of it, because a new surface with no gate over it is itself an
# escalation.
#
# The concepts and the kinds an entry may name are read out of the published
# vocabulary and never restated here. That is what makes the record's promise
# true: the day a twenty-ninth concept is published, this goes red until the
# registry accounts for it, and a copy of the list in this file is the one thing
# that promise cannot survive.
#
# Every entry also states how it reads its concept — `exact` where no filer in
# its scope makes the element differ from the published meaning, `stand_in`
# where one does — and may state what period it answers, which is the period
# asked for unless it says otherwise. Both sets are closed by
# docs/adr/candidate-choice.md, and nothing here reads either field for what it
# means: the procedure that ranks a stand-in behind an exact reading is that
# record's and is not written yet. What is checked is that every entry carries a
# reading, that neither field leaves its set, and that only a concept the
# vocabulary measures as a balance answers the filing it was reported in — that
# last read off the published surface, like the concepts and the kinds, rather
# than restated beside it.
#
# A stand-in may also state `kept_beside = true`, the mark
# docs/adr/what-a-reader-is-told-where-a-filers-own-tags-disagree.md adds. What
# is checked is that it stands on a stand-in alone, once, and as a bare true.
#
# What this gate does not do is freeze the registry's bytes. A contract is frozen
# because the stage on the other side compiled against it; the registry is meant
# to change whenever a filer uses a tag not yet listed, and its version is the
# digest of its own bytes, computed by the one interface the registry is reached
# through. Nothing here computes one, so there is no second digest to drift.
#
# The per-filer half is registry/filers/<cik>.toml, one file per filer, named for
# the CIK the fetch → normalize contract keys its retrieval by — ten digits,
# left-padded, and never a ticker, which is reassigned between companies and does
# not cross the boundary at all. The file states that cik back, the kind the filer
# is assigned, and the three overrides: `include`, a rule added for this filer;
# `exclude`, a general rule removed for it, named by the id the general half
# renders; and `assert`, a value stated outright for one concept over one period.
#
# `include` and `exclude` compose to one eligible set however they are written, so
# there is no precedence to settle and none is written here. What is refused is
# the pair that cannot compose — a rule both included and excluded — and two
# assertions for one concept whose periods overlap. Neither is settled by picking
# one, and neither is Unknown: Unknown means a filing was consulted and gave
# nothing, and a defect hidden behind it is the plausible-looking wrong answer
# this milestone exists to prevent.
#
# The concept edges the difference form draws are walked for a cycle twice over:
# once as the general half draws them, and once per filer over the edges its own
# file leaves in place — the general ones less the rules it excludes, plus the
# difference rules it includes. That second walk is the one thing here that
# composes anything, and it composes only the edges: which of them a filer's kind
# admits is the interface's question, and a subset of an acyclic graph is acyclic
# either way.
#
# Beside the two halves sits registry/filings.toml, the list of forms whose facts
# may answer a period, which docs/adr/which-filings-may-set-a-value.md fixes. A
# registry without it is refused, and so is one whose list names no form. Each
# entry is a form and its source and nothing else, no form is named twice, and
# none ends in /A: an amendment is admitted with the form it amends, and that
# rule is the engine's constant and never an entry here.
#
# What nothing here checks, said plainly. That an assertion's citation is true,
# or its value right: a required source puts something visible in front of the one
# number that enters normalize with no tag behind it, and nothing stands behind
# that. That a filer's asserted kind is its real accounting shape. That a listed
# form's source says what it is cited for, or that the list names every form a
# filer's own reports are filed under.
#
# registry/filers/ holds a file only for a filer some task has read, and an
# absent directory is a registry with no override in it rather than a fault.
# Asserting a company's accounting shape, or a value on its behalf, is a reading
# of that company's filings and belongs to the task whose fixture asks for it.

# The surface the vocabulary publishes: the highest version its own record names.
# Read from the record rather than from whichever file is newest, because what is
# published is what the record says is published.
vocabulary_surface() {
	local record version digest number highest match count surface

	record="contracts/canonical-concepts/versions"
	if [ ! -f "$record" ]; then
		echo "$prog: no published vocabulary to read the concepts and kinds out of" >&2
		return 1
	fi

	highest=0
	while read -r version digest; do
		[ -n "$version" ] || continue
		number="${version#v}"
		case "$number" in
		"" | *[!0-9]*) continue ;;
		esac
		if [ "$number" -gt "$highest" ]; then
			highest="$number"
		fi
	done <"$record"

	if [ "$highest" -eq 0 ]; then
		echo "$prog: the vocabulary record publishes no version to read" >&2
		return 1
	fi

	count=0
	surface=""
	for match in "${record%/*}/v$highest".*; do
		if [ -f "$match" ]; then
			count=$((count + 1))
			surface="$match"
		fi
	done
	if [ "$count" -ne 1 ]; then
		echo "$prog: the vocabulary publishes v$highest and no single file is it" >&2
		return 1
	fi

	printf '%s\n' "$surface"
}

# The names one table of that surface carries. A sub-table under a concept — the
# per-kind reading revenue publishes — is a table of its own, so its header ends
# the block above it and its keys are never mistaken for names.
vocabulary_names() {
	awk -v want="$2" '
		/^\[\[concept\]\]/ { table = "concept"; next }
		/^\[\[kind\]\]/ { table = "kind"; next }
		/^\[/ { table = ""; next }
		table != "" && /^name = "/ {
			value = $0
			sub(/^name = "/, "", value)
			sub(/".*$/, "", value)
			if (table == want) {
				print value
			}
			table = ""
		}
	' "$1"
}

# The concepts that surface measures at an instant, which is what says where an
# entry may answer the period of the filing it was reported in. Read out of the
# published bytes for the reason the names above are: a list of balances here
# would be a second copy of a reading the vocabulary already publishes, and the
# copy is the one that drifts.
#
# A concept entry ends where the next table begins, so the per-kind reading
# revenue publishes closes its own entry rather than being read as one.
vocabulary_balances() {
	awk '
		function flush() {
			if (name != "" && measure == "balance") {
				print name
			}
			name = ""
			measure = ""
		}
		/^\[\[concept\]\]/ { flush(); in_concept = 1; next }
		/^\[/ { flush(); in_concept = 0; next }
		!in_concept { next }
		/^name = "/ {
			value = $0
			sub(/^name = "/, "", value)
			sub(/".*$/, "", value)
			name = value
			next
		}
		/^measure = "/ {
			value = $0
			sub(/^measure = "/, "", value)
			sub(/".*$/, "", value)
			measure = value
			next
		}
		END { flush() }
	' "$1"
}

# The whole registry, read once: a line per problem, and the tally on the last
# line. A return of 1 means the reading could not be made at all, which is not
# the same answer as a registry that failed it.
#
# The grammar is a subset of TOML and deliberately a narrow one — a table header
# alone on its line, a field written key = value, and an operand list written one
# operand to a line. Anything outside it is refused rather than guessed at, which
# is the only honest answer over a surface where a plausible misreading is the
# failure mode. Narrow is also what lets one reader be both the parser and the
# rule: there is no second reading of these bytes here to drift from the first.
#
# A file that fails on its shape stops there, for the reason a malformed contract
# record does: what the rest of it claims is not worth reading once the shape is
# wrong, and its concept is left out of the accounting rather than reported twice.
read_registry() {
	local surface concepts kinds balances files filers file

	# Joined onto one line: the awk below takes them as a variable, and a
	# variable assignment carrying a newline is not something every awk reads.
	surface="$(vocabulary_surface)" || return 1
	concepts="$(vocabulary_names "$surface" concept | tr '\n' ' ')" || return 1
	kinds="$(vocabulary_names "$surface" kind | tr '\n' ' ')" || return 1
	balances="$(vocabulary_balances "$surface" | tr '\n' ' ')" || return 1
	if [ -z "$concepts" ] || [ -z "$kinds" ]; then
		echo "$prog: no concepts or no kinds to read out of $surface" >&2
		return 1
	fi

	files=""
	if [ -d registry/concepts ]; then
		files="$(find registry/concepts -type f | sort)"
	fi
	if [ -z "$files" ]; then
		echo "  registry/concepts: holds no file, so no published concept is accounted for"
		printf '0 of %s published concepts accounted for, 0 rules, 0 filers\n' \
			"$(printf '%s\n' "$concepts" | awk '{ print NF }')"
		return 0
	fi

	# The per-filer half, read in the same pass. A file with no lines in it is
	# named here rather than by the reader below: awk never visits one, so a
	# filer file that says nothing — and so states no cik, and names no filer —
	# would be the one file nothing read. A concept file needs no such line,
	# because an empty one leaves its concept accounted for neither way.
	filers=""
	if [ -d registry/filers ]; then
		filers="$(find registry/filers -type f | sort)"
		for file in $filers; do
			if [ ! -s "$file" ]; then
				echo "  $file: holds nothing, so it states no cik and names no filer"
			fi
		done
		if [ -n "$filers" ]; then
			files="$files
$filers"
		fi
	fi

	# The list of answering forms, one file at one path. Absent or empty, it is
	# named here for the reason an empty filer file is: awk never visits it.
	if [ ! -f registry/filings.toml ]; then
		echo "  registry/filings.toml: is not there, so nothing says which forms may answer a period"
	elif [ ! -s registry/filings.toml ]; then
		echo "  registry/filings.toml: holds nothing, so it lists no form"
	else
		files="$files
registry/filings.toml"
	fi

	awk -v concept_list="$concepts" -v kind_list="$kinds" -v balance_list="$balances" '
		function trim(s) {
			sub(/^[ \t]+/, "", s)
			sub(/[ \t]+$/, "", s)
			return s
		}

		function say(message) {
			printf "  %s\n", message
		}

		# A shape this reader cannot make sense of. It names the line, and it
		# stops the file: everything after it is read against a state that is
		# already wrong.
		function fault(message) {
			say(FILENAME " line " FNR ": " message)
			broken = 1
		}

		# The scope is a set, so it renders sorted; a scope that rendered in the
		# order written would give one rule two ids.
		function kinds_rendered(   i, j, held, rendered_scope, sorted) {
			if (nkinds == 0) {
				return "*"
			}
			for (i = 1; i <= nkinds; i++) {
				sorted[i] = entry_kind[i]
			}
			for (i = 2; i <= nkinds; i++) {
				held = sorted[i]
				for (j = i - 1; j >= 1 && sorted[j] > held; j--) {
					sorted[j + 1] = sorted[j]
				}
				sorted[j + 1] = held
			}
			rendered_scope = sorted[1]
			for (i = 2; i <= nkinds; i++) {
				rendered_scope = rendered_scope "," sorted[i]
			}
			return rendered_scope
		}

		# A rule is its concept, its kind scope, its form and its operands in the
		# order written, and its id is those rendered rather than written beside
		# them — so it cannot be mistyped, cannot be copied onto a second rule,
		# and cannot drift from what it names. Each operand carries which kind of
		# operand it is, so no taxonomy name can collide with a concept name.
		function rule_id(   i, id) {
			id = concept "|" kinds_rendered() "|" form "|"
			for (i = 1; i <= nops; i++) {
				if (i > 1) {
					id = id "+"
				}
				if (op_kind[i] == "concept") {
					id = id "concept:" op_concept[i]
				} else {
					id = id "element:" op_taxonomy[i] ":" op_tag[i]
				}
			}
			return id
		}

		function finish_entry(   i, id, shaped) {
			if (!pending) {
				return
			}
			pending = 0

			if (half == "filer" && !has_concept) {
				say(subject ": includes a rule for no concept, so nothing says what it reaches")
				return
			}

			if (!has_form) {
				say(subject ": has an entry with no form, so nothing says what it is")
				return
			}
			if (nops == 0) {
				say(subject ": has a " form " entry with no operands")
				return
			}

			shaped = 1
			if (form == "tag") {
				if (nops != 1 || op_kind[1] != "element") {
					say(subject ": has a tag entry that is not one element")
					shaped = 0
				}
			} else if (form == "sum") {
				if (nops < 2) {
					say(subject ": has a sum entry of fewer than two elements")
					shaped = 0
				}
				for (i = 1; i <= nops; i++) {
					if (op_kind[i] != "element") {
						say(subject ": has a sum entry whose operands are not all elements")
						shaped = 0
						break
					}
				}
			} else if (form == "difference") {
				if (nops != 2 || op_kind[1] != "concept" || op_kind[2] != "element") {
					say(subject ": has a difference entry that is not one concept less one element")
					shaped = 0
				}
			} else if (form == "assert") {
				if (half == "filer") {
					say(subject ": includes an entry of the assert form, and a value asserted for a filer is its own table")
				} else {
					say(subject ": states an assertion, which belongs to a filer file and never to the general mapping")
				}
				shaped = 0
			} else {
				say(subject ": has an entry whose form is " form ", and the four are tag, sum, difference and assert")
				shaped = 0
			}
			if (!shaped) {
				return
			}

			# An entry with no reading is an entry a contest between two of them
			# cannot be settled from, so it is refused rather than read as
			# either one.
			if (!has_reading) {
				say(subject ": has an entry with no reading, so nothing says whether it reads the concept or stands in for it")
				return
			}
			if (has_kept_beside && reading == "exact") {
				say(subject ": has an exact entry stating kept_beside, which only a stand_in entry may state")
				return
			}
			# The cover-page shape: a count stamped with the date of the
			# filing rather than with a period end answers the period of the
			# filing it was reported in. Nothing measured over a period is read
			# that way — a duration is the period asked for or it is not that
			# period at all.
			if (answers == "filing_reported_in" && (concept in published_concept) &&
				!(concept in measured_as_a_balance)) {
				say(subject ": has an entry answering the filing it was reported in, and the published vocabulary does not measure " concept " as a balance")
				return
			}

			id = rule_id()
			if (half == "filer") {
				if ((filer SUBSEP id) in excluded) {
					say(subject ": both includes and excludes the rule " id)
				}
				included[filer SUBSEP id] = 1
				if (form == "difference") {
					nfd[filer]++
					fd_from[filer SUBSEP nfd[filer]] = concept
					fd_to[filer SUBSEP nfd[filer]] = op_concept[1]
				}
				return
			}

			if (id in rendered) {
				say(subject ": renders one id for two rules, " id)
			}
			rendered[id] = 1
			nrules++

			if (form == "difference") {
				edge[concept] = edge[concept] " " op_concept[1]
				ndiff++
				diff_id[ndiff] = id
				diff_from[ndiff] = concept
				diff_to[ndiff] = op_concept[1]
			}
		}

		function finish_file(   how, was) {
			was = half
			if (was == "filer") {
				finish_filer_file()
				half = ""
				return
			}
			if (was == "filings") {
				finish_filings_file()
				half = ""
				return
			}
			half = ""
			if (was != "concept" || concept == "") {
				return
			}
			if (broken) {
				accounted[concept] = "broken"
				concept = ""
				return
			}
			finish_entry()
			if (in_operands) {
				say(subject ": leaves an operand list open")
				accounted[concept] = "broken"
				concept = ""
				return
			}

			how = ""
			if (nentries > 0) {
				how = "mapped"
			}
			if (has_unreachable) {
				if (!has_reason) {
					say(subject ": is declared unreachable and states no reason for it")
					how = "broken"
				} else if (how == "mapped") {
					say(subject ": is both mapped and declared unreachable")
					how = "broken"
				} else {
					how = "unreachable"
				}
			}
			accounted[concept] = how
			concept = ""
		}

		# The concept a file is about is its name. Nothing inside restates it:
		# one place says which concept these entries reach, and it is the place
		# the record fixed. Which also means the path has to be exactly the one
		# the record fixed — a concept file one directory deeper would name a
		# concept already named, and both would be read.
		function begin_file(   base, stem) {
			finish_file()
			broken = 0
			section = ""
			pending = 0
			in_operands = 0
			nentries = 0
			nops = 0
			nkinds = 0
			has_form = 0
			has_kinds = 0
			has_operands = 0
			has_reading = 0
			has_answers = 0
			has_kept_beside = 0
			has_unreachable = 0
			has_reason = 0
			has_concept = 0
			form = ""
			reading = ""
			answers = ""
			concept = ""
			subject = FILENAME

			# Which half a file is in is which directory it is in, and the two
			# are read by different rules from here down.
			if (FILENAME ~ /^registry\/filers\//) {
				half = "filer"
				begin_filer_file()
				return
			}
			if (FILENAME == "registry/filings.toml") {
				half = "filings"
				listing = 0
				nlistings = 0
				return
			}
			half = "concept"

			if (FILENAME !~ /^registry\/concepts\/[^\/]+\.toml$/) {
				say(FILENAME ": is not a concept file, and this directory holds one per concept and nothing else")
				broken = 1
				return
			}
			base = FILENAME
			sub(/^.*\//, "", base)
			stem = base
			sub(/\.toml$/, "", stem)
			concept = stem
			subject = concept
			if (!(stem in published_concept)) {
				say(FILENAME ": names " stem ", which the published vocabulary does not publish")
				broken = 1
			}
		}

		function parse_kinds(value,   body, count, i, j, part, name) {
			if (value !~ /^\[.*\]$/) {
				fault("scopes an entry to something that is not a list of kinds")
				return
			}
			body = value
			sub(/^\[/, "", body)
			sub(/\]$/, "", body)
			body = trim(body)
			if (body == "") {
				say(subject ": has an entry scoped to no kind, which no filer can match")
				return
			}

			count = split(body, part, ",")
			for (i = 1; i <= count; i++) {
				name = trim(part[i])
				if (name !~ /^"[a-z_]+"$/) {
					fault("scopes an entry to a kind that is not a bare name")
					return
				}
				sub(/^"/, "", name)
				sub(/"$/, "", name)
				for (j = 1; j <= nkinds; j++) {
					if (entry_kind[j] == name) {
						fault("scopes one entry to the same kind twice")
						return
					}
				}
				if (!(name in published_kind)) {
					say(subject ": scopes an entry to " name ", which the published vocabulary does not publish")
				}
				nkinds++
				entry_kind[nkinds] = name
			}
		}

		# An operand carries its comma even when it is the last one. TOML allows
		# that, and requiring it is what keeps this grammar a subset: a reader
		# that took the comma as optional would accept files no TOML library can.
		function parse_operand(line,   body, count, i, part, key, value, nkeys, taxonomy, tag, named) {
			if (line !~ /^\{.*\},$/) {
				fault("is neither an operand ending in its comma nor the end of the operand list")
				return
			}
			body = line
			sub(/,$/, "", body)
			sub(/^\{/, "", body)
			sub(/\}$/, "", body)

			nkeys = 0
			taxonomy = ""
			tag = ""
			named = ""
			count = split(body, part, ",")
			for (i = 1; i <= count; i++) {
				value = trim(part[i])
				if (value !~ /^[a-z]+ = "[^"]*"$/) {
					fault("writes an operand field that is not a name and a quoted value")
					return
				}
				key = value
				sub(/ = .*$/, "", key)
				sub(/^[a-z]+ = "/, "", value)
				sub(/"$/, "", value)
				nkeys++
				if (key == "taxonomy") {
					taxonomy = value
				} else if (key == "tag") {
					tag = value
				} else if (key == "concept") {
					named = value
				} else {
					fault("writes the operand field " key ", which an operand does not have")
					return
				}
			}

			nops++
			if (nkeys == 2 && taxonomy != "" && tag != "") {
				if (taxonomy !~ /^[a-z][a-z0-9-]*$/ || tag !~ /^[A-Za-z][A-Za-z0-9]*$/) {
					fault("names an element no taxonomy and tag spell")
					return
				}
				op_kind[nops] = "element"
				op_taxonomy[nops] = taxonomy
				op_tag[nops] = tag
			} else if (nkeys == 1 && named != "") {
				op_kind[nops] = "concept"
				op_concept[nops] = named
				if (!(named in published_concept)) {
					say(subject ": has an operand naming " named ", which the published vocabulary does not publish")
				}
			} else {
				fault("writes an operand that is neither an element nor a concept")
			}
		}

		# The fields an entry carries, in the general half and in the include a
		# filer writes alike, because an include is an entry with its concept
		# written out beside it. One reading of them, so the two cannot drift. A
		# field this does not know is not a fault here: each caller names what it
		# was reading in its own words.
		function entry_field(key, written) {
			if (key == "form") {
				if (has_form) {
					fault("states form twice in one entry")
				} else if (written !~ /^"[a-z_]+"$/) {
					fault("states a form that is not a bare name")
				} else {
					form = written
					sub(/^"/, "", form)
					sub(/"$/, "", form)
					has_form = 1
				}
				return 1
			}

			if (key == "kinds") {
				if (has_kinds) {
					fault("states kinds twice in one entry")
					return 1
				}
				has_kinds = 1
				parse_kinds(written)
				return 1
			}

			if (key == "operands") {
				if (has_operands) {
					fault("states operands twice in one entry")
				} else if (written != "[") {
					fault("opens an operand list on a line that carries more than the bracket")
				} else {
					has_operands = 1
					in_operands = 1
				}
				return 1
			}

			# The two fields docs/adr/candidate-choice.md adds, each held to
			# its own closed set and read for nothing else here. What a reading
			# means for a contest between two entries is settled in that record,
			# and the procedure that reads either field is not written yet.
			if (key == "reading") {
				if (has_reading) {
					fault("states reading twice in one entry")
					return 1
				}
				has_reading = 1
				if (written !~ /^"[a-z_]+"$/) {
					fault("states a reading that is not a bare name")
					return 1
				}
				reading = written
				sub(/^"/, "", reading)
				sub(/"$/, "", reading)
				if (reading != "exact" && reading != "stand_in") {
					say(subject ": has an entry whose reading is " reading ", and the two are exact and stand_in")
				}
				return 1
			}

			if (key == "answers") {
				if (has_answers) {
					fault("states answers twice in one entry")
					return 1
				}
				has_answers = 1
				if (written !~ /^"[a-z_]+"$/) {
					fault("states what an entry answers as something that is not a bare name")
					return 1
				}
				answers = written
				sub(/^"/, "", answers)
				sub(/"$/, "", answers)
				if (answers != "period_asked_for" && answers != "filing_reported_in") {
					say(subject ": has an entry answering " answers ", and the two are period_asked_for and filing_reported_in")
				}
				return 1
			}

			if (key == "kept_beside") {
				if (has_kept_beside) {
					fault("states kept_beside twice in one entry")
				} else if (written != "true") {
					fault("states kept_beside as something other than a bare true")
				} else {
					has_kept_beside = 1
				}
				return 1
			}

			return 0
		}

		# The CIK the fetch boundary keys its retrieval by. Read as a length and
		# a run of digits rather than as the interval an ERE would say it in,
		# because not every awk this runs under reads one.
		function is_cik(s) {
			return (length(s) == 10 && s ~ /^[0-9]+$/)
		}

		# An accession, in the shape the document publishes it. The shape is the
		# whole of what is checkable about a citation here.
		function is_accession(s) {
			return (s ~ /^[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9][0-9][0-9][0-9][0-9]$/)
		}

		# A date as the characters the boundary publishes, which is what lets two
		# of them be compared as they are written.
		function is_date(s,   month, day) {
			if (s !~ /^[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]$/) {
				return 0
			}
			month = substr(s, 6, 2) + 0
			day = substr(s, 9, 2) + 0
			return (month >= 1 && month <= 12 && day >= 1 && day <= 31)
		}

		# An inline table on one line — the shape an operand is written in,
		# without the list around it. Its keys land under a generation of their
		# own, so one call cannot read what the call before it left and nothing
		# has to be deleted between them. Returns how many keys it read, and -1
		# for a value that is not one of these at all.
		function parse_inline(value,   body, count, i, part, key, held, nkeys) {
			inline_gen++
			if (value !~ /^\{.*\}$/) {
				return -1
			}
			body = value
			sub(/^\{/, "", body)
			sub(/\}$/, "", body)

			nkeys = 0
			count = split(body, part, ",")
			for (i = 1; i <= count; i++) {
				held = trim(part[i])
				if (held !~ /^[a-z]+ = "[^"]*"$/) {
					return -1
				}
				key = held
				sub(/ = .*$/, "", key)
				sub(/^[a-z]+ = "/, "", held)
				sub(/"$/, "", held)
				if (inline_has(key)) {
					return -1
				}
				inline_value[inline_gen SUBSEP key] = held
				nkeys++
			}
			return nkeys
		}

		function inline_has(key) {
			return ((inline_gen SUBSEP key) in inline_value)
		}

		function inline_at(key) {
			return inline_value[inline_gen SUBSEP key]
		}

		# A period is one of the two shapes the fetch boundary publishes — the
		# date an instant is stated at, or the two a duration runs between — and
		# there is no third. None of them is every period: the case an assertion
		# is written for most often is a true zero, and a filer with no borrowings
		# this year may borrow next year, so an unbounded one is a machine for
		# producing exactly the number that looks right and is not.
		function parse_period(value,   nkeys) {
			has_period = 1
			period_ok = 0

			nkeys = parse_inline(value)
			if (nkeys < 1) {
				say(subject ": states a period that is not a table of the dates it covers")
				return
			}
			if (nkeys == 1 && inline_has("instant")) {
				period_start = inline_at("instant")
				period_end = period_start
			} else if (nkeys == 2 && inline_has("start") && inline_has("end")) {
				period_start = inline_at("start")
				period_end = inline_at("end")
			} else {
				say(subject ": states a period that is neither an instant nor a duration, and an assertion covers the period it names and never every period")
				return
			}
			if (!is_date(period_start) || !is_date(period_end)) {
				say(subject ": states a period whose dates are not dates")
				return
			}
			if (period_start > period_end) {
				say(subject ": states a period that ends before it starts")
				return
			}
			period_ok = 1
		}

		# Where an asserted value was read from. Nothing checks that the citation
		# is true. What the required field buys is that an assertion with no
		# stated ground cannot be written at all.
		function parse_source(value,   nkeys) {
			has_source = 1

			nkeys = parse_inline(value)
			if (nkeys != 2 || !inline_has("accession") || !inline_has("line")) {
				say(subject ": cites a source that is not an accession and the line it is read from")
				return
			}
			if (!is_accession(inline_at("accession"))) {
				say(subject ": cites " inline_at("accession") ", which is not an accession")
			}
			if (inline_at("line") !~ /^[1-9][0-9]*$/) {
				say(subject ": cites a line that is not one")
			}
		}

		# A filer file is about one filer and says so twice: by its name, which
		# is the CIK, and by the cik it states back. The pair is the one
		# duplication in this half, and what it catches is the file copied for a
		# second filer and edited nowhere else.
		function begin_filer_file(   base, stem) {
			ftable = ""
			filer = ""
			cik = ""
			has_cik = 0
			has_kind = 0
			nassertions = 0

			if (FILENAME !~ /^registry\/filers\/[^\/]+\.toml$/) {
				say(FILENAME ": is not a filer file, and this directory holds one per filer and nothing else")
				broken = 1
				return
			}
			base = FILENAME
			sub(/^.*\//, "", base)
			stem = base
			sub(/\.toml$/, "", stem)
			if (!is_cik(stem)) {
				say(FILENAME ": is not named for a CIK, which is ten digits left-padded with zeros and never a ticker")
				broken = 1
				return
			}
			filer = stem
			nfilers++
		}

		function finish_filer_file() {
			if (broken) {
				return
			}
			finish_filer_item()
			if (in_operands) {
				say(subject ": leaves an operand list open")
				return
			}
			nwalk++
			walk_filer[nwalk] = filer
			walk_subject[nwalk] = subject
			if (!has_cik) {
				say(subject ": states no cik, so nothing in it says which filer it is about")
			} else if (cik != filer) {
				say(subject ": states the cik " cik ", which is not the filer its name binds it to")
			}
		}

		# An include, an exclude and an assertion each end where the next table
		# begins, or where the file does.
		function finish_filer_item() {
			if (ftable == "include") {
				finish_entry()
			} else if (ftable == "exclude") {
				finish_exclude()
			} else if (ftable == "assert") {
				finish_assertion()
			}
			ftable = ""
		}

		# The two fields a filer file carries about the filer itself. A ticker is
		# not one of them.
		function filer_field(key, written,   held) {
			if (key == "cik") {
				if (has_cik) {
					fault("states its cik twice")
					return
				}
				if (written !~ /^"[0-9]*"$/) {
					fault("states a cik that is not digits")
					return
				}
				held = written
				sub(/^"/, "", held)
				sub(/"$/, "", held)
				cik = held
				has_cik = 1
				if (!is_cik(held)) {
					fault("states a cik that is not ten digits, left-padded with zeros")
				}
				return
			}

			if (key == "kind") {
				if (has_kind) {
					fault("assigns the filer a second kind")
					return
				}
				if (written !~ /^"[a-z_]+"$/) {
					fault("assigns a kind that is not a bare name")
					return
				}
				held = written
				sub(/^"/, "", held)
				sub(/"$/, "", held)
				has_kind = 1
				if (!(held in published_kind)) {
					say(subject ": assigns the kind " held ", which the published vocabulary does not publish")
				}
				return
			}

			fault("writes the field " key ", which a filer file does not have")
		}

		# The concept an override is about. The general half takes it from the
		# name of the file; here the file is about a filer, so each override
		# writes it out.
		function name_concept(what, written,   held) {
			if (has_concept) {
				fault("names the concept of one override twice")
				return
			}
			if (written !~ /^"[a-z_]+"$/) {
				fault("names a concept that is not a bare name")
				return
			}
			held = written
			sub(/^"/, "", held)
			sub(/"$/, "", held)
			concept = held
			has_concept = 1
			if (!(held in published_concept)) {
				say(subject ": " what " " held ", which the published vocabulary does not publish")
			}
		}

		# An exclude names a general rule by the id that half renders, and this
		# reads only as much of it as says which concept and which kinds it is
		# about. Whether a rule of that id is in the general half is not asked
		# here: an exclude that names nothing removes nothing.
		function finish_exclude(   id, count, part, named, i) {
			if (!has_id) {
				say(subject ": excludes no rule, so nothing says which one is removed")
				return
			}

			id = exclude_id
			count = split(id, part, "[|]")
			if (count != 4 || part[1] == "" || part[2] == "" || part[3] == "" || part[4] == "") {
				say(subject ": excludes " id ", which is not the shape a rule id renders in")
				return
			}
			if (!(part[1] in published_concept)) {
				say(subject ": excludes a rule for " part[1] ", which the published vocabulary does not publish")
			}
			if (part[2] != "*") {
				count = split(part[2], named, ",")
				for (i = 1; i <= count; i++) {
					if (!(named[i] in published_kind)) {
						say(subject ": excludes a rule scoped to " named[i] ", which the published vocabulary does not publish")
					}
				}
			}

			if ((filer SUBSEP id) in included) {
				say(subject ": both includes and excludes the rule " id)
			}
			excluded[filer SUBSEP id] = 1
		}

		# Two assertions for one concept whose periods overlap are ambiguous
		# override data, and this refuses them rather than choosing between them.
		function finish_assertion(   i, stated) {
			stated = 1
			if (!has_concept) {
				say(subject ": states an assertion for no concept")
				stated = 0
			}
			if (!has_period) {
				say(subject ": states an assertion over no period, and an assertion covers the period it names and never every period")
				stated = 0
			}
			if (!has_value) {
				say(subject ": states an assertion with no value")
				stated = 0
			}
			if (!has_source) {
				say(subject ": states an assertion citing no source, which is the one field it cannot be written without")
				stated = 0
			}
			if (!stated || !period_ok) {
				return
			}

			for (i = 1; i <= nassertions; i++) {
				if (as_concept[i] == concept && as_start[i] <= period_end && period_start <= as_end[i]) {
					say(subject ": states two assertions for " concept " whose periods overlap")
					return
				}
			}
			nassertions++
			as_concept[nassertions] = concept
			as_start[nassertions] = period_start
			as_end[nassertions] = period_end
		}

		function finish_filings_file() {
			if (broken) {
				return
			}
			finish_listing()
			if (nlistings == 0) {
				say(subject ": lists no form, so no filing could answer a period")
			}
		}

		# A listed form ends where the next one begins, or where the file does.
		function finish_listing() {
			if (!listing) {
				return
			}
			listing = 0
			if (listed_form == "") {
				say(subject ": has an entry with no form, so nothing says what it lists")
				return
			}
			if (!has_listed_source) {
				say(subject ": lists " listed_form " and states no source for it")
			}
			if (listed_form ~ /\/A$/) {
				say(subject ": lists " listed_form ", and an amendment is admitted with the form it amends and never listed")
			}
			if (listed_form in listed) {
				say(subject ": lists " listed_form " twice")
			}
			listed[listed_form] = 1
		}

		# The edges the difference form draws, walked for a cycle. A concept
		# resolved from a concept resolved from itself has no first step, so the
		# set of these edges has to stay acyclic. The graph is a parameter
		# because the same walk runs over the general half and again over
		# the edges each filer is left with.
		function visit(node, graph,   i, count, part, target) {
			state[node] = 1
			count = split(graph[node], part, " ")
			for (i = 1; i <= count; i++) {
				target = part[i]
				if (state[target] == 1) {
					if (cycle == "") {
						cycle = node " to " target
					}
					continue
				}
				if (state[target] == 0) {
					visit(target, graph)
				}
			}
			state[node] = 2
		}

		BEGIN {
			nconcepts = split(concept_list, name, " ")
			for (i = 1; i <= nconcepts; i++) {
				published_concept[name[i]] = 1
				published[i] = name[i]
			}
			count = split(kind_list, name, " ")
			for (i = 1; i <= count; i++) {
				published_kind[name[i]] = 1
			}
			count = split(balance_list, name, " ")
			for (i = 1; i <= count; i++) {
				measured_as_a_balance[name[i]] = 1
			}
			concept = ""
			cycle = ""
			half = ""
		}

		FNR == 1 { begin_file() }

		broken { next }

		half == "concept" {
			line = trim($0)
			if (line == "" || line ~ /^#/) {
				next
			}

			if (in_operands) {
				if (line == "]") {
					in_operands = 0
					next
				}
				parse_operand(line)
				next
			}

			if (line == "[[entry]]") {
				finish_entry()
				section = "entry"
				pending = 1
				nentries++
				nops = 0
				nkinds = 0
				has_form = 0
				has_kinds = 0
				has_operands = 0
				has_reading = 0
				has_answers = 0
				has_kept_beside = 0
				form = ""
				reading = ""
				answers = ""
				next
			}

			if (line == "[unreachable]") {
				finish_entry()
				if (has_unreachable) {
					fault("declares the concept unreachable twice")
					next
				}
				section = "unreachable"
				has_unreachable = 1
				next
			}

			if (line ~ /^\[/) {
				fault("names a table this format does not have")
				next
			}

			if (line !~ /^[a-z_]+ = /) {
				fault("is neither a comment, a table, nor a field")
				next
			}

			key = line
			sub(/ = .*$/, "", key)
			value = line
			sub(/^[a-z_]+ = /, "", value)

			if (section == "") {
				fault("writes a field with no table above it")
				next
			}

			if (section == "unreachable") {
				if (key != "reason") {
					fault("writes the field " key ", which an unreachable declaration does not have")
				} else if (has_reason) {
					fault("states its reason twice")
				} else if (value !~ /^"[^"]+"$/) {
					fault("states a reason that is not a string with something in it")
				} else {
					has_reason = 1
				}
				next
			}

			if (entry_field(key, value)) {
				next
			}

			fault("writes the field " key ", which an entry does not have")
		}

		# The per-filer half: the same reader over a different grammar. Two
		# fields about the filer itself, then the three tables that edit the
		# eligible set for it.
		half == "filer" {
			line = trim($0)
			if (line == "" || line ~ /^#/) {
				next
			}

			if (in_operands) {
				if (line == "]") {
					in_operands = 0
					next
				}
				parse_operand(line)
				next
			}

			if (line == "[[include]]" || line == "[[exclude]]" || line == "[[assert]]") {
				finish_filer_item()
				ftable = line
				sub(/^\[\[/, "", ftable)
				sub(/\]\]$/, "", ftable)
				pending = (ftable == "include")
				concept = ""
				form = ""
				reading = ""
				answers = ""
				exclude_id = ""
				nops = 0
				nkinds = 0
				has_concept = 0
				has_form = 0
				has_kinds = 0
				has_operands = 0
				has_reading = 0
				has_answers = 0
				has_kept_beside = 0
				has_id = 0
				has_period = 0
				has_value = 0
				has_source = 0
				period_ok = 0
				next
			}

			if (line ~ /^\[/) {
				fault("names a table this format does not have")
				next
			}

			if (line !~ /^[a-z_]+ = /) {
				fault("is neither a comment, a table, nor a field")
				next
			}

			key = line
			sub(/ = .*$/, "", key)
			value = line
			sub(/^[a-z_]+ = /, "", value)

			if (ftable == "") {
				filer_field(key, value)
				next
			}

			if (ftable == "include") {
				if (key == "concept") {
					name_concept("includes a rule for", value)
					next
				}
				if (entry_field(key, value)) {
					next
				}
				fault("writes the field " key ", which an include does not have")
				next
			}

			if (ftable == "exclude") {
				if (key != "id") {
					fault("writes the field " key ", which an exclude does not have")
				} else if (has_id) {
					fault("excludes two rules in one table")
				} else if (value !~ /^"[^"]+"$/) {
					fault("excludes a rule id that is not a string with something in it")
				} else {
					exclude_id = value
					sub(/^"/, "", exclude_id)
					sub(/"$/, "", exclude_id)
					has_id = 1
				}
				next
			}

			if (key == "concept") {
				name_concept("asserts a value for", value)
				next
			}

			if (key == "period") {
				if (has_period) {
					fault("states the period of one assertion twice")
				} else {
					parse_period(value)
				}
				next
			}

			if (key == "value") {
				if (has_value) {
					fault("states the value of one assertion twice")
				} else if (value !~ /^"-?[0-9]+(\.[0-9]+)?"$/) {
					fault("states a value that is not the decimal literal a filing publishes")
				} else {
					has_value = 1
				}
				next
			}

			if (key == "source") {
				if (has_source) {
					fault("cites the source of one assertion twice")
				} else {
					parse_source(value)
				}
				next
			}

			fault("writes the field " key ", which an assertion does not have")
		}

		# The list of answering forms: one table, and the two fields it carries.
		half == "filings" {
			line = trim($0)
			if (line == "" || line ~ /^#/) {
				next
			}

			if (line == "[[entry]]") {
				finish_listing()
				listing = 1
				nlistings++
				listed_form = ""
				has_listed_source = 0
				next
			}

			if (line ~ /^\[/) {
				fault("names a table this format does not have")
				next
			}

			if (line !~ /^[a-z_]+ = /) {
				fault("is neither a comment, a table, nor a field")
				next
			}

			key = line
			sub(/ = .*$/, "", key)
			value = line
			sub(/^[a-z_]+ = /, "", value)

			if (!listing) {
				fault("writes a field with no table above it")
			} else if (key != "form" && key != "source") {
				fault("writes the field " key ", which a listed form does not have")
			} else if ((key == "form") ? (listed_form != "") : has_listed_source) {
				fault("states " key " twice in one entry")
			} else if (value !~ /^"[^"]+"$/) {
				fault("states a " key " that is not a string with something in it")
			} else if (key == "form") {
				listed_form = substr(value, 2, length(value) - 2)
			} else {
				has_listed_source = 1
			}
		}

		END {
			finish_file()

			for (from in edge) {
				if (state[from] == 0) {
					visit(from, edge)
				}
			}
			if (cycle != "") {
				say("the difference form draws a cycle in the concept edges, from " cycle)
			}

			# The same walk per filer, over the general edges less the rules
			# its file excludes plus the difference rules it includes. A filer
			# whose file touches no difference edge has the general set for its
			# own, and that was walked above.
			for (f = 1; f <= nwalk; f++) {
				held = walk_filer[f]
				split("", graph)
				touched = (nfd[held] > 0)
				for (i = 1; i <= ndiff; i++) {
					if ((held SUBSEP diff_id[i]) in excluded) {
						touched = 1
						continue
					}
					graph[diff_from[i]] = graph[diff_from[i]] " " diff_to[i]
				}
				if (!touched) {
					continue
				}
				for (i = 1; i <= nfd[held]; i++) {
					graph[fd_from[held SUBSEP i]] = graph[fd_from[held SUBSEP i]] " " fd_to[held SUBSEP i]
				}
				split("", state)
				cycle = ""
				for (from in graph) {
					if (state[from] == 0) {
						visit(from, graph)
					}
				}
				if (cycle != "") {
					say(walk_subject[f] ": draws a cycle in the concept edges of its own eligible set, from " cycle)
				}
			}

			covered = 0
			for (i = 1; i <= nconcepts; i++) {
				held = published[i]
				if (accounted[held] == "mapped" || accounted[held] == "unreachable") {
					covered++
				} else if (accounted[held] != "broken") {
					say(held ": is accounted for neither way, by no entry and no unreachable declaration")
				}
			}

			printf "%d of %d published concepts accounted for, %d rules, %d filers\n", covered, nconcepts, nrules, nfilers
		}
	' $files
}

# The problems alone, which is what a planted case asks for.
check_registry() {
	read_registry | sed '$d'
}

gate_registry() {
	local output tally problems

	# The checker before what it checks: its cases sit with the proofs below.
	check_registry_cases || return 1

	output="$(read_registry)" || return 1
	tally="$(printf '%s\n' "$output" | tail -1)"
	problems="$(printf '%s\n' "$output" | sed '$d')"

	if [ -n "$problems" ]; then
		echo "$prog: the registry is not what its record and the published vocabulary allow:" >&2
		printf '%s\n' "$problems" >&2
		return 1
	fi

	echo "registry: $tally"
}

# AGENTS.md's "the benchmark shows no regression past the set threshold". A
# workload is a directory under benchmarks/<stage>/ holding what the stage runs
# over and what it cost, both committed; the thresholds it is allowed to drift by
# are benchmarks/thresholds, one file for every stage. The harness that measures
# is code and lives with the crate it exercises (docs/layout.md), as that crate's
# `bench` test target. What it measures, and why none of it is a wall clock, is
# written down there with the code that does it.
#
# Which harnesses run is read off benchmarks/ rather than listed here, for the
# reason fixtures gives: a list would be a second place saying which stages have a
# workload, and the copy that drifts is the one nobody runs. benchmarks/thresholds
# is a file, so the glob passes over it.
#
# Release is not a preference. The committed baseline describes optimized code,
# and the same numbers taken from a debug build measure something else.
benchmark_stages() {
	local dir
	for dir in benchmarks/*/; do
		if [ -d "$dir" ]; then
			dir="${dir%/}"
			printf '%s\n' "${dir#benchmarks/}"
		fi
	done
}

gate_benchmark() {
	local stages stage count
	stages="$(benchmark_stages)" || return 1

	count=0
	for stage in $stages; do
		count=$((count + 1))
		cargo test -p "vfi-$stage" --test bench --release || return 1
	done

	# As with fixtures, an empty set here is not an absence: the baseline is
	# committed, so nothing under benchmarks/ means the baseline was deleted.
	if [ "$count" -eq 0 ]; then
		echo "$prog: benchmarks/ holds no stage, so this gate checks nothing" >&2
		return 1
	fi
}

# Anchor 1: the engine computes and the shell presents, enforced by "the shell
# has no dependency path to filings or computation code". Until the first file
# under shell/ nothing here read the shell at all. docs/adr/gui-toolkit.md
# (ADR-001) decides what a gate reads there, under Enforcement, and the four
# gates below are that record built: the packages the shell may install, the
# imports of its Python, what its QML may hold, and its tests run with no
# screen. Each of the first three reads against one list. The lists and their
# readers are here and nowhere under shell/, so that widening one is a change
# to this file.
#
# What none of the four sees, said here rather than left to be found:
#   - arithmetic written in plain Python or in a QML expression. Nothing here
#     reads for it, and ANCHORS.md leaves it to the reviewer;
#   - a file under shell/ that is not the manifest, the lock, a .py, a .qml or
#     a JavaScript file by its name: a compiled module, a qmldir, a file of
#     data. None is read, and Python or Qt would load some of them;
#   - what the package does once it is imported, and whether what stands
#     installed is still, byte for byte, what the lock's digests named;
#   - the look, whether the words are plain, and smoothness, which are the
#     owner's by the same record.
shell_root="shell"
shell_manifest="$shell_root/pyproject.toml"
shell_lock="$shell_root/requirements.lock"
shell_tests_dir="$shell_root/tests"

# Where the packages are installed, by this runner or by a person. git ignores
# it and no gate reads under it: what stands there is the package's own, Qt's
# QML and JavaScript among it, and none of it is the shell's.
shell_environment="$shell_root/.venv"

# The engine as the shell loads it: the one Python module, built from the one
# crate, by docs/adr/how-the-shell-reaches-the-engine.md. cargo makes the
# library and shell_module_make copies it here under the name Python looks
# for, beside the shell's own package, so no packaging tool and no package in
# the lock is asked for. git ignores it, a copy of the tree leaves it out, and
# it is the one compiled file under shell/.
shell_module_name="vfi_boundary"
shell_module_crate="vfi-boundary"
shell_module="$shell_root/$shell_module_name.so"

# PyO3 runs a Python to ask how to build unless it is told to ask none, and
# links that Python's library unless it is told the library is one Python
# loads. Both are said to every cargo this runner starts, the build and tests
# gates among them, so that a build of the workspace needs no Python and no
# two gates build PyO3 two ways.
export PYO3_NO_PYTHON=1
export PYO3_BUILD_EXTENSION_MODULE=1

# A package's name as the index compares it: case, and runs of -, _ and .,
# alike. An awk function, written once and given to each program that needs it.
index_name='function index_name(name) { name = tolower(name); gsub(/[-_.]+/, "-", name); return name }'

# Every file under shell/ whose name matches $1, the environment apart. Links
# are followed, since Python and Qt would follow them.
shell_files() {
	find -L "$shell_root" -path "$shell_environment" -prune -o -name "$1" ! -type d -print | sort
}

# The packages the shell may install, which is the whole of what may stand in
# the manifest or the lock. docs/adr/gui-toolkit.md: "It installs
# `PySide6_Essentials`, pinned to one version, and not `PySide6` whole. So Qt
# Graphs and every other GPL-only module stay out", and under Enforcement,
# "`PySide6`, `PySide6_Addons` and any numeric library are refused." So this is
# a list of what is let in, and everything else is refused by not being on it.
# A new entry here loosens a gate.
shell_packages_allowed() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	# The one package the record names.
	PySide6_Essentials
	# What that package itself requires, and nothing more: the runtime of the
	# binding generator, which every module of it links.
	shiboken6
	EOF
}

# The manifest, in a form narrow enough for this to read whole: a comment, the
# one table [project], a field written key = "value", and the requirements as
# a list with one quoted requirement to a line, each ending in its comma.
# Anything else is refused rather than passed over, since a table or a form
# this does not read is a place a package could be named unseen. A requirement
# is one package at one exact version and nothing more.
#
# Prints a line for each thing read, and a line starting with two spaces for
# each thing wrong:
#   requires <name as the index compares it> <version> <name as written>
#   python <N> <M>, for requires-python = ">=3.N,<3.M"
shell_manifest_reads() {
	awk -v file="$shell_manifest" "$index_name"'
		function say(message) { printf "  %s line %d: %s\n", file, NR, message }

		/^[ \t]*$/ || /^[ \t]*#/ { next }

		listing {
			line = $0
			sub(/^[ \t]+/, "", line)
			sub(/[ \t]+$/, "", line)
			if (line == "]") {
				listing = 0
				next
			}
			if (line !~ /^"[^"]*",$/) {
				say("is neither one quoted requirement ending in its comma nor the end of the list")
				next
			}
			requirement = substr(line, 2, length(line) - 3)
			if (requirement !~ /^[A-Za-z0-9][A-Za-z0-9._-]*==[0-9][A-Za-z0-9.+!]*$/) {
				say("requires \"" requirement "\", which is not one package at one exact version")
				next
			}
			name = requirement
			sub(/==.*$/, "", name)
			version = requirement
			sub(/^.*==/, "", version)
			print "requires", index_name(name), version, name
			next
		}

		/^\[/ {
			table = $0
			if (table != "[project]") {
				say("opens the table " table ", which this gate does not read")
			} else if (opened++) {
				say("opens [project] twice")
			}
			next
		}

		table != "[project]" {
			if (table == "") {
				say("writes a field above any table")
			}
			next
		}

		{
			if ($0 !~ /^[a-z-]+ = /) {
				say("is neither a comment, a table nor a field")
				next
			}
			key = $0
			sub(/ = .*$/, "", key)
			value = $0
			sub(/^[a-z-]+ = /, "", value)
			if (key in stated) {
				say("states " key " twice")
				next
			}
			stated[key] = 1

			if (key == "dependencies") {
				if (value != "[") {
					say("opens the list of requirements on a line that holds more than the bracket")
				} else {
					listing = 1
				}
				next
			}
			if (value !~ /^"[^"]*"$/) {
				say("states " key " as something other than one quoted string")
				next
			}
			value = substr(value, 2, length(value) - 2)
			if (key == "requires-python") {
				if (value !~ /^>=3\.[0-9]+,<3\.[0-9]+$/) {
					say("states the versions of Python as \"" value "\", and this gate reads >=3.N,<3.M")
					next
				}
				floor = value
				sub(/^>=3\./, "", floor)
				sub(/,.*$/, "", floor)
				ceiling = value
				sub(/^.*<3\./, "", ceiling)
				print "python", floor, ceiling
				next
			}
			if (key != "name" && key != "version" && key != "description") {
				say("writes the field " key ", which this gate does not read")
			}
		}

		END {
			if (listing) {
				printf "  %s: leaves the list of requirements open\n", file
			}
		}
	' "$shell_manifest"
}

# The lock, in pip's requirements form with every digest required, read as
# narrowly: a comment, or one package at one exact version followed by its
# sha256 digests, one logical line apiece, carried over physical lines by a
# closing backslash. An option, an address, a marker or a second file named is
# refused, since each is a way to install what this never read.
#
# Prints, as the manifest's reader does:
#   holds <name as the index compares it> <version> <name as written> <digests>
shell_lock_reads() {
	awk -v file="$shell_lock" "$index_name"'
		function say(message) { printf "  %s line %d: %s\n", file, began, message }

		function entry(text,   count, part, i, name, version) {
			count = split(text, part, " ")
			if (part[1] !~ /^[A-Za-z0-9][A-Za-z0-9._-]*==[0-9][A-Za-z0-9.+!]*$/) {
				say("is neither a comment nor one package at one exact version with its digests")
				return
			}
			name = part[1]
			sub(/==.*$/, "", name)
			version = part[1]
			sub(/^.*==/, "", version)
			for (i = 2; i <= count; i++) {
				# --hash=sha256: and the 64 characters of the digest.
				if (part[i] !~ /^--hash=sha256:[0-9a-f]+$/ || length(part[i]) != 78) {
					say("holds " name " with \"" part[i] "\", which is not a sha256 digest")
					return
				}
			}
			if (count < 2) {
				say("holds " name " with no digest")
				return
			}
			if (index_name(name) in seen) {
				say("holds " index_name(name) " twice")
				return
			}
			seen[index_name(name)] = 1
			print "holds", index_name(name), version, name, count - 1
		}

		{
			line = $0
			if (!carried) {
				if (line ~ /^[ \t]*$/ || line ~ /^[ \t]*#/) {
					next
				}
				logical = ""
				began = NR
			}
			if (line ~ /\\$/) {
				sub(/\\$/, "", line)
				logical = logical line " "
				carried = 1
				next
			}
			carried = 0
			entry(logical line)
		}

		END {
			if (carried) {
				printf "  %s line %d: ends on a line that carries on\n", file, began
			}
		}
	' "$shell_lock"
}

# The manifest and the lock against the list and against each other: a line
# for each thing wrong, and the tally on the last line. A return of 1 means the
# reading could not be made at all.
#
# The lock is generated from the manifest, by the commands docs/layout.md
# gives, and ANCHORS.md has the build fail where a generated copy drifts from
# its source. What this holds of that, without asking the index, is that the
# lock holds every package the manifest requires at the version it requires.
# That the lock holds all an install brings is held where it is installed: pip,
# told to require digests, refuses a package the lock does not name.
read_shell_packages() {
	local allowed absent

	absent=no
	if [ ! -f "$shell_manifest" ]; then
		echo "  $shell_manifest is not there, so nothing says what the shell requires"
		absent=yes
	fi
	if [ ! -f "$shell_lock" ]; then
		echo "  $shell_lock is not there, so nothing says what an install brings"
		absent=yes
	fi
	if [ "$absent" = yes ]; then
		echo "nothing read"
		return 0
	fi

	allowed="$(shell_packages_allowed | awk "$index_name"'{ print index_name($1) }' | tr '\n' ' ')" || return 1
	{ shell_manifest_reads && shell_lock_reads; } |
		awk -v allowed="$allowed" -v manifest="$shell_manifest" -v lock="$shell_lock" '
			BEGIN {
				count = split(allowed, list, " ")
				for (i = 1; i <= count; i++) {
					ok[list[i]] = 1
				}
			}

			/^  / { print; next }

			$1 == "requires" {
				required++
				if (!($2 in ok)) {
					print "  " manifest ": requires " $2 ", written " $4 ", which is not a package the shell may install"
				}
				if ($2 in wanted) {
					print "  " manifest ": requires " $2 " twice"
				}
				wanted[$2] = $3
			}

			$1 == "holds" {
				held++
				digests += $5
				if (!($2 in ok)) {
					print "  " lock ": holds " $2 ", written " $4 ", which is not a package the shell may install"
				}
				has[$2] = $3
			}

			$1 == "python" { python = 1 }

			END {
				for (name in wanted) {
					# Compared as text: 1.0 and 1.00 are two versions.
					if (!(name in has)) {
						print "  the manifest requires " name "==" wanted[name] ", and the lock does not hold it"
					} else if ((has[name] "") != (wanted[name] "")) {
						print "  the manifest requires " name "==" wanted[name] ", and the lock holds it at " has[name]
					}
				}
				if (required == 0) {
					print "  " manifest ": requires no package, so there is nothing the lock is generated from"
				}
				if (!python) {
					print "  " manifest ": states no versions of Python for the shell to run under"
				}
				printf "%d required by the manifest, %d in the lock under %d digests, each on the list of %d\n", required, held, digests, count
			}
		'
}

gate_shell_packages() {
	local output tally problems

	output="$(read_shell_packages)" || return 1
	tally="$(printf '%s\n' "$output" | tail -1)"
	problems="$(printf '%s\n' "$output" | sed '$d')"

	if [ -n "$problems" ]; then
		echo "$prog: the shell's manifest and lock are not what its record allows:" >&2
		printf '%s\n' "$problems" >&2
		return 1
	fi

	echo "shell_packages: $tally"
}

# A Python the manifest has the shell run under, as the path the interpreter
# gives for itself. A launcher standing in front of several interpreters is
# read past that way, so what is run is the interpreter, and nothing that
# rewrites its own launchers after an install. The names are tried as a person
# would type them, then one for each version the manifest allows, newest first.
shell_python() {
	local range floor ceiling minor candidates candidate found

	if [ ! -f "$shell_manifest" ]; then
		echo "$prog: $shell_manifest is not there, so nothing says which Python the shell runs under" >&2
		return 1
	fi
	range="$(shell_manifest_reads | awk '$1 == "python" { print $2, $3; exit }')" || return 1
	if [ -z "$range" ]; then
		echo "$prog: $shell_manifest states no versions of Python to look for one of" >&2
		return 1
	fi
	floor="${range% *}"
	ceiling="${range#* }"

	candidates="python3 python"
	minor=$((ceiling - 1))
	while [ "$minor" -ge "$floor" ]; do
		candidates="$candidates python3.$minor"
		minor=$((minor - 1))
	done

	for candidate in $candidates; do
		command -v "$candidate" >/dev/null 2>&1 || continue
		found="$("$candidate" -c 'import sys
if sys.version_info[0] == 3 and int(sys.argv[1]) <= sys.version_info[1] < int(sys.argv[2]):
    print(sys.executable)' "$floor" "$ceiling" 2>/dev/null)" || continue
		if [ -n "$found" ]; then
			printf '%s\n' "$found"
			return 0
		fi
	done

	echo "$prog: no Python from 3.$floor up to and not 3.$ceiling on this machine, which is what $shell_manifest has the shell run under" >&2
	return 1
}

# What the shell's Python may import, which is the whole of it. ADR-001's
# Decision has "Qt Quick views in QML, over models and a timer in Python", and
# its Enforcement, "No database, no network, no `PySide6.QtSql` or
# `PySide6.QtNetwork`, both of which Essentials contains; and no engine crate
# but the one interface." So this is a list of what is let in. The word beside
# a module is whose it is. An entry lets in the module and what stands under
# it, and nothing above it: PySide6 itself is not here, so each of its modules
# is on the list or refused. A module that is the shell's own must also be a
# file this gate read.
#
# None opens a database, a network connection or another process. The one
# engine module here is the one interface, vfi_boundary, by
# docs/adr/how-the-shell-reaches-the-engine.md: "Its list gains `vfi_boundary`
# and nothing else of the engine". A new entry here loosens a gate.
shell_imports_allowed() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	# The four the Decision needs: the timer, a model's base classes and the
	# address of a file; the application; what a model is registered with; and
	# the view.
	PySide6.QtCore   qt
	PySide6.QtGui    qt
	PySide6.QtQml    qt
	PySide6.QtQuick  qt

	# The arguments the application is started with, and its exit status.
	sys              python
	# The clock a trial says how long its rows took to make by.
	time             python
	# Python's own test runner, which is what runs the shell's tests.
	unittest         python

	# The shell's own package.
	vfi_shell        shell

	# The engine, through its one door. It is compiled, so no file of it is
	# read here: the shell_tests gate holds every name it offers to a list.
	vfi_boundary     engine
	EOF
}

# Every import in the files named after $1, the Python that reads them: a line
# for each thing wrong, and the tally on the last line.
#
# Read by Python's own parser, so an import statement is read wherever it
# stands: at the top of a file, inside a function or a class, under a
# condition. `from a import b` is let in where a is, or where a.b is. A
# relative import is read as the module it names from where its file stands.
#
# An import made from a string cannot be read, so the ways to make one are
# refused by name wherever they stand: __import__; exec, eval and compile,
# which run source this never parsed; and __builtins__, which holds all four.
# importlib needs no name here, since importing it is refused by the list. A
# file the parser cannot read is refused whole.
#
# One name is refused though the module that holds it is let in: QProcess,
# which sits in PySide6.QtCore and starts another process. The record's
# Enforcement has "An import list alone does not see it unless it reads the
# names imported", so it is refused as a name imported and as a name written,
# wherever it stands.
#
# What this cannot see, said here rather than left to be found: a module
# reached as an attribute of one that is let in, such as sys.modules; and one
# of the names above reached through a string, such as getattr with
# "__import__". Each is the kind of thing a reader sees in a diff.
shell_imports_reads() {
	local python="$1"
	shift
	"$python" -I - "$shell_root" "$(shell_imports_allowed)" "$@" <<'EOF'
import ast
import sys

root, listed, files = sys.argv[1], sys.argv[2], sys.argv[3:]
allowed = dict(line.split() for line in listed.splitlines())
# exec is refused as a name and never as an attribute: the event loop of a Qt
# application is started by a method of that name.
names_by_string = {
    "__import__": "imports by a string",
    "exec": "runs source this gate never read",
    "eval": "runs source this gate never read",
    "compile": "runs source this gate never read",
    "__builtins__": "holds __import__",
}
attributes_by_string = {
    "__import__": "imports by a string",
    "__builtins__": "holds __import__",
}
# Refused by name inside a module that is let in.
names_in_allowed = {
    "QProcess": "starts another process",
}
problems = []
imports = 0


def refusal(module):
    """Why a module may not be imported, or None where it may."""
    parts = module.split(".")
    for size in range(len(parts), 0, -1):
        whose = allowed.get(".".join(parts[:size]))
        if whose is None:
            continue
        path = root + "/" + module.replace(".", "/")
        if whose == "shell" and path + ".py" not in files and path + "/__init__.py" not in files:
            return "is the shell's own by its name and no file this gate read"
        return None
    return "is not on the list"


for file in files:
    try:
        with open(file, "rb") as source:
            tree = ast.parse(source.read(), file)
    except (SyntaxError, ValueError) as error:
        why = getattr(error, "msg", None) or str(error)
        problems.append((file, getattr(error, "lineno", None) or 1, "cannot be read as Python: " + why))
        continue

    package = file[len(root) + 1:].split("/")[:-1]
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            for alias in node.names:
                imports += 1
                why = refusal(alias.name)
                if why:
                    problems.append((file, node.lineno, "imports " + alias.name + ", which " + why))
        elif isinstance(node, ast.ImportFrom):
            above = max(node.level - 1, 0)
            if above > len(package):
                imports += len(node.names)
                problems.append((file, node.lineno, "imports from above " + root + ", where no module of the shell stands"))
                continue
            base = package[:len(package) - above] if node.level else []
            module = ".".join(base + ([node.module] if node.module else []))
            for alias in node.names:
                imports += 1
                if alias.name in names_in_allowed:
                    problems.append((file, node.lineno, "imports " + alias.name + ", which " + names_in_allowed[alias.name]))
                    continue
                if module and refusal(module) is None:
                    continue
                if alias.name == "*":
                    named = module
                else:
                    named = module + "." + alias.name if module else alias.name
                why = refusal(named)
                if why:
                    problems.append((file, node.lineno, "imports " + named + ", which " + why))
        elif isinstance(node, ast.Name) and node.id in names_by_string:
            problems.append((file, node.lineno, "names " + node.id + ", which " + names_by_string[node.id]))
        elif isinstance(node, ast.Attribute) and node.attr in attributes_by_string:
            problems.append((file, node.lineno, "names " + node.attr + ", which " + attributes_by_string[node.attr]))
        elif isinstance(node, ast.Name) and node.id in names_in_allowed:
            problems.append((file, node.lineno, "names " + node.id + ", which " + names_in_allowed[node.id]))
        elif isinstance(node, ast.Attribute) and node.attr in names_in_allowed:
            problems.append((file, node.lineno, "names " + node.attr + ", which " + names_in_allowed[node.attr]))

for file, line, what in sorted(problems):
    print("  " + file + ":" + str(line) + ": " + what)
print(str(len(files)) + " Python files under " + root + ", " + str(imports) + " imports, each on the list of " + str(len(allowed)))
EOF
}

gate_shell_imports() {
	local sources file python output tally problems
	local -a files

	sources="$(shell_files '*.py')"
	if [ -z "$sources" ]; then
		echo "$prog: $shell_root holds no Python file, so this gate reads nothing" >&2
		return 1
	fi
	while IFS= read -r file; do
		files+=("$file")
	done <<<"$sources"

	python="$(shell_python)" || return 1
	if ! output="$(shell_imports_reads "$python" "${files[@]}")"; then
		echo "$prog: the import reader could not run over $shell_root" >&2
		return 1
	fi
	tally="$(printf '%s\n' "$output" | tail -1)"
	problems="$(printf '%s\n' "$output" | sed '$d')"

	if [ -n "$problems" ]; then
		echo "$prog: the shell's Python imports what its record keeps out of the shell:" >&2
		printf '%s\n' "$problems" >&2
		return 1
	fi

	echo "shell_imports: $tally"
}

# What the shell's QML may import, which is the whole of it. The owner's second
# answer to ADR-001 has QML "for how things look and never for working
# anything out", and the record's Enforcement, "In QML: no `.js` file, no
# `function`, no import outside a list." A new entry here loosens a gate.
shell_qml_allowed() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	# Items, text, views and motion.
	QtQuick
	# The Decision: "a trend is drawn with Qt Quick's own shapes".
	QtQuick.Shapes
	EOF
}

# The QML files named, read line by line as text: a line for each thing wrong,
# and the tally on the last line. Three things are refused:
#   - the word function, and =>, since a function written as an arrow is a
#     function. QML needs neither: a binding and a handler are written without
#     one, and => is no comparison;
#   - an import of a module off the list;
#   - an import by a quoted path, which is a file or a folder and no module.
# A line naming import in any other form is refused as one this cannot read.
#
# A word is matched as ambient matches a name: as text wherever it stands, a
# comment or a string as much as code, and never as the middle of a longer
# word. So "functional" passes, and a label that says "function" is reworded.
#
# What this cannot see, said here rather than left to be found: QML or
# JavaScript made from a string as the application runs, as Qt.createQmlObject,
# Qt.createComponent and Loader load it and Function builds it; what the
# engine hands every QML file with no import, XMLHttpRequest among it; and a
# module a qmldir file imports.
shell_qml_reads() {
	awk -v allowed="$(shell_qml_allowed | tr '\n' ' ')" '
		function word(c) { return c ~ /[A-Za-z0-9_$]/ }

		function names(line, name,   from, at, before) {
			from = 0
			while ((at = index(substr(line, from + 1), name)) > 0) {
				at += from
				# Not substr at 0: one awk reads that as the first character.
				before = at > 1 ? substr(line, at - 1, 1) : ""
				if (!word(before) && !word(substr(line, at + length(name), 1))) {
					return 1
				}
				from = at
			}
			return 0
		}

		function say(message) { printf "  %s:%d: %s\n", FILENAME, FNR, message }

		BEGIN {
			count = split(allowed, list, " ")
			for (i = 1; i <= count; i++) {
				ok[list[i]] = 1
			}
		}

		{
			if (names($0, "function")) {
				say("writes function, and QML holds layout, look and motion alone")
			}
			if (index($0, "=>") > 0) {
				say("writes =>, and a function written as an arrow is a function")
			}
			if (!names($0, "import")) {
				next
			}

			line = $0
			sub(/^[ \t]+/, "", line)
			sub(/[ \t]*;?[ \t\r]*$/, "", line)
			if (line ~ /^import[ \t]+"/) {
				say("imports by a quoted path, which is a file or a folder and no module on the list")
			} else if (line ~ /^import[ \t]+[A-Za-z][A-Za-z0-9_.]*([ \t]+[0-9]+(\.[0-9]+)?)?([ \t]+as[ \t]+[A-Za-z_][A-Za-z0-9_]*)?$/) {
				split(line, part, /[ \t]+/)
				imports++
				if (!(part[2] in ok)) {
					say("imports " part[2] ", which is not on the list")
				}
			} else {
				say("names import in a form this gate does not read")
			}
		}

		END { printf "%d imports, each on the list of %d\n", imports, count }
	' "$@"
}

gate_shell_qml() {
	local sources scripts file output tally problems
	local -a files

	sources="$(shell_files '*.qml')"
	if [ -z "$sources" ]; then
		echo "$prog: $shell_root holds no QML file, so this gate reads nothing" >&2
		return 1
	fi
	while IFS= read -r file; do
		files+=("$file")
	done <<<"$sources"

	output="$(shell_qml_reads "${files[@]}")" || return 1
	tally="$(printf '%s\n' "$output" | tail -1)"
	problems="$(printf '%s\n' "$output" | sed '$d')"

	# By its name alone: a module file of JavaScript is one as much as a script.
	scripts="$(
		shell_files '*.js'
		shell_files '*.mjs'
	)"
	if [ -n "$scripts" ]; then
		problems="$(printf '%s\n' "$scripts" | sed 's/^/  /; s/$/: is a JavaScript file, and the shell holds none/')${problems:+
$problems}"
	fi

	if [ -n "$problems" ]; then
		echo "$prog: the shell's QML holds what its record keeps out of it:" >&2
		printf '%s\n' "$problems" >&2
		return 1
	fi

	echo "shell_qml: ${#files[@]} QML files under $shell_root, $tally; no JavaScript file, no function"
}

# The shell's tests run against the package itself, installed from the lock
# alone into $shell_environment: by pip with every digest required, so a file
# the lock does not name is refused, and with no cache, so nothing is written
# outside the workspace. --use-deprecated=legacy-certs has pip check the index
# against the certificates it carries: an agent's run cannot reach the
# system's trust store, by sessions/2026-12-28-decider-2.md, and the option
# holds as well where it can. The environment holds no pip of its own. The
# Python that made it installs into it, so what stands there is what the lock
# names and nothing else.
#
# It is made once and kept. Where it stands, runs, and holds exactly the
# packages and versions the lock states, nothing is downloaded. A copy of the
# tree holds none, since copy_tree leaves it out, and makes none: a whole run
# hands every copy the environment of the tree it copied, by
# VFI_SHELL_ENVIRONMENT, and a copy handed one that does not agree with its
# own lock fails rather than writing into another tree's.

# $1 stands, its Python runs and is one the manifest allows, and its packages
# are exactly the lock's, by name and version.
shell_environment_agrees() {
	local dir="$1" range info name installed locked

	[ -x "$dir/bin/python" ] || return 1
	[ -f "$shell_manifest" ] && [ -f "$shell_lock" ] || return 1
	range="$(shell_manifest_reads | awk '$1 == "python" { print $2, $3; exit }')" || return 1
	[ -n "$range" ] || return 1
	"$dir/bin/python" -I -c 'import sys
raise SystemExit(not int(sys.argv[1]) <= sys.version_info[1] < int(sys.argv[2]))' $range 2>/dev/null || return 1

	installed="$(
		for info in "$dir"/lib/python*/site-packages/*.dist-info; do
			[ -d "$info" ] || continue
			name="${info##*/}"
			printf '%s\n' "${name%.dist-info}"
		done | awk "$index_name"'{
			version = $0
			sub(/^.*-/, "", version)
			sub(/-[^-]*$/, "")
			print index_name($0) "==" version
		}' | sort
	)"
	locked="$(shell_lock_reads | awk '$1 == "holds" { print $2 "==" $3 }' | sort)" || return 1
	[ -n "$locked" ] && [ "$installed" = "$locked" ]
}

# The environment made afresh at $2 by the Python $1. What pip says goes to
# stderr, since the caller reads stdout for a path.
shell_environment_make() {
	local base="$1" dir="$2" refused

	# A run of shell_tests alone must not install what shell_packages exists
	# to keep out.
	refused="$(read_shell_packages | sed '$d')" || return 1
	if [ -n "$refused" ]; then
		echo "$prog: no environment is made from a manifest and lock shell_packages refuses:" >&2
		printf '%s\n' "$refused" >&2
		return 1
	fi
	if ! "$base" -m pip --version >/dev/null 2>&1; then
		echo "$prog: $base has no pip to install the shell's packages with" >&2
		return 1
	fi

	rm -rf "$dir"
	if ! "$base" -m venv --without-pip "$dir" >&2; then
		echo "$prog: $base could not make an environment at $dir" >&2
		return 1
	fi
	if ! "$base" -m pip --python "$dir/bin/python" install \
		--use-deprecated=legacy-certs --no-cache-dir --require-hashes --only-binary=:all: \
		--disable-pip-version-check --quiet --progress-bar off \
		-r "$shell_lock" >&2; then
		rm -rf "$dir"
		echo "$prog: pip could not install what $shell_lock states into $dir" >&2
		return 1
	fi
}

# The Python of the environment the tests run under, as a whole path.
shell_environment_python() {
	local dir base

	if [ -n "${VFI_SHELL_ENVIRONMENT:-}" ]; then
		dir="$VFI_SHELL_ENVIRONMENT"
		if ! shell_environment_agrees "$dir"; then
			echo "$prog: the environment handed over at $dir does not hold what $shell_lock states, and none is made in its place" >&2
			return 1
		fi
	else
		dir="$(pwd -P)/$shell_environment"
		if ! shell_environment_agrees "$dir"; then
			base="$(shell_python)" || return 1
			shell_environment_make "$base" "$dir" || return 1
			if ! shell_environment_agrees "$dir"; then
				echo "$prog: the environment made at $dir does not hold what $shell_lock states" >&2
				return 1
			fi
		fi
	fi

	printf '%s\n' "$dir/bin/python"
}

# The engine's module made afresh from this tree and put where the shell loads
# it from, in a worker's run and in CI alike. cargo builds the library, and it
# is copied under the name Python looks for from the name it has on the
# system: a Mac's linker writes .dylib where Linux writes .so.
#
# It is built under the release profile, as a person's own shell loads it. A
# panic in a job comes back as a state only while that profile unwinds, so the
# test that asks for one is what goes red where the profile is set to abort.
#
# Where cargo puts what it builds is read as cargo reads it. A copy of the tree
# carries neither that folder nor the module, so a copy builds its own.
shell_module_make() {
	local built

	case "$(uname -s)" in
	Darwin) built="lib$shell_module_name.dylib" ;;
	*) built="lib$shell_module_name.so" ;;
	esac
	built="${CARGO_TARGET_DIR:-target}/release/$built"

	rm -f "$shell_module"
	if ! cargo build --release -p "$shell_module_crate"; then
		echo "$prog: $shell_module_crate does not build, so the shell has no engine to load" >&2
		return 1
	fi
	if [ ! -f "$built" ]; then
		echo "$prog: cargo built $shell_module_crate and left no library at $built" >&2
		return 1
	fi
	cp "$built" "$shell_module"
}

# Which tests run is read off shell/ rather than listed here, for the reason
# fixtures gives. A test is a file named test_*.py standing in
# $shell_tests_dir, and each is run in a process of its own by Python's own
# runner, since one process holds one Qt application. A file of that name
# anywhere else under shell/ is refused rather than passed over: the runner
# would never look there.
#
# A run counts only where it ends plainly OK. A test skipped, or marked as
# expected to fail, is one that did not hold, on this machine or any other.
#
# No screen is asked of the machine: Qt is told to draw nowhere and to render
# in software, whatever a test names for itself, and Python is kept from the
# caller's own paths.
#
# A test file that names the engine's module is one that loads it. Those run
# after the others, and the module is built when the first of them is reached
# and not before, so a run that goes red in a test that loads none, as most
# proofs of this gate do, builds no engine. The others run with no module
# standing, so a file that loads it and does not name it fails where it is
# imported, on a person's machine as in a fresh checkout.
gate_shell_tests() {
	local sources file python under output last ran files tests plain loading built

	sources="$(shell_files 'test_*.py')"
	if [ -z "$sources" ]; then
		echo "$prog: $shell_root holds no test, so this gate runs nothing" >&2
		return 1
	fi
	for file in $sources; do
		case "$file" in
		"$shell_tests_dir"/*/*) ;;
		"$shell_tests_dir"/*) continue ;;
		esac
		echo "$prog: $file is a test where the runner does not look: the shell's tests stand in $shell_tests_dir" >&2
		return 1
	done

	python="$(shell_environment_python)" || return 1
	under="$("$python" -I -c 'import platform, sys
print("Python", platform.python_version(), "on", sys.platform)')" || return 1

	plain=""
	loading=""
	for file in $sources; do
		if grep -Fq "$shell_module_name" "$file"; then
			loading="$loading $file"
		else
			plain="$plain $file"
		fi
	done

	rm -f "$shell_module"
	built=no
	files=0
	tests=0
	for file in $plain $loading; do
		case " $loading " in
		*" $file "*)
			if [ "$built" = no ]; then
				shell_module_make || return 1
				built=yes
			fi
			;;
		esac
		if ! output="$(
			cd "$shell_root" &&
				env -u PYTHONPATH -u PYTHONHOME QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software \
					"$python" -B -m unittest discover -s "${shell_tests_dir#"$shell_root"/}" -p "${file##*/}" -v 2>&1
		)"; then
			echo "$prog: $file does not pass:" >&2
			printf '%s\n' "$output" | sed 's/^/  /' >&2
			return 1
		fi
		last="$(printf '%s\n' "$output" | awk 'NF { last = $0 } END { print last }')"
		ran="$(printf '%s\n' "$output" | sed -n 's/^Ran \([0-9][0-9]*\) tests* in .*/\1/p' | tail -1)"
		if [ "$last" != OK ] || [ -z "$ran" ] || [ "$ran" -eq 0 ]; then
			echo "$prog: $file did not end plainly OK with a test run, and a test skipped or expected to fail is one that did not hold:" >&2
			printf '%s\n' "$output" | sed 's/^/  /' >&2
			return 1
		fi
		files=$((files + 1))
		tests=$((tests + ran))
	done

	echo "shell_tests: $files test files under $shell_tests_dir, $(printf '%s\n' $loading | awk 'NF { n++ } END { print n + 0 }') of them over the engine's module, $tests tests ran with no screen, under $under"
}

# The cases the syntax half must get right, one apiece, each a file differing in
# one way, and what the checker must say about it. They run in-band with the
# gate, for the reason the contract cases do: a checker that has quietly stopped
# checking must not be able to report a clean scripts/.
script_cases() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	parses                clean
	does-not-parse        caught
	posix-parses          clean
	posix-does-not-parse  caught
	data                  clean
	executable-data       caught
	unknown-shell         caught
	EOF
}

plant_script_case() {
	local file
	mkdir -p "$1"
	file="$1/subject"

	case "$2" in
	parses) printf '#!/usr/bin/env bash\ntrue\n' >"$file" ;;
	does-not-parse) printf '#!/usr/bin/env bash\nif true; then\n' >"$file" ;;
	posix-parses) printf '#!/bin/sh\ntrue\n' >"$file" ;;
	posix-does-not-parse) printf '#!/bin/sh\nif true; then\n' >"$file" ;;
	data) printf 'a line of data, with no shell to run it under\n' >"$file" ;;
	executable-data)
		printf 'a line of data, in a file the kernel would be asked to run\n' >"$file"
		chmod +x "$file"
		;;
	unknown-shell) printf '#!/usr/bin/env perl\nprint "hello";\n' >"$file" ;;
	*)
		echo "$prog: no script case named $2" >&2
		return 1
		;;
	esac
}

check_script_cases() {
	local lab name expectation found verdict failures

	lab="$(mktemp -d "${TMPDIR:-/tmp}/vfi-script-cases.XXXXXX")" || return 1

	failures=""
	while read -r name expectation; do
		if ! plant_script_case "$lab/$name" "$name"; then
			failures="$failures  $name: the case could not be built
"
			continue
		fi
		if ! found="$(check_script "$lab/$name/subject")"; then
			failures="$failures  $name: the checker could not run over it
"
			continue
		fi
		if [ -n "$found" ]; then
			verdict=caught
		else
			verdict=clean
		fi
		if [ "$verdict" != "$expectation" ]; then
			failures="$failures  $name: the checker leaves it $verdict, and the rule says $expectation
"
		fi
	done <<-EOF
	$(script_cases)
	EOF

	rm -rf "$lab"

	if [ -n "$failures" ]; then
		echo "$prog: the script checker does not hold to its own rule:" >&2
		printf '%s' "$failures" >&2
		return 1
	fi
}

# A guard that stops guarding, injected where only the corpus can see it: the
# exclusive value read off a task file is thrown away, so every task reads as
# ordinary and an exclusive one is offered beside a claim it may not stand with.
# Nothing about it is a syntax error and nothing about it touches the workspace —
# a corpus that only caught a script which no longer parses would not be pinning
# behaviour, and a violation the other gates could see would not be proving this
# one.
violate_scripts() {
	local script opened
	script="$1/scripts/tasks.sh"
	opened="$1.opened"

	sed 's/exclusive = tolower(value)/exclusive = "no"/' "$script" >"$opened" || {
		rm -f "$opened"
		return 1
	}
	if cmp -s "$script" "$opened"; then
		rm -f "$opened"
		echo "$prog: tasks.sh has no exclusive value to throw away" >&2
		return 1
	fi
	cat "$opened" >"$script"
	rm -f "$opened"
}

# The queue fixtures. They are planted rather than taken from tasks/, because
# tasks/ drains to nothing as a milestone finishes — a proof that needed two
# real queued tasks would go red on the day the queue emptied, for a reason that
# is nothing to do with this gate.
#
# This is the shape the rule allows: two tasks own the same crate, and one waits
# on the other, so they can never be claimed at the same time and there is
# nothing for them to collide over. The copy carrying this must stay green,
# because a gate that refused every overlap it saw would catch the violation
# below just as well.
accept_queue() {
	mkdir -p "$1/tasks"

	cat >"$1/tasks/M0-90.md" <<'EOF'
---
id: M0-90
title: The task the other one waits for
milestone: M0
owns:
  - crates/fixture
depends_on: []
exclusive: no
acceptance:
  - Nothing. This is a fixture for the queue gate's proof, not work.
---
EOF

	cat >"$1/tasks/M0-91.md" <<'EOF'
---
id: M0-91
title: The task that waits
milestone: M0
owns:
  - crates/fixture/src
depends_on: [M0-90]
exclusive: no
acceptance:
  - Nothing. This is a fixture for the queue gate's proof, not work.
---
EOF
}

# The same two tasks with the order taken out of them, which is the only
# difference. Both are now claimable at once over one crate, and two agents
# would edit the same files on separate branches with nothing between them.
violate_queue() {
	local waiting="$1/tasks/M0-91.md" freed="$1.freed"
	accept_queue "$1" || return 1

	sed 's/^depends_on: \[M0-90\]$/depends_on: []/' "$waiting" >"$freed" || {
		rm -f "$freed"
		return 1
	}
	if cmp -s "$waiting" "$freed"; then
		rm -f "$freed"
		echo "$prog: the queue fixture has no dependency to take out" >&2
		return 1
	fi
	cat "$freed" >"$waiting"
	rm -f "$freed"
}

# Any crate source will do: the violation only has to reach the compiler.
crate_source() {
	local candidate
	for candidate in "$1"/crates/*/src/lib.rs; do
		if [ -e "$candidate" ]; then
			echo "$candidate"
			return 0
		fi
	done
	echo "$prog: no crate source to inject a violation into" >&2
	return 1
}

# The violation each gate exists to catch, injected into a scratch copy of the
# tree. $1 is that copy's root, because what carries a violation differs by
# gate — a crate source for some, a manifest for others.
violate_build() {
	local file
	file="$(crate_source "$1")" || return 1
	printf '\n%s\n' 'fn this_does_not_compile(' >>"$file"
}

# cargo build compiles no #[cfg(test)] item, so the copy still builds and the
# gate under proof is the only one that goes red.
violate_tests() {
	local file
	file="$(crate_source "$1")" || return 1
	cat >>"$file" <<'EOF'

#[cfg(test)]
mod gate_proof {
    #[test]
    fn fails_on_purpose() {
        panic!("injected to prove the tests gate catches a failing test");
    }
}
EOF
}

# The whole of this gate is the comparison, so the violation is an expected
# result that no longer says what the stage produces. Whichever committed
# fixture comes first will do: the gate has to catch a drifted expectation
# wherever in fixtures/ it sits, and singling one out by name would leave the
# proof passing while the rest of the sweep had quietly stopped running.
#
# The perturbed copy still builds and still passes the test gate, because the
# harness is the one target `cargo test` does not select. That is what lets this
# violation go red under its own name and no other.
violate_fixtures() {
	local expected
	for expected in "$1"/fixtures/*/*/expected; do
		if [ -f "$expected" ]; then
			printf 'a line the stage does not produce\n' >>"$expected"
			return 0
		fi
	done
	echo "$prog: no committed fixture to perturb the expected result of" >&2
	return 1
}

# The gate's second violation, in a copy of its own: a claim made false with
# expected untouched (docs/adr/the-harness-checks-the-claims.md). The copy
# builds, passes the test gate and still produces every expected byte for byte,
# so the claims check is the only thing left that can object. The first
# committed claims will do, for the reason violate_fixtures gives; characters
# appended to its first claimed line put that line in no line of expected.
#
# Going red under fixtures is not enough on its own, because the byte comparison
# answers to the same name. So the proof also asks that the output name this
# file at this line, which only the claims check prints.
violate_fixtures_claims() {
	local claims number rewritten
	for claims in "$1"/fixtures/*/*/claims; do
		[ -f "$claims" ] || continue
		number="$(awk '/^\| / { print NR; exit }' "$claims")"
		if [ -z "$number" ]; then
			echo "$prog: ${claims#"$1"/} holds no claimed line to make false" >&2
			return 1
		fi
		rewritten="$1.claims"
		awk -v n="$number" 'NR == n { $0 = $0 " and a claim expected does not hold" } { print }' \
			"$claims" >"$rewritten"
		cat "$rewritten" >"$claims"
		rm -f "$rewritten"
		must_name="${claims#"$1"/}:$number:"
		return 0
	done
	echo "$prog: no committed claims to make a claim false in" >&2
	return 1
}

# The last stage reaching back to an earlier one. The forward edge this reverses
# is absent from the tree, so the two do not form a cycle, the copy still builds
# and tests clean, and the deps gate is the only thing left that can object —
# which is the case this gate exists for.
violate_deps() {
	cat >>"$1/crates/store/Cargo.toml" <<'EOF'

[dependencies.vfi-analyze]
path = "../analyze"
EOF
}

# A local package carrying a denied name, not the real one from the registry: a
# run's sandbox cannot write cargo's registry cache, so a proof that had to
# download would fail for a reason of its own and read as the gate catching
# nothing. The gate matches the names in the resolved tree, and this resolves to
# the same name the real package would.
#
# It sits beside the copy rather than inside it because a path dependency inside
# the workspace directory becomes a workspace member, and then the deps gate,
# which runs first, objects to the edge and the proof goes red in the wrong
# place.
violate_purity() {
	local denied="$1-denied"
	mkdir -p "$denied/src"
	cat >"$denied/Cargo.toml" <<'EOF'
[package]
name = "rand"
version = "0.0.0"
edition = "2024"
publish = false
EOF
	: >"$denied/src/lib.rs"
	cat >>"$1/crates/analyze/Cargo.toml" <<EOF

[dependencies.rand]
path = "$denied"
EOF
}

# One line appended to $2, a path under the copy $1, and what the failure must
# then name: that file, the line the plant landed on, and $3, the name and which
# of the five it reaches. A file that is not there yet is made, which is how the
# proofs below reach a build script and a test the crate does not yet have.
plant_ambient() {
	local file="$1/$2"
	mkdir -p "$(dirname "$file")"
	printf '\n%s\n' "$4" >>"$file"
	must_name="$2:$(awk 'END { print NR }' "$file"): $3"
}

# Each of the five has a proof of its own, and they are spread over the library,
# a build script and a test, because the gate claims to read all three. The
# failure is pinned to the planted line and to which of the five it named, so
# a plant that went red for some other line, or under some other of the five,
# does not count.
violate_ambient_filesystem() {
	plant_ambient "$1" "$ambient_crate/src/lib.rs" "std::fs (filesystem)" \
		'pub fn planted() -> std::io::Result<String> { std::fs::read_to_string("planted") }'
}

violate_ambient_environment() {
	plant_ambient "$1" "$ambient_crate/build.rs" "std::env (environment)" \
		'fn main() { let _ = std::env::var("PLANTED"); }'
}

violate_ambient_clock() {
	plant_ambient "$1" "$ambient_crate/tests/planted.rs" "std::time (clock)" \
		'#[test] fn planted() { let _ = std::time::Instant::now(); }'
}

# The clock is read through two names that never stand bare, so each has a plant
# of its own: a line that writes neither std::time nor the other.
violate_ambient_clock_grouped() {
	plant_ambient "$1" "$ambient_crate/tests/planted.rs" "time::Instant (clock)" \
		'#[test] fn planted() { use std::{time::Instant as Planted}; let _: Option<Planted> = None; }'
}

violate_ambient_clock_glob() {
	plant_ambient "$1" "$ambient_crate/src/lib.rs" "Instant:: (clock)" \
		'pub fn planted() -> bool { use std::{time::*}; Instant::now() <= Instant::now() }'
}

violate_ambient_process() {
	plant_ambient "$1" "$ambient_crate/src/lib.rs" "std::process (process)" \
		'pub fn planted() -> u32 { std::process::id() }'
}

violate_ambient_hasher() {
	plant_ambient "$1" "$ambient_crate/src/lib.rs" "HashMap (randomized-hasher)" \
		'pub fn planted() -> std::collections::HashMap<u8, u8> { std::collections::HashMap::new() }'
}

# What sits beside the five and reaches none of them: each of the decisions
# ambient_names writes down as out, and a word that holds one of its names
# inside a longer one. A gate that refused these would catch every plant above
# just as well while refusing analysis the anchor allows. Period is the shape
# canonical-concepts publishes, declared and matched as analyze must to read a
# balance's date, and its Instant is a variant, not the clock.
accept_ambient() {
	cat >>"$1/$ambient_crate/src/lib.rs" <<'EOF'

/// Planted by the ambient proof. The process of discounting takes time, and
/// Instantaneous is not a clock, so nothing here reaches outside the crate.
pub mod planted {
    use core::time::Duration;
    use std::collections::{BTreeMap, BTreeSet};
    use std::hash::{BuildHasherDefault, DefaultHasher};

    pub mod prefs {
        pub const WHERE: &str = file!();
    }

    pub type Fixed = BuildHasherDefault<DefaultHasher>;

    pub fn ordered(span: Duration) -> (BTreeMap<u32, Duration>, BTreeSet<&'static str>) {
        let at = (line!(), column!());
        (BTreeMap::from([(at.0, span)]), BTreeSet::from([prefs::WHERE, module_path!()]))
    }

    pub enum Period {
        Instant { at: Box<str> },
        Duration { start: Box<str>, end: Box<str> },
    }

    pub fn dated(period: &Period) -> &str {
        match period {
            Period::Instant { at } => at,
            Period::Duration { end, .. } => end,
        }
    }

    pub fn is_balance(period: &Period) -> bool {
        matches!(period, Period::Instant { .. })
    }
}
EOF
}

# One line appended to $2, a derivation file under the copy $1, and what the
# failure must then name: that file, the line the plant landed on, and $3.
plant_literal() {
	local file="$1/$2"
	printf '\n%s\n' "$4" >>"$file"
	must_name="$2:$(awk 'END { print NR }' "$file"): $3"
}

# A literal in each of the three places, the allowlist in each spelling it
# admits, and one of each form decided out. The version is 2 and not 1, so it is
# the place that lets it through and not the allowlist. method.rs is written
# whole, since it may hold nothing but the one line; settings/ gains a file
# beside whatever defines the constructor already.
accept_literals() {
	local crate="$1/$literals_crate"

	mkdir -p "$crate/src/constants" "$crate/src/settings" "$crate/tests"
	printf '%s\n' 'pub const PLANTED: f64 = 0.15;' >"$crate/src/constants/planted.rs"
	printf '%s\n' 'pub const METHOD_VERSION: u32 = 2;' >"$crate/src/method.rs"
	cat >"$crate/src/settings/planted.rs" <<'EOF'
pub struct Planted {
    pub rate: f64,
}

impl Planted {
    pub fn preset() -> Self {
        Planted { rate: 0.15 }
    }
}
EOF
	cat >"$crate/tests/planted.rs" <<'EOF'
#[test]
fn planted() {
    let settings = vfi_analyze::Settings::preset();
    assert_eq!(settings.rate(), 0.15);
}
EOF
	cat >>"$crate/src/lib.rs" <<'EOF'

/// Planted by the literals proof, from Piotroski (2000), p. 7: a citation's
/// year and page are prose.
pub mod planted {
    /* A block comment holding 0.15, /* nested around 2 */ and closed. */
    pub fn first(pair: ((f64, f64), f64), terms: &[f64]) -> f64 {
        let label = "0.15 of \"2\"";
        let raw = r#"a raw "3" string"#;
        let bytes = b"4";
        let digit = '5';
        let quote = '\'';
        let lifetime: &'static str = "6";
        let cagr_5y: f64 = pair.0.1 + pair.1;
        let count = 1u32 + 1_usize as u32 + 0 + 1;
        let whole = 0.0_f64 + 1.0 + 0.0f32 as f64 - 1.0 - -1.0;
        let tail = terms[0] + terms[1..][0];
        let _ = (label, raw, bytes, digit, quote, lifetime, count);
        cagr_5y + whole + tail
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn first() {
            assert_eq!(super::first(((0.0, 0.15), 2.5), &[3.0, 4.0]), 9.65);
        }
    }
}
EOF
}

violate_literals() {
	plant_literal "$1" "$literals_crate/src/lib.rs" "0.15" \
		'pub fn planted() -> f64 { 0.15 }'
}

violate_literals_preset() {
	plant_literal "$1" "$literals_crate/src/lib.rs" "preset" \
		'pub fn planted() -> settings::Settings { settings::Settings::preset() }'
}

# Whatever settings/ holds is replaced, so the constructor is gone whether or
# not the tree defined one.
violate_literals_preset_gone() {
	local settings="$1/$literals_crate/src/settings"
	rm -rf "$settings"
	mkdir -p "$settings"
	printf '%s\n' 'pub struct Settings;' >"$settings/mod.rs"
	must_name="$literals_crate/src/settings/: no file under it defines fn $literals_preset"
}

violate_literals_unreadable() {
	plant_literal "$1" "$literals_crate/src/lib.rs" \
		"cannot be read: a block comment that never closes" \
		'/* Planted by the literals proof, and never closed.'
}

# One call site that opens a connection of its own, appended to $1. Where it
# lands is the whole difference between the two proofs below: the same lines are
# what the chokepoint is for and what it exists to keep out, and a gate that
# could not tell those apart by place would be reading something else.
plant_connection() {
	cat >>"$1" <<'EOF'

/// Planted by the egress proof: a call site that opens a connection itself.
pub fn straight_out(host: &str) -> std::io::Result<std::net::TcpStream> {
    std::net::TcpStream::connect(host)
}
EOF
}

# Whichever source in the chokepoint comes first, for the reason crate_source
# gives: naming one would leave this proof passing over a file that had been
# renamed out from under it.
chokepoint_source() {
	local candidate
	for candidate in "$1/$chokepoint"/*.rs; do
		if [ -e "$candidate" ]; then
			echo "$candidate"
			return 0
		fi
	done
	echo "$prog: no source in $chokepoint to allow a connection inside" >&2
	return 1
}

# The connection where the rule allows it. Reaching a source is what the
# chokepoint is for, and a gate that refused this would be refusing the thing it
# protects — and would catch the violation below just as well.
accept_egress() {
	local file
	file="$(chokepoint_source "$1")" || return 1
	plant_connection "$file"
}

# The same connection opened somewhere else: a call site that skips the list
# entirely, in a crate that has never heard of it. It compiles, so the build
# gate has nothing to say about it, and it changes no output, so nothing that
# compares results does either — which is what leaves it to this gate and no
# other. Whichever crate source comes first, for the reason above.
violate_egress() {
	local file
	file="$(crate_source "$1")" || return 1
	plant_connection "$file"
}

# What sits beside a key and is no way to one: each read main holds that the
# record's table names, each name secrets_names writes down as not read, the
# spent journal's shape in spent/ with nothing there naming the key's type, and
# words that hold a read name inside a longer one. A gate that refused these
# would catch every plant below just as well while refusing main's own reads,
# or the journal an accepted record requires.
accept_secrets() {
	cat >>"$1/crates/fetch/tests/planted.rs" <<'EOF'

//! Planted by the secrets proof: what a process is handed, where it stands,
//! and the two places Cargo names for itself.
#[test]
fn planted() {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let scratch = std::env::temp_dir().join(env!("CARGO_TARGET_TMPDIR"));
    let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(given.len() < usize::MAX && scratch.is_absolute() && manifest.is_absolute());
}
EOF
	cat >>"$1/crates/normalize/src/lib.rs" <<'EOF'

/// Planted by the secrets proof: a library reading a file it is handed.
pub fn planted(path: &std::path::Path) -> std::io::Result<Vec<u8>> {
    std::fs::read(path)
}
EOF
	mkdir -p "$1/$spent_place"
	cat >>"$1/$spent_place/mod.rs" <<'EOF'
//! Planted by the secrets proof: the shape the spent journal and its tests
//! take, appending to the file it is handed.
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

pub fn append(at: &Path, entry: &str) -> std::io::Result<()> {
    OpenOptions::new().create(true).append(true).open(at)?.write_all(entry.as_bytes())
}

#[cfg(test)]
mod tests {
    #[test]
    fn appends() {
        let at = std::env::temp_dir().join(format!("vfi-spent-{}", std::process::id()));
        super::append(&at, "planted\n").unwrap();
        std::fs::remove_file(&at).unwrap();
    }
}
EOF
	cat >>"$1/crates/jobs/src/lib.rs" <<'EOF'

/// Planted by the secrets proof: the process's own id, and how it exits.
pub fn planted() -> (u32, std::process::ExitCode) {
    (std::process::id(), std::process::ExitCode::SUCCESS)
}
EOF
	cat >>"$1/crates/store/src/lib.rs" <<'EOF'

/// Planted by the secrets proof: a module that shares a package's name.
pub mod config {
    pub const PLANTED: &str = "planted";
}

pub fn planted() -> &'static str {
    config::PLANTED
}
EOF
	cat >>"$1/crates/contracts/src/lib.rs" <<'EOF'

/// Planted by the secrets proof: read names inside longer ones, none a read.
pub mod planted {
    pub mod env {
        pub fn variables() -> usize { 0 }
        pub fn var_count() -> usize { 0 }
        pub fn home_directory() -> usize { 0 }
    }
    pub mod process {
        pub struct Commands;
    }
    pub struct Command;
    impl Command {
        pub fn newly() -> Self { Command }
    }

    pub fn counted() -> (usize, process::Commands, Command) {
        (env::variables() + env::var_count() + env::home_directory(), process::Commands, Command::newly())
    }
}
EOF
	cat >>"$1/crates/boundary/src/lib.rs" <<'EOF'

/// Planted by the secrets proof: in the crate that links Python, the read
/// names inside longer ones, and the words import, run and eval in a comment.
pub mod planted {
    pub mod effi {
        pub fn count() -> usize { 0 }
    }
    pub fn reimport() -> usize { effi::count() }
    pub fn rerun() -> usize { reimport() }
    pub fn evaluate() -> usize { rerun() }
}
EOF
	cat >>"$1/crates/valuation/src/lib.rs" <<'EOF'

/// Planted by the secrets proof: a crate that links no Python names its own
/// functions as it likes.
pub mod planted {
    pub fn run() -> usize { 0 }
    pub fn compile() -> usize { run() }
    pub fn eval() -> usize { compile() }
}
EOF
}

# A local package carrying a denied name, listed under $3 in the manifest of the
# read crate at $2, planted as violate_purity plants rand and for the same
# reasons. What the failure must then name is the crate, the package and its
# group, $5.
plant_secrets_package() {
	local denied="$1-$4"
	mkdir -p "$denied/src"
	cat >"$denied/Cargo.toml" <<EOF
[package]
name = "$4"
version = "0.0.0"
edition = "2024"
publish = false
EOF
	: >"$denied/src/lib.rs"
	cat >>"$1/$2/Cargo.toml" <<EOF

[$3.$4]
path = "$denied"
EOF
	must_name="$(awk -F'"' '/^name = / { print $2; exit }' "$1/$2/Cargo.toml") lists $4 ($5)"
}

# One plant per way docs/adr/no-key-read-by-the-engine.md claims to catch, each
# in a copy of its own and pinned to the planted file, line and name, or to the
# crate and package. They are spread over crates, and over a library file, a
# build script and a test, because the gate claims to read all of them.
violate_secrets_getter() {
	plant_ambient "$1" "crates/fetch/src/lib.rs" "env::var (environment)" \
		'pub fn planted() -> Option<String> { std::env::var("PLANTED").ok() }'
}

violate_secrets_grouped() {
	plant_ambient "$1" "crates/normalize/src/lib.rs" "env::{ (environment)" \
		'pub fn planted() -> bool { use std::env::{var as planted}; planted("PLANTED").is_ok() }'
}

violate_secrets_option_env() {
	plant_ambient "$1" "crates/store/build.rs" "option_env! (environment)" \
		'fn main() { let _ = option_env!("PLANTED"); }'
}

# Beside one of Cargo's two, which is taken out and leaves the other standing.
violate_secrets_env() {
	plant_ambient "$1" "crates/fetch/tests/planted.rs" "env! (environment)" \
		'#[test] fn planted() { let _ = (env!("CARGO_MANIFEST_DIR"), env!("PLANTED")); }'
}

violate_secrets_environment_package() {
	plant_secrets_package "$1" "crates/normalize" dependencies dotenvy environment
}

violate_secrets_price() {
	plant_ambient "$1" "$price_place/mod.rs" "std::fs (filesystem)" \
		'pub fn planted() -> std::io::Result<String> { std::fs::read_to_string("planted") }'
}

violate_secrets_chokepoint() {
	local file
	file="$(chokepoint_source "$1")" || return 1
	plant_ambient "$1" "${file#"$1"/}" "std::fs (filesystem)" \
		'pub fn planted() -> std::io::Result<String> { std::fs::read_to_string("planted") }'
}

violate_secrets_named() {
	plant_ambient "$1" "crates/store/src/lib.rs" "std::fs (filesystem)" \
		'pub struct ApiKey(String); pub fn planted() -> std::io::Result<ApiKey> { std::fs::read_to_string("planted").map(ApiKey) }'
}

# The carve-out ends where the type is written.
violate_secrets_spent() {
	plant_ambient "$1" "$spent_place/mod.rs" "std::fs (filesystem)" \
		'pub struct ApiKey(String); pub fn planted() -> std::io::Result<ApiKey> { std::fs::read_to_string("planted").map(ApiKey) }'
}

violate_secrets_include() {
	plant_ambient "$1" "crates/jobs/tests/planted.rs" "include_str! (filesystem)" \
		'#[test] fn planted() { let _ = include_str!("planted"); }'
}

violate_secrets_home() {
	plant_ambient "$1" "crates/contracts/src/lib.rs" "env::home_dir (filesystem)" \
		'#[allow(deprecated)] pub fn planted() -> Option<std::path::PathBuf> { std::env::home_dir() }'
}

violate_secrets_keychain_package() {
	plant_secrets_package "$1" "crates/jobs" dev-dependencies keyring keychain
}

violate_secrets_command() {
	plant_ambient "$1" "crates/fetch/src/bin/record.rs" "process::Command (keychain)" \
		'use std::process::Command;'
}

violate_secrets_command_grouped() {
	plant_ambient "$1" "crates/jobs/src/lib.rs" "Command::new (keychain)" \
		'pub fn planted() -> bool { use std::{process::{Command}}; Command::new("security").status().is_ok() }'
}

# The three ways the crate that links Python could ask it for the environment:
# a module of Python's brought in by name, Python run from source, and Python's
# C interface called past PyO3. Each is in a file of the crate the shell loads.
violate_secrets_python_module() {
	plant_ambient "$1" "crates/boundary/src/lib.rs" "import( (python-module)" \
		"pub fn planted(py: pyo3::Python<'_>) -> bool { py.import(\"os\").is_ok() }"
}

violate_secrets_python_source() {
	plant_ambient "$1" "crates/boundary/src/stand_in.rs" "eval( (python-source)" \
		"pub fn planted(py: pyo3::Python<'_>) -> bool { py.eval(c\"__import__('os')\", None, None).is_ok() }"
}

violate_secrets_python_c_interface() {
	plant_ambient "$1" "crates/boundary/src/job.rs" "pyo3::ffi (python-c-interface)" \
		'pub fn planted() -> usize { pyo3::ffi::PyImport_ImportModule as usize }'
}

# The fixture contracts the contracts proof runs over. They live here, with the
# proofs, and not in contracts/: nothing in this file is a contract between
# stages, and a fixture sitting in contracts/ would be read as one.
#
# This is the shape the rule allows — one contract that has been through a bump.
# v2 deletes a field v1 had, which is as breaking as a change gets, and it is
# fine: it is published as its own version, and v1 still says what it always
# said. The copy carrying this must stay green, because a gate that refused
# every contract it saw would catch the violation below just as well.
accept_contracts() {
	local dir version digest

	dir="$1/contracts/fixture"
	mkdir -p "$dir"

	cat >"$dir/v1.toml" <<'EOF'
boundary = "fixture"

[[field]]
name = "cik"
type = "u32"

[[field]]
name = "fiscal_period"
type = "string"
EOF

	cat >"$dir/v2.toml" <<'EOF'
boundary = "fixture"

[[field]]
name = "cik"
type = "u32"

[[field]]
name = "fiscal_year"
type = "u16"

[[field]]
name = "fiscal_quarter"
type = "u8?"
EOF

	: >"$dir/versions"
	for version in v1 v2; do
		digest="$(contract_digest "$dir/$version.toml")" || return 1
		printf '%s %s\n' "$version" "$digest" >>"$dir/versions"
	done
}

# The same change, made where the rule forbids it: v2's surface written over v1,
# which is the one the stage on the other side already compiled against, with no
# version published to carry it. Nothing else differs from the fixture the gate
# has just accepted, so the digest that no longer matches is the whole of what
# the gate has to go on.
violate_contracts() {
	accept_contracts "$1" || return 1
	cat "$1/contracts/fixture/v2.toml" >"$1/contracts/fixture/v1.toml"
}

# The proof above runs the gate end to end over the case anchor 3 is about, and
# proves it both ways round. The rest of the rule is these: one case apiece, each
# the same fixture differing in one way, and what the checker must say about it.
contract_cases() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	first-version         clean
	bumped                clean
	edited-in-place       caught
	surface-deleted       caught
	unpublished-file      caught
	record-missing        caught
	record-empty          caught
	record-starts-late    caught
	record-skips          caught
	record-not-sha256     caught
	record-not-a-version  caught
	record-line-has-more  caught
	two-surfaces          caught
	EOF
}

plant_case() {
	local dir digest

	accept_contracts "$1" || return 1
	dir="$1/contracts/fixture"

	case "$2" in
	bumped) ;;
	first-version)
		rm "$dir/v2.toml"
		digest="$(contract_digest "$dir/v1.toml")" || return 1
		printf 'v1 %s\n' "$digest" >"$dir/versions"
		;;
	edited-in-place) cat "$dir/v2.toml" >"$dir/v1.toml" ;;
	surface-deleted) rm "$dir/v1.toml" ;;
	unpublished-file) cp "$dir/v2.toml" "$dir/v3.toml" ;;
	record-missing) rm "$dir/versions" ;;
	record-empty) : >"$dir/versions" ;;
	record-starts-late)
		digest="$(contract_digest "$dir/v2.toml")" || return 1
		printf 'v2 %s\n' "$digest" >"$dir/versions"
		;;
	record-skips)
		digest="$(contract_digest "$dir/v2.toml")" || return 1
		cp "$dir/v2.toml" "$dir/v4.toml"
		printf 'v4 %s\n' "$digest" >>"$dir/versions"
		;;
	record-not-sha256) printf 'v1 not-a-digest\n' >"$dir/versions" ;;
	record-not-a-version) printf 'one 0\n' >"$dir/versions" ;;
	record-line-has-more)
		digest="$(contract_digest "$dir/v1.toml")" || return 1
		printf 'v1 %s and-more\n' "$digest" >"$dir/versions"
		;;
	two-surfaces) cp "$dir/v1.toml" "$dir/v1.json" ;;
	*)
		echo "$prog: no contract case named $2" >&2
		return 1
		;;
	esac
}

# These run in-band with the gate, for the reason the gate set is asserted
# in-band: a branch nobody has watched refuse anything reads exactly like one
# that returns nothing, and a checker that has stopped checking must not be able
# to report a clean contracts/.
check_contract_cases() {
	local lab name expectation found verdict failures

	lab="$(mktemp -d "${TMPDIR:-/tmp}/vfi-contract-cases.XXXXXX")" || return 1

	failures=""
	while read -r name expectation; do
		if ! plant_case "$lab/$name" "$name"; then
			failures="$failures  $name: the case could not be built
"
			continue
		fi
		if ! found="$(cd "$lab/$name" && check_contract fixture)"; then
			failures="$failures  $name: the checker could not run over it
"
			continue
		fi
		if [ -n "$found" ]; then
			verdict=caught
		else
			verdict=clean
		fi
		if [ "$verdict" != "$expectation" ]; then
			failures="$failures  $name: the checker leaves it $verdict, and the rule says $expectation
"
		fi
	done <<-EOF
	$(contract_cases)
	EOF

	rm -rf "$lab"

	if [ -n "$failures" ]; then
		echo "$prog: the contract checker does not hold to its own rule:" >&2
		printf '%s' "$failures" >&2
		return 1
	fi
}

# The registry the case proofs run over, and the vocabulary it is read against.
# Both are planted rather than taken from the tree, for the reason the queue
# fixtures give: a proof that read the real mapping would change every time a tag
# was added to it, and a proof that changes is not pinning anything.
#
# This is the shape the rule allows — three concepts, two kinds, every form the
# general half has, both readings, an entry answering the filing it was reported
# in on the one concept the fixture vocabulary measures as a balance, one concept
# accounted for by declaring itself out of reach, and one filer carrying every
# override there is: a rule included, a rule excluded, and two assertions for one
# concept whose periods do not overlap. Beside them it lists two answering forms,
# each with its source. The copy carrying it must stay green, because a gate that
# refused every registry it saw would catch each violation below just as well.
#
# The digest in the record is not read here. Which version is published is this
# gate's business; whether its bytes still match is the contracts gate.
registry_fixture() {
	local root dir

	root="$1"
	dir="$root/contracts/canonical-concepts"
	mkdir -p "$dir" || return 1
	printf 'v1 %s\n' "0000000000000000000000000000000000000000000000000000000000000000" \
		>"$dir/versions"

	cat >"$dir/v1.toml" <<'EOF'
name = "canonical-concepts"

[[kind]]
name = "alpha"

[[kind]]
name = "beta"

[[concept]]
name = "first"
measure = "flow"
applies_to = ["alpha", "beta"]

[concept.reading]
alpha = "a per-kind reading, here so this fixture has a sub-table to pass over"

[[concept]]
name = "second"
measure = "balance"
applies_to = ["alpha"]

[[concept]]
name = "third"
measure = "flow"
applies_to = ["alpha"]
EOF

	dir="$root/registry/concepts"
	mkdir -p "$dir" || return 1

	cat >"$dir/first.toml" <<'EOF'
[[entry]]
form = "tag"
kinds = ["alpha"]
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "FirstElement" },
]

[[entry]]
form = "sum"
reading = "stand_in"
operands = [
  { taxonomy = "us-gaap", tag = "FirstPart" },
  { taxonomy = "dei", tag = "SecondPart" },
]
EOF

	cat >"$dir/second.toml" <<'EOF'
[[entry]]
form = "tag"
reading = "exact"
answers = "filing_reported_in"
operands = [
  { taxonomy = "us-gaap", tag = "SecondElement" },
]

[[entry]]
form = "difference"
reading = "stand_in"
operands = [
  { concept = "first" },
  { taxonomy = "us-gaap", tag = "SecondCost" },
]
EOF

	cat >"$dir/third.toml" <<'EOF'
[unreachable]
reason = "nothing the meaning of this fixture concept admits is attested for it"
EOF

	dir="$root/registry/filers"
	mkdir -p "$dir" || return 1

	cat >"$dir/0000000042.toml" <<'EOF'
cik = "0000000042"
kind = "alpha"

[[include]]
concept = "first"
form = "tag"
kinds = ["beta"]
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "FirstElementAsThisFilerTagsIt" },
]

[[exclude]]
id = "second|*|tag|element:us-gaap:SecondElement"

[[assert]]
concept = "second"
period = { instant = "2024-12-31" }
value = "0"
source = { accession = "0000000042-25-000001", line = "118" }

[[assert]]
concept = "second"
period = { start = "2023-01-01", end = "2023-12-31" }
value = "12500000"
source = { accession = "0000000042-24-000001", line = "96" }
EOF

	cat >"$root/registry/filings.toml" <<'EOF'
# The answering forms of this fixture.

[[entry]]
form = "FORM X"
source = "invented for this fixture"

[[entry]]
form = "FORM Y"
source = "invented for this fixture"
EOF
}

# One case apiece for every refusal, each the fixture above differing in one way,
# and what the checker must say about it. A refusal with no case here is a
# refusal nobody has watched happen, which is the same as not having it.
registry_cases() {
	sed 's/#.*//' <<-'EOF' | awk 'NF'
	mapped                      clean
	does-not-parse              caught
	operand-without-comma       caught
	field-with-no-table         caught
	undeclared-field            caught
	unknown-form                caught
	assertion-in-general        caught
	tag-of-two-elements         caught
	sum-of-one-element          caught
	difference-of-two-elements  caught
	entry-without-form          caught
	entry-without-operands      caught
	unpublished-concept-named   caught
	unpublished-concept-file    caught
	unpublished-kind            caught
	scoped-to-no-kind           caught
	entry-without-a-reading     caught
	reading-outside-its-set     caught
	answers-outside-its-set     caught
	answers-on-a-flow           caught
	kept-beside-on-an-exact     caught
	kept-beside-twice           caught
	kept-beside-not-a-bare-true caught
	one-id-for-two-rules        caught
	concept-edges-cycle         caught
	accounted-neither-way       caught
	accounted-both-ways         caught
	unreachable-without-reason  caught
	not-a-concept-file          caught

	# The per-filer half.
	filer-does-not-parse                caught
	filer-undeclared-field              caught
	filer-file-not-named-for-a-cik      caught
	not-a-filer-file                    caught
	filer-file-holding-nothing          caught
	filer-without-a-cik                 caught
	filer-cik-that-is-not-its-name      caught
	filer-of-an-unpublished-kind        caught
	include-without-a-concept           caught
	include-of-an-unpublished-concept   caught
	include-of-an-unpublished-kind      caught
	include-of-the-assert-form          caught
	include-without-a-reading           caught
	exclude-naming-no-rule              caught
	exclude-of-an-id-that-is-not-one    caught
	exclude-of-an-unpublished-concept   caught
	exclude-of-an-unpublished-kind      caught
	rule-included-and-excluded          caught
	assertions-whose-periods-overlap    caught
	assertion-without-a-period          caught
	assertion-over-every-period         caught
	assertion-over-what-is-not-a-date   caught
	assertion-without-a-value           caught
	assertion-without-a-source          caught
	assertion-citing-no-accession       caught
	assertion-of-an-unpublished-concept caught
	include-closing-a-cycle             caught
	include-reversing-an-excluded-edge  clean

	# The list of answering forms.
	filings-not-there                   caught
	filings-holding-nothing             caught
	filings-listing-no-form             caught
	filings-does-not-parse              caught
	filings-of-another-table            caught
	filings-field-with-no-table         caught
	filings-undeclared-field            caught
	filings-two-forms-in-one-entry      caught
	filings-entry-without-a-form        caught
	filings-form-twice                  caught
	filings-form-that-is-an-amendment   caught
	filings-form-without-a-source       caught
	filings-form-with-an-empty-source   caught
	EOF
}

plant_registry_case() {
	local dir filers held listed

	registry_fixture "$1" || return 1
	dir="$1/registry/concepts"
	filers="$1/registry/filers"
	held="$filers/0000000042.toml"
	listed="$1/registry/filings.toml"

	case "$2" in
	mapped) ;;
	does-not-parse) printf 'a line that is not a field\n' >>"$dir/first.toml" ;;
	operand-without-comma)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "tag"
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "SecondPart" }
]
EOF
		;;
	field-with-no-table) printf 'form = "tag"\n' >"$dir/first.toml" ;;
	undeclared-field) printf 'prefer = "yes"\n' >>"$dir/second.toml" ;;
	unknown-form)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "ratio"
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "SecondElement" },
]
EOF
		;;
	assertion-in-general)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "assert"
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "SecondElement" },
]
EOF
		;;
	tag-of-two-elements)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "tag"
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "SecondPart" },
  { taxonomy = "us-gaap", tag = "SecondOtherPart" },
]
EOF
		;;
	sum-of-one-element)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "sum"
reading = "stand_in"
operands = [
  { taxonomy = "us-gaap", tag = "SecondPart" },
]
EOF
		;;
	difference-of-two-elements)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "difference"
reading = "stand_in"
operands = [
  { taxonomy = "us-gaap", tag = "SecondElement" },
  { taxonomy = "us-gaap", tag = "SecondCost" },
]
EOF
		;;
	entry-without-form)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "SecondPart" },
]
EOF
		;;
	entry-without-operands)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "tag"
reading = "exact"
EOF
		;;
	unpublished-concept-named)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "difference"
reading = "stand_in"
operands = [
  { concept = "fourth" },
  { taxonomy = "us-gaap", tag = "SecondCost" },
]
EOF
		;;
	unpublished-concept-file) cp "$dir/second.toml" "$dir/fourth.toml" ;;
	unpublished-kind)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "tag"
kinds = ["gamma"]
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "SecondPart" },
]
EOF
		;;
	scoped-to-no-kind)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "tag"
kinds = []
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "SecondPart" },
]
EOF
		;;
	entry-without-a-reading)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "tag"
operands = [
  { taxonomy = "us-gaap", tag = "SecondPart" },
]
EOF
		;;
	reading-outside-its-set)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "tag"
reading = "preferred"
operands = [
  { taxonomy = "us-gaap", tag = "SecondPart" },
]
EOF
		;;
	answers-outside-its-set)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "tag"
reading = "exact"
answers = "whichever_filing_carries_it"
operands = [
  { taxonomy = "us-gaap", tag = "SecondPart" },
]
EOF
		;;
	# first is measured over a period, so nothing under it answers the period of
	# the filing it was reported in.
	answers-on-a-flow)
		cat >>"$dir/first.toml" <<'EOF'

[[entry]]
form = "tag"
reading = "exact"
answers = "filing_reported_in"
operands = [
  { taxonomy = "us-gaap", tag = "FirstOtherElement" },
]
EOF
		;;
	kept-beside-on-an-exact)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "tag"
reading = "exact"
kept_beside = true
operands = [
  { taxonomy = "us-gaap", tag = "SecondPart" },
]
EOF
		;;
	# The last entry of second is a stand-in, where the mark is allowed.
	kept-beside-twice) printf 'kept_beside = true\nkept_beside = true\n' >>"$dir/second.toml" ;;
	kept-beside-not-a-bare-true) printf 'kept_beside = "true"\n' >>"$dir/second.toml" ;;
	one-id-for-two-rules)
		cat >>"$dir/second.toml" <<'EOF'

[[entry]]
form = "tag"
reading = "stand_in"
operands = [
  { taxonomy = "us-gaap", tag = "SecondElement" },
]
EOF
		;;
	concept-edges-cycle)
		cat >>"$dir/first.toml" <<'EOF'

[[entry]]
form = "difference"
reading = "stand_in"
operands = [
  { concept = "second" },
  { taxonomy = "us-gaap", tag = "FirstCost" },
]
EOF
		;;
	accounted-neither-way) rm "$dir/third.toml" ;;
	accounted-both-ways)
		cat >>"$dir/third.toml" <<'EOF'

[[entry]]
form = "tag"
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "ThirdElement" },
]
EOF
		;;
	unreachable-without-reason) printf '[unreachable]\n' >"$dir/third.toml" ;;
	not-a-concept-file) printf 'a file in the concept directory that is not one\n' >"$dir/notes.md" ;;
	filer-does-not-parse) printf 'a line that is not a field\n' >>"$held" ;;
	filer-undeclared-field) printf 'cik = "0000000043"\nticker = "ACME"\n' >"$filers/0000000043.toml" ;;
	filer-file-not-named-for-a-cik) printf 'cik = "0000000042"\n' >"$filers/apple.toml" ;;
	not-a-filer-file) printf 'a file in the filer directory that is not one\n' >"$filers/notes.md" ;;
	filer-file-holding-nothing) printf '' >"$filers/0000000043.toml" ;;
	filer-without-a-cik) printf 'kind = "alpha"\n' >"$filers/0000000043.toml" ;;
	filer-cik-that-is-not-its-name) cp "$held" "$filers/0000000043.toml" ;;
	filer-of-an-unpublished-kind) printf 'cik = "0000000043"\nkind = "gamma"\n' >"$filers/0000000043.toml" ;;
	include-without-a-concept)
		cat >>"$held" <<'EOF'

[[include]]
form = "tag"
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "FirstOtherElement" },
]
EOF
		;;
	include-of-an-unpublished-concept)
		cat >>"$held" <<'EOF'

[[include]]
concept = "fourth"
form = "tag"
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "FourthElement" },
]
EOF
		;;
	include-of-an-unpublished-kind)
		cat >>"$held" <<'EOF'

[[include]]
concept = "first"
form = "tag"
kinds = ["gamma"]
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "FirstOtherElement" },
]
EOF
		;;
	include-of-the-assert-form)
		cat >>"$held" <<'EOF'

[[include]]
concept = "first"
form = "assert"
reading = "exact"
operands = [
  { taxonomy = "us-gaap", tag = "FirstOtherElement" },
]
EOF
		;;
	include-without-a-reading)
		cat >>"$held" <<'EOF'

[[include]]
concept = "first"
form = "tag"
operands = [
  { taxonomy = "us-gaap", tag = "FirstOtherElement" },
]
EOF
		;;
	exclude-naming-no-rule)
		cat >>"$held" <<'EOF'

[[exclude]]
EOF
		;;
	exclude-of-an-id-that-is-not-one)
		cat >>"$held" <<'EOF'

[[exclude]]
id = "second"
EOF
		;;
	exclude-of-an-unpublished-concept)
		cat >>"$held" <<'EOF'

[[exclude]]
id = "fourth|*|tag|element:us-gaap:FourthElement"
EOF
		;;
	exclude-of-an-unpublished-kind)
		cat >>"$held" <<'EOF'

[[exclude]]
id = "second|gamma|tag|element:us-gaap:SecondElement"
EOF
		;;
	rule-included-and-excluded)
		cat >>"$held" <<'EOF'

[[exclude]]
id = "first|beta|tag|element:us-gaap:FirstElementAsThisFilerTagsIt"
EOF
		;;
	assertions-whose-periods-overlap)
		cat >>"$held" <<'EOF'

[[assert]]
concept = "second"
period = { instant = "2023-06-30" }
value = "0"
source = { accession = "0000000042-24-000001", line = "97" }
EOF
		;;
	assertion-without-a-period)
		cat >>"$held" <<'EOF'

[[assert]]
concept = "first"
value = "0"
source = { accession = "0000000042-25-000001", line = "119" }
EOF
		;;
	assertion-over-every-period)
		cat >>"$held" <<'EOF'

[[assert]]
concept = "first"
period = { every = "yes" }
value = "0"
source = { accession = "0000000042-25-000001", line = "119" }
EOF
		;;
	assertion-over-what-is-not-a-date)
		cat >>"$held" <<'EOF'

[[assert]]
concept = "first"
period = { instant = "2024-13-01" }
value = "0"
source = { accession = "0000000042-25-000001", line = "119" }
EOF
		;;
	assertion-without-a-value)
		cat >>"$held" <<'EOF'

[[assert]]
concept = "first"
period = { instant = "2024-12-31" }
source = { accession = "0000000042-25-000001", line = "119" }
EOF
		;;
	assertion-without-a-source)
		cat >>"$held" <<'EOF'

[[assert]]
concept = "first"
period = { instant = "2024-12-31" }
value = "0"
EOF
		;;
	assertion-citing-no-accession)
		cat >>"$held" <<'EOF'

[[assert]]
concept = "first"
period = { instant = "2024-12-31" }
value = "0"
source = { accession = "the third quarter filing", line = "119" }
EOF
		;;
	assertion-of-an-unpublished-concept)
		cat >>"$held" <<'EOF'

[[assert]]
concept = "fourth"
period = { instant = "2024-12-31" }
value = "0"
source = { accession = "0000000042-25-000001", line = "119" }
EOF
		;;
	include-closing-a-cycle)
		cat >>"$held" <<'EOF'

[[include]]
concept = "first"
form = "difference"
reading = "stand_in"
operands = [
  { concept = "second" },
  { taxonomy = "us-gaap", tag = "FirstCost" },
]
EOF
		;;
	# The general half draws second to first. This filer removes that edge and
	# draws the reverse, so its own set is acyclic: the walk composes rather
	# than unions, and a general edge the file excludes is gone for it.
	include-reversing-an-excluded-edge)
		cat >>"$held" <<'EOF'

[[exclude]]
id = "second|*|difference|concept:first+element:us-gaap:SecondCost"

[[include]]
concept = "first"
form = "difference"
reading = "stand_in"
operands = [
  { concept = "second" },
  { taxonomy = "us-gaap", tag = "FirstCost" },
]
EOF
		;;
	filings-not-there) rm "$listed" ;;
	filings-holding-nothing) printf '' >"$listed" ;;
	filings-listing-no-form) printf '# nothing is listed here\n' >"$listed" ;;
	filings-does-not-parse) printf 'a line that is not a field\n' >>"$listed" ;;
	filings-of-another-table) printf '\n[unreachable]\n' >>"$listed" ;;
	filings-field-with-no-table) printf 'form = "FORM Z"\n' >"$listed" ;;
	filings-undeclared-field) printf 'prefer = "yes"\n' >>"$listed" ;;
	filings-two-forms-in-one-entry) printf 'form = "FORM Z"\n' >>"$listed" ;;
	filings-entry-without-a-form) printf '\n[[entry]]\nsource = "invented for this case"\n' >>"$listed" ;;
	filings-form-twice)
		cat >>"$listed" <<'EOF'

[[entry]]
form = "FORM X"
source = "invented for this case"
EOF
		;;
	filings-form-that-is-an-amendment)
		cat >>"$listed" <<'EOF'

[[entry]]
form = "FORM Z/A"
source = "invented for this case"
EOF
		;;
	filings-form-without-a-source) printf '\n[[entry]]\nform = "FORM Z"\n' >>"$listed" ;;
	filings-form-with-an-empty-source) printf '\n[[entry]]\nform = "FORM Z"\nsource = ""\n' >>"$listed" ;;
	*)
		echo "$prog: no registry case named $2" >&2
		return 1
		;;
	esac
}

# These run in-band with the gate, for the reason the contract cases do: a
# checker that has quietly stopped checking must not be able to report a clean
# registry.
check_registry_cases() {
	local lab name expectation found verdict failures

	lab="$(mktemp -d "${TMPDIR:-/tmp}/vfi-registry-cases.XXXXXX")" || return 1

	failures=""
	while read -r name expectation; do
		if ! plant_registry_case "$lab/$name" "$name"; then
			failures="$failures  $name: the case could not be built
"
			continue
		fi
		if ! found="$(cd "$lab/$name" && check_registry)"; then
			failures="$failures  $name: the checker could not run over it
"
			continue
		fi
		if [ -n "$found" ]; then
			verdict=caught
		else
			verdict=clean
		fi
		if [ "$verdict" != "$expectation" ]; then
			failures="$failures  $name: the checker leaves it $verdict, and the rule says $expectation
"
		fi
	done <<-EOF
	$(registry_cases)
	EOF

	rm -rf "$lab"

	if [ -n "$failures" ]; then
		echo "$prog: the registry checker does not hold to its own rule:" >&2
		printf '%s' "$failures" >&2
		return 1
	fi
}

# A published concept accounted for neither way, which is the refusal this gate
# leans on hardest: it is the shape the registry is in the day a concept is
# published and nobody has said what reaches it. Whichever concept file comes
# first will do, for the reason violate_fixtures gives — naming one would leave
# this proof passing over a file that had been renamed out from under it.
#
# Nothing reads registry/ but this gate, so the copy still builds and still
# tests, which is what leaves the violation to this gate and no other. The tree
# itself is the shape the gate accepts, so the control proves that side and there
# is no accept_registry here.
violate_registry() {
	local file
	for file in "$1"/registry/concepts/*.toml; do
		if [ -f "$file" ]; then
			rm "$file"
			return 0
		fi
	done

	echo "$prog: no concept file to take out of the registry" >&2
	return 1
}

# The bytes one call of the slowdown asks for: a tenth of what the baseline
# records per pass, ceil(bytes / passes / 10), and one at least. Over the
# measurement that adds a tenth to the counted bytes, twice what the work
# threshold allows, whatever the stage's size — a fixed size that doubles a
# stub's bytes is invisible beside a stage that allocates megabytes
# (docs/adr/benchmark-proof-scales-to-the-baseline.md). Fails when the baseline
# does not state both numbers exactly once, as whole numbers, passes above zero.
slowdown_bytes() {
	awk '
		{ sub(/#.*/, "") }
		$1 == "bytes" || $1 == "passes" {
			if (NF != 2 || $2 !~ /^[0-9]+$/ || ($1 in seen)) bad = 1
			seen[$1] = $2 + 0
		}
		END {
			if (bad || !("bytes" in seen) || !("passes" in seen) || seen["passes"] == 0) exit 1
			per = seen["passes"] * 10
			size = int((seen["bytes"] + per - 1) / per)
			if (size < 1) size = 1
			printf "%d\n", size
		}
	' "$1"
}

# Work the stage did not do before, on every call: the slowdown a benchmark gate
# exists to catch. It leaves the output exactly as it was, because fixtures runs
# first and a violation that changed what the stage produces would go red there
# and prove nothing about this gate.
#
# Injected into whichever benched stage comes first and into whatever its first
# public function is — singling one out by name would leave this proof passing
# while the rest of the sweep had quietly stopped running. The insertion is
# checked rather than assumed: a signature this cannot find is a proof that could
# not be made, which is a different answer from a gate that failed to catch, and
# it says so instead of leaving a copy that was never slowed down.
violate_benchmark() {
	local dir stage source slowed size
	for dir in "$1"/benchmarks/*/; do
		[ -d "$dir" ] || continue
		dir="${dir%/}"
		stage="${dir##*/}"
		source="$1/crates/${stage}/src/lib.rs"
		[ -f "$source" ] || continue

		if ! size="$(slowdown_bytes "$dir/baseline")"; then
			echo "$prog: $stage's baseline does not record, once each and as whole numbers, the bytes and the passes they were taken at, so there is no size to slow it down by" >&2
			return 1
		fi

		slowed="$source.slowed"
		awk -v size="$size" '
			!slowed && /^pub fn / && /\{$/ {
				print
				print "    std::hint::black_box(vec![0u8; " size "]);"
				slowed = 1
				next
			}
			{ print }
		' "$source" >"$slowed" || {
			rm -f "$slowed"
			return 1
		}

		if cmp -s "$source" "$slowed"; then
			rm -f "$slowed"
			echo "$prog: $stage has no signature on one line to slow down" >&2
			return 1
		fi
		cat "$slowed" >"$source"
		rm -f "$slowed"
		return 0
	done

	echo "$prog: no benched stage to inject a slowdown into" >&2
	return 1
}

# $1 rewritten in place by the sed expression $2. A rewrite that changes
# nothing is a plant that was never made, which is a different answer from a
# gate that failed to catch.
plant_rewrite() {
	local file="$1" rewritten="$1.rewritten"

	if ! sed "$2" "$file" >"$rewritten"; then
		rm -f "$rewritten"
		return 1
	fi
	if cmp -s "$file" "$rewritten"; then
		rm -f "$rewritten"
		echo "$prog: ${file##*/} holds nothing for $2 to change" >&2
		return 1
	fi
	cat "$rewritten" >"$file"
	rm -f "$rewritten"
}

# A digest of the right shape that names no file. The gate reads the lock and
# installs nothing, so no proof below asks the index for anything.
planted_digest="--hash=sha256:0000000000000000000000000000000000000000000000000000000000000000"

# The same manifest and lock with the same packages spelled as the index also
# reads them, and a comment after an empty line in the lock. A gate that
# compared names as written would refuse this, and one that refused every lock
# would catch each violation below just as well.
accept_shell_packages() {
	plant_rewrite "$1/$shell_manifest" 's/^  "PySide6_Essentials==/  "pyside6.ESSENTIALS==/' || return 1
	plant_rewrite "$1/$shell_lock" 's/^shiboken6==/Shiboken6==/' || return 1
	printf '\n# A comment, after an empty line.\n' >>"$1/$shell_lock"
}

# One proof per way a package off the list could come to be installed, each in
# a copy of its own and pinned to what only its own failure prints. The first
# four are the record's: PySide6 whole in the manifest, PySide6_Addons in the
# lock under another spelling, a numeric library in the lock alone, and a lock
# that no longer says what the manifest does.
violate_shell_packages_manifest() {
	plant_rewrite "$1/$shell_manifest" 's/^dependencies = \[$/&\
  "PySide6==0",/' || return 1
	must_name="$shell_manifest: requires pyside6, written PySide6, which is not a package the shell may install"
}

violate_shell_packages_spelling() {
	printf '%s\n' "PySide6.ADDONS==0 $planted_digest" >>"$1/$shell_lock"
	must_name="$shell_lock: holds pyside6-addons, written PySide6.ADDONS, which is not a package the shell may install"
}

violate_shell_packages_numeric() {
	printf '%s\n' "numpy==0 $planted_digest" >>"$1/$shell_lock"
	must_name="$shell_lock: holds numpy, written numpy, which is not a package the shell may install"
}

violate_shell_packages_drift() {
	plant_rewrite "$1/$shell_manifest" 's/^\(  "[^"=]*==\)[^"]*",$/\10+planted",/' || return 1
	must_name="==0+planted, and the lock holds it at"
}

violate_shell_packages_no_manifest() {
	rm "$1/$shell_manifest" || return 1
	must_name="$shell_manifest is not there"
}

violate_shell_packages_no_lock() {
	rm "$1/$shell_lock" || return 1
	must_name="$shell_lock is not there"
}

# A package named where the narrow form does not read: the table a build would
# install from before anything else.
violate_shell_packages_table() {
	printf '\n[build-system]\nrequires = ["setuptools"]\n' >>"$1/$shell_manifest"
	must_name="opens the table [build-system], which this gate does not read"
}

# A second index, from which a file the lock never names could be installed.
violate_shell_packages_option() {
	printf '%s\n' '--extra-index-url https://packages.invalid/simple' >>"$1/$shell_lock"
	must_name="is neither a comment nor one package at one exact version with its digests"
}

violate_shell_packages_no_digest() {
	plant_rewrite "$1/$shell_lock" '/--hash=/d; s/ \\$//' || return 1
	must_name="with no digest"
}

# One file of Python at $2 under the copy $1, its lines the arguments after
# $3, and what the failure must then name: that file, its last line, and $3.
plant_python() {
	local copy="$1" file="$2" what="$3"
	shift 3
	mkdir -p "$(dirname "$copy/$file")"
	printf '%s\n' "$@" >"$copy/$file"
	must_name="$file:$#: $what"
}

# Every form the gate lets in, and what stands beside the forms it refuses: an
# import inside a function and under a condition, each `from` form, a relative
# import, the event loop's exec as an attribute, and the refused names as
# words in a string. A gate that refused these would catch every plant below
# just as well while refusing the shell its own modules.
accept_shell_imports() {
	cat >"$1/$shell_root/vfi_shell/planted.py" <<'EOF'
"""Planted by the shell_imports proof: every form the gate lets in.

A string that names an import is no import: import sqlite3, __import__, exec
and QProcess are words here.
"""

import sys, time
import unittest.mock
import PySide6.QtCore as core
import vfi_boundary
from PySide6 import QtGui, QtQml
from PySide6.QtCore import QTimer
from PySide6.QtQuick import QQuickView
from vfi_shell import window
from . import window as beside
from .window import load

if sys.argv:
    import vfi_shell.window


def planted():
    from unittest import mock
    import time as clock

    executable = "exec"
    process = "QProcess"
    started = core.QCoreApplication.exec
    return (executable, process, started, clock, mock, time, unittest, QtGui,
            QtQml, QTimer, QQuickView, window, beside, load, vfi_shell,
            vfi_boundary)
EOF
}

# One plant per way the record names, each in a copy of its own and pinned to
# the planted file, line and module. They are spread over the package and the
# tests, because the gate claims to read every Python file under shell/.
violate_shell_imports_database() {
	plant_python "$1" "$shell_root/vfi_shell/planted.py" "imports sqlite3, which is not on the list" \
		'import sqlite3'
}

violate_shell_imports_network() {
	plant_python "$1" "$shell_tests_dir/planted.py" "imports urllib.request, which is not on the list" \
		'import sys' \
		'import urllib.request'
}

violate_shell_imports_qtsql() {
	plant_python "$1" "$shell_root/vfi_shell/planted.py" "imports PySide6.QtSql, which is not on the list" \
		'import PySide6.QtSql'
}

# As a name from PySide6, beside one that is let in.
violate_shell_imports_qtnetwork() {
	plant_python "$1" "$shell_root/vfi_shell/planted.py" "imports PySide6.QtNetwork, which is not on the list" \
		'from PySide6 import QtCore, QtNetwork'
}

violate_shell_imports_numeric() {
	plant_python "$1" "$shell_tests_dir/planted.py" "imports numpy, which is not on the list" \
		'import numpy'
}

violate_shell_imports_in_function() {
	plant_python "$1" "$shell_root/vfi_shell/planted.py" "imports socket, which is not on the list" \
		'def planted():' \
		'    import socket'
}

# By a string, through importlib: caught where importlib itself is imported.
violate_shell_imports_importlib() {
	plant_python "$1" "$shell_root/vfi_shell/planted.py" "imports importlib, which is not on the list" \
		'import importlib; planted = importlib.import_module("sqlite3")'
}

# By a string, through the builtin that needs no import to be named.
violate_shell_imports_by_string() {
	plant_python "$1" "$shell_root/vfi_shell/planted.py" "names __import__, which imports by a string" \
		'planted = __import__("sqlite3")'
}

# The import above the line that cannot be read is never reached: the file is
# refused whole.
violate_shell_imports_unreadable() {
	plant_python "$1" "$shell_root/vfi_shell/planted.py" "cannot be read as Python" \
		'import sqlite3' \
		'def planted(:'
}

# QProcess, which starts another process and sits in a module the list lets
# in: as a name imported from it beside one that is let in, and as a name
# written on the module, where no import statement holds it.
violate_shell_imports_qprocess() {
	plant_python "$1" "$shell_root/vfi_shell/planted.py" "imports QProcess, which starts another process" \
		'from PySide6.QtCore import QTimer, QProcess'
}

violate_shell_imports_qprocess_named() {
	plant_python "$1" "$shell_tests_dir/planted.py" "names QProcess, which starts another process" \
		'import PySide6.QtCore as core' \
		'planted = core.QProcess()'
}

violate_shell_imports_no_python() {
	find "$1/$shell_root" -name '*.py' ! -type d -exec rm -f {} + || return 1
	must_name="$shell_root holds no Python file"
}

# One QML file under the copy $1, its lines the arguments after $2, and what
# the failure must then name: that file, and $2, a line and what stands on it.
plant_qml() {
	local copy="$1" file="$shell_root/vfi_shell/qml/Planted.qml" what="$2"
	shift 2
	mkdir -p "$(dirname "$copy/$file")"
	printf '%s\n' "$@" >"$copy/$file"
	must_name="$file:$what"
}

# What stands beside the three refusals and is none of them: a version and a
# name on an import, the second module on the list, words that hold a refused
# one inside a longer one, a comparison that is no arrow, and a handler
# written without a function.
accept_shell_qml() {
	mkdir -p "$1/$shell_root/vfi_shell/qml"
	cat >"$1/$shell_root/vfi_shell/qml/Planted.qml" <<'EOF'
import QtQuick 2.15
import QtQuick.Shapes as Shapes;

// Planted by the shell_qml proof: functional and importer are longer words.
Item {
    id: functional

    property bool importer: width >= height

    onWidthChanged: {
        height = width
    }

    Shapes.Shape {
        Shapes.ShapePath {
            startX: 0
            startY: 0

            PathLine {
                x: functional.width
                y: functional.height
            }
        }
    }
}
EOF
}

violate_shell_qml_script() {
	mkdir -p "$1/$shell_root/vfi_shell/qml"
	printf 'var planted = 1\n' >"$1/$shell_root/vfi_shell/qml/planted.js"
	must_name="$shell_root/vfi_shell/qml/planted.js: is a JavaScript file"
}

violate_shell_qml_function() {
	plant_qml "$1" "3: writes function" \
		'import QtQuick' \
		'Item {' \
		'    function planted() { return 1 }' \
		'}'
}

violate_shell_qml_arrow() {
	plant_qml "$1" "3: writes =>" \
		'import QtQuick' \
		'Item {' \
		'    property var planted: () => 1' \
		'}'
}

# A database reached from QML, which the package carries beside Qt Quick.
violate_shell_qml_import() {
	plant_qml "$1" "2: imports QtQuick.LocalStorage, which is not on the list" \
		'import QtQuick' \
		'import QtQuick.LocalStorage' \
		'Item {}'
}

violate_shell_qml_path() {
	plant_qml "$1" "2: imports by a quoted path" \
		'import QtQuick' \
		'import "planted"' \
		'Item {}'
}

violate_shell_qml_no_qml() {
	find "$1/$shell_root" -name '*.qml' ! -type d -exec rm -f {} + || return 1
	must_name="$shell_root holds no QML file"
}

# A failing test among the shell's own, found by the gate because of where it
# stands and what it is named. The failure must name it, since a red for any
# other reason, an environment that could not be found among them, would end
# on the same line.
violate_shell_tests() {
	cat >"$1/$shell_tests_dir/test_planted.py" <<'EOF'
import unittest


class PlantedTest(unittest.TestCase):

    def test_fails_on_purpose(self):
        self.fail("injected to prove the shell_tests gate catches a failing test")
EOF
	must_name="FAIL: test_fails_on_purpose (test_planted.PlantedTest"
}

# The shell's own QML made unloadable, with its tests untouched: what goes red
# is a test the tree already holds, which is what shows that test bites. A
# second object after the first is one Qt cannot read, and it says where.
violate_shell_tests_qml() {
	local file
	for file in "$1/$shell_root"/vfi_shell/qml/*.qml; do
		if [ -f "$file" ]; then
			printf '\nPlanted {}\n' >>"$file"
			must_name="${file#"$1"/}:$(awk 'END { print NR }' "$file"):1: Syntax error"
			return 0
		fi
	done
	echo "$prog: no QML file of the shell to make unloadable" >&2
	return 1
}

violate_shell_tests_skipped() {
	cat >"$1/$shell_tests_dir/test_planted.py" <<'EOF'
import unittest


class PlantedTest(unittest.TestCase):

    @unittest.skip("planted to prove a skipped test is refused")
    def test_is_skipped(self):
        pass
EOF
	must_name="$shell_tests_dir/test_planted.py did not end plainly OK"
}

# A passing test where the runner never looks.
violate_shell_tests_misplaced() {
	cat >"$1/$shell_root/vfi_shell/test_planted.py" <<'EOF'
import unittest


class PlantedTest(unittest.TestCase):

    def test_passes(self):
        pass
EOF
	must_name="$shell_root/vfi_shell/test_planted.py is a test where the runner does not look"
}

# A name the engine's module offers and the list beside the surface test does
# not hold. The plant is in the crate, so the copy builds a module of its own
# from it, and what goes red is a test the tree already holds: the failure
# must name the planted name as the one unlisted.
violate_shell_tests_surface() {
	plant_rewrite "$1/crates/boundary/src/lib.rs" 's/^    use crate::stand_in::stand_in;$/&\
\
    #[pyo3::pyfunction]\
    fn planted() {}/' || return 1
	must_name="AssertionError: Lists differ: ['planted'] != []"
}

# A lock that states another version than the environment holds. The copy is
# handed an environment and may make none, so the tests are not run at all
# rather than run against packages the lock does not state.
violate_shell_tests_environment() {
	plant_rewrite "$1/$shell_lock" 's/^shiboken6==[^ ]*/shiboken6==0/' || return 1
	must_name="does not hold what $shell_lock states"
}

violate_shell_tests_none() {
	find "$1/$shell_root" -name 'test_*.py' ! -type d -exec rm -f {} + || return 1
	must_name="$shell_root holds no test"
}

# The one violation that is against the runner rather than the tree: a gate
# deleted from the list, which is what the gate loop and the proof loop both
# read. Before the expectation this was the blind spot — the copy would build,
# test, and pass every gate that was left, and report every gate green.
violate_gate_set() {
	local runner="$1/scripts/gates.sh" trimmed="$1.trimmed"

	awk 'NF != 1 || $1 != "purity"' "$runner" >"$trimmed"
	if cmp -s "$runner" "$trimmed"; then
		echo "$prog: the expectation has no purity line to delete" >&2
		rm -f "$trimmed"
		return 1
	fi
	cat "$trimmed" >"$runner"
	rm -f "$trimmed"
}

usage() {
	echo "usage: $prog [--gates-only [gate...]]" >&2
	exit 2
}

# A name --gates-only will answer to: a gate the runner defines, or gate_set for
# the assertion over the set itself. Read off the runner rather than the
# expectation, so that the copy a gate_set proof has trimmed can still be asked
# for the check it trimmed.
#
# Not named gate_something: what the runner counts as a gate is every function
# with that prefix, so a helper wearing it is a gate the expectation does not
# name, and the assertion says so.
known_gate() {
	local defined
	case "$1" in
	gate_set) return 0 ;;
	esac
	defined=" $(defined_gates | tr '\n' ' ')"
	case "$defined" in
	*" $1 "*) return 0 ;;
	esac
	return 1
}

# What the runner can actually do, read off the functions themselves rather than
# restated as a second list: two hand-written lists drift together as easily as
# one is edited alone, and only the functions are the thing that runs.
defined_gates() {
	declare -F | awk '$3 ~ /^gate_/ { print substr($3, 6) }'
}

# The expectation against what the file defines, both ways round. A gate the
# expectation names and the runner does not have would be a gate silently
# dropped; one the runner has and the expectation does not name would be a gate
# that never runs. Neither is visible in a green run, which is why this comes
# before the gates rather than after them.
assert_gate_set() {
	local expected defined name differences

	expected=" $(expected_gates | tr '\n' ' ')"
	defined=" $(defined_gates | tr '\n' ' ')"

	differences=""
	for name in $expected; do
		case "$defined" in
		*" $name "*) ;;
		*) differences="$differences  $name: expected, and the runner has no gate for it
" ;;
		esac
	done
	for name in $defined; do
		case "$expected" in
		*" $name "*) ;;
		*) differences="$differences  $name: the runner has this gate, and the expectation does not name it
" ;;
		esac
	done

	if [ -n "$differences" ]; then
		echo "$prog: the gates the runner has are not the gates expected:" >&2
		printf '%s' "$differences" >&2
		return 1
	fi
}

# Every gate, or the ones named. The assertion runs either way: it is what stands
# between a deleted gate and a green run, and a scoped run that skipped it could
# report a gate holding that the runner no longer has.
run_gates() {
	local started gate_started ran chosen name

	started=$SECONDS
	ran=0
	if ! assert_gate_set; then
		echo "$prog: gate_set failed" >&2
		return 1
	fi
	echo "gate_set: the runner has the gates expected"

	if [ "$#" -eq 0 ]; then
		chosen="$gates"
	else
		# gate_set names the assertion above rather than a gate, so a run scoped
		# to it is the assertion and nothing else.
		chosen=""
		for name in "$@"; do
			case "$name" in
			gate_set) continue ;;
			esac
			chosen="$chosen $name"
		done
	fi

	for gate in $chosen; do
		gate_started=$SECONDS
		if ! "gate_$gate"; then
			# The first red ends the run. A gate after the build gate would
			# mostly re-report it, since nothing tests a workspace that does
			# not compile.
			#
			# What it cost is said on its own line, because the line below is
			# what a proof matches against and pinning it is the whole of how a
			# proof tells the gate it aimed at from any other going red.
			echo "$gate: failed in $(since "$gate_started")"
			echo "$prog: $gate failed" >&2
			return 1
		fi
		echo "$gate: passed in $(since "$gate_started")"
		ran=$((ran + 1))
	done

	echo "gates: $ran passed in $(since "$started")"
}

# The shell's environment is left out with what a build leaves: it is hundreds
# of megabytes, every proof takes a copy, and a copy is handed the one that
# stands in the tree it was copied from. The engine's module is left out as
# what a build leaves too, and a copy that needs one builds its own, from its
# own source.
copy_tree() {
	mkdir -p "$1"
	tar -cf - --exclude=./.git --exclude=./target --exclude="./$shell_environment" --exclude="./$shell_module" . | (cd "$1" && tar -xf -)
}

# A copy that fails for a reason of its own — a file the copy missed, a
# toolchain the scratch directory cannot reach — would read as every gate
# catching every violation. So the untouched copy runs first and must be green.
control() {
	local output started
	started=$SECONDS
	copy_tree "$scratch/control"
	if ! output="$("$scratch/control/scripts/gates.sh" --gates-only 2>&1)"; then
		echo "$prog: the untouched scratch copy does not pass its own gates" >&2
		printf '%s\n' "$output" >&2
		return 1
	fi
	printf '%s\n' "$output" | sed 's/^/  /'
	echo "control: the untouched copy passes, in $(since "$started")"
}

# Going red is half of what a gate has to do; a gate that refuses everything
# catches its own violation and is worth nothing. Where a gate has a shape to
# accept as well as one to refuse, it carries an accept_<name> — the same
# fixture without the violation — and the copy carrying that must stay green.
# Where the tree itself is the shape a gate accepts, the control already proves
# this side and the gate carries no accept_.
accepts() {
	local name copy output started
	name="$1"
	copy="$scratch/$name-accepted"
	started=$SECONDS
	copy_tree "$copy"
	"accept_$name" "$copy" || return 1

	if ! output="$("$copy/scripts/gates.sh" --gates-only "$name" 2>&1)"; then
		echo "$prog: $name refused what its rule allows" >&2
		printf '%s\n' "$output" >&2
		return 1
	fi
	echo "$name: accepts what the rule allows, in $(since "$started")"
}

# A gate counts as a gate only if it goes red on what it exists to catch. Each
# proof copies the tree, injects that thing, and runs this same script in the
# copy, so a gate weakened later fails here instead of passing unnoticed. The
# copy is run with --gates-only because the plain form would recurse into these
# proofs; it runs the same gate, so what is red there is red for it too.
#
# The copy is asked for the one gate the violation belongs to, not the whole
# sweep. What the sweep added was the chance for some other gate to go red first
# and answer for this one, which is why the line below is checked and not just
# the exit code — and a run holding one gate cannot be answered for by another at
# all. Running the rest was the multiplier that made this suite cost what it did:
# every gate, once per gate, for a verdict about one of them.
prove() {
	local name violation
	name="$1"
	if declare -F "accept_$name" >/dev/null; then
		# The accepted copy runs first, so a red below is the violation and not
		# something about the fixture the violation is made from.
		accepts "$name" || return 1
	fi
	for violation in $(violations "$name"); do
		caught "$name" "$violation" || return 1
	done
}

# The violations a gate is proved against, each in a copy of its own. One apiece,
# named for the gate, but for fixtures: its harness holds the stage to expected
# and the claims to expected, and either check could stop while the other still
# turned the gate red. And for ambient, which reads for five things, and one
# with no plant of its own would be one it was never shown to catch. And for
# literals, which goes red on a literal, the constructor's name, a settings/ that
# lost the constructor, and a file it cannot read, each its own reason. And for
# secrets, which claims fourteen ways a key could arrive and three ways the
# crate that links Python could ask it for one, for ambient's reason.
# And for the four over the shell, each of which refuses for several reasons
# docs/adr/gui-toolkit.md or its task names one by one: a package off the list
# by each way it could be written, an import by each way it could be made, each
# of the three things QML may not hold, and a test that fails, is skipped,
# stands where it is never run, or would run against packages the lock does
# not state. And for what docs/adr/how-the-shell-reaches-the-engine.md adds to
# two of them: QProcess by each way it could be named, and a name the engine's
# module offers that its list does not hold.
violations() {
	case "$1" in
	shell_packages)
		echo shell_packages_manifest shell_packages_spelling shell_packages_numeric shell_packages_drift \
			shell_packages_no_manifest shell_packages_no_lock shell_packages_table shell_packages_option \
			shell_packages_no_digest
		;;
	shell_imports)
		echo shell_imports_database shell_imports_network shell_imports_qtsql shell_imports_qtnetwork \
			shell_imports_numeric shell_imports_in_function shell_imports_importlib shell_imports_by_string \
			shell_imports_unreadable shell_imports_qprocess shell_imports_qprocess_named \
			shell_imports_no_python
		;;
	shell_qml)
		echo shell_qml_script shell_qml_function shell_qml_arrow shell_qml_import shell_qml_path \
			shell_qml_no_qml
		;;
	shell_tests)
		echo shell_tests shell_tests_qml shell_tests_skipped shell_tests_misplaced shell_tests_environment \
			shell_tests_none shell_tests_surface
		;;
	fixtures) echo fixtures fixtures_claims ;;
	ambient) echo ambient_filesystem ambient_environment ambient_clock ambient_clock_grouped ambient_clock_glob ambient_process ambient_hasher ;;
	literals) echo literals literals_preset literals_preset_gone literals_unreadable ;;
	secrets)
		echo secrets_getter secrets_grouped secrets_option_env secrets_env secrets_environment_package \
			secrets_price secrets_chokepoint secrets_named secrets_spent secrets_include secrets_home \
			secrets_keychain_package secrets_command secrets_command_grouped \
			secrets_python_module secrets_python_source secrets_python_c_interface
		;;
	*) echo "$1" ;;
	esac
}

# A violation that has to be told apart from another under the same gate sets
# must_name to what only its own failure prints.
must_name=""

caught() {
	local name violation copy output started
	name="$1"
	violation="$2"
	copy="$scratch/$violation"
	started=$SECONDS
	copy_tree "$copy"
	must_name=""
	"violate_$violation" "$copy" || return 1

	if output="$("$copy/scripts/gates.sh" --gates-only "$name" 2>&1)"; then
		echo "$prog: $name passed a tree carrying the violation it exists to catch" >&2
		printf '%s\n' "$output" >&2
		return 1
	fi
	if ! printf '%s\n' "$output" | grep -Fqx "$prog: $name failed"; then
		echo "$prog: the injected $name violation did not go red under $name" >&2
		printf '%s\n' "$output" >&2
		return 1
	fi
	if [ -n "$must_name" ] && ! grep -Fq "$must_name" <<<"$output"; then
		echo "$prog: $name went red on violate_$violation without naming $must_name" >&2
		printf '%s\n' "$output" >&2
		return 1
	fi
	echo "$name: proof caught violate_$violation, in $(since "$started")"
}

scratch=""

cleanup() {
	if [ -n "$scratch" ]; then
		rm -rf "$scratch"
	fi
}

suite_started=$SECONDS

case "${1:-}" in
--gates-only)
	shift
	for name in "$@"; do
		if ! known_gate "$name"; then
			echo "$prog: no gate named $name" >&2
			usage
		fi
	done
	run_gates "$@" || exit 1
	;;
"")
	run_gates || exit 1
	# Every copy below is handed the environment the gates above ran under, so
	# no copy downloads the package or carries it.
	export VFI_SHELL_ENVIRONMENT="${VFI_SHELL_ENVIRONMENT:-$(pwd -P)/$shell_environment}"
	scratch="$(mktemp -d "${TMPDIR:-/tmp}/vfi-gates.XXXXXX")"
	trap cleanup EXIT
	control || exit 3
	# The gate-set check is proved like a gate, because it is what stands
	# between a deleted gate and a green run.
	for name in gate_set $gates; do
		prove "$name" || exit 3
	done
	echo "$prog: every gate passed and every proof caught, in $(since "$suite_started")"
	;;
*)
	usage
	;;
esac
