//! The note `stated_otherwise` as a caller reaches it: a history in, and
//! beside each figure a note for each value it was derived from whose filing
//! also states another number, as
//! `docs/adr/what-a-reader-is-told-where-a-filers-own-tags-disagree.md` has
//! it under "What a reader sees, over invented facts".
//!
//! Every company, filing, element and figure here is invented.

mod support;

use vfi_analyze::{Settings, analyze};
use vfi_contracts::analyze_store::{
    HandOver, Note, Noted, Notes, Outcome, Reason, Reasons, StatedOtherwise,
};
use vfi_contracts::canonical_concepts::{
    Concept, History, KeptBeside, Period, Resolution, Row, Rule, SetBy, Silence, SourceTag,
};

const CIK: &str = "9999999901";
const FILING: &str = "9999999901-26-000001";

const RETURN_ON_ASSETS: &str = "return_on_assets";
const ASSET_TURNOVER: &str = "asset_turnover";
const NET_MARGIN: &str = "net_margin";
const F_DELTA_ROA: &str = "piotroski_f_delta_roa";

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
    duration("2025-01-01", "2025-12-31")
}

fn year_before() -> Period {
    duration("2024-01-01", "2024-12-31")
}

fn tag(element: &str) -> SourceTag {
    SourceTag {
        taxonomy: "us-gaap".into(),
        tag: element.into(),
        currency: Some("USD".into()),
    }
}

fn rule(id: &str) -> Rule {
    Rule {
        registry: "1".into(),
        id: id.into(),
    }
}

/// `amount`, read from one fact, with each of `kept` kept beside it as the
/// stand-in the same filing states at the same period.
fn beside(amount: &str, kept: &[&str]) -> Resolution {
    Resolution::Value {
        amount: amount.into(),
        set_by: SetBy::Read {
            source_tags: vec![tag("ExactForTheCase")],
            filing: FILING.into(),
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

/// `amount`, read with nothing kept beside it.
fn alone(amount: &str) -> Resolution {
    support::read(amount)
}

/// A row at `period` with each of `given` as stated, and every other concept
/// a value read with nothing beside it.
fn row(period: Period, given: &[(Concept, Resolution)]) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| {
            given
                .iter()
                .find(|(concept, _)| *concept == Concept::ALL[at])
                .map_or_else(|| alone("7"), |(_, resolution)| resolution.clone())
        }),
    )
}

fn total_assets(at: &str, amount: &str) -> Row {
    row(instant(at), &[(Concept::TotalAssets, alone(amount))])
}

/// One annual report: `net_income` over the year beside revenue of 500,000,
/// and total assets of 900,000 and 1,100,000 at the instants the year opens
/// and closes at, 1,000,000 on average. The year's row is the first.
fn company(net_income: Resolution) -> Vec<Row> {
    vec![
        row(
            year(),
            &[
                (Concept::NetIncome, net_income),
                (Concept::Revenue, alone("500000")),
            ],
        ),
        total_assets("2024-12-31", "900000"),
        total_assets("2025-12-31", "1100000"),
    ]
}

/// The company and the year before it: `before` over 2024, and total assets
/// of 900,000 at the instant 2024 opens at. The year before's row is the
/// last.
fn two_years(net_income: Resolution, before: Resolution) -> Vec<Row> {
    let mut rows = company(net_income);
    rows.push(total_assets("2023-12-31", "900000"));
    rows.push(row(year_before(), &[(Concept::NetIncome, before)]));
    rows
}

fn handed(rows: Vec<Row>) -> HandOver {
    analyze(History::of(CIK.into(), rows), None, &Settings::preset())
        .expect("no crossing is handed")
}

