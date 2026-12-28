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

use vfi_contracts::analyze_store::{Metric, Outcome, Reason, Reasons};
use vfi_contracts::canonical_concepts::{Concept, Period, Row};
use vfi_contracts::fetch_analyze::Crossing;

use crate::arithmetic::shorter::Kind;
use crate::arithmetic::{INPUT_NOT_A_DECIMAL, Number};
use crate::settings::Settings;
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

/// Revenue is zero, and no fraction of zero is defined. Every metric over
/// revenue is undefined under this one condition.
const ZERO_REVENUE: &str = "zero_revenue";

/// Current liabilities are zero, and no ratio to zero is defined. Every
/// liquidity ratio is undefined under this one condition.
const ZERO_CURRENT_LIABILITIES: &str = "zero_current_liabilities";

/// The average of total assets at the instants a duration opens and closes
/// at is zero, and no ratio to zero is defined. Every metric over that
/// average is undefined under this one condition.
const ZERO_AVERAGE_TOTAL_ASSETS: &str = "zero_average_total_assets";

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

/// What a metric states about itself, which the catalogue the shell reads is
/// generated from. No entry states a precision: every figure is written to
/// the one `SIGNIFICANT_DIGITS`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the catalogue that reads the rest is not built yet"
    )
)]
struct Entry {
    /// The name the hand-over carries the metric by.
    name: &'static str,
    /// What the figure is, in words.
    meaning: &'static str,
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

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the catalogue that reads it is not built yet")
)]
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
}

impl Entry {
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
enum ReadAs {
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
enum Unit {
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

/// One of the two shapes a period takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Shape {
    Instant,
    Duration,
}

impl Shape {
    fn holds(self, period: &Period) -> bool {
        matches!(
            (self, period),
            (Shape::Instant, Period::Instant { .. }) | (Shape::Duration, Period::Duration { .. })
        )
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

/// The one reason a metric is absent where every input was read and its
/// definition is undefined at them, under `condition`, which its entry names.
fn declined(condition: &'static str) -> Reasons {
    Reasons::of(Reason::declined(condition.into()), Vec::new())
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{DERIVATIONS, Entry, ReadAs, Shape, Unit, kind};
    use crate::arithmetic::shorter::{Kind, shown};
    use crate::settings::ShownDigits;

    /// An entry no catalogue holds, a fraction of one that states how it is
    /// read. Its name, meaning and input are invented.
    fn invented_fraction(read_as: ReadAs) -> Entry {
        Entry {
            name: "invented_fraction",
            meaning: "An invented fraction of revenue, which no catalogue holds.",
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
}
