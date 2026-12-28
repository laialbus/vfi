//! The benchmark harness for the ranking, measured through its caller,
//! `vfi_corpus::rank_stored`, as "Ruled: the ranking is measured through its
//! caller" in `sessions/2026-12-17-decider-7.md` places it.
//!
//! The workload and the numbers it must stay inside live under
//! `benchmarks/corpus/`, as data: `workload` states the size of an invented
//! corpus, and `baseline` is what one ranking over it cost when the baseline
//! was taken, and at how many passes. The thresholds are
//! `benchmarks/thresholds`, shared by every stage. This file builds the corpus
//! and measures, and writes none of those.
//!
//! What is measured, and why neither number is a wall clock, is
//! `crates/normalize/tests/bench.rs`'s header, which this harness follows
//! measure for measure: counted work, the allocations and bytes a ranking asks
//! of the Rust allocator, and cost, the ranking's time as a multiple of the
//! plainest copy of the characters its answer holds, measured in the same run.
//! A ranking is store's read and the scoring together: `Reads::chosen` gives
//! each filer with the dates of every duration it holds and its cells at the
//! two periods read, its latest year and the instant that year ends on, and
//! `vfi_analyze::rank::rank_read` scores those rows. `cargo test` does
//! not select it (`test = false` in the manifest), and `scripts/gates.sh` runs
//! it by name, in release.
//!
//! ## What the count cannot see
//!
//! SQLite is C, and allocates through its own allocator, not Rust's. So the
//! count holds the work of reading rows into an answer, and not the work
//! SQLite does to find them: a query that came to scan where it used an index
//! shows only in cost. Nor does it see work that allocates nothing: more
//! comparisons in the sort that places the companies, or a share computed
//! twice where its numbers fit the buffers already held, show only in cost,
//! whose threshold is wide.
//!
//! ## The corpus
//!
//! Invented, and built through `Writes` into a store in a temporary directory
//! before anything is measured. Every filer and figure in it is generated from
//! a constant, so it is the same on every run: no clock and no source of
//! randomness seeds it. The number of filers, and how many periods they hold,
//! are the workload's: the spread
//! `docs/adr/what-a-ranking-over-the-whole-corpus-costs-and-what-the-landing-view-is-handed.md`
//! records of a real pass's store. Every filer is held under the one set of
//! premises the ranking asks, with an empty history. Its periods run back from
//! the end of `LATEST`, and are for each calendar year the year, its quarters,
//! half and nine months, and the instants they end on, so that most durations
//! are no year. At each period stand the ranked metrics stated there, some
//! absent, and one metric beside them that is never asked.
//!
//! No year is of 52 or 53 weeks and none overlaps another. The benchmark
//! compares no answer, so a year test that answered wrongly is the tests' to
//! catch.
//!
//! ## The ranking
//!
//! Five criteria: return on assets, liabilities to assets and the current
//! ratio, at the directions and weights `vfi_analyze::settings::default_composite`
//! gives them, and two of the metrics the returns record made usable, return
//! on equity and sustainable growth. Three are read at the year and two at its
//! end, so both rows a company is read at are read. No screen and no price.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::fmt::Write as _;
use std::fs;
use std::hint::black_box;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use vfi_analyze::rank::{Answer, Better, Criterion, Order, Ranking, Request, Struck, Why};
use vfi_contracts::analyze_store::{
    HandOver, Metric, Notes, Outcome, Premises, Prices, Reason, Reasons, Results, Setting,
};
use vfi_contracts::canonical_concepts::{History, Period};
use vfi_corpus::rank_stored;
use vfi_store::{LocalStore, Writes};

/// `benchmarks/<stage>/` is this harness's half of `benchmarks/`, and it is
/// what scripts/gates.sh reads to decide which harnesses to run.
const STAGE: &str = "corpus";

/// A timing is the smallest of this many runs, on both halves of the ratio,
/// for the reason normalize's harness gives.
const REPETITIONS: usize = 9;

