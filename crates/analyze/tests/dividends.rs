//! Dividend payout on earnings, payout on free cash flow and dividend coverage
//! in their total form as a caller reaches them: a history in, and at each
//! duration period each figure or the reasons it has none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row, SetBy, Silence,
};

const CIK: &str = "0000320193";

const DIVIDENDS: [&str; 3] = [
    "dividend_payout_on_earnings",
    "dividend_payout_on_free_cash_flow",
    "dividend_coverage",
];

fn year_end() -> Period {
    Period::Instant {
        at: "2025-09-27".into(),
    }
}

fn fiscal_year() -> Period {
    Period::Duration {
        start: "2024-09-29".into(),
        end: "2025-09-27".into(),
    }
}

fn value(amount: &str) -> Resolution {
    support::read(amount)
}

/// The figure `dividends_paid`'s conditional silence reading sets where the
/// period is silent on both its members.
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

/// A row at `period` with each of `given` as stated, and every other concept
/// a value no metric under test reads as one of these.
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

fn handed(rows: Vec<Row>) -> HandOver {
    analyze(History::of(CIK.into(), rows), None, &Settings::preset())
        .expect("no crossing is handed")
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

/// `name`'s outcome over one fiscal year with `given` stated.
fn outcome(name: &str, given: &[(Concept, Resolution)]) -> Outcome {
    let hand_over = handed(vec![row(fiscal_year(), given)]);
    outcome_at(&hand_over, &fiscal_year(), name).expect("the metric is stated at a duration")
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

fn declined(condition: &str) -> Reason {
    Reason::declined(condition.into())
}

#[test]
fn dividends_paid_over_net_income_is_the_payout_on_earnings() {
    assert_eq!(
        outcome(
            "dividend_payout_on_earnings",
            &[
                (Concept::DividendsPaid, value("1")),
                (Concept::NetIncome, value("4")),
            ]
        ),
        figure("0.25")
    );
}

#[test]
fn a_payout_on_earnings_that_does_not_terminate_is_written_to_the_precision() {
    let third = format!("0.{}", "3".repeat(34));
    assert_eq!(
        outcome(
            "dividend_payout_on_earnings",
            &[
                (Concept::DividendsPaid, value("1")),
                (Concept::NetIncome, value("3")),
            ]
        ),
        figure(&third)
    );
}

#[test]
fn a_net_loss_gives_a_negative_payout_on_earnings() {
    assert_eq!(
        outcome(
            "dividend_payout_on_earnings",
            &[
                (Concept::DividendsPaid, value("2")),
                (Concept::NetIncome, value("-4")),
            ]
        ),
        figure("-0.5")
    );
}

#[test]
fn net_income_over_dividends_paid_is_the_coverage() {
    assert_eq!(
        outcome(
            "dividend_coverage",
            &[
                (Concept::NetIncome, value("9")),
                (Concept::DividendsPaid, value("4")),
            ]
        ),
        figure("2.25")
    );
}

#[test]
fn dividends_paid_over_operating_cash_flow_less_capital_expenditure_is_the_payout_on_free_cash_flow()
 {
    assert_eq!(
        outcome(
            "dividend_payout_on_free_cash_flow",
            &[
                (Concept::DividendsPaid, value("1")),
                (Concept::OperatingCashFlow, value("7")),
                (Concept::CapitalExpenditure, value("3")),
            ]
        ),
        figure("0.25")
    );
}

#[test]
fn a_negative_free_cash_flow_gives_a_negative_payout_on_it() {
    assert_eq!(
        outcome(
            "dividend_payout_on_free_cash_flow",
            &[
                (Concept::DividendsPaid, value("1")),
                (Concept::OperatingCashFlow, value("2")),
                (Concept::CapitalExpenditure, value("3")),
            ]
        ),
        figure("-1")
    );
}

#[test]
fn dividends_paid_a_silence_reading_set_to_zero_give_payouts_of_zero_and_decline_the_coverage() {
    let given = [
        (Concept::DividendsPaid, silent_zero()),
        (Concept::NetIncome, value("4")),
        (Concept::OperatingCashFlow, value("7")),
        (Concept::CapitalExpenditure, value("3")),
    ];
    assert_eq!(outcome("dividend_payout_on_earnings", &given), figure("0"));
    assert_eq!(
        outcome("dividend_payout_on_free_cash_flow", &given),
        figure("0")
    );
    assert_eq!(
        outcome("dividend_coverage", &given),
        absent(declined("zero_dividends_paid"), Vec::new())
    );
}

#[test]
fn a_zero_net_income_declines_the_payout_on_earnings_and_not_the_coverage() {
    for zero in ["0", "-0", "0.000"] {
        let given = [
            (Concept::DividendsPaid, value("2")),
            (Concept::NetIncome, value(zero)),
            (Concept::OperatingCashFlow, value("7")),
            (Concept::CapitalExpenditure, value("3")),
        ];
        assert_eq!(
            outcome("dividend_payout_on_earnings", &given),
            absent(declined("zero_net_income"), Vec::new()),
            "{zero}"
        );
        assert_eq!(outcome("dividend_coverage", &given), figure("0"), "{zero}");
        assert_eq!(
            outcome("dividend_payout_on_free_cash_flow", &given),
            figure("0.5"),
            "{zero}"
        );
    }
}

#[test]
fn a_zero_free_cash_flow_declines_the_payout_on_it_under_its_own_condition() {
    for (operating_cash_flow, capital_expenditure) in [("3", "3"), ("3.0", "3.00"), ("0", "0")] {
        let given = [
            (Concept::DividendsPaid, value("1")),
            (Concept::NetIncome, value("4")),
            (Concept::OperatingCashFlow, value(operating_cash_flow)),
            (Concept::CapitalExpenditure, value(capital_expenditure)),
        ];
        assert_eq!(
            outcome("dividend_payout_on_free_cash_flow", &given),
            absent(declined("zero_free_cash_flow"), Vec::new()),
            "{operating_cash_flow} less {capital_expenditure}"
        );
        assert_eq!(
            outcome("dividend_payout_on_earnings", &given),
            figure("0.25")
        );
    }
}

#[test]
fn an_unknown_capital_expenditure_makes_the_payout_on_free_cash_flow_alone_absent_naming_it() {
    let given = [
        (Concept::DividendsPaid, value("1")),
        (Concept::NetIncome, value("4")),
        (Concept::OperatingCashFlow, value("7")),
        (Concept::CapitalExpenditure, unknown()),
    ];
    let at = row(fiscal_year(), &given);
    let reason = Reason::input_unknown(&at, Concept::CapitalExpenditure)
        .expect("capital expenditure is Unknown at the row");
    assert_eq!(
        outcome("dividend_payout_on_free_cash_flow", &given),
        absent(reason, Vec::new())
    );
    assert_eq!(
        outcome("dividend_payout_on_earnings", &given),
        figure("0.25")
    );
    assert_eq!(outcome("dividend_coverage", &given), figure("4"));
}

#[test]
fn an_unknown_net_income_makes_both_its_metrics_absent_naming_it() {
    let given = [
        (Concept::DividendsPaid, value("1")),
        (Concept::NetIncome, unknown()),
        (Concept::OperatingCashFlow, value("7")),
        (Concept::CapitalExpenditure, value("3")),
    ];
    let at = row(fiscal_year(), &given);
    let reason = || {
        Reason::input_unknown(&at, Concept::NetIncome).expect("net income is Unknown at the row")
    };
    assert_eq!(
        outcome("dividend_payout_on_earnings", &given),
        absent(reason(), Vec::new())
    );
    assert_eq!(
        outcome("dividend_coverage", &given),
        absent(reason(), Vec::new())
    );
    assert_eq!(
        outcome("dividend_payout_on_free_cash_flow", &given),
        figure("0.25")
    );
}

#[test]
fn every_input_absent_gives_a_reason_for_each_in_each_entrys_order() {
    let given = [
        (Concept::DividendsPaid, unknown()),
        (Concept::NetIncome, unknown()),
        (Concept::OperatingCashFlow, unknown()),
        (Concept::CapitalExpenditure, unknown()),
    ];
    let at = row(fiscal_year(), &given);
    let unknown =
        |concept| Reason::input_unknown(&at, concept).expect("the concept is Unknown at the row");

    assert_eq!(
        outcome("dividend_payout_on_free_cash_flow", &given),
        absent(
            unknown(Concept::DividendsPaid),
            vec![
                unknown(Concept::OperatingCashFlow),
                unknown(Concept::CapitalExpenditure)
            ]
        )
    );
    assert_eq!(
        outcome("dividend_payout_on_earnings", &given),
        absent(
            unknown(Concept::DividendsPaid),
            vec![unknown(Concept::NetIncome)]
        )
    );
    assert_eq!(
        outcome("dividend_coverage", &given),
        absent(
            unknown(Concept::NetIncome),
            vec![unknown(Concept::DividendsPaid)]
        )
    );
}

#[test]
fn an_amount_outside_the_grammar_is_declined_once_per_such_input() {
    let given = [
        (Concept::DividendsPaid, value("1")),
        (Concept::NetIncome, value("1e9")),
        (Concept::OperatingCashFlow, value("1,000")),
        (Concept::CapitalExpenditure, value("0x3")),
    ];
    let not_a_decimal = || declined("input_not_a_decimal");
    assert_eq!(
        outcome("dividend_payout_on_free_cash_flow", &given),
        absent(not_a_decimal(), vec![not_a_decimal()])
    );
    assert_eq!(
        outcome("dividend_payout_on_earnings", &given),
        absent(not_a_decimal(), Vec::new())
    );
    assert_eq!(
        outcome("dividend_coverage", &given),
        absent(not_a_decimal(), Vec::new())
    );
}

#[test]
fn an_instant_period_carries_none_of_the_three() {
    let given = [
        (Concept::DividendsPaid, value("1")),
        (Concept::NetIncome, value("4")),
        (Concept::OperatingCashFlow, value("7")),
        (Concept::CapitalExpenditure, value("3")),
    ];
    let hand_over = handed(vec![row(year_end(), &given), row(fiscal_year(), &given)]);
    for name in DIVIDENDS {
        assert_eq!(outcome_at(&hand_over, &year_end(), name), None, "{name}");
        assert!(
            outcome_at(&hand_over, &fiscal_year(), name).is_some(),
            "{name}"
        );
    }
}

#[test]
fn every_earlier_metric_is_computed_as_before_beside_them() {
    let given = [
        (Concept::GrossProfit, value("2")),
        (Concept::OperatingIncome, value("3")),
        (Concept::NetIncome, value("-1")),
        (Concept::Revenue, value("8")),
        (Concept::InterestExpense, value("4")),
        (Concept::ShortTermDebt, value("2")),
        (Concept::LongTermDebt, value("3")),
        (Concept::ShareholdersEquity, value("4")),
        (Concept::TotalLiabilities, value("3")),
        (Concept::TotalAssets, value("4")),
        (Concept::CurrentAssets, value("9")),
        (Concept::Inventory, value("1")),
        (Concept::CashAndEquivalents, value("2")),
        (Concept::CurrentLiabilities, value("4")),
        (Concept::DividendsPaid, value("1")),
        (Concept::OperatingCashFlow, value("7")),
        (Concept::CapitalExpenditure, value("3")),
    ];
    let hand_over = handed(vec![row(year_end(), &given), row(fiscal_year(), &given)]);
    for (period, name, characters) in [
        (fiscal_year(), "gross_margin", "0.25"),
        (fiscal_year(), "operating_margin", "0.375"),
        (fiscal_year(), "net_margin", "-0.125"),
        (fiscal_year(), "interest_coverage", "0.75"),
        (year_end(), "debt_to_equity", "1.25"),
        (year_end(), "liabilities_to_assets", "0.75"),
        (year_end(), "current_ratio", "2.25"),
        (year_end(), "quick_ratio", "2"),
        (year_end(), "cash_ratio", "0.5"),
        (fiscal_year(), "dividend_payout_on_earnings", "-1"),
        (fiscal_year(), "dividend_payout_on_free_cash_flow", "0.25"),
        (fiscal_year(), "dividend_coverage", "-1"),
    ] {
        assert_eq!(
            outcome_at(&hand_over, &period, name),
            Some(figure(characters)),
            "{name}"
        );
    }
}

#[test]
fn adding_the_metrics_adds_no_setting_and_keeps_the_version() {
    let premises = handed(vec![row(fiscal_year(), &[])]).premises().clone();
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

/// The six parts a reader is shown of `name`, each of them written: its
/// name, what it measures, a high figure, a low one, where it misleads and
/// its source.
fn six(name: &str) -> [String; 6] {
    let catalogue = catalogue();
    let metric = catalogue
        .metrics
        .iter()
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

/// `outcome`'s figure as a reader is shown a figure of `name`.
fn as_shown(outcome: Outcome, name: &str) -> String {
    let Outcome::Value { figure, .. } = outcome else {
        panic!("{name} is a figure over the period");
    };
    shorter(&figure, Figure::Metric(name), catalogue().shown.digits)
        .expect("the catalogue holds the metric")
        .characters()
        .to_string()
}

/// The sentence and the account of the condition `name`, each written.
fn condition(name: &str) -> [String; 2] {
    let told = catalogue()
        .conditions
        .into_iter()
        .find(|condition| condition.name == name)
        .expect("the catalogue holds the condition");
    [
        shown(&told.said).expect("the sentence is written"),
        told.account
            .as_ref()
            .and_then(shown)
            .expect("the account is written"),
    ]
}

/// Each metric that asks the condition `name`.
fn asking(name: &str) -> Vec<&'static str> {
    catalogue()
        .metrics
        .iter()
        .filter(|metric| metric.conditions.iter().any(|asked| asked.name == name))
        .map(|metric| metric.name)
        .collect()
}

/// Net income, dividends paid, operating cash flow and capital expenditure,
/// as stated.
fn stated([profit, paid, operating, capital]: [&str; 4]) -> [(Concept, Resolution); 4] {
    [
        (Concept::NetIncome, value(profit)),
        (Concept::DividendsPaid, value(paid)),
        (Concept::OperatingCashFlow, value(operating)),
        (Concept::CapitalExpenditure, value(capital)),
    ]
}

#[test]
fn every_part_of_the_three_is_written_and_each_name_says_who_was_paid() {
    let names = DIVIDENDS.map(|name| {
        let [plain_name, ..] = six(name);
        plain_name
    });
    assert_eq!(
        names,
        [
            "Dividend payout on earnings (paid, all shareholders)",
            "Dividend payout on free cash flow (paid, all shareholders)",
            "Dividend coverage (paid, all shareholders)",
        ]
    );
}

#[test]
fn each_source_says_where_the_form_is_from_or_that_it_is_the_tools_own() {
    let [.., source] = six("dividend_payout_on_earnings");
    assert!(source.contains("\"Dividends/ Net Income\" (Damodaran, A., "));
    assert!(source.contains("row \"Dividend Payout\")"), "{source}");
    assert!(source.contains("It is one author's account."), "{source}");
    for name in ["dividend_payout_on_free_cash_flow", "dividend_coverage"] {
        let [.., source] = six(name);
        assert!(
            source.starts_with("No source opened for this figure defines it."),
            "{name}: {source}"
        );
        assert!(source.contains("The form is the tool's own."), "{name}");
    }
}

/// The amounts each example invents, handed to analyze as a filer's.
#[test]
fn each_example_of_the_three_shows_the_figure_analyze_gives() {
    let given = stated(["400", "100", "500", "300"]);
    for (name, example) in [
        (
            "dividend_payout_on_earnings",
            "An invented company makes a profit of $400 and pays dividends of $100. Its payout is ",
        ),
        (
            "dividend_payout_on_free_cash_flow",
            "An invented company's business brings in $500 of cash. It spends $300 on equipment \
             and pays dividends of $100. Its payout on free cash flow is ",
        ),
        (
            "dividend_coverage",
            "An invented company makes a profit of $400 and pays dividends of $100. Its coverage \
             is ",
        ),
    ] {
        let [_, measures, ..] = six(name);
        let worked = as_shown(outcome(name, &given), name);
        assert!(
            measures.ends_with(&format!("{example}{worked}.")),
            "{name}: {measures}"
        );
    }
}

#[test]
fn a_reading_of_the_payout_on_earnings_is_given_as_its_authors_and_not_as_advice() {
    let [_, _, high, low, ..] = six("dividend_payout_on_earnings");
    for part in [high, low] {
        assert!(part.contains("Damodaran writes"), "{part}");
        assert!(
            part.contains("That is his account, and not advice."),
            "{part}"
        );
    }
}

#[test]
fn the_other_two_say_the_tool_does_not_know_how_a_high_or_a_low_figure_is_read() {
    for name in ["dividend_payout_on_free_cash_flow", "dividend_coverage"] {
        let [_, _, high, low, ..] = six(name);
        assert!(
            high.contains("Beyond that, the tool does not know how to read a high figure."),
            "{name}: {high}"
        );
        assert!(
            low.contains("Beyond that, the tool does not know how to read a low figure."),
            "{name}: {low}"
        );
    }
}

#[test]
fn a_dividend_above_the_profit_gives_a_payout_above_one_and_a_coverage_below_one() {
    for (profit, payout, coverage) in [("4", "1.25", "0.8"), ("5", "1", "1"), ("8", "0.625", "1.6")]
    {
        let given = stated([profit, "5", "7", "3"]);
        assert_eq!(
            outcome("dividend_payout_on_earnings", &given),
            figure(payout)
        );
        assert_eq!(outcome("dividend_coverage", &given), figure(coverage));
    }
}

#[test]
fn a_dividend_above_free_cash_flow_gives_a_payout_on_it_above_one() {
    for (paid, payout) in [("5", "1.25"), ("4", "1"), ("3", "0.75")] {
        assert_eq!(
            outcome(
                "dividend_payout_on_free_cash_flow",
                &stated(["4", paid, "7", "3"])
            ),
            figure(payout)
        );
    }
}

#[test]
fn a_loss_gives_a_payout_on_earnings_and_a_coverage_below_zero_where_a_dividend_was_paid() {
    let given = stated(["-4", "2", "7", "3"]);
    assert_eq!(
        outcome("dividend_payout_on_earnings", &given),
        figure("-0.5")
    );
    assert_eq!(outcome("dividend_coverage", &given), figure("-2"));
    assert_eq!(
        outcome("dividend_payout_on_free_cash_flow", &given),
        figure("0.5")
    );
}

#[test]
fn a_year_with_no_dividend_gives_payouts_of_zero_and_no_coverage_at_a_profit_or_a_loss() {
    for profit in ["4", "-4"] {
        for operating in ["7", "2"] {
            let given = stated([profit, "0", operating, "3"]);
            for payout in [
                "dividend_payout_on_earnings",
                "dividend_payout_on_free_cash_flow",
            ] {
                assert_eq!(outcome(payout, &given), figure("0"), "{payout}");
            }
            assert_eq!(
                outcome("dividend_coverage", &given),
                absent(declined("zero_dividends_paid"), Vec::new())
            );
        }
    }
}

#[test]
fn what_is_declared_on_a_common_share_and_on_preferred_stock_changes_none_of_the_three() {
    for declared in ["0", "9"] {
        let mut given = stated(["4", "2", "7", "3"]).to_vec();
        given.push((Concept::DividendsDeclaredPerShare, value(declared)));
        given.push((Concept::PreferredDividends, value(declared)));
        for (name, expected) in [
            ("dividend_payout_on_earnings", "0.5"),
            ("dividend_payout_on_free_cash_flow", "0.5"),
            ("dividend_coverage", "2"),
        ] {
            assert_eq!(outcome(name, &given), figure(expected), "{name}");
        }
    }
}

/// A fund's profit moves with its market, so the same dividend is set
/// against a profit that rises or falls.
#[test]
fn a_larger_profit_lowers_the_payout_of_the_same_dividend_and_raises_its_coverage() {
    for (profit, payout, coverage) in [
        ("8", "0.25", "4"),
        ("4", "0.5", "2"),
        ("2", "1", "1"),
        ("-2", "-1", "-1"),
    ] {
        let given = stated([profit, "2", "7", "3"]);
        assert_eq!(
            outcome("dividend_payout_on_earnings", &given),
            figure(payout)
        );
        assert_eq!(outcome("dividend_coverage", &given), figure(coverage));
    }
}

#[test]
fn the_cash_a_company_had_changes_no_coverage() {
    for cash in ["0", "9000"] {
        let mut given = stated(["9", "4", cash, "3"]).to_vec();
        given.push((Concept::CashAndEquivalents, value(cash)));
        assert_eq!(
            outcome("dividend_coverage", &given),
            figure("2.25"),
            "{cash}"
        );
    }
}

#[test]
fn more_spent_on_equipment_raises_the_payout_on_free_cash_flow_until_it_falls_below_zero() {
    for (spent, payout) in [("3", "0.25"), ("5", "0.5"), ("6", "1"), ("8", "-1")] {
        assert_eq!(
            outcome(
                "dividend_payout_on_free_cash_flow",
                &stated(["4", "1", "7", spent])
            ),
            figure(payout),
            "{spent}"
        );
    }
}

#[test]
fn a_bank_has_a_payout_on_free_cash_flow() {
    let given: Vec<(Concept, Resolution)> = Concept::ALL
        .iter()
        .map(|&concept| {
            let state = match concept.definition().applies_to.excluding(Kind::Bank) {
                Some(excluded) => Resolution::NotApplicable { excluded },
                None => match concept {
                    Concept::DividendsPaid => value("1"),
                    Concept::CapitalExpenditure => value("3"),
                    _ => value("7"),
                },
            };
            (concept, state)
        })
        .collect();
    assert_eq!(
        outcome("dividend_payout_on_free_cash_flow", &given),
        figure("0.25")
    );
}

#[test]
fn each_of_the_three_reads_its_own_period_alone() {
    let year_before = Period::Duration {
        start: "2023-10-01".into(),
        end: "2024-09-28".into(),
    };
    for before in [["-6", "9", "1", "8"], ["6", "0", "9", "0"]] {
        let hand_over = handed(vec![
            row(fiscal_year(), &stated(["4", "2", "7", "3"])),
            row(year_before.clone(), &stated(before)),
        ]);
        for (name, expected) in [
            ("dividend_payout_on_earnings", "0.5"),
            ("dividend_payout_on_free_cash_flow", "0.5"),
            ("dividend_coverage", "2"),
        ] {
            assert_eq!(
                outcome_at(&hand_over, &fiscal_year(), name),
                Some(figure(expected)),
                "{name}"
            );
        }
    }
}

#[test]
fn the_zero_profit_condition_is_the_payout_on_earnings_alone() {
    let [said, account] = condition("zero_net_income");
    assert!(said.starts_with("Profit was zero"), "{said}");
    assert!(account.contains("paid out as dividends"), "{account}");
    assert_eq!(asking("zero_net_income"), ["dividend_payout_on_earnings"]);
}

#[test]
fn the_zero_free_cash_flow_condition_is_said_so_as_to_hold_for_the_payout_and_the_price() {
    let [said, account] = condition("zero_free_cash_flow");
    assert_eq!(
        asking("zero_free_cash_flow"),
        [
            "dividend_payout_on_free_cash_flow",
            "price_to_free_cash_flow"
        ]
    );
    for words in [said, account] {
        for of_one_alone in ["dividend", "payout", "price"] {
            assert!(!words.contains(of_one_alone), "{words}");
        }
    }
}

#[test]
fn the_zero_dividends_paid_condition_says_the_blank_is_not_bad_and_can_be_a_dividend_not_found() {
    let [said, account] = condition("zero_dividends_paid");
    assert!(said.contains("nothing to cover"), "{said}");
    assert!(
        account.contains("the blank is not a bad figure"),
        "{account}"
    );
    assert!(
        account.contains("a dividend the tool did not find"),
        "{account}"
    );
    assert_eq!(asking("zero_dividends_paid"), ["dividend_coverage"]);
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
fn the_payout_on_earnings_names_each_term_it_uses() {
    names_its_terms(
        "dividend_payout_on_earnings",
        [
            &[("shareholders", Term("shareholder"))],
            &[
                ("Payout", Term("payout")),
                ("profit", Term("profit")),
                ("dividends", Term("dividend")),
                ("Dividends", Term("dividend")),
                ("shareholders", Term("shareholder")),
                ("common", Term("common")),
                ("preferred", ExplainedBy::Concept(Concept::PreferredEquity)),
                ("dividend", Term("dividend")),
            ],
            &[("profit", Term("profit")), ("payout", Term("payout"))],
            &[
                (PASSAGE, Term("payout")),
                ("loss", Term("loss")),
                ("dividend", Term("dividend")),
            ],
            &[
                ("Buying back its own shares", Term("buying_back_shares")),
                ("shareholders", Term("shareholder")),
                (PASSAGE, Term("stock")),
                (PASSAGE, Term("dividend")),
                ("payout", Term("payout")),
                (PASSAGE, Term("loss")),
                (
                    "payout per share",
                    ExplainedBy::Metric("dividend_payout_per_share"),
                ),
                ("dividend", Term("dividend")),
                ("filings", Term("filing")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("common stock", Term("common")),
                ("dividend", Term("dividend")),
                ("declared", Term("declared")),
                ("filing", Term("filing")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("profit", Term("profit")),
                (
                    "business the company has discontinued",
                    Term("discontinued_business"),
                ),
                ("investment fund", Term("investment_company")),
                ("market", Term("market")),
            ],
            &[
                (PASSAGE, Term("dividend")),
                (PASSAGE, ExplainedBy::Concept(Concept::NetIncome)),
            ],
        ],
        &[
            Term("shareholder"),
            Term("payout"),
            Term("profit"),
            Term("dividend"),
            Term("common"),
            ExplainedBy::Concept(Concept::PreferredEquity),
            Term("loss"),
            Term("buying_back_shares"),
            Term("stock"),
            ExplainedBy::Metric("dividend_payout_per_share"),
            Term("filing"),
            Term("declared"),
            Term("discontinued_business"),
            Term("investment_company"),
            Term("market"),
            ExplainedBy::Concept(Concept::NetIncome),
            ExplainedBy::Concept(Concept::DividendsPaid),
        ],
    );
}

#[test]
fn the_payout_on_free_cash_flow_names_each_term_it_uses() {
    names_its_terms(
        "dividend_payout_on_free_cash_flow",
        [
            &[
                ("Dividend", Term("dividend")),
                ("payout", Term("payout")),
                ("free cash flow", Term("free_cash_flow")),
                ("shareholders", Term("shareholder")),
            ],
            &[
                ("Free cash flow", Term("free_cash_flow")),
                ("Dividends", Term("dividend")),
                ("shareholders", Term("shareholder")),
                ("payout", Term("payout")),
                ("common", Term("common")),
                ("preferred", ExplainedBy::Concept(Concept::PreferredEquity)),
                ("dividend", Term("dividend")),
            ],
            &[("free cash flow", Term("free_cash_flow"))],
            &[("payout", Term("payout")), ("dividend", Term("dividend"))],
            &[
                ("free cash flow", Term("free_cash_flow")),
                ("dividend", Term("dividend")),
                ("filings", Term("filing")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("common stock", Term("common")),
                ("dividend", Term("dividend")),
                ("declared", Term("declared")),
                ("filing", Term("filing")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("buying back shares", Term("buying_back_shares")),
                ("debt", Term("debt")),
                ("bank", Term("bank")),
            ],
            &[
                ("payouts", Term("payout")),
                ("free cash flow", Term("free_cash_flow")),
                (PASSAGE, Term("cash_flow")),
                (PASSAGE, ExplainedBy::Concept(Concept::OperatingCashFlow)),
                (PASSAGE, Term("statement_of_cash_flows")),
                (PASSAGE, Term("gaap")),
                (PASSAGE, ExplainedBy::Concept(Concept::CapitalExpenditure)),
            ],
        ],
        &[
            Term("dividend"),
            Term("payout"),
            Term("free_cash_flow"),
            Term("shareholder"),
            Term("common"),
            ExplainedBy::Concept(Concept::PreferredEquity),
            Term("filing"),
            Term("declared"),
            Term("buying_back_shares"),
            Term("debt"),
            Term("bank"),
            Term("cash_flow"),
            ExplainedBy::Concept(Concept::OperatingCashFlow),
            Term("statement_of_cash_flows"),
            Term("gaap"),
            ExplainedBy::Concept(Concept::CapitalExpenditure),
            ExplainedBy::Concept(Concept::DividendsPaid),
        ],
    );
}

#[test]
fn the_coverage_names_each_term_it_uses() {
    names_its_terms(
        "dividend_coverage",
        [
            &[
                ("Dividend", Term("dividend")),
                ("coverage", Term("coverage")),
                ("shareholders", Term("shareholder")),
            ],
            &[
                ("Coverage", Term("coverage")),
                ("profit", Term("profit")),
                ("dividends", Term("dividend")),
                ("Dividends", Term("dividend")),
                ("shareholders", Term("shareholder")),
                ("common", Term("common")),
                ("preferred", ExplainedBy::Concept(Concept::PreferredEquity)),
                ("dividend", Term("dividend")),
                (
                    "payout on earnings",
                    ExplainedBy::Metric("dividend_payout_on_earnings"),
                ),
            ],
            &[
                ("profit", Term("profit")),
                (
                    "dividends paid",
                    ExplainedBy::Concept(Concept::DividendsPaid),
                ),
            ],
            &[
                ("profit", Term("profit")),
                ("loss", Term("loss")),
                ("dividend", Term("dividend")),
            ],
            &[
                ("dividends", Term("dividend")),
                ("profit", Term("profit")),
                ("buying back shares", Term("buying_back_shares")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("common stock", Term("common")),
                (
                    "coverage per share",
                    ExplainedBy::Metric("dividend_coverage_per_share"),
                ),
                ("dividend", Term("dividend")),
                ("declared", Term("declared")),
                ("filing", Term("filing")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("profit", Term("profit")),
                (
                    "business the company has discontinued",
                    Term("discontinued_business"),
                ),
                ("investment fund", Term("investment_company")),
                ("market", Term("market")),
            ],
            &[
                (
                    "payout on earnings",
                    ExplainedBy::Metric("dividend_payout_on_earnings"),
                ),
                (
                    "payout per share",
                    ExplainedBy::Metric("dividend_payout_per_share"),
                ),
            ],
        ],
        &[
            Term("dividend"),
            Term("coverage"),
            Term("shareholder"),
            Term("profit"),
            Term("common"),
            ExplainedBy::Concept(Concept::PreferredEquity),
            ExplainedBy::Metric("dividend_payout_on_earnings"),
            ExplainedBy::Concept(Concept::DividendsPaid),
            Term("loss"),
            Term("buying_back_shares"),
            ExplainedBy::Metric("dividend_coverage_per_share"),
            Term("declared"),
            Term("filing"),
            Term("discontinued_business"),
            Term("investment_company"),
            Term("market"),
            ExplainedBy::Metric("dividend_payout_per_share"),
            ExplainedBy::Concept(Concept::NetIncome),
        ],
    );
}

#[test]
fn the_zero_profit_condition_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_net_income",
        [
            &[("Profit", Term("profit")), ("dividend", Term("dividend"))],
            &[
                ("profit", Term("profit")),
                ("dividends", Term("dividend")),
                ("loss", Term("loss")),
            ],
        ],
        &[Term("profit"), Term("dividend"), Term("loss")],
    );
}

#[test]
fn the_zero_free_cash_flow_condition_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_free_cash_flow",
        [
            &[("Free cash flow", Term("free_cash_flow"))],
            &[("Free cash flow", Term("free_cash_flow"))],
        ],
        &[Term("free_cash_flow")],
    );
}

#[test]
fn the_zero_dividends_paid_condition_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_dividends_paid",
        [
            &[(
                "Dividends paid",
                ExplainedBy::Concept(Concept::DividendsPaid),
            )],
            &[("dividend", Term("dividend")), ("filings", Term("filing"))],
        ],
        &[
            ExplainedBy::Concept(Concept::DividendsPaid),
            Term("dividend"),
            Term("filing"),
        ],
    );
}
