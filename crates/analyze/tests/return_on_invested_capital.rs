//! Return on invested capital as a caller reaches it: a history in, and at
//! each duration period operating income times one less the effective tax
//! rate over the average of shareholders' equity plus net debt at the instants
//! the duration opens and closes at, or the reasons it has none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};

const CIK: &str = "0000320193";

const NAME: &str = "return_on_invested_capital";

const OPENING: &str = "2023-12-31";

const CLOSING: &str = "2024-12-31";

/// The three flows, in input order.
const FLOWS: [Concept; 3] = [
    Concept::OperatingIncome,
    Concept::IncomeTaxExpense,
    Concept::PretaxIncome,
];

/// The five balances, in input order.
const BALANCES: [Concept; 5] = [
    Concept::ShareholdersEquity,
    Concept::ShortTermDebt,
    Concept::LongTermDebt,
    Concept::CashAndEquivalents,
    Concept::ShortTermInvestments,
];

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

/// `concept` as a filer of `kind` states it where the kind is excluded from
/// it.
fn not_applicable(concept: Concept, kind: Kind) -> Resolution {
    Resolution::NotApplicable {
        excluded: concept
            .definition()
            .applies_to
            .excluding(kind)
            .expect("the kind is excluded from the concept"),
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

/// The year's row with operating income, income tax expense and pretax income
/// as stated.
fn flows(period: Period, stated: [Resolution; 3]) -> Row {
    row(period, &FLOWS.into_iter().zip(stated).collect::<Vec<_>>())
}

/// The instant `at` with the five balances as stated, in input order.
fn balances(at: &str, stated: [Resolution; 5]) -> Row {
    row(
        instant(at),
        &BALANCES.into_iter().zip(stated).collect::<Vec<_>>(),
    )
}

fn values<const N: usize>(amounts: [&str; N]) -> [Resolution; N] {
    amounts.map(value)
}

/// Operating income 120, income tax expense 25 and pretax income 100, so a
/// rate of 0.25 and NOPAT of 90.
fn worked_flows() -> [Resolution; 3] {
    values(["120", "25", "100"])
}

/// Invested capital 700 + 50 + 150 - 40 - 100 = 760.
fn worked_opening() -> [Resolution; 5] {
    values(["700", "50", "150", "40", "100"])
}

/// Invested capital 900 + 50 + 250 - 60 - 100 = 1040.
fn worked_closing() -> [Resolution; 5] {
    values(["900", "50", "250", "60", "100"])
}

fn year_of(
    flowing: [Resolution; 3],
    opening: [Resolution; 5],
    closing: [Resolution; 5],
) -> Vec<Row> {
    vec![
        flows(year(), flowing),
        balances(OPENING, opening),
        balances(CLOSING, closing),
    ]
}

/// The worked row with the flows as stated.
fn worked_with_flows(flowing: [&str; 3]) -> Vec<Row> {
    year_of(values(flowing), worked_opening(), worked_closing())
}

/// The worked row at a filer of `kind`: each concept either metric over
/// capital reads that the kind is excluded from is `NotApplicable` at every
/// row, and every other as the worked row states it.
fn worked_of_kind(kind: Kind) -> Vec<Row> {
    let excluded = |concept: Concept| concept.definition().applies_to.excluding(kind).is_some();
    let of_kind = |concepts: &[Concept], stated: &[Resolution]| -> Vec<(Concept, Resolution)> {
        concepts
            .iter()
            .zip(stated)
            .map(|(concept, resolution)| match excluded(*concept) {
                true => (*concept, not_applicable(*concept, kind)),
                false => (*concept, resolution.clone()),
            })
            .chain(excluded(Concept::CurrentLiabilities).then(|| {
                (
                    Concept::CurrentLiabilities,
                    not_applicable(Concept::CurrentLiabilities, kind),
                )
            }))
            .collect()
    };
    vec![
        row(year(), &of_kind(&FLOWS, &worked_flows())),
        row(instant(OPENING), &of_kind(&BALANCES, &worked_opening())),
        row(instant(CLOSING), &of_kind(&BALANCES, &worked_closing())),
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

fn declined(condition: &str) -> Outcome {
    absent(Reason::declined(condition.into()), Vec::new())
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

/// NOPAT 90 over invested capital 760 then 1040, whose average is 900.
#[test]
fn nopat_over_the_average_invested_capital_is_its_figure() {
    assert_eq!(
        outcome(year_of(worked_flows(), worked_opening(), worked_closing())),
        figure("0.1")
    );
}

#[test]
fn a_zero_pretax_income_declines_as_non_positive_pretax_income() {
    assert_eq!(
        outcome(worked_with_flows(["120", "25", "0"])),
        declined("non_positive_pretax_income")
    );
}

/// The quotient would be 0.25, the share of a loss recovered, which is no
/// charge on a profit.
#[test]
fn a_pretax_loss_declines_as_non_positive_pretax_income_though_the_quotient_is_in_bounds() {
    assert_eq!(
        outcome(worked_with_flows(["120", "-25", "-100"])),
        declined("non_positive_pretax_income")
    );
}

#[test]
fn a_tax_benefit_over_a_pretax_profit_declines_as_a_rate_below_zero() {
    assert_eq!(
        outcome(worked_with_flows(["120", "-10", "100"])),
        declined("tax_rate_outside_zero_to_one")
    );
}

#[test]
fn a_tax_above_pretax_income_declines_as_a_rate_above_one() {
    assert_eq!(
        outcome(worked_with_flows(["120", "110", "100"])),
        declined("tax_rate_outside_zero_to_one")
    );
}

#[test]
fn a_rate_of_one_is_inside_the_bounds_and_gives_zero() {
    assert_eq!(
        outcome(worked_with_flows(["120", "100", "100"])),
        figure("0")
    );
}

/// Invested capital is 100 + 0 + 50 - 100 - 50 = 0 at both instants.
fn zero_invested_capital() -> [Resolution; 5] {
    values(["100", "0", "50", "100", "50"])
}

#[test]
fn a_zero_average_invested_capital_declines_as_zero_invested_capital() {
    assert_eq!(
        outcome(year_of(
            worked_flows(),
            zero_invested_capital(),
            zero_invested_capital()
        )),
        declined("zero_invested_capital")
    );
}

/// The rate's conditions are asked before the divisor's, and the first that
/// holds is the one reason.
#[test]
fn a_zero_pretax_income_over_a_zero_invested_capital_gives_non_positive_pretax_income_alone() {
    assert_eq!(
        outcome(year_of(
            values(["120", "25", "0"]),
            zero_invested_capital(),
            zero_invested_capital()
        )),
        declined("non_positive_pretax_income")
    );
}

/// Invested capital is 100 + 0 + 50 - 300 - 50 = -200 at both instants.
fn negative_invested_capital() -> [Resolution; 5] {
    values(["100", "0", "50", "300", "50"])
}

#[test]
fn a_negative_average_invested_capital_declines_as_negative_invested_capital() {
    assert_eq!(
        outcome(year_of(
            worked_flows(),
            negative_invested_capital(),
            negative_invested_capital()
        )),
        declined("negative_invested_capital")
    );
}

/// The rate's conditions are asked before the divisor's twin as before its
/// zero condition.
#[test]
fn a_rate_condition_over_a_negative_invested_capital_is_the_one_reason() {
    for (flowing, condition) in [
        (["120", "25", "0"], "non_positive_pretax_income"),
        (["120", "110", "100"], "tax_rate_outside_zero_to_one"),
    ] {
        assert_eq!(
            outcome(year_of(
                values(flowing),
                negative_invested_capital(),
                negative_invested_capital()
            )),
            declined(condition),
            "{condition}"
        );
    }
}

/// Invested capital -200 then 960 + 50 + 250 - 60 - 100 = 1100, whose average
/// is 450: the condition asks the average.
#[test]
fn an_invested_capital_below_zero_at_one_instant_over_an_average_above_zero_is_its_figure() {
    assert_eq!(
        outcome(year_of(
            worked_flows(),
            negative_invested_capital(),
            values(["960", "50", "250", "60", "100"])
        )),
        figure("0.2")
    );
}

/// The worked balances with short-term investments as stated at each
/// instant.
fn worked_with_short_term_investments(
    opening: Resolution,
    closing: Resolution,
) -> [[Resolution; 5]; 2] {
    let [mut at_opening, mut at_closing] = [worked_opening(), worked_closing()];
    at_opening[4] = opening;
    at_closing[4] = closing;
    [at_opening, at_closing]
}

fn reit(concept: Concept) -> Resolution {
    not_applicable(concept, Kind::Reit)
}

/// Invested capital 860 then 1140, whose average is 1000.
#[test]
fn short_term_investments_not_applicable_at_both_instants_contribute_nothing() {
    let [opening, closing] = worked_with_short_term_investments(
        reit(Concept::ShortTermInvestments),
        reit(Concept::ShortTermInvestments),
    );
    assert_eq!(
        outcome(year_of(worked_flows(), opening.clone(), closing.clone())),
        figure("0.09")
    );
    assert_eq!(
        outcome(year_of(values(["120", "0", "100"]), opening, closing)),
        figure("0.12")
    );
}

/// Invested capital 860 then 940, whose average is 900. Counting only the
/// instant that held a value would give 940 alone, and 0.1125.
#[test]
fn an_instant_where_short_term_investments_contribute_nothing_is_still_counted() {
    let [opening, closing] =
        worked_with_short_term_investments(reit(Concept::ShortTermInvestments), value("200"));
    assert_eq!(
        outcome(year_of(worked_flows(), opening, closing)),
        figure("0.1")
    );
}

#[test]
fn an_unknown_short_term_investments_names_it_at_its_instant() {
    let [opening, closing] = worked_with_short_term_investments(value("100"), unknown());
    let closing = balances(CLOSING, closing);
    let reason = input_unknown(&closing, Concept::ShortTermInvestments);
    let rows = vec![
        flows(year(), worked_flows()),
        balances(OPENING, opening),
        closing,
    ];
    assert_eq!(outcome(rows), absent(reason, Vec::new()));
}

/// Every read is made and none stops another: the tax at the duration, then
/// each balance at the missing opening, in input order.
#[test]
fn an_unknown_tax_and_a_missing_opening_give_six_reasons_in_read_order() {
    let year_row = flows(year(), [value("120"), unknown(), value("100")]);
    let reason = input_unknown(&year_row, Concept::IncomeTaxExpense);
    let rows = vec![year_row, balances(CLOSING, worked_closing())];
    assert_eq!(
        outcome(rows),
        absent(
            reason,
            BALANCES.map(|_| no_period("opening_instant")).to_vec()
        )
    );
}

/// Short-term investments contribute nothing for a bank, and operating
/// income never does; current liabilities are read by capital employed alone.
#[test]
fn a_banks_row_gives_operating_income_alone_where_capital_employed_gives_three() {
    let rows = worked_of_kind(Kind::Bank);
    assert_eq!(
        outcome(rows.clone()),
        absent(
            input_not_applicable(&rows, &year(), Concept::OperatingIncome),
            Vec::new()
        )
    );
    assert_eq!(
        outcome_of(rows.clone(), "return_on_capital_employed"),
        absent(
            input_not_applicable(&rows, &year(), Concept::OperatingIncome),
            vec![
                input_not_applicable(&rows, &instant(OPENING), Concept::CurrentLiabilities),
                input_not_applicable(&rows, &instant(CLOSING), Concept::CurrentLiabilities),
            ]
        )
    );
}

#[test]
fn a_reits_row_gives_a_figure_where_capital_employed_gives_two() {
    let rows = worked_of_kind(Kind::Reit);
    assert_eq!(outcome(rows.clone()), figure("0.09"));
    assert_eq!(
        outcome_of(rows.clone(), "return_on_capital_employed"),
        absent(
            input_not_applicable(&rows, &instant(OPENING), Concept::CurrentLiabilities),
            vec![input_not_applicable(
                &rows,
                &instant(CLOSING),
                Concept::CurrentLiabilities
            )]
        )
    );
}

#[test]
fn a_start_outside_the_grammar_declines_each_opening_read() {
    let odd = duration("2024-1-01", CLOSING);
    let hand_over = handed(vec![
        flows(odd.clone(), worked_flows()),
        balances(OPENING, worked_opening()),
        balances(CLOSING, worked_closing()),
    ]);
    let start_not_a_date = || Reason::declined("start_not_a_date".into());
    assert_eq!(
        outcome_at(&hand_over, &odd, NAME),
        Some(absent(
            start_not_a_date(),
            BALANCES[1..].iter().map(|_| start_not_a_date()).collect()
        ))
    );
}

#[test]
fn an_instant_period_carries_no_return_on_invested_capital() {
    let hand_over = handed(year_of(worked_flows(), worked_opening(), worked_closing()));
    for at in [OPENING, CLOSING] {
        assert_eq!(outcome_at(&hand_over, &instant(at), NAME), None, "{at}");
    }
}

#[test]
fn adding_the_metric_adds_no_setting_and_keeps_the_version() {
    let premises = handed(year_of(worked_flows(), worked_opening(), worked_closing()))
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
fn an_operating_loss_gives_a_figure_below_zero_which_the_rate_makes_smaller() {
    assert_eq!(
        outcome(worked_with_flows(["-180", "0", "100"])),
        figure("-0.2")
    );
    assert_eq!(
        outcome(worked_with_flows(["-180", "25", "100"])),
        figure("-0.15")
    );
}

/// Invested capital -200 then 1100 averages 450, and 1100 then -200 the same.
#[test]
fn an_operating_loss_over_a_capital_below_zero_at_one_end_alone_reads_as_a_loss() {
    let above = || values(["960", "50", "250", "60", "100"]);
    for (opening, closing) in [
        (negative_invested_capital(), above()),
        (above(), negative_invested_capital()),
    ] {
        assert_eq!(
            outcome(year_of(values(["-120", "25", "100"]), opening, closing)),
            figure("-0.2")
        );
    }
}

/// Invested capital 1 + 0 + 0 - 0 - 0 = 1 at both instants.
#[test]
fn an_average_just_above_zero_gives_a_very_large_figure_of_the_profits_sign() {
    let one = || values(["1", "0", "0", "0", "0"]);
    for (income, expected) in [("120", "90"), ("-120", "-90")] {
        assert_eq!(
            outcome(year_of(values([income, "25", "100"]), one(), one())),
            figure(expected)
        );
    }
}

/// Invested capital 1000 at both instants, then 900 with 100 more of cash.
#[test]
fn more_cash_over_the_same_stake_and_debt_gives_a_higher_figure() {
    let holding = |cash: &str| values(["800", "0", "300", cash, "0"]);
    for (cash, expected) in [("100", "0.09"), ("200", "0.1")] {
        assert_eq!(
            outcome(year_of(worked_flows(), holding(cash), holding(cash))),
            figure(expected),
            "{cash}"
        );
    }
}

/// A capital of 900 read without 100 of outside owners' would be 1000 with
/// it.
#[test]
fn a_part_of_the_capital_left_out_gives_a_higher_figure() {
    let of = |stake: &str| values([stake, "0", "0", "0", "0"]);
    assert_eq!(
        outcome(year_of(worked_flows(), of("1000"), of("1000"))),
        figure("0.09")
    );
    assert_eq!(
        outcome(year_of(worked_flows(), of("900"), of("900"))),
        figure("0.1")
    );
}

#[test]
fn an_unknown_debt_leaves_no_figure_and_a_debt_of_zero_gives_one() {
    let owing = |debt: Resolution| [value("900"), value("0"), debt, value("0"), value("0")];
    let closing = balances(CLOSING, owing(unknown()));
    let reason = input_unknown(&closing, Concept::LongTermDebt);
    assert_eq!(
        outcome(vec![
            flows(year(), worked_flows()),
            balances(OPENING, owing(value("0"))),
            closing,
        ]),
        absent(reason, Vec::new())
    );
    assert_eq!(
        outcome(year_of(
            worked_flows(),
            owing(value("0")),
            owing(value("0"))
        )),
        figure("0.1")
    );
}

#[test]
fn an_insurers_and_an_investment_companys_rows_have_no_figure() {
    for kind in [Kind::Insurer, Kind::InvestmentCompany] {
        let rows = worked_of_kind(kind);
        assert_eq!(
            outcome(rows.clone()),
            absent(
                input_not_applicable(&rows, &year(), Concept::OperatingIncome),
                Vec::new()
            ),
            "{kind:?}"
        );
    }
}

/// Invested capital 900 at both ends of the year, and 9000 in the middle.
#[test]
fn an_invested_capital_between_the_two_instants_is_not_read() {
    let of = |stake: &str| values([stake, "0", "0", "0", "0"]);
    let mut rows = year_of(worked_flows(), of("900"), of("900"));
    rows.push(balances("2024-06-30", of("9000")));
    assert_eq!(outcome(rows), figure("0.1"));
}

#[test]
fn a_quarter_and_its_year_are_each_a_figure_of_their_own_profit() {
    let of = |stake: &str| values([stake, "0", "0", "0", "0"]);
    let quarter = duration("2024-10-01", CLOSING);
    let mut rows = year_of(values(["480", "25", "100"]), of("900"), of("900"));
    rows.push(balances("2024-09-30", of("900")));
    rows.push(flows(quarter.clone(), worked_flows()));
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

const PAPER: &str = "Damodaran, A., \"Return on Capital (ROC), Return on Invested Capital (ROIC) \
                     and Return on Equity (ROE): Measurement and Implications\"";

#[test]
fn every_part_is_written_and_the_source_says_where_the_tool_differs_from_the_paper() {
    let [said, .., source] = six(NAME);
    assert_eq!(said, "Return on invested capital");
    for held in [
        &format!("\"EBIT (1-t)/ (BV of Debt + BV of Equity – Cash)\" ({PAPER}")[..],
        "\"the capital invested is from the end of the prior year\"",
        "The tool takes the average of the start and the end of the period",
        "one author's account",
        "the tool's own choice",
    ] {
        assert!(source.contains(held), "{held}: {source}");
    }
}

/// Each passage of the paper a reader is shown, with the page it was read on.
#[test]
fn each_passage_is_cited_to_the_page_it_stands_on() {
    let parts = six(NAME).concat();
    for (words, page) in [
        (
            "a measure of the return earned on the capital invested on all of the projects that \
             the firm has on its books",
            "page 11",
        ),
        (
            "can then be compared to the firm’s cost of capital to conclude whether the firm has \
             collectively invested in good projects",
            "page 11",
        ),
        (
            "can be a poor measure of the quality of a firm’s assets in place",
            "page 11",
        ),
        (
            "a restructuring charge taken 10 years ago can result in a lower book value of equity \
             and a higher return on capital",
            "page 14",
        ),
        (
            "can inflate capital invested in subsequent years and reduce both returns on equity \
             and capital",
            "page 40",
        ),
        (
            "EBIT (1-t)/ (BV of Debt + BV of Equity – Cash)",
            "page 65, Table 3",
        ),
        (
            "the capital invested is from the end of the prior year",
            "page 7",
        ),
        ("some analysts", "pages 10 and 11"),
    ] {
        let cited = format!(
            "\"{words}\" ({PAPER}, Stern School of Business, New York University, July 2007, \
             {page}, read on "
        );
        assert!(parts.contains(&cited), "{cited}");
    }
}

#[test]
fn the_names_for_a_reader_tell_the_four_returns_on_capital_apart() {
    let names = [
        "return_on_equity",
        "return_on_common_equity",
        "return_on_capital_employed",
        NAME,
    ]
    .map(|name| six(name)[0].clone());
    for (at, name) in names.iter().enumerate() {
        assert_eq!(names.iter().position(|other| other == name), Some(at));
    }
}

#[test]
fn a_high_and_a_low_figure_are_the_authors_account_and_the_tool_works_out_no_cost_of_capital() {
    let [_, _, high, low, ..] = six(NAME);
    assert!(high.starts_with("This is one author's account"), "{high}");
    assert!(high.contains("not advice to buy or sell"), "{high}");
    assert!(
        low.starts_with("A figure below zero means the business made a loss"),
        "{low}"
    );
    for part in [high, low] {
        assert!(part.contains("Damodaran"), "{part}");
        assert!(
            part.contains("The tool does not work that out for a company"),
            "{part}"
        );
    }
}

#[test]
fn each_condition_says_which_of_the_tax_and_the_capital_leaves_no_figure() {
    for (name, side, why) in [
        (
            "non_positive_pretax_income",
            "no profit before tax",
            "does not put another rate in its place",
        ),
        (
            "tax_rate_outside_zero_to_one",
            "below zero, or was more than the whole profit",
            "does not put another rate in its place",
        ),
        (
            "zero_invested_capital",
            "came to zero on average",
            "divided by zero",
        ),
        (
            "negative_invested_capital",
            "came to below zero on average",
            "a loss comes out as a gain",
        ),
    ] {
        let [said, account] = condition(name);
        assert!(said.contains(side), "{said}");
        assert!(account.contains(why), "{account}");
    }
}

/// The amounts the example invents, handed to analyze as a filer's.
#[test]
fn the_example_shows_the_figure_analyze_gives() {
    let [_, measures, ..] = six(NAME);
    let all_year = || values(["700", "0", "300", "100", "0"]);
    let worked = as_shown(
        outcome(year_of(worked_flows(), all_year(), all_year())),
        NAME,
    );
    assert!(
        measures.ends_with(&format!(
            "All year, the owners of an invented company have a stake of $700 in it, its debt is \
             $300 and its cash is $100, with no short-term investments. The business makes a \
             profit of $120 before interest and tax. After interest that is $100, and the tax on \
             it is $25. Its return on invested capital is {worked}."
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
            &[],
            &[
                ("profit", Term("profit")),
                ("tax", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("lenders", Term("lender")),
                ("debt", Term("debt")),
                (
                    "short-term investments",
                    ExplainedBy::Concept(Concept::ShortTermInvestments),
                ),
            ],
            &[
                (PASSAGE, Term("return")),
                (PASSAGE, Term("capital")),
                (PASSAGE, Term("invested_capital")),
                (PASSAGE, Term("cost_of_capital")),
                ("lenders", Term("lender")),
            ],
            &[
                ("loss", Term("loss")),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("tax", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                ("cost of capital", Term("cost_of_capital")),
                ("lenders", Term("lender")),
            ],
            &[
                ("accounts", Term("accounts")),
                (PASSAGE, Term("book_value")),
                (PASSAGE, Term("equity")),
                (PASSAGE, Term("return")),
                (PASSAGE, Term("capital")),
                (PASSAGE, Term("invested_capital")),
                (PASSAGE, ExplainedBy::Metric("return_on_equity")),
                ("profit", Term("profit")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("tax rate", Term("effective_tax_rate")),
                ("tax", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                ("loss", Term("loss")),
                (
                    "profit before tax",
                    ExplainedBy::Concept(Concept::PretaxIncome),
                ),
                ("capital", Term("capital")),
                ("loss", Term("loss")),
                ("capital", Term("capital")),
                ("profit", Term("profit")),
                ("loss", Term("loss")),
                ("filings", Term("filing")),
                ("debt", Term("debt")),
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("investment companies", Term("investment_company")),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("REIT", Term("reit")),
                (
                    "short-term investments",
                    ExplainedBy::Concept(Concept::ShortTermInvestments),
                ),
                ("quarter", Term("quarter")),
                ("profit", Term("profit")),
                ("capital", Term("capital")),
            ],
            &[
                ("returns", Term("return")),
                (PASSAGE, Term("earnings_before_interest_and_tax")),
                (PASSAGE, Term("book_value")),
                (PASSAGE, Term("debt")),
                (PASSAGE, Term("equity")),
                ("profit", Term("profit")),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("tax", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                ("capital", Term("capital")),
                (PASSAGE, Term("invested_capital")),
                (
                    "short-term investments",
                    ExplainedBy::Concept(Concept::ShortTermInvestments),
                ),
            ],
        ],
        &[
            Term("profit"),
            ExplainedBy::Concept(Concept::IncomeTaxExpense),
            ExplainedBy::Concept(Concept::InterestExpense),
            Term("lender"),
            Term("debt"),
            ExplainedBy::Concept(Concept::ShortTermInvestments),
            Term("return"),
            Term("capital"),
            Term("invested_capital"),
            Term("cost_of_capital"),
            Term("loss"),
            Term("accounts"),
            Term("book_value"),
            Term("equity"),
            ExplainedBy::Metric("return_on_equity"),
            ExplainedBy::Concept(Concept::PreferredEquity),
            Term("effective_tax_rate"),
            ExplainedBy::Concept(Concept::PretaxIncome),
            Term("filing"),
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
            Term("reit"),
            Term("quarter"),
            Term("earnings_before_interest_and_tax"),
            ExplainedBy::Concept(Concept::OperatingIncome),
            Term("duration"),
            ExplainedBy::Concept(Concept::ShareholdersEquity),
            ExplainedBy::Concept(Concept::ShortTermDebt),
            ExplainedBy::Concept(Concept::LongTermDebt),
            Term("instant"),
            Term("preferred_claim"),
            Term("netted"),
        ],
    );
}

#[test]
fn the_condition_of_a_zero_invested_capital_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "zero_invested_capital",
        [
            &[
                ("debt", Term("debt")),
                (
                    "short-term investments",
                    ExplainedBy::Concept(Concept::ShortTermInvestments),
                ),
            ],
            &[
                ("debt", Term("debt")),
                (
                    "short-term investments",
                    ExplainedBy::Concept(Concept::ShortTermInvestments),
                ),
                ("invested capital", Term("invested_capital")),
                ("return", Term("return")),
                ("profit", Term("profit")),
                ("capital", Term("capital")),
            ],
        ],
        &[
            Term("debt"),
            ExplainedBy::Concept(Concept::ShortTermInvestments),
            Term("invested_capital"),
            Term("return"),
            Term("profit"),
            Term("capital"),
        ],
    );
}

#[test]
fn the_condition_of_an_invested_capital_below_zero_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "negative_invested_capital",
        [
            &[
                ("debt", Term("debt")),
                (
                    "short-term investments",
                    ExplainedBy::Concept(Concept::ShortTermInvestments),
                ),
            ],
            &[
                ("debt", Term("debt")),
                (
                    "short-term investments",
                    ExplainedBy::Concept(Concept::ShortTermInvestments),
                ),
                ("invested capital", Term("invested_capital")),
                ("loss", Term("loss")),
            ],
        ],
        &[
            Term("debt"),
            ExplainedBy::Concept(Concept::ShortTermInvestments),
            Term("invested_capital"),
            Term("loss"),
        ],
    );
}

#[test]
fn the_condition_of_no_profit_before_tax_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "non_positive_pretax_income",
        [
            &[
                (
                    "profit before tax",
                    ExplainedBy::Concept(Concept::PretaxIncome),
                ),
                ("tax rate", Term("effective_tax_rate")),
            ],
            &[
                ("tax rate", Term("effective_tax_rate")),
                ("profit", Term("profit")),
                ("tax", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                (
                    "profit before tax",
                    ExplainedBy::Concept(Concept::PretaxIncome),
                ),
                ("loss", Term("loss")),
            ],
        ],
        &[
            ExplainedBy::Concept(Concept::PretaxIncome),
            Term("effective_tax_rate"),
            Term("profit"),
            ExplainedBy::Concept(Concept::IncomeTaxExpense),
            Term("loss"),
        ],
    );
}

#[test]
fn the_condition_of_a_tax_rate_out_of_bounds_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "tax_rate_outside_zero_to_one",
        [
            &[
                ("tax", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
                (
                    "profit before tax",
                    ExplainedBy::Concept(Concept::PretaxIncome),
                ),
            ],
            &[
                ("profit", Term("profit")),
                ("tax", ExplainedBy::Concept(Concept::IncomeTaxExpense)),
            ],
        ],
        &[
            ExplainedBy::Concept(Concept::IncomeTaxExpense),
            ExplainedBy::Concept(Concept::PretaxIncome),
            Term("profit"),
        ],
    );
}