/// The time of every write, as the caller states it.
const WRITTEN: &str = "2025-04-01T09:30:00Z";

/// The year the latest period of every filer ends in.
const LATEST: usize = 2024;

/// The periods of one calendar year in the order a filer holds them, the
/// first and last day of a duration and the day alone of an instant.
const OF_A_YEAR: [(Option<&str>, &str); 11] = [
    (Some("01-01"), "12-31"),
    (None, "12-31"),
    (Some("10-01"), "12-31"),
    (Some("01-01"), "09-30"),
    (Some("07-01"), "09-30"),
    (None, "09-30"),
    (Some("01-01"), "06-30"),
    (Some("04-01"), "06-30"),
    (None, "06-30"),
    (Some("01-01"), "03-31"),
    (None, "03-31"),
];

/// Each count of periods the workload states by the share of its filers that
/// hold fewer, and that share in hundredths.
const SHARES: [(&str, usize); 5] = [
    ("quarter_under", 25),
    ("half_under", 50),
    ("three_quarters_under", 75),
    ("ninety_hundredths_under", 90),
    ("ninety_nine_hundredths_under", 99),
];

/// The date the ranking is made at: every filer's latest year is in date.
const AS_OF: &str = "2025-06-30";

/// The seed of every generated figure.
const SEED: u64 = 0x5646_4952;

/// Each criterion: its metric, whether it is stated at an instant, which
/// figure is better, and its weight.
const CRITERIA: [(&str, bool, Better, &str); 5] = [
    ("return_on_assets", false, Better::Higher, "2"),
    ("liabilities_to_assets", true, Better::Lower, "1"),
    ("current_ratio", true, Better::Higher, "1"),
    ("return_on_equity", false, Better::Higher, "1"),
    (
        "sustainable_growth_on_common_equity",
        false,
        Better::Higher,
        "1",
    ),
];

/// Held beside the ranked, at the year and at its end, and never asked.
const UNASKED: [(&str, bool); 2] = [("net_margin", false), ("debt_to_equity", true)];

#[derive(Clone, Copy)]
struct Measured {
    allocations: u64,
    bytes: u64,
    cost: f64,
}

// ---------------------------------------------------------------------------
// Counting what the ranking allocates, as normalize's harness counts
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

    /// A figure of one to 34 significant digits, mostly below one, as ratios
    /// and returns are, and now and then below zero or far from one.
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
            _ => format!("{sign}0.{digits}"),
        }
    }
}

/// A figure, or now and then an absence for the reason a ratio over a
/// denominator not above zero has.
fn metric(name: &str, generated: &mut Generated) -> Metric {
    let outcome = if generated.below(12) == 0 {
        Outcome::Absent {
            reasons: Reasons::of(
                Reason::declined("the denominator is not above zero".into()),
                Vec::new(),
            ),
        }
    } else {
        Outcome::Value {
            figure: generated.figure().into(),
            notes: Notes::none(),
        }
    };
    Metric {
        name: name.into(),
        outcome,
    }
}

fn premises() -> Premises {
    Premises::under(
        NonZeroU32::MIN,
        vec![Setting {
            name: "discounted_cash_flow_discount_rate".into(),
            value: "0.1".into(),
        }],
    )
    .expect("one setting")
}

/// How many filers the corpus has, and how many periods each holds.
struct Spread {
    filers: usize,
    /// A filer's place in the corpus and the periods it holds, in order of
    /// both, from the first filer that holds any to the last.
    marks: Vec<(usize, usize)>,
}

