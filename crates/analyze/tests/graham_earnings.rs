//! Graham's earnings pair as a caller reaches it: a history, a crossing and a
//! yield in, and at each year the buying point and the close over it; or the
//! reasons each has none.
//!
//! The figures are the proof `docs/adr/graham-simple-criteria.md` gives its
//! second task: the year 2024 with diluted earnings per share of 2, beside
//! `docs/adr/share-basis-rule-dates.md`'s preset crossing with a close of 12,
//! computed at the year, unless a test says otherwise.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Prices, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Period, Resolution, Row, Rule, SetBy, SourceTag,
};
use vfi_contracts::fetch_analyze::{self, Answer, Crossing, SplitFactor, Splits};

const CIK: &str = "0000320193";

const POINT: &str = "graham_earnings_buying_point";

const RATIO: &str = "price_to_graham_earnings_buying_point";

const PRICE_TO_EARNINGS: &str = "price_to_earnings_per_share";

const PRICE_EARNINGS_RATIO: ExplainedBy = ExplainedBy::Metric(PRICE_TO_EARNINGS);

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

const EARNINGS: Concept = Concept::EarningsPerShareDiluted;

const E: &str = "2024-12-31";

const T: &str = "2025-06-30";

/// The yields the record's proof names, each limit and each meeting of a
/// limit with the doubling, and one far beyond each limit.
const YIELDS: [&str; 9] = [
    "0.0001", "0.04", "0.05", "0.0625", "0.07", "0.0714", "0.08", "0.1", "1",
];

fn duration(start: &str, end: &str) -> Period {
    Period::Duration {
        start: start.into(),
        end: end.into(),
    }
}

fn year() -> Period {
    duration("2024-01-01", E)
}

fn quarter() -> Period {
    duration("2024-10-01", E)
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

/// A row at `period` with `earnings_per_share_diluted` as `earnings`, and
/// every other concept a value the pair does not read.
fn row(period: Period, earnings: Resolution) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| {
            if Concept::ALL[at] == EARNINGS {
                earnings.clone()
            } else {
                value("7")
            }
        }),
    )
}

/// The year alone, with diluted earnings per share of `amount`.
fn earning(amount: &str) -> Vec<Row> {
    vec![row(year(), value(amount))]
}

/// The proof's history: the year with diluted earnings per share of 2.
fn worked() -> Vec<Row> {
    earning("2")
}

fn answered(asked: &str, traded: &str, close: &str) -> Answer {
    Answer::Price {
        date_asked: asked.into(),
        trading_date: traded.into(),
        close: close.into(),
        retrieved_from: "https://example.invalid/prices".into(),
    }
}

fn traded(date: &str) -> Answer {
    answered(date, date, "12")
}

fn absence(date: &str) -> Answer {
    Answer::Absence {
        date_asked: date.into(),
        reason: fetch_analyze::Reason::NoClose {},
    }
}

fn listed(dates: &[&str]) -> Splits {
    Splits::Listed {
        factors: dates
            .iter()
            .map(|date| SplitFactor {
                date: (*date).into(),
                factor: "4.0".into(),
            })
            .collect(),
    }
}

fn no_list() -> Splits {
    Splits::Absence {
        reason: fetch_analyze::Reason::NoKey {},
    }
}

fn crossing(valuation: Answer, earlier: Vec<Answer>, splits: Splits) -> Crossing {
    Crossing {
        cik: CIK.into(),
        ticker: "VFI".into(),
        at_valuation_date: valuation,
        at_earlier_dates: earlier,
        splits,
        close_currency: support::close_currency(),
    }
}

/// The preset crossing with the valuation date answered with `close`.
fn closing_at(close: &str) -> Crossing {
    crossing(answered(T, T, close), vec![traded(E)], listed(&[]))
}

fn preset_with(splits: Splits) -> Crossing {
    crossing(traded(T), vec![traded(E)], splits)
}

fn preset() -> Crossing {
    preset_with(listed(&[]))
}

