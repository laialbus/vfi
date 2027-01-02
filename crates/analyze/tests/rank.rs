//! The screen and the ranking of
//! `docs/adr/how-a-ranking-scores-and-orders-companies.md`, over rows as a
//! caller reads them from store. Every company and figure here is invented.

mod support;

use std::num::NonZeroU32;

use vfi_analyze::catalogue::{
    self, Explained, ExplainedBy, Place, Run, Shaped, Told, Words, apart_said, refusal_named,
    refusal_said,
};
use vfi_analyze::rank::{
    Answer, Apart, Better, Bound, Cell, Company, Condition, Criterion, Filer, Found, Only, Order,
    Placed, Range, Ranking, ReasonName, Refusal, Request, Row, Scored, Stored, Struck, Unplaced,
    Use, Why, rank_read, read_at, table,
};
use vfi_analyze::{Settings, analyze, metric_names, rank};
use vfi_contracts::analyze_store::{
    BasisUnproven, CurrencyUnproven, Names, NoPrice, Outcome, Premises, Reason, Setting,
};
use vfi_contracts::canonical_concepts::{self, Concept, History, Period};

const RETURN_ON_ASSETS: &str = "return_on_assets";
const DEBT_TO_EQUITY: &str = "debt_to_equity";
const CURRENT_RATIO: &str = "current_ratio";

const AS_OF: &str = "2026-12-17";
const YEAR: (&str, &str) = ("2025-01-01", "2025-12-31");
const YEAR_END: &str = "2025-12-31";
const WRITTEN: &str = "2026-12-01T09:00:00Z";

fn premises() -> Premises {
    let setting = |name: &str, value: &str| Setting {
        name: name.into(),
        value: value.into(),
    };
    Premises::under(
        NonZeroU32::new(6).expect("six is positive"),
        vec![
            setting("dividend_growth_years", "5"),
            setting("graham_aaa_bond_yield", "0.05"),
        ],
    )
    .expect("no settings share a name")
}

/// Ten digits for the `at`th company.
fn cik(at: usize) -> Box<str> {
    format!("{at:010}").into()
}

fn filer(cik: &str) -> Filer {
    Filer {
        cik: cik.into(),
        written: WRITTEN.into(),
        premises: premises(),
        valuation_date: None,
    }
}

fn duration(start: &str, end: &str) -> Period {
    Period::Duration {
        start: start.into(),
        end: end.into(),
    }
}

fn instant(at: &str) -> Period {
    Period::Instant { at: at.into() }
}

fn row(cik: &str, period: Period, cells: Vec<Cell>) -> Row {
    Row {
        cik: cik.into(),
        period,
        cells,
    }
}

fn value(metric: &str, figure: &str) -> Cell {
    Cell {
        metric: metric.into(),
        found: Found::Value {
            figure: figure.into(),
            notes: Vec::new(),
        },
    }
}

/// A figure with `notes` beside it, as store keeps a figure's notes.
fn noted(metric: &str, figure: &str, notes: &[&str]) -> Cell {
    Cell {
        metric: metric.into(),
        found: Found::Value {
            figure: figure.into(),
            notes: notes.iter().map(|note| Box::from(*note)).collect(),
        },
    }
}

fn absent(metric: &str, reasons: &[&str]) -> Cell {
    Cell {
        metric: metric.into(),
        found: Found::Absent {
            reasons: reasons.iter().map(|reason| Box::from(*reason)).collect(),
        },
    }
}

fn not_held(metric: &str) -> Cell {
    Cell {
        metric: metric.into(),
        found: Found::NotHeld,
    }
}

fn criterion(metric: &str, better: Better, weight: &str) -> Criterion {
    Criterion {
        metric: metric.into(),
        better,
        weight: weight.into(),
    }
}

fn ranking(criteria: Vec<Criterion>) -> Option<Ranking> {
    Some(Ranking {
        criteria,
        valuation_date: None,
    })
}

fn request(as_of: &str, screen: Vec<Condition>, ranking: Option<Ranking>) -> Request {
    Request {
        as_of: as_of.into(),
        premises: premises(),
        screen,
        ranking,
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

fn ranked(stored: &Stored, request: &Request) -> Answer {
    rank(stored, request).expect("the request is refused")
}

fn scored(answer: &Answer) -> &[Scored] {
    match &answer.order {
        Order::Scored(scored) => scored,
        other => panic!("not a ranking's order: {other:?}"),
    }
}

fn passing(answer: &Answer) -> Vec<&str> {
    match &answer.order {
        Order::Passing(passing) => passing.iter().map(|company| &*company.cik).collect(),
        other => panic!("not a screen's order: {other:?}"),
    }
}

fn apart<'a>(answer: &'a Answer, cik: &str) -> &'a Apart {
    answer
        .apart
        .iter()
        .find(|apart| *apart.cik == *cik)
        .unwrap_or_else(|| panic!("{cik} is not listed apart: {answer:#?}"))
}

fn struck(metric: &str, struck: Struck) -> Why {
    Why::Struck {
        metric: metric.into(),
        struck,
    }
}

// The worked set of the record's "Worked through".

const NAMES: [&str; 10] = [
    "Alder", "Birch", "Cedar", "Dune", "Elm", "Fir", "Gorse", "Hazel", "Ivy", "Juniper",
];

/// Each company's return on assets, debt to equity and current ratio, a `!`
/// before an absence's one reason.
const WORKED: [(&str, &str, &str); 10] = [
    ("0.09", "0.4", "1.6"),
    ("0.06", "0.9", "1.2"),
    ("0.06", "0.3", "2.1"),
    ("-0.05", "-3", "0.8"),
    ("0.04", "0.2", "40"),
    ("0.07", "1.5", "1.1"),
    ("0.011", "1.1", "!input_not_applicable"),
    ("0.1", "!input_unknown", "1.4"),
    ("0.03", "0.1", "3"),
    ("-0.02", "0.7", "0.9"),
];

fn cell(metric: &str, figure: &str) -> Cell {
    match figure.strip_prefix('!') {
        Some(reason) => absent(metric, &[reason]),
        None => value(metric, figure),
    }
}

fn cik_of(name: &str) -> Box<str> {
    cik(NAMES.iter().position(|named| *named == name).expect(name) + 1)
}

fn worked() -> Stored {
    let rows = WORKED
        .iter()
        .enumerate()
        .flat_map(|(at, (roa, debt, current))| {
            let cik = cik(at + 1);
            [
                row(
                    &cik,
                    duration(YEAR.0, YEAR.1),
                    vec![
                        cell(RETURN_ON_ASSETS, roa),
                        not_held(DEBT_TO_EQUITY),
                        not_held(CURRENT_RATIO),
                    ],
                ),
                row(
                    &cik,
                    instant(YEAR_END),
                    vec![
                        not_held(RETURN_ON_ASSETS),
                        cell(DEBT_TO_EQUITY, debt),
                        cell(CURRENT_RATIO, current),
                    ],
                ),
            ]
        })
        .collect();
    Stored {
        filers: (1..=NAMES.len()).map(|at| filer(&cik(at))).collect(),
        rows,
    }
}

fn worked_request() -> Request {
    request(
        AS_OF,
        Vec::new(),
        ranking(vec![
            criterion(RETURN_ON_ASSETS, Better::Higher, "2"),
            criterion(DEBT_TO_EQUITY, Better::Lower, "1"),
            criterion(CURRENT_RATIO, Better::Higher, "1"),
        ]),
    )
}

/// The column "Shares (recommended)": each place, company, score and share
/// per criterion, as analyze writes them.
const SHARES: [(usize, &str, &str, [&str; 3]); 7] = [
    (1, "Alder", "0.75", ["1", "0.5", "0.5"]),
    (
        2,
        "Cedar",
        "0.625",
        [
            "0.5833333333333333333333333333333333",
            "0.6666666666666666666666666666666667",
            "0.6666666666666666666666666666666667",
        ],
    ),
    (
        2,
        "Elm",
        "0.625",
        [
            "0.3333333333333333333333333333333333",
            "0.8333333333333333333333333333333333",
            "1",
        ],
    ),
    (
        4,
        "Ivy",
        "0.5416666666666666666666666666666667",
        [
            "0.1666666666666666666666666666666667",
            "1",
            "0.8333333333333333333333333333333333",
        ],
    ),
    (
        5,
        "Fir",
        "0.4583333333333333333333333333333333",
        [
            "0.8333333333333333333333333333333333",
            "0",
            "0.1666666666666666666666666666666667",
        ],
    ),
    (
        6,
        "Birch",
        "0.4166666666666666666666666666666667",
        [
            "0.5833333333333333333333333333333333",
            "0.1666666666666666666666666666666667",
            "0.3333333333333333333333333333333333",
        ],
    ),
    (
        7,
        "Juniper",
        "0.08333333333333333333333333333333333",
        ["0", "0.3333333333333333333333333333333333", "0"],
    ),
];

fn worked_company(name: &str) -> Company {
    Company {
        cik: cik_of(name),
        year: duration(YEAR.0, YEAR.1),
        passed_over: Vec::new(),
    }
}

#[test]
fn the_worked_set_gives_the_records_shares_scores_and_places() {
    let answer = ranked(&worked(), &worked_request());
    let got: Vec<(usize, Box<str>, &str, Vec<&str>)> = scored(&answer)
        .iter()
        .map(|scored| {
            (
                scored.place,
                scored.company.cik.clone(),
                &*scored.score,
                scored
                    .criteria
                    .iter()
                    .map(|placed| &*placed.share)
                    .collect(),
            )
        })
        .collect();
    let expected: Vec<(usize, Box<str>, &str, Vec<&str>)> = SHARES
        .iter()
        .map(|(place, name, score, shares)| (*place, cik_of(name), *score, shares.to_vec()))
        .collect();
    assert_eq!(got, expected);

    for scored in scored(&answer) {
        assert_eq!(
            scored.company,
            worked_company(NAMES[scored_at(&scored.company)])
        );
        assert_eq!(scored.company.year_end(), YEAR_END);
        let (roa, debt, current) = WORKED[scored_at(&scored.company)];
        let placed: Vec<(&str, &str)> = scored
            .criteria
            .iter()
            .map(|placed| (&*placed.metric, &*placed.figure))
            .collect();
        assert_eq!(
            placed,
            [
                (RETURN_ON_ASSETS, roa),
                (DEBT_TO_EQUITY, debt),
                (CURRENT_RATIO, current)
            ]
        );
    }
    assert_eq!(answer.made.scored, SHARES.len());
}

fn scored_at(company: &Company) -> usize {
    (1..=NAMES.len())
        .position(|at| cik(at) == company.cik)
        .expect("a worked company")
}

#[test]
fn dune_gorse_and_hazel_are_listed_apart_each_with_its_reason() {
    let answer = ranked(&worked(), &worked_request());
    let listed: Vec<Apart> = ["Dune", "Gorse", "Hazel"]
        .iter()
        .map(|name| Apart {
            cik: cik_of(name),
            read: Some(worked_company(name)),
            reasons: vec![match *name {
                "Dune" => struck(
                    DEBT_TO_EQUITY,
                    Struck::OutsideRange {
                        range: Range::AtZeroOrAbove,
                    },
                ),
                "Gorse" => struck(
                    CURRENT_RATIO,
                    Struck::Absent {
                        reasons: vec!["input_not_applicable".into()],
                    },
                ),
                _ => struck(
                    DEBT_TO_EQUITY,
                    Struck::Absent {
                        reasons: vec!["input_unknown".into()],
                    },
                ),
            }],
        })
        .collect();
    assert_eq!(answer.apart, listed);
    assert!(answer.screened_out.is_empty());
}

#[test]
fn cedar_and_elm_share_second_place_listed_by_cik() {
    let answer = ranked(&worked(), &worked_request());
    let second: Vec<(usize, &str, &str)> = scored(&answer)
        .iter()
        .filter(|scored| scored.place == 2)
        .map(|scored| (scored.place, &*scored.company.cik, &*scored.score))
        .collect();
    assert_eq!(
        second,
        [
            (2, &*cik_of("Cedar"), "0.625"),
            (2, &*cik_of("Elm"), "0.625")
        ]
    );
    assert!(cik_of("Cedar") < cik_of("Elm"));
    assert_eq!(scored(&answer)[3].place, 4, "the place after a tie of two");
}

#[test]
fn a_ties_rank_is_the_mean_of_the_positions_it_fills() {
    // Three tie at the bottom, filling 1 to 3; their rank is 2, their share
    // a quarter of the way from the worst, past one of the four others.
    let figures = ["0.1", "0.1", "0.1", "0.2", "0.3"];
    let stored = Stored {
        filers: (1..=figures.len()).map(|at| filer(&cik(at))).collect(),
        rows: figures
            .iter()
            .enumerate()
            .map(|(at, figure)| {
                row(
                    &cik(at + 1),
                    duration(YEAR.0, YEAR.1),
                    vec![value(RETURN_ON_ASSETS, figure)],
                )
            })
            .collect(),
    };
    let answer = ranked(
        &stored,
        &request(
            AS_OF,
            Vec::new(),
            ranking(vec![criterion(RETURN_ON_ASSETS, Better::Higher, "1")]),
        ),
    );
    let got: Vec<(usize, &str, &str)> = scored(&answer)
        .iter()
        .map(|scored| (scored.place, &*scored.company.cik, &*scored.score))
        .collect();
    assert_eq!(
        got,
        [
            (1, &*cik(5), "1"),
            (2, &*cik(4), "0.75"),
            (3, &*cik(1), "0.25"),
            (3, &*cik(2), "0.25"),
            (3, &*cik(3), "0.25"),
        ]
    );
}

/// Every order of `items`, by Heap's algorithm.
fn every_order<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    fn heap<T: Clone>(size: usize, items: &mut Vec<T>, orders: &mut Vec<Vec<T>>) {
        if size <= 1 {
            orders.push(items.clone());
            return;
        }
        for at in 0..size {
            heap(size - 1, items, orders);
            let swapped = if size.is_multiple_of(2) { at } else { 0 };
            items.swap(swapped, size - 1);
        }
    }
    let mut orders = Vec::new();
    heap(items.len(), &mut items.to_vec(), &mut orders);
    orders
}

