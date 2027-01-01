//! Operating margin, net margin and interest coverage as a caller reaches
//! them: a history in, and at each duration period each figure or the reasons
//! it has none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Metric, Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};

const CIK: &str = "0000320193";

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
fn operating_income_over_revenue_is_the_operating_margin() {
    assert_eq!(
        outcome(
            "operating_margin",
            &[
                (Concept::OperatingIncome, value("3")),
                (Concept::Revenue, value("8")),
            ]
        ),
        figure("0.375")
    );
}

#[test]
fn a_net_loss_gives_a_negative_net_margin() {
    assert_eq!(
        outcome(
            "net_margin",
            &[
                (Concept::NetIncome, value("-1")),
                (Concept::Revenue, value("4")),
            ]
        ),
        figure("-0.25")
    );
}

#[test]
fn a_net_margin_that_does_not_terminate_is_written_to_the_precision() {
    let third = format!("0.{}", "3".repeat(34));
    assert_eq!(
        outcome(
            "net_margin",
            &[
                (Concept::NetIncome, value("1")),
                (Concept::Revenue, value("3")),
            ]
        ),
        figure(&third)
    );
}

#[test]
fn operating_income_over_interest_expense_is_the_coverage() {
    assert_eq!(
        outcome(
            "interest_coverage",
            &[
                (Concept::OperatingIncome, value("17")),
                (Concept::InterestExpense, value("4")),
            ]
        ),
        figure("4.25")
    );
}

#[test]
fn a_not_applicable_operating_income_makes_both_its_metrics_absent_and_not_net_margin() {
    let given = [
        (
            Concept::OperatingIncome,
            not_applicable(Concept::OperatingIncome),
        ),
        (Concept::Revenue, value("4")),
        (Concept::InterestExpense, value("2")),
        (Concept::NetIncome, value("1")),
    ];
    let at = row(fiscal_year(), &given);
    let reason = || {
        Reason::input_not_applicable(&at, Concept::OperatingIncome)
            .expect("operating income is NotApplicable at the row")
    };
    assert_eq!(
        outcome("operating_margin", &given),
        absent(reason(), Vec::new())
    );
    assert_eq!(
        outcome("interest_coverage", &given),
        absent(reason(), Vec::new())
    );
    assert_eq!(outcome("net_margin", &given), figure("0.25"));
}

#[test]
fn an_unknown_interest_expense_makes_the_coverage_absent_naming_it() {
    let given = [
        (Concept::OperatingIncome, value("17")),
        (Concept::InterestExpense, unknown()),
    ];
    let at = row(fiscal_year(), &given);
    let reason = Reason::input_unknown(&at, Concept::InterestExpense)
        .expect("interest expense is Unknown at the row");
    assert_eq!(
        outcome("interest_coverage", &given),
        absent(reason, Vec::new())
    );
}

#[test]
fn both_inputs_absent_give_both_reasons_in_each_entrys_order() {
    let given = [
        (
            Concept::OperatingIncome,
            not_applicable(Concept::OperatingIncome),
        ),
        (Concept::Revenue, unknown()),
        (Concept::NetIncome, unknown()),
        (Concept::InterestExpense, unknown()),
    ];
    let at = row(fiscal_year(), &given);
    let not_applicable = |concept| {
        Reason::input_not_applicable(&at, concept).expect("the concept is NotApplicable at the row")
    };
    let unknown =
        |concept| Reason::input_unknown(&at, concept).expect("the concept is Unknown at the row");

    assert_eq!(
        outcome("operating_margin", &given),
        absent(
            not_applicable(Concept::OperatingIncome),
            vec![unknown(Concept::Revenue)]
        )
    );
    assert_eq!(
        outcome("net_margin", &given),
        absent(unknown(Concept::NetIncome), vec![unknown(Concept::Revenue)])
    );
    assert_eq!(
        outcome("interest_coverage", &given),
        absent(
            not_applicable(Concept::OperatingIncome),
            vec![unknown(Concept::InterestExpense)]
        )
    );
}

