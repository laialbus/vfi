//! The dividend growth rate as a caller reaches it: a history in, and at each
//! year the compound rate per year over `dividend_growth_years` years ending
//! there, read at that year and the base year alone, or the reasons it has
//! none.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Period, Resolution, Row, SetBy, Silence,
};

const CIK: &str = "0000320193";

const NAME: &str = "dividend_growth_rate";

fn duration(start: &str, end: &str) -> Period {
    Period::Duration {
        start: start.into(),
        end: end.into(),
    }
}

/// The calendar year `year`, built by its dates.
fn calendar(year: u32) -> Period {
    duration(&format!("{year}-01-01"), &format!("{year}-12-31"))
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

/// A row at `period` with `dividends_declared_per_share` as `dividend`, and
/// every other concept a value the rate does not read.
fn row(period: Period, dividend: Resolution) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| {
            if Concept::ALL[at] == Concept::DividendsDeclaredPerShare {
                dividend.clone()
            } else {
                value("7")
            }
        }),
    )
}

/// The calendar years 2019 to 2024 of a dividend growing at a tenth a year
/// from one.
fn growing() -> Vec<Row> {
    [
        (2019, "1"),
        (2020, "1.1"),
        (2021, "1.21"),
        (2022, "1.331"),
        (2023, "1.4641"),
        (2024, "1.61051"),
    ]
    .into_iter()
    .map(|(year, amount)| row(calendar(year), value(amount)))
    .collect()
}

/// `rows` with the row at the calendar year `year` replaced by one whose
/// dividend is `dividend`.
fn with(rows: Vec<Row>, year: u32, dividend: Resolution) -> Vec<Row> {
    rows.into_iter()
        .map(|stated| {
            if *stated.period() == calendar(year) {
                row(calendar(year), dividend.clone())
            } else {
                stated
            }
        })
        .collect()
}

/// `rows` without the calendar year `year`.
fn without(rows: Vec<Row>, year: u32) -> Vec<Row> {
    rows.into_iter()
        .filter(|row| *row.period() != calendar(year))
        .collect()
}

/// The suspension fixture's calendar years 2018 to 2024, each with the
/// dividend declared per share the fixture's history holds for it.
fn suspension() -> Vec<Row> {
    [
        (2018, value("0")),
        (2019, value("0")),
        (2020, value("0.09")),
        (2021, value("0.15")),
        (2022, value("0.12")),
        (2023, unknown()),
        (2024, silent_zero()),
    ]
    .into_iter()
    .map(|(year, dividend)| row(calendar(year), dividend))
    .collect()
}

fn handed(rows: Vec<Row>, settings: &Settings) -> HandOver {
    analyze(History::of(CIK.into(), rows), None, settings).expect("no crossing is handed")
}

/// The rate's outcome at `period`, or none where the results there hold no
/// rate.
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

/// The rate's outcome at `period` among `rows`, under `settings`.
fn rate(rows: Vec<Row>, period: &Period, settings: &Settings) -> Outcome {
    outcome_at(&handed(rows, settings), period).expect("the rate is stated at a duration")
}

/// The rate's outcome at 2024 among `rows`, under the preset.
fn at_2024(rows: Vec<Row>) -> Outcome {
    rate(rows, &calendar(2024), &Settings::preset())
}

