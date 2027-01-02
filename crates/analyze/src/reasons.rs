//! What a reader is told of a reason: one sentence for each name
//! `analyze-store` states of a reason and of a shape of one, and for each
//! name `fetch-analyze` states of a price source's reason and of a currency
//! its list does not state. Why they stand in analyze, and why analyze fills
//! them, is `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s.
//!
//! Each set is matched with no catch-all, so a name a contract gains does not
//! build until it has its sentence. A sentence holds a place for each thing
//! its reason carries, and a reason handed in has each filled: a concept by
//! its name for a reader, a period as its shape says one, a rule, a condition
//! and a shape each by its own sentence, and a date or the source's own text
//! as the characters carried.

use vfi_contracts::analyze_store::{BasisUnproven, CurrencyUnproven, Names, NoPrice};
use vfi_contracts::fetch_analyze::{self, Unstated};

use crate::catalogue;
use crate::terms::Term;
use crate::words::{
    Entries, Fault, Filling, HELD, Of, Part, Piece, Place, Sentence, Words, carried_in, number_in,
    period_in, said_in, told,
};

const INPUT_NOT_APPLICABLE: Sentence = Sentence {
    name: "input_not_applicable",
    carries: &[Place::Concept, Place::Period],
    // The contract's meaning, and "In plain words" of
    // `docs/adr/how-a-filer-with-no-kind-file-is-normalized.md` and of
    // `docs/adr/which-criteria-the-default-composite-weighs.md`.
    said: Part::Written(&[
        Piece::Said("An amount this figure needs does not apply to this kind of company: "),
        Piece::Place(Place::Concept),
        Piece::Said(", for "),
        Piece::Place(Place::Period),
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("Companies lay out their "),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said(" in different shapes. A "),
        Piece::Term {
            words: "bank",
            of: Term::Bank,
        },
        Piece::Said(
            ", for one, does not divide what it owns and owes into what is due within a \
             year and what comes later, so it has no ",
        ),
        Piece::Term {
            words: "current assets",
            of: Term::CurrentAssets,
        },
        Piece::Said(
            ". This figure needs an amount that a company of this kind does not have, \
             so the tool leaves it blank. That is not the same as an amount the tool \
             could not read, and it says nothing about whether the company is good or \
             bad.",
        ),
    ])),
};

const INPUT_UNKNOWN: Sentence = Sentence {
    name: "input_unknown",
    carries: &[Place::Concept, Place::Period],
    // The contract's meaning, what `Unknown` means in
    // `contracts/canonical-concepts/v4.toml`, and "In plain words" of
    // `docs/adr/how-a-filer-with-no-kind-file-is-normalized.md`.
    said: Part::Written(&[
        Piece::Said("An amount this figure needs could not be read: "),
        Piece::Place(Place::Concept),
        Piece::Said(", for "),
        Piece::Place(Place::Period),
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("The tool looked for the amount in the company's "),
        Piece::Term {
            words: "filings",
            of: Term::Filing,
        },
        Piece::Said(
            " and came away with none it could use. The filings may not give it, may \
             give it in a way the tool does not read, or may not settle which amount \
             stands. It can also be an amount this kind of company does not have, where \
             the tool has not been told what kind it is. This reason does not say \
             which. The tool leaves the figure blank rather than guess a number.",
        ),
    ])),
};

const NO_PERIOD: Sentence = Sentence {
    name: "no_period",
    carries: &[Place::ComputingAt, Place::SoughtBy],
    // The contract's meaning, and "How a sought row is found" of
    // `docs/adr/which-other-period-a-metric-reads.md`.
    said: Part::Written(&[
        Piece::Said("This figure is for "),
        Piece::Place(Place::ComputingAt),
        Piece::Said(", and it also reads a day or a year the tool did not find. "),
        Piece::Place(Place::SoughtBy),
    ]),
    account: Some(Part::Written(&[Piece::Said(
        "Some figures read more than one time: the day a period opens or closes on, \
         or the years before it. The tool looks for exactly that day or that year. \
         Where it holds nothing for it, the figure is blank. No nearby day or year \
         stands in, because its amounts would be different ones that look right.",
    )])),
};

