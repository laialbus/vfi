//! The terms named by each sentence that is stated once and used by more than
//! one figure: of the payouts and coverages, the margins of safety, the
//! multiples and the returns. Each is read in one part that uses it, as the
//! catalogue hands the part over.

use vfi_analyze::catalogue;
use vfi_analyze::catalogue::ExplainedBy::{self, Term};
use vfi_analyze::catalogue::{Catalogue, Run, Words};
use vfi_contracts::canonical_concepts::Concept;

/// Stands for a passage quoted, beside which its terms are named.
const PASSAGE: &str = "a passage quoted";

const DEPRECIATION: ExplainedBy = ExplainedBy::Concept(Concept::DepreciationAndAmortization);
const OPERATING_CASH_FLOW: ExplainedBy = ExplainedBy::Concept(Concept::OperatingCashFlow);
const CAPITAL_EXPENDITURE: ExplainedBy = ExplainedBy::Concept(Concept::CapitalExpenditure);
const OPERATING_INCOME: ExplainedBy = ExplainedBy::Concept(Concept::OperatingIncome);
const INTEREST: ExplainedBy = ExplainedBy::Concept(Concept::InterestExpense);
const TAX: ExplainedBy = ExplainedBy::Concept(Concept::IncomeTaxExpense);
const PREFERRED: ExplainedBy = ExplainedBy::Concept(Concept::PreferredEquity);
const INVESTMENTS: ExplainedBy = ExplainedBy::Concept(Concept::ShortTermInvestments);

/// The words that name a term, and the entry it leads to.
type Named<'a> = (&'a str, ExplainedBy);

/// A sentence as a part holds it: the words it opens and closes with, and what
/// it names, in order.
type Sentence<'a> = (&'a str, &'a str, &'a [Named<'a>]);

/// A part, by its metric or its condition.
fn part_of<'a>(catalogue: &'a Catalogue, of: &str, part: &str) -> &'a Words {
    if part == "account" {
        let mut conditions = catalogue.conditions.iter();
        let condition = conditions
            .find(|condition| condition.name == of)
            .expect("the catalogue holds the condition");
        return condition.account.as_ref().expect("the account is written");
    }
    let mut metrics = catalogue.metrics.iter();
    let metric = metrics
        .find(|metric| metric.name == of)
        .expect("the catalogue holds the metric");
    match part {
        "measures" => &metric.measures,
        "high" => &metric.high,
        "low" => &metric.low,
        "misleads" => &metric.misleads,
        "source" => &metric.source,
        _ => panic!("no part here is called {part}"),
    }
}