fn years(years: u32) -> Settings {
    Settings::preset()
        .with_dividend_growth_years(years)
        .expect("a positive integer")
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

fn no_year_before(year: u32) -> Reason {
    Reason::no_period(calendar(year), "preceding_year".into())
}

/// `dividends_declared_per_share` is `Unknown` at `row`.
fn input_unknown(row: &Row) -> Reason {
    Reason::input_unknown(row, Concept::DividendsDeclaredPerShare)
        .expect("the dividend is Unknown at the row")
}

const NEGATIVE: &str = "negative_dividends_declared_per_share";

const ZERO_BASE_YEAR: &str = "zero_base_year_dividends_declared_per_share";

#[test]
fn a_tenth_a_year_over_the_presets_five_years_is_a_tenth() {
    assert_eq!(at_2024(growing()), figure("0.1"));
}

#[test]
fn a_year_between_is_found_and_never_read() {
    assert_eq!(
        at_2024(with(growing(), 2022, value("2.662"))),
        figure("0.1")
    );
    assert_eq!(at_2024(with(growing(), 2022, unknown())), figure("0.1"));
    assert_eq!(
        at_2024(with(growing(), 2022, value("0.2.5"))),
        figure("0.1")
    );
}

#[test]
fn an_excess_at_the_computing_year_reads_as_growth_and_at_the_base_year_as_none() {
    assert_eq!(
        at_2024(with(growing(), 2024, value("2.48832"))),
        figure("0.2")
    );
    assert_eq!(
        at_2024(with(growing(), 2019, value("1.61051"))),
        figure("0")
    );
}

#[test]
fn a_negative_figure_at_either_year_read_is_the_streaks_condition() {
    for year in [2024, 2019] {
        assert_eq!(
            at_2024(with(growing(), year, value("-0.01"))),
            declined(NEGATIVE),
            "{year}"
        );
    }
}

#[test]
fn a_zero_at_the_base_year_is_its_own_condition() {
    let zero_2019 = with(growing(), 2019, value("0"));
    assert_eq!(at_2024(zero_2019.clone()), declined(ZERO_BASE_YEAR));
    assert_eq!(
        at_2024(with(zero_2019.clone(), 2024, value("0"))),
        declined(ZERO_BASE_YEAR)
    );
    assert_eq!(
        at_2024(with(zero_2019, 2024, value("-0.01"))),
        declined(NEGATIVE)
    );
}

#[test]
fn a_zero_at_the_computing_year_is_minus_one() {
    assert_eq!(at_2024(with(growing(), 2024, value("0"))), figure("-1"));
}

#[test]
fn characters_outside_the_grammar_at_both_years_read_are_two_reasons_in_read_order() {
    let unreadable = with(with(growing(), 2024, value("0.2.5")), 2019, value("1e0"));
    let not_a_decimal = || Reason::declined("input_not_a_decimal".into());
    assert_eq!(
        at_2024(unreadable),
        absent(not_a_decimal(), vec![not_a_decimal()])
    );
}

#[test]
fn a_missing_year_between_is_no_period_once_and_never_a_shorter_window() {
    let without_2021 = without(growing(), 2021);
    assert_eq!(
        at_2024(without_2021.clone()),
        absent(no_year_before(2024), Vec::new())
    );
    let unknown_2024 = with(without_2021, 2024, unknown());
    let reason = input_unknown(&unknown_2024[4]);
    assert_eq!(
        at_2024(unknown_2024),
        absent(reason, vec![no_year_before(2024)])
    );
}

#[test]
fn a_quarter_in_a_years_place_is_a_gap_and_is_not_a_year() {
    let quarter = duration("2021-10-01", "2021-12-31");
    let rows: Vec<Row> = without(growing(), 2021)
        .into_iter()
        .chain([row(quarter.clone(), value("1.21"))])
        .collect();
    let hand_over = handed(rows, &Settings::preset());
    assert_eq!(
        outcome_at(&hand_over, &calendar(2024)),
        Some(absent(no_year_before(2024), Vec::new()))
    );
    assert_eq!(
        outcome_at(&hand_over, &quarter),
        Some(declined("not_a_year"))
    );
}

#[test]
fn the_suspension_fixtures_years_give_the_records_rates_over_two_years() {
    let rows = suspension();
    let unknown_2023 = input_unknown(&rows[5]);
    let hand_over = handed(rows, &years(2));
    for (year, outcome) in [
        (2018, absent(no_year_before(2018), Vec::new())),
        (2019, absent(no_year_before(2019), Vec::new())),
        (2020, declined(ZERO_BASE_YEAR)),
        (2021, declined(ZERO_BASE_YEAR)),
        (2022, figure("0.154700538379251529018297561003915")),
        (2023, absent(unknown_2023, Vec::new())),
        (2024, figure("-1")),
    ] {
        assert_eq!(
            outcome_at(&hand_over, &calendar(year)),
            Some(outcome),
            "{year}"
        );
    }
}

#[test]
fn the_suspension_fixtures_years_give_the_records_rates_over_one_year_and_the_preset() {
    let hand_over = handed(suspension(), &years(1));
    assert_eq!(
        outcome_at(&hand_over, &calendar(2022)),
        Some(figure("-0.2"))
    );
    assert_eq!(
        outcome_at(&hand_over, &calendar(2021)),
        Some(figure("0.666666666666666666666666666666667"))
    );
    assert_eq!(at_2024(suspension()), declined(ZERO_BASE_YEAR));
}

#[test]
fn a_window_far_past_the_history_is_one_no_period_and_the_call_returns() {
    assert_eq!(
        rate(suspension(), &calendar(2024), &years(u32::MAX)),
        absent(no_year_before(2024), Vec::new())
    );
}

#[test]
fn a_year_whose_start_is_outside_the_grammar_gives_start_not_a_date_alone() {
    let period = duration("2024-1-01", "2024-12-31");
    assert_eq!(
        rate(
            vec![row(period.clone(), unknown())],
            &period,
            &Settings::preset()
        ),
        declined("start_not_a_date")
    );
}

#[test]
fn the_rate_is_stated_at_every_duration_and_at_no_instant() {
    let instant = Period::Instant {
        at: "2024-12-31".into(),
    };
    let rows: Vec<Row> = growing()
        .into_iter()
        .chain([row(instant.clone(), value("0.25"))])
        .collect();
    let hand_over = handed(rows, &Settings::preset());
    assert_eq!(outcome_at(&hand_over, &instant), None);
    for year in 2019..=2024 {
        assert!(outcome_at(&hand_over, &calendar(year)).is_some(), "{year}");
    }
}

#[test]
fn the_setting_arrives_last_among_the_premises_and_the_version_stays() {
    let premises = handed(growing(), &years(3)).premises().clone();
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
            ("dividend_growth_years", "3"),
            ("dividend_discount_required_return", "0.0802"),
            ("dividend_discount_growth_rate", "0.02"),
            ("dividend_discount_base_years", "5"),
            ("relative_dividend_yield_years", "5"),
            ("graham_aaa_bond_yield", "0.08"),
        ]
    );
}

