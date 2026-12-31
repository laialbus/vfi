//! The count of years the dividend per share rose as a caller reaches it: a
//! history in, and at a year the number of the twelve years ending there whose
//! dividend declared per share is above the year before's while the year
//! before's is above zero, or the reasons it has none. Each case is one the
//! proof of `docs/adr/dividend-quality-heuristics.md` lists for the worked
//! dividend history, with the figure or the reasons it gives there.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Metric, Run, Words};
use vfi_analyze::{Settings, analyze, catalogue};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row, SetBy, Silence,
};

const CIK: &str = "0000320193";

const NAME: &str = "dividend_per_share_increase_years";

/// The record's worked dividend history, 2012 to 2024: flat, rise, rise,
/// flat, cut, rise, a suspension, a restart, rise, flat, rise, rise.
const WORKED: [(u32, &str); 13] = [
    (2012, "1"),
    (2013, "1"),
    (2014, "1.1"),
    (2015, "1.2"),
    (2016, "1.2"),
    (2017, "1.15"),
    (2018, "1.25"),
    (2019, "0"),
    (2020, "0.5"),
    (2021, "0.6"),
    (2022, "0.6"),
    (2023, "0.65"),
    (2024, "0.7"),
];

fn duration(start: &str, end: &str) -> Period {
    Period::Duration {
        start: start.into(),
        end: end.into(),
    }
}

/// The calendar year `year`, built by its dates.
fn calendar(year: u32) -> Period {
    duration(&format!("{year}-01-01"), &format!("{year}-12-31"))
}

fn value(amount: &str) -> Resolution {
    support::read(amount)
}

/// The figure `dividends_declared_per_share`'s conditional silence reading
/// sets where the period is silent on both members of its pair.
fn silent_zero() -> Resolution {
    Resolution::Value {
        amount: "0".into(),
        set_by: SetBy::Silence {
            reading: Silence::Conditional,
            registry: "1".into(),
        },
    }
}

fn unknown() -> Resolution {
    Resolution::Unknown {
        attempted: Attempts::in_filings(
            Attempted::in_filing("0000320193-25-000079".into(), Attempt::that_ran(Vec::new())),
            Vec::new(),
        ),
    }
}

/// A row at `period` with `dividends_declared_per_share` as `dividend`, and
/// every other concept a value the count does not read.
fn row(period: Period, dividend: Resolution) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| {
            if Concept::ALL[at] == Concept::DividendsDeclaredPerShare {
                dividend.clone()
            } else {
                value("7")
            }
        }),
    )
}

fn history(years: &[(u32, &str)]) -> Vec<Row> {
    years
        .iter()
        .map(|&(year, amount)| row(calendar(year), value(amount)))
        .collect()
}

fn worked() -> Vec<Row> {
    history(&WORKED)
}

/// The worked history with `year`'s row replaced by `replaced`.
fn with(rows: Vec<Row>, year: u32, replaced: Row) -> Vec<Row> {
    rows.into_iter()
        .map(|stated| {
            if *stated.period() == calendar(year) {
                replaced.clone()
            } else {
                stated
            }
        })
        .collect()
}

/// The worked history with `year`'s dividend as `dividend`.
fn worked_with(year: u32, dividend: Resolution) -> Vec<Row> {
    with(worked(), year, row(calendar(year), dividend))
}

/// The worked history with each of `years` set to the amount beside it.
fn worked_with_amounts(years: &[(u32, &str)]) -> Vec<Row> {
    years.iter().fold(worked(), |rows, &(year, amount)| {
        with(rows, year, row(calendar(year), value(amount)))
    })
}

/// The worked history as a filer of `kind` states it: every concept v2 does
/// not apply to that kind `NotApplicable`.
fn worked_of(kind: Kind) -> Vec<Row> {
    worked()
        .into_iter()
        .map(|stated| {
            support::row_at(
                stated.period().clone(),
                std::array::from_fn(|at| {
                    let concept = Concept::ALL[at];
                    match concept.definition().applies_to.excluding(kind) {
                        Some(excluded) => Resolution::NotApplicable { excluded },
                        None => stated.of(concept).clone(),
                    }
                }),
            )
        })
        .collect()
}

