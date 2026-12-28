//! The benchmark harness for the store stage.
//!
//! The workload and the numbers it must stay inside live under
//! `benchmarks/store/`, as data: `workload` states the size of an invented
//! corpus, and `baseline` is what the queries over it cost when the baseline
//! was taken, and at how many passes. The thresholds are
//! `benchmarks/thresholds`, shared by every stage. This file builds the corpus
//! and measures, and writes none of those.
//!
//! What is measured, and why neither number is a wall clock, is
//! `crates/normalize/tests/bench.rs`'s header, which this harness follows
//! measure for measure: counted work, the allocations and bytes the queries
//! ask of the Rust allocator, and cost, the queries' time as a multiple of the
//! plainest copy of the characters their answers hold, measured in the same
//! run. `cargo test` does not select it (`test = false` in the manifest), and
//! `scripts/gates.sh` runs it by name, in release.
//!
//! ## What the count cannot see
//!
//! SQLite is C, and allocates through its own allocator, not Rust's. So the
//! count holds the work of reading rows into an answer, and not the work
//! SQLite does to find them. A query that came to scan every cell where it
//! used an index, and returned the same rows, would show only in cost, whose
//! threshold is wide.
//!
//! ## The corpus
//!
//! Invented, and built through `Writes` into a store in a temporary
//! directory before anything is measured. Every filer, figure and reason in
//! it is generated from a constant, so it is the same on every run: no clock
//! and no source of randomness seeds it. The number of filers and of years is
//! the workload's. Each filer holds, at each of its years, a duration and the
//! instant it ends on, and at each period six metrics, some absent and one
//! not held in the earliest years, as a metric added later reads.
//!
//! ## The queries
//!
//! - **A read at every period:** five metrics named, with no condition, so
//!   every row of the corpus comes back. No ranking asks it: a ranking reads
//!   through `Reads::chosen`, which `crates/corpus/tests/bench.rs` measures.
//! - **A screen:** every row with debt to equity under one half, the lowest
//!   first.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fmt::Write as _;
use std::fs;
use std::hint::black_box;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use vfi_contracts::analyze_store::{
    HandOver, Metric, Notes, Outcome, Premises, Prices, Reason, Reasons, Results, Setting,
};
use vfi_contracts::canonical_concepts::{History, Period};
use vfi_store::{
    Answer, Bound, Condition, Direction, Found, LocalStore, Order, Query, Reads, Writes,
};

/// `benchmarks/<stage>/` is this harness's half of `benchmarks/`, and it is
/// what scripts/gates.sh reads to decide which harnesses to run.
const STAGE: &str = "store";

/// A timing is the smallest of this many runs, on both halves of the ratio,
/// for the reason normalize's harness gives.
const REPETITIONS: usize = 9;

/// The time of every write, as the caller states it.
const WRITTEN: &str = "2024-04-01T09:30:00Z";

/// The year the latest period of every filer ends in.
const LATEST: usize = 2024;

/// The seed of every generated figure.
const SEED: u64 = 0x5646_4953;

/// The metrics the read at every period asks.
const RANKED: [&str; 5] = [
    "net_margin",
    "return_on_equity",
    "debt_to_equity",
    "payout_ratio",
    "earnings_yield",
];

/// Held at every period beside the ranked, and never asked.
const UNASKED: &str = "current_ratio";

#[derive(Clone, Copy)]
struct Measured {
    allocations: u64,
    bytes: u64,
    cost: f64,
}

// ---------------------------------------------------------------------------
// Counting what the queries allocate, as normalize's harness counts
// ---------------------------------------------------------------------------

thread_local! {
    static COUNTED: Cell<Option<(u64, u64)>> = const { Cell::new(None) };
}

struct Counting;

impl Counting {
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
    COUNTED
        .with(|counted| counted.replace(None))
        .unwrap_or((0, 0))
}

// ---------------------------------------------------------------------------
// The corpus
// ---------------------------------------------------------------------------

/// SplitMix64, from Steele, Lea and Flood, "Fast splittable pseudorandom
/// number generators" (OOPSLA 2014), seeded with `SEED`.
struct Generated(u64);

impl Generated {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    /// A figure of one to 34 significant digits, mostly near one, as ratios
    /// are, and now and then below zero or far from one.
    fn figure(&mut self) -> String {
        let count = 1 + self.below(34) as usize;
        let mut digits: String = (0..count)
            .map(|_| char::from(b'0' + self.below(10) as u8))
            .collect();
        let first = char::from(b'1' + self.below(9) as u8).to_string();
        digits.replace_range(0..1, &first);
        let sign = if self.below(8) == 0 { "-" } else { "" };
        match self.below(16) {
            0 => format!("{sign}{digits}"),
            1 => format!("{sign}0.0000000{digits}"),
            _ => {
                let (whole, fraction) = digits.split_at(1);
                if fraction.is_empty() {
                    format!("{sign}0.{whole}")
                } else {
                    format!("{sign}0.{whole}{fraction}")
                }
            }
        }
    }
}

