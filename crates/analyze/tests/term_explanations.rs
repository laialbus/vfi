//! What a reader is told of each term of the trade that has its explanation,
//! where that came from and which entries it leads to, held through the
//! catalogue alone.
//!
//! `docs/adr/where-a-term-of-the-trade-is-explained-once.md`.

use vfi_analyze::catalogue;
use vfi_analyze::catalogue::{ExplainedBy, Run, TermSaid, Words};
use vfi_contracts::canonical_concepts::Concept;

const TABLE: &str = "https://pages.stern.nyu.edu/~adamodar/New_Home_Page/definitions.html";
const APPENDIX: &str = "https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/app2.pdf";

struct Expected {
    name: &'static str,
    explanation: &'static str,
    /// The source, each passage quoted in it between angled brackets.
    source: &'static str,
    /// The copy the passages stand in, and the row or the page of each, in
    /// order.
    copy: &'static str,
    places: &'static [&'static str],
    named: &'static [ExplainedBy],
}

const EXPECTED: &[Expected] = &[
    Expected {
        name: "balance_sheet",
        explanation: "A balance sheet sets out what a company owns, what it owes and what is left \
          for its owners. It is a picture of one day, and not of what came in and went out over a \
          year.",
        source: "Damodaran's appendix on financial statements, which says it <summarizes the \
          assets owned by a firm> and how they were paid for, <at a point in time>. That what is \
          left is the owners', and that one day is not a year, are the tool's own reading.",
        copy: APPENDIX,
        places: &["printed page A2-1", "printed page A2-1"],
        named: &[],
    },
    Expected {
        name: "receivables",
        explanation: "Receivables are money owed to a company, such as what its customers have \
          been billed for and have not paid yet. Some of it may never be paid.",
        source: "Damodaran's appendix on financial statements, which has them as <moneys owed to \
          the firm> and says that some can be <not collectible>.",
        copy: APPENDIX,
        places: &["printed page A2-6", "printed page A2-6"],
        named: &[],
    },
    Expected {
        name: "at_book",
        explanation: "At book means at the amount a company's accounts carry. For what a company \
          owns, that amount mostly starts from what was paid for it, changed since for \
          improvements and for age. So it can differ from what the same thing would sell for \
          today.",
        source: "Damodaran's appendix on financial statements, which writes of what was first \
          paid, so changed: <This historical cost is called the book value>. That at book means \
          at that value, for whatever is counted so, is the tool's own reading.",
        copy: APPENDIX,
        places: &["printed page A2-4"],
        named: &[
            ExplainedBy::Term("accounts"),
            ExplainedBy::Term("book_value"),
        ],
    },
    Expected {
        name: "debt",
        explanation: "Debt is money a company has borrowed and has to pay back. It is one way to \
          pay for what the company owns, and its owners' own money is another. Now and then the \
          word is used more widely, for anything a company owes.",
        source: "Damodaran's appendix on financial statements, which has it as <borrowed money>. \
          The wider use is the tool's own reading of how its sentences use the word.",
        copy: APPENDIX,
        places: &["printed page A2-1"],
        named: &[],
    },
    Expected {
        name: "margin",
        explanation: "A margin is the part of a company's sales that is left once costs are taken \
          off. Which costs are taken off depends on which margin it is. In a margin of safety, or \
          a margin for error, the word means something else: room to spare.",
        source: "Damodaran's table of financial ratios, which has a row for each kind and gives \
          the net one as <Net Income/ Sales>. What is said here of every kind at once, and the \
          other meaning, are the tool's own reading.",
        copy: TABLE,
        places: &["row \"Net Margin\""],
        named: &[
            ExplainedBy::Term("margin_of_safety"),
            ExplainedBy::Concept(Concept::NetIncome),
        ],
    },
    Expected {
        name: "profit",
        explanation: "Profit is what a business brings in over a period, less its costs. There is \
          more than one kind, because some take off only part of the costs. A sale counts when it \
          is made and not when it is paid for, so a profit is not the same as cash.",
        source: "Damodaran's appendix on financial statements, where <Operating expenses are \
          subtracted from revenues>, and other costs after them. That a profit is not the same as \
          cash is the tool's own reading of when it says a sale is counted.",
        copy: APPENDIX,
        places: &["printed page A2-12"],
        named: &[ExplainedBy::Concept(Concept::Revenue)],
    },
    Expected {
        name: "loss",
        explanation: "A loss is the opposite of a profit: the costs came to more than what was \
          brought in. Unless something else makes up for it, it leaves the owners with a smaller \
          stake in the company.",
        source: "Damodaran's appendix on financial statements, which says the owners' stake is \
          <reduced by losses, if any>. That a loss is costs above what was brought in is the \
          tool's own reading of how it works out a profit.",
        copy: APPENDIX,
        places: &["printed page A2-10"],
        named: &[ExplainedBy::Term("profit")],
    },
    Expected {
        name: "earnings",
        explanation: "Earnings are a company's profit. Said alone, the word usually means what is \
          left for the owners once every cost is met, the cost of borrowed money among them. \
          Where the words say earnings before some cost, that cost has not been taken off.",
        source: "Damodaran's appendix on financial statements, which takes off the cost of \
          borrowed money to estimate <earnings to equity investors>. What the word usually means \
          when it stands alone is the tool's own reading.",
        copy: APPENDIX,
        places: &["printed page A2-12"],
        named: &[ExplainedBy::Term("profit"), ExplainedBy::Term("equity")],
    },
    Expected {
        name: "dividend",
        explanation: "A dividend is what a company hands out to its shareholders, those who own a \
          part of it. It is cash, unless the words beside it say otherwise. A company can choose \
          to pay none.",
        source: "Damodaran's table of financial ratios, which has it as <Cash returned to \
          stockholders> and calls it <discretionary>. That words beside it can say it is not cash \
          is the tool's own reading.",
        copy: TABLE,
        places: &["row \"Dividends\"", "row \"Dividends\""],
        named: &[ExplainedBy::Term("shareholder")],
    },
    Expected {
        name: "payout",
        explanation: "Payout is the part of a company's earnings that it pays out as dividends. \
          Where a payout is said to be of something else, such as free cash flow, it is the part \
          of that.",
        source: "Damodaran's table of financial ratios, which says it measures <the proportion of \
          earnings paid out>. A payout of something else is the tool's own reading.",
        copy: TABLE,
        places: &["row \"Dividend Payout\""],
        named: &[
            ExplainedBy::Term("earnings"),
            ExplainedBy::Term("dividend"),
            ExplainedBy::Term("free_cash_flow"),
        ],
    },
    Expected {
        name: "equity",
        explanation: "Equity is the owners' stake in a company, as against the money it has \
          borrowed. The company's accounts measure it as what the company owns, less what it \
          owes. It can also be measured by what the company's shares sell for.",
        source: "Damodaran's appendix on financial statements, which has it as <the funds of the \
          owners>. The two ways to measure it are the tool's own reading of what it says of each \
          side of a company's books.",
        copy: APPENDIX,
        places: &["printed page A2-1"],
        named: &[ExplainedBy::Term("accounts"), ExplainedBy::Term("share")],
    },
];