#[test]
fn every_order_of_the_input_rows_gives_the_same_answer() {
    // Four companies, with a tie, a balance at each year's end, an older
    // year beside a latest one, and a company with no row: seven rows, in
    // each of their 5,040 orders.
    let stored = Stored {
        filers: (1..=4).map(|at| filer(&cik(at))).collect(),
        rows: vec![
            row(
                &cik(1),
                duration(YEAR.0, YEAR.1),
                vec![value(RETURN_ON_ASSETS, "0.05")],
            ),
            row(
                &cik(1),
                instant(YEAR_END),
                vec![value(DEBT_TO_EQUITY, "0.5")],
            ),
            row(
                &cik(2),
                duration(YEAR.0, YEAR.1),
                vec![value(RETURN_ON_ASSETS, "0.05")],
            ),
            row(
                &cik(2),
                instant(YEAR_END),
                vec![value(DEBT_TO_EQUITY, "0.2")],
            ),
            row(
                &cik(3),
                duration(YEAR.0, YEAR.1),
                vec![value(RETURN_ON_ASSETS, "0.08")],
            ),
            row(
                &cik(3),
                instant(YEAR_END),
                vec![value(DEBT_TO_EQUITY, "0.5")],
            ),
            row(
                &cik(3),
                duration("2024-01-01", "2024-12-31"),
                vec![value(RETURN_ON_ASSETS, "0.5")],
            ),
        ],
    };
    let request = request(
        AS_OF,
        Vec::new(),
        ranking(vec![
            criterion(RETURN_ON_ASSETS, Better::Higher, "1"),
            criterion(DEBT_TO_EQUITY, Better::Lower, "1"),
        ]),
    );
    let first = ranked(&stored, &request);
    let orders = every_order(&stored.rows);
    assert_eq!(orders.len(), 5_040);
    for (rows, filers) in orders
        .into_iter()
        .zip(every_order(&stored.filers).iter().cycle())
    {
        let reordered = Stored {
            filers: filers.clone(),
            rows,
        };
        assert_eq!(ranked(&reordered, &request), first);
    }

    let worked = worked();
    let request = worked_request();
    let first = ranked(&worked, &request);
    for turn in 0..worked.rows.len() {
        let mut rows = worked.rows.clone();
        rows.rotate_left(turn);
        let mut filers = worked.filers.clone();
        filers.rotate_left(turn % NAMES.len());
        for (rows, filers) in [
            (rows.clone(), filers.clone()),
            (
                rows.into_iter().rev().collect(),
                filers.into_iter().rev().collect(),
            ),
        ] {
            assert_eq!(ranked(&Stored { filers, rows }, &request), first);
        }
    }
}

#[test]
fn one_company_scored_comes_back_unscored_with_no_share() {
    let stored = Stored {
        filers: vec![filer(&cik(1)), filer(&cik(2))],
        rows: vec![
            row(
                &cik(1),
                duration(YEAR.0, YEAR.1),
                vec![value(RETURN_ON_ASSETS, "0.04")],
            ),
            row(
                &cik(2),
                duration(YEAR.0, YEAR.1),
                vec![absent(RETURN_ON_ASSETS, &["declined"])],
            ),
        ],
    };
    let answer = ranked(
        &stored,
        &request(
            AS_OF,
            Vec::new(),
            ranking(vec![criterion(RETURN_ON_ASSETS, Better::Higher, "1")]),
        ),
    );
    assert_eq!(
        answer.order,
        Order::Only(Only {
            company: Company {
                cik: cik(1),
                year: duration(YEAR.0, YEAR.1),
                passed_over: Vec::new(),
            },
            figures: vec![Unplaced {
                metric: RETURN_ON_ASSETS.into(),
                figure: "0.04".into(),
                notes: Vec::new(),
            }],
        })
    );
    assert_eq!(answer.made.scored, 1);
    assert_eq!(answer.apart.len(), 1);
}

// Notes: handed on beside the figure, and read by nothing.

const OTHER_SIGN: [&str; 2] = ["stated_otherwise", "stated_otherwise.other_sign"];
const OTHER_SIZE: [&str; 2] = ["stated_otherwise", "stated_otherwise.other_size"];
const BOTH_SHAPES: [&str; 3] = [
    "stated_otherwise",
    "stated_otherwise.other_sign",
    "stated_otherwise.other_size",
];

/// The notes the worked set is handed with, by company and metric: a note of
/// each shape and of both, on a company at each end of the order, on one of
/// the two that tie, on one listed apart and on a figure outside its range.
const NOTED: [(&str, &str, &[&str]); 6] = [
    ("Alder", RETURN_ON_ASSETS, &OTHER_SIGN),
    ("Cedar", RETURN_ON_ASSETS, &OTHER_SIZE),
    ("Cedar", CURRENT_RATIO, &BOTH_SHAPES),
    ("Juniper", DEBT_TO_EQUITY, &OTHER_SIZE),
    ("Dune", DEBT_TO_EQUITY, &OTHER_SIGN),
    ("Hazel", RETURN_ON_ASSETS, &OTHER_SIGN),
];

fn notes_of(name: &str, metric: &str) -> Vec<Box<str>> {
    NOTED
        .iter()
        .find(|(noted, on, _)| *noted == name && *on == metric)
        .map_or_else(Vec::new, |(_, _, notes)| {
            notes.iter().map(|note| Box::from(*note)).collect()
        })
}

/// The worked set, each figure [`NOTED`] names carrying its notes.
fn worked_with_notes() -> Stored {
    let stored = worked();
    let rows = stored
        .rows
        .into_iter()
        .map(|row| {
            let name = NAMES[(1..=NAMES.len())
                .position(|at| cik(at) == row.cik)
                .expect("a worked company")];
            Row {
                cells: row
                    .cells
                    .into_iter()
                    .map(|cell| match cell.found {
                        Found::Value { figure, .. } => Cell {
                            found: Found::Value {
                                figure,
                                notes: notes_of(name, &cell.metric),
                            },
                            ..cell
                        },
                        _ => cell,
                    })
                    .collect(),
                ..row
            }
        })
        .collect();
    Stored { rows, ..stored }
}

/// `answer` with every note taken off the figures of its order.
fn without_notes(answer: Answer) -> Answer {
    let order = match answer.order {
        Order::Scored(scored) => Order::Scored(
            scored
                .into_iter()
                .map(|scored| Scored {
                    criteria: scored
                        .criteria
                        .into_iter()
                        .map(|placed| Placed {
                            notes: Vec::new(),
                            ..placed
                        })
                        .collect(),
                    ..scored
                })
                .collect(),
        ),
        Order::Only(only) => Order::Only(Only {
            figures: only
                .figures
                .into_iter()
                .map(|figure| Unplaced {
                    notes: Vec::new(),
                    ..figure
                })
                .collect(),
            ..only
        }),
        passing @ Order::Passing(_) => passing,
    };
    Answer { order, ..answer }
}

#[test]
fn the_worked_set_keeps_its_places_scores_and_shares_with_notes_and_without() {
    let plain = ranked(&worked(), &worked_request());
    let with_notes = ranked(&worked_with_notes(), &worked_request());

    assert_ne!(with_notes, plain, "no note reached the answer");
    assert_eq!(without_notes(with_notes.clone()), plain);

    let got: Vec<(usize, Box<str>, &str, Vec<&str>)> = scored(&with_notes)
        .iter()
        .map(|scored| {
            (
                scored.place,
                scored.company.cik.clone(),
                &*scored.score,
                scored
                    .criteria
                    .iter()
                    .map(|placed| &*placed.share)
                    .collect(),
            )
        })
        .collect();
    let expected: Vec<(usize, Box<str>, &str, Vec<&str>)> = SHARES
        .iter()
        .map(|(place, name, score, shares)| (*place, cik_of(name), *score, shares.to_vec()))
        .collect();
    assert_eq!(got, expected);
}

#[test]
fn each_scored_figure_carries_its_notes_as_handed_and_no_other() {
    let answer = ranked(&worked_with_notes(), &worked_request());
    for scored in scored(&answer) {
        let name = NAMES[scored_at(&scored.company)];
        for placed in &scored.criteria {
            assert_eq!(
                placed.notes,
                notes_of(name, &placed.metric),
                "{name} {}",
                placed.metric
            );
        }
    }
    let carried = scored(&answer)
        .iter()
        .flat_map(|scored| &scored.criteria)
        .filter(|placed| !placed.notes.is_empty())
        .count();
    assert_eq!(carried, 4, "Alder's, Cedar's two and Juniper's");
}

#[test]
fn a_noted_company_is_listed_apart_and_screened_out_as_it_is_without_notes() {
    let screened = request(
        AS_OF,
        vec![within(RETURN_ON_ASSETS, Some(("0.05", true)), None)],
        worked_request().ranking,
    );
    for request in [worked_request(), screened] {
        let plain = ranked(&worked(), &request);
        let with_notes = ranked(&worked_with_notes(), &request);
        assert_eq!(with_notes.apart, plain.apart);
        assert_eq!(with_notes.screened_out, plain.screened_out);
        assert_eq!(with_notes.made, plain.made);
        assert_eq!(without_notes(with_notes), plain);
    }

    let alone = request(
        AS_OF,
        vec![within(RETURN_ON_ASSETS, Some(("0.05", true)), None)],
        None,
    );
    assert_eq!(
        ranked(&worked_with_notes(), &alone),
        ranked(&worked(), &alone)
    );
}

#[test]
fn the_one_company_that_would_be_scored_carries_its_figures_notes() {
    let stored = |cell: Cell| Stored {
        filers: vec![filer(&cik(1)), filer(&cik(2))],
        rows: vec![
            row(&cik(1), duration(YEAR.0, YEAR.1), vec![cell]),
            row(
                &cik(2),
                duration(YEAR.0, YEAR.1),
                vec![absent(RETURN_ON_ASSETS, &["declined"])],
            ),
        ],
    };
    let request = request(
        AS_OF,
        Vec::new(),
        ranking(vec![criterion(RETURN_ON_ASSETS, Better::Higher, "1")]),
    );
    let with_notes = ranked(
        &stored(noted(RETURN_ON_ASSETS, "0.04", &OTHER_SIGN)),
        &request,
    );
    assert_eq!(
        with_notes.order,
        Order::Only(Only {
            company: Company {
                cik: cik(1),
                year: duration(YEAR.0, YEAR.1),
                passed_over: Vec::new(),
            },
            figures: vec![Unplaced {
                metric: RETURN_ON_ASSETS.into(),
                figure: "0.04".into(),
                notes: OTHER_SIGN.iter().map(|note| Box::from(*note)).collect(),
            }],
        })
    );
    assert_eq!(
        without_notes(with_notes),
        ranked(&stored(value(RETURN_ON_ASSETS, "0.04")), &request)
    );
}

#[test]
fn no_company_scored_gives_an_empty_order() {
    let stored = Stored {
        filers: vec![filer(&cik(1))],
        rows: vec![row(
            &cik(1),
            duration(YEAR.0, YEAR.1),
            vec![absent(RETURN_ON_ASSETS, &["declined"])],
        )],
    };
    let answer = ranked(
        &stored,
        &request(
            AS_OF,
            Vec::new(),
            ranking(vec![criterion(RETURN_ON_ASSETS, Better::Higher, "1")]),
        ),
    );
    assert_eq!(answer.order, Order::Scored(Vec::new()));
    assert_eq!(answer.made.scored, 0);
}

#[test]
fn every_answer_records_the_request_the_ranking_version_and_each_filers_written_time() {
    let request = worked_request();
    let answer = ranked(&worked(), &request);
    assert_eq!(answer.made.request, request);
    assert_eq!(answer.made.ranking_version.get(), 2);
    let written: Vec<(Box<str>, Box<str>)> = (1..=NAMES.len())
        .map(|at| (cik(at), WRITTEN.into()))
        .collect();
    assert_eq!(answer.made.written, written);
}

// Which row each company is read at.

/// The one company of `rows`, ranked on return on assets and debt to equity
/// at `as_of`.
fn read_alone(rows: Vec<Row>, as_of: &str) -> Answer {
    let filers = vec![filer(&cik(1)), filer(&cik(2))];
    let other = [
        row(
            &cik(2),
            duration(YEAR.0, YEAR.1),
            vec![value(RETURN_ON_ASSETS, "0.01")],
        ),
        row(&cik(2), instant(YEAR_END), vec![value(DEBT_TO_EQUITY, "9")]),
    ];
    ranked(
        &Stored {
            filers,
            rows: rows.into_iter().chain(other).collect(),
        },
        &request(
            as_of,
            Vec::new(),
            ranking(vec![
                criterion(RETURN_ON_ASSETS, Better::Higher, "1"),
                criterion(DEBT_TO_EQUITY, Better::Lower, "1"),
            ]),
        ),
    )
}

fn first_company(answer: &Answer) -> Company {
    scored(answer)
        .iter()
        .find(|scored| scored.company.cik == cik(1))
        .map(|scored| scored.company.clone())
        .or_else(|| {
            answer
                .apart
                .iter()
                .find(|apart| apart.cik == cik(1))
                .and_then(|apart| apart.read.clone())
        })
        .expect("the first company is read")
}

#[test]
fn the_latest_year_is_read_over_a_quarter_ending_later() {
    let answer = read_alone(
        vec![
            row(
                &cik(1),
                duration("2024-01-01", "2024-12-31"),
                vec![value(RETURN_ON_ASSETS, "0.02")],
            ),
            row(
                &cik(1),
                duration(YEAR.0, YEAR.1),
                vec![value(RETURN_ON_ASSETS, "0.05")],
            ),
            row(
                &cik(1),
                duration("2026-01-01", "2026-09-30"),
                vec![value(RETURN_ON_ASSETS, "0.5")],
            ),
            row(
                &cik(1),
                duration("2026-07-01", "2026-09-30"),
                vec![value(RETURN_ON_ASSETS, "0.6")],
            ),
            row(
                &cik(1),
                instant("2024-12-31"),
                vec![value(DEBT_TO_EQUITY, "0.3")],
            ),
            row(
                &cik(1),
                instant(YEAR_END),
                vec![value(DEBT_TO_EQUITY, "0.4")],
            ),
            row(
                &cik(1),
                instant("2026-09-30"),
                vec![value(DEBT_TO_EQUITY, "0.1")],
            ),
        ],
        AS_OF,
    );
    let first = &scored(&answer)[0];
    assert_eq!(first.company.cik, cik(1));
    assert_eq!(first.company.year, duration(YEAR.0, YEAR.1));
    assert_eq!(first.company.year_end(), YEAR_END);
    let figures: Vec<&str> = first
        .criteria
        .iter()
        .map(|placed| &*placed.figure)
        .collect();
    assert_eq!(figures, ["0.05", "0.4"]);
}

#[test]
fn a_year_ending_after_the_as_of_date_is_not_read() {
    let answer = read_alone(
        vec![
            row(
                &cik(1),
                duration(YEAR.0, YEAR.1),
                vec![value(RETURN_ON_ASSETS, "0.05")],
            ),
            row(
                &cik(1),
                duration("2026-01-01", "2026-12-31"),
                vec![value(RETURN_ON_ASSETS, "0.5")],
            ),
            row(
                &cik(1),
                instant(YEAR_END),
                vec![value(DEBT_TO_EQUITY, "0.4")],
            ),
            row(
                &cik(1),
                instant("2026-12-31"),
                vec![value(DEBT_TO_EQUITY, "0.1")],
            ),
        ],
        AS_OF,
    );
    assert_eq!(first_company(&answer).year, duration(YEAR.0, YEAR.1));
}