/// `name`'s outcome at `period`.
fn outcome_at(hand_over: &HandOver, period: &Period, name: &str) -> Outcome {
    hand_over
        .results()
        .iter()
        .find(|results| results.period() == period)
        .expect("each period the history holds has its results")
        .metrics()
        .iter()
        .find(|metric| &*metric.name == name)
        .unwrap_or_else(|| panic!("{name} is not stated at {period:?}"))
        .outcome
        .clone()
}

/// `name`'s outcome over the year, from a history of `rows`.
fn outcome(rows: Vec<Row>, name: &str) -> Outcome {
    outcome_at(&handed(rows), &year(), name)
}

fn other_sign(row: &Row, concept: Concept) -> Note {
    Note::other_sign(row, concept).expect("the value was read with a figure beside it")
}

fn other_size(row: &Row, concept: Concept) -> Note {
    Note::other_size(row, concept).expect("the value was read with a figure beside it")
}

/// Holds where `outcome` is `figure` carrying exactly `notes`, in any order.
#[track_caller]
fn assert_figure(outcome: &Outcome, figure: &str, notes: &[Note], case: &str) {
    let Outcome::Value {
        figure: written,
        notes: carried,
    } = outcome
    else {
        panic!("{case}: no figure, {outcome:?}");
    };
    assert_eq!(&**written, figure, "{case}");
    let carried: Vec<&Note> = carried.each().collect();
    assert_eq!(carried.len(), notes.len(), "{case}: {carried:?}");
    for note in notes {
        assert!(
            carried.contains(&note),
            "{case}: {note:?} is not among {carried:?}"
        );
    }
}

#[test]
fn each_of_the_three_companies_carries_its_shape_beside_the_figure_worked_by_hand() {
    type Shape = fn(&Row, Concept) -> Note;
    let companies: [(&str, &str, &str, &str, Shape); 3] = [
        ("Example Ash", "60000", "-45000", "0.06", other_sign),
        ("Example Bay", "900000", "90000", "0.9", other_size),
        ("Example Cob", "-700000", "-720000", "-0.7", other_size),
    ];
    for (name, continuing, net_income_loss, return_on_assets, shape) in companies {
        let rows = company(beside(continuing, &[net_income_loss]));
        let note = shape(&rows[0], Concept::NetIncome);
        assert_figure(
            &outcome(rows, RETURN_ON_ASSETS),
            return_on_assets,
            &[note],
            name,
        );
    }
}

#[test]
fn a_note_names_the_concept_and_the_period_of_the_row_the_value_was_read_at() {
    let rows = company(beside("60000", &["-45000"]));
    let Outcome::Value { notes, .. } = outcome(rows, RETURN_ON_ASSETS) else {
        panic!("return on assets has a figure");
    };
    let named: Vec<&Noted> = notes.each().map(Note::names).collect();
    assert_eq!(
        named,
        [&Noted::StatedOtherwise {
            stated_otherwise: StatedOtherwise::OtherSign {
                concept: Concept::NetIncome,
                period: year(),
            },
        }]
    );
}

#[test]
fn equal_figures_and_one_number_spelled_two_ways_carry_no_note() {
    for (amount, kept, return_on_assets) in [
        ("60000", "60000", "0.06"),
        ("60000", "60000.00", "0.06"),
        ("60000.0", "60000", "0.06"),
        ("-700000", "-700000.000", "-0.7"),
        ("0", "0.0000", "0"),
        ("0", "-0", "0"),
        ("-0.0", "0", "0"),
    ] {
        assert_eq!(
            outcome(company(beside(amount, &[kept])), RETURN_ON_ASSETS),
            Outcome::Value {
                figure: return_on_assets.into(),
                notes: Notes::none(),
            },
            "{amount} beside {kept}"
        );
    }
}

