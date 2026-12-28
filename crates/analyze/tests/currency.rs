//! The currency rules as a caller reaches them: a close stands beside a figure
//! only where every `Value` the figure reads is shown to be in the close's
//! currency, as `docs/adr/which-currency-a-close-may-stand-beside.md` decides;
//! and a metric that reads no price stands only where each group of amounts it
//! joins is in one currency, as
//! `docs/adr/figures-in-two-currencies-without-a-price.md` decides.
//!
//! Every figure, close, code, ticker and filer here is invented. The codes
//! `CAD` and `USD` stand for any two currencies, and nothing here is a real
//! row of a ticker list or a real price.

mod support;

use vfi_analyze::{Settings, analyze};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Prices, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row, Rule, SetBy,
    Silence, SourceTag,
};
use vfi_contracts::fetch_analyze::{
    self, Answer, CloseCurrency, Crossing, SplitFactor, Splits, Unstated,
};

const CIK: &str = "0000000001";

const USD: &str = "USD";

const CAD: &str = "CAD";

const EARNINGS: Concept = Concept::EarningsPerShareDiluted;

const DIVIDENDS: Concept = Concept::DividendsDeclaredPerShare;

/// Every metric the record lists as setting a close beside a figure.
const PRICE_METRICS: [&str; 14] = [
    "price_to_earnings_per_share",
    "price_to_common_book",
    "price_to_sales",
    "price_to_free_cash_flow",
    "enterprise_value_to_ebit",
    "enterprise_value_to_ebitda",
    "altman_market_value_of_equity_to_total_liabilities",
    "altman_z_score",
    "dividend_yield_per_share",
    "discounted_cash_flow_margin_of_safety",
    "dividend_discount_margin_of_safety",
    "price_to_graham_earnings_buying_point",
    "price_to_graham_working_capital_buying_point",
    "relative_dividend_yield_per_share",
];

fn year(year: u16) -> Period {
    Period::Duration {
        start: format!("{year}-01-01").into(),
        end: format!("{year}-12-31").into(),
    }
}

fn year_end(year: u16) -> Period {
    Period::Instant {
        at: format!("{year}-12-31").into(),
    }
}

/// `amount`, read from one fact stated in `code`: the support's figure, read
/// in another currency where `code` names one.
fn read_in(code: &str, amount: &str) -> Resolution {
    let Resolution::Value {
        amount,
        set_by:
            SetBy::Read {
                source_tags,
                filing,
                rule,
                ..
            },
    } = support::read(amount)
    else {
        unreachable!("the support reads a figure")
    };
    Resolution::Value {
        amount,
        set_by: SetBy::Read {
            source_tags: source_tags
                .into_iter()
                .map(|tag| SourceTag {
                    currency: Some(code.into()),
                    ..tag
                })
                .collect(),
            filing,
            rule,
            kept_beside: Vec::new(),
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

fn silence_zero() -> Resolution {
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

/// The amount each concept states in every row here: each price metric is a
/// figure at it, each condition a price metric asks passes, and total assets
/// are above current liabilities, so capital employed is above zero.
fn amount(concept: Concept) -> &'static str {
    match concept {
        Concept::TotalAssets => "70",
        Concept::EarningsPerShareDiluted => "3.00",
        Concept::DividendsDeclaredPerShare => "0.90",
        Concept::OperatingCashFlow => "100",
        Concept::CapitalExpenditure => "20",
        Concept::CurrentAssets => "50",
        Concept::CurrentLiabilities => "20",
        Concept::ShareholdersEquity => "300",
        Concept::PreferredEquity => "10",
        Concept::PreferredDividends | Concept::IncomeTaxExpense => "2",
        Concept::SharesOutstanding | Concept::DilutedSharesWeightedAverage => "10",
        _ => "7",
    }
}

/// A row at `period`, every concept stating its [`amount`] read in `code`,
/// except `concept`, which is `state`.
fn row_but(period: Period, code: &str, concept: Concept, state: Resolution) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| {
            if Concept::ALL[at] == concept {
                state.clone()
            } else {
                read_in(code, amount(Concept::ALL[at]))
            }
        }),
    )
}

/// A row at `period`, every concept stating its [`amount`] read in `code`.
fn row(period: Period, code: &str) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| read_in(code, amount(Concept::ALL[at]))),
    )
}

/// Each year from `first` to `last` and the instant it closes at, beside the
/// instant the first opens at, each in the currency `code` names for its
/// year.
fn history(first: u16, last: u16, code: impl Fn(u16) -> &'static str) -> Vec<Row> {
    std::iter::once(row(year_end(first - 1), code(first)))
        .chain((first..=last).flat_map(|at| [row(year(at), code(at)), row(year_end(at), code(at))]))
        .collect()
}

fn answered(date: &str, close: &str) -> Answer {
    Answer::Price {
        date_asked: date.into(),
        trading_date: date.into(),
        close: close.into(),
        retrieved_from: "https://example.invalid/prices".into(),
    }
}

/// A crossing closing at 45.00 at `valuation` and at every year end from
/// `first` to `last`, with no split, its closes in `currency`.
fn crossing(valuation: &str, first: u16, last: u16, currency: CloseCurrency) -> Crossing {
    Crossing {
        cik: CIK.into(),
        ticker: "VFI".into(),
        at_valuation_date: answered(valuation, "45.00"),
        at_earlier_dates: (first..=last)
            .map(|at| answered(&format!("{at}-12-31"), "45.00"))
            .collect(),
        splits: Splits::Listed {
            factors: Vec::new(),
        },
        close_currency: currency,
    }
}

/// The valuation date beside the single year 2024.
const VALUATION: &str = "2025-06-30";

/// The single year 2024 and its two instants, every figure in `code`.
fn one_year(code: &'static str) -> Vec<Row> {
    history(2024, 2024, move |_| code)
}

/// [`one_year`] with `concept` at the year as `state`.
fn one_year_but(code: &'static str, concept: Concept, state: Resolution) -> Vec<Row> {
    vec![
        row(year_end(2023), code),
        row_but(year(2024), code, concept, state),
        row(year_end(2024), code),
    ]
}

fn closing_in_usd() -> Crossing {
    crossing(VALUATION, 2023, 2024, support::close_currency())
}

fn handed(rows: Vec<Row>, prices: Option<Crossing>) -> HandOver {
    analyze(History::of(CIK.into(), rows), prices, &Settings::preset())
        .expect("every crossing here names the history's filer")
}

/// `name`'s outcome at `period`, or none where it is not stated there.
fn outcome(hand_over: &HandOver, name: &str, period: &Period) -> Option<Outcome> {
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

fn at(hand_over: &HandOver, name: &str, period: &Period) -> Outcome {
    outcome(hand_over, name, period).expect("the metric is stated at the period")
}

fn figure(characters: &str) -> Outcome {
    Outcome::Value {
        figure: characters.into(),
        notes: Notes::none(),
    }
}

fn absent(reasons: Vec<Reason>) -> Outcome {
    let mut reasons = reasons.into_iter();
    Outcome::Absent {
        reasons: Reasons::of(
            reasons.next().expect("an absence has a reason"),
            reasons.collect(),
        ),
    }
}

/// The row of `rows` at `period`.
fn row_at<'a>(rows: &'a [Row], period: &Period) -> &'a Row {
    rows.iter()
        .find(|row| row.period() == period)
        .expect("the history holds the period")
}

fn differs(crossing: &Crossing, row: &Row, concept: Concept) -> Reason {
    Reason::currency_differs(crossing, row, concept).expect("the figure is in another currency")
}

fn not_in_one_currency() -> Reason {
    Reason::declined("not_in_one_currency".into())
}

fn close_unstated(crossing: &Crossing) -> Reason {
    Reason::close_currency_unstated(crossing).expect("the crossing states no currency")
}

/// The record's example: diluted earnings per share of 3.00 and a dividend of
/// 0.90 in one currency, a close of 45.00 in another. In one currency the two
/// are 15 and 0.02.
#[test]
fn the_records_example_is_absent_at_price_earnings_and_yield_and_its_margins_stand() {
    let prices = closing_in_usd();
    let in_usd = handed(one_year(USD), Some(prices.clone()));
    assert_eq!(
        at(&in_usd, "price_to_earnings_per_share", &year(2024)),
        figure("15")
    );
    assert_eq!(
        at(&in_usd, "dividend_yield_per_share", &year(2024)),
        figure("0.02")
    );

    let rows = one_year(CAD);
    let filed = row_at(&rows, &year(2024)).clone();
    let priced = handed(rows.clone(), Some(prices.clone()));
    assert_eq!(
        at(&priced, "price_to_earnings_per_share", &year(2024)),
        absent(vec![differs(&prices, &filed, EARNINGS)])
    );
    assert_eq!(
        at(&priced, "dividend_yield_per_share", &year(2024)),
        absent(vec![differs(&prices, &filed, DIVIDENDS)])
    );

    let unpriced = handed(rows, None);
    for margin in ["gross_margin", "operating_margin", "net_margin"] {
        let stands = at(&unpriced, margin, &year(2024));
        assert!(matches!(stands, Outcome::Value { .. }), "{margin}");
        assert_eq!(at(&priced, margin, &year(2024)), stands, "{margin}");
    }
}

/// Example Resources: 2021 to 2023 in one currency and from 2024 in the
/// close's, its history running to 2029 and its close at 2030-06-28.
#[test]
fn a_history_in_two_currencies_is_absent_only_where_a_close_meets_the_other() {
    let rows = history(2021, 2029, |at| if at <= 2023 { CAD } else { USD });
    let prices = crossing("2030-06-28", 2020, 2029, support::close_currency());
    let priced = handed(rows.clone(), Some(prices.clone()));

    assert_eq!(
        at(&priced, "price_to_earnings_per_share", &year(2029)),
        figure("15")
    );
    assert_eq!(
        at(&priced, "price_to_earnings_per_share", &year(2022)),
        absent(vec![differs(&prices, row_at(&rows, &year(2022)), EARNINGS)])
    );

    assert_eq!(
        at(&priced, "relative_dividend_yield_per_share", &year(2029)),
        figure("1")
    );
    // At 2027 the series walks 2026, 2025, 2024, 2023 and then 2022.
    assert_eq!(
        at(&priced, "relative_dividend_yield_per_share", &year(2027)),
        absent(vec![
            differs(&prices, row_at(&rows, &year(2023)), DIVIDENDS),
            differs(&prices, row_at(&rows, &year(2022)), DIVIDENDS),
        ])
    );

    // The rate at 2026 sets a dividend of 2026 over one of 2021, in two
    // currencies, and no price stands beside either.
    assert_eq!(
        at(&priced, "dividend_growth_rate", &year(2026)),
        absent(vec![not_in_one_currency()])
    );
}

#[test]
fn a_zero_passes_however_it_was_set() {
    for zero in [silence_zero(), asserted("0"), read_in(CAD, "0")] {
        let hand_over = handed(
            one_year_but(USD, DIVIDENDS, zero.clone()),
            Some(closing_in_usd()),
        );
        assert_eq!(
            at(&hand_over, "dividend_yield_per_share", &year(2024)),
            figure("0"),
            "{zero:?}"
        );
    }
}

#[test]
fn an_asserted_figure_other_than_zero_is_currency_unstated() {
    let rows = one_year_but(USD, EARNINGS, asserted("3"));
    let hand_over = handed(rows.clone(), Some(closing_in_usd()));
    assert_eq!(
        at(&hand_over, "price_to_earnings_per_share", &year(2024)),
        absent(vec![
            Reason::currency_unstated(row_at(&rows, &year(2024)), EARNINGS)
                .expect("the figure was asserted")
        ])
    );
}

