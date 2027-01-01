//! What a reader is told of a line of a statement: a concept's name and what
//! the line is, what each state of a concept means, and what each way a value
//! is set means. Each set is matched with no catch-all, so a concept, a state
//! or a way the vocabulary gains does not build until it has its words. Why
//! they stand in analyze is
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s.
//!
//! The vocabulary states each concept's own name and meaning. Neither is
//! typed here a second time: an entry is held by the concept itself.

use vfi_contracts::canonical_concepts::{Concept, Resolution, SetBy};

use crate::catalogue;
use crate::terms::Term;
use crate::words::{Fault, HELD, Part, Piece, Sentence, named_in, plain};

/// A part, as its words in order: a text the tool says, or `[Term "text"]`
/// where the text uses that term.
macro_rules! words {
    ($($piece:tt)+) => { Part::Written(&[$( piece!($piece) ),+]) };
}

macro_rules! piece {
    ([$term:ident $words:literal]) => {
        Piece::Term {
            words: $words,
            of: Term::$term,
        }
    };
    ($words:literal) => {
        Piece::Said($words)
    };
}

/// The name a person reads for `concept`: a name and no sentence, which stands
/// at the head of a line and inside a sentence. Each comes from the concept's
/// `meaning` in the vocabulary, in the words the metrics' own entries use for
/// the same line.
pub(crate) fn plain_name(concept: Concept) -> Part {
    match concept {
        Concept::Revenue => Part::Written(&[Piece::Said("Revenue")]),
        Concept::GrossProfit => Part::Written(&[Piece::Said("Gross profit")]),
        Concept::OperatingIncome => Part::Written(&[Piece::Said("Operating income")]),
        Concept::PretaxIncome => Part::Written(&[Piece::Said("Profit before tax")]),
        Concept::IncomeTaxExpense => Part::Written(&[Piece::Said("Income tax expense")]),
        // The meaning leaves out what "net income" alone takes in.
        Concept::NetIncome => {
            Part::Written(&[Piece::Said("Net income from continuing operations")])
        }
        Concept::InterestExpense => Part::Written(&[Piece::Said("Interest expense")]),
        Concept::DepreciationAndAmortization => {
            Part::Written(&[Piece::Said("Depreciation and amortization")])
        }
        Concept::PreferredDividends => Part::Written(&[Piece::Said("Preferred dividends")]),
        Concept::EarningsPerShareDiluted => Part::Written(&[Piece::Said(
            "Diluted earnings per share from continuing operations",
        )]),
        Concept::DilutedSharesWeightedAverage => {
            Part::Written(&[Piece::Said("Weighted average diluted shares")])
        }
        Concept::SharesOutstanding => Part::Written(&[Piece::Said("Common shares outstanding")]),
        Concept::DividendsDeclaredPerShare => {
            Part::Written(&[Piece::Said("Dividends declared per common share")])
        }
        Concept::TotalAssets => Part::Written(&[Piece::Said("Total assets")]),
        Concept::CurrentAssets => Part::Written(&[Piece::Said("Current assets")]),
        Concept::Inventory => Part::Written(&[Piece::Said("Inventory")]),
        Concept::CashAndEquivalents => Part::Written(&[Piece::Said("Cash and equivalents")]),
        Concept::ShortTermInvestments => Part::Written(&[Piece::Said("Short-term investments")]),
        Concept::TotalLiabilities => Part::Written(&[Piece::Said("Total liabilities")]),
        Concept::CurrentLiabilities => Part::Written(&[Piece::Said("Current liabilities")]),
        // The meaning counts the part of long-term debt that is due within a year.
        Concept::ShortTermDebt => Part::Written(&[Piece::Said("Debt due within a year")]),
        Concept::LongTermDebt => Part::Written(&[Piece::Said("Long-term debt")]),
        Concept::ShareholdersEquity => Part::Written(&[Piece::Said("Shareholders' equity")]),
        Concept::PreferredEquity => Part::Written(&[Piece::Said("Preferred stock")]),
        Concept::RetainedEarnings => Part::Written(&[Piece::Said("Retained earnings")]),
        Concept::OperatingCashFlow => Part::Written(&[Piece::Said("Cash from operations")]),
        Concept::CapitalExpenditure => Part::Written(&[Piece::Said(
            "Cash spent on property, equipment and software",
        )]),
        Concept::DividendsPaid => Part::Written(&[Piece::Said("Dividends paid")]),
    }
}