#[test]
fn a_newer_year_overlapped_by_another_is_passed_over_and_the_answer_says_so() {
    let overlapping = duration("2025-04-01", "2026-03-31");
    let answer = read_alone(
        vec![
            row(
                &cik(1),
                duration("2024-01-01", "2024-12-31"),
                vec![value(RETURN_ON_ASSETS, "0.02")],
            ),
            row(
                &cik(1),
                duration(YEAR.0, YEAR.1),
                vec![value(RETURN_ON_ASSETS, "0.05")],
            ),
            row(
                &cik(1),
                overlapping.clone(),
                vec![value(RETURN_ON_ASSETS, "0.07")],
            ),
            row(
                &cik(1),
                instant("2024-12-31"),
                vec![value(DEBT_TO_EQUITY, "0.3")],
            ),
            row(
                &cik(1),
                instant(YEAR_END),
                vec![value(DEBT_TO_EQUITY, "0.4")],
            ),
            row(
                &cik(1),
                instant("2026-03-31"),
                vec![value(DEBT_TO_EQUITY, "0.1")],
            ),
        ],
        "2026-05-01",
    );
    let first = &scored(&answer)
        .iter()
        .find(|scored| scored.company.cik == cik(1))
        .expect("the first company is scored");
    assert_eq!(first.company.year, duration("2024-01-01", "2024-12-31"));
    assert_eq!(
        first.company.passed_over,
        [duration(YEAR.0, YEAR.1), overlapping]
    );
    let figures: Vec<&str> = first
        .criteria
        .iter()
        .map(|placed| &*placed.figure)
        .collect();
    assert_eq!(figures, ["0.02", "0.3"]);
}

#[test]
fn a_filer_with_no_year_is_listed_apart_with_the_years_passed_over() {
    let answer = read_alone(
        vec![
            row(
                &cik(1),
                duration(YEAR.0, YEAR.1),
                vec![value(RETURN_ON_ASSETS, "0.05")],
            ),
            row(
                &cik(1),
                duration("2024-10-01", "2025-09-30"),
                vec![value(RETURN_ON_ASSETS, "0.07")],
            ),
            row(
                &cik(1),
                duration("2025-10-01", "2025-12-31"),
                vec![value(RETURN_ON_ASSETS, "0.01")],
            ),
        ],
        AS_OF,
    );
    assert_eq!(
        *apart(&answer, &cik(1)),
        Apart {
            cik: cik(1),
            read: None,
            reasons: vec![Why::NoYear {
                passed_over: vec![
                    duration("2024-10-01", "2025-09-30"),
                    duration(YEAR.0, YEAR.1)
                ],
            }],
        }
    );
}

#[test]
fn a_balance_with_no_instant_at_the_years_end_has_no_figure_and_no_earlier_year_stands_in() {
    let answer = read_alone(
        vec![
            row(
                &cik(1),
                duration("2024-01-01", "2024-12-31"),
                vec![value(RETURN_ON_ASSETS, "0.02")],
            ),
            row(
                &cik(1),
                duration(YEAR.0, YEAR.1),
                vec![value(RETURN_ON_ASSETS, "0.05")],
            ),
            row(
                &cik(1),
                instant("2024-12-31"),
                vec![value(DEBT_TO_EQUITY, "0.3")],
            ),
            row(
                &cik(1),
                instant("2025-12-30"),
                vec![value(DEBT_TO_EQUITY, "0.4")],
            ),
        ],
        AS_OF,
    );
    assert_eq!(
        *apart(&answer, &cik(1)),
        Apart {
            cik: cik(1),
            read: Some(Company {
                cik: cik(1),
                year: duration(YEAR.0, YEAR.1),
                passed_over: Vec::new(),
            }),
            reasons: vec![struck(
                DEBT_TO_EQUITY,
                Struck::NoInstant {
                    at: YEAR_END.into()
                }
            )],
        }
    );
}

#[test]
fn a_latest_year_lacking_a_figure_is_not_read_at_an_older_one() {
    let answer = read_alone(
        vec![
            row(
                &cik(1),
                duration("2024-01-01", "2024-12-31"),
                vec![value(RETURN_ON_ASSETS, "0.02")],
            ),
            row(
                &cik(1),
                duration(YEAR.0, YEAR.1),
                vec![absent(RETURN_ON_ASSETS, &["input_unknown"])],
            ),
            row(
                &cik(1),
                instant("2024-12-31"),
                vec![value(DEBT_TO_EQUITY, "0.3")],
            ),
            row(
                &cik(1),
                instant(YEAR_END),
                vec![value(DEBT_TO_EQUITY, "0.4")],
            ),
        ],
        AS_OF,
    );
    let listed = apart(&answer, &cik(1));
    assert_eq!(
        listed.read.as_ref().map(|company| &company.year),
        Some(&duration(YEAR.0, YEAR.1))
    );
    assert_eq!(
        listed.reasons,
        [struck(
            RETURN_ON_ASSETS,
            Struck::Absent {
                reasons: vec!["input_unknown".into()]
            }
        )]
    );
}

/// What a company whose only year runs `start` to `end` comes to at `as_of`,
/// beside a company whose year is always in date.
fn of_a_year_at(start: &str, end: &str, as_of: &str) -> Result<(), Vec<Why>> {
    let answer = read_alone(
        vec![
            row(
                &cik(1),
                duration(start, end),
                vec![value(RETURN_ON_ASSETS, "0.05")],
            ),
            row(&cik(1), instant(end), vec![value(DEBT_TO_EQUITY, "0.4")]),
        ],
        as_of,
    );
    match answer.apart.iter().find(|apart| apart.cik == cik(1)) {
        Some(apart) => Err(apart.reasons.clone()),
        None => Ok(()),
    }
}

#[test]
fn the_out_of_date_limit_moves_on_the_first_of_june() {
    let out_of_date = |end: &str| {
        Err(vec![Why::OutOfDate {
            year_end: end.into(),
        }])
    };
    // The record's two dates.
    assert_eq!(
        of_a_year_at("2024-01-01", "2024-12-31", "2026-12-17"),
        out_of_date("2024-12-31")
    );
    assert_eq!(
        of_a_year_at("2024-02-01", "2025-01-31", "2026-12-17"),
        Ok(())
    );
    assert_eq!(
        of_a_year_at("2023-01-01", "2023-12-31", "2026-03-01"),
        out_of_date("2023-12-31")
    );
    assert_eq!(
        of_a_year_at("2023-02-01", "2024-01-31", "2026-03-01"),
        Ok(())
    );

    // Either side of the first of June: a December year two years before
    // is in date until the last of May, and out of date from June.
    for (as_of, expected) in [
        ("2026-05-31", Ok(())),
        ("2026-06-01", out_of_date("2024-12-31")),
        ("2026-06-02", out_of_date("2024-12-31")),
        ("2026-05-30", Ok(())),
    ] {
        assert_eq!(
            of_a_year_at("2024-01-01", "2024-12-31", as_of),
            expected,
            "{as_of}"
        );
    }
    // And a year ending in the calendar year before is in date either side.
    for as_of in ["2026-05-31", "2026-06-01"] {
        assert_eq!(of_a_year_at(YEAR.0, YEAR.1, as_of), Ok(()), "{as_of}");
    }
}

// Ranges, each at zero and either side of it.

