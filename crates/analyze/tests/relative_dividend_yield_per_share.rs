//! Relative yield as a caller reaches it: a history and a crossing in, and at
//! each year the dividend yield over the mean of the filer's own yields at
//! the years before it; or the reasons it has none.
//!
//! The figures are the proof of `docs/adr/relative-dividend-yield.md`: its
//! worked history of six years and its worked crossing, under the preset and
//! computed at 2024, unless a test says otherwise.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{
    BasisUnproven, CoveredRange, HandOver, Names, NoPrice, Notes, Outcome, Prices, Reason, Reasons,
};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};
use vfi_contracts::fetch_analyze::{self, Answer, Crossing, SplitFactor, Splits};

const CIK: &str = "0000320193";

const NAME: &str = "relative_dividend_yield_per_share";

const YIELD: &str = "dividend_yield_per_share";

const DIVIDEND: Concept = Concept::DividendsDeclaredPerShare;

const NEGATIVE: &str = "negative_dividends_declared_per_share";

const NON_POSITIVE_CLOSE: &str = "non_positive_close";

const ZERO_PAST_YEAR: &str = "zero_past_year_dividends_declared_per_share";

const NOT_A_DECIMAL: &str = "input_not_a_decimal";

const VALUATION: &str = "2025-06-30";

/// Each year with its dividend, its end, the date the close at its end
/// traded, and that close.
const WORKED: [(u16, &str, &str, &str, &str); 6] = [
    (2024, "1.5", "2024-12-31", "2024-12-31", "75"),
    (2023, "1.2", "2023-12-31", "2023-12-29", "60"),
    (2022, "1.25", "2022-12-31", "2022-12-30", "50"),
    (2021, "1", "2021-12-31", "2021-12-31", "50"),
    (2020, "0.6", "2020-12-31", "2020-12-31", "40"),
    (2019, "0.8", "2019-12-31", "2019-12-31", "40"),
];

fn duration(start: &str, end: &str) -> Period {
    Period::Duration {
        start: start.into(),
        end: end.into(),
    }
}

fn year(year: u16) -> Period {
    duration(&format!("{year}-01-01"), &format!("{year}-12-31"))
}

fn quarter() -> Period {
    duration("2024-10-01", "2024-12-31")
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

/// A row at `period` with `dividends_declared_per_share` as `dividend`,
/// `dividends_paid` 300, and every other concept a value the metric does not
/// read.
fn row(period: Period, dividend: Resolution) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| match Concept::ALL[at] {
            DIVIDEND => dividend.clone(),
            Concept::DividendsPaid => value("300"),
            _ => value("7"),
        }),
    )
}

/// The worked history with the dividend of each year `restated` names as it
/// says.
fn restating(restated: &[(u16, Resolution)]) -> Vec<Row> {
    WORKED
        .iter()
        .map(|(at, dividend, ..)| {
            let dividend = restated
                .iter()
                .find(|(year, _)| year == at)
                .map_or_else(|| value(dividend), |(_, restated)| restated.clone());
            row(year(*at), dividend)
        })
        .collect()
}

/// The worked history with each year `restated` names declaring the amount
/// beside it.
fn declaring(restated: &[(u16, &str)]) -> Vec<Row> {
    let restated: Vec<(u16, Resolution)> = restated
        .iter()
        .map(|(year, amount)| (*year, value(amount)))
        .collect();
    restating(&restated)
}

fn worked() -> Vec<Row> {
    restating(&[])
}

/// The worked history without 2021.
fn without_2021() -> Vec<Row> {
    worked()
        .into_iter()
        .filter(|row| *row.period() != year(2021))
        .collect()
}

fn answered(asked: &str, traded: &str, close: &str) -> Answer {
    Answer::Price {
        date_asked: asked.into(),
        trading_date: traded.into(),
        close: close.into(),
        retrieved_from: "https://example.invalid/prices".into(),
    }
}

fn absence(date: &str) -> Answer {
    Answer::Absence {
        date_asked: date.into(),
        reason: fetch_analyze::Reason::NoClose {},
    }
}

fn split(date: &str) -> SplitFactor {
    SplitFactor {
        date: date.into(),
        factor: "4.0".into(),
    }
}

fn listed(dates: &[&str]) -> Splits {
    Splits::Listed {
        factors: dates.iter().map(|date| split(date)).collect(),
    }
}