/// What the line `concept` names is, in a sentence or two. Each says what the
/// concept's `meaning` in the vocabulary says, revenue's `reading` for each
/// kind of company with it, and no more. None says how a high or a low amount
/// is read.
fn what_it_is(concept: Concept) -> Part {
    match concept {
        // "An ordinary company (a shop, a factory, a software firm)" is "In
        // plain words" of
        // `docs/adr/how-a-filer-with-no-kind-file-is-normalized.md`.
        Concept::Revenue => words![
            "What the business brought in over the period, before the costs of running it are \
             taken off. What counts depends on the kind of company: for an ordinary one, such as \
             a shop or a factory, its sales alone, after what customers sent back and any \
             reductions in price; for a "
            [Bank "bank"]
            ", what it earns in interest less the "
            [InterestExpense "interest"]
            " it pays, with its other income; for an "
            [Insurer "insurer"]
            ", the "
            [Premiums "premiums"]
            " it earned, less those it passed on to other insurers, with what its investments \
             brought in; for a "
            [Reit "REIT"]
            ", all that it reports as revenue; and for an "
            [InvestmentCompany "investment company"]
            ", all the income from its investments."
        ],
        Concept::GrossProfit => words![
            [Revenue "Revenue"]
            " less the cost of producing what was sold: the materials, the labor, and the "
            [Overheads "overheads"]
            " the company counts in that cost."
        ],
        Concept::OperatingIncome => words![
            [Profit "Profit"]
            " from the ordinary business, after all the costs of running it and before "
            [InterestExpense "interest"]
            " and "
            [IncomeTaxExpense "tax"]
            ". What the company earned in interest and from investments is left out too."
        ],
        Concept::PretaxIncome => words![
            [Profit "Profit"]
            " after "
            [InterestExpense "interest"]
            " is taken off and before "
            [IncomeTaxExpense "income tax"]
            " is."
        ],
        Concept::IncomeTaxExpense => words![
            "All the income tax charged against the period's "
            [Profit "profit"]
            ", both what is due now and what is put off until later. It is the charge the \
             company's "
            [Accounts "accounts"]
            " show, and not the cash paid."
        ],
        Concept::NetIncome => words![
            "The "
            [Profit "profit"]
            " after "
            [IncomeTaxExpense "tax"]
            " from "
            [ContinuingOperations "continuing operations"]
            " that belongs to the company's own "
            [Shareholder "shareholders"]
            ". It leaves out any "
            [DiscontinuedBusiness "discontinued business"]
            ", the part that belongs to "
            [NonControllingInterests "non-controlling interests"]
            " and, in older years, what the "
            [Accounts "accounts"]
            " set apart as "
            [ExtraordinaryItems "extraordinary"]
            "."
        ],
        Concept::InterestExpense => words![
            "The cost of borrowed money charged to the period, with nothing taken off for \
             interest the company earned. Where the company gives only the one less the other, \
             and the tool cannot take them apart, the tool gives no amount."
        ],
        // The meaning does not say what either charge is, so neither do these.
        Concept::DepreciationAndAmortization => words![
            "What is charged to the period as "
            [Depreciation "depreciation"]
            ", on things the company owns that can be touched, and as "
            [Amortization "amortization"]
            ", on things it owns that cannot, added together."
        ],
        Concept::PreferredDividends => words![
            "What is taken off the period's "
            [Profit "profit"]
            " to leave the part that is for "
            [Common "common"]
            " "
            [Shareholder "shareholders"]
            ": the "
            [Dividend "dividends"]
            " "
            [Declared "declared"]
            " for the period on "
            [PreferredStock "preferred stock"]
            ", with any other adjustments for it that the company makes in the same place."
        ],
        Concept::EarningsPerShareDiluted => words![
            "The "
            [Profit "profit"]
            " from "
            [ContinuingOperations "continuing operations"]
            " for each "
            [Share "share"]
            ", on a "
            [Diluted "diluted"]
            " basis, as the company reports it. The tool does not work it out, because "
            [NetIncome "net income"]
            " divided by a count of shares can come to something else."
        ],
        Concept::DilutedSharesWeightedAverage => words![
            "The count of "
            [Share "shares"]
            " that the company's reported "
            [Diluted "diluted"]
            " "
            [EarningsPerShare "earnings per share"]
            " is divided by. It is a "
            [WeightedAverage "weighted average"]
            ", and not the count on one day."
        ],
        Concept::SharesOutstanding => words![
            "How many "
            [Common "common shares"]
            " were "
            [Outstanding "outstanding"]
            " on one stated day, at or near the last day of the period. It is the count on that \
             day, and not an average."
        ],
        Concept::DividendsDeclaredPerShare => words![
            "The "
            [Dividend "dividends"]
            " the company "
            [Declared "declared"]
            " for the period on each "
            [Common "common share"]
            ", with "
            [Regular "regular"]
            " and "
            [SpecialDividend "special dividends"]
            " added together."
        ],
        Concept::TotalAssets => words![
            "Everything the company controls on the last day of the period, as its "
            [BalanceSheet "balance sheet"]
            " adds it up."
        ],
        Concept::CurrentAssets => words![
            "The part of what the company controls that is expected to become cash within a \
             year, or within one "
            [OperatingCycle "operating cycle"]
            " of the business, as its "
            [BalanceSheet "balance sheet"]
            " adds it up."
        ],
        Concept::Inventory => words![
            "Goods held for sale, goods still being made, and the materials to make them, at the \
             amount the company's "
            [Accounts "accounts"]
            " carry them at on the last day of the period."
        ],
        Concept::CashAndEquivalents => words![
            "Cash, "
            [DepositsDrawnOnDemand "deposits that can be drawn on demand"]
            ", and investments so close to being paid back that a change in "
            [InterestRate "interest rates"]
            " hardly changes what they are worth. "
            [MarketableSecurities "Marketable securities"]
            " the company counts apart from these are left out."
        ],
        Concept::ShortTermInvestments => words![
            [MarketableSecurities "Marketable securities"]
            " the company holds on the last day of the period instead of cash. Its "
            [BalanceSheet "balance sheet"]
            " shows them among its "
            [CurrentAssets "current assets"]
            " and apart from "
            [CashAndEquivalents "cash and equivalents"]
            ", and those it does not count as current are left out."
        ],
        Concept::TotalLiabilities => {
            words!["Everything the company owes on the last day of the period."]
        }
        Concept::CurrentLiabilities => words![
            "The part of what the company owes that is due within a year, or within one "
            [OperatingCycle "operating cycle"]
            " of the business, as its "
            [BalanceSheet "balance sheet"]
            " adds it up."
        ],
        Concept::ShortTermDebt => words![
            "Borrowings that bear "
            [InterestExpense "interest"]
            " and are due within a year: the part of "
            [LongTermDebt "long-term debt"]
            " that falls due in that time, "
            [NotesPayable "notes payable"]
            ", "
            [CommercialPaper "commercial paper"]
            " and "
            [FinanceLease "finance leases"]
            ". It leaves out what is not borrowing in this sense: bills owed to suppliers, costs \
             run up and not yet paid, a "
            [Bank "bank"]
            "'s "
            [Deposits "deposits"]
            " and "
            [OperatingLease "operating leases"]
            "."
        ],
        Concept::LongTermDebt => words![
            "Borrowings that bear "
            [InterestExpense "interest"]
            " and are due after more than a year, "
            [FinanceLease "finance leases"]
            " among them. The part that falls due within a year is left out, and so are "
            [OperatingLease "operating leases"]
            "."
        ],
        // "What it owns, less what it owes" is "In plain words" of
        // `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`.
        Concept::ShareholdersEquity => words![
            "What is left for the company's own "
            [Shareholder "shareholders"]
            " when what it owes is taken from what it owns. The claim of "
            [PreferredStock "preferred stock"]
            " is in it, and the part that belongs to "
            [NonControllingInterests "non-controlling interests"]
            " is not."
        ],
        Concept::PreferredEquity => words![
            "The amount the company's "
            [Accounts "accounts"]
            " carry for the claim of preferred stock on the last day of the period. It takes in "
            [RedeemableStock "preferred stock that can be redeemed"]
            ", which a company may show outside its "
            [Equity "equity"]
            ", since both come ahead of the "
            [Common "common"]
            " "
            [Shareholder "shareholder"]
            "."
        ],
        Concept::RetainedEarnings => words![
            "All the "
            [Profit "profit"]
            " the company has kept and not paid out, added up since it began."
        ],
        Concept::OperatingCashFlow => words![
            "The cash the company's operations brought in over the period, less the cash they \
             used. It is after changes in "
            [WorkingCapital "working capital"]
            ", and after "
            [InterestExpense "interest"]
            " and "
            [IncomeTaxExpense "tax"]
            " where the company counts them here."
        ],
        Concept::CapitalExpenditure => words![
            "Cash the company spent over the period to acquire and improve property, "
            [Plant "plant"]
            " and equipment, and software it records as an asset."
        ],
        Concept::DividendsPaid => words![
            "Cash the company paid out as "
            [Dividend "dividends"]
            " over the period, to every class of "
            [Shareholder "shareholder"]
            ", "
            [Common "common"]
            " and preferred together."
        ],
    }
}

