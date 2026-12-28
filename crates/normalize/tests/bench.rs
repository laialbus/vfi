//! The benchmark harness for the normalize stage.
//!
//! The workload and the numbers it must stay inside live under
//! `benchmarks/normalize/`, as data: `workload` names a merged fetch fixture
//! and sizes the invented filer built from it, and `baseline` is what the stage
//! cost over that filer when the baseline was taken, and at how many passes. The
//! measurement runs at the pass count read from the baseline rather than one
//! held here, so it is stated once, beside the numbers taken at it. The
//! thresholds are `benchmarks/thresholds`, shared by every stage. This file is
//! the code that builds the filer and measures; it writes none of those, for the
//! reason the golden harness beside it gives — a number the subject produced
//! proves only that the subject agrees with itself.
//!
//! ## The workload
//!
//! One invented filer of the corpus's middle size, as
//! `docs/adr/how-a-filers-history-is-made-faster-and-shown-unchanged.md` rules
//! under "The benchmark". The fixture is read out of
//! `fixtures/fetch/<name>/expected` the way the golden harness reads its input.
//! Copies of it are set back by a number of years each, and the newest filings
//! among them are kept. The tags, units, forms and spans of dates are the
//! fixture's; the key, the accession numbers and the digits are invented, from a
//! constant, so the filer is the same on every run and stands for nobody. It has
//! no file in the registry, and so no kind, as nearly every real filer has none.
//!
//! What it leaves unlike a real filer: the same few years come again and again,
//! no copy restates another, and its digits mean nothing. A filer with a kind
//! assigned is not run here; the golden fixtures run five.
//!
//! ## Why this measures what it measures
//!
//! The baseline is committed, so it is compared on machines it was not recorded
//! on: a laptop writes it, a shared CI runner checks it. That rules out wall
//! clock as the measurement. A time recorded here says nothing about a runner
//! whose cores, memory, and neighbours are all different, and a gate built on
//! one either flakes or is set so loose it catches nothing. So neither number
//! below is a time.
//!
//! What is measured instead is the work, in two kinds:
//!
//! - **Counted work** — how many allocations the stage makes and how many bytes
//!   it asks for, over a fixed workload. Same code, same input, same counts, on
//!   every machine: there is no noise in this number at all, so a green run is
//!   repeatable by construction rather than by a threshold wide enough to
//!   swallow the variance. It is also the thing the volume stages are asked to
//!   keep low (`.claude/rules/rust.md`: few allocations, reused buffers), so a
//!   regression in it is a regression in the stated terms.
//!
//! - **Cost** — the stage's time divided by the time of the plainest copy of
//!   its workload's facts, written out as a fetch fixture writes them, measured
//!   in the same run on the same machine. The division is what makes the number portable: the machine's speed is in both halves
//!   and cancels. What is left is how much the stage costs above moving its
//!   input, which is a unit that stays meaningful as the stage grows real work
//!   to do.
//!
//! Counted work is the sharp one — it catches a per-call allocation or an extra
//! pass exactly, at a few percent. Cost is the blunt one, and it is here for
//! what counted work cannot see: a slowdown that allocates nothing. A sleep, a
//! spin, a copy that became a scan. Its threshold is wide because a ratio of two
//! timings is not free of noise, so it catches the gross case and does not
//! pretend to catch a ten percent one.
//!
//! Between them there is still a gap: a change that is slower by a little and
//! allocates nothing passes both. Closing it needs a baseline per machine, which
//! is not a thing that can be committed, and that limit is the reason the gate
//! is shaped this way rather than an oversight in it.
//!
//! ## How it runs
//!
//! `scripts/gates.sh` runs this target by name, in release, as its own gate.
//! `cargo test` does not select it (`test = false` in the manifest), for the
//! reason the golden harness states: two gates in AGENTS.md have to be able to
//! go red apart, and a benchmark run under the test gate would report that gate
//! failing and leave this one a name that can never go red on its own.
//!
//! Release is part of the measurement, not a detail of it. The baseline
//! describes optimized code, and the same numbers taken from a debug build are
//! a different measurement of a different thing.
//!
//! There is one test rather than several because the measurement has to be the
//! only thing running while it happens. A second test would be a second thread
//! competing for the machine during the timing.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use vfi_contracts::fetch_normalize::{Fact, Filer, Period};
use vfi_normalize::registry::Registry;

mod fixture;