fn value(name: &str, figure: String) -> Metric {
    Metric {
        name: name.into(),
        outcome: Outcome::Value {
            figure: figure.into(),
            notes: Notes::none(),
        },
    }
}

fn absent(name: &str, reason: Reason) -> Metric {
    Metric {
        name: name.into(),
        outcome: Outcome::Absent {
            reasons: Reasons::of(reason, Vec::new()),
        },
    }
}

/// The `at`th filer of the corpus, holding `years` years, fewer for some.
fn invented(at: usize, years: usize, generated: &mut Generated) -> HandOver {
    let cik = format!("99{at:08}");
    let held = years - at % 3;
    let mut results = Vec::with_capacity(held * 2);
    for year in LATEST + 1 - held..=LATEST {
        let periods = [
            Period::Duration {
                start: format!("{year}-01-01").into(),
                end: format!("{year}-12-31").into(),
            },
            Period::Instant {
                at: format!("{year}-12-31").into(),
            },
        ];
        for period in periods {
            let mut metrics: Vec<Metric> = Vec::with_capacity(RANKED.len() + 1);
            for name in RANKED {
                let metric = match (name, generated.below(12)) {
                    ("earnings_yield", _) => absent(
                        name,
                        Reason::not_asked(&Prices::NotAsked {}).expect("no price is asked"),
                    ),
                    ("payout_ratio", _) if year + 3 <= LATEST && at % 4 == 0 => continue,
                    (_, 0) => absent(
                        name,
                        Reason::declined("the denominator is not above zero".into()),
                    ),
                    _ => value(name, generated.figure()),
                };
                metrics.push(metric);
            }
            metrics.push(value(UNASKED, generated.figure()));
            results.push(Results::at(period, metrics).expect("each metric once"));
        }
    }
    let premises = Premises::under(
        NonZeroU32::MIN,
        vec![Setting {
            name: "discounted_cash_flow_discount_rate".into(),
            value: if at % 2 == 0 { "0.1" } else { "0.12" }.into(),
        }],
    )
    .expect("one setting");
    HandOver::of(
        History::of(cik.into(), Vec::new()),
        Prices::NotAsked {},
        premises,
        results,
    )
    .expect("each period once")
}

/// A store in a directory of its own, removed when the measurement ends
/// however it ends.
struct Corpus {
    dir: PathBuf,
    store: LocalStore,
    periods: usize,
}

impl Corpus {
    fn built(filers: usize, years: usize) -> Self {
        let dir = std::env::temp_dir().join(format!("vfi-store-bench-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the corpus's own directory can be made");
        let mut store = LocalStore::create(&dir.join("store.sqlite")).expect("a store is created");
        let mut generated = Generated(SEED);
        let mut periods = 0;
        for at in 0..filers {
            let handover = invented(at, years, &mut generated);
            periods += handover.results().len();
            store
                .write(&handover, WRITTEN)
                .unwrap_or_else(|why| panic!("the corpus's filer {at} is written: {why}"));
        }
        Corpus {
            dir,
            store,
            periods,
        }
    }
}

impl Drop for Corpus {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn queries() -> [Query; 2] {
    [
        Query {
            metrics: RANKED.iter().map(|name| (*name).into()).collect(),
            ..Query::default()
        },
        Query {
            metrics: vec!["debt_to_equity".into()],
            conditions: vec![Condition::Within {
                metric: "debt_to_equity".into(),
                lower: None,
                upper: Some(Bound {
                    figure: "0.5".into(),
                    inclusive: false,
                }),
            }],
            order: Some(Order {
                metric: "debt_to_equity".into(),
                direction: Direction::Up,
            }),
            ..Query::default()
        },
    ]
}

// ---------------------------------------------------------------------------
// The measurement
// ---------------------------------------------------------------------------

fn subject(store: &LocalStore, queries: &[Query], passes: usize, answers: &mut Vec<Answer>) {
    for _ in 0..passes {
        answers.clear();
        for query in queries {
            let answer = black_box(store)
                .query(black_box(query))
                .unwrap_or_else(|why| panic!("the workload's query is answered: {why}"));
            answers.push(answer);
        }
        black_box(&mut *answers);
    }
}

fn reference(published: &str, passes: usize, out: &mut String) {
    for _ in 0..passes {
        out.clear();
        out.push_str(black_box(published));
        black_box(&mut *out);
    }
}

/// The characters the answers hold: each row's CIK, its period's dates and
/// each cell's figure or reason shapes. This is what the reference copies.
fn published(answers: &[Answer]) -> String {
    let mut text = String::new();
    for answer in answers {
        for row in answer.rows().iter().chain(answer.apart()) {
            text.push_str(row.cik());
            match row.period() {
                Period::Instant { at } => text.push_str(at),
                Period::Duration { start, end } => {
                    text.push_str(start);
                    text.push_str(end);
                }
            }
            for cell in row.cells() {
                match cell {
                    Found::Value { figure, notes } => {
                        text.push_str(figure);
                        notes.iter().for_each(|shape| text.push_str(shape));
                    }
                    Found::Absent { shapes } => {
                        shapes.iter().for_each(|shape| text.push_str(shape))
                    }
                    Found::NotHeld => {}
                }
            }
        }
    }
    text
}

fn measure(store: &LocalStore, queries: &[Query], passes: usize, published: &str) -> Measured {
    let mut answers = Vec::with_capacity(queries.len());
    let (allocations, bytes) = counting(|| subject(store, queries, passes, &mut answers));
    black_box(&answers);
    drop(answers);

    let mut answers = Vec::with_capacity(queries.len());
    let mut copied = String::new();
    subject(store, queries, passes, &mut answers);
    reference(published, passes, &mut copied);

    let mut stage = Duration::MAX;
    let mut copy = Duration::MAX;
    for _ in 0..REPETITIONS {
        let start = Instant::now();
        subject(store, queries, passes, &mut answers);
        stage = stage.min(start.elapsed());

        let start = Instant::now();
        reference(published, passes, &mut copied);
        copy = copy.min(start.elapsed());
    }
    assert!(
        !copy.is_zero(),
        "the reference copy measured no time at all, so there is nothing to \
         divide by; the workload is too small for this machine's clock"
    );
    Measured {
        allocations,
        bytes,
        cost: stage.as_secs_f64() / copy.as_secs_f64(),
    }
}

// ---------------------------------------------------------------------------
// The comparison, and the cases that hold it to its own rule
// ---------------------------------------------------------------------------

fn exceeds(measured: f64, baseline: f64, threshold: f64) -> bool {
    measured > baseline * threshold
}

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
            let verdict = if caught {
                "lets it through"
            } else {
                "catches it"
            };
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

/// The numbers a committed file records, in the order asked for, refusing
/// every way the file can be wrong, as normalize's harness does.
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
            panic!(
                "{}: line {number} records {key} without a number",
                path.display()
            );
        };
        if fields.next().is_some() {
            panic!(
                "{}: line {number} carries more than a name and a number",
                path.display()
            );
        }

