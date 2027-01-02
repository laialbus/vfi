//! Return on capital employed as a caller reaches it: a history in, and at
//! each duration period operating income over the average of total assets
//! less current liabilities at the instants the duration opens and closes at,
//! or the reasons it has none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};

const CIK: &str = "0000320193";

const NAME: &str = "return_on_capital_employed";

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

/// Operating income over `period`.
fn flows(period: Period, operating_income: Resolution) -> Row {
    row(period, &[(Concept::OperatingIncome, operating_income)])
}

/// Total assets and current liabilities at the instant `at`.
fn balances(at: &str, total_assets: Resolution, current_liabilities: Resolution) -> Row {
    row(
        instant(at),
        &[
            (Concept::TotalAssets, total_assets),
            (Concept::CurrentLiabilities, current_liabilities),
        ],
    )
}

/// Operating income over the year, and total assets then current liabilities
/// at the instants it opens and closes at.
fn year_of(operating_income: &str, opening: [&str; 2], closing: [&str; 2]) -> Vec<Row> {
    vec![
        flows(year(), value(operating_income)),
        balances(OPENING, value(opening[0]), value(opening[1])),
        balances(CLOSING, value(closing[0]), value(closing[1])),
    ]
}

/// The year at a filer of `kind`, where each of the metric's inputs the kind
/// is excluded from is `NotApplicable` at every row, and every other concept
/// a value.
fn year_of_kind(kind: Kind) -> Vec<Row> {
    let given: Vec<(Concept, Resolution)> = [
        Concept::OperatingIncome,
        Concept::TotalAssets,
        Concept::CurrentLiabilities,
    ]
    .into_iter()
    .filter_map(|concept| {
        let excluded = concept.definition().applies_to.excluding(kind)?;
        Some((concept, Resolution::NotApplicable { excluded }))
    })
    .collect();
    [year(), instant(OPENING), instant(CLOSING)]
        .into_iter()
        .map(|period| row(period, &given))
        .collect()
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

/// The `input_not_applicable` `concept` gives at `period`, one of `rows`'.
fn input_not_applicable(rows: &[Row], period: &Period, concept: Concept) -> Reason {
    let row = rows
        .iter()
        .find(|row| row.period() == period)
        .expect("the history holds the period");
    let reason = Reason::input_not_applicable(row, concept)
        .expect("the concept is NotApplicable at the row");
    assert_eq!(
        reason.names(),
        &Names::InputNotApplicable {
            concept,
            period: period.clone(),
        }
    );
    reason
}

/// Capital employed is 800 then 1000, whose average 900 is also the average
/// total assets 1200 less the average current liabilities 300.
#[test]
fn operating_income_over_the_average_capital_employed_is_its_figure() {
    assert_eq!(
        outcome(year_of("135", ["1000", "200"], ["1400", "400"])),
        figure("0.15")
    );
}

#[test]
fn a_negative_average_capital_employed_declines_as_negative_capital_employed() {
    assert_eq!(
        outcome(year_of("135", ["300", "400"], ["300", "500"])),
        absent(declined("negative_capital_employed"), Vec::new())
    );
}

/// Capital employed is 100 then -50, whose average is 25: the condition asks
/// the average.
#[test]
fn a_capital_employed_below_zero_at_one_instant_over_an_average_above_zero_is_its_figure() {
    assert_eq!(
        outcome(year_of("5", ["600", "500"], ["400", "450"])),
        figure("0.2")
    );
}

#[test]
fn total_assets_equal_to_current_liabilities_declines_as_zero_capital_employed() {
    assert_eq!(
        outcome(year_of("135", ["400", "400"], ["900", "900"])),
        absent(declined("zero_capital_employed"), Vec::new())
    );
}

/// Capital employed is 100 then -100: the condition is on the average.
#[test]
fn a_zero_average_of_capital_employed_declines_as_zero_capital_employed() {
    assert_eq!(
        outcome(year_of("135", ["600", "500"], ["400", "500"])),
        absent(declined("zero_capital_employed"), Vec::new())
    );
}

/// Each balance input is read at the missing row, so each gives its own
/// reason, and the two are not merged.
#[test]
fn a_history_lacking_the_closing_instant_gives_no_period_sought_by_the_closing() {
    let rows = vec![
        flows(year(), value("135")),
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
        flows(year(), value("135")),
        balances(CLOSING, value("1400"), value("400")),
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
fn an_unknown_total_assets_at_the_closing_instant_names_that_instant() {
    let closing = balances(CLOSING, unknown(), value("400"));
    let reason = input_unknown(&closing, Concept::TotalAssets);
    let rows = vec![
        flows(year(), value("135")),
        balances(OPENING, value("1000"), value("200")),
        closing,
    ];
    assert_eq!(outcome(rows), absent(reason, Vec::new()));
}

/// Neither operating income nor current liabilities contributes nothing: a
/// bank's capital employed is never its total assets.
#[test]
fn a_banks_row_gives_operating_income_then_current_liabilities_at_each_instant() {
    let rows = year_of_kind(Kind::Bank);
    let reasons = absent(
        input_not_applicable(&rows, &year(), Concept::OperatingIncome),
        vec![
            input_not_applicable(&rows, &instant(OPENING), Concept::CurrentLiabilities),
            input_not_applicable(&rows, &instant(CLOSING), Concept::CurrentLiabilities),
        ],
    );
    assert_eq!(outcome(rows), reasons);
}

#[test]
fn a_reits_row_gives_current_liabilities_at_each_instant_alone() {
    let rows = year_of_kind(Kind::Reit);
    let reasons = absent(
        input_not_applicable(&rows, &instant(OPENING), Concept::CurrentLiabilities),
        vec![input_not_applicable(
            &rows,
            &instant(CLOSING),
            Concept::CurrentLiabilities,
        )],
    );
    assert_eq!(outcome(rows), reasons);
}

#[test]
fn a_start_outside_the_grammar_declines_each_opening_read() {
    let odd = duration("2024-1-01", CLOSING);
    let hand_over = handed(vec![
        flows(odd.clone(), value("135")),
        balances(OPENING, value("1000"), value("200")),
        balances(CLOSING, value("1400"), value("400")),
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
fn an_instant_period_carries_no_return_on_capital_employed() {
    let hand_over = handed(year_of("135", ["1000", "200"], ["1400", "400"]));
    for at in [OPENING, CLOSING] {
        assert_eq!(outcome_at(&hand_over, &instant(at), NAME), None, "{at}");
    }
}

#[test]
fn adding_the_metric_adds_no_setting_and_keeps_the_version() {
    let premises = handed(year_of("135", ["1000", "200"], ["1400", "400"]))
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

/// Capital employed of 100 then -50 averages 25, and of -50 then 100 the
/// same.
#[test]
fn an_operating_loss_over_a_capital_employed_below_zero_at_one_end_alone_reads_as_a_loss() {
    for (opening, closing) in [
        (["600", "500"], ["400", "450"]),
        (["400", "450"], ["600", "500"]),
    ] {
        assert_eq!(outcome(year_of("-5", opening, closing)), figure("-0.2"));
    }
}

#[test]
fn an_operating_loss_gives_a_figure_below_zero_and_a_profit_one_above_it() {
    let over = |income: &str| outcome(year_of(income, ["1000", "200"], ["1400", "400"]));
    assert_eq!(over("-135"), figure("-0.15"));
    assert_eq!(over("135"), figure("0.15"));
}

/// Capital employed of 1 then 1 under a profit and a loss of 50.
#[test]
fn an_average_just_above_zero_gives_a_very_large_figure_of_the_profits_sign() {
    for (income, expected) in [("50", "50"), ("-50", "-50")] {
        assert_eq!(
            outcome(year_of(income, ["101", "100"], ["101", "100"])),
            figure(expected)
        );
    }
}

/// Interest and tax turn an operating income of 10 into a net loss of 5.
#[test]
fn a_company_with_a_figure_above_zero_can_still_make_a_loss() {
    let balances = |at| balances(at, value("200"), value("100"));
    let hand_over = handed(vec![
        row(
            year(),
            &[
                (Concept::OperatingIncome, value("10")),
                (Concept::NetIncome, value("-5")),
            ],
        ),
        balances(OPENING),
        balances(CLOSING),
    ]);
    assert_eq!(outcome_at(&hand_over, &year(), NAME), Some(figure("0.1")));
    assert_eq!(
        outcome_at(&hand_over, &year(), "return_on_assets"),
        Some(figure("-0.025"))
    );
}

/// The same business with 100 more of cash, all of it the owners'.
#[test]
fn cash_held_beside_the_same_profit_lowers_the_figure() {
    assert_eq!(
        outcome(year_of("10", ["200", "100"], ["200", "100"])),
        figure("0.1")
    );
    assert_eq!(
        outcome(year_of("10", ["300", "100"], ["300", "100"])),
        figure("0.05")
    );
}

#[test]
fn an_insurers_and_an_investment_companys_rows_have_no_figure() {
    for kind in [Kind::Insurer, Kind::InvestmentCompany] {
        let rows = year_of_kind(kind);
        let reasons = absent(
            input_not_applicable(&rows, &year(), Concept::OperatingIncome),
            vec![
                input_not_applicable(&rows, &instant(OPENING), Concept::CurrentLiabilities),
                input_not_applicable(&rows, &instant(CLOSING), Concept::CurrentLiabilities),
            ],
        );
        assert_eq!(outcome(rows), reasons, "{kind:?}");
    }
}

#[test]
fn a_capital_employed_between_the_two_instants_is_not_read() {
    let mut rows = year_of("10", ["200", "100"], ["200", "100"]);
    rows.push(balances("2024-06-30", value("900"), value("100")));
    assert_eq!(outcome(rows), figure("0.1"));
}

#[test]
fn a_quarter_and_its_year_are_each_a_figure_of_their_own_profit() {
    let quarter = duration("2024-10-01", CLOSING);
    let mut rows = year_of("40", ["200", "100"], ["200", "100"]);
    rows.push(balances("2024-09-30", value("200"), value("100")));
    rows.push(flows(quarter.clone(), value("10")));
    let hand_over = handed(rows);
    assert_eq!(outcome_at(&hand_over, &year(), NAME), Some(figure("0.4")));
    assert_eq!(outcome_at(&hand_over, &quarter, NAME), Some(figure("0.1")));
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
fn every_part_is_written_and_the_source_says_the_form_is_the_tools_own() {
    let [said, .., source] = six(NAME);
    assert_eq!(said, "Return on capital employed");
    for held in [
        "No source opened for this figure defines it",
        "the form is the tool's own",
        "has not been read for this tool",
    ] {
        assert!(source.contains(held), "{held}: {source}");
    }
}

#[test]
fn a_figure_not_read_beyond_its_sign_says_the_tool_does_not_know() {
    let [_, _, high, low, ..] = six(NAME);
    assert!(
        high.starts_with("A figure above zero means the business made a profit"),
        "{high}"
    );
    assert!(
        low.starts_with("A figure below zero means the business made a loss"),
        "{low}"
    );
    for part in [high, low] {
        assert!(part.contains("the tool does not know"), "{part}");
    }
}

#[test]
fn each_condition_says_its_own_side_of_zero_and_what_the_capital_is() {
    for (name, side, why) in [
        (
            "zero_capital_employed",
            "was zero on average",
            "divided by zero",
        ),
        (
            "negative_capital_employed",
            "was below zero on average",
            "a loss comes out as a gain",
        ),
    ] {
        let [said, account] = condition(name);
        assert!(said.contains(side), "{said}");
        assert!(account.contains(why), "{account}");
        assert!(
            account.contains("is called its capital employed"),
            "{account}"
        );
    }
}

/// The amounts the example invents, handed to analyze as a filer's.
#[test]
fn the_example_shows_the_figure_analyze_gives() {
    let [_, measures, ..] = six(NAME);
    let worked = as_shown(
        outcome(year_of("135", ["1000", "200"], ["1400", "400"])),
        NAME,
    );
    assert!(
        measures.ends_with(&format!(
            "An invented company owns $1,000 at the start of the year and $1,400 at the end. Its \
             bills due within a year are $200 and then $400. The business makes a profit of $135 \
             before interest and tax. Its return on capital employed is {worked}."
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
        NAME,
        [
            &[
                ("Return", Term("return")),
                ("capital employed", Term("capital_employed")),
            ],
            &[
                ("profit", Term("profit")),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("tax", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                ("capital employed", Term("capital_employed")),
                ("capital", Term("capital")),
                ("debts", Term("debt")),
                ("return", Term("return")),
            ],
            &[
                ("profit", Term("profit")),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("tax", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
            ],
            &[
                ("loss", Term("loss")),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("tax", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
            ],
            &[
                ("profit", Term("profit")),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("tax", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                ("loss", Term("loss")),
                ("capital", Term("capital")),
                (
                    "return on invested capital",
                    ExplainedBy::Metric("return_on_invested_capital"),
                ),
                ("capital", Term("capital")),
                ("loss", Term("loss")),
                ("capital", Term("capital")),
                ("profit", Term("profit")),
                ("loss", Term("loss")),
                ("Banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("REITs", Term("reit")),
                ("investment funds", Term("investment_company")),
                ("balance sheets", Term("balance_sheet")),
                ("quarter", Term("quarter")),
                ("profit", Term("profit")),
                ("capital", Term("capital")),
            ],
            &[],
        ],
        &[
            Term("return"),
            Term("capital_employed"),
            Term("profit"),
            ExplainedBy::Concept(Concept::InterestExpense),
            ExplainedBy::Concept(Concept::IncomeTaxExpense),
            Term("capital"),
            Term("debt"),
            Term("loss"),
            ExplainedBy::Metric("return_on_invested_capital"),
            Term("bank"),
            Term("insurer"),
            Term("reit"),
            Term("investment_company"),
            Term("balance_sheet"),
            Term("quarter"),
            ExplainedBy::Concept(Concept::OperatingIncome),
            Term("duration"),
            ExplainedBy::Concept(Concept::TotalAssets),
            ExplainedBy::Concept(Concept::CurrentLiabilities),
            Term("instant"),
        ],
    );
}

#[test]
fn the_condition_of_a_zero_capital_employed_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_capital_employed",
        [
            &[],
            &[
                ("capital employed", Term("capital_employed")),
                ("return", Term("return")),
                ("profit", Term("profit")),
                ("capital", Term("capital")),
            ],
        ],
        &[
            Term("capital_employed"),
            Term("return"),
            Term("profit"),
            Term("capital"),
        ],
    );
}

#[test]
fn the_condition_of_a_capital_employed_below_zero_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "negative_capital_employed",
        [
            &[],
            &[
                ("capital employed", Term("capital_employed")),
                ("loss", Term("loss")),
            ],
        ],
        &[Term("capital_employed"), Term("loss")],
    );
}