impl Spread {
    /// The spread the workload states, refused where a count is not whole, is
    /// below the one before it, or leaves a share no filer.
    fn read(workload: &Path) -> Self {
        let [filers, empty, least, most] = ["filers", "empty", "least", "most"];
        let [quarter, half, three_quarters, ninety, ninety_nine] = SHARES.map(|(name, _)| name);
        let [filers_stated, empty_stated, counts @ ..] = read_numbers(
            workload,
            [
                filers,
                empty,
                least,
                quarter,
                half,
                three_quarters,
                ninety,
                ninety_nine,
                most,
            ],
        );
        let filers = whole(workload, filers, filers_stated, 2.0);
        let empty = whole(workload, empty, empty_stated, 0.0);

        let places = std::iter::once((least, empty))
            .chain(SHARES.map(|(name, hundredths)| (name, filers * hundredths / 100)))
            .chain([(most, filers - 1)]);
        let mut marks: Vec<(usize, usize)> = Vec::new();
        for ((name, place), count) in places.zip(counts) {
            let (after, fewest) = marks
                .last()
                .map_or((None, 1), |(place, periods)| (Some(*place), *periods));
            assert!(
                after.is_none_or(|after| after < place),
                "{}: {filers} filers are too few for {name} to be a share of its own",
                workload.display()
            );
            marks.push((place, whole(workload, name, count, fewest as f64)));
        }
        Spread { filers, marks }
    }

    /// How many periods the `at`th filer holds: none before the first mark,
    /// and between two marks evenly spaced from one's count to the other's,
    /// rounded down.
    fn periods(&self, at: usize) -> usize {
        if at < self.marks[0].0 {
            return 0;
        }
        self.marks
            .windows(2)
            .find(|pair| at <= pair[1].0)
            .map(|pair| {
                let [(from, fewer), (to, more)] = [pair[0], pair[1]];
                fewer + (more - fewer) * (at - from) / (to - from)
            })
            .expect("the last mark is the last filer's")
    }
}

/// The `at`th filer of the corpus, holding the latest `held` periods.
fn invented(at: usize, held: usize, generated: &mut Generated) -> HandOver {
    let cik = format!("99{at:08}");
    let periods = (0..=LATEST)
        .rev()
        .flat_map(|year| OF_A_YEAR.map(|(start, end)| (year, start, end)))
        .take(held);
    let mut results = Vec::with_capacity(held);
    for (year, start, end) in periods {
        let instant = start.is_none();
        let end = format!("{year}-{end}").into();
        let period = match start {
            Some(start) => Period::Duration {
                start: format!("{year}-{start}").into(),
                end,
            },
            None => Period::Instant { at: end },
        };
        let metrics: Vec<Metric> = CRITERIA
            .iter()
            .map(|(name, at_instant, _, _)| (*name, *at_instant))
            .chain(UNASKED)
            .filter(|(_, at_instant)| *at_instant == instant)
            .map(|(name, _)| metric(name, generated))
            .collect();
        results.push(Results::at(period, metrics).expect("each metric once"));
    }
    HandOver::of(
        History::of(cik.into(), Vec::new()),
        Prices::NotAsked {},
        premises(),
        results,
    )
    .expect("each period once")
}

/// A store in a directory of its own, removed when the measurement ends
/// however it ends.
struct Corpus {
    dir: PathBuf,
    store: LocalStore,
}

