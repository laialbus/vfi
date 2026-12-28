//! The ranking of what store holds: invented hand-overs written through
//! `Writes` to a store in a temporary directory, ranked through
//! `vfi_corpus::rank_stored`, giving the answers
//! `docs/adr/how-a-ranking-scores-and-orders-companies.md` works through.
//!
//! Every company, figure, setting, ticker, accession and date here is
//! invented, as the record's own: "*Every company and figure here is
//! invented.*"

mod support;

use std::cell::{Cell, RefCell};
use std::num::NonZeroU32;

use vfi_analyze::rank::{
    Answer, Apart, Better, Bound, Company, Condition, Criterion, Only, Order, Placed, Range,
    Ranking, Refusal, Request, Scored, Struck, Unplaced, Why,
};
use vfi_analyze::{Settings, analyze};
use vfi_contracts::analyze_store::{
    HandOver, Metric, Note, Notes, Outcome, Premises, Prices, Reason, Reasons, Results, Setting,
};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, KeptBeside, Kind, Period, Resolution, Row,
    Rule, SetBy, SourceTag,
};
use vfi_contracts::fetch_analyze::{self, CloseCurrency, Crossing, Splits};
use vfi_corpus::{Unranked, rank_stored};
use vfi_store::{Chosen, Held, Kept, LocalStore, Query, Reads, Unread, Writes};

use support::*;

const RETURN_ON_ASSETS: &str = "return_on_assets";
const DEBT_TO_EQUITY: &str = "debt_to_equity";
const CURRENT_RATIO: &str = "current_ratio";
const PRICE_TO_SALES: &str = "price_to_sales";

const AS_OF: &str = "2026-12-17";
const YEAR: (&str, &str) = ("2025-01-01", "2025-12-31");
const YEAR_END: &str = "2025-12-31";
/// A quarter ending after the year, which a ranking never reads.
const QUARTER: (&str, &str) = ("2026-07-01", "2026-09-30");

fn premises() -> Premises {
    let setting = |name: &str, value: &str| Setting {
        name: name.into(),
        value: value.into(),
    };
    Premises::under(
        NonZeroU32::new(1).expect("one is positive"),
        vec![
            setting("graham_aaa_bond_yield", "0.05"),
            setting("dividend_growth_years", "5"),
        ],
    )
    .expect("each name once")
}

/// The same settings under the next method version.
fn other_premises() -> Premises {
    let premises = premises();
    Premises::under(
        premises
            .method_version()
            .checked_add(1)
            .expect("a small version"),
        premises.settings().to_vec(),
    )
    .expect("each name once")
}

/// The ten digits of the `at`th company.
fn cik(at: usize) -> String {
    digits(9_999_999_900 + u64::try_from(at).expect("a small count"))
}

