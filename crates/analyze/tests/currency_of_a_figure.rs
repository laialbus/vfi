//! Which currency a figure per share is in, as a caller asks for it with
//! `currency_at`, and what `places` then makes of its line of years, by
//! `docs/adr/which-currency-a-series-over-years-is-drawn-in.md`.
//!
//! Each figure here is one `analyze` gives over an invented history, and is
//! handed to `places` with the code `currency_at` gives at the row of its own
//! period. The codes `CAD` and `USD` stand for any two currencies.

mod support;

use std::collections::BTreeSet;

use vfi_analyze::catalogue::{Shape, Unit};
use vfi_analyze::settings::ShownDigits;
use vfi_analyze::{
    Codes, Figure, NoSuchMetric, Places, SeriesOf, Settings, Written, analyze, catalogue,
    currency_at, metric_names, places,
};
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    self, Attempt, Attempted, Attempts, Concept, History, Measure, Period, Resolution, Row, Rule,
    SetBy, Silence, SourceTag,
};

const USD: &str = "USD";
const CAD: &str = "CAD";

const CASH_FLOW_VALUE: &str = "discounted_cash_flow_value_per_share";
const DIVIDEND_VALUE: &str = "dividend_discount_value_per_share";
const EARNINGS_POINT: &str = "graham_earnings_buying_point";
const WORKING_CAPITAL_POINT: &str = "graham_working_capital_buying_point";
const THE_FOUR: [&str; 4] = [
    CASH_FLOW_VALUE,
    DIVIDEND_VALUE,
    EARNINGS_POINT,
    WORKING_CAPITAL_POINT,
];

const EARNINGS: Concept = Concept::EarningsPerShareDiluted;
const DIVIDENDS: Concept = Concept::DividendsDeclaredPerShare;

/// As fine as the record's worked cases are drawn.
const STEPS: u32 = 20;

fn year(year: u16) -> Period {
    Period::Duration {
        start: format!("{year}-01-01").into(),
        end: format!("{year}-12-31").into(),
    }
}

fn close(year: u16) -> Period {
    Period::Instant {
        at: format!("{year}-12-31").into(),
    }
}

/// The support's `amount` as read, from one source tag for each of `codes`.
fn read_in(codes: &[&str], amount: &str) -> Resolution {
    let Resolution::Value {
        amount,
        set_by:
            SetBy::Read {
                source_tags,
                filing,
                rule,
                kept_beside,
            },
    } = support::read(amount)
    else {
        unreachable!("the support reads a figure")
    };
    let [tag] = &source_tags[..] else {
        unreachable!("the support reads one tag")
    };
    Resolution::Value {
        amount,
        set_by: SetBy::Read {
            source_tags: codes
                .iter()
                .map(|code| SourceTag {
                    currency: Some((*code).into()),
                    ..tag.clone()
                })
                .collect(),
            filing,
            rule,
            kept_beside,
        },
    }
}

fn asserted(amount: &str) -> Resolution {
    Resolution::Value {
        amount: amount.into(),
        set_by: SetBy::Asserted {
            rule: Rule {
                registry: "1".into(),
                id: "asserted".into(),
            },
            filing: "0000000001-25-000001".into(),
        },
    }
}

fn silent() -> Resolution {
    Resolution::Value {
        amount: "0".into(),
        set_by: SetBy::Silence {
            reading: Silence::Zero,
            registry: "1".into(),
        },
    }
}

fn unknown() -> Resolution {
    Resolution::Unknown {
        attempted: Attempts::in_filings(
            Attempted::in_filing("0000000001-25-000001".into(), Attempt::that_ran(Vec::new())),
            Vec::new(),
        ),
    }
}

/// A row at `period` where each concept `stated` names is as it has it, and
/// every other is unknown.
fn row(period: Period, stated: &[(Concept, Resolution)]) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| {
            stated
                .iter()
                .find(|(concept, _)| *concept == Concept::ALL[at])
                .map_or_else(unknown, |(_, state)| state.clone())
        }),
    )
}

