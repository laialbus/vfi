//! Every metric of the method: each one's catalogue entry, defined beside it in
//! its own file, and how its number at a row is derived.
//!
//! A metric is added by adding its file here and its derivation to
//! [`DERIVATIONS`]. The name the hand-over carries it by is read from its
//! entry, and from no second list. How an absent input makes a metric absent
//! is `docs/adr/what-analyze-takes-and-returns.md`'s, and every metric reads
//! and writes through the arithmetic that
//! `docs/adr/how-analyze-computes-and-writes-a-figure.md` fixes. A figure's
//! notes are `stated_otherwise.rs`'s, taken from what its derivation read.
//!
//! An entry also holds the words a reader is shown about its figure. The
//! sentence a reader is told under a `declined` condition stands beside the
//! condition's one constant, and each is listed once in [`CONDITIONS`]. The
//! words for a unit and for a shape of period stand once, beside that case
//! of [`Unit`] and of [`Shape`]. Which words are kept where is
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s, and nothing a
//! figure is worked out from reads one.

use std::fmt;

use vfi_contracts::analyze_store::{Metric, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{Concept, Period, Row};
use vfi_contracts::fetch_analyze::Crossing;

use crate::arithmetic::shorter::Kind;
use crate::arithmetic::{INPUT_NOT_A_DECIMAL, Number};
use crate::catalogue;
use crate::concepts;
use crate::settings::{Settings, ShownDigits};
use crate::terms::Term;
use crate::words::{
    Example, Fault, HELD, Part, Piece, Place, Places, Sentence, Unheld, each_once, explaining,
    finish, named_in, plain,
};
use reading::{Computing, Reading, read};

pub(crate) use reading::year::{OVERLAPS_ANOTHER_YEAR, YearLong};

mod altman;
mod altman_ebit_to_total_assets;
mod altman_market_value_of_equity_to_total_liabilities;
mod altman_retained_earnings_to_total_assets;
mod altman_working_capital_to_total_assets;
mod altman_z_score;
mod asset_turnover;
mod capital;
mod cash_ratio;
mod common_shareholder;
mod current_ratio;
mod debt_to_equity;
mod discounted_cash_flow_margin_of_safety;
mod discounted_cash_flow_value_per_share;
mod dividend_coverage;
mod dividend_coverage_per_share;
mod dividend_discount_margin_of_safety;
mod dividend_discount_value_per_share;
mod dividend_growth_rate;
mod dividend_payout_on_earnings;
mod dividend_payout_on_free_cash_flow;
mod dividend_payout_per_share;
mod dividend_per_share_increase_years;
mod dividend_streak;
mod dividend_yield_at_own_close;
mod dividend_yield_per_share;
mod earnings_per_share_increase_years;
mod ebitda;
mod enterprise_value;
mod enterprise_value_to_ebit;
mod enterprise_value_to_ebitda;
mod free_cash_flow;
mod graham_earnings_buying_point;
mod graham_working_capital_buying_point;
mod gross_margin;
mod interest_coverage;
mod liabilities_to_assets;
mod market_capitalisation;
mod net_margin;
mod operating_margin;
mod piotroski;
mod piotroski_eq_offer;
mod piotroski_f_accrual;
mod piotroski_f_cfo;
mod piotroski_f_delta_lever;
mod piotroski_f_delta_liquid;
mod piotroski_f_delta_margin;
mod piotroski_f_delta_roa;
mod piotroski_f_delta_turn;
mod piotroski_f_roa;
mod piotroski_f_score;
mod price_to_common_book;
mod price_to_earnings_per_share;
mod price_to_free_cash_flow;
mod price_to_graham_earnings_buying_point;
mod price_to_graham_working_capital_buying_point;
mod price_to_sales;
mod quick_ratio;
mod reading;
mod relative_dividend_yield_per_share;
mod retention_per_share;
mod return_on_assets;
mod return_on_capital_employed;
mod return_on_common_equity;
mod return_on_equity;
mod return_on_invested_capital;
mod select_blue_chip;
mod stated_otherwise;
mod sustainable_growth_on_common_equity;
mod worked;
mod working_capital;

/// Every metric the method computes, each once.
const DERIVATIONS: &[Derivation] = &[
    gross_margin::GROSS_MARGIN,
    operating_margin::OPERATING_MARGIN,
    net_margin::NET_MARGIN,
    interest_coverage::INTEREST_COVERAGE,
    debt_to_equity::DEBT_TO_EQUITY,
    liabilities_to_assets::LIABILITIES_TO_ASSETS,
    current_ratio::CURRENT_RATIO,
    quick_ratio::QUICK_RATIO,
    cash_ratio::CASH_RATIO,
    dividend_payout_on_earnings::DIVIDEND_PAYOUT_ON_EARNINGS,
    dividend_payout_on_free_cash_flow::DIVIDEND_PAYOUT_ON_FREE_CASH_FLOW,
    dividend_coverage::DIVIDEND_COVERAGE,
    dividend_payout_per_share::DIVIDEND_PAYOUT_PER_SHARE,
    dividend_coverage_per_share::DIVIDEND_COVERAGE_PER_SHARE,
    return_on_assets::RETURN_ON_ASSETS,
    asset_turnover::ASSET_TURNOVER,
    return_on_equity::RETURN_ON_EQUITY,
    return_on_common_equity::RETURN_ON_COMMON_EQUITY,
    return_on_capital_employed::RETURN_ON_CAPITAL_EMPLOYED,
    return_on_invested_capital::RETURN_ON_INVESTED_CAPITAL,
    retention_per_share::RETENTION_PER_SHARE,
    sustainable_growth_on_common_equity::SUSTAINABLE_GROWTH_ON_COMMON_EQUITY,
    dividend_streak::DIVIDEND_STREAK,
    discounted_cash_flow_value_per_share::DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE,
    discounted_cash_flow_margin_of_safety::DISCOUNTED_CASH_FLOW_MARGIN_OF_SAFETY,
    dividend_growth_rate::DIVIDEND_GROWTH_RATE,
    dividend_discount_value_per_share::DIVIDEND_DISCOUNT_VALUE_PER_SHARE,
    dividend_discount_margin_of_safety::DIVIDEND_DISCOUNT_MARGIN_OF_SAFETY,
    price_to_earnings_per_share::PRICE_TO_EARNINGS_PER_SHARE,
    price_to_common_book::PRICE_TO_COMMON_BOOK,
    price_to_sales::PRICE_TO_SALES,
    price_to_free_cash_flow::PRICE_TO_FREE_CASH_FLOW,
    dividend_yield_per_share::DIVIDEND_YIELD_PER_SHARE,
    enterprise_value_to_ebit::ENTERPRISE_VALUE_TO_EBIT,
    enterprise_value_to_ebitda::ENTERPRISE_VALUE_TO_EBITDA,
    relative_dividend_yield_per_share::RELATIVE_DIVIDEND_YIELD_PER_SHARE,
    piotroski_f_roa::PIOTROSKI_F_ROA,
    piotroski_f_cfo::PIOTROSKI_F_CFO,
    piotroski_f_accrual::PIOTROSKI_F_ACCRUAL,
    piotroski_f_delta_roa::PIOTROSKI_F_DELTA_ROA,
    piotroski_f_delta_margin::PIOTROSKI_F_DELTA_MARGIN,
    piotroski_f_delta_turn::PIOTROSKI_F_DELTA_TURN,
    piotroski_eq_offer::PIOTROSKI_EQ_OFFER,
    piotroski_f_delta_lever::PIOTROSKI_F_DELTA_LEVER,
    piotroski_f_delta_liquid::PIOTROSKI_F_DELTA_LIQUID,
    piotroski_f_score::PIOTROSKI_F_SCORE,
    altman_working_capital_to_total_assets::ALTMAN_WORKING_CAPITAL_TO_TOTAL_ASSETS,
    altman_retained_earnings_to_total_assets::ALTMAN_RETAINED_EARNINGS_TO_TOTAL_ASSETS,
    altman_ebit_to_total_assets::ALTMAN_EBIT_TO_TOTAL_ASSETS,
    altman_market_value_of_equity_to_total_liabilities::ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES,
    altman_z_score::ALTMAN_Z_SCORE,
    dividend_per_share_increase_years::DIVIDEND_PER_SHARE_INCREASE_YEARS,
    earnings_per_share_increase_years::EARNINGS_PER_SHARE_INCREASE_YEARS,
    graham_earnings_buying_point::GRAHAM_EARNINGS_BUYING_POINT,
    price_to_graham_earnings_buying_point::PRICE_TO_GRAHAM_EARNINGS_BUYING_POINT,
    graham_working_capital_buying_point::GRAHAM_WORKING_CAPITAL_BUYING_POINT,
    price_to_graham_working_capital_buying_point::PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT,
];

/// The sentence a reader is told under each `declined` condition, each
/// condition once.
const CONDITIONS: &[&Sentence] = &[
    &discounted_cash_flow_value_per_share::DISCOUNT_RATE_NOT_ABOVE_TERMINAL_GROWTH_SAID,
    &reading::year::END_NOT_A_DATE_SAID,
    &crate::arithmetic::INPUT_NOT_A_DECIMAL_SAID,
    &return_on_equity::NEGATIVE_AVERAGE_SHAREHOLDERS_EQUITY_SAID,
    &capital::NEGATIVE_CAPITAL_EMPLOYED_SAID,
    &price_to_common_book::NEGATIVE_COMMON_EQUITY_SAID,
    &dividend_streak::NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE_SAID,
    &price_to_earnings_per_share::NEGATIVE_EARNINGS_PER_SHARE_DILUTED_SAID,
    &enterprise_value_to_ebitda::NEGATIVE_EBITDA_SAID,
    &price_to_free_cash_flow::NEGATIVE_FREE_CASH_FLOW_SAID,
    &capital::NEGATIVE_INVESTED_CAPITAL_SAID,
    &enterprise_value_to_ebit::NEGATIVE_OPERATING_INCOME_SAID,
    &price_to_sales::NEGATIVE_REVENUE_SAID,
    &altman::NEGATIVE_TOTAL_ASSETS_SAID,
    &altman::NEGATIVE_TOTAL_LIABILITIES_SAID,
    &graham_working_capital_buying_point::NEGATIVE_WORKING_CAPITAL_SAID,
    &discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE_SAID,
    &discounted_cash_flow_value_per_share::NON_POSITIVE_DILUTED_SHARES_SAID,
    &enterprise_value::NON_POSITIVE_ENTERPRISE_VALUE_SAID,
    &discounted_cash_flow_value_per_share::NON_POSITIVE_FREE_CASH_FLOW_SAID,
    &capital::NON_POSITIVE_PRETAX_INCOME_SAID,
    &market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING_SAID,
    &discounted_cash_flow_margin_of_safety::NON_POSITIVE_VALUE_PER_SHARE_SAID,
    &reading::year::NOT_A_YEAR_SAID,
    &reading::currency::NOT_IN_ONE_CURRENCY_SAID,
    &reading::year::OVERLAPS_ANOTHER_YEAR_SAID,
    &dividend_discount_value_per_share::REQUIRED_RETURN_NOT_ABOVE_GROWTH_RATE_SAID,
    &reading::price::SHARE_BASIS_DATE_NOT_A_DATE_SAID,
    &crate::date::START_NOT_A_DATE_SAID,
    &capital::TAX_RATE_OUTSIDE_ZERO_TO_ONE_SAID,
    &return_on_equity::ZERO_AVERAGE_SHAREHOLDERS_EQUITY_SAID,
    &ZERO_AVERAGE_TOTAL_ASSETS_SAID,
    &dividend_growth_rate::ZERO_BASE_YEAR_DIVIDENDS_DECLARED_PER_SHARE_SAID,
    &capital::ZERO_CAPITAL_EMPLOYED_SAID,
    &common_shareholder::ZERO_COMMON_EQUITY_SAID,
    &ZERO_CURRENT_LIABILITIES_SAID,
    &dividend_coverage_per_share::ZERO_DIVIDENDS_DECLARED_PER_SHARE_SAID,
    &dividend_coverage::ZERO_DIVIDENDS_PAID_SAID,
    &dividend_payout_per_share::ZERO_EARNINGS_PER_SHARE_DILUTED_SAID,
    &ebitda::ZERO_EBITDA_SAID,
    &free_cash_flow::ZERO_FREE_CASH_FLOW_SAID,
    &interest_coverage::ZERO_INTEREST_EXPENSE_SAID,
    &capital::ZERO_INVESTED_CAPITAL_SAID,
    &dividend_payout_on_earnings::ZERO_NET_INCOME_SAID,
    &piotroski::ZERO_OPENING_TOTAL_ASSETS_SAID,
    &enterprise_value_to_ebit::ZERO_OPERATING_INCOME_SAID,
    &relative_dividend_yield_per_share::ZERO_PAST_YEAR_DIVIDENDS_DECLARED_PER_SHARE_SAID,
    &piotroski::ZERO_PRECEDING_AVERAGE_TOTAL_ASSETS_SAID,
    &piotroski::ZERO_PRECEDING_CURRENT_LIABILITIES_SAID,
    &piotroski::ZERO_PRECEDING_OPENING_TOTAL_ASSETS_SAID,
    &piotroski::ZERO_PRECEDING_REVENUE_SAID,
    &ZERO_REVENUE_SAID,
    &debt_to_equity::ZERO_SHAREHOLDERS_EQUITY_SAID,
    &liabilities_to_assets::ZERO_TOTAL_ASSETS_SAID,
    &altman::ZERO_TOTAL_LIABILITIES_SAID,
    &graham_working_capital_buying_point::ZERO_WORKING_CAPITAL_SAID,
];

/// Revenue is zero, and no fraction of zero is defined. Every metric over
/// revenue is undefined under this one condition.
const ZERO_REVENUE: &str = "zero_revenue";

const ZERO_REVENUE_SAID: Sentence = Sentence {
    name: ZERO_REVENUE,
    carries: &[],
    // Follows from the definition: for which company a figure is blank. What
    // revenue is comes from the vocabulary's reading for an operating company.
    said: Part::Written(&[Piece::Said(
        "Revenue for the period was zero, and nothing can be divided by zero.",
    )]),
    account: Some(Part::Written(&[Piece::Said(
        "This figure, or a part of it, is worked out by dividing by the company's revenue for the \
         period. For a company that sells goods or services, revenue is what it sold, before any \
         cost is taken off. Here it was zero, and nothing can be divided by zero, so the figure \
         is blank.",
    )])),
};

/// Current liabilities are zero, and no ratio to zero is defined. Every
/// liquidity ratio is undefined under this one condition.
const ZERO_CURRENT_LIABILITIES: &str = "zero_current_liabilities";

const ZERO_CURRENT_LIABILITIES_SAID: Sentence = Sentence {
    name: ZERO_CURRENT_LIABILITIES,
    carries: &[],
    // Follows from the definition: for which company a figure is blank. What
    // current liabilities are is said as "In plain words" of
    // `docs/adr/which-criteria-the-default-composite-weighs.md` says it.
    said: Part::Written(&[Piece::Said(
        "Current liabilities were zero, and nothing can be divided by zero.",
    )]),
    account: Some(Part::Written(&[Piece::Said(
        "This figure, or a part of it, is worked out by dividing by the company's current \
         liabilities, which are the bills due within a year. Here they were zero, and nothing \
         can be divided by zero, so the figure is blank.",
    )])),
};

/// The average of total assets at the instants a duration opens and closes
/// at is zero, and no ratio to zero is defined. Every metric over that
/// average is undefined under this one condition.
const ZERO_AVERAGE_TOTAL_ASSETS: &str = "zero_average_total_assets";

const ZERO_AVERAGE_TOTAL_ASSETS_SAID: Sentence = Sentence {
    name: ZERO_AVERAGE_TOTAL_ASSETS,
    carries: &[],
    // Follows from the definition: for which company a figure is blank, and
    // which days it reads.
    said: Part::Written(&[Piece::Said(
        "Total assets were zero on average over the period, and nothing can be divided by zero.",
    )]),
    account: Some(Part::Written(&[Piece::Said(
        "This figure, or a part of it, is worked out by dividing by the company's total assets, \
         which are everything it owns. They are averaged over the start and the end of the \
         period. Here that average was zero, and nothing can be divided by zero, so the figure \
         is blank.",
    )])),
};

/// A metric: its entry, how it reads each input, and its number at a row of
/// the shape the entry is stated at, or the reasons it has none.
struct Derivation {
    entry: Entry,
    /// One per input, in the entry's order: the reading of an input whose
    /// measure is `balance` where the metric is stated at a duration, and
    /// none for any other input, which is read at the row itself.
    readings: &'static [Option<Reading>],
    derived: fn(&Computing) -> Result<Number, Reasons>,
}

/// What a metric states about itself, which the catalogue analyze gives is
/// made from. No entry states a precision: every figure is written to the
/// one `SIGNIFICANT_DIGITS`.
struct Entry {
    /// The name the hand-over carries the metric by.
    name: &'static str,
    /// The form in words: how the figure is worked out.
    meaning: &'static str,
    /// The terms `meaning` uses, named beside it: the form is not reworded.
    meaning_terms: &'static [Term],
    /// A name a person reads.
    plain_name: Part,
    /// What the figure measures, said plainly.
    measures: Part,
    /// How a high figure is read.
    high: Part,
    /// How a low figure is read.
    low: Part,
    /// Where the figure misleads.
    misleads: Part,
    /// The method's origin, named as its record names it, and the open copy
    /// where one was read.
    source: Part,
    unit: Unit,
    /// For a fraction of one, how a reader is shown the figure, and none for
    /// any other unit. The figure itself is a fraction of one either way.
    read_as: Option<ReadAs>,
    /// The shape of period the metric is stated at. It is computed at every
    /// period of that shape the history holds, and at no other.
    stated_at: Shape,
    /// The concepts the metric reads, in the order its reasons follow.
    inputs: &'static [Concept],
    /// Each condition under which the metric's own definition is undefined at
    /// inputs that were all read.
    conditions: &'static [&'static str],
}