#[test]
fn zero_years_are_refused_naming_the_domain_and_the_value() {
    let refused = Settings::preset()
        .with_dividend_growth_years(0)
        .expect_err("zero is not a positive integer");
    assert_eq!(
        (refused.domain(), refused.value()),
        ("the positive integers", "0")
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
                    Run::Quoted { words, .. } => format!("\"{words}\""),
                    Run::Place(place) => format!("{place:?}"),
                })
                .collect(),
        ),
    }
}

/// The six parts of the metric, in the order a reader is shown them.
fn parts() -> [Words; 6] {
    let metric = catalogue()
        .metrics
        .into_iter()
        .find(|metric| metric.name == NAME)
        .expect("the catalogue holds the metric");
    [
        metric.plain_name,
        metric.measures,
        metric.high,
        metric.low,
        metric.misleads,
        metric.source,
    ]
}

/// The six parts as a reader is shown them, each of which is written.
fn said() -> [String; 6] {
    parts().map(|part| shown(&part).expect("the part is written"))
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

/// The preset of the setting named `name`, as it is recorded.
fn preset_of(name: &str) -> String {
    handed(Vec::new(), &Settings::preset())
        .premises()
        .settings()
        .iter()
        .find(|setting| &*setting.name == name)
        .expect("the setting is recorded")
        .value
        .to_string()
}

/// The sentence and the account of the condition named `name`.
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

/// The metrics that ask the condition named `name`, in the catalogue's order.
fn asking(name: &str) -> Vec<&'static str> {
    catalogue()
        .metrics
        .iter()
        .filter(|metric| metric.conditions.iter().any(|asked| asked.name == name))
        .map(|metric| metric.name)
        .collect()
}

