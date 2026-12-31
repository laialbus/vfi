//! The count of years the earnings per share rose as a caller reaches it: a
//! history in, and at a year the number of the twelve years ending there whose
//! diluted earnings per share is above the year before's, whatever either
//! sign, or the reasons it has none. Each case is one the proof of
//! `docs/adr/dividend-quality-heuristics.md` lists for the worked earnings
//! history, with the figure or the reasons it gives there.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Metric, Run, Words};
use vfi_analyze::{Settings, analyze, catalogue};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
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
    support::read(amount)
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
    support::row_at(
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

/// The thirteen years with the same earnings every year.
fn flat() -> Vec<(u32, &'static str)> {
    (2012..=2024).map(|year| (year, "2")).collect()
}

/// Earnings above the year before's in every year.
const RISING: [(u32, &str); 13] = [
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

/// 2019 is the bad year, and 2020 is back where every other year stands.
#[test]
fn a_bad_year_followed_by_a_normal_one_adds_a_rise() {
    assert_eq!(count(history(&flat())), figure("0"));
    let one_bad_year: Vec<(u32, &str)> = flat()
        .into_iter()
        .map(|(year, normal)| (year, if year == 2019 { "0.5" } else { normal }))
        .collect();
    assert_eq!(count(history(&one_bad_year)), figure("1"));
}

#[test]
fn a_small_rise_counts_the_same_as_a_large_one() {
    for risen_to in ["2.42", "2.6", "100"] {
        assert_eq!(
            count(worked_with_amounts(&[(2024, risen_to)])),
            figure("8"),
            "{risen_to}"
        );
    }
}

/// Seven small rises and five large falls end far below where they began, and
/// seven small rises with five flat years end above it. The count is the same.
#[test]
fn rises_in_most_years_count_the_same_whether_the_other_years_fall_far_or_not() {
    let falling_far = [
        (2012, "10"),
        (2013, "10.1"),
        (2014, "5"),
        (2015, "5.1"),
        (2016, "2"),
        (2017, "2.1"),
        (2018, "1"),
        (2019, "1.1"),
        (2020, "0.5"),
        (2021, "0.6"),
        (2022, "0.2"),
        (2023, "0.3"),
        (2024, "0.4"),
    ];
    let never_falling = [
        (2012, "10"),
        (2013, "10.1"),
        (2014, "10.1"),
        (2015, "10.2"),
        (2016, "10.2"),
        (2017, "10.3"),
        (2018, "10.3"),
        (2019, "10.4"),
        (2020, "10.4"),
        (2021, "10.5"),
        (2022, "10.5"),
        (2023, "10.6"),
        (2024, "10.7"),
    ];
    assert_eq!(count(history(&falling_far)), figure("7"));
    assert_eq!(count(history(&never_falling)), figure("7"));
}

/// Net income is the same in every year and the shares outstanding fall, as
/// they do when a company buys its own back, so earnings per share rise every
/// year. Every rise is counted.
#[test]
fn earnings_per_share_that_rise_while_net_income_stays_flat_count_every_year() {
    let shares = [
        "130", "120", "110", "100", "90", "80", "70", "60", "50", "40", "30", "20", "10",
    ];
    let rows: Vec<Row> = RISING
        .iter()
        .zip(shares)
        .map(|(&(year, earnings_per_share), outstanding)| {
            support::row_at(
                calendar(year),
                std::array::from_fn(|at| match Concept::ALL[at] {
                    Concept::EarningsPerShareDiluted => value(earnings_per_share),
                    Concept::SharesOutstanding => value(outstanding),
                    Concept::NetIncome => value("700"),
                    _ => value("7"),
                }),
            )
        })
        .collect();
    assert_eq!(count(rows), count(history(&RISING)));
    assert_ne!(count(history(&RISING)), figure("0"));
}

/// The open exposure the record names and does not close. A split restates
/// the years later filings quote and leaves the older ones on the old basis.
/// With 2012 to 2020 at twice the worked figures, 2021's true rise reads as a
/// fall. With 2012 to 2019 at a tenth of them, 2020's true fall reads as a
/// rise. This pins what the count gives, not a right answer.
#[test]
fn older_years_on_another_share_basis_make_the_boundary_wrong_in_either_direction() {
    let twice = [
        (2012, "4"),
        (2013, "4.2"),
        (2014, "4.2"),
        (2015, "-1"),
        (2016, "-0.4"),
        (2017, "3.8"),
        (2018, "4.4"),
        (2019, "4.6"),
        (2020, "4.5"),
    ];
    assert_eq!(count(worked_with_amounts(&twice)), figure("7"));
    let a_tenth = [
        (2012, "0.2"),
        (2013, "0.21"),
        (2014, "0.21"),
        (2015, "-0.05"),
        (2016, "-0.02"),
        (2017, "0.19"),
        (2018, "0.22"),
        (2019, "0.23"),
    ];
    assert_eq!(count(worked_with_amounts(&a_tenth)), figure("9"));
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

/// Earnings above the year before's in every year give the most the count can
/// be, and flat ones the least. The name and the range a reader is shown hold
/// that most, and no part's own words hold any other number but one.
#[test]
fn the_count_runs_from_nothing_to_the_years_its_words_fill_in() {
    let Outcome::Value { figure: most, .. } = count(history(&RISING)) else {
        panic!("earnings that rise every year are counted");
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
        &[("Earnings", Term("earnings"))],
        &[
            ("fiscal years", Term("fiscal_year")),
            ("diluted", Term("diluted")),
            ("earnings per share", Term("earnings_per_share")),
            ("continuing operations", Term("continuing_operations")),
        ],
        &[
            ("earnings per share", Term("earnings_per_share")),
            ("downturns", Term("downturn")),
        ],
        &[
            ("earnings", Term("earnings")),
            ("cyclical", Term("cyclical")),
            ("mature business", Term("mature_business")),
            ("dividend", Term("dividend")),
        ],
        &[
            ("loss", Term("loss")),
            ("Buying back shares", Term("buying_back_shares")),
            ("earnings per share", Term("earnings_per_share")),
            ("Splits", Term("split")),
            ("businesses discontinued", Term("discontinued_business")),
            ("restated", Term("restated")),
            ("filings", Term("filing")),
        ],
        &[
            ("Blue Chips", Term("blue_chip")),
            (PASSAGE, Term("earnings")),
            ("per share", Term("share")),
        ],
    ];
    for ((part, words), expected) in parts.into_iter().zip(expected) {
        assert_eq!(named(words), expected, "{part}");
    }
    assert_eq!(
        metric.terms_named,
        [
            Term("earnings"),
            Term("fiscal_year"),
            Term("diluted"),
            Term("earnings_per_share"),
            Term("continuing_operations"),
            Term("downturn"),
            Term("cyclical"),
            Term("mature_business"),
            Term("dividend"),
            Term("loss"),
            Term("buying_back_shares"),
            Term("split"),
            Term("discontinued_business"),
            Term("restated"),
            Term("filing"),
            Term("blue_chip"),
            Term("share"),
            Term("common"),
            Term("duration")
        ]
    );
}
