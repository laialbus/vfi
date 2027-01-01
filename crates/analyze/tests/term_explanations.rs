//! What a reader is told of each term of the trade that has its explanation,
//! where that came from and which entries it leads to, held through the
//! catalogue alone.
//!
//! `docs/adr/where-a-term-of-the-trade-is-explained-once.md`.

use vfi_analyze::catalogue;
use vfi_analyze::catalogue::{ExplainedBy, Run, TermSaid, Words};
use vfi_contracts::canonical_concepts::Concept;

/// A copy a passage is cited from: whose it is, and where it stands.
type Copy = (&'static str, &'static str);

const TABLE: Copy = (
    "Damodaran, A., ",
    "https://pages.stern.nyu.edu/~adamodar/New_Home_Page/definitions.html",
);
const APPENDIX: Copy = (
    "Damodaran, A., ",
    "https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/app2.pdf",
);
const CHAPTER_TWO: Copy = (
    "Damodaran, A., ",
    "chapter 2, \"The Objective in Decision Making\", the author's own copy, \
     https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch2.pdf, 35 sheets, \
     sha256 446c8aeb35c4049747772b29cd6ede50a34fde16e103ab9402c5df27e7444af4",
);
const CHAPTER_SEVEN: Copy = (
    "Damodaran, A., ",
    "chapter 7, \"Capital Structure: Overview of the Financing Decision\", the author's own \
     copy, https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch7.pdf, 45 sheets, \
     sha256 4e2d70bd62f86fc2b38b473e2be0f50e64cf51f933f002e0d53bb9a955284537",
);
const CHAPTER_TEN: Copy = (
    "Damodaran, A., ",
    "chapter 10, \"Dividend Policy\", the author's own copy, \
     https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch10.pdf, 27 sheets, \
     sha256 48ee94e4a9f200d5afc5ae51a0d9c876068c715aebd3992360ca136b648117d6",
);
const CHAPTER_ELEVEN: Copy = (
    "Damodaran, A., ",
    "chapter 11, \"Analyzing Cash Returned to Stockholders\", the author's own copy, \
     https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch11.pdf, 35 sheets, \
     sha256 f88a8666d5234ed45dc8854264a8382808b54dc967c3be39e30bed548fa9c7b9",
);
const COMMISSION: Copy = (
    "Securities and Exchange Commission, ",
    "Question 102.07, May 17, 2016, https://www.sec.gov/corpfin/non-gaap-financial-measures",
);

