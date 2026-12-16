//! The count of years the earnings per share rose as a caller reaches it: a
//! history in, and at a year the number of the twelve years ending there whose
//! diluted earnings per share is above the year before's, whatever either
//! sign, or the reasons it has none. Each case is one the proof of
//! `docs/adr/dividend-quality-heuristics.md` lists for the worked earnings
//! history, with the figure or the reasons it gives there.

use vfi_analyze::{Settings, analyze};
use vfi_contracts::analyze_store::{HandOver, Names, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row, Rule, SetBy,
};

const CIK: &str = "0000320193";

const NAME: &str = "earnings_per_share_increase_years";

/// The record's worked earnings history, 2012 to 2024: rise, flat, a fall to
/// a loss, a loss that narrows, rise, rise, rise, fall, rise, a one-cent rise,
/// flat, rise.
const WORKED: [(u32, &str); 13] = [
    (2012, "2"),
    (2013, "2.1"),
    (2014, "2.1"),
    (2015, "-0.5"),
    (2016, "-0.2"),
    (2017, "1.9"),
    (2018, "2.2"),
    (2019, "2.3"),
    (2020, "2.25"),
    (2021, "2.4"),
    (2022, "2.41"),
    (2023, "2.41"),
    (2024, "2.6"),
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
    Resolution::Value {
        amount: amount.into(),
        set_by: SetBy::Asserted {
            rule: Rule {
                registry: "1".into(),
                id: "asserted".into(),
            },
            filing: "0000320193-25-000079".into(),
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

/// A row at `period` with `earnings_per_share_diluted` as `earnings`, and
/// every other concept a value the count does not read.
fn row(period: Period, earnings: Resolution) -> Row {
    Row::at(
        period,
        std::array::from_fn(|at| {
            if Concept::ALL[at] == Concept::EarningsPerShareDiluted {
                earnings.clone()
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
            Row::at(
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
fn the_worked_history_rose_in_eight_years_and_the_narrowing_loss_of_2016_is_one() {
    assert_eq!(count(worked()), figure("8"));
    assert_eq!(count(worked_with_amounts(&[(2016, "-0.6")])), figure("7"));
}

#[test]
fn a_rise_of_one_cent_in_2022_counts() {
    assert_eq!(
        count(worked_with_amounts(&[(2022, "2.4"), (2023, "2.4")])),
        figure("7")
    );
}

#[test]
fn the_thirteenth_year_is_read_as_the_year_before_the_earliest_compared() {
    assert_eq!(count(worked_with_amounts(&[(2012, "2.2")])), figure("7"));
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
    let unknown_2016 = row(calendar(2016), unknown());
    let reason = Reason::input_unknown(&unknown_2016, Concept::EarningsPerShareDiluted)
        .expect("the earnings are Unknown in 2016");
    assert_eq!(
        reason.names(),
        &Names::InputUnknown {
            concept: Concept::EarningsPerShareDiluted,
            period: calendar(2016),
        }
    );
    assert_eq!(
        count(with(worked(), 2016, unknown_2016)),
        absent(reason, Vec::new())
    );
}

#[test]
fn a_zero_at_the_year_computed_at_is_a_number_to_compare_and_a_figure() {
    assert_eq!(count(worked_with_amounts(&[(2024, "0")])), figure("7"));
}

#[test]
fn a_flat_run_counts_nothing_whatever_its_sign() {
    for amount in ["1", "0", "-1"] {
        let flat: Vec<(u32, &str)> = (2012..=2024).map(|year| (year, amount)).collect();
        assert_eq!(count(history(&flat)), figure("0"), "{amount}");
    }
}

#[test]
fn earnings_outside_the_grammar_are_input_not_a_decimal() {
    assert_eq!(
        count(worked_with_amounts(&[(2019, "1e2")])),
        declined("input_not_a_decimal")
    );
}

#[test]
fn a_quarter_is_not_a_year_and_nothing_at_it_is_read() {
    let quarter = duration("2024-10-01", "2024-12-31");
    for earnings in [value("0.6"), unknown()] {
        let rows: Vec<Row> = worked()
            .into_iter()
            .chain([row(quarter.clone(), earnings)])
            .collect();
        assert_eq!(count_at(rows, &quarter), declined("not_a_year"));
    }
}

#[test]
fn a_filer_of_each_kind_has_the_worked_count() {
    assert_eq!(Kind::ALL.len(), 5);
    for kind in Kind::ALL.iter().copied() {
        assert_eq!(count(worked_of(kind)), figure("8"), "{kind:?}");
    }
}

#[test]
fn with_no_crossing_the_count_is_a_figure_and_never_no_price() {
    assert_eq!(count(worked()), figure("8"));
}

#[test]
fn a_year_whose_start_is_outside_the_grammar_gives_start_not_a_date_alone() {
    let period = duration("2024-1-01", "2024-12-31");
    assert_eq!(
        count_at(vec![row(period.clone(), value("2.6"))], &period),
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
        .chain([row(instant.clone(), value("2.6"))])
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
