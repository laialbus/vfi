//! Altman's first three ratios as a caller reaches them: a history in, and at
//! each year working capital, retained earnings and operating income, each
//! over total assets at the year's close; or the reasons each has none.
//!
//! The figures are the proof of `docs/adr/altman-z-score.md`, worked by hand
//! over its history, computed at the year with no crossing unless a test says
//! otherwise.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};
use vfi_contracts::fetch_analyze::{Answer, Crossing, Splits};

const CIK: &str = "0000320193";

const WORKING_CAPITAL: &str = "altman_working_capital_to_total_assets";

const RETAINED_EARNINGS: &str = "altman_retained_earnings_to_total_assets";

const EBIT: &str = "altman_ebit_to_total_assets";

const RATIOS: [&str; 3] = [WORKING_CAPITAL, RETAINED_EARNINGS, EBIT];

const OPENING: &str = "2023-12-31";

const CLOSING: &str = "2024-12-31";

const VALUATION: &str = "2025-06-30";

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

/// A row at `period` where each concept is what `stated` gives for it.
fn row(period: Period, stated: impl Fn(Concept) -> Resolution) -> Row {
    support::row_at(period, std::array::from_fn(|at| stated(Concept::ALL[at])))
}

/// The record's worked history: the year, then the instants it opens and
/// closes at. A concept the record states nothing for at a row is `7` there,
/// which no figure under test reads.
fn worked() -> Vec<Row> {
    vec![
        row(year(), |concept| {
            value(match concept {
                Concept::OperatingIncome => "120",
                Concept::Revenue => "1500",
                _ => "7",
            })
        }),
        row(instant(OPENING), |concept| {
            value(match concept {
                Concept::CurrentAssets => "300",
                Concept::CurrentLiabilities => "300",
                Concept::TotalAssets => "800",
                Concept::RetainedEarnings => "200",
                Concept::SharesOutstanding => "8",
                Concept::TotalLiabilities => "450",
                _ => "7",
            })
        }),
        row(instant(CLOSING), |concept| {
            value(match concept {
                Concept::CurrentAssets => "400",
                Concept::CurrentLiabilities => "250",
                Concept::TotalAssets => "1000",
                Concept::RetainedEarnings => "300",
                Concept::SharesOutstanding => "10",
                Concept::TotalLiabilities => "500",
                _ => "7",
            })
        }),
    ]
}

/// `rows` with `concept` as `state` at `period`, and nothing else changed.
fn restated(rows: Vec<Row>, period: &Period, concept: Concept, state: Resolution) -> Vec<Row> {
    assert!(rows.iter().any(|stated| stated.period() == period));
    rows.into_iter()
        .map(|stated| {
            if stated.period() == period {
                row(period.clone(), |other| {
                    if other == concept {
                        state.clone()
                    } else {
                        stated.of(other).clone()
                    }
                })
            } else {
                stated
            }
        })
        .collect()
}

/// The worked history with `concept` as `state` at the instant the year
/// closes at.
fn closing_with(concept: Concept, state: Resolution) -> Vec<Row> {
    restated(worked(), &instant(CLOSING), concept, state)
}

/// The worked history without the instant dated `date`.
fn without(date: &str) -> Vec<Row> {
    worked()
        .into_iter()
        .filter(|row| row.period() != &instant(date))
        .collect()
}

/// The worked history as a filer of `kind` states it: every concept v2 does
/// not apply to that kind `NotApplicable`.
fn worked_of(kind: Kind) -> Vec<Row> {
    worked()
        .into_iter()
        .map(|stated| {
            row(stated.period().clone(), |concept| {
                match concept.definition().applies_to.excluding(kind) {
                    Some(excluded) => Resolution::NotApplicable { excluded },
                    None => stated.of(concept).clone(),
                }
            })
        })
        .collect()
}

fn traded(date: &str, close: &str) -> Answer {
    Answer::Price {
        date_asked: date.into(),
        trading_date: date.into(),
        close: close.into(),
        retrieved_from: "https://example.invalid/prices".into(),
    }
}

/// The share-basis record's preset crossing, the valuation date answered with
/// `close`.
fn closing_at(close: &str) -> Crossing {
    Crossing {
        cik: CIK.into(),
        ticker: "VFI".into(),
        at_valuation_date: traded(VALUATION, close),
        at_earlier_dates: vec![traded(CLOSING, "60")],
        splits: Splits::Listed {
            factors: Vec::new(),
        },
        close_currency: support::close_currency(),
    }
}

