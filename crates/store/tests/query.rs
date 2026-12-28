//! What a query over every company's rows asks and answers, on invented
//! hand-overs. Every company, figure and setting here is invented.

use std::cmp::Ordering;
use std::fs;
use std::num::NonZeroU32;
use std::path::PathBuf;

use rusqlite::Connection;
use vfi_contracts::analyze_store::{
    HandOver, Metric, Notes, Outcome, Premises, Prices, Reason, Reasons, Results, Setting,
};
use vfi_contracts::canonical_concepts::{History, Period};
use vfi_store::{
    Answer, Bound, Condition, Direction, Filers, Found, LocalStore, Order, Periods, Query, Reads,
    Under, Unread, Writes,
};

const WRITTEN: &str = "2024-04-01T09:30:00Z";

/// A directory of the test's own, removed when the test ends however it ends.
/// Named for the process as well, since copies of this crate may run their
/// tests at once on one machine.
struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    fn new(test: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("vfi-store-query-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("the test's own directory can be made");
        Scratch { dir }
    }

    fn path(&self) -> PathBuf {
        self.dir.join("store.sqlite")
    }

    /// A new store holding `handovers`.
    fn holding(&self, handovers: &[HandOver]) -> LocalStore {
        let mut store = LocalStore::create(&self.path()).expect("a store is created");
        for handover in handovers {
            store
                .write(handover, WRITTEN)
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

fn value(name: &str, figure: &str) -> Metric {
    Metric {
        name: name.into(),
        outcome: Outcome::Value {
            figure: figure.into(),
            notes: Notes::none(),
        },
    }
}

fn absent(name: &str, reason: Reason, rest: Vec<Reason>) -> Metric {
    Metric {
        name: name.into(),
        outcome: Outcome::Absent {
            reasons: Reasons::of(reason, rest),
        },
    }
}

fn not_asked() -> Reason {
    Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked")
}

fn declined() -> Reason {
    Reason::declined("the denominator is not above zero".into())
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

/// A filer with no history and no price, under `premises`, with `results`.
fn filer(cik: &str, premises: Premises, results: Vec<(Period, Vec<Metric>)>) -> HandOver {
    let results = results
        .into_iter()
        .map(|(period, metrics)| Results::at(period, metrics).expect("each metric once"))
        .collect();
    HandOver::of(
        History::of(cik.into(), Vec::new()),
        Prices::NotAsked {},
        premises,
        results,
    )
    .expect("each period once")
}

fn plain(cik: &str, results: Vec<(Period, Vec<Metric>)>) -> HandOver {
    filer(cik, premises(1, &[]), results)
}

fn ask(store: &LocalStore, query: &Query) -> Answer {
    store
        .query(query)
        .unwrap_or_else(|why| panic!("{query:?} is answered: {why}"))
}

fn names(names: &[&str]) -> Vec<Box<str>> {
    names.iter().map(|name| (*name).into()).collect()
}

/// Each row as its CIK and period.
fn keys(rows: &[vfi_store::Row]) -> Vec<(String, Period)> {
    rows.iter()
        .map(|row| (row.cik().to_owned(), row.period().clone()))
        .collect()
}

fn key(cik: &str, period: Period) -> (String, Period) {
    (cik.to_owned(), period)
}

fn figure(found: &Found) -> &str {
    match found {
        Found::Value { figure, .. } => figure,
        other => panic!("{other:?} is no value"),
    }
}

fn within(metric: &str, lower: Option<(&str, bool)>, upper: Option<(&str, bool)>) -> Condition {
    let bound = |(figure, inclusive): (&str, bool)| Bound {
        figure: figure.into(),
        inclusive,
    };
    Condition::Within {
        metric: metric.into(),
        lower: lower.map(bound),
        upper: upper.map(bound),
    }
}

#[test]
fn each_row_names_its_filer_period_and_premises_and_each_metric_asked() {
    let scratch = Scratch::new("each_row_names");
    let store = scratch.holding(&[filer(
        "9999999901",
        premises(2, &[("tax_rate", "0.21"), ("discount_rate", "0.1")]),
        vec![
            (
                year(),
                vec![
                    value("net_margin", "0.08"),
                    absent("price_to_earnings_per_share", not_asked(), vec![declined()]),
                ],
            ),
            (instant("2023-12-31"), vec![value("current_ratio", "1.5")]),
        ],
    )]);

    let answer = ask(
        &store,
        &Query {
            metrics: names(&[
                "net_margin",
                "price_to_earnings_per_share",
                "current_ratio",
                "net_margin",
            ]),
            ..Query::default()
        },
    );
    assert_eq!(answer.apart(), []);
    assert_eq!(answer.unheld(), [] as [Box<str>; 0]);
    let rows = answer.rows();
    assert_eq!(
        keys(rows),
        vec![
            key("9999999901", year()),
            key("9999999901", instant("2023-12-31"))
        ]
    );
    let sorted = premises(2, &[("discount_rate", "0.1"), ("tax_rate", "0.21")]);
    assert!(rows.iter().all(|row| *row.premises() == sorted));
    assert_eq!(
        rows[0].cells(),
        [
            Found::Value {
                figure: "0.08".into(),
                notes: Vec::new(),
            },
            Found::Absent {
                shapes: names(&["declined", "no_price", "no_price.not_asked"]),
            },
            Found::NotHeld,
            Found::Value {
                figure: "0.08".into(),
                notes: Vec::new(),
            },
        ]
    );
    assert_eq!(
        rows[1].cells(),
        [
            Found::NotHeld,
            Found::NotHeld,
            Found::Value {
                figure: "1.5".into(),
                notes: Vec::new(),
            },
            Found::NotHeld,
        ]
    );
}

#[test]
fn not_held_is_told_apart_from_absent() {
    let scratch = Scratch::new("not_held_is_told_apart");
    let store = scratch.holding(&[
        plain(
            "9999999901",
            vec![(year(), vec![absent("earnings_yield", not_asked(), vec![])])],
        ),
        plain("9999999902", vec![(year(), vec![value("net_margin", "1")])]),
        plain(
            "9999999903",
            vec![(year(), vec![value("earnings_yield", "0.05")])],
        ),
    ]);
    let rows_where = |condition: Condition| {
        let answer = ask(
            &store,
            &Query {
                metrics: names(&["earnings_yield"]),
                conditions: vec![condition],
                ..Query::default()
            },
        );
        answer
            .rows()
            .iter()
            .map(|row| (row.cik().to_owned(), row.cells()[0].clone()))
            .collect::<Vec<_>>()
    };

    assert_eq!(
        rows_where(Condition::Absent {
            metric: "earnings_yield".into(),
            reason: None,
        }),
        vec![(
            "9999999901".to_owned(),
            Found::Absent {
                shapes: names(&["no_price", "no_price.not_asked"])
            }
        )]
    );
    assert_eq!(
        rows_where(Condition::NotHeld {
            metric: "earnings_yield".into()
        }),
        vec![("9999999902".to_owned(), Found::NotHeld)]
    );
    assert_eq!(
        rows_where(within("earnings_yield", None, None)),
        vec![(
            "9999999903".to_owned(),
            Found::Value {
                figure: "0.05".into(),
                notes: Vec::new(),
            }
        )]
    );
}

#[test]
fn an_absence_is_asked_for_by_a_reason_or_a_shape() {
    let scratch = Scratch::new("an_absence_by_reason");
    let store = scratch.holding(&[
        plain(
            "9999999901",
            vec![(year(), vec![absent("earnings_yield", not_asked(), vec![])])],
        ),
        plain(
            "9999999902",
            vec![(year(), vec![absent("earnings_yield", declined(), vec![])])],
        ),
        plain(
            "9999999903",
            vec![(
                year(),
                vec![absent(
                    "earnings_yield",
                    Reason::no_period(year(), "the year before".into()),
                    vec![not_asked()],
                )],
            )],
        ),
    ]);
    let ciks_under = |reason: &str| {
        ask(
            &store,
            &Query {
                conditions: vec![Condition::Absent {
                    metric: "earnings_yield".into(),
                    reason: Some(reason.into()),
                }],
                ..Query::default()
            },
        )
        .rows()
        .iter()
        .map(|row| row.cik().to_owned())
        .collect::<Vec<_>>()
    };

    assert_eq!(ciks_under("no_price"), ["9999999901", "9999999903"]);
    assert_eq!(
        ciks_under("no_price.not_asked"),
        ["9999999901", "9999999903"]
    );
    assert_eq!(ciks_under("declined"), ["9999999902"]);
    assert_eq!(ciks_under("no_period"), ["9999999903"]);
    for matches_none in [
        "no_price.date_not_asked",
        "not_asked",
        "price",
        "no_",
        "%",
        "_o_price",
        "",
        " ",
        "no_period no_price",
        "no_price no_price.not_asked",
    ] {
        assert_eq!(
            ciks_under(matches_none),
            Vec::<String>::new(),
            "{matches_none:?} matched"
        );
    }
}

#[test]
fn a_name_no_row_holds_is_named() {
    let scratch = Scratch::new("a_name_no_row_holds");
    let store = scratch.holding(&[
        plain("9999999901", vec![(year(), vec![value("net_margin", "1")])]),
        plain(
            "9999999902",
            vec![(year(), vec![absent("earnings_yield", not_asked(), vec![])])],
        ),
    ]);
    let answer = ask(
        &store,
        &Query {
            metrics: names(&["net_margin", "zeta_ratio", "earnings_yield", "zeta_ratio"]),
            filers: Filers::Ciks(names(&["9999999901"])),
            conditions: vec![Condition::NotHeld {
                metric: "alpha_ratio".into(),
            }],
            order: Some(Order {
                metric: "mid_ratio".into(),
                direction: Direction::Up,
            }),
            ..Query::default()
        },
    );
    assert_eq!(
        answer.unheld(),
        names(&["alpha_ratio", "mid_ratio", "zeta_ratio"]),
        "an absence is held, and a filer not asked still holds what it holds"
    );
    assert_eq!(answer.rows(), []);
    assert_eq!(keys(answer.apart()), vec![key("9999999901", year())]);
}

#[test]
fn the_periods_are_asked_by_shape_and_date() {
    let scratch = Scratch::new("the_periods_are_asked");
    let periods = [
        instant("2022-12-31"),
        instant("2023-12-31"),
        duration("2022-01-01", "2022-12-31"),
        duration("2023-01-01", "2023-12-31"),
        duration("2023-10-01", "2023-12-31"),
    ];
    let store = scratch.holding(&[plain(
        "9999999901",
        periods
            .iter()
            .map(|period| (period.clone(), vec![value("net_margin", "1")]))
            .collect(),
    )]);
    let at = |periods: Periods| {
        ask(
            &store,
            &Query {
                periods,
                ..Query::default()
            },
        )
        .rows()
        .iter()
        .map(|row| row.period().clone())
        .collect::<Vec<_>>()
    };
    let date = |date: &str| Some(date.into());

    assert_eq!(
        at(Periods::Any),
        [
            periods[2].clone(),
            periods[3].clone(),
            periods[4].clone(),
            periods[0].clone(),
            periods[1].clone(),
        ]
    );
    assert_eq!(
        at(Periods::Instants { at: None }),
        [periods[0].clone(), periods[1].clone()]
    );
    assert_eq!(
        at(Periods::Instants {
            at: date("2023-12-31")
        }),
        [periods[1].clone()]
    );
    assert_eq!(
        at(Periods::Durations {
            start: None,
            end: None
        }),
        [periods[2].clone(), periods[3].clone(), periods[4].clone()]
    );
    assert_eq!(
        at(Periods::Durations {
            start: date("2023-01-01"),
            end: None
        }),
        [periods[3].clone()]
    );
    assert_eq!(
        at(Periods::Durations {
            start: None,
            end: date("2023-12-31")
        }),
        [periods[3].clone(), periods[4].clone()]
    );
    assert_eq!(
        at(Periods::Durations {
            start: date("2023-10-01"),
            end: date("2023-12-31")
        }),
        [periods[4].clone()]
    );
    assert_eq!(
        at(Periods::Ending {
            on: "2023-12-31".into()
        }),
        [periods[3].clone(), periods[4].clone(), periods[1].clone()]
    );
    assert_eq!(
        at(Periods::Ending {
            on: "2023-12-3".into()
        }),
        []
    );
}

#[test]
fn the_premises_and_the_filers_are_asked() {
    let scratch = Scratch::new("the_premises_and_the_filers");
    let one = || vec![(year(), vec![value("net_margin", "1")])];
    let store = scratch.holding(&[
        filer("9999999901", premises(2, &[("a", "1"), ("b", "2")]), one()),
        filer("9999999902", premises(2, &[("a", "1"), ("b", "3")]), one()),
        filer("9999999903", premises(3, &[("a", "1"), ("b", "2")]), one()),
        filer("9999999904", premises(2, &[("a", "1")]), one()),
    ]);
    let ciks = |premises: Under, filers: Filers| {
        ask(
            &store,
            &Query {
                premises,
                filers,
                ..Query::default()
            },
        )
        .rows()
        .iter()
        .map(|row| row.cik().to_owned())
        .collect::<Vec<_>>()
    };

    assert_eq!(
        ciks(Under::Any, Filers::Any),
        ["9999999901", "9999999902", "9999999903", "9999999904"]
    );
    assert_eq!(
        ciks(
            Under::MethodVersion(NonZeroU32::new(2).expect("above zero")),
            Filers::Any
        ),
        ["9999999901", "9999999902", "9999999904"]
    );
    assert_eq!(
        ciks(
            Under::Premises(premises(2, &[("b", "2"), ("a", "1")])),
            Filers::Any
        ),
        ["9999999901"]
    );
    assert_eq!(
        ciks(Under::Premises(premises(2, &[("a", "1")])), Filers::Any),
        ["9999999904"]
    );
    assert_eq!(
        ciks(
            Under::Any,
            Filers::Ciks(names(&["9999999903", "9999999901", "9999999999"]))
        ),
        ["9999999901", "9999999903"]
    );
    assert_eq!(
        ciks(
            Under::MethodVersion(NonZeroU32::new(3).expect("above zero")),
            Filers::Ciks(names(&["9999999901", "9999999903"]))
        ),
        ["9999999903"]
    );
    assert_eq!(ciks(Under::Any, Filers::Ciks(Vec::new())), [] as [&str; 0]);
}

#[test]
fn a_bound_is_inclusive_or_exclusive_and_every_condition_must_hold() {
    let scratch = Scratch::new("a_bound_is_inclusive");
    let figures = ["0.4999", "0.5", "0.50", "0.5001", "1", "-0.5"];
    let store = scratch.holding(
        &figures
            .iter()
            .enumerate()
            .map(|(at, figure)| {
                let mut metrics = vec![value("debt_to_equity", figure)];
                if at % 2 == 0 {
                    metrics.push(value("current_ratio", "2"));
                }
                plain(&format!("99999999{at:02}"), vec![(year(), metrics)])
            })
            .collect::<Vec<_>>(),
    );
    let matched = |conditions: Vec<Condition>| {
        ask(
            &store,
            &Query {
                metrics: names(&["debt_to_equity"]),
                conditions,
                ..Query::default()
            },
        )
        .rows()
        .iter()
        .map(|row| figure(&row.cells()[0]).to_owned())
        .collect::<Vec<_>>()
    };

    assert_eq!(
        matched(vec![within("debt_to_equity", None, Some(("0.5", false)))]),
        ["0.4999", "-0.5"]
    );
    assert_eq!(
        matched(vec![within("debt_to_equity", None, Some(("0.500", true)))]),
        ["0.4999", "0.5", "0.50", "-0.5"]
    );
    assert_eq!(
        matched(vec![within("debt_to_equity", Some(("0.5", false)), None)]),
        ["0.5001", "1"]
    );
    assert_eq!(
        matched(vec![within(
            "debt_to_equity",
            Some(("00.5", true)),
            Some(("1", false))
        )]),
        ["0.5", "0.50", "0.5001"]
    );
    assert_eq!(
        matched(vec![within(
            "debt_to_equity",
            Some(("1", true)),
            Some(("0.5", true))
        )]),
        [] as [&str; 0]
    );
    assert_eq!(
        matched(vec![
            within("debt_to_equity", Some(("-1", true)), Some(("0.5", true))),
            within("current_ratio", Some(("2", true)), None),
        ]),
        ["0.4999", "0.50"]
    );
    assert_eq!(
        matched(vec![
            within("debt_to_equity", Some(("-1", true)), Some(("0.5", true))),
            Condition::NotHeld {
                metric: "current_ratio".into()
            },
        ]),
        ["0.5", "-0.5"]
    );
}

/// A store with one figure and one absence of `debt_to_equity` at each of
/// several filers, and a filer that holds none.
fn with_absences(scratch: &Scratch) -> LocalStore {
    let mut handovers = Vec::new();
    for (at, figure) in ["-1000000", "-1", "0", "1", "1000000"].iter().enumerate() {
        handovers.push(plain(
            &format!("99999999{at:02}"),
            vec![
                (year(), vec![value("debt_to_equity", figure)]),
                (
                    instant("2023-12-31"),
                    vec![absent("debt_to_equity", declined(), vec![])],
                ),
            ],
        ));
    }
    handovers.push(plain(
        "9999999999",
        vec![(year(), vec![value("net_margin", "0")])],
    ));
    scratch.holding(&handovers)
}

#[test]
fn a_bound_never_matches_an_absence_on_either_side() {
    let scratch = Scratch::new("a_bound_never_matches_an_absence");
    let store = with_absences(&scratch);
    let every = ask(
        &store,
        &Query {
            conditions: vec![Condition::Absent {
                metric: "debt_to_equity".into(),
                reason: None,
            }],
            ..Query::default()
        },
    );
    assert_eq!(every.rows().len(), 5, "the absences are held");

    let lowest = Some(("-1000000000000000000000000000000000000000", true));
    let highest = Some(("1000000000000000000000000000000000000000", true));
    for (lower, upper) in [
        (None, None),
        (lowest, None),
        (None, highest),
        (lowest, highest),
        (None, Some(("0", true))),
        (None, Some(("-1000000", true))),
        (Some(("0", false)), None),
        (Some(("1000000", true)), None),
    ] {
        for direction in [None, Some(Direction::Up), Some(Direction::Down)] {
            let answer = ask(
                &store,
                &Query {
                    metrics: names(&["debt_to_equity"]),
                    conditions: vec![within("debt_to_equity", lower, upper)],
                    order: direction.map(|direction| Order {
                        metric: "debt_to_equity".into(),
                        direction,
                    }),
                    ..Query::default()
                },
            );
            for row in answer.rows().iter().chain(answer.apart()) {
                assert!(
                    matches!(row.cells()[0], Found::Value { .. }),
                    "{lower:?} to {upper:?}, {direction:?}: {row:?} matched"
                );
            }
            assert_eq!(answer.apart(), [], "{lower:?} to {upper:?}");
        }
    }
}

#[test]
fn an_order_puts_the_values_first_and_lists_the_rest_apart() {
    let scratch = Scratch::new("an_order_puts_the_values_first");
    let store = with_absences(&scratch);
    for (direction, expected) in [
        (Direction::Up, ["-1000000", "-1", "0", "1", "1000000"]),
        (Direction::Down, ["1000000", "1", "0", "-1", "-1000000"]),
    ] {
        let answer = ask(
            &store,
            &Query {
                metrics: names(&["debt_to_equity"]),
                order: Some(Order {
                    metric: "debt_to_equity".into(),
                    direction,
                }),
                ..Query::default()
            },
        );
        assert_eq!(
            answer
                .rows()
                .iter()
                .map(|row| figure(&row.cells()[0]))
                .collect::<Vec<_>>(),
            expected
        );
        let mut apart: Vec<(String, Period)> = (0..5)
            .map(|at| key(&format!("99999999{at:02}"), instant("2023-12-31")))
            .collect();
        apart.push(key("9999999999", year()));
        assert_eq!(keys(answer.apart()), apart, "{direction:?}");
    }
}

#[test]
fn ties_fall_by_cik_and_then_period() {
    let scratch = Scratch::new("ties_fall_by_cik");
    let spellings = ["1.5", "1.50", "01.5", "1.500000000000000000000000000000000"];
    let periods = [
        instant("2023-12-31"),
        duration("2023-01-01", "2023-12-31"),
        instant("2022-12-31"),
        duration("2022-01-01", "2022-12-31"),
    ];
    let ciks = ["9999999903", "9999999901", "9999999904", "9999999902"];
    let store = scratch.holding(
        &ciks
            .iter()
            .enumerate()
            .map(|(at, cik)| {
                let mut results: Vec<(Period, Vec<Metric>)> = periods
                    .iter()
                    .enumerate()
                    .map(|(within, period)| {
                        let spelling = spellings[(at + within) % spellings.len()];
                        (period.clone(), vec![value("payout_ratio", spelling)])
                    })
                    .collect();
                results.push((instant("2021-12-31"), vec![value("payout_ratio", "1.4")]));
                results.push((instant("2020-12-31"), vec![value("payout_ratio", "1.6")]));
                plain(cik, results)
            })
            .collect::<Vec<_>>(),
    );

    let mut sorted_ciks = ciks;
    sorted_ciks.sort_unstable();
    let in_order = [
        duration("2022-01-01", "2022-12-31"),
        duration("2023-01-01", "2023-12-31"),
        instant("2022-12-31"),
        instant("2023-12-31"),
    ];
    let tied: Vec<(String, Period)> = sorted_ciks
        .iter()
        .flat_map(|cik| in_order.iter().map(|period| key(cik, period.clone())))
        .collect();
    let lowest: Vec<(String, Period)> = sorted_ciks
        .iter()
        .map(|cik| key(cik, instant("2021-12-31")))
        .collect();
    let highest: Vec<(String, Period)> = sorted_ciks
        .iter()
        .map(|cik| key(cik, instant("2020-12-31")))
        .collect();

    for (direction, expected) in [
        (Direction::Up, [&lowest[..], &tied, &highest]),
        (Direction::Down, [&highest[..], &tied, &lowest]),
    ] {
        let answer = ask(
            &store,
            &Query {
                order: Some(Order {
                    metric: "payout_ratio".into(),
                    direction,
                }),
                ..Query::default()
            },
        );
        assert_eq!(keys(answer.rows()), expected.concat(), "{direction:?}");
    }
}

/// A source of numbers that is the same on every run: SplitMix64, from
/// Steele, Lea and Flood, "Fast splittable pseudorandom number generators"
/// (OOPSLA 2014), seeded with a constant.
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

    fn digit(&mut self) -> char {
        char::from(b'0' + self.below(10) as u8)
    }

    /// Significant digits, the first and last not zero.
    fn significant(&mut self, count: usize) -> String {
        (0..count)
            .map(|at| {
                if at == 0 || at + 1 == count {
                    char::from(b'1' + self.below(9) as u8)
                } else {
                    self.digit()
                }
            })
            .collect()
    }

    /// A figure of up to 34 significant digits whose first significant digit
    /// is at the power of ten `power`.
    fn figure(&mut self) -> String {
        if self.below(16) == 0 {
            return ["0", "-0", "0.000", "-0.0"][self.below(4) as usize].to_owned();
        }
        let count = 1 + self.below(34) as usize;
        let power = self.below(81) as i64 - 40;
        let negative = self.below(2) == 0;
        spelled(
            negative,
            &self.significant(count),
            power,
            self.below(3) as usize,
        )
    }

    /// A figure close to `figure`, or equal to it in another spelling.
    fn near(&mut self, figure: &str) -> String {
        let negative = figure.starts_with('-');
        let (significant, power) = parts(figure);
        if significant.is_empty() {
            return self.figure();
        }
        let padding = self.below(3) as usize;
        match self.below(6) {
            0 => spelled(negative, &significant, power, padding),
            1 if significant.len() < 34 => {
                let longer = format!("{significant}{}", self.significant(1));
                spelled(negative, &longer, power, padding)
            }
            2 => {
                let mut digits: Vec<u8> = significant.clone().into_bytes();
                let last = digits.len() - 1;
                digits[last] = if digits[last] == b'9' {
                    b'8'
                } else {
                    digits[last] + 1
                };
                spelled(
                    negative,
                    &String::from_utf8(digits).expect("digits"),
                    power,
                    padding,
                )
            }
            3 => spelled(!negative, &significant, power, padding),
            4 => spelled(negative, &significant, power + 1, padding),
            _ => self.figure(),
        }
    }
}

/// `significant` with its first digit at the power of ten `power`, spelled
/// in the grammar, with `padding` zeros after the last digit where there is
/// a point, so that one number is spelled more than one way.
fn spelled(negative: bool, significant: &str, power: i64, padding: usize) -> String {
    let sign = if negative { "-" } else { "" };
    let zeros = |count: usize| "0".repeat(count);
    if power < 0 {
        let leading = zeros((-power - 1) as usize);
        return format!("{sign}0.{leading}{significant}{}", zeros(padding));
    }
    let whole = power as usize + 1;
    if significant.len() <= whole {
        let whole = format!("{significant}{}", zeros(whole - significant.len()));
        if padding == 0 {
            format!("{sign}{whole}")
        } else {
            format!("{sign}{whole}.{}", zeros(padding))
        }
    } else {
        let (whole, fraction) = significant.split_at(whole);
        format!("{sign}{whole}.{fraction}{}", zeros(padding))
    }
}

/// A figure's significant digits and the power of ten of the first, read off
/// its characters.
fn parts(figure: &str) -> (String, i64) {
    let unsigned = figure.trim_start_matches('-');
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let digits = format!("{whole}{fraction}");
    let Some(first) = digits.find(|digit| digit != '0') else {
        return (String::new(), 0);
    };
    let significant = digits[first..].trim_end_matches('0').to_owned();
    (significant, whole.len() as i64 - 1 - first as i64)
}

/// The order of two figures' numbers, by lining their digits up at the
/// point: a reading of its own, apart from the store's.
fn exactly(one: &str, other: &str) -> Ordering {
    fn read(figure: &str) -> (i8, String, String) {
        let (negative, unsigned) = match figure.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, figure),
        };
        let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        let whole = whole.trim_start_matches('0').to_owned();
        let fraction = fraction.trim_end_matches('0').to_owned();
        let sign = if whole.is_empty() && fraction.is_empty() {
            0
        } else if negative {
            -1
        } else {
            1
        };
        (sign, whole, fraction)
    }
    let (sign, whole, fraction) = read(one);
    let (other_sign, other_whole, other_fraction) = read(other);
    let magnitude = whole
        .len()
        .cmp(&other_whole.len())
        .then_with(|| whole.cmp(&other_whole))
        .then_with(|| fraction.cmp(&other_fraction));
    sign.cmp(&other_sign).then(match sign {
        -1 => magnitude.reverse(),
        0 => Ordering::Equal,
        _ => magnitude,
    })
}

#[test]
fn the_reading_these_tests_order_by_is_right_where_it_is_plain() {
    for (one, other, expected) in [
        ("-0", "0.000", Ordering::Equal),
        ("10", "9", Ordering::Greater),
        ("-10", "-9", Ordering::Less),
        ("0.05", "0.5", Ordering::Less),
        ("1.50", "01.5", Ordering::Equal),
        ("-0.0001", "0", Ordering::Less),
        ("0.0001", "-1000", Ordering::Greater),
    ] {
        assert_eq!(exactly(one, other), expected, "{one} against {other}");
    }
}

/// Generated figures in pairs, each written as a value at a filer and
/// period of its own, and ordered by the store both ways. Each pair is a
/// figure and one close to it: a digit more or one changed, the sign
/// flipped, the point moved one place, or the same number spelled another
/// way.
#[test]
fn an_order_holds_generated_pairs_as_their_numbers_order() {
    const FILERS: usize = 40;
    const PAIRS: usize = 2_000;
    let mut generated = Generated(0x5646_4953);
    let mut figures: Vec<String> = Vec::new();
    for _ in 0..PAIRS {
        let one = generated.figure();
        let other = generated.near(&one);
        figures.push(one);
        figures.push(other);
    }

    let mut placed: Vec<(String, Period, String)> = Vec::new();
    let mut handovers = Vec::new();
    for filer in 0..FILERS {
        let cik = format!("99999{filer:05}");
        let mut results = Vec::new();
        for (at, figure) in figures.iter().enumerate().skip(filer).step_by(FILERS) {
            let period = instant(&format!(
                "{:04}-{:02}-{:02}",
                1000 + at / 336,
                1 + at / 28 % 12,
                1 + at % 28
            ));
            placed.push((cik.clone(), period.clone(), figure.clone()));
            results.push((period, vec![value("net_margin", figure)]));
        }
        handovers.push(plain(&cik, results));
    }
    let scratch = Scratch::new("generated_pairs");
    let store = scratch.holding(&handovers);

    let pairs: Vec<(&String, &String)> =
        figures.chunks(2).map(|pair| (&pair[0], &pair[1])).collect();
    let count = |kept: &dyn Fn(&str, &str) -> bool| {
        pairs.iter().filter(|(one, other)| kept(one, other)).count()
    };
    let long = |figure: &str| parts(figure).0.len() == 34;
    let power = |figure: &str| parts(figure).1;
    let zero = |figure: &str| parts(figure).0.is_empty();
    let reach = [
        (
            "equal pairs",
            count(&|one, other| exactly(one, other) == Ordering::Equal && one != other),
        ),
        (
            "pairs of 34 digits",
            count(&|one, other| long(one) && long(other)),
        ),
        (
            "pairs of opposite signs",
            count(&|one, other| one.starts_with('-') != other.starts_with('-')),
        ),
        ("zeros", count(&|one, other| zero(one) || zero(other))),
        (
            "magnitudes above 10^30",
            count(&|one, _| !zero(one) && power(one) > 30),
        ),
        (
            "magnitudes below 10^-30",
            count(&|one, _| !zero(one) && power(one) < -30),
        ),
    ];
    for (what, found) in reach {
        assert!(found >= 10, "only {found} {what} were generated");
    }

    for direction in [Direction::Up, Direction::Down] {
        let answer = ask(
            &store,
            &Query {
                metrics: names(&["net_margin"]),
                order: Some(Order {
                    metric: "net_margin".into(),
                    direction,
                }),
                ..Query::default()
            },
        );
        assert_eq!(answer.apart(), []);
        let mut expected = placed.clone();
        expected.sort_by(|one, other| {
            let numbers = exactly(&one.2, &other.2);
            let numbers = match direction {
                Direction::Up => numbers,
                Direction::Down => numbers.reverse(),
            };
            numbers.then_with(|| one.0.cmp(&other.0)).then_with(|| {
                let spelled = |period: &Period| match period {
                    Period::Instant { at } => at.clone(),
                    Period::Duration { .. } => unreachable!("only instants are placed"),
                };
                spelled(&one.1).cmp(&spelled(&other.1))
            })
        });
        let got: Vec<(String, Period, String)> = answer
            .rows()
            .iter()
            .map(|row| {
                (
                    row.cik().to_owned(),
                    row.period().clone(),
                    figure(&row.cells()[0]).to_owned(),
                )
            })
            .collect();
        assert_eq!(got.len(), expected.len());
        for (at, (got, expected)) in got.iter().zip(&expected).enumerate() {
            assert_eq!(got, expected, "{direction:?}, place {at}");
        }
    }
}

#[test]
fn a_bound_outside_the_grammar_is_refused_and_nothing_is_read() {
    let scratch = Scratch::new("a_bound_outside_the_grammar");
    let store = scratch.holding(&[plain(
        "9999999901",
        vec![(year(), vec![value("net_margin", "1")])],
    )]);
    Connection::open(scratch.path())
        .expect("the file opens")
        .execute_batch("ALTER TABLE cell RENAME TO moved")
        .expect("the cells are moved where no read finds them");

    let asking = |figure: &str| Query {
        conditions: vec![
            within("net_margin", None, Some(("1", true))),
            within("net_margin", Some(("0", true)), Some((figure, false))),
        ],
        ..Query::default()
    };
    assert!(
        matches!(store.query(&asking("2")), Err(Unread::Io(_))),
        "a query in the grammar reads the store"
    );
    for figure in ["1e5", "", "+1", ".5", "5.", "1,000", " 1", "NaN", "0x10"] {
        match store.query(&asking(figure)) {
            Err(Unread::Refused { metric, bound }) => {
                assert_eq!((&*metric, &*bound), ("net_margin", figure));
            }
            other => panic!("{figure:?} was answered as {other:?}"),
        }
    }
}

/// A read transaction left open would hold the log: SQLite's checkpoint
/// cannot truncate the write-ahead log past a reader's snapshot.
#[test]
fn no_read_transaction_stays_open_between_calls() {
    let scratch = Scratch::new("no_read_transaction_stays_open");
    let mut writer = scratch.holding(&[plain(
        "9999999901",
        vec![(year(), vec![value("net_margin", "1")])],
    )]);
    let reader = LocalStore::open(&scratch.path()).expect("a second handle opens");
    let every = Query {
        metrics: names(&["net_margin"]),
        ..Query::default()
    };
    assert_eq!(ask(&reader, &every).rows().len(), 1);

    writer
        .write(
            &plain("9999999902", vec![(year(), vec![value("net_margin", "2")])]),
            WRITTEN,
        )
        .expect("a second filer is written");
    let (busy, _, _): (i64, i64, i64) = Connection::open(scratch.path())
        .expect("the file opens")
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .expect("the checkpoint runs");
    assert_eq!(busy, 0, "a reader held the log after its query returned");
    assert_eq!(ask(&reader, &every).rows().len(), 2);
}

#[test]
fn a_query_that_asks_no_metric_answers_the_same_rows_with_no_cells() {
    let scratch = Scratch::new("asks_no_metric");
    let store = with_absences(&scratch);
    for (conditions, order) in [
        (vec![], None),
        (
            vec![within("debt_to_equity", Some(("-1", true)), None)],
            None,
        ),
        (
            vec![Condition::NotHeld {
                metric: "debt_to_equity".into(),
            }],
            None,
        ),
        (
            vec![within("debt_to_equity", None, Some(("1", false)))],
            Some(Direction::Down),
        ),
        (vec![], Some(Direction::Up)),
    ] {
        let asking = |metrics: &[&str]| Query {
            metrics: names(metrics),
            conditions: conditions.clone(),
            order: order.map(|direction| Order {
                metric: "debt_to_equity".into(),
                direction,
            }),
            ..Query::default()
        };
        let with = ask(&store, &asking(&["debt_to_equity", "net_margin"]));
        let without = ask(&store, &asking(&[]));
        assert!(!with.rows().is_empty() || !with.apart().is_empty());
        assert_eq!(keys(without.rows()), keys(with.rows()), "{conditions:?}");
        assert_eq!(keys(without.apart()), keys(with.apart()), "{conditions:?}");
        assert!(
            without
                .rows()
                .iter()
                .chain(without.apart())
                .all(|row| row.cells().is_empty()),
            "{conditions:?}"
        );
    }
}
