//! The dividend discount value per share as a caller reaches it: a history
//! in, and at each year the mean of the window's declared dividends grown
//! once at the growth setting, over the required return less that rate, or
//! the reasons it has none.
//!
//! The figures are the proof of
//! `docs/adr/dividend-discount-valuation-and-margin-of-safety.md`. Years are
//! calendar years, 2020 to 2024 and computed at 2024 unless a test says
//! otherwise, and figures are listed from 2024 back.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row, SetBy, Silence,
};

const CIK: &str = "0000320193";

const NAME: &str = "dividend_discount_value_per_share";

const NEGATIVE: &str = "negative_dividends_declared_per_share";

const ZERO: &str = "zero_dividends_declared_per_share";

const NOT_ABOVE: &str = "required_return_not_above_growth_rate";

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
/// every other concept a value the metric does not read.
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

/// The calendar years ending at `last`, each with its figure of `figures`,
/// which lists them from `last` back.
fn years_to<const N: usize>(last: u32, figures: [&str; N]) -> Vec<Row> {
    (0..)
        .zip(figures)
        .map(|(back, amount)| row(calendar(last - back), value(amount)))
        .collect()
}

/// The calendar years 2020 to 2024, with `figures` from 2024 back.
fn years(figures: [&str; 5]) -> Vec<Row> {
    years_to(2024, figures)
}

