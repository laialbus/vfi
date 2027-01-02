//! Which metrics a ranking or a screen can use, and the range a figure of each
//! must be in to match a bound or get a place: the table under "Which metrics
//! a ranking or a screen can use" of
//! `docs/adr/how-a-ranking-scores-and-orders-companies.md`, held here and
//! nowhere else. Each row's reason is the record's.
//!
//! A metric the table does not name is refused for both, so a metric added to
//! the catalogue is unusable until it is placed here.

use std::cmp::Ordering;

use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Part, Piece, Place, Sentence};

/// What a ranking or a screen may do with a metric.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Use {
    /// Ranked and screened, its figure placed only within `range`.
    Ranked { range: Range },
    /// Ranked and screened, and as a criterion read at the valuation date a
    /// ranking names.
    Priced,
    /// Screened, and never a criterion: a yes or a no gives two places.
    Screened,
    /// Neither: an amount per share compares share counts and currencies,
    /// not companies.
    No,
}

/// The figures of a metric that read the right way. Each range's only bound
/// is zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Range {
    Any,
    /// Below zero, equity is below zero, and the most indebted reads as the
    /// least.
    AtZeroOrAbove,
    /// Below zero is a dividend paid out of a loss or a negative free cash
    /// flow, and zero is a company that paid nothing or whose dividend read
    /// zero by silence.
    AboveZero,
}

// The words of a range and of a use are the record's, under the heading this file's
// table stands under, but where another section is named. K is that
// record's "In plain words".

const ANY: Sentence = Sentence {
    name: "any",
    carries: &[],
    // The table's rows marked "yes", which state no range.
    said: Part::Written(&[Piece::Said("The figure is used at any value.")]),
    // Enforcement, "Every metric placed", its gap.
    account: Some(Part::Written(&[
        Piece::Said(
            "Being used at any value is no promise that every value reads the right way. A ",
        ),
        Piece::Term {
            words: "margin",
            of: Term::Margin,
        },
        Piece::Said(" over a "),
        Piece::Term {
            words: "revenue",
            of: Term::Revenue,
        },
        Piece::Said(" below zero reads the wrong way, and nothing marks it."),
    ])),
};

const AT_ZERO_OR_ABOVE: Sentence = Sentence {
    name: "at_zero_or_above",
    carries: &[],
    // The table's row "yes, at zero or above".
    said: Part::Written(&[Piece::Said("The figure is used only at zero or above.")]),
    account: Some(Part::Written(&[
        // The same row's reason.
        Piece::Said("Below zero the figure reads the wrong way. "),
        // K, "Where a ranking misleads", its sixth item.
        Piece::Said("A company with "),
        Piece::Term {
            words: "debts",
            of: Term::Debt,
        },
        Piece::Said(" larger than everything it owns shows a negative "),
        Piece::Term {
            words: "debt-to-equity",
            of: Term::DebtToEquity,
        },
        Piece::Said(" figure. That looks like no debt at all."),
    ])),
};

const ABOVE_ZERO: Sentence = Sentence {
    name: "above_zero",
    carries: &[],
    // The table's row "yes, above zero".
    said: Part::Written(&[Piece::Said("The figure is used only above zero.")]),
    // The same row's reason, its silence said as what the tool read.
    account: Some(Part::Written(&[
        Piece::Said("At zero or below the figure reads the wrong way. Below zero is a "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" paid out of a "),
        Piece::Term {
            words: "loss",
            of: Term::Loss,
        },
        Piece::Said(" or out of a negative "),
        Piece::Term {
            words: "free cash flow",
            of: Term::FreeCashFlow,
        },
        Piece::Said(
            ". Zero is a company that paid nothing, or one whose dividend the tool read as zero \
             because its ",
        ),
        Piece::Term {
            words: "filings",
            of: Term::Filing,
        },
        Piece::Said(" were silent on it. A list that rewards a low "),
        Piece::Term {
            words: "payout",
            of: Term::Payout,
        },
        Piece::Said(" would rank such a company well."),
    ])),
};