// What a state means is its `means` in `contracts/canonical-concepts/v4.toml`,
// and that the two absences are never confused is `GOALS.md`'s, in M4.

const VALUE: Sentence = Sentence {
    name: "Value",
    carries: &[],
    said: words!["The tool has an amount for this line."],
    // What the state carries, and the property "negative is a value".
    account: Some(words![
        "The tool settled on an amount for this line. It was read from a "
        [Filing "filing"]
        ", stated by a rule of the tool's own, or taken as zero where nothing was given, and the \
         tool keeps which. An amount below zero is an amount like any other, and is not a blank."
    ]),
};

const NOT_APPLICABLE: Sentence = Sentence {
    name: "NotApplicable",
    carries: &[],
    said: words!["A company of this kind has no such line."],
    // The bank is "In plain words" of
    // `docs/adr/how-a-filer-with-no-kind-file-is-normalized.md`. That nothing
    // was looked for is the property "applicability is asked first".
    account: Some(words![
        "Companies lay out their "
        [Accounts "accounts"]
        " in different shapes. A "
        [Bank "bank"]
        ", for one, does not divide what it owns and owes into what is due within a year and what \
         comes later, so it has no "
        [CurrentAssets "current assets"]
        ". A company of this kind has no such line, so the tool did not look for an amount. That \
         is not the same as an amount the tool looked for and could not settle. It does not mean \
         that the amount is zero or small, or that the company left something out."
    ]),
};