fn handed(rows: Vec<Row>) -> HandOver {
    analyze(History::of(CIK.into(), rows), None, &Settings::preset())
        .expect("no crossing is handed")
}

/// The count's outcome at `period`, or none where the results there hold no
/// count.
fn outcome_at(hand_over: &HandOver, period: &Period) -> Option<Outcome> {
    hand_over
        .results()
        .iter()
        .find(|results| results.period() == period)
        .expect("each period the history holds has its results")
        .metrics()
        .iter()
        .find(|metric| &*metric.name == NAME)
        .map(|metric| metric.outcome.clone())
}

/// The count's outcome at `period` among `rows`.
fn count_at(rows: Vec<Row>, period: &Period) -> Outcome {
    outcome_at(&handed(rows), period).expect("the count is stated at a duration")
}

/// The count's outcome at 2024 among `rows`.
fn count(rows: Vec<Row>) -> Outcome {
    count_at(rows, &calendar(2024))
}

fn figure(characters: &str) -> Outcome {
    Outcome::Value {
        figure: characters.into(),
        notes: Notes::none(),
    }
}

fn absent(first: Reason, rest: Vec<Reason>) -> Outcome {
    Outcome::Absent {
        reasons: Reasons::of(first, rest),
    }
}

fn declined(condition: &str) -> Outcome {
    absent(Reason::declined(condition.into()), Vec::new())
}

/// The `no_period` a read at a year the series from 2024 did not find gives.
fn no_preceding_year() -> Reason {
    Reason::no_period(calendar(2024), "preceding_year".into())
}

#[test]
fn the_worked_history_rose_in_six_years_and_the_restart_is_not_a_seventh() {
    assert_eq!(count(worked()), figure("6"));
}

#[test]
fn the_thirteenth_year_is_read_as_the_year_before_the_earliest_compared() {
    assert_eq!(count(worked_with_amounts(&[(2012, "0.9")])), figure("7"));
}

#[test]
fn a_history_of_twelve_years_is_one_no_period_and_never_a_count_over_eleven() {
    let twelve: Vec<Row> = worked()
        .into_iter()
        .filter(|row| *row.period() != calendar(2012))
        .collect();
    assert_eq!(count(twelve), absent(no_preceding_year(), Vec::new()));
}

#[test]
fn a_gap_is_no_period_for_the_missing_year_and_each_beyond_it() {
    let without_2018: Vec<Row> = worked()
        .into_iter()
        .filter(|row| *row.period() != calendar(2018))
        .collect();
    assert_eq!(
        count(without_2018),
        absent(no_preceding_year(), vec![no_preceding_year(); 6])
    );
}

#[test]
fn an_unknown_year_is_input_unknown_alone() {
    let unknown_2016 = support::row_at(
        calendar(2016),
        std::array::from_fn(|at| match Concept::ALL[at] {
            Concept::DividendsDeclaredPerShare => unknown(),
            Concept::DividendsPaid => value("300"),
            _ => value("7"),
        }),
    );
    let reason = Reason::input_unknown(&unknown_2016, Concept::DividendsDeclaredPerShare)
        .expect("the dividend is Unknown in 2016");
    assert_eq!(
        reason.names(),
        &Names::InputUnknown {
            concept: Concept::DividendsDeclaredPerShare,
            period: calendar(2016),
        }
    );
    assert_eq!(
        count(with(worked(), 2016, unknown_2016)),
        absent(reason, Vec::new())
    );
}

#[test]
fn a_negative_year_declines_and_an_unknown_year_beside_it_is_the_one_reason() {
    assert_eq!(
        count(worked_with_amounts(&[(2016, "-1")])),
        declined("negative_dividends_declared_per_share")
    );
    let rows = with(
        worked_with_amounts(&[(2016, "-1")]),
        2017,
        row(calendar(2017), unknown()),
    );
    let reason = Reason::input_unknown(&rows[5], Concept::DividendsDeclaredPerShare)
        .expect("the dividend is Unknown in 2017");
    assert_eq!(count(rows), absent(reason, Vec::new()));
}

#[test]
fn a_zero_at_the_year_computed_at_counts_nothing_and_is_a_figure() {
    assert_eq!(count(worked_with_amounts(&[(2024, "0")])), figure("5"));
}