        let Some(slot) = wanted.iter().position(|name| *name == key) else {
            panic!(
                "{}: line {number} names {key}, and this file records {wanted:?}",
                path.display()
            );
        };
        let value: f64 = value.parse().unwrap_or_else(|e| {
            panic!(
                "{}: line {number} records no number for {key} ({e})",
                path.display()
            )
        });
        if !value.is_finite() {
            panic!(
                "{}: line {number} records {key} as a number nothing can be compared against",
                path.display()
            );
        }
        if found[slot].is_some() {
            panic!(
                "{}: records {key} twice, and one of the two is not the one in force",
                path.display()
            );
        }
        found[slot] = Some(value);
    }

    let mut numbers = [0.0; N];
    for (slot, value) in found.iter().enumerate() {
        numbers[slot] = value.unwrap_or_else(|| {
            panic!(
                "{}: records no {}, so there is nothing to check against",
                path.display(),
                wanted[slot]
            )
        });
    }
    numbers
}

/// A recorded number as a count. Anything but a whole number of at least
/// `least` is refused rather than rounded into one.
fn whole(path: &Path, name: &str, number: f64, least: f64) -> usize {
    if number < least || number.fract() != 0.0 || number > usize::MAX as f64 {
        panic!(
            "{}: records {name} {number}, which is not a count it can be",
            path.display()
        );
    }
    number as usize
}

// ---------------------------------------------------------------------------

#[test]
fn the_stage_stays_inside_its_committed_baseline() {
    check_comparator();

    let root = benchmarks();
    let [work, cost] = read_numbers(&root.join("thresholds"), ["work", "cost"]);

    let stage = root.join(STAGE);
    let baseline = stage.join("baseline");
    let [allocations, bytes, baseline_cost, passes] =
        read_numbers(&baseline, ["allocations", "bytes", "cost", "passes"]);
    let passes = whole(&baseline, "passes", passes, 1.0);
    let workload = stage.join("workload");
    let [filers, years] = read_numbers(&workload, ["filers", "years"]);
    let filers = whole(&workload, "filers", filers, 1.0);
    // Some filers hold two years fewer than the workload states.
    let years = whole(&workload, "years", years, 3.0);

    let corpus = Corpus::built(filers, years);
    let queries = queries();
    let mut answers = Vec::new();
    subject(&corpus.store, &queries, 1, &mut answers);
    assert_eq!(
        answers[0].rows().len(),
        corpus.periods,
        "the read at every period does not answer every period of the corpus"
    );
    assert!(
        answers[0].unheld().is_empty(),
        "the corpus does not hold every metric the read at every period asks"
    );
    assert!(
        !answers[1].rows().is_empty(),
        "the screen matched nothing, so its order is measured over nothing"
    );
    let published = published(&answers);
    drop(answers);

    let measured = measure(&corpus.store, &queries, passes, &published);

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

    check(
        "allocations",
        measured.allocations as f64,
        allocations,
        work,
    );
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