fn handed(rows: Vec<Row>, prices: Option<Crossing>) -> HandOver {
    analyze(History::of(CIK.into(), rows), prices, &Settings::preset())
        .expect("every crossing here names the history's filer")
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

/// The three ratios at `period`, in the order of [`RATIOS`].
fn ratios_at(rows: Vec<Row>, prices: Option<Crossing>, period: &Period) -> [Outcome; 3] {
    let hand_over = handed(rows, prices);
    RATIOS.map(|name| {
        outcome_at(&hand_over, period, name).expect("each ratio is stated at every duration")
    })
}

/// The three ratios at the year, beside no crossing.
fn ratios(rows: Vec<Row>) -> [Outcome; 3] {
    ratios_at(rows, None, &year())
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

fn at<'a>(rows: &'a [Row], period: &Period) -> &'a Row {
    rows.iter()
        .find(|row| row.period() == period)
        .expect("the history holds the period")
}

/// `concept` is `Unknown` at `rows`' row at `period`.
fn silent(rows: &[Row], period: &Period, concept: Concept) -> Reason {
    Reason::input_unknown(at(rows, period), concept).expect("the concept is Unknown at the row")
}

/// `concept` is `NotApplicable` at `rows`' row at `period`.
fn inapplicable(rows: &[Row], period: &Period, concept: Concept) -> Reason {
    Reason::input_not_applicable(at(rows, period), concept)
        .expect("the concept is NotApplicable at the row")
}

/// Working capital is 400 − 250, 150. Over 1000, 150 is 0.15, 300 is 0.3 and
/// 120 is 0.12.
fn worked_figures() -> [Outcome; 3] {
    ["0.15", "0.3", "0.12"].map(figure)
}

#[test]
fn each_ratio_is_its_term_over_total_assets_at_the_years_close() {
    assert_eq!(ratios(worked()), worked_figures());
}

/// The closing 300 over the opening 800 would be written `0.375`, and over
/// 900, the mean of 800 and 1000, a third.
#[test]
fn the_opening_balances_enter_no_figure() {
    let [_, retained_earnings, _] = ratios(worked());
    assert_ne!(retained_earnings, figure("0.375"));
    assert_ne!(retained_earnings, figure(&format!("0.{}", "3".repeat(34))));
    assert_eq!(ratios(without(OPENING)), worked_figures());
}

#[test]
fn none_of_the_three_reads_a_price() {
    for close in ["60", "0"] {
        assert_eq!(
            ratios_at(worked(), Some(closing_at(close)), &year()),
            worked_figures(),
            "{close}"
        );
    }
}

/// Over 1000, 200 − 250 is −0.05, −400 is −0.4 and −80 is −0.08.
#[test]
fn a_negative_term_is_a_value_and_gives_its_ratio_with_its_sign() {
    let rows = restated(
        restated(
            closing_with(Concept::CurrentAssets, value("200")),
            &instant(CLOSING),
            Concept::RetainedEarnings,
            value("-400"),
        ),
        &year(),
        Concept::OperatingIncome,
        value("-80"),
    );
    assert_eq!(ratios(rows), ["-0.05", "-0.4", "-0.08"].map(figure));
}

#[test]
fn total_assets_of_zero_decline_each_ratio() {
    assert_eq!(
        ratios(closing_with(Concept::TotalAssets, value("0"))),
        [(); 3].map(|()| declined("zero_total_assets"))
    );
}

/// 150, 300 and 120 over −1000 would be written `-0.15`, `-0.3` and `-0.12`.
#[test]
fn total_assets_below_zero_decline_each_ratio_and_never_turn_its_sign() {
    assert_eq!(
        ratios(closing_with(Concept::TotalAssets, value("-1000"))),
        [(); 3].map(|()| declined("negative_total_assets"))
    );
}

/// 500 over 1000 is 0.5, and over −1000 is −0.5.
#[test]
fn liabilities_to_assets_keeps_its_signed_figure_beside_them() {
    for (total_assets, outcome) in [
        ("1000", figure("0.5")),
        ("0", declined("zero_total_assets")),
        ("-1000", figure("-0.5")),
    ] {
        let hand_over = handed(
            closing_with(Concept::TotalAssets, value(total_assets)),
            None,
        );
        assert_eq!(
            outcome_at(&hand_over, &instant(CLOSING), "liabilities_to_assets"),
            Some(outcome),
            "{total_assets}"
        );
    }
}