const RANKED: Sentence = Sentence {
    name: "ranked",
    carries: &[Place::Range],
    // The table's heading "Ranked and screened", its rows marked "yes".
    said: Part::Written(&[
        Piece::Said("It can be used to rank companies and in a condition. "),
        Piece::Place(Place::Range),
    ]),
    account: None,
};

const PRICED: Sentence = Sentence {
    name: "priced",
    carries: &[],
    // The table's rows "yes, with a price", with "What a user hands in, and
    // what comes back": "A ranking with a price criterion also names one
    // valuation date."
    said: Part::Written(&[
        Piece::Said(
            "It can be used to rank companies and in a condition, and a list that ranks on it \
             names one day for ",
        ),
        Piece::Term {
            words: "share prices",
            of: Term::SharePrice,
        },
        Piece::Said("."),
    ]),
    account: None,
};

const SCREENED: Sentence = Sentence {
    name: "screened",
    carries: &[],
    // The table's row "screened, not ranked".
    said: Part::Written(&[Piece::Said(
        "It can be used in a condition, and not to rank companies.",
    )]),
    // The same row's reason, its count of places said without its number.
    account: Some(Part::Written(&[
        Piece::Said(
            "It is a yes or a no. Ranked on it, every company with a yes would share one place and \
             every company with a no another, so its ",
        ),
        Piece::Term {
            words: "weight",
            of: Term::Weight,
        },
        Piece::Said(" would only decide how far every yes jumps."),
    ])),
};

const NO: Sentence = Sentence {
    name: "no",
    carries: &[],
    // The table's row "no", of its heading "Ranked and screened".
    said: Part::Written(&[Piece::Said(
        "It can be used neither to rank companies nor in a condition.",
    )]),
    // The same row's reason.
    account: Some(Part::Written(&[
        Piece::Said("It is an amount for each "),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(". Such an amount compares how many shares companies have and which "),
        Piece::Term {
            words: "currencies",
            of: Term::Currency,
        },
        Piece::Said(" they report in, not the companies."),
    ])),
};

impl Range {
    /// Every range, each once.
    pub(crate) const ALL: &[Range] = &[Range::Any, Range::AtZeroOrAbove, Range::AboveZero];

    /// What a reader is told of the range, where a figure outside it has no
    /// place.
    pub(crate) fn told(self) -> &'static Sentence {
        match self {
            Range::Any => &ANY,
            Range::AtZeroOrAbove => &AT_ZERO_OR_ABOVE,
            Range::AboveZero => &ABOVE_ZERO,
        }
    }

    pub(crate) fn holds(self, figure: &Number) -> bool {
        match self {
            Range::Any => true,
            Range::AtZeroOrAbove => figure.sign() != Ordering::Less,
            Range::AboveZero => figure.sign() == Ordering::Greater,
        }
    }
}

impl Use {
    /// What a reader is told of every use, each once.
    pub(crate) const TOLD: &[&Sentence] = &[&RANKED, &PRICED, &SCREENED, &NO];

    /// What a reader is told of the use.
    pub(crate) fn told(self) -> &'static Sentence {
        match self {
            Use::Ranked { .. } => &RANKED,
            Use::Priced => &PRICED,
            Use::Screened => &SCREENED,
            Use::No => &NO,
        }
    }

    /// Whether a screen's condition may name the metric.
    pub(crate) fn screened(self) -> bool {
        self != Use::No
    }

    /// The range a figure must be in, where the metric may be ranked.
    pub(crate) fn ranked(self) -> Option<Range> {
        match self {
            Use::Ranked { range } => Some(range),
            Use::Priced => Some(Range::Any),
            Use::Screened | Use::No => None,
        }
    }

    /// The range a figure must be in to match a bound.
    pub(crate) fn range(self) -> Range {
        match self {
            Use::Ranked { range } => range,
            Use::Priced | Use::Screened | Use::No => Range::Any,
        }
    }
}