#[test]
fn zero_beside_an_amount_that_is_not_zero_is_other_size() {
    for (amount, kept, return_on_assets) in [
        ("0", "45000", "0"),
        ("0", "-45000", "0"),
        ("0.0", "0.01", "0"),
        ("60000", "0", "0.06"),
        ("-700000", "0.0000", "-0.7"),
    ] {
        let rows = company(beside(amount, &[kept]));
        let note = other_size(&rows[0], Concept::NetIncome);
        assert_figure(
            &outcome(rows, RETURN_ON_ASSETS),
            return_on_assets,
            &[note],
            &format!("{amount} beside {kept}"),
        );
    }
}

#[test]
fn any_difference_is_a_difference_and_only_opposite_signs_are_other_sign() {
    let cases: [(&str, &str, bool); 6] = [
        ("60000", "60000.01", false),
        ("60000", "59999.99", false),
        ("60000", "600000", false),
        ("-60000", "-60000.01", false),
        ("60000", "-60000", true),
        ("-0.01", "0.01", true),
    ];
    for (amount, kept, opposite) in cases {
        let rows = company(beside(amount, &[kept]));
        let note = if opposite {
            other_sign(&rows[0], Concept::NetIncome)
        } else {
            other_size(&rows[0], Concept::NetIncome)
        };
        let Outcome::Value { notes, .. } = outcome(rows, RETURN_ON_ASSETS) else {
            panic!("{amount} beside {kept}: return on assets has a figure");
        };
        assert_eq!(
            notes.each().collect::<Vec<_>>(),
            [&note],
            "{amount} beside {kept}"
        );
    }
}

#[test]
fn several_figures_beside_one_value_note_each_shape_once() {
    let noted = |kept: &[&str]| {
        let rows = company(beside("60000", kept));
        let year = rows[0].clone();
        (outcome(rows, RETURN_ON_ASSETS), year)
    };

    let (two_of_one_sign, at) = noted(&["-45000", "-50000"]);
    assert_figure(
        &two_of_one_sign,
        "0.06",
        &[other_sign(&at, Concept::NetIncome)],
        "two below zero",
    );

    let (three_of_one_size, at) = noted(&["90000", "80000", "60000"]);
    assert_figure(
        &three_of_one_size,
        "0.06",
        &[other_size(&at, Concept::NetIncome)],
        "two other sizes and one equal",
    );

    let (one_of_each, at) = noted(&["-45000", "90000", "-1", "60000.0", "70000"]);
    assert_figure(
        &one_of_each,
        "0.06",
        &[
            other_sign(&at, Concept::NetIncome),
            other_size(&at, Concept::NetIncome),
        ],
        "both shapes, each more than once",
    );

    let (all_equal, _) = noted(&["60000", "60000.0"]);
    assert_figure(&all_equal, "0.06", &[], "two spellings of the amount");
}

#[test]
fn a_figure_kept_beside_a_value_the_metric_did_not_read_gives_it_no_note() {
    let mut rows = company(alone("60000"));
    rows[0] = row(
        year(),
        &[
            (Concept::NetIncome, alone("60000")),
            (Concept::Revenue, beside("500000", &["-1"])),
        ],
    );
    rows.push(row(
        duration("2025-10-01", "2025-12-31"),
        &[(Concept::NetIncome, beside("20000", &["-15000"]))],
    ));
    rows.push(row(
        year_before(),
        &[(Concept::NetIncome, beside("45000", &["-40000"]))],
    ));
    let at = rows[0].clone();
    let hand_over = handed(rows);

    assert_figure(
        &outcome_at(&hand_over, &year(), RETURN_ON_ASSETS),
        "0.06",
        &[],
        "return on assets reads neither revenue nor another period's net income",
    );
    assert_figure(
        &outcome_at(&hand_over, &year(), ASSET_TURNOVER),
        "0.5",
        &[other_sign(&at, Concept::Revenue)],
        "asset turnover reads the revenue",
    );
}

