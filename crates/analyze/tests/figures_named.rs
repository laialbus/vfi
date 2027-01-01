//! Where a sentence says the name of another figure of the tool, and where it
//! says "sales" of a company's revenue: the words that name each, and the
//! entry they lead to, held through the catalogue alone.
//!
//! `docs/adr/where-a-term-of-the-trade-is-explained-once.md`, the Decision,
//! point 2: a term that is the name of one metric is explained by that
//! metric's own entry.

use vfi_analyze::catalogue;
use vfi_analyze::catalogue::{Catalogue, ExplainedBy, Run, Words};
use vfi_contracts::canonical_concepts::Concept;

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

/// The words that name a figure, and the metric they lead to.
type Figure = (&'static str, &'static str);

const ASSET_TURNOVER: Figure = ("asset turnover", "asset_turnover");
const CURRENT_RATIO: Figure = ("current ratio", "current_ratio");
const GROSS_MARGIN: Figure = ("gross margin", "gross_margin");
const RETURN_ON_ASSETS: Figure = ("return on assets", "return_on_assets");
const SCORE: Figure = ("Piotroski's score", "piotroski_f_score");
const EARNINGS_POINT: Figure = (
    "Graham's earnings buying point",
    "graham_earnings_buying_point",
);
const PAYOUT_ON_EARNINGS: Figure = ("payout on earnings", "dividend_payout_on_earnings");
const WHOLE_PAYOUT_ON_EARNINGS: Figure =
    ("dividend payout on earnings", "dividend_payout_on_earnings");
const PAYOUT_PER_SHARE: Figure = ("payout per share", "dividend_payout_per_share");
const COVERAGE_PER_SHARE: Figure = ("coverage per share", "dividend_coverage_per_share");
const WORKING_CAPITAL_POINT: Figure = (
    "Graham's working capital buying point",
    "graham_working_capital_buying_point",
);

/// Each part, by its entry and its name, and every figure it names, in order.
const FIGURES: &[(&str, &[Figure])] = &[
    (
        "metric liabilities_to_assets source",
        &[("debt to equity", "debt_to_equity"), CURRENT_RATIO],
    ),
    (
        "metric asset_turnover misleads",
        &[("Altman's score", "altman_z_score")],
    ),
    ("metric price_to_sales high", &[(PASSAGE, "net_margin")]),
    (
        "metric dividend_payout_on_earnings misleads",
        &[PAYOUT_PER_SHARE],
    ),
    ("metric dividend_coverage measures", &[PAYOUT_ON_EARNINGS]),
    ("metric dividend_coverage misleads", &[COVERAGE_PER_SHARE]),
    (
        "metric dividend_coverage source",
        &[PAYOUT_ON_EARNINGS, PAYOUT_PER_SHARE],
    ),
    (
        "metric dividend_payout_per_share high",
        &[WHOLE_PAYOUT_ON_EARNINGS],
    ),
    (
        "metric dividend_payout_per_share low",
        &[WHOLE_PAYOUT_ON_EARNINGS],
    ),
    (
        "metric dividend_coverage_per_share measures",
        &[PAYOUT_PER_SHARE],
    ),
    (
        "metric dividend_coverage_per_share misleads",
        &[PAYOUT_PER_SHARE],
    ),
    (
        "metric dividend_coverage_per_share source",
        &[PAYOUT_ON_EARNINGS, PAYOUT_PER_SHARE],
    ),
    (
        "metric piotroski_f_delta_roa plain_name",
        &[RETURN_ON_ASSETS],
    ),
    ("metric piotroski_f_delta_roa source", &[RETURN_ON_ASSETS]),
    (
        "metric piotroski_f_delta_margin plain_name",
        &[GROSS_MARGIN],
    ),
    (
        "metric piotroski_f_delta_margin source",
        &[(PASSAGE, "gross_margin")],
    ),
    (
        "metric piotroski_f_delta_turn plain_name",
        &[ASSET_TURNOVER],
    ),
    (
        "metric piotroski_f_delta_turn source",
        &[(PASSAGE, "asset_turnover")],
    ),
    (
        "metric piotroski_f_delta_liquid plain_name",
        &[CURRENT_RATIO],
    ),
    (
        "metric piotroski_f_delta_liquid source",
        &[(PASSAGE, "current_ratio")],
    ),
    (
        "metric price_to_graham_earnings_buying_point plain_name",
        &[EARNINGS_POINT],
    ),
    (
        "metric price_to_graham_earnings_buying_point measures",
        &[
            EARNINGS_POINT,
            ("price/earnings ratio", "price_to_earnings_per_share"),
        ],
    ),
    (
        "metric price_to_graham_earnings_buying_point misleads",
        &[EARNINGS_POINT],
    ),
    (
        "metric price_to_graham_working_capital_buying_point plain_name",
        &[WORKING_CAPITAL_POINT],
    ),
    (
        "metric price_to_graham_working_capital_buying_point measures",
        &[WORKING_CAPITAL_POINT],
    ),
    (
        "metric price_to_graham_working_capital_buying_point misleads",
        &[WORKING_CAPITAL_POINT],
    ),
    ("condition zero_opening_total_assets account", &[SCORE]),
    (
        "condition zero_preceding_opening_total_assets account",
        &[SCORE],
    ),
    (
        "condition zero_preceding_revenue account",
        &[
            GROSS_MARGIN,
            (
                "signal for a higher gross margin",
                "piotroski_f_delta_margin",
            ),
            SCORE,
        ],
    ),
    (
        "condition zero_preceding_average_total_assets account",
        &[
            ("signal for less long-term debt", "piotroski_f_delta_lever"),
            SCORE,
        ],
    ),
    (
        "condition zero_preceding_current_liabilities account",
        &[
            CURRENT_RATIO,
            (
                "signal for a higher current ratio",
                "piotroski_f_delta_liquid",
            ),
            SCORE,
        ],
    ),
];

