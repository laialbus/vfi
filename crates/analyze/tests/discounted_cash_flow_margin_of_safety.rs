//! The discounted cash flow margin of safety as a caller reaches it: a history
//! and a crossing in, and at each year the value per share less the close at
//! the valuation date, over that value; or the reasons it has none, with the
//! value beside them.

mod support;

use std::collections::BTreeSet;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{
    CoveredRange, HandOver, Notes, Outcome, Prices, Reason, Reasons,
};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};
use vfi_contracts::fetch_analyze::{self, Answer, Crossing, SplitFactor, Splits};

const CIK: &str = "0000320193";

const VALUE: &str = "discounted_cash_flow_value_per_share";

const MARGIN: &str = "discounted_cash_flow_margin_of_safety";

/// The other metrics that read a price.
const OTHERS_PRICED: [&str; 13] = [
    "dividend_discount_margin_of_safety",
    "price_to_earnings_per_share",
    "price_to_common_book",
    "price_to_sales",
    "price_to_free_cash_flow",
    "dividend_yield_per_share",
    "enterprise_value_to_ebit",
    "enterprise_value_to_ebitda",
    "relative_dividend_yield_per_share",
    "altman_market_value_of_equity_to_total_liabilities",
    "altman_z_score",
    "price_to_graham_earnings_buying_point",
    "price_to_graham_working_capital_buying_point",
];

const OPENING: &str = "2023-12-31";

const E: &str = "2024-12-31";

const T: &str = "2025-06-30";

/// The four balances of net debt, in input order.
const BALANCES: [Concept; 4] = [
    Concept::ShortTermDebt,
    Concept::LongTermDebt,
    Concept::CashAndEquivalents,
    Concept::ShortTermInvestments,
];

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
    duration("2024-01-01", E)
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

fn short_term_investments_not_applicable(kind: Kind) -> Resolution {
    Resolution::NotApplicable {
        excluded: Concept::ShortTermInvestments
            .definition()
            .applies_to
            .excluding(kind)
            .expect("the kind is excluded from short-term investments"),
    }
}

/// A row at `period` with each of `given` as stated, and every other concept
/// a value the metric does not read as one of these.
fn row(period: Period, given: &[(Concept, Resolution)]) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| {
            given
                .iter()
                .find(|(concept, _)| *concept == Concept::ALL[at])
                .map_or_else(|| value("7"), |(_, resolution)| resolution.clone())
        }),
    )
}

/// What a year's history states: the three flows at the year, and the four
/// balances at its opening and its closing instant, each in input order.
#[derive(Clone)]
struct Stated {
    operating_cash_flow: Resolution,
    capital_expenditure: Resolution,
    opening: [Resolution; 4],
    closing: [Resolution; 4],
    diluted_shares_weighted_average: Resolution,
}

impl Stated {
    /// The year's row and both instants' rows.
    fn rows(&self) -> Vec<Row> {
        let mut rows = self.year_and_closing();
        rows.push(self.balances(OPENING, &self.opening));
        rows
    }

    /// The year's row and the closing instant's, with no opening instant.
    fn year_and_closing(&self) -> Vec<Row> {
        vec![
            row(
                year(),
                &[
                    (Concept::OperatingCashFlow, self.operating_cash_flow.clone()),
                    (
                        Concept::CapitalExpenditure,
                        self.capital_expenditure.clone(),
                    ),
                    (
                        Concept::DilutedSharesWeightedAverage,
                        self.diluted_shares_weighted_average.clone(),
                    ),
                ],
            ),
            self.balances(E, &self.closing),
        ]
    }

    fn balances(&self, at: &str, stated: &[Resolution; 4]) -> Row {
        row(
            instant(at),
            &BALANCES.into_iter().zip(stated.clone()).collect::<Vec<_>>(),
        )
    }
}

/// Free cash flow 572, net debt 600 at both instants, 120 diluted shares: a
/// value of 80 under the presets.
fn preset_row() -> Stated {
    Stated {
        operating_cash_flow: value("800"),
        capital_expenditure: value("228"),
        opening: ["100", "900", "300", "100"].map(value),
        closing: ["100", "1100", "500", "100"].map(value),
        diluted_shares_weighted_average: value("120"),
    }
}