impl Entry {
    /// Every `declined` condition the metric can be absent under: its own,
    /// then `INPUT_NOT_A_DECIMAL`, which every metric meets because every
    /// metric reads an amount or a close.
    fn declined(&self) -> impl Iterator<Item = &'static str> {
        self.conditions
            .iter()
            .copied()
            .chain(std::iter::once(INPUT_NOT_A_DECIMAL))
    }

    /// How a reader is shown the figure, read off the unit: a whole number
    /// that counts as written, and every other figure shorter, a fraction of
    /// one per hundred where the entry says so.
    fn kind(&self) -> Kind {
        match self.unit {
            Unit::Signals | Unit::Years => Kind::AsWritten,
            Unit::FractionOfOne if self.read_as == Some(ReadAs::PerHundred) => Kind::PerHundred,
            Unit::FractionOfOne
            | Unit::Multiple
            | Unit::CurrencyPerShare
            | Unit::DiscriminantScore => Kind::Shorter,
        }
    }
}

/// How a reader is shown a figure whose unit is a fraction of one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReadAs {
    /// As the fraction the unit says it is: `0.25` is shown as a quarter of
    /// one. An entry whose source does not write the figure with a percent
    /// sign, or whose source has not been opened, states this.
    Fraction,
    /// Per hundred: `0.25` is shown as `25%`. An entry states this only
    /// where its own cited source writes the figure with a percent sign, and
    /// quotes the passage.
    PerHundred,
}