fn crossing(valuation: Answer, earlier: Vec<Answer>) -> Crossing {
    Crossing {
        cik: CIK.into(),
        ticker: "VFI".into(),
        at_valuation_date: valuation,
        at_earlier_dates: earlier,
        splits: listed(&[]),
        close_currency: support::close_currency(),
    }
}

/// The valuation date answered with `close`, traded that day.
fn valued_at(close: &str) -> Answer {
    answered(VALUATION, VALUATION, close)
}

/// The worked crossing's answer at each of the first `ends` year ends, the
/// latest first.
fn year_ends(ends: usize) -> Vec<Answer> {
    WORKED[..ends]
        .iter()
        .map(|(_, _, end, traded, close)| answered(end, traded, close))
        .collect()
}

/// The record's worked crossing.
fn prices() -> Crossing {
    crossing(valued_at("60"), year_ends(WORKED.len()))
}

fn with_splits(splits: Splits) -> Crossing {
    Crossing { splits, ..prices() }
}

/// The worked crossing with 2021-12-31 answered as `answer`.
fn at_2021(answer: Answer) -> Crossing {
    let earlier = prices()
        .at_earlier_dates
        .into_iter()
        .map(|worked| {
            if worked.date_asked() == "2021-12-31" {
                answer.clone()
            } else {
                worked
            }
        })
        .collect();
    crossing(valued_at("60"), earlier)
}

fn years(years: u16) -> Settings {
    Settings::preset()
        .with_relative_dividend_yield_years(years)
        .expect("a positive integer is admitted")
}

fn handed(rows: Vec<Row>, settings: &Settings, prices: Option<Crossing>) -> HandOver {
    analyze(History::of(CIK.into(), rows), prices, settings)
        .expect("every crossing here names the history's filer")
}