struct Expected {
    name: &'static str,
    explanation: &'static str,
    /// The source, each passage quoted in it between angled brackets.
    source: &'static str,
    /// The copy each passage stands in, and its row or its page there, in
    /// order.
    places: &'static [(Copy, &'static str)],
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
        places: &[
            (APPENDIX, "printed page A2-1"),
            (APPENDIX, "printed page A2-1"),
        ],
        named: &[],
    },
    Expected {
        name: "receivables",
        explanation: "Receivables are money owed to a company, such as what its customers have \
          been billed for and have not paid yet. Some of it may never be paid.",
        source: "Damodaran's appendix on financial statements, which has them as <moneys owed to \
          the firm> and says that some can be <not collectible>.",
        places: &[
            (APPENDIX, "printed page A2-6"),
            (APPENDIX, "printed page A2-6"),
        ],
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
        places: &[(APPENDIX, "printed page A2-4")],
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
        places: &[(APPENDIX, "printed page A2-1")],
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
        places: &[(TABLE, "row \"Net Margin\"")],
        named: &[
            ExplainedBy::Concept(Concept::Revenue),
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
        places: &[(APPENDIX, "printed page A2-12")],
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
        places: &[(APPENDIX, "printed page A2-10")],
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
        places: &[(APPENDIX, "printed page A2-12")],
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
        places: &[(TABLE, "row \"Dividends\""), (TABLE, "row \"Dividends\"")],
        named: &[ExplainedBy::Term("shareholder")],
    },
    Expected {
        name: "payout",
        explanation: "Payout is the part of a company's earnings that it pays out as dividends. \
          Where a payout is said to be of something else, such as free cash flow, it is the part \
          of that.",
        source: "Damodaran's table of financial ratios, which says it measures <the proportion of \
          earnings paid out>. A payout of something else is the tool's own reading.",
        places: &[(TABLE, "row \"Dividend Payout\"")],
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
        places: &[(APPENDIX, "printed page A2-1")],
        named: &[ExplainedBy::Term("accounts"), ExplainedBy::Term("share")],
    },
    Expected {
        name: "share",
        explanation: "A share is one of the parts that the ownership of a company is divided \
          into. Shares of one kind are alike: each has the same claim on what the company pays \
          out to its owners, and the same say in its votes, if that kind has any. A company can \
          have more than one kind.",
        source: "Damodaran's book on corporate finance, which says that where they are all alike \
          each one has <a proportional share> of what is paid out and of <the voting rights>, \
          and that there can be <different classes>. That a share is a part of the ownership, \
          and that the shares of any one kind are alike, are the tool's own reading.",
        places: &[
            (CHAPTER_SEVEN, "printed page 5"),
            (CHAPTER_SEVEN, "printed page 5"),
            (CHAPTER_SEVEN, "printed page 5"),
        ],
        named: &[],
    },
    Expected {
        name: "common",
        explanation: "Common is said of a company's ordinary shares, and of what belongs to them, \
          as against its preferred ones. The preferred ones are promised a set payment, which \
          comes first. The common ones have a claim on what is left.",
        source: "Damodaran's book on corporate finance, which says that <preferred stockholders \
          have a different type of claim on the firm than common stockholders>, that the \
          preferred ones have <a promised payment> and that an owner's claim is on what is left \
          <after meeting all other promised claims>. That common means ordinary, and that the \
          promise to the preferred ones is among those claims, are the tool's own reading.",
        places: &[
            (APPENDIX, "printed page A2-16"),
            (CHAPTER_SEVEN, "printed page 14"),
            (CHAPTER_SEVEN, "printed page 2"),
        ],
        named: &[ExplainedBy::Term("share")],
    },
    Expected {
        name: "shareholder",
        explanation: "A shareholder is whoever owns at least one share of a company, be it a \
          person or another company. Together, the shareholders are the company's owners.",
        source: "Damodaran's book on corporate finance, which calls them stockholders too. It has \
          <the owners of the company (stockholders)>, and says that one of them <may be another \
          company>. That owning one is enough is the tool's own reading.",
        places: &[
            (CHAPTER_TWO, "printed page 14"),
            (CHAPTER_TWO, "printed page 13"),
        ],
        named: &[ExplainedBy::Term("share")],
    },
    Expected {
        name: "accounts",
        explanation: "A company's accounts are the statements that sum up its money. One sets out \
          what it owns and what it owes on one day. Others set out its sales and its costs over \
          a period, and where its cash came from and went.",
        source: "Damodaran's appendix on financial statements, which names the basic ones and \
          says that they <summarize information about a firm>, and that one of them gives the \
          <sources and uses of cash>. That a company's accounts are these statements is the \
          tool's own reading.",
        places: &[
            (APPENDIX, "printed page A2-1"),
            (APPENDIX, "printed page A2-3"),
        ],
        named: &[ExplainedBy::Concept(Concept::Revenue)],
    },
    Expected {
        name: "free_cash_flow",
        explanation: "Free cash flow is the cash a company's business brings in over a period, \
          its operating cash flow, less what it spends on property, equipment and software, its \
          capital expenditure. It is below zero when the spending is the larger of the two.",
        source: "The United States Securities and Exchange Commission, which says it is typically \
          worked out as the cash from <operating activities>, <less capital expenditures>. What \
          that spending is on, and that the amount can be below zero, are the tool's own \
          reading.",
        places: &[
            (
                COMMISSION,
                "as the tool's own record of its cash flow method quotes it",
            ),
            (
                COMMISSION,
                "as the tool's own record of its cash flow method quotes it",
            ),
        ],
        named: &[
            ExplainedBy::Concept(Concept::OperatingCashFlow),
            ExplainedBy::Concept(Concept::CapitalExpenditure),
        ],
    },
    Expected {
        name: "declared",
        explanation: "A dividend is declared when a company's board says that it will be paid, \
          and how much it will be. The money usually follows some weeks later. So what is \
          declared in a period can differ from the cash paid in it.",
        source: "Damodaran's chapter on dividend policy, which has <the date on which the board \
          of directors declares the dollar dividend that will be paid>, and has it paid out <a \
          few weeks later>. That what is declared in a period can differ from the cash paid in \
          it is the tool's own reading.",
        places: &[
            (CHAPTER_TEN, "printed page 2"),
            (CHAPTER_TEN, "printed page 2"),
        ],
        named: &[ExplainedBy::Term("dividend"), ExplainedBy::Term("board")],
    },
    Expected {
        name: "board",
        explanation: "The board, or board of directors, is the group of people a company's \
          shareholders elect to watch over those who run it. It is usually the board that sets \
          the dividend.",
        source: "Damodaran's book on corporate finance, which says that the board <oversees the \
          management>, calls its members <elected representatives of the stockholders> and has \
          dividends <usually set by the board of directors>.",
        places: &[
            (CHAPTER_TWO, "printed page 10"),
            (CHAPTER_TWO, "printed page 10"),
            (CHAPTER_TEN, "printed page 2"),
        ],
        named: &[
            ExplainedBy::Term("shareholder"),
            ExplainedBy::Term("dividend"),
        ],
    },
    Expected {
        name: "regular",
        explanation: "A regular dividend is one a company pays at even intervals, such as once a \
          year or several times a year. Paying one usually commits a company to go on paying it, \
          though it can still stop.",
        source: "Damodaran's book on corporate finance, which says that it is <paid at regular \
          intervals> and that such ones <typically commit the firm to continue payment in \
          future periods>. That a company can still stop is the tool's own reading.",
        places: &[
            (CHAPTER_TEN, "printed page 3"),
            (CHAPTER_ELEVEN, "printed page 6"),
        ],
        named: &[ExplainedBy::Term("dividend")],
    },
    Expected {
        name: "special_dividend",
        explanation: "A special dividend is a dividend a company pays apart from any regular one, \
          and at no set times. Paying one does not bind the company to pay as much again, so a \
          year with one can be followed by a year without.",
        source: "Damodaran's book on corporate finance, which says that it is paid <in addition \
          to the regular dividend> and <at irregular intervals>, and that such ones <do not \
          commit the firm to making similar payments in the future>. That a company with no \
          regular dividend can pay one too, and that a year without can follow, are the tool's \
          own reading.",
        places: &[
            (CHAPTER_TEN, "printed page 3"),
            (CHAPTER_TEN, "printed page 3"),
            (CHAPTER_ELEVEN, "printed page 6"),
        ],
        named: &[ExplainedBy::Term("dividend"), ExplainedBy::Term("regular")],
    },
    Expected {
        name: "buying_back_shares",
        explanation: "Buying back shares is a company paying for shares of its own. Like a \
          dividend, it hands cash to shareholders, but only to those who choose to sell. Unless \
          the company also sells new ones, fewer shares are left, and each stands for a larger \
          part of the company.",
        source: "Damodaran's chapter on cash handed to stockholders, which says that it goes to \
          <those stockholders who choose to sell their stock to the firm>, that it <reduces the \
          number of shares outstanding> and that those who do not sell end up with <a larger \
          proportion of the firm>. The last is said there of those who run the company. That it \
          holds of everyone who does not sell, and that selling new ones can undo it, are the \
          tool's own reading.",
        places: &[
            (CHAPTER_ELEVEN, "printed page 3"),
            (CHAPTER_ELEVEN, "printed page 2"),
            (CHAPTER_ELEVEN, "printed page 7"),
        ],
        named: &[
            ExplainedBy::Term("share"),
            ExplainedBy::Term("dividend"),
            ExplainedBy::Term("shareholder"),
            ExplainedBy::Term("stock"),
            ExplainedBy::Concept(Concept::SharesOutstanding),
        ],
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
            let ((whose, copy), place) = place;
            assert!(cited.starts_with(whose), "{name}: {cited}");
            assert!(cited.contains(copy), "{name}: {cited}");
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

/// The passage is quoted by the metrics that read free cash flow, and its
/// citation is stated in two places.
#[test]
fn free_cash_flow_rests_on_the_passage_the_metrics_that_read_it_quote() {
    let catalogue = catalogue();
    let quoted = |words: &Words| -> Vec<(String, String)> {
        let Words::Written(runs) = words else {
            panic!("the source is written");
        };
        runs.iter()
            .filter_map(|run| match run {
                Run::Quoted { words, cited, .. } => Some((words.to_string(), cited.to_string())),
                Run::Said(_) | Run::Term { .. } | Run::Place(_) => None,
            })
            .collect()
    };
    let held = quoted(&entry(&catalogue.terms, "free_cash_flow").source);
    assert!(!held.is_empty());
    for name in [
        "dividend_payout_on_free_cash_flow",
        "price_to_free_cash_flow",
        "discounted_cash_flow_value_per_share",
    ] {
        let metric = catalogue
            .metrics
            .iter()
            .find(|metric| metric.name == name)
            .expect("the metric is in the catalogue");
        let passages = quoted(&metric.source);
        for (words, cited) in &held {
            assert!(
                passages
                    .iter()
                    .any(|(whole, at)| whole.contains(words) && at == cited),
                "{name} does not quote {words:?} from {cited:?}"
            );
        }
    }
}