#[test]
fn a_condition_is_asked_only_where_every_read_gave_a_number() {
    let rows = restated(
        closing_with(Concept::TotalAssets, value("0")),
        &instant(CLOSING),
        Concept::RetainedEarnings,
        unknown(),
    );
    let reason = silent(&rows, &instant(CLOSING), Concept::RetainedEarnings);
    assert_eq!(
        ratios(rows),
        [
            declined("zero_total_assets"),
            one(reason),
            declined("zero_total_assets")
        ]
    );
}

#[test]
fn a_missing_closing_instant_gives_one_reason_for_each_balance_read_there() {
    let reason = || Reason::no_period(year(), "closing_instant".into());
    assert_eq!(
        ratios(without(CLOSING)),
        [
            absent(reason(), vec![reason(), reason()]),
            absent(reason(), vec![reason()]),
            one(reason())
        ]
    );
}

/// Retained earnings read as zero would write the second ratio `0`.
#[test]
fn each_input_unknown_in_turn_makes_absent_each_ratio_that_reads_it_and_no_other() {
    for (concept, period, reads_it) in [
        (
            Concept::CurrentAssets,
            instant(CLOSING),
            [true, false, false],
        ),
        (
            Concept::CurrentLiabilities,
            instant(CLOSING),
            [true, false, false],
        ),
        (Concept::TotalAssets, instant(CLOSING), [true, true, true]),
        (
            Concept::RetainedEarnings,
            instant(CLOSING),
            [false, true, false],
        ),
        (Concept::OperatingIncome, year(), [false, false, true]),
    ] {
        let rows = restated(worked(), &period, concept, unknown());
        let reason = silent(&rows, &period, concept);
        let mut expected = worked_figures();
        for (outcome, reads_it) in expected.iter_mut().zip(reads_it) {
            if reads_it {
                *outcome = one(reason.clone());
            }
        }
        assert_eq!(ratios(rows), expected, "{concept:?}");
    }
}

#[test]
fn two_unknown_inputs_give_two_reasons_in_input_order() {
    let closing = instant(CLOSING);
    let rows = restated(
        closing_with(Concept::TotalAssets, unknown()),
        &closing,
        Concept::CurrentAssets,
        unknown(),
    );
    let current_assets = silent(&rows, &closing, Concept::CurrentAssets);
    let total_assets = silent(&rows, &closing, Concept::TotalAssets);
    assert_eq!(
        ratios(rows),
        [
            absent(current_assets, vec![total_assets.clone()]),
            one(total_assets.clone()),
            one(total_assets)
        ]
    );
}

#[test]
fn total_assets_outside_the_grammar_decline_each_ratio() {
    assert_eq!(
        ratios(closing_with(Concept::TotalAssets, value("1e2"))),
        [(); 3].map(|()| declined("input_not_a_decimal"))
    );
}

#[test]
fn a_filer_of_each_kind_has_the_ratios_whose_concepts_apply_to_it() {
    let closing = instant(CLOSING);
    assert_eq!(Kind::ALL.len(), 5);
    for kind in Kind::ALL.iter().copied() {
        let rows = worked_of(kind);
        let no_working_capital = || {
            absent(
                inapplicable(&rows, &closing, Concept::CurrentAssets),
                vec![inapplicable(&rows, &closing, Concept::CurrentLiabilities)],
            )
        };
        let expected = match kind {
            Kind::Operating => worked_figures(),
            Kind::Reit => [no_working_capital(), figure("0.3"), figure("0.12")],
            Kind::Bank | Kind::Insurer | Kind::InvestmentCompany => [
                no_working_capital(),
                figure("0.3"),
                one(inapplicable(&rows, &year(), Concept::OperatingIncome)),
            ],
        };
        assert_eq!(ratios(rows.clone()), expected, "{kind:?}");
    }
}

#[test]
fn the_preferred_claim_is_not_read() {
    for state in [value("500"), unknown()] {
        assert_eq!(
            ratios(closing_with(Concept::PreferredEquity, state)),
            worked_figures()
        );
    }
}

#[test]
fn a_quarter_whose_every_input_is_unknown_gives_not_a_year_alone() {
    let quarter = duration("2024-10-01", CLOSING);
    let rows = [quarter.clone(), instant("2024-09-30"), instant(CLOSING)]
        .map(|period| row(period, |_| unknown()))
        .to_vec();
    assert_eq!(
        ratios_at(rows, None, &quarter),
        [(); 3].map(|()| declined("not_a_year"))
    );
}

