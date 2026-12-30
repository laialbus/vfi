//! What a store does, on invented hand-overs. Every company, figure and filing
//! here, and in `schema/v2.handover`, is invented.

use std::collections::BTreeSet;
use std::fs;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::time::Duration;

use miniz_oxide::deflate::compress_to_vec;
use miniz_oxide::inflate::decompress_to_vec;
use rusqlite::Connection;
use rusqlite::types::ValueRef;
use vfi_contracts::analyze_store::{
    HandOver, Metric, Note, Notes, Outcome, Premises, Prices, Reason, Reasons, Results, Setting,
};
use vfi_contracts::canonical_concepts::{
    Concept, KeptBeside, Period, Resolution, Row, Rule, SetBy, SourceTag,
};
use vfi_contracts::fetch_analyze::{self, CloseCurrency, Crossing, Splits, Unstated};

use crate::encoding::{self, v2_text};
use crate::local::{DURATIONS, INSTANT, SCHEMA, cells_at};
use crate::{
    Bound, Condition, Direction, Filers, Found, Held, Kept, LocalStore, Order, Periods, Query,
    Reads, Refusal, Under, Unopened, Unread, Unwritten, Writes,
};

const WRITTEN: &str = "2024-04-01T09:30:00Z";
const LATER: &str = "2024-05-01T09:30:00Z";
const OTHER_FILER: &str = "9999999902";

