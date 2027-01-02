//! Altman's Z-score as a caller reaches it: a history and a crossing in, and
//! at each year the score over his five ratios, or the reasons it has none.
//!
//! The figures are the proof of `docs/adr/altman-z-score.md`, worked by hand
//! over its history, beside `docs/adr/share-basis-rule-dates.md`'s preset
//! crossing with a close of 60, computed at the year, unless a test says
//! otherwise. A figure's working is its five products in formula order.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Settings, analyze, catalogue};
use vfi_contracts::analyze_store::{
    BasisUnproven, CoveredRange, HandOver, Names, NoPrice, Notes, Outcome, Prices, Reason, Reasons,
};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};
use vfi_contracts::fetch_analyze::{self, Answer, Crossing, SplitFactor, Splits};

const CIK: &str = "0000320193";

const NAME: &str = "altman_z_score";

/// The four ratios that are metrics, in formula order.
const RATIOS: [&str; 4] = [
    "altman_working_capital_to_total_assets",
    "altman_retained_earnings_to_total_assets",
    "altman_ebit_to_total_assets",
    "altman_market_value_of_equity_to_total_liabilities",
];

/// The score's inputs, in input order.
const INPUTS: [Concept; 8] = [
    Concept::CurrentAssets,
    Concept::CurrentLiabilities,
    Concept::TotalAssets,
    Concept::RetainedEarnings,
    Concept::OperatingIncome,
    Concept::SharesOutstanding,
    Concept::TotalLiabilities,
    Concept::Revenue,
];

const OPENING: &str = "2023-12-31";

const E: &str = "2024-12-31";

const T: &str = "2025-06-30";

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

