//! The annotation stub: something handed only a store's reads quotes a figure
//! in a sentence it keeps in a file of its own, and the store is as it was.
//! Thrown away once written. Every company, figure and setting here is
//! invented.

use std::error::Error;
use std::fs;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use vfi_contracts::analyze_store::{HandOver, Metric, Outcome, Premises, Prices, Results};
use vfi_contracts::canonical_concepts::{History, Period};
use vfi_store::{Answer, Held, Kept, LocalStore, Query, Reads, Writes};

const WRITTEN: &str = "2024-04-01T09:30:00Z";
const ANNOTATED: &str = "9999999901";
const OTHER: &str = "9999999902";
const METRIC: &str = "net_margin";
const FIGURE: &str = "0.08";

/// Reads `cik` back and keeps, at `at`, a sentence quoting the first figure
/// held for `metric`.
fn annotate(store: &dyn Reads, cik: &str, metric: &str, at: &Path) -> Result<(), Box<dyn Error>> {
    let kept = store.read(cik)?.ok_or("the filer is not held")?;
    let (period, figure) = kept
        .handover()
        .results()
        .iter()
        .find_map(|results| {
            results
                .metrics()
                .iter()
                .find_map(|held| match &held.outcome {
                    Outcome::Value { figure } if &*held.name == metric => {
                        Some((results.period(), figure))
                    }
                    _ => None,
                })
        })
        .ok_or("no figure is held for the metric")?;
    let over = match period {
        Period::Instant { at } => format!("at {at}"),
        Period::Duration { start, end } => format!("from {start} to {end}"),
    };
    fs::write(
        at,
        format!("Invented filer {cik} had {metric} of {figure} {over}.\n"),
    )?;
    Ok(())
}

/// A directory of the test's own, removed when the test ends however it ends.
struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    fn new() -> Self {
        let dir =
            std::env::temp_dir().join(format!("vfi-store-annotation-stub-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the test's own directory can be made");
        Scratch { dir }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn year() -> Period {
    Period::Duration {
        start: "2023-01-01".into(),
        end: "2023-12-31".into(),
    }
}

fn value(name: &str, figure: &str) -> Metric {
    Metric {
        name: name.into(),
        outcome: Outcome::Value {
            figure: figure.into(),
        },
    }
}

fn filer(cik: &str, metrics: Vec<Metric>) -> HandOver {
    HandOver::of(
        History::of(cik.into(), Vec::new()),
        Prices::NotAsked {},
        Premises::under(NonZeroU32::MIN, Vec::new()).expect("no setting twice"),
        vec![Results::at(year(), metrics).expect("each metric once")],
    )
    .expect("each period once")
}

/// Everything the store answers: each filer held, each kept hand-over, and
/// every row.
fn holds(store: &LocalStore) -> (Vec<Held>, Vec<Option<Kept>>, Answer) {
    let held = store.held().expect("the filers held are read");
    let kept: Vec<_> = held
        .iter()
        .map(|filer| store.read(filer.cik()).expect("a held filer is read"))
        .collect();
    let rows = store
        .query(&Query {
            metrics: vec![METRIC.into(), "current_ratio".into()],
            ..Query::default()
        })
        .expect("every row is read");
    (held, kept, rows)
}

#[test]
fn a_reader_quotes_a_figure_elsewhere_and_the_store_is_unchanged() {
    let scratch = Scratch::new();
    let mut store = LocalStore::create(&scratch.dir.join("store.sqlite")).expect("a store");
    store
        .write(
            &filer(
                ANNOTATED,
                vec![value(METRIC, FIGURE), value("current_ratio", "1.5")],
            ),
            WRITTEN,
        )
        .expect("the annotated filer is written");
    store
        .write(&filer(OTHER, vec![value(METRIC, "0.12")]), WRITTEN)
        .expect("the other filer is written");
    let before = holds(&store);
    let comment = scratch.dir.join("comment.txt");

    annotate(&store, ANNOTATED, METRIC, &comment).expect("the comment is kept");

    assert_eq!(
        fs::read_to_string(&comment).expect("the comment is read"),
        format!(
            "Invented filer {ANNOTATED} had {METRIC} of {FIGURE} from 2023-01-01 to 2023-12-31.\n"
        )
    );
    assert_eq!(holds(&store), before);
}