const NO_PRICE: Sentence = Sentence {
    name: "no_price",
    carries: &[Place::Shape],
    // The contract's meaning, "Price-dependent metrics" of
    // `docs/adr/what-analyze-takes-and-returns.md`, and "In plain words" of
    // `docs/adr/how-old-a-close-may-be.md`.
    said: Part::Written(&[
        Piece::Said("This figure needs a "),
        Piece::Term {
            words: "share price",
            of: Term::SharePrice,
        },
        Piece::Said(", and the tool has none to use. "),
        Piece::Place(Place::Shape),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("Some figures set the "),
        Piece::Term {
            words: "price of a share",
            of: Term::SharePrice,
        },
        Piece::Said(
            " beside what the company reported. Where the tool has no price for the day \
             such a figure reads, the figure is blank. The price of another day is \
             never put in its place. Figures worked out from the company's ",
        ),
        Piece::Term {
            words: "filings",
            of: Term::Filing,
        },
        Piece::Said(" alone do not need a price."),
    ])),
};

const BASIS_UNPROVEN: Sentence = Sentence {
    name: "basis_unproven",
    carries: &[Place::Shape],
    // The contract's meaning, and "Why unadjusted" of
    // `docs/adr/price-provider.md`.
    said: Part::Written(&[
        Piece::Said("The tool cannot show that the "),
        Piece::Term {
            words: "share price",
            of: Term::SharePrice,
        },
        Piece::Said(" and the company's own amounts count "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(" in the same way. "),
        Piece::Place(Place::Shape),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("A "),
        Piece::Term {
            words: "split",
            of: Term::Split,
        },
        Piece::Said(" changes how many "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(
            " a company has, and the price of each one with it. An amount counted in \
             the shares of before a split does not belong beside a price from after it. \
             The answer would be wrong by the size of the split, and would still look \
             right. So the tool leaves the figure blank unless it can see that no split \
             gets in the way.",
        ),
    ])),
};

const DECLINED: Sentence = Sentence {
    name: "declined",
    carries: &[Place::Condition],
    // The contract's meaning, and "A duration that is not a year" of
    // `docs/adr/which-duration-precedes-a-duration.md`.
    said: Part::Written(&[
        Piece::Said("The tool gives no figure here. "),
        Piece::Place(Place::Condition),
    ]),
    account: Some(Part::Written(&[Piece::Said(
        "The way a figure is worked out has no answer in some cases. Dividing by \
         zero is one. For some figures, a period that is not a full year is \
         another. The tool leaves the figure blank and says which case this is.",
    )])),
};

const CURRENCY_UNPROVEN: Sentence = Sentence {
    name: "currency_unproven",
    carries: &[Place::Shape],
    // The contract's meaning, and "In plain words" of
    // `docs/adr/which-currency-a-close-may-stand-beside.md`.
    said: Part::Written(&[
        Piece::Said("The tool cannot show that the company's amounts are in the same "),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said(" as the "),
        Piece::Term {
            words: "share price",
            of: Term::SharePrice,
        },
        Piece::Said(". "),
        Piece::Place(Place::Shape),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("A company can keep its "),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said(" in one "),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said(" while its "),
        Piece::Term {
            words: "share price",
            of: Term::SharePrice,
        },
        Piece::Said(
            " is in another. Dividing one by the other, as if they were the same money, gives an \
             answer that looks normal and is off by the ",
        ),
        Piece::Term {
            words: "exchange rate",
            of: Term::ExchangeRate,
        },
        Piece::Said(
            ". So the tool sets a price only beside amounts it can see are in the same currency. \
             Figures worked out from the company's ",
        ),
        Piece::Term {
            words: "filings",
            of: Term::Filing,
        },
        Piece::Said(" alone do not need a price."),
    ])),
};