/// The unit a figure is written in, as a scale, so that nothing presenting it
/// reads a fraction as a percentage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unit {
    /// A ratio: `0.25` is a quarter, and never `25`.
    FractionOfOne,
    /// How many times one amount covers another, at a scale of one: `4.25` is
    /// four and a quarter times, and never `425` or a percentage.
    Multiple,
    /// A count of whole years: `3` is three years.
    Years,
    /// Currency per one share, in the currency the filer reports in: `80` is
    /// eighty of that currency for each share.
    CurrencyPerShare,
    /// A count of Piotroski's signals that hold: `7` is seven, and a single
    /// signal is `1` or `0`. It is never `0.7` and never a percentage.
    Signals,
    /// A weighted sum of ratios, a number on the scale its function gives:
    /// `2.675` is two and six hundred and seventy-five thousandths. It is
    /// never a fraction of one and never a percentage, it is no count, and it
    /// may be below zero. That number is the cut-off page 18 of the copy cited
    /// in `altman.rs` prints, and a threshold nowhere in analyze.
    DiscriminantScore,
}

impl Unit {
    /// Every unit, each once.
    const ALL: &[Unit] = &[
        Unit::FractionOfOne,
        Unit::Multiple,
        Unit::Years,
        Unit::CurrencyPerShare,
        Unit::Signals,
        Unit::DiscriminantScore,
    ];