/// `rows` with `concept` in the row at `period` as `state`.
fn with(rows: &[Row], period: &Period, concept: Concept, state: &Resolution) -> Vec<Row> {
    rows.iter()
        .map(|row| {
            support::row_at(
                row.period().clone(),
                std::array::from_fn(|at| {
                    if row.period() == period && Concept::ALL[at] == concept {
                        state.clone()
                    } else {
                        row.of(Concept::ALL[at]).clone()
                    }
                }),
            )
        })
        .collect()
}

fn states_money(row: &Row, concept: Concept) -> bool {
    let of_money = match concept.definition().unit {
        canonical_concepts::Unit::Currency | canonical_concepts::Unit::CurrencyPerShare => true,
        canonical_concepts::Unit::Shares => false,
    };
    of_money && matches!(row.of(concept), Resolution::Value { .. })
}

/// An amount for each concept at which every metric in a currency per share
/// has a figure.
fn amount(concept: Concept) -> &'static str {
    match concept {
        Concept::OperatingCashFlow | Concept::TotalAssets => "100",
        Concept::CapitalExpenditure | Concept::CurrentLiabilities => "20",
        Concept::CurrentAssets => "50",
        Concept::SharesOutstanding | Concept::DilutedSharesWeightedAverage => "10",
        _ => "3",
    }
}

/// Each year from `first` to `last` with the instant it closes at, and the
/// instant the first opens at: every flow over a year and every balance at an
/// instant, each amount of money in the currency `code` names for its year.
/// It holds the concepts of `stated` alone, and every other is unknown.
fn history(
    stated: &[Concept],
    first: u16,
    last: u16,
    code: impl Fn(u16) -> &'static str,
) -> Vec<Row> {
    let stating = |at: u16, period: Period, measure: Measure| {
        let stated: Vec<(Concept, Resolution)> = stated
            .iter()
            .filter(|concept| concept.definition().measure == measure)
            .map(|concept| (*concept, read_in(&[code(at)], amount(*concept))))
            .collect();
        row(period, &stated)
    };
    std::iter::once(stating(first - 1, close(first - 1), Measure::Balance))
        .chain((first..=last).flat_map(|at| {
            [
                stating(at, year(at), Measure::Flow),
                stating(at, close(at), Measure::Balance),
            ]
        }))
        .collect()
}

fn row_at<'row>(rows: &'row [Row], period: &Period) -> &'row Row {
    rows.iter()
        .find(|row| row.period() == period)
        .expect("the history holds the period")
}

fn code_at<'row>(name: &str, rows: &'row [Row], period: &Period) -> Option<&'row str> {
    currency_at(name, row_at(rows, period)).expect("the catalogue holds the metric")
}

/// What analyze hands over of `rows`, under every preset and with no price
/// asked.
fn handed(rows: &[Row]) -> HandOver {
    let history = History::of("0000000001".into(), rows.to_vec());
    analyze(history, None, &Settings::preset()).expect("no crossing names another filer")
}

fn outcome(name: &str, rows: &[Row], period: &Period) -> Outcome {
    outcome_in(&handed(rows), name, period)
}

fn outcome_in(handed: &HandOver, name: &str, period: &Period) -> Outcome {
    handed
        .results()
        .iter()
        .find(|results| results.period() == period)
        .expect("each period the history holds has its results")
        .metrics()
        .iter()
        .find(|metric| *metric.name == *name)
        .expect("the metric is stated at the period")
        .outcome
        .clone()
}

fn figure(name: &str, rows: &[Row], period: &Period) -> Option<String> {
    written(outcome(name, rows, period))
}

fn written(outcome: Outcome) -> Option<String> {
    match outcome {
        Outcome::Value { figure, .. } => Some(figure.into()),
        Outcome::Absent { .. } => None,
    }
}