impl Corpus {
    fn built(spread: &Spread) -> Self {
        let dir = std::env::temp_dir().join(format!("vfi-corpus-bench-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the corpus's own directory can be made");
        let mut store = LocalStore::create(&dir.join("store.sqlite")).expect("a store is created");
        let mut generated = Generated(SEED);
        for at in 0..spread.filers {
            store
                .write(&invented(at, spread.periods(at), &mut generated), WRITTEN)
                .unwrap_or_else(|why| panic!("the corpus's filer {at} is written: {why}"));
        }
        Corpus { dir, store }
    }
}

impl Drop for Corpus {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn request() -> Request {
    Request {
        as_of: AS_OF.into(),
        premises: premises(),
        screen: Vec::new(),
        ranking: Some(Ranking {
            criteria: CRITERIA
                .iter()
                .map(|(metric, _, better, weight)| Criterion {
                    metric: (*metric).into(),
                    better: *better,
                    weight: (*weight).into(),
                })
                .collect(),
            valuation_date: None,
        }),
    }
}

// ---------------------------------------------------------------------------
// The measurement
// ---------------------------------------------------------------------------

/// The ranking, `passes` times. A refusal ends the measurement, so no number
/// taken here is the cost of one.
fn subject(store: &LocalStore, request: &Request, passes: usize, answer: &mut Option<Answer>) {
    for _ in 0..passes {
        let ranked = rank_stored(black_box(store), black_box(request))
            .unwrap_or_else(|why| panic!("the workload's ranking is answered: {why}"));
        *answer = Some(ranked);
        black_box(&mut *answer);
    }
}

fn reference(published: &str, passes: usize, out: &mut String) {
    for _ in 0..passes {
        out.clear();
        out.push_str(black_box(published));
        black_box(&mut *out);
    }
}

/// The characters the answer holds: each scored company's CIK, the dates of
/// its year, its score and each criterion's metric, figure and share; and
/// each company listed apart, with every metric struck and the reasons it
/// was. This is what the reference copies.
fn published(answer: &Answer) -> String {
    let mut text = String::new();
    if let Order::Scored(scored) = &answer.order {
        for scored in scored {
            text.push_str(&scored.company.cik);
            if let Period::Duration { start, end } = &scored.company.year {
                text.push_str(start);
                text.push_str(end);
            }
            text.push_str(&scored.score);
            for placed in &scored.criteria {
                text.push_str(&placed.metric);
                text.push_str(&placed.figure);
                text.push_str(&placed.share);
            }
        }
    }
    for apart in &answer.apart {
        text.push_str(&apart.cik);
        for why in &apart.reasons {
            if let Why::Struck { metric, struck } = why {
                text.push_str(metric);
                if let Struck::Absent { reasons } = struck {
                    reasons.iter().for_each(|reason| text.push_str(reason));
                }
            }
        }
    }
    text
}

fn measure(store: &LocalStore, request: &Request, passes: usize, published: &str) -> Measured {
    let mut answer = None;
    let (allocations, bytes) = counting(|| subject(store, request, passes, &mut answer));
    black_box(&answer);
    drop(answer);

    let mut answer = None;
    let mut copied = String::new();
    subject(store, request, passes, &mut answer);
    reference(published, passes, &mut copied);

    let mut stage = Duration::MAX;
    let mut copy = Duration::MAX;
    for _ in 0..REPETITIONS {
        let start = Instant::now();
        subject(store, request, passes, &mut answer);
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
fn the_ranking_stays_inside_its_committed_baseline() {
    check_comparator();

    let root = benchmarks();
    let [work, cost] = read_numbers(&root.join("thresholds"), ["work", "cost"]);

    let stage = root.join(STAGE);
    let baseline = stage.join("baseline");
    let [allocations, bytes, baseline_cost, passes] =
        read_numbers(&baseline, ["allocations", "bytes", "cost", "passes"]);
    let passes = whole(&baseline, "passes", passes, 1.0);
    let spread = Spread::read(&stage.join("workload"));

    let corpus = Corpus::built(&spread);
    let request = request();
    let mut answer = None;
    subject(&corpus.store, &request, 1, &mut answer);
    let answer = answer.expect("one pass gives an answer");
    let Order::Scored(scored) = &answer.order else {
        panic!(
            "the workload's ranking scores no companies: {:?}",
            answer.order
        );
    };
    assert!(
        !scored.is_empty(),
        "the workload's ranking scores no company, so it would measure nothing \
         but the companies listed apart"
    );
    assert_eq!(
        scored.len() + answer.apart.len(),
        spread.filers,
        "the workload's ranking does not read every filer the corpus holds"
    );
    let published = published(&answer);
    drop(answer);

    let measured = measure(&corpus.store, &request, passes, &published);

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