const NOT_ASKED: Sentence = Sentence {
    name: "not_asked",
    carries: &[],
    // The contract's meaning, and "The second criterion, by arithmetic" of
    // `docs/adr/price-provider.md`.
    said: Part::Written(&[Piece::Said(
        "No price was looked up for this company when its figures were worked out.",
    )]),
    account: Some(Part::Written(&[Piece::Said(
        "The tool looks up a price only when it is asked to, for one company at a \
         time. For this company it was not asked, so this says nothing about the \
         company itself.",
    )])),
};

const DATE_NOT_ASKED: Sentence = Sentence {
    name: "date_not_asked",
    carries: &[Place::Date],
    // The contract's meaning, and the reasons in
    // `docs/adr/what-analyze-takes-and-returns.md`: "This is relative yield at a
    // past period end when the caller asked the valuation date alone."
    said: Part::Written(&[
        Piece::Said("The prices looked up for this company did not take in the one for "),
        Piece::Place(Place::Date),
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[Piece::Said(
        "Some figures also read prices from the past, such as the one at the end of \
         an earlier year. The tool looked for prices for this company, and one of \
         the days this figure reads was not among those it asked for. No other \
         day's price stands in.",
    )])),
};

const ANSWERED_ABSENT: Sentence = Sentence {
    name: "answered_absent",
    carries: &[Place::DateAsked],
    // The contract's meaning. What an answer can be is
    // `contracts/fetch-analyze/v4.toml`'s.
    said: Part::Written(&[
        Piece::Said("The answer for "),
        Piece::Place(Place::DateAsked),
        Piece::Said(" holds no price the tool can use."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said(
            "The tool uses the last price on or before the day a figure reads, and here it has \
             none it can use. The cause can lie with the request, such as no ",
        ),
        Piece::Term {
            words: "key",
            of: Term::Key,
        },
        Piece::Said(
            " or a source that could not be reached. It can also lie with the price, such as one \
             that is too old. The answer kept for that day says which.",
        ),
    ])),
};

const SPLITS_ABSENT: Sentence = Sentence {
    name: "splits_absent",
    carries: &[],
    // The contract's meaning, and the share-basis rule of
    // `docs/adr/what-analyze-takes-and-returns.md`.
    said: Part::Written(&[
        Piece::Said("The tool has no list of the company's "),
        Piece::Term {
            words: "splits",
            of: Term::Split,
        },
        Piece::Said(" from the "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("A "),
        Piece::Term {
            words: "split",
            of: Term::Split,
        },
        Piece::Said(" changes how many "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(" a company has. The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(
            " can give a list of splits beside its prices. Here there is a price and no list, so \
             the tool cannot tell whether there was a split. That does not mean there was one.",
        ),
    ])),
};

const NOT_COVERED: Sentence = Sentence {
    name: "not_covered",
    carries: &[
        Place::CoveredFrom,
        Place::CoveredThrough,
        Place::PeriodEnd,
        Place::TradingDate,
    ],
    // The contract's meaning, the share-basis rule of
    // `docs/adr/what-analyze-takes-and-returns.md`, and "E, and one day" of
    // `docs/adr/share-basis-rule-dates.md`.
    said: Part::Written(&[
        Piece::Said("The tool can see "),
        Piece::Term {
            words: "splits",
            of: Term::Split,
        },
        Piece::Said(" only from "),
        Piece::Place(Place::CoveredFrom),
        Piece::Said(" to "),
        Piece::Place(Place::CoveredThrough),
        Piece::Said(". That does not take in both "),
        Piece::Place(Place::PeriodEnd),
        Piece::Said(", the day the company's amounts run to, and "),
        Piece::Place(Place::TradingDate),
        Piece::Said(", the day of the price."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("The tool can see a "),
        Piece::Term {
            words: "split",
            of: Term::Split,
        },
        Piece::Said(
            " only between the first and the last day it has a price for. The day the \
             company's amounts run to and the day of the price must both fall within \
             that time. Here at least one does not, so a split could have been missed. \
             This can happen where no price was asked for from far enough back, or \
             where the company's amounts run to a day after the last price.",
        ),
    ])),
};

const SPLIT_WITHIN: Sentence = Sentence {
    name: "split_within",
    carries: &[
        Place::SplitDate,
        Place::SplitFactor,
        Place::PeriodEnd,
        Place::TradingDate,
    ],
    // The contract's meaning, and the share-basis rule and Consequences of
    // `docs/adr/what-analyze-takes-and-returns.md`.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" lists a "),
        Piece::Term {
            words: "split",
            of: Term::Split,
        },
        Piece::Said(" on "),
        Piece::Place(Place::SplitDate),
        Piece::Said(", its factor given as "),
        Piece::Place(Place::SplitFactor),
        Piece::Said(". That is not before both "),
        Piece::Place(Place::PeriodEnd),
        Piece::Said(", the day the company's amounts run to, and "),
        Piece::Place(Place::TradingDate),
        Piece::Said(", the day of the price."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("The company's amounts may count "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(" as they were before the "),
        Piece::Term {
            words: "split",
            of: Term::Split,
        },
        Piece::Said(", or as they were after it if a later "),
        Piece::Term {
            words: "report",
            of: Term::Report,
        },
        Piece::Said(
            " counted them again. The tool cannot see which, so it sets no price beside them. \
             It does not try to undo the split. The figure can come back for a period that ends \
             after the split.",
        ),
    ])),
};

