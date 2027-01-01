//! Sustainable growth on common equity as a caller reaches it: a history in,
//! and at each duration period return on common equity times retention per
//! share at that duration, or the reasons either has none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Settings, analyze, catalogue};
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Period, Resolution, Row,
};

const CIK: &str = "0000320193";

const NAME: &str = "sustainable_growth_on_common_equity";

const RETURN: &str = "return_on_common_equity";

const RETENTION: &str = "retention_per_share";

const OPENING: &str = "2023-12-31";

const CLOSING: &str = "2024-12-31";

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
    duration("2024-01-01", CLOSING)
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

/// The four flows over `period`: net income, preferred dividends, dividends
/// declared per share and diluted earnings per share.
fn flows(period: Period, earnings_per_share_diluted: Resolution) -> Row {
    row(
        period,
        &[
            (Concept::NetIncome, value("120")),
            (Concept::PreferredDividends, value("20")),
            (Concept::DividendsDeclaredPerShare, value("0.5")),
            (Concept::EarningsPerShareDiluted, earnings_per_share_diluted),
        ],
    )
}

/// Shareholders' equity and preferred equity at the instant `at`.
fn balances(at: &str, shareholders_equity: Resolution, preferred_equity: Resolution) -> Row {
    row(
        instant(at),
        &[
            (Concept::ShareholdersEquity, shareholders_equity),
            (Concept::PreferredEquity, preferred_equity),
        ],
    )
}