/// `benchmarks/<stage>/` is this harness's half of `benchmarks/`, and it is what
/// scripts/gates.sh reads to decide which harnesses to run. A stage directory
/// with no harness to match is a workload nobody runs, so the gate goes red
/// there rather than here.
const STAGE: &str = "normalize";

/// A timing is the smallest of this many runs, on both halves of the ratio.
/// Noise only ever adds time — a descheduled thread, a neighbouring job, a cold
/// cache — so the minimum is the closest thing to what the machine can do, and
/// one unlucky repetition is discarded rather than averaged in.
const REPETITIONS: usize = 9;

/// The invented filer's key and the first ten digits of its accession numbers.
const KEY: &str = "9900000000";

/// The seed of every generated digit.
const SEED: u64 = 0x5646_4954;

/// What one measurement of the workload cost. `allocations` and `bytes` are
/// counted and identical everywhere; `cost` is the ratio described in the header
/// and is the only number here a machine can move.
#[derive(Clone, Copy)]
struct Measured {
    allocations: u64,
    bytes: u64,
    cost: f64,
}

// ---------------------------------------------------------------------------
// Counting what the stage allocates
// ---------------------------------------------------------------------------

// Counting is armed per thread, not globally: the counter must see the stage's
// allocations and nothing else, and a global counter would also see whatever the
// test harness happens to do on another thread while the measurement runs. The
// cell holds a `Copy` type and is const-initialized, so reaching it allocates
// nothing — a counter that allocated would count itself.
thread_local! {
    static COUNTED: Cell<Option<(u64, u64)>> = const { Cell::new(None) };
}

struct Counting;