const CURRENCY_DIFFERS: Sentence = Sentence {
    name: "currency_differs",
    carries: &[Place::Concept, Place::Period],
    // The contract's meaning, and "In plain words" of
    // `docs/adr/which-currency-a-close-may-stand-beside.md` and of
    // `docs/adr/figures-in-two-currencies-without-a-price.md`.
    said: Part::Written(&[
        Piece::Said("Not given in the "),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said(" of the price: "),
        Piece::Place(Place::Concept),
        Piece::Said(", for "),
        Piece::Place(Place::Period),
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("The company did not give this amount in the "),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said(" the "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" states for the price. It can be that the company keeps its "),
        Piece::Term {
            words: "accounts",
            of: Term::Accounts,
        },
        Piece::Said(
            " in another currency. The tool does not convert one into the other. That would need \
             an ",
        ),
        Piece::Term {
            words: "exchange rate",
            of: Term::ExchangeRate,
        },
        Piece::Said(" for each date, from a source the tool does not have."),
    ])),
};

const CURRENCY_UNSTATED: Sentence = Sentence {
    name: "currency_unstated",
    carries: &[Place::Concept, Place::Period],
    // The contract's meaning, and "What it costs" under "In plain words" of
    // `docs/adr/which-currency-a-close-may-stand-beside.md`.
    said: Part::Written(&[
        Piece::Said("No "),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said(" is stated for this amount: "),
        Piece::Place(Place::Concept),
        Piece::Said(", for "),
        Piece::Place(Place::Period),
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said(
            "Someone typed this amount into the tool by hand, and an amount set that way states \
             no ",
        ),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said(
            ". So the tool cannot tell whether it is in the same currency as the price, and it \
             does not guess.",
        ),
    ])),
};

const CLOSE_CURRENCY_UNSTATED: Sentence = Sentence {
    name: "close_currency_unstated",
    carries: &[],
    // The contract's meaning, and "In plain words" of
    // `docs/adr/which-currency-a-close-may-stand-beside.md`.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" does not state one "),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said(" for the price."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" keeps a list of what it covers and the "),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said(
            " each price is in. For this company the list has no entry, or does not settle on \
             one currency. The tool will not guess the currency, so it sets the price beside no \
             amount of money.",
        ),
    ])),
};