fn not_in_one_currency() -> Outcome {
    Outcome::Absent {
        reasons: Reasons::of(Reason::declined("not_in_one_currency".into()), Vec::new()),
    }
}

/// The figures of `name` at each of `periods`, each with its own row's code,
/// as `places` hands them back.
fn drawn(name: &str, rows: &[Row], periods: &[Period]) -> Places {
    let handed = handed(rows);
    let figures: Vec<Option<String>> = periods
        .iter()
        .map(|at| written(outcome_in(&handed, name, at)))
        .collect();
    let series: Vec<Option<Written<'_>>> = figures
        .iter()
        .zip(periods)
        .map(|(figure, at)| {
            figure.as_deref().map(|figure| Written {
                figure,
                codes: Codes::One(code_at(name, rows, at)),
            })
        })
        .collect();
    let of = SeriesOf::Figure(Figure::Metric(name));
    places(&series, of, STEPS, ShownDigits::preset()).expect("every figure is analyze's")
}

/// The steps of each year and the one currency of a series that is placed.
fn stands(places: &Places) -> (Vec<Option<u32>>, Option<&str>) {
    let Places::Placed(plot) = places else {
        panic!("the series is not placed: {places:?}");
    };
    let steps = plot
        .places()
        .iter()
        .map(|place| {
            place.as_ref().map(|place| {
                assert!(!place.below());
                place.steps()
            })
        })
        .collect();
    (steps, plot.currency())
}

/// Every metric the catalogue states in a currency per share.
fn per_share() -> Vec<PerShare> {
    catalogue()
        .metrics
        .iter()
        .filter(|metric| metric.unit == Unit::CurrencyPerShare)
        .map(|metric| PerShare {
            name: metric.name,
            stated_at: metric.stated_at,
            inputs: metric.inputs.iter().map(|input| input.concept).collect(),
        })
        .collect()
}

struct PerShare {
    name: &'static str,
    stated_at: Shape,
    inputs: Vec<Concept>,
}

fn at_shape(shape: Shape, at: u16) -> Period {
    match shape {
        Shape::Duration => year(at),
        Shape::Instant => close(at),
    }
}

/// Every amount of money of a history that a metric's figure at `at` was
/// worked out from, or what shows that the figure's code cannot be told from
/// its own row.
///
/// `inputs` are the metric's, `outcome` its outcome at `at` over a history of
/// those alone, and `code` the answer at the row there. An amount is read
/// where the outcome is another once the amount is unknown.
fn told_from_its_own_row(
    inputs: &[Concept],
    at: &Period,
    outcome: impl Fn(&[Row]) -> Outcome,
    code: impl Fn(&[Row]) -> Option<String>,
) -> Result<BTreeSet<(String, &'static str)>, String> {
    for one in [USD, CAD] {
        let rows = history(inputs, 2019, 2024, |_| one);
        if !matches!(outcome(&rows), Outcome::Value { .. }) {
            return Err(format!("no figure at {at:?} over a history in {one}"));
        }
        if code(&rows).as_deref() != Some(one) {
            return Err(format!("{:?} over a history in {one}", code(&rows)));
        }
    }

    let rows = history(inputs, 2019, 2024, |_| USD);
    let whole = outcome(&rows);
    let mut read = BTreeSet::new();
    for row in &rows {
        let period = row.period();
        for concept in Concept::ALL
            .iter()
            .copied()
            .filter(|of| states_money(row, *of))
        {
            if outcome(&with(&rows, period, concept, &unknown())) == whole {
                continue;
            }
            let other = with(&rows, period, concept, &read_in(&[CAD], amount(concept)));
            let stands = matches!(outcome(&other), Outcome::Value { .. });
            if stands && code(&other).as_deref() == Some(USD) {
                return Err(format!(
                    "{} at {period:?} in another currency changes nothing",
                    concept.published_name()
                ));
            }
            let end = match period {
                Period::Duration { end, .. } => end,
                Period::Instant { at } => at,
            };
            read.insert((end.to_string(), concept.published_name()));
        }
    }
    if read.is_empty() {
        return Err("the figure reads no amount of money".into());
    }
    Ok(read)
}