impl Counting {
    /// A realloc counts as an allocation of its new size. It double-counts the
    /// bytes a growing buffer has already asked for, which is the intent:
    /// growing a buffer in steps is the pattern this number exists to make
    /// visible, and it should not read the same as asking for the size once.
    fn record(size: usize) {
        let _ = COUNTED.try_with(|counted| {
            if let Some((allocations, bytes)) = counted.get() {
                counted.set(Some((allocations + 1, bytes + size as u64)));
            }
        });
    }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        Self::record(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        Self::record(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        Self::record(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn counting(body: impl FnOnce()) -> (u64, u64) {
    COUNTED.with(|counted| counted.set(Some((0, 0))));
    body();
    COUNTED.with(|counted| counted.replace(None)).unwrap_or((0, 0))
}

// ---------------------------------------------------------------------------
// The workload and what it is measured against
// ---------------------------------------------------------------------------

/// One measurement's worth of the stage. The output buffer is reused across
/// passes and cleared rather than replaced, which is how the stage is meant to
/// be driven; the allocation count is a statement about that use, and it is the
/// use that matters.
///
/// `black_box` on both ends of the call is what stops the optimizer from
/// noticing that every pass computes the same thing and keeping one of them.
fn subject(workload: &Workload, passes: usize, out: &mut String) {
    for _ in 0..passes {
        out.clear();
        let run = vfi_normalize::normalize(
            black_box(&workload.registry),
            black_box(&workload.filer),
            black_box(&mut *out),
        );
        if let Err(undated) = run {
            panic!("the workload does not run through the stage: {undated}");
        }
    }
}

/// The workload's facts, as written out, moved by the plainest thing that could move
/// them. This is the denominator of `cost`, and it is deliberately the floor
/// rather than a synthetic workload: the machine's speed is in it as it is in
/// the stage, and what the ratio then says is how much the stage costs above
/// moving what it was handed.
fn reference(workload: &Workload, passes: usize, out: &mut String) {
    for _ in 0..passes {
        out.clear();
        out.push_str(black_box(&workload.published));
        black_box(&mut *out);
    }
}

fn measure(workload: &Workload, passes: usize) -> Measured {
    let mut out = String::new();
    let (allocations, bytes) = counting(|| subject(workload, passes, &mut out));
    black_box(&out);

    Measured {
        allocations,
        bytes,
        cost: measure_cost(workload, passes),
    }
}

fn measure_cost(workload: &Workload, passes: usize) -> f64 {
    let mut out = String::new();
    let mut copied = String::new();

    // Both buffers reach their full capacity before the clock starts, so the
    // repetition that pays for the allocation is not one of the timed ones.
    subject(workload, passes, &mut out);
    reference(workload, passes, &mut copied);

    let mut stage = Duration::MAX;
    let mut copy = Duration::MAX;
    for _ in 0..REPETITIONS {
        // Interleaved rather than run in two blocks: whatever the machine is
        // doing to one of them for a moment, it is doing to the other.
        let start = Instant::now();
        subject(workload, passes, &mut out);
        stage = stage.min(start.elapsed());

        let start = Instant::now();
        reference(workload, passes, &mut copied);
        copy = copy.min(start.elapsed());
    }

    assert!(
        !copy.is_zero(),
        "the reference copy measured no time at all, so there is nothing to \
         divide by; the workload is too small for this machine's clock"
    );
    stage.as_secs_f64() / copy.as_secs_f64()
}

// ---------------------------------------------------------------------------
// The comparison, and the cases that hold it to its own rule
// ---------------------------------------------------------------------------

/// A measurement against the baseline it must stay inside. The threshold is a
/// multiple, and the multiple itself is allowed — a measurement exactly at the
/// line is what the threshold says may happen, not what it forbids.
fn exceeds(measured: f64, baseline: f64, threshold: f64) -> bool {
    measured > baseline * threshold
}

/// One case apiece for what the comparison must say, either side of the line it
/// draws. These run in-band, before the measurement they decide the verdict on,
/// for the reason the contract checker's cases do: a comparison nobody has
/// watched refuse anything reads exactly like one that is holding, and the whole
/// of this gate is the comparison.
fn comparator_cases() -> [(&'static str, f64, f64, f64, bool); 9] {
    [
        // name                    measured  baseline  threshold  caught
        ("unchanged", 1.0, 1.0, 1.05, false),
        ("cheaper-than-baseline", 0.5, 1.0, 1.05, false),
        ("inside-the-threshold", 1.04, 1.0, 1.05, false),
        ("exactly-at-the-threshold", 1.05, 1.0, 1.05, false),
        ("just-past-the-threshold", 1.06, 1.0, 1.05, true),
        ("one-allocation-more", 2.0, 1.0, 1.05, true),
        ("an-allocation-per-pass", 512.0, 1.0, 1.05, true),
        ("nothing-where-nothing-is-allowed", 0.0, 0.0, 1.05, false),
        ("something-where-nothing-is-allowed", 1.0, 0.0, 1.05, true),
    ]
}

fn check_comparator() {
    let mut failures = String::new();
    for (name, measured, baseline, threshold, caught) in comparator_cases() {
        if exceeds(measured, baseline, threshold) != caught {
            let verdict = if caught { "lets it through" } else { "catches it" };
            let _ = writeln!(failures, "    {name}: the comparison {verdict}");
        }
    }
    assert!(
        failures.is_empty(),
        "the comparison does not hold to its own rule:\n{failures}"
    );
}

// ---------------------------------------------------------------------------
// Reading the committed numbers
// ---------------------------------------------------------------------------

fn benchmarks() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks")
}

/// The numbers a committed file records, in the order asked for. Every way the
/// file can be wrong is a panic naming the file and the line: a key this does
/// not know, a key recorded twice, a key missing, a value that is not a finite
/// number, a line carrying more than the two fields. A gate whose numbers
/// arrived from a typo is not a gate, and the quiet version of that failure is a
/// default silently standing in for what the file meant to say.
fn read_numbers<const N: usize>(path: &Path, wanted: [&str; N]) -> [f64; N] {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: the benchmark reads this file ({e})", path.display()));

    let mut found = [None; N];
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }

        let mut fields = line.split_whitespace();
        let key = fields.next().unwrap_or_default();
        let Some(value) = fields.next() else {
            panic!("{}: line {number} records {key} without a number", path.display());
        };
        if fields.next().is_some() {
            panic!(
                "{}: line {number} carries more than a name and a number",
                path.display()
            );
        }

        let Some(slot) = wanted.iter().position(|name| *name == key) else {
            panic!("{}: line {number} names {key}, and this file records {wanted:?}", path.display());
        };
        let value: f64 = value
            .parse()
            .unwrap_or_else(|e| panic!("{}: line {number} records no number for {key} ({e})", path.display()));
        if !value.is_finite() {
            panic!("{}: line {number} records {key} as a number nothing can be compared against", path.display());
        }
        if found[slot].is_some() {
            panic!("{}: records {key} twice, and one of the two is not the one in force", path.display());
        }
        found[slot] = Some(value);
    }

    let mut numbers = [0.0; N];
    for (slot, value) in found.iter().enumerate() {
        numbers[slot] = value.unwrap_or_else(|| {
            panic!("{}: records no {}, so there is nothing to check against", path.display(), wanted[slot])
        });
    }
    numbers
}

/// What the stage runs over: the filer and the registry it is read under, and
/// the filer's facts written out, which the reference copies.
struct Workload {
    registry: Registry,
    filer: Filer,
    published: String,
}

/// What a `workload` file states: the fixture, how many years each copy of it is
/// set back beyond the last, and how many filings are kept.
struct Stated {
    fixture: String,
    years: usize,
    filings: usize,
}

/// A file that states one of the three twice, leaves one out or states anything
/// more is refused rather than read around: a workload that quietly became a
/// different filer would restate every number in the baseline.
fn stated(path: &Path) -> Stated {
    const WANTED: [&str; 3] = ["fixture", "years", "filings"];

    let text = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: the benchmark reads this file ({e})", path.display()));
    let lines: Vec<Vec<&str>> = text
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default().split_whitespace().collect())
        .filter(|words: &Vec<&str>| !words.is_empty())
        .collect();
    if let Some(other) = lines.iter().find(|words| !WANTED.contains(&words[0])) {
        panic!("{}: states {other:?}, and a workload states {WANTED:?}", path.display());
    }

    let one = |key: &str| -> &str {
        let held: Vec<&Vec<&str>> = lines.iter().filter(|words| words[0] == key).collect();
        match held[..] {
            [words] if words.len() == 2 => words[1],
            _ => panic!("{}: states {held:?}, and a workload states one {key}", path.display()),
        }
    };
    let count = |key: &str| -> usize {
        match one(key).parse() {
            Ok(count) if count > 0 => count,
            _ => panic!("{}: states {key} {}, which is not a count", path.display(), one(key)),
        }
    };
    Stated {
        fixture: one("fixture").into(),
        years: count("years"),
        filings: count("filings"),
    }
}

fn workload(path: &Path) -> Workload {
    let stated = stated(path);
    let recorded = fixture::recorded_in(&stated.fixture);
    check_written(&stated.fixture, &recorded.facts);

    let own = fixture::committed().join("filers").join(format!("{KEY}.toml"));
    assert!(!own.exists(), "{}: the invented filer has a file", own.display());

    let filer = invented(&recorded.facts, &stated);
    Workload {
        registry: fixture::read(&fixture::committed()),
        published: written(&filer.facts),
        filer,
    }
}

/// The invented filer: copies of `recorded`, each `years` further back than the
/// last, cut to the newest `filings` filings.
fn invented(recorded: &[Fact], stated: &Stated) -> Filer {
    let mut filed: BTreeMap<&str, &str> = BTreeMap::new();
    for fact in recorded {
        filed.insert(&fact.accession, &fact.filed);
    }
    // Each copy of a filing is older than the one before it, so no copy past
    // this many holds one of the newest.
    let mut filings: Vec<(String, usize, &str)> = Vec::new();
    for copy in 0..stated.filings {
        for (accession, filed) in &filed {
            filings.push((set_back(filed, copy * stated.years), copy, *accession));
        }
    }
    filings.sort();
    let kept = filings.split_off(filings.len() - stated.filings);

    let mut copies = 0;
    let mut accessions: BTreeMap<(usize, &str), String> = BTreeMap::new();
    for (at, (filed, copy, accession)) in kept.iter().enumerate() {
        accessions.insert((*copy, *accession), format!("{KEY}-{}-{at:06}", &filed[2..4]));
        copies = copies.max(copy + 1);
    }

    let mut generated = Generated(SEED);
    let mut facts = Vec::new();
    for copy in (0..copies).rev() {
        let back = |date: &str| -> Box<str> { set_back(date, copy * stated.years).into() };
        for fact in recorded {
            let Some(accession) = accessions.get(&(copy, &*fact.accession)) else {
                continue;
            };
            facts.push(Fact {
                period: match &fact.period {
                    Period::Instant { at } => Period::Instant { at: back(at) },
                    Period::Duration { start, end } => Period::Duration {
                        start: back(start),
                        end: back(end),
                    },
                },
                value: generated.figure_like(&fact.value).into(),
                accession: accession.as_str().into(),
                filed: back(&fact.filed),
                report_period_end: back(&fact.report_period_end),
                ..fact.clone()
            });
        }
    }
    Filer {
        cik: KEY.into(),
        retrieved_from: "nowhere, since the filer is invented".into(),
        facts,
    }
}

/// `date` as many `years` earlier, a 29 February landing on the 28th where that
/// year has none. A report period end the fixture states as empty stays empty.
fn set_back(date: &str, years: usize) -> String {
    let Some((year, day)) = date.split_once('-') else {
        return date.into();
    };
    let year = year.parse::<usize>().expect("a date states its year") - years;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let day = if day == "02-29" && !leap { "02-28" } else { day };
    format!("{year:04}-{day}")
}

/// SplitMix64, from Steele, Lea and Flood, "Fast splittable pseudorandom
/// number generators" (OOPSLA 2014), seeded with `SEED`.
struct Generated(u64);

impl Generated {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % bound
    }

