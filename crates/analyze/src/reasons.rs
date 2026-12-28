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
use crate::words::{
    Entries, Fault, Filling, HELD, Of, Part, Place, Sentence, Words, carried_in, number_in,
    period_in, said_in, told,
};

const INPUT_NOT_APPLICABLE: Sentence = Sentence {
    name: "input_not_applicable",
    carries: &[Place::Concept, Place::Period],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const INPUT_UNKNOWN: Sentence = Sentence {
    name: "input_unknown",
    carries: &[Place::Concept, Place::Period],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const NO_PERIOD: Sentence = Sentence {
    name: "no_period",
    carries: &[Place::ComputingAt, Place::SoughtBy],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const NO_PRICE: Sentence = Sentence {
    name: "no_price",
    carries: &[Place::Shape],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const BASIS_UNPROVEN: Sentence = Sentence {
    name: "basis_unproven",
    carries: &[Place::Shape],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const DECLINED: Sentence = Sentence {
    name: "declined",
    carries: &[Place::Condition],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const CURRENCY_UNPROVEN: Sentence = Sentence {
    name: "currency_unproven",
    carries: &[Place::Shape],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const NOT_ASKED: Sentence = Sentence {
    name: "not_asked",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const DATE_NOT_ASKED: Sentence = Sentence {
    name: "date_not_asked",
    carries: &[Place::Date],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const ANSWERED_ABSENT: Sentence = Sentence {
    name: "answered_absent",
    carries: &[Place::DateAsked],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const SPLITS_ABSENT: Sentence = Sentence {
    name: "splits_absent",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const NOT_COVERED: Sentence = Sentence {
    name: "not_covered",
    carries: &[
        Place::CoveredFrom,
        Place::CoveredThrough,
        Place::PeriodEnd,
        Place::TradingDate,
    ],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const SPLIT_WITHIN: Sentence = Sentence {
    name: "split_within",
    carries: &[
        Place::SplitDate,
        Place::SplitFactor,
        Place::PeriodEnd,
        Place::TradingDate,
    ],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const CURRENCY_DIFFERS: Sentence = Sentence {
    name: "currency_differs",
    carries: &[Place::Concept, Place::Period],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const CURRENCY_UNSTATED: Sentence = Sentence {
    name: "currency_unstated",
    carries: &[Place::Concept, Place::Period],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const CLOSE_CURRENCY_UNSTATED: Sentence = Sentence {
    name: "close_currency_unstated",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const NO_KEY: Sentence = Sentence {
    name: "no_key",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const KEY_NOT_A_HEADER_VALUE: Sentence = Sentence {
    name: "key_not_a_header_value",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const ALLOWANCE_SPENT: Sentence = Sentence {
    name: "allowance_spent",
    carries: &[Place::Allowance],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const REFUSED: Sentence = Sentence {
    name: "refused",
    carries: &[Place::Status],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const UNREACHABLE: Sentence = Sentence {
    name: "unreachable",
    carries: &[Place::Why],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const UNREADABLE: Sentence = Sentence {
    name: "unreadable",
    carries: &[Place::Why],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const NO_CLOSE: Sentence = Sentence {
    name: "no_close",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const CLOSE_TOO_OLD: Sentence = Sentence {
    name: "close_too_old",
    carries: &[Place::LastTraded],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const NO_ROW: Sentence = Sentence {
    name: "no_row",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

const ROWS_DISAGREE: Sentence = Sentence {
    name: "rows_disagree",
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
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
