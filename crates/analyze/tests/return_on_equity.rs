//! Return on equity as a caller reaches it: a history in, and at each duration
//! period net income over the average of shareholders' equity at the instants
//! the duration opens and closes at, or the reasons it has none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Period, Resolution, Row,
};

const CIK: &str = "0000320193";

const NAME: &str = "return_on_equity";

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
/// a value the metric does not read as one of these.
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

fn net_income(period: Period, amount: &str) -> Row {
    row(period, &[(Concept::NetIncome, value(amount))])
}

fn shareholders_equity(at: &str, resolution: Resolution) -> Row {
    row(instant(at), &[(Concept::ShareholdersEquity, resolution)])
}

/// Net income `income` over the year, and shareholders' equity `opening` and
/// `closing` at the instants it opens and closes at.
fn year_of(income: &str, opening: &str, closing: &str) -> Vec<Row> {
    vec![
        net_income(year(), income),
        shareholders_equity("2023-12-31", value(opening)),
        shareholders_equity("2024-12-31", value(closing)),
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

/// The metric's outcome over the year, from a history of `rows`.
fn outcome(rows: Vec<Row>) -> Outcome {
    outcome_at(&handed(rows), &year(), NAME).expect("the metric is stated at a duration")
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
fn over_the_average_of_the_two_instants_it_is_its_figure() {
    assert_eq!(outcome(year_of("10", "90", "110")), figure("0.1"));
}

#[test]
fn a_negative_average_equity_declines_as_negative_average_shareholders_equity() {
    assert_eq!(
        outcome(year_of("10", "-40", "-60")),
        absent(declined("negative_average_shareholders_equity"), Vec::new())
    );
}

/// Equity of 60 then -20 averages 20: the condition asks the average, and
/// over it a loss reads as a loss.
#[test]
fn an_equity_below_zero_at_one_instant_over_an_average_above_zero_is_its_figure() {
    assert_eq!(outcome(year_of("-80", "60", "-20")), figure("-4"));
}

#[test]
fn a_net_loss_gives_a_negative_return() {
    assert_eq!(outcome(year_of("-5", "90", "110")), figure("-0.05"));
}

#[test]
fn a_history_lacking_the_closing_instant_gives_no_period_sought_by_the_closing() {
    let rows = vec![
        net_income(year(), "10"),
        shareholders_equity("2023-12-31", value("90")),
    ];
    assert_eq!(
        outcome(rows),
        absent(no_period("closing_instant"), Vec::new())
    );
}

#[test]
fn a_history_lacking_the_opening_instant_gives_no_period_sought_by_the_opening() {
    let rows = vec![
        net_income(year(), "10"),
        shareholders_equity("2024-12-31", value("110")),
    ];
    assert_eq!(
        outcome(rows),
        absent(no_period("opening_instant"), Vec::new())
    );
}

#[test]
fn an_unknown_equity_at_the_closing_instant_names_that_instant_and_not_the_duration() {
    let closing = shareholders_equity("2024-12-31", unknown());
    let reason = Reason::input_unknown(&closing, Concept::ShareholdersEquity)
        .expect("shareholders' equity is Unknown at the instant");
    assert_eq!(
        reason.names(),
        &Names::InputUnknown {
            concept: Concept::ShareholdersEquity,
            period: instant("2024-12-31"),
        }
    );
    let rows = vec![
        net_income(year(), "10"),
        shareholders_equity("2023-12-31", value("90")),
        closing,
    ];
    assert_eq!(outcome(rows), absent(reason, Vec::new()));
}

#[test]
fn a_zero_average_declines_under_the_entrys_own_condition() {
    assert_eq!(
        outcome(year_of("10", "10", "-10")),
        absent(declined("zero_average_shareholders_equity"), Vec::new())
    );
}

#[test]
fn the_preferred_terms_are_not_read() {
    let preferred_unknown = |period: Period, given: (Concept, Resolution)| {
        row(
            period,
            &[
                given,
                (Concept::PreferredEquity, unknown()),
                (Concept::PreferredDividends, unknown()),
            ],
        )
    };
    let rows = vec![
        preferred_unknown(year(), (Concept::NetIncome, value("10"))),
        preferred_unknown(
            instant("2023-12-31"),
            (Concept::ShareholdersEquity, value("90")),
        ),
        preferred_unknown(
            instant("2024-12-31"),
            (Concept::ShareholdersEquity, value("110")),
        ),
    ];
    assert_eq!(outcome(rows), figure("0.1"));
}

#[test]
fn a_start_outside_the_grammar_declines_the_opening_read() {
    let odd = duration("2024-1-01", "2024-12-31");
    let hand_over = handed(vec![
        net_income(odd.clone(), "10"),
        shareholders_equity("2023-12-31", value("90")),
        shareholders_equity("2024-12-31", value("110")),
    ]);
    assert_eq!(
        outcome_at(&hand_over, &odd, NAME),
        Some(absent(declined("start_not_a_date"), Vec::new()))
    );
}

#[test]
fn an_instant_period_carries_no_return_on_equity() {
    let hand_over = handed(year_of("10", "90", "110"));
    for at in ["2023-12-31", "2024-12-31"] {
        assert_eq!(outcome_at(&hand_over, &instant(at), NAME), None, "{at}");
    }
}

#[test]
fn adding_the_metric_adds_no_setting_and_keeps_the_version() {
    let premises = handed(year_of("10", "90", "110")).premises().clone();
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

/// Equity of 1 then 1 under a profit and a loss of 50.
#[test]
fn an_average_just_above_zero_gives_a_very_large_figure_of_the_profits_sign() {
    assert_eq!(outcome(year_of("50", "1", "1")), figure("50"));
    assert_eq!(outcome(year_of("-50", "1", "1")), figure("-50"));
}

/// Equity below zero at the opening and above zero on average.
#[test]
fn an_equity_below_zero_at_the_start_and_above_zero_on_average_shows_a_loss_as_a_loss() {
    assert_eq!(outcome(year_of("-80", "-20", "60")), figure("-4"));
}

#[test]
fn an_equity_between_the_two_instants_is_not_read() {
    let mut rows = year_of("10", "100", "100");
    rows.push(shareholders_equity("2024-06-30", value("900")));
    assert_eq!(outcome(rows), figure("0.1"));
}

#[test]
fn a_quarter_and_its_year_are_each_a_figure_of_their_own_profit() {
    let quarter = duration("2024-10-01", "2024-12-31");
    let mut rows = year_of("40", "100", "100");
    rows.push(shareholders_equity("2024-09-30", value("100")));
    rows.push(net_income(quarter.clone(), "10"));
    let hand_over = handed(rows);
    assert_eq!(outcome_at(&hand_over, &year(), NAME), Some(figure("0.4")));
    assert_eq!(outcome_at(&hand_over, &quarter, NAME), Some(figure("0.1")));
}

/// Liabilities of 150 over assets of 100.
#[test]
fn liabilities_to_assets_stands_where_a_negative_equity_leaves_the_return_absent() {
    let closing = instant("2024-12-31");
    let hand_over = handed(vec![
        net_income(year(), "-10"),
        shareholders_equity("2023-12-31", value("-50")),
        row(
            closing.clone(),
            &[
                (Concept::ShareholdersEquity, value("-50")),
                (Concept::TotalLiabilities, value("150")),
                (Concept::TotalAssets, value("100")),
            ],
        ),
    ]);
    assert_eq!(
        outcome_at(&hand_over, &year(), NAME),
        Some(absent(
            declined("negative_average_shareholders_equity"),
            Vec::new()
        ))
    );
    assert_eq!(
        outcome_at(&hand_over, &closing, "liabilities_to_assets"),
        Some(figure("1.5"))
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
        panic!("{name} is a figure over the year");
    };
    shorter(&figure, Figure::Metric(name), catalogue().shown.digits)
        .expect("the catalogue holds the metric")
        .characters()
        .to_string()
}

/// The sentence and the account a reader is shown of the condition `name`.
fn condition(name: &str) -> [String; 2] {
    let catalogue = catalogue();
    let held = catalogue
        .conditions
        .iter()
        .find(|condition| condition.name == name)
        .expect("the catalogue holds the condition");
    [Some(&held.said), held.account.as_ref()].map(|part| {
        part.and_then(shown)
            .expect("the condition's words are written")
    })
}

#[test]
fn every_part_is_written_and_the_source_is_its_own_item_of_the_list() {
    let [said, .., source] = six(NAME);
    assert_eq!(said, "Return on equity");
    assert!(
        source.contains(
            "\"Return on equity = Net income ÷ Average shareholders’ equity\" (CFA Institute, CFA \
             Program Level II Financial Ratio List, item 21, "
        ),
        "{source}"
    );
    assert!(source.contains("not read from the workspace"), "{source}");
}

#[test]
fn a_figure_not_read_beyond_its_sign_says_the_tool_does_not_know() {
    let [_, _, high, low, ..] = six(NAME);
    assert!(
        high.starts_with("A figure above zero means the company made a profit."),
        "{high}"
    );
    assert!(
        low.starts_with("A figure below zero means the company made a loss."),
        "{low}"
    );
    for part in [high, low] {
        assert!(part.contains("the tool does not know"), "{part}");
    }
}

#[test]
fn each_condition_says_its_own_side_of_zero() {
    let [zero, zero_account] = condition("zero_average_shareholders_equity");
    assert_eq!(
        zero,
        "The owners' stake was zero on average over the period."
    );
    assert!(zero_account.contains("divided by zero"), "{zero_account}");
    let [negative, negative_account] = condition("negative_average_shareholders_equity");
    assert_eq!(
        negative,
        "The owners' stake was below zero on average over the period."
    );
    assert!(
        negative_account.contains("a loss comes out as a gain"),
        "{negative_account}"
    );
}

/// The amounts the example invents, handed to analyze as a filer's.
#[test]
fn the_example_shows_the_figure_analyze_gives() {
    let [_, measures, ..] = six(NAME);
    let worked = as_shown(outcome(year_of("50", "225", "275")), NAME);
    assert!(
        measures.ends_with(&format!(
            "An invented company's stake goes from $225 to $275 on a profit of $50, and its return \
             is {worked}."
        )),
        "{measures}"
    );
}

#[test]
fn it_says_what_net_income_leaves_out_and_where_a_discontinued_business_is_counted() {
    let [.., misleads, _] = six(NAME);
    for held in [
        "The profit leaves out the results of a business the company has discontinued, and the \
         part that belongs to outside owners of companies it controls.",
        "Where a company reports only a profit that counts a discontinued business, the tool \
         takes that one.",
    ] {
        assert!(misleads.contains(held), "{misleads}");
    }
}

#[test]
fn the_four_figures_over_net_income_say_the_stand_in_in_the_same_words() {
    for name in [
        "return_on_assets",
        "net_margin",
        NAME,
        "return_on_common_equity",
    ] {
        let [.., misleads, _] = six(name);
        assert!(
            misleads.contains(
                "outside owners of companies it controls. Where a company reports only a profit \
                 that counts a discontinued business, the tool takes that one. "
            ),
            "{name}: {misleads}"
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
fn it_names_each_term_it_uses() {
    names_its_terms(
        "return_on_equity",
        [
            &[],
            &[
                ("Equity", Term("equity")),
                ("profit", Term("profit")),
                ("return", Term("return")),
            ],
            &[("profit", Term("profit"))],
            &[("loss", Term("loss"))],
            &[
                ("loss", Term("loss")),
                ("equity", Term("equity")),
                ("return", Term("return")),
                ("profit", Term("profit")),
                ("loss", Term("loss")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("common stock", Term("common")),
                (
                    "return on common equity",
                    ExplainedBy::Metric("return_on_common_equity"),
                ),
                ("profit", Term("profit")),
                (
                    "business the company has discontinued",
                    Term("discontinued_business"),
                ),
                ("profit", Term("profit")),
                ("discontinued business", Term("discontinued_business")),
                ("quarter", Term("quarter")),
                ("profit", Term("profit")),
            ],
            &[
                (PASSAGE, ExplainedBy::Concept(Concept::NetIncome)),
                (PASSAGE, ExplainedBy::Concept(Concept::ShareholdersEquity)),
                (PASSAGE, Term("shareholder")),
                (PASSAGE, Term("equity")),
            ],
        ],
        &[
            Term("equity"),
            Term("profit"),
            Term("return"),
            Term("loss"),
            ExplainedBy::Concept(Concept::PreferredEquity),
            Term("common"),
            ExplainedBy::Metric("return_on_common_equity"),
            Term("discontinued_business"),
            Term("quarter"),
            ExplainedBy::Concept(Concept::NetIncome),
            ExplainedBy::Concept(Concept::ShareholdersEquity),
            Term("shareholder"),
            Term("duration"),
            Term("preferred_claim"),
            Term("instant"),
        ],
    );
}

#[test]
fn the_condition_of_a_zero_average_equity_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_average_shareholders_equity",
        [
            &[],
            &[
                ("return on equity", ExplainedBy::Metric("return_on_equity")),
                ("profit", Term("profit")),
            ],
        ],
        &[ExplainedBy::Metric("return_on_equity"), Term("profit")],
    );
}

#[test]
fn the_condition_of_an_average_equity_below_zero_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "negative_average_shareholders_equity",
        [
            &[],
            &[
                ("loss", Term("loss")),
                ("profit", Term("profit")),
                ("dividend", Term("dividend")),
                ("debt", Term("debt")),
                (
                    "liabilities to assets",
                    ExplainedBy::Metric("liabilities_to_assets"),
                ),
            ],
        ],
        &[
            Term("loss"),
            Term("profit"),
            Term("dividend"),
            Term("debt"),
            ExplainedBy::Metric("liabilities_to_assets"),
        ],
    );
}