/// Every reason the metric gives in the currency rule's name.
fn currency_reasons(outcome: &Outcome) -> Vec<Reason> {
    match outcome {
        Outcome::Value { .. } => Vec::new(),
        Outcome::Absent { reasons } => reasons
            .each()
            .filter(|reason| matches!(reason.names(), Names::CurrencyUnproven { .. }))
            .cloned()
            .collect(),
    }
}

#[test]
fn a_close_whose_currency_is_unstated_gives_its_reason_once_at_each_metric() {
    for reason in [Unstated::NoRow {}, Unstated::RowsDisagree {}] {
        let prices = crossing("2030-06-28", 2020, 2029, CloseCurrency::Unstated { reason });
        let hand_over = handed(history(2021, 2029, |_| USD), Some(prices.clone()));
        for name in [
            "price_to_earnings_per_share",
            "relative_dividend_yield_per_share",
        ] {
            assert_eq!(
                at(&hand_over, name, &year(2029)),
                absent(vec![close_unstated(&prices)]),
                "{name}"
            );
        }
    }
}

#[test]
fn a_close_whose_currency_is_unstated_is_named_where_every_amount_is_zero() {
    let prices = crossing(
        VALUATION,
        2023,
        2024,
        CloseCurrency::Unstated {
            reason: Unstated::NoRow {},
        },
    );
    let hand_over = handed(
        one_year_but(USD, DIVIDENDS, silence_zero()),
        Some(prices.clone()),
    );
    assert_eq!(
        at(&hand_over, "dividend_yield_per_share", &year(2024)),
        absent(vec![close_unstated(&prices)])
    );
}

#[test]
fn another_currency_with_no_price_is_no_price_alone() {
    let unanswered = Crossing {
        at_valuation_date: Answer::Absence {
            date_asked: VALUATION.into(),
            reason: fetch_analyze::Reason::NoClose {},
        },
        ..closing_in_usd()
    };
    let hand_over = handed(one_year(CAD), Some(unanswered.clone()));
    assert_eq!(
        at(&hand_over, "price_to_earnings_per_share", &year(2024)),
        absent(vec![
            Reason::answered_absent(&unanswered, VALUATION)
                .expect("the valuation date's answer is an absence")
        ])
    );

    let hand_over = handed(one_year(CAD), None);
    assert_eq!(
        at(&hand_over, "price_to_earnings_per_share", &year(2024)),
        absent(vec![
            Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked")
        ])
    );
}

#[test]
fn a_split_and_another_currency_give_both_reasons_the_currency_first() {
    let split = SplitFactor {
        date: "2025-03-14".into(),
        factor: "4.0".into(),
    };
    let prices = Crossing {
        splits: Splits::Listed {
            factors: vec![split.clone()],
        },
        ..closing_in_usd()
    };
    let rows = one_year(CAD);
    let hand_over = handed(rows.clone(), Some(prices.clone()));
    assert_eq!(
        at(&hand_over, "price_to_earnings_per_share", &year(2024)),
        absent(vec![
            differs(&prices, row_at(&rows, &year(2024)), EARNINGS),
            Reason::split_within(&prices, &split, "2024-12-31".into(), VALUATION.into())
                .expect("the split is one the list holds"),
        ])
    );

    // The reads' reasons come first, then the currency's, then the price
    // read's.
    let rows = one_year_but(CAD, Concept::OperatingCashFlow, unknown());
    let filed = row_at(&rows, &year(2024));
    let hand_over = handed(rows.clone(), Some(prices.clone()));
    assert_eq!(
        at(&hand_over, "price_to_free_cash_flow", &year(2024)),
        absent(vec![
            Reason::input_unknown(filed, Concept::OperatingCashFlow)
                .expect("the figure is Unknown"),
            differs(&prices, filed, Concept::CapitalExpenditure),
            Reason::split_within(&prices, &split, "2024-12-31".into(), VALUATION.into())
                .expect("the split is one the list holds"),
        ])
    );
}

/// Each metric that averages net debt over the year's two instants, the
/// discounted cash flow's margin of safety among them, with short-term debt
/// in another currency at one instant and in the close's at the other. The
/// margin's value joins the two instants, so its own reason comes first.
#[test]
fn an_averaged_balance_in_another_currency_is_named_at_its_instant() {
    for instant in [year_end(2023), year_end(2024)] {
        let rows: Vec<Row> = [year_end(2023), year(2024), year_end(2024)]
            .into_iter()
            .map(|period| {
                if period == instant {
                    row_but(
                        period,
                        USD,
                        Concept::ShortTermDebt,
                        read_in(CAD, amount(Concept::ShortTermDebt)),
                    )
                } else {
                    row(period, USD)
                }
            })
            .collect();
        let prices = closing_in_usd();
        let hand_over = handed(rows.clone(), Some(prices.clone()));
        let differs_at_instant = differs(&prices, row_at(&rows, &instant), Concept::ShortTermDebt);
        for (name, reasons) in [
            ("enterprise_value_to_ebit", vec![differs_at_instant.clone()]),
            (
                "enterprise_value_to_ebitda",
                vec![differs_at_instant.clone()],
            ),
            (
                "discounted_cash_flow_margin_of_safety",
                vec![not_in_one_currency(), differs_at_instant.clone()],
            ),
        ] {
            assert_eq!(
                at(&hand_over, name, &year(2024)),
                absent(reasons),
                "{name} at {instant:?}"
            );
        }
    }
}

/// The dividend discount value reads five years' dividends at the preset, and
/// its margin of safety sets each of them beside the close: at 2025 the
/// window holds 2021, and at 2026 it does not. At 2025 the window is in two
/// currencies, so the value's own reason comes before the close's.
#[test]
fn every_dividend_behind_the_dividend_discount_value_is_asked() {
    let rows = history(2020, 2026, |at| if at == 2021 { CAD } else { USD });
    let prices = crossing("2027-06-30", 2019, 2026, support::close_currency());
    let hand_over = handed(rows.clone(), Some(prices.clone()));
    assert_eq!(
        at(
            &hand_over,
            "dividend_discount_margin_of_safety",
            &year(2025)
        ),
        absent(vec![
            not_in_one_currency(),
            differs(&prices, row_at(&rows, &year(2021)), DIVIDENDS)
        ])
    );
    assert!(matches!(
        at(
            &hand_over,
            "dividend_discount_margin_of_safety",
            &year(2026)
        ),
        Outcome::Value { .. }
    ));
}

#[test]
fn an_input_that_is_no_value_gives_its_own_reason_and_no_currency_reason() {
    let rows = one_year_but(CAD, EARNINGS, unknown());
    let hand_over = handed(rows.clone(), Some(closing_in_usd()));
    assert_eq!(
        at(&hand_over, "price_to_earnings_per_share", &year(2024)),
        absent(vec![
            Reason::input_unknown(row_at(&rows, &year(2024)), EARNINGS)
                .expect("the figure is Unknown")
        ])
    );

    let rows = one_year_but(CAD, EARNINGS, read_in(CAD, "3e0"));
    let hand_over = handed(rows, Some(closing_in_usd()));
    assert_eq!(
        at(&hand_over, "price_to_earnings_per_share", &year(2024)),
        absent(vec![Reason::declined("input_not_a_decimal".into())])
    );
}

/// The whole catalogue, for a filer reporting wholly in another currency:
/// each metric the record lists is absent with a currency reason wherever it
/// is stated, and every other metric gives what it gives with no crossing. A
/// metric that sets a close beside a figure and is not listed turns this red.
#[test]
fn every_price_metric_and_no_other_meets_the_rule() {
    let prices = crossing("2030-06-28", 2020, 2029, support::close_currency());
    let in_usd = handed(history(2021, 2029, |_| USD), Some(prices.clone()));
    let priced = handed(history(2021, 2029, |_| CAD), Some(prices));
    let unpriced = handed(history(2021, 2029, |_| CAD), None);

    for name in PRICE_METRICS {
        let latest = [year(2029), year_end(2029)]
            .into_iter()
            .find_map(|period| outcome(&in_usd, name, &period))
            .expect("every listed metric is stated at a year or an instant");
        assert!(
            matches!(latest, Outcome::Value { .. }),
            "{name}: {latest:?}"
        );
    }

    let mut counted = 0;
    for results in priced.results() {
        for metric in results.metrics() {
            if PRICE_METRICS.contains(&&*metric.name) {
                counted += 1;
                assert!(
                    !currency_reasons(&metric.outcome).is_empty(),
                    "{} at {:?}: {:?}",
                    metric.name,
                    results.period(),
                    metric.outcome
                );
            } else {
                assert_eq!(
                    Some(metric.outcome.clone()),
                    outcome(&unpriced, &metric.name, results.period()),
                    "{} at {:?}",
                    metric.name,
                    results.period()
                );
            }
        }
    }
    assert!(counted > 0);
}

const GROWTH_RATE: &str = "dividend_growth_rate";

const DIVIDEND_DISCOUNT_VALUE: &str = "dividend_discount_value_per_share";

const DIVIDEND_DISCOUNT_MARGIN: &str = "dividend_discount_margin_of_safety";

const DIVIDEND_INCREASES: &str = "dividend_per_share_increase_years";

const EARNINGS_INCREASES: &str = "earnings_per_share_increase_years";

/// The amount `concept` states in the year `at` of a [`rising`] history: a
/// dividend and diluted earnings per share above the year before's, and every
/// other concept its [`amount`].
fn rising_amount(concept: Concept, at: u16) -> String {
    if concept == DIVIDENDS {
        format!("0.{}", at - 1950)
    } else if concept == EARNINGS {
        format!("{}.00", at - 2000)
    } else {
        amount(concept).into()
    }
}

/// A row at `period`, of the year `at`, every concept stating its
/// [`rising_amount`] read in `code`.
fn rising_row(period: Period, at: u16, code: &str) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|of| read_in(code, &rising_amount(Concept::ALL[of], at))),
    )
}

/// Each year from `first` to `last`, its flows in the code `flows` names for
/// it, and the instant it closes at, beside the instant the first opens at,
/// each balance in the code `balances` names for its year.
fn rising(
    first: u16,
    last: u16,
    flows: impl Fn(u16) -> &'static str,
    balances: impl Fn(u16) -> &'static str,
) -> Vec<Row> {
    std::iter::once(rising_row(
        year_end(first - 1),
        first - 1,
        balances(first - 1),
    ))
    .chain((first..=last).flat_map(|at| {
        [
            rising_row(year(at), at, flows(at)),
            rising_row(year_end(at), at, balances(at)),
        ]
    }))
    .collect()
}

/// `rows` with the dividend at the year `at` as `state`.
fn with_dividend(rows: Vec<Row>, at: u16, state: Resolution) -> Vec<Row> {
    rows.into_iter()
        .map(|row| {
            if *row.period() == year(at) {
                support::row_at(
                    year(at),
                    std::array::from_fn(|of| {
                        if Concept::ALL[of] == DIVIDENDS {
                            state.clone()
                        } else {
                            row.of(Concept::ALL[of]).clone()
                        }
                    }),
                )
            } else {
                row
            }
        })
        .collect()
}

/// `amount`, read from two facts, one stated in each of the two codes.
fn read_in_both(amount: &str) -> Resolution {
    let Resolution::Value {
        amount,
        set_by:
            SetBy::Read {
                source_tags,
                filing,
                rule,
                ..
            },
    } = read_in(USD, amount)
    else {
        unreachable!("the support reads a figure")
    };
    Resolution::Value {
        amount,
        set_by: SetBy::Read {
            source_tags: source_tags
                .into_iter()
                .flat_map(|tag| {
                    [
                        tag.clone(),
                        SourceTag {
                            currency: Some(CAD.into()),
                            ..tag
                        },
                    ]
                })
                .collect(),
            filing,
            rule,
            kept_beside: Vec::new(),
        },
    }
}

