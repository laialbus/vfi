//! Retention per share as a caller reaches it: a history in, and at each
//! duration period one less the dividend declared per share over diluted
//! earnings per share, or the reasons it has none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Period, Resolution, Row, SetBy, Silence,
};

const CIK: &str = "0000320193";

const NAME: &str = "retention_per_share";

const PAYOUT: &str = "dividend_payout_per_share";

const OPENING: &str = "2023-12-31";

const CLOSING: &str = "2024-12-31";

fn instant(at: &str) -> Period {
    Period::Instant { at: at.into() }
}

fn year() -> Period {
    Period::Duration {
        start: "2024-01-01".into(),
        end: CLOSING.into(),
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

/// `name`'s outcome over the year with `given` stated.
fn outcome_of(name: &str, given: &[(Concept, Resolution)]) -> Outcome {
    let hand_over = handed(vec![row(year(), given)]);
    outcome_at(&hand_over, &year(), name).expect("the metric is stated at a duration")
}

fn outcome(given: &[(Concept, Resolution)]) -> Outcome {
    outcome_of(NAME, given)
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
fn retention_is_one_less_the_payout_at_the_same_row() {
    let given = per_share(value("0.5"), value("2"));
    assert_eq!(outcome(&given), figure("0.75"));
    assert_eq!(outcome_of(PAYOUT, &given), figure("0.25"));
}

#[test]
fn a_zero_diluted_earnings_per_share_declines_retention_as_it_declines_the_payout() {
    for zero in ["0", "-0", "0.000"] {
        let given = per_share(value("0.5"), value(zero));
        let zero_earnings = absent(declined("zero_earnings_per_share_diluted"), Vec::new());
        assert_eq!(outcome(&given), zero_earnings, "{zero}");
        assert_eq!(outcome_of(PAYOUT, &given), zero_earnings, "{zero}");
    }
}

#[test]
fn a_loss_per_share_declines_retention_as_it_declines_the_payout() {
    for (dividend, loss) in [("0.5", "-2"), ("0", "-1")] {
        let given = per_share(value(dividend), value(loss));
        let at_a_loss = absent(declined("negative_earnings_per_share_diluted"), Vec::new());
        assert_eq!(outcome(&given), at_a_loss, "{dividend} over {loss}");
        assert_eq!(
            outcome_of(PAYOUT, &given),
            at_a_loss,
            "{dividend} over {loss}"
        );
    }
}

/// A filer that pays out more than it earns keeps less than nothing, and the
/// figure stands.
#[test]
fn a_payout_above_one_over_a_profit_gives_a_retention_below_zero() {
    let given = per_share(value("1.2"), value("1"));
    assert_eq!(outcome(&given), figure("-0.2"));
    assert_eq!(outcome_of(PAYOUT, &given), figure("1.2"));
}

#[test]
fn a_dividend_of_zero_retains_all_of_the_earnings() {
    for dividend in [value("0"), silent_zero()] {
        assert_eq!(outcome(&per_share(dividend, value("2"))), figure("1"));
    }
}

#[test]
fn an_unknown_diluted_earnings_per_share_is_named_at_the_duration() {
    let given = per_share(value("0.5"), unknown());
    let at = row(year(), &given);
    let reason = Reason::input_unknown(&at, Concept::EarningsPerShareDiluted)
        .expect("diluted earnings per share are Unknown at the row");
    assert_eq!(outcome(&given), absent(reason, Vec::new()));
}

#[test]
fn both_inputs_unknown_give_two_reasons_the_dividend_first() {
    let given = per_share(unknown(), unknown());
    let at = row(year(), &given);
    let unknown =
        |concept| Reason::input_unknown(&at, concept).expect("the concept is Unknown at the row");
    assert_eq!(
        outcome(&given),
        absent(
            unknown(Concept::DividendsDeclaredPerShare),
            vec![unknown(Concept::EarningsPerShareDiluted)]
        )
    );
}

#[test]
fn unknown_preferred_concepts_at_every_row_leave_the_figure_as_it_is() {
    let [dividend, earnings] = per_share(value("0.5"), value("2"));
    let given = [
        dividend,
        earnings,
        (Concept::PreferredEquity, unknown()),
        (Concept::PreferredDividends, unknown()),
    ];
    let hand_over = handed(vec![
        row(instant(OPENING), &given),
        row(instant(CLOSING), &given),
        row(year(), &given),
    ]);
    assert_eq!(outcome_at(&hand_over, &year(), NAME), Some(figure("0.75")));
}

#[test]
fn an_instant_period_carries_no_retention_per_share() {
    let given = per_share(value("0.5"), value("2"));
    let hand_over = handed(vec![row(instant(CLOSING), &given), row(year(), &given)]);
    assert_eq!(outcome_at(&hand_over, &instant(CLOSING), NAME), None);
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
        (year(), PAYOUT, "0.25"),
        (year(), "dividend_coverage_per_share", "4"),
        (year(), "return_on_assets", "-0.25"),
        (year(), "asset_turnover", "2"),
        (year(), "return_on_equity", "-0.25"),
        (year(), "return_on_common_equity", "-1"),
        (year(), NAME, "0.75"),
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

/// A cash dividend paid that differs from the one declared.
#[test]
fn the_cash_paid_and_the_totals_leave_the_figure_as_it_is() {
    let [dividend, earnings] = per_share(value("0.5"), value("2"));
    for (paid, income) in [("1", "10"), ("900", "-10")] {
        let given = [
            dividend.clone(),
            earnings.clone(),
            (Concept::DividendsPaid, value(paid)),
            (Concept::NetIncome, value(income)),
        ];
        assert_eq!(outcome(&given), figure("0.75"), "{paid}, {income}");
    }
}

/// A profit of 2 a share, and the same profit over more shares.
#[test]
fn a_profit_spread_over_more_shares_gives_a_retention_no_higher() {
    let of = |dividend, earnings| outcome(&per_share(value(dividend), value(earnings)));
    assert_eq!(of("0.5", "2"), figure("0.75"));
    assert_eq!(of("0.5", "1.6"), figure("0.6875"));
    assert_eq!(of("0", "2"), figure("1"));
    assert_eq!(of("0", "1.6"), figure("1"));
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
        panic!("{name} is a figure over the year");
    };
    shorter(&figure, Figure::Metric(name), catalogue().shown.digits)
        .expect("the catalogue holds the metric")
        .characters()
        .to_string()
}

#[test]
fn every_part_is_written_and_the_source_is_its_own_item_and_says_the_list_is_over_totals() {
    let [said, .., source] = six(NAME);
    assert_eq!(said, "Retention rate");
    assert!(
        source.contains(
            "\"Retention rate = (Net income attributable to common shares – Common share dividends) \
             ÷ Net income attributable to common shares = 1 – Payout ratio\" (CFA Institute, CFA \
             Program Level II Financial Ratio List, item 36, "
        ),
        "{source}"
    );
    assert_eq!(
        source.matches("not read from the workspace").count(),
        2,
        "{source}"
    );
    assert!(
        source.contains(
            "The list states it over the company's totals. The tool works it out for each share"
        ),
        "{source}"
    );
}

#[test]
fn a_figure_not_read_beyond_one_and_zero_says_the_tool_does_not_know() {
    let [_, _, high, low, ..] = six(NAME);
    assert!(
        high.starts_with("A figure of 1 means the company kept all"),
        "{high}"
    );
    assert!(low.contains("kept less than nothing"), "{low}");
    for part in [high, low] {
        assert!(part.contains("the tool does not know"), "{part}");
    }
}

/// The amounts the example invents, handed to analyze as a filer's.
#[test]
fn the_example_shows_the_figure_analyze_gives() {
    let [_, measures, ..] = six(NAME);
    let worked = as_shown(outcome(&per_share(value("0.50"), value("2.00"))), NAME);
    assert!(
        measures.ends_with(&format!(
            "An invented company earns $2.00 a share and declares a dividend of $0.50. Its \
             retention rate is {worked}."
        )),
        "{measures}"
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

#[test]
fn it_names_each_term_it_uses() {
    names_its_terms(
        "retention_per_share",
        [
            &[],
            &[
                ("share", Term("share")),
                ("earnings", Term("earnings")),
                ("declares", Term("declared")),
                ("dividend", Term("dividend")),
            ],
            &[("earnings", Term("earnings"))],
            &[],
            &[
                ("loss", Term("loss")),
                ("earnings", Term("earnings")),
                ("dividend", Term("dividend")),
                ("filings", Term("filing")),
                ("declared", Term("declared")),
                ("diluted", Term("diluted")),
                ("options", Term("options")),
                ("convertibles", Term("convertibles")),
                ("shares", Term("share")),
            ],
            &[
                (PASSAGE, ExplainedBy::Concept(Concept::NetIncome)),
                (PASSAGE, Term("common")),
                (PASSAGE, Term("dividend")),
                (PASSAGE, Term("payout")),
                ("share", Term("share")),
                ("filings", Term("filing")),
            ],
        ],
        &[
            Term("share"),
            Term("earnings"),
            Term("declared"),
            Term("dividend"),
            Term("loss"),
            Term("filing"),
            Term("diluted"),
            Term("options"),
            Term("convertibles"),
            ExplainedBy::Concept(Concept::NetIncome),
            Term("common"),
            Term("payout"),
            Term("earnings_per_share"),
            ExplainedBy::Metric("dividend_payout_per_share"),
        ],
    );
}
