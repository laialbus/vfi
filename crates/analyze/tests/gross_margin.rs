//! Gross margin as a caller reaches it: a history in, and at each duration
//! period the figure or the reasons it has none.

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

fn prior_fiscal_year() -> Period {
    Period::Duration {
        start: "2023-10-01".into(),
        end: "2024-09-28".into(),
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

/// A row at `period` with the two inputs given and every other concept a
/// value the metric does not read.
fn row(period: Period, gross_profit: Resolution, revenue: Resolution) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| match Concept::ALL[at] {
            Concept::GrossProfit => gross_profit.clone(),
            Concept::Revenue => revenue.clone(),
            _ => value("7"),
        }),
    )
}

fn handed(rows: Vec<Row>) -> HandOver {
    analyze(History::of(CIK.into(), rows), None, &Settings::preset())
        .expect("no crossing is handed")
}

/// Gross margin's outcome at `period`, or none where the results there hold
/// no gross margin.
fn gross_margin_at(hand_over: &HandOver, period: &Period) -> Option<Outcome> {
    hand_over
        .results()
        .iter()
        .find(|results| results.period() == period)
        .expect("each period the history holds has its results")
        .metrics()
        .iter()
        .find(|metric| &*metric.name == "gross_margin")
        .map(|metric| metric.outcome.clone())
}

