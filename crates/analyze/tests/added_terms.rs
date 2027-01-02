//! The terms the owner added once the list of terms stood: that each has an
//! entry of its own, and what the parts that use one name.
//!
//! A part of a figure or a setting that another test reads whole is held
//! there, and is not here.
//!
//! `docs/adr/where-a-term-of-the-trade-is-explained-once.md`.

use vfi_analyze::catalogue;
use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Catalogue, Run, Shaped, Told, Words};
use vfi_contracts::canonical_concepts::Concept;

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

/// The words that name a term, and the entry it leads to.
type Named<'a> = (&'a str, ExplainedBy);

/// Where a part stands in the catalogue, and what it names, in order.
type Part<'a> = (&'a str, &'a [Named<'a>]);

const CASH_AND_EQUIVALENTS: ExplainedBy = ExplainedBy::Concept(Concept::CashAndEquivalents);
const CURRENT_ASSETS: ExplainedBy = ExplainedBy::Concept(Concept::CurrentAssets);
const DEPRECIATION_AND_AMORTIZATION: ExplainedBy =
    ExplainedBy::Concept(Concept::DepreciationAndAmortization);
const INCOME_TAX_EXPENSE: ExplainedBy = ExplainedBy::Concept(Concept::IncomeTaxExpense);
const INTEREST_EXPENSE: ExplainedBy = ExplainedBy::Concept(Concept::InterestExpense);
const LONG_TERM_DEBT: ExplainedBy = ExplainedBy::Concept(Concept::LongTermDebt);
const OPERATING_INCOME: ExplainedBy = ExplainedBy::Concept(Concept::OperatingIncome);
const REVENUE: ExplainedBy = ExplainedBy::Concept(Concept::Revenue);

/// Each entry the owner added, by its name and the term as it is read.
const ADDED: [(&str, &str); 49] = [
    ("currency", "currency"),
    ("exchange_rate", "exchange rate"),
    ("price_source", "price source"),
    ("key", "key"),
    ("status", "status"),
    ("operating_cycle", "operating cycle"),
    ("marketable_securities", "marketable securities"),
    ("deposits_drawn_on_demand", "deposits drawn on demand"),
    ("notes_payable", "notes payable"),
    ("commercial_paper", "commercial paper"),
    ("finance_lease", "finance lease"),
    ("operating_lease", "operating lease"),
    ("depreciation", "depreciation"),
    ("amortization", "amortization"),
    ("overheads", "overheads"),
    ("premiums", "premiums"),
    ("outstanding", "outstanding"),
    ("redeemable_stock", "stock that can be redeemed"),
    ("extraordinary_items", "extraordinary items"),
    ("tagged_amounts", "tagged amounts"),
    ("ebitda", "EBITDA"),
    ("margin_of_safety", "margin of safety"),
    ("statement_of_cash_flows", "statement of cash flows"),
    ("gaap", "GAAP"),
    ("levered", "levered"),
    ("total_return", "total return"),
    ("price_appreciation", "price appreciation"),
    ("price_volatility", "price volatility"),
    ("geometric_average", "geometric average"),
    ("overvalue", "Overvalue"),
    ("upside", "upside"),
    ("book_value", "book value"),
    ("peak_year", "peak year"),
    ("overpriced", "overpriced"),
    ("assumed_growth_rate", "assumed growth rate"),
    ("federal_reserve", "Federal Reserve"),
    ("value_investing", "value investing"),
    ("options", "options"),
    ("growth_company", "growth company"),
    ("cash_flow", "cash flow"),
    ("profitability", "profitability"),
    ("income_statement", "income statement"),
    ("operating_expenses", "operating expenses"),
    ("principal", "principal"),
    ("deposits", "deposits"),
    ("recession", "recession"),
    ("convertibles", "convertibles"),
    ("estimate_of_value", "estimate of value"),
    ("report", "report"),
];