#[test]
fn a_year_whose_start_is_outside_the_grammar_gives_start_not_a_date_alone() {
    let misdated = duration("2024-1-01", CLOSING);
    let mut rows = worked();
    rows[0] = row(misdated.clone(), |_| value("120"));
    assert_eq!(
        ratios_at(rows, None, &misdated),
        [(); 3].map(|()| declined("start_not_a_date"))
    );
}

#[test]
fn an_instant_carries_none_of_the_three() {
    let hand_over = handed(worked(), None);
    for date in [OPENING, CLOSING] {
        for name in RATIOS {
            assert_eq!(
                outcome_at(&hand_over, &instant(date), name),
                None,
                "{name} at {date}"
            );
        }
    }
}

#[test]
fn adding_the_ratios_adds_no_setting_and_keeps_the_version() {
    let premises = handed(worked(), None).premises().clone();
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
                    Run::Quoted { words, cited, .. } => format!("\"{words}\" ({cited})"),
                    Run::Place(place) => format!("{place:?}"),
                })
                .collect(),
        ),
    }
}

/// The six parts of `name` as a reader is shown them, each of them written.
fn parts(name: &str) -> [String; 6] {
    let metric = catalogue()
        .metrics
        .into_iter()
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
    .map(|part| shown(part).unwrap_or_else(|| panic!("{name} has a part not yet written")))
}

/// The figure as a reader is shown it, which the example in what `name`
/// measures ends with.
fn example_ends_with(name: &str, outcome: Outcome) {
    let Outcome::Value { figure, .. } = outcome else {
        panic!("{name} is a figure over the example's amounts");
    };
    let as_shown = shorter(&figure, Figure::Metric(name), catalogue().shown.digits)
        .expect("the catalogue holds the metric");
    let [_, measures, ..] = parts(name);
    assert!(
        measures.ends_with(&format!(" {}.", as_shown.characters())),
        "{name}: {measures}"
    );
}

/// The sentence and the account of the condition `name`, each written.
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

#[test]
fn every_part_of_the_three_is_written_and_each_source_says_whose_method_it_is() {
    for name in RATIOS {
        let [.., source] = parts(name);
        assert!(source.contains("It is one author's method."), "{source}");
    }
}

/// No passage the record quotes reads a high or a low figure of the three.
#[test]
fn how_to_read_a_high_or_a_low_figure_of_the_three_is_said_not_to_be_known() {
    for name in RATIOS {
        let [_, _, high, low, ..] = parts(name);
        for part in [high, low] {
            assert!(part.contains("the tool does not know"), "{name}: {part}");
        }
    }
}

#[test]
fn each_example_of_the_three_shows_the_figure_analyze_gives() {
    for (name, outcome) in RATIOS.into_iter().zip(ratios(worked())) {
        example_ends_with(name, outcome);
    }
}

#[test]
fn a_company_whose_income_is_above_zero_before_interest_and_tax_can_still_make_a_loss() {
    for net_income in ["-1", "1"] {
        let rows = restated(worked(), &year(), Concept::NetIncome, value(net_income));
        let hand_over = handed(rows, None);
        assert_eq!(
            outcome_at(&hand_over, &year(), EBIT),
            Some(figure("0.12")),
            "{net_income}"
        );
    }
}

#[test]
fn operating_income_is_read_from_the_year_alone() {
    let year_before = duration("2023-01-01", OPENING);
    for before in ["-900", "900"] {
        let mut rows = worked();
        rows.push(row(year_before.clone(), |_| value(before)));
        assert_eq!(ratios(rows), worked_figures(), "{before}");
    }
}

#[test]
fn total_assets_below_zero_have_a_sentence_and_an_account() {
    let [said, account] = condition("negative_total_assets");
    assert!(said.contains("Total assets are below zero"), "{said}");
    assert!(account.contains("blank"), "{account}");
}

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