/// The time the `at`th company's filer is written, its own to each.
fn written(at: usize) -> String {
    format!("pass {at} at 2026-12-01T09:00:00Z")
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

fn value(name: &str, figure: &str) -> Metric {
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

/// A row of the history at `period` where every concept is unknown but
/// `not_applicable`, which a bank's kind excludes.
fn witness(period: Period, not_applicable: Option<Concept>) -> Row {
    Row::at(
        period,
        std::array::from_fn(|at| {
            let concept = Concept::ALL[at];
            if Some(concept) == not_applicable {
                Resolution::NotApplicable {
                    excluded: concept
                        .definition()
                        .applies_to
                        .excluding(Kind::Bank)
                        .expect("the concept does not apply to a bank"),
                }
            } else {
                Resolution::Unknown {
                    attempted: Attempts::in_filings(
                        Attempted::in_filing(
                            "0009999999-26-000001".into(),
                            Attempt::that_ran(Vec::new()),
                        ),
                        Vec::new(),
                    ),
                }
            }
        }),
    )
}

/// A hand-over for `cik` under `premises`, with `prices`, `results` and the
/// history rows its absences name.
fn handover(
    cik: &str,
    history: Vec<Row>,
    prices: Prices,
    premises: Premises,
    results: Vec<(Period, Vec<Metric>)>,
) -> HandOver {
    HandOver::of(
        History::of(cik.into(), history),
        prices,
        premises,
        results
            .into_iter()
            .map(|(period, metrics)| Results::at(period, metrics).expect("each metric once"))
            .collect(),
    )
    .expect("one filer, each period once")
}

fn write(store: &mut LocalStore, handover: &HandOver, written: &str) {
    store
        .write(handover, written)
        .unwrap_or_else(|why| panic!("{} is written: {why}", handover.filer()));
}

// The worked set of the record's "Worked through".

const NAMES: [&str; 10] = [
    "Alder", "Birch", "Cedar", "Dune", "Elm", "Fir", "Gorse", "Hazel", "Ivy", "Juniper",
];

/// Each company's return on assets, debt to equity and current ratio, where
/// `!` marks the absence the record names.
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

fn cik_of(name: &str) -> String {
    cik(NAMES.iter().position(|named| *named == name).expect(name) + 1)
}

/// The `at`th worked company, under `premises`: its year, the instant the
/// year ends at, and a later quarter and its instant, which no ranking reads.
fn worked_handover(at: usize, premises: Premises) -> HandOver {
    worked_handover_stating(at, premises, &[])
}

/// A value of `amount` read from one invented fact, with each of `kept` kept
/// beside it as the stand-in the same filing states.
fn read_beside(amount: &str, kept: &[&str]) -> Resolution {
    let tag = |element: &str| SourceTag {
        taxonomy: "us-gaap".into(),
        tag: element.into(),
        currency: Some("USD".into()),
    };
    let rule = |id: &str| Rule {
        registry: "1".into(),
        id: id.into(),
    };
    Resolution::Value {
        amount: amount.into(),
        set_by: SetBy::Read {
            source_tags: vec![tag("ExactForTheCase")],
            filing: "0009999999-26-000001".into(),
            rule: rule("exact"),
            kept_beside: kept
                .iter()
                .map(|amount| KeptBeside {
                    amount: (*amount).into(),
                    source_tags: vec![tag("StandInForTheCase")],
                    rule: rule("stand_in"),
                })
                .collect(),
        },
    }
}

/// A row at `period` where each of `given` is as stated and every other
/// concept is unknown.
fn stating(period: Period, given: &[(Concept, Resolution)]) -> Row {
    let unknown = witness(period.clone(), None);
    Row::at(
        period,
        std::array::from_fn(|at| {
            let concept = Concept::ALL[at];
            given
                .iter()
                .find(|(stated, _)| *stated == concept)
                .map_or_else(|| unknown.of(concept).clone(), |(_, state)| state.clone())
        }),
    )
}

/// The `at`th worked company as [`worked_handover`] gives it, its return on
/// assets carrying a note of each of `shapes`: the year's net income is then
/// a value in its history with a figure of each shape kept beside it.
fn worked_handover_stating(at: usize, premises: Premises, shapes: &[Shape]) -> HandOver {
    let cik = cik(at + 1);
    let (roa, debt, current) = WORKED[at];
    let stated: Vec<&str> = shapes.iter().map(|shape| shape.kept_beside_100()).collect();
    let year = stating(
        duration(YEAR.0, YEAR.1),
        &[(Concept::NetIncome, read_beside("100", &stated))],
    );
    let notes = Notes::of(
        shapes
            .iter()
            .map(|shape| shape.note(&year, Concept::NetIncome))
            .collect(),
    )
    .expect("each shape once");
    let return_on_assets = Metric {
        name: RETURN_ON_ASSETS.into(),
        outcome: Outcome::Value {
            figure: roa.into(),
            notes,
        },
    };
    let year_end = || {
        let row = witness(
            instant(YEAR_END),
            (current == "!input_not_applicable").then_some(Concept::CurrentAssets),
        );
        let cell = |name: &str, figure: &str| match figure {
            "!input_not_applicable" => absent(
                name,
                Reason::input_not_applicable(&row, Concept::CurrentAssets)
                    .expect("current assets do not apply"),
            ),
            "!input_unknown" => absent(
                name,
                Reason::input_unknown(&row, Concept::LongTermDebt)
                    .expect("long-term debt is unknown"),
            ),
            figure => value(name, figure),
        };
        let metrics = vec![cell(DEBT_TO_EQUITY, debt), cell(CURRENT_RATIO, current)];
        (row, metrics)
    };
    let (witnessed, at_year_end) = year_end();
    let history = if shapes.is_empty() {
        vec![witnessed]
    } else {
        vec![witnessed, year]
    };
    handover(
        &cik,
        history,
        Prices::NotAsked {},
        premises,
        vec![
            (duration(YEAR.0, YEAR.1), vec![return_on_assets]),
            (instant(YEAR_END), at_year_end),
            (
                duration(QUARTER.0, QUARTER.1),
                vec![value(RETURN_ON_ASSETS, "0.5")],
            ),
            (
                instant(QUARTER.1),
                vec![value(DEBT_TO_EQUITY, "0.01"), value(CURRENT_RATIO, "90")],
            ),
        ],
    )
}

/// A store holding the ten, written last to first, each under `premises_of`
/// its place and with a written time of its own.
fn worked(test: &str, premises_of: impl Fn(usize) -> Premises) -> World {
    let mut world = World::new(test, Edgar::default());
    for at in (0..NAMES.len()).rev() {
        write(
            &mut world.store,
            &worked_handover(at, premises_of(at)),
            &written(at + 1),
        );
    }
    world
}

fn criterion(metric: &str, better: Better, weight: &str) -> Criterion {
    Criterion {
        metric: metric.into(),
        better,
        weight: weight.into(),
    }
}

fn request(as_of: &str, screen: Vec<Condition>, ranking: Option<Ranking>) -> Request {
    Request {
        as_of: as_of.into(),
        premises: premises(),
        screen,
        ranking,
    }
}

fn worked_request() -> Request {
    request(
        AS_OF,
        Vec::new(),
        Some(Ranking {
            criteria: vec![
                criterion(RETURN_ON_ASSETS, Better::Higher, "2"),
                criterion(DEBT_TO_EQUITY, Better::Lower, "1"),
                criterion(CURRENT_RATIO, Better::Higher, "1"),
            ],
            valuation_date: None,
        }),
    )
}

fn ranked(store: &impl Reads, request: &Request) -> Answer {
    rank_stored(store, request).unwrap_or_else(|why| panic!("nothing was ranked: {why}"))
}

fn scored(answer: &Answer) -> &[Scored] {
    match &answer.order {
        Order::Scored(scored) => scored,
        other => panic!("not a ranking's order: {other:?}"),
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

/// The record's column "Shares (recommended)": each place, company, score and
/// share per criterion, as analyze writes them.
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
        cik: cik_of(name).into(),
        year: duration(YEAR.0, YEAR.1),
        passed_over: Vec::new(),
    }
}

/// Every row store holds of the three metrics, and every filer it holds.
fn everything(store: &LocalStore) -> (Vec<Held>, vfi_store::Answer) {
    let held = store.held().expect("the store reads");
    let rows = store
        .query(&Query {
            metrics: vec![
                RETURN_ON_ASSETS.into(),
                DEBT_TO_EQUITY.into(),
                CURRENT_RATIO.into(),
            ],
            ..Query::default()
        })
        .expect("the store reads");
    (held, rows)
}

#[test]
fn the_worked_set_written_to_a_store_ranks_as_the_record_works_it() {
    let world = worked("rank_worked", |_| premises());
    let before = everything(&world.store);

    let answer = ranked(&world.store, &worked_request());

    let got: Vec<(usize, &str, &str, Vec<&str>)> = scored(&answer)
        .iter()
        .map(|scored| {
            (
                scored.place,
                &*scored.company.cik,
                &*scored.score,
                scored
                    .criteria
                    .iter()
                    .map(|placed| &*placed.share)
                    .collect(),
            )
        })
        .collect();
    let ciks: Vec<String> = SHARES.iter().map(|(_, name, ..)| cik_of(name)).collect();
    let expected: Vec<(usize, &str, &str, Vec<&str>)> = SHARES
        .iter()
        .zip(&ciks)
        .map(|((place, _, score, shares), cik)| (*place, &**cik, *score, shares.to_vec()))
        .collect();
    assert_eq!(got, expected);
    for scored in scored(&answer) {
        let at = NAMES
            .iter()
            .position(|name| *cik_of(name) == *scored.company.cik)
            .expect("a worked company");
        assert_eq!(scored.company, worked_company(NAMES[at]));
        let (roa, debt, current) = WORKED[at];
        let figures: Vec<(&str, &str)> = scored
            .criteria
            .iter()
            .map(|placed| (&*placed.metric, &*placed.figure))
            .collect();
        assert_eq!(
            figures,
            [
                (RETURN_ON_ASSETS, roa),
                (DEBT_TO_EQUITY, debt),
                (CURRENT_RATIO, current)
            ]
        );
    }

    let listed: Vec<Apart> = ["Dune", "Gorse", "Hazel"]
        .iter()
        .map(|name| Apart {
            cik: cik_of(name).into(),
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

    assert_eq!(answer.made.request, worked_request());
    assert_eq!(answer.made.scored, SHARES.len());
    let times: Vec<(Box<str>, Box<str>)> = (1..=NAMES.len())
        .map(|at| (cik(at).into(), written(at).into()))
        .collect();
    assert_eq!(answer.made.written, times);

    assert_eq!(
        everything(&world.store),
        before,
        "the ranking changed store"
    );
    assert_eq!(
        ranked(&world.store, &worked_request()),
        answer,
        "a second call answers otherwise"
    );
}

#[test]
fn a_filer_whose_overlapping_year_must_be_refused_is_read_at_the_year_before() {
    let mut world = World::new("rank_overlapping_year", Edgar::default());
    let overlapping = duration("2025-04-01", "2026-03-31");
    write(
        &mut world.store,
        &handover(
            &cik(1),
            Vec::new(),
            Prices::NotAsked {},
            premises(),
            vec![
                (
                    duration("2024-01-01", "2024-12-31"),
                    vec![value(RETURN_ON_ASSETS, "0.02")],
                ),
                (
                    duration(YEAR.0, YEAR.1),
                    vec![value(RETURN_ON_ASSETS, "0.05")],
                ),
                (overlapping.clone(), vec![value("net_margin", "0.07")]),
                (instant("2024-12-31"), vec![value(DEBT_TO_EQUITY, "0.3")]),
                (instant(YEAR_END), vec![value(DEBT_TO_EQUITY, "0.4")]),
                (instant("2026-03-31"), vec![value(DEBT_TO_EQUITY, "0.1")]),
            ],
        ),
        &written(1),
    );
    write(
        &mut world.store,
        &handover(
            &cik(2),
            Vec::new(),
            Prices::NotAsked {},
            premises(),
            vec![
                (
                    duration(YEAR.0, YEAR.1),
                    vec![value(RETURN_ON_ASSETS, "0.01")],
                ),
                (instant(YEAR_END), vec![value(DEBT_TO_EQUITY, "9")]),
            ],
        ),
        &written(2),
    );

    let answer = ranked(
        &world.store,
        &request(
            "2026-05-01",
            Vec::new(),
            Some(Ranking {
                criteria: vec![
                    criterion(RETURN_ON_ASSETS, Better::Higher, "1"),
                    criterion(DEBT_TO_EQUITY, Better::Lower, "1"),
                ],
                valuation_date: None,
            }),
        ),
    );
    let first = scored(&answer)
        .iter()
        .find(|scored| *scored.company.cik == *cik(1))
        .unwrap_or_else(|| panic!("the first company is not scored: {answer:#?}"));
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
fn a_filer_held_under_other_premises_is_left_out() {
    let world = worked("rank_other_premises", |at| {
        if NAMES[at] == "Birch" {
            other_premises()
        } else {
            premises()
        }
    });
    let birch = cik_of("Birch");
    assert!(
        world
            .store
            .held()
            .expect("the store reads")
            .iter()
            .any(|held| held.cik() == birch),
        "Birch is held"
    );

    let answer = ranked(&world.store, &worked_request());
    assert!(
        scored(&answer)
            .iter()
            .all(|scored| *scored.company.cik != *birch)
    );
    assert!(answer.apart.iter().all(|apart| *apart.cik != *birch));
    assert!(
        answer
            .screened_out
            .iter()
            .all(|out| *out.company.cik != *birch)
    );
    let read: Vec<&str> = answer.made.written.iter().map(|(cik, _)| &**cik).collect();
    assert_eq!(read.len(), NAMES.len() - 1);
    assert!(!read.contains(&&*birch));
}

#[test]
fn a_screen_alone_comes_back_in_cik_order() {
    let world = worked("rank_screen_alone", |_| premises());
    let answer = ranked(
        &world.store,
        &request(
            AS_OF,
            vec![Condition::Within {
                metric: RETURN_ON_ASSETS.into(),
                lower: Some(Bound {
                    figure: "0.05".into(),
                    inclusive: false,
                }),
                upper: None,
            }],
            None,
        ),
    );
    let Order::Passing(passing) = &answer.order else {
        panic!("not a screen's order: {:?}", answer.order);
    };
    let passing: Vec<&str> = passing.iter().map(|company| &*company.cik).collect();
    let names = |names: &[&str]| -> Vec<String> { names.iter().map(|name| cik_of(name)).collect() };
    assert_eq!(passing, names(&["Alder", "Birch", "Cedar", "Fir", "Hazel"]));
    let out: Vec<&str> = answer
        .screened_out
        .iter()
        .map(|out| &*out.company.cik)
        .collect();
    assert_eq!(out, names(&["Dune", "Elm", "Gorse", "Ivy", "Juniper"]));
    assert!(answer.apart.is_empty());
}

// Notes: kept with the cell, handed on beside the figure, read by nothing.

/// One of the two shapes of the note `stated_otherwise`.
#[derive(Clone, Copy)]
enum Shape {
    OtherSign,
    OtherSize,
}

impl Shape {
    /// A figure that is of this shape beside a value of 100.
    fn kept_beside_100(self) -> &'static str {
        match self {
            Shape::OtherSign => "-100",
            Shape::OtherSize => "250",
        }
    }

    fn note(self, row: &Row, concept: Concept) -> Note {
        match self {
            Shape::OtherSign => Note::other_sign(row, concept),
            Shape::OtherSize => Note::other_size(row, concept),
        }
        .expect("the value was read with a figure beside it")
    }

    /// The note's name and this shape, as store keeps them.
    fn kept(self) -> &'static str {
        match self {
            Shape::OtherSign => "stated_otherwise.other_sign",
            Shape::OtherSize => "stated_otherwise.other_size",
        }
    }
}

/// A figure's notes as store keeps them where it carries a note of each of
/// `shapes`: the note's name, then the name and each shape.
fn kept_notes(shapes: &[Shape]) -> Vec<Box<str>> {
    shapes
        .first()
        .map(|_| "stated_otherwise")
        .into_iter()
        .chain(shapes.iter().map(|shape| shape.kept()))
        .map(Box::from)
        .collect()
}

/// The shapes each worked company's return on assets is written with: each
/// shape and both, on the first and the last of the order, on one of the two
/// that tie, and on one listed apart.
fn shapes_of(name: &str) -> &'static [Shape] {
    match name {
        "Alder" | "Dune" => &[Shape::OtherSign],
        "Cedar" | "Juniper" => &[Shape::OtherSize],
        "Ivy" => &[Shape::OtherSign, Shape::OtherSize],
        _ => &[],
    }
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
fn the_worked_set_written_with_notes_keeps_every_place_and_share_and_hands_each_note_on() {
    let plain = worked("rank_notes_without", |_| premises());
    let mut noted = World::new("rank_notes_with", Edgar::default());
    for at in (0..NAMES.len()).rev() {
        write(
            &mut noted.store,
            &worked_handover_stating(at, premises(), shapes_of(NAMES[at])),
            &written(at + 1),
        );
    }

    let without = ranked(&plain.store, &worked_request());
    let with = ranked(&noted.store, &worked_request());

    let places: Vec<(usize, &str)> = scored(&with)
        .iter()
        .map(|scored| (scored.place, &*scored.company.cik))
        .collect();
    let ciks: Vec<String> = SHARES.iter().map(|(_, name, ..)| cik_of(name)).collect();
    let expected: Vec<(usize, &str)> = SHARES
        .iter()
        .zip(&ciks)
        .map(|((place, ..), cik)| (*place, &**cik))
        .collect();
    assert_eq!(places, expected);
    assert_eq!(without_notes(with.clone()), without);

    for scored in scored(&with) {
        let name = NAMES
            .iter()
            .find(|name| *cik_of(name) == *scored.company.cik)
            .expect("a worked company");
        for placed in &scored.criteria {
            let kept = if *placed.metric == *RETURN_ON_ASSETS {
                kept_notes(shapes_of(name))
            } else {
                Vec::new()
            };
            assert_eq!(placed.notes, kept, "{name} {}", placed.metric);
        }
    }
    let carried = |answer: &Answer| {
        scored(answer)
            .iter()
            .flat_map(|scored| &scored.criteria)
            .filter(|placed| !placed.notes.is_empty())
            .count()
    };
    assert_eq!(carried(&with), 4, "Alder's, Cedar's, Ivy's and Juniper's");
    assert_eq!(carried(&without), 0);
    assert_eq!(
        apart(&with, &cik_of("Dune")),
        apart(&without, &cik_of("Dune"))
    );
}

/// One invented annual report as analyze hands it over: net income of
/// `amount` over the year with each of `kept` beside it, total assets of
/// 1,000,000 at the instants the year opens and closes at, and every other
/// concept unknown.
fn analyzed(cik: &str, amount: &str, kept: &[&str]) -> HandOver {
    let total_assets = |at: &str| {
        stating(
            instant(at),
            &[(Concept::TotalAssets, read_beside("1000000", &[]))],
        )
    };
    let history = History::of(
        cik.into(),
        vec![
            stating(
                duration(YEAR.0, YEAR.1),
                &[(Concept::NetIncome, read_beside(amount, kept))],
            ),
            total_assets("2024-12-31"),
            total_assets(YEAR_END),
        ],
    );
    analyze(history, None, &Settings::preset()).expect("no crossing is handed")
}

#[test]
fn a_note_analyze_writes_is_kept_by_store_and_handed_on_beside_the_figure_it_scored() {
    const OTHER_SIGN: [&str; 2] = ["stated_otherwise", "stated_otherwise.other_sign"];
    const OTHER_SIZE: [&str; 2] = ["stated_otherwise", "stated_otherwise.other_size"];
    // The record's Example Ash, Example Bay and Example Cob.
    let reports = [
        ("60000", "-45000"),
        ("900000", "90000"),
        ("-700000", "-720000"),
    ];

    let mut noted = World::new("rank_analyzed_with", Edgar::default());
    let mut plain = World::new("rank_analyzed_without", Edgar::default());
    for (at, (amount, kept)) in reports.iter().enumerate() {
        let cik = cik(at + 1);
        write(
            &mut noted.store,
            &analyzed(&cik, amount, &[kept]),
            &written(at + 1),
        );
        write(
            &mut plain.store,
            &analyzed(&cik, amount, &[]),
            &written(at + 1),
        );
    }

    let asked = Request {
        as_of: AS_OF.into(),
        premises: analyzed(&cik(1), "60000", &[]).premises().clone(),
        screen: Vec::new(),
        ranking: Some(Ranking {
            criteria: vec![criterion(RETURN_ON_ASSETS, Better::Higher, "1")],
            valuation_date: None,
        }),
    };
    let with = ranked(&noted.store, &asked);

    let got: Vec<(usize, &str, &str, &str, Vec<&str>)> = scored(&with)
        .iter()
        .map(|scored| {
            let [placed] = scored.criteria.as_slice() else {
                panic!("one criterion is asked: {scored:?}");
            };
            (
                scored.place,
                &*scored.company.cik,
                &*placed.figure,
                &*placed.share,
                placed.notes.iter().map(|note| &**note).collect(),
            )
        })
        .collect();
    let (ash, bay, cob) = (cik(1), cik(2), cik(3));
    assert_eq!(
        got,
        [
            (1, &*bay, "0.9", "1", OTHER_SIZE.to_vec()),
            (2, &*ash, "0.06", "0.5", OTHER_SIGN.to_vec()),
            (3, &*cob, "-0.7", "0", OTHER_SIZE.to_vec()),
        ]
    );
    assert_eq!(without_notes(with), ranked(&plain.store, &asked));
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

#[test]
fn a_price_criterion_lists_apart_a_filer_priced_at_another_valuation_date() {
    let mut world = World::new("rank_valuation_date", Edgar::default());
    let dates = [
        Some("2026-12-01"),
        Some("2026-12-01"),
        Some("2026-11-02"),
        None,
    ];
    for (at, date) in dates.iter().enumerate() {
        let cik = cik(at + 1);
        let prices = match date {
            Some(date) => priced_at(&cik, date),
            None => Prices::NotAsked {},
        };
        write(
            &mut world.store,
            &handover(
                &cik,
                Vec::new(),
                prices,
                premises(),
                vec![(duration(YEAR.0, YEAR.1), vec![value(PRICE_TO_SALES, "2")])],
            ),
            &written(at + 1),
        );
    }

    let answer = ranked(
        &world.store,
        &request(
            AS_OF,
            Vec::new(),
            Some(Ranking {
                criteria: vec![criterion(PRICE_TO_SALES, Better::Lower, "1")],
                valuation_date: Some("2026-12-01".into()),
            }),
        ),
    );
    let ranked: Vec<&str> = scored(&answer)
        .iter()
        .map(|scored| &*scored.company.cik)
        .collect();
    assert_eq!(ranked, [cik(1), cik(2)]);
    assert_eq!(
        apart(&answer, &cik(3)).reasons,
        [struck(
            PRICE_TO_SALES,
            Struck::OtherValuationDate {
                valuation_date: Some("2026-11-02".into())
            }
        )]
    );
    assert_eq!(
        apart(&answer, &cik(4)).reasons,
        [struck(
            PRICE_TO_SALES,
            Struck::OtherValuationDate {
                valuation_date: None
            }
        )]
    );
}

#[test]
fn a_metric_no_stored_row_holds_reaches_rank_and_is_refused_by_name() {
    let world = worked("rank_unheld", |_| premises());
    let mut asked = worked_request();
    if let Some(ranking) = &mut asked.ranking {
        ranking
            .criteria
            .push(criterion("quick_ratio", Better::Higher, "1"));
    }
    let unheld = world
        .store
        .query(&Query {
            metrics: vec!["quick_ratio".into()],
            ..Query::default()
        })
        .expect("the store reads");
    assert_eq!(unheld.unheld(), [Box::from("quick_ratio")]);

    match rank_stored(&world.store, &asked) {
        Err(Unranked::Refused(Refusal::Unheld { metrics })) => {
            assert_eq!(metrics, [Box::from("quick_ratio")]);
        }
        other => panic!("not refused as unheld: {other:?}"),
    }
}

/// A filer of three periods for each of `ciks`: a year holding return on
/// assets, the instant it ends at holding debt to equity, and a later quarter
/// holding net margin, which no ranking reads.
fn with_a_metric_at_a_quarter_alone(test: &str, ciks: &[(usize, Premises)]) -> World {
    let mut world = World::new(test, Edgar::default());
    for (at, premises) in ciks {
        write(
            &mut world.store,
            &handover(
                &cik(*at),
                Vec::new(),
                Prices::NotAsked {},
                premises.clone(),
                vec![
                    (
                        duration(YEAR.0, YEAR.1),
                        vec![value(RETURN_ON_ASSETS, &format!("0.0{at}"))],
                    ),
                    (instant(YEAR_END), vec![value(DEBT_TO_EQUITY, "0.4")]),
                    (
                        duration(QUARTER.0, QUARTER.1),
                        vec![value("net_margin", "0.07")],
                    ),
                ],
            ),
            &written(*at),
        );
    }
    world
}

fn ranking_on(metrics: &[&str]) -> Request {
    request(
        AS_OF,
        Vec::new(),
        Some(Ranking {
            criteria: metrics
                .iter()
                .map(|metric| criterion(metric, Better::Higher, "1"))
                .collect(),
            valuation_date: None,
        }),
    )
}

#[test]
fn a_metric_is_refused_where_no_stored_row_holds_it_and_not_where_a_row_not_read_does() {
    let world = with_a_metric_at_a_quarter_alone(
        "rank_held_where",
        &[(1, premises()), (2, premises()), (3, premises())],
    );

    // Held at the row read.
    let held = ranked(&world.store, &ranking_on(&[RETURN_ON_ASSETS]));
    let places: Vec<(usize, &str)> = scored(&held)
        .iter()
        .map(|scored| (scored.place, &*scored.company.cik))
        .collect();
    assert_eq!(places, [(1, &*cik(3)), (2, &*cik(2)), (3, &*cik(1))]);
    assert!(held.apart.is_empty());

    // Held only at a period no ranking reads: not refused, and not held at
    // the row each company is read at.
    let elsewhere = ranked(&world.store, &ranking_on(&[RETURN_ON_ASSETS, "net_margin"]));
    assert_eq!(elsewhere.order, Order::Scored(Vec::new()));
    let listed: Vec<Apart> = (1..=3)
        .map(|at| Apart {
            cik: cik(at).into(),
            read: Some(Company {
                cik: cik(at).into(),
                year: duration(YEAR.0, YEAR.1),
                passed_over: Vec::new(),
            }),
            reasons: vec![struck("net_margin", Struck::NotHeld)],
        })
        .collect();
    assert_eq!(elsewhere.apart, listed);
    let screened = ranked(
        &world.store,
        &request(
            AS_OF,
            vec![Condition::NotHeld {
                metric: "net_margin".into(),
            }],
            None,
        ),
    );
    let Order::Passing(passing) = &screened.order else {
        panic!("not a screen's order: {:?}", screened.order);
    };
    assert_eq!(passing.len(), 3);

    // Held at no stored row: refused, and named alone.
    for asked in [
        ranking_on(&[RETURN_ON_ASSETS, "net_margin", "quick_ratio"]),
        ranking_on(&["quick_ratio", RETURN_ON_ASSETS]),
    ] {
        match rank_stored(&world.store, &asked) {
            Err(Unranked::Refused(Refusal::Unheld { metrics })) => {
                assert_eq!(metrics, [Box::from("quick_ratio")]);
            }
            other => panic!("not refused as unheld: {other:?}"),
        }
    }
}

#[test]
fn a_metric_only_a_filer_under_other_premises_holds_is_refused() {
    let mut world = with_a_metric_at_a_quarter_alone(
        "rank_held_under_other_premises",
        &[(1, premises()), (2, premises())],
    );
    write(
        &mut world.store,
        &handover(
            &cik(3),
            Vec::new(),
            Prices::NotAsked {},
            other_premises(),
            vec![
                (
                    duration(YEAR.0, YEAR.1),
                    vec![
                        value(RETURN_ON_ASSETS, "0.03"),
                        value("gross_margin", "0.5"),
                    ],
                ),
                (instant(YEAR_END), vec![value(CURRENT_RATIO, "2")]),
            ],
        ),
        &written(3),
    );

    match rank_stored(
        &world.store,
        &ranking_on(&[CURRENT_RATIO, "gross_margin", RETURN_ON_ASSETS]),
    ) {
        Err(Unranked::Refused(Refusal::Unheld { metrics })) => {
            assert_eq!(
                metrics,
                [Box::from(CURRENT_RATIO), Box::from("gross_margin")]
            );
        }
        other => panic!("not refused as unheld: {other:?}"),
    }
}

/// A store as the call reads it, keeping what each `chosen` is asked and
/// counting every other read.
struct Watched<'a> {
    store: &'a LocalStore,
    chosen: RefCell<Vec<(Vec<Box<str>>, Premises)>>,
    /// How many filers' durations the function handed in was given.
    filers: Cell<usize>,
    queries: Cell<usize>,
    held: Cell<usize>,
    read: Cell<usize>,
}

impl<'a> Watched<'a> {
    fn new(store: &'a LocalStore) -> Self {
        Watched {
            store,
            chosen: RefCell::new(Vec::new()),
            filers: Cell::new(0),
            queries: Cell::new(0),
            held: Cell::new(0),
            read: Cell::new(0),
        }
    }
}

impl Reads for Watched<'_> {
    fn read(&self, cik: &str) -> Result<Option<Kept>, Unread> {
        self.read.set(self.read.get() + 1);
        self.store.read(cik)
    }

    fn held(&self) -> Result<Vec<Held>, Unread> {
        self.held.set(self.held.get() + 1);
        self.store.held()
    }

    fn query(&self, query: &Query) -> Result<vfi_store::Answer, Unread> {
        self.queries.set(self.queries.get() + 1);
        self.store.query(query)
    }

    fn chosen(
        &self,
        metrics: &[Box<str>],
        premises: &Premises,
        wanted: &dyn Fn(&[Period]) -> Vec<Period>,
    ) -> Result<Chosen, Unread> {
        self.chosen
            .borrow_mut()
            .push((metrics.to_vec(), premises.clone()));
        self.store.chosen(metrics, premises, &|durations| {
            self.filers.set(self.filers.get() + 1);
            wanted(durations)
        })
    }
}

/// A ranking asks store once: the metrics it names, each once, its premises,
/// and a function, which store calls once for each filer. So what store is
/// asked is the same at one filer, at ten, and at 8,000: nothing in it names
/// a filer or a period, and no statement beneath it binds a value for each.
#[test]
fn store_is_asked_the_same_at_ten_filers_as_at_one() {
    let expected = (
        vec![
            Box::from(CURRENT_RATIO),
            Box::from(DEBT_TO_EQUITY),
            Box::from(RETURN_ON_ASSETS),
        ],
        premises(),
    );

    let mut one = World::new("rank_asked_one", Edgar::default());
    write(&mut one.store, &worked_handover(0, premises()), &written(1));
    let ten = worked("rank_asked_ten", |_| premises());

    for (world, filers) in [(&one, 1), (&ten, NAMES.len())] {
        let watched = Watched::new(&world.store);
        let answer = ranked(&watched, &worked_request());
        assert_eq!(answer.made.written.len(), filers);
        assert_eq!(*watched.chosen.borrow(), std::slice::from_ref(&expected));
        assert_eq!(watched.filers.get(), filers);
        assert_eq!(watched.queries.get(), 0, "a query was asked");
        assert_eq!(watched.held.get(), 0, "the filers were listed apart");
        assert_eq!(watched.read.get(), 0, "a kept hand-over was read");
    }
}