/// What each part that has had its pass names, whole.
const PASSED: &[Part] = &[
    (
        "concept revenue what_it_is",
        &[
            ("bank", Term("bank")),
            ("interest", INTEREST_EXPENSE),
            ("insurer", Term("insurer")),
            ("premiums", Term("premiums")),
            ("REIT", Term("reit")),
            ("investment company", Term("investment_company")),
        ],
    ),
    (
        "concept gross_profit what_it_is",
        &[("Revenue", REVENUE), ("overheads", Term("overheads"))],
    ),
    (
        "concept net_income what_it_is",
        &[
            ("profit", Term("profit")),
            ("tax", INCOME_TAX_EXPENSE),
            ("continuing operations", Term("continuing_operations")),
            ("shareholders", Term("shareholder")),
            ("discontinued business", Term("discontinued_business")),
            (
                "non-controlling interests",
                Term("non_controlling_interests"),
            ),
            ("accounts", Term("accounts")),
            ("extraordinary", Term("extraordinary_items")),
        ],
    ),
    (
        "concept depreciation_and_amortization what_it_is",
        &[
            ("depreciation", Term("depreciation")),
            ("amortization", Term("amortization")),
        ],
    ),
    (
        "concept shares_outstanding what_it_is",
        &[
            ("common shares", Term("common")),
            ("outstanding", Term("outstanding")),
        ],
    ),
    (
        "concept current_assets what_it_is",
        &[
            ("operating cycle", Term("operating_cycle")),
            ("balance sheet", Term("balance_sheet")),
        ],
    ),
    (
        "concept cash_and_equivalents what_it_is",
        &[
            (
                "deposits that can be drawn on demand",
                Term("deposits_drawn_on_demand"),
            ),
            ("interest rates", Term("interest_rate")),
            ("Marketable securities", Term("marketable_securities")),
        ],
    ),
    (
        "concept short_term_investments what_it_is",
        &[
            ("Marketable securities", Term("marketable_securities")),
            ("balance sheet", Term("balance_sheet")),
            ("current assets", CURRENT_ASSETS),
            ("cash and equivalents", CASH_AND_EQUIVALENTS),
        ],
    ),
    (
        "concept current_liabilities what_it_is",
        &[
            ("operating cycle", Term("operating_cycle")),
            ("balance sheet", Term("balance_sheet")),
        ],
    ),
    (
        "concept short_term_debt what_it_is",
        &[
            ("interest", INTEREST_EXPENSE),
            ("long-term debt", LONG_TERM_DEBT),
            ("notes payable", Term("notes_payable")),
            ("commercial paper", Term("commercial_paper")),
            ("finance leases", Term("finance_lease")),
            ("bank", Term("bank")),
            ("deposits", Term("deposits")),
            ("operating leases", Term("operating_lease")),
        ],
    ),
    (
        "concept long_term_debt what_it_is",
        &[
            ("interest", INTEREST_EXPENSE),
            ("finance leases", Term("finance_lease")),
            ("operating leases", Term("operating_lease")),
        ],
    ),
    (
        "concept preferred_equity what_it_is",
        &[
            ("accounts", Term("accounts")),
            (
                "preferred stock that can be redeemed",
                Term("redeemable_stock"),
            ),
            ("equity", Term("equity")),
            ("common", Term("common")),
            ("shareholder", Term("shareholder")),
        ],
    ),
    (
        "way silence account",
        &[
            ("filings", Term("filing")),
            ("amounts the company tagged", Term("tagged_amounts")),
        ],
    ),
    (
        "reason no_price answered_absent account",
        &[("key", Term("key"))],
    ),
    (
        "reason basis_unproven splits_absent said",
        &[
            ("splits", Term("split")),
            ("price source", Term("price_source")),
        ],
    ),
    (
        "reason basis_unproven splits_absent account",
        &[
            ("split", Term("split")),
            ("shares", Term("share")),
            ("price source", Term("price_source")),
        ],
    ),
    (
        "reason basis_unproven split_within said",
        &[
            ("price source", Term("price_source")),
            ("split", Term("split")),
        ],
    ),
    (
        "reason basis_unproven split_within account",
        &[
            ("shares", Term("share")),
            ("split", Term("split")),
            ("report", Term("report")),
        ],
    ),
    (
        "reason currency_unproven said",
        &[
            ("currency", Term("currency")),
            ("share price", Term("share_price")),
        ],
    ),
    (
        "reason currency_unproven account",
        &[
            ("accounts", Term("accounts")),
            ("currency", Term("currency")),
            ("share price", Term("share_price")),
            ("exchange rate", Term("exchange_rate")),
            ("filings", Term("filing")),
        ],
    ),
    (
        "reason currency_unproven currency_differs said",
        &[("currency", Term("currency"))],
    ),
    (
        "reason currency_unproven currency_differs account",
        &[
            ("currency", Term("currency")),
            ("price source", Term("price_source")),
            ("accounts", Term("accounts")),
            ("exchange rate", Term("exchange_rate")),
        ],
    ),
    (
        "reason currency_unproven currency_unstated said",
        &[("currency", Term("currency"))],
    ),
    (
        "reason currency_unproven currency_unstated account",
        &[("currency", Term("currency"))],
    ),
    (
        "reason currency_unproven close_currency_unstated said",
        &[
            ("price source", Term("price_source")),
            ("currency", Term("currency")),
        ],
    ),
    (
        "reason currency_unproven close_currency_unstated account",
        &[
            ("price source", Term("price_source")),
            ("currency", Term("currency")),
        ],
    ),
    (
        "condition not_in_one_currency said",
        &[("currency", Term("currency"))],
    ),
    (
        "condition not_in_one_currency account",
        &[
            ("currencies", Term("currency")),
            ("exchange rate", Term("exchange_rate")),
        ],
    ),
    (
        "condition zero_ebitda account",
        &[
            (
                "Depreciation and amortization",
                DEPRECIATION_AND_AMORTIZATION,
            ),
            ("EBITDA", Term("ebitda")),
            ("operating income", OPERATING_INCOME),
            ("profit", Term("profit")),
            ("interest", INTEREST_EXPENSE),
            ("taxes", INCOME_TAX_EXPENSE),
        ],
    ),
    (
        "price_reason no_key said",
        &[("key", Term("key")), ("price source", Term("price_source"))],
    ),
    (
        "price_reason no_key account",
        &[("price source", Term("price_source")), ("key", Term("key"))],
    ),
    (
        "price_reason key_not_a_header_value said",
        &[("key", Term("key")), ("price source", Term("price_source"))],
    ),
    (
        "price_reason key_not_a_header_value account",
        &[("key", Term("key")), ("price source", Term("price_source"))],
    ),
    (
        "price_reason allowance_spent said",
        &[("price source", Term("price_source"))],
    ),
    (
        "price_reason allowance_spent account",
        &[("price source", Term("price_source"))],
    ),
    (
        "price_reason refused said",
        &[
            ("price source", Term("price_source")),
            ("status", Term("status")),
        ],
    ),
    (
        "price_reason refused account",
        &[
            ("price source", Term("price_source")),
            ("status", Term("status")),
        ],
    ),
    (
        "price_reason unreachable said",
        &[("price source", Term("price_source"))],
    ),
    (
        "price_reason unreachable account",
        &[("price source", Term("price_source"))],
    ),
    (
        "price_reason unreadable said",
        &[("price source", Term("price_source"))],
    ),
    (
        "price_reason no_close said",
        &[("price source", Term("price_source"))],
    ),
    (
        "unstated_currency no_row said",
        &[
            ("price source", Term("price_source")),
            ("currencies", Term("currency")),
        ],
    ),
    (
        "unstated_currency no_row account",
        &[
            ("price source", Term("price_source")),
            ("currency", Term("currency")),
        ],
    ),
    (
        "unstated_currency rows_disagree said",
        &[
            ("price source", Term("price_source")),
            ("currency", Term("currency")),
        ],
    ),
    (
        "unstated_currency rows_disagree account",
        &[
            ("price source", Term("price_source")),
            ("currency", Term("currency")),
        ],
    ),
    (
        "undrawn in_more_than_one_currency said",
        &[("currency", Term("currency"))],
    ),
    (
        "undrawn in_more_than_one_currency account",
        &[
            ("currency", Term("currency")),
            ("exchange rate", Term("exchange_rate")),
        ],
    ),
    ("term at_book source", &[(PASSAGE, Term("book_value"))]),
    (
        "term profit source",
        &[(PASSAGE, Term("operating_expenses")), (PASSAGE, REVENUE)],
    ),
    (
        "term operating_lease source",
        &[
            (PASSAGE, Term("operating_expenses")),
            ("debt", Term("debt")),
        ],
    ),
    (
        "term margin explanation",
        &[
            ("sales", REVENUE),
            ("margin of safety", Term("margin_of_safety")),
        ],
    ),
];