/// The years 2019 to 2024, every figure in US dollars.
fn six_years_in_usd() -> Vec<Row> {
    rising(2019, 2024, |_| USD, |_| USD)
}

/// The growth rate at 2024, over the preset's five years: 2024 over 2019.
fn rate_at_2024(rows: Vec<Row>) -> Outcome {
    at(&handed(rows, None), GROWTH_RATE, &year(2024))
}

/// Example Maple Ltd, invented: its flows in Canadian dollars to 2021 and in
/// US dollars from 2022, its balances in Canadian dollars to 2022-12-31 and in
/// US dollars from 2023-12-31, its history from 2009 to 2034.
fn maple() -> Vec<Row> {
    rising(
        2009,
        2034,
        |at| if at <= 2021 { CAD } else { USD },
        |at| if at <= 2022 { CAD } else { USD },
    )
}

/// Example Maple beside a close at 2035-06-29 and at every year end from 2008
/// to 2034, in `code`.
fn maple_beside(code: &str) -> HandOver {
    let currency = CloseCurrency::Stated {
        code: code.into(),
        retrieved_from: "https://example.invalid/tickers.zip".into(),
    };
    handed(maple(), Some(crossing("2035-06-29", 2008, 2034, currency)))
}

fn stands(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Value { .. })
}

/// Each metric that joins years is absent over the years the record works out,
/// with `not_in_one_currency` alone, and stands at the year before and after.
#[test]
fn example_maple_is_absent_over_each_metrics_span_and_stands_either_side() {
    let unpriced = handed(maple(), None);
    for (name, first, last) in [
        (GROWTH_RATE, 2022, 2026),
        (DIVIDEND_DISCOUNT_VALUE, 2022, 2025),
        (DIVIDEND_INCREASES, 2022, 2033),
        (EARNINGS_INCREASES, 2022, 2033),
    ] {
        for blank in first..=last {
            assert_eq!(
                at(&unpriced, name, &year(blank)),
                absent(vec![not_in_one_currency()]),
                "{name} at {blank}"
            );
        }
        for either_side in [first - 1, last + 1] {
            let outcome = at(&unpriced, name, &year(either_side));
            assert!(stands(&outcome), "{name} at {either_side}: {outcome:?}");
        }
    }
}

/// The margin carries the value's reason, before the close's reasons for each
/// Canadian dollar dividend in the window, and stands either side beside a
/// close in the window's own currency.
#[test]
fn example_maples_dividend_discount_margin_carries_the_values_reason_first() {
    let rows = maple();
    let beside_usd = maple_beside(USD);
    let Prices::Asked { crossing: usd } = beside_usd.prices() else {
        unreachable!("a crossing was handed")
    };
    for blank in 2022..=2025 {
        let closes_reasons = (blank - 4..=2021)
            .rev()
            .map(|cad| differs(usd, row_at(&rows, &year(cad)), DIVIDENDS));
        assert_eq!(
            at(&beside_usd, DIVIDEND_DISCOUNT_MARGIN, &year(blank)),
            absent(
                std::iter::once(not_in_one_currency())
                    .chain(closes_reasons)
                    .collect()
            ),
            "{blank}"
        );
    }
    let after = at(&beside_usd, DIVIDEND_DISCOUNT_MARGIN, &year(2026));
    assert!(stands(&after), "{after:?}");
    let before = at(&maple_beside(CAD), DIVIDEND_DISCOUNT_MARGIN, &year(2021));
    assert!(stands(&before), "{before:?}");
}

/// The streak reads each year's dividend for its sign alone, so it joins
/// nothing and gives what it gives in one currency, at every year whose ten
/// the history holds.
#[test]
fn example_maples_streak_is_what_it_is_in_one_currency() {
    let maple = handed(maple(), None);
    let in_usd = handed(rising(2009, 2034, |_| USD, |_| USD), None);
    for at_year in 2018..=2034 {
        let streak = at(&maple, "dividend_streak", &year(at_year));
        assert!(stands(&streak), "{at_year}: {streak:?}");
        assert_eq!(
            streak,
            at(&in_usd, "dividend_streak", &year(at_year)),
            "{at_year}"
        );
    }
}

#[test]
fn a_zero_at_either_end_of_the_growth_rate_passes_in_any_code() {
    for zero in [silence_zero(), asserted("0"), read_in(CAD, "0")] {
        assert_eq!(
            rate_at_2024(with_dividend(six_years_in_usd(), 2024, zero.clone())),
            figure("-1"),
            "{zero:?}"
        );
        assert_eq!(
            rate_at_2024(with_dividend(six_years_in_usd(), 2019, zero.clone())),
            absent(vec![Reason::declined(
                "zero_base_year_dividends_declared_per_share".into()
            )]),
            "{zero:?}"
        );
    }
}

#[test]
fn an_end_of_the_growth_rate_asserted_other_than_zero_fails() {
    for end in [2019, 2024] {
        let amount = rising_amount(DIVIDENDS, end);
        assert_eq!(
            rate_at_2024(with_dividend(six_years_in_usd(), end, asserted(&amount))),
            absent(vec![not_in_one_currency()]),
            "{end}"
        );
    }
}

#[test]
fn an_end_of_the_growth_rate_read_from_tags_of_two_codes_fails() {
    for end in [2019, 2024] {
        let amount = rising_amount(DIVIDENDS, end);
        assert_eq!(
            rate_at_2024(with_dividend(
                six_years_in_usd(),
                end,
                read_in_both(&amount)
            )),
            absent(vec![not_in_one_currency()]),
            "{end}"
        );
    }
}

/// A negative base year in the other code fails the rule, which is asked
/// before the rate's own conditions.
#[test]
fn the_rule_is_asked_before_the_growth_rates_own_conditions() {
    let negative = with_dividend(six_years_in_usd(), 2019, read_in(CAD, "-0.01"));
    assert_eq!(rate_at_2024(negative), absent(vec![not_in_one_currency()]));
    let negative = with_dividend(six_years_in_usd(), 2019, read_in(USD, "-0.01"));
    assert_eq!(
        rate_at_2024(negative),
        absent(vec![Reason::declined(
            "negative_dividends_declared_per_share".into()
        )])
    );
}

/// Every year between the two ends is found and none is read, so none is in
/// the rate's group; either end in the other code is.
#[test]
fn a_year_between_the_two_ends_in_another_code_leaves_the_rate_unchanged() {
    let rate = rate_at_2024(six_years_in_usd());
    assert!(stands(&rate), "{rate:?}");
    for between in 2020..=2023 {
        let in_cad = read_in(CAD, &rising_amount(DIVIDENDS, between));
        assert_eq!(
            rate_at_2024(with_dividend(six_years_in_usd(), between, in_cad)),
            rate,
            "{between}"
        );
    }
    for end in [2019, 2024] {
        let in_cad = read_in(CAD, &rising_amount(DIVIDENDS, end));
        assert_eq!(
            rate_at_2024(with_dividend(six_years_in_usd(), end, in_cad)),
            absent(vec![not_in_one_currency()]),
            "{end}"
        );
    }
}

/// A history in one currency, whichever, gives every metric the figure it
/// gives in another, and the margin does too beside a close in its own.
#[test]
fn a_history_wholly_in_another_currency_gives_the_figures_it_gives_in_the_first() {
    let in_usd = rising(2009, 2034, |_| USD, |_| USD);
    let in_cad = rising(2009, 2034, |_| CAD, |_| CAD);
    let unpriced_usd = handed(in_usd.clone(), None);
    assert_eq!(
        handed(in_cad.clone(), None).results(),
        unpriced_usd.results()
    );
    for name in [
        GROWTH_RATE,
        DIVIDEND_DISCOUNT_VALUE,
        DIVIDEND_INCREASES,
        EARNINGS_INCREASES,
    ] {
        let latest = at(&unpriced_usd, name, &year(2034));
        assert!(stands(&latest), "{name}: {latest:?}");
    }

    let beside = |rows: Vec<Row>, code: &str| {
        let currency = CloseCurrency::Stated {
            code: code.into(),
            retrieved_from: "https://example.invalid/tickers.zip".into(),
        };
        handed(rows, Some(crossing("2035-06-29", 2008, 2034, currency)))
    };
    let margin = at(&beside(in_usd, USD), DIVIDEND_DISCOUNT_MARGIN, &year(2034));
    assert!(stands(&margin), "{margin:?}");
    assert_eq!(
        at(&beside(in_cad, CAD), DIVIDEND_DISCOUNT_MARGIN, &year(2034)),
        margin
    );
}

/// Where a metric of [`ONE_PERIOD`], [`TWO_INSTANTS`] or [`PIOTROSKI`] is
/// stated, or reads an amount: at the year 2024, or at the instant it opens
/// or closes at; or at the year before, 2023, or the instant that opens at.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum At {
    Year,
    Open,
    Close,
    Before,
    OpenBefore,
}

impl At {
    fn period(self) -> Period {
        match self {
            At::Year => year(2024),
            At::Open => year_end(2023),
            At::Close => year_end(2024),
            At::Before => year(2023),
            At::OpenBefore => year_end(2022),
        }
    }
}

/// Each metric the record's table numbers 1 to 14, 47 to 49 and 56, where it
/// is stated, and its one group as the table gives it: each amount, and where
/// it is read. Graham's count of shares is in no group, since it has no
/// currency.
const ONE_PERIOD: &[(&str, At, &[(Concept, At)])] = &[
    (
        "gross_margin",
        At::Year,
        &[
            (Concept::GrossProfit, At::Year),
            (Concept::Revenue, At::Year),
        ],
    ),
    (
        "operating_margin",
        At::Year,
        &[
            (Concept::OperatingIncome, At::Year),
            (Concept::Revenue, At::Year),
        ],
    ),
    (
        "net_margin",
        At::Year,
        &[(Concept::NetIncome, At::Year), (Concept::Revenue, At::Year)],
    ),
    (
        "interest_coverage",
        At::Year,
        &[
            (Concept::OperatingIncome, At::Year),
            (Concept::InterestExpense, At::Year),
        ],
    ),
    (
        "debt_to_equity",
        At::Close,
        &[
            (Concept::ShortTermDebt, At::Close),
            (Concept::LongTermDebt, At::Close),
            (Concept::ShareholdersEquity, At::Close),
        ],
    ),
    (
        "liabilities_to_assets",
        At::Close,
        &[
            (Concept::TotalLiabilities, At::Close),
            (Concept::TotalAssets, At::Close),
        ],
    ),
    (
        "current_ratio",
        At::Close,
        &[
            (Concept::CurrentAssets, At::Close),
            (Concept::CurrentLiabilities, At::Close),
        ],
    ),
    (
        "quick_ratio",
        At::Close,
        &[
            (Concept::CurrentAssets, At::Close),
            (Concept::Inventory, At::Close),
            (Concept::CurrentLiabilities, At::Close),
        ],
    ),
    (
        "cash_ratio",
        At::Close,
        &[
            (Concept::CashAndEquivalents, At::Close),
            (Concept::CurrentLiabilities, At::Close),
        ],
    ),
    (
        "dividend_payout_on_earnings",
        At::Year,
        &[
            (Concept::DividendsPaid, At::Year),
            (Concept::NetIncome, At::Year),
        ],
    ),
    (
        "dividend_payout_on_free_cash_flow",
        At::Year,
        &[
            (Concept::DividendsPaid, At::Year),
            (Concept::OperatingCashFlow, At::Year),
            (Concept::CapitalExpenditure, At::Year),
        ],
    ),
    (
        "dividend_coverage",
        At::Year,
        &[
            (Concept::NetIncome, At::Year),
            (Concept::DividendsPaid, At::Year),
        ],
    ),
    (
        "dividend_payout_per_share",
        At::Year,
        &[(DIVIDENDS, At::Year), (EARNINGS, At::Year)],
    ),
    (
        "dividend_coverage_per_share",
        At::Year,
        &[(EARNINGS, At::Year), (DIVIDENDS, At::Year)],
    ),
    (
        "altman_working_capital_to_total_assets",
        At::Year,
        &[
            (Concept::CurrentAssets, At::Close),
            (Concept::CurrentLiabilities, At::Close),
            (Concept::TotalAssets, At::Close),
        ],
    ),
    (
        "altman_retained_earnings_to_total_assets",
        At::Year,
        &[
            (Concept::RetainedEarnings, At::Close),
            (Concept::TotalAssets, At::Close),
        ],
    ),
    (
        "altman_ebit_to_total_assets",
        At::Year,
        &[
            (Concept::OperatingIncome, At::Year),
            (Concept::TotalAssets, At::Close),
        ],
    ),
    (
        "graham_working_capital_buying_point",
        At::Close,
        &[
            (Concept::CurrentAssets, At::Close),
            (Concept::CurrentLiabilities, At::Close),
        ],
    ),
];

