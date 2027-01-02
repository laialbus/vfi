//! The discounted cash flow value per share as a caller reaches it: a history
//! in, and at each year free cash flow grown over the forecast and then for
//! ever, discounted, less the average of net debt, per diluted share; or the
//! reasons it has none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};

const CIK: &str = "0000320193";

const NAME: &str = "discounted_cash_flow_value_per_share";

const OPENING: &str = "2023-12-31";

const CLOSING: &str = "2024-12-31";

/// The four balances of net debt, in input order.
const BALANCES: [Concept; 4] = [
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

/// Short-term investments as a filer of `kind` states them, which the kind is
/// excluded from.
fn short_term_investments_not_applicable(kind: Kind) -> Resolution {
    Resolution::NotApplicable {
        excluded: Concept::ShortTermInvestments
            .definition()
            .applies_to
            .excluding(kind)
            .expect("the kind is excluded from short-term investments"),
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

/// What a year's history states: the three flows at the year, and the four
/// balances at its opening and its closing instant, each in input order.
#[derive(Clone)]
struct Stated {
    operating_cash_flow: Resolution,
    capital_expenditure: Resolution,
    opening: [Resolution; 4],
    closing: [Resolution; 4],
    diluted_shares_weighted_average: Resolution,
}

impl Stated {
    /// The year's row and both instants' rows.
    fn rows(&self) -> Vec<Row> {
        let mut rows = self.year_and_closing();
        rows.push(self.balances(OPENING, &self.opening));
        rows
    }

    /// The year's row and the closing instant's, with no opening instant.
    fn year_and_closing(&self) -> Vec<Row> {
        vec![
            row(
                year(),
                &[
                    (Concept::OperatingCashFlow, self.operating_cash_flow.clone()),
                    (
                        Concept::CapitalExpenditure,
                        self.capital_expenditure.clone(),
                    ),
                    (
                        Concept::DilutedSharesWeightedAverage,
                        self.diluted_shares_weighted_average.clone(),
                    ),
                ],
            ),
            self.balances(CLOSING, &self.closing),
        ]
    }

    fn balances(&self, at: &str, stated: &[Resolution; 4]) -> Row {
        row(
            instant(at),
            &BALANCES.into_iter().zip(stated.clone()).collect::<Vec<_>>(),
        )
    }
}

/// Free cash flow 572, net debt 600 at both instants, 120 diluted shares.
fn preset_row() -> Stated {
    Stated {
        operating_cash_flow: value("800"),
        capital_expenditure: value("228"),
        opening: ["100", "900", "300", "100"].map(value),
        closing: ["100", "1100", "500", "100"].map(value),
        diluted_shares_weighted_average: value("120"),
    }
}

/// Free cash flow 100, net debt 200 at both instants, 10 diluted shares.
fn off_preset_row() -> Stated {
    Stated {
        operating_cash_flow: value("150"),
        capital_expenditure: value("50"),
        opening: ["50", "300", "100", "50"].map(value),
        closing: ["50", "300", "100", "50"].map(value),
        diluted_shares_weighted_average: value("10"),
    }
}

/// A discount rate of 0.1, a growth rate of 0.1, two years and a terminal
/// growth rate of 0.
fn off_preset() -> Settings {
    Settings::preset()
        .with_discounted_cash_flow_discount_rate("0.1")
        .and_then(|settings| settings.with_discounted_cash_flow_growth_rate("0.1"))
        .and_then(|settings| settings.with_discounted_cash_flow_years(2))
        .and_then(|settings| settings.with_discounted_cash_flow_terminal_growth_rate("0"))
        .expect("each is inside its domain")
}

fn handed(rows: Vec<Row>, settings: &Settings) -> HandOver {
    analyze(History::of(CIK.into(), rows), None, settings).expect("no crossing is handed")
}

/// The metric's outcome at `period`, or none where the results there hold no
/// metric of its name.
fn outcome_at(hand_over: &HandOver, period: &Period) -> Option<Outcome> {
    hand_over
        .results()
        .iter()
        .find(|results| results.period() == period)
        .expect("each period the history holds has its results")
        .metrics()
        .iter()
        .find(|metric| &*metric.name == NAME)
        .map(|metric| metric.outcome.clone())
}

/// The metric's outcome over the year, from a history of `rows`, under
/// `settings`.
fn outcome(rows: Vec<Row>, settings: &Settings) -> Outcome {
    outcome_at(&handed(rows, settings), &year()).expect("the metric is stated at a duration")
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

/// 572 × 1.02 ÷ 0.0572 = 10200, less 600, over 120.
#[test]
fn the_preset_row_under_the_presets_is_eighty_at_any_forecast_years() {
    assert_eq!(
        outcome(preset_row().rows(), &Settings::preset()),
        figure("80")
    );
    for years in [1, 10] {
        let settings = Settings::preset()
            .with_discounted_cash_flow_years(years)
            .expect("a positive integer");
        assert_eq!(
            outcome(preset_row().rows(), &settings),
            figure("80"),
            "{years}"
        );
    }
}

/// 110 and 121 each discount to 100; 121 ÷ 0.1 = 1210 discounts to 1000; 1200
/// less 200, over 10.
#[test]
fn the_off_preset_row_is_worked_by_hand_to_one_hundred() {
    assert_eq!(
        outcome(off_preset_row().rows(), &off_preset()),
        figure("100")
    );
}

#[test]
fn short_term_investments_not_applicable_at_both_instants_contribute_nothing() {
    let reit = short_term_investments_not_applicable(Kind::Reit);
    let mut stated = off_preset_row();
    stated.opening[3] = reit.clone();
    stated.closing[3] = reit;
    assert_eq!(outcome(stated.rows(), &off_preset()), figure("95"));
}

/// Net debt 250 at the opening and 200 at the closing: the instant where
/// short-term investments contribute nothing is still counted.
#[test]
fn short_term_investments_not_applicable_at_one_instant_is_averaged_over_two() {
    let mut stated = off_preset_row();
    stated.opening[3] = short_term_investments_not_applicable(Kind::Reit);
    let outcome = outcome(stated.rows(), &off_preset());
    assert_eq!(outcome, figure("97.5"));
    assert_ne!(outcome, figure("100"));
}

#[test]
fn short_term_investments_unknown_at_the_closing_is_absent_naming_it_there() {
    let mut stated = off_preset_row();
    stated.closing[3] = unknown();
    let rows = stated.rows();
    let closing = rows
        .iter()
        .find(|row| *row.period() == instant(CLOSING))
        .expect("the closing instant");
    let reason = input_unknown(closing, Concept::ShortTermInvestments);
    assert_eq!(
        outcome(rows.clone(), &off_preset()),
        absent(reason, Vec::new())
    );
}

/// Net debt 1200 equals the value of operations, then 1300 exceeds it by 100.
#[test]
fn an_equity_value_of_zero_or_below_is_a_figure_with_its_sign() {
    for (long_term_debt, value_per_share) in [("1300", "0"), ("1400", "-10")] {
        let mut stated = off_preset_row();
        stated.opening[1] = value(long_term_debt);
        stated.closing[1] = value(long_term_debt);
        assert_eq!(
            outcome(stated.rows(), &off_preset()),
            figure(value_per_share),
            "{long_term_debt}"
        );
    }
}

#[test]
fn a_free_cash_flow_of_zero_or_below_declines() {
    for capital_expenditure in ["800", "900"] {
        let stated = Stated {
            capital_expenditure: value(capital_expenditure),
            ..preset_row()
        };
        assert_eq!(
            outcome(stated.rows(), &Settings::preset()),
            declined("non_positive_free_cash_flow"),
            "{capital_expenditure}"
        );
    }
}

#[test]
fn a_terminal_growth_rate_at_or_above_the_discount_rate_declines() {
    for terminal_growth_rate in ["0.0772", "0.08"] {
        let settings = Settings::preset()
            .with_discounted_cash_flow_terminal_growth_rate(terminal_growth_rate)
            .expect("a rate above minus one");
        assert_eq!(
            outcome(preset_row().rows(), &settings),
            declined("discount_rate_not_above_terminal_growth"),
            "{terminal_growth_rate}"
        );
    }
}

#[test]
fn zero_diluted_shares_decline() {
    let stated = Stated {
        diluted_shares_weighted_average: value("0"),
        ..preset_row()
    };
    assert_eq!(
        outcome(stated.rows(), &Settings::preset()),
        declined("non_positive_diluted_shares")
    );
}

/// Every read is made and none stops another: the flows, then each balance
/// of net debt at the opening it cannot find, then the share count.
#[test]
fn every_read_gives_its_reason_in_read_order() {
    let stated = Stated {
        capital_expenditure: unknown(),
        diluted_shares_weighted_average: unknown(),
        ..preset_row()
    };
    let rows = stated.year_and_closing();
    let no_opening = || Reason::no_period(year(), "opening_instant".into());
    assert_eq!(
        outcome(rows.clone(), &Settings::preset()),
        absent(
            input_unknown(&rows[0], Concept::CapitalExpenditure),
            vec![
                no_opening(),
                no_opening(),
                no_opening(),
                no_opening(),
                input_unknown(&rows[0], Concept::DilutedSharesWeightedAverage),
            ]
        )
    );
}

#[test]
fn a_quarter_is_not_a_year_and_no_read_is_made() {
    let quarter = duration("2024-10-01", CLOSING);
    let every_input_unknown = |period| {
        row(
            period,
            &Concept::ALL
                .iter()
                .map(|concept| (*concept, unknown()))
                .collect::<Vec<_>>(),
        )
    };
    let hand_over = handed(
        vec![
            every_input_unknown(quarter.clone()),
            every_input_unknown(instant("2024-09-30")),
            every_input_unknown(instant(CLOSING)),
        ],
        &Settings::preset(),
    );
    assert_eq!(
        outcome_at(&hand_over, &quarter),
        Some(declined("not_a_year"))
    );
}

#[test]
fn a_banks_row_is_computed_with_short_term_investments_contributing_nothing() {
    let bank = short_term_investments_not_applicable(Kind::Bank);
    let mut stated = off_preset_row();
    stated.opening[3] = bank.clone();
    stated.closing[3] = bank;
    assert_eq!(outcome(stated.rows(), &off_preset()), figure("95"));
}

#[test]
fn a_start_outside_the_grammar_gives_start_not_a_date_alone() {
    let unreadable = duration("2024-1-01", CLOSING);
    let mut rows = preset_row().rows();
    rows[0] = row(
        unreadable.clone(),
        &[
            (Concept::OperatingCashFlow, value("800")),
            (Concept::CapitalExpenditure, value("228")),
            (Concept::DilutedSharesWeightedAverage, value("120")),
        ],
    );
    assert_eq!(
        outcome_at(&handed(rows, &Settings::preset()), &unreadable),
        Some(declined("start_not_a_date"))
    );
}

#[test]
fn an_instant_carries_no_value_per_share() {
    let hand_over = handed(preset_row().rows(), &Settings::preset());
    for at in [OPENING, CLOSING] {
        assert_eq!(outcome_at(&hand_over, &instant(at)), None, "{at}");
    }
}

#[test]
fn the_premises_record_the_settings_the_value_was_computed_under() {
    let premises = handed(off_preset_row().rows(), &off_preset())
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
            ("discounted_cash_flow_discount_rate", "0.1"),
            ("discounted_cash_flow_growth_rate", "0.1"),
            ("discounted_cash_flow_years", "2"),
            ("discounted_cash_flow_terminal_growth_rate", "0"),
            ("dividend_growth_years", "5"),
            ("dividend_discount_required_return", "0.0802"),
            ("dividend_discount_growth_rate", "0.02"),
            ("dividend_discount_base_years", "5"),
            ("relative_dividend_yield_years", "5"),
            ("graham_aaa_bond_yield", "0.08"),
        ]
    );
}

/// 110 more of free cash flow, a point more of growth, a point less of
/// discount rate, 100 less of debt and two shares fewer, each alone.
#[test]
fn each_thing_said_to_make_the_figure_higher_does_and_its_opposite_lowers_it() {
    let at = |stated: Stated, settings: &Settings| amount(outcome(stated.rows(), settings));
    let base = at(preset_row(), &Settings::preset());
    let bringing_in = |cash: &str| Stated {
        operating_cash_flow: value(cash),
        ..preset_row()
    };
    let owing = |debt: &str| {
        let mut stated = preset_row();
        stated.opening[1] = value(debt);
        stated.closing[1] = value(debt);
        stated
    };
    let shared_among = |shares: &str| Stated {
        diluted_shares_weighted_average: value(shares),
        ..preset_row()
    };
    for (higher, lower) in [
        (bringing_in("910"), bringing_in("690")),
        (owing("900"), owing("1100")),
        (shared_among("118"), shared_among("122")),
    ] {
        assert!(at(higher, &Settings::preset()) > base);
        assert!(at(lower, &Settings::preset()) < base);
    }
    let growing = |rate: &str| Settings::preset().with_discounted_cash_flow_growth_rate(rate);
    let after =
        |rate: &str| Settings::preset().with_discounted_cash_flow_terminal_growth_rate(rate);
    let discounted = |rate: &str| Settings::preset().with_discounted_cash_flow_discount_rate(rate);
    for (higher, lower) in [
        (growing("0.03"), growing("0.01")),
        (after("0.03"), after("0.01")),
        (discounted("0.0672"), discounted("0.0872")),
    ] {
        let of = |settings: Result<Settings, _>| {
            at(preset_row(), &settings.ok().expect("inside its domain"))
        };
        assert!(of(higher) > base);
        assert!(of(lower) < base);
    }
}

#[test]
fn the_figure_grows_without_a_limit_as_growth_after_the_forecast_nears_the_discount_rate() {
    let mut before = 80.0;
    for rate in ["0.07", "0.077", "0.07719", "0.0771999"] {
        let settings = Settings::preset()
            .with_discounted_cash_flow_terminal_growth_rate(rate)
            .expect("a rate above minus one");
        let found = amount(outcome(preset_row().rows(), &settings));
        assert!(found > 5.0 * before, "{rate}: {found} after {before}");
        before = found;
    }
}

/// Free cash flow of 72 in a year of heavy spending and 772 in the next.
#[test]
fn a_year_of_heavy_spending_is_low_and_the_year_after_it_high() {
    let next = duration("2025-01-01", "2025-12-31");
    let heavy = Stated {
        capital_expenditure: value("728"),
        ..preset_row()
    };
    let mut rows = heavy.rows();
    rows.push(heavy.balances("2025-12-31", &heavy.closing));
    rows.push(row(
        next.clone(),
        &[
            (Concept::OperatingCashFlow, value("800")),
            (Concept::CapitalExpenditure, value("28")),
            (Concept::DilutedSharesWeightedAverage, value("120")),
        ],
    ));
    let hand_over = handed(rows, &Settings::preset());
    let of = |period: &Period| amount(outcome_at(&hand_over, period).expect("stated at a year"));
    assert!(of(&year()) < 80.0);
    assert!(of(&next) > 80.0);
}

/// Net debt 600 at both ends of the year, then 200 at its start alone, then
/// 200 at its end alone.
#[test]
fn a_debt_that_rose_in_the_year_reads_above_one_held_at_its_closing_amount() {
    let owing = |opening: &str, closing: &str| {
        let mut stated = off_preset_row();
        stated.opening[1] = value(opening);
        stated.closing[1] = value(closing);
        amount(outcome(stated.rows(), &off_preset()))
    };
    assert!(owing("300", "700") > owing("700", "700"));
    assert!(owing("700", "300") < owing("300", "300"));
}

/// The interest is out of the operating cash flow already, and no read of it
/// puts it back; and the preferred stake, which would lower the figure, is
/// not read.
#[test]
fn interest_and_preferred_stock_move_nothing() {
    for held in ["0", "500"] {
        let mut given = vec![
            (Concept::OperatingCashFlow, value("800")),
            (Concept::CapitalExpenditure, value("228")),
            (Concept::DilutedSharesWeightedAverage, value("120")),
            (Concept::InterestExpense, value(held)),
            (Concept::PreferredEquity, value(held)),
        ];
        let flows = row(year(), &given);
        given.extend(BALANCES.into_iter().zip(preset_row().opening));
        let rows = vec![
            flows,
            row(instant(OPENING), &given),
            row(instant(CLOSING), &given),
        ];
        assert_eq!(outcome(rows, &Settings::preset()), figure("80"), "{held}");
    }
}

#[test]
fn a_debt_or_a_spending_the_filings_do_not_state_is_not_read_as_none() {
    let mut no_debt = off_preset_row();
    no_debt.opening[0] = value("0");
    no_debt.closing[0] = value("0");
    assert_eq!(outcome(no_debt.rows(), &off_preset()), figure("105"));
    let mut debt_unknown = no_debt;
    debt_unknown.opening[0] = unknown();
    let spending_unknown = Stated {
        capital_expenditure: unknown(),
        ..off_preset_row()
    };
    for stated in [debt_unknown, spending_unknown] {
        assert!(matches!(
            outcome(stated.rows(), &off_preset()),
            Outcome::Absent { .. }
        ));
    }
}

/// Each row holds what the kind can state, and the kind's own absence where
/// it is excluded from a balance.
#[test]
fn an_insurer_and_an_investment_company_are_still_given_a_figure() {
    for kind in [Kind::Bank, Kind::Insurer, Kind::InvestmentCompany] {
        for flow in [
            Concept::OperatingCashFlow,
            Concept::CapitalExpenditure,
            Concept::DilutedSharesWeightedAverage,
        ] {
            assert!(flow.definition().applies_to.excluding(kind).is_none());
        }
        let mut stated = off_preset_row();
        for (at, concept) in BALANCES.into_iter().enumerate() {
            if let Some(excluded) = concept.definition().applies_to.excluding(kind) {
                stated.opening[at] = Resolution::NotApplicable { excluded };
                stated.closing[at] = Resolution::NotApplicable { excluded };
            }
        }
        assert!(
            matches!(outcome(stated.rows(), &off_preset()), Outcome::Value { .. }),
            "{kind:?}"
        );
    }
}

/// The figure of `outcome`, to be set beside another.
fn amount(outcome: Outcome) -> f64 {
    let Outcome::Value { figure, .. } = outcome else {
        panic!("a figure, and not {outcome:?}");
    };
    figure.parse().expect("the characters of a number")
}

/// What a reader is shown of words that are written, a source's own words
/// between marks with the place they are cited to.
fn shown(words: &Words) -> String {
    let Words::Written(runs) = words else {
        panic!("the words are written");
    };
    runs.iter()
        .map(|run| match run {
            Run::Said(said) | Run::Term { words: said, .. } => said.to_string(),
            Run::Quoted { words, cited, .. } => format!("\"{words}\" ({cited})"),
            Run::Place(place) => format!("{place:?}"),
        })
        .collect()
}

/// The six parts a reader is shown of the metric: its name, what it measures,
/// a high figure, a low one, where it misleads and its source.
fn six() -> [String; 6] {
    let catalogue = catalogue();
    let metric = catalogue
        .metrics
        .iter()
        .find(|metric| metric.name == NAME)
        .expect("the catalogue holds the metric");
    [
        &metric.plain_name,
        &metric.measures,
        &metric.high,
        &metric.low,
        &metric.misleads,
        &metric.source,
    ]
    .map(shown)
}

/// `outcome`, a figure of the metric, as a reader is shown it.
fn as_shown(outcome: Outcome) -> String {
    let Outcome::Value { figure, .. } = outcome else {
        panic!("the metric is a figure over the example's amounts, and gave {outcome:?}");
    };
    shorter(&figure, Figure::Metric(NAME), catalogue().shown.digits)
        .expect("the catalogue holds the metric")
        .characters()
        .to_string()
}

/// The sentence and the account of the condition named `name`.
fn condition(name: &str) -> [String; 2] {
    let catalogue = catalogue();
    let told = catalogue
        .conditions
        .iter()
        .find(|condition| condition.name == name)
        .expect("the catalogue holds the condition");
    [
        shown(&told.said),
        shown(told.account.as_ref().expect("the condition has an account")),
    ]
}

/// The metrics that ask the condition named `name`, in the catalogue's order.
fn asking(name: &str) -> Vec<&'static str> {
    catalogue()
        .metrics
        .iter()
        .filter(|metric| metric.conditions.iter().any(|asked| asked.name == name))
        .map(|metric| metric.name)
        .collect()
}

/// How the survey is cited, up to the number of a page.
const SURVEY: &str = "Damodaran, A., Valuation Approaches and Metrics: A Survey of the Theory and \
                      Evidence";

/// The example's company, whose balances are the same all year.
#[test]
fn the_example_shows_the_figure_analyze_gives_at_the_presets_it_names() {
    let mut stated = preset_row();
    stated.opening = ["0", "1000", "400", "0"].map(value);
    stated.closing = stated.opening.clone();
    let figure = as_shown(outcome(stated.rows(), &Settings::preset()));
    let [_, measures, ..] = six();
    let expected = format!(
        "brings in $800 of cash, and it spends $228 on equipment. All year it owes $1,000 and \
         holds $400 of cash, with no short-term investments. It has 120 shares. At the settings \
         the tool starts with, its value per share is ${figure}. Those settings are growth of \
         0.02 a year for a forecast of 5 years, growth of 0.02 a year after that, and a discount \
         rate of 0.0772 a year."
    );
    assert!(measures.contains(&expected), "{measures}");
}

#[test]
fn a_high_and_a_low_figure_are_an_estimate_and_how_to_read_one_is_not_known() {
    let [name, measures, high, low, ..] = six();
    assert_eq!(name, "Discounted cash flow value per share");
    let estimate = "It is an estimate under the rates chosen in the settings, and not a price the \
                    share will reach.";
    for part in [&measures, &high, &low] {
        assert!(part.contains(estimate), "{part}");
    }
    assert!(high.contains("the tool does not know how to read a high figure"));
    assert!(low.contains("the tool does not know how to read a low figure"));
}

/// Each passage a reader is shown, with the page it was read on.
#[test]
fn each_passage_is_cited_to_the_page_it_stands_on() {
    let parts = six().concat();
    for (words, page) in [
        (
            "none of us ever gets to see what the true intrinsic value of an asset is",
            "6",
        ),
        (
            "Like all stable growth models, this one is sensitive to assumptions about the \
             expected growth rate",
            "27",
        ),
        (
            "estimating capital expenditures and working capital for a bank, an investment bank \
             or an insurance company is difficult to do",
            "15",
        ),
        (
            "the present value of expected free cashflows to the firm",
            "28",
        ),
        (
            "subtract out all non-equity claims that may be outstanding against the firm",
            "29",
        ),
        ("a pre-debt cashflow", "29"),
    ] {
        let from = parts
            .split_once(&format!("\"{words}\" ({SURVEY}"))
            .unwrap_or_else(|| panic!("{words}: {parts}"))
            .1;
        let (cited, _) = from.split_once(')').expect("the citation ends");
        assert!(
            cited.ends_with(&format!(" page {page}")),
            "{words}: {cited}"
        );
    }
}

#[test]
fn each_condition_is_said_so_as_to_hold_for_the_value_and_the_margin_over_it() {
    for (name, sentence) in [
        (
            "non_positive_free_cash_flow",
            "Free cash flow for the year was zero or below.",
        ),
        (
            "discount_rate_not_above_terminal_growth",
            "The discount rate is not above the growth rate set for the years after the forecast.",
        ),
        (
            "non_positive_diluted_shares",
            "The number of shares for the year was zero or below.",
        ),
    ] {
        assert_eq!(
            asking(name),
            [NAME, "discounted_cash_flow_margin_of_safety"]
        );
        let [said, account] = condition(name);
        assert_eq!(said, sentence);
        assert!(!account.contains("margin"), "{account}");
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
        NAME,
        [
            &[],
            &[
                ("share", Term("share")),
                ("free cash flow", Term("free_cash_flow")),
                (
                    "discount rate",
                    ExplainedBy::Setting("discounted_cash_flow_discount_rate"),
                ),
                ("debt", Term("debt")),
                ("share", Term("share")),
                (
                    "short-term investments",
                    ExplainedBy::Concept(Concept::ShortTermInvestments),
                ),
                ("forecast", Term("forecast")),
                ("a fraction of 1", Term("fraction_of_one")),
            ],
            &[
                ("free cash flow", Term("free_cash_flow")),
                (
                    "discount rate",
                    ExplainedBy::Setting("discounted_cash_flow_discount_rate"),
                ),
                ("debt", Term("debt")),
                ("shares", Term("share")),
                ("share", Term("share")),
            ],
            &[
                ("free cash flow", Term("free_cash_flow")),
                (
                    "discount rate",
                    ExplainedBy::Setting("discounted_cash_flow_discount_rate"),
                ),
                ("debt", Term("debt")),
                ("shares", Term("share")),
                ("cash flows", Term("cash_flow")),
                ("share", Term("share")),
            ],
            &[
                ("valuing", Term("valuation")),
                (PASSAGE, Term("assumed_growth_rate")),
                (
                    "growth rate",
                    ExplainedBy::Setting("discounted_cash_flow_terminal_growth_rate"),
                ),
                ("forecast", Term("forecast")),
                (
                    "discount rate",
                    ExplainedBy::Setting("discounted_cash_flow_discount_rate"),
                ),
                ("plant", Term("plant")),
                ("Interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("debt", Term("debt")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("common stock", Term("common")),
                ("bank", Term("bank")),
                ("insurer", Term("insurer")),
                ("investment company", Term("investment_company")),
                (PASSAGE, ExplainedBy::Concept(Concept::CapitalExpenditure)),
                (PASSAGE, Term("working_capital")),
                (PASSAGE, Term("investment_bank")),
                ("quarter", Term("quarter")),
                ("free cash flow", Term("free_cash_flow")),
                ("filings", Term("filing")),
                ("shares", Term("share")),
                ("currency", Term("currency")),
                ("share price", Term("share_price")),
            ],
            &[
                ("value a company", Term("valuation")),
                (PASSAGE, Term("flow")),
                ("shares", Term("share")),
                (PASSAGE, Term("equity")),
                ("lenders", Term("lender")),
                (PASSAGE, Term("debt")),
                (PASSAGE, Term("cash_flow")),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("free cash flow", Term("free_cash_flow")),
                (PASSAGE, Term("cash_flow")),
                (PASSAGE, ExplainedBy::Concept(Concept::OperatingCashFlow)),
                (PASSAGE, Term("statement_of_cash_flows")),
                (PASSAGE, Term("gaap")),
                (PASSAGE, ExplainedBy::Concept(Concept::CapitalExpenditure)),
            ],
        ],
        &[
            Term("share"),
            Term("free_cash_flow"),
            ExplainedBy::Setting("discounted_cash_flow_discount_rate"),
            Term("debt"),
            ExplainedBy::Concept(Concept::ShortTermInvestments),
            Term("forecast"),
            Term("fraction_of_one"),
            Term("cash_flow"),
            Term("valuation"),
            Term("assumed_growth_rate"),
            ExplainedBy::Setting("discounted_cash_flow_terminal_growth_rate"),
            Term("plant"),
            ExplainedBy::Concept(Concept::InterestExpense),
            ExplainedBy::Concept(Concept::PreferredEquity),
            Term("common"),
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
            ExplainedBy::Concept(Concept::CapitalExpenditure),
            Term("working_capital"),
            Term("investment_bank"),
            Term("quarter"),
            Term("filing"),
            Term("currency"),
            Term("share_price"),
            Term("flow"),
            Term("equity"),
            Term("lender"),
            ExplainedBy::Concept(Concept::OperatingCashFlow),
            Term("statement_of_cash_flows"),
            Term("gaap"),
            Term("equity_value"),
            ExplainedBy::Concept(Concept::DilutedSharesWeightedAverage),
            Term("discounted"),
            Term("net_debt"),
            Term("instant"),
            Term("weighted_average"),
            Term("preferred_claim"),
            Term("non_controlling_interests"),
        ],
    );
}

#[test]
fn the_condition_of_a_free_cash_flow_of_zero_or_below_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "non_positive_free_cash_flow",
        [
            &[("Free cash flow", Term("free_cash_flow"))],
            &[("Free cash flow", Term("free_cash_flow"))],
        ],
        &[Term("free_cash_flow")],
    );
}