/// Whether `figure` of `metric` gets a place, or the reason it does not.
fn placed(metric: &str, figure: &str) -> Result<(), Struck> {
    let stored = Stored {
        filers: vec![filer(&cik(1)), filer(&cik(2))],
        rows: [(cik(1), figure), (cik(2), "0.5")]
            .iter()
            .flat_map(|(cik, figure)| {
                [
                    row(cik, duration(YEAR.0, YEAR.1), vec![value(metric, figure)]),
                    row(cik, instant(YEAR_END), vec![value(metric, figure)]),
                ]
            })
            .collect(),
    };
    let answer = ranked(
        &stored,
        &request(
            AS_OF,
            Vec::new(),
            ranking(vec![criterion(metric, Better::Higher, "1")]),
        ),
    );
    match answer.apart.as_slice() {
        [] => Ok(()),
        [apart] => match apart.reasons.as_slice() {
            [Why::Struck { struck, .. }] => Err(struck.clone()),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

/// Whether `figure` of `metric` matches a condition with no bound, or the
/// reason it cannot.
fn matched(metric: &str, figure: &str) -> Result<(), Struck> {
    let stored = Stored {
        filers: vec![filer(&cik(1))],
        rows: vec![
            row(
                &cik(1),
                duration(YEAR.0, YEAR.1),
                vec![value(metric, figure)],
            ),
            row(&cik(1), instant(YEAR_END), vec![value(metric, figure)]),
        ],
    };
    let answer = ranked(
        &stored,
        &request(AS_OF, vec![within(metric, None, None)], None),
    );
    match (passing(&answer).as_slice(), answer.apart.as_slice()) {
        ([_], []) => Ok(()),
        ([], [apart]) => match apart.reasons.as_slice() {
            [Why::Struck { struck, .. }] => Err(struck.clone()),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn each_range_holds_at_zero_and_either_side_of_it() {
    let outside = |range| Err(Struck::OutsideRange { range });
    let cases = [
        (
            DEBT_TO_EQUITY,
            [outside(Range::AtZeroOrAbove), Ok(()), Ok(())],
        ),
        (
            "dividend_payout_on_earnings",
            [outside(Range::AboveZero), outside(Range::AboveZero), Ok(())],
        ),
        (
            "dividend_payout_on_free_cash_flow",
            [outside(Range::AboveZero), outside(Range::AboveZero), Ok(())],
        ),
        (
            "dividend_payout_per_share",
            [outside(Range::AboveZero), outside(Range::AboveZero), Ok(())],
        ),
        ("net_margin", [Ok(()), Ok(()), Ok(())]),
    ];
    for (metric, expected) in cases {
        for (figure, expected) in ["-0.01", "0", "0.01"].iter().zip(expected) {
            assert_eq!(
                placed(metric, figure),
                expected,
                "{metric} placed at {figure}"
            );
            assert_eq!(
                matched(metric, figure),
                expected,
                "{metric} matched at {figure}"
            );
        }
    }
}

// The table.

#[test]
fn every_metric_of_the_catalogue_is_placed_in_the_table_exactly_once() {
    for name in metric_names() {
        let placed = table().iter().filter(|(placed, _)| *placed == name).count();
        assert_eq!(placed, 1, "{name} is placed {placed} times");
    }
    for (placed, _) in table() {
        assert!(
            metric_names().any(|name| name == *placed),
            "{placed} is in the table and not in the catalogue"
        );
    }
}

/// The catalogue's names, numbered from one as the record numbers them.
fn numbered(numbers: impl IntoIterator<Item = usize>) -> Vec<&'static str> {
    let names: Vec<&str> = metric_names().collect();
    numbers
        .into_iter()
        .map(|number| names[number - 1])
        .collect()
}

fn refusal(request: &Request) -> Refusal {
    rank(&worked(), request).expect_err("the request is ranked")
}

fn screening(metric: &str) -> Request {
    request(
        AS_OF,
        vec![Condition::NotHeld {
            metric: metric.into(),
        }],
        None,
    )
}

fn ranking_on(metric: &str) -> Request {
    request(
        AS_OF,
        Vec::new(),
        ranking(vec![criterion(metric, Better::Higher, "1")]),
    )
}

#[test]
fn metrics_17_to_22_are_placed_for_a_screen_and_a_ranking_alike_with_any_sign() {
    let placed_with_their_sign = numbered(17..=22);
    assert_eq!(
        placed_with_their_sign,
        [
            "return_on_equity",
            "return_on_common_equity",
            "return_on_capital_employed",
            "return_on_invested_capital",
            "retention_per_share",
            "sustainable_growth_on_common_equity"
        ]
    );
    for metric in placed_with_their_sign {
        let held = table()
            .iter()
            .find(|(placed, _)| *placed == metric)
            .map(|(_, held)| *held);
        assert_eq!(held, Some(Use::Ranked { range: Range::Any }), "{metric}");
        for figure in ["-0.01", "0", "0.01"] {
            assert_eq!(
                placed(metric, figure),
                Ok(()),
                "{metric} placed at {figure}"
            );
            assert_eq!(
                matched(metric, figure),
                Ok(()),
                "{metric} matched at {figure}"
            );
        }
    }
}

/// A ranking on `metric` alone, the higher the better, over one company for
/// each of `figures`: the `at`th company's figure over the year is the
/// `at`th.
fn ranked_on_alone(metric: &str, figures: &[&str]) -> Answer {
    let ciks: Vec<Box<str>> = (1..=figures.len()).map(cik).collect();
    ranked(
        &Stored {
            filers: ciks.iter().map(|cik| filer(cik)).collect(),
            rows: ciks
                .iter()
                .zip(figures)
                .map(|(cik, figure)| {
                    row(cik, duration(YEAR.0, YEAR.1), vec![value(metric, figure)])
                })
                .collect(),
        },
        &request(
            AS_OF,
            Vec::new(),
            ranking(vec![criterion(metric, Better::Higher, "1")]),
        ),
    )
}

/// A company scored on one criterion: its place, CIK, figure and share.
type Placing = (usize, Box<str>, Box<str>, Box<str>);

fn placings(answer: &Answer) -> Vec<Placing> {
    scored(answer)
        .iter()
        .map(|scored| match scored.criteria.as_slice() {
            [placed] => (
                scored.place,
                scored.company.cik.clone(),
                placed.figure.clone(),
                placed.share.clone(),
            ),
            other => panic!("{other:?}"),
        })
        .collect()
}

/// The first and third company made a profit and the second a loss, each
/// over an average capital above zero, so the loss reads as the lowest.
#[test]
fn a_return_over_a_positive_capital_is_placed_with_its_sign_on_a_profit_and_a_loss() {
    for metric in numbered(17..=20) {
        let answer = ranked_on_alone(metric, &["0.12", "-0.05", "0.03"]);
        assert!(answer.apart.is_empty(), "{metric}: {:?}", answer.apart);
        assert_eq!(
            placings(&answer),
            [
                (1, cik(1), "0.12".into(), "1".into()),
                (2, cik(3), "0.03".into(), "0.5".into()),
                (3, cik(2), "-0.05".into(), "0".into())
            ],
            "{metric}"
        );
    }
}

/// A row of a filed history at `period`, each of `given` read as stated and
/// every other concept read as 7.
fn filed(period: Period, given: &[(Concept, &str)]) -> canonical_concepts::Row {
    support::row_at(
        period,
        std::array::from_fn(|at| {
            let amount = given
                .iter()
                .find(|(concept, _)| *concept == Concept::ALL[at])
                .map_or("7", |(_, amount)| *amount);
            support::read(amount)
        }),
    )
}

/// The first company's return on capital employed is absent as analyze
/// writes it over total assets of 300 at both ends of the year and current
/// liabilities of 400 then 500, and handed in as store keeps it.
#[test]
fn a_return_declined_under_a_negative_capital_is_listed_apart_with_its_reason() {
    let metric = "return_on_capital_employed";
    let year = duration(YEAR.0, YEAR.1);
    let balances = |total_assets, current_liabilities| {
        [
            (Concept::TotalAssets, total_assets),
            (Concept::CurrentLiabilities, current_liabilities),
        ]
    };
    let history = History::of(
        cik(1),
        vec![
            filed(year.clone(), &[(Concept::OperatingIncome, "5")]),
            filed(instant("2024-12-31"), &balances("300", "400")),
            filed(instant(YEAR_END), &balances("300", "500")),
        ],
    );
    let handed = analyze(history, None, &Settings::preset()).expect("no crossing is handed");
    let outcome = handed
        .results()
        .iter()
        .find(|results| *results.period() == year)
        .and_then(|results| results.metrics().iter().find(|held| &*held.name == metric))
        .map(|held| held.outcome.clone())
        .expect("the metric is stated over the year");
    let Outcome::Absent { reasons } = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(
        reasons.each().map(Reason::names).collect::<Vec<_>>(),
        [&Names::Declined {
            condition: "negative_capital_employed".into()
        }]
    );
    let kept: Vec<&str> = reasons
        .each()
        .map(|reason| ReasonName::of(reason.names()).name())
        .collect();

    let rows = [(2, "0.2"), (3, "-0.1")]
        .map(|(at, figure)| row(&cik(at), year.clone(), vec![value(metric, figure)]));
    let stored = Stored {
        filers: (1..=3).map(|at| filer(&cik(at))).collect(),
        rows: [row(&cik(1), year.clone(), vec![absent(metric, &kept)])]
            .into_iter()
            .chain(rows)
            .collect(),
    };
    let answer = ranked(
        &stored,
        &request(
            AS_OF,
            Vec::new(),
            ranking(vec![criterion(metric, Better::Higher, "1")]),
        ),
    );
    assert_eq!(
        answer.apart,
        [Apart {
            cik: cik(1),
            read: Some(Company {
                cik: cik(1),
                year,
                passed_over: Vec::new(),
            }),
            reasons: vec![struck(
                metric,
                Struck::Absent {
                    reasons: vec!["declined".into()]
                }
            )],
        }]
    );
    assert_eq!(
        placings(&answer),
        [
            (1, cik(2), "0.2".into(), "1".into()),
            (2, cik(3), "-0.1".into(), "0".into())
        ]
    );
}

/// The second company paid out 1.2 a share over earnings of 1 a share, and
/// kept less than nothing.
#[test]
fn a_retention_below_zero_over_a_profit_is_placed_with_its_sign() {
    for metric in numbered(21..=22) {
        let answer = ranked_on_alone(metric, &["0.6", "-0.2", "0.3"]);
        assert!(answer.apart.is_empty(), "{metric}: {:?}", answer.apart);
        assert_eq!(
            placings(&answer),
            [
                (1, cik(1), "0.6".into(), "1".into()),
                (2, cik(3), "0.3".into(), "0.5".into()),
                (3, cik(2), "-0.2".into(), "0".into())
            ],
            "{metric}"
        );
    }
}

#[test]
fn the_four_values_per_share_are_refused_and_the_nine_signals_are_screened_not_ranked() {
    for metric in numbered([24, 27, 54, 56]) {
        let refused = Refusal::NotUsable {
            metric: metric.into(),
            held: Use::No,
        };
        assert_eq!(refusal(&screening(metric)), refused, "{metric} screened");
        assert_eq!(refusal(&ranking_on(metric)), refused, "{metric} ranked");
    }
    for metric in numbered(37..=45) {
        assert_eq!(
            refusal(&ranking_on(metric)),
            Refusal::NotUsable {
                metric: metric.into(),
                held: Use::Screened,
            },
            "{metric} ranked"
        );
        assert!(
            !matches!(
                rank(&worked(), &screening(metric)),
                Err(Refusal::NotUsable { .. })
            ),
            "{metric} screened"
        );
    }
}

// Refused before anything is read, and after.

#[test]
fn each_request_the_record_refuses_is_refused_naming_its_cause() {
    let one = |criteria: Vec<Criterion>| request(AS_OF, Vec::new(), ranking(criteria));
    let roa = |weight: &str| criterion(RETURN_ON_ASSETS, Better::Higher, weight);
    let cases = [
        (one(Vec::new()), Refusal::NoCriterion),
        (
            ranking_on("return_on_everything"),
            Refusal::NotInCatalogue {
                metric: "return_on_everything".into(),
            },
        ),
        (
            screening("return_on_everything"),
            Refusal::NotInCatalogue {
                metric: "return_on_everything".into(),
            },
        ),
        (
            one(vec![roa("0")]),
            Refusal::WeightNotAboveZero {
                metric: RETURN_ON_ASSETS.into(),
                weight: "0".into(),
            },
        ),
        (
            one(vec![roa("-1")]),
            Refusal::WeightNotAboveZero {
                metric: RETURN_ON_ASSETS.into(),
                weight: "-1".into(),
            },
        ),
        (
            one(vec![roa("1e2")]),
            Refusal::WeightNotAboveZero {
                metric: RETURN_ON_ASSETS.into(),
                weight: "1e2".into(),
            },
        ),
        (
            one(vec![roa(".5")]),
            Refusal::WeightNotAboveZero {
                metric: RETURN_ON_ASSETS.into(),
                weight: ".5".into(),
            },
        ),
        (
            one(vec![
                roa("1"),
                criterion(RETURN_ON_ASSETS, Better::Lower, "2"),
            ]),
            Refusal::MetricTwice {
                metric: RETURN_ON_ASSETS.into(),
            },
        ),
        (
            request(
                AS_OF,
                vec![within(RETURN_ON_ASSETS, Some(("0.1.2", true)), None)],
                None,
            ),
            Refusal::BoundNotAFigure {
                metric: RETURN_ON_ASSETS.into(),
                bound: "0.1.2".into(),
            },
        ),
        (
            request(
                AS_OF,
                vec![within(RETURN_ON_ASSETS, None, Some(("ten", false)))],
                None,
            ),
            Refusal::BoundNotAFigure {
                metric: RETURN_ON_ASSETS.into(),
                bound: "ten".into(),
            },
        ),
        (
            request(
                AS_OF,
                vec![within(
                    RETURN_ON_ASSETS,
                    Some(("0.2", true)),
                    Some(("0.1", true)),
                )],
                None,
            ),
            Refusal::LowerAboveUpper {
                metric: RETURN_ON_ASSETS.into(),
            },
        ),
        (
            request("2026-02-30", Vec::new(), None),
            Refusal::AsOfNotADate {
                as_of: "2026-02-30".into(),
            },
        ),
        (
            request("17 December 2026", Vec::new(), None),
            Refusal::AsOfNotADate {
                as_of: "17 December 2026".into(),
            },
        ),
        (
            ranking_on("price_to_sales"),
            Refusal::NoValuationDate {
                metric: "price_to_sales".into(),
            },
        ),
        (
            request(
                AS_OF,
                Vec::new(),
                Some(Ranking {
                    criteria: vec![roa("1")],
                    valuation_date: Some("2026-13-01".into()),
                }),
            ),
            Refusal::ValuationDateNotADate {
                valuation_date: "2026-13-01".into(),
            },
        ),
    ];
    for (request, refused) in cases {
        assert_eq!(refusal(&request), refused, "{request:?}");
        assert!(!refused.to_string().is_empty());
    }
}

#[test]
fn equal_bounds_are_no_refusal() {
    let answer = ranked(
        &worked(),
        &request(
            AS_OF,
            vec![within(
                RETURN_ON_ASSETS,
                Some(("0.06", true)),
                Some(("0.06", true)),
            )],
            None,
        ),
    );
    assert_eq!(passing(&answer), [&*cik_of("Birch"), &*cik_of("Cedar")]);
}

#[test]
fn a_metric_no_row_handed_holds_is_refused_after_the_read_and_named() {
    let request = request(
        AS_OF,
        vec![within("gross_margin", Some(("0.1", true)), None)],
        ranking(vec![
            criterion("piotroski_f_score", Better::Higher, "1"),
            criterion(RETURN_ON_ASSETS, Better::Higher, "1"),
        ]),
    );
    assert_eq!(
        refusal(&request),
        Refusal::Unheld {
            metrics: vec!["gross_margin".into(), "piotroski_f_score".into()],
        }
    );
}

#[test]
fn a_filer_or_a_row_handed_twice_is_refused() {
    let mut twice = worked();
    twice.filers.push(filer(&cik(3)));
    assert_eq!(
        rank(&twice, &worked_request()),
        Err(Refusal::FilerTwice { cik: cik(3) })
    );
    let mut twice = worked();
    twice.rows.push(row(&cik(2), instant(YEAR_END), Vec::new()));
    assert_eq!(
        rank(&twice, &worked_request()),
        Err(Refusal::RowTwice {
            cik: cik(2),
            period: instant(YEAR_END),
        })
    );
}

// The screen.

#[test]
fn a_screen_alone_returns_the_passing_companies_in_cik_order() {
    let answer = ranked(
        &worked(),
        &request(
            AS_OF,
            vec![within(RETURN_ON_ASSETS, Some(("0.05", false)), None)],
            None,
        ),
    );
    let names: Vec<Box<str>> = ["Alder", "Birch", "Cedar", "Fir", "Hazel"]
        .iter()
        .map(|name| cik_of(name))
        .collect();
    let names: Vec<&str> = names.iter().map(|cik| &**cik).collect();
    assert_eq!(passing(&answer), names);
    assert_eq!(answer.made.scored, names.len());
    assert!(answer.apart.is_empty());
    let out: Vec<&str> = answer
        .screened_out
        .iter()
        .map(|out| &*out.company.cik)
        .collect();
    let expected: Vec<Box<str>> = ["Dune", "Elm", "Gorse", "Ivy", "Juniper"]
        .iter()
        .map(|name| cik_of(name))
        .collect();
    assert_eq!(out, expected.iter().map(|cik| &**cik).collect::<Vec<_>>());
}

#[test]
fn a_screened_out_company_names_the_first_condition_it_failed() {
    let failed_first = within(DEBT_TO_EQUITY, None, Some(("0.5", true)));
    let failed_second = within(CURRENT_RATIO, Some(("2", true)), None);
    let answer = ranked(
        &worked(),
        &request(
            AS_OF,
            vec![failed_first.clone(), failed_second.clone()],
            None,
        ),
    );
    let failed = |name: &str| {
        answer
            .screened_out
            .iter()
            .find(|out| out.company.cik == cik_of(name))
            .map(|out| out.failed.clone())
    };
    assert_eq!(failed("Birch"), Some(failed_first));
    assert_eq!(failed("Alder"), Some(failed_second));
    assert_eq!(failed("Cedar"), None);
}

#[test]
fn a_bound_never_matches_an_absence_on_either_side() {
    for condition in [
        within(DEBT_TO_EQUITY, Some(("-100", true)), None),
        within(DEBT_TO_EQUITY, None, Some(("100", true))),
        within(DEBT_TO_EQUITY, Some(("-100", true)), Some(("100", true))),
        within(DEBT_TO_EQUITY, None, None),
    ] {
        let answer = ranked(&worked(), &request(AS_OF, vec![condition.clone()], None));
        assert!(
            answer
                .screened_out
                .iter()
                .any(|out| out.company.cik == cik_of("Hazel") && out.failed == condition),
            "{condition:?}"
        );
        assert!(!passing(&answer).contains(&&*cik_of("Hazel")));
    }
}

#[test]
fn an_absence_and_a_metric_not_held_are_screened_for() {
    let banks = ranked(
        &worked(),
        &request(
            AS_OF,
            vec![Condition::Absent {
                metric: CURRENT_RATIO.into(),
                reason: Some(ReasonName::InputNotApplicable),
            }],
            None,
        ),
    );
    assert_eq!(passing(&banks), [&*cik_of("Gorse")]);

    let any_absence = ranked(
        &worked(),
        &request(
            AS_OF,
            vec![Condition::Absent {
                metric: DEBT_TO_EQUITY.into(),
                reason: None,
            }],
            None,
        ),
    );
    assert_eq!(passing(&any_absence), [&*cik_of("Hazel")]);

    let mut stored = worked();
    stored.rows[0].cells[0] = Cell {
        metric: RETURN_ON_ASSETS.into(),
        found: Found::NotHeld,
    };
    let not_held = ranked(
        &stored,
        &request(
            AS_OF,
            vec![Condition::NotHeld {
                metric: RETURN_ON_ASSETS.into(),
            }],
            None,
        ),
    );
    assert_eq!(passing(&not_held), [&*cik_of("Alder")]);
}

#[test]
fn an_absence_under_a_reason_matches_the_reason_store_names_among_its_shapes() {
    let mut stored = worked();
    stored.rows[0].cells[0] = absent(RETURN_ON_ASSETS, &["no_price", "no_price.not_asked"]);
    let under = |reason| {
        ranked(
            &stored,
            &request(
                AS_OF,
                vec![Condition::Absent {
                    metric: RETURN_ON_ASSETS.into(),
                    reason: Some(reason),
                }],
                None,
            ),
        )
    };
    assert_eq!(passing(&under(ReasonName::NoPrice)), [&*cik_of("Alder")]);
    assert!(passing(&under(ReasonName::Declined)).is_empty());
}

#[test]
fn the_seven_reasons_are_named_as_the_contract_names_them() {
    let names: Vec<&str> = [
        ReasonName::InputNotApplicable,
        ReasonName::InputUnknown,
        ReasonName::NoPeriod,
        ReasonName::NoPrice,
        ReasonName::BasisUnproven,
        ReasonName::Declined,
        ReasonName::CurrencyUnproven,
    ]
    .iter()
    .map(|reason| reason.name())
    .collect();
    assert_eq!(
        names,
        [
            "input_not_applicable",
            "input_unknown",
            "no_period",
            "no_price",
            "basis_unproven",
            "declined",
            "currency_unproven"
        ]
    );
    let declined = Reason::declined("zero_revenue".into());
    assert_eq!(ReasonName::of(declined.names()), ReasonName::Declined);
    let missing = Reason::no_period(instant(YEAR_END), "closing_instant".into());
    assert!(matches!(missing.names(), Names::NoPeriod { .. }));
    assert_eq!(ReasonName::of(missing.names()), ReasonName::NoPeriod);
}

#[test]
fn each_of_the_seven_reasons_has_the_name_the_contracts_crate_offers_for_it() {
    let (concept, period) = (Concept::NetIncome, instant(YEAR_END));
    let cases = [
        (
            Names::InputNotApplicable {
                concept,
                period: period.clone(),
            },
            ReasonName::InputNotApplicable,
        ),
        (
            Names::InputUnknown {
                concept,
                period: period.clone(),
            },
            ReasonName::InputUnknown,
        ),
        (
            Names::NoPeriod {
                computing_at: period.clone(),
                sought_by: "closing_instant".into(),
            },
            ReasonName::NoPeriod,
        ),
        (
            Names::NoPrice {
                no_price: NoPrice::DateNotAsked {
                    date: YEAR_END.into(),
                },
            },
            ReasonName::NoPrice,
        ),
        (
            Names::BasisUnproven {
                basis_unproven: BasisUnproven::SplitsAbsent {},
            },
            ReasonName::BasisUnproven,
        ),
        (
            Names::Declined {
                condition: "zero_revenue".into(),
            },
            ReasonName::Declined,
        ),
        (
            Names::CurrencyUnproven {
                currency_unproven: CurrencyUnproven::CurrencyDiffers { concept, period },
            },
            ReasonName::CurrencyUnproven,
        ),
    ];
    let walked: Vec<&str> = cases
        .iter()
        .map(|(names, _)| names.published_name())
        .collect();
    assert_eq!(walked, Names::PUBLISHED_NAMES);
    for (names, reason) in &cases {
        let offered = names.published_name();
        assert_eq!(ReasonName::of(names), *reason, "{offered}");
        assert_eq!(reason.name(), offered, "{reason:?}");
        assert_eq!(ReasonName::named(offered), Some(*reason), "{offered}");
    }
}

#[test]
fn a_reason_is_found_by_the_name_it_gives_and_by_no_other() {
    let cases = [
        ReasonName::InputNotApplicable,
        ReasonName::InputUnknown,
        ReasonName::NoPeriod,
        ReasonName::NoPrice,
        ReasonName::BasisUnproven,
        ReasonName::Declined,
        ReasonName::CurrencyUnproven,
    ];
    for case in cases {
        // No catch-all: a reason the type gains does not build here until it
        // is added to the cases above.
        match case {
            ReasonName::InputNotApplicable
            | ReasonName::InputUnknown
            | ReasonName::NoPeriod
            | ReasonName::NoPrice
            | ReasonName::BasisUnproven
            | ReasonName::Declined
            | ReasonName::CurrencyUnproven => {}
        }
        assert_eq!(ReasonName::named(case.name()), Some(case), "{case:?}");
    }
    for other in [
        "",
        "unlucky",
        "NoPrice",
        "No_Price",
        "no_price ",
        " no_price",
        "no_price.not_asked",
    ] {
        assert_eq!(ReasonName::named(other), None, "{other:?}");
    }
}

#[test]
fn the_altman_cut_off_is_offered_as_a_bound_on_either_side() {
    let cut_off = Bound::altman_zone_of_ignorance_lower_bound(true).figure;
    let scores = ["1.8", &*cut_off, "1.82"];
    let stored = Stored {
        filers: (1..=scores.len()).map(|at| filer(&cik(at))).collect(),
        rows: scores
            .iter()
            .enumerate()
            .map(|(at, score)| {
                row(
                    &cik(at + 1),
                    duration(YEAR.0, YEAR.1),
                    vec![value("altman_z_score", score)],
                )
            })
            .collect(),
    };
    let screened = |lower: Option<Bound>, upper: Option<Bound>| {
        let answer = ranked(
            &stored,
            &request(
                AS_OF,
                vec![Condition::Within {
                    metric: "altman_z_score".into(),
                    lower,
                    upper,
                }],
                None,
            ),
        );
        passing(&answer)
            .iter()
            .map(|cik| Box::from(*cik))
            .collect::<Vec<Box<str>>>()
    };
    let bound = Bound::altman_zone_of_ignorance_lower_bound;
    assert_eq!(screened(Some(bound(true)), None), [cik(2), cik(3)]);
    assert_eq!(screened(Some(bound(false)), None), [cik(3)]);
    assert_eq!(screened(None, Some(bound(true))), [cik(1), cik(2)]);
    assert_eq!(screened(None, Some(bound(false))), [cik(1)]);
}

// Premises and prices.

#[test]
fn a_filer_under_other_premises_is_not_read_and_settings_compare_in_any_order() {
    let mut stored = worked();
    let reordered: Vec<Setting> = premises().settings().iter().rev().cloned().collect();
    stored.filers[0].premises =
        Premises::under(premises().method_version(), reordered).expect("each name once");
    stored.filers[1].premises = Premises::under(
        NonZeroU32::new(5).expect("five is positive"),
        premises().settings().to_vec(),
    )
    .expect("each name once");
    let answer = ranked(&stored, &worked_request());
    let read: Vec<&str> = answer.made.written.iter().map(|(cik, _)| &**cik).collect();
    assert!(read.contains(&&*cik_of("Alder")));
    assert!(!read.contains(&&*cik_of("Birch")));
    assert!(
        scored(&answer)
            .iter()
            .all(|scored| scored.company.cik != cik_of("Birch"))
    );
    assert!(
        answer
            .apart
            .iter()
            .all(|apart| apart.cik != cik_of("Birch"))
    );
}

#[test]
fn a_price_criterion_reads_only_filers_priced_at_the_valuation_date_named() {
    let dates = [
        Some("2026-12-01"),
        Some("2026-12-01"),
        Some("2026-11-02"),
        None,
    ];
    let stored = Stored {
        filers: dates
            .iter()
            .enumerate()
            .map(|(at, date)| Filer {
                valuation_date: date.map(Box::from),
                ..filer(&cik(at + 1))
            })
            .collect(),
        rows: (1..=dates.len())
            .map(|at| {
                row(
                    &cik(at),
                    duration(YEAR.0, YEAR.1),
                    vec![value("price_to_sales", "2")],
                )
            })
            .collect(),
    };
    let answer = ranked(
        &stored,
        &request(
            AS_OF,
            Vec::new(),
            Some(Ranking {
                criteria: vec![criterion("price_to_sales", Better::Lower, "1")],
                valuation_date: Some("2026-12-01".into()),
            }),
        ),
    );
    let ranked: Vec<&str> = scored(&answer)
        .iter()
        .map(|scored| &*scored.company.cik)
        .collect();
    assert_eq!(ranked, [&*cik(1), &*cik(2)]);
    assert_eq!(
        apart(&answer, &cik(3)).reasons,
        [struck(
            "price_to_sales",
            Struck::OtherValuationDate {
                valuation_date: Some("2026-11-02".into())
            }
        )]
    );
    assert_eq!(
        apart(&answer, &cik(4)).reasons,
        [struck(
            "price_to_sales",
            Struck::OtherValuationDate {
                valuation_date: None
            }
        )]
    );
}

#[test]
fn every_reason_a_company_is_listed_apart_for_is_named_with_what_it_struck() {
    let stored = Stored {
        filers: vec![filer(&cik(1)), filer(&cik(2)), filer(&cik(3))],
        rows: vec![
            row(
                &cik(1),
                duration("2023-01-01", "2023-12-31"),
                vec![absent(RETURN_ON_ASSETS, &["declined"])],
            ),
            row(
                &cik(1),
                instant("2023-12-31"),
                vec![value(DEBT_TO_EQUITY, "-0.5")],
            ),
            row(
                &cik(2),
                duration(YEAR.0, YEAR.1),
                vec![value(RETURN_ON_ASSETS, "0.1")],
            ),
            row(
                &cik(2),
                instant(YEAR_END),
                vec![value(DEBT_TO_EQUITY, "0.5")],
            ),
            row(
                &cik(3),
                duration(YEAR.0, YEAR.1),
                vec![value(RETURN_ON_ASSETS, "0.2")],
            ),
            row(
                &cik(3),
                instant(YEAR_END),
                vec![value(DEBT_TO_EQUITY, "0.6")],
            ),
        ],
    };
    let answer = ranked(
        &stored,
        &request(
            AS_OF,
            Vec::new(),
            ranking(vec![
                criterion(RETURN_ON_ASSETS, Better::Higher, "1"),
                criterion(DEBT_TO_EQUITY, Better::Lower, "1"),
            ]),
        ),
    );
    assert_eq!(
        apart(&answer, &cik(1)).reasons,
        [
            Why::OutOfDate {
                year_end: "2023-12-31".into()
            },
            struck(
                RETURN_ON_ASSETS,
                Struck::Absent {
                    reasons: vec!["declined".into()]
                }
            ),
            struck(
                DEBT_TO_EQUITY,
                Struck::OutsideRange {
                    range: Range::AtZeroOrAbove
                }
            ),
        ]
    );
}

// The rows a ranking reads, named for store, and its answer over those alone.

fn durations_of(stored: &Stored, cik: &str) -> Vec<Period> {
    stored
        .rows
        .iter()
        .filter(|row| *row.cik == *cik && matches!(row.period, Period::Duration { .. }))
        .map(|row| row.period.clone())
        .collect()
}

/// `stored` as store answers it where it is handed [`read_at`]: every
/// duration of each filer, the cells of the periods `read_at` names, and no
/// other instant.
fn at_the_rows_read(stored: &Stored, as_of: &str) -> Stored {
    let rows = stored
        .rows
        .iter()
        .filter_map(|row| {
            let read = read_at(&durations_of(stored, &row.cik), as_of).contains(&row.period);
            match (&row.period, read) {
                (_, true) => Some(row.clone()),
                (Period::Duration { .. }, false) => Some(Row {
                    cells: Vec::new(),
                    ..row.clone()
                }),
                (Period::Instant { .. }, false) => None,
            }
        })
        .collect();
    Stored {
        filers: stored.filers.clone(),
        rows,
    }
}

/// Histories of one company, each with the date it is read at: a year under
/// a quarter and nine months ending later, a year ending after the date, a
/// newer year another overlaps, no year at all, and no instant at the year's
/// end. A duration holds return on assets and an instant debt to equity.
fn histories() -> Vec<(Vec<Period>, &'static str)> {
    vec![
        (
            vec![
                duration("2024-01-01", "2024-12-31"),
                duration(YEAR.0, YEAR.1),
                duration("2026-01-01", "2026-09-30"),
                duration("2026-07-01", "2026-09-30"),
                instant("2024-12-31"),
                instant(YEAR_END),
                instant("2026-09-30"),
            ],
            AS_OF,
        ),
        (
            vec![
                duration(YEAR.0, YEAR.1),
                duration("2026-01-01", "2026-12-31"),
                instant(YEAR_END),
                instant("2026-12-31"),
            ],
            AS_OF,
        ),
        (
            vec![
                duration("2024-01-01", "2024-12-31"),
                duration(YEAR.0, YEAR.1),
                duration("2025-04-01", "2026-03-31"),
                instant("2024-12-31"),
                instant(YEAR_END),
                instant("2026-03-31"),
            ],
            "2026-05-01",
        ),
        (
            vec![
                duration(YEAR.0, YEAR.1),
                duration("2024-10-01", "2025-09-30"),
                duration("2025-10-01", "2025-12-31"),
                instant(YEAR_END),
            ],
            AS_OF,
        ),
        (
            vec![
                duration("2024-01-01", "2024-12-31"),
                duration(YEAR.0, YEAR.1),
                instant("2024-12-31"),
                instant("2025-12-30"),
            ],
            AS_OF,
        ),
        (Vec::new(), AS_OF),
    ]
}

/// The first company holding `periods`, beside a second whose year is always
/// in date, and the ranking [`read_alone`] asks of them.
fn alone(periods: &[Period], as_of: &str) -> (Stored, Request) {
    let held = periods.iter().enumerate().map(|(at, period)| {
        let cell = match period {
            Period::Duration { .. } => value(RETURN_ON_ASSETS, &format!("0.0{}", at + 1)),
            Period::Instant { .. } => value(DEBT_TO_EQUITY, &format!("0.{}", at + 1)),
        };
        row(&cik(1), period.clone(), vec![cell])
    });
    let other = [
        row(
            &cik(2),
            duration(YEAR.0, YEAR.1),
            vec![value(RETURN_ON_ASSETS, "0.01")],
        ),
        row(&cik(2), instant(YEAR_END), vec![value(DEBT_TO_EQUITY, "9")]),
    ];
    let stored = Stored {
        filers: vec![filer(&cik(1)), filer(&cik(2))],
        rows: held.chain(other).collect(),
    };
    let request = request(
        as_of,
        Vec::new(),
        ranking(vec![
            criterion(RETURN_ON_ASSETS, Better::Higher, "1"),
            criterion(DEBT_TO_EQUITY, Better::Lower, "1"),
        ]),
    );
    (stored, request)
}

#[test]
fn the_periods_named_for_store_are_the_year_rank_reads_and_the_instant_it_ends_at() {
    let mut read = Vec::new();
    for (periods, as_of) in histories() {
        let (stored, request) = alone(&periods, as_of);
        let answer = ranked(&stored, &request);
        let in_the_order: Vec<&Company> = match &answer.order {
            Order::Scored(scored) => scored.iter().map(|scored| &scored.company).collect(),
            Order::Only(only) => vec![&only.company],
            Order::Passing(passing) => passing.iter().collect(),
        };
        let year = in_the_order
            .into_iter()
            .chain(answer.apart.iter().filter_map(|apart| apart.read.as_ref()))
            .find(|company| company.cik == cik(1))
            .map(|company| company.year.clone());
        let named = read_at(&durations_of(&stored, &cik(1)), as_of);
        match &year {
            Some(year) => assert_eq!(named, [year.clone(), instant(year_end_of(year))]),
            None => assert!(named.is_empty(), "{named:?}"),
        }
        read.push(year);
    }
    assert_eq!(
        read,
        [
            Some(duration(YEAR.0, YEAR.1)),
            Some(duration(YEAR.0, YEAR.1)),
            Some(duration("2024-01-01", "2024-12-31")),
            None,
            Some(duration(YEAR.0, YEAR.1)),
            None,
        ]
    );
}

fn year_end_of(year: &Period) -> &str {
    match year {
        Period::Duration { end, .. } => end,
        Period::Instant { at } => at,
    }
}

#[test]
fn no_period_is_named_for_store_where_the_as_of_date_is_no_date() {
    let year = [duration(YEAR.0, YEAR.1)];
    assert_eq!(read_at(&year, AS_OF), [year[0].clone(), instant(YEAR_END)]);
    for as_of in ["", "2026-13-01", "17 December 2026", "2026-12-17T00:00:00Z"] {
        assert!(read_at(&year, as_of).is_empty(), "{as_of:?}");
    }
    assert!(read_at(&[], AS_OF).is_empty());
    assert!(read_at(&[instant(YEAR_END)], AS_OF).is_empty());
}

#[test]
fn the_answer_over_the_rows_read_alone_is_the_answer_over_every_row() {
    for (periods, as_of) in histories() {
        let (stored, request) = alone(&periods, as_of);
        let narrow = at_the_rows_read(&stored, as_of);
        assert_eq!(
            rank_read(&narrow, &[], &request),
            rank(&stored, &request),
            "{periods:?}"
        );
        if periods.len() > 2 {
            assert_ne!(narrow, stored, "{periods:?}");
        }
    }

    let requests = [
        worked_request(),
        request(
            AS_OF,
            vec![within(RETURN_ON_ASSETS, Some(("0.05", false)), None)],
            None,
        ),
        request(
            AS_OF,
            vec![
                within(CURRENT_RATIO, Some(("1", true)), None),
                Condition::Absent {
                    metric: DEBT_TO_EQUITY.into(),
                    reason: None,
                },
            ],
            ranking(vec![criterion(RETURN_ON_ASSETS, Better::Higher, "1")]),
        ),
    ];
    for stored in [worked(), worked_with_notes()] {
        // A quarter and its instant after the year, which no ranking reads.
        let later = stored.filers.iter().flat_map(|filer| {
            [
                row(
                    &filer.cik,
                    duration("2026-07-01", "2026-09-30"),
                    vec![value(RETURN_ON_ASSETS, "0.5")],
                ),
                row(
                    &filer.cik,
                    instant("2026-09-30"),
                    vec![value(DEBT_TO_EQUITY, "0.01"), value(CURRENT_RATIO, "90")],
                ),
            ]
        });
        let stored = Stored {
            rows: stored.rows.iter().cloned().chain(later).collect(),
            filers: stored.filers,
        };
        let narrow = at_the_rows_read(&stored, AS_OF);
        assert_eq!(narrow.rows.len(), stored.rows.len() - NAMES.len());
        for request in &requests {
            assert_eq!(
                rank_read(&narrow, &[], request),
                rank(&stored, request),
                "{request:?}"
            );
        }
    }
}

#[test]
fn over_the_rows_read_alone_a_metric_is_refused_where_it_is_named_as_unheld_and_only_there() {
    let narrow = at_the_rows_read(&worked(), AS_OF);
    let unheld =
        |names: &[&str]| -> Vec<Box<str>> { names.iter().map(|name| Box::from(*name)).collect() };
    let asked = request(
        AS_OF,
        vec![within("gross_margin", Some(("0.1", true)), None)],
        ranking(vec![
            criterion("piotroski_f_score", Better::Higher, "1"),
            criterion(RETURN_ON_ASSETS, Better::Higher, "1"),
        ]),
    );

    // Named in any order, and beside a metric the request does not name.
    assert_eq!(
        rank_read(
            &narrow,
            &unheld(&["piotroski_f_score", "net_margin", "gross_margin"]),
            &asked
        ),
        Err(Refusal::Unheld {
            metrics: unheld(&["gross_margin", "piotroski_f_score"]),
        })
    );
    assert_eq!(
        rank_read(&narrow, &unheld(&["piotroski_f_score"]), &asked),
        Err(Refusal::Unheld {
            metrics: unheld(&["piotroski_f_score"]),
        })
    );

    // Held at no row handed and not named: a row not read holds it, so it is
    // not held at the row each company is read at, and nothing is refused.
    let answer = rank_read(&narrow, &[], &asked).expect("no metric is named as unheld");
    assert_eq!(answer.order, Order::Scored(Vec::new()));
    assert!(answer.apart.is_empty());
    assert_eq!(answer.screened_out.len(), NAMES.len());
    let on_the_score = request(
        AS_OF,
        Vec::new(),
        ranking(vec![criterion("piotroski_f_score", Better::Higher, "1")]),
    );
    let answer = rank_read(&narrow, &[], &on_the_score).expect("no metric is named as unheld");
    assert_eq!(answer.apart.len(), NAMES.len());
    for listed in &answer.apart {
        assert_eq!(
            listed.reasons,
            [struck("piotroski_f_score", Struck::NotHeld)]
        );
    }
    assert_eq!(
        rank(&narrow, &on_the_score),
        Err(Refusal::Unheld {
            metrics: unheld(&["piotroski_f_score"]),
        })
    );

    // A request refused before anything is read is refused so whatever is
    // named.
    let undated = request("2026-13-01", Vec::new(), on_the_score.ranking.clone());
    assert_eq!(
        rank_read(&narrow, &unheld(&["piotroski_f_score"]), &undated),
        Err(Refusal::AsOfNotADate {
            as_of: "2026-13-01".into(),
        })
    );
}

// What a reader is told of a score and of a share, each sentence that says
// what the figure does held to what a ranking gives.

const NET_MARGIN: &str = "net_margin";

/// A ranking over one company for each of `figures`, each figure of the
/// criterion at its place, where every criterion's metric is stated over a
/// year.
fn ranked_over(criteria: &[(&str, Better, &str)], figures: &[&[&str]]) -> Answer {
    let ciks: Vec<Box<str>> = (1..=figures.len()).map(cik).collect();
    ranked(
        &Stored {
            filers: ciks.iter().map(|cik| filer(cik)).collect(),
            rows: ciks
                .iter()
                .zip(figures)
                .map(|(cik, figures)| {
                    row(
                        cik,
                        duration(YEAR.0, YEAR.1),
                        criteria
                            .iter()
                            .zip(*figures)
                            .map(|((metric, _, _), figure)| value(metric, figure))
                            .collect(),
                    )
                })
                .collect(),
        },
        &request(
            AS_OF,
            Vec::new(),
            ranking(
                criteria
                    .iter()
                    .map(|(metric, better, weight)| criterion(metric, *better, weight))
                    .collect(),
            ),
        ),
    )
}

/// Each company's score and its share on each criterion, in the order the
/// companies were handed, where every one is scored.
fn by_company(answer: &Answer) -> Vec<(&str, Vec<&str>)> {
    assert!(answer.apart.is_empty(), "{:?}", answer.apart);
    let mut scored: Vec<&Scored> = scored(answer).iter().collect();
    scored.sort_by(|one, other| one.company.cik.cmp(&other.company.cik));
    scored
        .iter()
        .map(|scored| {
            (
                &*scored.score,
                scored
                    .criteria
                    .iter()
                    .map(|placed| &*placed.share)
                    .collect(),
            )
        })
        .collect()
}

const EQUALLY: [(&str, Better, &str); 2] = [
    (RETURN_ON_ASSETS, Better::Higher, "1"),
    (NET_MARGIN, Better::Higher, "1"),
];

#[test]
fn a_share_of_one_beats_every_other_company_and_a_share_of_nothing_is_beaten_by_every_one() {
    let read = |figure: &str| figure.parse::<f64>().expect("an invented decimal");
    for figures in [
        &["0.1", "0.2", "0.3"][..],
        &["0.1", "0.1", "0.2", "0.3"],
        &["0.1", "0.3", "0.3"],
        &["0.2", "0.2"],
        &["-0.4", "0", "0.4", "40"],
    ] {
        let answer = ranked_on_alone(RETURN_ON_ASSETS, figures);
        for (at, (_, shares)) in by_company(&answer).iter().enumerate() {
            let own = read(figures[at]);
            let others = || {
                figures
                    .iter()
                    .enumerate()
                    .filter(move |(other, _)| *other != at)
                    .map(|(_, figure)| read(figure))
            };
            assert_eq!(
                shares[0] == "1",
                others().all(|other| other < own),
                "{figures:?} at {at}"
            );
            assert_eq!(
                shares[0] == "0",
                others().all(|other| other > own),
                "{figures:?} at {at}"
            );
        }
    }
}

#[test]
fn a_tie_is_split_evenly_between_the_companies_tied() {
    // Each of the two beats no other and ties one: an even split of one.
    assert_eq!(
        by_company(&ranked_on_alone(RETURN_ON_ASSETS, &["0.2", "0.2"])),
        [("0.5", vec!["0.5"]), ("0.5", vec!["0.5"])]
    );
    // Each of the two at the top beats one of its two others and ties the
    // other.
    assert_eq!(
        by_company(&ranked_on_alone(RETURN_ON_ASSETS, &["0.1", "0.3", "0.3"])),
        [
            ("0", vec!["0"]),
            ("0.75", vec!["0.75"]),
            ("0.75", vec!["0.75"])
        ]
    );
}

#[test]
fn a_company_just_ahead_and_one_far_ahead_count_the_same() {
    let just_ahead = ranked_on_alone(RETURN_ON_ASSETS, &["0.1", "0.2", "0.21"]);
    let far_ahead = ranked_on_alone(RETURN_ON_ASSETS, &["0.1", "0.2", "40"]);
    assert_eq!(by_company(&just_ahead), by_company(&far_ahead));
    assert_eq!(by_company(&far_ahead)[2], ("1", vec!["1"]));
}

#[test]
fn adding_or_removing_one_company_moves_every_other_score_and_share() {
    let three: [&[&str]; 3] = [&["0.1", "0.3"], &["0.2", "0.1"], &["0.3", "0.2"]];
    let last_on_both: &[&str] = &["0.05", "0.05"];
    let four: Vec<&[&str]> = three.iter().copied().chain([last_on_both]).collect();

    let without = ranked_over(&EQUALLY, &three);
    let with = ranked_over(&EQUALLY, &four);
    let (without, with) = (by_company(&without), by_company(&with));
    for (at, (before, after)) in without.iter().zip(&with).enumerate() {
        assert_ne!(before.0, after.0, "the score of company {at}");
        assert!(
            before
                .1
                .iter()
                .zip(&after.1)
                .any(|(one, other)| one != other),
            "the shares of company {at}"
        );
    }
    // Removing it again gives back what stood before it was added.
    assert_eq!(by_company(&ranked_over(&EQUALLY, &three)), without);
}

#[test]
fn a_company_listed_apart_is_given_no_score_and_no_place() {
    let answer = ranked(&worked(), &worked_request());
    let placed: Vec<&str> = scored(&answer)
        .iter()
        .map(|scored| &*scored.company.cik)
        .collect();
    assert_eq!(answer.apart.len(), 3);
    for listed in &answer.apart {
        assert!(!placed.contains(&&*listed.cik), "{}", listed.cik);
    }
    assert_eq!(placed.len() + answer.apart.len(), NAMES.len());
    assert_eq!(answer.made.scored, placed.len());
}

#[test]
fn where_lower_is_better_the_lowest_figure_has_the_highest_share() {
    let answer = ranked_over(
        &[(NET_MARGIN, Better::Lower, "1")],
        &[&["0.1"], &["0.5"], &["0.9"]],
    );
    assert_eq!(
        by_company(&answer),
        [("1", vec!["1"]), ("0.5", vec!["0.5"]), ("0", vec!["0"])]
    );
}

#[test]
fn the_best_on_every_measure_scores_one_and_the_worst_nothing_whatever_the_figures_are() {
    let answer = ranked_over(
        &EQUALLY,
        &[&["0.3", "0.3"], &["0.2", "0.2"], &["0.1", "0.1"]],
    );
    let scores: Vec<&str> = by_company(&answer)
        .iter()
        .map(|(score, _)| *score)
        .collect();
    assert_eq!(scores, ["1", "0.5", "0"]);

    // The best of a weak group: every one made a loss, and the smallest loss
    // still scores highest and is placed first.
    let weak = ranked_over(
        &EQUALLY,
        &[&["-0.1", "-0.1"], &["-0.2", "-0.2"], &["-0.3", "-0.3"]],
    );
    let scores: Vec<&str> = by_company(&weak).iter().map(|(score, _)| *score).collect();
    assert_eq!(scores, ["1", "0.5", "0"]);
    assert_eq!(scored(&weak)[0].place, 1);
    assert_eq!(scored(&weak)[0].company.cik, cik(1));
}

#[test]
fn a_middling_score_is_given_alike_to_a_company_average_on_everything_and_one_best_and_worst() {
    let answer = ranked_over(
        &EQUALLY,
        &[&["0.2", "0.2"], &["0.3", "0.1"], &["0.1", "0.3"]],
    );
    assert_eq!(
        by_company(&answer),
        [
            ("0.5", vec!["0.5", "0.5"]),
            ("0.5", vec!["1", "0"]),
            ("0.5", vec!["0", "1"]),
        ]
    );
}

#[test]
fn a_measure_counts_in_the_score_as_much_as_it_is_weighted() {
    let figures: [&[&str]; 3] = [&["0.2", "0.2"], &["0.3", "0.1"], &["0.1", "0.3"]];
    let weighted = |first: &str, second: &str| {
        let answer = ranked_over(
            &[
                (RETURN_ON_ASSETS, Better::Higher, first),
                (NET_MARGIN, Better::Higher, second),
            ],
            &figures,
        );
        by_company(&answer)
            .iter()
            .map(|(score, _)| Box::from(*score))
            .collect::<Vec<Box<str>>>()
    };
    // The second company is best on the first measure and worst on the
    // second, and the third the other way about.
    assert_eq!(
        *weighted("3", "1"),
        ["0.5".into(), "0.75".into(), "0.25".into()]
    );
    assert_eq!(
        *weighted("1", "3"),
        ["0.5".into(), "0.25".into(), "0.75".into()]
    );
}

// The words themselves, as the catalogue gives them and as analyze finishes
// them for one company.

fn runs(words: &Words) -> &[Run] {
    match words {
        Words::Written(runs) => runs,
        Words::NotYetWritten => panic!("the words are not yet written"),
    }
}

/// `words` as one text, each place in them filled from `carried`.
fn filled(words: &Words, carried: &[(Place, String)]) -> String {
    runs(words)
        .iter()
        .map(|run| match run {
            Run::Said(text) | Run::Term { words: text, .. } => text.to_string(),
            Run::Quoted { words, .. } => words.to_string(),
            Run::Place(place) => carried
                .iter()
                .find(|(of, _)| of == place)
                .unwrap_or_else(|| panic!("nothing is carried for {place:?}"))
                .1
                .clone(),
        })
        .collect()
}

/// Each number the tool's own words hold in `words`, as its digits.
fn numbers_said(words: &Words) -> Vec<String> {
    runs(words)
        .iter()
        .filter_map(|run| match run {
            Run::Said(text) | Run::Term { words: text, .. } => Some(text),
            Run::Quoted { .. } | Run::Place(_) => None,
        })
        .flat_map(|text| text.split(|character: char| !character.is_numeric()))
        .filter(|digits| !digits.is_empty())
        .map(String::from)
        .collect()
}

fn six(explained: &Explained) -> [&Words; 6] {
    [
        &explained.plain_name,
        &explained.measures,
        &explained.high,
        &explained.low,
        &explained.misleads,
        &explained.source,
    ]
}

fn apart_named<'a>(apart: &'a [Shaped], name: &str) -> &'a Shaped {
    apart
        .iter()
        .find(|shaped| shaped.told.name == name)
        .unwrap_or_else(|| panic!("the catalogue holds no reason {name}"))
}

fn told_named<'a>(told: &'a [Told], name: &str) -> &'a Told {
    told.iter()
        .find(|told| told.name == name)
        .unwrap_or_else(|| panic!("the catalogue holds no sentence {name}"))
}

/// A term as a part names it: the words that name it, and the entry it leads
/// to.
type Named = (&'static str, ExplainedBy);

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

const ANNUAL_REPORT: Named = ("annual report", ExplainedBy::Term("annual_report"));
const BANK: Named = ("bank", ExplainedBy::Term("bank"));
const FILINGS: Named = ("filings", ExplainedBy::Term("filing"));
const DEBT_TO_EQUITY_LED: Named = ("debt-to-equity", ExplainedBy::Metric(DEBT_TO_EQUITY));
const SCREEN: Named = ("screen", ExplainedBy::Term("screen"));
const SHARE_PRICE: Named = ("share price", ExplainedBy::Term("share_price"));
const SHARE_PRICES: Named = ("share prices", ExplainedBy::Term("share_price"));
const WEIGHT: Named = ("weight", ExplainedBy::Term("weight"));
const WEIGHTED: Named = ("weighted", ExplainedBy::Term("weight"));

/// What the paper's words on ranking before scoring name beside them.
const RANKS_FIRST: [Named; 3] = [
    (PASSAGE, ExplainedBy::Term("accounting_variable")),
    (PASSAGE, ExplainedBy::Term("standardize")),
    (PASSAGE, ExplainedBy::Term("standardized_score")),
];

/// Each term `words` names, in order. A term beside a passage stands as named
/// by the passage.
fn named(words: &Words) -> Vec<(&str, ExplainedBy)> {
    runs(words)
        .iter()
        .flat_map(|run| match run {
            Run::Said(_) | Run::Place(_) => Vec::new(),
            Run::Term {
                words,
                explained_by,
            } => vec![(&**words, *explained_by)],
            Run::Quoted { terms_named, .. } => {
                terms_named.iter().map(|entry| (PASSAGE, *entry)).collect()
            }
        })
        .collect()
}

/// The entries `named` leads to, each once, in the order they first stand.
fn each_once<'a>(named: impl IntoIterator<Item = &'a Named>) -> Vec<ExplainedBy> {
    let mut once = Vec::new();
    for (_, entry) in named {
        if !once.contains(entry) {
            once.push(*entry);
        }
    }
    once
}

/// Holds what each of the six parts names, and every entry they lead to
/// together.
fn the_six_name(explained: &Explained, expected: [&[Named]; 6]) {
    let parts = [
        "plain_name",
        "measures",
        "high",
        "low",
        "misleads",
        "source",
    ];
    for ((part, words), expected) in parts.into_iter().zip(six(explained)).zip(expected) {
        assert_eq!(named(words), expected, "{part}");
    }
    assert_eq!(
        explained.terms_named,
        each_once(expected.into_iter().flatten())
    );
}

/// Holds what each sentence of `told` and its account name, for those
/// `expected` lists by name, and that every other names none.
fn the_sentences_name(told: &[&Told], expected: &[(&str, &[Named], &[Named])]) {
    for (name, ..) in expected {
        let held = told.iter().filter(|told| told.name == *name).count();
        assert_eq!(held, 1, "{name}");
    }
    for told in told {
        let (said, account) = expected
            .iter()
            .find(|(name, ..)| *name == told.name)
            .map_or((&[][..], &[][..]), |(_, said, account)| (*said, *account));
        assert_eq!(named(&told.said), said, "{}", told.name);
        let in_account = told.account.as_ref().map(named).unwrap_or_default();
        assert_eq!(in_account, account, "{}, its account", told.name);
        let every = each_once(said.iter().chain(account));
        assert_eq!(told.terms_named, every, "{}", told.name);
    }
}

fn each_told(shaped: &[Shaped]) -> Vec<&Told> {
    shaped
        .iter()
        .flat_map(|shaped| std::iter::once(&shaped.told).chain(&shaped.shapes))
        .collect()
}

#[test]
fn the_score_names_each_term_it_uses() {
    let source = [
        &RANKS_FIRST[..],
        &[("weights", ExplainedBy::Term("weight"))],
    ]
    .concat();
    the_six_name(
        &catalogue::catalogue().ranking.score,
        [
            &[],
            &[WEIGHTED, ANNUAL_REPORT],
            &[WEIGHTED],
            &[],
            &[
                ("forecast", ExplainedBy::Term("forecast")),
                ("debt", ExplainedBy::Term("debt")),
                WEIGHT,
                ("profit", ExplainedBy::Term("profit")),
                ("accounts", ExplainedBy::Term("accounts")),
                ("one-off sale or loss", ExplainedBy::Term("one_time_gain")),
                ("Industries", ExplainedBy::Term("industry")),
                ("utility", ExplainedBy::Term("utility")),
                ("liquidity", ExplainedBy::Term("liquidity")),
                SCREEN,
                BANK,
                DEBT_TO_EQUITY_LED,
            ],
            &source,
        ],
    );
}

#[test]
fn the_share_names_each_term_it_uses_and_no_share_of_stock() {
    the_six_name(
        &catalogue::catalogue().ranking.share,
        [&[], &[], &[], &[], &[], &RANKS_FIRST],
    );
}

#[test]
fn each_reason_a_company_is_listed_apart_names_each_term_it_uses() {
    the_sentences_name(
        &each_told(&catalogue::catalogue().ranking.apart),
        &[
            (
                "no_year",
                &[],
                &[("Quarters", ExplainedBy::Term("quarter"))],
            ),
            (
                "out_of_date",
                &[ANNUAL_REPORT],
                &[
                    ("calendar year", ExplainedBy::Term("calendar_year")),
                    ("report", ExplainedBy::Term("report")),
                    (PASSAGE, ExplainedBy::Term("accounting_variable")),
                    (PASSAGE, ExplainedBy::Term("fiscal_year")),
                    (PASSAGE, ExplainedBy::Term("calendar_year")),
                ],
            ),
            ("struck", &[], &[BANK]),
            ("absent", &[], &[FILINGS]),
            ("outside_range", &[], &[SCREEN]),
            ("other_valuation_date", &[SHARE_PRICE], &[]),
            ("never_priced", &[SHARE_PRICE], &[]),
        ],
    );
}

#[test]
fn each_range_names_each_term_it_uses() {
    the_sentences_name(
        &catalogue::catalogue()
            .ranking
            .ranges
            .iter()
            .collect::<Vec<_>>(),
        &[
            (
                "any",
                &[],
                &[
                    ("margin", ExplainedBy::Term("margin")),
                    ("revenue", ExplainedBy::Concept(Concept::Revenue)),
                ],
            ),
            (
                "at_zero_or_above",
                &[],
                &[("debts", ExplainedBy::Term("debt")), DEBT_TO_EQUITY_LED],
            ),
            (
                "above_zero",
                &[],
                &[
                    ("dividend", ExplainedBy::Term("dividend")),
                    ("loss", ExplainedBy::Term("loss")),
                    ("free cash flow", ExplainedBy::Term("free_cash_flow")),
                    FILINGS,
                    ("payout", ExplainedBy::Term("payout")),
                ],
            ),
        ],
    );
}

#[test]
fn each_refusal_and_each_use_names_each_term_it_uses() {
    the_sentences_name(
        &each_told(&catalogue::catalogue().ranking.refusals),
        &[
            ("valuation_date_not_a_date", &[SHARE_PRICES], &[]),
            ("priced", &[SHARE_PRICES], &[]),
            ("screened", &[], &[WEIGHT]),
            (
                "no",
                &[],
                &[
                    ("share", ExplainedBy::Term("share")),
                    ("currencies", ExplainedBy::Term("currency")),
                ],
            ),
            ("weight_not_above_zero", &[WEIGHT], &[WEIGHTED]),
            ("no_valuation_date", &[SHARE_PRICE], &[]),
        ],
    );
}

#[test]
fn every_part_of_a_ranking_is_written_and_none_is_not_yet_written() {
    let ranking = catalogue::catalogue().ranking;
    for words in six(&ranking.score).into_iter().chain(six(&ranking.share)) {
        assert!(!runs(words).is_empty());
    }

    let sentences: Vec<&Told> = ranking
        .apart
        .iter()
        .flat_map(|shaped| std::iter::once(&shaped.told).chain(&shaped.shapes))
        .chain(&ranking.ranges)
        .collect();
    assert_eq!(sentences.len(), 10 + 3);
    for told in sentences {
        assert!(!runs(&told.said).is_empty(), "{}", told.name);
        if let Some(account) = &told.account {
            assert!(!runs(account).is_empty(), "{}", told.name);
            assert!(
                !runs(account).iter().any(|run| matches!(run, Run::Place(_))),
                "{}",
                told.name
            );
        }
    }
}

#[test]
fn the_tools_own_words_of_a_ranking_hold_no_number_but_zero_and_one() {
    let ranking = catalogue::catalogue().ranking;
    let parts = six(&ranking.score)
        .into_iter()
        .chain(six(&ranking.share))
        .map(|words| ("a part of the score or the share", words));
    let sentences = ranking
        .apart
        .iter()
        .flat_map(|shaped| std::iter::once(&shaped.told).chain(&shaped.shapes))
        .chain(&ranking.ranges)
        .flat_map(|told| {
            std::iter::once((told.name, &told.said))
                .chain(told.account.iter().map(|account| (told.name, account)))
        });
    for (of, words) in parts.chain(sentences) {
        for number in numbers_said(words) {
            assert!(matches!(&*number, "0" | "1"), "{of}: {number}");
        }
    }
}

/// The twelve months as a reader names them, the first first. They are typed
/// here apart from analyze's own, so that a name analyze fills in is held to
/// the place in the year a reader takes it for.
const MONTHS_OF_THE_YEAR: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// The place in the year of each month the tool's own words name in `words`,
/// in the order they name them.
fn months_said(words: &Words) -> Vec<usize> {
    runs(words)
        .iter()
        .filter_map(|run| match run {
            Run::Said(text) | Run::Term { words: text, .. } => Some(text),
            Run::Quoted { .. } | Run::Place(_) => None,
        })
        .flat_map(|text| text.split(|character: char| !character.is_alphabetic()))
        .filter_map(|word| MONTHS_OF_THE_YEAR.iter().position(|month| *month == word))
        .map(|before| before + 1)
        .collect()
}

/// The month the account of a year out of date says the limit moves at. It
/// names that month twice, as the one the limit holds from and the one it
/// does not hold before, and then the calendar year's last, of the year
/// whose report may not be in yet.
fn month_said() -> usize {
    let ranking = catalogue::catalogue().ranking;
    let account = apart_named(&ranking.apart, "out_of_date")
        .told
        .account
        .clone()
        .expect("the account is written");
    let months = months_said(&account);
    let [from, before, year_ends] = months.as_slice() else {
        panic!("{months:?}");
    };
    assert_eq!(from, before);
    assert_eq!(*year_ends, MONTHS_OF_THE_YEAR.len());
    *from
}

#[test]
fn the_month_a_year_out_of_date_is_told_of_is_the_month_the_limit_moves_at() {
    let month = month_said();
    assert!((2..=12).contains(&month), "{month}");
    let out_of_date = Err(vec![Why::OutOfDate {
        year_end: "2024-12-31".into(),
    }]);
    let on_its_first_day = format!("2026-{month:02}-01");
    let the_month_before = format!("2026-{:02}-28", month - 1);
    assert_eq!(
        of_a_year_at("2024-01-01", "2024-12-31", &on_its_first_day),
        out_of_date
    );
    assert_eq!(
        of_a_year_at("2024-01-01", "2024-12-31", &the_month_before),
        Ok(())
    );
    // A year that ended in the previous calendar year is in date either side.
    for as_of in [&on_its_first_day, &the_month_before] {
        assert_eq!(of_a_year_at(YEAR.0, YEAR.1, as_of), Ok(()), "{as_of}");
    }
}

/// The name for a reader of the first metric whose name is written, with the
/// metric's own name, and the first metric whose name is not yet written,
/// where there is one.
fn a_metric_named_and_one_not() -> ((&'static str, String), Option<&'static str>) {
    let metrics = catalogue::catalogue().metrics;
    let named = metrics
        .iter()
        .find(|metric| matches!(metric.plain_name, Words::Written(_)))
        .map(|metric| (metric.name, filled(&metric.plain_name, &[])))
        .expect("a metric's name for a reader is written");
    let unnamed = metrics
        .iter()
        .find(|metric| metric.plain_name == Words::NotYetWritten)
        .map(|metric| metric.name);
    (named, unnamed)
}

/// One invented way a metric's figure cannot be placed for each of the
/// seven, with the name its sentence has and what it carries.
fn every_way_struck() -> Vec<(&'static str, Struck, Vec<(Place, String)>)> {
    let ranges = catalogue::catalogue().ranking.ranges;
    let range = filled(&told_named(&ranges, "above_zero").said, &[]);
    vec![
        (
            "absent",
            Struck::Absent {
                reasons: vec!["input_unknown".into()],
            },
            Vec::new(),
        ),
        ("not_held", Struck::NotHeld, Vec::new()),
        (
            "no_instant",
            Struck::NoInstant {
                at: "2031-03-31".into(),
            },
            vec![(Place::At, "2031-03-31".into())],
        ),
        (
            "outside_range",
            Struck::OutsideRange {
                range: Range::AboveZero,
            },
            vec![(Place::Range, range)],
        ),
        (
            "not_a_figure",
            Struck::NotAFigure {
                figure: "an invented figure, 12x".into(),
            },
            vec![(Place::Figure, "an invented figure, 12x".into())],
        ),
        (
            "other_valuation_date",
            Struck::OtherValuationDate {
                valuation_date: Some("2031-05-02".into()),
            },
            vec![(Place::ValuationDate, "2031-05-02".into())],
        ),
        (
            "never_priced",
            Struck::OtherValuationDate {
                valuation_date: None,
            },
            Vec::new(),
        ),
    ]
}

/// The one text a sentence finished for one company is, which holds no
/// place.
fn finished(why: &Why) -> String {
    let said = apart_said(why).expect("the catalogue holds what the reason names");
    assert!(
        !runs(&said).iter().any(|run| matches!(run, Run::Place(_))),
        "{said:?}"
    );
    filled(&said, &[])
}

#[test]
fn each_of_the_ten_reasons_is_said_whole_with_what_it_carried_character_for_character() {
    let apart = catalogue::catalogue().ranking.apart;

    let no_year = Why::NoYear {
        passed_over: vec![duration("2030-04-01", "2031-03-31")],
    };
    assert_eq!(
        finished(&no_year),
        filled(&apart_named(&apart, "no_year").told.said, &[])
    );

    let out_of_date = Why::OutOfDate {
        year_end: "2029-03-31".into(),
    };
    let said = finished(&out_of_date);
    assert_eq!(
        said,
        filled(
            &apart_named(&apart, "out_of_date").told.said,
            &[(Place::YearEnd, "2029-03-31".into())]
        )
    );
    assert!(said.contains("2029-03-31"), "{said}");

    let ((metric, name), _) = a_metric_named_and_one_not();
    let of_a_metric = apart_named(&apart, "struck");
    let ways = every_way_struck();
    assert_eq!(ways.len(), of_a_metric.shapes.len());
    for (way, how, carried) in ways {
        let said = finished(&struck(metric, how));
        let shape = filled(&told_named(&of_a_metric.shapes, way).said, &carried);
        assert_eq!(
            said,
            filled(
                &of_a_metric.told.said,
                &[(Place::Metric, name.clone()), (Place::Struck, shape)]
            ),
            "{way}"
        );
        assert!(said.contains(&name), "{way}: {said}");
        for (_, characters) in &carried {
            assert!(said.contains(characters), "{way}: {said}");
        }
    }
}

#[test]
fn a_reason_that_names_a_metric_whose_name_is_not_yet_written_is_not_yet_written_whole() {
    let (_, unnamed) = a_metric_named_and_one_not();
    let Some(metric) = unnamed else {
        // Every metric's name is written, and so no sentence waits on one.
        return;
    };
    for (way, how, _) in every_way_struck() {
        assert_eq!(
            apart_said(&struck(metric, how)),
            Ok(Words::NotYetWritten),
            "{way}"
        );
    }
}

// The words of a request refused.

/// The first metric the table gives a use `held` holds of whose name for a
/// reader is written, with that name.
fn named_for(held: impl Fn(Use) -> bool) -> (&'static str, String) {
    let metrics = catalogue::catalogue().metrics;
    table()
        .iter()
        .filter(|(_, of)| held(*of))
        .find_map(|(name, _)| {
            let metric = metrics.iter().find(|metric| metric.name == *name)?;
            matches!(metric.plain_name, Words::Written(_))
                .then(|| (*name, filled(&metric.plain_name, &[])))
        })
        .expect("a metric of that use has a name for a reader")
}

/// The metric and its name for a reader that a criterion asking no price is
/// put on.
fn ranked_by_name() -> (&'static str, String) {
    named_for(|held| matches!(held, Use::Ranked { .. }))
}

fn told_of(refusal: &Refusal) -> Told {
    let refusals = catalogue::catalogue().ranking.refusals;
    apart_named(&refusals, refusal_named(refusal)).told.clone()
}

fn use_told(name: &str) -> String {
    let refusals = catalogue::catalogue().ranking.refusals;
    let told = told_named(&apart_named(&refusals, "not_usable").shapes, name).clone();
    filled(
        &told.said,
        &[(
            Place::Range,
            filled(
                &told_named(&catalogue::catalogue().ranking.ranges, "above_zero").said,
                &[],
            ),
        )],
    )
}

/// The one text a refusal's sentence is, held to the catalogue's own sentence
/// with `carried` in its places, and to hold each thing carried.
fn held_to_its_entry(refusal: &Refusal, carried: &[(Place, String)]) {
    let told = told_of(refusal);
    let said = refusal_said(refusal).expect("the catalogue holds what the refusal names");
    assert!(
        !runs(&said).iter().any(|run| matches!(run, Run::Place(_))),
        "{said:?}"
    );
    let said = filled(&said, &[]);
    assert_eq!(said, filled(&told.said, carried), "{refusal:?}");
    let places: Vec<Place> = carried.iter().map(|(place, _)| *place).collect();
    assert_eq!(told.carries, places, "{refusal:?}");
    for (place, characters) in carried {
        assert!(
            runs(&told.said).contains(&Run::Place(*place)),
            "{refusal:?}: {place:?}"
        );
        assert!(said.contains(characters), "{refusal:?}: {said}");
    }
}

/// An invented refusal of each case and of each use, with what it carries.
fn every_refusal() -> Vec<(Refusal, Vec<(Place, String)>)> {
    let (metric, name) = ranked_by_name();
    let (second, second_name) = named_for(|held| held == Use::No);
    let of_metric = (Place::Metric, name.clone());
    let company = || (Place::Company, "0000000042".to_string());
    let uses = [
        (
            Use::Ranked {
                range: Range::AboveZero,
            },
            "ranked",
        ),
        (Use::Priced, "priced"),
        (Use::Screened, "screened"),
        (Use::No, "no"),
    ]
    .map(|(held, entry)| {
        (
            Refusal::NotUsable {
                metric: metric.into(),
                held,
            },
            vec![of_metric.clone(), (Place::Use, use_told(entry))],
        )
    });
    let mut cases = vec![
        (
            Refusal::AsOfNotADate {
                as_of: "the 3rd_of `May`, 2031".into(),
            },
            vec![(Place::AsOf, "the 3rd_of `May`, 2031".into())],
        ),
        (
            Refusal::ValuationDateNotADate {
                valuation_date: "2031-5-2".into(),
            },
            vec![(Place::ValuationDate, "2031-5-2".into())],
        ),
        (Refusal::NoCriterion, Vec::new()),
        (
            Refusal::NotInCatalogue {
                metric: "return_on_everything".into(),
            },
            vec![(Place::MetricTyped, "return_on_everything".into())],
        ),
        (
            Refusal::NotInTable {
                metric: metric.into(),
            },
            vec![of_metric.clone()],
        ),
        (
            Refusal::WeightNotAboveZero {
                metric: metric.into(),
                weight: "-1234567.50".into(),
            },
            vec![of_metric.clone(), (Place::Weight, "-1234567.50".into())],
        ),
        (
            Refusal::MetricTwice {
                metric: metric.into(),
            },
            vec![of_metric.clone()],
        ),
        (
            Refusal::BoundNotAFigure {
                metric: metric.into(),
                bound: " 1,2.0% ".into(),
            },
            vec![of_metric.clone(), (Place::Bound, " 1,2.0% ".into())],
        ),
        (
            Refusal::LowerAboveUpper {
                metric: metric.into(),
            },
            vec![of_metric.clone()],
        ),
        (
            Refusal::NoValuationDate {
                metric: metric.into(),
            },
            vec![of_metric],
        ),
        (
            Refusal::FilerTwice {
                cik: "0000000042".into(),
            },
            vec![company()],
        ),
        (
            Refusal::RowTwice {
                cik: "0000000042".into(),
                period: instant("2031-03-31"),
            },
            vec![company(), (Place::At, "2031-03-31".into())],
        ),
        (
            Refusal::RowTwice {
                cik: "0000000042".into(),
                period: duration("2030-04-01", "2031-03-31"),
            },
            vec![
                company(),
                (Place::Start, "2030-04-01".into()),
                (Place::End, "2031-03-31".into()),
            ],
        ),
        (
            Refusal::Unheld {
                metrics: vec![metric.into(), second.into()],
            },
            vec![(Place::Metrics, format!("{name}; {second_name}"))],
        ),
    ];
    cases.extend(uses);
    cases
}

#[test]
fn every_refusal_has_a_written_sentence_and_no_account_holds_a_place() {
    let refusals = catalogue::catalogue().ranking.refusals;
    let cases = every_refusal();
    for shaped in &refusals {
        assert!(
            cases
                .iter()
                .any(|(refusal, _)| refusal_named(refusal) == shaped.told.name),
            "{}",
            shaped.told.name
        );
        for told in std::iter::once(&shaped.told).chain(&shaped.shapes) {
            assert!(!runs(&told.said).is_empty(), "{}", told.name);
            if let Some(account) = &told.account {
                assert!(
                    !runs(account).iter().any(|run| matches!(run, Run::Place(_))),
                    "{}",
                    told.name
                );
            }
        }
    }
}

#[test]
fn a_refusal_of_each_case_is_said_whole_with_what_it_carried_character_for_character() {
    for (refusal, carried) in every_refusal() {
        held_to_its_entry(&refusal, &carried);
    }
}

#[test]
fn a_refusal_that_names_a_metric_whose_name_is_not_yet_written_is_not_yet_written_whole() {
    let (_, unnamed) = a_metric_named_and_one_not();
    let Some(unnamed) = unnamed else {
        // Every metric's name is written, and so no sentence waits on one.
        return;
    };
    let metric = || Box::from(unnamed);
    let (named, _) = ranked_by_name();
    for refusal in [
        Refusal::NotInTable { metric: metric() },
        Refusal::NotUsable {
            metric: metric(),
            held: Use::Screened,
        },
        Refusal::WeightNotAboveZero {
            metric: metric(),
            weight: "0".into(),
        },
        Refusal::MetricTwice { metric: metric() },
        Refusal::BoundNotAFigure {
            metric: metric(),
            bound: "ten".into(),
        },
        Refusal::LowerAboveUpper { metric: metric() },
        Refusal::NoValuationDate { metric: metric() },
        Refusal::Unheld {
            metrics: vec![named.into(), metric()],
        },
    ] {
        assert_eq!(
            refusal_said(&refusal),
            Ok(Words::NotYetWritten),
            "{refusal:?}"
        );
    }
}

/// Each request `rank` refuses is handed the sentence of the case it is
/// refused for. A metric the table does not place is in no request `rank`
/// can be handed, since every metric of the catalogue is placed.
#[test]
fn a_request_refused_is_handed_the_sentence_of_the_case_it_is_refused_for() {
    let (metric, name) = ranked_by_name();
    let (priced, priced_name) = named_for(|held| held == Use::Priced);
    let (neither, neither_name) = named_for(|held| held == Use::No);
    let of_metric = (Place::Metric, name.clone());
    let on = |weight: &str| criterion(metric, Better::Higher, weight);
    let one = |criteria: Vec<Criterion>| request(AS_OF, Vec::new(), ranking(criteria));
    let limits = |lower, upper| request(AS_OF, vec![within(metric, lower, upper)], None);

    let cases = [
        (
            request("17 December 2026", Vec::new(), None),
            "as_of_not_a_date",
            vec![(Place::AsOf, "17 December 2026".into())],
        ),
        (
            request(
                AS_OF,
                Vec::new(),
                Some(Ranking {
                    criteria: vec![on("1")],
                    valuation_date: Some("2026-13-01".into()),
                }),
            ),
            "valuation_date_not_a_date",
            vec![(Place::ValuationDate, "2026-13-01".into())],
        ),
        (one(Vec::new()), "no_criterion", Vec::new()),
        (
            ranking_on("return_on_everything"),
            "not_in_catalogue",
            vec![(Place::MetricTyped, "return_on_everything".into())],
        ),
        (
            screening(neither),
            "not_usable",
            vec![
                (Place::Metric, neither_name.clone()),
                (Place::Use, use_told("no")),
            ],
        ),
        (
            ranking_on(neither),
            "not_usable",
            vec![(Place::Metric, neither_name), (Place::Use, use_told("no"))],
        ),
        (
            one(vec![on("0")]),
            "weight_not_above_zero",
            vec![of_metric.clone(), (Place::Weight, "0".into())],
        ),
        (
            one(vec![on("1"), on("2")]),
            "metric_twice",
            vec![of_metric.clone()],
        ),
        (
            limits(Some(("ten", true)), None),
            "bound_not_a_figure",
            vec![of_metric.clone(), (Place::Bound, "ten".into())],
        ),
        (
            limits(Some(("0.2", true)), Some(("0.1", true))),
            "lower_above_upper",
            vec![of_metric.clone()],
        ),
        (
            ranking_on(priced),
            "no_valuation_date",
            vec![(Place::Metric, priced_name)],
        ),
    ];
    for (request, entry, carried) in cases {
        let refused = refusal(&request);
        assert_eq!(refusal_named(&refused), entry, "{request:?}");
        held_to_its_entry(&refused, &carried);
    }

    let no_figures = Stored {
        rows: Vec::new(),
        ..worked()
    };
    let refused = rank(&no_figures, &one(vec![on("1")])).expect_err("no figure is held");
    assert_eq!(refusal_named(&refused), "unheld");
    held_to_its_entry(&refused, &[(Place::Metrics, name)]);

    let mut filers = worked();
    filers.filers.push(filer(&cik(3)));
    let mut instants = worked();
    instants
        .rows
        .push(row(&cik(2), instant(YEAR_END), Vec::new()));
    let mut durations = worked();
    durations
        .rows
        .push(row(&cik(2), duration(YEAR.0, YEAR.1), Vec::new()));
    for (stored, entry, carried) in [
        (
            filers,
            "filer_twice",
            vec![(Place::Company, cik(3).to_string())],
        ),
        (
            instants,
            "instant_twice",
            vec![
                (Place::Company, cik(2).to_string()),
                (Place::At, YEAR_END.into()),
            ],
        ),
        (
            durations,
            "duration_twice",
            vec![
                (Place::Company, cik(2).to_string()),
                (Place::Start, YEAR.0.into()),
                (Place::End, YEAR.1.into()),
            ],
        ),
    ] {
        let refused = rank(&stored, &worked_request()).expect_err("a row is handed twice");
        assert_eq!(refusal_named(&refused), entry);
        held_to_its_entry(&refused, &carried);
    }
}

#[test]
fn each_use_a_metric_is_refused_for_is_said_as_the_table_has_it() {
    let refusals = catalogue::catalogue().ranking.refusals;
    let uses: Vec<&str> = apart_named(&refusals, "not_usable")
        .shapes
        .iter()
        .map(|told| told.name)
        .collect();
    assert_eq!(uses, ["ranked", "priced", "screened", "no"]);

    // The nine signals are screened and not ranked, and their names are
    // written by a task of their own.
    for metric in numbered(37..=45) {
        let refused = refusal(&ranking_on(metric));
        let plain = catalogue::catalogue()
            .metrics
            .into_iter()
            .find(|entry| entry.name == metric)
            .expect("the catalogue holds the signal")
            .plain_name;
        if plain == Words::NotYetWritten {
            assert_eq!(refusal_said(&refused), Ok(Words::NotYetWritten));
        } else {
            held_to_its_entry(
                &refused,
                &[
                    (Place::Metric, filled(&plain, &[])),
                    (Place::Use, use_told("screened")),
                ],
            );
        }
    }
}

/// The one number a refusal's words hold beside zero and one: the digits a
/// weight may have.
fn digits_said() -> usize {
    let mut numbers = Vec::new();
    for shaped in catalogue::catalogue().ranking.refusals {
        for told in std::iter::once(&shaped.told).chain(&shaped.shapes) {
            for words in std::iter::once(&told.said).chain(&told.account) {
                numbers.extend(
                    numbers_said(words)
                        .into_iter()
                        .filter(|number| !matches!(&**number, "0" | "1"))
                        .map(|number| (told.name, number)),
                );
            }
        }
    }
    let [("weight_not_above_zero", digits)] = numbers.as_slice() else {
        panic!("{numbers:?}");
    };
    digits.parse().expect("the number is a count")
}

#[test]
fn a_weight_is_read_as_the_words_of_its_refusal_say() {
    let digits = digits_said();
    let refused = |weight: &str| {
        rank(
            &worked(),
            &request(
                AS_OF,
                Vec::new(),
                ranking(vec![criterion(RETURN_ON_ASSETS, Better::Higher, weight)]),
            ),
        )
        .is_err()
    };
    let most = "7".repeat(digits);
    let more = "7".repeat(digits + 1);
    for read in [
        most.clone(),
        format!("{most}00"),
        format!("0.00{most}"),
        "1.50".into(),
    ] {
        assert!(!refused(&read), "{read}");
    }
    for unread in [
        &*more,
        &*format!("0.{more}"),
        "0",
        "-1",
        "1,000",
        "10%",
        "0.1.2",
        "1.",
        ".5",
        "+1",
        " 1",
        "",
    ] {
        assert!(refused(unread), "{unread}");
    }
}

#[test]
fn a_limit_and_a_day_are_read_as_the_words_of_their_refusals_say() {
    let limited = |bound: &str| {
        rank(
            &worked(),
            &request(
                AS_OF,
                vec![within(RETURN_ON_ASSETS, Some((bound, true)), None)],
                None,
            ),
        )
    };
    for read in ["-0.5", "0", "12.50"] {
        assert!(limited(read).is_ok(), "{read}");
    }
    for unread in ["1,000", "10%", "0.1.2", "1.", ".5", "+1", "- 1", ""] {
        assert!(
            matches!(limited(unread), Err(Refusal::BoundNotAFigure { .. })),
            "{unread}"
        );
    }

    let made_on = |day: &str| rank(&worked(), &request(day, Vec::new(), None));
    assert!(made_on("2026-02-05").is_ok());
    for unread in [
        "26-02-05",
        "2026-2-05",
        "2026-02-5",
        "05-02-2026",
        "2026/02/05",
        "2026-02-30",
        "",
    ] {
        assert!(
            matches!(made_on(unread), Err(Refusal::AsOfNotADate { .. })),
            "{unread}"
        );
    }
}