/// Whether `words` hold `passage` whole as the source's own words, from the
/// chapter and the page `page` names.
fn quotes(words: &Words, passage: &str, page: &str) -> bool {
    let Words::Written(runs) = words else {
        return false;
    };
    runs.iter().any(|run| {
        matches!(run, Run::Quoted { words, cited, .. }
            if &**words == passage
                && cited.starts_with("Damodaran, A., Investment Valuation, 2nd ed.")
                && cited.contains("chapter 11,")
                && cited.ends_with(page))
    })
}

/// `outcome`'s figure, for a comparison with zero.
fn sign(outcome: &Outcome) -> std::cmp::Ordering {
    let Outcome::Value { figure, .. } = outcome else {
        panic!("the rate is a figure, and gave {outcome:?}");
    };
    match &**figure {
        "0" => std::cmp::Ordering::Equal,
        below if below.starts_with('-') => std::cmp::Ordering::Less,
        _ => std::cmp::Ordering::Greater,
    }
}

#[test]
fn every_part_is_written_and_says_the_settings_preset() {
    let [name, measures, ..] = said();
    assert_eq!(name, "Dividend growth rate");
    let starts_at = format!("starts at {}. ", preset_of("dividend_growth_years"));
    assert!(measures.contains(&starts_at), "{measures}");
}

#[test]
fn the_example_shows_the_figure_analyze_gives() {
    let rows = with(with(growing(), 2019, value("1.00")), 2024, value("1.25"));
    let figure = as_shown(at_2024(rows));
    let [_, measures, ..] = said();
    let expected = format!(
        "the dividend was $1.00 a share in the earlier year and is $1.25 now. The growth rate is \
         {figure}. So each $1 of dividend grew by about ${figure} a year."
    );
    assert!(measures.contains(&expected), "{measures}");
}

#[test]
fn the_rate_is_zero_where_the_two_dividends_are_the_same_and_on_the_side_the_later_one_lies() {
    use std::cmp::Ordering::{Equal, Greater, Less};
    for (later, side) in [("1", Equal), ("1.01", Greater), ("0.99", Less)] {
        assert_eq!(
            sign(&at_2024(with(growing(), 2024, value(later)))),
            side,
            "{later}"
        );
    }
}

#[test]
fn a_dividend_stopped_and_restored_between_reads_as_one_never_cut_and_the_streak_shows_it() {
    let never_cut = at_2024(growing());
    let restored = with(growing(), 2022, value("0"));
    assert_eq!(at_2024(restored.clone()), never_cut);
    let streak = |rows| {
        handed(rows, &Settings::preset())
            .results()
            .iter()
            .find(|results| *results.period() == calendar(2024))
            .expect("the history holds 2024")
            .metrics()
            .iter()
            .find(|metric| &*metric.name == "dividend_streak")
            .expect("the streak is stated at a year")
            .outcome
            .clone()
    };
    assert_eq!(streak(restored), figure("2"));
    let [.., misleads, _] = said();
    assert!(
        misleads.contains("restored reads the same as one that was never cut"),
        "{misleads}"
    );
}

/// The same excess, whether a special dividend or one declared early, at
/// each end. The regular dividend grows at a tenth.
#[test]
fn an_excess_in_the_earlier_year_reads_as_slower_growth_or_as_a_decline() {
    assert_eq!(at_2024(growing()), figure("0.1"));
    let small = at_2024(with(growing(), 2019, value("1.25")));
    let Outcome::Value { figure: slower, .. } = &small else {
        panic!("the rate is a figure, and gave {small:?}");
    };
    assert!(slower.starts_with("0.05"), "{slower}");
    assert_eq!(
        sign(&at_2024(with(growing(), 2019, value("2")))),
        std::cmp::Ordering::Less
    );
}