/// `words`, which are written and hold no place.
fn read(words: &Words, of: &str) -> String {
    let Words::Written(runs) = words else {
        panic!("{of} is not yet written");
    };
    runs.iter()
        .map(|run| match run {
            Run::Said(text) | Run::Term { words: text, .. } => text.to_string(),
            Run::Quoted { words, .. } => format!("<{words}>"),
            Run::Place(place) => panic!("{of} holds {place:?}"),
        })
        .collect()
}

fn cited(words: &Words) -> Vec<&str> {
    let runs = match words {
        Words::NotYetWritten => &[][..],
        Words::Written(runs) => runs,
    };
    runs.iter()
        .filter_map(|run| match run {
            Run::Quoted { cited, .. } => Some(&**cited),
            Run::Said(_) | Run::Term { .. } | Run::Place(_) => None,
        })
        .collect()
}

fn entry<'a>(terms: &'a [TermSaid], name: &str) -> &'a TermSaid {
    terms
        .iter()
        .find(|term| term.name == name)
        .unwrap_or_else(|| panic!("no term is named {name}"))
}

#[test]
fn each_term_is_explained_in_these_words_from_this_source_and_leads_to_these_entries() {
    let terms = catalogue().terms;
    for expected in EXPECTED {
        let name = expected.name;
        let held = entry(&terms, name);
        assert_eq!(read(&held.explanation, name), expected.explanation);
        assert_eq!(read(&held.source, name), expected.source);
        assert_eq!(held.terms_named, expected.named, "{name}");

        let cited = cited(&held.source);
        assert_eq!(cited.len(), expected.places.len(), "{name}");
        for (cited, place) in cited.iter().zip(expected.places) {
            assert!(cited.starts_with("Damodaran, A., "), "{name}: {cited}");
            assert!(cited.contains(expected.copy), "{name}: {cited}");
            assert!(cited.ends_with(place), "{name}: {cited}");
        }
    }
}

#[test]
fn a_term_has_an_explanation_and_a_source_or_neither() {
    for term in catalogue().terms {
        assert_eq!(
            term.explanation == Words::NotYetWritten,
            term.source == Words::NotYetWritten,
            "{} has one of the two and not the other",
            term.name
        );
    }
}