    /// A figure of `value`'s sign, length and point, in other digits. A leading
    /// zero stays one and no other leading digit becomes one.
    fn figure_like(&mut self, value: &str) -> String {
        let mut leading = true;
        value
            .chars()
            .map(|held| {
                if !held.is_ascii_digit() {
                    return held;
                }
                let digit = match (std::mem::take(&mut leading), held) {
                    (true, '0') => 0,
                    (true, _) => 1 + self.below(9),
                    (false, _) => self.below(10),
                };
                char::from(b'0' + digit as u8)
            })
            .collect()
    }
}

/// `facts` in the lines a fetch fixture's `expected` holds them in.
fn written(facts: &[Fact]) -> String {
    let mut out = String::new();
    for fact in facts {
        let period = match &fact.period {
            Period::Instant { at } => format!("at {at}"),
            Period::Duration { start, end } => format!("from {start} to {end}"),
        };
        let ends = match &*fact.report_period_end {
            "" => "none",
            date => date,
        };
        let _ = writeln!(
            out,
            "    {} {} {} {period} value {} in {} {} filed {} report period end {ends}",
            fact.taxonomy, fact.tag, fact.unit, fact.value, fact.accession, fact.form, fact.filed
        );
    }
    out
}

/// The fixture's own facts, written here, are the lines it holds.
fn check_written(case: &str, recorded: &[Fact]) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/fetch")
        .join(case)
        .join("expected");
    let text = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: cannot be read ({e})", path.display()));
    assert!(
        !recorded.is_empty() && text.ends_with(&written(recorded)),
        "{}: its facts are not in the lines this harness writes",
        path.display()
    );
}