const NO_KEY: Sentence = Sentence {
    name: "no_key",
    carries: &[],
    // The contract's meaning, and "How the key reaches the engine" of
    // `docs/adr/price-provider.md`.
    said: Part::Written(&[
        Piece::Said("No "),
        Piece::Term {
            words: "key",
            of: Term::Key,
        },
        Piece::Said(" for the "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" was given."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("The tool asks the "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" for prices with a "),
        Piece::Term {
            words: "key",
            of: Term::Key,
        },
        Piece::Said(
            " that you supply. None was given, so nothing was asked and there is no price. This \
             says nothing about the company.",
        ),
    ])),
};

const KEY_NOT_A_HEADER_VALUE: Sentence = Sentence {
    name: "key_not_a_header_value",
    carries: &[],
    // The contract's meaning, and "Checked where it is given" of
    // `docs/adr/price-provider.md`.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "key",
            of: Term::Key,
        },
        Piece::Said(" given for the "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" cannot be sent."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "key",
            of: Term::Key,
        },
        Piece::Said(" travels with each request to the "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(
            ", and only some characters can travel that way. The key given holds at least one \
             that cannot, such as an accented letter or a line break. So nothing was sent and \
             there is no price. This says nothing about the company.",
        ),
    ])),
};

const ALLOWANCE_SPENT: Sentence = Sentence {
    name: "allowance_spent",
    carries: &[Place::Allowance],
    // The contract's meaning, and "Once an allowance is spent" of
    // `docs/adr/price-provider.md`.
    said: Part::Written(&[
        Piece::Said("The tool has used up what it may ask of the "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(": "),
        Piece::Place(Place::Allowance),
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("There is a limit to how much the tool may ask of the "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(
            " in a given time. The limit was reached, so the tool did not send this request and \
             there is no price. This says nothing about the company.",
        ),
    ])),
};

const REFUSED: Sentence = Sentence {
    name: "refused",
    carries: &[Place::Status],
    // The contract's meaning, and "What the limit cannot catch" under "In plain
    // words" of `docs/adr/how-old-a-close-may-be.md`.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" answered without giving prices, with "),
        Piece::Term {
            words: "status",
            of: Term::Status,
        },
        Piece::Said(" "),
        Piece::Place(Place::Status),
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" answers each request with a "),
        Piece::Term {
            words: "status",
            of: Term::Status,
        },
        Piece::Said(
            ", a number that says how the request went. This one does not mean success. It can \
             be the source's way of answering for a company that has stopped trading, or it can \
             have to do with the request alone. The tool cannot tell which.",
        ),
    ])),
};

const UNREACHABLE: Sentence = Sentence {
    name: "unreachable",
    carries: &[Place::Why],
    // The contract's meaning. That it does not bear on the company follows from
    // it.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" could not be reached. The cause, in technical words: "),
        Piece::Place(Place::Why),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("The tool tried to ask the "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(
            " and got no answer from it. The cause is given just as it came. With no answer \
             there is no price, and this says nothing about the company.",
        ),
    ])),
};

const UNREADABLE: Sentence = Sentence {
    name: "unreadable",
    carries: &[Place::Why],
    // The contract's meaning. That it does not bear on the company follows from
    // it.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(
            " answered, and the tool could not read the answer. The cause, in technical words: ",
        ),
        Piece::Place(Place::Why),
    ]),
    account: Some(Part::Written(&[Piece::Said(
        "An answer came back, but not in a form the tool can read. The cause is \
         given just as it came. The tool does not guess a price from an answer it \
         cannot read, and this says nothing about the company.",
    )])),
};

const NO_CLOSE: Sentence = Sentence {
    name: "no_close",
    carries: &[],
    // The contract's meaning, and "What the limit cannot catch" under "In plain
    // words" of `docs/adr/how-old-a-close-may-be.md`.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said("'s answer holds no price on or before the day asked for."),
    ]),
    account: Some(Part::Written(&[Piece::Said(
        "The tool uses the last price on or before the day asked for, and the \
         answer held none. That can be the source's way of answering for a company \
         that has stopped trading. The tool cannot tell whether that is so here.",
    )])),
};