/// Free cash flow 100, net debt 200 at both instants, 10 diluted shares: a
/// value of 100 under [`off_preset`].
fn off_preset_row() -> Stated {
    Stated {
        operating_cash_flow: value("150"),
        capital_expenditure: value("50"),
        opening: ["50", "300", "100", "50"].map(value),
        closing: ["50", "300", "100", "50"].map(value),
        diluted_shares_weighted_average: value("10"),
    }
}

/// A discount rate of 0.1, a growth rate of 0.1, two years and a terminal
/// growth rate of 0.
fn off_preset() -> Settings {
    Settings::preset()
        .with_discounted_cash_flow_discount_rate("0.1")
        .and_then(|settings| settings.with_discounted_cash_flow_growth_rate("0.1"))
        .and_then(|settings| settings.with_discounted_cash_flow_years(2))
        .and_then(|settings| settings.with_discounted_cash_flow_terminal_growth_rate("0"))
        .expect("each is inside its domain")
}

fn answered(asked: &str, traded: &str, close: &str) -> Answer {
    Answer::Price {
        date_asked: asked.into(),
        trading_date: traded.into(),
        close: close.into(),
        retrieved_from: "https://example.invalid/prices".into(),
    }
}

fn traded(date: &str) -> Answer {
    answered(date, date, "60")
}

fn absence(date: &str) -> Answer {
    Answer::Absence {
        date_asked: date.into(),
        reason: fetch_analyze::Reason::NoClose {},
    }
}

fn split(date: &str) -> SplitFactor {
    SplitFactor {
        date: date.into(),
        factor: "4.0".into(),
    }
}

fn listed(dates: &[&str]) -> Splits {
    Splits::Listed {
        factors: dates.iter().map(|date| split(date)).collect(),
    }
}

fn no_list() -> Splits {
    Splits::Absence {
        reason: fetch_analyze::Reason::NoKey {},
    }
}

fn crossing(valuation: Answer, earlier: Vec<Answer>, splits: Splits) -> Crossing {
    Crossing {
        cik: CIK.into(),
        ticker: "VFI".into(),
        at_valuation_date: valuation,
        at_earlier_dates: earlier,
        splits,
        close_currency: support::close_currency(),
    }
}

/// The valuation date answered with `close`, and the earlier date with a
/// close traded on the period end.
fn closing_at(close: &str) -> Crossing {
    crossing(answered(T, T, close), vec![traded(E)], listed(&[]))
}

/// The share-basis record's preset, with the split list `splits`.
fn preset_with(splits: Splits) -> Crossing {
    crossing(traded(T), vec![traded(E)], splits)
}

fn preset() -> Crossing {
    preset_with(listed(&[]))
}

fn handed(rows: Vec<Row>, settings: &Settings, prices: Option<Crossing>) -> HandOver {
    analyze(History::of(CIK.into(), rows), prices, settings)
        .expect("every crossing here names the history's filer")
}