/// An unsplit company's dividend is flat at a half. The earlier year still
/// stands at what one share before a split declared.
#[test]
fn an_earlier_dividend_from_before_a_split_reads_low_and_from_before_a_reverse_split_high() {
    use std::cmp::Ordering::{Equal, Greater, Less};
    for (earlier, side) in [("0.5", Equal), ("1", Less), ("0.25", Greater)] {
        let rows = with(with(growing(), 2019, value(earlier)), 2024, value("0.5"));
        assert_eq!(sign(&at_2024(rows)), side, "{earlier}");
    }
}

#[test]
fn a_dividend_unread_at_either_end_is_absent_and_one_unread_between_changes_nothing() {
    for (year, at) in [(2024, 5), (2019, 0)] {
        let rows = with(growing(), year, unknown());
        let reason = input_unknown(&rows[at]);
        assert_eq!(at_2024(rows), absent(reason, Vec::new()), "{year}");
    }
    for year in 2020..=2023 {
        assert_eq!(
            at_2024(with(growing(), year, unknown())),
            figure("0.1"),
            "{year}"
        );
    }
}

/// Every other concept at a loss, and the figure as it was.
#[test]
fn whether_the_company_could_afford_the_dividend_changes_nothing() {
    let rows: Vec<Row> = growing()
        .into_iter()
        .map(|stated| {
            support::row_at(
                stated.period().clone(),
                std::array::from_fn(|at| match Concept::ALL[at] {
                    read @ Concept::DividendsDeclaredPerShare => stated.of(read).clone(),
                    _ => value("-9000"),
                }),
            )
        })
        .collect();
    assert_eq!(at_2024(rows), figure("0.1"));
}

#[test]
fn how_far_past_growth_tells_of_growth_to_come_is_the_authors_account_and_not_advice() {
    let [_, _, high, low, ..] = parts();
    assert!(
        quotes(
            &high,
            "While past growth is not always a good indicator of future growth, it does convey \
             information that can be valuable while making estimates for the future.",
            "page 2"
        ),
        "{high:?}"
    );
    let high = shown(&high).expect("the part is written");
    for told in [
        "revenues and earnings, and not of its dividend",
        "one author's account, and not advice to buy or sell",
        "does not know how to read a high figure",
    ] {
        assert!(high.contains(told), "{high}");
    }
    let low = shown(&low).expect("the part is written");
    assert!(
        low.contains("does not know how to read a low figure"),
        "{low}"
    );
}

#[test]
fn where_it_misleads_quotes_what_the_author_says_the_average_does_not_see() {
    let [.., misleads, _] = parts();
    assert!(
        quotes(
            &misleads,
            "ignores the information in the intermediate observations",
            "page 4"
        ),
        "{misleads:?}"
    );
    let words = shown(&misleads).expect("the part is written");
    for told in [
        "A special dividend counted in the later year reads as growth.",
        "declared a few weeks early",
        "stopped in the later year reads as minus 1.",
        "no dividend in the earlier year",
        "missing from the company's history",
    ] {
        assert!(words.contains(told), "{words}");
    }
}

#[test]
fn the_source_says_what_the_author_gives_the_form_for_and_whose_decision_a_dividend_is() {
    let [.., source] = parts();
    for passage in [
        "The geometric average is a much more accurate measure of true growth in past earnings, \
         especially when year-to-year growth has been erratic.",
        "also applies to revenues",
    ] {
        assert!(quotes(&source, passage, "page 3"), "{source:?}");
    }
    let words = shown(&source).expect("the part is written");
    for told in [
        "one author's account, and he does not give the form for dividends",
        "is the tool's own decision",
    ] {
        assert!(words.contains(told), "{words}");
    }
}

#[test]
fn the_condition_on_the_earlier_year_is_this_figures_alone_and_says_the_dividend_may_be_missed() {
    let [said, account] = condition(ZERO_BASE_YEAR);
    assert_eq!(asking(ZERO_BASE_YEAR), [NAME]);
    assert_eq!(
        said,
        "The company declared no dividend in the year the growth is measured from."
    );
    let back = format!(
        "that is the one {} years before",
        preset_of("dividend_growth_years")
    );
    for told in [back.as_str(), "a dividend the tool did not find"] {
        assert!(account.contains(told), "{account}");
    }
}