#[test]
fn the_code_of_every_metric_in_a_currency_per_share_is_told_from_its_own_row() {
    let mut met = Vec::new();
    for metric in per_share() {
        let name = metric.name;
        let at = at_shape(metric.stated_at, 2024);
        let read = told_from_its_own_row(
            &metric.inputs,
            &at,
            |rows| outcome(name, rows, &at),
            |rows| code_at(name, rows, &at).map(Into::into),
        )
        .unwrap_or_else(|why| panic!("{name}: {why}"));
        met.push((name, read.len()));
    }
    // That each amount a figure reads was met: a cash flow and a purchase of
    // the year with four balances at each of its two ends; the dividend of
    // each year of the window; the year's earnings; and the two balances.
    for four in [
        (CASH_FLOW_VALUE, 10),
        (DIVIDEND_VALUE, 5),
        (EARNINGS_POINT, 1),
        (WORKING_CAPITAL_POINT, 2),
    ] {
        assert!(met.contains(&four), "{four:?} in {met:?}");
    }
}

/// A metric no catalogue holds: this year's dividend beside the year
/// before's, which it never asks to share a currency. Its code cannot be told
/// from its own row.
#[test]
fn a_metric_whose_code_its_own_row_does_not_tell_is_found_out() {
    let dividend = |rows: &[Row], at: u16| match row_at(rows, &year(at)).of(DIVIDENDS) {
        Resolution::Value { amount, .. } => Some(amount.clone()),
        Resolution::NotApplicable { .. } | Resolution::Unknown { .. } => None,
    };
    let planted = |rows: &[Row]| match (dividend(rows, 2024), dividend(rows, 2023)) {
        (Some(own), Some(before)) => Outcome::Value {
            figure: format!("{own}{before}").into(),
            notes: Notes::none(),
        },
        _ => not_in_one_currency(),
    };
    let by_its_own_row = |rows: &[Row]| code_at(DIVIDEND_VALUE, rows, &year(2024)).map(Into::into);

    let found = told_from_its_own_row(&[DIVIDENDS], &year(2024), planted, by_its_own_row)
        .expect_err("the year before's dividend can be in another currency");
    assert!(found.contains("dividends_declared_per_share"), "{found}");
    assert!(found.contains("2023-12-31"), "{found}");
}

#[test]
fn a_name_the_catalogue_does_not_hold_is_refused_and_never_guessed_at() {
    let rows = history(Concept::ALL, 2024, 2024, |_| USD);
    let row = row_at(&rows, &year(2024));
    for name in [
        "",
        "graham_earnings",
        "Graham_Earnings_Buying_Point",
        "graham_earnings_buying_point ",
        "earnings_per_share_diluted",
    ] {
        assert_eq!(currency_at(name, row), Err(NoSuchMetric), "{name:?}");
    }
    assert_eq!(
        NoSuchMetric.to_string(),
        "the catalogue holds no metric of that name"
    );
    for name in metric_names() {
        assert!(currency_at(name, row).is_ok(), "{name}");
    }
}

#[test]
fn a_row_with_no_amount_that_one_code_holds_answers_none() {
    let answer = |state: Resolution| {
        let rows = [row(year(2024), &[(EARNINGS, state)])];
        code_at(EARNINGS_POINT, &rows, &year(2024)).map(String::from)
    };
    assert_eq!(answer(read_in(&[USD], "2")), Some(USD.into()));
    assert_eq!(answer(read_in(&[USD, USD], "2")), Some(USD.into()));
    assert_eq!(answer(read_in(&["usd"], "2")), Some("usd".into()));
    assert_eq!(answer(read_in(&[USD], "-2")), Some(USD.into()));
    for none in [
        read_in(&[USD, CAD], "2"),
        read_in(&[USD, "usd"], "2"),
        asserted("2"),
        read_in(&[USD], "0.00"),
        silent(),
        unknown(),
    ] {
        assert_eq!(answer(none.clone()), None, "{none:?}");
    }
}