/// Gross margin over one fiscal year with these two inputs.
fn gross_margin(gross_profit: Resolution, revenue: Resolution) -> Outcome {
    let hand_over = handed(vec![row(fiscal_year(), gross_profit, revenue)]);
    gross_margin_at(&hand_over, &fiscal_year()).expect("gross margin is stated at a duration")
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
fn gross_profit_over_revenue_is_the_figure() {
    assert_eq!(gross_margin(value("2"), value("5")), figure("0.4"));
}

#[test]
fn a_negative_gross_profit_gives_a_negative_figure_written_to_the_precision() {
    let third = format!("-0.{}", "3".repeat(34));
    assert_eq!(gross_margin(value("-1"), value("3")), figure(&third));
}

#[test]
fn a_not_applicable_gross_profit_is_absent_naming_it() {
    let at = row(
        fiscal_year(),
        not_applicable(Concept::GrossProfit),
        value("5"),
    );
    let reason = Reason::input_not_applicable(&at, Concept::GrossProfit)
        .expect("gross profit is NotApplicable at the row");
    assert_eq!(
        gross_margin(not_applicable(Concept::GrossProfit), value("5")),
        absent(reason, Vec::new())
    );
}

#[test]
fn an_unknown_revenue_is_absent_naming_it() {
    let at = row(fiscal_year(), value("2"), unknown());
    let reason =
        Reason::input_unknown(&at, Concept::Revenue).expect("revenue is Unknown at the row");
    assert_eq!(
        gross_margin(value("2"), unknown()),
        absent(reason, Vec::new())
    );
}

#[test]
fn both_inputs_absent_give_both_reasons_in_the_entrys_order() {
    let at = row(
        fiscal_year(),
        not_applicable(Concept::GrossProfit),
        unknown(),
    );
    let gross_profit = Reason::input_not_applicable(&at, Concept::GrossProfit)
        .expect("gross profit is NotApplicable at the row");
    let revenue =
        Reason::input_unknown(&at, Concept::Revenue).expect("revenue is Unknown at the row");
    assert_eq!(
        gross_margin(not_applicable(Concept::GrossProfit), unknown()),
        absent(gross_profit, vec![revenue])
    );
}

#[test]
fn an_amount_outside_the_grammar_is_declined_once_per_such_input() {
    assert_eq!(
        gross_margin(value("1e9"), value("5")),
        absent(declined("input_not_a_decimal"), Vec::new())
    );
    assert_eq!(
        gross_margin(value("2"), value("1,000")),
        absent(declined("input_not_a_decimal"), Vec::new())
    );
    assert_eq!(
        gross_margin(value("1e9"), value("1e9")),
        absent(
            declined("input_not_a_decimal"),
            vec![declined("input_not_a_decimal")]
        )
    );
}

#[test]
fn an_unreadable_input_beside_an_absent_one_gives_both_in_order() {
    let at = row(fiscal_year(), value("1e9"), unknown());
    let revenue =
        Reason::input_unknown(&at, Concept::Revenue).expect("revenue is Unknown at the row");
    assert_eq!(
        gross_margin(value("1e9"), unknown()),
        absent(declined("input_not_a_decimal"), vec![revenue])
    );
}

#[test]
fn a_zero_revenue_is_declined_under_the_entrys_condition() {
    for zero in ["0", "-0", "0.000"] {
        assert_eq!(
            gross_margin(value("2"), value(zero)),
            absent(declined("zero_revenue"), Vec::new()),
            "{zero}"
        );
    }
}

#[test]
fn a_zero_revenue_beside_an_unread_gross_profit_is_not_its_condition() {
    assert_eq!(
        gross_margin(value("1e9"), value("0")),
        absent(declined("input_not_a_decimal"), Vec::new())
    );
}

#[test]
fn an_instant_period_carries_no_gross_margin() {
    let hand_over = handed(vec![
        row(year_end(), value("2"), value("5")),
        row(fiscal_year(), value("2"), value("5")),
    ]);
    assert_eq!(gross_margin_at(&hand_over, &year_end()), None);
    assert_eq!(
        gross_margin_at(&hand_over, &fiscal_year()),
        Some(figure("0.4"))
    );
}

#[test]
fn each_duration_reads_its_own_row_alone() {
    let hand_over = handed(vec![
        row(fiscal_year(), value("2"), value("5")),
        row(prior_fiscal_year(), value("3"), unknown()),
    ]);
    assert_eq!(
        gross_margin_at(&hand_over, &fiscal_year()),
        Some(figure("0.4"))
    );
    assert!(matches!(
        gross_margin_at(&hand_over, &prior_fiscal_year()),
        Some(Outcome::Absent { .. })
    ));
}

#[test]
fn the_same_history_gives_the_same_hand_over() {
    let rows = || {
        vec![
            row(year_end(), value("2"), value("5")),
            row(fiscal_year(), value("-1"), value("3")),
            row(
                prior_fiscal_year(),
                not_applicable(Concept::GrossProfit),
                unknown(),
            ),
        ]
    };
    assert_eq!(handed(rows()), handed(rows()));
}

#[test]
fn adding_the_metric_adds_no_setting_and_keeps_the_version() {
    let premises = handed(vec![row(fiscal_year(), value("2"), value("5"))])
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

#[test]
fn every_part_of_gross_margin_is_written_and_its_source_says_whose_account_it_is() {
    let [.., source] = parts("gross_margin");
    assert!(source.contains("It is one author's account."), "{source}");
}

#[test]
fn the_example_of_gross_margin_shows_the_figure_analyze_gives() {
    example_ends_with("gross_margin", gross_margin(value("400"), value("1000")));
}

#[test]
fn a_company_with_a_gross_margin_above_zero_can_still_make_a_loss() {
    let given = |net_income: &str| {
        let hand_over = handed(vec![support::row_at(
            fiscal_year(),
            std::array::from_fn(|at| match Concept::ALL[at] {
                Concept::GrossProfit => value("2"),
                Concept::Revenue => value("5"),
                Concept::NetIncome => value(net_income),
                _ => value("7"),
            }),
        )]);
        gross_margin_at(&hand_over, &fiscal_year())
    };
    assert_eq!(given("-1"), Some(figure("0.4")));
    assert_eq!(given("1"), Some(figure("0.4")));
}

#[test]
fn an_operating_company_alone_has_a_gross_margin() {
    for kind in [
        Kind::Operating,
        Kind::Bank,
        Kind::Insurer,
        Kind::Reit,
        Kind::InvestmentCompany,
    ] {
        let gross_profit = match Concept::GrossProfit.definition().applies_to.excluding(kind) {
            Some(excluded) => Resolution::NotApplicable { excluded },
            None => value("2"),
        };
        let outcome = gross_margin(gross_profit, value("5"));
        assert_eq!(
            outcome == figure("0.4"),
            kind == Kind::Operating,
            "{kind:?}: {outcome:?}"
        );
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

#[test]
fn the_gross_margin_names_each_term_it_uses() {
    names_its_terms(
        "gross_margin",
        [
            &[("margin", Term("margin"))],
            &[
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("taxes", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                ("gross profit", ExplainedBy::Concept(Concept::GrossProfit)),
                ("margin", Term("margin")),
            ],
            &[("margin", Term("margin"))],
            &[("margin", Term("margin"))],
            &[
                (PASSAGE, ExplainedBy::Concept(Concept::GrossProfit)),
                (PASSAGE, ExplainedBy::Concept(Concept::OperatingIncome)),
                (PASSAGE, Term("profit")),
                ("margin", Term("margin")),
                ("loss", Term("loss")),
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("investment companies", Term("investment_company")),
                ("real estate investment trusts", Term("reit")),
                ("gross profit", ExplainedBy::Concept(Concept::GrossProfit)),
            ],
            &[
                (PASSAGE, ExplainedBy::Concept(Concept::GrossProfit)),
                (PASSAGE, ExplainedBy::Concept(Concept::Revenue)),
            ],
        ],
        &[
            Term("margin"),
            ExplainedBy::Concept(Concept::Revenue),
            ExplainedBy::Concept(Concept::InterestExpense),
            ExplainedBy::Concept(Concept::IncomeTaxExpense),
            ExplainedBy::Concept(Concept::GrossProfit),
            ExplainedBy::Concept(Concept::OperatingIncome),
            Term("profit"),
            Term("loss"),
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
            Term("reit"),
        ],
    );
}
