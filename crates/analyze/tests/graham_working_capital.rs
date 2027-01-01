//! Graham's working capital pair as a caller reaches it: a history and a
//! crossing in, and at each instant the buying point and the close over it;
//! or the reasons each has none.
//!
//! The figures are the proof `docs/adr/graham-simple-criteria.md` gives its
//! third task: the instant 2024-12-31 with current assets of 900, current
//! liabilities of 400 and 10 shares outstanding, beside
//! `docs/adr/share-basis-rule-dates.md`'s preset crossing with a close of 32,
//! computed at that instant, unless a test says otherwise. Working capital is
//! 500, two-thirds of it is 1000 ÷ 3, and per share that is 100 ÷ 3; 32 over
//! it is page 38's 0.96.

mod support;

use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Run, Words};
use vfi_analyze::{Figure, Settings, analyze, catalogue, shorter};
use vfi_contracts::analyze_store::{
    BasisUnproven, HandOver, Names, Notes, Outcome, Prices, Reason, Reasons,
};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row,
};
use vfi_contracts::fetch_analyze::{self, Answer, Crossing, SplitFactor, Splits};

const CIK: &str = "0000320193";

const POINT: &str = "graham_working_capital_buying_point";

const RATIO: &str = "price_to_graham_working_capital_buying_point";

const COUNT: Concept = Concept::SharesOutstanding;

const ASSETS: Concept = Concept::CurrentAssets;

const LIABILITIES: Concept = Concept::CurrentLiabilities;

const CURRENT_ASSETS: ExplainedBy = ExplainedBy::Concept(ASSETS);

const CURRENT_LIABILITIES: ExplainedBy = ExplainedBy::Concept(LIABILITIES);

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

const E: &str = "2024-12-31";

const QUARTER_END: &str = "2024-09-30";

const T: &str = "2025-06-30";

/// 100 ÷ 3, written to 34 significant digits.
const WORKED_POINT: &str = "33.33333333333333333333333333333333";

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

/// A row at `period` where each concept `given` names is in the state given
/// beside it, and every other concept is a value the pair does not read.
fn row(period: Period, given: &[(Concept, Resolution)]) -> Row {
    support::row_at(
        period,
        std::array::from_fn(|at| {
            given
                .iter()
                .find(|(concept, _)| *concept == Concept::ALL[at])
                .map_or_else(|| value("7"), |(_, state)| state.clone())
        }),
    )
}

/// The instant 2024-12-31 with `count` shares, current assets of `assets` and
/// current liabilities of `liabilities`.
fn balances(count: &str, assets: &str, liabilities: &str) -> Vec<Row> {
    vec![row(
        instant(E),
        &[
            (COUNT, value(count)),
            (ASSETS, value(assets)),
            (LIABILITIES, value(liabilities)),
        ],
    )]
}

fn worked() -> Vec<Row> {
    balances("10", "900", "400")
}