#[test]
fn the_condition_of_the_two_rates_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "discount_rate_not_above_terminal_growth",
        [
            &[
                (
                    "discount rate",
                    ExplainedBy::Setting("discounted_cash_flow_discount_rate"),
                ),
                (
                    "growth rate",
                    ExplainedBy::Setting("discounted_cash_flow_terminal_growth_rate"),
                ),
                ("forecast", Term("forecast")),
            ],
            &[
                (
                    "discount rate",
                    ExplainedBy::Setting("discounted_cash_flow_discount_rate"),
                ),
                (
                    "growth rate",
                    ExplainedBy::Setting("discounted_cash_flow_terminal_growth_rate"),
                ),
            ],
        ],
        &[
            ExplainedBy::Setting("discounted_cash_flow_discount_rate"),
            ExplainedBy::Setting("discounted_cash_flow_terminal_growth_rate"),
            Term("forecast"),
        ],
    );
}

#[test]
fn the_condition_of_diluted_shares_of_zero_or_below_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "non_positive_diluted_shares",
        [
            &[("shares", Term("share"))],
            &[
                ("shares", Term("share")),
                ("options", Term("options")),
                ("convertibles", Term("convertibles")),
            ],
        ],
        &[Term("share"), Term("options"), Term("convertibles")],
    );
}