/// The single year 2024 and its two instants, every figure its [`amount`]
/// read in US dollars, except each amount `changed` names, which is what
/// `state` gives its concept.
fn one_year_changed(changed: &[(Concept, At)], state: impl Fn(Concept) -> Resolution) -> Vec<Row> {
    one_year_stating(|concept, at| {
        if changed.contains(&(concept, at)) {
            state(concept)
        } else {
            read_in(USD, amount(concept))
        }
    })
}

/// The single year 2024 and its two instants, each concept at each what
/// `state` gives it there.
fn one_year_stating(state: impl Fn(Concept, At) -> Resolution) -> Vec<Row> {
    [At::Open, At::Year, At::Close]
        .into_iter()
        .map(|at| {
            support::row_at(
                at.period(),
                std::array::from_fn(|of| state(Concept::ALL[of], at)),
            )
        })
        .collect()
}

/// `name`, stated `stated`, over `rows` with no price.
fn unpriced_at(rows: Vec<Row>, name: &str, stated: At) -> Outcome {
    at(&handed(rows, None), name, &stated.period())
}

#[test]
fn each_amount_of_a_group_alone_in_another_code_makes_its_metric_absent() {
    for (name, stated, group) in ONE_PERIOD {
        for &(concept, read) in *group {
            let rows =
                one_year_changed(&[(concept, read)], |concept| read_in(CAD, amount(concept)));
            assert_eq!(
                unpriced_at(rows, name, *stated),
                absent(vec![not_in_one_currency()]),
                "{name}: {concept:?}"
            );
        }
    }
}

#[test]
fn a_whole_group_in_another_code_leaves_its_metric_unchanged() {
    for (name, stated, group) in ONE_PERIOD {
        let in_usd = unpriced_at(one_year_changed(&[], |_| unreachable!()), name, *stated);
        assert!(stands(&in_usd), "{name}: {in_usd:?}");
        let rows = one_year_changed(group, |concept| read_in(CAD, amount(concept)));
        assert_eq!(unpriced_at(rows, name, *stated), in_usd, "{name}");
    }
}

#[test]
fn a_zero_in_a_group_is_the_same_in_any_code() {
    for (name, stated, group) in ONE_PERIOD {
        for &(concept, read) in *group {
            let zero_in = |code: &'static str| {
                let rows = one_year_changed(&[(concept, read)], |_| read_in(code, "0"));
                unpriced_at(rows, name, *stated)
            };
            let in_usd = zero_in(USD);
            assert_ne!(in_usd, absent(vec![not_in_one_currency()]), "{name}");
            assert_eq!(zero_in(CAD), in_usd, "{name}: {concept:?}");
        }
    }
}

/// One period's gross profit and revenue, read from facts in two codes, as a
/// restating filing that states one of them and not the other leaves them.
#[test]
fn a_gross_margin_whose_two_figures_disagree_is_absent() {
    let margin = |gross_profit: &str, revenue: &str| {
        let rows = one_year_changed(
            &[
                (Concept::GrossProfit, At::Year),
                (Concept::Revenue, At::Year),
            ],
            |concept| match concept {
                Concept::GrossProfit => read_in(gross_profit, "352"),
                _ => read_in(revenue, "1100"),
            },
        );
        unpriced_at(rows, "gross_margin", At::Year)
    };
    assert_eq!(margin(USD, USD), figure("0.32"));
    assert_eq!(margin(CAD, CAD), figure("0.32"));
    assert_eq!(margin(CAD, USD), absent(vec![not_in_one_currency()]));
    assert_eq!(margin(USD, CAD), absent(vec![not_in_one_currency()]));
}

/// A group in two codes beside an amount at which the metric's own
/// condition holds gives the rule's reason alone, and the same amounts in one
/// code give the condition.
#[test]
fn the_rule_is_asked_before_each_metrics_own_conditions() {
    for (name, stated, holding, other, condition) in [
        (
            "debt_to_equity",
            At::Close,
            (Concept::ShareholdersEquity, "0"),
            Concept::ShortTermDebt,
            "zero_shareholders_equity",
        ),
        (
            "quick_ratio",
            At::Close,
            (Concept::CurrentLiabilities, "0"),
            Concept::Inventory,
            "zero_current_liabilities",
        ),
        (
            "dividend_payout_on_free_cash_flow",
            At::Year,
            (Concept::CapitalExpenditure, "100"),
            Concept::OperatingCashFlow,
            "zero_free_cash_flow",
        ),
        (
            "altman_working_capital_to_total_assets",
            At::Year,
            (Concept::TotalAssets, "0"),
            Concept::CurrentAssets,
            "zero_total_assets",
        ),
        (
            "graham_working_capital_buying_point",
            At::Close,
            (Concept::SharesOutstanding, "0"),
            Concept::CurrentAssets,
            "non_positive_shares_outstanding",
        ),
    ] {
        let (_, _, group) = ONE_PERIOD
            .iter()
            .find(|(named, _, _)| *named == name)
            .expect("the metric is one of the eighteen");
        let read = |concept| {
            group
                .iter()
                .find(|(named, _)| *named == concept)
                .map_or(At::Close, |(_, read)| *read)
        };
        let (held, held_amount) = holding;
        let changed = [(held, read(held)), (other, read(other))];
        let in_codes = |code: &'static str| {
            let rows = one_year_changed(&changed, |concept| {
                if concept == held {
                    read_in(USD, held_amount)
                } else {
                    read_in(code, amount(concept))
                }
            });
            unpriced_at(rows, name, stated)
        };
        assert_eq!(
            in_codes(USD),
            absent(vec![Reason::declined(condition.into())]),
            "{name}"
        );
        assert_eq!(in_codes(CAD), absent(vec![not_in_one_currency()]), "{name}");
    }
}

/// A duration that is not a year gives the year test's reason, which comes
/// before the rule, and makes no read.
#[test]
fn the_year_test_comes_before_the_rule() {
    let half = Period::Duration {
        start: "2024-01-01".into(),
        end: "2024-06-30".into(),
    };
    let close = Period::Instant {
        at: "2024-06-30".into(),
    };
    let rows = vec![
        row_but(
            half.clone(),
            USD,
            Concept::OperatingIncome,
            read_in(CAD, amount(Concept::OperatingIncome)),
        ),
        row(close, USD),
    ];
    assert_eq!(
        at(&handed(rows, None), "altman_ebit_to_total_assets", &half),
        absent(vec![Reason::declined("not_a_year".into())])
    );
}

/// Example Maple: at 2022 its operating income is in US dollars and its total
/// assets at 2022-12-31 in Canadian dollars. Every other of the eighteen reads
/// one period's flows or one instant's balances, which share a code at every
/// year.
#[test]
fn example_maples_ebit_ratio_is_absent_at_2022_alone_of_the_eighteen() {
    let maple = handed(maple(), None);
    let mut stated = 0;
    for results in maple.results() {
        for metric in results.metrics() {
            if !ONE_PERIOD.iter().any(|(name, _, _)| *name == &*metric.name) {
                continue;
            }
            stated += 1;
            if &*metric.name == "altman_ebit_to_total_assets" && *results.period() == year(2022) {
                assert_eq!(metric.outcome, absent(vec![not_in_one_currency()]));
            } else {
                assert!(
                    stands(&metric.outcome),
                    "{} at {:?}: {:?}",
                    metric.name,
                    results.period(),
                    metric.outcome
                );
            }
        }
    }
    assert!(stated > 0);
    for either_side in [2021, 2023] {
        let ratio = at(&maple, "altman_ebit_to_total_assets", &year(either_side));
        assert!(stands(&ratio), "{either_side}: {ratio:?}");
    }
}

/// The three price metrics that reach a term one of the eighteen forms give
/// what they gave before the rule: the price rule's reasons, in its order, or
/// their own conditions, and never the rule's. Every reason is stated here,
/// none read back from the code.
#[test]
fn the_price_metrics_that_share_a_term_give_what_they_gave() {
    const SHARING: [&str; 3] = [
        "altman_z_score",
        "price_to_free_cash_flow",
        "price_to_graham_working_capital_buying_point",
    ];
    let prices = closing_in_usd();
    let stated = |name: &str| {
        if name == "price_to_graham_working_capital_buying_point" {
            year_end(2024)
        } else {
            year(2024)
        }
    };
    let outcomes = |rows: Vec<Row>, prices: Option<Crossing>| {
        let hand_over = handed(rows, prices);
        SHARING.map(|name| at(&hand_over, name, &stated(name)))
    };
    let changed = |changes: &[(Concept, At, &'static str, &'static str)]| {
        one_year_changed(
            &changes
                .iter()
                .map(|(concept, read, _, _)| (*concept, *read))
                .collect::<Vec<_>>(),
            |concept| {
                let (_, _, code, amount) = changes
                    .iter()
                    .find(|(named, ..)| *named == concept)
                    .expect("only a named amount is changed");
                read_in(code, amount)
            },
        )
    };

    let in_usd = outcomes(
        one_year_changed(&[], |_| unreachable!()),
        Some(prices.clone()),
    );
    for outcome in &in_usd {
        assert!(stands(outcome), "{outcome:?}");
    }
    let [z_score, free_cash_flow, working_capital] = in_usd.clone();

    let liabilities = [(Concept::CurrentLiabilities, At::Close, CAD, "20")];
    let rows = changed(&liabilities);
    let close = row_at(&rows, &year_end(2024)).clone();
    let differs_at_close = absent(vec![differs(&prices, &close, Concept::CurrentLiabilities)]);
    assert_eq!(
        outcomes(rows.clone(), Some(prices.clone())),
        [
            differs_at_close.clone(),
            free_cash_flow.clone(),
            differs_at_close
        ]
    );
    let not_asked = absent(vec![
        Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked"),
    ]);
    assert_eq!(
        outcomes(rows, None),
        [not_asked.clone(), not_asked.clone(), not_asked]
    );

    let rows = changed(&[(Concept::OperatingCashFlow, At::Year, CAD, "100")]);
    let filed = row_at(&rows, &year(2024)).clone();
    assert_eq!(
        outcomes(rows, Some(prices.clone())),
        [
            z_score,
            absent(vec![differs(&prices, &filed, Concept::OperatingCashFlow)]),
            working_capital
        ]
    );

    let rows = changed(&[
        (Concept::CurrentAssets, At::Close, CAD, "20"),
        (Concept::CurrentLiabilities, At::Close, USD, "20"),
    ]);
    let close = row_at(&rows, &year_end(2024)).clone();
    let differs_at_close = absent(vec![differs(&prices, &close, Concept::CurrentAssets)]);
    assert_eq!(
        outcomes(rows, Some(prices.clone())),
        [
            differs_at_close.clone(),
            free_cash_flow.clone(),
            differs_at_close
        ]
    );

    let declined = |condition: &str| absent(vec![Reason::declined(condition.into())]);
    let [z_score, _, working_capital] = outcomes(
        changed(&[(Concept::CurrentAssets, At::Close, USD, "20")]),
        Some(prices.clone()),
    );
    assert!(stands(&z_score), "{z_score:?}");
    assert_eq!(working_capital, declined("zero_working_capital"));
    let [z_score, ..] = outcomes(
        changed(&[(Concept::TotalAssets, At::Close, USD, "0")]),
        Some(prices.clone()),
    );
    assert_eq!(z_score, declined("zero_total_assets"));
    let [_, free_cash_flow, _] = outcomes(
        changed(&[(Concept::CapitalExpenditure, At::Year, USD, "100")]),
        Some(prices),
    );
    assert_eq!(free_cash_flow, declined("zero_free_cash_flow"));
}

