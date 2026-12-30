//! Piotroski's F_ΔROA, F_ΔMARGIN, F_ΔTURN and EQ_OFFER as a caller reaches
//! them: a history in, and at each year one or zero from that year and the
//! year before it, or the reasons each has none. Each case is the record's
//! worked history, changed as the test says.

mod support;

use vfi_analyze::{Settings, analyze};
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};

const CIK: &str = "0000320193";

const NAMES: [&str; 4] = [
    "piotroski_f_delta_roa",
    "piotroski_f_delta_margin",
    "piotroski_f_delta_turn",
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

/// Each of the four's outcome at `period`, or none where the results there
/// hold no metric of that name.
fn outcomes_at(hand_over: &HandOver, period: &Period) -> [Option<Outcome>; 4] {
    let metrics = hand_over
        .results()
        .iter()
        .find(|results| results.period() == period)
        .expect("each period the history holds has its results")
        .metrics();
    NAMES.map(|name| {
        metrics
            .iter()
            .find(|metric| &*metric.name == name)
            .map(|metric| metric.outcome.clone())
    })
}

/// F_ΔROA, F_ΔMARGIN, F_ΔTURN and EQ_OFFER at `period` in `history`.
fn at(history: Vec<Stated>, period: &Period) -> [Outcome; 4] {
    outcomes_at(&handed(&history), period).map(|outcome| outcome.expect("stated at a year"))
}

/// F_ΔROA, F_ΔMARGIN, F_ΔTURN and EQ_OFFER at the year 2024 in `history`.
fn at_2024(history: Vec<Stated>) -> [Outcome; 4] {
    at(history, &calendar(2024))
}

fn figure(characters: &str) -> Outcome {
    Outcome::Value {
        figure: characters.into(),
        notes: Notes::none(),
    }
}

fn one() -> Outcome {
    figure("1")
}

fn zero() -> Outcome {
    figure("0")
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
/// `preceding_year`.
fn preceding_years(count: usize) -> Outcome {
    let reason = no_period("preceding_year");
    absent(reason.clone(), vec![reason; count - 1])
}

#[test]
fn the_worked_history_gives_each_of_the_four_one() {
    assert_eq!(at_2024(worked()), [one(), one(), one(), one()]);
}

#[test]
fn an_unchanged_roa_gives_f_delta_roa_zero() {
    let history = with_value(worked(), &calendar(2023), Concept::NetIncome, "48");
    assert_eq!(at_2024(history), [zero(), one(), one(), one()]);
}

#[test]
fn a_smaller_loss_is_a_rise_in_roa() {
    let history = with_value(worked(), &calendar(2024), Concept::NetIncome, "-30");
    let history = with_value(history, &calendar(2023), Concept::NetIncome, "-50");
    assert_eq!(at_2024(history)[0], one());
}

#[test]
fn net_income_of_zero_after_a_loss_is_a_rise_in_roa() {
    let history = with_value(worked(), &calendar(2024), Concept::NetIncome, "0");
    let history = with_value(history, &calendar(2023), Concept::NetIncome, "-40");
    assert_eq!(at_2024(history)[0], one());
}

#[test]
fn an_unchanged_margin_gives_f_delta_margin_zero() {
    let history = with_value(worked(), &calendar(2024), Concept::GrossProfit, "330");
    assert_eq!(at_2024(history), [one(), zero(), one(), one()]);
}

#[test]
fn an_unchanged_turnover_gives_f_delta_turn_zero_and_the_margin_still_rises() {
    let history = with_value(worked(), &calendar(2024), Concept::Revenue, "1000");
    let history = with_value(history, &calendar(2024), Concept::GrossProfit, "320");
    assert_eq!(at_2024(history), [one(), one(), zero(), one()]);
}

#[test]
fn a_count_above_the_year_befores_gives_eq_offer_zero_and_one_below_it_one() {
    let history = |count| {
        with_value(
            worked(),
            &calendar(2024),
            Concept::DilutedSharesWeightedAverage,
            count,
        )
    };
    assert_eq!(at_2024(history("101")), [one(), one(), one(), zero()]);
    assert_eq!(at_2024(history("95")), [one(), one(), one(), one()]);
}

#[test]
fn a_zero_opening_balance_declines_the_two_scaled_by_it_the_years_condition_first() {
    let opening = || with_value(worked(), &instant("2023-12-31"), Concept::TotalAssets, "0");
    let preceding_opening =
        |history| with_value(history, &instant("2022-12-31"), Concept::TotalAssets, "0");
    let this = declined("zero_opening_total_assets");
    let before = declined("zero_preceding_opening_total_assets");
    assert_eq!(
        at_2024(opening()),
        [this.clone(), one(), this.clone(), one()]
    );
    assert_eq!(
        at_2024(preceding_opening(worked())),
        [before.clone(), one(), before, one()]
    );
    assert_eq!(
        at_2024(preceding_opening(opening())),
        [this.clone(), one(), this, one()]
    );
}

#[test]
fn zero_revenue_declines_the_margin_and_not_the_turnover() {
    let zeroed = |year| {
        let history = with_value(worked(), &calendar(year), Concept::Revenue, "0");
        with_value(history, &calendar(year), Concept::GrossProfit, "0")
    };
    assert_eq!(
        at_2024(zeroed(2024)),
        [one(), declined("zero_revenue"), zero(), one()]
    );
    assert_eq!(
        at_2024(zeroed(2023)),
        [one(), declined("zero_preceding_revenue"), one(), one()]
    );
}

#[test]
fn a_negative_opening_balance_of_the_year_before_gives_its_comparison() {
    let history = with_value(
        worked(),
        &instant("2022-12-31"),
        Concept::TotalAssets,
        "-1000",
    );
    assert_eq!(at_2024(history), [one(), one(), one(), one()]);
}

#[test]
fn the_year_before_missing_gives_preceding_year_for_each_read_at_it() {
    let history = without(worked(), &calendar(2023));
    assert_eq!(
        at_2024(history),
        [
            preceding_years(2),
            preceding_years(2),
            preceding_years(2),
            preceding_years(1)
        ]
    );
}

#[test]
fn the_opening_of_the_year_before_missing_is_one_preceding_opening_instant() {
    let history = without(worked(), &instant("2022-12-31"));
    let missing = || absent(no_period("preceding_opening_instant"), Vec::new());
    assert_eq!(at_2024(history), [missing(), one(), missing(), one()]);
}

#[test]
fn the_opening_of_the_year_missing_is_one_opening_instant() {
    let history = without(worked(), &instant("2023-12-31"));
    let missing = || absent(no_period("opening_instant"), Vec::new());
    assert_eq!(at_2024(history), [missing(), one(), missing(), one()]);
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
        at_2024(history)[0],
        absent(
            unknown_net_income,
            vec![preceding_year.clone(), preceding_year]
        )
    );
}

#[test]
fn across_a_fiscal_year_change_the_first_new_year_has_no_year_before() {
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
        [
            preceding_years(2),
            preceding_years(2),
            preceding_years(2),
            preceding_years(1)
        ]
    );
    assert_eq!(
        at(history, &calendar(2025)),
        [zero(), zero(), zero(), one()]
    );
}