const CLOSE_TOO_OLD: Sentence = Sentence {
    name: "close_too_old",
    carries: &[Place::LastTraded],
    // "In plain words" of `docs/adr/how-old-a-close-may-be.md`. It says no count
    // of days: the limit is the price source's.
    said: Part::Written(&[
        Piece::Said(
            "The last price on or before the day asked for is too old to use. It is \
             from ",
        ),
        Piece::Place(Place::LastTraded),
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[Piece::Said(
        "A price is only news on the day it was made. When the last one is too long \
         before the day asked for, the tool refuses to treat it as the price on \
         that day. It usually means the company has stopped trading under the name \
         the tool asked for: it was bought, it failed and was removed from its \
         exchange, it went private, it changed that name, or its trading is halted. \
         The last price is not today's value. If every company on a list shows this \
         at once, the day asked for is probably later than the last day the source \
         has published, and the cause is the day, not the companies.",
    )])),
};

const NO_ROW: Sentence = Sentence {
    name: "no_row",
    carries: &[],
    // The contract's meaning, and "What it costs" under "In plain words" of
    // `docs/adr/which-currency-a-close-may-stand-beside.md`.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said("'s list of "),
        Piece::Term {
            words: "currencies",
            of: Term::Currency,
        },
        Piece::Said(" has no entry for this company."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" keeps a list of what it covers and the "),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said(
            " each price is in. The tool looks there for the exact name the company trades \
             under, and did not find it. The tool will not guess the currency. Why the name is \
             missing is not known.",
        ),
    ])),
};

const ROWS_DISAGREE: Sentence = Sentence {
    name: "rows_disagree",
    carries: &[],
    // The contract's meaning, and "In plain words" of
    // `docs/adr/which-currency-a-close-may-stand-beside.md`.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said("'s list gives more than one "),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said(" for the name this company trades under."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "price source",
            of: Term::PriceSource,
        },
        Piece::Said(" keeps a list of what it covers and the "),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said(
            " each price is in. The name this company trades under stands there more than once, \
             in more than one currency, and the days of the prices do not show which entry is \
             meant. The tool will not guess the currency.",
        ),
    ])),
};

/// Every reason `analyze-store` states, each once, with the shapes it takes.
const REASONS: &[(&Sentence, &[&Sentence])] = &[
    (&INPUT_NOT_APPLICABLE, &[]),
    (&INPUT_UNKNOWN, &[]),
    (&NO_PERIOD, &[]),
    (&NO_PRICE, &[&NOT_ASKED, &DATE_NOT_ASKED, &ANSWERED_ABSENT]),
    (
        &BASIS_UNPROVEN,
        &[&SPLITS_ABSENT, &NOT_COVERED, &SPLIT_WITHIN],
    ),
    (&DECLINED, &[]),
    (
        &CURRENCY_UNPROVEN,
        &[
            &CURRENCY_DIFFERS,
            &CURRENCY_UNSTATED,
            &CLOSE_CURRENCY_UNSTATED,
        ],
    ),
];

/// Every reason `fetch-analyze` states of the price source, each once.
const PRICE_REASONS: &[&Sentence] = &[
    &NO_KEY,
    &KEY_NOT_A_HEADER_VALUE,
    &ALLOWANCE_SPENT,
    &REFUSED,
    &UNREACHABLE,
    &UNREADABLE,
    &NO_CLOSE,
    &CLOSE_TOO_OLD,
];

/// Each way `fetch-analyze` states that the source's list states no one
/// currency, once.
const UNSTATED: &[&Sentence] = &[&NO_ROW, &ROWS_DISAGREE];

pub(crate) fn reason(names: &Names) -> &'static Sentence {
    match names {
        Names::InputNotApplicable { .. } => &INPUT_NOT_APPLICABLE,
        Names::InputUnknown { .. } => &INPUT_UNKNOWN,
        Names::NoPeriod { .. } => &NO_PERIOD,
        Names::NoPrice { .. } => &NO_PRICE,
        Names::BasisUnproven { .. } => &BASIS_UNPROVEN,
        Names::Declined { .. } => &DECLINED,
        Names::CurrencyUnproven { .. } => &CURRENCY_UNPROVEN,
    }
}