/// Case 1 of "Worked by hand": every year from 2016 to 2021 silent.
#[test]
fn the_value_of_a_company_that_began_to_pay_is_drawn_in_its_own_dividends_currency() {
    let paid = [(2022, "0.20"), (2023, "0.30"), (2024, "0.50")];
    let rows: Vec<Row> = (2016..=2021)
        .map(|at| row(year(at), &[(DIVIDENDS, silent())]))
        .chain(paid.map(|(at, paid)| row(year(at), &[(DIVIDENDS, read_in(&[USD], paid))])))
        .collect();
    let years: Vec<Period> = (2020..=2024).map(year).collect();

    let codes: Vec<Option<&str>> = years
        .iter()
        .map(|at| code_at(DIVIDEND_VALUE, &rows, at))
        .collect();
    assert_eq!(codes, [None, None, Some(USD), Some(USD), Some(USD)]);
    let values: Vec<Option<String>> = years
        .iter()
        .map(|at| {
            figure(DIVIDEND_VALUE, &rows, at).map(|value| {
                let value: f64 = value.parse().expect("a figure is a number");
                format!("{value:.3}")
            })
        })
        .collect();
    assert_eq!(
        values.iter().map(Option::as_deref).collect::<Vec<_>>(),
        [None, None, Some("0.678"), Some("1.694"), Some("3.389")]
    );
    assert_eq!(
        stands(&drawn(DIVIDEND_VALUE, &rows, &years)),
        (vec![None, None, Some(4), Some(10), Some(20)], Some(USD))
    );
}

/// The history of case 5, diluted earnings per share of five years read in
/// USD, with the year `but` names as `state` instead.
fn earning(but: Option<(u16, Resolution)>) -> (Vec<Row>, Vec<Period>) {
    let rows = [
        (2020, "2.00"),
        (2021, "2.50"),
        (2022, "1.25"),
        (2023, "3.00"),
        (2024, "4.00"),
    ]
    .map(|(at, earned)| {
        let state = match &but {
            Some((year, state)) if *year == at => state.clone(),
            _ => read_in(&[USD], earned),
        };
        row(year(at), &[(EARNINGS, state)])
    });
    (rows.into(), (2020..=2024).map(year).collect())
}

/// Case 5 of "Worked by hand".
#[test]
fn the_earnings_buying_point_is_drawn_over_five_years() {
    let (rows, years) = earning(None);
    let points: Vec<Option<String>> = years
        .iter()
        .map(|at| figure(EARNINGS_POINT, &rows, at))
        .collect();
    assert_eq!(
        points.iter().map(Option::as_deref).collect::<Vec<_>>(),
        [
            Some("14"),
            Some("17.5"),
            Some("8.75"),
            Some("21"),
            Some("28")
        ]
    );
    assert_eq!(
        stands(&drawn(EARNINGS_POINT, &rows, &years)),
        (
            vec![Some(10), Some(13), Some(6), Some(15), Some(20)],
            Some(USD)
        )
    );
}

#[test]
fn a_year_of_loss_leaves_a_gap_in_the_earnings_buying_point_and_the_rest_are_drawn() {
    for loss in [read_in(&[USD], "-1.25"), asserted("-1.25")] {
        let (rows, years) = earning(Some((2022, loss)));
        assert_eq!(
            stands(&drawn(EARNINGS_POINT, &rows, &years)),
            (
                vec![Some(10), Some(13), None, Some(15), Some(20)],
                Some(USD)
            )
        );
    }
}