/// What each part that waits for its pass names of the terms added.
const WAITING: &[Part] = &[
    (
        "metric discounted_cash_flow_margin_of_safety plain_name",
        &[],
    ),
    (
        "metric discounted_cash_flow_margin_of_safety measures",
        &[("margin of safety", Term("margin_of_safety"))],
    ),
    (
        "metric discounted_cash_flow_margin_of_safety high",
        &[("margin", Term("margin_of_safety"))],
    ),
    (
        "metric discounted_cash_flow_margin_of_safety misleads",
        &[
            ("margin", Term("margin_of_safety")),
            ("currency", Term("currency")),
        ],
    ),
    (
        "metric discounted_cash_flow_margin_of_safety source",
        &[("Margin of Safety", Term("margin_of_safety"))],
    ),
    ("metric dividend_discount_margin_of_safety plain_name", &[]),
    (
        "metric dividend_discount_margin_of_safety measures",
        &[("margin of safety", Term("margin_of_safety"))],
    ),
    (
        "metric dividend_discount_margin_of_safety high",
        &[("margin", Term("margin_of_safety"))],
    ),
    (
        "metric dividend_discount_margin_of_safety misleads",
        &[
            ("margin", Term("margin_of_safety")),
            ("currency", Term("currency")),
        ],
    ),
    (
        "metric dividend_discount_margin_of_safety source",
        &[("Margin of Safety", Term("margin_of_safety"))],
    ),
    (
        "metric enterprise_value_to_ebitda measures",
        &[("EBITDA", Term("ebitda"))],
    ),
    (
        "condition negative_ebitda account",
        &[("EBITDA", Term("ebitda"))],
    ),
    (
        "condition non_positive_value_per_share account",
        &[
            ("cash flows", Term("cash_flow")),
            ("margin", Term("margin_of_safety")),
        ],
    ),
    ("condition zero_ebitda said", &[("EBITDA", Term("ebitda"))]),
];