/// Each metric the record's table numbers 15 to 21 and 24, stated at the year
/// 2024, and its groups as the table gives them: each amount, and where it is
/// read. A balance read at both instants is in its group at each. The diluted
/// share count 24 reads is in no group, since it has no currency.
const TWO_INSTANTS: &[(&str, &[&[(Concept, At)]])] = &[
    (
        "return_on_assets",
        &[&[
            (Concept::NetIncome, At::Year),
            (Concept::TotalAssets, At::Open),
            (Concept::TotalAssets, At::Close),
        ]],
    ),
    (
        "asset_turnover",
        &[&[
            (Concept::Revenue, At::Year),
            (Concept::TotalAssets, At::Open),
            (Concept::TotalAssets, At::Close),
        ]],
    ),
    (
        "return_on_equity",
        &[&[
            (Concept::NetIncome, At::Year),
            (Concept::ShareholdersEquity, At::Open),
            (Concept::ShareholdersEquity, At::Close),
        ]],
    ),
    (
        "return_on_common_equity",
        &[&[
            (Concept::NetIncome, At::Year),
            (Concept::PreferredDividends, At::Year),
            (Concept::ShareholdersEquity, At::Open),
            (Concept::ShareholdersEquity, At::Close),
            (Concept::PreferredEquity, At::Open),
            (Concept::PreferredEquity, At::Close),
        ]],
    ),
    (
        "return_on_capital_employed",
        &[&[
            (Concept::OperatingIncome, At::Year),
            (Concept::TotalAssets, At::Open),
            (Concept::TotalAssets, At::Close),
            (Concept::CurrentLiabilities, At::Open),
            (Concept::CurrentLiabilities, At::Close),
        ]],
    ),
    (
        "return_on_invested_capital",
        &[
            &[
                (Concept::IncomeTaxExpense, At::Year),
                (Concept::PretaxIncome, At::Year),
            ],
            &[
                (Concept::OperatingIncome, At::Year),
                (Concept::ShareholdersEquity, At::Open),
                (Concept::ShareholdersEquity, At::Close),
                (Concept::ShortTermDebt, At::Open),
                (Concept::ShortTermDebt, At::Close),
                (Concept::LongTermDebt, At::Open),
                (Concept::LongTermDebt, At::Close),
                (Concept::CashAndEquivalents, At::Open),
                (Concept::CashAndEquivalents, At::Close),
                (Concept::ShortTermInvestments, At::Open),
                (Concept::ShortTermInvestments, At::Close),
            ],
        ],
    ),
    (
        "retention_per_share",
        &[&[(DIVIDENDS, At::Year), (EARNINGS, At::Year)]],
    ),
    (
        "discounted_cash_flow_value_per_share",
        &[&[
            (Concept::OperatingCashFlow, At::Year),
            (Concept::CapitalExpenditure, At::Year),
            (Concept::ShortTermDebt, At::Open),
            (Concept::ShortTermDebt, At::Close),
            (Concept::LongTermDebt, At::Open),
            (Concept::LongTermDebt, At::Close),
            (Concept::CashAndEquivalents, At::Open),
            (Concept::CashAndEquivalents, At::Close),
            (Concept::ShortTermInvestments, At::Open),
            (Concept::ShortTermInvestments, At::Close),
        ]],
    ),
];

/// The groups [`TWO_INSTANTS`] gives `name`.
fn groups_of(name: &str) -> &'static [&'static [(Concept, At)]] {
    TWO_INSTANTS
        .iter()
        .find(|(named, _)| *named == name)
        .map(|(_, groups)| *groups)
        .expect("the metric is one of the eight")
}

/// Each instant alone, so that a balance left out of its group at either
/// instant turns this red.
#[test]
fn each_amount_of_a_group_alone_in_another_code_at_each_instant_makes_its_metric_absent() {
    for (name, groups) in TWO_INSTANTS {
        for &(concept, read) in groups.iter().copied().flatten() {
            let rows =
                one_year_changed(&[(concept, read)], |concept| read_in(CAD, amount(concept)));
            assert_eq!(
                unpriced_at(rows, name, At::Year),
                absent(vec![not_in_one_currency()]),
                "{name}: {concept:?} at {read:?}"
            );
        }
    }
}

#[test]
fn each_whole_group_of_a_metric_over_two_instants_in_another_code_leaves_it_unchanged() {
    for (name, groups) in TWO_INSTANTS {
        let in_usd = unpriced_at(one_year_changed(&[], |_| unreachable!()), name, At::Year);
        assert!(stands(&in_usd), "{name}: {in_usd:?}");
        for group in *groups {
            let rows = one_year_changed(group, |concept| read_in(CAD, amount(concept)));
            assert_eq!(unpriced_at(rows, name, At::Year), in_usd, "{name}");
        }
    }
}

#[test]
fn a_zero_in_a_group_over_two_instants_is_the_same_in_any_code() {
    for (name, groups) in TWO_INSTANTS {
        for &(concept, read) in groups.iter().copied().flatten() {
            let zero_in = |code: &'static str| {
                let rows = one_year_changed(&[(concept, read)], |_| read_in(code, "0"));
                unpriced_at(rows, name, At::Year)
            };
            let in_usd = zero_in(USD);
            assert_ne!(in_usd, absent(vec![not_in_one_currency()]), "{name}");
            assert_eq!(zero_in(CAD), in_usd, "{name}: {concept:?} at {read:?}");
        }
    }
}

/// Short-term investments a REIT states `NotApplicable` are read as nothing
/// at the instant, and are in no group: the rest of the group in either code
/// gives the one figure.
#[test]
fn short_term_investments_read_as_nothing_are_in_no_group() {
    let nothing = Resolution::NotApplicable {
        excluded: Concept::ShortTermInvestments
            .definition()
            .applies_to
            .excluding(Kind::Reit)
            .expect("a REIT is excluded from short-term investments"),
    };
    for name in [
        "return_on_invested_capital",
        "discounted_cash_flow_value_per_share",
    ] {
        for nothing_at in [&[At::Open][..], &[At::Close], &[At::Open, At::Close]] {
            let in_code = |code: &'static str| {
                let rows = one_year_stating(|concept, at| {
                    if concept == Concept::ShortTermInvestments && nothing_at.contains(&at) {
                        nothing.clone()
                    } else {
                        read_in(code, amount(concept))
                    }
                });
                unpriced_at(rows, name, At::Year)
            };
            let in_usd = in_code(USD);
            assert!(stands(&in_usd), "{name} {nothing_at:?}: {in_usd:?}");
            assert_eq!(in_code(CAD), in_usd, "{name} {nothing_at:?}");
        }
    }
}

/// A group in two codes beside amounts at which the metric's own condition
/// holds gives the rule's reason alone, and the same amounts in one code give
/// the condition. Return on invested capital is held by each group.
#[test]
fn the_rule_is_asked_before_the_own_conditions_of_each_metric_over_two_instants() {
    type Holding = &'static [(Concept, At, &'static str)];
    let cases: [(&str, Holding, (Concept, At), &str); 13] = [
        (
            "return_on_assets",
            &[
                (Concept::TotalAssets, At::Open, "5"),
                (Concept::TotalAssets, At::Close, "-5"),
            ],
            (Concept::NetIncome, At::Year),
            "zero_average_total_assets",
        ),
        (
            "asset_turnover",
            &[
                (Concept::TotalAssets, At::Open, "5"),
                (Concept::TotalAssets, At::Close, "-5"),
            ],
            (Concept::Revenue, At::Year),
            "zero_average_total_assets",
        ),
        (
            "return_on_equity",
            &[
                (Concept::ShareholdersEquity, At::Open, "5"),
                (Concept::ShareholdersEquity, At::Close, "-5"),
            ],
            (Concept::NetIncome, At::Year),
            "zero_average_shareholders_equity",
        ),
        (
            "return_on_equity",
            &[
                (Concept::ShareholdersEquity, At::Open, "-5"),
                (Concept::ShareholdersEquity, At::Close, "-5"),
            ],
            (Concept::NetIncome, At::Year),
            "negative_average_shareholders_equity",
        ),
        (
            "return_on_common_equity",
            &[
                (Concept::ShareholdersEquity, At::Open, "5"),
                (Concept::ShareholdersEquity, At::Close, "5"),
            ],
            (Concept::NetIncome, At::Year),
            "negative_common_equity",
        ),
        (
            "return_on_common_equity",
            &[
                (Concept::ShareholdersEquity, At::Open, "10"),
                (Concept::ShareholdersEquity, At::Close, "10"),
            ],
            (Concept::NetIncome, At::Year),
            "zero_common_equity",
        ),
        (
            "return_on_capital_employed",
            &[
                (Concept::TotalAssets, At::Open, "20"),
                (Concept::TotalAssets, At::Close, "20"),
            ],
            (Concept::OperatingIncome, At::Year),
            "zero_capital_employed",
        ),
        (
            "return_on_capital_employed",
            &[
                (Concept::TotalAssets, At::Open, "10"),
                (Concept::TotalAssets, At::Close, "10"),
            ],
            (Concept::OperatingIncome, At::Year),
            "negative_capital_employed",
        ),
        (
            "return_on_invested_capital",
            &[(Concept::PretaxIncome, At::Year, "-7")],
            (Concept::IncomeTaxExpense, At::Year),
            "non_positive_pretax_income",
        ),
        (
            "return_on_invested_capital",
            &[
                (Concept::ShareholdersEquity, At::Open, "0"),
                (Concept::ShareholdersEquity, At::Close, "0"),
            ],
            (Concept::OperatingIncome, At::Year),
            "zero_invested_capital",
        ),
        (
            "return_on_invested_capital",
            &[
                (Concept::ShareholdersEquity, At::Open, "-300"),
                (Concept::ShareholdersEquity, At::Close, "-300"),
            ],
            (Concept::OperatingIncome, At::Year),
            "negative_invested_capital",
        ),
        (
            "discounted_cash_flow_value_per_share",
            &[(Concept::CapitalExpenditure, At::Year, "100")],
            (Concept::OperatingCashFlow, At::Year),
            "non_positive_free_cash_flow",
        ),
        (
            "discounted_cash_flow_value_per_share",
            &[(Concept::DilutedSharesWeightedAverage, At::Year, "0")],
            (Concept::ShortTermDebt, At::Open),
            "non_positive_diluted_shares",
        ),
    ];
    for (name, holding, other, condition) in cases {
        let in_codes = |code: &'static str| {
            let rows = one_year_stating(|concept, at| {
                if let Some((.., held)) = holding
                    .iter()
                    .find(|(named, read, _)| *named == concept && *read == at)
                {
                    read_in(USD, held)
                } else if (concept, at) == other {
                    read_in(code, amount(concept))
                } else {
                    read_in(USD, amount(concept))
                }
            });
            unpriced_at(rows, name, At::Year)
        };
        assert_eq!(
            in_codes(USD),
            absent(vec![Reason::declined(condition.into())]),
            "{name}"
        );
        assert_eq!(in_codes(CAD), absent(vec![not_in_one_currency()]), "{name}");
    }
}

