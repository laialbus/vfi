//! Altman's fourth ratio as a caller reaches it: a history and a crossing in,
//! and at each year market capitalisation, at the count the year closes with,
//! over total liabilities at the year's close; or the reasons it has none.
//!
//! The figures are the proof of `docs/adr/altman-z-score.md`, worked by hand
//! over its history, beside `docs/adr/share-basis-rule-dates.md`'s preset
//! crossing with a close of 60, computed at the year, unless a test says
//! otherwise.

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

const NAME: &str = "altman_market_value_of_equity_to_total_liabilities";

/// The ratios that read no price, in formula order.
const UNPRICED: [&str; 3] = [
    "altman_working_capital_to_total_assets",
    "altman_retained_earnings_to_total_assets",
    "altman_ebit_to_total_assets",
];

const COUNT: Concept = Concept::SharesOutstanding;

const LIABILITIES: Concept = Concept::TotalLiabilities;

const OPENING: &str = "2023-12-31";

const E: &str = "2024-12-31";

const T: &str = "2025-06-30";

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
    duration("2024-01-01", E)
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
        row(instant(E), |concept| {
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

/// The worked history with each of `states` at the instant the year closes at.
fn closing_with(states: &[(Concept, Resolution)]) -> Vec<Row> {
    states.iter().fold(worked(), |rows, (concept, state)| {
        restated(rows, &instant(E), *concept, state.clone())
    })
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

fn answered(asked: &str, traded: &str, close: &str) -> Answer {
    Answer::Price {
        date_asked: asked.into(),
        trading_date: traded.into(),
        close: close.into(),
        retrieved_from: "https://example.invalid/prices".into(),
    }
}

fn split_by_four(date: &str) -> SplitFactor {
    SplitFactor {
        date: date.into(),
        factor: "4.0".into(),
    }
}

fn listed(dates: &[&str]) -> Splits {
    Splits::Listed {
        factors: dates.iter().map(|date| split_by_four(date)).collect(),
    }
}

/// A crossing, which cannot be built without `at_valuation_date`.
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

/// The preset crossing with the valuation date answered as `valuation` and
/// the split list `splits`.
fn preset_with(valuation: Answer, splits: Splits) -> Crossing {
    crossing(valuation, vec![answered(E, E, "50")], splits)
}

/// The preset crossing with the valuation date answered with `close`.
fn closing_at(close: &str) -> Crossing {
    preset_with(answered(T, T, close), listed(&[]))
}

/// The preset crossing with the split list `splits`.
fn split(splits: Splits) -> Crossing {
    preset_with(answered(T, T, "60"), splits)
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

/// The ratio at `period`.
fn ratio_at(rows: Vec<Row>, prices: Option<Crossing>, period: &Period) -> Outcome {
    outcome_at(&handed(rows, prices), period, NAME).expect("the ratio is stated at every duration")
}

/// The ratio at the year.
fn ratio(rows: Vec<Row>, prices: Option<Crossing>) -> Outcome {
    ratio_at(rows, prices, &year())
}

/// The ratio at the year beside the preset crossing.
fn priced(rows: Vec<Row>) -> Outcome {
    ratio(rows, Some(closing_at("60")))
}

/// The ratios that read no price, at the year.
fn unpriced(rows: Vec<Row>, prices: Option<Crossing>) -> [Outcome; 3] {
    let hand_over = handed(rows, prices);
    UNPRICED.map(|name| {
        outcome_at(&hand_over, &year(), name).expect("each ratio is stated at every duration")
    })
}

/// The one reason the ratio at the year of the worked history beside `prices`
/// is absent for.
fn the_one_reason(prices: Crossing) -> Reason {
    let Outcome::Absent { reasons } = ratio(worked(), Some(prices)) else {
        panic!("the ratio is absent");
    };
    let mut each = reasons.each();
    let first = each.next().expect("an absence has a reason").clone();
    assert_eq!(each.next(), None);
    first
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

/// `concept` is `Unknown` at `rows`' row at the instant the year closes at.
fn silent(rows: &[Row], concept: Concept) -> Reason {
    let row = rows
        .iter()
        .find(|row| row.period() == &instant(E))
        .expect("the history holds the closing instant");
    let reason = Reason::input_unknown(row, concept).expect("the concept is Unknown at the row");
    assert_eq!(
        reason.names(),
        &Names::InputUnknown {
            concept,
            period: instant(E),
        }
    );
    reason
}

/// Market capitalisation is 60 × 10, 600, and 600 over 500 is 1.2.
#[test]
fn the_ratio_is_market_capitalisation_over_total_liabilities_at_the_years_close() {
    assert_eq!(priced(worked()), figure("1.2"));
}

/// At the opening, 60 × 8 is 480, over 450. Each mixed reading is a figure
/// that looks real: 600 over 450 is `1.3…`, 480 over 500 `0.96`, and 60 × 9,
/// the mean count's 540, over 500 `1.08`.
#[test]
fn the_opening_balances_enter_no_figure() {
    for concept in [COUNT, LIABILITIES] {
        let rows = restated(worked(), &instant(OPENING), concept, value("1"));
        assert_eq!(priced(rows), figure("1.2"), "{concept:?}");
    }
    assert_eq!(priced(without(OPENING)), figure("1.2"));
}

/// 60 × 1 is 60, and 60 over 500 is 0.12.
#[test]
fn the_figure_moves_with_the_closing_count() {
    assert_eq!(priced(closing_with(&[(COUNT, value("1"))])), figure("0.12"));
}

/// 600 over 2000, twice the total assets of 1000, is 0.3.
#[test]
fn total_liabilities_above_total_assets_are_a_value() {
    assert_eq!(
        priced(closing_with(&[(LIABILITIES, value("2000"))])),
        figure("0.3")
    );
}

#[test]
fn a_close_of_zero_or_below_declines() {
    for close in ["0", "-1"] {
        assert_eq!(
            ratio(worked(), Some(closing_at(close))),
            declined("non_positive_close"),
            "{close}"
        );
    }
}

#[test]
fn a_count_of_zero_or_below_declines() {
    for count in ["0", "-10"] {
        assert_eq!(
            priced(closing_with(&[(COUNT, value(count))])),
            declined("non_positive_shares_outstanding"),
            "{count}"
        );
    }
}

/// 600 over −500 would be written `-1.2`.
#[test]
fn total_liabilities_of_zero_and_below_decline_under_a_condition_each() {
    for (liabilities, condition) in [
        ("0", "zero_total_liabilities"),
        ("-500", "negative_total_liabilities"),
    ] {
        assert_eq!(
            priced(closing_with(&[(LIABILITIES, value(liabilities))])),
            declined(condition),
            "{liabilities}"
        );
    }
}

#[test]
fn the_first_condition_that_holds_is_the_one_reason() {
    for (close, states, condition) in [
        (
            "0",
            [(COUNT, "0"), (LIABILITIES, "500")],
            "non_positive_close",
        ),
        (
            "0",
            [(COUNT, "10"), (LIABILITIES, "0")],
            "non_positive_close",
        ),
        (
            "0",
            [(COUNT, "10"), (Concept::TotalAssets, "0")],
            "non_positive_close",
        ),
        (
            "60",
            [(COUNT, "0"), (LIABILITIES, "0")],
            "non_positive_shares_outstanding",
        ),
        (
            "60",
            [(COUNT, "-10"), (LIABILITIES, "-500")],
            "non_positive_shares_outstanding",
        ),
    ] {
        let rows = closing_with(&states.map(|(concept, amount)| (concept, value(amount))));
        assert_eq!(
            ratio(rows, Some(closing_at(close))),
            declined(condition),
            "{close} beside {states:?}"
        );
    }
}

#[test]
fn total_assets_are_not_read_while_the_ratios_over_them_decline() {
    for (total_assets, condition) in [
        ("0", "zero_total_assets"),
        ("-1000", "negative_total_assets"),
    ] {
        let rows = closing_with(&[(Concept::TotalAssets, value(total_assets))]);
        assert_eq!(priced(rows.clone()), figure("1.2"), "{total_assets}");
        assert_eq!(
            unpriced(rows, Some(closing_at("60"))),
            [(); 3].map(|()| declined(condition)),
            "{total_assets}"
        );
    }
    assert_eq!(
        priced(closing_with(&[(Concept::TotalAssets, unknown())])),
        figure("1.2")
    );
}

#[test]
fn a_condition_is_asked_only_where_both_reads_and_the_price_read_gave_a_number() {
    for (concept, amount) in [(LIABILITIES, "0"), (LIABILITIES, "-500"), (COUNT, "0")] {
        assert_eq!(
            ratio(closing_with(&[(concept, value(amount))]), None),
            one(not_asked()),
            "{concept:?} {amount}"
        );
    }

    let rows = closing_with(&[(COUNT, unknown()), (LIABILITIES, value("0"))]);
    assert_eq!(
        ratio(rows.clone(), Some(closing_at("0"))),
        one(silent(&rows, COUNT))
    );
}

/// The first three are 150, 300 and 120 over 1000.
#[test]
fn no_crossing_is_not_asked_while_the_first_three_ratios_stand() {
    assert_eq!(ratio(worked(), None), one(not_asked()));
    assert_eq!(
        not_asked().names(),
        &Names::NoPrice {
            no_price: NoPrice::NotAsked {}
        }
    );
    assert_eq!(
        unpriced(worked(), None),
        ["0.15", "0.3", "0.12"].map(figure)
    );
}

#[test]
fn the_valuation_date_answered_with_an_absence_is_answered_absent_carrying_the_date_asked() {
    let absence = Answer::Absence {
        date_asked: T.into(),
        reason: fetch_analyze::Reason::NoClose {},
    };
    assert_eq!(
        the_one_reason(preset_with(absence, listed(&[]))).names(),
        &Names::NoPrice {
            no_price: NoPrice::AnsweredAbsent {
                date_asked: T.into()
            }
        }
    );
}

#[test]
fn the_split_list_absent_is_splits_absent() {
    let crossing = split(Splits::Absence {
        reason: fetch_analyze::Reason::NoKey {},
    });
    assert_eq!(
        the_one_reason(crossing.clone()),
        Reason::splits_absent(&crossing).expect("the split list is an absence")
    );
}

#[test]
fn the_valuation_date_alone_is_not_covered_and_never_date_not_asked() {
    let alone = crossing(answered(T, T, "60"), vec![], listed(&[]));
    assert_eq!(Reason::date_not_asked(&alone, T), None);
    assert_eq!(
        the_one_reason(alone).names(),
        &Names::BasisUnproven {
            basis_unproven: BasisUnproven::NotCovered {
                covered_range: CoveredRange {
                    from: T.into(),
                    through: T.into(),
                },
                period_end: E.into(),
                trading_date: T.into(),
            },
        }
    );
}

#[test]
fn a_split_on_or_after_the_years_end_is_split_within_naming_the_split() {
    for date in ["2025-03-14", E] {
        assert_eq!(
            the_one_reason(split(listed(&[date]))).names(),
            &Names::BasisUnproven {
                basis_unproven: BasisUnproven::SplitWithin {
                    split: split_by_four(date),
                    period_end: E.into(),
                    trading_date: T.into(),
                },
            },
            "{date}"
        );
    }
}

#[test]
fn a_split_inside_the_year_and_before_its_end_changes_nothing() {
    assert_eq!(
        ratio(worked(), Some(split(listed(&["2024-06-15"])))),
        figure("1.2")
    );
}

#[test]
fn the_paired_closes_trading_date_outside_the_grammar_declines() {
    assert_eq!(
        ratio(
            worked(),
            Some(preset_with(answered(T, "2025-6-30", "60"), listed(&[])))
        ),
        declined("share_basis_date_not_a_date")
    );
}

#[test]
fn a_close_or_an_input_outside_the_decimal_grammar_declines() {
    assert_eq!(
        ratio(worked(), Some(closing_at("1e2"))),
        declined("input_not_a_decimal")
    );
    for concept in [COUNT, LIABILITIES] {
        assert_eq!(
            priced(closing_with(&[(concept, value("1e2"))])),
            declined("input_not_a_decimal"),
            "{concept:?}"
        );
    }
}

#[test]
fn a_missing_closing_instant_gives_one_reason_for_each_read() {
    let reason = || Reason::no_period(year(), "closing_instant".into());
    assert_eq!(priced(without(E)), absent(reason(), vec![reason()]));
    assert_eq!(
        ratio(without(E), None),
        absent(reason(), vec![reason(), not_asked()])
    );
}

#[test]
fn each_input_unknown_is_named_alone_and_both_in_input_order() {
    for concept in [COUNT, LIABILITIES] {
        let rows = closing_with(&[(concept, unknown())]);
        assert_eq!(
            priced(rows.clone()),
            one(silent(&rows, concept)),
            "{concept:?}"
        );
    }

    let rows = closing_with(&[(COUNT, unknown()), (LIABILITIES, unknown())]);
    assert_eq!(
        priced(rows.clone()),
        absent(silent(&rows, COUNT), vec![silent(&rows, LIABILITIES)])
    );
}

#[test]
fn a_reads_reason_stands_before_the_price_reads() {
    let rows = closing_with(&[(COUNT, unknown())]);
    assert_eq!(
        ratio(rows.clone(), None),
        absent(silent(&rows, COUNT), vec![not_asked()])
    );
}

#[test]
fn inputs_of_other_ratios_unknown_leave_the_price_reads_reason_alone() {
    let rows = restated(
        closing_with(&[(Concept::RetainedEarnings, unknown())]),
        &year(),
        Concept::Revenue,
        unknown(),
    );
    assert_eq!(ratio(rows.clone(), None), one(not_asked()));
    let [_, retained_earnings, _] = unpriced(rows.clone(), None);
    assert_eq!(
        retained_earnings,
        one(silent(&rows, Concept::RetainedEarnings))
    );
}

#[test]
fn neither_the_preferred_claim_nor_debt_is_read() {
    let cases: [&[(Concept, Resolution)]; 3] = [
        &[(Concept::PreferredEquity, value("500"))],
        &[(Concept::PreferredEquity, unknown())],
        &[
            (Concept::ShortTermDebt, unknown()),
            (Concept::LongTermDebt, unknown()),
        ],
    ];
    for states in cases {
        assert_eq!(priced(closing_with(states)), figure("1.2"), "{states:?}");
    }
}

#[test]
fn a_filer_of_each_kind_has_the_ratio() {
    assert_eq!(Kind::ALL.len(), 5);
    for kind in Kind::ALL.iter().copied() {
        assert_eq!(priced(worked_of(kind)), figure("1.2"), "{kind:?}");
    }
}

#[test]
fn a_quarter_whose_every_input_is_unknown_gives_not_a_year_alone() {
    let quarter = duration("2024-10-01", E);
    let rows = [quarter.clone(), instant("2024-09-30"), instant(E)]
        .map(|period| row(period, |_| unknown()))
        .to_vec();
    assert_eq!(ratio_at(rows, None, &quarter), declined("not_a_year"));
}

#[test]
fn a_year_whose_start_is_outside_the_grammar_gives_start_not_a_date_alone() {
    let misdated = duration("2024-1-01", E);
    let mut rows = closing_with(&[(COUNT, unknown()), (LIABILITIES, unknown())]);
    rows[0] = row(misdated.clone(), |_| value("120"));
    assert_eq!(
        ratio_at(rows, None, &misdated),
        declined("start_not_a_date")
    );
}

#[test]
fn an_instant_carries_no_ratio() {
    let hand_over = handed(worked(), Some(closing_at("60")));
    for date in [OPENING, E] {
        assert_eq!(outcome_at(&hand_over, &instant(date), NAME), None, "{date}");
    }
}

#[test]
fn adding_the_ratio_adds_no_setting_and_keeps_the_version() {
    let premises = handed(worked(), Some(closing_at("60"))).premises().clone();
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
fn every_part_is_written_and_the_source_says_whose_method_it_is() {
    let [.., source] = parts(NAME);
    assert!(source.contains("It is one author's method."), "{source}");
}

#[test]
fn the_example_shows_the_figure_analyze_gives() {
    example_ends_with(NAME, priced(worked()));
}

/// Ten shares over 500 owed: at 50 the shares are worth what is owed.
#[test]
fn the_figure_moves_with_the_close_and_is_one_where_the_shares_are_worth_what_is_owed() {
    for (close, expected) in [("25", "0.5"), ("50", "1"), ("60", "1.2"), ("100", "2")] {
        assert_eq!(
            ratio(worked(), Some(closing_at(close))),
            figure(expected),
            "{close}"
        );
    }
}

#[test]
fn total_liabilities_of_zero_and_below_have_a_sentence_and_an_account_each() {
    for (name, sentence) in [
        ("zero_total_liabilities", "Total liabilities are zero"),
        (
            "negative_total_liabilities",
            "Total liabilities are below zero",
        ),
    ] {
        let [said, account] = condition(name);
        assert!(said.contains(sentence), "{said}");
        assert!(account.contains("blank"), "{account}");
        assert!(account.contains("Altman's Z-score"), "{account}");
    }
}

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

const TOTAL_ASSETS: ExplainedBy = ExplainedBy::Concept(Concept::TotalAssets);
const TOTAL_LIABILITIES: ExplainedBy = ExplainedBy::Concept(Concept::TotalLiabilities);
const PREFERRED: ExplainedBy = ExplainedBy::Concept(Concept::PreferredEquity);
const OUTSTANDING: ExplainedBy = ExplainedBy::Concept(Concept::SharesOutstanding);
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
fn it_names_each_term_it_uses() {
    names_its_terms(
        NAME,
        [
            &[
                ("market value", Term("market_capitalisation")),
                ("equity", Term("equity")),
                ("total liabilities", TOTAL_LIABILITIES),
            ],
            &[
                ("common shares", Term("common")),
                ("share price", Term("share_price")),
                (PASSAGE, TOTAL_ASSETS),
                (PASSAGE, Term("market_capitalisation")),
                (PASSAGE, Term("market")),
                (PASSAGE, Term("equity")),
                (PASSAGE, Term("debt")),
                (PASSAGE, TOTAL_LIABILITIES),
                ("Altman's Z-score", Z_SCORE),
                ("shares", Term("share")),
                ("total liabilities", TOTAL_LIABILITIES),
            ],
            &[],
            &[],
            &[
                ("shares", Term("share")),
                ("share price", Term("share_price")),
                ("preferred shares", PREFERRED),
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("investment companies", Term("investment_company")),
                ("liabilities", TOTAL_LIABILITIES),
            ],
            &[
                ("Z-score", Z_SCORE),
                (PASSAGE, Term("market_capitalisation")),
                (PASSAGE, Term("market")),
                (PASSAGE, Term("equity")),
                (PASSAGE, Term("book_value")),
                (PASSAGE, TOTAL_LIABILITIES),
            ],
        ],
        &[
            Term("market_capitalisation"),
            Term("equity"),
            TOTAL_LIABILITIES,
            Term("common"),
            Term("share_price"),
            TOTAL_ASSETS,
            Term("market"),
            Term("debt"),
            Z_SCORE,
            Term("share"),
            PREFERRED,
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
            Term("book_value"),
            Term("fraction_of_one"),
            Term("unadjusted_close"),
            Term("valuation_date"),
            OUTSTANDING,
            Term("instant"),
            Term("preferred_claim"),
        ],
    );
}

#[test]
fn the_conditions_on_total_liabilities_name_each_term_they_use() {
    a_condition_names_its_terms(
        "zero_total_liabilities",
        [
            &[("Total liabilities", TOTAL_LIABILITIES)],
            &[
                ("shares", Term("share")),
                ("balance sheet", Term("balance_sheet")),
                ("Altman's Z-score", Z_SCORE),
            ],
        ],
        &[
            TOTAL_LIABILITIES,
            Term("share"),
            Term("balance_sheet"),
            Z_SCORE,
        ],
    );
    a_condition_names_its_terms(
        "negative_total_liabilities",
        [
            &[("Total liabilities", TOTAL_LIABILITIES)],
            &[("shares", Term("share")), ("Altman's Z-score", Z_SCORE)],
        ],
        &[TOTAL_LIABILITIES, Term("share"), Z_SCORE],
    );
}
