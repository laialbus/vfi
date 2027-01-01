//! Debt to equity and liabilities to assets as a caller reaches them: a
//! history in, and at each instant period each figure or the reasons it has
//! none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::rank::Better;
use vfi_analyze::settings::default_composite;
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Period, Resolution, Row, SetBy, Silence,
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

fn silent_zero() -> Resolution {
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

/// `name`'s outcome at one year end with `given` stated.
fn outcome(name: &str, given: &[(Concept, Resolution)]) -> Outcome {
    let hand_over = handed(vec![row(year_end(), given)]);
    outcome_at(&hand_over, &year_end(), name).expect("the metric is stated at an instant")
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
fn total_liabilities_over_total_assets_is_liabilities_to_assets() {
    assert_eq!(
        outcome(
            "liabilities_to_assets",
            &[
                (Concept::TotalLiabilities, value("3")),
                (Concept::TotalAssets, value("4")),
            ]
        ),
        figure("0.75")
    );
}

#[test]
fn both_debts_over_shareholders_equity_is_debt_to_equity() {
    assert_eq!(
        outcome(
            "debt_to_equity",
            &[
                (Concept::ShortTermDebt, value("2")),
                (Concept::LongTermDebt, value("3")),
                (Concept::ShareholdersEquity, value("4")),
            ]
        ),
        figure("1.25")
    );
}

#[test]
fn a_negative_shareholders_equity_gives_a_negative_debt_to_equity() {
    assert_eq!(
        outcome(
            "debt_to_equity",
            &[
                (Concept::ShortTermDebt, value("2")),
                (Concept::LongTermDebt, value("3")),
                (Concept::ShareholdersEquity, value("-4")),
            ]
        ),
        figure("-1.25")
    );
}

#[test]
fn a_debt_a_silence_reading_set_to_zero_sums_as_zero() {
    let third = format!("0.{}", "3".repeat(34));
    assert_eq!(
        outcome(
            "debt_to_equity",
            &[
                (Concept::ShortTermDebt, silent_zero()),
                (Concept::LongTermDebt, value("1")),
                (Concept::ShareholdersEquity, value("3")),
            ]
        ),
        figure(&third)
    );
}

#[test]
fn a_zero_shareholders_equity_declines_debt_to_equity_under_its_own_condition() {
    for zero in ["0", "-0", "0.000"] {
        let given = [
            (Concept::ShortTermDebt, value("2")),
            (Concept::LongTermDebt, value("3")),
            (Concept::ShareholdersEquity, value(zero)),
            (Concept::TotalLiabilities, value("3")),
            (Concept::TotalAssets, value("4")),
        ];
        assert_eq!(
            outcome("debt_to_equity", &given),
            absent(declined("zero_shareholders_equity"), Vec::new()),
            "{zero}"
        );
        assert_eq!(outcome("liabilities_to_assets", &given), figure("0.75"));
    }
}

#[test]
fn a_zero_total_assets_declines_liabilities_to_assets_under_its_own_condition() {
    for zero in ["0", "-0", "0.000"] {
        let given = [
            (Concept::TotalLiabilities, value("3")),
            (Concept::TotalAssets, value(zero)),
            (Concept::ShortTermDebt, value("2")),
            (Concept::LongTermDebt, value("3")),
            (Concept::ShareholdersEquity, value("4")),
        ];
        assert_eq!(
            outcome("liabilities_to_assets", &given),
            absent(declined("zero_total_assets"), Vec::new()),
            "{zero}"
        );
        assert_eq!(outcome("debt_to_equity", &given), figure("1.25"));
    }
}

#[test]
fn an_unknown_long_term_debt_makes_debt_to_equity_absent_naming_it() {
    let given = [
        (Concept::ShortTermDebt, value("2")),
        (Concept::LongTermDebt, unknown()),
        (Concept::ShareholdersEquity, value("4")),
    ];
    let at = row(year_end(), &given);
    let reason = Reason::input_unknown(&at, Concept::LongTermDebt)
        .expect("long-term debt is Unknown at the row");
    assert_eq!(
        outcome("debt_to_equity", &given),
        absent(reason, Vec::new())
    );
}

#[test]
fn all_three_inputs_absent_give_three_reasons_in_the_entrys_order() {
    let given = [
        (Concept::ShareholdersEquity, unknown()),
        (Concept::LongTermDebt, unknown()),
        (Concept::ShortTermDebt, unknown()),
    ];
    let at = row(year_end(), &given);
    let unknown =
        |concept| Reason::input_unknown(&at, concept).expect("the concept is Unknown at the row");
    assert_eq!(
        outcome("debt_to_equity", &given),
        absent(
            unknown(Concept::ShortTermDebt),
            vec![
                unknown(Concept::LongTermDebt),
                unknown(Concept::ShareholdersEquity)
            ]
        )
    );
}

#[test]
fn both_inputs_absent_give_both_reasons_in_the_entrys_order() {
    let given = [
        (Concept::TotalAssets, unknown()),
        (Concept::TotalLiabilities, unknown()),
    ];
    let at = row(year_end(), &given);
    let unknown =
        |concept| Reason::input_unknown(&at, concept).expect("the concept is Unknown at the row");
    assert_eq!(
        outcome("liabilities_to_assets", &given),
        absent(
            unknown(Concept::TotalLiabilities),
            vec![unknown(Concept::TotalAssets)]
        )
    );
}

#[test]
fn an_amount_outside_the_grammar_is_declined_once_per_such_input() {
    let given = [
        (Concept::ShortTermDebt, value("1e9")),
        (Concept::LongTermDebt, value("3")),
        (Concept::ShareholdersEquity, value("1,000")),
        (Concept::TotalLiabilities, value("+3")),
        (Concept::TotalAssets, value("4")),
    ];
    assert_eq!(
        outcome("debt_to_equity", &given),
        absent(
            declined("input_not_a_decimal"),
            vec![declined("input_not_a_decimal")]
        )
    );
    assert_eq!(
        outcome("liabilities_to_assets", &given),
        absent(declined("input_not_a_decimal"), Vec::new())
    );
}

#[test]
fn a_duration_period_carries_neither() {
    let given = [
        (Concept::TotalLiabilities, value("3")),
        (Concept::TotalAssets, value("4")),
    ];
    let hand_over = handed(vec![row(year_end(), &given), row(fiscal_year(), &given)]);
    for name in ["debt_to_equity", "liabilities_to_assets"] {
        assert_eq!(outcome_at(&hand_over, &fiscal_year(), name), None, "{name}");
        assert!(
            outcome_at(&hand_over, &year_end(), name).is_some(),
            "{name}"
        );
    }
}

#[test]
fn the_metrics_at_a_duration_are_computed_as_before_beside_them() {
    let given = [
        (Concept::GrossProfit, value("2")),
        (Concept::OperatingIncome, value("3")),
        (Concept::NetIncome, value("-1")),
        (Concept::Revenue, value("8")),
        (Concept::InterestExpense, value("4")),
    ];
    let hand_over = handed(vec![row(year_end(), &given), row(fiscal_year(), &given)]);
    for (name, characters) in [
        ("gross_margin", "0.25"),
        ("operating_margin", "0.375"),
        ("net_margin", "-0.125"),
        ("interest_coverage", "0.75"),
    ] {
        assert_eq!(
            outcome_at(&hand_over, &fiscal_year(), name),
            Some(figure(characters)),
            "{name}"
        );
        assert_eq!(outcome_at(&hand_over, &year_end(), name), None, "{name}");
    }
}

#[test]
fn an_instant_carries_each_metric_by_its_entrys_name_in_order() {
    let hand_over = handed(vec![row(year_end(), &[])]);
    let names: Vec<&str> = hand_over.results()[0]
        .metrics()
        .iter()
        .map(|metric| &*metric.name)
        .collect();
    assert_eq!(
        names,
        [
            "debt_to_equity",
            "liabilities_to_assets",
            "current_ratio",
            "quick_ratio",
            "cash_ratio",
            "price_to_common_book",
            "graham_working_capital_buying_point",
            "price_to_graham_working_capital_buying_point"
        ]
    );
}

#[test]
fn adding_the_metrics_adds_no_setting_and_keeps_the_version() {
    let premises = handed(vec![row(year_end(), &[])]).premises().clone();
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

/// The six parts a reader is shown of `name`: its name, what it measures, a
/// high figure, a low one, where it misleads and its source.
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
    .map(|part| shown(part).expect("the part is written"))
}

/// `outcome`'s figure as a reader is shown a figure of `name`.
fn as_shown(outcome: Outcome, name: &str) -> String {
    let Outcome::Value { figure, .. } = outcome else {
        panic!("{name} is a figure at the instant");
    };
    shorter(&figure, Figure::Metric(name), catalogue().shown.digits)
        .expect("the catalogue holds the metric")
        .characters()
        .to_string()
}

/// Which way the default ranking counts `name`.
fn better(name: &str) -> Option<Better> {
    default_composite()
        .criteria
        .into_iter()
        .find(|criterion| &*criterion.metric == name)
        .map(|criterion| criterion.better)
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

/// A year end with borrowings of 2 and 3.
fn borrowed_over(shareholders_equity: &str) -> Vec<(Concept, Resolution)> {
    vec![
        (Concept::ShortTermDebt, value("2")),
        (Concept::LongTermDebt, value("3")),
        (Concept::ShareholdersEquity, value(shareholders_equity)),
    ]
}

fn owing(total_liabilities: &str) -> Vec<(Concept, Resolution)> {
    vec![
        (Concept::TotalLiabilities, value(total_liabilities)),
        (Concept::TotalAssets, value("4")),
    ]
}

#[test]
fn every_part_of_both_is_written_and_each_source_says_where_its_form_is_from() {
    let [name, .., source] = six("debt_to_equity");
    assert_eq!(name, "Debt to equity");
    assert!(
        source.contains(
            "\"Debt-to-equity ratio = Total debt ÷ Total shareholders’ equity\" (CFA Institute, CFA \
             Program Level II Financial Ratio List, item 31, "
        ),
        "{source}"
    );
    let [name, .., source] = six("liabilities_to_assets");
    assert_eq!(name, "Liabilities to assets");
    assert!(
        source.starts_with("No source opened for this figure defines it."),
        "{source}"
    );
    assert!(source.ends_with("The form is the tool's own."), "{source}");
}

/// The amounts each example invents, handed to analyze as a filer's.
#[test]
fn each_example_shows_the_figure_analyze_gives() {
    let given = [
        (Concept::ShortTermDebt, value("50")),
        (Concept::LongTermDebt, value("150")),
        (Concept::ShareholdersEquity, value("400")),
        (Concept::TotalLiabilities, value("450")),
        (Concept::TotalAssets, value("1000")),
    ];
    for (name, example) in [
        (
            "debt_to_equity",
            "An invented company has borrowed $50 that it must pay back within a year and $150 due \
             later, and its owners' stake is $400. Its debt to equity is ",
        ),
        (
            "liabilities_to_assets",
            "An invented company owns $1,000 and owes $450, so the figure is ",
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
fn debt_to_equity_says_the_tool_does_not_know_how_a_high_or_a_low_figure_is_read() {
    let [_, _, high, low, ..] = six("debt_to_equity");
    assert!(high.starts_with("The tool does not know"), "{high}");
    assert!(
        low.contains("Beyond that, the tool does not know how to read a low figure."),
        "{low}"
    );
    assert_eq!(better("debt_to_equity"), None);
}

#[test]
fn a_low_liabilities_to_assets_is_called_better_only_as_the_default_ranking_counts_it() {
    assert_eq!(better("liabilities_to_assets"), Some(Better::Lower));
    let [_, _, _, low, ..] = six("liabilities_to_assets");
    assert!(
        low.starts_with("In the tool's default ranking, lower is better."),
        "{low}"
    );
    assert!(low.contains("not advice to buy or sell"), "{low}");
}

/// Assets of 4, so an equity of 4 less what is owed.
#[test]
fn a_company_that_owes_more_than_it_owns_is_above_one_and_its_debt_to_equity_below_zero() {
    for (owed, equity, to_assets, to_equity) in [
        ("5", "-1", "1.25", figure("-5")),
        (
            "4",
            "0",
            "1",
            absent(declined("zero_shareholders_equity"), Vec::new()),
        ),
        ("3", "1", "0.75", figure("5")),
    ] {
        let given = [borrowed_over(equity), owing(owed)].concat();
        assert_eq!(outcome("liabilities_to_assets", &given), figure(to_assets));
        assert_eq!(outcome("debt_to_equity", &given), to_equity, "owing {owed}");
    }
}

#[test]
fn what_is_owed_beyond_the_borrowings_is_not_read_by_debt_to_equity() {
    for owed in ["5", "500"] {
        let given = [borrowed_over("4"), owing(owed)].concat();
        assert_eq!(outcome("debt_to_equity", &given), figure("1.25"), "{owed}");
    }
}

#[test]
fn how_much_was_borrowed_and_when_it_is_due_leave_liabilities_to_assets_as_it_is() {
    for (within_a_year, later) in [("0", "3"), ("3", "0"), ("0", "0")] {
        let mut given = owing("3");
        given.push((Concept::ShortTermDebt, value(within_a_year)));
        given.push((Concept::LongTermDebt, value(later)));
        assert_eq!(outcome("liabilities_to_assets", &given), figure("0.75"));
    }
}

#[test]
fn liabilities_not_stated_leave_no_figure_and_are_not_added_up_from_what_is() {
    let mut given = borrowed_over("4");
    given.push((Concept::CurrentLiabilities, value("3")));
    given.push((Concept::TotalAssets, value("9")));
    given.push((Concept::TotalLiabilities, unknown()));
    let reason = Reason::input_unknown(&row(year_end(), &given), Concept::TotalLiabilities)
        .expect("total liabilities are Unknown at the row");
    assert_eq!(
        outcome("liabilities_to_assets", &given),
        absent(reason, Vec::new())
    );
}

#[test]
fn each_day_is_a_figure_of_its_own_balances() {
    let quarter_end = Period::Instant {
        at: "2025-06-28".into(),
    };
    let hand_over = handed(vec![
        row(
            quarter_end.clone(),
            &[borrowed_over("1"), owing("3")].concat(),
        ),
        row(year_end(), &[borrowed_over("4"), owing("1")].concat()),
    ]);
    for (period, name, expected) in [
        (&quarter_end, "debt_to_equity", "5"),
        (&quarter_end, "liabilities_to_assets", "0.75"),
        (&year_end(), "debt_to_equity", "1.25"),
        (&year_end(), "liabilities_to_assets", "0.25"),
    ] {
        assert_eq!(
            outcome_at(&hand_over, period, name),
            Some(figure(expected)),
            "{name} at {period:?}"
        );
    }
}

#[test]
fn the_zero_equity_condition_names_the_stake_and_the_one_figure_that_asks_it() {
    let [said, account] = condition("zero_shareholders_equity");
    assert!(said.starts_with("The owners' stake was zero"), "{said}");
    assert!(account.contains("Debt to equity"), "{account}");
    assert_eq!(asking("zero_shareholders_equity"), ["debt_to_equity"]);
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

#[test]
fn the_zero_assets_condition_is_said_so_as_to_hold_for_every_metric_that_asks_it() {
    let [said, account] = condition("zero_total_assets");
    let asking = asking("zero_total_assets");
    assert!(asking.contains(&"liabilities_to_assets"));
    assert!(asking.contains(&"altman_z_score"));
    for name in asking {
        let [plain_name, ..] = six(name);
        for words in [&said, &account] {
            assert!(!words.contains(&plain_name), "{name}: {words}");
        }
    }
    assert!(
        account.contains("This figure, or a part of it,"),
        "{account}"
    );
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
fn debt_to_equity_names_each_term_it_uses() {
    names_its_terms(
        "debt_to_equity",
        [
            &[],
            &[("Equity", Term("equity"))],
            &[],
            &[("debt", Term("debt"))],
            &[
                ("debts", Term("debt")),
                ("operating leases", Term("operating_lease")),
                ("bank", Term("bank")),
                ("deposits", Term("deposits")),
                ("Industries", Term("industry")),
                ("utility", Term("utility")),
                ("filings", Term("filing")),
                ("quarter", Term("quarter")),
            ],
            &[
                (PASSAGE, Term("debt")),
                (PASSAGE, ExplainedBy::Concept(Concept::ShareholdersEquity)),
                (PASSAGE, Term("shareholder")),
                (PASSAGE, Term("equity")),
            ],
        ],
        &[
            Term("equity"),
            Term("debt"),
            Term("operating_lease"),
            Term("bank"),
            Term("deposits"),
            Term("industry"),
            Term("utility"),
            Term("filing"),
            Term("quarter"),
            ExplainedBy::Concept(Concept::ShareholdersEquity),
            Term("shareholder"),
            ExplainedBy::Concept(Concept::ShortTermDebt),
            ExplainedBy::Concept(Concept::LongTermDebt),
            Term("period_end"),
        ],
    );
}

#[test]
fn liabilities_to_assets_names_each_term_it_uses() {
    names_its_terms(
        "liabilities_to_assets",
        [
            &[
                (
                    "Liabilities",
                    ExplainedBy::Concept(Concept::TotalLiabilities),
                ),
                ("assets", ExplainedBy::Concept(Concept::TotalAssets)),
            ],
            &[("lenders", Term("lender"))],
            &[],
            &[],
            &[
                ("bank", Term("bank")),
                ("deposits", Term("deposits")),
                ("insurers", Term("insurer")),
                ("REITs", Term("reit")),
                ("investment funds", Term("investment_company")),
                ("filings", Term("filing")),
                ("quarter", Term("quarter")),
            ],
            &[
                ("debt to equity", ExplainedBy::Metric("debt_to_equity")),
                ("current ratio", ExplainedBy::Metric("current_ratio")),
            ],
        ],
        &[
            ExplainedBy::Concept(Concept::TotalLiabilities),
            ExplainedBy::Concept(Concept::TotalAssets),
            Term("lender"),
            Term("bank"),
            Term("deposits"),
            Term("insurer"),
            Term("reit"),
            Term("investment_company"),
            Term("filing"),
            Term("quarter"),
            ExplainedBy::Metric("debt_to_equity"),
            ExplainedBy::Metric("current_ratio"),
            Term("period_end"),
        ],
    );
}

#[test]
fn the_zero_equity_condition_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_shareholders_equity",
        [
            &[],
            &[("Debt to equity", ExplainedBy::Metric("debt_to_equity"))],
        ],
        &[ExplainedBy::Metric("debt_to_equity")],
    );
}

#[test]
fn the_zero_assets_condition_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_total_assets",
        [
            &[("Total assets", ExplainedBy::Concept(Concept::TotalAssets))],
            &[("Total assets", ExplainedBy::Concept(Concept::TotalAssets))],
        ],
        &[ExplainedBy::Concept(Concept::TotalAssets)],
    );
}