const YES: Use = Use::Ranked { range: Range::Any };

/// Every metric of the catalogue, by name, in the catalogue's order, with its
/// use.
pub fn table() -> &'static [(&'static str, Use)] {
    TABLE
}

/// What the table says of `metric`, or none where it does not place it.
pub(crate) fn use_of(metric: &str) -> Option<Use> {
    TABLE
        .iter()
        .find(|(name, _)| *name == metric)
        .map(|(_, held)| *held)
}

const TABLE: &[(&str, Use)] = &[
    ("gross_margin", YES),
    ("operating_margin", YES),
    ("net_margin", YES),
    ("interest_coverage", YES),
    (
        "debt_to_equity",
        Use::Ranked {
            range: Range::AtZeroOrAbove,
        },
    ),
    ("liabilities_to_assets", YES),
    ("current_ratio", YES),
    ("quick_ratio", YES),
    ("cash_ratio", YES),
    (
        "dividend_payout_on_earnings",
        Use::Ranked {
            range: Range::AboveZero,
        },
    ),
    (
        "dividend_payout_on_free_cash_flow",
        Use::Ranked {
            range: Range::AboveZero,
        },
    ),
    ("dividend_coverage", YES),
    (
        "dividend_payout_per_share",
        Use::Ranked {
            range: Range::AboveZero,
        },
    ),
    ("dividend_coverage_per_share", YES),
    ("return_on_assets", YES),
    ("asset_turnover", YES),
    ("return_on_equity", YES),
    ("return_on_common_equity", YES),
    ("return_on_capital_employed", YES),
    ("return_on_invested_capital", YES),
    ("retention_per_share", YES),
    ("sustainable_growth_on_common_equity", YES),
    ("dividend_streak", YES),
    ("discounted_cash_flow_value_per_share", Use::No),
    ("discounted_cash_flow_margin_of_safety", Use::Priced),
    ("dividend_growth_rate", YES),
    ("dividend_discount_value_per_share", Use::No),
    ("dividend_discount_margin_of_safety", Use::Priced),
    ("price_to_earnings_per_share", Use::Priced),
    ("price_to_common_book", Use::Priced),
    ("price_to_sales", Use::Priced),
    ("price_to_free_cash_flow", Use::Priced),
    ("dividend_yield_per_share", Use::Priced),
    ("enterprise_value_to_ebit", Use::Priced),
    ("enterprise_value_to_ebitda", Use::Priced),
    ("relative_dividend_yield_per_share", Use::Priced),
    ("piotroski_f_roa", Use::Screened),
    ("piotroski_f_cfo", Use::Screened),
    ("piotroski_f_accrual", Use::Screened),
    ("piotroski_f_delta_roa", Use::Screened),
    ("piotroski_f_delta_margin", Use::Screened),
    ("piotroski_f_delta_turn", Use::Screened),
    ("piotroski_eq_offer", Use::Screened),
    ("piotroski_f_delta_lever", Use::Screened),
    ("piotroski_f_delta_liquid", Use::Screened),
    ("piotroski_f_score", YES),
    ("altman_working_capital_to_total_assets", YES),
    ("altman_retained_earnings_to_total_assets", YES),
    ("altman_ebit_to_total_assets", YES),
    (
        "altman_market_value_of_equity_to_total_liabilities",
        Use::Priced,
    ),
    ("altman_z_score", Use::Priced),
    ("dividend_per_share_increase_years", YES),
    ("earnings_per_share_increase_years", YES),
    ("graham_earnings_buying_point", Use::No),
    ("price_to_graham_earnings_buying_point", Use::Priced),
    ("graham_working_capital_buying_point", Use::No),
    ("price_to_graham_working_capital_buying_point", Use::Priced),
];