#[test]
fn a_bank_has_no_margin_and_the_other_three() {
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
    let not_applicable_at = |year| {
        Reason::input_not_applicable(&row_at(&bank, &calendar(year)), Concept::GrossProfit)
            .expect("gross profit does not apply to a bank")
    };
    assert_eq!(
        at_2024(bank.clone()),
        [
            one(),
            absent(not_applicable_at(2024), vec![not_applicable_at(2023)]),
            one(),
            one()
        ]
    );
}

#[test]
fn a_quarter_is_not_a_year_and_no_read_is_made() {
    let quarter = duration("2024-10-01", "2024-12-31");
    let every_input_unknown = [
        Concept::NetIncome,
        Concept::TotalAssets,
        Concept::GrossProfit,
        Concept::Revenue,
        Concept::DilutedSharesWeightedAverage,
    ]
    .into_iter()
    .fold(
        [
            (quarter.clone(), Vec::new()),
            (instant("2024-09-30"), Vec::new()),
        ]
        .into_iter()
        .chain(worked())
        .collect(),
        |history, concept| {
            let history = with(history, &quarter, concept, unknown());
            with(history, &instant("2024-09-30"), concept, unknown())
        },
    );
    assert_eq!(
        at(every_input_unknown, &quarter),
        [(); 4].map(|()| declined("not_a_year"))
    );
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
        [(); 4].map(|()| declined("start_not_a_date"))
    );
}