/// Where diluted earnings are zero, the dividend is the only amount the
/// group asks about, so it is in one currency whatever its code. A dividend
/// read from facts in two codes is held by no code, and fails it before the
/// condition is asked.
#[test]
fn the_rule_is_asked_before_retentions_own_condition() {
    let retention = |dividend: Resolution| {
        let rows = one_year_stating(|concept, at| match (concept, at) {
            (EARNINGS, At::Year) => read_in(USD, "0"),
            (DIVIDENDS, At::Year) => dividend.clone(),
            _ => read_in(USD, amount(concept)),
        });
        unpriced_at(rows, "retention_per_share", At::Year)
    };
    let declined = absent(vec![Reason::declined(
        "zero_earnings_per_share_diluted".into(),
    )]);
    assert_eq!(retention(read_in(USD, amount(DIVIDENDS))), declined);
    assert_eq!(retention(read_in(CAD, amount(DIVIDENDS))), declined);
    assert_eq!(
        retention(read_in_both(amount(DIVIDENDS))),
        absent(vec![not_in_one_currency()])
    );
}

/// At a loss both amounts are asked about, so a dividend in another code than
/// the loss's fails the rule before the condition at a loss is asked.
#[test]
fn the_rule_is_asked_before_the_condition_at_a_loss_of_retention_and_the_payout() {
    for name in ["retention_per_share", "dividend_payout_per_share"] {
        let at_a_loss = |code: &'static str| {
            let rows = one_year_stating(|concept, at| match (concept, at) {
                (EARNINGS, At::Year) => read_in(USD, "-3.00"),
                (DIVIDENDS, At::Year) => read_in(code, amount(DIVIDENDS)),
                _ => read_in(USD, amount(concept)),
            });
            unpriced_at(rows, name, At::Year)
        };
        assert_eq!(
            at_a_loss(USD),
            absent(vec![Reason::declined(
                "negative_earnings_per_share_diluted".into()
            )]),
            "{name}"
        );
        assert_eq!(
            at_a_loss(CAD),
            absent(vec![not_in_one_currency()]),
            "{name}"
        );
    }
}

/// A duration that is not a year gives the year test's reason, which comes
/// before the rule, and makes no read.
#[test]
fn the_year_test_comes_before_the_rule_in_the_discounted_cash_flow_value() {
    let half = Period::Duration {
        start: "2024-01-01".into(),
        end: "2024-06-30".into(),
    };
    let rows = vec![
        row(year_end(2023), USD),
        row_but(
            half.clone(),
            USD,
            Concept::OperatingCashFlow,
            read_in(CAD, amount(Concept::OperatingCashFlow)),
        ),
        row(
            Period::Instant {
                at: "2024-06-30".into(),
            },
            USD,
        ),
    ];
    assert_eq!(
        at(
            &handed(rows, None),
            "discounted_cash_flow_value_per_share",
            &half
        ),
        absent(vec![Reason::declined("not_a_year".into())])
    );
}

/// Sustainable growth carries the groups of the two metrics it is built on:
/// each whole in its own code leaves the figure as it is, and where both fail
/// the reason is given once for each.
#[test]
fn sustainable_growth_carries_the_rule_of_each_metric_it_is_built_on() {
    const NAME: &str = "sustainable_growth_on_common_equity";
    let [return_group] = groups_of("return_on_common_equity") else {
        unreachable!("return on common equity has one group")
    };
    let [retention_group] = groups_of("retention_per_share") else {
        unreachable!("retention per share has one group")
    };
    let in_codes = |return_code: &'static str, retention_code: &'static str| {
        let rows = one_year_stating(|concept, at| {
            let code = if return_group.contains(&(concept, at)) {
                return_code
            } else if retention_group.contains(&(concept, at)) {
                retention_code
            } else {
                USD
            };
            read_in(code, amount(concept))
        });
        unpriced_at(rows, NAME, At::Year)
    };
    let in_usd = in_codes(USD, USD);
    assert!(stands(&in_usd), "{in_usd:?}");
    assert_eq!(in_codes(CAD, USD), in_usd);
    assert_eq!(in_codes(USD, CAD), in_usd);
    assert_eq!(in_codes(CAD, CAD), in_usd);

    let in_cad = |changed: &[(Concept, At)]| {
        unpriced_at(
            one_year_changed(changed, |concept| read_in(CAD, amount(concept))),
            NAME,
            At::Year,
        )
    };
    for &one in return_group.iter().chain(*retention_group) {
        assert_eq!(
            in_cad(&[one]),
            absent(vec![not_in_one_currency()]),
            "{one:?}"
        );
    }
    assert_eq!(
        in_cad(&[
            (Concept::ShareholdersEquity, At::Open),
            (EARNINGS, At::Year)
        ]),
        absent(vec![not_in_one_currency(), not_in_one_currency()])
    );
}

/// The returns over two instants, sustainable growth and the discounted cash
/// flow value, which Example Maple's change leaves blank at 2022 and 2023.
const MAPLE_BLANK_AT_2022_AND_2023: [&str; 8] = [
    "return_on_assets",
    "asset_turnover",
    "return_on_equity",
    "return_on_common_equity",
    "return_on_capital_employed",
    "return_on_invested_capital",
    "sustainable_growth_on_common_equity",
    "discounted_cash_flow_value_per_share",
];

/// Example Maple: at 2022 its flows are in US dollars and both its balances
/// in Canadian dollars, and at 2023 its balance at the opening instant is
/// still in Canadian dollars. Retention per share reads one year's flows,
/// which share a code at every year.
#[test]
fn example_maples_returns_and_value_are_absent_at_2022_and_2023_alone() {
    let maple = handed(maple(), None);
    for name in MAPLE_BLANK_AT_2022_AND_2023 {
        for at_year in 2009..=2034 {
            let outcome = at(&maple, name, &year(at_year));
            if [2022, 2023].contains(&at_year) {
                assert_eq!(
                    outcome,
                    absent(vec![not_in_one_currency()]),
                    "{name} at {at_year}"
                );
            } else {
                assert!(stands(&outcome), "{name} at {at_year}: {outcome:?}");
            }
        }
    }
    for at_year in 2009..=2034 {
        let retention = at(&maple, "retention_per_share", &year(at_year));
        assert!(stands(&retention), "{at_year}: {retention:?}");
    }
}

/// Beside a close in US dollars, the margin carries the value's reason before
/// the close's reasons for each balance at a Canadian dollar instant, and
/// stands either side beside a close in the year's own currency.
#[test]
fn example_maples_discounted_cash_flow_margin_carries_the_values_reason_first() {
    const MARGIN: &str = "discounted_cash_flow_margin_of_safety";
    let rows = maple();
    let beside_usd = maple_beside(USD);
    let Prices::Asked { crossing: usd } = beside_usd.prices() else {
        unreachable!("a crossing was handed")
    };
    for blank in [2022, 2023] {
        let closes_reasons = [
            Concept::ShortTermDebt,
            Concept::LongTermDebt,
            Concept::CashAndEquivalents,
            Concept::ShortTermInvestments,
        ]
        .into_iter()
        .flat_map(|balance| {
            [blank - 1, blank]
                .into_iter()
                .filter(|instant| *instant <= 2022)
                .map(move |instant| (balance, instant))
        })
        .map(|(balance, instant)| differs(usd, row_at(&rows, &year_end(instant)), balance));
        assert_eq!(
            at(&beside_usd, MARGIN, &year(blank)),
            absent(
                std::iter::once(not_in_one_currency())
                    .chain(closes_reasons)
                    .collect()
            ),
            "{blank}"
        );
    }
    let after = at(&beside_usd, MARGIN, &year(2024));
    assert!(stands(&after), "{after:?}");
    let before = at(&maple_beside(CAD), MARGIN, &year(2021));
    assert!(stands(&before), "{before:?}");
}

/// The four price metrics that reach a term one of these metrics forms give
/// what they gave before the rule: the price rule's reasons, in its order, or
/// their own conditions, and never the rule's. Every reason is stated here,
/// none read back from the code.
#[test]
fn the_price_metrics_that_share_a_term_over_two_instants_give_what_they_gave() {
    const SHARING: [&str; 4] = [
        "price_to_common_book",
        "price_to_free_cash_flow",
        "enterprise_value_to_ebit",
        "enterprise_value_to_ebitda",
    ];
    let prices = closing_in_usd();
    let stated = |name: &str| {
        if name == "price_to_common_book" {
            At::Close
        } else {
            At::Year
        }
    };
    let outcomes = |rows: &[Row], prices: Option<Crossing>| {
        let hand_over = handed(rows.to_vec(), prices);
        SHARING.map(|name| at(&hand_over, name, &stated(name).period()))
    };
    let changed = |changes: &[(Concept, At, &'static str, &'static str)]| {
        one_year_stating(|concept, at| {
            changes
                .iter()
                .find(|(named, read, ..)| *named == concept && *read == at)
                .map_or_else(
                    || read_in(USD, amount(concept)),
                    |(.., code, amount)| read_in(code, amount),
                )
        })
    };
    let not_asked = absent(vec![
        Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked"),
    ]);
    let declined = |condition: &str| absent(vec![Reason::declined(condition.into())]);

    let in_usd = outcomes(&changed(&[]), Some(prices.clone()));
    for outcome in &in_usd {
        assert!(stands(outcome), "{outcome:?}");
    }
    let [book, free_cash_flow, ebit, ebitda] = in_usd;

    for (concept, read) in [
        (Concept::ShareholdersEquity, At::Open),
        (Concept::PreferredEquity, At::Open),
        (Concept::NetIncome, At::Year),
    ] {
        let rows = changed(&[(concept, read, CAD, amount(concept))]);
        assert_eq!(
            outcomes(&rows, Some(prices.clone())),
            [
                book.clone(),
                free_cash_flow.clone(),
                ebit.clone(),
                ebitda.clone()
            ],
            "{concept:?} at {read:?}"
        );
    }

    let rows = changed(&[(Concept::ShareholdersEquity, At::Close, CAD, "300")]);
    let close = row_at(&rows, &year_end(2024)).clone();
    assert_eq!(
        outcomes(&rows, Some(prices.clone())),
        [
            absent(vec![differs(&prices, &close, Concept::ShareholdersEquity)]),
            free_cash_flow.clone(),
            ebit.clone(),
            ebitda.clone()
        ]
    );
    assert_eq!(
        outcomes(&rows, None),
        [
            not_asked.clone(),
            not_asked.clone(),
            not_asked.clone(),
            not_asked.clone()
        ]
    );

    for read in [At::Open, At::Close] {
        let rows = changed(&[(Concept::ShortTermDebt, read, CAD, "7")]);
        let instant = row_at(&rows, &read.period()).clone();
        let differs_at_instant = absent(vec![differs(&prices, &instant, Concept::ShortTermDebt)]);
        assert_eq!(
            outcomes(&rows, Some(prices.clone())),
            [
                book.clone(),
                free_cash_flow.clone(),
                differs_at_instant.clone(),
                differs_at_instant
            ],
            "{read:?}"
        );
        assert_eq!(
            outcomes(&rows, None),
            [
                not_asked.clone(),
                not_asked.clone(),
                not_asked.clone(),
                not_asked.clone()
            ],
            "{read:?}"
        );
    }

    let rows = changed(&[(Concept::OperatingCashFlow, At::Year, CAD, "100")]);
    let filed = row_at(&rows, &year(2024)).clone();
    assert_eq!(
        outcomes(&rows, Some(prices.clone())),
        [
            book,
            absent(vec![differs(&prices, &filed, Concept::OperatingCashFlow)]),
            ebit,
            ebitda
        ]
    );

    let [book, ..] = outcomes(
        &changed(&[(Concept::ShareholdersEquity, At::Close, USD, "10")]),
        Some(prices.clone()),
    );
    assert_eq!(book, declined("zero_common_equity"));
    let [_, free_cash_flow, ..] = outcomes(
        &changed(&[(Concept::CapitalExpenditure, At::Year, USD, "100")]),
        Some(prices.clone()),
    );
    assert_eq!(free_cash_flow, declined("zero_free_cash_flow"));
    let [.., ebit, ebitda] = outcomes(
        &changed(&[
            (Concept::OperatingIncome, At::Year, USD, "0"),
            (Concept::DepreciationAndAmortization, At::Year, USD, "0"),
        ]),
        Some(prices),
    );
    assert_eq!(ebit, declined("zero_operating_income"));
    assert_eq!(ebitda, declined("zero_ebitda"));
}

