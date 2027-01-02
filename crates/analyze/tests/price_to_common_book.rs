//! Price/book as a caller reaches it: a history and a crossing in, and at
//! each instant market capitalisation over common equity; or the reasons it
//! has none.
//!
//! The figures are the proof of
//! `docs/adr/market-capitalisation-and-the-equity-multiples.md`: the instants
//! 2023-12-31 and 2024-12-31 with shares outstanding of 90 and 110,
//! shareholders' equity of 2000 and 2400 and preferred equity of 200 and 200,
//! beside `docs/adr/share-basis-rule-dates.md`'s preset crossing with a close
//! of 60, computed at 2024-12-31, unless a test says otherwise.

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

const NAME: &str = "price_to_common_book";

const COUNT: Concept = Concept::SharesOutstanding;

const EQUITY: Concept = Concept::ShareholdersEquity;

const PREFERRED: Concept = Concept::PreferredEquity;

const OPENING: &str = "2023-12-31";

const E: &str = "2024-12-31";

const QUARTER_END: &str = "2024-09-30";

const T: &str = "2025-06-30";

fn instant(at: &str) -> Period {
    Period::Instant { at: at.into() }
}

fn year() -> Period {
    Period::Duration {
        start: "2024-01-01".into(),
        end: E.into(),
    }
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

/// A row at `period` with the three balances the metric reads as given, in
/// input order, and every other concept a value it does not read.
fn row(period: Period, [count, equity, preferred]: [Resolution; 3]) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| match Concept::ALL[at] {
            COUNT => count.clone(),
            EQUITY => equity.clone(),
            PREFERRED => preferred.clone(),
            _ => value("7"),
        }),
    )
}

/// The instant dated `at` with shares outstanding, shareholders' equity and
/// preferred equity as given.
fn balances(at: &str, amounts: [&str; 3]) -> Row {
    row(instant(at), amounts.map(value))
}

fn opening() -> Row {
    balances(OPENING, ["90", "2000", "200"])
}

/// The worked history with the instant 2024-12-31 holding `amounts`.
fn closing_with(amounts: [&str; 3]) -> Vec<Row> {
    vec![opening(), balances(E, amounts)]
}

/// The worked history with the instant 2024-12-31 holding `states`.
fn closing_in(states: [Resolution; 3]) -> Vec<Row> {
    vec![opening(), row(instant(E), states)]
}