/// Every price this file tries: none asked, and each way the price read
/// gives no number or a number the ratio declines, beside the preset.
fn every_price() -> Vec<Option<Crossing>> {
    vec![
        None,
        Some(preset()),
        Some(closing_at("0")),
        Some(closing_at("-12")),
        Some(closing_at("1e2")),
        Some(crossing(absence(T), vec![traded(E)], listed(&[]))),
        Some(preset_with(no_list())),
        Some(preset_with(listed(&["2025-03-14"]))),
        Some(crossing(traded(T), vec![], listed(&[]))),
        Some(crossing(
            answered(T, "2025-6-30", "12"),
            vec![traded(E)],
            listed(&[]),
        )),
    ]
}

/// Every history this file tries: the year at each figure the ratio
/// declines or cannot read, beside a quarter; and each duration the year
/// test refuses.
fn every_history() -> Vec<Vec<Row>> {
    let mut histories: Vec<Vec<Row>> = ["2", "0", "-0", "-2", "4e0"]
        .into_iter()
        .map(|amount| vec![row(year(), value(amount)), row(quarter(), value("1"))])
        .collect();
    histories.push(vec![row(year(), unknown()), row(quarter(), unknown())]);
    histories.push(vec![row(duration("2024-1-01", E), value("2"))]);
    histories.push(vec![row(duration("2024-01-01", "2024-12-1"), value("0"))]);
    histories.push(vec![
        row(year(), value("2")),
        row(duration("2023-07-01", "2024-06-30"), value("-2")),
    ]);
    histories
}

fn under(aaa_bond_yield: &str) -> Settings {
    Settings::preset()
        .with_graham_aaa_bond_yield(aaa_bond_yield)
        .expect("a yield above zero")
}

fn handed(rows: Vec<Row>, settings: &Settings, prices: Option<Crossing>) -> HandOver {
    analyze(History::of(CIK.into(), rows), prices, settings)
        .expect("every crossing here names the history's filer")
}

/// The metric `name`'s outcome at `period`, or none where the results there
/// do not hold it.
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