const UNKNOWN: Sentence = Sentence {
    name: "Unknown",
    carries: &[],
    said: words!["The tool looked for this amount and could not settle one."],
    // What the state carries. That the kind may not be known is the property
    // "no kind, no NotApplicable".
    account: Some(words![
        "The tool looked for this line in the company's "
        [Filing "filings"]
        " for the period and came away with no amount it could use. The filings may not give it, \
         may give it in a way the tool does not read, or may not settle which amount stands. It \
         can also be a line this kind of company does not have, where the tool has not been told \
         what kind it is. The tool leaves the line blank rather than guess. The blank does not \
         mean that the amount is zero or small, or that the company did anything wrong."
    ]),
};

/// Every state of a concept, in the vocabulary's order.
pub(crate) const STATES: &[&Sentence] = &[&VALUE, &NOT_APPLICABLE, &UNKNOWN];

/// What a reader is told of `state`.
pub(crate) fn state(state: &Resolution) -> &'static Sentence {
    match state {
        Resolution::Value { .. } => &VALUE,
        Resolution::NotApplicable { .. } => &NOT_APPLICABLE,
        Resolution::Unknown { .. } => &UNKNOWN,
    }
}

// What a way means is in what the vocabulary's `Value` carries, and in
// `docs/adr/what-normalize-emits.md`, where it gives each way its carriage.