/// The amounts of one group, each with where it is read.
type Group = &'static [(Concept, At)];

/// Each of Piotroski's signals the record's table numbers 39 to 42, 44 and
/// 45, stated at the year 2024, and its groups as the table gives them: each
/// amount, and where it is read. A signal that compares two ratios has a group
/// for each year; the change in leverage is one group across both years.
const PIOTROSKI: &[(&str, &[Group])] = &[
    (
        "piotroski_f_delta_roa",
        &[
            &[
                (Concept::NetIncome, At::Year),
                (Concept::TotalAssets, At::Open),
            ],
            &[
                (Concept::NetIncome, At::Before),
                (Concept::TotalAssets, At::OpenBefore),
            ],
        ],
    ),
    (
        "piotroski_f_accrual",
        &[&[
            (Concept::OperatingCashFlow, At::Year),
            (Concept::NetIncome, At::Year),
        ]],
    ),
    (
        "piotroski_f_delta_margin",
        &[
            &[
                (Concept::GrossProfit, At::Year),
                (Concept::Revenue, At::Year),
            ],
            &[
                (Concept::GrossProfit, At::Before),
                (Concept::Revenue, At::Before),
            ],
        ],
    ),
    (
        "piotroski_f_delta_turn",
        &[
            &[
                (Concept::Revenue, At::Year),
                (Concept::TotalAssets, At::Open),
            ],
            &[
                (Concept::Revenue, At::Before),
                (Concept::TotalAssets, At::OpenBefore),
            ],
        ],
    ),
    (
        "piotroski_f_delta_lever",
        &[&[
            (Concept::LongTermDebt, At::Close),
            (Concept::LongTermDebt, At::Open),
            (Concept::TotalAssets, At::OpenBefore),
            (Concept::TotalAssets, At::Open),
            (Concept::TotalAssets, At::Close),
        ]],
    ),
    (
        "piotroski_f_delta_liquid",
        &[
            &[
                (Concept::CurrentAssets, At::Close),
                (Concept::CurrentLiabilities, At::Close),
            ],
            &[
                (Concept::CurrentAssets, At::Open),
                (Concept::CurrentLiabilities, At::Open),
            ],
        ],
    ),
];

const SCORE: &str = "piotroski_f_score";

/// Each of the seven Piotroski metrics that join amounts and its groups: the
/// six signals of [`PIOTROSKI`], and the score, which holds every group of
/// the six, each as its signal forms it.
fn piotroski_joining() -> Vec<(&'static str, Vec<Group>)> {
    PIOTROSKI
        .iter()
        .map(|(name, groups)| (*name, groups.to_vec()))
        .chain(std::iter::once((
            SCORE,
            PIOTROSKI
                .iter()
                .flat_map(|(_, groups)| groups.iter().copied())
                .collect(),
        )))
        .collect()
}

/// The years 2023 and 2024 and their instants, each concept at each what
/// `state` gives it there.
fn two_years_stating(state: impl Fn(Concept, At) -> Resolution) -> Vec<Row> {
    [At::OpenBefore, At::Before, At::Open, At::Year, At::Close]
        .into_iter()
        .map(|at| {
            support::row_at(
                at.period(),
                std::array::from_fn(|of| state(Concept::ALL[of], at)),
            )
        })
        .collect()
}

/// The years 2023 and 2024 and their instants, every figure its [`amount`]
/// read in US dollars, except each amount `changed` names, which is what
/// `state` gives its concept.
fn two_years_changed(changed: &[(Concept, At)], state: impl Fn(Concept) -> Resolution) -> Vec<Row> {
    two_years_stating(|concept, at| {
        if changed.contains(&(concept, at)) {
            state(concept)
        } else {
            read_in(USD, amount(concept))
        }
    })
}

/// `name` at the year 2024 over `rows`, with no price.
fn at_2024(rows: Vec<Row>, name: &str) -> Outcome {
    unpriced_at(rows, name, At::Year)
}

/// Each amount alone, at each year and instant it is read at, so that an
/// amount left out of its group turns this red.
#[test]
fn each_amount_of_a_piotroski_group_alone_in_another_code_makes_its_metric_absent() {
    for (name, groups) in piotroski_joining() {
        for &(concept, read) in groups.iter().copied().flatten() {
            let rows =
                two_years_changed(&[(concept, read)], |concept| read_in(CAD, amount(concept)));
            assert_eq!(
                at_2024(rows, name),
                absent(vec![not_in_one_currency()]),
                "{name}: {concept:?} at {read:?}"
            );
        }
    }
}

/// A signal of two ratios leaves its figure as it is with either ratio's
/// group whole in another code, and so does the score with either of the
/// change in liquidity's, which share no amount with any other group.
#[test]
fn each_whole_group_of_a_two_group_signal_in_another_code_leaves_it_unchanged() {
    let liquid: &[Group] = PIOTROSKI
        .iter()
        .find(|(name, _)| *name == "piotroski_f_delta_liquid")
        .map(|(_, groups)| *groups)
        .expect("the change in liquidity is one of the six");
    let cases = PIOTROSKI
        .iter()
        .filter(|(_, groups)| groups.len() > 1)
        .map(|(name, groups)| (*name, *groups))
        .chain(std::iter::once((SCORE, liquid)));
    for (name, groups) in cases {
        let in_usd = at_2024(two_years_changed(&[], |_| unreachable!()), name);
        assert!(stands(&in_usd), "{name}: {in_usd:?}");
        for group in groups {
            let rows = two_years_changed(group, |concept| read_in(CAD, amount(concept)));
            assert_eq!(at_2024(rows, name), in_usd, "{name}: {group:?}");
        }
    }
}

/// The record's worked margins, 0.30 at 2023 and 0.32 at 2024, give one in
/// one currency and with each year whole in its own.
#[test]
fn the_change_in_margin_is_the_same_with_each_year_whole_in_its_own_currency() {
    let margin = |before: &str, this: &str| {
        let rows = two_years_stating(|concept, at| match (concept, at) {
            (Concept::GrossProfit, At::Before) => read_in(before, "240"),
            (Concept::Revenue, At::Before) => read_in(before, "800"),
            (Concept::GrossProfit, At::Year) => read_in(this, "352"),
            (Concept::Revenue, At::Year) => read_in(this, "1100"),
            _ => read_in(USD, amount(concept)),
        });
        at_2024(rows, "piotroski_f_delta_margin")
    };
    assert_eq!(margin(USD, USD), figure("1"));
    for (before, this) in [(CAD, USD), (USD, CAD), (CAD, CAD)] {
        assert_eq!(margin(before, this), figure("1"), "{before} {this}");
    }
}

/// Each year's ratio alone in another code makes the change in leverage
/// absent, since the balance at the instant the year opens at ties the two.
/// Where that balance is zero it is in no code, and the two years' other
/// amounts are still one group.
#[test]
fn the_change_in_leverage_is_one_group_across_both_years() {
    const NAME: &str = "piotroski_f_delta_lever";
    let this_year = [
        (Concept::LongTermDebt, At::Close),
        (Concept::TotalAssets, At::Close),
    ];
    let year_before = [
        (Concept::LongTermDebt, At::Open),
        (Concept::TotalAssets, At::OpenBefore),
    ];
    let opening = (Concept::TotalAssets, At::Open);
    for ratio in [&this_year[..], &year_before[..]] {
        let rows = two_years_changed(ratio, |concept| read_in(CAD, amount(concept)));
        assert_eq!(
            at_2024(rows, NAME),
            absent(vec![not_in_one_currency()]),
            "{ratio:?}"
        );
        let with_the_opening: Vec<(Concept, At)> = ratio.iter().copied().chain([opening]).collect();
        let rows = two_years_changed(&with_the_opening, |concept| read_in(CAD, amount(concept)));
        assert_eq!(
            at_2024(rows, NAME),
            absent(vec![not_in_one_currency()]),
            "{ratio:?} with the opening balance"
        );
        let zero_opening = |code: &'static str| {
            two_years_stating(|concept, at| {
                if (concept, at) == opening {
                    read_in(USD, "0")
                } else if ratio.contains(&(concept, at)) {
                    read_in(code, amount(concept))
                } else {
                    read_in(USD, amount(concept))
                }
            })
        };
        let in_usd = at_2024(zero_opening(USD), NAME);
        assert!(stands(&in_usd), "{in_usd:?}");
        assert_eq!(
            at_2024(zero_opening(CAD), NAME),
            absent(vec![not_in_one_currency()]),
            "{ratio:?} beside a zero opening balance"
        );
    }
}

/// Total assets at the instant the year opens at scale each term of the
/// accrual alike, and F_ROA and F_CFO read a sign alone, so the balance in
/// another code leaves all three as they are.
#[test]
fn total_assets_alone_in_another_code_leave_the_accrual_f_roa_and_f_cfo_unchanged() {
    for name in ["piotroski_f_accrual", "piotroski_f_roa", "piotroski_f_cfo"] {
        let in_usd = at_2024(two_years_changed(&[], |_| unreachable!()), name);
        assert!(stands(&in_usd), "{name}: {in_usd:?}");
        let rows = two_years_changed(&[(Concept::TotalAssets, At::Open)], |concept| {
            read_in(CAD, amount(concept))
        });
        assert_eq!(at_2024(rows, name), in_usd, "{name}");
    }
}

