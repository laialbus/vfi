//! Dividend payout and dividend coverage in their per-share form as a caller
//! reaches them: a history in, and at each duration period each figure or the
//! reasons it has none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Period, Resolution, Row, SetBy, Silence,
};

const CIK: &str = "0000320193";

const PAYOUT: &str = "dividend_payout_per_share";
const COVERAGE: &str = "dividend_coverage_per_share";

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

/// The figure `dividends_declared_per_share`'s conditional silence reading
/// sets where the period is silent on both members of its pair.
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

/// The two per-share inputs, as stated.
fn per_share(dividend: Resolution, earnings: Resolution) -> [(Concept, Resolution); 2] {
    [
        (Concept::DividendsDeclaredPerShare, dividend),
        (Concept::EarningsPerShareDiluted, earnings),
    ]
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
fn the_dividend_over_diluted_earnings_per_share_is_the_payout_and_its_inverse_the_coverage() {
    let given = per_share(value("1"), value("4"));
    assert_eq!(outcome(PAYOUT, &given), figure("0.25"));
    assert_eq!(outcome(COVERAGE, &given), figure("4"));
}

#[test]
fn a_payout_that_does_not_terminate_is_written_to_the_precision() {
    let third = format!("0.{}", "3".repeat(34));
    assert_eq!(
        outcome(PAYOUT, &per_share(value("1"), value("3"))),
        figure(&third)
    );
}

#[test]
fn a_loss_per_share_declines_the_payout_and_gives_a_negative_coverage() {
    let given = per_share(value("0.5"), value("-2"));
    assert_eq!(
        outcome(PAYOUT, &given),
        absent(declined("negative_earnings_per_share_diluted"), Vec::new())
    );
    assert_eq!(outcome(COVERAGE, &given), figure("-4"));
}

#[test]
fn a_zero_diluted_earnings_per_share_declines_the_payout_and_not_the_coverage() {
    for zero in ["0", "-0", "0.000"] {
        let given = per_share(value("1"), value(zero));
        assert_eq!(
            outcome(PAYOUT, &given),
            absent(declined("zero_earnings_per_share_diluted"), Vec::new()),
            "{zero}"
        );
        assert_eq!(outcome(COVERAGE, &given), figure("0"), "{zero}");
    }
}

#[test]
fn a_dividend_a_silence_reading_set_to_zero_gives_a_payout_of_zero_and_declines_the_coverage() {
    let given = per_share(silent_zero(), value("4"));
    assert_eq!(outcome(PAYOUT, &given), figure("0"));
    assert_eq!(
        outcome(COVERAGE, &given),
        absent(declined("zero_dividends_declared_per_share"), Vec::new())
    );
}

#[test]
fn an_unknown_diluted_earnings_per_share_makes_each_absent_naming_it() {
    let given = per_share(value("1"), unknown());
    let at = row(fiscal_year(), &given);
    let reason = || {
        Reason::input_unknown(&at, Concept::EarningsPerShareDiluted)
            .expect("diluted earnings per share are Unknown at the row")
    };
    assert_eq!(outcome(PAYOUT, &given), absent(reason(), Vec::new()));
    assert_eq!(outcome(COVERAGE, &given), absent(reason(), Vec::new()));
}

#[test]
fn both_inputs_absent_give_two_reasons_in_each_entrys_order() {
    let given = per_share(unknown(), unknown());
    let at = row(fiscal_year(), &given);
    let unknown =
        |concept| Reason::input_unknown(&at, concept).expect("the concept is Unknown at the row");
    assert_eq!(
        outcome(PAYOUT, &given),
        absent(
            unknown(Concept::DividendsDeclaredPerShare),
            vec![unknown(Concept::EarningsPerShareDiluted)]
        )
    );
    assert_eq!(
        outcome(COVERAGE, &given),
        absent(
            unknown(Concept::EarningsPerShareDiluted),
            vec![unknown(Concept::DividendsDeclaredPerShare)]
        )
    );
}

#[test]
fn an_amount_outside_the_grammar_is_declined_once_per_such_input() {
    let not_a_decimal = || declined("input_not_a_decimal");
    let one = per_share(value("1"), value("1e9"));
    assert_eq!(outcome(PAYOUT, &one), absent(not_a_decimal(), Vec::new()));
    assert_eq!(outcome(COVERAGE, &one), absent(not_a_decimal(), Vec::new()));

    let both = per_share(value("0x1"), value("1,000"));
    for name in [PAYOUT, COVERAGE] {
        assert_eq!(
            outcome(name, &both),
            absent(not_a_decimal(), vec![not_a_decimal()]),
            "{name}"
        );
    }
}

#[test]
fn an_instant_period_carries_neither() {
    let given = per_share(value("1"), value("4"));
    let hand_over = handed(vec![row(year_end(), &given), row(fiscal_year(), &given)]);
    for name in [PAYOUT, COVERAGE] {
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
        (Concept::DividendsDeclaredPerShare, value("1")),
        (Concept::EarningsPerShareDiluted, value("4")),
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
        (fiscal_year(), PAYOUT, "0.25"),
        (fiscal_year(), COVERAGE, "4"),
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

#[test]
fn every_part_of_both_is_written_and_each_name_says_what_was_declared_and_on_what() {
    let [name, .., source] = six(PAYOUT);
    assert_eq!(name, "Dividend payout per share (declared, common shares)");
    assert!(
        source.contains(
            "\"Dividend payout ratio = Common share dividends ÷ Net income attributable to common \
             shares\" (CFA Institute, CFA Program Level II Financial Ratio List, item 35, "
        ),
        "{source}"
    );
    let [name, .., source] = six(COVERAGE);
    assert_eq!(
        name,
        "Dividend coverage per share (declared, common shares)"
    );
    assert!(
        source.starts_with("No source opened for this figure defines it."),
        "{source}"
    );
    assert!(source.ends_with("The form is the tool's own."), "{source}");
}

/// The amounts both examples invent, handed to analyze as a filer's.
#[test]
fn each_example_of_the_two_shows_the_figure_analyze_gives() {
    let given = per_share(value("0.50"), value("2.00"));
    for (name, last) in [(PAYOUT, "Its payout is "), (COVERAGE, "Its coverage is ")] {
        let [_, measures, ..] = six(name);
        let worked = as_shown(outcome(name, &given), name);
        assert!(
            measures.ends_with(&format!(
                "An invented company earns $2.00 a share and declares a dividend of $0.50 a \
                 share. {last}{worked}."
            )),
            "{name}: {measures}"
        );
    }
}

#[test]
fn both_say_the_tool_does_not_know_how_a_high_or_a_low_figure_is_read() {
    for name in [PAYOUT, COVERAGE] {
        let [_, _, high, low, ..] = six(name);
        assert!(
            high.contains("Beyond that, the tool does not know how to read a high figure"),
            "{name}: {high}"
        );
        assert!(
            low.contains("Beyond that, the tool does not know how to read a low figure"),
            "{name}: {low}"
        );
    }
}

/// The name for a reader of the figure that holds the one account of a payout.
#[test]
fn the_payout_per_share_sends_a_reader_to_the_account_the_payout_on_earnings_gives() {
    let [_, _, high, low, ..] = six(PAYOUT);
    for part in [high, low] {
        assert!(
            part.ends_with("his account is given under the dividend payout on earnings."),
            "{part}"
        );
    }
    let [name, _, high, low, ..] = six("dividend_payout_on_earnings");
    assert!(name.starts_with("Dividend payout on earnings"), "{name}");
    assert!(high.contains("Damodaran writes"), "{high}");
    assert!(low.contains("Damodaran writes"), "{low}");
}

#[test]
fn a_dividend_above_the_earnings_gives_a_payout_above_one_and_a_coverage_below_one() {
    for (earnings, payout, coverage) in
        [("4", "1.25", "0.8"), ("5", "1", "1"), ("8", "0.625", "1.6")]
    {
        let given = per_share(value("5"), value(earnings));
        assert_eq!(outcome(PAYOUT, &given), figure(payout));
        assert_eq!(outcome(COVERAGE, &given), figure(coverage));
    }
}

/// The same loss and the same dividend in both forms.
#[test]
fn at_a_loss_the_payout_per_share_is_blank_where_the_payout_on_earnings_is_below_zero() {
    let mut given = per_share(value("0.5"), value("-2")).to_vec();
    given.push((Concept::NetIncome, value("-4")));
    given.push((Concept::DividendsPaid, value("1")));
    assert_eq!(
        outcome(PAYOUT, &given),
        absent(declined("negative_earnings_per_share_diluted"), Vec::new())
    );
    assert_eq!(
        outcome("dividend_payout_on_earnings", &given),
        figure("-0.25")
    );
    assert_eq!(outcome("dividend_coverage", &given), figure("-4"));
}

#[test]
fn a_year_with_no_dividend_and_a_loss_gives_neither() {
    let given = per_share(value("0"), value("-2"));
    assert_eq!(
        outcome(PAYOUT, &given),
        absent(declined("negative_earnings_per_share_diluted"), Vec::new())
    );
    assert_eq!(
        outcome(COVERAGE, &given),
        absent(declined("zero_dividends_declared_per_share"), Vec::new())
    );
}

#[test]
fn the_cash_paid_the_companys_cash_and_the_preferred_dividend_change_neither() {
    for amount in ["0", "9000"] {
        let mut given = per_share(value("1"), value("4")).to_vec();
        for concept in [
            Concept::DividendsPaid,
            Concept::CashAndEquivalents,
            Concept::OperatingCashFlow,
            Concept::PreferredDividends,
        ] {
            given.push((concept, value(amount)));
        }
        assert_eq!(outcome(PAYOUT, &given), figure("0.25"), "{amount}");
        assert_eq!(outcome(COVERAGE, &given), figure("4"), "{amount}");
    }
}

/// Dilution lowers earnings per share, and a fund's profit moves with its
/// market.
#[test]
fn lower_earnings_raise_the_payout_of_the_same_dividend_and_lower_its_coverage() {
    for (earnings, payout, coverage) in [("8", "0.25", "4"), ("5", "0.4", "2.5"), ("2", "1", "1")] {
        let given = per_share(value("2"), value(earnings));
        assert_eq!(outcome(PAYOUT, &given), figure(payout));
        assert_eq!(outcome(COVERAGE, &given), figure(coverage));
    }
}

/// A dividend twice the size in one period alone, as a special one makes it.
#[test]
fn a_larger_dividend_in_one_period_moves_that_periods_figures_and_not_the_next() {
    let year_before = Period::Duration {
        start: "2023-10-01".into(),
        end: "2024-09-28".into(),
    };
    let hand_over = handed(vec![
        row(year_before.clone(), &per_share(value("2"), value("4"))),
        row(fiscal_year(), &per_share(value("1"), value("4"))),
    ]);
    for (period, payout, coverage) in [(&year_before, "0.5", "2"), (&fiscal_year(), "0.25", "4")] {
        assert_eq!(outcome_at(&hand_over, period, PAYOUT), Some(figure(payout)));
        assert_eq!(
            outcome_at(&hand_over, period, COVERAGE),
            Some(figure(coverage))
        );
    }
}

#[test]
fn the_zero_earnings_condition_is_said_so_as_to_hold_for_every_metric_that_asks_it() {
    let [said, account] = condition("zero_earnings_per_share_diluted");
    assert_eq!(
        asking("zero_earnings_per_share_diluted"),
        [
            PAYOUT,
            "retention_per_share",
            "sustainable_growth_on_common_equity",
            "price_to_earnings_per_share",
            "graham_earnings_buying_point",
            "price_to_graham_earnings_buying_point",
        ]
    );
    assert!(
        account.starts_with("This figure, or a part of it,"),
        "{account}"
    );
    for words in [said, account] {
        for of_some_alone in ["dividend", "payout", "price", "divided"] {
            assert!(!words.contains(of_some_alone), "{words}");
        }
    }
}

#[test]
fn the_zero_dividend_condition_is_said_so_as_to_hold_for_the_coverage_and_the_valuation() {
    let [said, account] = condition("zero_dividends_declared_per_share");
    assert_eq!(
        asking("zero_dividends_declared_per_share"),
        [
            COVERAGE,
            "dividend_discount_value_per_share",
            "dividend_discount_margin_of_safety",
        ]
    );
    assert!(
        account.contains("a dividend the tool did not find"),
        "{account}"
    );
    for words in [said, account] {
        for of_one_alone in ["cover", "value", "earnings"] {
            assert!(!words.contains(of_one_alone), "{words}");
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
fn the_payout_per_share_names_each_term_it_uses() {
    names_its_terms(
        "dividend_payout_per_share",
        [
            &[
                ("declared", Term("declared")),
                ("common shares", Term("common")),
            ],
            &[
                ("Payout", Term("payout")),
                ("profit", Term("profit")),
                ("dividends", Term("dividend")),
                ("common share", Term("common")),
                ("share", Term("share")),
                ("declared", Term("declared")),
                ("dividend", Term("dividend")),
            ],
            &[
                ("declared", Term("declared")),
                ("share", Term("share")),
                ("payouts", Term("payout")),
                ("profit", Term("profit")),
                (
                    "dividend payout on earnings",
                    ExplainedBy::Metric("dividend_payout_on_earnings"),
                ),
            ],
            &[
                ("declared", Term("declared")),
                ("dividend", Term("dividend")),
                ("filings", Term("filing")),
                ("share", Term("share")),
                ("payouts", Term("payout")),
                ("profit", Term("profit")),
                (
                    "dividend payout on earnings",
                    ExplainedBy::Metric("dividend_payout_on_earnings"),
                ),
            ],
            &[
                ("loss", Term("loss")),
                ("earnings", Term("earnings")),
                ("dividend", Term("dividend")),
                ("dividends", Term("dividend")),
                ("declared", Term("declared")),
                ("special dividend", Term("special_dividend")),
                ("filing", Term("filing")),
                ("regular", Term("regular")),
                ("common shares", Term("common")),
                ("Dividends", Term("dividend")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("earnings", Term("earnings")),
                ("buying back shares", Term("buying_back_shares")),
                ("diluted", Term("diluted")),
                ("options", Term("options")),
                ("convertibles", Term("convertibles")),
                ("shares", Term("share")),
                ("earnings", Term("earnings")),
                (
                    "business the company has discontinued",
                    Term("discontinued_business"),
                ),
                ("investment fund", Term("investment_company")),
                ("profit", Term("profit")),
                ("market", Term("market")),
            ],
            &[
                (PASSAGE, Term("dividend")),
                (PASSAGE, Term("payout")),
                (PASSAGE, Term("common")),
                (PASSAGE, ExplainedBy::Concept(Concept::NetIncome)),
                ("share", Term("share")),
                ("filings", Term("filing")),
            ],
        ],
        &[
            Term("declared"),
            Term("common"),
            Term("payout"),
            Term("profit"),
            Term("dividend"),
            Term("share"),
            ExplainedBy::Metric("dividend_payout_on_earnings"),
            Term("filing"),
            Term("loss"),
            Term("earnings"),
            Term("special_dividend"),
            Term("regular"),
            ExplainedBy::Concept(Concept::PreferredEquity),
            Term("buying_back_shares"),
            Term("diluted"),
            Term("options"),
            Term("convertibles"),
            Term("discontinued_business"),
            Term("investment_company"),
            Term("market"),
            ExplainedBy::Concept(Concept::NetIncome),
            Term("earnings_per_share"),
        ],
    );
}

#[test]
fn the_coverage_per_share_names_each_term_it_uses() {
    names_its_terms(
        "dividend_coverage_per_share",
        [
            &[
                ("declared", Term("declared")),
                ("common shares", Term("common")),
            ],
            &[
                ("Coverage", Term("coverage")),
                ("profit", Term("profit")),
                ("dividends", Term("dividend")),
                ("common share", Term("common")),
                ("share", Term("share")),
                ("declared", Term("declared")),
                ("dividend", Term("dividend")),
                (
                    "payout per share",
                    ExplainedBy::Metric("dividend_payout_per_share"),
                ),
                ("earnings", Term("earnings")),
            ],
            &[
                ("share", Term("share")),
                ("dividend", Term("dividend")),
                ("declared", Term("declared")),
            ],
            &[
                ("declared", Term("declared")),
                ("share", Term("share")),
                ("loss", Term("loss")),
            ],
            &[
                ("dividend", Term("dividend")),
                ("earnings", Term("earnings")),
                ("loss", Term("loss")),
                ("declared", Term("declared")),
                (
                    "payout per share",
                    ExplainedBy::Metric("dividend_payout_per_share"),
                ),
                ("dividends", Term("dividend")),
                ("declared", Term("declared")),
                ("special dividend", Term("special_dividend")),
                ("filing", Term("filing")),
                ("regular", Term("regular")),
                ("common shares", Term("common")),
                ("Dividends", Term("dividend")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("earnings", Term("earnings")),
                ("buying back shares", Term("buying_back_shares")),
                ("diluted", Term("diluted")),
                ("options", Term("options")),
                ("convertibles", Term("convertibles")),
                ("shares", Term("share")),
                ("profit", Term("profit")),
                ("earnings", Term("earnings")),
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
            Term("declared"),
            Term("common"),
            Term("coverage"),
            Term("profit"),
            Term("dividend"),
            Term("share"),
            ExplainedBy::Metric("dividend_payout_per_share"),
            Term("earnings"),
            Term("loss"),
            Term("special_dividend"),
            Term("filing"),
            Term("regular"),
            ExplainedBy::Concept(Concept::PreferredEquity),
            Term("buying_back_shares"),
            Term("diluted"),
            Term("options"),
            Term("convertibles"),
            Term("discontinued_business"),
            Term("investment_company"),
            Term("market"),
            ExplainedBy::Metric("dividend_payout_on_earnings"),
            Term("earnings_per_share"),
        ],
    );
}

#[test]
fn the_zero_earnings_condition_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_earnings_per_share_diluted",
        [
            &[("Earnings", Term("earnings")), ("share", Term("share"))],
            &[
                ("common share", Term("common")),
                ("earnings", Term("earnings")),
                ("share", Term("share")),
            ],
        ],
        &[Term("earnings"), Term("share"), Term("common")],
    );
}

#[test]
fn the_zero_dividend_condition_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_dividends_declared_per_share",
        [
            &[
                ("dividend", Term("dividend")),
                ("declared", Term("declared")),
                ("share", Term("share")),
            ],
            &[
                ("dividend", Term("dividend")),
                ("declared", Term("declared")),
                ("common share", Term("common")),
                ("filings", Term("filing")),
            ],
        ],
        &[
            Term("dividend"),
            Term("declared"),
            Term("share"),
            Term("common"),
            Term("filing"),
        ],
    );
}