const READ: Sentence = Sentence {
    name: "read",
    carries: &[],
    said: words!["Read from a " [Filing "filing"] "."],
    // That a rule can put a line together from its parts is in the meanings of
    // revenue and of gross profit.
    account: Some(words![
        "The amount comes from one of the company's "
        [Filing "filings"]
        ". A rule of the tool's says what in a filing gives this line. Where the filing gives \
         only the parts of an amount, a rule can put it together from them. The tool keeps which \
         filing and which rule it was."
    ]),
};

const ASSERTED: Sentence = Sentence {
    name: "asserted",
    carries: &[],
    said: words![
        "Stated for a "
        [Filing "filing"]
        " by a rule of the tool's own, and not read from it."
    ],
    // "The per-filer override" of `docs/adr/tag-concept-registry.md`.
    account: Some(words![
        "The tool did not read this amount. A rule in the tool's own data states it, for this one \
         company and this one period, and names the "
        [Filing "filing"]
        " it rests on. Where there is such a rule, the tool uses the amount it states and looks \
         for no other."
    ]),
};

const SILENCE: Sentence = Sentence {
    name: "silence",
    carries: &[],
    said: words![
        "No "
        [Filing "filing"]
        " states this amount. The tool took it as zero by a stated rule."
    ],
    // `silence.zero`, `silence.conditional`, and the property "silence is
    // silence in the fact set".
    account: Some(words![
        "The tool found nothing for this line in the company's "
        [Filing "filings"]
        " for the period. For most lines that leaves a blank. For a few, a stated rule of the \
         tool's takes the amount as zero, and this is one of them. The zero is the tool's and not \
         the company's. The rule goes by the "
        [TaggedAmounts "amounts the company tagged"]
        " in its filings, and not by the statements it laid out in them."
    ]),
};

/// Every way a value is set, in the vocabulary's order.
pub(crate) const WAYS: &[&Sentence] = &[&READ, &ASSERTED, &SILENCE];

/// What a reader is told of the way `set_by`.
pub(crate) fn way(set_by: &SetBy) -> &'static Sentence {
    match set_by {
        SetBy::Read { .. } => &READ,
        SetBy::Asserted { .. } => &ASSERTED,
        SetBy::Silence { .. } => &SILENCE,
    }
}

/// `concept` with its name for a reader and what the line is, as the
/// catalogue states it.
pub(crate) fn catalogued(concept: Concept) -> Result<catalogue::Input, Fault> {
    let plain_name = plain(plain_name(concept))?;
    let what_it_is = plain(what_it_is(concept))?;
    Ok(catalogue::Input {
        concept,
        terms_named: named_in([&plain_name, &what_it_is]),
        plain_name,
        what_it_is,
    })
}

/// Every concept of the vocabulary as the catalogue states it, in the
/// vocabulary's order.
pub(crate) fn all() -> Vec<catalogue::Input> {
    Concept::ALL
        .iter()
        .map(|concept| catalogued(*concept).expect(HELD))
        .collect()
}