/// The outcome of the metric named `name` at `period`, or none where the
/// results there do not hold it.
fn outcome_of(hand_over: &HandOver, name: &str, period: &Period) -> Option<Outcome> {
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

fn relative_under(rows: Vec<Row>, prices: Option<Crossing>, settings: &Settings) -> Outcome {
    outcome_of(&handed(rows, settings, prices), NAME, &year(2024))
        .expect("the metric is stated at every duration")
}

/// Relative yield at 2024, under the preset.
fn relative(rows: Vec<Row>, prices: Option<Crossing>) -> Outcome {
    relative_under(rows, prices, &Settings::preset())
}

fn figure(characters: &str) -> Outcome {
    Outcome::Value {
        figure: characters.into(),
        notes: Notes::none(),
    }
}

fn absent(reasons: Vec<Reason>) -> Outcome {
    let mut reasons = reasons.into_iter();
    let first = reasons.next().expect("an absence has a reason");
    Outcome::Absent {
        reasons: Reasons::of(first, reasons.collect()),
    }
}

/// What each reason `outcome` is absent for names, in order.
fn names(outcome: &Outcome) -> Vec<Names> {
    let Outcome::Absent { reasons } = outcome else {
        panic!("the metric is absent, and gave {outcome:?}");
    };
    reasons
        .each()
        .map(|reason| reason.names().clone())
        .collect()
}

fn condition(condition: &str) -> Reason {
    Reason::declined(condition.into())
}

fn declined(name: &str) -> Outcome {
    absent(vec![condition(name)])
}

fn not_asked() -> Reason {
    Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked")
}

fn no_year_before_2024() -> Reason {
    Reason::no_period(year(2024), "preceding_year".into())
}

/// The dividend of `rows` is `Unknown` at the year `at`.
fn silent(rows: &[Row], at: u16) -> Reason {
    let row = rows
        .iter()
        .find(|row| *row.period() == year(at))
        .expect("the history holds the year");
    Reason::input_unknown(row, DIVIDEND).expect("the dividend is Unknown at the year")
}

fn date_not_asked(date: &str) -> Names {
    Names::NoPrice {
        no_price: NoPrice::DateNotAsked { date: date.into() },
    }
}

/// Every past year end of the window, the latest first, as not asked.
fn no_past_end_asked() -> Vec<Names> {
    WORKED[1..]
        .iter()
        .map(|(_, _, end, ..)| date_not_asked(end))
        .collect()
}

/// The prices carried all trade on `day`, which does not reach from
/// `period_end` to it.
fn one_day_does_not_cover(day: &str, period_end: &str) -> Names {
    Names::BasisUnproven {
        basis_unproven: BasisUnproven::NotCovered {
            covered_range: CoveredRange {
                from: day.into(),
                through: day.into(),
            },
            period_end: period_end.into(),
            trading_date: day.into(),
        },
    }
}

fn split_within(date: &str, period_end: &str, trading_date: &str) -> Names {
    Names::BasisUnproven {
        basis_unproven: BasisUnproven::SplitWithin {
            split: split(date),
            period_end: period_end.into(),
            trading_date: trading_date.into(),
        },
    }
}

/// 1.5 ÷ 60 is 0.025. The past yields, 0.02, 0.025, 0.02, 0.015 and 0.02, sum
/// to 0.1 and their mean is 0.02. Over the 75 at the year's own end the
/// figure would be `1`, and over the valuation date's 60 the past dividends
/// would average 0.97 and the figure would be 1.5 ÷ 0.97.
#[test]
fn the_current_yield_over_the_mean_of_the_past_yields_is_one_and_a_quarter() {
    assert_eq!(relative(worked(), Some(prices())), figure("1.25"));
}

/// 2 ÷ 60 is one thirtieth, and over 0.02 it is five thirds.
#[test]
fn a_quotient_that_does_not_terminate_is_written_to_the_one_precision() {
    assert_eq!(
        relative(declaring(&[(2024, "2")]), Some(prices())),
        figure(&format!("1.{}7", "6".repeat(32)))
    );
}

/// The mean of 0.02 and 0.025 is 0.0225, and 0.025 over it is ten ninths.
#[test]
fn the_setting_is_how_many_years_are_averaged() {
    assert_eq!(
        relative_under(worked(), Some(prices()), &years(2)),
        figure(&format!("1.{}", "1".repeat(33)))
    );
}

/// 0.025 ÷ 0.02, the year before's yield alone.
#[test]
fn a_year_the_setting_does_not_reach_gives_no_reason() {
    let two_ends = crossing(valued_at("60"), year_ends(2));
    assert_eq!(
        relative_under(worked(), Some(two_ends), &years(1)),
        figure("1.25")
    );
}

#[test]
fn the_largest_window_the_setting_holds_is_read_and_never_shortened() {
    assert_eq!(
        relative_under(worked(), Some(prices()), &years(u16::MAX)),
        absent(vec![no_year_before_2024(); usize::from(u16::MAX) - 5])
    );
}

#[test]
fn the_premises_record_the_value_used() {
    for (settings, used) in [(Settings::preset(), "5"), (years(2), "2")] {
        let hand_over = handed(worked(), &settings, Some(prices()));
        let recorded = hand_over
            .premises()
            .settings()
            .iter()
            .find(|setting| &*setting.name == "relative_dividend_yield_years")
            .expect("the setting is recorded");
        assert_eq!(&*recorded.value, used);
    }
}

#[test]
fn the_earlier_answers_in_another_order_give_the_same_figure() {
    let mut reversed = prices();
    reversed.at_earlier_dates.reverse();
    assert_eq!(relative(worked(), Some(reversed)), figure("1.25"));
}

#[test]
fn a_past_period_end_not_asked_is_named_alone() {
    let mut unasked = prices();
    unasked
        .at_earlier_dates
        .retain(|answer| answer.date_asked() != "2021-12-31");
    assert_eq!(
        names(&relative(worked(), Some(unasked))),
        [date_not_asked("2021-12-31")]
    );
}

/// The answer asked 2021-12-30 carries the close the one asked 2021-12-31
/// does, and would give `1.25`.
#[test]
fn a_close_asked_the_day_before_a_past_period_end_is_never_read_for_it() {
    let near = at_2021(answered("2021-12-30", "2021-12-30", "50"));
    assert_eq!(
        names(&relative(worked(), Some(near))),
        [date_not_asked("2021-12-31")]
    );
}

#[test]
fn the_share_basis_records_preset_crossing_names_each_past_period_end_in_series_order() {
    let preset = crossing(valued_at("60"), year_ends(1));
    assert_eq!(
        names(&relative(worked(), Some(preset))),
        no_past_end_asked()
    );
}

#[test]
fn the_valuation_date_alone_is_not_covered_and_then_each_past_period_end_not_asked() {
    let alone = crossing(valued_at("60"), Vec::new());
    let expected: Vec<Names> = [one_day_does_not_cover(VALUATION, "2024-12-31")]
        .into_iter()
        .chain(no_past_end_asked())
        .collect();
    assert_eq!(names(&relative(worked(), Some(alone))), expected);
}

#[test]
fn a_past_period_end_answered_with_an_absence_is_answered_absent_alone() {
    assert_eq!(
        names(&relative(worked(), Some(at_2021(absence("2021-12-31"))))),
        [Names::NoPrice {
            no_price: NoPrice::AnsweredAbsent {
                date_asked: "2021-12-31".into()
            }
        }]
    );
}

#[test]
fn no_crossing_is_not_asked_for_each_close_read() {
    assert_eq!(relative(worked(), None), absent(vec![not_asked(); 6]));
}

/// `1.25` would set three dividends over closes on another basis.
#[test]
fn a_split_inside_the_window_is_split_within_for_each_pair_before_it() {
    let date = "2022-06-01";
    assert_eq!(
        names(&relative(worked(), Some(with_splits(listed(&[date]))))),
        [
            split_within(date, "2021-12-31", "2021-12-31"),
            split_within(date, "2020-12-31", "2020-12-31"),
            split_within(date, "2019-12-31", "2019-12-31"),
        ]
    );
}

#[test]
fn a_split_dated_the_earliest_past_period_end_is_split_within_and_the_day_before_is_not() {
    let that_day = with_splits(listed(&["2019-12-31"]));
    assert_eq!(
        names(&relative(worked(), Some(that_day))),
        [split_within("2019-12-31", "2019-12-31", "2019-12-31")]
    );

    let the_day_before = with_splits(listed(&["2019-12-30"]));
    assert_eq!(relative(worked(), Some(the_day_before)), figure("1.25"));
}

#[test]
fn a_split_after_every_year_is_split_within_for_every_pair_the_current_first() {
    let date = "2025-03-14";
    assert_eq!(
        names(&relative(worked(), Some(with_splits(listed(&[date]))))),
        [
            split_within(date, "2024-12-31", VALUATION),
            split_within(date, "2023-12-31", "2023-12-29"),
            split_within(date, "2022-12-31", "2022-12-30"),
            split_within(date, "2021-12-31", "2021-12-31"),
            split_within(date, "2020-12-31", "2020-12-31"),
            split_within(date, "2019-12-31", "2019-12-31"),
        ]
    );
}

#[test]
fn the_split_list_absent_is_splits_absent_for_every_pair() {
    let unlisted = with_splits(Splits::Absence {
        reason: fetch_analyze::Reason::NoKey {},
    });
    let splits_absent = Reason::splits_absent(&unlisted).expect("the split list is an absence");
    assert_eq!(
        relative(worked(), Some(unlisted)),
        absent(vec![splits_absent; 6])
    );
}

/// The rule's second clause reads every price's trading date, whichever pair
/// it is asked for.
#[test]
fn one_trading_date_outside_the_grammar_declines_every_pair() {
    let unreadable = at_2021(answered("2021-12-31", "2021-12-3", "50"));
    assert_eq!(
        relative(worked(), Some(unreadable)),
        absent(vec![condition("share_basis_date_not_a_date"); 6])
    );
}

#[test]
fn a_past_close_or_a_past_dividend_outside_the_decimal_grammar_declines_alone() {
    let unreadable = at_2021(answered("2021-12-31", "2021-12-31", "1e2"));
    assert_eq!(
        relative(worked(), Some(unreadable)),
        declined(NOT_A_DECIMAL)
    );
    assert_eq!(
        relative(declaring(&[(2021, "1e2")]), Some(prices())),
        declined(NOT_A_DECIMAL)
    );
}

/// Counted in the mean the zero would give 0.025 over 0.016, `1.5625`, and
/// left out of it 0.025 over 0.02, `1.25`.
#[test]
fn a_past_year_that_declared_nothing_declines_and_is_never_averaged_in_or_left_out() {
    assert_eq!(
        relative(declaring(&[(2021, "0")]), Some(prices())),
        declined(ZERO_PAST_YEAR)
    );
}

#[test]
fn every_past_year_declaring_nothing_declines_and_is_divided_by_no_zero_mean() {
    let nothing = declaring(&[2023, 2022, 2021, 2020, 2019].map(|year| (year, "0")));
    assert_eq!(relative(nothing, Some(prices())), declined(ZERO_PAST_YEAR));
}

#[test]
fn a_negative_dividend_at_any_year_read_declines() {
    for restated in [(2021, "-1"), (2024, "-1.5")] {
        assert_eq!(
            relative(declaring(&[restated]), Some(prices())),
            declined(NEGATIVE),
            "{restated:?}"
        );
    }
}

#[test]
fn a_close_of_zero_at_any_date_read_declines() {
    for crossing in [
        at_2021(answered("2021-12-31", "2021-12-31", "0")),
        crossing(valued_at("0"), year_ends(6)),
    ] {
        assert_eq!(
            relative(worked(), Some(crossing)),
            declined(NON_POSITIVE_CLOSE)
        );
    }
}

/// The close at the year's own end enters no figure, so a zero there is no
/// condition either.
#[test]
fn a_close_of_zero_at_the_years_own_end_is_no_condition() {
    let mut earlier = year_ends(6);
    earlier[0] = answered("2024-12-31", "2024-12-31", "0");
    assert_eq!(
        relative(worked(), Some(crossing(valued_at("60"), earlier))),
        figure("1.25")
    );
}

#[test]
fn a_year_declaring_nothing_after_paying_years_is_zero() {
    assert_eq!(
        relative(declaring(&[(2024, "0")]), Some(prices())),
        figure("0")
    );
}

#[test]
fn the_first_condition_that_holds_in_formula_order_is_the_one_reason() {
    let no_close_in_2021 = || at_2021(answered("2021-12-31", "2021-12-31", "0"));
    let no_close_now = || crossing(valued_at("0"), year_ends(6));
    for (restated, prices, first) in [
        (vec![(2021, "-1")], no_close_now(), NON_POSITIVE_CLOSE),
        (vec![(2021, "0")], no_close_in_2021(), NON_POSITIVE_CLOSE),
        (vec![(2021, "-1")], no_close_in_2021(), NEGATIVE),
        (vec![(2023, "0"), (2021, "-1")], prices(), NEGATIVE),
        (vec![(2024, "0"), (2021, "0")], prices(), ZERO_PAST_YEAR),
    ] {
        assert_eq!(
            relative(declaring(&restated), Some(prices)),
            declined(first),
            "{restated:?}"
        );
    }
}

/// The yield at the same row asks its condition, having read every figure it
/// reads.
#[test]
fn no_condition_is_asked_unless_every_read_gave_a_number() {
    let rows = restating(&[(2024, value("-1.5")), (2022, unknown())]);
    let hand_over = handed(rows.clone(), &Settings::preset(), Some(prices()));
    assert_eq!(
        outcome_of(&hand_over, NAME, &year(2024)),
        Some(absent(vec![silent(&rows, 2022)]))
    );
    assert_eq!(
        outcome_of(&hand_over, YIELD, &year(2024)),
        Some(declined(NEGATIVE))
    );
}

/// The worked crossing answers the dates the missing years end at, and no
/// price reason stands for them.
#[test]
fn a_gap_and_a_short_history_give_one_no_period_for_each_year_not_found() {
    let short: Vec<Row> = worked().into_iter().take(3).collect();
    for rows in [without_2021(), short] {
        assert_eq!(
            relative(rows, Some(prices())),
            absent(vec![no_year_before_2024(); 3])
        );
    }
}

/// 300 of dividends paid stands in the same row, and over the 7 shares beside
/// it would give a figure.
#[test]
fn an_unknown_past_dividend_is_input_unknown_alone_and_is_never_formed_from_dividends_paid() {
    let rows = restating(&[(2022, unknown())]);
    assert_eq!(rows[2].of(Concept::DividendsPaid), &value("300"));
    let expected = absent(vec![silent(&rows, 2022)]);
    assert_eq!(relative(rows, Some(prices())), expected);
}

#[test]
fn a_filer_of_each_kind_has_the_same_figure() {
    assert_eq!(Kind::ALL.len(), 5);
    for kind in Kind::ALL.iter().copied() {
        let rows = worked()
            .into_iter()
            .map(|stated| {
                Row::at(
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
        assert_eq!(relative(rows, Some(prices())), figure("1.25"), "{kind:?}");
    }
}

#[test]
fn a_quarter_gives_not_a_year_alone_and_an_instant_carries_no_relative_yield() {
    let instant = Period::Instant {
        at: "2024-12-31".into(),
    };
    let rows = worked()
        .into_iter()
        .chain([
            row(quarter(), unknown()),
            row(instant.clone(), value("1.5")),
        ])
        .collect();
    let hand_over = handed(rows, &Settings::preset(), None);
    assert_eq!(
        outcome_of(&hand_over, NAME, &quarter()),
        Some(declined("not_a_year"))
    );
    assert_eq!(outcome_of(&hand_over, NAME, &instant), None);
}

#[test]
fn each_years_read_comes_before_its_price_read_and_each_year_before_the_next() {
    let rows = restating(&[(2024, unknown()), (2022, value("1e2"))]);
    let expected = absent(vec![
        silent(&rows, 2024),
        not_asked(),
        not_asked(),
        condition(NOT_A_DECIMAL),
        not_asked(),
        not_asked(),
        not_asked(),
        not_asked(),
    ]);
    assert_eq!(relative(rows, None), expected);
}

#[test]
fn no_price_is_read_at_a_year_that_was_not_found() {
    assert_eq!(
        relative(without_2021(), None),
        absent(vec![
            not_asked(),
            not_asked(),
            not_asked(),
            no_year_before_2024(),
            no_year_before_2024(),
            no_year_before_2024(),
        ])
    );
}

/// The crossing holds an answer for 2021-12-31, the valuation date's, so the
/// past pair reads it and only the current pair has a reason.
#[test]
fn a_past_period_end_that_is_the_valuation_date_is_never_date_not_asked() {
    let valued_at_the_end = crossing(answered("2021-12-31", "2021-12-31", "50"), Vec::new());
    let hand_over = handed(worked(), &years(1), Some(valued_at_the_end));
    let outcome = outcome_of(&hand_over, NAME, &year(2022)).expect("2022 is a duration");
    assert_eq!(
        names(&outcome),
        [one_day_does_not_cover("2021-12-31", "2022-12-31")]
    );
}

#[test]
fn the_yield_beside_it_is_what_it_was() {
    let hand_over = handed(worked(), &Settings::preset(), Some(prices()));
    for (at, expected) in [(2024, "0.025"), (2023, "0.02")] {
        assert_eq!(
            outcome_of(&hand_over, YIELD, &year(at)),
            Some(figure(expected)),
            "{at}"
        );
    }

    for past in ["1", "0", "-1"] {
        let rows = declaring(&[(2024, "-1.5"), (2021, past)]);
        assert_eq!(
            outcome_of(
                &handed(rows, &Settings::preset(), Some(prices())),
                YIELD,
                &year(2024)
            ),
            Some(declined(NEGATIVE)),
            "{past}"
        );
    }
}

#[test]
fn adding_relative_yield_adds_no_setting_and_keeps_the_version() {
    let premises = handed(worked(), &Settings::preset(), Some(prices()))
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

/// The six parts of the metric named `name`, in the order a reader is shown
/// them.
fn parts(name: &str) -> [Words; 6] {
    let metric = catalogue()
        .metrics
        .into_iter()
        .find(|metric| metric.name == name)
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

/// Whether `words` hold the publisher's caution, as its own words and never
/// as the tool's.
fn cautions(words: &Words) -> bool {
    let Words::Written(runs) = words else {
        return false;
    };
    runs.iter().any(|run| {
        matches!(run, Run::Quoted { words, cited, .. }
            if words.starts_with("A yield that is unusually high may indicate")
                && cited.starts_with("Investment Quality Trends"))
    })
}

#[test]
fn every_part_of_relative_yield_is_written_and_its_source_says_whose_account_it_is() {
    let [.., source] = parts(NAME).map(|part| shown(&part).expect("the part is written"));
    assert!(
        source.contains("It is one publisher's account."),
        "{source}"
    );
}

#[test]
fn where_relative_yield_misleads_holds_the_publishers_caution_as_its_own_words() {
    let [.., misleads, _] = parts(NAME);
    assert!(cautions(&misleads), "{misleads:?}");
}

#[test]
fn a_past_year_that_declared_nothing_has_a_sentence_and_an_account_that_says_the_figure_is_blank() {
    let condition = catalogue()
        .conditions
        .into_iter()
        .find(|condition| condition.name == ZERO_PAST_YEAR)
        .expect("the catalogue holds the condition");
    assert!(shown(&condition.said).is_some());
    let account = condition
        .account
        .as_ref()
        .and_then(shown)
        .expect("the account is written");
    assert!(
        account.contains("the tool leaves the figure blank"),
        "{account}"
    );
}

/// The words say that every year averaged declared the same and ended at the
/// same price, so the rows here do.
#[test]
fn the_example_of_relative_yield_shows_the_figure_analyze_gives() {
    let past = [2023, 2022, 2021, 2020, 2019].map(|year| (year, "2"));
    let rows = declaring(&[&[(2024, "3")], &past[..]].concat());
    let ends = WORKED
        .iter()
        .map(|(_, _, end, ..)| answered(end, end, "50"))
        .collect();
    let figure = as_shown(relative(rows, Some(crossing(valued_at("60"), ends))));
    let [_, measures, ..] = parts(NAME);
    let measures = shown(&measures).expect("the part is written");
    let expected = format!(
        "a share price of $60 and declared $3 a share this year. In every year averaged it \
         declared $2 a share, and its share price ended the year at $50. Its relative dividend \
         yield is {figure}."
    );
    assert!(measures.ends_with(&expected), "{measures}");
}

/// The past yields' mean is 0.02, and 1.2 ÷ 60 is 0.02.
#[test]
fn the_figure_is_one_where_the_yield_equals_its_past_mean_and_moves_with_it_either_way() {
    for (dividend, expected) in [("1.2", "1"), ("1.5", "1.25"), ("0.6", "0.5")] {
        assert_eq!(
            relative(declaring(&[(2024, dividend)]), Some(prices())),
            figure(expected),
            "{dividend}"
        );
    }
}

/// 1.5 ÷ 30 is 0.05, over the mean of 0.02.
#[test]
fn a_lower_close_at_the_valuation_date_gives_a_higher_figure() {
    let halved = crossing(valued_at("30"), year_ends(WORKED.len()));
    assert_eq!(relative(worked(), Some(halved)), figure("2.5"));
}

/// 3 ÷ 60 is 0.05, over 0.02. And 6 ÷ 50 in 2021 is 0.12, which makes the
/// mean 0.04, under 0.025.
#[test]
fn a_larger_dividend_this_year_lifts_the_figure_and_one_in_a_year_averaged_lowers_it() {
    assert_eq!(
        relative(declaring(&[(2024, "3")]), Some(prices())),
        figure("2.5")
    );
    assert_eq!(
        relative(declaring(&[(2021, "6")]), Some(prices())),
        figure("0.625")
    );
}

/// 1.2 ÷ 30 is 0.04, over 2022's 0.025. At 2023's own close of 60 the figure
/// would be `0.8`.
#[test]
fn an_older_years_dividend_is_set_over_the_valuation_dates_close() {
    let halved = crossing(valued_at("30"), year_ends(WORKED.len()));
    let hand_over = handed(worked(), &years(1), Some(halved));
    assert_eq!(
        outcome_of(&hand_over, NAME, &year(2023)),
        Some(figure("1.6"))
    );
}

/// Without 2021 among the years averaged, the figure is the one of
/// `the_setting_is_how_many_years_are_averaged`.
#[test]
fn a_year_that_declared_nothing_outside_the_years_averaged_leaves_the_figure() {
    assert_eq!(
        relative_under(declaring(&[(2021, "0")]), Some(prices()), &years(2)),
        figure(&format!("1.{}", "1".repeat(33)))
    );
}

/// Where each source's words in `words` stand.
fn cited(words: &Words) -> Vec<String> {
    let Words::Written(runs) = words else {
        return Vec::new();
    };
    runs.iter()
        .filter_map(|run| match run {
            Run::Quoted { cited, .. } => Some(cited.to_string()),
            Run::Said(_) | Run::Term { .. } | Run::Place(_) => None,
        })
        .collect()
}

#[test]
fn the_setting_and_the_figure_cite_the_publishers_page_on_yields_alike() {
    let on_yields = |cited: Vec<String>| -> Vec<String> {
        cited
            .into_iter()
            .filter(|cited| cited.contains("dividends_yields.php"))
            .collect()
    };
    let of_the_figure = on_yields(parts(NAME).iter().flat_map(cited).collect());
    let setting = catalogue()
        .settings
        .into_iter()
        .find(|setting| &*setting.name == "relative_dividend_yield_years")
        .expect("the catalogue holds the setting");
    let of_the_setting = on_yields(cited(&setting.reason));
    let [once] = &of_the_setting[..] else {
        panic!("the setting's reason quotes the page once: {of_the_setting:?}");
    };
    assert!(!of_the_figure.is_empty());
    assert!(
        of_the_figure.iter().all(|cited| cited == once),
        "{of_the_figure:?}"
    );
}

#[test]
fn the_two_yields_cite_the_chapter_alike_but_for_the_page() {
    let but_for_the_page = |name: &str| -> Vec<String> {
        parts(name)
            .iter()
            .flat_map(cited)
            .filter(|cited| cited.contains("ch10.pdf"))
            .map(|cited| {
                let (chapter, page) = cited
                    .rsplit_once("printed page ")
                    .expect("a citation of the chapter names its printed page");
                assert!(page.parse::<u16>().is_ok(), "{page}");
                chapter.to_string()
            })
            .collect()
    };
    let (of_the_yield, of_relative_yield) = (but_for_the_page(YIELD), but_for_the_page(NAME));
    assert!(!of_the_yield.is_empty() && !of_relative_yield.is_empty());
    assert!(
        of_the_yield
            .iter()
            .chain(&of_relative_yield)
            .all(|chapter| *chapter == of_the_yield[0])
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
fn the_relative_yield_names_each_term_it_uses() {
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
            (
                "dividend yield",
                ExplainedBy::Metric("dividend_yield_per_share"),
            ),
            ("dividends", Term("dividend")),
            ("share", Term("share")),
            ("share's price", Term("share_price")),
            ("declared", Term("declared")),
        ],
        &[
            ("dividend", Term("dividend")),
            ("shares", Term("share")),
            ("yield", ExplainedBy::Metric("dividend_yield_per_share")),
            (PASSAGE, ExplainedBy::Metric("dividend_yield_per_share")),
            (PASSAGE, Term("undervalue_area")),
            ("share's price", Term("share_price")),
        ],
        &[
            ("dividend", Term("dividend")),
            ("shares", Term("share")),
            ("yield", ExplainedBy::Metric("dividend_yield_per_share")),
            (PASSAGE, ExplainedBy::Metric("dividend_yield_per_share")),
            (PASSAGE, Term("overvalue")),
            ("Overvalue", Term("overvalue")),
            ("share's price", Term("share_price")),
        ],
        &[
            ("share price", Term("share_price")),
            ("yield", ExplainedBy::Metric("dividend_yield_per_share")),
            ("dividend", Term("dividend")),
            ("cut", Term("cut")),
            (PASSAGE, ExplainedBy::Metric("dividend_yield_per_share")),
            ("special dividend", Term("special_dividend")),
            ("split", Term("split")),
            ("shares", Term("share")),
            ("declared", Term("declared")),
        ],
        &[
            ("dividend", Term("dividend")),
            ("shares", Term("share")),
            ("yield", ExplainedBy::Metric("dividend_yield_per_share")),
            (PASSAGE, ExplainedBy::Metric("dividend_yield_per_share")),
            (PASSAGE, Term("undervalue_area")),
            (PASSAGE, Term("market_cycle")),
            ("year's end", Term("year_end")),
            (PASSAGE, ExplainedBy::Metric("dividend_yield_per_share")),
            (PASSAGE, Term("dividend_per_share")),
            (PASSAGE, Term("share_price")),
            (PASSAGE, Term("stock")),
        ],
    ];
    for ((part, words), expected) in parts.into_iter().zip(expected) {
        assert_eq!(named(words), expected, "{part}");
    }
    assert_eq!(
        metric.terms_named,
        [
            ExplainedBy::Metric("dividend_yield_per_share"),
            Term("dividend"),
            Term("share"),
            Term("share_price"),
            Term("declared"),
            Term("undervalue_area"),
            Term("overvalue"),
            Term("cut"),
            Term("special_dividend"),
            Term("split"),
            Term("market_cycle"),
            Term("year_end"),
            Term("dividend_per_share"),
            Term("stock"),
            Term("common"),
            Term("regular"),
            Term("unadjusted_close"),
            Term("valuation_date"),
            Term("mean"),
            Term("filer"),
            Term("trading_day")
        ]
    );
}

#[test]
fn the_condition_on_a_past_year_names_each_term_it_uses() {
    let condition = catalogue()
        .conditions
        .into_iter()
        .find(|condition| condition.name == "zero_past_year_dividends_declared_per_share")
        .expect("the catalogue holds the condition");
    let account = condition.account.as_ref().expect("the account is written");
    let [said, told]: [&[(&str, ExplainedBy)]; 2] = [
        &[
            ("declared", Term("declared")),
            ("dividend", Term("dividend")),
        ],
        &[
            (
                "dividend yield",
                ExplainedBy::Metric("dividend_yield_per_share"),
            ),
            ("dividend", Term("dividend")),
            ("share's price", Term("share_price")),
            ("filings", Term("filing")),
        ],
    ];
    assert_eq!(named(&condition.said), said);
    assert_eq!(named(account), told, "its account");
    assert_eq!(
        condition.terms_named,
        [
            Term("declared"),
            Term("dividend"),
            ExplainedBy::Metric("dividend_yield_per_share"),
            Term("share_price"),
            Term("filing")
        ]
    );
}