/// The outcome of the metric named `name` at `period`, or none where the
/// results there hold no metric of that name.
fn outcome_at(hand_over: &HandOver, name: &str, period: &Period) -> Option<Outcome> {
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

/// The value and the margin at `period`, from a history of `rows` beside
/// `prices`, after showing the value is what it is where no price was asked.
fn outcomes_at(
    rows: Vec<Row>,
    settings: &Settings,
    prices: Option<Crossing>,
    period: &Period,
) -> (Outcome, Outcome) {
    let priced = handed(rows.clone(), settings, prices);
    let value =
        outcome_at(&priced, VALUE, period).expect("the value is stated at the duration given");
    assert_eq!(
        Some(&value),
        outcome_at(&handed(rows, settings, None), VALUE, period).as_ref(),
        "the value reads no price"
    );
    (
        value,
        outcome_at(&priced, MARGIN, period).expect("the margin is stated at the duration given"),
    )
}

/// The value and the margin over the year.
fn outcomes(rows: Vec<Row>, settings: &Settings, prices: Option<Crossing>) -> (Outcome, Outcome) {
    outcomes_at(rows, settings, prices, &year())
}

/// The margin over the preset row beside `prices`, whose value is always 80.
fn margin(prices: Option<Crossing>) -> Outcome {
    let (value, margin) = outcomes(preset_row().rows(), &Settings::preset(), prices);
    assert_eq!(value, figure("80"));
    margin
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

fn one(reason: Reason) -> Outcome {
    absent(reason, Vec::new())
}

fn declined(condition: &str) -> Outcome {
    one(Reason::declined(condition.into()))
}

fn not_asked() -> Reason {
    Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked")
}

fn not_covered(from: &str, through: &str, traded: &str) -> Outcome {
    one(Reason::not_covered(
        CoveredRange {
            from: from.into(),
            through: through.into(),
        },
        E.into(),
        traded.into(),
    ))
}

fn split_within(crossing: &Crossing, date: &str, traded: &str) -> Outcome {
    one(
        Reason::split_within(crossing, &split(date), E.into(), traded.into())
            .expect("the split is one the list holds"),
    )
}

fn splits_absent(crossing: &Crossing) -> Outcome {
    one(Reason::splits_absent(crossing).expect("the split list is an absence"))
}

/// (80 − 60) ÷ 80.
#[test]
fn the_preset_row_beside_the_preset_crossing_is_a_quarter() {
    assert_eq!(margin(Some(preset())), figure("0.25"));
}

/// (80 − 100) ÷ 80: a price above the value is a negative margin.
#[test]
fn a_close_above_the_value_is_negative() {
    assert_eq!(margin(Some(closing_at("100"))), figure("-0.25"));
}

#[test]
fn a_close_of_zero_declines() {
    assert_eq!(
        margin(Some(closing_at("0"))),
        declined("non_positive_close")
    );
}

/// Net debt 1200 equals the value of operations, then 1300 exceeds it by 100.
#[test]
fn a_value_of_zero_or_below_is_a_figure_and_the_margin_declines() {
    for (long_term_debt, value_per_share) in [("1300", "0"), ("1400", "-10")] {
        let mut stated = off_preset_row();
        stated.opening[1] = value(long_term_debt);
        stated.closing[1] = value(long_term_debt);
        assert_eq!(
            outcomes(stated.rows(), &off_preset(), Some(preset())),
            (
                figure(value_per_share),
                declined("non_positive_value_per_share")
            ),
            "{long_term_debt}"
        );
    }
}

#[test]
fn a_value_of_zero_or_below_is_asked_before_the_close() {
    let mut stated = off_preset_row();
    stated.opening[1] = value("1400");
    stated.closing[1] = value("1400");
    assert_eq!(
        outcomes(stated.rows(), &off_preset(), Some(closing_at("0"))).1,
        declined("non_positive_value_per_share")
    );
}

/// The margin's own conditions are asked only where the price read gave a
/// number, so a negative value with no crossing says only that none was asked.
#[test]
fn the_value_is_not_tested_where_the_price_read_gave_no_number() {
    let mut stated = off_preset_row();
    stated.opening[1] = value("1400");
    stated.closing[1] = value("1400");
    assert_eq!(
        outcomes(stated.rows(), &off_preset(), None),
        (figure("-10"), one(not_asked()))
    );
}

#[test]
fn no_crossing_is_not_asked_with_the_value_beside_it() {
    assert_eq!(margin(None), one(not_asked()));
}

#[test]
fn the_valuation_date_answered_with_an_absence_is_answered_absent() {
    let crossing = crossing(absence(T), vec![traded(E)], listed(&[]));
    assert_eq!(
        margin(Some(crossing.clone())),
        one(Reason::answered_absent(&crossing, T).expect("the answer is an absence"))
    );
}

#[test]
fn the_valuation_date_alone_is_not_covered_and_never_date_not_asked() {
    assert_eq!(
        margin(Some(crossing(traded(T), vec![], listed(&[])))),
        not_covered(T, T, T)
    );
}

#[test]
fn the_split_list_absent_is_splits_absent() {
    let crossing = preset_with(no_list());
    assert_eq!(margin(Some(crossing.clone())), splits_absent(&crossing));
}

#[test]
fn a_range_that_starts_after_the_period_end_is_not_covered() {
    assert_eq!(
        margin(Some(crossing(
            traded(T),
            vec![traded("2025-03-31")],
            listed(&[])
        ))),
        not_covered("2025-03-31", T, T)
    );
}

#[test]
fn a_split_inside_the_span_is_split_within() {
    let crossing = preset_with(listed(&["2025-03-14"]));
    assert_eq!(
        margin(Some(crossing.clone())),
        split_within(&crossing, "2025-03-14", T)
    );
}

#[test]
fn a_split_dated_the_period_end_is_split_within() {
    let crossing = preset_with(listed(&[E]));
    assert_eq!(
        margin(Some(crossing.clone())),
        split_within(&crossing, E, T)
    );
}

#[test]
fn a_split_the_day_before_the_period_end_is_a_quarter() {
    assert_eq!(
        margin(Some(preset_with(listed(&["2024-12-30"])))),
        figure("0.25")
    );
}

#[test]
fn one_price_on_the_period_end_is_a_quarter_until_a_split_is_dated_that_day() {
    assert_eq!(
        margin(Some(crossing(traded(E), vec![], listed(&[])))),
        figure("0.25")
    );

    let split_that_day = crossing(traded(E), vec![], listed(&[E]));
    assert_eq!(
        margin(Some(split_that_day.clone())),
        split_within(&split_that_day, E, E)
    );
}

#[test]
fn a_year_ending_after_every_price_is_not_covered() {
    assert_eq!(
        margin(Some(crossing(
            traded("2024-06-28"),
            vec![traded("2023-12-29")],
            listed(&[])
        ))),
        not_covered("2023-12-29", "2024-06-28", "2024-06-28")
    );
}

#[test]
fn each_date_the_rule_compares_outside_the_grammar_declines() {
    for crossing in [
        crossing(answered(T, "2025-6-30", "60"), vec![traded(E)], listed(&[])),
        crossing(traded(T), vec![answered(E, "20241231", "60")], listed(&[])),
        preset_with(listed(&["2025-02-30"])),
    ] {
        assert_eq!(
            margin(Some(crossing)),
            declined("share_basis_date_not_a_date")
        );
    }
}

#[test]
fn the_split_list_absent_is_read_before_any_date() {
    let crossing = crossing(answered(T, "2025-6-30", "60"), vec![traded(E)], no_list());
    assert_eq!(margin(Some(crossing.clone())), splits_absent(&crossing));
}

#[test]
fn no_date_asked_is_read() {
    assert_eq!(
        margin(Some(crossing(
            answered("2025-6-30", T, "60"),
            vec![traded(E)],
            listed(&[])
        ))),
        figure("0.25")
    );
    assert_eq!(
        margin(Some(crossing(
            traded(T),
            vec![traded(E), absence("20241231")],
            listed(&[])
        ))),
        figure("0.25")
    );
}

#[test]
fn the_earlier_answers_in_either_order_give_the_same_outcome() {
    for earlier in [
        vec![traded(E), traded("2025-03-31")],
        vec![traded("2025-03-31"), traded(E)],
    ] {
        assert_eq!(
            margin(Some(crossing(traded(T), earlier, listed(&[])))),
            figure("0.25")
        );
    }
}

#[test]
fn the_first_split_the_list_holds_is_named_in_each_order() {
    for dates in [["2025-01-15", "2025-03-14"], ["2025-03-14", "2025-01-15"]] {
        let crossing = preset_with(listed(&dates));
        assert_eq!(
            margin(Some(crossing.clone())),
            split_within(&crossing, dates[0], T)
        );
    }
}

#[test]
fn a_close_outside_the_decimal_grammar_declines() {
    assert_eq!(
        margin(Some(closing_at("1e2"))),
        declined("input_not_a_decimal")
    );
}

/// The value's six reasons in read order, then the price read's one.
#[test]
fn the_values_reasons_come_first_and_the_price_reads_follows() {
    let stated = Stated {
        capital_expenditure: unknown(),
        diluted_shares_weighted_average: unknown(),
        ..preset_row()
    };
    let rows = stated.year_and_closing();
    let no_opening = || Reason::no_period(year(), "opening_instant".into());
    let capital_expenditure = Reason::input_unknown(&rows[0], Concept::CapitalExpenditure)
        .expect("capital expenditure is Unknown at the year");
    let diluted_shares = Reason::input_unknown(&rows[0], Concept::DilutedSharesWeightedAverage)
        .expect("the diluted shares are Unknown at the year");
    let of_the_value = vec![
        no_opening(),
        no_opening(),
        no_opening(),
        no_opening(),
        diluted_shares,
    ];
    let mut of_the_margin = of_the_value.clone();
    of_the_margin.push(not_asked());
    assert_eq!(
        outcomes(rows, &Settings::preset(), None),
        (
            absent(capital_expenditure.clone(), of_the_value),
            absent(capital_expenditure, of_the_margin)
        )
    );
}

#[test]
fn a_declined_value_is_carried_into_the_margin_before_the_price_read() {
    let stated = Stated {
        capital_expenditure: value("800"),
        ..preset_row()
    };
    let non_positive = Reason::declined("non_positive_free_cash_flow".into());
    assert_eq!(
        outcomes(stated.rows(), &Settings::preset(), None),
        (
            one(non_positive.clone()),
            absent(non_positive, vec![not_asked()])
        )
    );
}

#[test]
fn a_quarter_is_not_a_year_and_no_read_is_made() {
    let quarter = duration("2024-10-01", E);
    let every_input_unknown = |period| {
        row(
            period,
            &Concept::ALL
                .iter()
                .map(|concept| (*concept, unknown()))
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(
        outcomes_at(
            vec![
                every_input_unknown(quarter.clone()),
                every_input_unknown(instant("2024-09-30")),
                every_input_unknown(instant(E)),
            ],
            &Settings::preset(),
            None,
            &quarter,
        ),
        (declined("not_a_year"), declined("not_a_year"))
    );
}

/// (95 − 57) ÷ 95, the value's net debt carrying no short-term investments.
#[test]
fn a_banks_row_is_a_margin_at_a_price() {
    let bank = short_term_investments_not_applicable(Kind::Bank);
    let mut stated = off_preset_row();
    stated.opening[3] = bank.clone();
    stated.closing[3] = bank;
    assert_eq!(
        outcomes(stated.rows(), &off_preset(), Some(closing_at("57"))),
        (figure("95"), figure("0.4"))
    );
}

#[test]
fn a_start_outside_the_grammar_gives_start_not_a_date_alone() {
    let unreadable = duration("2024-1-01", E);
    let mut rows = preset_row().rows();
    rows[0] = row(
        unreadable.clone(),
        &[
            (Concept::OperatingCashFlow, value("800")),
            (Concept::CapitalExpenditure, value("228")),
            (Concept::DilutedSharesWeightedAverage, value("120")),
        ],
    );
    assert_eq!(
        outcomes_at(rows, &Settings::preset(), Some(preset()), &unreadable),
        (declined("start_not_a_date"), declined("start_not_a_date"))
    );
}

#[test]
fn an_instant_carries_no_margin() {
    let hand_over = handed(preset_row().rows(), &Settings::preset(), Some(preset()));
    for at in [OPENING, E] {
        assert_eq!(outcome_at(&hand_over, MARGIN, &instant(at)), None, "{at}");
    }
}

#[test]
fn the_crossing_moves_no_metric_but_those_that_read_a_price_and_is_handed_on_as_it_came() {
    let others = |hand_over: &HandOver| {
        hand_over
            .results()
            .iter()
            .flat_map(|results| results.metrics())
            .filter(|metric| &*metric.name != MARGIN && !OTHERS_PRICED.contains(&&*metric.name))
            .map(|metric| (metric.name.clone(), metric.outcome.clone()))
            .collect::<Vec<_>>()
    };
    let priced = handed(preset_row().rows(), &Settings::preset(), Some(preset()));
    let unpriced = handed(preset_row().rows(), &Settings::preset(), None);
    assert_eq!(others(&priced), others(&unpriced));
    assert_eq!(priced.prices(), &Prices::Asked { crossing: preset() });
    assert_eq!(unpriced.prices(), &Prices::NotAsked {});
}

#[test]
fn the_premises_are_the_settings_under_the_method_version() {
    let premises = handed(off_preset_row().rows(), &off_preset(), Some(preset()))
        .premises()
        .clone();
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
            ("discounted_cash_flow_discount_rate", "0.1"),
            ("discounted_cash_flow_growth_rate", "0.1"),
            ("discounted_cash_flow_years", "2"),
            ("discounted_cash_flow_terminal_growth_rate", "0"),
            ("dividend_growth_years", "5"),
            ("dividend_discount_required_return", "0.0802"),
            ("dividend_discount_growth_rate", "0.02"),
            ("dividend_discount_base_years", "5"),
            ("relative_dividend_yield_years", "5"),
            ("graham_aaa_bond_yield", "0.08"),
        ]
    );
}

#[test]
fn a_close_at_the_value_is_zero_and_the_lowest_close_is_still_below_one() {
    assert_eq!(margin(Some(closing_at("80"))), figure("0"));
    assert_eq!(margin(Some(closing_at("0.0001"))), figure("0.99999875"));
}

/// The preset row's year, and one before it of the same flows and balances:
/// the close of the day chosen stands over both.
#[test]
fn an_older_years_value_stands_beside_the_price_of_the_day_chosen() {
    let before = duration("2023-01-01", OPENING);
    let mut rows = preset_row().rows();
    rows.push(preset_row().balances("2022-12-31", &preset_row().opening));
    rows.push(row(
        before.clone(),
        &[
            (Concept::OperatingCashFlow, value("800")),
            (Concept::CapitalExpenditure, value("228")),
            (Concept::DilutedSharesWeightedAverage, value("120")),
        ],
    ));
    let prices = crossing(
        traded(T),
        vec![answered(E, E, "50"), answered(OPENING, OPENING, "40")],
        listed(&[]),
    );
    let hand_over = handed(rows, &Settings::preset(), Some(prices));
    for period in [before, year()] {
        let Some(Outcome::Value { figure: value, .. }) = outcome_at(&hand_over, VALUE, &period)
        else {
            panic!("a value at {period:?}");
        };
        let value: f64 = value.parse().expect("a number");
        let Some(Outcome::Value { figure: margin, .. }) = outcome_at(&hand_over, MARGIN, &period)
        else {
            panic!("a margin at {period:?}");
        };
        let margin: f64 = margin.parse().expect("a number");
        assert!((margin - (value - 60.0) / value).abs() < 1e-9, "{period:?}");
    }
}

/// Dividends of 7 a share in each of the years the other estimate averages.
#[test]
fn the_two_margins_of_safety_can_differ_for_one_company() {
    let mut rows = preset_row().rows();
    rows.extend((2020..2024).map(|year| {
        row(
            duration(&format!("{year}-01-01"), &format!("{year}-12-31")),
            &[],
        )
    }));
    let hand_over = handed(rows, &Settings::preset(), Some(preset()));
    let other = outcome_at(&hand_over, "dividend_discount_margin_of_safety", &year());
    assert!(matches!(other, Some(Outcome::Value { .. })), "{other:?}");
    assert_eq!(
        outcome_at(&hand_over, MARGIN, &year()),
        Some(figure("0.25"))
    );
    assert_ne!(other, Some(figure("0.25")));
}

/// What a reader is shown of words that are written, a source's own words
/// between marks with the place they are cited to.
fn shown(words: &Words) -> String {
    let Words::Written(runs) = words else {
        panic!("the words are written");
    };
    runs.iter()
        .map(|run| match run {
            Run::Said(said) | Run::Term { words: said, .. } => said.to_string(),
            Run::Quoted { words, cited, .. } => format!("\"{words}\" ({cited})"),
            Run::Place(place) => format!("{place:?}"),
        })
        .collect()
}

/// The six parts a reader is shown of the metric: its name, what it measures,
/// a high figure, a low one, where it misleads and its source.
fn six() -> [String; 6] {
    let catalogue = catalogue();
    let metric = catalogue
        .metrics
        .iter()
        .find(|metric| metric.name == MARGIN)
        .expect("the catalogue holds the metric");
    [
        &metric.plain_name,
        &metric.measures,
        &metric.high,
        &metric.low,
        &metric.misleads,
        &metric.source,
    ]
    .map(shown)
}

/// `outcome`, a figure of the metric, as a reader is shown it.
fn as_shown(outcome: Outcome) -> String {
    let Outcome::Value { figure, .. } = outcome else {
        panic!("the metric is a figure over the example's amounts, and gave {outcome:?}");
    };
    shorter(&figure, Figure::Metric(MARGIN), catalogue().shown.digits)
        .expect("the catalogue holds the metric")
        .characters()
        .to_string()
}

/// The sentence and the account of the condition named `name`.
fn condition(name: &str) -> [String; 2] {
    let catalogue = catalogue();
    let told = catalogue
        .conditions
        .iter()
        .find(|condition| condition.name == name)
        .expect("the catalogue holds the condition");
    [
        shown(&told.said),
        shown(told.account.as_ref().expect("the condition has an account")),
    ]
}

/// The metrics that ask the condition named `name`, in the catalogue's order.
fn asking(name: &str) -> Vec<&'static str> {
    catalogue()
        .metrics
        .iter()
        .filter(|metric| metric.conditions.iter().any(|asked| asked.name == name))
        .map(|metric| metric.name)
        .collect()
}

/// How the chapter is cited, up to the number of a page.
const CHAPTER: &str = "Damodaran, A., Investment Valuation, 2nd ed., John Wiley and Sons, 2002, \
                       chapter 13, \"Dividend Discount Models\", the author's own copy, \
                       https://pages.stern.nyu.edu/~adamodar/pdfiles/valn2ed/ch13.pdf, 37 pages, \
                       sha256 bf8fbef1797f91f8a8cc24aeb4de12ca0d7e746d7257c946e6e3a37189ef98c1, \
                       page ";

#[test]
fn the_example_shows_the_figure_analyze_gives() {
    let mut stated = preset_row();
    stated.opening = ["0", "1000", "400", "0"].map(value);
    stated.closing = stated.opening.clone();
    let (_, margin) = outcomes(stated.rows(), &Settings::preset(), Some(closing_at("60")));
    let figure = as_shown(margin);
    let [_, measures, ..] = six();
    let expected = format!(
        "brings in $800 of cash, and it spends $228 on equipment. All year it owes $1,000 and \
         holds $400 of cash, with no short-term investments. It has 120 shares, at a price of $60 \
         each. At the settings the tool starts with, its margin of safety is {figure}."
    );
    assert!(measures.ends_with(&expected), "{measures}");
}

#[test]
fn a_high_and_a_low_figure_are_the_authors_account_and_not_advice() {
    let [name, _, high, low, ..] = six();
    assert_eq!(name, "Discounted cash flow margin of safety");
    for part in [&high, &low] {
        for (words, page) in [
            (
                "There are three possible explanations for this deviation. One is that you are \
                 right and the market is wrong",
                "6",
            ),
            (
                "that the market is right and you are wrong or that the difference is too small \
                 to draw any conclusions",
                "6",
            ),
        ] {
            let cited = format!("\"{words}\" ({CHAPTER}{page})");
            assert!(part.contains(&cited), "{cited}: {part}");
        }
        for told in [
            "one author's account, and not advice to buy or sell",
            "The tool gives no level of its own.",
        ] {
            assert!(part.contains(told), "{part}");
        }
    }
    assert!(high.contains("a wide margin over an estimate that is wrong is no safety"));
}

#[test]
fn the_source_says_the_form_is_the_tools_own_and_the_terms_book_is_not_read() {
    let [.., misleads, source] = six();
    for told in [
        "The form is the tool's own",
        "\"The Intelligent Investor\"",
        "That book has not been read for this tool.",
    ] {
        assert!(source.contains(told), "{source}");
    }
    for told in [
        "None of these is a fault of the company.",
        "the value per share is still shown",
    ] {
        assert!(misleads.contains(told), "{misleads}");
    }
}

#[test]
fn the_condition_of_a_value_of_zero_or_below_says_the_value_is_still_shown() {
    let [said, account] = condition("non_positive_value_per_share");
    assert_eq!(asking("non_positive_value_per_share"), [MARGIN]);
    assert_eq!(
        said,
        "The estimate of what one share is worth was zero or below."
    );
    assert!(
        account.ends_with("The value per share is still shown."),
        "{account}"
    );
}

/// Of a margin, a multiple, a yield, a score and a price Graham's rule sets,
/// the words name none; and the past yields read a price at an earlier date.
#[test]
fn the_condition_of_a_close_is_said_so_as_to_hold_for_every_metric_that_asks_it() {
    let asked_by: BTreeSet<_> = asking("non_positive_close").into_iter().collect();
    assert_eq!(
        asked_by,
        OTHERS_PRICED.into_iter().chain([MARGIN]).collect()
    );
    let [said, account] = condition("non_positive_close");
    assert!(
        account.starts_with("This figure, or a part of it,"),
        "{account}"
    );
    for words in [said, account] {
        for of_some_alone in [
            "margin",
            "multiple",
            "yield",
            "score",
            "estimate",
            "divid",
            "day chosen",
            "year",
        ] {
            assert!(!words.contains(of_some_alone), "{words}");
        }
    }
}

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

/// Each term `words` names, by the words that name it and the entry it leads
/// to, in order. A term beside a passage stands as named by the passage.
fn named(words: &Words) -> Vec<(&str, ExplainedBy)> {
    let Words::Written(runs) = words else {
        return Vec::new();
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

/// Holds what each of the six parts of `name` names, and every entry the
/// metric leads to: after those of its parts stand those its `meaning` alone
/// uses.
fn names_its_terms(name: &str, parts: [&[(&str, ExplainedBy)]; 6], every: &[ExplainedBy]) {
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
    assert_eq!(metric.terms_named, every, "{name}");
}

fn a_condition_names_its_terms(
    name: &str,
    [said, account]: [&[(&str, ExplainedBy)]; 2],
    every: &[ExplainedBy],
) {
    let condition = catalogue()
        .conditions
        .into_iter()
        .find(|condition| condition.name == name)
        .expect("the catalogue holds the condition");
    let told = condition.account.as_ref().expect("the account is written");
    assert_eq!(named(&condition.said), said, "{name}");
    assert_eq!(named(told), account, "{name}, its account");
    assert_eq!(condition.terms_named, every, "{name}");
}

#[test]
fn it_names_each_term_it_uses() {
    names_its_terms(
        MARGIN,
        [
            &[],
            &[
                ("share price", Term("share_price")),
                ("share", Term("share")),
                (
                    "discounted cash flow value per share",
                    ExplainedBy::Metric("discounted_cash_flow_value_per_share"),
                ),
                (
                    "short-term investments",
                    ExplainedBy::Concept(Concept::ShortTermInvestments),
                ),
                ("margin of safety", Term("margin_of_safety")),
            ],
            &[
                ("market", Term("market")),
                (PASSAGE, Term("market")),
                (PASSAGE, Term("market")),
                ("margin", Term("margin_of_safety")),
            ],
            &[
                ("market", Term("market")),
                (PASSAGE, Term("market")),
                (PASSAGE, Term("market")),
            ],
            &[
                (
                    "discounted cash flow value per share",
                    ExplainedBy::Metric("discounted_cash_flow_value_per_share"),
                ),
                ("margin", Term("margin_of_safety")),
                ("share price", Term("share_price")),
                ("Shares", Term("share")),
                ("issued", Term("issue")),
                ("bought back", Term("buying_back_shares")),
                (
                    "dividend discount margin of safety",
                    ExplainedBy::Metric("dividend_discount_margin_of_safety"),
                ),
                ("share price", Term("share_price")),
                ("shares", Term("share")),
                ("split", Term("split")),
                ("filings", Term("filing")),
                ("currency", Term("currency")),
                ("per share", Term("share")),
            ],
            &[
                ("Margin of Safety", Term("margin_of_safety")),
                ("value a company", Term("valuation")),
                (
                    "discounted cash flow value per share",
                    ExplainedBy::Metric("discounted_cash_flow_value_per_share"),
                ),
            ],
        ],
        &[
            Term("share_price"),
            Term("share"),
            ExplainedBy::Metric("discounted_cash_flow_value_per_share"),
            ExplainedBy::Concept(Concept::ShortTermInvestments),
            Term("margin_of_safety"),
            Term("market"),
            Term("issue"),
            Term("buying_back_shares"),
            ExplainedBy::Metric("dividend_discount_margin_of_safety"),
            Term("split"),
            Term("filing"),
            Term("currency"),
            Term("valuation"),
            Term("unadjusted_close"),
            Term("valuation_date"),
            Term("free_cash_flow"),
            ExplainedBy::Concept(Concept::OperatingCashFlow),
            ExplainedBy::Concept(Concept::CapitalExpenditure),
            Term("forecast"),
            Term("assumed_growth_rate"),
            ExplainedBy::Setting("discounted_cash_flow_terminal_growth_rate"),
            Term("discounted"),
            ExplainedBy::Setting("discounted_cash_flow_discount_rate"),
            Term("net_debt"),
            Term("instant"),
            ExplainedBy::Concept(Concept::DilutedSharesWeightedAverage),
            Term("weighted_average"),
            Term("preferred_claim"),
            Term("non_controlling_interests"),
        ],
    );
}

#[test]
fn the_condition_of_a_value_of_zero_or_below_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "non_positive_value_per_share",
        [
            &[("share", Term("share"))],
            &[
                ("debt", Term("debt")),
                ("cash flows", Term("cash_flow")),
                ("margin", Term("margin_of_safety")),
                ("per share", Term("share")),
            ],
        ],
        &[
            Term("share"),
            Term("debt"),
            Term("cash_flow"),
            Term("margin_of_safety"),
        ],
    );
}

#[test]
fn the_condition_of_a_close_of_zero_or_below_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "non_positive_close",
        [
            &[("share price", Term("share_price"))],
            &[
                ("share price", Term("share_price")),
                ("share", Term("share")),
            ],
        ],
        &[Term("share_price"), Term("share")],
    );
}