/// A group in two codes beside an amount at which the metric's own condition
/// holds gives the rule's reason alone, and the same amounts in one code give
/// the condition. The score asks the rule before all eight of its conditions.
#[test]
fn the_rule_is_asked_before_the_own_conditions_of_each_piotroski_metric() {
    type Holding = (Concept, At, &'static str);
    let cases: [(&str, Holding, (Concept, At), &str); 7] = [
        (
            "piotroski_f_delta_roa",
            (Concept::TotalAssets, At::OpenBefore, "0"),
            (Concept::NetIncome, At::Year),
            "zero_preceding_opening_total_assets",
        ),
        (
            "piotroski_f_accrual",
            (Concept::TotalAssets, At::Open, "0"),
            (Concept::NetIncome, At::Year),
            "zero_opening_total_assets",
        ),
        (
            "piotroski_f_delta_margin",
            (Concept::Revenue, At::Before, "0"),
            (Concept::GrossProfit, At::Year),
            "zero_preceding_revenue",
        ),
        (
            "piotroski_f_delta_turn",
            (Concept::TotalAssets, At::OpenBefore, "0"),
            (Concept::Revenue, At::Year),
            "zero_preceding_opening_total_assets",
        ),
        (
            "piotroski_f_delta_lever",
            (Concept::TotalAssets, At::Close, "-70"),
            (Concept::LongTermDebt, At::Close),
            "zero_average_total_assets",
        ),
        (
            "piotroski_f_delta_liquid",
            (Concept::CurrentLiabilities, At::Open, "0"),
            (Concept::CurrentAssets, At::Close),
            "zero_preceding_current_liabilities",
        ),
        (
            SCORE,
            (Concept::CurrentLiabilities, At::Open, "0"),
            (Concept::CurrentAssets, At::Close),
            "zero_preceding_current_liabilities",
        ),
    ];
    for (name, (held, held_at, held_amount), other, condition) in cases {
        let in_code = |code: &'static str| {
            let rows = two_years_stating(|concept, at| {
                if (concept, at) == (held, held_at) {
                    read_in(USD, held_amount)
                } else if (concept, at) == other {
                    read_in(code, amount(concept))
                } else {
                    read_in(USD, amount(concept))
                }
            });
            at_2024(rows, name)
        };
        assert_eq!(
            in_code(USD),
            absent(vec![Reason::declined(condition.into())]),
            "{name}"
        );
        assert_eq!(in_code(CAD), absent(vec![not_in_one_currency()]), "{name}");
    }
}

/// A duration that is not a year gives the year test's reason, which comes
/// before the rule, and makes no read.
#[test]
fn the_year_test_comes_before_the_rule_in_each_piotroski_metric() {
    let half = Period::Duration {
        start: "2024-01-01".into(),
        end: "2024-06-30".into(),
    };
    let rows = vec![
        row(year_end(2023), USD),
        row_but(
            half.clone(),
            USD,
            Concept::NetIncome,
            read_in(CAD, amount(Concept::NetIncome)),
        ),
        row(
            Period::Instant {
                at: "2024-06-30".into(),
            },
            USD,
        ),
    ];
    let hand_over = handed(rows, None);
    for (name, _) in piotroski_joining() {
        assert_eq!(
            at(&hand_over, name, &half),
            absent(vec![Reason::declined("not_a_year".into())]),
            "{name}"
        );
    }
}

/// Where a read states no number, the metric gives that read's reason, as it
/// does in one currency, and the rule is not asked: an amount beside it in
/// another code, which fails a group once every read gives a number, adds no
/// reason.
#[test]
fn a_read_that_states_no_number_is_named_and_the_rule_is_not_asked() {
    let cases: [(&str, (Concept, At), (Concept, At)); 7] = [
        (
            "piotroski_f_delta_roa",
            (Concept::NetIncome, At::Before),
            (Concept::NetIncome, At::Year),
        ),
        (
            "piotroski_f_accrual",
            (Concept::TotalAssets, At::Open),
            (Concept::NetIncome, At::Year),
        ),
        (
            "piotroski_f_delta_margin",
            (Concept::GrossProfit, At::Before),
            (Concept::GrossProfit, At::Year),
        ),
        (
            "piotroski_f_delta_turn",
            (Concept::Revenue, At::Before),
            (Concept::Revenue, At::Year),
        ),
        (
            "piotroski_f_delta_lever",
            (Concept::TotalAssets, At::OpenBefore),
            (Concept::LongTermDebt, At::Close),
        ),
        (
            "piotroski_f_delta_liquid",
            (Concept::CurrentAssets, At::Open),
            (Concept::CurrentAssets, At::Close),
        ),
        (
            SCORE,
            (Concept::CurrentLiabilities, At::Open),
            (Concept::NetIncome, At::Year),
        ),
    ];
    for (name, missing, other) in cases {
        let in_code = |state: &dyn Fn(Concept) -> Resolution, code: &'static str| {
            let rows = two_years_stating(|concept, at| {
                if (concept, at) == missing {
                    state(concept)
                } else if (concept, at) == other {
                    read_in(code, amount(concept))
                } else {
                    read_in(USD, amount(concept))
                }
            });
            at_2024(rows, name)
        };
        let stated = |concept| read_in(USD, amount(concept));
        assert_eq!(
            in_code(&stated, CAD),
            absent(vec![not_in_one_currency()]),
            "{name}"
        );
        let in_usd = in_code(&|_| unknown(), USD);
        assert!(!stands(&in_usd), "{name}: {in_usd:?}");
        assert!(!gives_not_in_one_currency(&in_usd), "{name}: {in_usd:?}");
        assert_eq!(in_code(&|_| unknown(), CAD), in_usd, "{name}");
    }
}

/// Example Maple: its flows are in US dollars from 2022, and its balances from
/// 2023-12-31. The changes in return on assets and in turnover, and the score,
/// read a flow over one year beside the balance the year opens at, and are
/// blank from 2022 to 2024; the change in leverage reads three instants, and
/// is blank at 2023 and 2024. The accrual, margin and liquidity signals read
/// one year's flows or one instant's balances at each year, and are never
/// blank, and nor are the three that ask nothing.
#[test]
fn example_maples_piotroski_metrics_are_absent_over_the_records_spans() {
    let maple = handed(maple(), None);
    let blank: [(&str, &[u16]); 10] = [
        ("piotroski_f_delta_roa", &[2022, 2023, 2024]),
        ("piotroski_f_delta_turn", &[2022, 2023, 2024]),
        (SCORE, &[2022, 2023, 2024]),
        ("piotroski_f_delta_lever", &[2023, 2024]),
        ("piotroski_f_accrual", &[]),
        ("piotroski_f_delta_margin", &[]),
        ("piotroski_f_delta_liquid", &[]),
        ("piotroski_f_roa", &[]),
        ("piotroski_f_cfo", &[]),
        ("piotroski_eq_offer", &[]),
    ];
    for (name, years) in blank {
        for at_year in 2010..=2034 {
            let outcome = at(&maple, name, &year(at_year));
            if years.contains(&at_year) {
                assert_eq!(
                    outcome,
                    absent(vec![not_in_one_currency()]),
                    "{name} at {at_year}"
                );
            } else {
                assert!(stands(&outcome), "{name} at {at_year}: {outcome:?}");
            }
        }
    }
}

/// Every metric the record's table marks **Joins**, by name.
const JOINS: [&str; 38] = [
    "gross_margin",
    "operating_margin",
    "net_margin",
    "interest_coverage",
    "debt_to_equity",
    "liabilities_to_assets",
    "current_ratio",
    "quick_ratio",
    "cash_ratio",
    "dividend_payout_on_earnings",
    "dividend_payout_on_free_cash_flow",
    "dividend_coverage",
    "dividend_payout_per_share",
    "dividend_coverage_per_share",
    "return_on_assets",
    "asset_turnover",
    "return_on_equity",
    "return_on_common_equity",
    "return_on_capital_employed",
    "return_on_invested_capital",
    "retention_per_share",
    "sustainable_growth_on_common_equity",
    "discounted_cash_flow_value_per_share",
    "dividend_growth_rate",
    "dividend_discount_value_per_share",
    "piotroski_f_accrual",
    "piotroski_f_delta_roa",
    "piotroski_f_delta_margin",
    "piotroski_f_delta_turn",
    "piotroski_f_delta_lever",
    "piotroski_f_delta_liquid",
    "piotroski_f_score",
    "altman_working_capital_to_total_assets",
    "altman_retained_earnings_to_total_assets",
    "altman_ebit_to_total_assets",
    "dividend_per_share_increase_years",
    "earnings_per_share_increase_years",
    "graham_working_capital_buying_point",
];

/// Every metric the record's table marks **Cannot**, by name.
const CANNOT: [&str; 5] = [
    "dividend_streak",
    "piotroski_f_roa",
    "piotroski_f_cfo",
    "piotroski_eq_offer",
    "graham_earnings_buying_point",
];

/// The two of [`PRICE_METRICS`] the record's table, at 25 and 28, has carry
/// the reasons of the metric each is built on.
const CARRYING: [&str; 2] = [
    "discounted_cash_flow_margin_of_safety",
    "dividend_discount_margin_of_safety",
];

/// `rows` with every `Value` read in a code of its own, no two alike; a count
/// of shares still names none.
fn each_in_a_code_of_its_own(rows: &[Row]) -> Vec<Row> {
    rows.iter()
        .enumerate()
        .map(|(at, row)| {
            support::row_at(
                row.period().clone(),
                std::array::from_fn(|of| match row.of(Concept::ALL[of]) {
                    Resolution::Value { amount, .. } => read_in(&format!("X{at}-{of}"), amount),
                    other => other.clone(),
                }),
            )
        })
        .collect()
}

fn gives_not_in_one_currency(outcome: &Outcome) -> bool {
    match outcome {
        Outcome::Value { .. } => false,
        Outcome::Absent { reasons } => reasons
            .each()
            .any(|reason| *reason == not_in_one_currency()),
    }
}

/// The whole catalogue, over a history in which every `Value` carries a code
/// of its own and no price is asked. Each metric the hand-over carries is
/// placed in one of the record's three kinds, and a name placed in none or in
/// two turns this red, as a metric added later that joins amounts and asks
/// nothing does. Wherever a metric that joins stands in one currency beside a
/// close in it, it is absent with `not_in_one_currency`; the two margins
/// carry it. The five that cannot join give what they give in one currency,
/// and the other price metrics, with no price, never give the rule's reason.
#[test]
fn every_metric_that_joins_amounts_meets_the_rule_and_no_other_does() {
    let in_usd = rising(2009, 2034, |_| USD, |_| USD);
    let in_its_own = handed(each_in_a_code_of_its_own(&in_usd), None);
    let unpriced_usd = handed(in_usd.clone(), None);
    let priced_usd = handed(
        in_usd,
        Some(crossing(
            "2035-06-29",
            2008,
            2034,
            support::close_currency(),
        )),
    );

    let mut asked: Vec<&str> = Vec::new();
    let mut kept: Vec<&str> = Vec::new();
    for results in in_its_own.results() {
        let period = results.period();
        for metric in results.metrics() {
            let name = &*metric.name;
            let joins = JOINS.contains(&name) || CARRYING.contains(&name);
            let kinds = [
                JOINS.contains(&name),
                CANNOT.contains(&name),
                PRICE_METRICS.contains(&name),
            ];
            assert_eq!(
                kinds.iter().filter(|kind| **kind).count(),
                1,
                "{name} is placed in exactly one kind"
            );
            if joins {
                let one_currency = outcome(&priced_usd, name, period)
                    .expect("the metric is stated at the period in one currency");
                if stands(&one_currency) {
                    asked.push(name);
                    assert!(
                        gives_not_in_one_currency(&metric.outcome),
                        "{name} at {period:?}: {:?}",
                        metric.outcome
                    );
                }
            } else if CANNOT.contains(&name) {
                let one_currency = outcome(&unpriced_usd, name, period)
                    .expect("the metric is stated at the period in one currency");
                if stands(&one_currency) {
                    kept.push(name);
                }
                assert_eq!(metric.outcome, one_currency, "{name} at {period:?}");
            } else {
                assert!(
                    !stands(&metric.outcome) && !gives_not_in_one_currency(&metric.outcome),
                    "{name} at {period:?}: {:?}",
                    metric.outcome
                );
            }
        }
    }
    for name in JOINS.iter().chain(&CARRYING) {
        assert!(
            asked.contains(name),
            "{name} stands nowhere in one currency"
        );
    }
    for name in CANNOT {
        assert!(kept.contains(&name), "{name} stands nowhere");
    }
    for name in JOINS.iter().chain(&CANNOT).chain(&PRICE_METRICS) {
        assert!(
            in_its_own.results().iter().any(|results| results
                .metrics()
                .iter()
                .any(|metric| &*metric.name == *name)),
            "{name} is carried by the hand-over"
        );
    }
}