/// The point and the ratio at the year of `rows` beside `prices`, at the
/// yield `aaa_bond_yield`.
fn pair(rows: Vec<Row>, prices: Option<Crossing>, aaa_bond_yield: &str) -> (Outcome, Outcome) {
    let hand_over = handed(rows, &under(aaa_bond_yield), prices);
    let at = |name| outcome_at(&hand_over, &year(), name).expect("stated at the year");
    (at(POINT), at(RATIO))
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

fn one(reason: Reason) -> Outcome {
    absent(reason, Vec::new())
}

fn declined(condition: &str) -> Outcome {
    one(Reason::declined(condition.into()))
}

fn not_asked() -> Reason {
    Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked")
}

/// 2 × 8 is 16, and 12 over it is 0.75.
#[test]
fn at_six_and_a_quarter_percent_the_multiple_is_eight() {
    assert_eq!(
        pair(worked(), Some(preset()), "0.0625"),
        (figure("16"), figure("0.75"))
    );
}

/// 1 ÷ 0.08 is 12.5, above the ceiling.
#[test]
fn at_four_percent_the_ceiling_holds() {
    assert_eq!(
        pair(worked(), Some(preset()), "0.04"),
        (figure("20"), figure("0.6"))
    );
}

/// 1 ÷ 0.1 is exactly the ceiling.
#[test]
fn at_five_percent_the_doubling_meets_the_ceiling() {
    assert_eq!(
        pair(worked(), Some(preset()), "0.05"),
        (figure("20"), figure("0.6"))
    );
}

/// 1 ÷ 0.16 is 6.25, below the floor. 12 over 14 is written to 34 digits.
#[test]
fn at_eight_percent_the_floor_holds() {
    assert_eq!(
        pair(worked(), Some(preset()), "0.08"),
        (figure("14"), figure("0.8571428571428571428571428571428571"))
    );
}

/// Above seven percent and below 1 ÷ 14, the doubling still sets the
/// multiple: the point is 2 ÷ 0.1428, which is 5000 ÷ 357, written to 34
/// digits, and not the 14 the literal reading gives. The ratio is 12 × 357 ÷
/// 5000, exactly 0.8568, and not 12 ÷ 14.
#[test]
fn between_seven_percent_and_one_over_fourteen_the_doubling_and_not_the_floor_sets_the_point() {
    let (point, ratio) = pair(worked(), Some(preset()), "0.0714");
    assert_eq!(point, figure("14.00560224089635854341736694677871"));
    assert_eq!(ratio, figure("0.8568"));

    let floor = pair(worked(), Some(preset()), "0.08");
    assert_ne!(point, floor.0);
    assert_ne!(ratio, floor.1);
    let Outcome::Value { figure, .. } = point else {
        panic!("the point is a figure");
    };
    let written: f64 = figure.parse().expect("a figure is a decimal");
    assert!(written > 14.0, "{written}");
}

/// At the preset, every point is 7 times the year's earnings.
#[test]
fn at_the_preset_the_point_is_seven_times_earnings() {
    let hand_over = handed(worked(), &Settings::preset(), Some(preset()));
    assert_eq!(outcome_at(&hand_over, &year(), POINT), Some(figure("14")));
}

#[test]
fn with_no_price_the_point_is_a_figure_and_the_ratio_is_absent_with_no_price() {
    let (point, ratio) = pair(worked(), None, "0.0625");
    assert_eq!(point, figure("16"));
    assert_eq!(ratio, one(not_asked()));
    let Outcome::Absent { reasons } = ratio else {
        panic!("the ratio is absent");
    };
    assert!(matches!(
        reasons.each().next().expect("a reason").names(),
        Names::NoPrice { .. }
    ));

    let (point, ratio) = pair(
        worked(),
        Some(crossing(absence(T), vec![traded(E)], listed(&[]))),
        "0.0625",
    );
    assert_eq!(point, figure("16"));
    assert!(matches!(
        ratio,
        Outcome::Absent { ref reasons }
            if matches!(reasons.each().next().expect("a reason").names(), Names::NoPrice { .. })
    ));
}

/// A price the share-basis rule cannot put beside the year moves no point.
#[test]
fn the_point_reads_no_price() {
    for prices in every_price() {
        for aaa_bond_yield in YIELDS {
            assert_eq!(
                pair(worked(), prices.clone(), aaa_bond_yield).0,
                pair(worked(), Some(preset()), aaa_bond_yield).0,
                "{aaa_bond_yield} {prices:?}"
            );
        }
    }
}

#[test]
fn zero_and_negative_earnings_give_no_point() {
    for (amount, condition) in [
        ("0", "zero_earnings_per_share_diluted"),
        ("-0", "zero_earnings_per_share_diluted"),
        ("-2", "negative_earnings_per_share_diluted"),
    ] {
        assert_eq!(
            pair(earning(amount), Some(preset()), "0.0625"),
            (declined(condition), declined(condition)),
            "{amount}"
        );
    }
}

/// Two things wrong at once: the ratio gives what price/earnings gives, which
/// is never the point's sign condition where the price read gave no number
/// or the close is zero or below.
#[test]
fn where_two_things_are_wrong_the_ratio_gives_what_price_earnings_gives() {
    let splits_absent =
        Reason::splits_absent(&preset_with(no_list())).expect("the split list is an absence");
    for (rows, prices, point, ratio) in [
        (
            earning("0"),
            None,
            declined("zero_earnings_per_share_diluted"),
            one(not_asked()),
        ),
        (
            earning("-2"),
            Some(preset_with(no_list())),
            declined("negative_earnings_per_share_diluted"),
            one(splits_absent.clone()),
        ),
        (
            earning("0"),
            Some(closing_at("0")),
            declined("zero_earnings_per_share_diluted"),
            declined("non_positive_close"),
        ),
        (
            earning("-2"),
            Some(closing_at("-12")),
            declined("negative_earnings_per_share_diluted"),
            declined("non_positive_close"),
        ),
        (
            earning("4e0"),
            Some(preset_with(no_list())),
            declined("input_not_a_decimal"),
            absent(
                Reason::declined("input_not_a_decimal".into()),
                vec![splits_absent],
            ),
        ),
    ] {
        assert_eq!(pair(rows, prices, "0.0625"), (point, ratio));
    }

    let rows = vec![row(year(), unknown())];
    let unknown_at_the_year =
        Reason::input_unknown(&rows[0], EARNINGS).expect("the figure is Unknown at the year");
    assert_eq!(
        pair(rows.clone(), Some(closing_at("0")), "0.0625"),
        (
            one(unknown_at_the_year.clone()),
            one(unknown_at_the_year.clone())
        )
    );
    assert_eq!(
        pair(rows, None, "0.0625"),
        (
            one(unknown_at_the_year.clone()),
            absent(unknown_at_the_year, vec![not_asked()])
        )
    );
}

#[test]
fn a_quarter_gives_not_a_year_alone_and_no_read_is_made() {
    let rows = vec![row(year(), value("2")), row(quarter(), unknown())];
    for prices in [None, Some(preset())] {
        let hand_over = handed(rows.clone(), &Settings::preset(), prices);
        for name in [POINT, RATIO] {
            assert_eq!(
                outcome_at(&hand_over, &quarter(), name),
                Some(declined("not_a_year")),
                "{name}"
            );
        }
    }
}

#[test]
fn the_pair_is_stated_at_no_instant() {
    let instant = Period::Instant { at: E.into() };
    let rows = vec![row(year(), value("2")), row(instant.clone(), value("2"))];
    let hand_over = handed(rows, &Settings::preset(), Some(preset()));
    for name in [POINT, RATIO] {
        assert_eq!(outcome_at(&hand_over, &instant, name), None, "{name}");
    }
}

/// The record's "at every year and every setting tried, the ratio is absent
/// exactly where `price_to_earnings_per_share` is, with the same reasons",
/// tried at every duration of every history here, beside every price, at
/// every yield. Where both are figures the point is one too, and the ratio is
/// price/earnings over the multiple, so neither depends on the other's
/// absence.
#[test]
fn at_every_year_and_every_setting_tried_the_ratio_is_absent_exactly_where_price_earnings_is() {
    let mut compared = 0;
    for rows in every_history() {
        let periods: Vec<Period> = rows.iter().map(|row| row.period().clone()).collect();
        for prices in every_price() {
            for aaa_bond_yield in YIELDS {
                let hand_over = handed(rows.clone(), &under(aaa_bond_yield), prices.clone());
                for period in &periods {
                    let at = |name| outcome_at(&hand_over, period, name);
                    let (ratio, price_to_earnings) = (at(RATIO), at(PRICE_TO_EARNINGS));
                    let context = format!("{period:?} {aaa_bond_yield} {prices:?}");
                    match (&ratio, &price_to_earnings) {
                        (Some(Outcome::Value { .. }), Some(Outcome::Value { .. })) => {
                            assert!(
                                matches!(at(POINT), Some(Outcome::Value { .. })),
                                "{context}"
                            );
                        }
                        _ => assert_eq!(ratio, price_to_earnings, "{context}"),
                    }
                    compared += 1;
                }
            }
        }
    }
    let durations = 6 * 2 + 1 + 1 + 2;
    assert_eq!(compared, durations * every_price().len() * YIELDS.len());
}

#[test]
fn adding_the_pair_keeps_the_version_and_records_the_yield_used() {
    let premises = handed(worked(), &under("0.0625"), Some(preset()))
        .premises()
        .clone();
    assert_eq!(premises.method_version().get(), 8);
    assert!(
        premises
            .settings()
            .iter()
            .any(|setting| &*setting.name == "graham_aaa_bond_yield" && &*setting.value == "0.0625")
    );
}

/// The number an outcome's figure states, near enough to order figures by.
fn number(outcome: &Outcome) -> f64 {
    let Outcome::Value { figure, .. } = outcome else {
        panic!("the outcome is a figure: {outcome:?}");
    };
    figure.parse().expect("a figure is a decimal")
}

/// The point at the year of `rows`, with no price asked, at the yield
/// `aaa_bond_yield`.
fn point(rows: Vec<Row>, aaa_bond_yield: &str) -> Outcome {
    pair(rows, None, aaa_bond_yield).0
}

#[test]
fn more_earnings_per_share_or_a_lower_yield_gives_a_higher_point() {
    let at = |amount, aaa_bond_yield| number(&point(earning(amount), aaa_bond_yield));
    assert!(at("3", "0.0625") > at("2", "0.0625"));
    assert!(at("2", "0.0625") > at("2", "0.07"));
    assert!(at("2", "0.07") > at("2", "0.08"));
}

/// Earnings of 2 a share: 7 times them is 14 and 10 times them is 20. The
/// yields tried rise, and the point never does.
#[test]
fn the_point_is_never_under_seven_times_earnings_nor_over_ten_and_is_lowest_at_the_preset() {
    let preset = outcome_at(&handed(worked(), &Settings::preset(), None), &year(), POINT)
        .expect("stated at the year");
    assert_eq!(preset, figure("14"));

    let points: Vec<Outcome> = YIELDS
        .iter()
        .map(|aaa_bond_yield| point(worked(), aaa_bond_yield))
        .collect();
    assert_eq!(points.first(), Some(&figure("20")));
    assert_eq!(points.last(), Some(&figure("14")));
    for (aaa_bond_yield, at_the_yield) in YIELDS.iter().zip(&points) {
        let at_the_yield = number(at_the_yield);
        assert!((14.0..=20.0).contains(&at_the_yield), "{aaa_bond_yield}");
        assert!(at_the_yield >= number(&preset), "{aaa_bond_yield}");
    }
    for rising in points.windows(2) {
        assert!(number(&rising[0]) >= number(&rising[1]), "{rising:?}");
    }
}

/// At the preset the point is 14.
#[test]
fn a_close_at_the_point_is_one_under_it_less_and_above_it_more() {
    for (close, ratio) in [("14", "1"), ("7", "0.5"), ("21", "1.5")] {
        let hand_over = handed(worked(), &Settings::preset(), Some(closing_at(close)));
        assert_eq!(
            outcome_at(&hand_over, &year(), RATIO),
            Some(figure(ratio)),
            "{close}"
        );
    }
}

/// 12 over 2 is 6. Over a multiple of 8 that is 0.75, and over 10 it is 0.6.
#[test]
fn the_ratio_is_price_earnings_over_the_multiple() {
    for (aaa_bond_yield, ratio) in [("0.0625", "0.75"), ("0.04", "0.6")] {
        let hand_over = handed(worked(), &under(aaa_bond_yield), Some(preset()));
        let at = |name| outcome_at(&hand_over, &year(), name);
        assert_eq!(at(PRICE_TO_EARNINGS), Some(figure("6")), "{aaa_bond_yield}");
        assert_eq!(at(RATIO), Some(figure(ratio)), "{aaa_bond_yield}");
    }
}

/// Five invented filers, two of them at one price/earnings ratio, set against
/// one another at each yield: the ratio puts every two in the order
/// price/earnings does.
#[test]
fn at_one_yield_the_ratio_orders_filers_as_price_earnings_does() {
    let filers = [
        ("2", "12"),
        ("4", "12"),
        ("1", "30"),
        ("5", "20"),
        ("0.5", "3"),
    ];
    for aaa_bond_yield in YIELDS {
        let figures: Vec<(f64, f64)> = filers
            .iter()
            .map(|(earnings, close)| {
                let hand_over = handed(
                    earning(earnings),
                    &under(aaa_bond_yield),
                    Some(closing_at(close)),
                );
                let at = |name| {
                    number(&outcome_at(&hand_over, &year(), name).expect("stated at the year"))
                };
                (at(RATIO), at(PRICE_TO_EARNINGS))
            })
            .collect();
        for (ratio, price_to_earnings) in &figures {
            for (other_ratio, other_price_to_earnings) in &figures {
                assert_eq!(
                    ratio.partial_cmp(other_ratio),
                    price_to_earnings.partial_cmp(other_price_to_earnings),
                    "{aaa_bond_yield}"
                );
            }
        }
    }
}

/// The yield is one number for every filer: a figure stated in another
/// currency is multiplied as one in dollars is.
#[test]
fn a_filer_reporting_in_another_currency_is_set_against_the_one_yield() {
    let in_another_currency = Resolution::Value {
        amount: "2".into(),
        set_by: SetBy::Read {
            source_tags: vec![SourceTag {
                taxonomy: "an-invented-taxonomy".into(),
                tag: "AnInventedTag".into(),
                currency: Some("invented".into()),
            }],
            filing: "an invented filing".into(),
            rule: Rule {
                registry: "1".into(),
                id: "read".into(),
            },
            kept_beside: Vec::new(),
        },
    };
    for aaa_bond_yield in YIELDS {
        assert_eq!(
            point(
                vec![row(year(), in_another_currency.clone())],
                aaa_bond_yield
            ),
            point(worked(), aaa_bond_yield),
            "{aaa_bond_yield}"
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

#[test]
fn every_part_of_the_pair_and_of_the_setting_is_written() {
    let catalogue = catalogue();
    for name in [POINT, RATIO] {
        let metric = catalogue
            .metrics
            .iter()
            .find(|metric| metric.name == name)
            .expect("the catalogue holds the metric");
        for part in [
            &metric.plain_name,
            &metric.measures,
            &metric.high,
            &metric.low,
            &metric.misleads,
            &metric.source,
        ] {
            assert!(shown(part).is_some(), "{name}");
        }
    }

    let setting = catalogue
        .settings
        .iter()
        .find(|setting| &*setting.name == "graham_aaa_bond_yield")
        .expect("the catalogue holds the setting");
    for part in [
        Some(&setting.plain_name),
        Some(&setting.meaning),
        Some(&setting.unit),
        Some(&setting.reason),
        setting.source.as_ref(),
    ] {
        assert!(part.and_then(shown).is_some());
    }
}

/// The amounts each example invents, handed to analyze under the presets:
/// earnings of 2 a share, and a close of 12.
#[test]
fn each_example_of_the_pair_shows_the_figure_analyze_gives_at_the_preset() {
    let catalogue = catalogue();
    let hand_over = handed(worked(), &Settings::preset(), Some(preset()));
    for name in [POINT, RATIO] {
        let Some(Outcome::Value { figure, .. }) = outcome_at(&hand_over, &year(), name) else {
            panic!("{name} is a figure at the year");
        };
        let as_shown = shorter(&figure, Figure::Metric(name), catalogue.shown.digits)
            .expect("the catalogue holds the metric");
        let measures = catalogue
            .metrics
            .iter()
            .find(|metric| metric.name == name)
            .and_then(|metric| shown(&metric.measures))
            .expect("what the metric measures is written");
        assert!(
            measures.ends_with(&format!("{}.", as_shown.characters())),
            "{name}: {measures}"
        );
    }
}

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

/// What each part of the metric `name` names, from its name to its source.
fn named_by_metric(name: &str, expected: [&[(&str, ExplainedBy)]; 6], whole: &[ExplainedBy]) {
    let catalogue = catalogue();
    let metric = catalogue
        .metrics
        .iter()
        .find(|metric| metric.name == name)
        .expect("the catalogue holds the metric");
    let parts = [
        ("plain_name", &metric.plain_name),
        ("measures", &metric.measures),
        ("high", &metric.high),
        ("low", &metric.low),
        ("misleads", &metric.misleads),
        ("source", &metric.source),
    ];
    for ((part, words), expected) in parts.into_iter().zip(expected) {
        assert_eq!(named(words), expected, "{name}, {part}");
    }
    assert_eq!(metric.terms_named, whole, "{name}");
}

/// After the terms of its parts stand those its `meaning` alone uses.
#[test]
fn the_point_names_each_term_it_uses() {
    named_by_metric(
        POINT,
        [
            &[("earnings", Term("earnings"))],
            &[
                ("price per share", Term("share_price")),
                ("earnings", Term("earnings")),
                ("yield", Term("bond_yield")),
                ("multiple", Term("multiple")),
                ("share", Term("share")),
            ],
            &[
                ("earnings per share", Term("earnings_per_share")),
                ("yield", Term("bond_yield")),
            ],
            &[("per share", Term("share")), ("filer", Term("filer"))],
            &[
                ("as reported", Term("as_reported")),
                ("one-time gain", Term("one_time_gain")),
                ("peak year", Term("peak_year")),
                ("cyclical", Term("cyclical")),
                ("earnings", Term("earnings")),
                ("yield", Term("bond_yield")),
                ("filer", Term("filer")),
                ("currency", Term("currency")),
                ("loss", Term("loss")),
            ],
            &[
                (PASSAGE, Term("aaa")),
                (PASSAGE, Term("interest_rate")),
                (PASSAGE, Term("multiple")),
            ],
        ],
        &[
            Term("earnings"),
            Term("share_price"),
            Term("bond_yield"),
            Term("multiple"),
            Term("share"),
            Term("earnings_per_share"),
            Term("filer"),
            Term("as_reported"),
            Term("one_time_gain"),
            Term("peak_year"),
            Term("cyclical"),
            Term("currency"),
            Term("loss"),
            Term("aaa"),
            Term("interest_rate"),
            Term("diluted"),
            Term("common"),
            PRICE_EARNINGS_RATIO,
        ],
    );
}

#[test]
fn the_ratio_names_each_term_it_uses() {
    named_by_metric(
        RATIO,
        [
            &[("Graham's earnings buying point", ExplainedBy::Metric(POINT))],
            &[
                ("multiple", Term("multiple")),
                ("Graham's earnings buying point", ExplainedBy::Metric(POINT)),
                ("price/earnings ratio", PRICE_EARNINGS_RATIO),
                ("earnings", Term("earnings")),
                ("share", Term("share")),
                ("yield", Term("bond_yield")),
            ],
            &[
                ("yield", Term("bond_yield")),
                ("filers", Term("filer")),
                ("price/earnings ratio", PRICE_EARNINGS_RATIO),
            ],
            &[],
            &[
                ("Graham's earnings buying point", ExplainedBy::Metric(POINT)),
                ("filer", Term("filer")),
                ("earnings", Term("earnings")),
            ],
            &[
                (PASSAGE, Term("aaa")),
                (PASSAGE, Term("interest_rate")),
                (PASSAGE, Term("multiple")),
            ],
        ],
        &[
            ExplainedBy::Metric(POINT),
            Term("multiple"),
            PRICE_EARNINGS_RATIO,
            Term("earnings"),
            Term("share"),
            Term("bond_yield"),
            Term("filer"),
            Term("aaa"),
            Term("interest_rate"),
            Term("unadjusted_close"),
            Term("valuation_date"),
        ],
    );
}

/// The yield is a bond's in every part, and never a dividend's.
#[test]
fn the_setting_names_each_term_it_uses() {
    let catalogue = catalogue();
    let setting = catalogue
        .settings
        .iter()
        .find(|setting| &*setting.name == "graham_aaa_bond_yield")
        .expect("the catalogue holds the setting");
    let source = setting.source.as_ref().expect("the preset says its source");
    let expected: [(&str, &Words, &[(&str, ExplainedBy)]); 5] = [
        (
            "plain_name",
            &setting.plain_name,
            &[("AAA", Term("aaa")), ("bond yield", Term("bond_yield"))],
        ),
        (
            "meaning",
            &setting.meaning,
            &[
                ("corporate bonds", Term("bond")),
                ("stock", Term("stock")),
                ("yield", Term("bond_yield")),
                ("earnings", Term("earnings")),
            ],
        ),
        (
            "unit",
            &setting.unit,
            &[("a fraction of one", Term("fraction_of_one"))],
        ),
        (
            "reason",
            &setting.reason,
            &[
                ("yield", Term("bond_yield")),
                ("Aaa", Term("aaa")),
                ("Corporate Bond", Term("bond")),
            ],
        ),
        ("source", source, &[]),
    ];
    for (part, words, expected) in expected {
        assert_eq!(named(words), expected, "{part}");
    }
    assert_eq!(
        setting.terms_named,
        [
            Term("aaa"),
            Term("bond_yield"),
            Term("bond"),
            Term("stock"),
            Term("earnings"),
            Term("fraction_of_one")
        ]
    );
}
