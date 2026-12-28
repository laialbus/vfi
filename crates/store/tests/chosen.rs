//! What the read of every filer at the periods a function chooses asks and
//! answers, on invented hand-overs. Every company, figure, price and setting
//! here is invented.

use std::cell::{Cell, RefCell};
use std::fs;
use std::num::NonZeroU32;
use std::path::PathBuf;

use rusqlite::Connection;
use vfi_contracts::analyze_store::{
    HandOver, Metric, Notes, Outcome, Premises, Prices, Reason, Reasons, Results, Setting,
};
use vfi_contracts::canonical_concepts::{History, Period};
use vfi_contracts::fetch_analyze::{self, CloseCurrency, Crossing, Splits};
use vfi_store::{Chosen, Found, HeldAt, LocalStore, Periods, Query, Reads, Under, Writes};

const WRITTEN: &str = "2024-04-01T09:30:00Z";

const FIRST: &str = "9999999901";
const SECOND: &str = "9999999902";
const THIRD: &str = "9999999903";
const FOURTH: &str = "9999999904";

/// A directory of the test's own, removed when the test ends however it ends.
/// Named for the process as well, since copies of this crate may run their
/// tests at once on one machine.
struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    fn new(test: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("vfi-store-chosen-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the test's own directory can be made");
        Scratch { dir }
    }

    fn path(&self) -> PathBuf {
        self.dir.join("store.sqlite")
    }

    /// A new store holding `handovers`, each written at the time beside it.
    fn holding(&self, handovers: &[(HandOver, &str)]) -> LocalStore {
        let mut store = LocalStore::create(&self.path()).expect("a store is created");
        for (handover, written) in handovers {
            store
                .write(handover, written)
                .unwrap_or_else(|why| panic!("{} is written: {why}", handover.filer()));
        }
        store
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn instant(at: &str) -> Period {
    Period::Instant { at: at.into() }
}

fn duration(start: &str, end: &str) -> Period {
    Period::Duration {
        start: start.into(),
        end: end.into(),
    }
}

fn year() -> Period {
    duration("2023-01-01", "2023-12-31")
}

fn year_end() -> Period {
    instant("2023-12-31")
}

fn quarter() -> Period {
    duration("2023-10-01", "2023-12-31")
}

fn value(name: &str, figure: &str) -> Metric {
    Metric {
        name: name.into(),
        outcome: Outcome::Value {
            figure: figure.into(),
            notes: Notes::none(),
        },
    }
}

fn declined(name: &str) -> Metric {
    Metric {
        name: name.into(),
        outcome: Outcome::Absent {
            reasons: Reasons::of(
                Reason::declined("the denominator is not above zero".into()),
                Vec::new(),
            ),
        },
    }
}

fn found(figure: &str) -> Found {
    Found::Value {
        figure: figure.into(),
        notes: Vec::new(),
    }
}

fn premises(version: u32, settings: &[(&str, &str)]) -> Premises {
    Premises::under(
        NonZeroU32::new(version).expect("a version above zero"),
        settings
            .iter()
            .map(|(name, value)| Setting {
                name: (*name).into(),
                value: (*value).into(),
            })
            .collect(),
    )
    .expect("each name once")
}

fn plain_premises() -> Premises {
    premises(1, &[])
}

/// A filer with no history, under `premises`, with `prices` and `results`.
fn filer(
    cik: &str,
    premises: Premises,
    prices: Prices,
    results: Vec<(Period, Vec<Metric>)>,
) -> HandOver {
    let results = results
        .into_iter()
        .map(|(period, metrics)| Results::at(period, metrics).expect("each metric once"))
        .collect();
    HandOver::of(
        History::of(cik.into(), Vec::new()),
        prices,
        premises,
        results,
    )
    .expect("each period once")
}

fn plain(cik: &str, results: Vec<(Period, Vec<Metric>)>) -> HandOver {
    filer(cik, plain_premises(), Prices::NotAsked {}, results)
}

/// A crossing for `cik` answering a close at `valuation_date`.
fn priced_at(cik: &str, valuation_date: &str) -> Prices {
    let retrieved_from: Box<str> = "https://prices.example.invalid/".into();
    Prices::Asked {
        crossing: Crossing {
            cik: cik.into(),
            ticker: "EXHD".into(),
            at_valuation_date: fetch_analyze::Answer::Price {
                date_asked: valuation_date.into(),
                trading_date: valuation_date.into(),
                close: "40".into(),
                retrieved_from: retrieved_from.clone(),
            },
            at_earlier_dates: Vec::new(),
            splits: Splits::Listed {
                factors: Vec::new(),
            },
            close_currency: CloseCurrency::Stated {
                code: "USD".into(),
                retrieved_from,
            },
        },
    }
}

fn names(names: &[&str]) -> Vec<Box<str>> {
    names.iter().map(|name| (*name).into()).collect()
}

fn ask(
    store: &LocalStore,
    metrics: &[&str],
    premises: &Premises,
    wanted: &dyn Fn(&[Period]) -> Vec<Period>,
) -> Chosen {
    store
        .chosen(&names(metrics), premises, wanted)
        .unwrap_or_else(|why| panic!("the read is answered: {why}"))
}

fn every(durations: &[Period]) -> Vec<Period> {
    durations.to_vec()
}

fn none(_: &[Period]) -> Vec<Period> {
    Vec::new()
}

fn ciks(chosen: &Chosen) -> Vec<&str> {
    chosen.filers().iter().map(HeldAt::cik).collect()
}

/// Each row of `held` as its period and its cells.
fn rows(held: &HeldAt) -> Vec<(Period, Vec<Found>)> {
    held.rows()
        .iter()
        .map(|row| (row.period().clone(), row.cells().to_vec()))
        .collect()
}

#[test]
fn the_filers_held_under_the_premises_asked_come_back_and_no_other() {
    let scratch = Scratch::new("premises");
    let asked = premises(1, &[("alpha", "1"), ("beta", "2")]);
    let a_year = || vec![(year(), vec![value("net_margin", "0.1")])];
    // Written in an order that is not their CIKs'.
    let store = scratch.holding(&[
        (
            filer(
                FOURTH,
                premises(1, &[("beta", "2"), ("alpha", "1")]),
                priced_at(FOURTH, "2024-03-01"),
                a_year(),
            ),
            "the fourth's time",
        ),
        (
            filer(
                SECOND,
                premises(2, &[("alpha", "1"), ("beta", "2")]),
                Prices::NotAsked {},
                a_year(),
            ),
            "the second's time",
        ),
        (
            filer(FIRST, asked.clone(), Prices::NotAsked {}, a_year()),
            "the first's time",
        ),
        (
            filer(
                THIRD,
                premises(1, &[("alpha", "1"), ("beta", "3")]),
                Prices::NotAsked {},
                a_year(),
            ),
            "the third's time",
        ),
    ]);

    for settings in [
        [("alpha", "1"), ("beta", "2")],
        [("beta", "2"), ("alpha", "1")],
    ] {
        let chosen = ask(&store, &["net_margin"], &premises(1, &settings), &every);
        let held: Vec<(&str, &str, Option<&str>)> = chosen
            .filers()
            .iter()
            .map(|held| (held.cik(), held.written(), held.valuation_date()))
            .collect();
        assert_eq!(
            held,
            [
                (FIRST, "the first's time", None),
                (FOURTH, "the fourth's time", Some("2024-03-01")),
            ]
        );
        for held in chosen.filers() {
            assert_eq!(held.rows().len(), 1);
            assert_eq!(held.rows()[0].cik(), held.cik());
            assert_eq!(*held.rows()[0].premises(), asked);
        }
        assert!(chosen.unheld().is_empty());
    }

    assert_eq!(
        ciks(&ask(
            &store,
            &[],
            &premises(2, &[("alpha", "1"), ("beta", "2")]),
            &none
        )),
        [SECOND]
    );
    assert!(
        ask(&store, &[], &premises(1, &[("alpha", "1")]), &none)
            .filers()
            .is_empty()
    );
    assert!(
        ask(&store, &[], &plain_premises(), &none)
            .filers()
            .is_empty()
    );
}

#[test]
fn every_duration_of_a_filer_is_handed_to_the_function_and_comes_back() {
    let scratch = Scratch::new("durations");
    let half = duration("2023-01-01", "2023-06-30");
    let earlier = duration("2022-01-01", "2022-12-31");
    // Written in an order that is neither's.
    let store = scratch.holding(&[
        (
            plain(
                FIRST,
                vec![
                    (quarter(), vec![value("net_margin", "0.4")]),
                    (year_end(), vec![value("current_ratio", "2")]),
                    (year(), vec![value("net_margin", "0.1")]),
                    (instant("2022-12-31"), vec![]),
                    (earlier.clone(), vec![]),
                    (half.clone(), vec![value("net_margin", "0.2")]),
                ],
            ),
            WRITTEN,
        ),
        (plain(SECOND, vec![(year(), vec![])]), WRITTEN),
    ]);

    let handed: RefCell<Vec<Vec<Period>>> = RefCell::new(Vec::new());
    let chosen = ask(&store, &["net_margin"], &plain_premises(), &|durations| {
        handed.borrow_mut().push(durations.to_vec());
        Vec::new()
    });

    let in_order = vec![earlier, half, year(), quarter()];
    assert_eq!(*handed.borrow(), [in_order.clone(), vec![year()]]);
    assert_eq!(ciks(&chosen), [FIRST, SECOND]);
    assert_eq!(chosen.filers()[0].durations(), in_order);
    assert_eq!(chosen.filers()[1].durations(), [year()]);
    assert!(chosen.filers().iter().all(|held| held.rows().is_empty()));
}

#[test]
fn cells_come_back_at_the_periods_named_and_at_no_other() {
    let scratch = Scratch::new("cells");
    let store = scratch.holding(&[(
        plain(
            FIRST,
            vec![
                (
                    year(),
                    vec![value("net_margin", "0.1"), declined("payout_ratio")],
                ),
                (
                    year_end(),
                    vec![value("current_ratio", "2"), value("debt_to_equity", "0.5")],
                ),
                (
                    quarter(),
                    vec![value("net_margin", "0.4"), value("payout_ratio", "0.9")],
                ),
                (
                    instant("2023-09-30"),
                    vec![value("current_ratio", "7"), value("debt_to_equity", "8")],
                ),
            ],
        ),
        WRITTEN,
    )]);
    let asked = [
        "payout_ratio",
        "current_ratio",
        "net_margin",
        "quick_ratio",
        "net_margin",
    ];
    let absent = Found::Absent {
        shapes: vec!["declined".into()],
    };

    // The instant is named first, and the year twice.
    let chosen = ask(&store, &asked, &plain_premises(), &|_| {
        vec![year_end(), year(), year()]
    });
    let [held] = chosen.filers() else {
        panic!("one filer is held: {chosen:?}");
    };
    assert_eq!(
        rows(held),
        [
            (
                year(),
                vec![
                    absent,
                    Found::NotHeld,
                    found("0.1"),
                    Found::NotHeld,
                    found("0.1")
                ]
            ),
            (
                year_end(),
                vec![
                    Found::NotHeld,
                    found("2"),
                    Found::NotHeld,
                    Found::NotHeld,
                    Found::NotHeld
                ]
            ),
        ]
    );
    assert_eq!(held.durations(), [year(), quarter()]);

    // The same cells a query gives at the same periods.
    let queried = store
        .query(&Query {
            metrics: names(&asked),
            periods: Periods::Ending {
                on: "2023-12-31".into(),
            },
            premises: Under::Premises(plain_premises()),
            ..Query::default()
        })
        .expect("the query answers");
    let of_the_query: Vec<(Period, Vec<Found>)> = queried
        .rows()
        .iter()
        .filter(|row| *row.period() != quarter())
        .map(|row| (row.period().clone(), row.cells().to_vec()))
        .collect();
    assert_eq!(rows(held), of_the_query);

    let quarter_alone = ask(&store, &["net_margin"], &plain_premises(), &|_| {
        vec![quarter()]
    });
    assert_eq!(
        rows(&quarter_alone.filers()[0]),
        [(quarter(), vec![found("0.4")])]
    );

    let no_metric = ask(&store, &[], &plain_premises(), &|_| {
        vec![year(), year_end()]
    });
    assert_eq!(
        rows(&no_metric.filers()[0]),
        [(year(), Vec::new()), (year_end(), Vec::new())]
    );
    assert!(no_metric.unheld().is_empty());
}

#[test]
fn a_filer_with_no_period_comes_back_with_no_duration_and_no_row() {
    let scratch = Scratch::new("no_period");
    let store = scratch.holding(&[
        (plain(FIRST, Vec::new()), WRITTEN),
        (plain(SECOND, vec![(year_end(), vec![])]), WRITTEN),
    ]);

    let handed: RefCell<Vec<Vec<Period>>> = RefCell::new(Vec::new());
    let chosen = ask(&store, &["net_margin"], &plain_premises(), &|durations| {
        handed.borrow_mut().push(durations.to_vec());
        vec![year(), year_end()]
    });

    assert_eq!(*handed.borrow(), [Vec::new(), Vec::new()]);
    assert_eq!(ciks(&chosen), [FIRST, SECOND]);
    assert!(chosen.filers()[0].durations().is_empty());
    assert!(chosen.filers()[0].rows().is_empty());
    assert!(chosen.filers()[1].durations().is_empty());
    assert_eq!(
        rows(&chosen.filers()[1]),
        [(year_end(), vec![Found::NotHeld])]
    );
    assert_eq!(chosen.unheld(), names(&["net_margin"]));
}

#[test]
fn a_function_that_names_no_period_gives_every_filer_and_no_row() {
    let scratch = Scratch::new("names_none");
    let store = scratch.holding(&[
        (
            plain(FIRST, vec![(year(), vec![value("net_margin", "0.1")])]),
            WRITTEN,
        ),
        (
            plain(SECOND, vec![(year(), vec![value("net_margin", "0.2")])]),
            WRITTEN,
        ),
    ]);

    let chosen = ask(&store, &["net_margin"], &plain_premises(), &none);

    assert_eq!(ciks(&chosen), [FIRST, SECOND]);
    for held in chosen.filers() {
        assert_eq!(held.durations(), [year()]);
        assert!(held.rows().is_empty());
    }
    assert!(chosen.unheld().is_empty(), "a row not chosen holds it");
}

#[test]
fn a_period_named_that_the_filer_does_not_hold_has_no_row() {
    let scratch = Scratch::new("not_held");
    let store = scratch.holding(&[
        (
            plain(
                FIRST,
                vec![
                    (year(), vec![value("net_margin", "0.1")]),
                    (year_end(), vec![value("current_ratio", "2")]),
                ],
            ),
            WRITTEN,
        ),
        (
            plain(
                SECOND,
                vec![
                    (quarter(), vec![value("net_margin", "0.2")]),
                    (instant("2023-09-30"), vec![value("current_ratio", "3")]),
                ],
            ),
            WRITTEN,
        ),
    ]);

    // Each filer is asked at the other's periods as well as its own, at a
    // duration and an instant neither holds, and at an instant on the day a
    // duration of the second's starts.
    let chosen = ask(
        &store,
        &["net_margin", "current_ratio"],
        &plain_premises(),
        &|_| {
            vec![
                year(),
                year_end(),
                quarter(),
                instant("2023-09-30"),
                duration("2021-01-01", "2021-12-31"),
                instant("2021-12-31"),
                instant("2023-10-01"),
            ]
        },
    );

    assert_eq!(
        rows(&chosen.filers()[0]),
        [
            (year(), vec![found("0.1"), Found::NotHeld]),
            (year_end(), vec![Found::NotHeld, found("2")]),
        ]
    );
    assert_eq!(
        rows(&chosen.filers()[1]),
        [
            (quarter(), vec![found("0.2"), Found::NotHeld]),
            (instant("2023-09-30"), vec![Found::NotHeld, found("3")]),
        ]
    );
}

#[test]
fn a_metric_no_row_of_those_filers_holds_is_named() {
    let scratch = Scratch::new("unheld");
    let store = scratch.holding(&[
        (
            plain(
                FIRST,
                vec![
                    (year(), vec![value("net_margin", "0.1")]),
                    (quarter(), vec![declined("payout_ratio")]),
                    (year_end(), vec![value("current_ratio", "2")]),
                ],
            ),
            WRITTEN,
        ),
        (
            filer(
                SECOND,
                premises(2, &[]),
                Prices::NotAsked {},
                vec![(year(), vec![value("return_on_equity", "0.3")])],
            ),
            WRITTEN,
        ),
    ]);
    let asked = [
        "return_on_equity",
        "quick_ratio",
        "payout_ratio",
        "net_margin",
        "quick_ratio",
        "current_ratio",
        "earnings_yield",
    ];
    // No stored row holds two of them, and only a filer under other premises
    // holds a third.
    let unheld = names(&["earnings_yield", "quick_ratio", "return_on_equity"]);

    let at_the_year = ask(&store, &asked, &plain_premises(), &|_| vec![year()]);
    assert_eq!(at_the_year.unheld(), unheld);
    let at_none = ask(&store, &asked, &plain_premises(), &none);
    assert_eq!(at_none.unheld(), unheld);

    let under_the_other = ask(&store, &asked, &premises(2, &[]), &every);
    assert_eq!(
        under_the_other.unheld(),
        names(&[
            "current_ratio",
            "earnings_yield",
            "net_margin",
            "payout_ratio",
            "quick_ratio"
        ])
    );

    // Store-wide, as a query names them.
    let queried = store
        .query(&Query {
            metrics: names(&asked),
            ..Query::default()
        })
        .expect("the query answers");
    assert_eq!(queried.unheld(), names(&["earnings_yield", "quick_ratio"]));

    let of_no_filer = ask(&store, &asked, &premises(3, &[]), &every);
    assert!(of_no_filer.filers().is_empty());
    assert_eq!(
        of_no_filer.unheld(),
        names(&[
            "current_ratio",
            "earnings_yield",
            "net_margin",
            "payout_ratio",
            "quick_ratio",
            "return_on_equity"
        ])
    );
}

/// The read is one transaction: a filer written while the function is asked
/// is not in the answer, and neither is its row at a filer already listed.
#[test]
fn the_filers_and_their_rows_are_of_one_moment() {
    let scratch = Scratch::new("one_moment");
    let before = |cik: &str| {
        plain(
            cik,
            vec![
                (year(), vec![value("net_margin", "0.1")]),
                (year_end(), vec![value("current_ratio", "2")]),
            ],
        )
    };
    let store = scratch.holding(&[(before(FIRST), "before"), (before(SECOND), "before")]);
    let writer = RefCell::new(LocalStore::open(&scratch.path()).expect("a second handle opens"));
    let written = Cell::new(false);

    let asked = ["net_margin", "current_ratio"];
    let both = |_: &[Period]| vec![year(), year_end()];
    let chosen = ask(&store, &asked, &plain_premises(), &|durations| {
        if !written.replace(true) {
            let mut writer = writer.borrow_mut();
            let after = plain(SECOND, vec![(quarter(), vec![value("net_margin", "0.9")])]);
            writer
                .write(&after, "after")
                .expect("the second is rewritten");
            writer
                .write(&before(THIRD), "after")
                .expect("a third is written");
            writer.remove(FIRST).expect("the first is removed");
        }
        both(durations)
    });

    assert!(written.get());
    assert_eq!(ciks(&chosen), [FIRST, SECOND]);
    for held in chosen.filers() {
        assert_eq!(held.written(), "before");
        assert_eq!(held.durations(), [year()]);
        assert_eq!(
            rows(held),
            [
                (year(), vec![found("0.1"), Found::NotHeld]),
                (year_end(), vec![Found::NotHeld, found("2")]),
            ]
        );
    }

    let after = ask(&store, &asked, &plain_premises(), &|durations| {
        every(durations)
    });
    assert_eq!(ciks(&after), [SECOND, THIRD]);
    assert_eq!(after.filers()[0].written(), "after");
    assert_eq!(
        rows(&after.filers()[0]),
        [(quarter(), vec![found("0.9"), Found::NotHeld])]
    );
}

/// A read transaction left open would hold the log: SQLite's checkpoint
/// cannot truncate the write-ahead log past a reader's snapshot.
#[test]
fn no_read_transaction_stays_open_after_the_read() {
    let scratch = Scratch::new("no_transaction_stays_open");
    let a_year = |cik: &str| plain(cik, vec![(year(), vec![value("net_margin", "1")])]);
    let mut writer = scratch.holding(&[(a_year(FIRST), WRITTEN)]);
    let reader = LocalStore::open(&scratch.path()).expect("a second handle opens");
    assert_eq!(
        ask(&reader, &["net_margin"], &plain_premises(), &every)
            .filers()
            .len(),
        1
    );

    writer
        .write(&a_year(SECOND), WRITTEN)
        .expect("a second filer is written");
    let (busy, _, _): (i64, i64, i64) = Connection::open(scratch.path())
        .expect("the file opens")
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .expect("the checkpoint runs");
    assert_eq!(busy, 0, "a reader held the log after its read returned");
    assert_eq!(
        ask(&reader, &["net_margin"], &plain_premises(), &every)
            .filers()
            .len(),
        2
    );
}