/// The record's preset row: 15.05 over five years, a base of 3.01.
fn preset_row() -> Vec<Row> {
    years(["3.21", "3.11", "3.01", "2.91", "2.81"])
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
/// dividend declared per share the fixture's history holds for it, as
/// `tests/dividend_streak.rs` builds them.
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

/// The value's outcome at `period`, or none where the results there hold no
/// value.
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

/// The value's outcome at `period` among `rows`, under `settings`.
fn valued(rows: Vec<Row>, period: &Period, settings: &Settings) -> Outcome {
    outcome_at(&handed(rows, settings), period).expect("the value is stated at a duration")
}

/// The value's outcome at 2024 among `rows`, under the preset.
fn at_2024(rows: Vec<Row>) -> Outcome {
    valued(rows, &calendar(2024), &Settings::preset())
}

fn base_years(years: u16) -> Settings {
    Settings::preset()
        .with_dividend_discount_base_years(years)
        .expect("an integer from two up")
}

fn growth_rate(settings: Settings, rate: &str) -> Settings {
    settings
        .with_dividend_discount_growth_rate(rate)
        .expect("a rate above minus one")
}

/// Two base years, with the required return and the growth rate as stated.
fn over_two_years(required_return: &str, growth: &str) -> Settings {
    growth_rate(
        base_years(2)
            .with_dividend_discount_required_return(required_return)
            .expect("a rate above zero"),
        growth,
    )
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

/// The reason of a read at a year the series from `year` did not find, or
/// at one beyond it.
fn no_year_before(year: u32) -> Reason {
    Reason::no_period(calendar(year), "preceding_year".into())
}

/// `dividends_declared_per_share` is `Unknown` at `row`.
fn input_unknown(row: &Row) -> Reason {
    Reason::input_unknown(row, Concept::DividendsDeclaredPerShare)
        .expect("the dividend is Unknown at the row")
}

#[test]
fn the_preset_row_under_the_presets_is_fifty_one() {
    assert_eq!(at_2024(preset_row()), figure("51"));
}

#[test]
fn two_years_at_a_tenth_less_a_twentieth_give_the_records_figure() {
    let rows = with(with(preset_row(), 2024, value("2.2")), 2023, value("2"));
    assert_eq!(
        valued(rows, &calendar(2024), &over_two_years("0.1", "0.05")),
        figure("44.1")
    );
}

#[test]
fn the_sources_illustration_is_pinned_at_its_printed_rate_and_at_the_rate_before_rounding() {
    let rows = || with(with(preset_row(), 2024, value("2.19")), 2023, value("2.19"));
    assert_eq!(
        valued(rows(), &calendar(2024), &over_two_years("0.09", "0.0349")),
        figure("41.13304900181488203266787658802178")
    );
    assert_eq!(
        valued(
            rows(),
            &calendar(2024),
            &over_two_years("0.09", "0.03492489")
        ),
        figure("41.15262791304456768220708047609891")
    );
}

#[test]
fn a_years_excess_counts_once_wherever_in_the_window_it_stands() {
    assert_eq!(
        at_2024(years(["5.05", "2.5", "2.5", "2.5", "2.5"])),
        figure("51")
    );
    assert_eq!(
        at_2024(years(["2.5", "2.5", "2.5", "5.05", "2.5"])),
        figure("51")
    );
    assert_eq!(
        valued(
            years_to(2025, ["2.5", "5.05", "2.5", "2.5", "2.5"]),
            &calendar(2025),
            &Settings::preset()
        ),
        figure("51")
    );
}

#[test]
fn a_zero_at_the_computing_year_is_a_condition_and_never_a_value() {
    assert_eq!(at_2024(years(["0", "1", "1", "1", "1"])), declined(ZERO));
    assert_eq!(at_2024(years(["0", "0", "0", "0", "0"])), declined(ZERO));
}

#[test]
fn a_zero_inside_the_window_counts_in_the_mean() {
    assert_eq!(
        at_2024(years(["3.7625", "3.7625", "0", "3.7625", "3.7625"])),
        figure("51")
    );
}

#[test]
fn the_suspension_fixtures_years_give_the_records_outcomes_over_two_years() {
    let rows = suspension();
    let unknown_2023 = input_unknown(&rows[5]);
    assert_eq!(
        unknown_2023.names(),
        &Names::InputUnknown {
            concept: Concept::DividendsDeclaredPerShare,
            period: calendar(2023),
        }
    );
    let hand_over = handed(rows, &base_years(2));
    for (year, outcome) in [
        (2018, absent(no_year_before(2018), Vec::new())),
        (2019, declined(ZERO)),
        (2020, figure("0.7624584717607973421926910299003322")),
        (2021, figure("2.033222591362126245847176079734219")),
        (2022, figure("2.287375415282392026578073089700997")),
        (2023, absent(unknown_2023.clone(), Vec::new())),
        (2024, absent(unknown_2023.clone(), Vec::new())),
    ] {
        assert_eq!(
            outcome_at(&hand_over, &calendar(year)),
            Some(outcome),
            "{year}"
        );
    }
}

#[test]
fn the_suspension_fixtures_2022_under_the_preset_counts_its_two_zeros() {
    assert_eq!(
        valued(suspension(), &calendar(2022), &Settings::preset()),
        figure("1.219933554817275747508305647840532")
    );
}

#[test]
fn a_negative_figure_at_any_year_read_is_the_streaks_condition_and_is_asked_first() {
    for year in [2024, 2021] {
        assert_eq!(
            at_2024(with(preset_row(), year, value("-0.01"))),
            declined(NEGATIVE),
            "{year}"
        );
    }
    assert_eq!(
        at_2024(with(
            with(preset_row(), 2021, value("-0.01")),
            2024,
            value("0")
        )),
        declined(NEGATIVE)
    );
}

#[test]
fn a_required_return_not_above_the_growth_rate_is_asked_after_a_zero_at_the_computing_year() {
    for rate in ["0.0802", "0.09"] {
        let settings = growth_rate(Settings::preset(), rate);
        assert_eq!(
            valued(preset_row(), &calendar(2024), &settings),
            declined(NOT_ABOVE),
            "{rate}"
        );
        assert_eq!(
            valued(
                with(preset_row(), 2024, value("0")),
                &calendar(2024),
                &settings
            ),
            declined(ZERO),
            "{rate}"
        );
    }
}

#[test]
fn characters_outside_the_grammar_at_two_years_are_two_reasons_in_read_order() {
    let unreadable = with(with(preset_row(), 2024, value("0.2.5")), 2022, value("1e0"));
    let not_a_decimal = || Reason::declined("input_not_a_decimal".into());
    assert_eq!(
        at_2024(unreadable),
        absent(not_a_decimal(), vec![not_a_decimal()])
    );
}

#[test]
fn every_read_is_made_past_a_gap_and_the_window_is_never_shortened() {
    let rows = with(
        with(without(preset_row(), 2021), 2024, unknown()),
        2022,
        unknown(),
    );
    let unknown_2024 = input_unknown(&rows[0]);
    let unknown_2022 = input_unknown(&rows[2]);
    assert_eq!(rows[0].period(), &calendar(2024));
    assert_eq!(rows[2].period(), &calendar(2022));
    assert_eq!(
        at_2024(rows),
        absent(
            unknown_2024,
            vec![unknown_2022, no_year_before(2024), no_year_before(2024)]
        )
    );
}

/// The preset row with the calendar year `year` replaced by its last
/// quarter, and that quarter.
fn with_a_quarter_in_place_of(year: u32) -> (Vec<Row>, Period) {
    let quarter = duration(&format!("{year}-10-01"), &format!("{year}-12-31"));
    let rows = without(preset_row(), year)
        .into_iter()
        .chain([row(quarter.clone(), value("0.75"))])
        .collect();
    (rows, quarter)
}

/// One `no_period` at 2024 for each of `reads` reads at or beyond a year the
/// series did not find.
fn no_year_at_each_of(reads: usize) -> Outcome {
    absent(no_year_before(2024), vec![no_year_before(2024); reads - 1])
}

#[test]
fn a_quarter_never_enters_the_series_and_is_not_a_year() {
    let (rows, quarter) = with_a_quarter_in_place_of(2021);
    let preset = handed(rows.clone(), &Settings::preset());
    assert_eq!(
        outcome_at(&preset, &calendar(2024)),
        Some(no_year_at_each_of(2)),
        "the reads of 2021 and 2020"
    );
    assert_eq!(outcome_at(&preset, &quarter), Some(declined("not_a_year")));

    let six = handed(rows, &base_years(6));
    assert_eq!(
        outcome_at(&six, &calendar(2024)),
        Some(no_year_at_each_of(3)),
        "the reads of 2021, 2020 and 2019"
    );
    assert_eq!(outcome_at(&six, &quarter), Some(declined("not_a_year")));

    let (rows, quarter) = with_a_quarter_in_place_of(2022);
    let preset = handed(rows, &Settings::preset());
    assert_eq!(
        outcome_at(&preset, &calendar(2024)),
        Some(no_year_at_each_of(3)),
        "the reads of 2022, 2021 and 2020"
    );
    assert_eq!(outcome_at(&preset, &quarter), Some(declined("not_a_year")));
}

#[test]
fn a_quarter_whose_figure_is_unknown_gives_not_a_year_alone() {
    let quarter = duration("2024-10-01", "2024-12-31");
    let rows: Vec<Row> = preset_row()
        .into_iter()
        .chain([row(quarter.clone(), unknown())])
        .collect();
    assert_eq!(
        valued(rows, &quarter, &Settings::preset()),
        declined("not_a_year")
    );
}

#[test]
fn the_widest_window_gives_one_no_period_for_each_read_beyond_the_chain() {
    let rows = preset_row();
    let found = rows.len();
    let Outcome::Absent { reasons } = valued(rows, &calendar(2024), &base_years(u16::MAX)) else {
        panic!("a window past the history has no value");
    };
    assert_eq!(reasons.each().count(), usize::from(u16::MAX) - found);
    let beyond = no_year_before(2024);
    assert!(reasons.each().all(|reason| *reason == beyond));
}

#[test]
fn a_filer_of_each_kind_is_valued_from_the_same_row() {
    for kind in [
        Kind::Bank,
        Kind::Insurer,
        Kind::Reit,
        Kind::InvestmentCompany,
    ] {
        assert!(
            Concept::ShortTermInvestments
                .definition()
                .applies_to
                .excluding(kind)
                .is_some(),
            "{kind:?}"
        );
        let rows: Vec<Row> = preset_row()
            .into_iter()
            .map(|stated| {
                support::row_at(
                    stated.period().clone(),
                    std::array::from_fn(|at| {
                        let concept = Concept::ALL[at];
                        match concept.definition().applies_to.excluding(kind) {
                            Some(excluded) => Resolution::NotApplicable { excluded },
                            None => stated.of(concept).clone(),
                        }
                    }),
                )
            })
            .collect();
        assert_eq!(at_2024(rows), figure("51"), "{kind:?}");
    }
}

#[test]
fn a_year_whose_start_is_outside_the_grammar_gives_start_not_a_date_alone() {
    let period = duration("2024-1-01", "2024-12-31");
    assert_eq!(
        valued(
            vec![row(period.clone(), unknown())],
            &period,
            &Settings::preset()
        ),
        declined("start_not_a_date")
    );
}

#[test]
fn the_value_is_stated_at_every_duration_and_at_no_instant() {
    let instant = Period::Instant {
        at: "2024-12-31".into(),
    };
    let rows: Vec<Row> = preset_row()
        .into_iter()
        .chain([row(instant.clone(), value("0.25"))])
        .collect();
    let hand_over = handed(rows, &Settings::preset());
    assert_eq!(outcome_at(&hand_over, &instant), None);
    for year in 2020..=2024 {
        assert!(outcome_at(&hand_over, &calendar(year)).is_some(), "{year}");
    }
}

#[test]
fn adding_the_value_adds_no_setting_and_keeps_the_version() {
    let premises = handed(preset_row(), &Settings::preset()).premises().clone();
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
fn each_thing_said_to_make_the_figure_higher_does_and_its_opposite_lowers_it() {
    let of = |rows, settings: &Settings| amount(valued(rows, &calendar(2024), settings));
    let base = of(preset_row(), &Settings::preset());
    assert!(of(years(["4"; 5]), &Settings::preset()) > base);
    assert!(of(years(["2"; 5]), &Settings::preset()) < base);
    let growing = |rate| growth_rate(Settings::preset(), rate);
    assert!(of(preset_row(), &growing("0.03")) > base);
    assert!(of(preset_row(), &growing("0.01")) < base);
    let requiring = |rate| {
        Settings::preset()
            .with_dividend_discount_required_return(rate)
            .expect("a rate above zero")
    };
    assert!(of(preset_row(), &requiring("0.07")) > base);
    assert!(of(preset_row(), &requiring("0.09")) < base);
}

#[test]
fn the_figure_grows_without_a_limit_as_growth_nears_the_required_return() {
    let mut before = 51.0;
    for rate in ["0.07", "0.079", "0.0801", "0.08019"] {
        let settings = growth_rate(Settings::preset(), rate);
        let found = amount(valued(preset_row(), &calendar(2024), &settings));
        assert!(found > 5.0 * before, "{rate}: {found} after {before}");
        before = found;
    }
}

/// A dividend of 1 each year from 2012, and one of 6 in 2018: raised in each
/// year whose average holds it, and in none before or after.
#[test]
fn a_special_dividend_raises_the_figure_in_every_year_whose_average_holds_it() {
    let paying = |special: &str| {
        let rows = (2012..=2024)
            .map(|year| row(calendar(year), value("1")))
            .collect();
        handed(with(rows, 2018, value(special)), &Settings::preset())
    };
    let (plain, raised) = (paying("1"), paying("6"));
    for year in 2016..=2024 {
        let of = |hand_over| {
            amount(outcome_at(hand_over, &calendar(year)).expect("stated at a duration"))
        };
        if (2018..=2022).contains(&year) {
            assert!(of(&raised) > of(&plain), "{year}");
        } else {
            assert!(of(&raised) == of(&plain), "{year}");
        }
    }
}

#[test]
fn a_year_with_no_dividend_among_those_averaged_lowers_the_figure() {
    let whole = amount(at_2024(preset_row()));
    let one_missed = amount(at_2024(with(preset_row(), 2022, value("0"))));
    assert!(one_missed < whole);
}

/// The preset row's latest dividend is its highest, and the average is below
/// it.
#[test]
fn a_dividend_raised_each_year_reads_below_its_latest_one_held_steady() {
    assert!(amount(at_2024(preset_row())) < amount(at_2024(years(["3.21"; 5]))));
}

/// Two shares for one in 2022 halve the dividend of one share and change
/// nothing of what an owner is paid.
#[test]
fn a_split_inside_the_years_averaged_reads_too_high() {
    let as_declared = amount(at_2024(years(["1", "1", "1", "2", "2"])));
    let on_the_shares_of_the_last_year = amount(at_2024(years(["1"; 5])));
    assert!(as_declared > on_the_shares_of_the_last_year);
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

/// How the chapter is cited, up to the number of a page.
const CHAPTER: &str = "Damodaran, A., Investment Valuation, 2nd ed., John Wiley and Sons, 2002, \
                       chapter 13, \"Dividend Discount Models\", the author's own copy, \
                       https://pages.stern.nyu.edu/~adamodar/pdfiles/valn2ed/ch13.pdf, 37 pages, \
                       sha256 bf8fbef1797f91f8a8cc24aeb4de12ca0d7e746d7257c946e6e3a37189ef98c1, \
                       page ";

#[test]
fn the_example_shows_the_figure_analyze_gives_at_the_presets_it_names() {
    let figure = as_shown(at_2024(years(["3.01"; 5])));
    let [_, measures, ..] = six();
    let expected = format!(
        "declared a dividend of $3.01 a share in every year averaged. At the settings the tool \
         starts with, its value per share is ${figure}. Those settings are an average over 5 \
         years, growth of 0.02 a year and a required return of 0.0802 a year."
    );
    assert!(measures.contains(&expected), "{measures}");
}

#[test]
fn a_high_and_a_low_figure_are_an_estimate_and_how_to_read_one_is_not_known() {
    let [name, measures, high, low, ..] = six();
    assert_eq!(name, "Dividend discount value per share");
    let estimate = "It is an estimate under the rates chosen in the settings, and not a price the \
                    share will reach.";
    for part in [&measures, &high, &low] {
        assert!(part.contains(estimate), "{part}");
    }
    assert!(high.contains("the tool does not know how to read a high figure"));
    assert!(low.contains("the tool does not know how to read a low figure"));
}

/// Each passage of the chapter a reader is shown, with the page it was read
/// on.
#[test]
fn each_passage_is_cited_to_the_page_it_stands_on() {
    let parts = six().concat();
    for (words, page) in [
        (
            "relates the value of a stock to its expected dividends in the next time period, the \
             cost of equity and the expected growth rate in dividends",
            "2",
        ),
        ("extremely sensitive to the inputs for the growth rate", "3"),
        (
            "is best suited for firms growing at a rate comparable to or lower than the nominal \
             growth in the economy and which have well established dividend payout policies that \
             they intend to continue into the future",
            "4",
        ),
        (
            "will under estimate the value of the stock in firms that consistently pay out less \
             than they can afford and accumulate cash in the process",
            "5",
        ),
    ] {
        let cited = format!("\"{words}\" ({CHAPTER}{page})");
        assert!(parts.contains(&cited), "{cited}");
    }
    let (_, survey) = parts
        .split_once("\"can generate value estimates that are too optimistic\" (")
        .expect("the survey's passage");
    let (cited, _) = survey.split_once(')').expect("the citation ends");
    assert!(
        cited.contains("A Survey of the Theory and Evidence"),
        "{cited}"
    );
    assert!(cited.ends_with(" page 14"), "{cited}");
}

#[test]
fn the_condition_of_the_two_rates_is_said_to_be_of_the_settings() {
    assert_eq!(
        asking(NOT_ABOVE),
        [NAME, "dividend_discount_margin_of_safety"]
    );
    let [said, account] = condition(NOT_ABOVE);
    assert_eq!(
        said,
        "The required return is not above the growth rate set for the dividend."
    );
    assert!(account.starts_with("Both rates are settings, so this says nothing of the company."));
    for (words, page) in [
        (
            "as the growth rate converges on the discount rate, the value goes to infinity",
            "3",
        ),
        ("the value per share becomes negative", "4"),
    ] {
        let cited = format!("\"{words}\" ({CHAPTER}{page})");
        assert!(account.contains(&cited), "{cited}");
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
                ("dividends", Term("dividend")),
                ("declared", Term("declared")),
                ("common share", Term("common")),
                (
                    "return",
                    ExplainedBy::Setting("dividend_discount_required_return"),
                ),
                ("share", Term("share")),
                ("a fraction of 1", Term("fraction_of_one")),
            ],
            &[
                ("dividend", Term("dividend")),
                (
                    "required return",
                    ExplainedBy::Setting("dividend_discount_required_return"),
                ),
                ("share", Term("share")),
            ],
            &[
                ("dividend", Term("dividend")),
                (
                    "required return",
                    ExplainedBy::Setting("dividend_discount_required_return"),
                ),
                ("share", Term("share")),
            ],
            &[
                ("valuing", Term("valuation")),
                ("share", Term("share")),
                (PASSAGE, Term("assumed_growth_rate")),
                (
                    "required return",
                    ExplainedBy::Setting("dividend_discount_required_return"),
                ),
                (PASSAGE, Term("nominal")),
                (PASSAGE, Term("dividend")),
                (PASSAGE, Term("payout")),
                (PASSAGE, Term("stock")),
                (PASSAGE, Term("estimate_of_value")),
                ("buying back shares", Term("buying_back_shares")),
                ("raises", Term("raise")),
                ("special dividend", Term("special_dividend")),
                ("split", Term("split")),
                ("market", Term("market")),
                ("investment company", Term("investment_company")),
                ("quarter", Term("quarter")),
                ("declared", Term("declared")),
                ("currency", Term("currency")),
                ("share price", Term("share_price")),
            ],
            &[
                ("Valuation", Term("valuation")),
                ("dividend discount models", Term("dividend_discount")),
                (PASSAGE, Term("stock")),
                (PASSAGE, Term("dividend")),
                (PASSAGE, Term("cost_of_equity")),
                (PASSAGE, Term("assumed_growth_rate")),
                (
                    "return",
                    ExplainedBy::Setting("dividend_discount_required_return"),
                ),
                ("share", Term("share")),
            ],
        ],
        &[
            Term("share"),
            Term("dividend"),
            Term("declared"),
            Term("common"),
            ExplainedBy::Setting("dividend_discount_required_return"),
            Term("fraction_of_one"),
            Term("valuation"),
            Term("assumed_growth_rate"),
            Term("nominal"),
            Term("payout"),
            Term("stock"),
            Term("estimate_of_value"),
            Term("buying_back_shares"),
            Term("raise"),
            Term("special_dividend"),
            Term("split"),
            Term("market"),
            Term("investment_company"),
            Term("quarter"),
            Term("currency"),
            Term("share_price"),
            Term("dividend_discount"),
            Term("cost_of_equity"),
            Term("mean"),
            Term("regular"),
        ],
    );
}

#[test]
fn the_condition_of_the_two_rates_names_each_term_it_uses() {
    a_condition_names_its_terms(
        NOT_ABOVE,
        [
            &[
                (
                    "required return",
                    ExplainedBy::Setting("dividend_discount_required_return"),
                ),
                ("growth rate", Term("assumed_growth_rate")),
                ("dividend", Term("dividend")),
            ],
            &[
                ("dividend", Term("dividend")),
                (
                    "required return",
                    ExplainedBy::Setting("dividend_discount_required_return"),
                ),
                (PASSAGE, Term("assumed_growth_rate")),
                (PASSAGE, Term("share")),
            ],
        ],
        &[
            ExplainedBy::Setting("dividend_discount_required_return"),
            Term("assumed_growth_rate"),
            Term("dividend"),
            Term("share"),
        ],
    );
}