/// Where the score reads `concept`: a flow over the year, and a balance at the
/// instant the year closes at.
fn read_at(concept: Concept) -> Period {
    match concept {
        Concept::OperatingIncome | Concept::OperatingCashFlow | Concept::Revenue => year(),
        _ => instant(E),
    }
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

/// A row at `period` where each concept is what `stated` gives for it.
fn row(period: Period, stated: impl Fn(Concept) -> Resolution) -> Row {
    support::row_at(period, std::array::from_fn(|at| stated(Concept::ALL[at])))
}

/// The record's worked history: the year, then the instants it opens and
/// closes at. A concept the record states nothing for at a row is `7` there,
/// which no figure under test reads.
fn worked() -> Vec<Row> {
    vec![
        row(year(), |concept| {
            value(match concept {
                Concept::OperatingIncome => "120",
                Concept::Revenue => "1500",
                _ => "7",
            })
        }),
        row(instant(OPENING), |concept| {
            value(match concept {
                Concept::CurrentAssets => "300",
                Concept::CurrentLiabilities => "300",
                Concept::TotalAssets => "800",
                Concept::RetainedEarnings => "200",
                Concept::SharesOutstanding => "8",
                Concept::TotalLiabilities => "450",
                _ => "7",
            })
        }),
        row(instant(E), |concept| {
            value(match concept {
                Concept::CurrentAssets => "400",
                Concept::CurrentLiabilities => "250",
                Concept::TotalAssets => "1000",
                Concept::RetainedEarnings => "300",
                Concept::SharesOutstanding => "10",
                Concept::TotalLiabilities => "500",
                _ => "7",
            })
        }),
    ]
}

/// `rows` with `concept` as `state` at `period`, and nothing else changed.
fn restated(rows: Vec<Row>, period: &Period, concept: Concept, state: &Resolution) -> Vec<Row> {
    assert!(rows.iter().any(|stated| stated.period() == period));
    rows.into_iter()
        .map(|stated| {
            if stated.period() == period {
                row(period.clone(), |other| {
                    if other == concept {
                        state.clone()
                    } else {
                        stated.of(other).clone()
                    }
                })
            } else {
                stated
            }
        })
        .collect()
}

/// The worked history with each of `states` where the score reads it.
fn worked_with(states: &[(Concept, Resolution)]) -> Vec<Row> {
    states.iter().fold(worked(), |rows, (concept, state)| {
        restated(rows, &read_at(*concept), *concept, state)
    })
}

/// The worked history with each of `amounts` where the score reads it.
fn stating(amounts: &[(Concept, &str)]) -> Vec<Row> {
    let states: Vec<_> = amounts
        .iter()
        .map(|(concept, amount)| (*concept, value(amount)))
        .collect();
    worked_with(&states)
}

/// The worked history without the instant dated `date`.
fn without(date: &str) -> Vec<Row> {
    worked()
        .into_iter()
        .filter(|row| row.period() != &instant(date))
        .collect()
}

/// The worked history as a filer of `kind` states it: every concept v2 does
/// not apply to that kind `NotApplicable`.
fn worked_of(kind: Kind) -> Vec<Row> {
    worked()
        .into_iter()
        .map(|stated| {
            row(stated.period().clone(), |concept| {
                match concept.definition().applies_to.excluding(kind) {
                    Some(excluded) => Resolution::NotApplicable { excluded },
                    None => stated.of(concept).clone(),
                }
            })
        })
        .collect()
}

fn answered(asked: &str, traded: &str, close: &str) -> Answer {
    Answer::Price {
        date_asked: asked.into(),
        trading_date: traded.into(),
        close: close.into(),
        retrieved_from: "https://example.invalid/prices".into(),
    }
}

fn split_by_four(date: &str) -> SplitFactor {
    SplitFactor {
        date: date.into(),
        factor: "4.0".into(),
    }
}

fn listed(dates: &[&str]) -> Splits {
    Splits::Listed {
        factors: dates.iter().map(|date| split_by_four(date)).collect(),
    }
}

/// A crossing, which cannot be built without `at_valuation_date`.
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

/// The preset crossing with the valuation date answered as `valuation` and
/// the split list `splits`.
fn preset_with(valuation: Answer, splits: Splits) -> Crossing {
    crossing(valuation, vec![answered(E, E, "50")], splits)
}

/// The preset crossing with the valuation date answered with `close`.
fn closing_at(close: &str) -> Crossing {
    preset_with(answered(T, T, close), listed(&[]))
}

/// The preset crossing with the split list `splits`.
fn split(splits: Splits) -> Crossing {
    preset_with(answered(T, T, "60"), splits)
}

fn handed(rows: Vec<Row>, prices: Option<Crossing>) -> HandOver {
    analyze(History::of(CIK.into(), rows), prices, &Settings::preset())
        .expect("every crossing here names the history's filer")
}

/// `name`'s outcome at `period`, or none where the results there hold no
/// metric of that name.
fn outcome_at(hand_over: &HandOver, period: &Period, name: &str) -> Option<Outcome> {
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

/// The score at `period`.
fn score_at(rows: Vec<Row>, prices: Option<Crossing>, period: &Period) -> Outcome {
    outcome_at(&handed(rows, prices), period, NAME).expect("the score is stated at every duration")
}

/// The score at the year.
fn score(rows: Vec<Row>, prices: Option<Crossing>) -> Outcome {
    score_at(rows, prices, &year())
}

/// The score at the year beside the preset crossing.
fn priced(rows: Vec<Row>) -> Outcome {
    score(rows, Some(closing_at("60")))
}

/// The four ratios at the year, in formula order.
fn ratios(rows: Vec<Row>, prices: Option<Crossing>) -> [Outcome; 4] {
    let hand_over = handed(rows, prices);
    RATIOS.map(|name| {
        outcome_at(&hand_over, &year(), name).expect("each ratio is stated at every duration")
    })
}

/// What the one reason the score of the worked history beside `prices` is
/// absent for names.
fn the_one_reason_names(prices: Crossing) -> Names {
    let Outcome::Absent { reasons } = score(worked(), Some(prices)) else {
        panic!("the score is absent");
    };
    let mut each = reasons.each();
    let first = each.next().expect("an absence has a reason").names();
    assert_eq!(each.next(), None);
    first.clone()
}

fn figure(characters: &str) -> Outcome {
    Outcome::Value {
        figure: characters.into(),
        notes: Notes::none(),
    }
}

/// Absent for each of `reasons`, in their order.
fn absent(reasons: Vec<Reason>) -> Outcome {
    let mut reasons = reasons.into_iter();
    let first = reasons.next().expect("an absence has a reason");
    Outcome::Absent {
        reasons: Reasons::of(first, reasons.collect()),
    }
}

fn declined(condition: &str) -> Outcome {
    absent(vec![Reason::declined(condition.into())])
}

fn not_asked() -> Reason {
    Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked")
}

/// `rows`' row where the score reads `concept`.
fn row_read(rows: &[Row], concept: Concept) -> &Row {
    rows.iter()
        .find(|row| row.period() == &read_at(concept))
        .expect("the history holds the row")
}

/// `concept` is `Unknown` where the score reads it in `rows`.
fn silent(rows: &[Row], concept: Concept) -> Reason {
    let reason = Reason::input_unknown(row_read(rows, concept), concept)
        .expect("the concept is Unknown at the row");
    assert_eq!(
        reason.names(),
        &Names::InputUnknown {
            concept,
            period: read_at(concept),
        }
    );
    reason
}

/// `concept` is `NotApplicable` where the score reads it in `rows`.
fn inapplicable(rows: &[Row], concept: Concept) -> Reason {
    Reason::input_not_applicable(row_read(rows, concept), concept)
        .expect("the concept is NotApplicable at the row")
}

/// The ratios are 150, 300, 120 and 1500 over 1000 and 600 over 500, so 0.18 +
/// 0.42 + 0.396 + 0.72 + 1.4985. A fifth coefficient of one would give
/// `3.216`, and the first four ratios left as fractions `1.51566`.
#[test]
fn the_score_is_the_final_function_over_percentages() {
    assert_eq!(priced(worked()), figure("3.2145"));
}

#[test]
fn the_opening_balances_enter_no_figure() {
    for concept in INPUTS {
        let rows = restated(worked(), &instant(OPENING), concept, &value("1"));
        assert_eq!(priced(rows), figure("3.2145"), "{concept:?}");
    }
    assert_eq!(priced(without(OPENING)), figure("3.2145"));
}

/// −0.06 − 0.56 − 0.264 + 0.72 + 1.4985, and with the count at 1 and revenue at
/// 300, −0.06 − 0.56 − 0.264 + 0.072 + 0.2997.
#[test]
fn negative_terms_are_values_and_a_score_below_zero_keeps_its_sign() {
    let terms = [
        (Concept::CurrentAssets, "200"),
        (Concept::RetainedEarnings, "-400"),
        (Concept::OperatingIncome, "-80"),
    ];
    assert_eq!(priced(stating(&terms)), figure("1.3345"));

    let [current_assets, retained_earnings, operating_income] = terms;
    assert_eq!(
        priced(stating(&[
            current_assets,
            retained_earnings,
            operating_income,
            (Concept::SharesOutstanding, "1"),
            (Concept::Revenue, "300"),
        ])),
        figure("-0.5123")
    );
}

/// The first four products are 1.716, and the fifth 0 and −1.4985.
#[test]
fn revenue_of_zero_and_below_is_a_value() {
    for (revenue, expected) in [("0", "1.716"), ("-1500", "0.2175")] {
        assert_eq!(
            priced(stating(&[(Concept::Revenue, revenue)])),
            figure(expected),
            "{revenue}"
        );
    }
}

/// The fourth ratio is 600 over 2000, 0.3, so 0.18 + 0.42 + 0.396 + 0.18 +
/// 1.4985.
#[test]
fn total_liabilities_above_total_assets_are_a_value() {
    assert_eq!(
        priced(stating(&[(Concept::TotalLiabilities, "2000")])),
        figure("2.6745")
    );
}

/// The first ratio is 7 over 3, which no decimal states. 1.2 times it is 2.8
/// and 1.4 times the second, −2, is −2.8, so the score is the fourth product
/// alone, 0.6 × 60 ÷ 1000. A first ratio rounded to the digits a figure is
/// written to leaves `0.0359…96`.
#[test]
fn no_ratio_is_rounded_before_its_coefficient() {
    assert_eq!(
        priced(stating(&[
            (Concept::CurrentAssets, "257"),
            (Concept::TotalAssets, "3"),
            (Concept::RetainedEarnings, "-6"),
            (Concept::OperatingIncome, "0"),
            (Concept::SharesOutstanding, "1"),
            (Concept::TotalLiabilities, "1000"),
            (Concept::Revenue, "0"),
        ])),
        figure("0.036")
    );
}

#[test]
fn each_condition_declines_the_score() {
    for (concept, amount, condition) in [
        (Concept::TotalAssets, "0", "zero_total_assets"),
        (Concept::TotalAssets, "-1000", "negative_total_assets"),
        (
            Concept::SharesOutstanding,
            "0",
            "non_positive_shares_outstanding",
        ),
        (
            Concept::SharesOutstanding,
            "-10",
            "non_positive_shares_outstanding",
        ),
        (Concept::TotalLiabilities, "0", "zero_total_liabilities"),
        (
            Concept::TotalLiabilities,
            "-500",
            "negative_total_liabilities",
        ),
    ] {
        assert_eq!(
            priced(stating(&[(concept, amount)])),
            declined(condition),
            "{concept:?} {amount}"
        );
    }
    for close in ["0", "-1"] {
        assert_eq!(
            score(worked(), Some(closing_at(close))),
            declined("non_positive_close"),
            "{close}"
        );
    }
}

#[test]
fn the_first_condition_that_holds_is_the_one_reason() {
    for (close, amounts, condition) in [
        ("0", vec![(Concept::TotalAssets, "0")], "zero_total_assets"),
        (
            "0",
            vec![(Concept::SharesOutstanding, "0")],
            "non_positive_close",
        ),
        (
            "60",
            vec![
                (Concept::SharesOutstanding, "0"),
                (Concept::TotalLiabilities, "0"),
            ],
            "non_positive_shares_outstanding",
        ),
        (
            "60",
            vec![
                (Concept::TotalAssets, "-1000"),
                (Concept::TotalLiabilities, "0"),
            ],
            "negative_total_assets",
        ),
    ] {
        assert_eq!(
            score(stating(&amounts), Some(closing_at(close))),
            declined(condition),
            "{close} beside {amounts:?}"
        );
    }

    let [_, _, _, fourth] = ratios(
        stating(&[(Concept::TotalAssets, "0")]),
        Some(closing_at("0")),
    );
    assert_eq!(fourth, declined("non_positive_close"));
}

#[test]
fn a_condition_is_asked_only_where_every_read_and_the_price_read_gave_a_number() {
    let rows = stating(&[(Concept::TotalAssets, "0")]);
    assert_eq!(score(rows.clone(), None), absent(vec![not_asked()]));
    let [first, ..] = ratios(rows, None);
    assert_eq!(first, declined("zero_total_assets"));

    let rows = worked_with(&[
        (Concept::TotalAssets, value("0")),
        (Concept::Revenue, unknown()),
    ]);
    assert_eq!(
        priced(rows.clone()),
        absent(vec![silent(&rows, Concept::Revenue)])
    );
}

#[test]
fn no_crossing_is_not_asked_while_the_first_three_ratios_stand() {
    assert_eq!(score(worked(), None), absent(vec![not_asked()]));
    assert_eq!(
        not_asked().names(),
        &Names::NoPrice {
            no_price: NoPrice::NotAsked {}
        }
    );
    let [first, second, third, _] = ratios(worked(), None);
    assert_eq!([first, second, third], ["0.15", "0.3", "0.12"].map(figure));
}

#[test]
fn the_valuation_date_answered_with_an_absence_is_answered_absent_carrying_the_date_asked() {
    let absence = Answer::Absence {
        date_asked: T.into(),
        reason: fetch_analyze::Reason::NoClose {},
    };
    assert_eq!(
        the_one_reason_names(preset_with(absence, listed(&[]))),
        Names::NoPrice {
            no_price: NoPrice::AnsweredAbsent {
                date_asked: T.into()
            }
        }
    );
}

#[test]
fn the_split_list_absent_is_splits_absent() {
    let crossing = split(Splits::Absence {
        reason: fetch_analyze::Reason::NoKey {},
    });
    let reason = Reason::splits_absent(&crossing).expect("the split list is an absence");
    assert_eq!(score(worked(), Some(crossing)), absent(vec![reason]));
}

#[test]
fn the_valuation_date_alone_is_not_covered_and_never_date_not_asked() {
    let alone = crossing(answered(T, T, "60"), vec![], listed(&[]));
    assert_eq!(Reason::date_not_asked(&alone, T), None);
    assert_eq!(
        the_one_reason_names(alone),
        Names::BasisUnproven {
            basis_unproven: BasisUnproven::NotCovered {
                covered_range: CoveredRange {
                    from: T.into(),
                    through: T.into(),
                },
                period_end: E.into(),
                trading_date: T.into(),
            },
        }
    );
}

#[test]
fn a_split_on_or_after_the_years_end_is_split_within_naming_the_split() {
    for date in ["2025-03-14", E] {
        assert_eq!(
            the_one_reason_names(split(listed(&[date]))),
            Names::BasisUnproven {
                basis_unproven: BasisUnproven::SplitWithin {
                    split: split_by_four(date),
                    period_end: E.into(),
                    trading_date: T.into(),
                },
            },
            "{date}"
        );
    }
}

#[test]
fn a_split_inside_the_year_and_before_its_end_changes_nothing() {
    assert_eq!(
        score(worked(), Some(split(listed(&["2024-06-15"])))),
        figure("3.2145")
    );
}

#[test]
fn the_paired_closes_trading_date_outside_the_grammar_declines() {
    assert_eq!(
        score(
            worked(),
            Some(preset_with(answered(T, "2025-6-30", "60"), listed(&[])))
        ),
        declined("share_basis_date_not_a_date")
    );
}

#[test]
fn a_close_or_an_input_outside_the_decimal_grammar_declines() {
    assert_eq!(
        score(worked(), Some(closing_at("1e2"))),
        declined("input_not_a_decimal")
    );
    for concept in INPUTS {
        assert_eq!(
            priced(stating(&[(concept, "1e2")])),
            declined("input_not_a_decimal"),
            "{concept:?}"
        );
    }
}

#[test]
fn a_missing_closing_instant_gives_one_reason_for_each_balance_and_none_for_a_flow() {
    assert_eq!(
        priced(without(E)),
        absent(vec![Reason::no_period(year(), "closing_instant".into()); 6])
    );
}

/// Retained earnings read as zero would give `2.7945`.
#[test]
fn each_input_unknown_in_turn_is_named_alone() {
    for concept in INPUTS {
        let rows = worked_with(&[(concept, unknown())]);
        assert_eq!(
            priced(rows.clone()),
            absent(vec![silent(&rows, concept)]),
            "{concept:?}"
        );
    }
}

/// A `no_period` names no concept, so the missing instant above cannot show
/// the order its six stand in, and this does.
#[test]
fn every_input_unknown_gives_eight_reasons_in_input_order_before_the_price_reads() {
    let rows = worked_with(&INPUTS.map(|concept| (concept, unknown())));
    let reasons = INPUTS
        .iter()
        .map(|concept| silent(&rows, *concept))
        .chain([not_asked()])
        .collect();
    assert_eq!(score(rows, None), absent(reasons));
}

#[test]
fn the_reads_reasons_stand_before_the_price_reads_while_each_ratio_gives_its_own() {
    let rows = worked_with(&[
        (Concept::RetainedEarnings, unknown()),
        (Concept::Revenue, unknown()),
    ]);
    let retained_earnings = silent(&rows, Concept::RetainedEarnings);
    assert_eq!(
        score(rows.clone(), None),
        absent(vec![
            retained_earnings.clone(),
            silent(&rows, Concept::Revenue),
            not_asked()
        ])
    );
    let [_, second, _, fourth] = ratios(rows, None);
    assert_eq!(second, absent(vec![retained_earnings]));
    assert_eq!(fourth, absent(vec![not_asked()]));
}

#[test]
fn the_preferred_claim_is_not_read() {
    for state in [value("500"), unknown()] {
        assert_eq!(
            priced(worked_with(&[(Concept::PreferredEquity, state.clone())])),
            figure("3.2145"),
            "{state:?}"
        );
    }
}

#[test]
fn a_filer_of_each_kind_has_the_score_only_where_all_five_ratios_have_their_concepts() {
    assert_eq!(Kind::ALL.len(), 5);
    for kind in Kind::ALL.iter().copied() {
        let lacking: &[Concept] = match kind {
            Kind::Operating => &[],
            Kind::Reit => &[Concept::CurrentAssets, Concept::CurrentLiabilities],
            Kind::Bank | Kind::Insurer | Kind::InvestmentCompany => &[
                Concept::CurrentAssets,
                Concept::CurrentLiabilities,
                Concept::OperatingIncome,
            ],
        };
        let rows = worked_of(kind);
        let expected = if lacking.is_empty() {
            figure("3.2145")
        } else {
            absent(
                lacking
                    .iter()
                    .map(|concept| inapplicable(&rows, *concept))
                    .collect(),
            )
        };
        assert_eq!(priced(rows), expected, "{kind:?}");
    }
}

#[test]
fn a_quarter_whose_every_input_is_unknown_gives_not_a_year_alone() {
    let quarter = duration("2024-10-01", E);
    let rows = [quarter.clone(), instant("2024-09-30"), instant(E)]
        .map(|period| row(period, |_| unknown()))
        .to_vec();
    assert_eq!(score_at(rows, None, &quarter), declined("not_a_year"));
}

#[test]
fn a_year_whose_start_is_outside_the_grammar_gives_start_not_a_date_alone() {
    let misdated = duration("2024-1-01", E);
    let rows = [misdated.clone(), instant(OPENING), instant(E)]
        .map(|period| row(period, |_| unknown()))
        .to_vec();
    assert_eq!(
        score_at(rows, None, &misdated),
        declined("start_not_a_date")
    );
}

#[test]
fn an_instant_carries_no_score() {
    let hand_over = handed(worked(), Some(closing_at("60")));
    for date in [OPENING, E] {
        assert_eq!(outcome_at(&hand_over, &instant(date), NAME), None, "{date}");
    }
}

/// Market capitalisation is 600 at the close of the year and 480 at its
/// opening, so 540 averaged: 600 over 500 less 100, 540 over 1500, and 540
/// over 277 less 7. Then 500 over 1000, and 1500 over the average of 800 and
/// 1000.
#[test]
fn the_metrics_that_read_the_scores_terms_stand_beside_it() {
    let rows = stating(&[
        (Concept::ShareholdersEquity, "500"),
        (Concept::PreferredEquity, "100"),
        (Concept::OperatingCashFlow, "277"),
    ]);
    let preset = || Some(closing_at("60"));
    assert_eq!(
        ratios(rows.clone(), preset()),
        ["0.15", "0.3", "0.12", "1.2"].map(figure)
    );
    let hand_over = handed(rows, preset());
    for (period, name, expected) in [
        (year(), NAME, "3.2145"),
        (instant(E), "price_to_common_book", "1.5"),
        (year(), "price_to_sales", "0.36"),
        (year(), "price_to_free_cash_flow", "2"),
        (instant(E), "liabilities_to_assets", "0.5"),
        (
            year(),
            "asset_turnover",
            "1.666666666666666666666666666666667",
        ),
    ] {
        assert_eq!(
            outcome_at(&hand_over, &period, name),
            Some(figure(expected)),
            "{name}"
        );
    }
}

#[test]
fn adding_the_score_adds_no_setting_and_keeps_the_version() {
    let premises = handed(worked(), Some(closing_at("60"))).premises().clone();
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

/// The six parts of `name` as a reader is shown them, each of them written.
fn parts(name: &str) -> [String; 6] {
    let metric = catalogue()
        .metrics
        .into_iter()
        .find(|metric| metric.name == name)
        .expect("the catalogue holds the metric");
    [
        &metric.plain_name,
        &metric.measures,
        &metric.high,
        &metric.low,
        &metric.misleads,
        &metric.source,
    ]
    .map(|part| shown(part).unwrap_or_else(|| panic!("{name} has a part not yet written")))
}

#[test]
fn every_part_of_the_score_is_written_and_its_source_says_whose_method_it_is() {
    let [.., source] = parts(NAME);
    assert!(source.contains("It is one author's method."), "{source}");
}

/// The bound a ranking offers is page 18's, and no upper one is printed.
#[test]
fn a_low_score_is_read_beside_the_one_cut_off_the_author_advocates() {
    let [_, _, high, low, ..] = parts(NAME);
    assert!(low.contains("a score of 1.81, which he calls"), "{low}");
    assert!(!high.contains(|c: char| c.is_ascii_digit()), "{high}");
}

/// A close ten higher adds 0.006 times 20, which is 0.12.
#[test]
fn the_score_moves_with_the_close() {
    for (close, expected) in [("50", "3.0945"), ("60", "3.2145"), ("70", "3.3345")] {
        assert_eq!(
            score(worked(), Some(closing_at(close))),
            figure(expected),
            "{close}"
        );
    }
}

/// Another 1000 of revenue over assets of 1000 adds 0.999.
#[test]
fn sales_alone_raise_the_score() {
    assert_eq!(
        priced(stating(&[(Concept::Revenue, "2500")])),
        figure("4.2135")
    );
}

#[test]
fn the_flows_are_read_from_the_year_alone() {
    for before in ["-900", "900"] {
        let mut rows = worked();
        rows.push(row(duration("2023-01-01", "2023-12-31"), |_| value(before)));
        assert_eq!(priced(rows), figure("3.2145"), "{before}");
    }
}

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

const TOTAL_ASSETS: ExplainedBy = ExplainedBy::Concept(Concept::TotalAssets);
const TOTAL_LIABILITIES: ExplainedBy = ExplainedBy::Concept(Concept::TotalLiabilities);
const RETAINED: ExplainedBy = ExplainedBy::Concept(Concept::RetainedEarnings);
const OPERATING_INCOME: ExplainedBy = ExplainedBy::Concept(Concept::OperatingIncome);
const PREFERRED: ExplainedBy = ExplainedBy::Concept(Concept::PreferredEquity);
const OUTSTANDING: ExplainedBy = ExplainedBy::Concept(Concept::SharesOutstanding);
const REVENUE: ExplainedBy = ExplainedBy::Concept(Concept::Revenue);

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

#[test]
fn the_score_names_each_term_it_uses() {
    names_its_terms(
        NAME,
        [
            &[],
            &[
                ("distress", Term("distress")),
                ("profit", Term("profit")),
                ("shares", Term("share")),
            ],
            &[("distress", Term("distress"))],
            &[(PASSAGE, Term("distress"))],
            &[
                ("sales", REVENUE),
                ("shares", Term("share")),
                ("share price", Term("share_price")),
                ("Preferred shares", PREFERRED),
                ("liabilities", TOTAL_LIABILITIES),
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("investment companies", Term("investment_company")),
                ("real estate investment trusts", Term("reit")),
            ],
            &[(PASSAGE, Term("discriminant_function"))],
        ],
        &[
            Term("distress"),
            Term("profit"),
            Term("share"),
            REVENUE,
            Term("share_price"),
            PREFERRED,
            TOTAL_LIABILITIES,
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
            Term("reit"),
            Term("discriminant_function"),
            TOTAL_ASSETS,
            Term("working_capital"),
            RETAINED,
            OPERATING_INCOME,
            Term("market_capitalisation"),
            Term("unadjusted_close"),
            Term("valuation_date"),
            OUTSTANDING,
            Term("instant"),
            Term("preferred_claim"),
        ],
    );
}