/// The record's worked history, opening then closing.
fn worked() -> Vec<Row> {
    closing_with(["110", "2400", "200"])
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

/// The metric at the instant dated `at`, from a history of `rows` beside
/// `prices`, under the preset.
fn multiple_at(rows: Vec<Row>, prices: Option<Crossing>, at: &str) -> Outcome {
    outcome_at(&handed(rows, &Settings::preset(), prices), &instant(at))
        .expect("the metric is stated at the instant given")
}

/// The metric at 2024-12-31.
fn multiple(rows: Vec<Row>, prices: Option<Crossing>) -> Outcome {
    multiple_at(rows, prices, E)
}

/// The one reason the metric at the instant dated `at` is absent for.
fn the_one_reason_at(rows: Vec<Row>, prices: Crossing, at: &str) -> Reason {
    let Outcome::Absent { reasons } = multiple_at(rows, Some(prices), at) else {
        panic!("the metric is absent");
    };
    let mut each = reasons.each();
    let first = each.next().expect("an absence has a reason").clone();
    assert_eq!(each.next(), None);
    first
}

/// The one reason the metric at 2024-12-31 of the worked history beside
/// `prices` is absent for.
fn the_one_reason(prices: Crossing) -> Reason {
    the_one_reason_at(worked(), prices, E)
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

/// The prices answered trade `from` through `through`, which does not reach
/// both `period_end` and the valuation date's close.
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

/// The split dated `date`, by its date and factor, stands on or after
/// 2024-12-31.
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

/// 60 × 110 is 6600, and 2400 less 200 is 2200.
#[test]
fn market_capitalisation_over_common_equity_is_three() {
    assert_eq!(multiple(worked(), Some(preset())), figure("3"));
}

/// 6600 over 2400. A preferred equity of zero is a number that was read.
#[test]
fn a_zero_preferred_equity_leaves_the_whole_of_shareholders_equity() {
    assert_eq!(
        multiple(closing_with(["110", "2400", "0"]), Some(preset())),
        figure("2.75")
    );
}

/// The caller asked no date at or before 2023-12-31, so its E is outside the
/// range the prices cover: 60 × 90 over 1800 is never written as `3`.
#[test]
fn the_earlier_instant_is_not_covered_and_never_a_figure() {
    assert_eq!(
        the_one_reason_at(worked(), preset(), OPENING).names(),
        &not_covered(E, T, OPENING)
    );
}

#[test]
fn a_quarter_end_instant_is_computed_at_once_a_price_at_or_before_it_is_answered() {
    let rows: Vec<Row> = worked()
        .into_iter()
        .chain([balances(QUARTER_END, ["110", "2400", "200"])])
        .collect();
    assert_eq!(
        the_one_reason_at(rows.clone(), preset(), QUARTER_END).names(),
        &not_covered(E, T, QUARTER_END)
    );

    let reaching = crossing(traded(T), vec![traded(E), traded(QUARTER_END)], listed(&[]));
    assert_eq!(multiple_at(rows, Some(reaching), QUARTER_END), figure("3"));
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

/// 0 over 2200 would be written `0`, the multiple of a filer that is free.
#[test]
fn a_count_of_zero_or_below_declines_and_is_never_a_multiple_of_zero() {
    for count in ["0", "-110"] {
        assert_eq!(
            multiple(closing_with([count, "2400", "200"]), Some(preset())),
            declined("non_positive_shares_outstanding"),
            "{count}"
        );
    }
}

#[test]
fn only_the_instants_own_row_is_read() {
    let zero_before = vec![
        balances(OPENING, ["0", "2000", "200"]),
        balances(E, ["110", "2400", "200"]),
    ];
    assert_eq!(multiple(zero_before, Some(preset())), figure("3"));

    let silent_before = vec![
        row(instant(OPENING), [unknown(), unknown(), unknown()]),
        balances(E, ["110", "2400", "200"]),
    ];
    assert_eq!(multiple(silent_before, Some(preset())), figure("3"));
}

#[test]
fn a_zero_common_equity_declines_as_a_zero_divisor() {
    assert_eq!(
        multiple(closing_with(["110", "200", "200"]), Some(preset())),
        declined("zero_common_equity")
    );
}

/// 6600 over −100 would be written `-66`, below every real multiple.
#[test]
fn a_negative_common_equity_declines_and_is_never_a_signed_multiple() {
    assert_eq!(
        multiple(closing_with(["110", "100", "200"]), Some(preset())),
        declined("negative_common_equity")
    );
}

/// The conditions are asked in formula order: the close, the count, then the
/// common equity at zero and below it.
#[test]
fn the_first_condition_that_holds_is_the_one_reason() {
    for (close, amounts, condition) in [
        ("0", ["0", "2400", "200"], "non_positive_close"),
        ("0", ["110", "200", "200"], "non_positive_close"),
        ("-60", ["110", "100", "200"], "non_positive_close"),
        ("60", ["0", "200", "200"], "non_positive_shares_outstanding"),
        (
            "60",
            ["-110", "100", "200"],
            "non_positive_shares_outstanding",
        ),
    ] {
        assert_eq!(
            multiple(closing_with(amounts), Some(closing_at(close))),
            declined(condition),
            "{close} beside {amounts:?}"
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
    assert_eq!(the_one_reason(alone).names(), &not_covered(T, T, E));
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
fn a_split_dated_the_instant_is_split_within() {
    let reason = the_one_reason(preset_with(listed(&[E])));
    assert_eq!(reason.names(), &split_within(E));
}

#[test]
fn a_split_the_day_before_the_instant_is_three() {
    assert_eq!(
        multiple(worked(), Some(preset_with(listed(&["2024-12-30"])))),
        figure("3")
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

/// E is the instant's own date, read through the one grammar.
#[test]
fn an_instant_dated_outside_the_grammar_declines() {
    let unreadable = "2024-12-1";
    let rows: Vec<Row> = worked()
        .into_iter()
        .chain([balances(unreadable, ["110", "2400", "200"])])
        .collect();
    assert_eq!(
        multiple_at(rows, Some(preset()), unreadable),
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
fn a_filer_silent_on_preferred_equity_has_no_multiple_and_the_price_reads_reason_follows() {
    let rows = closing_in([value("110"), value("2400"), unknown()]);
    let silent = Reason::input_unknown(&rows[1], PREFERRED)
        .expect("preferred equity is Unknown at the instant");
    assert_eq!(
        silent.names(),
        &Names::InputUnknown {
            concept: PREFERRED,
            period: instant(E),
        }
    );
    assert_eq!(multiple(rows.clone(), Some(preset())), one(silent.clone()));
    assert_eq!(multiple(rows, None), absent(silent, vec![not_asked()]));
}

#[test]
fn every_read_is_made_in_input_order_and_the_price_read_last() {
    let rows = closing_in([unknown(), unknown(), unknown()]);
    let [count, equity, preferred] = [COUNT, EQUITY, PREFERRED].map(|concept| {
        Reason::input_unknown(&rows[1], concept).expect("the concept is Unknown at the instant")
    });
    let crossing = preset_with(no_list());
    assert_eq!(
        multiple(rows.clone(), Some(crossing.clone())),
        absent(
            count.clone(),
            vec![
                equity.clone(),
                preferred.clone(),
                Reason::splits_absent(&crossing).expect("the split list is an absence")
            ]
        )
    );
    assert_eq!(
        multiple(rows, None),
        absent(count, vec![equity, preferred, not_asked()])
    );
}

#[test]
fn a_concept_not_applicable_at_the_instant_is_named_there() {
    let excluded = Concept::ShortTermInvestments
        .definition()
        .applies_to
        .excluding(Kind::Bank)
        .expect("short-term investments do not apply to a bank");
    let rows = closing_in([
        Resolution::NotApplicable { excluded },
        value("2400"),
        value("200"),
    ]);
    let not_applicable = Reason::input_not_applicable(&rows[1], COUNT)
        .expect("the count is NotApplicable at the instant");
    assert_eq!(multiple(rows, Some(preset())), one(not_applicable));
}

#[test]
fn a_balance_outside_the_decimal_grammar_does_not_stop_the_price_read() {
    let crossing = preset_with(no_list());
    assert_eq!(
        multiple(closing_with(["110", "24e2", "200"]), Some(crossing.clone())),
        absent(
            Reason::declined("input_not_a_decimal".into()),
            vec![Reason::splits_absent(&crossing).expect("the split list is an absence")]
        )
    );
}

/// A count of zero beside no price says only that no price was asked, and a
/// balance that was not read beside a close of zero says only that.
#[test]
fn no_condition_is_asked_unless_every_read_and_the_price_read_gave_a_number() {
    for amounts in [
        ["0", "2400", "200"],
        ["110", "200", "200"],
        ["110", "100", "200"],
    ] {
        assert_eq!(
            multiple(closing_with(amounts), None),
            one(not_asked()),
            "{amounts:?}"
        );
    }

    let rows = closing_in([value("0"), value("200"), unknown()]);
    let silent = Reason::input_unknown(&rows[1], PREFERRED)
        .expect("preferred equity is Unknown at the instant");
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
        for concept in [COUNT, EQUITY, PREFERRED] {
            assert!(
                matches!(rows[1].of(concept), Resolution::Value { .. }),
                "{kind:?} {concept:?}"
            );
        }
        assert_eq!(multiple(rows, Some(preset())), figure("3"), "{kind:?}");
    }
}

#[test]
fn it_is_stated_at_every_instant_and_at_no_duration() {
    let rows: Vec<Row> = worked()
        .into_iter()
        .chain([
            balances(QUARTER_END, ["110", "2400", "200"]),
            row(year(), [value("110"), value("2400"), value("200")]),
        ])
        .collect();
    let hand_over = handed(rows, &Settings::preset(), Some(preset()));
    assert_eq!(outcome_at(&hand_over, &year()), None);
    assert_eq!(outcome_at(&hand_over, &instant(E)), Some(figure("3")));
    for at in [OPENING, QUARTER_END] {
        assert!(
            matches!(
                outcome_at(&hand_over, &instant(at)),
                Some(Outcome::Absent { .. })
            ),
            "{at}"
        );
    }
}

#[test]
fn it_reads_no_setting() {
    let settings = Settings::preset()
        .with_dividend_discount_growth_rate("0.09")
        .expect("a rate above minus one");
    assert_eq!(
        outcome_at(&handed(worked(), &settings, Some(preset())), &instant(E)),
        Some(figure("3"))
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
                && cited.contains("chapter 19,")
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
            "selling for more than book value have been targets",
            "page 1",
            "firms which have high returns on equity selling for well above",
            "page 18",
        ),
        (
            low,
            "Stocks selling for well below the book value of equity",
            "page 1",
            "only firms with high return on equity and low price-book value ratio",
            "page 30",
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
            "using the total market value of equity and book value of equity",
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
        closing_with(["110", "2400", "200"]),
        Some(closing_at("60")),
    ));
    let [_, measures, ..] = said();
    let expected = format!(
        "has 110 shares at a price of $60. What it owns, less what it owes, is $2,400, and $200 \
         of that is preferred stock. Its price to book is {figure}."
    );
    assert!(measures.ends_with(&expected), "{measures}");
}

/// 20 × 110 is the stake of 2200, and 10 × 110 is half of it.
#[test]
fn the_figure_is_one_where_the_shares_are_priced_at_the_stake_and_below_one_beneath_it() {
    assert_eq!(multiple(worked(), Some(closing_at("20"))), figure("1"));
    assert_eq!(multiple(worked(), Some(closing_at("10"))), figure("0.5"));
}

/// 60 × 90 ÷ 1800 and 60 × 110 ÷ 2200: the close of the day chosen stands over
/// each instant.
#[test]
fn an_older_stake_stands_beside_the_price_of_the_day_chosen() {
    let prices = crossing(
        traded(T),
        vec![answered(E, E, "50"), answered(OPENING, OPENING, "40")],
        listed(&[]),
    );
    let hand_over = handed(worked(), &Settings::preset(), Some(prices));
    assert_eq!(outcome_at(&hand_over, &instant(OPENING)), Some(figure("3")));
    assert_eq!(outcome_at(&hand_over, &instant(E)), Some(figure("3")));
}

/// The record's worked history whole, silent on preferred equity at the
/// closing instant.
#[test]
fn a_company_silent_on_preferred_stock_has_the_other_three_multiples_and_not_this_one() {
    let over_the_year = support::row_at(
        year(),
        std::array::from_fn(|at| match Concept::ALL[at] {
            Concept::EarningsPerShareDiluted => value("4"),
            Concept::Revenue => value("12000"),
            Concept::OperatingCashFlow => value("800"),
            Concept::CapitalExpenditure => value("300"),
            _ => value("7"),
        }),
    );
    let rows: Vec<Row> = closing_in([value("110"), value("2400"), unknown()])
        .into_iter()
        .chain([over_the_year])
        .collect();
    let hand_over = handed(rows, &Settings::preset(), Some(preset()));
    assert!(matches!(
        outcome_at(&hand_over, &instant(E)),
        Some(Outcome::Absent { .. })
    ));
    let the_year = hand_over
        .results()
        .iter()
        .find(|results| results.period() == &year())
        .expect("the year has its results");
    for (name, expected) in [
        ("price_to_earnings_per_share", "15"),
        ("price_to_sales", "0.5"),
        ("price_to_free_cash_flow", "12"),
    ] {
        let metric = the_year
            .metrics()
            .iter()
            .find(|metric| &*metric.name == name)
            .expect("the metric is stated at a year");
        assert_eq!(metric.outcome, figure(expected), "{name}");
    }
}

/// Said of a stake at a day and of one averaged over a period, and of a price
/// and of a profit set against it.
#[test]
fn the_condition_below_zero_is_said_so_as_to_hold_for_every_metric_that_asks_it() {
    let [said, account] = condition("negative_common_equity");
    assert_eq!(
        asking("negative_common_equity"),
        [
            "return_on_common_equity",
            "sustainable_growth_on_common_equity",
            NAME,
        ]
    );
    for words in [said, account] {
        for of_some_alone in ["average", "return", "profit", "price", "year"] {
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
            &[("book", Term("book_value"))],
            &[
                ("common shares", Term("common")),
                ("share price", Term("share_price")),
                ("shareholders", Term("shareholder")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("book value", Term("book_value")),
                ("shares", Term("share")),
            ],
            &[
                ("shares", Term("share")),
                (PASSAGE, Term("book_value")),
                (PASSAGE, ExplainedBy::Metric("return_on_equity")),
                ("profit", Term("profit")),
            ],
            &[
                (PASSAGE, Term("stock")),
                (PASSAGE, Term("book_value")),
                (PASSAGE, Term("equity")),
                (PASSAGE, Term("undervaluation")),
                (PASSAGE, ExplainedBy::Metric("return_on_equity")),
                ("profit", Term("profit")),
            ],
            &[
                ("book value", Term("book_value")),
                ("common share", Term("common")),
                ("shares", Term("share")),
                ("issued", Term("issue")),
                ("bought back", Term("buying_back_shares")),
                ("share price", Term("share_price")),
                ("quarter", Term("quarter")),
                ("filings", Term("filing")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                (
                    "price to earnings",
                    ExplainedBy::Metric("price_to_earnings_per_share"),
                ),
                ("price to sales", ExplainedBy::Metric("price_to_sales")),
                (
                    "price to free cash flow",
                    ExplainedBy::Metric("price_to_free_cash_flow"),
                ),
                ("shareholders", Term("shareholder")),
                ("share price", Term("share_price")),
                ("shares", Term("share")),
                ("split", Term("split")),
                ("filings", Term("filing")),
                ("currency", Term("currency")),
            ],
            &[
                ("Valuation", Term("valuation")),
                (PASSAGE, Term("market_capitalisation")),
                (PASSAGE, Term("market")),
                (PASSAGE, Term("equity")),
                (PASSAGE, Term("book_value")),
                (PASSAGE, Term("share")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("shares", Term("share")),
                ("share price", Term("share_price")),
                ("common shares", Term("common")),
            ],
        ],
        &[
            Term("book_value"),
            Term("common"),
            Term("share_price"),
            Term("shareholder"),
            ExplainedBy::Concept(Concept::PreferredEquity),
            Term("share"),
            ExplainedBy::Metric("return_on_equity"),
            Term("profit"),
            Term("stock"),
            Term("equity"),
            Term("undervaluation"),
            Term("issue"),
            Term("buying_back_shares"),
            Term("quarter"),
            Term("filing"),
            ExplainedBy::Metric("price_to_earnings_per_share"),
            ExplainedBy::Metric("price_to_sales"),
            ExplainedBy::Metric("price_to_free_cash_flow"),
            Term("split"),
            Term("currency"),
            Term("valuation"),
            Term("market_capitalisation"),
            Term("market"),
            Term("unadjusted_close"),
            Term("valuation_date"),
            ExplainedBy::Concept(Concept::SharesOutstanding),
            Term("instant"),
            ExplainedBy::Concept(Concept::ShareholdersEquity),
        ],
    );
}

#[test]
fn the_condition_of_a_stake_below_zero_names_each_term_it_uses() {
    a_condition_names_its_terms(
        "negative_common_equity",
        [
            &[
                ("common", Term("common")),
                ("shareholders", Term("shareholder")),
            ],
            &[
                ("common", Term("common")),
                ("shareholders", Term("shareholder")),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
            ],
        ],
        &[
            Term("common"),
            Term("shareholder"),
            ExplainedBy::Concept(Concept::PreferredEquity),
        ],
    );
}
