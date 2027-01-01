//! Return on common equity as a caller reaches it: a history in, and at each
//! duration period net income less preferred dividends over the average of
//! shareholders' equity less preferred equity at the instants the duration
//! opens and closes at, or the reasons it has none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Period, Resolution, Row,
};

const CIK: &str = "0000320193";

const NAME: &str = "return_on_common_equity";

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

/// Net income and preferred dividends over `period`.
fn flows(period: Period, net_income: Resolution, preferred_dividends: Resolution) -> Row {
    row(
        period,
        &[
            (Concept::NetIncome, net_income),
            (Concept::PreferredDividends, preferred_dividends),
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

/// Net income and preferred dividends over the year, and shareholders' equity
/// then preferred equity at the instants it opens and closes at.
fn year_of(
    net_income: &str,
    preferred_dividends: &str,
    opening: [&str; 2],
    closing: [&str; 2],
) -> Vec<Row> {
    vec![
        flows(year(), value(net_income), value(preferred_dividends)),
        balances(OPENING, value(opening[0]), value(opening[1])),
        balances(CLOSING, value(closing[0]), value(closing[1])),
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

/// The metric's outcome over the year, from a history of `rows`.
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

fn no_period(sought_by: &str) -> Reason {
    Reason::no_period(year(), sought_by.into())
}

fn declined(condition: &str) -> Reason {
    Reason::declined(condition.into())
}

/// The `input_unknown` `concept` gives at `row`, named as the read it was
/// found at.
fn input_unknown(row: &Row, concept: Concept) -> Reason {
    let reason = Reason::input_unknown(row, concept).expect("the concept is Unknown at the row");
    assert_eq!(
        reason.names(),
        &Names::InputUnknown {
            concept,
            period: row.period().clone(),
        }
    );
    reason
}

#[test]
fn income_available_to_common_over_the_average_common_equity_is_its_figure() {
    let rows = year_of("120", "20", ["1000", "200"], ["1000", "200"]);
    assert_eq!(outcome(rows.clone()), figure("0.125"));
    assert_eq!(outcome_of(rows, "return_on_equity"), figure("0.12"));
}

#[test]
fn a_negative_preferred_deduction_raises_the_income_above_net_income() {
    assert_eq!(
        outcome(year_of("120", "-20", ["1000", "200"], ["1000", "200"])),
        figure("0.175")
    );
}

#[test]
fn preferred_concepts_read_as_zero_give_the_total_forms_characters() {
    let rows = year_of("10", "0", ["90", "0"], ["110", "0"]);
    let total = outcome_of(rows.clone(), "return_on_equity");
    assert_eq!(total, figure("0.1"));
    assert_eq!(outcome(rows), total);
}

#[test]
fn shareholders_equity_equal_to_preferred_equity_declines_as_zero_common_equity() {
    assert_eq!(
        outcome(year_of("120", "20", ["200", "200"], ["300", "300"])),
        absent(declined("zero_common_equity"), Vec::new())
    );
}

#[test]
fn a_zero_average_of_common_equity_declines_as_zero_common_equity() {
    assert_eq!(
        outcome(year_of("120", "20", ["300", "200"], ["100", "200"])),
        absent(declined("zero_common_equity"), Vec::new())
    );
}

#[test]
fn a_negative_average_common_equity_declines_as_negative_common_equity() {
    assert_eq!(
        outcome(year_of("100", "0", ["100", "200"], ["100", "400"])),
        absent(declined("negative_common_equity"), Vec::new())
    );
}

/// Common equity is -50 at both instants while shareholders' equity is 100:
/// the common form is absent and the total form stands.
#[test]
fn a_common_equity_below_zero_under_a_total_equity_above_it_leaves_the_total_form_standing() {
    let rows = year_of("10", "0", ["100", "150"], ["100", "150"]);
    assert_eq!(
        outcome(rows.clone()),
        absent(declined("negative_common_equity"), Vec::new())
    );
    assert_eq!(outcome_of(rows, "return_on_equity"), figure("0.1"));
}

/// Common equity of 200 then -100 averages 50.
#[test]
fn a_common_equity_below_zero_at_one_instant_over_an_average_above_zero_is_its_figure() {
    assert_eq!(
        outcome(year_of("10", "0", ["300", "100"], ["100", "200"])),
        figure("0.2")
    );
}

#[test]
fn an_unknown_preferred_equity_names_each_instant_and_leaves_the_total_form_standing() {
    let opening = balances(OPENING, value("1000"), unknown());
    let closing = balances(CLOSING, value("1000"), unknown());
    let reasons = absent(
        input_unknown(&opening, Concept::PreferredEquity),
        vec![input_unknown(&closing, Concept::PreferredEquity)],
    );
    let rows = vec![flows(year(), value("120"), value("20")), opening, closing];
    assert_eq!(outcome(rows.clone()), reasons);
    assert_eq!(outcome_of(rows, "return_on_equity"), figure("0.12"));
}

#[test]
fn an_unknown_preferred_dividend_names_the_duration() {
    let at = flows(year(), value("120"), unknown());
    let reason = input_unknown(&at, Concept::PreferredDividends);
    let rows = vec![
        at,
        balances(OPENING, value("1000"), value("200")),
        balances(CLOSING, value("1000"), value("200")),
    ];
    assert_eq!(outcome(rows), absent(reason, Vec::new()));
}

#[test]
fn both_preferred_concepts_unknown_give_the_dividend_first() {
    let at = flows(year(), value("120"), unknown());
    let closing = balances(CLOSING, value("1000"), unknown());
    let reasons = absent(
        input_unknown(&at, Concept::PreferredDividends),
        vec![input_unknown(&closing, Concept::PreferredEquity)],
    );
    let rows = vec![at, balances(OPENING, value("1000"), value("200")), closing];
    assert_eq!(outcome(rows), reasons);
}

#[test]
fn an_unknown_shareholders_equity_at_the_closing_instant_names_that_instant() {
    let closing = balances(CLOSING, unknown(), value("200"));
    let reason = input_unknown(&closing, Concept::ShareholdersEquity);
    let rows = vec![
        flows(year(), value("120"), value("20")),
        balances(OPENING, value("1000"), value("200")),
        closing,
    ];
    assert_eq!(outcome(rows), absent(reason, Vec::new()));
}

/// Each balance input is read at the missing row, so each gives its own
/// reason, and the two are not merged.
#[test]
fn a_history_lacking_the_closing_instant_gives_no_period_sought_by_the_closing() {
    let rows = vec![
        flows(year(), value("120"), value("20")),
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
fn a_history_lacking_the_opening_instant_gives_no_period_sought_by_the_opening() {
    let rows = vec![
        flows(year(), value("120"), value("20")),
        balances(CLOSING, value("1000"), value("200")),
    ];
    assert_eq!(
        outcome(rows),
        absent(
            no_period("opening_instant"),
            vec![no_period("opening_instant")]
        )
    );
}

#[test]
fn a_start_outside_the_grammar_declines_each_opening_read() {
    let odd = duration("2024-1-01", CLOSING);
    let hand_over = handed(vec![
        flows(odd.clone(), value("120"), value("20")),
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
fn an_instant_period_carries_no_return_on_common_equity() {
    let hand_over = handed(year_of("120", "20", ["1000", "200"], ["1000", "200"]));
    for at in [OPENING, CLOSING] {
        assert_eq!(outcome_at(&hand_over, &instant(at), NAME), None, "{at}");
    }
}

#[test]
fn adding_the_metric_adds_no_setting_and_keeps_the_version() {
    let premises = handed(year_of("120", "20", ["1000", "200"], ["1000", "200"]))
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

#[test]
fn a_loss_or_preferred_dividends_above_the_profit_give_a_figure_below_zero() {
    let balances = ["1000", "200"];
    assert_eq!(
        outcome(year_of("-60", "20", balances, balances)),
        figure("-0.1")
    );
    let over_the_profit = year_of("10", "50", balances, balances);
    assert_eq!(outcome(over_the_profit.clone()), figure("-0.05"));
    assert_eq!(
        outcome_of(over_the_profit, "return_on_equity"),
        figure("0.01")
    );
}

/// Common equity of 1 at both instants, under a profit and a loss of 50.
#[test]
fn an_average_just_above_zero_gives_a_very_large_figure_of_the_profits_sign() {
    let balances = ["201", "200"];
    assert_eq!(
        outcome(year_of("50", "0", balances, balances)),
        figure("50")
    );
    assert_eq!(
        outcome(year_of("-50", "0", balances, balances)),
        figure("-50")
    );
}

#[test]
fn a_preferred_deduction_read_too_low_gives_a_figure_too_high() {
    let balances = ["1000", "200"];
    let whole = outcome(year_of("120", "40", balances, balances));
    let dividends_alone = outcome(year_of("120", "20", balances, balances));
    assert_eq!(whole, figure("0.1"));
    assert_eq!(dividends_alone, figure("0.125"));
}

#[test]
fn a_common_equity_between_the_two_instants_is_not_read() {
    let mut rows = year_of("120", "20", ["1000", "200"], ["1000", "200"]);
    rows.push(balances("2024-06-30", value("9000"), value("200")));
    assert_eq!(outcome(rows), figure("0.125"));
}

#[test]
fn a_quarter_and_its_year_are_each_a_figure_of_their_own_profit() {
    let quarter = duration("2024-10-01", CLOSING);
    let mut rows = year_of("120", "20", ["1000", "200"], ["1000", "200"]);
    rows.push(balances("2024-09-30", value("1000"), value("200")));
    rows.push(flows(quarter.clone(), value("25"), value("5")));
    let hand_over = handed(rows);
    assert_eq!(outcome_at(&hand_over, &year(), NAME), Some(figure("0.125")));
    assert_eq!(
        outcome_at(&hand_over, &quarter, NAME),
        Some(figure("0.025"))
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
    assert_eq!(said, "Return on common equity");
    assert!(
        source.contains(
            "\"Return on common equity = (Net income – Preferred dividends) ÷ Average common \
             shareholders’ equity\" (CFA Institute, CFA Program Level II Financial Ratio List, \
             item 24, "
        ),
        "{source}"
    );
    assert!(source.contains("not read from the workspace"), "{source}");
}

#[test]
fn the_names_for_a_reader_tell_the_two_returns_on_equity_apart() {
    let [common, ..] = six(NAME);
    let [total, ..] = six("return_on_equity");
    assert_ne!(common, total);
    assert!(common.contains("common"), "{common}");
    assert!(!total.contains("common"), "{total}");
}

#[test]
fn a_figure_not_read_beyond_its_sign_says_the_tool_does_not_know() {
    let [_, _, high, low, ..] = six(NAME);
    assert!(high.starts_with("A figure above zero means"), "{high}");
    assert!(low.starts_with("A figure below zero means"), "{low}");
    for part in [high, low] {
        assert!(part.contains("the tool does not know"), "{part}");
    }
}

/// One of the three reads the stake at a single day and the others its
/// average over a period, so the sentence says neither.
#[test]
fn the_zero_condition_is_said_so_as_to_hold_for_every_metric_that_asks_it() {
    let asking: Vec<&str> = catalogue()
        .metrics
        .iter()
        .filter(|metric| {
            metric
                .conditions
                .iter()
                .any(|condition| condition.name == "zero_common_equity")
        })
        .map(|metric| metric.name)
        .collect();
    assert_eq!(
        asking,
        [
            NAME,
            "sustainable_growth_on_common_equity",
            "price_to_common_book"
        ]
    );
    for said in condition("zero_common_equity") {
        assert!(said.contains("zero"), "{said}");
        for held_by_some in ["average", "period", "return", "profit", "price"] {
            assert!(!said.contains(held_by_some), "{held_by_some}: {said}");
        }
    }
}

/// The amounts the example invents, handed to analyze as a filer's.
#[test]
fn the_example_shows_the_figure_analyze_gives() {
    let [_, measures, ..] = six(NAME);
    let rows = year_of("120", "20", ["1000", "200"], ["1000", "200"]);
    let worked = as_shown(outcome(rows), NAME);
    assert!(
        measures.ends_with(&format!(
            "An invented company's equity is $1,000 at the start and at the end of the year, $200 \
             of it preferred stock. It makes a profit of $120, and its preferred dividends are \
             $20. Its return on common equity is {worked}."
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
        "return_on_common_equity",
        [
            &[],
            &[
                ("profit", Term("profit")),
                ("common", Term("common")),
                ("shareholders", Term("shareholder")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                (
                    "preferred dividends",
                    ExplainedBy::Concept(Concept::PreferredDividends),
                ),
                ("equity", Term("equity")),
            ],
            &[
                ("profit", Term("profit")),
                ("common", Term("common")),
                ("shareholders", Term("shareholder")),
            ],
            &[
                ("loss", Term("loss")),
                (
                    "preferred dividends",
                    ExplainedBy::Concept(Concept::PreferredDividends),
                ),
                ("profit", Term("profit")),
            ],
            &[
                ("common", Term("common")),
                ("shareholders", Term("shareholder")),
                ("loss", Term("loss")),
                ("profit", Term("profit")),
                ("loss", Term("loss")),
                ("filings", Term("filing")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("dividends", Term("dividend")),
                ("return on equity", ExplainedBy::Metric("return_on_equity")),
                (
                    "preferred dividends",
                    ExplainedBy::Concept(Concept::PreferredDividends),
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
                (PASSAGE, ExplainedBy::Concept(Concept::PreferredDividends)),
                (PASSAGE, Term("common")),
                (PASSAGE, Term("shareholder")),
                (PASSAGE, Term("equity")),
            ],
        ],
        &[
            Term("profit"),
            Term("common"),
            Term("shareholder"),
            ExplainedBy::Concept(Concept::PreferredEquity),
            ExplainedBy::Concept(Concept::PreferredDividends),
            Term("equity"),
            Term("loss"),
            Term("filing"),
            Term("dividend"),
            ExplainedBy::Metric("return_on_equity"),
            Term("discontinued_business"),
            Term("quarter"),
            ExplainedBy::Concept(Concept::NetIncome),
            Term("income_available_to_common"),
            Term("duration"),
            ExplainedBy::Concept(Concept::ShareholdersEquity),
            Term("instant"),
        ],
    );
}

#[test]
fn the_condition_of_a_zero_common_equity_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_common_equity",
        [
            &[
                ("common", Term("common")),
                ("shareholders", Term("shareholder")),
            ],
            &[
                ("common", Term("common")),
                ("shareholders", Term("shareholder")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
            ],
        ],
        &[
            Term("common"),
            Term("shareholder"),
            ExplainedBy::Concept(Concept::PreferredEquity),
        ],
    );
}