    /// The words a reader is shown for the unit, kept here once and never
    /// per metric. Each says what its case above states.
    fn said(self) -> Part {
        match self {
            Unit::FractionOfOne => Part::Written(&[Piece::Said("A fraction of one.")]),
            Unit::Multiple => Part::Written(&[Piece::Said(
                "A multiple: how many times one amount goes into another.",
            )]),
            Unit::Years => Part::Written(&[Piece::Said("Whole years.")]),
            Unit::CurrencyPerShare => Part::Written(&[Piece::Said(
                "An amount of money for each share, in the currency the company reports in.",
            )]),
            Unit::Signals => Part::Written(&[Piece::Said(
                "A count of Piotroski's signals that hold: 1 for each that does, and 0 for each \
                 that does not.",
            )]),
            Unit::DiscriminantScore => Part::Written(&[Piece::Said(
                "A score on a scale of its own. It is not a percentage, and it can be below 0.",
            )]),
        }
    }
}

/// One of the two shapes a period takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shape {
    Instant,
    Duration,
}

impl Shape {
    /// Both shapes, each once.
    const ALL: &[Shape] = &[Shape::Instant, Shape::Duration];

    fn holds(self, period: &Period) -> bool {
        matches!(
            (self, period),
            (Shape::Instant, Period::Instant { .. }) | (Shape::Duration, Period::Duration { .. })
        )
    }

    /// The words a reader is shown for the shape, kept here once and never
    /// per metric. Each says what the vocabulary's shape of that name means.
    fn said(self) -> Part {
        match self {
            Shape::Instant => Part::Written(&[Piece::Said("A day a balance stands at.")]),
            Shape::Duration => Part::Written(&[Piece::Said(
                "A stretch of time, from its first day to its last.",
            )]),
        }
    }

    /// How one period of the shape is said where a sentence has a place for
    /// a period, with a place for each date [`Self::dates`] names. Both shapes
    /// are said as a thing, so that one sentence reads whichever fills it.
    fn dated(self) -> Part {
        match self {
            Shape::Instant => Part::Written(&[Piece::Said("the day "), Piece::Place(Place::At)]),
            Shape::Duration => Part::Written(&[
                Piece::Said("the time from "),
                Piece::Place(Place::Start),
                Piece::Said(" to "),
                Piece::Place(Place::End),
            ]),
        }
    }

