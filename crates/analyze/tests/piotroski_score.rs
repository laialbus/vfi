//! Piotroski's F_SCORE as a caller reaches it: a history in, and at each year
//! the count of the nine signals that are one, or the reasons it has none.
//! Each case is the record's worked history, changed as the test says.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Metric, Run, Words};
use vfi_analyze::{Settings, analyze, catalogue};
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};

const CIK: &str = "0000320193";

const NAME: &str = "piotroski_f_score";

/// The nine signals the score counts, in §2.3.4's order.
const SIGNALS: [&str; 9] = [
    "piotroski_f_roa",
    "piotroski_f_delta_roa",
    "piotroski_f_cfo",
    "piotroski_f_accrual",
    "piotroski_f_delta_margin",
    "piotroski_f_delta_turn",
    "piotroski_f_delta_lever",
    "piotroski_f_delta_liquid",
    "piotroski_eq_offer",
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

fn instant(at: &str) -> Period {
    Period::Instant { at: at.into() }
}

fn value(amount: &str) -> Resolution {
    support::read(amount)
}

fn not_applicable(concept: Concept) -> Resolution {
    Resolution::NotApplicable {
        excluded: concept
            .definition()
            .applies_to
            .excluding(Kind::Bank)
            .expect("the concept does not apply to a bank"),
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

/// A period and what it states of the concepts it names. Every concept it
/// does not name is a figure.
type Stated = (Period, Vec<(Concept, Resolution)>);

/// The record's worked history: the years 2023 and 2024 and the instants
/// 2022-12-31, 2023-12-31 and 2024-12-31.
fn worked() -> Vec<Stated> {
    let values = |given: &[(Concept, &str)]| {
        given
            .iter()
            .map(|(concept, amount)| (*concept, value(amount)))
            .collect()
    };
    vec![
        (
            calendar(2023),
            values(&[
                (Concept::NetIncome, "40"),
                (Concept::GrossProfit, "240"),
                (Concept::Revenue, "800"),
                (Concept::DilutedSharesWeightedAverage, "100"),
            ]),
        ),
        (
            calendar(2024),
            values(&[
                (Concept::NetIncome, "60"),
                (Concept::OperatingCashFlow, "90"),
                (Concept::GrossProfit, "352"),
                (Concept::Revenue, "1100"),
                (Concept::DilutedSharesWeightedAverage, "100"),
            ]),
        ),
        (
            instant("2022-12-31"),
            values(&[(Concept::TotalAssets, "800")]),
        ),
        (
            instant("2023-12-31"),
            values(&[
                (Concept::TotalAssets, "1000"),
                (Concept::LongTermDebt, "270"),
                (Concept::CurrentAssets, "300"),
                (Concept::CurrentLiabilities, "200"),
            ]),
        ),
        (
            instant("2024-12-31"),
            values(&[
                (Concept::TotalAssets, "1200"),
                (Concept::LongTermDebt, "220"),
                (Concept::CurrentAssets, "360"),
                (Concept::CurrentLiabilities, "200"),
            ]),
        ),
    ]
}

/// `history` with `concept` at `period` stated as `resolution`.
fn with(
    history: Vec<Stated>,
    period: &Period,
    concept: Concept,
    resolution: Resolution,
) -> Vec<Stated> {
    history
        .into_iter()
        .map(|(at, mut given)| {
            if at == *period {
                given.retain(|(named, _)| *named != concept);
                given.push((concept, resolution.clone()));
            }
            (at, given)
        })
        .collect()
}

/// `history` with `concept` at `period` stated as the figure `amount`.
fn with_value(
    history: Vec<Stated>,
    period: &Period,
    concept: Concept,
    amount: &str,
) -> Vec<Stated> {
    with(history, period, concept, value(amount))
}

/// `history` without the period `period`.
fn without(history: Vec<Stated>, period: &Period) -> Vec<Stated> {
    history.into_iter().filter(|(at, _)| at != period).collect()
}

fn row((period, given): &Stated) -> Row {
    support::row_at(
        period.clone(),
        std::array::from_fn(|at| {
            given
                .iter()
                .find(|(concept, _)| *concept == Concept::ALL[at])
                .map_or_else(|| value("7"), |(_, resolution)| resolution.clone())
        }),
    )
}

/// The row `history` holds at `period`.
fn row_at(history: &[Stated], period: &Period) -> Row {
    row(history
        .iter()
        .find(|(at, _)| at == period)
        .expect("the history holds the period"))
}

fn handed(history: &[Stated]) -> HandOver {
    analyze(
        History::of(CIK.into(), history.iter().map(row).collect()),
        None,
        &Settings::preset(),
    )
    .expect("no crossing is handed")
}

/// The outcome of the metric `name` at `period`, or none where the results
/// there hold no metric of that name.
fn outcome_of(hand_over: &HandOver, period: &Period, name: &str) -> Option<Outcome> {
    hand_over
        .results()
        .iter()
        .find(|results| results.period() == period)
        .expect("each period the history holds has its results")
        .metrics()
        .iter()
        .find(|metric| &*metric.name == name)
        .map(|metric| metric.outcome.clone())
}

/// F_SCORE at `period` in `history`.
fn at(history: Vec<Stated>, period: &Period) -> Outcome {
    outcome_of(&handed(&history), period, NAME).expect("stated at a year")
}

/// F_SCORE at the year 2024 in `history`.
fn at_2024(history: Vec<Stated>) -> Outcome {
    at(history, &calendar(2024))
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

/// A `no_period` at the year 2024, sought by `sought_by`.
fn no_period(sought_by: &str) -> Reason {
    Reason::no_period(calendar(2024), sought_by.into())
}

/// `count` reasons, each a `no_period` at the year 2024 sought by
/// `sought_by`.
fn no_periods(sought_by: &str, count: usize) -> Outcome {
    let reason = no_period(sought_by);
    absent(reason.clone(), vec![reason; count - 1])
}

/// The reason `concept` does not apply at `period` in `history`.
fn not_applicable_at(history: &[Stated], period: &Period, concept: Concept) -> Reason {
    Reason::input_not_applicable(&row_at(history, period), concept)
        .expect("the concept does not apply there")
}

/// The worked history with `concept` over the year `year` stated as `amount`.
fn flow(history: Vec<Stated>, year: u32, concept: Concept, amount: &str) -> Vec<Stated> {
    with_value(history, &calendar(year), concept, amount)
}

/// The worked history with `concept` at the instant `at` stated as `amount`.
fn balance(history: Vec<Stated>, at: &str, concept: Concept, amount: &str) -> Vec<Stated> {
    with_value(history, &instant(at), concept, amount)
}

/// The F_ROA row of the record's flip table: a loss in both years.
fn losses() -> Vec<Stated> {
    let history = flow(worked(), 2024, Concept::NetIncome, "-30");
    flow(history, 2023, Concept::NetIncome, "-50")
}

#[test]
fn the_worked_history_gives_nine() {
    assert_eq!(at_2024(worked()), figure("9"));
}

#[test]
fn each_signal_flipped_alone_gives_eight() {
    let flips = [
        losses(),
        flow(worked(), 2023, Concept::NetIncome, "48"),
        flow(worked(), 2024, Concept::OperatingCashFlow, "60"),
        flow(worked(), 2024, Concept::GrossProfit, "330"),
        flow(
            flow(worked(), 2024, Concept::Revenue, "1000"),
            2024,
            Concept::GrossProfit,
            "320",
        ),
        balance(worked(), "2024-12-31", Concept::LongTermDebt, "330"),
        balance(worked(), "2024-12-31", Concept::CurrentAssets, "300"),
        flow(worked(), 2024, Concept::DilutedSharesWeightedAverage, "101"),
    ];
    for (at, history) in flips.into_iter().enumerate() {
        assert_eq!(at_2024(history), figure("8"), "flip {at}");
    }
}

#[test]
fn f_cfo_flipped_beside_f_roa_gives_seven() {
    let history = flow(losses(), 2024, Concept::OperatingCashFlow, "-10");
    assert_eq!(at_2024(history), figure("7"));
}

#[test]
fn a_figure_at_zero_is_not_above_zero() {
    let history = flow(worked(), 2024, Concept::NetIncome, "0");
    let history = flow(history, 2023, Concept::NetIncome, "-40");
    assert_eq!(at_2024(history), figure("8"));
    let history = balance(worked(), "2023-12-31", Concept::LongTermDebt, "0");
    let history = balance(history, "2024-12-31", Concept::LongTermDebt, "0");
    assert_eq!(at_2024(history), figure("8"));
}

#[test]
fn the_score_is_the_count_of_the_signals_beside_it() {
    let histories = [
        worked(),
        losses(),
        flow(losses(), 2024, Concept::OperatingCashFlow, "-10"),
        flow(worked(), 2023, Concept::NetIncome, "48"),
        balance(worked(), "2024-12-31", Concept::LongTermDebt, "330"),
        flow(worked(), 2024, Concept::DilutedSharesWeightedAverage, "101"),
    ];
    for (at, history) in histories.into_iter().enumerate() {
        let hand_over = handed(&history);
        let year = calendar(2024);
        let ones = SIGNALS
            .iter()
            .filter(|name| outcome_of(&hand_over, &year, name) == Some(figure("1")))
            .count();
        assert!(
            SIGNALS.iter().all(|name| matches!(
                outcome_of(&hand_over, &year, name),
                Some(Outcome::Value { .. })
            )),
            "history {at}"
        );
        assert_eq!(
            outcome_of(&hand_over, &year, NAME),
            Some(figure(&ones.to_string())),
            "history {at}"
        );
    }
}

#[test]
fn each_condition_gives_the_score_its_one_reason() {
    let cases = [
        (
            balance(worked(), "2023-12-31", Concept::TotalAssets, "0"),
            "zero_opening_total_assets",
        ),
        (
            balance(worked(), "2022-12-31", Concept::TotalAssets, "0"),
            "zero_preceding_opening_total_assets",
        ),
        (
            flow(
                flow(worked(), 2024, Concept::Revenue, "0"),
                2024,
                Concept::GrossProfit,
                "0",
            ),
            "zero_revenue",
        ),
        (
            flow(
                flow(worked(), 2023, Concept::Revenue, "0"),
                2023,
                Concept::GrossProfit,
                "0",
            ),
            "zero_preceding_revenue",
        ),
        (
            balance(worked(), "2024-12-31", Concept::TotalAssets, "-1000"),
            "zero_average_total_assets",
        ),
        (
            balance(worked(), "2022-12-31", Concept::TotalAssets, "-1000"),
            "zero_preceding_average_total_assets",
        ),
        (
            balance(worked(), "2024-12-31", Concept::CurrentLiabilities, "0"),
            "zero_current_liabilities",
        ),
        (
            balance(worked(), "2023-12-31", Concept::CurrentLiabilities, "0"),
            "zero_preceding_current_liabilities",
        ),
    ];
    for (history, condition) in cases {
        assert_eq!(at_2024(history), declined(condition), "{condition}");
    }
}

#[test]
fn the_conditions_are_asked_in_formula_order() {
    let history = flow(worked(), 2024, Concept::Revenue, "0");
    let history = balance(history, "2024-12-31", Concept::CurrentLiabilities, "0");
    assert_eq!(at_2024(history), declined("zero_revenue"));
    let history = balance(worked(), "2023-12-31", Concept::TotalAssets, "0");
    let history = flow(history, 2024, Concept::Revenue, "0");
    assert_eq!(at_2024(history), declined("zero_opening_total_assets"));
}

#[test]
fn the_year_before_missing_gives_preceding_year_for_each_of_the_eight_reads_at_it() {
    let history = without(worked(), &calendar(2023));
    assert_eq!(at_2024(history), no_periods("preceding_year", 8));
}

#[test]
fn the_opening_of_the_year_before_missing_is_one_preceding_opening_instant() {
    let history = without(worked(), &instant("2022-12-31"));
    assert_eq!(at_2024(history), no_periods("preceding_opening_instant", 1));
}

#[test]
fn the_opening_of_the_year_missing_gives_one_reason_for_each_of_its_four_reads() {
    let history = without(worked(), &instant("2023-12-31"));
    assert_eq!(at_2024(history), no_periods("opening_instant", 4));
}

#[test]
fn total_assets_at_the_years_opening_are_read_once() {
    let opening = instant("2023-12-31");
    let history = with(worked(), &opening, Concept::TotalAssets, unknown());
    let reason = Reason::input_unknown(&row_at(&history, &opening), Concept::TotalAssets)
        .expect("total assets are unknown there");
    assert_eq!(at_2024(history), absent(reason, Vec::new()));
}

#[test]
fn cash_flow_from_operations_is_not_read_at_the_year_before() {
    let history = with(
        worked(),
        &calendar(2023),
        Concept::OperatingCashFlow,
        unknown(),
    );
    assert_eq!(at_2024(history), figure("9"));
}

#[test]
fn the_years_reasons_come_before_the_year_befores() {
    let history = with(worked(), &calendar(2024), Concept::NetIncome, unknown());
    let history = without(history, &calendar(2023));
    let unknown_net_income =
        Reason::input_unknown(&row_at(&history, &calendar(2024)), Concept::NetIncome)
            .expect("net income is unknown at 2024");
    let preceding_year = no_period("preceding_year");
    assert_eq!(
        at_2024(history),
        absent(unknown_net_income, vec![preceding_year; 8])
    );
}

#[test]
fn across_a_fiscal_year_change_the_first_new_year_has_no_score() {
    let history: Vec<Stated> = [
        duration("2022-05-01", "2023-04-30"),
        calendar(2023),
        duration("2023-05-01", "2023-12-31"),
        calendar(2024),
        calendar(2025),
        instant("2023-12-31"),
        instant("2024-12-31"),
        instant("2025-12-31"),
    ]
    .into_iter()
    .map(|period| (period, Vec::new()))
    .collect();
    assert_eq!(
        at(history.clone(), &calendar(2024)),
        no_periods("preceding_year", 8)
    );
    assert_eq!(at(history, &calendar(2025)), figure("3"));
}

#[test]
fn a_bank_has_no_score_and_has_the_seven_signals_that_read_none_of_the_three() {
    let bank = [
        Concept::GrossProfit,
        Concept::CurrentAssets,
        Concept::CurrentLiabilities,
    ]
    .into_iter()
    .fold(worked(), |history, concept| {
        let periods: Vec<Period> = history.iter().map(|(period, _)| period.clone()).collect();
        periods.iter().fold(history, |history, period| {
            with(history, period, concept, not_applicable(concept))
        })
    });
    let [year, year_before] = [calendar(2024), calendar(2023)];
    let [closing, opening] = [instant("2024-12-31"), instant("2023-12-31")];
    let hand_over = handed(&bank);
    assert_eq!(
        outcome_of(&hand_over, &year, NAME),
        Some(absent(
            not_applicable_at(&bank, &year, Concept::GrossProfit),
            vec![
                not_applicable_at(&bank, &closing, Concept::CurrentAssets),
                not_applicable_at(&bank, &closing, Concept::CurrentLiabilities),
                not_applicable_at(&bank, &year_before, Concept::GrossProfit),
                not_applicable_at(&bank, &opening, Concept::CurrentAssets),
                not_applicable_at(&bank, &opening, Concept::CurrentLiabilities),
            ]
        ))
    );
    for name in SIGNALS
        .iter()
        .filter(|name| !["piotroski_f_delta_margin", "piotroski_f_delta_liquid"].contains(name))
    {
        assert_eq!(
            outcome_of(&hand_over, &year, name),
            Some(figure("1")),
            "{name}"
        );
    }
}

#[test]
fn a_quarter_is_not_a_year_and_no_read_is_made() {
    let quarter = duration("2024-10-01", "2024-12-31");
    let opening = instant("2024-09-30");
    let closing = instant("2024-12-31");
    let every_input_unknown = [
        Concept::NetIncome,
        Concept::TotalAssets,
        Concept::OperatingCashFlow,
        Concept::GrossProfit,
        Concept::Revenue,
        Concept::LongTermDebt,
        Concept::CurrentAssets,
        Concept::CurrentLiabilities,
        Concept::DilutedSharesWeightedAverage,
    ]
    .into_iter()
    .fold(
        [(quarter.clone(), Vec::new()), (opening.clone(), Vec::new())]
            .into_iter()
            .chain(worked())
            .collect(),
        |history, concept| {
            let history = with(history, &quarter, concept, unknown());
            let history = with(history, &opening, concept, unknown());
            with(history, &closing, concept, unknown())
        },
    );
    assert_eq!(at(every_input_unknown, &quarter), declined("not_a_year"));
}

#[test]
fn a_year_whose_start_is_outside_the_grammar_gives_start_not_a_date_alone() {
    let history = vec![
        (duration("2024-1-01", "2024-12-31"), Vec::new()),
        (instant("2023-12-31"), Vec::new()),
        (instant("2024-12-31"), Vec::new()),
    ];
    assert_eq!(
        at(history, &duration("2024-1-01", "2024-12-31")),
        declined("start_not_a_date")
    );
}

#[test]
fn it_is_stated_at_every_year_and_at_no_instant() {
    let hand_over = handed(&worked());
    let reason = Reason::no_period(calendar(2023), "preceding_year".into());
    assert_eq!(
        outcome_of(&hand_over, &calendar(2023), NAME),
        Some(absent(reason.clone(), vec![reason; 7]))
    );
    for at in ["2022-12-31", "2023-12-31", "2024-12-31"] {
        assert_eq!(outcome_of(&hand_over, &instant(at), NAME), None, "{at}");
    }
}

#[test]
fn adding_the_score_adds_no_setting_and_keeps_the_version() {
    let premises = handed(&worked()).premises().clone();
    assert_eq!(premises.method_version().get(), 8);
    let recorded: Vec<(&str, &str)> = premises
        .settings()
        .iter()
        .map(|setting| (&*setting.name, &*setting.value))
        .collect();
    assert_eq!(
        recorded,
        [
            ("dividend_streak_years", "10"),
            ("discounted_cash_flow_discount_rate", "0.0772"),
            ("discounted_cash_flow_growth_rate", "0.02"),
            ("discounted_cash_flow_years", "5"),
            ("discounted_cash_flow_terminal_growth_rate", "0.02"),
            ("dividend_growth_years", "5"),
            ("dividend_discount_required_return", "0.0802"),
            ("dividend_discount_growth_rate", "0.02"),
            ("dividend_discount_base_years", "5"),
            ("relative_dividend_yield_years", "5"),
            ("graham_aaa_bond_yield", "0.08"),
        ]
    );
}

/// The five conditions defined beside the signals.
const CONDITIONS: [&str; 5] = [
    "zero_opening_total_assets",
    "zero_preceding_opening_total_assets",
    "zero_preceding_revenue",
    "zero_preceding_average_total_assets",
    "zero_preceding_current_liabilities",
];

fn runs(words: &Words) -> &[Run] {
    match words {
        Words::NotYetWritten => panic!("the words are not yet written"),
        Words::Written(runs) => runs,
    }
}

/// What a reader is shown of `words`, a source's own words among them.
fn shown(words: &Words) -> String {
    runs(words)
        .iter()
        .map(|run| match run {
            Run::Said(text) | Run::Quoted { words: text, .. } | Run::Term { words: text, .. } => {
                &**text
            }
            Run::Place(place) => panic!("the words hold a place for {place:?}"),
        })
        .collect()
}

fn parts(metric: &Metric) -> [&Words; 6] {
    [
        &metric.plain_name,
        &metric.measures,
        &metric.high,
        &metric.low,
        &metric.misleads,
        &metric.source,
    ]
}

/// The nine signals and the score, as the catalogue states each.
fn entries() -> Vec<Metric> {
    SIGNALS
        .iter()
        .chain([&NAME])
        .map(|name| {
            catalogue()
                .metrics
                .into_iter()
                .find(|metric| metric.name == *name)
                .expect("the catalogue holds the metric")
        })
        .collect()
}

#[test]
fn every_part_of_the_ten_and_of_their_five_conditions_is_written() {
    for metric in entries() {
        for part in parts(&metric) {
            let text = shown(part);
            assert_eq!(text, text.trim(), "{}", metric.name);
            assert!(!text.contains("  "), "{}: {text}", metric.name);
        }
    }
    for name in CONDITIONS {
        let condition = catalogue()
            .conditions
            .into_iter()
            .find(|condition| condition.name == name)
            .expect("the catalogue holds the condition");
        shown(&condition.said);
        shown(&condition.account.expect("the condition has an account"));
    }
}

#[test]
fn no_other_metric_has_the_name_for_a_reader_of_one_of_the_ten() {
    let written: Vec<String> = catalogue()
        .metrics
        .iter()
        .filter(|metric| metric.plain_name != Words::NotYetWritten)
        .map(|metric| shown(&metric.plain_name).to_lowercase())
        .collect();
    for metric in entries() {
        let name = shown(&metric.plain_name).to_lowercase();
        assert_eq!(
            written.iter().filter(|other| **other == name).count(),
            1,
            "{name}"
        );
    }
}

#[test]
fn the_scores_words_fill_in_the_most_it_can_be() {
    let Outcome::Value { figure: most, .. } = at_2024(worked()) else {
        panic!("the worked history has a score");
    };
    let measures = shown(&entries().last().expect("the score is the last").measures);
    assert!(
        measures.starts_with(&format!("How many of Piotroski's {most} signals ")),
        "{measures}"
    );
    assert!(
        measures.ends_with(&format!("from 0 to {most}.")),
        "{measures}"
    );
}

#[test]
fn every_passage_quoted_is_cited_to_the_one_paper_by_its_section_and_page() {
    for metric in entries() {
        let cited: Vec<&str> = parts(&metric)
            .into_iter()
            .flat_map(|part| runs(part))
            .filter_map(|run| match run {
                Run::Quoted { cited, .. } => Some(&**cited),
                Run::Said(_) | Run::Term { .. } | Run::Place(_) => None,
            })
            .collect();
        assert!(
            runs(&metric.source)
                .iter()
                .any(|run| matches!(run, Run::Quoted { .. })),
            "{}",
            metric.name
        );
        for cited in cited {
            assert!(cited.starts_with("Piotroski, J. D., "), "{cited}");
            assert!(cited.contains(", section 2.3"), "{cited}");
            assert!(cited.contains(", printed page "), "{cited}");
        }
    }
}

#[test]
fn a_filer_whose_long_term_debt_is_not_read_has_no_score() {
    let closing = instant("2024-12-31");
    let history = with(worked(), &closing, Concept::LongTermDebt, unknown());
    let reason = Reason::input_unknown(&row_at(&history, &closing), Concept::LongTermDebt)
        .expect("long-term debt is unknown at the close");
    assert_eq!(at_2024(history), absent(reason, Vec::new()));
}

const CURRENT_ASSETS: ExplainedBy = ExplainedBy::Concept(Concept::CurrentAssets);
const CURRENT_LIABILITIES: ExplainedBy = ExplainedBy::Concept(Concept::CurrentLiabilities);
const GROSS_PROFIT: ExplainedBy = ExplainedBy::Concept(Concept::GrossProfit);

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

/// The words that name a term, and the entry it leads to.
type Named<'a> = (&'a str, ExplainedBy);

/// Each term `words` names, in order. A term beside a passage stands as named
/// by the passage.
fn named(words: &Words) -> Vec<Named<'_>> {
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

/// Holds what each part of the metric names to `parts`, its name first and its
/// source last, and the whole entry to `all`. After the terms of its parts
/// stand those its `meaning` alone uses.
#[track_caller]
fn metric_names(name: &str, parts: [&[Named]; 6], all: &[ExplainedBy]) {
    let metric = catalogue()
        .metrics
        .into_iter()
        .find(|metric| metric.name == name)
        .expect("the catalogue holds the metric");
    let held = [
        ("plain_name", &metric.plain_name),
        ("measures", &metric.measures),
        ("high", &metric.high),
        ("low", &metric.low),
        ("misleads", &metric.misleads),
        ("source", &metric.source),
    ];
    for ((part, words), expected) in held.into_iter().zip(parts) {
        assert_eq!(named(words), expected, "{name}, {part}");
    }
    assert_eq!(metric.terms_named, all, "{name}");
}

#[test]
fn the_score_names_each_term_it_uses() {
    metric_names(
        "piotroski_f_score",
        [
            &[],
            &[
                ("signals", Term("signal")),
                ("profit", Term("profit")),
                ("debt", Term("debt")),
            ],
            &[("signals", Term("signal"))],
            &[("signals", Term("signal"))],
            &[
                ("lost money", Term("loss")),
                ("signals", Term("signal")),
                ("debt", Term("debt")),
                ("shares", Term("share")),
                ("bought back", Term("buying_back_shares")),
                ("market value", Term("market_capitalisation")),
                ("book value", Term("book_value")),
                ("growth company", Term("growth_company")),
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("investment companies", Term("investment_company")),
                ("REITs", Term("reit")),
                ("gross profit", GROSS_PROFIT),
                ("current assets", CURRENT_ASSETS),
                ("current liabilities", CURRENT_LIABILITIES),
            ],
            &[
                ("value investing", Term("value_investing")),
                (PASSAGE, Term("signal")),
            ],
        ],
        &[
            Term("signal"),
            Term("profit"),
            Term("debt"),
            Term("loss"),
            Term("share"),
            Term("buying_back_shares"),
            Term("market_capitalisation"),
            Term("book_value"),
            Term("growth_company"),
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
            Term("reit"),
            GROSS_PROFIT,
            CURRENT_ASSETS,
            CURRENT_LIABILITIES,
            Term("value_investing"),
        ],
    );
}