/// Each part that leads "sales" to revenue, and the words that do.
const SALES: &[(&str, &str)] = &[
    ("metric gross_margin measures", "sales"),
    ("metric gross_margin misleads", "sales"),
    ("metric gross_margin source", PASSAGE),
    ("metric operating_margin measures", "sales"),
    ("metric operating_margin misleads", "sales"),
    ("metric operating_margin source", PASSAGE),
    ("metric asset_turnover measures", "sales"),
    ("metric asset_turnover misleads", "sales"),
    ("metric price_to_sales plain_name", "sales"),
    ("metric price_to_sales measures", "sales"),
    ("metric price_to_sales high", "sales"),
    ("metric price_to_sales low", "sales"),
    ("metric price_to_sales misleads", "sales"),
    ("metric price_to_sales source", "sales"),
    ("metric piotroski_f_delta_margin measures", "sales"),
    ("metric piotroski_f_delta_margin misleads", "sales"),
    ("metric piotroski_f_delta_margin source", PASSAGE),
    ("metric piotroski_f_delta_turn high", PASSAGE),
    ("metric piotroski_f_delta_turn misleads", "sales"),
    ("metric piotroski_f_delta_turn source", PASSAGE),
    ("condition negative_revenue said", "Sales"),
    ("condition negative_revenue account", "sales"),
    ("condition zero_opening_total_assets account", "sales"),
    (
        "condition zero_preceding_opening_total_assets account",
        "sales",
    ),
    ("term accounts explanation", "sales"),
    ("term margin explanation", "sales"),
    ("term margin source", PASSAGE),
];

fn words_at<'a>(catalogue: &'a Catalogue, at: &str) -> &'a Words {
    let steps: Vec<&str> = at.split(' ').collect();
    let held = match steps[..] {
        ["metric", name, part] => {
            let mut metrics = catalogue.metrics.iter();
            metrics
                .find(|metric| metric.name == name)
                .and_then(|metric| match part {
                    "plain_name" => Some(&metric.plain_name),
                    "measures" => Some(&metric.measures),
                    "high" => Some(&metric.high),
                    "low" => Some(&metric.low),
                    "misleads" => Some(&metric.misleads),
                    "source" => Some(&metric.source),
                    _ => None,
                })
        }
        ["condition", name, part] => {
            let mut conditions = catalogue.conditions.iter();
            conditions
                .find(|told| told.name == name)
                .and_then(|told| match part {
                    "said" => Some(&told.said),
                    "account" => told.account.as_ref(),
                    _ => None,
                })
        }
        ["term", name, part] => {
            let mut terms = catalogue.terms.iter();
            terms
                .find(|term| term.name == name)
                .and_then(|term| match part {
                    "explanation" => Some(&term.explanation),
                    "source" => Some(&term.source),
                    _ => None,
                })
        }
        _ => None,
    };
    held.unwrap_or_else(|| panic!("no part stands at {at}"))
}

/// Each term `words` names, in order. A term beside a passage stands as named
/// by the passage.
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

#[test]
fn each_part_leads_a_figures_name_to_that_figure() {
    let catalogue = catalogue();
    for (at, expected) in FIGURES {
        let figures: Vec<(&str, &str)> = named(words_at(&catalogue, at))
            .into_iter()
            .filter_map(|(words, entry)| match entry {
                ExplainedBy::Metric(name) => Some((words, name)),
                _ => None,
            })
            .collect();
        assert_eq!(figures, *expected, "{at}");
    }
}

#[test]
fn each_part_that_says_sales_of_a_revenue_leads_there() {
    let catalogue = catalogue();
    for (at, expected) in SALES {
        let led = (*expected, ExplainedBy::Concept(Concept::Revenue));
        assert!(named(words_at(&catalogue, at)).contains(&led), "{at}");
    }
}

#[test]
fn a_part_that_uses_both_names_them_in_the_order_they_stand() {
    let catalogue = catalogue();
    let sales = ("sales", ExplainedBy::Concept(Concept::Revenue));
    let altman = ("Altman's score", ExplainedBy::Metric("altman_z_score"));
    let net_margin = (PASSAGE, ExplainedBy::Metric("net_margin"));
    for (at, first, then) in [
        ("metric asset_turnover misleads", altman, sales),
        ("metric price_to_sales high", sales, net_margin),
    ] {
        let named = named(words_at(&catalogue, at));
        let place = |of| named.iter().position(|named| *named == of);
        let (first, then) = (place(first), place(then));
        assert!(first.is_some() && first < then, "{at}");
    }
}

#[test]
fn the_meaning_of_a_price_over_a_buying_point_leads_to_the_point() {
    let catalogue = catalogue();
    for (ratio, (name, point)) in [
        ("price_to_graham_earnings_buying_point", EARNINGS_POINT),
        (
            "price_to_graham_working_capital_buying_point",
            WORKING_CAPITAL_POINT,
        ),
    ] {
        let mut metrics = catalogue.metrics.iter();
        let metric = metrics
            .find(|metric| metric.name == ratio)
            .expect("the catalogue holds the ratio");
        assert!(metric.meaning.contains(name), "{ratio}");
        assert!(
            metric.terms_named.contains(&ExplainedBy::Metric(point)),
            "{ratio}"
        );
    }
}