#[test]
fn an_amount_outside_the_grammar_is_declined_once_per_such_input() {
    let given = [
        (Concept::OperatingIncome, value("1e9")),
        (Concept::Revenue, value("1,000")),
        (Concept::NetIncome, value("2")),
        (Concept::InterestExpense, value("4")),
    ];
    assert_eq!(
        outcome("operating_margin", &given),
        absent(
            declined("input_not_a_decimal"),
            vec![declined("input_not_a_decimal")]
        )
    );
    assert_eq!(
        outcome("net_margin", &given),
        absent(declined("input_not_a_decimal"), Vec::new())
    );
    assert_eq!(
        outcome("interest_coverage", &given),
        absent(declined("input_not_a_decimal"), Vec::new())
    );
}

#[test]
fn a_zero_revenue_declines_each_margin_under_its_own_condition() {
    for zero in ["0", "-0", "0.000"] {
        let given = [
            (Concept::OperatingIncome, value("3")),
            (Concept::NetIncome, value("1")),
            (Concept::Revenue, value(zero)),
            (Concept::InterestExpense, value("4")),
        ];
        for margin in ["gross_margin", "operating_margin", "net_margin"] {
            assert_eq!(
                outcome(margin, &given),
                absent(declined("zero_revenue"), Vec::new()),
                "{margin} at {zero}"
            );
        }
        assert_eq!(outcome("interest_coverage", &given), figure("0.75"));
    }
}

#[test]
fn a_zero_interest_expense_declines_the_coverage_under_its_own_condition() {
    for zero in ["0", "-0", "0.000"] {
        let given = [
            (Concept::OperatingIncome, value("17")),
            (Concept::Revenue, value("8")),
            (Concept::InterestExpense, value(zero)),
        ];
        assert_eq!(
            outcome("interest_coverage", &given),
            absent(declined("zero_interest_expense"), Vec::new()),
            "{zero}"
        );
        assert_eq!(outcome("operating_margin", &given), figure("2.125"));
    }
}

#[test]
fn an_instant_period_carries_none_of_the_three() {
    let given = [
        (Concept::OperatingIncome, value("3")),
        (Concept::Revenue, value("8")),
    ];
    let hand_over = handed(vec![row(year_end(), &given), row(fiscal_year(), &given)]);
    for name in ["operating_margin", "net_margin", "interest_coverage"] {
        assert_eq!(outcome_at(&hand_over, &year_end(), name), None, "{name}");
        assert!(
            outcome_at(&hand_over, &fiscal_year(), name).is_some(),
            "{name}"
        );
    }
}

#[test]
fn gross_margin_is_still_computed_beside_the_three() {
    let given = [
        (Concept::GrossProfit, value("2")),
        (Concept::Revenue, value("5")),
    ];
    assert_eq!(outcome("gross_margin", &given), figure("0.4"));

    let third = format!("-0.{}", "3".repeat(34));
    let given = [
        (Concept::GrossProfit, value("-1")),
        (Concept::Revenue, value("3")),
    ];
    assert_eq!(outcome("gross_margin", &given), figure(&third));
}

