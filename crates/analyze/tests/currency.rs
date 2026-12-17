//! The currency rule as a caller reaches it: a close stands beside a figure
//! only where every `Value` the figure reads is shown to be in the close's
//! currency, as `docs/adr/which-currency-a-close-may-stand-beside.md` decides.
//!
//! Every figure, close, code, ticker and filer here is invented. The codes
//! `CAD` and `USD` stand for any two currencies, and nothing here is a real
//! row of a ticker list or a real price.

mod support;

use vfi_analyze::{Settings, analyze};
use vfi_contracts::analyze_store::{HandOver, Names, Outcome, Prices, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Period, Resolution, Row, Rule, SetBy, Silence,
    SourceTag,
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
/// figure at it, and each condition a price metric asks passes.
fn amount(concept: Concept) -> &'static str {
    match concept {
        Concept::EarningsPerShareDiluted => "3.00",
        Concept::DividendsDeclaredPerShare => "0.90",
        Concept::OperatingCashFlow => "100",
        Concept::CapitalExpenditure => "20",
        Concept::CurrentAssets => "50",
        Concept::CurrentLiabilities => "20",
        Concept::ShareholdersEquity => "300",
        Concept::PreferredEquity => "10",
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
    // currencies, and no price stands beside either. The record leaves it
    // shown, and wrong.
    assert_eq!(
        at(&priced, "dividend_growth_rate", &year(2026)),
        figure("0")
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
/// in another currency at one instant and in the close's at the other.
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
        for name in [
            "enterprise_value_to_ebit",
            "enterprise_value_to_ebitda",
            "discounted_cash_flow_margin_of_safety",
        ] {
            assert_eq!(
                at(&hand_over, name, &year(2024)),
                absent(vec![differs(
                    &prices,
                    row_at(&rows, &instant),
                    Concept::ShortTermDebt
                )]),
                "{name} at {instant:?}"
            );
        }
    }
}

/// The dividend discount value reads five years' dividends at the preset, and
/// its margin of safety sets each of them beside the close: at 2025 the
/// window holds 2021, and at 2026 it does not.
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
        absent(vec![differs(
            &prices,
            row_at(&rows, &year(2021)),
            DIVIDENDS
        )])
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