    /// The dates a period of the shape carries.
    fn dates(self) -> &'static [Place] {
        match self {
            Shape::Instant => &[Place::At],
            Shape::Duration => &[Place::Start, Place::End],
        }
    }
}

/// Every metric stated at `row`'s period, each once, by its entry's name, with
/// its outcome there: its number written once with the notes that hold of
/// it, or the reasons it has none. `history` is every row the history holds,
/// `row` among them, `crossing` is the crossing `analyze` was handed, or
/// none, and every metric is computed under `settings`.
pub(crate) fn at(
    row: &Row,
    history: &[Row],
    crossing: Option<&Crossing>,
    settings: &Settings,
) -> Vec<Metric> {
    DERIVATIONS
        .iter()
        .filter(|derivation| derivation.entry.stated_at.holds(row.period()))
        .map(|derivation| {
            let computing = Computing::at(row, history, crossing, settings);
            Metric {
                name: derivation.entry.name.into(),
                outcome: match (derivation.derived)(&computing) {
                    Ok(number) => Outcome::Value {
                        figure: number.written(),
                        notes: stated_otherwise::notes(&computing.values_read()),
                    },
                    Err(reasons) => Outcome::Absent { reasons },
                },
            }
        })
        .collect()
}

/// Every metric's name, in the catalogue's order.
pub(crate) fn names() -> impl Iterator<Item = &'static str> {
    DERIVATIONS.iter().map(|derivation| derivation.entry.name)
}

/// The terms the form in words of the metric named uses, or none where the
/// catalogue holds no metric of that name.
#[cfg(test)]
pub(crate) fn meaning_terms(name: &str) -> &'static [Term] {
    DERIVATIONS
        .iter()
        .find(|derivation| derivation.entry.name == name)
        .map_or(&[], |derivation| derivation.entry.meaning_terms)
}

/// Whether the metric named is stated at an instant, or none where the
/// catalogue holds no metric of that name.
pub(crate) fn at_an_instant(name: &str) -> Option<bool> {
    DERIVATIONS
        .iter()
        .find(|derivation| derivation.entry.name == name)
        .map(|derivation| derivation.entry.stated_at == Shape::Instant)
}

/// How a reader is shown the figure of the metric named, or none where the
/// catalogue holds no metric of that name.
pub(crate) fn kind(name: &str) -> Option<Kind> {
    DERIVATIONS
        .iter()
        .find(|derivation| derivation.entry.name == name)
        .map(|derivation| derivation.entry.kind())
}

/// The unit the metric named is stated in, or none where the catalogue holds
/// no metric of that name.
pub(crate) fn unit(name: &str) -> Option<Unit> {
    DERIVATIONS
        .iter()
        .find(|derivation| derivation.entry.name == name)
        .map(|derivation| derivation.entry.unit)
}

/// The catalogue holds no metric of the name handed in. The name is never
/// taken for some metric.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NoSuchMetric;

impl fmt::Display for NoSuchMetric {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("the catalogue holds no metric of that name")
    }
}

impl std::error::Error for NoSuchMetric {}

/// The one currency code that holds every amount of money, not zero, that the
/// entry of the metric named `metric` lists among its inputs at `row`; or
/// none, where no one code does and where no such amount stands there. `row`
/// is the history's at the period the metric's figure is stated at. A name the
/// catalogue does not hold is refused.
///
/// For a metric stated in a currency per share, it is the currency of its
/// figure at `row`, though the metric may read other rows: the figure stands
/// only where an amount at its own row is not zero and every amount it joins
/// is in that one's currency. Why is
/// `docs/adr/which-currency-a-series-over-years-is-drawn-in.md`'s, under
/// "Where a figure per share gets its currency".
///
/// It derives no figure, reads no setting and keeps nothing.
pub fn currency_at<'row>(metric: &str, row: &'row Row) -> Result<Option<&'row str>, NoSuchMetric> {
    let derivation = DERIVATIONS
        .iter()
        .find(|derivation| derivation.entry.name == metric)
        .ok_or(NoSuchMetric)?;
    let inputs: Vec<(&Row, Concept)> = derivation
        .entry
        .inputs
        .iter()
        .map(|concept| (row, *concept))
        .collect();
    Ok(reading::currency::code_of(&inputs))
}

/// The one reason a metric is absent where every input was read and its
/// definition is undefined at them, under `condition`, which its entry names.
fn declined(condition: &'static str) -> Reasons {
    Reasons::of(Reason::declined(condition.into()), Vec::new())
}

/// What the catalogue states of every metric, in the catalogue's order. An
/// example in a part is worked under `presets`, and its figure is shown to
/// `digits`.
pub(crate) fn catalogued(presets: &Settings, digits: ShownDigits) -> Vec<catalogue::Metric> {
    DERIVATIONS
        .iter()
        .map(|derivation| stated(derivation, presets, digits).expect(HELD))
        .collect()
}

/// What the catalogue states of `derivation`'s metric, or why a part of its
/// entry cannot be finished.
fn stated(
    derivation: &Derivation,
    presets: &Settings,
    digits: ShownDigits,
) -> Result<catalogue::Metric, Fault> {
    let entry = &derivation.entry;
    let worked = |example: &Example| worked::figure(example, derivation, presets, digits);
    let explained = |part| finish(part, Places::Kept(&[]), Some(&worked));
    let plain_name = explained(entry.plain_name)?;
    let measures = explained(entry.measures)?;
    let high = explained(entry.high)?;
    let low = explained(entry.low)?;
    let misleads = explained(entry.misleads)?;
    let source = explained(entry.source)?;
    let in_parts = named_in([&plain_name, &measures, &high, &low, &misleads, &source]);
    Ok(catalogue::Metric {
        name: entry.name,
        terms_named: each_once(in_parts.into_iter().chain(explaining(entry.meaning_terms))),
        plain_name,
        meaning: entry.meaning,
        measures,
        high,
        low,
        misleads,
        source,
        unit: entry.unit,
        shortened: entry.kind() != Kind::AsWritten,
        read_as: entry.read_as,
        stated_at: entry.stated_at,
        inputs: entry
            .inputs
            .iter()
            .map(|concept| concepts::catalogued(*concept))
            .collect::<Result<_, _>>()?,
        conditions: entry
            .declined()
            .map(|name| {
                condition(name)
                    .ok_or(Fault::NotHeld(Unheld::Condition))
                    .and_then(catalogue::Told::of)
            })
            .collect::<Result<_, _>>()?,
    })
}