/// The one of `told` called `name`.
fn told<'a>(told: impl IntoIterator<Item = &'a Told>, name: &str) -> &'a Told {
    told.into_iter()
        .find(|told| told.name == name)
        .unwrap_or_else(|| panic!("the catalogue holds no {name}"))
}

fn shapes<'a>(reasons: &'a [Shaped], name: &str) -> &'a [Told] {
    let mut reasons = reasons.iter();
    let reason = reasons.find(|reason| reason.told.name == name);
    &reason.expect("the catalogue holds the reason").shapes
}

fn words_at<'a>(catalogue: &'a Catalogue, at: &str) -> &'a Words {
    let steps: Vec<&str> = at.split(' ').collect();
    let told = match steps[..] {
        ["metric", name, part] => {
            let mut metrics = catalogue.metrics.iter();
            let metric = metrics
                .find(|metric| metric.name == name)
                .expect("the catalogue holds the metric");
            return match part {
                "plain_name" => &metric.plain_name,
                "measures" => &metric.measures,
                "high" => &metric.high,
                "low" => &metric.low,
                "misleads" => &metric.misleads,
                "source" => &metric.source,
                _ => panic!("no part here is called {part}"),
            };
        }
        ["concept", name, "what_it_is"] => {
            let mut concepts = catalogue.concepts.iter();
            let input = concepts.find(|input| input.concept.published_name() == name);
            return &input.expect("the catalogue holds the concept").what_it_is;
        }
        ["term", name, part] => {
            let mut terms = catalogue.terms.iter();
            let term = terms
                .find(|term| term.name == name)
                .expect("the catalogue holds the term");
            return match part {
                "explanation" => &term.explanation,
                "source" => &term.source,
                _ => panic!("no part here is called {part}"),
            };
        }
        ["reason", name, _] => told(catalogue.reasons.iter().map(|reason| &reason.told), name),
        ["reason", name, shape, _] => told(shapes(&catalogue.reasons, name), shape),
        ["way", name, _] => told(&catalogue.ways, name),
        ["condition", name, _] => told(&catalogue.conditions, name),
        ["price_reason", name, _] => told(&catalogue.price_reasons, name),
        ["unstated_currency", name, _] => told(&catalogue.unstated_currencies, name),
        ["undrawn", name, _] => told(&catalogue.undrawn, name),
        _ => panic!("no part stands at {at}"),
    };
    match steps.last() {
        Some(&"said") => &told.said,
        Some(&"account") => told.account.as_ref().expect("the account is written"),
        _ => panic!("no part stands at {at}"),
    }
}

