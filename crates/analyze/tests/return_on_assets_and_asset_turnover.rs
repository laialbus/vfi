//! Return on assets and asset turnover as a caller reaches them: a history
//! in, and at each duration period each figure over the average of total
//! assets at the instants the duration opens and closes at, or the reasons it
//! has none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::rank::Better;
use vfi_analyze::settings::default_composite;
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};

const CIK: &str = "0000320193";

const NAMES: [&str; 2] = ["return_on_assets", "asset_turnover"];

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
    duration("2024-01-01", "2024-12-31")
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

/// The year's flows: net income 10 and revenue 50.
fn flows(period: Period) -> Row {
    row(
        period,
        &[
            (Concept::NetIncome, value("10")),
            (Concept::Revenue, value("50")),
        ],
    )
}

fn total_assets(at: &str, resolution: Resolution) -> Row {
    row(instant(at), &[(Concept::TotalAssets, resolution)])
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
fn outcome(rows: Vec<Row>, name: &str) -> Outcome {
    outcome_at(&handed(rows), &year(), name).expect("the metric is stated at a duration")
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

fn no_period(sought_by: &str) -> Reason {
    Reason::no_period(year(), sought_by.into())
}

fn declined(condition: &str) -> Reason {
    Reason::declined(condition.into())
}

#[test]
fn over_the_average_of_the_two_instants_each_is_its_figure() {
    let rows = || {
        vec![
            flows(year()),
            total_assets("2023-12-31", value("90")),
            total_assets("2024-12-31", value("110")),
        ]
    };
    assert_eq!(outcome(rows(), "return_on_assets"), figure("0.1"));
    assert_eq!(outcome(rows(), "asset_turnover"), figure("0.5"));
}

#[test]
fn a_history_lacking_the_closing_instant_gives_no_period_sought_by_the_closing() {
    let rows = || vec![flows(year()), total_assets("2023-12-31", value("90"))];
    for name in NAMES {
        assert_eq!(
            outcome(rows(), name),
            absent(no_period("closing_instant"), Vec::new()),
            "{name}"
        );
    }
}

#[test]
fn a_history_lacking_the_opening_instant_gives_no_period_sought_by_the_opening() {
    let rows = || vec![flows(year()), total_assets("2024-12-31", value("110"))];
    for name in NAMES {
        assert_eq!(
            outcome(rows(), name),
            absent(no_period("opening_instant"), Vec::new()),
            "{name}"
        );
    }
}

#[test]
fn a_history_lacking_both_instants_gives_both_opening_first() {
    for name in NAMES {
        assert_eq!(
            outcome(vec![flows(year())], name),
            absent(
                no_period("opening_instant"),
                vec![no_period("closing_instant")]
            ),
            "{name}"
        );
    }
}

#[test]
fn no_near_instant_stands_in_for_the_opening() {
    let rows = || {
        vec![
            flows(year()),
            total_assets("2023-09-30", value("90")),
            total_assets("2024-09-30", value("100")),
            total_assets("2024-12-31", value("110")),
        ]
    };
    for name in NAMES {
        assert_eq!(
            outcome(rows(), name),
            absent(no_period("opening_instant"), Vec::new()),
            "{name}"
        );
    }
}

#[test]
fn a_duration_ending_at_the_date_does_not_stand_in_for_the_closing_instant() {
    let rows = || {
        vec![
            flows(year()),
            row(
                duration("2024-10-01", "2024-12-31"),
                &[(Concept::TotalAssets, value("110"))],
            ),
            total_assets("2023-12-31", value("90")),
        ]
    };
    for name in NAMES {
        assert_eq!(
            outcome(rows(), name),
            absent(no_period("closing_instant"), Vec::new()),
            "{name}"
        );
    }
}

#[test]
fn an_unknown_balance_at_the_sought_instant_names_that_instant_and_not_the_duration() {
    let closing = total_assets("2024-12-31", unknown());
    let reason = Reason::input_unknown(&closing, Concept::TotalAssets)
        .expect("total assets are Unknown at the instant");
    assert_eq!(
        reason.names(),
        &Names::InputUnknown {
            concept: Concept::TotalAssets,
            period: instant("2024-12-31"),
        }
    );
    let rows = || {
        vec![
            flows(year()),
            total_assets("2023-12-31", value("90")),
            closing.clone(),
        ]
    };
    for name in NAMES {
        assert_eq!(
            outcome(rows(), name),
            absent(reason.clone(), Vec::new()),
            "{name}"
        );
    }
}

#[test]
fn every_read_is_made_and_the_reasons_follow_the_read_order() {
    let computing = row(
        year(),
        &[
            (Concept::NetIncome, unknown()),
            (Concept::Revenue, unknown()),
        ],
    );
    let closing = total_assets("2024-12-31", unknown());
    let rows = vec![computing.clone(), closing.clone()];
    let hand_over = handed(rows);
    for (name, flow) in NAMES
        .into_iter()
        .zip([Concept::NetIncome, Concept::Revenue])
    {
        assert_eq!(
            outcome_at(&hand_over, &year(), name),
            Some(absent(
                Reason::input_unknown(&computing, flow).expect("the flow is Unknown"),
                vec![
                    no_period("opening_instant"),
                    Reason::input_unknown(&closing, Concept::TotalAssets)
                        .expect("total assets are Unknown at the closing instant"),
                ]
            )),
            "{name}"
        );
    }
}

#[test]
fn a_balance_outside_the_decimal_grammar_is_declined_at_its_read() {
    let rows = || {
        vec![
            flows(year()),
            total_assets("2023-12-31", value("9e1")),
            total_assets("2024-12-31", value("1,100")),
        ]
    };
    for name in NAMES {
        assert_eq!(
            outcome(rows(), name),
            absent(
                declined("input_not_a_decimal"),
                vec![declined("input_not_a_decimal")]
            ),
            "{name}"
        );
    }
}

#[test]
fn a_start_outside_the_grammar_declines_the_opening_read() {
    let odd = duration("2024-1-01", "2024-12-31");
    let hand_over = handed(vec![
        flows(odd.clone()),
        total_assets("2023-12-31", value("90")),
        total_assets("2024-12-31", value("110")),
    ]);
    for name in NAMES {
        assert_eq!(
            outcome_at(&hand_over, &odd, name),
            Some(absent(declined("start_not_a_date"), Vec::new())),
            "{name}"
        );
    }
}

#[test]
fn a_transition_period_opens_at_the_day_before_it_starts() {
    let transition = duration("2023-05-01", "2023-12-31");
    let hand_over = handed(vec![
        flows(transition.clone()),
        total_assets("2023-04-30", value("90")),
        total_assets("2023-12-31", value("110")),
    ]);
    assert_eq!(
        outcome_at(&hand_over, &transition, "return_on_assets"),
        Some(figure("0.1"))
    );
    assert_eq!(
        outcome_at(&hand_over, &transition, "asset_turnover"),
        Some(figure("0.5"))
    );
}

#[test]
fn a_zero_average_declines_each_metric_under_its_own_condition() {
    let rows = || {
        vec![
            flows(year()),
            total_assets("2023-12-31", value("-10")),
            total_assets("2024-12-31", value("10")),
        ]
    };
    for name in NAMES {
        assert_eq!(
            outcome(rows(), name),
            absent(declined("zero_average_total_assets"), Vec::new()),
            "{name}"
        );
    }
}

#[test]
fn a_history_of_instants_alone_states_neither() {
    let hand_over = handed(vec![
        total_assets("2023-12-31", value("90")),
        total_assets("2024-12-31", value("110")),
    ]);
    for at in ["2023-12-31", "2024-12-31"] {
        for name in NAMES {
            assert_eq!(outcome_at(&hand_over, &instant(at), name), None, "{name}");
        }
    }
}

#[test]
fn a_banks_rows_compute_both() {
    let bank = |period: Period, given: &[(Concept, Resolution)]| {
        support::row_at(
            period,
            std::array::from_fn(|at| {
                let concept = Concept::ALL[at];
                given
                    .iter()
                    .find(|(given, _)| *given == concept)
                    .map(|(_, resolution)| resolution.clone())
                    .or_else(|| {
                        concept
                            .definition()
                            .applies_to
                            .excluding(Kind::Bank)
                            .map(|excluded| Resolution::NotApplicable { excluded })
                    })
                    .unwrap_or_else(|| value("7"))
            }),
        )
    };
    let rows = || {
        vec![
            bank(
                year(),
                &[
                    (Concept::NetIncome, value("10")),
                    (Concept::Revenue, value("50")),
                ],
            ),
            bank(
                instant("2023-12-31"),
                &[(Concept::TotalAssets, value("90"))],
            ),
            bank(
                instant("2024-12-31"),
                &[(Concept::TotalAssets, value("110"))],
            ),
        ]
    };
    assert_eq!(outcome(rows(), "return_on_assets"), figure("0.1"));
    assert_eq!(outcome(rows(), "asset_turnover"), figure("0.5"));
}

#[test]
fn a_net_loss_gives_a_negative_return() {
    let rows = vec![
        row(year(), &[(Concept::NetIncome, value("-5"))]),
        total_assets("2023-12-31", value("90")),
        total_assets("2024-12-31", value("110")),
    ];
    assert_eq!(outcome(rows, "return_on_assets"), figure("-0.05"));
}

#[test]
fn adding_the_metrics_adds_no_setting_and_keeps_the_version() {
    let premises = handed(vec![flows(year())]).premises().clone();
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

/// Net income `income` and revenue `revenue` over the year, and total assets
/// `opening` and `closing` at the instants it opens and closes at.
fn year_of(income: &str, revenue: &str, opening: &str, closing: &str) -> Vec<Row> {
    vec![
        row(
            year(),
            &[
                (Concept::NetIncome, value(income)),
                (Concept::Revenue, value(revenue)),
            ],
        ),
        total_assets("2023-12-31", value(opening)),
        total_assets("2024-12-31", value(closing)),
    ]
}

#[test]
fn more_profit_from_the_same_assets_gives_a_higher_return() {
    for (income, expected) in [("10", "0.1"), ("20", "0.2"), ("30", "0.3")] {
        assert_eq!(
            outcome(year_of(income, "50", "90", "110"), "return_on_assets"),
            figure(expected),
            "{income}"
        );
    }
}

#[test]
fn a_company_that_makes_a_loss_can_show_a_high_turnover() {
    let rows = || year_of("-40", "900", "90", "110");
    assert_eq!(outcome(rows(), "return_on_assets"), figure("-0.4"));
    assert_eq!(outcome(rows(), "asset_turnover"), figure("9"));
}

/// Total assets are 100 at each end of the year and 900 in the middle of it.
#[test]
fn a_balance_between_the_two_instants_is_not_read() {
    let rows = || {
        let mut rows = year_of("10", "50", "100", "100");
        rows.push(total_assets("2024-06-30", value("900")));
        rows
    };
    assert_eq!(outcome(rows(), "return_on_assets"), figure("0.1"));
    assert_eq!(outcome(rows(), "asset_turnover"), figure("0.5"));
}

#[test]
fn a_quarter_and_its_year_are_each_a_figure_of_their_own_flow() {
    let quarter = duration("2024-10-01", "2024-12-31");
    let mut rows = year_of("40", "200", "100", "100");
    rows.push(total_assets("2024-09-30", value("100")));
    rows.push(row(
        quarter.clone(),
        &[
            (Concept::NetIncome, value("10")),
            (Concept::Revenue, value("50")),
        ],
    ));
    let hand_over = handed(rows);
    for (period, name, expected) in [
        (year(), "return_on_assets", "0.4"),
        (quarter.clone(), "return_on_assets", "0.1"),
        (year(), "asset_turnover", "2"),
        (quarter, "asset_turnover", "0.5"),
    ] {
        assert_eq!(
            outcome_at(&hand_over, &period, name),
            Some(figure(expected)),
            "{name} at {period:?}"
        );
    }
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
fn every_part_of_both_is_written_and_each_source_is_its_own_item_of_the_list() {
    for (name, plain_name, item) in [
        (
            "return_on_assets",
            "Return on assets",
            "\"Return on assets = Net income ÷ Average total assets\" (CFA Institute, CFA Program \
             Level II Financial Ratio List, item 20, ",
        ),
        (
            "asset_turnover",
            "Asset turnover",
            "\"Total asset turnover ratio = Total revenue ÷ Average total assets\" (CFA Institute, \
             CFA Program Level II Financial Ratio List, item 14, ",
        ),
    ] {
        let [said, .., source] = six(name);
        assert_eq!(said, plain_name);
        assert!(source.contains(item), "{name}: {source}");
        assert!(source.contains("not read from the workspace"), "{name}");
    }
}

#[test]
fn a_high_return_on_assets_is_called_better_only_as_the_default_ranking_counts_it() {
    let better = default_composite()
        .criteria
        .into_iter()
        .find(|criterion| &*criterion.metric == "return_on_assets")
        .map(|criterion| criterion.better);
    assert_eq!(better, Some(Better::Higher));
    let [_, _, high, ..] = six("return_on_assets");
    assert!(
        high.starts_with("In the tool's default ranking, higher is better."),
        "{high}"
    );
    assert!(high.contains("not advice to buy or sell"), "{high}");
}

#[test]
fn the_turnover_says_the_tool_does_not_know_how_a_high_or_a_low_figure_is_read() {
    let [_, _, high, low, ..] = six("asset_turnover");
    for part in [high, low] {
        assert!(part.starts_with("The tool does not know"), "{part}");
    }
}

/// The amounts each example invents, handed to analyze as a filer's.
#[test]
fn each_example_shows_the_figure_analyze_gives() {
    let rows = || year_of("80", "1500", "900", "1100");
    for (name, example) in [
        (
            "return_on_assets",
            "An invented company owns $900 at the start of the year and $1,100 at the end, and \
             makes a profit of $80. Its return on assets is ",
        ),
        (
            "asset_turnover",
            "An invented company owns $900 at the start of the year and $1,100 at the end, and has \
             sales of $1,500. Its asset turnover is ",
        ),
    ] {
        let [_, measures, ..] = six(name);
        let worked = as_shown(outcome(rows(), name), name);
        assert!(
            measures.ends_with(&format!("{example}{worked}.")),
            "{name}: {measures}"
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
fn the_return_on_assets_names_each_term_it_uses() {
    names_its_terms(
        "return_on_assets",
        [
            &[],
            &[("profit", Term("profit"))],
            &[("profit", Term("profit"))],
            &[("loss", Term("loss"))],
            &[
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("REITs", Term("reit")),
                ("investment funds", Term("investment_company")),
                ("one-off loss", Term("one_time_gain")),
                (
                    "business the company has discontinued",
                    Term("discontinued_business"),
                ),
                ("profit", Term("profit")),
                ("profit", Term("profit")),
                ("discontinued business", Term("discontinued_business")),
                ("quarter", Term("quarter")),
                ("profit", Term("profit")),
                ("share", Term("share")),
                ("share price", Term("share_price")),
            ],
            &[
                (PASSAGE, ExplainedBy::Concept(Concept::NetIncome)),
                (PASSAGE, ExplainedBy::Concept(Concept::TotalAssets)),
            ],
        ],
        &[
            Term("profit"),
            Term("loss"),
            Term("bank"),
            Term("insurer"),
            Term("reit"),
            Term("investment_company"),
            Term("one_time_gain"),
            Term("discontinued_business"),
            Term("quarter"),
            Term("share"),
            Term("share_price"),
            ExplainedBy::Concept(Concept::NetIncome),
            ExplainedBy::Concept(Concept::TotalAssets),
            Term("duration"),
            Term("instant"),
        ],
    );
}

#[test]
fn the_asset_turnover_names_each_term_it_uses() {
    names_its_terms(
        "asset_turnover",
        [
            &[],
            &[("sales", ExplainedBy::Concept(Concept::Revenue))],
            &[("signal", Term("signal"))],
            &[],
            &[
                ("industry", Term("industry")),
                ("Altman's score", ExplainedBy::Metric("altman_z_score")),
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
                ("loss", Term("loss")),
                ("bank", Term("bank")),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("quarter", Term("quarter")),
            ],
            &[
                (PASSAGE, ExplainedBy::Concept(Concept::Revenue)),
                (PASSAGE, ExplainedBy::Concept(Concept::TotalAssets)),
            ],
        ],
        &[
            ExplainedBy::Concept(Concept::Revenue),
            Term("signal"),
            Term("industry"),
            ExplainedBy::Metric("altman_z_score"),
            Term("loss"),
            Term("bank"),
            ExplainedBy::Concept(Concept::InterestExpense),
            Term("quarter"),
            ExplainedBy::Concept(Concept::TotalAssets),
            Term("duration"),
            Term("instant"),
        ],
    );
}
