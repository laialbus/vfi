//! What each setting says of itself, as a caller of analyze has it: that
//! every part is written, that a number in the tool's own words is the
//! setting's preset as the catalogue gives it, that one source is cited one
//! way, and the figure doing what a sentence says a setting does to it, where
//! no other test shows that.
//!
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`. Every filer,
//! year, amount, close and split here is invented.

mod support;

use std::collections::{BTreeMap, BTreeSet};

use vfi_analyze::catalogue::{Run, Setting, Words};
use vfi_analyze::{Settings, analyze, catalogue};
use vfi_contracts::analyze_store::{HandOver, Outcome};
use vfi_contracts::canonical_concepts::{Concept, History, Period, Row};
use vfi_contracts::fetch_analyze::{Answer, Crossing, SplitFactor, Splits};

const CIK: &str = "9999999901";

/// The year every figure here is computed at.
const COMPUTED_AT: u32 = 2024;

const VALUATION: &str = "2025-06-30";

const DIVIDEND: Concept = Concept::DividendsDeclaredPerShare;

/// The one setting whose meaning fills in constants of its method, which the
/// catalogue hands over as the tool's own words beside the rest.
const FILLS_CONSTANTS: &str = "graham_aaa_bond_yield";

fn setting(name: &str) -> Setting {
    catalogue()
        .settings
        .into_iter()
        .find(|setting| &*setting.name == name)
        .expect("the catalogue gives the setting")
}

/// Every setting but the one whose words fill in constants.
fn the_ten() -> Vec<Setting> {
    catalogue()
        .settings
        .into_iter()
        .filter(|setting| &*setting.name != FILLS_CONSTANTS)
        .collect()
}

/// A setting's preset where it is a count of years.
fn preset_years(name: &str) -> u32 {
    setting(name)
        .preset_value
        .parse()
        .expect("the preset is a count of years")
}

fn parts(setting: &Setting) -> [(&'static str, Option<&Words>); 5] {
    [
        ("name", Some(&setting.plain_name)),
        ("meaning", Some(&setting.meaning)),
        ("unit", Some(&setting.unit)),
        ("reason", Some(&setting.reason)),
        ("source", setting.source.as_ref()),
    ]
}

/// The tool's own words in `words`, each run apart, without what it gives as
/// a source's.
fn own_words(words: &Words) -> String {
    let Words::Written(runs) = words else {
        return String::new();
    };
    runs.iter()
        .filter_map(|run| match run {
            Run::Said(text) | Run::Term { words: text, .. } => Some(&**text),
            Run::Quoted { .. } | Run::Place(_) => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Each number `text` holds: a run of digits, taking in a point or a comma
/// that stands between two of them.
fn numbers(text: &str) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    let digit = |at: usize| characters.get(at).is_some_and(|c| c.is_numeric());
    let mut found = Vec::new();
    let mut at = 0;
    while at < characters.len() {
        if !digit(at) {
            at += 1;
            continue;
        }
        let mut end = at + 1;
        while digit(end) || (matches!(characters.get(end), Some('.' | ',')) && digit(end + 1)) {
            end += 1;
        }
        found.push(characters[at..end].iter().collect());
        at = end;
    }
    found
}

#[test]
fn each_of_the_eleven_settings_has_every_part_written() {
    let settings = catalogue().settings;
    assert_eq!(settings.len(), 11);
    for setting in &settings {
        for (part, words) in parts(setting) {
            assert!(
                matches!(words, Some(Words::Written(runs)) if !runs.is_empty()),
                "{}, its {part}",
                setting.name
            );
        }
    }
}

#[test]
fn a_preset_a_reason_fills_in_is_the_characters_the_catalogue_gives_as_that_settings_preset() {
    assert_eq!(
        numbers("by 1/5 of 0.0772, or 1,000.5, and 10."),
        ["1", "5", "0.0772", "1,000.5", "10"]
    );
    let ten = the_ten();
    assert_eq!(ten.len(), 10);
    for setting in ten {
        let filled = numbers(&own_words(&setting.reason));
        assert!(
            filled
                .iter()
                .any(|number| **number == *setting.preset_value),
            "{} is preset to {}, and its reason holds {filled:?}",
            setting.name,
            setting.preset_value
        );
    }
}

#[test]
fn the_tools_own_words_of_the_ten_hold_no_number_but_zero_one_and_the_settings_preset() {
    for setting in the_ten() {
        for (part, words) in parts(&setting) {
            let words = words.expect("every part is written");
            for number in numbers(&own_words(words)) {
                assert!(
                    number == "0" || number == "1" || *number == *setting.preset_value,
                    "{}, its {part}, holds {number}",
                    setting.name
                );
            }
        }
    }
}

#[test]
fn two_presets_a_reason_sets_beside_each_other_are_the_same() {
    let preset = |name: &str| setting(name).preset_value;
    assert_eq!(
        preset("discounted_cash_flow_growth_rate"),
        preset("discounted_cash_flow_terminal_growth_rate")
    );
    assert_eq!(
        preset("discounted_cash_flow_years"),
        preset("dividend_growth_years")
    );
}

/// The address `citation` holds, where it holds one.
fn address(citation: &str) -> Option<&str> {
    let from = citation.find("https://")?;
    citation[from..].split([',', ' ']).next()
}

/// `citation` with the number of the page it names taken out, wherever in it
/// the page stands.
fn but_its_page(citation: &str) -> String {
    const PAGE: &str = " page ";
    match citation.split_once(PAGE) {
        None => citation.into(),
        Some((before, after)) => {
            let after = after.trim_start_matches(|c: char| c.is_ascii_digit());
            format!("{before}{PAGE}{after}")
        }
    }
}

#[test]
fn two_citations_of_one_address_differ_in_nothing_but_the_page_they_name() {
    let cited = |page| format!("A survey, https://example.invalid/a.pdf, 77 pages, page {page}");
    assert_eq!(address(&cited("15")), Some("https://example.invalid/a.pdf"));
    assert_eq!(but_its_page(&cited("15")), but_its_page(&cited("7")));
    assert_ne!(
        but_its_page(&cited("15")),
        but_its_page("A survey, page 15, https://example.invalid/a.pdf, 77 pages")
    );

    let settings = catalogue().settings;
    // By address: each way it is cited but for the page, and the settings
    // that cite it.
    let mut sources: BTreeMap<&str, (BTreeSet<String>, BTreeSet<&str>)> = BTreeMap::new();
    for setting in &settings {
        for (_, words) in parts(setting) {
            let Some(Words::Written(runs)) = words else {
                continue;
            };
            for run in runs {
                let Run::Quoted { cited, .. } = run else {
                    continue;
                };
                if let Some(address) = address(cited) {
                    let (ways, by) = sources.entry(address).or_default();
                    ways.insert(but_its_page(cited));
                    by.insert(&setting.name);
                }
            }
        }
    }

    for (address, (ways, by)) in &sources {
        assert_eq!(ways.len(), 1, "{address}, cited by {by:?}: {ways:#?}");
    }
    // The survey, the table of costs of capital and the statement of goals.
    let shared = sources.values().filter(|(_, by)| by.len() > 1).count();
    assert!(shared >= 3, "{shared} sources are cited by two settings");
}

fn year(year: u32) -> Period {
    Period::Duration {
        start: format!("{year}-01-01").into(),
        end: format!("{year}-12-31").into(),
    }
}

fn instant(at: &str) -> Period {
    Period::Instant { at: at.into() }
}

/// A row at `period` with each of `given` as stated, and every other concept
/// an amount no figure here turns on.
fn row(period: Period, given: &[(Concept, &str)]) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| {
            let amount = given
                .iter()
                .find(|(concept, _)| *concept == Concept::ALL[at])
                .map_or("7", |(_, amount)| amount);
            support::read(amount)
        }),
    )
}

/// The year computed at and the `before` years before it, each declaring the
/// dividend per share `declared` gives for how many years back it is.
fn declaring(before: u32, declared: impl Fn(u32) -> String) -> Vec<Row> {
    (0..=before)
        .map(|back| row(year(COMPUTED_AT - back), &[(DIVIDEND, &declared(back))]))
        .collect()
}

fn handed(rows: Vec<Row>, prices: Option<Crossing>, settings: &Settings) -> HandOver {
    analyze(History::of(CIK.into(), rows), prices, settings)
        .expect("every crossing here names the history's filer")
}

/// The outcome of the metric named `name` at the year computed at.
fn outcome(hand_over: &HandOver, name: &str) -> Outcome {
    hand_over
        .results()
        .iter()
        .find(|results| *results.period() == year(COMPUTED_AT))
        .expect("the history holds the year computed at")
        .metrics()
        .iter()
        .find(|metric| &*metric.name == name)
        .expect("the metric is stated at a year")
        .outcome
        .clone()
}

/// The figure of the metric named `name` at the year computed at.
fn figure(rows: Vec<Row>, prices: Option<Crossing>, settings: &Settings, name: &str) -> String {
    match outcome(&handed(rows, prices, settings), name) {
        Outcome::Value { figure, .. } => figure.into(),
        absent @ Outcome::Absent { .. } => panic!("{name} has no figure: {absent:?}"),
    }
}

/// Each setting by name, moved off its preset alone.
fn each_moved_alone() -> Vec<(&'static str, Settings)> {
    let preset = Settings::preset;
    let inside = "the value is inside the setting's domain";
    vec![
        (
            "dividend_streak_years",
            preset().with_dividend_streak_years(3).expect(inside),
        ),
        (
            "discounted_cash_flow_discount_rate",
            preset()
                .with_discounted_cash_flow_discount_rate("0.3")
                .expect(inside),
        ),
        (
            "discounted_cash_flow_growth_rate",
            preset()
                .with_discounted_cash_flow_growth_rate("0.3")
                .expect(inside),
        ),
        (
            "discounted_cash_flow_years",
            preset().with_discounted_cash_flow_years(3).expect(inside),
        ),
        (
            "discounted_cash_flow_terminal_growth_rate",
            preset()
                .with_discounted_cash_flow_terminal_growth_rate("0.3")
                .expect(inside),
        ),
        (
            "dividend_growth_years",
            preset().with_dividend_growth_years(3).expect(inside),
        ),
        (
            "dividend_discount_required_return",
            preset()
                .with_dividend_discount_required_return("0.3")
                .expect(inside),
        ),
        (
            "dividend_discount_growth_rate",
            preset()
                .with_dividend_discount_growth_rate("0.3")
                .expect(inside),
        ),
        (
            "dividend_discount_base_years",
            preset().with_dividend_discount_base_years(3).expect(inside),
        ),
        (
            "relative_dividend_yield_years",
            preset()
                .with_relative_dividend_yield_years(3)
                .expect(inside),
        ),
        (
            "graham_aaa_bond_yield",
            preset().with_graham_aaa_bond_yield("0.3").expect(inside),
        ),
    ]
}

#[test]
fn moving_one_setting_moves_no_other() {
    let recorded = |settings: &Settings| -> Vec<(String, String)> {
        handed(declaring(0, |_| "1".into()), None, settings)
            .premises()
            .settings()
            .iter()
            .map(|setting| (setting.name.to_string(), setting.value.to_string()))
            .collect()
    };
    let at_preset = recorded(&Settings::preset());
    let moved = each_moved_alone();
    assert_eq!(moved.len(), at_preset.len());

    for (name, settings) in moved {
        let recorded = recorded(&settings);
        assert_eq!(recorded.len(), at_preset.len());
        for ((was_named, was), (named, is)) in at_preset.iter().zip(&recorded) {
            assert_eq!(was_named, named);
            assert_eq!(was != is, named == name, "moving {name}, at {named}");
        }
    }
}

/// A year's cash flows and diluted shares, and the four balances of net debt
/// at the instants it opens and closes at.
fn flows() -> Vec<Row> {
    let balances = [
        (Concept::ShortTermDebt, "100"),
        (Concept::LongTermDebt, "900"),
        (Concept::CashAndEquivalents, "300"),
        (Concept::ShortTermInvestments, "100"),
    ];
    vec![
        row(
            year(COMPUTED_AT),
            &[
                (Concept::OperatingCashFlow, "800"),
                (Concept::CapitalExpenditure, "228"),
                (Concept::DilutedSharesWeightedAverage, "120"),
            ],
        ),
        row(instant("2023-12-31"), &balances),
        row(instant("2024-12-31"), &balances),
    ]
}

#[test]
fn the_forecasts_years_change_nothing_at_the_presets_and_matter_once_an_excess_growth_is_set() {
    let value = |settings: Settings, years: usize| {
        let settings = settings
            .with_discounted_cash_flow_years(years)
            .expect("a positive integer");
        figure(
            flows(),
            None,
            &settings,
            "discounted_cash_flow_value_per_share",
        )
    };

    let at_the_presets = value(Settings::preset(), 1);
    for years in [2, 10] {
        assert_eq!(value(Settings::preset(), years), at_the_presets, "{years}");
    }

    let with_an_excess = || {
        Settings::preset()
            .with_discounted_cash_flow_growth_rate("0.1")
            .expect("a rate above minus one")
    };
    assert_ne!(value(with_an_excess(), 1), value(with_an_excess(), 2));
}

#[test]
fn one_years_excess_moves_the_growth_rate_through_one_step_of_its_years_and_not_the_whole_rate() {
    let years = preset_years("dividend_growth_years");
    let over = |rows: Vec<Row>, years: u32| {
        let settings = Settings::preset()
            .with_dividend_growth_years(years)
            .expect("a positive integer");
        figure(rows, None, &settings, "dividend_growth_rate")
    };
    let doubled_each_year = 2_u64.pow(years);

    // A flat dividend, and a special at the year computed at that is the
    // dividend doubled once for each year of the preset.
    let special = || {
        declaring(years, |back| match back {
            0 => doubled_each_year.to_string(),
            _ => "1".into(),
        })
    };
    assert_eq!(over(special(), years), "1");
    assert_eq!(over(special(), 1), (doubled_each_year - 1).to_string());

    // A dividend that doubles each year, and skips the last raise.
    let skipped = || declaring(years, |back| 2_u64.pow(years - back.max(1)).to_string());
    assert_eq!(over(skipped(), 1), "0");
    let over_the_preset = over(skipped(), years);
    assert!(
        over_the_preset != "0" && !over_the_preset.starts_with('-'),
        "{over_the_preset}"
    );
}

#[test]
fn one_years_special_dividend_moves_the_base_by_one_part_in_the_base_years() {
    for years in [preset_years("dividend_discount_base_years"), 2] {
        let settings = Settings::preset()
            .with_dividend_discount_base_years(u16::try_from(years).expect("a few years"))
            .expect("an integer from two up");
        let value = |declared: &dyn Fn(u32) -> String| {
            figure(
                declaring(years - 1, declared),
                None,
                &settings,
                "dividend_discount_value_per_share",
            )
        };

        let regular = value(&|_| "1".into());
        // A special as large as the count of years, in one of them.
        let special = value(&|back| match back {
            1 => (1 + years).to_string(),
            _ => "1".into(),
        });
        // Each year declaring one more: that special shared among the years.
        let shared = value(&|_| "2".into());
        assert_eq!(special, shared, "{years}");
        assert_ne!(special, regular, "{years}");
    }
}

fn answered(date: &str) -> Answer {
    Answer::Price {
        date_asked: date.into(),
        trading_date: date.into(),
        close: "50".into(),
        retrieved_from: "https://example.invalid/prices".into(),
    }
}

/// A close of 50 at the valuation date and at the end of the year computed
/// at and of each of the `before` years before it, with a split on each of
/// `splits`.
fn closes(before: u32, splits: &[String]) -> Crossing {
    Crossing {
        cik: CIK.into(),
        ticker: "INVENTED".into(),
        at_valuation_date: answered(VALUATION),
        at_earlier_dates: (0..=before)
            .map(|back| answered(&format!("{}-12-31", COMPUTED_AT - back)))
            .collect(),
        splits: Splits::Listed {
            factors: splits
                .iter()
                .map(|date| SplitFactor {
                    date: date.as_str().into(),
                    factor: "2.0".into(),
                })
                .collect(),
        },
        close_currency: support::close_currency(),
    }
}

const RELATIVE_YIELD: &str = "relative_dividend_yield_per_share";

#[test]
fn a_special_dividend_in_one_past_year_moves_the_mean_by_one_part_in_the_years() {
    let years = preset_years("relative_dividend_yield_years");
    let relative = |declared: &dyn Fn(u32) -> String| {
        figure(
            declaring(years, declared),
            Some(closes(years, &[])),
            &Settings::preset(),
            RELATIVE_YIELD,
        )
    };

    let regular = relative(&|_| "1".into());
    // A special as large as the count of years, in the year before.
    let special = relative(&|back| match back {
        1 => (1 + years).to_string(),
        _ => "1".into(),
    });
    // Each past year declaring one more: that special shared among them.
    let shared = relative(&|back| match back {
        0 => "1".into(),
        _ => "2".into(),
    });
    assert_eq!(special, shared);
    assert_ne!(special, regular);
}

#[test]
fn a_split_the_preset_years_do_not_reach_makes_the_figure_absent_under_one_year_more() {
    let years = preset_years("relative_dividend_yield_years");
    let longer = years + 1;
    // In the middle of the earliest year the preset reads, so after the end
    // of the year before it, which only the longer window reads.
    let split = format!("{}-06-01", COMPUTED_AT - years);
    let under = |years: u32| {
        let settings = Settings::preset()
            .with_relative_dividend_yield_years(u16::try_from(years).expect("a few years"))
            .expect("a positive integer");
        let hand_over = handed(
            declaring(longer, |_| "1".into()),
            Some(closes(longer, std::slice::from_ref(&split))),
            &settings,
        );
        outcome(&hand_over, RELATIVE_YIELD)
    };

    assert!(matches!(under(years), Outcome::Value { .. }));
    assert!(matches!(under(longer), Outcome::Absent { .. }));

    let unsplit = handed(
        declaring(longer, |_| "1".into()),
        Some(closes(longer, &[])),
        &Settings::preset()
            .with_relative_dividend_yield_years(u16::try_from(longer).expect("a few years"))
            .expect("a positive integer"),
    );
    assert!(matches!(
        outcome(&unsplit, RELATIVE_YIELD),
        Outcome::Value { .. }
    ));
}