/// The words for every unit, each once.
pub(crate) fn units() -> Vec<catalogue::UnitSaid> {
    Unit::ALL
        .iter()
        .map(|unit| {
            let said = plain(unit.said()).expect(HELD);
            catalogue::UnitSaid {
                unit: *unit,
                terms_named: named_in([&said]),
                said,
            }
        })
        .collect()
}

/// The words for both shapes of period, each once.
pub(crate) fn shapes() -> Vec<catalogue::ShapeSaid> {
    Shape::ALL
        .iter()
        .map(|shape| {
            let said = plain(shape.said()).expect(HELD);
            let dated = finish(shape.dated(), Places::Kept(shape.dates()), None).expect(HELD);
            catalogue::ShapeSaid {
                shape: *shape,
                terms_named: named_in([&said, &dated]),
                said,
                carries: shape.dates(),
                dated,
            }
        })
        .collect()
}

/// Every `declined` condition's sentence, each once.
pub(crate) fn conditions() -> &'static [&'static Sentence] {
    CONDITIONS
}

/// The sentence of the condition named, or none where no metric names it.
pub(crate) fn condition(name: &str) -> Option<&'static Sentence> {
    CONDITIONS
        .iter()
        .copied()
        .find(|condition| condition.name == name)
}

/// The sentence of every rule that seeks another period, each once.
pub(crate) fn rules() -> &'static [&'static Sentence] {
    reading::RULES
}

/// The sentence of the rule named, or none where no read names it.
pub(crate) fn rule(name: &str) -> Option<&'static Sentence> {
    reading::RULES
        .iter()
        .copied()
        .find(|rule| rule.name == name)
}

/// How a period of `period`'s shape is said, with a place for each date it
/// carries.
pub(crate) fn dated(period: &Period) -> Part {
    match period {
        Period::Instant { .. } => Shape::Instant.dated(),
        Period::Duration { .. } => Shape::Duration.dated(),
    }
}

/// The name a person reads of the metric named, or none where the catalogue
/// holds no metric of that name.
pub(crate) fn plain_name(name: &str) -> Option<Part> {
    DERIVATIONS
        .iter()
        .find(|derivation| derivation.entry.name == name)
        .map(|derivation| derivation.entry.plain_name)
}