pub(crate) fn no_price(shape: &NoPrice) -> &'static Sentence {
    match shape {
        NoPrice::NotAsked {} => &NOT_ASKED,
        NoPrice::DateNotAsked { .. } => &DATE_NOT_ASKED,
        NoPrice::AnsweredAbsent { .. } => &ANSWERED_ABSENT,
    }
}

pub(crate) fn basis_unproven(shape: &BasisUnproven) -> &'static Sentence {
    match shape {
        BasisUnproven::SplitsAbsent {} => &SPLITS_ABSENT,
        BasisUnproven::NotCovered { .. } => &NOT_COVERED,
        BasisUnproven::SplitWithin { .. } => &SPLIT_WITHIN,
    }
}

pub(crate) fn currency_unproven(shape: &CurrencyUnproven) -> &'static Sentence {
    match shape {
        CurrencyUnproven::CurrencyDiffers { .. } => &CURRENCY_DIFFERS,
        CurrencyUnproven::CurrencyUnstated { .. } => &CURRENCY_UNSTATED,
        CurrencyUnproven::CloseCurrencyUnstated {} => &CLOSE_CURRENCY_UNSTATED,
    }
}

pub(crate) fn price_reason(reason: &fetch_analyze::Reason) -> &'static Sentence {
    match reason {
        fetch_analyze::Reason::NoKey {} => &NO_KEY,
        fetch_analyze::Reason::KeyNotAHeaderValue {} => &KEY_NOT_A_HEADER_VALUE,
        fetch_analyze::Reason::AllowanceSpent { .. } => &ALLOWANCE_SPENT,
        fetch_analyze::Reason::Refused { .. } => &REFUSED,
        fetch_analyze::Reason::Unreachable { .. } => &UNREACHABLE,
        fetch_analyze::Reason::Unreadable { .. } => &UNREADABLE,
        fetch_analyze::Reason::NoClose {} => &NO_CLOSE,
        fetch_analyze::Reason::CloseTooOld { .. } => &CLOSE_TOO_OLD,
    }
}

pub(crate) fn unstated(unstated: Unstated) -> &'static Sentence {
    match unstated {
        Unstated::NoRow {} => &NO_ROW,
        Unstated::RowsDisagree {} => &ROWS_DISAGREE,
    }
}

/// What a reader is told by the reason `names` states, whole: each thing it
/// carries filled into its sentence, from the words `kept` gives.
pub(crate) fn said(names: &Names, kept: Entries<'_>) -> Result<Words, Fault> {
    let shape = |said: Words| vec![(Place::Shape, Filling::Words(said))];
    let carried = match names {
        Names::InputNotApplicable { concept, period } | Names::InputUnknown { concept, period } => {
            vec![
                said_in(Place::Concept, Of::Concept(*concept), kept)?,
                period_in(Place::Period, period, kept)?,
            ]
        }
        Names::NoPeriod {
            computing_at,
            sought_by,
        } => vec![
            period_in(Place::ComputingAt, computing_at, kept)?,
            said_in(Place::SoughtBy, Of::Rule(sought_by), kept)?,
        ],
        Names::NoPrice { no_price } => shape(no_price_said(no_price, kept)?),
        Names::BasisUnproven { basis_unproven } => {
            shape(basis_unproven_said(basis_unproven, kept)?)
        }
        Names::Declined { condition } => {
            vec![said_in(Place::Condition, Of::Condition(condition), kept)?]
        }
        Names::CurrencyUnproven { currency_unproven } => {
            shape(currency_unproven_said(currency_unproven, kept)?)
        }
    };
    told(Of::Reason(names), &carried, kept)
}

fn no_price_said(shape: &NoPrice, kept: Entries<'_>) -> Result<Words, Fault> {
    let carried = match shape {
        NoPrice::NotAsked {} => Vec::new(),
        NoPrice::DateNotAsked { date } => vec![carried_in(Place::Date, date)],
        NoPrice::AnsweredAbsent { date_asked } => vec![carried_in(Place::DateAsked, date_asked)],
    };
    told(Of::NoPrice(shape), &carried, kept)
}