#[test]
fn a_zero_set_by_silence_at_a_paying_year_removes_its_rise_and_the_one_after_it() {
    assert_eq!(count(worked_with(2014, silent_zero())), figure("4"));
}

#[test]
fn a_flat_run_counts_nothing() {
    let flat: Vec<(u32, &str)> = (2012..=2024).map(|year| (year, "1")).collect();
    assert_eq!(count(history(&flat)), figure("0"));
}

/// The open exposure the record names and does not close: a forward split
/// inside the window leaves the older years on the old basis, and the
/// comparison across the boundary reads a fall. 2018's true rise is lost. This
/// pins what the count gives, not a right answer.
#[test]
fn a_two_for_one_split_inside_the_window_is_the_open_exposure_and_loses_a_rise() {
    let old_basis = [
        (2012, "2"),
        (2013, "2"),
        (2014, "2.2"),
        (2015, "2.4"),
        (2016, "2.4"),
        (2017, "2.3"),
    ];
    assert_eq!(count(worked_with_amounts(&old_basis)), figure("5"));
}

/// The open exposure the record names and does not close, in the direction
/// that flatters: a reverse split inside the window makes the old-basis year
/// read lower, and 2018, a true cut from 1.15 to 1.1, counts as a rise. The
/// filer raised in five of the years. This pins what the count gives, not a
/// right answer.
#[test]
fn a_one_for_ten_reverse_split_inside_the_window_is_the_open_exposure_and_adds_a_rise() {
    let old_basis = [
        (2012, "0.1"),
        (2013, "0.1"),
        (2014, "0.11"),
        (2015, "0.12"),
        (2016, "0.12"),
        (2017, "0.115"),
        (2018, "1.1"),
    ];
    assert_eq!(count(worked_with_amounts(&old_basis)), figure("6"));
}

#[test]
fn a_dividend_outside_the_grammar_is_input_not_a_decimal() {
    assert_eq!(
        count(worked_with_amounts(&[(2019, "1e2")])),
        declined("input_not_a_decimal")
    );
}

#[test]
fn a_quarter_is_not_a_year_and_nothing_at_it_is_read() {
    let quarter = duration("2024-10-01", "2024-12-31");
    for dividend in [silent_zero(), unknown()] {
        let rows: Vec<Row> = worked()
            .into_iter()
            .chain([row(quarter.clone(), dividend)])
            .collect();
        assert_eq!(count_at(rows, &quarter), declined("not_a_year"));
    }
}

#[test]
fn a_filer_of_each_kind_has_the_worked_count() {
    assert_eq!(Kind::ALL.len(), 5);
    for kind in Kind::ALL.iter().copied() {
        assert_eq!(count(worked_of(kind)), figure("6"), "{kind:?}");
    }
}

#[test]
fn with_no_crossing_the_count_is_a_figure_and_never_no_price() {
    assert_eq!(count(worked()), figure("6"));
}

#[test]
fn a_year_whose_start_is_outside_the_grammar_gives_start_not_a_date_alone() {
    let period = duration("2024-1-01", "2024-12-31");
    assert_eq!(
        count_at(vec![row(period.clone(), value("0.7"))], &period),
        declined("start_not_a_date")
    );
}

#[test]
fn the_count_is_stated_at_every_duration_and_at_no_instant() {
    let instant = Period::Instant {
        at: "2024-12-31".into(),
    };
    let rows: Vec<Row> = worked()
        .into_iter()
        .chain([row(instant.clone(), value("0.7"))])
        .collect();
    let hand_over = handed(rows);
    assert_eq!(outcome_at(&hand_over, &instant), None);
    for (year, _) in WORKED {
        assert!(outcome_at(&hand_over, &calendar(year)).is_some(), "{year}");
    }
}

#[test]
fn every_year_before_the_thirteenth_is_absent_and_never_a_shorter_count() {
    let hand_over = handed(worked());
    for (year, _) in &WORKED[..12] {
        assert!(
            matches!(
                outcome_at(&hand_over, &calendar(*year)),
                Some(Outcome::Absent { .. })
            ),
            "{year}"
        );
    }
}

/// The thirteen years with one total every year.
fn flat() -> Vec<(u32, &'static str)> {
    (2012..=2024).map(|year| (year, "1")).collect()
}