/// Each term `words` names, in order. A term beside a passage stands as named
/// by the passage.
fn named(words: &Words) -> Vec<Named<'_>> {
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
fn each_term_the_owner_added_has_an_entry_and_the_words_left_out_have_none() {
    let catalogue = catalogue();
    let entries: Vec<(&str, &str)> = catalogue
        .terms
        .iter()
        .map(|term| (term.name, term.term))
        .collect();
    let from = entries
        .iter()
        .position(|entry| *entry == ADDED[0])
        .expect("the first of the terms added has its entry");
    assert_eq!(entries[from..from + ADDED.len()], ADDED);

    for left_out in [
        "buying point",
        "monetary policy",
        "factor costs",
        "portfolio formation",
        "financial expenses",
    ] {
        assert!(
            entries.iter().all(|(_, term)| *term != left_out),
            "{left_out}"
        );
    }
}

#[test]
fn each_part_that_has_had_its_pass_names_the_terms_added_among_its_own() {
    let catalogue = catalogue();
    for (at, expected) in PASSED {
        assert_eq!(named(words_at(&catalogue, at)), *expected, "{at}");
    }
}

/// Its pass will name more in each of these, and takes none of these away.
#[test]
fn each_part_that_waits_names_the_terms_added() {
    let catalogue = catalogue();
    let added = |entry: &ExplainedBy| ADDED.iter().any(|(name, _)| *entry == Term(name));
    for (at, expected) in WAITING {
        let named: Vec<Named> = named(words_at(&catalogue, at))
            .into_iter()
            .filter(|(_, entry)| added(entry))
            .collect();
        assert_eq!(named, *expected, "{at}");
    }
}

/// The growth rate of its `meaning` is the one the forecast assumes.
#[test]
fn the_cash_flows_margin_of_safety_names_the_growth_rate_its_meaning_uses() {
    let catalogue = catalogue();
    let metric = catalogue
        .metrics
        .iter()
        .find(|metric| metric.name == "discounted_cash_flow_margin_of_safety")
        .expect("the catalogue holds the metric");
    assert!(metric.meaning.contains("forecast growth rate"));
    assert!(metric.terms_named.contains(&Term("assumed_growth_rate")));
}
