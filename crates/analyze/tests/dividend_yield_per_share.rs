//! The dividend yield as a caller reaches it: a history and a crossing in, and
//! at each year the dividends declared per common share over the close at the
//! valuation date; or the reasons it has none.
//!
//! The figures are the proof of `docs/adr/dividend-yield.md`: the year 2024
//! with dividends declared per share of 1.5, beside
//! `docs/adr/share-basis-rule-dates.md`'s preset crossing with a close of 60,
//! computed at the year, unless a test says otherwise. Every earlier date is
//! answered with a close of 50, so a figure a past period end's close entered
//! would not be the figure pinned.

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

const NAME: &str = "dividend_yield_per_share";

const DIVIDEND: Concept = Concept::DividendsDeclaredPerShare;

const NEGATIVE: &str = "negative_dividends_declared_per_share";

const E: &str = "2024-12-31";

const T: &str = "2025-06-30";

fn duration(start: &str, end: &str) -> Period {
    Period::Duration {
        start: start.into(),
        end: end.into(),
    }
}

fn year() -> Period {
    duration("2024-01-01", E)
}

fn year_before() -> Period {
    duration("2023-01-01", "2023-12-31")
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

/// The year alone, declaring `amount` per share.
fn declaring(amount: &str) -> Vec<Row> {
    vec![row(year(), value(amount))]
}

/// The record's worked history: the year declaring 1.5 per share.
fn worked() -> Vec<Row> {
    declaring("1.5")
}

/// The worked history beside the year before it, declaring 1.2 per share.
fn two_years() -> Vec<Row> {
    vec![row(year_before(), value("1.2")), row(year(), value("1.5"))]
}

fn answered(asked: &str, traded: &str, close: &str) -> Answer {
    Answer::Price {
        date_asked: asked.into(),
        trading_date: traded.into(),
        close: close.into(),
        retrieved_from: "https://example.invalid/prices".into(),
    }
}

/// The valuation date answered with `close`, traded that day.
fn valued_at(close: &str) -> Answer {
    answered(T, T, close)
}

/// An earlier date answered with a close traded that day.
fn earlier(date: &str) -> Answer {
    answered(date, date, "50")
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

fn no_list() -> Splits {
    Splits::Absence {
        reason: fetch_analyze::Reason::NoKey {},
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

/// The preset crossing with the valuation date answered with `close`.
fn closing_at(close: &str) -> Crossing {
    crossing(valued_at(close), vec![earlier(E)], listed(&[]))
}

/// The preset crossing with the split list `splits`.
fn preset_with(splits: Splits) -> Crossing {
    crossing(valued_at("60"), vec![earlier(E)], splits)
}

fn preset() -> Crossing {
    preset_with(listed(&[]))
}

/// The preset crossing with the valuation date answered with an absence.
fn valuation_absent() -> Crossing {
    crossing(absence(T), vec![earlier(E)], listed(&[]))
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

/// The yield at `period`, from a history of `rows` beside `prices`, under the
/// preset.
fn yield_at(rows: Vec<Row>, prices: Option<Crossing>, period: &Period) -> Outcome {
    outcome_of(&handed(rows, &Settings::preset(), prices), NAME, period)
        .expect("the metric is stated at the duration given")
}

/// The yield at the year.
fn yielded(rows: Vec<Row>, prices: Option<Crossing>) -> Outcome {
    yield_at(rows, prices, &year())
}

/// The one reason the yield at `period` of `rows` beside `prices` is absent
/// for.
fn the_one_reason_at(rows: Vec<Row>, prices: Crossing, period: &Period) -> Reason {
    let Outcome::Absent { reasons } = yield_at(rows, Some(prices), period) else {
        panic!("the metric is absent");
    };
    let mut each = reasons.each();
    let first = each.next().expect("an absence has a reason").clone();
    assert_eq!(each.next(), None);
    first
}

/// The one reason the yield at the year of the worked history beside `prices`
/// is absent for.
fn the_one_reason(prices: Crossing) -> Reason {
    the_one_reason_at(worked(), prices, &year())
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

fn answered_absent() -> Names {
    Names::NoPrice {
        no_price: NoPrice::AnsweredAbsent {
            date_asked: T.into(),
        },
    }
}

/// The prices carried trade `from` through `through`, which does not reach
/// from `period_end` to the valuation date's close.
fn not_covered(from: &str, through: &str, period_end: &str) -> Names {
    Names::BasisUnproven {
        basis_unproven: BasisUnproven::NotCovered {
            covered_range: CoveredRange {
                from: from.into(),
                through: through.into(),
            },
            period_end: period_end.into(),
            trading_date: T.into(),
        },
    }
}

/// The split dated `date`, by its date and factor, stands on or after the
/// period end.
fn split_within(date: &str) -> Names {
    Names::BasisUnproven {
        basis_unproven: BasisUnproven::SplitWithin {
            split: SplitFactor {
                date: date.into(),
                factor: "4.0".into(),
            },
            period_end: E.into(),
            trading_date: T.into(),
        },
    }
}

/// 1.5 ÷ 60.
#[test]
fn the_years_dividend_over_the_close_is_two_and_a_half_hundredths() {
    assert_eq!(yielded(worked(), Some(preset())), figure("0.025"));
}

/// 2 ÷ 60 is one thirtieth, rounded once where it is written.
#[test]
fn a_quotient_that_does_not_terminate_is_written_to_the_one_precision() {
    let thirtieth = format!("0.0{}", "3".repeat(34));
    assert_eq!(yielded(declaring("2"), Some(preset())), figure(&thirtieth));
}

/// 1.2 ÷ 60 and 1.5 ÷ 60. Over each year's own close, 1.2 ÷ 40 and 1.5 ÷ 50
/// would both be written `0.03`.
#[test]
fn a_past_years_dividend_is_set_over_the_valuation_dates_close_and_no_other() {
    for close_then in ["40", "4000"] {
        let prices = crossing(
            valued_at("60"),
            vec![earlier(E), answered("2023-12-31", "2023-12-29", close_then)],
            listed(&[]),
        );
        let hand_over = handed(two_years(), &Settings::preset(), Some(prices));
        assert_eq!(
            outcome_of(&hand_over, NAME, &year_before()),
            Some(figure("0.02")),
            "{close_then}"
        );
        assert_eq!(
            outcome_of(&hand_over, NAME, &year()),
            Some(figure("0.025")),
            "{close_then}"
        );
    }
}

#[test]
fn an_earlier_year_no_price_was_asked_at_is_not_covered() {
    let reason = the_one_reason_at(two_years(), preset(), &year_before());
    assert_eq!(reason.names(), &not_covered(E, T, "2023-12-31"));
}

#[test]
fn a_year_declaring_nothing_yields_zero_and_meets_no_condition() {
    assert_eq!(yielded(declaring("0"), Some(preset())), figure("0"));
}

/// −1.5 ÷ 60 would be written `-0.025`.
#[test]
fn a_negative_dividend_declines_and_is_never_a_signed_yield() {
    assert_eq!(
        yielded(declaring("-1.5"), Some(preset())),
        declined(NEGATIVE)
    );
}

#[test]
fn a_close_of_zero_or_below_declines() {
    for close in ["0", "-1"] {
        assert_eq!(
            yielded(worked(), Some(closing_at(close))),
            declined("non_positive_close"),
            "{close}"
        );
    }
}

/// The dividend is asked first, so −1.5 ÷ −60 is never written as `0.025`.
#[test]
fn a_negative_dividend_beside_a_close_of_zero_or_below_gives_the_dividends_condition_alone() {
    for close in ["0", "-60"] {
        assert_eq!(
            yielded(declaring("-1.5"), Some(closing_at(close))),
            declined(NEGATIVE),
            "{close}"
        );
    }
}

#[test]
fn a_dividend_of_zero_beside_a_close_of_zero_declines_and_is_never_zero() {
    assert_eq!(
        yielded(declaring("0"), Some(closing_at("0"))),
        declined("non_positive_close")
    );
}

#[test]
fn no_crossing_is_not_asked() {
    assert_eq!(yielded(worked(), None), one(not_asked()));
}

/// A negative dividend beside no price says only that no price was asked,
/// and a dividend that was not read beside a close of zero says only that.
#[test]
fn no_condition_is_asked_unless_both_reads_gave_a_number() {
    assert_eq!(yielded(declaring("-1.5"), None), one(not_asked()));

    let rows = vec![row(year(), unknown())];
    let unknown_at_the_year =
        Reason::input_unknown(&rows[0], DIVIDEND).expect("the dividend is Unknown at the year");
    assert_eq!(
        yielded(rows, Some(closing_at("0"))),
        one(unknown_at_the_year)
    );
}

#[test]
fn the_valuation_date_answered_with_an_absence_is_answered_absent_carrying_the_date_asked() {
    assert_eq!(
        the_one_reason(valuation_absent()).names(),
        &answered_absent()
    );
}

#[test]
fn the_split_list_absent_is_splits_absent() {
    let crossing = preset_with(no_list());
    assert_eq!(
        yielded(worked(), Some(crossing.clone())),
        one(Reason::splits_absent(&crossing).expect("the split list is an absence"))
    );
}

#[test]
fn the_valuation_date_alone_is_not_covered_and_never_date_not_asked() {
    let alone = crossing(valued_at("60"), vec![], listed(&[]));
    assert_eq!(Reason::date_not_asked(&alone, T), None);
    assert_eq!(the_one_reason(alone).names(), &not_covered(T, T, E));
}

/// A dividend on one share basis is never set over a close on another.
#[test]
fn a_split_inside_the_span_is_split_within_naming_the_split() {
    let reason = the_one_reason(preset_with(listed(&["2025-03-14"])));
    assert_eq!(reason.names(), &split_within("2025-03-14"));
}

#[test]
fn a_split_dated_the_period_end_is_split_within() {
    let reason = the_one_reason(preset_with(listed(&[E])));
    assert_eq!(reason.names(), &split_within(E));
}

#[test]
fn a_split_the_day_before_the_period_end_leaves_the_figure() {
    assert_eq!(
        yielded(worked(), Some(preset_with(listed(&["2024-12-30"])))),
        figure("0.025")
    );
}

#[test]
fn the_paired_closes_trading_date_outside_the_grammar_declines() {
    let paired = crossing(
        answered(T, "2025-6-30", "60"),
        vec![earlier(E)],
        listed(&[]),
    );
    assert_eq!(
        yielded(worked(), Some(paired)),
        declined("share_basis_date_not_a_date")
    );
}

/// The year test asks first, so the end never reaches the share-basis rule.
#[test]
fn a_year_whose_end_is_outside_the_grammar_gives_end_not_a_date_and_never_the_rules_condition() {
    let unreadable = duration("2024-01-01", "2024-12-1");
    for prices in [None, Some(preset())] {
        assert_eq!(
            yield_at(
                vec![row(unreadable.clone(), value("1.5"))],
                prices,
                &unreadable
            ),
            declined("end_not_a_date")
        );
    }
}

#[test]
fn a_close_outside_the_decimal_grammar_declines() {
    assert_eq!(
        yielded(worked(), Some(closing_at("1e2"))),
        declined("input_not_a_decimal")
    );
}

#[test]
fn a_dividend_outside_the_decimal_grammar_declines_from_the_read() {
    assert_eq!(
        yielded(declaring("1e2"), Some(preset())),
        declined("input_not_a_decimal")
    );
}

/// 300 of dividends paid stands in the same row, and over the 7 shares beside
/// it would give a figure.
#[test]
fn an_unknown_dividend_is_input_unknown_alone_and_is_never_formed_from_dividends_paid() {
    let rows = vec![row(year(), unknown())];
    assert_eq!(rows[0].of(Concept::DividendsPaid), &value("300"));
    let unknown_at_the_year =
        Reason::input_unknown(&rows[0], DIVIDEND).expect("the dividend is Unknown at the year");
    assert_eq!(yielded(rows, Some(preset())), one(unknown_at_the_year));
}

#[test]
fn a_filer_of_each_kind_has_the_same_yield() {
    assert_eq!(Kind::ALL.len(), 5);
    for kind in Kind::ALL.iter().copied() {
        let rows: Vec<Row> = worked()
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
        assert!(
            matches!(rows[0].of(DIVIDEND), Resolution::Value { .. }),
            "{kind:?}"
        );
        assert_eq!(yielded(rows, Some(preset())), figure("0.025"), "{kind:?}");
    }
}

#[test]
fn a_quarter_whose_dividend_is_unknown_gives_not_a_year_alone_and_no_read_is_made() {
    let rows: Vec<Row> = worked()
        .into_iter()
        .chain([row(quarter(), unknown())])
        .collect();
    for prices in [None, Some(preset())] {
        assert_eq!(
            yield_at(rows.clone(), prices, &quarter()),
            declined("not_a_year")
        );
    }
}

/// 0.375 ÷ 60 would be written `0.00625`, about a quarter of the year's yield
/// with nothing to mark it.
#[test]
fn a_quarters_dividend_is_never_set_over_the_close() {
    let rows: Vec<Row> = worked()
        .into_iter()
        .chain([row(quarter(), value("0.375"))])
        .collect();
    assert_eq!(
        yield_at(rows, Some(preset()), &quarter()),
        declined("not_a_year")
    );
}

#[test]
fn the_reads_reason_comes_first_and_the_price_reads_follows() {
    let rows = vec![row(year(), unknown())];
    let unknown_at_the_year =
        Reason::input_unknown(&rows[0], DIVIDEND).expect("the dividend is Unknown at the year");
    assert_eq!(
        yielded(rows, None),
        absent(unknown_at_the_year, vec![not_asked()])
    );
}

#[test]
fn a_dividend_outside_the_decimal_grammar_does_not_stop_the_price_read() {
    let Outcome::Absent { reasons } = yielded(declaring("1e2"), Some(valuation_absent())) else {
        panic!("the metric is absent");
    };
    let mut each = reasons.each();
    assert_eq!(
        each.next(),
        Some(&Reason::declined("input_not_a_decimal".into()))
    );
    assert_eq!(each.next().map(Reason::names), Some(&answered_absent()));
    assert_eq!(each.next(), None);
}

#[test]
fn it_is_stated_at_every_duration_and_at_no_instant() {
    let instant = Period::Instant { at: E.into() };
    let rows: Vec<Row> = worked()
        .into_iter()
        .chain([
            row(quarter(), value("0.375")),
            row(instant.clone(), value("1.5")),
        ])
        .collect();
    let hand_over = handed(rows, &Settings::preset(), Some(preset()));
    assert_eq!(outcome_of(&hand_over, NAME, &instant), None);
    assert_eq!(outcome_of(&hand_over, NAME, &year()), Some(figure("0.025")));
    assert_eq!(
        outcome_of(&hand_over, NAME, &quarter()),
        Some(declined("not_a_year"))
    );
}

#[test]
fn it_reads_no_setting() {
    let settings = Settings::preset()
        .with_dividend_discount_growth_rate("0.09")
        .expect("a rate above minus one");
    assert_eq!(
        outcome_of(&handed(worked(), &settings, Some(preset())), NAME, &year()),
        Some(figure("0.025"))
    );
}

#[test]
fn adding_the_yield_adds_no_setting_and_keeps_the_version() {
    let premises = handed(worked(), &Settings::preset(), Some(preset()))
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
fn every_part_of_the_yield_is_written_and_its_source_says_whose_account_it_is() {
    let [.., source] = parts(NAME).map(|part| shown(&part).expect("the part is written"));
    for whose in ["one author's account", "one publisher's"] {
        assert!(source.contains(whose), "{source}");
    }
}

#[test]
fn how_a_high_yield_is_read_holds_the_publishers_caution_as_its_own_words() {
    let [_, _, high, ..] = parts(NAME);
    assert!(cautions(&high), "{high:?}");
}

#[test]
fn the_example_of_the_yield_shows_the_figure_analyze_gives() {
    let figure = as_shown(yielded(declaring("2"), Some(closing_at("50"))));
    let [_, measures, ..] = parts(NAME);
    let measures = shown(&measures).expect("the part is written");
    let expected = format!(
        "declared $2 a share, at a share price of $50, has a dividend yield of {figure}, which \
         is ${figure} of dividends for each $1 of the price."
    );
    assert!(measures.ends_with(&expected), "{measures}");
}

/// 1.5 ÷ 60, 1.5 ÷ 30 and 3 ÷ 60: a halved price and a doubled dividend give
/// one figure, and nothing in it says which it was.
#[test]
fn a_lower_close_gives_a_higher_yield_and_the_one_a_larger_dividend_gives() {
    assert_eq!(yielded(worked(), Some(closing_at("60"))), figure("0.025"));
    assert_eq!(yielded(worked(), Some(closing_at("30"))), figure("0.05"));
    assert_eq!(
        yielded(declaring("3"), Some(closing_at("60"))),
        figure("0.05")
    );
}

/// So a special dividend lifts its own year's yield and no other's, and a cut
/// the year after is not in the yield of the year before.
#[test]
fn a_years_dividend_moves_that_years_yield_alone() {
    for (before, at, yield_before, yield_at) in [
        ("1.2", "1.5", "0.02", "0.025"),
        ("2.4", "1.5", "0.04", "0.025"),
        ("1.2", "0.3", "0.02", "0.005"),
    ] {
        let prices = crossing(
            valued_at("60"),
            vec![earlier(E), earlier("2023-12-31")],
            listed(&[]),
        );
        let rows = vec![row(year_before(), value(before)), row(year(), value(at))];
        let hand_over = handed(rows, &Settings::preset(), Some(prices));
        assert_eq!(
            outcome_of(&hand_over, NAME, &year_before()),
            Some(figure(yield_before))
        );
        assert_eq!(
            outcome_of(&hand_over, NAME, &year()),
            Some(figure(yield_at))
        );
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
fn the_yield_names_each_term_it_uses() {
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
            ("dividends", Term("dividend")),
            ("share", Term("share")),
            ("share's price", Term("share_price")),
            (PASSAGE, Term("total_return")),
            (PASSAGE, Term("dividend")),
            (PASSAGE, Term("price_appreciation")),
        ],
        &[("dividend", Term("dividend")), ("shares", Term("share"))],
        &[
            ("dividend", Term("dividend")),
            ("shares", Term("share")),
            (PASSAGE, Term("upside")),
        ],
        &[
            ("dividend", Term("dividend")),
            ("share price", Term("share_price")),
            ("special dividend", Term("special_dividend")),
            (PASSAGE, Term("regular")),
            (PASSAGE, Term("dividend")),
            ("declared", Term("declared")),
            ("cut", Term("cut")),
            ("split", Term("split")),
            ("shares", Term("share")),
        ],
        &[
            (PASSAGE, Term("dividend_per_share")),
            (PASSAGE, Term("share_price")),
            ("dividend", Term("dividend")),
            ("declared", Term("declared")),
            ("financial year", Term("fiscal_year")),
        ],
    ];
    for ((part, words), expected) in parts.into_iter().zip(expected) {
        assert_eq!(named(words), expected, "{part}");
    }
    assert_eq!(
        metric.terms_named,
        [
            Term("declared"),
            Term("dividend"),
            Term("share"),
            Term("share_price"),
            Term("total_return"),
            Term("price_appreciation"),
            Term("upside"),
            Term("special_dividend"),
            Term("regular"),
            Term("cut"),
            Term("split"),
            Term("dividend_per_share"),
            Term("fiscal_year"),
            Term("common"),
            Term("unadjusted_close"),
            Term("valuation_date")
        ]
    );
}