#[test]
fn a_value_asserted_supplied_by_silence_or_read_with_nothing_beside_it_carries_no_note() {
    let asserted = Resolution::Value {
        amount: "0".into(),
        set_by: SetBy::Asserted {
            rule: rule("asserted"),
            filing: FILING.into(),
        },
    };
    let silence = Resolution::Value {
        amount: "0".into(),
        set_by: SetBy::Silence {
            reading: Silence::Zero,
            registry: "1".into(),
        },
    };
    for (way, net_income, return_on_assets) in [
        ("asserted", asserted, "0"),
        ("supplied by silence", silence, "0"),
        ("read with nothing beside it", alone("60000"), "0.06"),
        (
            "read with an empty list beside it",
            beside("60000", &[]),
            "0.06",
        ),
    ] {
        assert_eq!(
            outcome(company(net_income), RETURN_ON_ASSETS),
            Outcome::Value {
                figure: return_on_assets.into(),
                notes: Notes::none(),
            },
            "{way}"
        );
    }
}

#[test]
fn a_metric_absent_at_a_row_whose_value_would_be_noted_carries_no_note() {
    let mut rows = company(beside("60000", &["-45000"]));
    rows.remove(1);
    assert_eq!(
        outcome(rows, RETURN_ON_ASSETS),
        Outcome::Absent {
            reasons: Reasons::of(
                Reason::no_period(year(), "opening_instant".into()),
                Vec::new()
            ),
        }
    );

    let zero_assets = vec![
        row(
            year(),
            &[(Concept::NetIncome, beside("60000", &["-45000"]))],
        ),
        total_assets("2024-12-31", "0"),
        total_assets("2025-12-31", "0"),
    ];
    assert_eq!(
        outcome(zero_assets, RETURN_ON_ASSETS),
        Outcome::Absent {
            reasons: Reasons::of(
                Reason::declined("zero_average_total_assets".into()),
                Vec::new()
            ),
        }
    );
}

#[test]
fn a_metric_reading_the_concept_at_two_periods_is_noted_for_each_period_whose_figures_differ() {
    let noted = |net_income: Resolution, before: Resolution| {
        let rows = two_years(net_income, before);
        let (this, last) = (rows[0].clone(), rows[4].clone());
        (outcome(rows, F_DELTA_ROA), this, last)
    };

    let (both, this, last) = noted(beside("60000", &["-45000"]), beside("45000", &["40000"]));
    assert_figure(
        &both,
        "1",
        &[
            other_sign(&this, Concept::NetIncome),
            other_size(&last, Concept::NetIncome),
        ],
        "both years differ",
    );

    let (year_alone, this, _) = noted(beside("60000", &["-45000"]), beside("45000", &["45000.0"]));
    assert_figure(
        &year_alone,
        "1",
        &[other_sign(&this, Concept::NetIncome)],
        "the year before's figures are equal",
    );

    let (before_alone, _, last) = noted(alone("60000"), beside("45000", &["40000"]));
    assert_figure(
        &before_alone,
        "1",
        &[other_size(&last, Concept::NetIncome)],
        "only the year before's figures differ",
    );

    let (neither, _, _) = noted(beside("60000", &["60000"]), alone("45000"));
    assert_figure(&neither, "1", &[], "neither year's figures differ");
}

#[test]
fn a_metric_stated_at_the_year_before_carries_that_years_note_alone() {
    let rows = two_years(beside("60000", &["-45000"]), beside("45000", &["40000"]));
    let last = rows[4].clone();
    assert_figure(
        &outcome_at(&handed(rows), &year_before(), RETURN_ON_ASSETS),
        "0.05",
        &[other_size(&last, Concept::NetIncome)],
        "return on assets over the year before",
    );
}

#[test]
fn a_metric_that_reads_no_marked_concept_at_the_same_row_carries_no_note() {
    assert_eq!(
        outcome(company(beside("60000", &["-45000"])), ASSET_TURNOVER),
        Outcome::Value {
            figure: "0.5".into(),
            notes: Notes::none(),
        }
    );
}

