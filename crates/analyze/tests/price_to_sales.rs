//! Price/sales as a caller reaches it: a history and a crossing in, and at
//! each year market capitalisation over the averaged count over revenue; or
//! the reasons it has none.
//!
//! The figures are the proof of
//! `docs/adr/market-capitalisation-and-the-equity-multiples.md`: the year
//! 2024 with revenue of 12000, and the instants 2023-12-31 and 2024-12-31
//! with shares outstanding of 90 and 110, beside
//! `docs/adr/share-basis-rule-dates.md`'s preset crossing with a close of 60,
//! computed at the year, unless a test says otherwise.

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

const NAME: &str = "price_to_sales";

const COUNT: Concept = Concept::SharesOutstanding;

const REVENUE: Concept = Concept::Revenue;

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

/// A row at `period` with both concepts the metric reads as `state`, and
/// every other concept a value it does not read.
fn row(period: Period, state: Resolution) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| match Concept::ALL[at] {
            COUNT | REVENUE => state.clone(),
            _ => value("7"),
        }),
    )
}

/// The year, then the instants it opens and closes at, each holding its
/// state: revenue over the year, then the count opening and closing.
fn history_in([revenue, opening, closing]: [Resolution; 3]) -> Vec<Row> {
    vec![
        row(year(), revenue),
        row(instant(OPENING), opening),
        row(instant(E), closing),
    ]
}

/// The worked history with the count `opening` and `closing` and revenue of
/// `revenue`.
fn history(opening: &str, closing: &str, revenue: &str) -> Vec<Row> {
    history_in([value(revenue), value(opening), value(closing)])
}

/// The record's worked history.
fn worked() -> Vec<Row> {
    history("90", "110", "12000")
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
    answered(date, date, "60")
}

fn absence(date: &str) -> Answer {
    Answer::Absence {
        date_asked: date.into(),
        reason: fetch_analyze::Reason::NoClose {},
    }
}

fn split_by(date: &str, factor: &str) -> SplitFactor {
    SplitFactor {
        date: date.into(),
        factor: factor.into(),
    }
}