fn basis_unproven_said(shape: &BasisUnproven, kept: Entries<'_>) -> Result<Words, Fault> {
    let carried = match shape {
        BasisUnproven::SplitsAbsent {} => Vec::new(),
        BasisUnproven::NotCovered {
            covered_range,
            period_end,
            trading_date,
        } => vec![
            carried_in(Place::CoveredFrom, &covered_range.from),
            carried_in(Place::CoveredThrough, &covered_range.through),
            carried_in(Place::PeriodEnd, period_end),
            carried_in(Place::TradingDate, trading_date),
        ],
        BasisUnproven::SplitWithin {
            split,
            period_end,
            trading_date,
        } => vec![
            carried_in(Place::SplitDate, &split.date),
            number_in(Place::SplitFactor, &split.factor),
            carried_in(Place::PeriodEnd, period_end),
            carried_in(Place::TradingDate, trading_date),
        ],
    };
    told(Of::BasisUnproven(shape), &carried, kept)
}

fn currency_unproven_said(shape: &CurrencyUnproven, kept: Entries<'_>) -> Result<Words, Fault> {
    let carried = match shape {
        CurrencyUnproven::CurrencyDiffers { concept, period }
        | CurrencyUnproven::CurrencyUnstated { concept, period } => vec![
            said_in(Place::Concept, Of::Concept(*concept), kept)?,
            period_in(Place::Period, period, kept)?,
        ],
        CurrencyUnproven::CloseCurrencyUnstated {} => Vec::new(),
    };
    told(Of::CurrencyUnproven(shape), &carried, kept)
}

/// What a reader is told by a price source's `reason`, whole.
pub(crate) fn price_reason_said(
    reason: &fetch_analyze::Reason,
    kept: Entries<'_>,
) -> Result<Words, Fault> {
    let carried = match reason {
        fetch_analyze::Reason::NoKey {}
        | fetch_analyze::Reason::KeyNotAHeaderValue {}
        | fetch_analyze::Reason::NoClose {} => Vec::new(),
        fetch_analyze::Reason::AllowanceSpent { allowance } => {
            vec![carried_in(Place::Allowance, allowance)]
        }
        fetch_analyze::Reason::Refused { status } => {
            vec![carried_in(Place::Status, &status.to_string())]
        }
        fetch_analyze::Reason::Unreachable { why } | fetch_analyze::Reason::Unreadable { why } => {
            vec![carried_in(Place::Why, why)]
        }
        fetch_analyze::Reason::CloseTooOld { last_traded } => {
            vec![carried_in(Place::LastTraded, last_traded)]
        }
    };
    told(Of::PriceReason(reason), &carried, kept)
}

/// What a reader is told where the source's list states no one currency,
/// as `unstated` has it.
pub(crate) fn unstated_said(unstated: Unstated, kept: Entries<'_>) -> Result<Words, Fault> {
    told(Of::Unstated(unstated), &[], kept)
}

/// Every reason `analyze-store` states with the shapes it takes, as the
/// catalogue states them.
pub(crate) fn catalogued() -> Vec<catalogue::Shaped> {
    REASONS
        .iter()
        .map(|(reason, shapes)| catalogue::Shaped::of(reason, shapes).expect(HELD))
        .collect()
}

/// Every reason of the price source, as the catalogue states them.
pub(crate) fn price_reasons() -> Vec<catalogue::Told> {
    PRICE_REASONS
        .iter()
        .map(|reason| catalogue::Told::of(reason).expect(HELD))
        .collect()
}

/// Each way the source's list states no one currency, as the catalogue
/// states them.
pub(crate) fn unstated_currencies() -> Vec<catalogue::Told> {
    UNSTATED
        .iter()
        .map(|unstated| catalogue::Told::of(unstated).expect(HELD))
        .collect()
}