#[test]
fn a_metric_that_reads_a_term_another_reads_carries_that_terms_note_as_the_other_does() {
    let rows = company(beside("60000", &["-45000"]));
    let note = other_sign(&rows[0], Concept::NetIncome);
    let hand_over = handed(rows);
    for (name, figure) in [(RETURN_ON_ASSETS, "0.06"), (NET_MARGIN, "0.12")] {
        assert_figure(
            &outcome_at(&hand_over, &year(), name),
            figure,
            std::slice::from_ref(&note),
            name,
        );
    }
}

#[test]
fn a_figure_kept_beside_that_states_no_number_gives_no_note_and_moves_no_figure() {
    for kept in ["6e4", "60,000", "", "-", "sixty thousand"] {
        assert_eq!(
            outcome(company(beside("60000", &[kept])), RETURN_ON_ASSETS),
            Outcome::Value {
                figure: "0.06".into(),
                notes: Notes::none(),
            },
            "{kept:?}"
        );
    }
}

/// `rows` with nothing kept beside any value.
fn with_nothing_kept(rows: &[Row]) -> Vec<Row> {
    rows.iter()
        .map(|row| {
            Row::at(
                row.period().clone(),
                std::array::from_fn(|at| match row.of(Concept::ALL[at]).clone() {
                    Resolution::Value {
                        amount,
                        set_by:
                            SetBy::Read {
                                source_tags,
                                filing,
                                rule,
                                ..
                            },
                    } => Resolution::Value {
                        amount,
                        set_by: SetBy::Read {
                            source_tags,
                            filing,
                            rule,
                            kept_beside: Vec::new(),
                        },
                    },
                    other => other,
                }),
            )
        })
        .collect()
}

/// Each period's outcomes, by metric.
type Outcomes = Vec<(Period, Vec<(Box<str>, Outcome)>)>;

/// Every outcome of `hand_over`, period by period, with no note on any
/// figure; and how many figures carried one.
fn unnoted(hand_over: &HandOver) -> (Outcomes, usize) {
    let mut carrying = 0;
    let outcomes = hand_over
        .results()
        .iter()
        .map(|results| {
            let metrics = results
                .metrics()
                .iter()
                .map(|metric| {
                    let outcome = match &metric.outcome {
                        Outcome::Value { figure, notes } => {
                            if !notes.is_empty() {
                                carrying += 1;
                            }
                            Outcome::Value {
                                figure: figure.clone(),
                                notes: Notes::none(),
                            }
                        }
                        absent @ Outcome::Absent { .. } => absent.clone(),
                    };
                    (metric.name.clone(), outcome)
                })
                .collect();
            (results.period().clone(), metrics)
        })
        .collect();
    (outcomes, carrying)
}

#[test]
fn no_figure_absence_or_reason_moves_for_a_figure_kept_beside_a_value() {
    let histories = [
        company(beside("60000", &["-45000"])),
        company(beside("900000", &["90000"])),
        company(beside("-700000", &["-720000"])),
        company(beside("0", &["45000", "-45000"])),
        company(beside("60000", &["not a number"])),
        two_years(beside("60000", &["-45000"]), beside("45000", &["40000"])),
        two_years(beside("-60000", &["45000"]), beside("45000", &["-40000"])),
    ];
    for rows in histories {
        let plain = with_nothing_kept(&rows);
        assert_ne!(plain, rows, "the case keeps no figure beside a value");

        let (kept, _) = unnoted(&handed(rows));
        let (unkept, carrying) = unnoted(&handed(plain));
        assert_eq!(carrying, 0, "a note with no figure kept beside any value");
        assert_eq!(kept, unkept);
    }
}

#[test]
fn a_history_with_a_differing_figure_kept_carries_a_note_on_more_than_one_metric() {
    let (_, carrying) = unnoted(&handed(company(beside("60000", &["-45000"]))));
    assert!(carrying > 1, "{carrying} figures carry a note");
}