fn listed(dates: &[&str]) -> Splits {
    Splits::Listed {
        factors: dates.iter().map(|date| split_by(date, "4.0")).collect(),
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
    crossing(answered(T, T, close), vec![traded(E)], listed(&[]))
}

/// The preset crossing with the split list `splits`.
fn preset_with(splits: Splits) -> Crossing {
    crossing(traded(T), vec![traded(E)], splits)
}

fn preset() -> Crossing {
    preset_with(listed(&[]))
}

fn handed(rows: Vec<Row>, settings: &Settings, prices: Option<Crossing>) -> HandOver {
    analyze(History::of(CIK.into(), rows), prices, settings)
        .expect("every crossing here names the history's filer")
}

/// The metric's outcome at `period`, or none where the results there do not
/// hold it.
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

/// The metric at `period`, from a history of `rows` beside `prices`, under
/// the preset.
fn multiple_at(rows: Vec<Row>, prices: Option<Crossing>, period: &Period) -> Outcome {
    outcome_at(&handed(rows, &Settings::preset(), prices), period)
        .expect("the metric is stated at the duration given")
}

/// The metric at the year.
fn multiple(rows: Vec<Row>, prices: Option<Crossing>) -> Outcome {
    multiple_at(rows, prices, &year())
}

/// The one reason the metric at the year of the worked history beside
/// `prices` is absent for.
fn the_one_reason(prices: Crossing) -> Reason {
    let Outcome::Absent { reasons } = multiple(worked(), Some(prices)) else {
        panic!("the metric is absent");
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

/// The history lacks the instant the year is `sought_by`.
fn no_period(sought_by: &str) -> Reason {
    Reason::no_period(year(), sought_by.into())
}

/// The split dated `date`, by its date and factor, stands on or after the
/// period end.
fn split_within(date: &str) -> Names {
    Names::BasisUnproven {
        basis_unproven: BasisUnproven::SplitWithin {
            split: split_by(date, "4.0"),
            period_end: E.into(),
            trading_date: T.into(),
        },
    }
}

/// 60 × 90 is 5400 and 60 × 110 is 6600, whose mean is 6000, over 12000. The
/// closing count alone would give 6600 over 12000, written `0.55`.
#[test]
fn the_average_of_the_two_terms_over_revenue_is_a_half_and_never_the_closing_counts_figure() {
    let outcome = multiple(worked(), Some(preset()));
    assert_eq!(outcome, figure("0.5"));
    assert_ne!(outcome, figure("0.55"));
}

/// 60 × 45, the mean of 90 and 0, over 12000 would be written `0.225`.
#[test]
fn either_count_at_zero_or_below_declines_and_is_never_averaged_in() {
    for (opening, closing) in [("90", "0"), ("0", "110"), ("90", "-110"), ("-90", "110")] {
        assert_eq!(
            multiple(history(opening, closing, "12000"), Some(preset())),
            declined("non_positive_shares_outstanding"),
            "{opening} and {closing}"
        );
    }
}

#[test]
fn a_close_of_zero_or_below_declines() {
    for close in ["0", "-1"] {
        assert_eq!(
            multiple(worked(), Some(closing_at(close))),
            declined("non_positive_close"),
            "{close}"
        );
    }
}

#[test]
fn zero_revenue_declines_as_a_zero_divisor() {
    assert_eq!(
        multiple(history("90", "110", "0"), Some(preset())),
        declined("zero_revenue")
    );
}

/// 6000 over −12000 would be written `-0.5`, below every real multiple.
#[test]
fn negative_revenue_declines_and_is_never_a_signed_multiple() {
    assert_eq!(
        multiple(history("90", "110", "-12000"), Some(preset())),
        declined("negative_revenue")
    );
}

/// The conditions are asked in formula order: the close, the count, then
/// revenue at zero and below it.
#[test]
fn the_first_condition_that_holds_is_the_one_reason() {
    for (close, [opening, closing, revenue], condition) in [
        ("0", ["90", "0", "12000"], "non_positive_close"),
        ("0", ["90", "110", "0"], "non_positive_close"),
        ("-60", ["90", "110", "-12000"], "non_positive_close"),
        ("60", ["90", "0", "0"], "non_positive_shares_outstanding"),
        ("60", ["0", "110", "0"], "non_positive_shares_outstanding"),
        (
            "60",
            ["-90", "110", "-12000"],
            "non_positive_shares_outstanding",
        ),
    ] {
        assert_eq!(
            multiple(history(opening, closing, revenue), Some(closing_at(close))),
            declined(condition),
            "{close} beside {opening}, {closing} and {revenue}"
        );
    }
}

#[test]
fn no_crossing_is_not_asked() {
    assert_eq!(multiple(worked(), None), one(not_asked()));
}

#[test]
fn the_valuation_date_answered_with_an_absence_is_answered_absent_carrying_the_date_asked() {
    let reason = the_one_reason(crossing(absence(T), vec![traded(E)], listed(&[])));
    assert_eq!(
        reason.names(),
        &Names::NoPrice {
            no_price: NoPrice::AnsweredAbsent {
                date_asked: T.into()
            }
        }
    );
}

#[test]
fn the_valuation_date_alone_is_not_covered_and_never_date_not_asked() {
    let alone = crossing(traded(T), vec![], listed(&[]));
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
fn the_split_list_absent_is_splits_absent() {
    let crossing = preset_with(no_list());
    assert_eq!(
        multiple(worked(), Some(crossing.clone())),
        one(Reason::splits_absent(&crossing).expect("the split list is an absence"))
    );
}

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
fn a_split_the_day_before_the_period_end_is_a_half() {
    assert_eq!(
        multiple(worked(), Some(preset_with(listed(&["2024-12-30"])))),
        figure("0.5")
    );
}

/// The rule is asked once, with E the year's end, so a 2-for-1 split dated
/// 2024-06-15 passes it while the opening count, 55, stands on the basis
/// before the split and the closing count, 110, on the basis after. 60 × 55
/// is 3300 and 60 × 110 is 6600, whose mean is 4950, over 12000. On one
/// basis the counts are 110 and 110 and the figure `0.55`.
///
/// `docs/adr/market-capitalisation-and-the-equity-multiples.md` names this
/// exposure and leaves it open. A record that closes it changes this figure.
#[test]
fn a_split_before_the_period_end_that_the_rule_does_not_see_mixes_two_bases_in_the_average() {
    let splits = Splits::Listed {
        factors: vec![split_by("2024-06-15", "2.0")],
    };
    assert_eq!(
        multiple(history("55", "110", "12000"), Some(preset_with(splits))),
        figure("0.4125")
    );
}

#[test]
fn the_paired_closes_trading_date_outside_the_grammar_declines() {
    let paired = crossing(answered(T, "2025-6-30", "60"), vec![traded(E)], listed(&[]));
    assert_eq!(
        multiple(worked(), Some(paired)),
        declined("share_basis_date_not_a_date")
    );
}

#[test]
fn a_close_outside_the_decimal_grammar_declines() {
    assert_eq!(
        multiple(worked(), Some(closing_at("1e2"))),
        declined("input_not_a_decimal")
    );
}

#[test]
fn a_missing_opening_instant_comes_first_and_the_price_reads_reason_follows() {
    let rows: Vec<Row> = worked()
        .into_iter()
        .filter(|row| row.period() != &instant(OPENING))
        .collect();
    assert_eq!(
        multiple(rows.clone(), None),
        absent(no_period("opening_instant"), vec![not_asked()])
    );
    assert_eq!(
        multiple(rows, Some(preset())),
        one(no_period("opening_instant"))
    );
}

#[test]
fn a_missing_closing_instant_is_named_as_the_instant_it_is() {
    let rows: Vec<Row> = worked()
        .into_iter()
        .filter(|row| row.period() != &instant(E))
        .collect();
    assert_eq!(
        multiple(rows, Some(preset())),
        one(no_period("closing_instant"))
    );
}

#[test]
fn unknown_revenue_names_revenue_at_the_year_and_the_price_reads_reason_follows() {
    let rows = history_in([unknown(), value("90"), value("110")]);
    let silent = Reason::input_unknown(&rows[0], REVENUE).expect("revenue is Unknown at the year");
    assert_eq!(
        silent.names(),
        &Names::InputUnknown {
            concept: REVENUE,
            period: year(),
        }
    );
    assert_eq!(multiple(rows, None), absent(silent, vec![not_asked()]));
}

#[test]
fn every_read_is_made_in_input_order_and_the_price_read_last() {
    let rows = history_in([unknown(), unknown(), unknown()]);
    let unknown_at = |at: usize, concept| {
        Reason::input_unknown(&rows[at], concept).expect("the concept is Unknown at the row")
    };
    let [revenue, opening, closing] = [
        unknown_at(0, REVENUE),
        unknown_at(1, COUNT),
        unknown_at(2, COUNT),
    ];
    assert_eq!(
        opening.names(),
        &Names::InputUnknown {
            concept: COUNT,
            period: instant(OPENING),
        }
    );
    let crossing = preset_with(no_list());
    assert_eq!(
        multiple(rows.clone(), Some(crossing.clone())),
        absent(
            opening.clone(),
            vec![
                closing.clone(),
                revenue.clone(),
                Reason::splits_absent(&crossing).expect("the split list is an absence")
            ]
        )
    );
    assert_eq!(
        multiple(rows.clone(), None),
        absent(opening, vec![closing, revenue, not_asked()])
    );
}

#[test]
fn a_count_not_applicable_at_an_instant_is_named_there() {
    let excluded = Concept::ShortTermInvestments
        .definition()
        .applies_to
        .excluding(Kind::Bank)
        .expect("short-term investments do not apply to a bank");
    let rows = history_in([
        value("12000"),
        value("90"),
        Resolution::NotApplicable { excluded },
    ]);
    let not_applicable = Reason::input_not_applicable(&rows[2], COUNT)
        .expect("the count is NotApplicable at the closing instant");
    assert_eq!(multiple(rows, Some(preset())), one(not_applicable));
}

#[test]
fn an_input_outside_the_decimal_grammar_does_not_stop_the_price_read() {
    let crossing = preset_with(no_list());
    for [opening, closing, revenue] in [["9e1", "110", "12000"], ["90", "110", "12e3"]] {
        assert_eq!(
            multiple(history(opening, closing, revenue), Some(crossing.clone())),
            absent(
                Reason::declined("input_not_a_decimal".into()),
                vec![Reason::splits_absent(&crossing).expect("the split list is an absence")]
            ),
            "{opening}, {closing} and {revenue}"
        );
    }
}

/// A count or revenue of zero beside no price says only that no price was
/// asked, and revenue that was not read beside a close of zero says only
/// that.
#[test]
fn no_condition_is_asked_unless_every_read_and_the_price_read_gave_a_number() {
    for [opening, closing, revenue] in [
        ["90", "0", "12000"],
        ["90", "110", "0"],
        ["90", "110", "-12000"],
    ] {
        assert_eq!(
            multiple(history(opening, closing, revenue), None),
            one(not_asked()),
            "{opening}, {closing} and {revenue}"
        );
    }

    let rows = history_in([unknown(), value("0"), value("110")]);
    let silent = Reason::input_unknown(&rows[0], REVENUE).expect("revenue is Unknown at the year");
    assert_eq!(multiple(rows, Some(closing_at("0"))), one(silent));
}

#[test]
fn a_filer_of_each_kind_has_the_same_multiple() {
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
        for (at, concept) in [(0, REVENUE), (1, COUNT), (2, COUNT)] {
            assert!(
                matches!(rows[at].of(concept), Resolution::Value { .. }),
                "{kind:?} {concept:?}"
            );
        }
        assert_eq!(multiple(rows, Some(preset())), figure("0.5"), "{kind:?}");
    }
}

#[test]
fn a_quarter_whose_every_input_is_unknown_gives_not_a_year_alone_and_no_read_is_made() {
    let quarter = duration("2024-10-01", E);
    let rows = vec![
        row(quarter.clone(), unknown()),
        row(instant("2024-09-30"), unknown()),
        row(instant(E), unknown()),
    ];
    for prices in [None, Some(preset())] {
        assert_eq!(
            multiple_at(rows.clone(), prices, &quarter),
            declined("not_a_year")
        );
    }
}

#[test]
fn a_year_whose_start_is_outside_the_grammar_gives_start_not_a_date_alone() {
    let unreadable = duration("2024-1-01", E);
    let rows = vec![
        row(unreadable.clone(), unknown()),
        row(instant(OPENING), unknown()),
        row(instant(E), unknown()),
    ];
    for prices in [None, Some(preset())] {
        assert_eq!(
            multiple_at(rows.clone(), prices, &unreadable),
            declined("start_not_a_date")
        );
    }
}

#[test]
fn it_is_stated_at_every_duration_and_at_no_instant() {
    let quarter = duration("2024-10-01", E);
    let rows: Vec<Row> = worked()
        .into_iter()
        .chain([
            row(quarter.clone(), value("3000")),
            row(instant("2024-09-30"), value("100")),
        ])
        .collect();
    let hand_over = handed(rows, &Settings::preset(), Some(preset()));
    for at in [OPENING, "2024-09-30", E] {
        assert_eq!(outcome_at(&hand_over, &instant(at)), None, "{at}");
    }
    assert_eq!(outcome_at(&hand_over, &year()), Some(figure("0.5")));
    assert_eq!(
        outcome_at(&hand_over, &quarter),
        Some(declined("not_a_year"))
    );
}

#[test]
fn it_reads_no_setting() {
    let settings = Settings::preset()
        .with_dividend_discount_growth_rate("0.09")
        .expect("a rate above minus one");
    assert_eq!(
        outcome_at(&handed(worked(), &settings, Some(preset())), &year()),
        Some(figure("0.5"))
    );
}

#[test]
fn adding_the_multiple_adds_no_setting_and_keeps_the_version() {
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

#[test]
fn a_blank_for_want_of_a_price_is_said_to_be_no_fault_of_the_company() {
    let [.., misleads, _] = said();
    for told in [
        "no share price for the day chosen for prices",
        "None of these is a fault of the company.",
    ] {
        assert!(misleads.contains(told), "{misleads}");
    }
}

/// Whether `words` hold a passage that starts with `passage` as the source's
/// own words, from the chapter and the page `place` names.
fn quotes(words: &Words, passage: &str, place: &str) -> bool {
    let Words::Written(runs) = words else {
        return false;
    };
    runs.iter().any(|run| {
        matches!(run, Run::Quoted { words, cited, .. }
            if words.starts_with(passage)
                && cited.starts_with("Damodaran, A., Investment Valuation, 2nd ed.")
                && cited.contains("chapter 20,")
                && cited.ends_with(place))
    })
}

/// Each part that says how a figure is read gives the author's own words, his
/// caution beside them, whose account it is and that it is not advice.
#[test]
fn how_a_high_and_a_low_figure_are_read_is_the_authors_account_and_not_advice() {
    let [_, _, high, low, ..] = parts();
    for (part, passage, page, caution, caution_page) in [
        (
            high,
            "Firms with higher net margins, other things remaining equal,",
            "page 6",
            "the failure to control for differences across firms in costs",
            "page 2",
        ),
        (
            low,
            "other things remaining equal, firms that trade at low multiples",
            "page 1",
            "the failure to control for differences across firms in costs",
            "page 2",
        ),
    ] {
        assert!(quotes(&part, passage, page), "{part:?}");
        assert!(quotes(&part, caution, caution_page), "{part:?}");
        let words = shown(&part).expect("the part is written");
        for told in [
            "Damodaran",
            "one author's account, and not advice to buy or sell",
            "The tool gives no level of its own.",
        ] {
            assert!(words.contains(told), "{words}");
        }
    }
}

#[test]
fn the_source_names_the_book_and_whose_account_the_form_is() {
    let [.., source] = parts();
    assert!(
        quotes(
            &source,
            "the multiple of the market value of equity to the revenues of a firm",
            "page 2"
        ),
        "{source:?}"
    );
    let words = shown(&source).expect("the part is written");
    assert!(words.starts_with("Damodaran's book"), "{words}");
    assert!(words.ends_with("one author's account."), "{words}");
}

#[test]
fn the_example_shows_the_figure_analyze_gives() {
    let figure = as_shown(multiple(
        history("90", "110", "12000"),
        Some(closing_at("60")),
    ));
    let [_, measures, ..] = said();
    let expected = format!(
        "has 90 shares at the start of the year and 110 at its end. Its sales in the year are \
         $12,000. At a share price of $60, its price to sales is {figure}."
    );
    assert!(measures.ends_with(&expected), "{measures}");
}

#[test]
fn the_figure_is_one_where_the_shares_are_worth_the_years_sales() {
    assert_eq!(
        multiple(history("90", "110", "6000"), Some(preset())),
        figure("1")
    );
}

/// The closing count alone would give `0.55` where it rose over the year, and
/// `0.45` where it fell.
#[test]
fn shares_issued_in_the_year_make_the_figure_read_low_and_shares_bought_back_high() {
    let averaged = figure("0.5");
    for (opening, closing, at_the_closing_count) in [("90", "110", "0.55"), ("110", "90", "0.45")] {
        assert_eq!(
            multiple(history(opening, closing, "12000"), Some(preset())),
            averaged
        );
        assert_eq!(
            multiple(history(closing, closing, "12000"), Some(preset())),
            figure(at_the_closing_count)
        );
    }
}

/// Every concept but the count and revenue at a loss or a large debt, and the
/// figure as it was.
#[test]
fn a_companys_costs_its_loss_and_its_debt_change_nothing() {
    let rows: Vec<Row> = worked()
        .into_iter()
        .map(|stated| {
            support::row_at(
                stated.period().clone(),
                std::array::from_fn(|at| match Concept::ALL[at] {
                    read @ (COUNT | REVENUE) => stated.of(read).clone(),
                    Concept::NetIncome | Concept::OperatingIncome => value("-9000"),
                    _ => value("9000"),
                }),
            )
        })
        .collect();
    assert_eq!(multiple(rows, Some(preset())), figure("0.5"));
}

/// Read by a price, by an enterprise value, by Altman's ratio and score, and
/// divided by in Graham's second price.
#[test]
fn the_condition_on_the_count_is_said_so_as_to_hold_for_every_metric_that_asks_it() {
    let [said, account] = condition("non_positive_shares_outstanding");
    assert_eq!(
        asking("non_positive_shares_outstanding"),
        [
            "price_to_common_book",
            NAME,
            "price_to_free_cash_flow",
            "enterprise_value_to_ebit",
            "enterprise_value_to_ebitda",
            "altman_market_value_of_equity_to_total_liabilities",
            "altman_z_score",
            "graham_working_capital_buying_point",
            "price_to_graham_working_capital_buying_point",
        ]
    );
    assert!(
        account.starts_with("This figure, or a part of it,"),
        "{account}"
    );
    for words in [said, account] {
        for of_some_alone in ["average", "price", "sales", "year"] {
            assert!(!words.contains(of_some_alone), "{words}");
        }
    }
}

#[test]
fn the_condition_below_zero_is_this_figures_alone_and_speaks_of_sales() {
    let [said, account] = condition("negative_revenue");
    assert_eq!(asking("negative_revenue"), [NAME]);
    assert_eq!(said, "Sales for the year were below zero.");
    assert!(account.contains("sales"), "{account}");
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
            &[("sales", ExplainedBy::Concept(Concept::Revenue))],
            &[
                ("common shares", Term("common")),
                ("share price", Term("share_price")),
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
                ("shares", Term("share")),
            ],
            &[
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
                (PASSAGE, ExplainedBy::Metric("net_margin")),
                ("profit", Term("profit")),
                (PASSAGE, Term("margin")),
                (PASSAGE, Term("valuation")),
            ],
            &[
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
                (PASSAGE, Term("multiple")),
                (PASSAGE, Term("profit")),
                (PASSAGE, Term("margin")),
                (PASSAGE, Term("valuation")),
            ],
            &[
                ("profit", Term("profit")),
                (PASSAGE, Term("earnings")),
                (PASSAGE, Term("cash_flow")),
                ("debt", Term("debt")),
                ("shares", Term("share")),
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
                (PASSAGE, Term("levered")),
                ("shares", Term("share")),
                ("issued", Term("issue")),
                ("bought shares back", Term("buying_back_shares")),
                ("split", Term("split")),
                ("common share", Term("common")),
                ("shares", Term("share")),
                ("bank", Term("bank")),
                ("interest", ExplainedBy::Concept(Concept::InterestExpense)),
                ("share price", Term("share_price")),
                ("quarter", Term("quarter")),
                ("filings", Term("filing")),
                ("share price", Term("share_price")),
                ("shares", Term("share")),
                ("split", Term("split")),
                ("filings", Term("filing")),
                ("currency", Term("currency")),
            ],
            &[
                ("Valuation", Term("valuation")),
                (PASSAGE, Term("multiple")),
                (PASSAGE, Term("market_capitalisation")),
                (PASSAGE, Term("market")),
                (PASSAGE, Term("equity")),
                (PASSAGE, ExplainedBy::Concept(Concept::Revenue)),
                ("shares", Term("share")),
                ("share price", Term("share_price")),
                ("common shares", Term("common")),
                ("sales", ExplainedBy::Concept(Concept::Revenue)),
            ],
        ],
        &[
            ExplainedBy::Concept(Concept::Revenue),
            Term("common"),
            Term("share_price"),
            Term("share"),
            ExplainedBy::Metric("net_margin"),
            Term("profit"),
            Term("margin"),
            Term("valuation"),
            Term("multiple"),
            Term("earnings"),
            Term("cash_flow"),
            Term("debt"),
            Term("levered"),
            Term("issue"),
            Term("buying_back_shares"),
            Term("split"),
            Term("bank"),
            ExplainedBy::Concept(Concept::InterestExpense),
            Term("quarter"),
            Term("filing"),
            Term("currency"),
            Term("market_capitalisation"),
            Term("market"),
            Term("equity"),
            Term("unadjusted_close"),
            Term("valuation_date"),
            ExplainedBy::Concept(Concept::SharesOutstanding),
            Term("instant"),
        ],
    );
}

#[test]
fn the_condition_on_the_count_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "non_positive_shares_outstanding",
        [
            &[("shares", Term("share"))],
            &[("common shares", Term("common")), ("shares", Term("share"))],
        ],
        &[Term("share"), Term("common")],
    );
}