const TOTAL_ASSETS: ExplainedBy = ExplainedBy::Concept(Concept::TotalAssets);
const CURRENT_ASSETS: ExplainedBy = ExplainedBy::Concept(Concept::CurrentAssets);
const CURRENT_LIABILITIES: ExplainedBy = ExplainedBy::Concept(Concept::CurrentLiabilities);
const RETAINED: ExplainedBy = ExplainedBy::Concept(Concept::RetainedEarnings);
const OPERATING_INCOME: ExplainedBy = ExplainedBy::Concept(Concept::OperatingIncome);
const INTEREST: ExplainedBy = ExplainedBy::Concept(Concept::InterestExpense);
const TAX: ExplainedBy = ExplainedBy::Concept(Concept::IncomeTaxExpense);
const Z_SCORE: ExplainedBy = ExplainedBy::Metric("altman_z_score");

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
fn the_first_ratio_names_each_term_it_uses() {
    names_its_terms(
        WORKING_CAPITAL,
        [
            &[
                ("working capital", Term("working_capital")),
                ("total assets", TOTAL_ASSETS),
            ],
            &[
                ("working capital", Term("working_capital")),
                ("Altman's Z-score", Z_SCORE),
                ("current assets", CURRENT_ASSETS),
                ("current liabilities", CURRENT_LIABILITIES),
                ("total assets", TOTAL_ASSETS),
            ],
            &[],
            &[],
            &[
                ("total assets", TOTAL_ASSETS),
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("investment companies", Term("investment_company")),
                ("real estate investment trusts", Term("reit")),
                ("current assets", CURRENT_ASSETS),
                ("current liabilities", CURRENT_LIABILITIES),
            ],
            &[
                ("Z-score", Z_SCORE),
                (PASSAGE, Term("working_capital")),
                (PASSAGE, TOTAL_ASSETS),
            ],
        ],
        &[
            Term("working_capital"),
            TOTAL_ASSETS,
            Z_SCORE,
            CURRENT_ASSETS,
            CURRENT_LIABILITIES,
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
            Term("reit"),
            Term("fraction_of_one"),
            Term("instant"),
        ],
    );
}

#[test]
fn the_second_ratio_names_each_term_it_uses() {
    names_its_terms(
        RETAINED_EARNINGS,
        [
            &[
                ("retained earnings", RETAINED),
                ("total assets", TOTAL_ASSETS),
            ],
            &[
                ("profit", Term("profit")),
                ("losses", Term("loss")),
                ("Altman's Z-score", Z_SCORE),
                ("retained earnings", RETAINED),
                ("total assets", TOTAL_ASSETS),
            ],
            &[],
            &[],
            &[
                ("retained earnings", RETAINED),
                (PASSAGE, Term("stock")),
                (PASSAGE, Term("dividend")),
                (PASSAGE, Term("declared")),
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("investment companies", Term("investment_company")),
                ("total assets", TOTAL_ASSETS),
            ],
            &[
                ("Z-score", Z_SCORE),
                (PASSAGE, RETAINED),
                (PASSAGE, TOTAL_ASSETS),
            ],
        ],
        &[
            RETAINED,
            TOTAL_ASSETS,
            Term("profit"),
            Term("loss"),
            Z_SCORE,
            Term("stock"),
            Term("dividend"),
            Term("declared"),
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
            Term("fraction_of_one"),
            Term("instant"),
        ],
    );
}

#[test]
fn the_third_ratio_names_each_term_it_uses() {
    names_its_terms(
        EBIT,
        [
            &[
                (
                    "earnings before interest and taxes",
                    Term("earnings_before_interest_and_tax"),
                ),
                ("total assets", TOTAL_ASSETS),
            ],
            &[
                ("interest", INTEREST),
                ("taxes", TAX),
                ("loss", Term("loss")),
                ("Altman's Z-score", Z_SCORE),
                ("operating income", OPERATING_INCOME),
                ("total assets", TOTAL_ASSETS),
            ],
            &[],
            &[],
            &[
                ("interest", INTEREST),
                ("taxes", TAX),
                ("loss", Term("loss")),
                ("total assets", TOTAL_ASSETS),
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("investment companies", Term("investment_company")),
                ("operating income", OPERATING_INCOME),
            ],
            &[
                ("Z-score", Z_SCORE),
                (PASSAGE, Term("earnings_before_interest_and_tax")),
                (PASSAGE, TOTAL_ASSETS),
            ],
        ],
        &[
            Term("earnings_before_interest_and_tax"),
            TOTAL_ASSETS,
            INTEREST,
            TAX,
            Term("loss"),
            Z_SCORE,
            OPERATING_INCOME,
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
            Term("fraction_of_one"),
            Term("instant"),
        ],
    );
}

#[test]
fn the_condition_on_total_assets_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "negative_total_assets",
        [&[("Total assets", TOTAL_ASSETS)], &[("loss", Term("loss"))]],
        &[TOTAL_ASSETS, Term("loss")],
    );
}