#[test]
fn each_is_stated_at_every_year_and_at_no_instant() {
    let hand_over = handed(&worked());
    let at_2023 = |sought_by: &str, count: usize| {
        let reason = Reason::no_period(calendar(2023), sought_by.into());
        Some(absent(reason.clone(), vec![reason; count - 1]))
    };
    assert_eq!(
        outcomes_at(&hand_over, &calendar(2023)),
        [
            at_2023("preceding_year", 2),
            at_2023("preceding_year", 2),
            at_2023("preceding_year", 2),
            at_2023("preceding_year", 1)
        ]
    );
    for at in ["2022-12-31", "2023-12-31", "2024-12-31"] {
        assert_eq!(
            outcomes_at(&hand_over, &instant(at)),
            [None, None, None, None],
            "{at}"
        );
    }
}

#[test]
fn adding_the_signals_adds_no_setting_and_keeps_the_version() {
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

/// Each week of both years earns, sells and keeps the same, over the same
/// assets, and the later year has one week more.
#[test]
fn a_week_more_reads_as_a_rise_in_roa_and_in_turnover_and_not_in_the_margin() {
    let year_before = duration("2023-01-01", "2023-12-30");
    let year = duration("2023-12-31", "2025-01-04");
    let flows = |net_income, gross_profit, revenue| {
        vec![
            (Concept::NetIncome, value(net_income)),
            (Concept::GrossProfit, value(gross_profit)),
            (Concept::Revenue, value(revenue)),
        ]
    };
    let assets = || vec![(Concept::TotalAssets, value("1000"))];
    let history = vec![
        (year_before, flows("52", "208", "520")),
        (year.clone(), flows("53", "212", "530")),
        (instant("2022-12-31"), assets()),
        (instant("2023-12-30"), assets()),
        (instant("2025-01-04"), assets()),
    ];
    assert_eq!(at(history, &year), [one(), zero(), one(), one()]);
}

#[test]
fn a_margin_rises_in_a_year_when_sales_and_gross_profit_both_fell() {
    let history = with_value(worked(), &calendar(2024), Concept::Revenue, "500");
    let history = with_value(history, &calendar(2024), Concept::GrossProfit, "200");
    assert_eq!(at_2024(history)[1], one());
}

#[test]
fn a_turnover_rises_in_a_year_of_loss() {
    let history = with_value(worked(), &calendar(2024), Concept::NetIncome, "-1000");
    let [roa, _, turnover, _] = at_2024(history);
    assert_eq!([roa, turnover], [zero(), one()]);
}

/// Over the year's average the turnover would be 1100 / 3000, below the year
/// before's 800 / 900.
#[test]
fn the_turnover_is_over_the_assets_the_year_opens_with_and_not_its_average() {
    let history = with_value(
        worked(),
        &instant("2024-12-31"),
        Concept::TotalAssets,
        "5000",
    );
    assert_eq!(at_2024(history)[2], one());
}

/// The year before's ROA is 0.06, its margin 0.3, its turnover 1 and its share
/// count 100.
#[test]
fn a_small_rise_gives_each_of_the_four_what_a_large_one_does() {
    let before = with_value(worked(), &calendar(2023), Concept::NetIncome, "48");
    for (at, concept, small, large, gives) in [
        (0, Concept::NetIncome, "60.01", "1000000", one()),
        (1, Concept::GrossProfit, "330.01", "1099", one()),
        (2, Concept::Revenue, "1000.01", "1000000", one()),
        (
            3,
            Concept::DilutedSharesWeightedAverage,
            "100.01",
            "1000000",
            zero(),
        ),
    ] {
        for amount in [small, large] {
            let history = with_value(before.clone(), &calendar(2024), concept, amount);
            assert_eq!(at_2024(history)[at], gives, "{concept:?} {amount}");
        }
    }
}