pub(crate) use stated_otherwise::{
    catalogued as notes, noted, said as note_said, shaped as note_shaped,
};

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{
        CONDITIONS, Computing, DERIVATIONS, Derivation, Entry, ReadAs, Reasons, Shape, Unit, kind,
        read, shapes, stated, units,
    };
    use crate::arithmetic::Number;
    use crate::arithmetic::shorter::{Kind, shown};
    use crate::catalogue::{self, Words};
    use crate::constants::select_blue_chip::SELECT_BLUE_CHIP_YEARS;
    use crate::settings::{Settings, ShownDigits};
    use crate::terms::{ExplainedBy, Term};
    use crate::words::{Dated, Example, Fault, Invented, Part, Piece, Run, Stated, Told, Unheld};

    /// An entry no catalogue holds, a fraction of one that states how it is
    /// read. Its name, meaning and input are invented.
    fn invented_fraction(read_as: ReadAs) -> Entry {
        Entry {
            name: "invented_fraction",
            meaning: "An invented fraction of revenue, which no catalogue holds.",
            meaning_terms: &[],
            plain_name: Part::NotYetWritten,
            measures: Part::NotYetWritten,
            high: Part::NotYetWritten,
            low: Part::NotYetWritten,
            misleads: Part::NotYetWritten,
            source: Part::NotYetWritten,
            unit: Unit::FractionOfOne,
            read_as: Some(read_as),
            stated_at: Shape::Duration,
            inputs: &[Concept::Revenue],
            conditions: &[],
        }
    }

    #[test]
    fn every_entry_has_a_kind_and_every_fraction_of_one_alone_states_how_it_is_read() {
        for derivation in DERIVATIONS {
            let entry = &derivation.entry;
            assert_eq!(
                entry.read_as.is_some(),
                entry.unit == Unit::FractionOfOne,
                "{}",
                entry.name
            );
            let shown_as = match entry.unit {
                Unit::Signals | Unit::Years => Kind::AsWritten,
                Unit::FractionOfOne
                | Unit::Multiple
                | Unit::CurrencyPerShare
                | Unit::DiscriminantScore => Kind::Shorter,
            };
            assert_eq!(entry.kind(), shown_as, "{}", entry.name);
            assert_eq!(kind(entry.name), Some(shown_as), "{}", entry.name);
        }
    }

    #[test]
    fn no_entry_states_per_hundred_until_its_source_is_read_for_it() {
        for derivation in DERIVATIONS {
            assert_ne!(
                derivation.entry.read_as,
                Some(ReadAs::PerHundred),
                "{}",
                derivation.entry.name
            );
        }
    }

    #[test]
    fn a_name_the_catalogue_does_not_hold_has_no_kind() {
        for name in ["", "invented_fraction", "Gross_Margin", "gross_margin "] {
            assert_eq!(kind(name), None, "{name:?}");
        }
    }

    #[test]
    fn the_statement_and_no_unit_alone_says_which_fraction_is_per_hundred() {
        assert_eq!(invented_fraction(ReadAs::Fraction).kind(), Kind::Shorter);
        assert_eq!(
            invented_fraction(ReadAs::PerHundred).kind(),
            Kind::PerHundred
        );
        for unit in [
            Unit::Multiple,
            Unit::CurrencyPerShare,
            Unit::DiscriminantScore,
        ] {
            let misstated = Entry {
                unit,
                ..invented_fraction(ReadAs::PerHundred)
            };
            assert_eq!(misstated.kind(), Kind::Shorter, "{unit:?}");
        }
        for unit in [Unit::Signals, Unit::Years] {
            let misstated = Entry {
                unit,
                ..invented_fraction(ReadAs::PerHundred)
            };
            assert_eq!(misstated.kind(), Kind::AsWritten, "{unit:?}");
        }
    }

    /// Every row of the record's table of forms that gives a form per
    /// hundred, at three digits: the figure as written, its form as a
    /// fraction, its form per hundred, and whether each states another
    /// number than the figure. Every figure is the record's own invented
    /// one.
    #[test]
    fn an_entry_that_states_per_hundred_is_shown_as_the_records_table_has_it() {
        let three = ShownDigits::of(3).expect("three is in the domain");
        let form = |figure: &str, read_as| {
            let shorter = shown(figure, invented_fraction(read_as).kind(), three)
                .expect("the figure is in the grammar");
            (
                String::from(shorter.characters()),
                shorter.states_another_number(),
            )
        };
        for (figure, as_a_fraction, per_hundred, another) in [
            ("0", "0", "0%", false),
            ("0.87", "0.870", "87.0%", false),
            ("0.1841236", "0.184", "18.4%", true),
            ("-0.4567", "-0.457", "-45.7%", true),
            ("1.5234", "1.52", "152%", true),
            ("0.1235", "0.124", "12.4%", true),
            ("-0.1235", "-0.124", "-12.4%", true),
            ("0.00004123", "0.0000412", "0.00412%", true),
        ] {
            assert_eq!(
                form(figure, ReadAs::Fraction),
                (as_a_fraction.into(), another),
                "{figure}"
            );
            assert_eq!(
                form(figure, ReadAs::PerHundred),
                (per_hundred.into(), another),
                "{figure}"
            );
        }
    }

    #[test]
    fn no_two_entries_share_a_name() {
        for (at, derivation) in DERIVATIONS.iter().enumerate() {
            assert!(
                DERIVATIONS[..at]
                    .iter()
                    .all(|earlier| earlier.entry.name != derivation.entry.name),
                "{} is named twice",
                derivation.entry.name
            );
        }
    }

    #[test]
    fn every_entry_lists_an_input_and_a_meaning() {
        for derivation in DERIVATIONS {
            assert!(
                !derivation.entry.inputs.is_empty(),
                "{}",
                derivation.entry.name
            );
            assert!(
                !derivation.entry.meaning.is_empty(),
                "{}",
                derivation.entry.name
            );
        }
    }

    /// A metric no catalogue holds, whose figure is its one input as read.
    /// Its name, meaning and input are invented.
    const PLANTED: Derivation = Derivation {
        entry: Entry {
            name: "invented_as_read",
            meaning: "An invented amount of revenue as read, which no catalogue holds.",
            meaning_terms: &[],
            plain_name: Part::NotYetWritten,
            measures: Part::NotYetWritten,
            high: Part::NotYetWritten,
            low: Part::NotYetWritten,
            misleads: Part::NotYetWritten,
            source: Part::NotYetWritten,
            unit: Unit::Multiple,
            read_as: None,
            stated_at: Shape::Duration,
            inputs: &[Concept::Revenue],
            conditions: &[],
        },
        readings: &[None],
        derived: as_read,
    };

    fn as_read(computing: &Computing) -> Result<Number, Reasons> {
        let [revenue] = read(computing, &PLANTED)?;
        Ok(revenue)
    }

    fn stated_of(derivation: &Derivation) -> Result<catalogue::Metric, Fault> {
        stated(derivation, &Settings::preset(), ShownDigits::preset())
    }

    /// `PLANTED` with each of its six parts in turn set to `part`, in the
    /// order of `six`.
    fn with_each_part(part: Part) -> [Derivation; 6] {
        [
            Entry {
                plain_name: part,
                ..PLANTED.entry
            },
            Entry {
                measures: part,
                ..PLANTED.entry
            },
            Entry {
                high: part,
                ..PLANTED.entry
            },
            Entry {
                low: part,
                ..PLANTED.entry
            },
            Entry {
                misleads: part,
                ..PLANTED.entry
            },
            Entry {
                source: part,
                ..PLANTED.entry
            },
        ]
        .map(|entry| Derivation { entry, ..PLANTED })
    }

    fn six(metric: &catalogue::Metric) -> [&Words; 6] {
        [
            &metric.plain_name,
            &metric.measures,
            &metric.high,
            &metric.low,
            &metric.misleads,
            &metric.source,
        ]
    }

    #[test]
    fn every_entry_holds_each_of_its_six_parts_as_words_or_as_not_yet_written() {
        for derivation in DERIVATIONS {
            let metric = stated_of(derivation).expect("every part is one a sentence may hold");
            assert_eq!(metric.name, derivation.entry.name);
            assert_eq!(metric.meaning, derivation.entry.meaning);
        }

        let written = Part::Written(&[Piece::Said("An invented sentence.")]);
        for (at, planted) in with_each_part(written).iter().enumerate() {
            let metric = stated_of(planted).expect("the part is one a sentence may hold");
            for (part, words) in six(&metric).into_iter().enumerate() {
                let expected = if part == at {
                    Words::Written(vec![Run::Said("An invented sentence.".into())])
                } else {
                    Words::NotYetWritten
                };
                assert_eq!(*words, expected, "part {part} with part {at} written");
            }
        }
    }

    #[test]
    fn an_entry_says_the_terms_of_its_parts_in_order_and_then_those_of_its_meaning() {
        let naming = Part::Written(&[Piece::Term {
            words: "An invented margin",
            of: Term::Margin,
        }]);
        for mut planted in with_each_part(naming) {
            planted.entry.meaning_terms = &[Term::Revenue, Term::Margin];
            let metric = stated_of(&planted).expect("the part is one a sentence may hold");
            assert_eq!(
                metric.terms_named,
                [
                    ExplainedBy::Term("margin"),
                    ExplainedBy::Concept(Concept::Revenue),
                ]
            );
        }
    }

    #[test]
    fn an_entry_with_a_part_written_as_no_words_is_refused() {
        for empty in [
            Part::Written(&[]),
            Part::Written(&[Piece::Said("")]),
            Part::Written(&[Piece::Said(" \n")]),
        ] {
            for planted in with_each_part(empty) {
                assert_eq!(stated_of(&planted), Err(Fault::Empty), "{empty:?}");
            }
        }
    }

    #[test]
    fn an_entry_with_a_name_from_the_code_or_a_number_typed_into_a_part_is_refused() {
        for (refused, fault) in [
            (
                Part::Written(&[Piece::Said("An invented gross_margin.")]),
                Fault::NameFromTheCode,
            ),
            (
                Part::Written(&[Piece::Said("An invented `Entry`.")]),
                Fault::NameFromTheCode,
            ),
            (
                Part::Written(&[Piece::Said("Above an invented 15 it is high.")]),
                Fault::NumberTyped,
            ),
            (
                Part::Written(&[Piece::Said("An invented 0.5 of it.")]),
                Fault::NumberTyped,
            ),
        ] {
            for planted in with_each_part(refused) {
                assert_eq!(stated_of(&planted), Err(fault.clone()), "{refused:?}");
            }
        }

        let filled = Part::Written(&[
            Piece::Said("Invented: between 0 and 1, over "),
            Piece::Constant(Stated::Count(SELECT_BLUE_CHIP_YEARS)),
            Piece::Said(" years, at a preset of "),
            Piece::Preset("dividend_streak_years"),
            Piece::Said(". "),
            Piece::Quoted {
                words: "an invented 9 years in 12",
                cited: "an invented page 3",
            },
        ]);
        for planted in with_each_part(filled) {
            assert!(stated_of(&planted).is_ok());
        }
    }

    #[test]
    fn an_example_in_an_entry_shows_what_the_entrys_own_derivation_gives() {
        const YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");
        const EXAMPLE: Example = Example {
            said: &[
                Told::Said("Invented: "),
                Told::Shown(Invented::Amount {
                    of: Concept::Revenue,
                    at: YEAR,
                    amount: "1234.5",
                }),
                Told::Said(" gives "),
                Told::Result,
                Told::Said("."),
            ],
            unshown: &[],
            at: YEAR,
        };
        let part = Part::Written(&[Piece::Example(EXAMPLE)]);
        for (at, planted) in with_each_part(part).iter().enumerate() {
            let metric = stated_of(planted).expect("the derivation gives the example a figure");
            assert_eq!(
                *six(&metric)[at],
                Words::Written(vec![Run::Said("Invented: 1,234.5 gives 1,235.".into())])
            );
        }

        const OF_ANOTHER_INPUT: Example = Example {
            said: &[
                Told::Said("Invented: "),
                Told::Shown(Invented::Amount {
                    of: Concept::NetIncome,
                    at: YEAR,
                    amount: "1234.5",
                }),
                Told::Result,
            ],
            unshown: &[],
            at: YEAR,
        };
        for planted in with_each_part(Part::Written(&[Piece::Example(OF_ANOTHER_INPUT)])) {
            assert_eq!(stated_of(&planted), Err(Fault::ExampleGivesNoFigure));
        }
    }

    #[test]
    fn every_condition_an_entry_names_has_its_one_sentence_and_no_sentence_is_of_another() {
        for derivation in DERIVATIONS {
            for named in derivation.entry.declined() {
                assert_eq!(
                    CONDITIONS
                        .iter()
                        .filter(|condition| condition.name == named)
                        .count(),
                    1,
                    "{named}, which {} names",
                    derivation.entry.name
                );
            }
        }
        for condition in CONDITIONS {
            assert!(
                DERIVATIONS.iter().any(|derivation| derivation
                    .entry
                    .declined()
                    .any(|named| named == condition.name)),
                "no entry names {}",
                condition.name
            );
        }

        let unsaid = Derivation {
            entry: Entry {
                conditions: &["an_invented_condition"],
                ..PLANTED.entry
            },
            ..PLANTED
        };
        assert_eq!(stated_of(&unsaid), Err(Fault::NotHeld(Unheld::Condition)));
        let said = Derivation {
            entry: Entry {
                conditions: &[super::ZERO_REVENUE],
                ..PLANTED.entry
            },
            ..PLANTED
        };
        let conditions: Vec<&str> = stated_of(&said)
            .expect("the condition has its sentence")
            .conditions
            .iter()
            .map(|condition| condition.name)
            .collect();
        assert_eq!(
            conditions,
            [super::ZERO_REVENUE, crate::arithmetic::INPUT_NOT_A_DECIMAL]
        );
    }

    #[test]
    fn every_unit_and_shape_an_entry_states_has_its_words_once() {
        let units = units();
        let shapes = shapes();
        for derivation in DERIVATIONS {
            let entry = &derivation.entry;
            assert_eq!(
                units.iter().filter(|said| said.unit == entry.unit).count(),
                1,
                "{}",
                entry.name
            );
            assert_eq!(
                shapes
                    .iter()
                    .filter(|said| said.shape == entry.stated_at)
                    .count(),
                1,
                "{}",
                entry.name
            );
        }
        assert_eq!(units.len(), Unit::ALL.len());
        assert_eq!(shapes.len(), Shape::ALL.len());
    }
}