#[test]
fn the_hand_over_carries_each_metric_by_its_entrys_name_in_order() {
    let hand_over = handed(vec![row(fiscal_year(), &[])]);
    let names: Vec<&str> = hand_over.results()[0]
        .metrics()
        .iter()
        .map(|metric| &*metric.name)
        .collect();
    assert_eq!(
        names,
        [
            "gross_margin",
            "operating_margin",
            "net_margin",
            "interest_coverage",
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
            "dividend_streak",
            "discounted_cash_flow_value_per_share",
            "discounted_cash_flow_margin_of_safety",
            "dividend_growth_rate",
            "dividend_discount_value_per_share",
            "dividend_discount_margin_of_safety",
            "price_to_earnings_per_share",
            "price_to_sales",
            "price_to_free_cash_flow",
            "dividend_yield_per_share",
            "enterprise_value_to_ebit",
            "enterprise_value_to_ebitda",
            "relative_dividend_yield_per_share",
            "piotroski_f_roa",
            "piotroski_f_cfo",
            "piotroski_f_accrual",
            "piotroski_f_delta_roa",
            "piotroski_f_delta_margin",
            "piotroski_f_delta_turn",
            "piotroski_eq_offer",
            "piotroski_f_delta_lever",
            "piotroski_f_delta_liquid",
            "piotroski_f_score",
            "altman_working_capital_to_total_assets",
            "altman_retained_earnings_to_total_assets",
            "altman_ebit_to_total_assets",
            "altman_market_value_of_equity_to_total_liabilities",
            "altman_z_score",
            "dividend_per_share_increase_years",
            "earnings_per_share_increase_years",
            "graham_earnings_buying_point",
            "price_to_graham_earnings_buying_point"
        ]
    );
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

fn metric(name: &str) -> Metric {
    catalogue()
        .metrics
        .into_iter()
        .find(|metric| metric.name == name)
        .expect("the catalogue holds the metric")
}

/// The six parts of `name` as a reader is shown them, each of them written.
fn parts(name: &str) -> [String; 6] {
    let metric = metric(name);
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

/// The figure as a reader is shown it, which the example in what `name`
/// measures ends with.
fn example_ends_with(name: &str, outcome: Outcome) {
    let Outcome::Value { figure, .. } = outcome else {
        panic!("{name} is a figure over the example's amounts");
    };
    let as_shown = shorter(&figure, Figure::Metric(name), catalogue().shown.digits)
        .expect("the catalogue holds the metric");
    let [_, measures, ..] = parts(name);
    assert!(
        measures.ends_with(&format!(" {}.", as_shown.characters())),
        "{name}: {measures}"
    );
}

const THREE: [&str; 3] = ["operating_margin", "net_margin", "interest_coverage"];

#[test]
fn every_part_of_the_three_is_written_and_each_source_says_whose_account_it_is() {
    for name in THREE {
        let [.., source] = parts(name);
        assert!(
            source.contains("It is one author's account."),
            "{name}: {source}"
        );
    }
}

#[test]
fn the_condition_of_no_interest_expense_says_the_blank_is_not_a_bad_figure() {
    let condition = catalogue()
        .conditions
        .into_iter()
        .find(|condition| condition.name == "zero_interest_expense")
        .expect("the catalogue holds the condition");
    assert!(shown(&condition.said).is_some());
    let account = condition
        .account
        .as_ref()
        .and_then(shown)
        .expect("the account is written");
    assert!(
        account.contains("the blank is not a bad figure"),
        "{account}"
    );
}

#[test]
fn each_example_of_the_three_shows_the_figure_analyze_gives() {
    let given = [
        (Concept::Revenue, value("1000")),
        (Concept::OperatingIncome, value("150")),
        (Concept::NetIncome, value("80")),
    ];
    for margin in ["operating_margin", "net_margin"] {
        example_ends_with(margin, outcome(margin, &given));
    }
    let given = [
        (Concept::OperatingIncome, value("600")),
        (Concept::InterestExpense, value("200")),
    ];
    example_ends_with("interest_coverage", outcome("interest_coverage", &given));
}

#[test]
fn an_operating_loss_gives_an_operating_margin_and_a_coverage_below_zero() {
    let given = [
        (Concept::OperatingIncome, value("-3")),
        (Concept::Revenue, value("8")),
        (Concept::InterestExpense, value("4")),
    ];
    assert_eq!(outcome("operating_margin", &given), figure("-0.375"));
    assert_eq!(outcome("interest_coverage", &given), figure("-0.75"));
}

#[test]
fn the_coverage_is_one_where_income_equals_interest_and_below_one_where_it_is_less() {
    for (operating_income, expected) in [("4", "1"), ("3", "0.75"), ("5", "1.25")] {
        let given = [
            (Concept::OperatingIncome, value(operating_income)),
            (Concept::InterestExpense, value("4")),
        ];
        assert_eq!(outcome("interest_coverage", &given), figure(expected));
    }
}

#[test]
fn a_company_with_an_operating_margin_above_zero_can_still_make_a_loss() {
    let given = [
        (Concept::OperatingIncome, value("3")),
        (Concept::Revenue, value("8")),
        (Concept::NetIncome, value("-1")),
    ];
    assert_eq!(outcome("operating_margin", &given), figure("0.375"));
    assert_eq!(outcome("net_margin", &given), figure("-0.125"));
}

#[test]
fn a_cost_taken_off_operating_income_lowers_the_operating_margin() {
    for (operating_income, expected) in [("4", "0.5"), ("3", "0.375")] {
        let given = [
            (Concept::OperatingIncome, value(operating_income)),
            (Concept::Revenue, value("8")),
        ];
        assert_eq!(outcome("operating_margin", &given), figure(expected));
    }
}

#[test]
fn the_debt_itself_changes_no_coverage() {
    for debt in ["0", "10000"] {
        let given = [
            (Concept::OperatingIncome, value("17")),
            (Concept::InterestExpense, value("4")),
            (Concept::ShortTermDebt, value(debt)),
            (Concept::LongTermDebt, value(debt)),
        ];
        assert_eq!(
            outcome("interest_coverage", &given),
            figure("4.25"),
            "{debt}"
        );
    }
}

#[test]
fn each_of_the_three_reads_its_own_period_alone() {
    let given = |amount: &str| {
        [
            (Concept::OperatingIncome, value(amount)),
            (Concept::NetIncome, value(amount)),
            (Concept::Revenue, value("8")),
            (Concept::InterestExpense, value("8")),
        ]
    };
    let year_before = Period::Duration {
        start: "2023-10-01".into(),
        end: "2024-09-28".into(),
    };
    for before in ["-6", "6"] {
        let hand_over = handed(vec![
            row(fiscal_year(), &given("2")),
            row(year_before.clone(), &given(before)),
        ]);
        for name in THREE {
            assert_eq!(
                outcome_at(&hand_over, &fiscal_year(), name),
                Some(figure("0.25")),
                "{name}"
            );
        }
    }
}

#[test]
fn a_bank_an_insurer_and_an_investment_company_have_a_net_margin_and_neither_of_the_other_two() {
    let every = [
        Concept::OperatingIncome,
        Concept::NetIncome,
        Concept::Revenue,
        Concept::InterestExpense,
    ];
    for kind in [
        Kind::Operating,
        Kind::Reit,
        Kind::Bank,
        Kind::Insurer,
        Kind::InvestmentCompany,
    ] {
        let given = every.map(|concept| {
            let stated = match concept.definition().applies_to.excluding(kind) {
                Some(excluded) => Resolution::NotApplicable { excluded },
                None => value("2"),
            };
            (concept, stated)
        });
        let reads_operating_income = matches!(kind, Kind::Operating | Kind::Reit);
        assert_eq!(outcome("net_margin", &given), figure("1"), "{kind:?}");
        for name in ["operating_margin", "interest_coverage"] {
            assert_eq!(
                outcome(name, &given) == figure("1"),
                reads_operating_income,
                "{name} of {kind:?}"
            );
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
fn the_operating_margin_names_each_term_it_uses() {
    names_its_terms(
        "operating_margin",
        [
            &[("margin", Term("margin"))],
            &[
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("taxes", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                ("margins", Term("margin")),
                (PASSAGE, Term("debt")),
                (PASSAGE, ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                (
                    "operating income",
                    ExplainedBy::Concept(Concept::OperatingIncome),
                ),
            ],
            &[("margin", Term("margin"))],
            &[("margin", Term("margin"))],
            &[
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("taxes", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                ("margin", Term("margin")),
                ("loss", Term("loss")),
                (PASSAGE, ExplainedBy::Concept(Concept::CapitalExpenditure)),
                (PASSAGE, Term("operating_expenses")),
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("investment companies", Term("investment_company")),
                (
                    "operating income",
                    ExplainedBy::Concept(Concept::OperatingIncome),
                ),
            ],
            &[
                (PASSAGE, ExplainedBy::Concept(Concept::OperatingIncome)),
                (PASSAGE, ExplainedBy::Concept(Concept::Revenue)),
            ],
        ],
        &[
            Term("margin"),
            ExplainedBy::Concept(Concept::Revenue),
            ExplainedBy::Concept(Concept::InterestExpense),
            ExplainedBy::Concept(Concept::IncomeTaxExpense),
            Term("debt"),
            ExplainedBy::Concept(Concept::OperatingIncome),
            Term("loss"),
            ExplainedBy::Concept(Concept::CapitalExpenditure),
            Term("operating_expenses"),
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
        ],
    );
}

#[test]
fn interest_coverage_names_each_term_it_uses() {
    names_its_terms(
        "interest_coverage",
        [
            &[("Interest", ExplainedBy::Concept(Concept::InterestExpense))],
            &[
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("taxes", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                ("loss", Term("loss")),
                (
                    "operating income",
                    ExplainedBy::Concept(Concept::OperatingIncome),
                ),
            ],
            &[
                (PASSAGE, ExplainedBy::Concept(Concept::InterestExpense)),
                (PASSAGE, Term("earnings")),
                (PASSAGE, Term("lender")),
            ],
            &[
                (PASSAGE, Term("margin")),
                (PASSAGE, ExplainedBy::Concept(Concept::InterestExpense)),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
            ],
            &[
                (PASSAGE, Term("recession")),
                (PASSAGE, ExplainedBy::Concept(Concept::InterestExpense)),
                (PASSAGE, Term("principal")),
                (PASSAGE, Term("debt")),
                (
                    "interest expense",
                    ExplainedBy::Concept(Concept::InterestExpense),
                ),
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("investment companies", Term("investment_company")),
                (
                    "operating income",
                    ExplainedBy::Concept(Concept::OperatingIncome),
                ),
            ],
            &[
                (PASSAGE, Term("earnings_before_interest_and_tax")),
                (PASSAGE, ExplainedBy::Concept(Concept::InterestExpense)),
                ("EBIT", Term("earnings_before_interest_and_tax")),
                (PASSAGE, ExplainedBy::Concept(Concept::OperatingIncome)),
                (PASSAGE, Term("income_statement")),
            ],
        ],
        &[
            ExplainedBy::Concept(Concept::InterestExpense),
            ExplainedBy::Concept(Concept::IncomeTaxExpense),
            Term("loss"),
            ExplainedBy::Concept(Concept::OperatingIncome),
            Term("earnings"),
            Term("lender"),
            Term("margin"),
            Term("recession"),
            Term("principal"),
            Term("debt"),
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
            Term("earnings_before_interest_and_tax"),
            Term("income_statement"),
        ],
    );
}

#[test]
fn the_condition_of_no_interest_expense_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_interest_expense",
        [
            &[(
                "Interest expense",
                ExplainedBy::Concept(Concept::InterestExpense),
            )],
            &[(
                "interest expense",
                ExplainedBy::Concept(Concept::InterestExpense),
            )],
        ],
        &[ExplainedBy::Concept(Concept::InterestExpense)],
    );
}

#[test]
fn the_net_margin_names_each_term_it_uses() {
    names_its_terms(
        "net_margin",
        [
            &[],
            &[
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
                ("profit", Term("profit")),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("taxes", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                ("loss", Term("loss")),
                ("net income", ExplainedBy::Concept(Concept::NetIncome)),
            ],
            &[(PASSAGE, Term("margin"))],
            &[
                (PASSAGE, Term("margin")),
                (PASSAGE, Term("debt")),
                (PASSAGE, ExplainedBy::Concept(Concept::InterestExpense)),
                (PASSAGE, ExplainedBy::Concept(Concept::NetIncome)),
            ],
            &[
                (
                    "business the company has discontinued",
                    Term("discontinued_business"),
                ),
                ("profit", Term("profit")),
                ("profit", Term("profit")),
                ("discontinued business", Term("discontinued_business")),
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
            ],
            &[
                (PASSAGE, ExplainedBy::Concept(Concept::NetIncome)),
                (PASSAGE, ExplainedBy::Concept(Concept::Revenue)),
            ],
        ],
        &[
            ExplainedBy::Concept(Concept::Revenue),
            Term("profit"),
            ExplainedBy::Concept(Concept::InterestExpense),
            ExplainedBy::Concept(Concept::IncomeTaxExpense),
            Term("loss"),
            ExplainedBy::Concept(Concept::NetIncome),
            Term("margin"),
            Term("debt"),
            Term("discontinued_business"),
        ],
    );
}