/// A flat history with each of `years` set to the amount beside it.
fn flat_but(years: &[(u32, &'static str)]) -> Vec<Row> {
    let amounts: Vec<(u32, &str)> = flat()
        .into_iter()
        .map(|(year, flat)| {
            let stated = years.iter().find(|(but, _)| *but == year);
            (year, stated.map_or(flat, |(_, amount)| *amount))
        })
        .collect();
    history(&amounts)
}

/// One raise, made in the middle of 2021: that year's total holds half a year
/// at the new rate and 2022's a whole one, so both are above the year before.
#[test]
fn a_raise_in_the_middle_of_a_year_lifts_two_totals_and_counts_in_both() {
    assert_eq!(
        count(flat_but(&[
            (2021, "1.05"),
            (2022, "1.1"),
            (2023, "1.1"),
            (2024, "1.1")
        ])),
        figure("2")
    );
}

/// The count reads one total a year, so a year counts once at most, whatever
/// raises made its total.
#[test]
fn a_year_above_the_year_before_counts_once_however_its_total_was_made() {
    assert_eq!(
        count(flat_but(&[(2022, "1.3"), (2023, "1.3"), (2024, "1.3")])),
        figure("1")
    );
}

/// The total of 2020 holds a special dividend beside the regular one, and
/// 2021 is back at the regular one.
#[test]
fn a_special_dividend_counts_in_its_year_and_the_year_after_counts_nothing() {
    assert_eq!(count(flat_but(&[])), figure("0"));
    assert_eq!(count(flat_but(&[(2020, "1.5")])), figure("1"));
}

#[test]
fn a_small_raise_counts_the_same_as_a_large_one() {
    for raised_to in ["0.66", "0.7", "65"] {
        assert_eq!(
            count(worked_with_amounts(&[(2024, raised_to)])),
            figure("6"),
            "{raised_to}"
        );
    }
}

/// Earnings, cash flow and every other amount the worked history states,
/// set to another figure in every year.
#[test]
fn nothing_but_the_dividend_declared_moves_the_count() {
    for beside in ["7", "0", "-40", "1000000"] {
        let rows: Vec<Row> = WORKED
            .iter()
            .map(|&(year, amount)| {
                support::row_at(
                    calendar(year),
                    std::array::from_fn(|at| {
                        if Concept::ALL[at] == Concept::DividendsDeclaredPerShare {
                            value(amount)
                        } else {
                            value(beside)
                        }
                    }),
                )
            })
            .collect();
        assert_eq!(count(rows), figure("6"), "{beside}");
    }
}

/// Nothing declared through 2016, and the same dividend every year from 2017.
#[test]
fn a_dividend_that_starts_is_not_counted_as_a_raise() {
    let started: Vec<(u32, &str)> = (2012..=2024)
        .map(|year| (year, if year < 2017 { "0" } else { "1" }))
        .collect();
    assert_eq!(count(history(&started)), figure("0"));
}

/// The count's entry in the catalogue.
fn catalogued() -> Metric {
    catalogue()
        .metrics
        .into_iter()
        .find(|metric| metric.name == NAME)
        .expect("the catalogue holds the count")
}

/// What a reader is shown of words that are written, a source's own words
/// between marks; or none where they are not yet written.
fn shown(words: &Words) -> Option<String> {
    match words {
        Words::NotYetWritten => None,
        Words::Written(runs) => Some(
            runs.iter()
                .map(|run| match run {
                    Run::Said(said) | Run::Term { words: said, .. } => said.to_string(),
                    Run::Quoted { words, cited, .. } => format!("\"{words}\" ({cited})"),
                    Run::Place(place) => format!("{place:?}"),
                })
                .collect(),
        ),
    }
}

/// Each number the tool's own words in `words` hold, a source's own words
/// left out.
fn numbers_said(words: &Words) -> Vec<String> {
    let Words::Written(runs) = words else {
        return Vec::new();
    };
    runs.iter()
        .filter_map(|run| match run {
            Run::Said(said) | Run::Term { words: said, .. } => Some(said),
            Run::Quoted { .. } | Run::Place(_) => None,
        })
        .flat_map(|said| {
            said.split(|character: char| !character.is_ascii_digit())
                .filter(|digits| !digits.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn every_part_of_the_count_is_written() {
    let metric = catalogued();
    for part in [
        &metric.plain_name,
        &metric.measures,
        &metric.high,
        &metric.low,
        &metric.misleads,
        &metric.source,
    ] {
        assert!(shown(part).is_some());
    }
}

/// A dividend above the year before's in every year gives the most the count
/// can be, and a flat one the least. The name and the range a reader is shown
/// hold that most, and no part's own words hold any other number but one.
#[test]
fn the_count_runs_from_nothing_to_the_years_its_words_fill_in() {
    let rising = [
        (2012, "1"),
        (2013, "2"),
        (2014, "3"),
        (2015, "4"),
        (2016, "5"),
        (2017, "6"),
        (2018, "7"),
        (2019, "8"),
        (2020, "9"),
        (2021, "10"),
        (2022, "11"),
        (2023, "12"),
        (2024, "13"),
    ];
    let Outcome::Value { figure: most, .. } = count(history(&rising)) else {
        panic!("a dividend that rises every year is counted");
    };
    assert_eq!(count(history(&flat())), figure("0"));

    let metric = catalogued();
    let name = shown(&metric.plain_name).expect("the name is written");
    assert!(name.contains(&format!(" {most} ")), "{name}");
    let measures = shown(&metric.measures).expect("what it measures is written");
    assert!(
        measures.ends_with(&format!(" from 0 to {most}.")),
        "{measures}"
    );
    for part in [
        &metric.plain_name,
        &metric.measures,
        &metric.high,
        &metric.low,
        &metric.misleads,
        &metric.source,
    ] {
        for number in numbers_said(part) {
            assert!(["0", "1", &*most].contains(&&*number), "{number}");
        }
    }
}

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

/// Each term `words` names, by the words that name it and the entry it leads
/// to, in order. A term beside a passage stands as named by the passage.
fn named(words: &Words) -> Vec<(&str, ExplainedBy)> {
    let Words::Written(runs) = words else {
        panic!("the part is written");
    };
    runs.iter()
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

/// After the terms of its parts stand those its `meaning` alone uses.
#[test]
fn the_count_names_each_term_it_uses() {
    let metric = catalogue()
        .metrics
        .into_iter()
        .find(|metric| metric.name == NAME)
        .expect("the catalogue holds the metric");
    let parts = [
        ("plain_name", &metric.plain_name),
        ("measures", &metric.measures),
        ("high", &metric.high),
        ("low", &metric.low),
        ("misleads", &metric.misleads),
        ("source", &metric.source),
    ];
    let expected: [&[(&str, ExplainedBy)]; 6] = [
        &[("Dividend", Term("dividend")), ("raises", Term("raise"))],
        &[
            ("fiscal years", Term("fiscal_year")),
            ("declared", Term("declared")),
            ("dividend per share", Term("dividend_per_share")),
        ],
        &[
            ("the board", Term("board")),
            ("raised", Term("raise")),
            ("dividend", Term("dividend")),
        ],
        &[
            ("dividend", Term("dividend")),
            ("cut", Term("cut")),
            ("utility", Term("utility")),
        ],
        &[
            ("declared", Term("declared")),
            ("raises", Term("raise")),
            ("special dividend", Term("special_dividend")),
            ("cut", Term("cut")),
            ("forward split", Term("split")),
            ("growth rate", ExplainedBy::Metric("dividend_growth_rate")),
            ("dividend", Term("dividend")),
            ("Payout", Term("payout")),
            ("coverage", Term("coverage")),
        ],
        &[("Blue Chips", Term("blue_chip"))],
    ];
    for ((part, words), expected) in parts.into_iter().zip(expected) {
        assert_eq!(named(words), expected, "{part}");
    }
    assert_eq!(
        metric.terms_named,
        [
            Term("dividend"),
            Term("raise"),
            Term("fiscal_year"),
            Term("declared"),
            Term("dividend_per_share"),
            Term("board"),
            Term("cut"),
            Term("utility"),
            Term("special_dividend"),
            Term("split"),
            ExplainedBy::Metric("dividend_growth_rate"),
            Term("payout"),
            Term("coverage"),
            Term("blue_chip"),
            Term("common"),
            Term("regular"),
            Term("duration")
        ]
    );
}