/// The year's flows with `earnings_per_share_diluted`, and shareholders'
/// equity `1000` and preferred equity `200` at both instants.
fn year_with(earnings_per_share_diluted: &str) -> Vec<Row> {
    vec![
        flows(year(), value(earnings_per_share_diluted)),
        balances(OPENING, value("1000"), value("200")),
        balances(CLOSING, value("1000"), value("200")),
    ]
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

/// `name`'s outcome over the year, from a history of `rows`.
fn outcome_of(rows: Vec<Row>, name: &str) -> Outcome {
    outcome_at(&handed(rows), &year(), name).expect("the metric is stated at a duration")
}

fn outcome(rows: Vec<Row>) -> Outcome {
    outcome_of(rows, NAME)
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

fn reasons(outcome: Outcome) -> Vec<Reason> {
    match outcome {
        Outcome::Absent { reasons } => reasons.each().cloned().collect(),
        Outcome::Value { figure, .. } => panic!("a figure, {figure}, where reasons were expected"),
    }
}

fn no_period(sought_by: &str) -> Reason {
    Reason::no_period(year(), sought_by.into())
}

fn declined(condition: &str) -> Reason {
    Reason::declined(condition.into())
}

#[test]
fn return_on_common_equity_times_retention_per_share_is_its_figure() {
    let rows = year_with("2");
    assert_eq!(outcome(rows.clone()), figure("0.09375"));
    assert_eq!(outcome_of(rows.clone(), RETURN), figure("0.125"));
    assert_eq!(outcome_of(rows, RETENTION), figure("0.75"));
}

#[test]
fn a_loss_per_share_declines_as_it_declines_retention() {
    let rows = year_with("-2");
    let at_a_loss = absent(declined("negative_earnings_per_share_diluted"), Vec::new());
    assert_eq!(outcome(rows.clone()), at_a_loss);
    assert_eq!(outcome_of(rows, RETENTION), at_a_loss);
}

/// Common equity is -50 at both instants, so a loss over it would read as a
/// positive return, and a positive growth rate.
#[test]
fn a_negative_common_equity_and_a_loss_give_both_reasons_return_on_common_equitys_first() {
    let rows = vec![
        flows(year(), value("-2")),
        balances(OPENING, value("150"), value("200")),
        balances(CLOSING, value("150"), value("200")),
    ];
    assert_eq!(
        outcome(rows.clone()),
        absent(
            declined("negative_common_equity"),
            vec![declined("negative_earnings_per_share_diluted")]
        )
    );
    assert_eq!(
        outcome_of(rows.clone(), RETURN),
        absent(declined("negative_common_equity"), Vec::new())
    );
    let mut over_a_profit = rows;
    over_a_profit[0] = flows(year(), value("2"));
    assert_eq!(
        outcome(over_a_profit),
        absent(declined("negative_common_equity"), Vec::new())
    );
}

#[test]
fn an_unknown_preferred_equity_and_diluted_earnings_give_both_metrics_reasons_in_order() {
    let rows = vec![
        flows(year(), unknown()),
        balances(OPENING, value("1000"), unknown()),
        balances(CLOSING, value("1000"), unknown()),
    ];
    let given = reasons(outcome(rows.clone()));
    let return_on_common_equity = reasons(outcome_of(rows.clone(), RETURN));
    let retention_per_share = reasons(outcome_of(rows.clone(), RETENTION));
    assert_eq!(
        given,
        [return_on_common_equity.clone(), retention_per_share.clone()].concat()
    );
    let unknown = |row: &Row, concept| {
        Reason::input_unknown(row, concept).expect("the concept is Unknown at the row")
    };
    assert_eq!(
        return_on_common_equity,
        [
            unknown(&rows[1], Concept::PreferredEquity),
            unknown(&rows[2], Concept::PreferredEquity)
        ]
    );
    assert_eq!(
        retention_per_share,
        [unknown(&rows[0], Concept::EarningsPerShareDiluted)]
    );
}

#[test]
fn a_history_lacking_the_closing_instant_gives_no_period_sought_by_the_closing_first() {
    let rows = vec![
        flows(year(), value("2")),
        balances(OPENING, value("1000"), value("200")),
    ];
    assert_eq!(
        outcome(rows),
        absent(
            no_period("closing_instant"),
            vec![no_period("closing_instant")]
        )
    );
}

#[test]
fn shareholders_equity_equal_to_preferred_equity_declines_as_zero_common_equity() {
    let rows = vec![
        flows(year(), value("2")),
        balances(OPENING, value("200"), value("200")),
        balances(CLOSING, value("200"), value("200")),
    ];
    assert_eq!(
        outcome(rows),
        absent(declined("zero_common_equity"), Vec::new())
    );
}

#[test]
fn a_zero_diluted_earnings_per_share_declines_as_it_declines_retention() {
    assert_eq!(
        outcome(year_with("0")),
        absent(declined("zero_earnings_per_share_diluted"), Vec::new())
    );
}

#[test]
fn both_conditions_met_at_one_row_give_both_declines_in_order() {
    let rows = vec![
        flows(year(), value("0")),
        balances(OPENING, value("200"), value("200")),
        balances(CLOSING, value("200"), value("200")),
    ];
    assert_eq!(
        outcome(rows),
        absent(
            declined("zero_common_equity"),
            vec![declined("zero_earnings_per_share_diluted")]
        )
    );
}

#[test]
fn a_start_outside_the_grammar_declines_as_start_not_a_date() {
    let odd = duration("2024-1-01", CLOSING);
    let hand_over = handed(vec![
        flows(odd.clone(), value("2")),
        balances(OPENING, value("1000"), value("200")),
        balances(CLOSING, value("1000"), value("200")),
    ]);
    assert_eq!(
        outcome_at(&hand_over, &odd, NAME),
        Some(absent(
            declined("start_not_a_date"),
            vec![declined("start_not_a_date")]
        ))
    );
}

#[test]
fn an_instant_period_carries_no_sustainable_growth_on_common_equity() {
    let hand_over = handed(year_with("2"));
    for at in [OPENING, CLOSING] {
        assert_eq!(outcome_at(&hand_over, &instant(at), NAME), None, "{at}");
    }
    assert!(outcome_at(&hand_over, &year(), NAME).is_some());
}

#[test]
fn every_earlier_metric_is_computed_as_before_beside_it() {
    let given = [
        (Concept::GrossProfit, value("2")),
        (Concept::OperatingIncome, value("3")),
        (Concept::NetIncome, value("-1")),
        (Concept::Revenue, value("8")),
        (Concept::InterestExpense, value("4")),
        (Concept::ShortTermDebt, value("2")),
        (Concept::LongTermDebt, value("3")),
        (Concept::ShareholdersEquity, value("4")),
        (Concept::PreferredEquity, value("2")),
        (Concept::TotalLiabilities, value("3")),
        (Concept::TotalAssets, value("4")),
        (Concept::CurrentAssets, value("9")),
        (Concept::Inventory, value("1")),
        (Concept::CashAndEquivalents, value("2")),
        (Concept::CurrentLiabilities, value("4")),
        (Concept::DividendsPaid, value("1")),
        (Concept::PreferredDividends, value("1")),
        (Concept::OperatingCashFlow, value("7")),
        (Concept::CapitalExpenditure, value("3")),
        (Concept::DividendsDeclaredPerShare, value("1")),
        (Concept::EarningsPerShareDiluted, value("4")),
    ];
    let hand_over = handed(vec![
        row(instant(OPENING), &given),
        row(instant(CLOSING), &given),
        row(year(), &given),
    ]);
    for (period, name, characters) in [
        (year(), "gross_margin", "0.25"),
        (year(), "operating_margin", "0.375"),
        (year(), "net_margin", "-0.125"),
        (year(), "interest_coverage", "0.75"),
        (instant(CLOSING), "debt_to_equity", "1.25"),
        (instant(CLOSING), "liabilities_to_assets", "0.75"),
        (instant(CLOSING), "current_ratio", "2.25"),
        (instant(CLOSING), "quick_ratio", "2"),
        (instant(CLOSING), "cash_ratio", "0.5"),
        (year(), "dividend_payout_on_earnings", "-1"),
        (year(), "dividend_payout_on_free_cash_flow", "0.25"),
        (year(), "dividend_coverage", "-1"),
        (year(), "dividend_payout_per_share", "0.25"),
        (year(), "dividend_coverage_per_share", "4"),
        (year(), "return_on_assets", "-0.25"),
        (year(), "asset_turnover", "2"),
        (year(), "return_on_equity", "-0.25"),
        (year(), RETURN, "-1"),
        (year(), RETENTION, "0.75"),
        (year(), NAME, "-0.75"),
    ] {
        assert_eq!(
            outcome_at(&hand_over, &period, name),
            Some(figure(characters)),
            "{name}"
        );
    }
}

#[test]
fn adding_the_metric_adds_no_setting_and_keeps_the_version() {
    let premises = handed(vec![row(year(), &[])]).premises().clone();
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

/// The dividend declared is 0.5 a share, so earnings of 0.4 are a profit paid
/// out in full and more.
#[test]
fn paying_out_more_than_a_profit_gives_a_growth_below_zero() {
    let rows = year_with("0.4");
    assert_eq!(outcome_of(rows.clone(), RETURN), figure("0.125"));
    assert_eq!(outcome_of(rows.clone(), RETENTION), figure("-0.25"));
    assert_eq!(outcome(rows), figure("-0.03125"));
}

/// Ten times the shares stand at the closing as at the opening.
#[test]
fn new_shares_sold_are_not_counted() {
    let with_shares = |closing: &str| {
        let at = |at: &str, count: &str| {
            row(
                instant(at),
                &[
                    (Concept::ShareholdersEquity, value("1000")),
                    (Concept::PreferredEquity, value("200")),
                    (Concept::SharesOutstanding, value(count)),
                ],
            )
        };
        vec![
            flows(year(), value("2")),
            at(OPENING, "100"),
            at(CLOSING, closing),
        ]
    };
    assert_eq!(outcome(with_shares("100")), figure("0.09375"));
    assert_eq!(outcome(with_shares("1000")), figure("0.09375"));
}

/// The quarter's profit left for common is 25 and the year's 100.
#[test]
fn a_quarter_and_its_year_are_each_a_figure_of_their_own_profit() {
    let quarter = duration("2024-10-01", CLOSING);
    let mut rows = year_with("2");
    rows.push(balances("2024-09-30", value("1000"), value("200")));
    rows.push(row(
        quarter.clone(),
        &[
            (Concept::NetIncome, value("30")),
            (Concept::PreferredDividends, value("5")),
            (Concept::DividendsDeclaredPerShare, value("0.125")),
            (Concept::EarningsPerShareDiluted, value("0.5")),
        ],
    ));
    let hand_over = handed(rows);
    assert_eq!(
        outcome_at(&hand_over, &year(), NAME),
        Some(figure("0.09375"))
    );
    assert_eq!(
        outcome_at(&hand_over, &quarter, NAME),
        Some(figure("0.0234375"))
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

#[test]
fn every_part_is_written_and_the_source_is_its_own_item_and_says_which_return_is_taken() {
    let [said, .., source] = six(NAME);
    assert_eq!(said, "Sustainable growth rate");
    assert!(
        source.contains(
            "\"Sustainable growth rate = Retention rate × Return on equity\" (CFA Institute, CFA \
             Program Level II Financial Ratio List, item 37, "
        ),
        "{source}"
    );
    assert_eq!(
        source.matches("not read from the workspace").count(),
        2,
        "{source}"
    );
    assert!(
        source.contains("The tool takes the one on common equity"),
        "{source}"
    );
}

#[test]
fn a_high_and_a_low_figure_say_the_tool_does_not_know() {
    let [_, _, high, low, ..] = six(NAME);
    assert!(high.starts_with("The tool does not know"), "{high}");
    assert!(low.contains("the tool does not know"), "{low}");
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
fn it_names_each_term_it_uses() {
    names_its_terms(
        "sustainable_growth_on_common_equity",
        [
            &[],
            &[
                ("common", Term("common")),
                ("shareholders", Term("shareholder")),
                ("earnings", Term("earnings")),
                ("return", Term("return")),
            ],
            &[],
            &[("profit", Term("profit"))],
            &[
                ("return", Term("return")),
                ("earnings", Term("earnings")),
                ("shares", Term("share")),
                ("quarter", Term("quarter")),
                ("profit", Term("profit")),
                (
                    "return on common equity",
                    ExplainedBy::Metric("return_on_common_equity"),
                ),
                ("retention rate", ExplainedBy::Metric("retention_per_share")),
                ("common", Term("common")),
                ("shareholders", Term("shareholder")),
                ("loss", Term("loss")),
            ],
            &[
                (PASSAGE, ExplainedBy::Metric("retention_per_share")),
                (PASSAGE, ExplainedBy::Metric("return_on_equity")),
                ("common equity", Term("common")),
                ("earnings", Term("earnings")),
                ("shareholders", Term("shareholder")),
            ],
        ],
        &[
            Term("common"),
            Term("shareholder"),
            Term("earnings"),
            Term("return"),
            Term("profit"),
            Term("share"),
            Term("quarter"),
            ExplainedBy::Metric("return_on_common_equity"),
            ExplainedBy::Metric("retention_per_share"),
            Term("loss"),
            ExplainedBy::Metric("return_on_equity"),
            Term("income_available_to_common"),
            ExplainedBy::Concept(Concept::NetIncome),
            ExplainedBy::Concept(Concept::PreferredDividends),
            Term("duration"),
            ExplainedBy::Concept(Concept::ShareholdersEquity),
            ExplainedBy::Concept(Concept::PreferredEquity),
            Term("instant"),
            Term("dividend"),
            Term("declared"),
            Term("diluted"),
            Term("earnings_per_share"),
        ],
    );
}
