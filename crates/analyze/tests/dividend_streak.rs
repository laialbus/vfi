//! The dividend streak as a caller reaches it: a history in, and at each year
//! the consecutive paying years ending there, counted to at most
//! `dividend_streak_years`, or the one reason it has none.

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Names, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Period, Resolution, Row, Rule, SetBy, Silence,
};

const CIK: &str = "0000320193";

const NAME: &str = "dividend_streak";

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
    Resolution::Value {
        amount: amount.into(),
        set_by: SetBy::Asserted {
            rule: Rule {
                registry: "1".into(),
                id: "asserted".into(),
            },
            filing: "0000320193-25-000079".into(),
        },
    }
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
/// every other concept a value the streak does not read.
fn row(period: Period, dividend: Resolution) -> Row {
    Row::at(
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

/// The streak's outcome at `period`, or none where the results there hold no
/// streak.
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

/// The streak's outcome at `period` among `rows`, under `settings`.
fn streak(rows: Vec<Row>, period: &Period, settings: &Settings) -> Outcome {
    outcome_at(&handed(rows, settings), period).expect("the streak is stated at a duration")
}

fn figure(characters: &str) -> Outcome {
    Outcome::Value {
        figure: characters.into(),
        notes: Notes::none(),
    }
}

fn absent(first: Reason) -> Outcome {
    Outcome::Absent {
        reasons: Reasons::of(first, Vec::new()),
    }
}

fn declined(condition: &str) -> Outcome {
    absent(Reason::declined(condition.into()))
}

#[test]
fn the_suspension_fixtures_years_give_the_records_streaks() {
    let preset = Settings::preset();
    let hand_over = handed(suspension(), &preset);
    for (year, characters) in [(2022, "3"), (2021, "2"), (2020, "1"), (2019, "0")] {
        assert_eq!(
            outcome_at(&hand_over, &calendar(year)),
            Some(figure(characters)),
            "{year}"
        );
    }
}

#[test]
fn a_zero_set_by_silence_at_the_computing_year_did_not_pay_and_nothing_before_it_is_read() {
    let rows = suspension();
    let at_2023 = rows[5].clone();
    let at_2024 = &rows[6];
    assert!(matches!(
        at_2024.of(Concept::DividendsDeclaredPerShare),
        Resolution::Value {
            set_by: SetBy::Silence { .. },
            ..
        }
    ));
    assert!(matches!(
        at_2023.of(Concept::DividendsDeclaredPerShare),
        Resolution::Unknown { .. }
    ));
    assert_eq!(
        streak(rows, &calendar(2024), &Settings::preset()),
        figure("0")
    );
}

#[test]
fn an_unknown_dividend_at_the_computing_year_is_the_one_reason() {
    let rows = suspension();
    let reason = Reason::input_unknown(&rows[5], Concept::DividendsDeclaredPerShare)
        .expect("the dividend is Unknown in 2023");
    assert_eq!(
        reason.names(),
        &Names::InputUnknown {
            concept: Concept::DividendsDeclaredPerShare,
            period: calendar(2023),
        }
    );
    assert_eq!(
        streak(rows, &calendar(2023), &Settings::preset()),
        absent(reason)
    );
}

#[test]
fn a_zero_at_the_earliest_year_is_a_figure_and_no_year_before_it_is_sought() {
    assert_eq!(
        streak(suspension(), &calendar(2018), &Settings::preset()),
        figure("0")
    );
}

#[test]
fn the_setting_caps_the_count() {
    let two = Settings::preset()
        .with_dividend_streak_years(2)
        .expect("two is a positive integer");
    assert_eq!(streak(suspension(), &calendar(2022), &two), figure("2"));
}

#[test]
fn a_missing_year_is_no_period_once_and_never_a_suspension() {
    let without_2021: Vec<Row> = suspension()
        .into_iter()
        .filter(|row| *row.period() != calendar(2021))
        .collect();
    assert_eq!(
        streak(without_2021, &calendar(2022), &Settings::preset()),
        absent(Reason::no_period(calendar(2022), "preceding_year".into()))
    );
}

#[test]
fn a_run_longer_than_the_setting_reads_as_the_setting() {
    let eleven: Vec<Row> = (2014..=2024)
        .map(|year| row(calendar(year), value("0.25")))
        .collect();
    assert_eq!(
        streak(eleven.clone(), &calendar(2024), &Settings::preset()),
        figure("10")
    );
    let twelve = Settings::preset()
        .with_dividend_streak_years(12)
        .expect("twelve is a positive integer");
    assert_eq!(
        streak(eleven, &calendar(2024), &twelve),
        absent(Reason::no_period(calendar(2024), "preceding_year".into()))
    );
}

#[test]
fn a_quarter_is_not_a_year_and_nothing_at_it_is_read() {
    let quarter = duration("2021-10-01", "2021-12-31");
    for dividend in [silent_zero(), unknown()] {
        let rows: Vec<Row> = suspension()
            .into_iter()
            .chain([row(quarter.clone(), dividend)])
            .collect();
        assert_eq!(
            streak(rows, &quarter, &Settings::preset()),
            declined("not_a_year")
        );
    }
}

#[test]
fn a_negative_dividend_at_a_year_read_is_the_streaks_own_condition() {
    let negative = declined("negative_dividends_declared_per_share");
    for year in [2022, 2020] {
        let rows: Vec<Row> = suspension()
            .into_iter()
            .map(|stated| {
                if *stated.period() == calendar(year) {
                    row(calendar(year), value("-0.01"))
                } else {
                    stated
                }
            })
            .collect();
        assert_eq!(
            streak(rows, &calendar(2022), &Settings::preset()),
            negative,
            "{year}"
        );
    }
}

#[test]
fn a_year_whose_start_is_outside_the_grammar_gives_start_not_a_date_alone() {
    let period = duration("2024-1-01", "2024-12-31");
    assert_eq!(
        streak(
            vec![row(period.clone(), value("0.25"))],
            &period,
            &Settings::preset()
        ),
        declined("start_not_a_date")
    );
}

#[test]
fn a_dividend_outside_the_grammar_is_input_not_a_decimal() {
    assert_eq!(
        streak(
            vec![row(calendar(2024), value("0.2.5"))],
            &calendar(2024),
            &Settings::preset()
        ),
        declined("input_not_a_decimal")
    );
}

#[test]
fn the_streak_is_stated_at_every_duration_and_at_no_instant() {
    let instant = Period::Instant {
        at: "2024-12-31".into(),
    };
    let rows: Vec<Row> = suspension()
        .into_iter()
        .chain([row(instant.clone(), value("0.25"))])
        .collect();
    let hand_over = handed(rows, &Settings::preset());
    assert_eq!(outcome_at(&hand_over, &instant), None);
    for year in 2018..=2024 {
        assert!(outcome_at(&hand_over, &calendar(year)).is_some(), "{year}");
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

/// The calendar years `from` to 2024, each declaring the same dividend.
fn steady(from: u32) -> Vec<Row> {
    (from..=2024)
        .map(|year| row(calendar(year), value("0.25")))
        .collect()
}

/// The streak at 2024 among `rows`, under the preset.
fn at_2024(rows: Vec<Row>) -> Outcome {
    streak(rows, &calendar(2024), &Settings::preset())
}

#[test]
fn every_part_is_written_and_says_the_settings_preset() {
    let [name, measures, high, _, misleads, _] = said();
    assert_eq!(name, "Dividend streak");
    let preset = preset_of("dividend_streak_years");
    for (part, told) in [
        (measures, format!("starts at {preset}. ")),
        (high, format!("starts out counting to {preset} at most")),
        (misleads, format!("starts at {preset} years. ")),
    ] {
        assert!(part.contains(&told), "{part}");
    }
}

/// The last of the example's years is a cut.
#[test]
fn the_example_shows_the_figure_analyze_gives() {
    let rows = [(2021, "0"), (2022, "0.50"), (2023, "0.60"), (2024, "0.40")]
        .into_iter()
        .map(|(year, amount)| row(calendar(year), value(amount)))
        .collect();
    let figure = as_shown(at_2024(rows));
    let [_, measures, ..] = said();
    let expected = format!(
        "declared $0 a share in one year, then $0.50, then $0.60, and then $0.40. Its streak is \
         {figure} years."
    );
    assert!(measures.ends_with(&expected), "{measures}");
}

#[test]
fn a_cut_or_a_raise_changes_nothing_unless_the_cut_is_to_nothing() {
    let paid = figure("10");
    assert_eq!(at_2024(steady(2014)), paid);
    for declared in ["0.01", "9"] {
        assert_eq!(
            at_2024(with(steady(2014), 2020, value(declared))),
            paid,
            "{declared}"
        );
    }
    assert_eq!(at_2024(with(steady(2014), 2020, value("0"))), figure("4"));
}

#[test]
fn a_year_the_filings_are_silent_on_ends_the_streak_at_the_years_after_it() {
    assert_eq!(
        at_2024(with(steady(2014), 2021, silent_zero())),
        figure("3")
    );
}

#[test]
fn a_short_history_that_paid_throughout_has_no_figure_and_not_a_short_streak() {
    assert_eq!(
        at_2024(steady(2021)),
        absent(Reason::no_period(calendar(2024), "preceding_year".into()))
    );
    let [.., misleads, _] = said();
    assert!(
        misleads.contains("has a blank here, and not a short streak"),
        "{misleads}"
    );
}

#[test]
fn a_dividend_unread_in_a_year_the_count_reaches_leaves_no_figure_and_in_one_beyond_changes_nothing()
 {
    let reached = with(steady(2014), 2020, unknown());
    let reason = Reason::input_unknown(&reached[6], Concept::DividendsDeclaredPerShare)
        .expect("the dividend is Unknown in 2020");
    assert_eq!(at_2024(reached.clone()), absent(reason));
    assert_eq!(at_2024(with(reached, 2022, value("0"))), figure("2"));
}

/// Every other concept at a loss, and the figure as it was.
#[test]
fn whether_the_company_could_afford_the_dividend_changes_nothing() {
    let rows = steady(2014)
        .into_iter()
        .map(|stated| {
            Row::at(
                stated.period().clone(),
                std::array::from_fn(|at| match Concept::ALL[at] {
                    read @ Concept::DividendsDeclaredPerShare => stated.of(read).clone(),
                    _ => value("-9000"),
                }),
            )
        })
        .collect();
    assert_eq!(at_2024(rows), figure("10"));
}

const CLAIM: &str = "In a sufficient number of instances, our research indicates there is a greater \
                     likelihood for price volatility and less reliability in the trends of \
                     earnings and dividends for companies with shorter track records of \
                     uninterrupted dividend payments.";

const CAUTION: &str = "we lack a single empirical measurement that explains this phenomenon";

/// Over every part the catalogue holds, and not the streak's alone.
#[test]
fn the_publishers_claim_never_stands_without_its_caution_next() {
    let quoted: Vec<Vec<String>> = catalogue()
        .metrics
        .iter()
        .flat_map(|metric| {
            [
                &metric.plain_name,
                &metric.measures,
                &metric.high,
                &metric.low,
                &metric.misleads,
                &metric.source,
            ]
        })
        .filter_map(|part| match part {
            Words::NotYetWritten => None,
            Words::Written(runs) => Some(
                runs.iter()
                    .filter_map(|run| match run {
                        Run::Quoted { words, .. } => Some(words.to_string()),
                        Run::Said(_) | Run::Term { .. } | Run::Place(_) => None,
                    })
                    .collect::<Vec<_>>(),
            ),
        })
        .filter(|quoted| quoted.iter().any(|words| words == CLAIM))
        .collect();
    assert_eq!(quoted.len(), 2, "the high part and the low part");
    for part in quoted {
        let at = part
            .iter()
            .position(|words| words == CLAIM)
            .expect("the part quotes the claim");
        assert_eq!(part.get(at + 1).map(String::as_str), Some(CAUTION));
    }
}

#[test]
fn how_a_long_and_a_short_streak_are_read_is_the_publishers_view_and_not_advice() {
    let [_, _, high, low, ..] = parts();
    for part in [high, low] {
        let Words::Written(runs) = &part else {
            panic!("the part is written");
        };
        for run in runs {
            if let Run::Quoted { cited, .. } = run {
                assert!(
                    cited.contains(
                        "under \"Criterion 5: At Least 25 Years of Uninterrupted Dividends\", \
                         read whole on 2026-12-30"
                    ) && cited.ends_with("was not read"),
                    "{cited}"
                );
            }
        }
        let words = shown(&part).expect("the part is written");
        for told in [
            "Investment Quality Trends, a newsletter",
            "one publisher's view, and not advice to buy or sell",
            "does not know how to read the figure",
        ] {
            assert!(words.contains(told), "{words}");
        }
    }
}

#[test]
fn the_source_says_that_none_defines_it_and_that_the_form_is_the_tools_own() {
    let [.., source] = said();
    assert!(
        source.starts_with(
            "No source opened for this figure defines it. The form is the tool's own."
        ),
        "{source}"
    );
    assert!(
        source.ends_with("this figure is not its count."),
        "{source}"
    );
}

/// Read as a sign, at two years, over a window, as a mean and over a price.
#[test]
fn the_condition_below_zero_is_said_so_as_to_hold_for_every_metric_that_asks_it() {
    let negative = "negative_dividends_declared_per_share";
    let [said, account] = condition(negative);
    assert_eq!(
        asking(negative),
        [
            NAME,
            "dividend_growth_rate",
            "dividend_discount_value_per_share",
            "dividend_discount_margin_of_safety",
            "dividend_yield_per_share",
            "relative_dividend_yield_per_share",
            "dividend_per_share_increase_years",
        ]
    );
    assert!(
        account.starts_with("This figure, or a part of it,"),
        "{account}"
    );
    for words in [said, account] {
        for of_some_alone in [
            "streak", "growth", "yield", "average", "price", "value", "raise",
        ] {
            assert!(!words.contains(of_some_alone), "{words}");
        }
    }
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
fn the_streak_names_each_term_it_uses() {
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
            ("declared", Term("declared")),
            ("dividend", Term("dividend")),
            ("common shares", Term("common")),
            ("share", Term("share")),
        ],
        &[
            ("declared", Term("declared")),
            ("dividend", Term("dividend")),
            ("shares", Term("share")),
            (PASSAGE, Term("dividend")),
            (PASSAGE, Term("price_volatility")),
            (PASSAGE, Term("earnings")),
            (PASSAGE, Term("dividend")),
        ],
        &[
            ("dividend", Term("dividend")),
            ("shares", Term("share")),
            (PASSAGE, Term("price_volatility")),
            (PASSAGE, Term("earnings")),
            (PASSAGE, Term("dividend")),
        ],
        &[
            ("dividend", Term("dividend")),
            ("raised", Term("raise")),
            ("cut", Term("cut")),
            ("special dividend", Term("special_dividend")),
            ("declared", Term("declared")),
            ("filings", Term("filing")),
            ("quarter", Term("quarter")),
        ],
        &[("dividend", Term("dividend"))],
    ];
    for ((part, words), expected) in parts.into_iter().zip(expected) {
        assert_eq!(named(words), expected, "{part}");
    }
    assert_eq!(
        metric.terms_named,
        [
            Term("declared"),
            Term("dividend"),
            Term("common"),
            Term("share"),
            Term("price_volatility"),
            Term("earnings"),
            Term("raise"),
            Term("cut"),
            Term("special_dividend"),
            Term("filing"),
            Term("quarter"),
            Term("duration")
        ]
    );
}

#[test]
fn the_condition_below_zero_names_each_term_it_uses() {
    let condition = catalogue()
        .conditions
        .into_iter()
        .find(|condition| condition.name == "negative_dividends_declared_per_share")
        .expect("the catalogue holds the condition");
    let account = condition.account.as_ref().expect("the account is written");
    let [said, told]: [&[(&str, ExplainedBy)]; 2] = [
        &[("dividend", Term("dividend")), ("share", Term("share"))],
        &[
            ("dividend", Term("dividend")),
            ("declared", Term("declared")),
            ("common share", Term("common")),
            ("share", Term("share")),
        ],
    ];
    assert_eq!(named(&condition.said), said);
    assert_eq!(named(account), told, "its account");
    assert_eq!(
        condition.terms_named,
        [
            Term("dividend"),
            Term("share"),
            Term("declared"),
            Term("common")
        ]
    );
}