/// The metric asks nothing of currency, so the figure stands; the drawing
/// refuses what the metric does not.
#[test]
fn a_year_whose_earnings_no_one_code_holds_keeps_its_point_and_the_line_is_not_drawn() {
    for state in [asserted("1.25"), read_in(&[USD, CAD], "1.25")] {
        for at in 2020..=2024 {
            let (rows, years) = earning(Some((at, state.clone())));
            assert_eq!(
                figure(EARNINGS_POINT, &rows, &year(at)).as_deref(),
                Some("8.75")
            );
            assert_eq!(code_at(EARNINGS_POINT, &rows, &year(at)), None);
            assert_eq!(
                drawn(EARNINGS_POINT, &rows, &years),
                Places::InMoreThanOneCurrency,
                "{state:?} at {at}"
            );
        }
    }
}

/// Case 6 of "Worked by hand", its first figure.
#[test]
fn the_working_capital_buying_point_is_in_the_currency_of_its_two_balances() {
    let at = close(2024);
    let owing = |liabilities: Resolution| {
        [row(
            close(2024),
            &[
                (Concept::CurrentAssets, read_in(&[USD], "900")),
                (Concept::CurrentLiabilities, liabilities),
                (Concept::SharesOutstanding, read_in(&[USD], "10")),
            ],
        )]
    };
    let rows = owing(read_in(&[USD], "400"));
    let point = figure(WORKING_CAPITAL_POINT, &rows, &at).expect("the point stands");
    assert!(point.starts_with("33.33"), "{point}");
    assert_eq!(code_at(WORKING_CAPITAL_POINT, &rows, &at), Some(USD));

    for unlike in [read_in(&[CAD], "400"), asserted("400")] {
        let rows = owing(unlike);
        assert_eq!(
            outcome(WORKING_CAPITAL_POINT, &rows, &at),
            not_in_one_currency()
        );
        assert_eq!(code_at(WORKING_CAPITAL_POINT, &rows, &at), None);
    }
}

/// Case 6 of "Worked by hand", its second figure.
#[test]
fn the_cash_flow_value_is_in_the_currency_of_its_own_years_cash_flows() {
    let at = year(2024);
    let mut rows = history(Concept::ALL, 2024, 2024, |_| USD);
    for (concept, amount) in [
        (Concept::OperatingCashFlow, "1000"),
        (Concept::CapitalExpenditure, "200"),
    ] {
        rows = with(&rows, &at, concept, &read_in(&[USD], amount));
    }
    assert!(figure(CASH_FLOW_VALUE, &rows, &at).is_some());
    assert_eq!(code_at(CASH_FLOW_VALUE, &rows, &at), Some(USD));

    let one_debt = with(
        &rows,
        &close(2024),
        Concept::LongTermDebt,
        &read_in(&[CAD], "3"),
    );
    assert_eq!(
        outcome(CASH_FLOW_VALUE, &one_debt, &at),
        not_in_one_currency()
    );
}

#[test]
fn each_is_drawn_for_a_company_in_one_currency_and_not_for_one_that_changed_it() {
    let per_share = per_share();
    let held: Vec<&str> = per_share.iter().map(|metric| metric.name).collect();
    assert!(THE_FOUR.iter().all(|name| held.contains(name)), "{held:?}");
    for metric in &per_share {
        let (name, stated_at) = (metric.name, metric.stated_at);
        let periods: Vec<Period> = (2016..=2024).map(|at| at_shape(stated_at, at)).collect();
        for code in [USD, CAD] {
            let rows = history(&metric.inputs, 2010, 2024, |_| code);
            assert_eq!(
                stands(&drawn(name, &rows, &periods)),
                (vec![Some(STEPS); periods.len()], Some(code)),
                "{name}"
            );
        }
        let changed = history(&metric.inputs, 2010, 2024, |at| {
            if at < 2018 { CAD } else { USD }
        });
        assert_eq!(
            drawn(name, &changed, &periods),
            Places::InMoreThanOneCurrency,
            "{name}"
        );
        let since: Vec<Period> = (2018..=2024).map(|at| at_shape(stated_at, at)).collect();
        assert_eq!(
            stands(&drawn(name, &changed, &since)).1,
            Some(USD),
            "{name}"
        );
    }
}