/// The words of a part as one text, and what it names, each by where in the
/// text it stands.
fn read(words: &Words) -> (String, Vec<(usize, Named<'_>)>) {
    let Words::Written(runs) = words else {
        panic!("the part is written");
    };
    let mut text = String::new();
    let mut named = Vec::new();
    for run in runs {
        let at = text.len();
        match run {
            Run::Said(words) => text.push_str(words),
            Run::Term {
                words,
                explained_by,
            } => {
                named.push((at, (&**words, *explained_by)));
                text.push_str(words);
            }
            Run::Quoted {
                words, terms_named, ..
            } => {
                named.extend(terms_named.iter().map(|entry| (at, (PASSAGE, *entry))));
                text.push_str(words);
            }
            Run::Place(place) => panic!("the part holds {place:?}"),
        }
    }
    (text, named)
}

fn names_in(of: &str, part: &str, sentences: &[Sentence<'_>]) {
    let catalogue = catalogue();
    let (text, named) = read(part_of(&catalogue, of, part));
    for (opens, closes, expected) in sentences {
        let from = text
            .find(opens)
            .unwrap_or_else(|| panic!("{of}, {part} holds no {opens:?}"));
        let to = text[from..]
            .find(closes)
            .unwrap_or_else(|| panic!("{of}, {part} holds no {closes:?} after {opens:?}"));
        let sentence = from..from + to + closes.len();
        let named: Vec<Named> = named
            .iter()
            .filter(|(at, _)| sentence.contains(at))
            .map(|(_, named)| *named)
            .collect();
        assert_eq!(named, *expected, "{of}, {part}: {opens:?}");
    }
}

#[test]
fn the_sentences_the_payouts_and_the_coverages_share_name_their_terms() {
    names_in(
        "dividend_payout_on_earnings",
        "measures",
        &[
            (
                "Dividends are cash",
                "its shareholders. ",
                &[
                    ("Dividends", Term("dividend")),
                    ("shareholders", Term("shareholder")),
                ],
            ),
            (
                "It is one way to ask",
                "afford its dividend. ",
                &[("dividend", Term("dividend"))],
            ),
        ],
    );
    names_in(
        "dividend_payout_on_earnings",
        "misleads",
        &[
            (
                "A figure of 0 can mean",
                "in its filings. ",
                &[("dividend", Term("dividend")), ("filings", Term("filing"))],
            ),
            (
                "It counts cash paid,",
                "can leave out preferred stock. ",
                &[
                    ("dividend", Term("dividend")),
                    ("declared", Term("declared")),
                    ("filing", Term("filing")),
                    ("preferred stock", PREFERRED),
                ],
            ),
            (
                "The profit leaves out",
                "the tool takes that one. ",
                &[
                    ("profit", Term("profit")),
                    (
                        "business the company has discontinued",
                        Term("discontinued_business"),
                    ),
                ],
            ),
        ],
    );
    names_in(
        "dividend_coverage",
        "source",
        &[(
            "No source opened for this figure",
            "The form is the tool's own.",
            &[
                (
                    "payout on earnings",
                    ExplainedBy::Metric("dividend_payout_on_earnings"),
                ),
                (
                    "payout per share",
                    ExplainedBy::Metric("dividend_payout_per_share"),
                ),
            ],
        )],
    );
    names_in(
        "dividend_payout_per_share",
        "misleads",
        &[
            (
                "It counts the dividends declared",
                "the tool can miss it. ",
                &[
                    ("dividends", Term("dividend")),
                    ("declared", Term("declared")),
                    ("special dividend", Term("special_dividend")),
                    ("filing", Term("filing")),
                    ("regular", Term("regular")),
                ],
            ),
            (
                "It is for common shares alone.",
                "not counted as a dividend. ",
                &[
                    ("common shares", Term("common")),
                    ("Dividends", Term("dividend")),
                    ("preferred stock", PREFERRED),
                    ("earnings", Term("earnings")),
                    ("buying back shares", Term("buying_back_shares")),
                ],
            ),
            (
                "The earnings leave out",
                "the tool takes those. ",
                &[
                    ("earnings", Term("earnings")),
                    (
                        "business the company has discontinued",
                        Term("discontinued_business"),
                    ),
                ],
            ),
        ],
    );
}

/// An estimate of value quotes it too.
#[test]
fn the_free_cash_flow_passage_has_its_terms_beside_it() {
    for of in [
        "dividend_payout_on_free_cash_flow",
        "price_to_free_cash_flow",
        "discounted_cash_flow_value_per_share",
    ] {
        names_in(
            of,
            "source",
            &[(
                "typically calculated as",
                "less capital expenditures",
                &[
                    (PASSAGE, Term("cash_flow")),
                    (PASSAGE, OPERATING_CASH_FLOW),
                    (PASSAGE, Term("statement_of_cash_flows")),
                    (PASSAGE, Term("gaap")),
                    (PASSAGE, CAPITAL_EXPENDITURE),
                ],
            )],
        );
    }
}

/// The margin these speak of is one of safety, and none names the margin that
/// is a part of sales.
#[test]
fn the_sentences_the_margins_of_safety_share_name_their_terms() {
    const OF: &str = "discounted_cash_flow_margin_of_safety";
    names_in(
        OF,
        "measures",
        &[(
            "The figure is how much of that",
            "the estimate are the same. ",
            &[],
        )],
    );
    names_in(
        OF,
        "high",
        &[
            ("A high figure means", "always below 1. ", &[]),
            (
                "Damodaran writes of a value",
                "market price: ",
                &[("market", Term("market"))],
            ),
            (
                "There are three possible",
                "the market is wrong",
                &[(PASSAGE, Term("market"))],
            ),
            (". The other two are ", " are ", &[]),
            (
                "that the market is right",
                "draw any conclusions",
                &[(PASSAGE, Term("market"))],
            ),
            (
                ". So a wide margin",
                "is no safety.",
                &[("margin", Term("margin_of_safety"))],
            ),
        ],
    );
    names_in(
        OF,
        "low",
        &[
            ("A low figure means", "above the estimate. ", &[]),
            (". So a low figure can come", "whether it does.", &[]),
        ],
    );
    names_in(
        OF,
        "misleads",
        &[
            (
                "The estimate is as of the end",
                "the day of the price. ",
                &[],
            ),
            (
                " Where the price is all that is missing",
                "because it needs none.",
                &[("per share", Term("share"))],
            ),
        ],
    );
    names_in(
        OF,
        "source",
        &[(
            "The form is the tool's own",
            "read for this tool. ",
            &[("Margin of Safety", Term("margin_of_safety"))],
        )],
    );
}

#[test]
fn the_sentences_the_multiples_of_a_price_share_name_their_terms() {
    names_in(
        "price_to_sales",
        "misleads",
        &[
            (
                "will yield lower values",
                "highly levered firms",
                &[(PASSAGE, Term("levered"))],
            ),
            (
                "The number of shares is the average",
                "and nothing marks it. ",
                &[
                    ("shares", Term("share")),
                    ("issued", Term("issue")),
                    ("bought shares back", Term("buying_back_shares")),
                    ("split", Term("split")),
                ],
            ),
            (
                "A company can have more than one class",
                "nothing here shows it. ",
                &[("common share", Term("common")), ("shares", Term("share"))],
            ),
            (
                "An older figure also uses",
                "paid at that time. ",
                &[("share price", Term("share_price"))],
            ),
            (
                "It is also blank where",
                "a fault of the company.",
                &[
                    ("share price", Term("share_price")),
                    ("shares", Term("share")),
                    ("split", Term("split")),
                    ("filings", Term("filing")),
                    ("currency", Term("currency")),
                ],
            ),
        ],
    );
    names_in(
        "price_to_sales",
        "source",
        &[(
            "Working out what the shares",
            "the tool's own reading of him. ",
            &[
                ("shares", Term("share")),
                ("share price", Term("share_price")),
                ("common shares", Term("common")),
            ],
        )],
    );
    names_in(
        "price_to_sales",
        "high",
        &[("This is one author's account", "no level of its own.", &[])],
    );
    names_in(
        "negative_revenue",
        "account",
        &[(
            "The figure would come out below zero",
            "the lowest price of all.",
            &[],
        )],
    );
}

#[test]
fn the_sentences_the_multiples_of_an_enterprise_value_share_name_their_terms() {
    const OF: &str = "enterprise_value_to_ebit";
    names_in(
        "enterprise_value_to_ebitda",
        "measures",
        &[(
            "Depreciation and amortization are",
            "those charges added back. ",
            &[
                ("Depreciation and amortization", DEPRECIATION),
                ("EBITDA", Term("ebitda")),
                ("operating income", OPERATING_INCOME),
                ("profit", Term("profit")),
                ("interest", INTEREST),
                ("taxes", TAX),
            ],
        )],
    );
    names_in(
        OF,
        "measures",
        &[(
            "What it would take to buy",
            "called its enterprise value. ",
            &[
                ("share price", Term("share_price")),
                ("common shares", Term("common")),
                ("debt", Term("debt")),
                ("short-term investments", INVESTMENTS),
                ("enterprise value", Term("enterprise_value")),
            ],
        )],
    );
    names_in(
        OF,
        "low",
        &[
            (
                "While, as a buyer",
                "the business being acquired.",
                &[(PASSAGE, Term("equity")), (PASSAGE, Term("multiple"))],
            ),
            (
                " A multiple is a figure",
                "a company reports. ",
                &[("multiple", Term("multiple"))],
            ),
            (
                " The tool does not know which",
                "behind a company's figure.",
                &[],
            ),
        ],
    );
    names_in(
        OF,
        "misleads",
        &[
            (
                "A company that owns most of another",
                "belongs to the company. ",
                &[("earnings", Term("earnings"))],
            ),
            (
                "A company that owns a smaller part",
                "in its own, reads high. ",
                &[("earnings", Term("earnings"))],
            ),
            (
                "Preferred stock, which ranks",
                "still has a figure. ",
                &[
                    ("Preferred stock", PREFERRED),
                    ("common stock", Term("common")),
                    ("filings", Term("filing")),
                ],
            ),
            (
                "Pensions and health care",
                "one that borrows to buy. ",
                &[("operating income", OPERATING_INCOME)],
            ),
            (
                "All of the company's cash",
                "makes it read high. ",
                &[("short-term", INVESTMENTS)],
            ),
            (
                "Debt stands as",
                "for more, it reads low. ",
                &[
                    ("Debt", Term("debt")),
                    ("balance sheet", Term("balance_sheet")),
                ],
            ),
            (
                "The debt and the cash are averages",
                "where it fell, high. ",
                &[("debt", Term("debt"))],
            ),
            (
                "There is no figure either",
                "where it holds some. ",
                &[
                    ("filings", Term("filing")),
                    ("shares", Term("share")),
                    ("debt", Term("debt")),
                    ("banks", Term("bank")),
                    ("insurers", Term("insurer")),
                    ("investment companies", Term("investment_company")),
                    ("operating income", OPERATING_INCOME),
                    ("REIT", Term("reit")),
                    ("short-term investments", INVESTMENTS),
                ],
            ),
        ],
    );
    names_in(
        OF,
        "source",
        &[(
            "Taking the debt as",
            "one author's account.",
            &[
                ("debt", Term("debt")),
                ("balance sheet", Term("balance_sheet")),
                ("short-term investments", INVESTMENTS),
                ("shares", Term("share")),
            ],
        )],
    );
}

#[test]
fn the_sentences_the_returns_share_name_their_terms() {
    names_in(
        "return_on_assets",
        "misleads",
        &[
            (
                "Where a company reports only a profit",
                "takes that one. ",
                &[
                    ("profit", Term("profit")),
                    ("discontinued business", Term("discontinued_business")),
                ],
            ),
            (
                "The tool works this out for a quarter",
                "with a year's misleads. ",
                &[("quarter", Term("quarter")), ("profit", Term("profit"))],
            ),
        ],
    );
    names_in(
        "return_on_equity",
        "misleads",
        &[
            (
                "A stake just above zero",
                "below zero for a loss. ",
                &[("profit", Term("profit")), ("loss", Term("loss"))],
            ),
            (
                "The profit leaves out",
                "companies it controls. ",
                &[
                    ("profit", Term("profit")),
                    (
                        "business the company has discontinued",
                        Term("discontinued_business"),
                    ),
                ],
            ),
            ("The stake is the average", "in between is not seen.", &[]),
        ],
    );
    names_in(
        "return_on_capital_employed",
        "misleads",
        &[
            (
                "If the capital was below zero",
                "reads as a loss. ",
                &[("capital", Term("capital")), ("loss", Term("loss"))],
            ),
            (
                "A capital just above zero",
                "below zero for a loss. ",
                &[
                    ("capital", Term("capital")),
                    ("profit", Term("profit")),
                    ("loss", Term("loss")),
                ],
            ),
            (
                "The capital is the average",
                "in between is not seen.",
                &[("capital", Term("capital"))],
            ),
        ],
    );
}

/// Neither of two shared sentences knows what stands before it, so a part that
/// joins them can name a term in each.
#[test]
fn a_part_that_joins_two_shared_sentences_holds_each_term_once_among_its_terms() {
    let catalogue = catalogue();
    let part = part_of(&catalogue, "enterprise_value_to_ebit", "low");
    let multiple = Term("multiple");
    let (_, named) = read(part);
    let naming = named.iter().filter(|(_, (_, entry))| *entry == multiple);
    assert_eq!(naming.count(), 2);
    assert_eq!(part.terms_named(), [Term("equity"), multiple]);
}