/// The worked history as a filer of `kind` states it: every concept v2 does
/// not apply to that kind `NotApplicable`.
fn worked_of(kind: Kind) -> Vec<Row> {
    worked()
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

fn traded(date: &str) -> Answer {
    answered(date, date, "32")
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
        Some(closing_at("-32")),
        Some(closing_at("3e1")),
        Some(crossing(absence(T), vec![traded(E)], listed(&[]))),
        Some(preset_with(no_list())),
        Some(preset_with(listed(&["2025-03-14"]))),
        Some(crossing(traded(T), vec![], listed(&[]))),
    ]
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

/// The point and the ratio at 2024-12-31 of `rows` beside `prices`, under
/// the preset.
fn pair(rows: Vec<Row>, prices: Option<Crossing>) -> (Outcome, Outcome) {
    let hand_over = handed(rows, &Settings::preset(), prices);
    let at = |name| outcome_at(&hand_over, &instant(E), name).expect("stated at the instant");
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

/// The first reason of an absent outcome.
fn first_names(outcome: &Outcome) -> &Names {
    let Outcome::Absent { reasons } = outcome else {
        panic!("the outcome is absent: {outcome:?}");
    };
    reasons
        .each()
        .next()
        .expect("an absence has a reason")
        .names()
}

/// 900 less 400 is 500, two-thirds of it over 10 is 100 ÷ 3, and 32 over
/// that is 96 ÷ 100.
#[test]
fn pages_thirty_eights_example_gives_a_point_of_a_hundred_thirds_and_a_ratio_of_ninety_six_hundredths()
 {
    assert_eq!(
        pair(worked(), Some(preset())),
        (figure(WORKED_POINT), figure("0.96"))
    );
}

/// No other liability is subtracted: long-term debt far beyond working
/// capital moves neither figure.
#[test]
fn a_long_term_debt_of_ten_thousand_changes_neither() {
    let mut rows = worked();
    rows[0] = row(
        instant(E),
        &[
            (COUNT, value("10")),
            (ASSETS, value("900")),
            (LIABILITIES, value("400")),
            (Concept::LongTermDebt, value("10000")),
        ],
    );
    assert_eq!(
        pair(rows, Some(preset())),
        (figure(WORKED_POINT), figure("0.96"))
    );
}

#[test]
fn working_capital_of_zero_and_below_declines_each_under_its_own_condition() {
    for (assets, condition) in [
        ("400", "zero_working_capital"),
        ("399.99", "negative_working_capital"),
        ("0", "negative_working_capital"),
    ] {
        assert_eq!(
            pair(balances("10", assets, "400"), Some(preset())),
            (declined(condition), declined(condition)),
            "{assets}"
        );
    }
}

#[test]
fn a_count_of_zero_or_below_declines_and_is_never_divided_by() {
    for count in ["0", "-0", "-10"] {
        let condition = "non_positive_shares_outstanding";
        assert_eq!(
            pair(balances(count, "900", "400"), Some(preset())),
            (declined(condition), declined(condition)),
            "{count}"
        );
    }
}

#[test]
fn with_no_price_the_point_is_a_figure_and_the_ratio_is_absent_with_no_price() {
    let (point, ratio) = pair(worked(), None);
    assert_eq!(point, figure(WORKED_POINT));
    assert_eq!(ratio, one(not_asked()));
    assert!(matches!(first_names(&ratio), Names::NoPrice { .. }));

    let (point, ratio) = pair(
        worked(),
        Some(crossing(absence(T), vec![traded(E)], listed(&[]))),
    );
    assert_eq!(point, figure(WORKED_POINT));
    assert!(matches!(first_names(&ratio), Names::NoPrice { .. }));
}

#[test]
fn a_split_between_the_instant_and_the_close_leaves_the_point_a_figure_and_the_ratio_basis_unproven()
 {
    let (point, ratio) = pair(worked(), Some(preset_with(listed(&["2025-03-14"]))));
    assert_eq!(point, figure(WORKED_POINT));
    assert_eq!(
        first_names(&ratio),
        &Names::BasisUnproven {
            basis_unproven: BasisUnproven::SplitWithin {
                split: SplitFactor {
                    date: "2025-03-14".into(),
                    factor: "4.0".into(),
                },
                period_end: E.into(),
                trading_date: T.into(),
            },
        }
    );
    let Outcome::Absent { reasons } = ratio else {
        panic!("the ratio is absent");
    };
    assert_eq!(reasons.each().count(), 1);
}

#[test]
fn the_point_reads_no_price() {
    for prices in every_price() {
        assert_eq!(
            pair(worked(), prices.clone()).0,
            figure(WORKED_POINT),
            "{prices:?}"
        );
    }
}

/// Two things wrong at once. A negative count beside negative working
/// capital would give a quotient above zero, -1000 ÷ 3 over -10; the count is
/// asked first. A close of zero is asked before the point's conditions, and a
/// price read that gave no number before any of them. A read that gave no
/// number and the price read each give their reason, the input's first.
#[test]
fn where_two_things_are_wrong_each_gives_what_it_asks_first() {
    let splits_absent =
        Reason::splits_absent(&preset_with(no_list())).expect("the split list is an absence");
    for (rows, prices, point, ratio) in [
        (
            balances("-10", "400", "900"),
            Some(preset()),
            declined("non_positive_shares_outstanding"),
            declined("non_positive_shares_outstanding"),
        ),
        (
            balances("10", "400", "900"),
            Some(closing_at("0")),
            declined("negative_working_capital"),
            declined("non_positive_close"),
        ),
        (
            balances("10", "400", "900"),
            None,
            declined("negative_working_capital"),
            one(not_asked()),
        ),
        (
            balances("10", "400", "900"),
            Some(preset_with(no_list())),
            declined("negative_working_capital"),
            one(splits_absent.clone()),
        ),
        (
            balances("0", "400", "400"),
            Some(closing_at("-32")),
            declined("non_positive_shares_outstanding"),
            declined("non_positive_close"),
        ),
        (
            balances("1e1", "900", "400"),
            Some(preset_with(no_list())),
            declined("input_not_a_decimal"),
            absent(
                Reason::declined("input_not_a_decimal".into()),
                vec![splits_absent],
            ),
        ),
    ] {
        assert_eq!(pair(rows, prices.clone()), (point, ratio), "{prices:?}");
    }

    let rows = vec![row(
        instant(E),
        &[
            (COUNT, unknown()),
            (ASSETS, value("900")),
            (LIABILITIES, value("400")),
        ],
    )];
    let unknown_count =
        Reason::input_unknown(&rows[0], COUNT).expect("the count is Unknown at the instant");
    assert_eq!(
        pair(rows, None),
        (
            one(unknown_count.clone()),
            absent(unknown_count, vec![not_asked()])
        )
    );
}

#[test]
fn every_read_is_made_in_input_order_and_the_price_read_last() {
    let rows = vec![row(
        instant(E),
        &[
            (COUNT, unknown()),
            (ASSETS, unknown()),
            (LIABILITIES, unknown()),
        ],
    )];
    let unread = |concept| {
        Reason::input_unknown(&rows[0], concept).expect("the concept is Unknown at the instant")
    };
    let reads = [unread(COUNT), unread(ASSETS), unread(LIABILITIES)];
    assert_eq!(
        pair(rows.clone(), None),
        (
            absent(reads[0].clone(), reads[1..].to_vec()),
            absent(
                reads[0].clone(),
                reads[1..].iter().cloned().chain([not_asked()]).collect()
            )
        )
    );
}

#[test]
fn a_bank_an_insurer_an_investment_company_and_a_reit_are_absent_for_both_current_subtotals() {
    for kind in [
        Kind::Bank,
        Kind::Insurer,
        Kind::InvestmentCompany,
        Kind::Reit,
    ] {
        let rows = worked_of(kind);
        let inapplicable = |concept| {
            Reason::input_not_applicable(&rows[0], concept)
                .expect("the concept is NotApplicable at the instant")
        };
        let expected = absent(inapplicable(ASSETS), vec![inapplicable(LIABILITIES)]);
        assert_eq!(
            pair(rows.clone(), Some(preset())),
            (expected.clone(), expected),
            "{kind:?}"
        );
    }
    assert_eq!(
        pair(worked_of(Kind::Operating), Some(preset())),
        (figure(WORKED_POINT), figure("0.96"))
    );
}

/// A quarter's balance sheet date is an instant like a year's, and only the
/// instant's own row is read.
#[test]
fn the_pair_is_stated_at_every_instant_and_at_no_duration() {
    let quarter_end = row(
        instant(QUARTER_END),
        &[
            (COUNT, value("5")),
            (ASSETS, value("600")),
            (LIABILITIES, value("300")),
        ],
    );
    let mut rows = worked();
    rows.push(quarter_end);
    rows.push(row(year(), &[]));
    let prices = crossing(traded(T), vec![traded(QUARTER_END), traded(E)], listed(&[]));
    let hand_over = handed(rows, &Settings::preset(), Some(prices));
    for (at, point, ratio) in [(E, WORKED_POINT, "0.96"), (QUARTER_END, "40", "0.8")] {
        assert_eq!(
            outcome_at(&hand_over, &instant(at), POINT),
            Some(figure(point)),
            "{at}"
        );
        assert_eq!(
            outcome_at(&hand_over, &instant(at), RATIO),
            Some(figure(ratio)),
            "{at}"
        );
    }
    for name in [POINT, RATIO] {
        assert_eq!(outcome_at(&hand_over, &year(), name), None, "{name}");
    }
}

#[test]
fn it_reads_no_setting_and_keeps_the_version() {
    let settings = Settings::preset()
        .with_graham_aaa_bond_yield("0.0625")
        .expect("a yield above zero");
    let hand_over = handed(worked(), &settings, Some(preset()));
    let at = |name| outcome_at(&hand_over, &instant(E), name);
    assert_eq!(at(POINT), Some(figure(WORKED_POINT)));
    assert_eq!(at(RATIO), Some(figure("0.96")));
    assert_eq!(hand_over.premises().method_version().get(), 8);
}

/// The preferred claim is no more subtracted than long-term debt is.
#[test]
fn preferred_equity_of_ten_thousand_changes_neither() {
    let rows = vec![row(
        instant(E),
        &[
            (COUNT, value("10")),
            (ASSETS, value("900")),
            (LIABILITIES, value("400")),
            (Concept::PreferredEquity, value("10000")),
        ],
    )];
    assert_eq!(
        pair(rows, Some(preset())),
        (figure(WORKED_POINT), figure("0.96"))
    );
}

/// 1000 less 400 is 600, and two-thirds of it over 10 is 40, above the
/// worked point; the same 600 over 20 shares is 20, below it.
#[test]
fn more_current_assets_per_share_beyond_current_liabilities_give_a_higher_point() {
    assert_eq!(pair(balances("10", "1000", "400"), None).0, figure("40"));
    assert_eq!(pair(balances("20", "1000", "400"), None).0, figure("20"));
}

/// Current assets of 1000 give a point of 40.
#[test]
fn a_close_at_the_point_is_one_under_it_less_and_above_it_more() {
    for (close, ratio) in [("40", "1"), ("20", "0.5"), ("60", "1.5")] {
        assert_eq!(
            pair(balances("10", "1000", "400"), Some(closing_at(close))).1,
            figure(ratio),
            "{close}"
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
fn every_part_of_the_pair_and_of_its_two_conditions_is_written() {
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

    for name in ["zero_working_capital", "negative_working_capital"] {
        let condition = catalogue
            .conditions
            .iter()
            .find(|condition| condition.name == name)
            .expect("the catalogue holds the condition");
        assert!(shown(&condition.said).is_some(), "{name}");
        assert!(
            condition.account.as_ref().and_then(shown).is_some(),
            "{name}"
        );
    }
}

/// The amounts each example invents are the worked history's and the preset
/// crossing's: current assets of 900, current liabilities of 400, 10 shares
/// and a close of 32.
#[test]
fn each_example_of_the_pair_shows_the_figure_analyze_gives() {
    let catalogue = catalogue();
    let (point, ratio) = pair(worked(), Some(preset()));
    for (name, outcome) in [(POINT, point), (RATIO, ratio)] {
        let Outcome::Value { figure, .. } = outcome else {
            panic!("{name} is a figure at the instant");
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
            &[("working capital", Term("working_capital"))],
            &[
                ("filer", Term("filer")),
                ("per share", Term("share")),
                ("current assets", CURRENT_ASSETS),
                ("current liabilities", CURRENT_LIABILITIES),
            ],
            &[
                ("current assets", CURRENT_ASSETS),
                ("per share", Term("share")),
            ],
            &[("Per share", Term("share")), ("filer", Term("filer"))],
            &[
                (
                    "Long-term debt",
                    ExplainedBy::Concept(Concept::LongTermDebt),
                ),
                (
                    "preferred stock",
                    ExplainedBy::Concept(Concept::PreferredEquity),
                ),
                ("filer", Term("filer")),
                ("lenders", Term("lender")),
                ("working capital", Term("working_capital")),
                ("Current assets", CURRENT_ASSETS),
                ("at book", Term("at_book")),
                ("inventory", ExplainedBy::Concept(Concept::Inventory)),
                ("receivables", Term("receivables")),
                ("quarter", Term("quarter")),
                ("balance sheet", Term("balance_sheet")),
                ("losing money", Term("loss")),
                ("banks", Term("bank")),
                ("insurers", Term("insurer")),
                ("investment companies", Term("investment_company")),
                ("REITs", Term("reit")),
                ("current subtotals", Term("current_subtotals")),
            ],
            &[(PASSAGE, Term("stock")), (PASSAGE, Term("working_capital"))],
        ],
        &[
            Term("working_capital"),
            Term("filer"),
            Term("share"),
            CURRENT_ASSETS,
            CURRENT_LIABILITIES,
            ExplainedBy::Concept(Concept::LongTermDebt),
            ExplainedBy::Concept(Concept::PreferredEquity),
            Term("lender"),
            Term("at_book"),
            ExplainedBy::Concept(Concept::Inventory),
            Term("receivables"),
            Term("quarter"),
            Term("balance_sheet"),
            Term("loss"),
            Term("bank"),
            Term("insurer"),
            Term("investment_company"),
            Term("reit"),
            Term("current_subtotals"),
            Term("stock"),
            Term("common"),
            ExplainedBy::Concept(Concept::SharesOutstanding),
            Term("instant"),
            ExplainedBy::Concept(Concept::TotalLiabilities),
        ],
    );
}

#[test]
fn the_ratio_names_each_term_it_uses() {
    named_by_metric(
        RATIO,
        [
            &[(
                "Graham's working capital buying point",
                ExplainedBy::Metric(POINT),
            )],
            &[
                ("multiple", Term("multiple")),
                (
                    "Graham's working capital buying point",
                    ExplainedBy::Metric(POINT),
                ),
                (PASSAGE, Term("stock")),
                (PASSAGE, Term("working_capital")),
                ("filer", Term("filer")),
                ("current assets", CURRENT_ASSETS),
                ("current liabilities", CURRENT_LIABILITIES),
                ("shares", Term("share")),
            ],
            &[
                ("filers", Term("filer")),
                ("overpriced", Term("overpriced")),
                ("plant", Term("plant")),
                ("working capital", Term("working_capital")),
            ],
            &[],
            &[
                (
                    "Graham's working capital buying point",
                    ExplainedBy::Metric(POINT),
                ),
                (PASSAGE, Term("undervaluation")),
                ("stock", Term("stock")),
            ],
            &[(PASSAGE, Term("stock")), (PASSAGE, Term("working_capital"))],
        ],
        &[
            ExplainedBy::Metric(POINT),
            Term("multiple"),
            Term("stock"),
            Term("working_capital"),
            Term("filer"),
            CURRENT_ASSETS,
            CURRENT_LIABILITIES,
            Term("share"),
            Term("overpriced"),
            Term("plant"),
            Term("undervaluation"),
            Term("unadjusted_close"),
            Term("valuation_date"),
            Term("instant"),
        ],
    );
}

#[test]
fn each_of_the_two_conditions_names_each_term_it_uses() {
    type Named<'a> = &'a [(&'a str, ExplainedBy)];
    let expected: [(&str, Named, Named, &[ExplainedBy]); 2] = [
        (
            "zero_working_capital",
            &[
                ("Current assets", CURRENT_ASSETS),
                ("current liabilities", CURRENT_LIABILITIES),
                ("working capital", Term("working_capital")),
            ],
            &[],
            &[CURRENT_ASSETS, CURRENT_LIABILITIES, Term("working_capital")],
        ),
        (
            "negative_working_capital",
            &[
                ("Current liabilities", CURRENT_LIABILITIES),
                ("current assets", CURRENT_ASSETS),
                ("working capital", Term("working_capital")),
            ],
            &[
                ("screen", Term("screen")),
                ("filer", Term("filer")),
                ("current liabilities", CURRENT_LIABILITIES),
                ("current assets", CURRENT_ASSETS),
            ],
            &[
                CURRENT_LIABILITIES,
                CURRENT_ASSETS,
                Term("working_capital"),
                Term("screen"),
                Term("filer"),
            ],
        ),
    ];
    let catalogue = catalogue();
    for (name, said, account, whole) in expected {
        let condition = catalogue
            .conditions
            .iter()
            .find(|condition| condition.name == name)
            .expect("the catalogue holds the condition");
        let told = condition.account.as_ref().expect("the account is written");
        assert_eq!(named(&condition.said), said, "{name}");
        assert_eq!(named(told), account, "{name}, its account");
        assert_eq!(condition.terms_named, whole, "{name}");
    }
}