#[test]
fn a_silent_earlier_year_is_read_as_no_dividend() {
    assert_eq!(
        at_2024(with(growing(), 2019, silent_zero())),
        declined(ZERO_BASE_YEAR)
    );
}

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

/// Each term `words` names, by the words that name it and the entry it leads
/// to, in order. A term beside a passage stands as named by the passage.
fn named(words: &Words) -> Vec<(&str, ExplainedBy)> {
    let Words::Written(runs) = words else {
        panic!("the part is written");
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

/// After the terms of its parts stand those its `meaning` alone uses.
#[test]
fn the_rate_names_each_term_it_uses() {
    let metric = catalogue()
        .metrics
        .into_iter()
        .find(|metric| metric.name == NAME)
        .expect("the catalogue holds the metric");
    let parts = [
        ("plain_name", &metric.plain_name),
        ("measures", &metric.measures),
        ("high", &metric.high),
        ("low", &metric.low),
        ("misleads", &metric.misleads),
        ("source", &metric.source),
    ];
    let expected: [&[(&str, ExplainedBy)]; 6] = [
        &[],
        &[
            ("dividend", Term("dividend")),
            ("declares", Term("declared")),
            ("common share", Term("common")),
            ("share", Term("share")),
        ],
        &[
            ("dividend", Term("dividend")),
            ("revenues", ExplainedBy::Concept(Concept::Revenue)),
            ("earnings", Term("earnings")),
        ],
        &[
            ("dividend", Term("dividend")),
            ("declared", Term("declared")),
        ],
        &[
            ("special dividend", Term("special_dividend")),
            ("dividend", Term("dividend")),
            ("declared", Term("declared")),
            ("cut", Term("cut")),
            ("dividend streak", ExplainedBy::Metric("dividend_streak")),
            ("earnings", Term("earnings")),
            ("filings", Term("filing")),
            ("split", Term("split")),
            ("shares", Term("share")),
            ("currencies", Term("currency")),
            ("quarter", Term("quarter")),
        ],
        &[
            ("earnings", Term("earnings")),
            ("geometric average", Term("geometric_average")),
            (PASSAGE, Term("geometric_average")),
            (PASSAGE, Term("earnings")),
            (PASSAGE, ExplainedBy::Concept(Concept::Revenue)),
            ("dividends", Term("dividend")),
        ],
    ];
    for ((part, words), expected) in parts.into_iter().zip(expected) {
        assert_eq!(named(words), expected, "{part}");
    }
    assert_eq!(
        metric.terms_named,
        [
            Term("dividend"),
            Term("declared"),
            Term("common"),
            Term("share"),
            ExplainedBy::Concept(Concept::Revenue),
            Term("earnings"),
            Term("special_dividend"),
            Term("cut"),
            ExplainedBy::Metric("dividend_streak"),
            Term("filing"),
            Term("split"),
            Term("currency"),
            Term("quarter"),
            Term("geometric_average"),
            Term("compounding"),
            Term("duration")
        ]
    );
}

#[test]
fn the_condition_on_the_earlier_year_names_each_term_it_uses() {
    let condition = catalogue()
        .conditions
        .into_iter()
        .find(|condition| condition.name == "zero_base_year_dividends_declared_per_share")
        .expect("the catalogue holds the condition");
    let account = condition.account.as_ref().expect("the account is written");
    let [said, told]: [&[(&str, ExplainedBy)]; 2] = [
        &[
            ("declared", Term("declared")),
            ("dividend", Term("dividend")),
        ],
        &[
            ("dividend", Term("dividend")),
            ("declares", Term("declared")),
            ("filings", Term("filing")),
        ],
    ];
    assert_eq!(named(&condition.said), said);
    assert_eq!(named(account), told, "its account");
    assert_eq!(
        condition.terms_named,
        [Term("declared"), Term("dividend"), Term("filing")]
    );
}