/// The recorded pass count as a count. Anything but a whole number above zero
/// is a baseline that does not say what it was taken at, and the measurement
/// refuses it rather than rounding it into one.
fn whole_passes(path: &Path, passes: f64) -> usize {
    if passes < 1.0 || passes.fract() != 0.0 || passes > usize::MAX as f64 {
        panic!("{}: records passes {passes}, which is not a number of passes", path.display());
    }
    passes as usize
}

// ---------------------------------------------------------------------------

#[test]
fn the_stage_stays_inside_its_committed_baseline() {
    // The comparison before what it decides.
    check_comparator();

    let root = benchmarks();
    let [work, cost] = read_numbers(&root.join("thresholds"), ["work", "cost"]);

    let stage = root.join(STAGE);
    let baseline = stage.join("baseline");
    let [allocations, bytes, baseline_cost, passes] =
        read_numbers(&baseline, ["allocations", "bytes", "cost", "passes"]);
    let passes = whole_passes(&baseline, passes);

    let workload = workload(&stage.join("workload"));
    let measured = measure(&workload, passes);

    let mut failures = String::new();
    let mut check = |name: &str, measured: f64, baseline: f64, threshold: f64| {
        if exceeds(measured, baseline, threshold) {
            let _ = writeln!(
                failures,
                "    {name}: {measured}, against a baseline of {baseline} and a \
                 threshold of {threshold}, which allows up to {}",
                baseline * threshold
            );
        }
    };

    check("allocations", measured.allocations as f64, allocations, work);
    check("bytes", measured.bytes as f64, bytes, work);
    check("cost", measured.cost, baseline_cost, cost);

    assert!(
        failures.is_empty(),
        "benchmarks/{STAGE} costs more than its committed baseline allows:\n{failures}\n  \
         this run measured allocations {}, bytes {}, cost {}.\n  \
         whether that is a regression or a baseline that no longer describes the \
         stage is the reader's call, and the baseline changes in the diff that \
         changed what it measures.",
        measured.allocations,
        measured.bytes,
        measured.cost
    );
}