/// A directory of the test's own, removed when the test ends however it ends.
/// Named for the process as well, since copies of this crate may run their
/// tests at once on one machine.
struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("vfi-store-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the test's own directory can be made");
        Scratch { dir }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn store(&self) -> (LocalStore, PathBuf) {
        let path = self.path("store.sqlite");
        let store = LocalStore::create(&path).expect("a store is created where nothing is");
        (store, path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn v2() -> HandOver {
    encoding::decode(&v2_text()).unwrap_or_else(|fault| panic!("v2.handover: {fault}"))
}

fn crossing_of(handover: &HandOver) -> Crossing {
    match handover.prices() {
        Prices::Asked { crossing } => crossing.clone(),
        Prices::NotAsked {} => panic!("v2.handover asks prices"),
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
            notes: Notes::none(),
        },
    }
}

fn noted(name: &str, figure: &str, notes: Vec<Note>) -> Metric {
    Metric {
        name: name.into(),
        outcome: Outcome::Value {
            figure: figure.into(),
            notes: Notes::of(notes).expect("each note once"),
        },
    }
}

/// The row of `handover`'s history over the year.
fn row_of_the_year(handover: &HandOver) -> &Row {
    handover
        .history()
        .periods()
        .iter()
        .find(|row| row.period() == &year())
        .expect("v2.handover holds the year")
}

fn kept_beside(row: &Row, concept: Concept) -> &[KeptBeside] {
    match row.of(concept) {
        Resolution::Value {
            set_by: SetBy::Read { kept_beside, .. },
            ..
        } => kept_beside,
        other => panic!("{concept:?} was not read: {other:?}"),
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

/// v2's history and premises, with `prices`, and results over the year that
/// are `metrics`.
fn beside_v2(prices: Prices, metrics: Vec<Metric>) -> HandOver {
    let v2 = v2();
    let results = Results::at(year(), metrics).expect("each metric once");
    HandOver::of(
        v2.history().clone(),
        prices,
        v2.premises().clone(),
        vec![results],
    )
    .expect("one filer, each period once")
}

/// Another invented filer's hand-over: no history, no price, one value.
fn other_filer() -> HandOver {
    let history = vfi_contracts::canonical_concepts::History::of(OTHER_FILER.into(), Vec::new());
    let premises = Premises::under(NonZeroU32::MIN, Vec::new()).expect("no settings");
    let results = Results::at(year(), vec![value("net_margin", "0.5")]).expect("one metric");
    HandOver::of(history, Prices::NotAsked {}, premises, vec![results]).expect("one filer")
}

fn kept(handover: &HandOver, written: &str) -> Option<Kept> {
    Some(Kept {
        handover: handover.clone(),
        written: written.into(),
    })
}

fn read(store: &LocalStore, cik: &str) -> Option<Kept> {
    store
        .read(cik)
        .unwrap_or_else(|why| panic!("{cik} reads: {why}"))
}

fn held(store: &LocalStore) -> Vec<Held> {
    store
        .held()
        .unwrap_or_else(|why| panic!("the store lists: {why}"))
}

fn write(store: &mut LocalStore, handover: &HandOver, written: &str) {
    store
        .write(handover, written)
        .unwrap_or_else(|why| panic!("{} is written: {why}", handover.filer()));
}

/// Every row of every table, as text, to show a store unchanged.
fn everything(path: &Path) -> Vec<String> {
    let connection = Connection::open(path).expect("the store opens");
    let mut rows = Vec::new();
    for table in ["filer", "period", "cell"] {
        let mut statement = connection
            .prepare(&format!("SELECT * FROM {table} ORDER BY 1, 2"))
            .expect("the table is read");
        let columns = statement.column_count();
        let mut found = statement.query([]).expect("the table is read");
        while let Some(row) = found.next().expect("a row is read") {
            let cells: Vec<String> = (0..columns)
                .map(|at| match row.get_ref(at).expect("a cell is read") {
                    ValueRef::Text(text) => format!("{:?}", String::from_utf8_lossy(text)),
                    other => format!("{other:?}"),
                })
                .collect();
            rows.push(format!("{table}: {}", cells.join(" | ")));
        }
    }
    rows
}

fn raw(path: &Path) -> Connection {
    Connection::open(path).expect("the store opens without the store")
}

#[test]
fn a_new_store_holds_nothing() {
    let scratch = Scratch::new("a_new_store_holds_nothing");
    let (store, _) = scratch.store();
    assert_eq!(held(&store), Vec::new());
    assert_eq!(read(&store, "9999999901"), None);
}

#[test]
fn a_write_read_back_is_equal_to_what_was_written() {
    let scratch = Scratch::new("a_write_read_back_is_equal");
    let (mut store, path) = scratch.store();
    let v2 = v2();
    write(&mut store, &v2, WRITTEN);
    assert_eq!(read(&store, v2.filer()), kept(&v2, WRITTEN));

    let mut sorted = v2.premises().settings().to_vec();
    sorted.sort_by(|one, other| one.name.cmp(&other.name));
    assert_ne!(
        sorted,
        v2.premises().settings(),
        "v2's settings are out of name order"
    );
    assert_eq!(
        held(&store),
        vec![Held {
            cik: v2.filer().into(),
            written: WRITTEN.into(),
            premises: Premises::under(v2.premises().method_version(), sorted)
                .expect("each name once"),
            valuation_date: Some("2024-03-29".into()),
        }]
    );

    drop(store);
    let store = LocalStore::open(&path).expect("the store opens again");
    assert_eq!(read(&store, v2.filer()), kept(&v2, WRITTEN));
}

#[test]
fn figures_kept_beside_and_notes_are_read_back_as_they_were_written() {
    let scratch = Scratch::new("kept_beside_and_notes_read_back");
    let (mut store, path) = scratch.store();
    let v2 = v2();
    write(&mut store, &v2, WRITTEN);
    drop(store);
    let store = LocalStore::open(&path).expect("the store opens again");
    let back = read(&store, v2.filer()).expect("the filer is held");
    assert_eq!(back.handover(), &v2);

    let row = row_of_the_year(back.handover());
    let tag = |tag: &str, currency: Option<&str>| SourceTag {
        taxonomy: "us-gaap".into(),
        tag: tag.into(),
        currency: currency.map(Into::into),
    };
    let beside = |amount: &str, id: &str, source_tags: Vec<SourceTag>| KeptBeside {
        amount: amount.into(),
        source_tags,
        rule: Rule {
            registry: "3".into(),
            id: id.into(),
        },
    };
    assert_eq!(
        kept_beside(row, Concept::NetIncome),
        [beside(
            "91700000",
            "net_income.stand_in",
            vec![tag("NetIncomeLoss", Some("EUR"))]
        )]
    );
    assert_eq!(
        kept_beside(row, Concept::PretaxIncome),
        [beside(
            "-2400000",
            "pretax_income.sum",
            vec![
                tag(
                    "IncomeLossFromContinuingOperationsBeforeIncomeTaxesDomestic",
                    Some("USD")
                ),
                tag(
                    "IncomeLossFromContinuingOperationsBeforeIncomeTaxesForeign",
                    Some("USD")
                ),
            ]
        )]
    );
    assert_eq!(
        kept_beside(row, Concept::DilutedSharesWeightedAverage),
        [
            beside(
                "120000000",
                "diluted_shares_weighted_average.basic",
                vec![tag("WeightedAverageNumberOfSharesOutstandingBasic", None)]
            ),
            beside(
                "121000000",
                "diluted_shares_weighted_average.both",
                vec![tag(
                    "WeightedAverageNumberOfShareOutstandingBasicAndDiluted",
                    None
                )]
            ),
        ]
    );
    assert_eq!(kept_beside(row, Concept::Revenue), []);

    let notes_of = |name: &str| -> Vec<Note> {
        let results = back
            .handover()
            .results()
            .iter()
            .find(|results| results.period() == &year())
            .expect("results over the year");
        let metric = results
            .metrics()
            .iter()
            .find(|metric| &*metric.name == name)
            .unwrap_or_else(|| panic!("{name} is held"));
        match &metric.outcome {
            Outcome::Value { notes, .. } => notes.each().cloned().collect(),
            Outcome::Absent { .. } => panic!("{name} is absent"),
        }
    };
    let other_size = Note::other_size(row, Concept::NetIncome).expect("a figure is beside it");
    let other_sign = Note::other_sign(row, Concept::PretaxIncome).expect("a figure is beside it");
    assert_eq!(notes_of("net_margin"), [other_size.clone()]);
    assert_eq!(
        notes_of("return_on_invested_capital"),
        [other_sign, other_size]
    );
    assert_eq!(notes_of("free_cash_flow_growth"), []);
}

/// The cells of the one row a query over the durations answers, for `metrics`.
fn cells_of_the_year(store: &LocalStore, metrics: &[&str]) -> Vec<Found> {
    let answer = store
        .query(&Query {
            metrics: metrics.iter().map(|name| (*name).into()).collect(),
            periods: Periods::Durations {
                start: None,
                end: None,
            },
            ..Query::default()
        })
        .unwrap_or_else(|why| panic!("the query answers: {why}"));
    match answer.rows() {
        [row] => row.cells().to_vec(),
        rows => panic!("one row was expected: {rows:?}"),
    }
}

#[test]
fn a_query_returns_a_value_with_the_shapes_of_its_notes_each_once() {
    let scratch = Scratch::new("a_query_returns_note_shapes");
    let (mut store, path) = scratch.store();
    let v2 = v2();
    let row = row_of_the_year(&v2);
    let sign = |concept| Note::other_sign(row, concept).expect("a figure is beside it");
    let size = |concept| Note::other_size(row, concept).expect("a figure is beside it");
    let not_asked = Prices::NotAsked {};
    let handover = beside_v2(
        not_asked.clone(),
        vec![
            value("none", "1"),
            noted("one", "2", vec![size(Concept::NetIncome)]),
            noted(
                "one_shape_twice",
                "3",
                vec![size(Concept::NetIncome), size(Concept::PretaxIncome)],
            ),
            noted(
                "both_shapes",
                "4",
                vec![
                    size(Concept::NetIncome),
                    sign(Concept::PretaxIncome),
                    sign(Concept::DilutedSharesWeightedAverage),
                ],
            ),
            absent(
                "absent",
                Reason::not_asked(&not_asked).expect("no price was asked"),
            ),
        ],
    );
    write(&mut store, &handover, WRITTEN);
    assert_eq!(read(&store, handover.filer()), kept(&handover, WRITTEN));

    let found = |figure: &str, notes: &[&str]| Found::Value {
        figure: figure.into(),
        notes: notes.iter().map(|shape| (*shape).into()).collect(),
    };
    assert_eq!(
        cells_of_the_year(
            &store,
            &[
                "none",
                "one",
                "one_shape_twice",
                "both_shapes",
                "absent",
                "one"
            ]
        ),
        vec![
            found("1", &[]),
            found("2", &["stated_otherwise", "stated_otherwise.other_size"]),
            found("3", &["stated_otherwise", "stated_otherwise.other_size"]),
            found(
                "4",
                &[
                    "stated_otherwise",
                    "stated_otherwise.other_sign",
                    "stated_otherwise.other_size"
                ]
            ),
            Found::Absent {
                shapes: vec!["no_price".into(), "no_price.not_asked".into()],
            },
            found("2", &["stated_otherwise", "stated_otherwise.other_size"]),
        ]
    );

    let kept: Vec<(String, Option<String>)> = raw(&path)
        .prepare("SELECT metric, notes FROM cell ORDER BY metric")
        .expect("cells are read")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("cells are read")
        .collect::<Result<_, _>>()
        .expect("cells are read");
    let cell = |metric: &str, notes: Option<&str>| (metric.to_owned(), notes.map(str::to_owned));
    assert_eq!(
        kept,
        vec![
            cell("absent", None),
            cell(
                "both_shapes",
                Some("stated_otherwise stated_otherwise.other_sign stated_otherwise.other_size")
            ),
            cell("none", None),
            cell("one", Some("stated_otherwise stated_otherwise.other_size")),
            cell(
                "one_shape_twice",
                Some("stated_otherwise stated_otherwise.other_size")
            ),
        ]
    );
}

/// A price not asked stands beside no crossing, so no reason a crossing
/// witnesses can stand beside it.
#[test]
fn a_hand_over_with_no_price_asked_is_read_back_equal() {
    let scratch = Scratch::new("no_price_asked");
    let (mut store, _) = scratch.store();
    let not_asked = Prices::NotAsked {};
    let handover = beside_v2(
        not_asked.clone(),
        vec![
            value("net_margin", "0.1527868852459016393442622950819672"),
            absent(
                "price_to_earnings_per_share",
                Reason::not_asked(&not_asked).expect("no price was asked"),
            ),
        ],
    );
    write(&mut store, &handover, WRITTEN);
    assert_eq!(read(&store, handover.filer()), kept(&handover, WRITTEN));
    assert_eq!(held(&store)[0].valuation_date(), None);
}

/// The two columns that hold a contract's word outside the kept hand-over.
#[test]
fn the_prices_and_shape_columns_hold_the_names_the_contracts_crate_offers() {
    let scratch = Scratch::new("columns_hold_the_names_offered");
    let (mut store, path) = scratch.store();
    let mut prices = Vec::new();
    let mut shapes = BTreeSet::new();
    for handover in [
        v2(),
        beside_v2(Prices::NotAsked {}, vec![value("net_margin", "0.2")]),
    ] {
        write(&mut store, &handover, WRITTEN);
        let connection = raw(&path);
        let kept: String = connection
            .query_row("SELECT prices FROM filer", [], |row| row.get(0))
            .expect("the filer's row is read");
        assert_eq!(kept, handover.prices().published_name());
        prices.push(kept);

        for results in handover.results() {
            let (starts, ends) = match results.period() {
                Period::Instant { at } => (None, at),
                Period::Duration { start, end } => (Some(&**start), end),
            };
            let kept: String = connection
                .query_row(
                    "SELECT shape FROM period WHERE starts IS ?1 AND ends = ?2",
                    (starts, &**ends),
                    |row| row.get(0),
                )
                .expect("the period's row is read");
            assert_eq!(kept, results.period().published_name());
            shapes.insert(kept);
        }
    }
    assert_eq!(prices, Prices::PUBLISHED_NAMES);
    assert_eq!(
        shapes,
        Period::PUBLISHED_NAMES
            .iter()
            .map(|name| (*name).to_owned())
            .collect()
    );
}

/// A crossing's split list is listed or absent, never both.
#[test]
fn a_hand_over_whose_split_list_is_absent_is_read_back_equal() {
    let scratch = Scratch::new("split_list_absent");
    let (mut store, _) = scratch.store();
    let crossing = Crossing {
        splits: Splits::Absence {
            reason: fetch_analyze::Reason::Refused { status: 503 },
        },
        ..crossing_of(&v2())
    };
    let reason = Reason::splits_absent(&crossing).expect("the list is absent");
    let handover = beside_v2(
        Prices::Asked { crossing },
        vec![absent("price_to_sales", reason)],
    );
    write(&mut store, &handover, WRITTEN);
    assert_eq!(read(&store, handover.filer()), kept(&handover, WRITTEN));
}

fn unstated(reason: Unstated) -> HandOver {
    let crossing = Crossing {
        close_currency: CloseCurrency::Unstated { reason },
        ..crossing_of(&v2())
    };
    let why = Reason::close_currency_unstated(&crossing).expect("no currency is stated");
    beside_v2(
        Prices::Asked { crossing },
        vec![absent("earnings_yield", why)],
    )
}

/// A crossing states its closes' currency or does not, never both.
#[test]
fn a_hand_over_with_no_row_for_the_ticker_is_read_back_equal() {
    let scratch = Scratch::new("close_currency_no_row");
    let (mut store, _) = scratch.store();
    let handover = unstated(Unstated::NoRow {});
    write(&mut store, &handover, WRITTEN);
    assert_eq!(read(&store, handover.filer()), kept(&handover, WRITTEN));
}

/// Why a crossing states no currency is one reason, never both.
#[test]
fn a_hand_over_whose_rows_disagree_is_read_back_equal() {
    let scratch = Scratch::new("close_currency_rows_disagree");
    let (mut store, _) = scratch.store();
    let handover = unstated(Unstated::RowsDisagree {});
    write(&mut store, &handover, WRITTEN);
    assert_eq!(read(&store, handover.filer()), kept(&handover, WRITTEN));
}

#[test]
fn a_second_write_replaces_every_row_and_a_period_it_lacks_is_gone() {
    let scratch = Scratch::new("a_second_write_replaces");
    let (mut store, path) = scratch.store();
    let v2 = v2();
    write(&mut store, &v2, WRITTEN);
    write(&mut store, &other_filer(), WRITTEN);
    let other_before: Vec<String> = everything(&path)
        .into_iter()
        .filter(|row| row.contains(OTHER_FILER))
        .collect();
    assert_eq!(
        other_before.len(),
        2,
        "another filer's filer and period rows"
    );

    let second = beside_v2(
        Prices::NotAsked {},
        vec![
            value("net_margin", "0.2"),
            value("return_on_equity", "-0.01"),
        ],
    );
    write(&mut store, &second, LATER);
    assert_eq!(read(&store, v2.filer()), kept(&second, LATER));

    let connection = raw(&path);
    let periods: Vec<(String, Option<String>, String)> = connection
        .prepare("SELECT shape, starts, ends FROM period WHERE cik = ?1")
        .expect("periods are read")
        .query_map([v2.filer()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .expect("periods are read")
        .collect::<Result<_, _>>()
        .expect("periods are read");
    assert_eq!(
        periods,
        vec![(
            "duration".to_owned(),
            Some("2023-01-01".to_owned()),
            "2023-12-31".to_owned()
        )],
        "a period the second hand-over lacks still has a row"
    );
    let cells: Vec<(String, Option<String>)> = connection
        .prepare(
            "SELECT metric, figure FROM cell JOIN period ON cell.period = period.id \
             WHERE period.cik = ?1 ORDER BY metric",
        )
        .expect("cells are read")
        .query_map([v2.filer()], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("cells are read")
        .collect::<Result<_, _>>()
        .expect("cells are read");
    assert_eq!(
        cells,
        vec![
            ("net_margin".to_owned(), Some("0.2".to_owned())),
            ("return_on_equity".to_owned(), Some("-0.01".to_owned())),
        ]
    );

    let other_after: Vec<String> = everything(&path)
        .into_iter()
        .filter(|row| row.contains(OTHER_FILER))
        .collect();
    assert_eq!(other_before, other_after, "another filer's rows moved");
    assert_eq!(read(&store, OTHER_FILER), kept(&other_filer(), WRITTEN));
}

#[test]
fn a_write_refused_part_way_changes_nothing() {
    let scratch = Scratch::new("a_write_refused_part_way");
    let (mut store, path) = scratch.store();
    write(&mut store, &v2(), WRITTEN);
    let before = everything(&path);

    let mut metrics: Vec<Metric> = (0..20)
        .map(|at| value(&format!("metric_{at:02}"), "1"))
        .collect();
    metrics.push(value("last", "1e5"));
    let refused = beside_v2(Prices::NotAsked {}, metrics);
    match store.write(&refused, LATER) {
        Err(Unwritten::Refused(Refusal::Figure {
            metric,
            period,
            figure,
        })) => {
            assert_eq!((&*metric, period, &*figure), ("last", year(), "1e5"));
        }
        other => panic!("a figure outside the grammar was not refused: {other:?}"),
    }
    assert_eq!(
        everything(&path),
        before,
        "a refused write changed the store"
    );
    assert_eq!(read(&store, "9999999901"), kept(&v2(), WRITTEN));
}

#[test]
fn a_figure_outside_the_grammar_is_refused_at_write() {
    let scratch = Scratch::new("a_figure_outside_the_grammar");
    let (mut store, path) = scratch.store();
    for figure in ["", "+1", ".5", "5.", "1e5", "1,000", " 1", "NaN"] {
        let handover = beside_v2(Prices::NotAsked {}, vec![value("net_margin", figure)]);
        assert!(
            matches!(store.write(&handover, WRITTEN), Err(Unwritten::Refused(_))),
            "{figure:?} was written"
        );
        assert_eq!(everything(&path), Vec::<String>::new());
    }
}

#[test]
fn a_reader_during_a_write_sees_the_old_filer_whole() {
    let scratch = Scratch::new("a_reader_during_a_write");
    let (mut writer, path) = scratch.store();
    let v2 = v2();
    write(&mut writer, &v2, WRITTEN);
    let reader = LocalStore::open(&path).expect("a second handle opens");
    let before = held(&reader);

    let second = beside_v2(Prices::NotAsked {}, vec![value("net_margin", "0.2")]);
    let mut seen = None;
    writer
        .write_then(&second, LATER, || {
            seen = Some((read(&reader, v2.filer()), held(&reader)));
        })
        .expect("the second write commits");
    assert_eq!(seen, Some((kept(&v2, WRITTEN), before)));
    assert_eq!(read(&reader, v2.filer()), kept(&second, LATER));

    let mut seen = None;
    writer
        .write_then(&other_filer(), LATER, || {
            seen = Some(read(&reader, OTHER_FILER));
        })
        .expect("a new filer's write commits");
    assert_eq!(seen, Some(None), "a filer not yet committed was read");
}

#[test]
fn a_removed_filer_is_gone_and_no_other_moves() {
    let scratch = Scratch::new("a_removed_filer");
    let (mut store, path) = scratch.store();
    write(&mut store, &v2(), WRITTEN);
    write(&mut store, &other_filer(), WRITTEN);
    let others: Vec<String> = everything(&path)
        .into_iter()
        .filter(|row| row.contains(OTHER_FILER))
        .collect();
    assert_eq!(others.len(), 2, "another filer's filer and period rows");

    assert!(store.remove("9999999901").expect("the filer is removed"));
    assert_eq!(read(&store, "9999999901"), None);
    assert_eq!(
        held(&store).iter().map(Held::cik).collect::<Vec<_>>(),
        vec![OTHER_FILER]
    );
    let after = everything(&path);
    assert!(
        after
            .iter()
            .all(|row| row.contains(OTHER_FILER) || row.starts_with("cell")),
        "a row of the removed filer remains: {after:#?}"
    );
    assert_eq!(
        after.iter().filter(|row| row.starts_with("cell")).count(),
        1
    );
    assert_eq!(
        after
            .into_iter()
            .filter(|row| row.contains(OTHER_FILER))
            .collect::<Vec<_>>(),
        others
    );
    assert!(
        !store
            .remove("9999999901")
            .expect("removing again is no failure")
    );
}

#[test]
fn create_refuses_an_existing_path() {
    let scratch = Scratch::new("create_refuses_an_existing_path");
    let file = scratch.path("something");
    fs::write(&file, b"something").expect("the file is written");
    assert!(matches!(LocalStore::create(&file), Err(Unopened::Exists)));
    assert_eq!(fs::read(&file).expect("the file is read"), b"something");

    let (_, store) = scratch.store();
    let before = fs::read(&store).expect("the store is read");
    assert!(matches!(LocalStore::create(&store), Err(Unopened::Exists)));
    assert_eq!(fs::read(&store).expect("the store is read"), before);

    let dir = scratch.path("a directory");
    fs::create_dir(&dir).expect("the directory is made");
    assert!(matches!(LocalStore::create(&dir), Err(Unopened::Exists)));
}

#[test]
fn open_refuses_a_missing_path() {
    let scratch = Scratch::new("open_refuses_a_missing_path");
    let path = scratch.path("nothing here");
    assert!(matches!(LocalStore::open(&path), Err(Unopened::Missing)));
    assert!(!path.exists(), "open made something");
}

#[test]
fn open_refuses_another_schema_version() {
    let scratch = Scratch::new("open_refuses_another_schema_version");
    let (store, path) = scratch.store();
    drop(store);
    for (version, found) in [("3", 3), ("0", 0)] {
        raw(&path)
            .execute_batch(&format!("PRAGMA user_version = {version}"))
            .expect("the version is set");
        let before = fs::read(&path).expect("the store is read");
        match LocalStore::open(&path) {
            Err(Unopened::OtherVersion {
                found: was,
                expected,
            }) => {
                assert_eq!((was, expected), (found, 2));
            }
            Err(other) => panic!("version {version} was refused as {other:?}"),
            Ok(_) => panic!("version {version} was opened"),
        }
        assert_eq!(fs::read(&path).expect("the store is read"), before);
    }
}

fn v1_sql() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/v1.sql");
    fs::read_to_string(&path).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
}

/// The store is made by the bytes that made every store at version 1, and
/// holds a filer, so that what is refused is a store that was in use.
#[test]
fn open_refuses_a_store_made_at_version_1_and_leaves_its_file_as_it_was() {
    let scratch = Scratch::new("open_refuses_a_store_made_at_version_1");
    let path = scratch.path("made-at-version-1.sqlite");
    let made = raw(&path);
    made.execute_batch(&v1_sql()).expect("v1.sql runs");
    made.execute(
        "INSERT INTO filer (cik, written, method_version, settings, prices, handover) \
         VALUES ('9999999901', ?1, 2, '', 'not_asked', ?2)",
        rusqlite::params![WRITTEN, compress_to_vec(b"history \"9999999901\"\n", 6)],
    )
    .expect("a filer is kept");
    drop(made);

    let before = fs::read(&path).expect("the store is read");
    match LocalStore::open(&path) {
        Err(Unopened::OtherVersion { found, expected }) => {
            assert_eq!((found, expected), (1, 2));
        }
        Err(other) => panic!("a store at version 1 was refused as {other:?}"),
        Ok(_) => panic!("a store at version 1 was opened"),
    }
    assert_eq!(fs::read(&path).expect("the store is read"), before);
    let kept: i64 = raw(&path)
        .query_row("SELECT COUNT(*) FROM filer", [], |row| row.get(0))
        .expect("the filer is still read");
    assert_eq!(kept, 1);
}

#[test]
fn open_refuses_a_file_that_is_not_a_store() {
    let scratch = Scratch::new("open_refuses_a_file_that_is_not_a_store");
    let text = scratch.path("text");
    fs::write(&text, "history \"9999999901\"\n".repeat(64)).expect("the file is written");
    let empty = scratch.path("empty");
    fs::write(&empty, b"").expect("the file is written");
    let other = scratch.path("other.sqlite");
    raw(&other)
        .execute_batch("CREATE TABLE filer (cik TEXT); PRAGMA user_version = 2;")
        .expect("another database is made");

    for path in [text, empty, other] {
        let before = fs::read(&path).expect("the file is read");
        assert!(
            matches!(LocalStore::open(&path), Err(Unopened::NotAStore)),
            "{} was not refused as no store",
            path.display()
        );
        assert_eq!(fs::read(&path).expect("the file is read"), before);
    }
}

/// Every table and index, by type and name, with the SQL that made it.
type Objects = Vec<(String, String, Option<String>)>;

/// The schema as SQLite reports it: every table and index, and the schema
/// version and application id in the header.
fn schema_of(connection: &Connection) -> (Objects, i32, i32) {
    let objects = connection
        .prepare("SELECT type, name, sql FROM sqlite_schema ORDER BY name")
        .expect("the schema is read")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .expect("the schema is read")
        .collect::<Result<_, _>>()
        .expect("the schema is read");
    let pragma = |name: &str| -> i32 {
        connection
            .query_row(&format!("PRAGMA {name}"), [], |row| row.get(0))
            .expect("the pragma is read")
    };
    (objects, pragma("user_version"), pragma("application_id"))
}

fn v2_sql() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/v2.sql");
    fs::read_to_string(&path).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
}

#[test]
fn create_runs_exactly_the_bytes_of_v2_sql() {
    assert!(
        SCHEMA == v2_sql(),
        "the schema create runs is not schema/v2.sql"
    );
}

#[test]
fn the_made_file_holds_exactly_the_schema_v2_sql_makes() {
    let scratch = Scratch::new("the_made_file_holds_exactly_the_schema");
    let (store, path) = scratch.store();
    drop(store);

    let made = raw(&path);
    let reference = Connection::open_in_memory().expect("a database in memory");
    reference.execute_batch(&v2_sql()).expect("v2.sql runs");
    let expected = schema_of(&reference);
    assert!(
        expected.0.len() > 3,
        "v2.sql made too little to compare: {expected:?}"
    );
    assert_eq!(schema_of(&made), expected);
    let journal: String = made
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .expect("the journal mode is read");
    assert_eq!(journal, "wal");
    let strict: Vec<String> = made
        .prepare("SELECT name FROM pragma_table_list WHERE schema = 'main' AND strict = 0 AND name NOT LIKE 'sqlite_%'")
        .expect("the tables are read")
        .query_map([], |row| row.get(0))
        .expect("the tables are read")
        .collect::<Result<_, _>>()
        .expect("the tables are read");
    assert_eq!(strict, Vec::<String>::new(), "tables that are not STRICT");
}

/// Writes v2, then puts `tampered` in place of its kept hand-over's text,
/// compressed as a write would.
fn with_kept_text(test: &str, tampered: impl Fn(&str) -> String) -> (Scratch, LocalStore) {
    let scratch = Scratch::new(test);
    let (mut store, path) = scratch.store();
    write(&mut store, &v2(), WRITTEN);
    let connection = raw(&path);
    let blob: Vec<u8> = connection
        .query_row("SELECT handover FROM filer", [], |row| row.get(0))
        .expect("the kept hand-over is read");
    let text = String::from_utf8(decompress_to_vec(&blob).expect("it inflates")).expect("text");
    assert_eq!(text, v2_text(), "the kept hand-over is not v2's encoding");
    let changed = tampered(&text);
    assert_ne!(changed, text, "the tamper changed nothing");
    connection
        .execute(
            "UPDATE filer SET handover = ?1",
            [compress_to_vec(changed.as_bytes(), 6)],
        )
        .expect("the kept hand-over is replaced");
    (scratch, store)
}

fn damaged(store: &LocalStore, test: &str) -> String {
    match store.read("9999999901") {
        Err(Unread::Damaged { cik, what }) => {
            assert_eq!(&*cik, "9999999901");
            what.into()
        }
        other => panic!("{test}: read as {other:?}"),
    }
}

/// Each tamper keeps the reason's shape, so the cells still agree and what
/// fails is the witness alone.
#[test]
fn a_reason_whose_witness_is_missing_reads_as_damaged() {
    for (test, from, to) in [
        (
            "witness_input_unknown",
            "input_unknown depreciation_and_amortization duration",
            "input_unknown revenue duration",
        ),
        (
            "witness_input_not_applicable",
            "input_not_applicable current_assets instant \"2023-12-31\"",
            "input_not_applicable total_assets instant \"2023-12-31\"",
        ),
        (
            "witness_answered_absent",
            "no_price answered_absent \"2022-12-31\"",
            "no_price answered_absent \"2023-12-31\"",
        ),
        (
            "witness_date_not_asked",
            "no_price date_not_asked \"2019-12-31\"",
            "no_price date_not_asked \"2022-12-31\"",
        ),
        (
            "witness_split_within",
            "split_within \"2023-06-15\" \"2:1\"",
            "split_within \"2023-06-15\" \"3:1\"",
        ),
        (
            "witness_currency_differs",
            "currency_differs net_income",
            "currency_differs revenue",
        ),
        (
            "witness_currency_unstated",
            "currency_unstated earnings_per_share_diluted",
            "currency_unstated revenue",
        ),
    ] {
        let (_scratch, store) = with_kept_text(test, |text| {
            assert!(text.contains(from), "{test}: v2.handover holds no {from:?}");
            text.replacen(from, to, 1)
        });
        let what = damaged(&store, test);
        assert!(
            what.contains("witness"),
            "{test}: damaged for another reason: {what}"
        );
    }
}

#[test]
fn a_kept_hand_over_that_does_not_decode_reads_as_damaged() {
    let (_scratch, store) = with_kept_text("kept_does_not_decode", |text| {
        text.replacen("premises 2", "premises 0", 1)
    });
    damaged(&store, "kept_does_not_decode");
}

/// Each tamper leaves the kept hand-over as written, so what fails is the
/// cells' or the filer row's agreement with it.
#[test]
fn a_store_whose_cells_disagree_with_its_kept_hand_over_reads_as_damaged() {
    let other_key = crate::order::key("0.43").expect("a figure");
    for (test, sql) in [
        (
            "cells_figure",
            "UPDATE cell SET figure = '0.43', order_key = ?1 WHERE metric = 'debt_to_equity'",
        ),
        (
            "cells_key",
            "UPDATE cell SET order_key = ?1 WHERE metric = 'net_margin'",
        ),
        (
            "cells_reasons",
            "UPDATE cell SET reasons = 'declined' WHERE metric = 'ebitda' AND ?1 IS NOT NULL",
        ),
        (
            "cells_missing",
            "DELETE FROM cell WHERE metric = 'price_to_book' AND figure IS NULL AND ?1 IS NOT NULL",
        ),
        (
            "cells_extra",
            "INSERT INTO cell (period, metric, figure, order_key) \
             SELECT MIN(id), 'added', '0.43', ?1 FROM period",
        ),
        (
            "cells_period_gone",
            "DELETE FROM cell WHERE period = (SELECT id FROM period WHERE starts IS NOT NULL) \
             AND ?1 IS NOT NULL; DELETE FROM period WHERE starts IS NOT NULL",
        ),
        (
            "cells_method_version",
            "UPDATE filer SET method_version = 3 WHERE ?1 IS NOT NULL",
        ),
        (
            "cells_settings",
            "UPDATE filer SET settings = '' WHERE ?1 IS NOT NULL",
        ),
        (
            "cells_valuation_date",
            "UPDATE filer SET valuation_date = '2024-03-28' WHERE ?1 IS NOT NULL",
        ),
    ] {
        let scratch = Scratch::new(test);
        let (mut store, path) = scratch.store();
        write(&mut store, &v2(), WRITTEN);
        let connection = raw(&path);
        let (first, rest) = sql.split_once("; ").unwrap_or((sql, ""));
        let changed = connection
            .execute(first, [&other_key])
            .unwrap_or_else(|why| panic!("{test}: {why}"));
        assert!(changed > 0, "{test}: the tamper changed nothing");
        if !rest.is_empty() {
            connection
                .execute_batch(rest)
                .unwrap_or_else(|why| panic!("{test}: {why}"));
        }
        let what = damaged(&store, test);
        assert!(!what.contains("witness"), "{test}: {what}");
    }
}

/// Each tamper keeps the note's shape, so the cells still agree and what
/// fails is the witness alone.
#[test]
fn a_note_whose_witness_is_missing_reads_as_damaged() {
    for (test, from, to) in [
        (
            "witness_note_nothing_beside",
            "stated_otherwise other_size net_income duration",
            "stated_otherwise other_size revenue duration",
        ),
        (
            "witness_note_not_read",
            "stated_otherwise other_sign pretax_income duration",
            "stated_otherwise other_sign earnings_per_share_diluted duration",
        ),
        (
            "witness_note_no_such_period",
            "stated_otherwise other_size net_income duration \"2023-01-01\" \"2023-12-31\"",
            "stated_otherwise other_size net_income duration \"2022-01-01\" \"2022-12-31\"",
        ),
    ] {
        let (_scratch, store) = with_kept_text(test, |text| {
            assert!(text.contains(from), "{test}: v2.handover holds no {from:?}");
            text.replacen(from, to, 1)
        });
        let what = damaged(&store, test);
        assert!(
            what.contains("witness"),
            "{test}: damaged for another reason: {what}"
        );
    }
}

/// Each tamper leaves the kept hand-over as written, so what fails is the
/// cells' agreement with its notes.
#[test]
fn a_store_whose_notes_disagree_with_its_kept_hand_over_reads_as_damaged() {
    for (test, sql) in [
        (
            "notes_another_shape",
            "UPDATE cell SET notes = 'stated_otherwise stated_otherwise.other_sign' \
             WHERE metric = 'net_margin'",
        ),
        (
            "notes_one_shape_fewer",
            "UPDATE cell SET notes = 'stated_otherwise stated_otherwise.other_size' \
             WHERE metric = 'return_on_invested_capital'",
        ),
        (
            "notes_gone",
            "UPDATE cell SET notes = NULL WHERE metric = 'net_margin'",
        ),
        (
            "notes_added",
            "UPDATE cell SET notes = 'stated_otherwise stated_otherwise.other_size' \
             WHERE metric = 'free_cash_flow_growth'",
        ),
    ] {
        let scratch = Scratch::new(test);
        let (mut store, path) = scratch.store();
        write(&mut store, &v2(), WRITTEN);
        let changed = raw(&path)
            .execute(sql, [])
            .unwrap_or_else(|why| panic!("{test}: {why}"));
        assert_eq!(
            changed, 1,
            "{test}: the tamper changed another count of cells"
        );
        let what = damaged(&store, test);
        assert!(!what.contains("witness"), "{test}: {what}");
    }
}

/// A cell keeps notes only beside a figure, and never as an empty text, so
/// that one set of notes is kept one way.
#[test]
fn a_cell_holds_no_note_beside_an_absence_and_none_as_an_empty_text() {
    let scratch = Scratch::new("a_cell_holds_no_note_beside_an_absence");
    let (mut store, path) = scratch.store();
    write(&mut store, &v2(), WRITTEN);
    let connection = raw(&path);
    for (what, sql) in [
        (
            "a note beside an absence",
            "UPDATE cell SET notes = 'stated_otherwise' WHERE metric = 'ebitda'",
        ),
        (
            "an empty text of notes",
            "UPDATE cell SET notes = '' WHERE metric = 'free_cash_flow_growth'",
        ),
    ] {
        assert!(connection.execute(sql, []).is_err(), "{what} was kept");
    }
    assert_eq!(read(&store, "9999999901"), kept(&v2(), WRITTEN));
}

#[test]
fn settings_are_kept_in_one_spelling_per_set() {
    let settings = |names: &[&str]| -> Vec<Setting> {
        names
            .iter()
            .map(|name| Setting {
                name: (*name).into(),
                value: "1".into(),
            })
            .collect()
    };
    let one = encoding::encode_settings(&settings(&["b", "a"]));
    assert_eq!(one, encoding::encode_settings(&settings(&["a", "b"])));
    assert_eq!(
        encoding::decode_settings(&one).expect("the settings decode"),
        settings(&["a", "b"])
    );
    assert!(
        encoding::decode_settings("setting \"b\" \"1\"\nsetting \"a\" \"1\"\n").is_err(),
        "settings out of name order decoded"
    );
}

#[test]
fn a_write_while_another_connection_holds_the_write_lock_is_busy_and_changes_nothing() {
    let scratch = Scratch::new("a_write_while_another_holds_the_lock");
    let (mut store, path) = scratch.store();
    write(&mut store, &v2(), WRITTEN);
    store.waiting(Duration::from_millis(50));
    let before = everything(&path);

    let holder = raw(&path);
    holder
        .execute_batch("BEGIN IMMEDIATE")
        .expect("the other connection takes the write lock");
    let second = beside_v2(Prices::NotAsked {}, vec![value("net_margin", "0.2")]);
    assert!(
        matches!(store.write(&second, LATER), Err(Unwritten::Busy)),
        "a write went ahead while another connection held the lock"
    );
    assert!(
        matches!(store.write(&other_filer(), LATER), Err(Unwritten::Busy)),
        "a new filer was written while another connection held the lock"
    );
    assert!(
        matches!(store.remove("9999999901"), Err(Unwritten::Busy)),
        "a filer was removed while another connection held the lock"
    );
    assert_eq!(everything(&path), before, "a busy write changed the store");
    assert_eq!(read(&store, "9999999901"), kept(&v2(), WRITTEN));

    holder
        .execute_batch("ROLLBACK")
        .expect("the other connection lets the lock go");
    write(&mut store, &second, LATER);
    assert_eq!(read(&store, "9999999901"), kept(&second, LATER));
}

/// Every shape of query the store's tests ask, without metrics and with them.
fn shapes() -> Vec<(String, Query)> {
    let date = |date: &str| Some(date.into());
    let bound = |figure: &str, inclusive| {
        Some(Bound {
            figure: figure.into(),
            inclusive,
        })
    };
    let within = |lower, upper| Condition::Within {
        metric: "net_margin".into(),
        lower,
        upper,
    };
    let absent = |reason: Option<&str>| Condition::Absent {
        metric: "earnings_yield".into(),
        reason: reason.map(Into::into),
    };
    let not_held = Condition::NotHeld {
        metric: "current_ratio".into(),
    };
    let order = |direction| {
        Some(Order {
            metric: "net_margin".into(),
            direction,
        })
    };
    let periods = [
        Periods::Any,
        Periods::Instants { at: None },
        Periods::Instants {
            at: date("2023-12-31"),
        },
        Periods::Durations {
            start: None,
            end: None,
        },
        Periods::Durations {
            start: date("2023-01-01"),
            end: None,
        },
        Periods::Durations {
            start: None,
            end: date("2023-12-31"),
        },
        Periods::Durations {
            start: date("2023-01-01"),
            end: date("2023-12-31"),
        },
        Periods::Ending {
            on: "2023-12-31".into(),
        },
    ];
    let unders = [
        Under::Any,
        Under::MethodVersion(NonZeroU32::MIN),
        Under::Premises(v2().premises().clone()),
    ];
    let filers = [
        Filers::Any,
        Filers::Ciks(vec!["9999999901".into(), OTHER_FILER.into()]),
    ];
    let conditions = [
        vec![],
        vec![within(None, None)],
        vec![within(bound("0.5", false), None)],
        vec![within(None, bound("0.5", true))],
        vec![within(bound("-1", true), bound("1", false))],
        vec![absent(None)],
        vec![absent(Some("no_price.not_asked"))],
        vec![not_held.clone()],
        vec![within(None, bound("0.5", false)), absent(Some("no_price"))],
        vec![not_held, within(bound("0", true), None), absent(None)],
    ];
    let orders = [None, order(Direction::Up), order(Direction::Down)];

    let mut shapes = Vec::new();
    for metrics in [vec![], vec!["net_margin".into(), "earnings_yield".into()]] {
        let base = Query {
            metrics,
            ..Query::default()
        };
        for periods in &periods {
            for order in &orders {
                shapes.push(Query {
                    periods: periods.clone(),
                    order: order.clone(),
                    ..base.clone()
                });
            }
        }
        for premises in &unders {
            for filers in &filers {
                shapes.push(Query {
                    premises: premises.clone(),
                    filers: filers.clone(),
                    ..base.clone()
                });
            }
        }
        for conditions in &conditions {
            for order in &orders {
                shapes.push(Query {
                    conditions: conditions.clone(),
                    order: order.clone(),
                    ..base.clone()
                });
            }
        }
    }
    shapes
        .into_iter()
        .map(|query| (format!("{query:?}"), query))
        .collect()
}

/// A plan that reads a range of cells once for each period grows with the
/// square of the store. SQLite chooses its plan from the statement and the
/// schema alone, since no store holds statistics, so the plan holds each
/// shape whatever the store holds and however fast the machine. Where a line
/// reads the cell table, under any name the statement gives it:
///
/// - under a subquery SQLite runs once, a list it keeps for the whole
///   statement, it searches by a key or an index;
/// - anywhere else it runs once for each period, so it reads one cell by its
///   whole primary key.
#[test]
fn no_query_reads_cells_by_range_for_each_period() {
    let scratch = Scratch::new("no_query_reads_cells_by_range");
    let (mut store, _) = scratch.store();
    write(&mut store, &v2(), WRITTEN);
    let mut ranged = Vec::new();
    for (shape, query) in shapes() {
        let plan = store
            .plan(&query)
            .unwrap_or_else(|why| panic!("{shape} is planned: {why}"));
        assert!(
            plan.iter().any(|(_, _, line)| line.contains("period")),
            "{shape} has no plan that reads periods: {plan:?}"
        );
        let once = |mut parent: i64| {
            while let Some((_, above, line)) = plan.iter().find(|(id, ..)| *id == parent) {
                if line.starts_with("LIST SUBQUERY") {
                    return true;
                }
                parent = *above;
            }
            false
        };
        for (_, parent, line) in &plan {
            let words: Vec<&str> = line.split_whitespace().collect();
            let reads_cells = words
                .get(1)
                .is_some_and(|table| ["cell", "held", "ordered"].contains(table));
            if !reads_cells {
                continue;
            }
            let held = if once(*parent) {
                words[0] == "SEARCH"
            } else {
                words[0] == "SEARCH" && line.contains("USING PRIMARY KEY (period=? AND metric=?)")
            };
            if !held {
                ranged.push(format!("{shape}: {line}"));
            }
        }
    }
    assert!(
        ranged.is_empty(),
        "shapes that read a range of cells for each period:\n{}",
        ranged.join("\n")
    );
}

#[test]
fn the_read_at_chosen_periods_returns_a_value_with_the_shapes_of_its_notes() {
    let scratch = Scratch::new("chosen_returns_note_shapes");
    let (mut store, _) = scratch.store();
    let v2 = v2();
    let row = row_of_the_year(&v2);
    let sign = |concept| Note::other_sign(row, concept).expect("a figure is beside it");
    let size = |concept| Note::other_size(row, concept).expect("a figure is beside it");
    let not_asked = Prices::NotAsked {};
    let handover = beside_v2(
        not_asked.clone(),
        vec![
            value("none", "1"),
            noted("one", "2", vec![size(Concept::NetIncome)]),
            noted(
                "both_shapes",
                "4",
                vec![size(Concept::NetIncome), sign(Concept::PretaxIncome)],
            ),
            absent(
                "absent",
                Reason::not_asked(&not_asked).expect("no price was asked"),
            ),
        ],
    );
    write(&mut store, &handover, WRITTEN);

    let asked = ["both_shapes", "none", "absent", "one", "both_shapes"];
    let metrics: Vec<Box<str>> = asked.iter().map(|name| (*name).into()).collect();
    let chosen = store
        .chosen(&metrics, handover.premises(), &|durations| {
            durations.to_vec()
        })
        .unwrap_or_else(|why| panic!("the read answers: {why}"));
    let [held] = chosen.filers() else {
        panic!("one filer is held: {chosen:?}");
    };
    let [at_the_year] = held.rows() else {
        panic!("one row was expected: {held:?}");
    };
    assert_eq!(*at_the_year.period(), year());

    let found = |figure: &str, notes: &[&str]| Found::Value {
        figure: figure.into(),
        notes: notes.iter().map(|shape| (*shape).into()).collect(),
    };
    let both = found(
        "4",
        &[
            "stated_otherwise",
            "stated_otherwise.other_sign",
            "stated_otherwise.other_size",
        ],
    );
    assert_eq!(
        at_the_year.cells(),
        [
            both.clone(),
            found("1", &[]),
            Found::Absent {
                shapes: vec!["no_price".into(), "no_price.not_asked".into()],
            },
            found("2", &["stated_otherwise", "stated_otherwise.other_size"]),
            both,
        ]
    );
    assert_eq!(at_the_year.cells(), cells_of_the_year(&store, &asked));
}

/// Each line of how SQLite plans `statement`, with nothing bound to it.
fn planned(path: &Path, statement: &str) -> Vec<String> {
    let connection = raw(path);
    let mut explained = connection
        .prepare(&format!("EXPLAIN QUERY PLAN {statement}"))
        .expect("the statement is planned");
    let unbound = vec![rusqlite::types::Null; explained.parameter_count()];
    explained
        .query_map(rusqlite::params_from_iter(unbound), |row| row.get(3))
        .expect("the statement is planned")
        .collect::<Result<_, _>>()
        .expect("the plan is read")
}

/// What the read at chosen periods asks for each filer goes by an index that
/// holds it whole, in the order asked, and one cell by its whole primary key:
/// nothing is scanned or sorted for a filer.
#[test]
fn the_read_at_chosen_periods_goes_by_a_filers_own_periods_and_a_cells_own_key() {
    let scratch = Scratch::new("chosen_goes_by_index");
    let (mut store, path) = scratch.store();
    write(&mut store, &v2(), WRITTEN);

    assert_eq!(
        planned(&path, DURATIONS),
        ["SEARCH period USING COVERING INDEX period_duration (cik=? AND starts>?)"]
    );
    assert_eq!(
        planned(&path, INSTANT),
        ["SEARCH period USING COVERING INDEX period_instant (cik=? AND ends=?)"]
    );
    for metrics in [1, 3, 57] {
        assert_eq!(
            planned(&path, &cells_at(metrics)),
            ["SEARCH cell USING PRIMARY KEY (period=? AND metric=?)"],
            "{metrics} metrics"
        );
    }
}
