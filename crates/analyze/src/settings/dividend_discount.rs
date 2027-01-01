//! The dividend discount valuation's three settings. Each one's meaning, unit,
//! domain, preset and the preset's reason is
//! `docs/adr/dividend-discount-valuation-and-margin-of-safety.md`'s.
//!
//! That the required return is above the growth rate is not a domain: "each
//! setter sees one value, and a domain on the pair would make the order of the
//! two setters matter". The metric asks it, as the `declined` condition
//! `required_return_not_above_growth_rate`.

use std::num::NonZeroU16;

use super::sources::{
    COST_OF_CAPITAL_TABLE_CITED, COST_OF_CAPITAL_TABLE_SAID, LONGER_RUN_GOALS_CITED,
    LONGER_RUN_GOALS_SAID, SURVEY_FINANCIAL_FIRMS_CITED, SURVEY_GROWTH_LIMIT_CITED,
};
use super::{
    ABOVE_MINUS_ONE, ABOVE_ZERO, Refused, Says, Settings, Written, read_above_minus_one,
    read_above_zero,
};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Described, Part, Piece};

/// `dividend_discount_required_return`. Its meaning, its unit, its preset's
/// reason and the preset's source are what it says of itself below.
///
/// Domain: [`super::ABOVE_ZERO`]. At zero or below, a later dividend is worth
/// at least an earlier one, which is no required return.
///
/// Preset: [`RequiredReturn::PRESET`], which the table prints as 8.02%, beside
/// the row "Total Market (without financials)", whose 8.37% is not taken.
/// Moving the preset to a later figure of the table's is a preset change, not
/// a version bump, since every result records the value it used.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RequiredReturn(Number);

/// `dividend_discount_growth_rate`. Its meaning, its unit, its preset's
/// reason and the preset's source are what it says of itself below.
///
/// Domain: [`super::ABOVE_MINUS_ONE`]. At minus one every later dividend is
/// zero, and below it they alternate in sign. Neither is growth.
///
/// Preset: [`PerpetualGrowthRate::PRESET`]. The rate its reason says it is
/// not read from is `discounted_cash_flow_terminal_growth_rate`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PerpetualGrowthRate(Number);

/// `dividend_discount_base_years`. Its meaning, its unit and its preset's
/// reason are what it says of itself below.
///
/// Domain: [`FROM_TWO`]. One year is the base the record forbids, one
/// period's declared total taken as a perpetuity, and refusing it holds that
/// against the settings as well as the preset.
///
/// The type is the ceiling, and no literal stands for it. Past a gap each year
/// read gives a reason, so a window's length is the length of an absence's
/// list of reasons, and a value that list could not hold cannot be handed.
///
/// Preset: [`BaseYears::PRESET`]. The record reaches the years its reason
/// says the history holds from "six fiscal years", one more than the preset,
/// and the phase-in is the record's "the 2011 phase-in". The setting its
/// reason says it is not is `dividend_growth_years`, "which counts n steps
/// across n + 1 years and reads two of them".
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct BaseYears(NonZeroU16);

/// The values `dividend_discount_base_years` admits.
const FROM_TWO: &str = "the integers from two up";

impl Says for RequiredReturn {
    const SAID: Described = Described {
        // The record, "The derivation, in formula order": "r, the required
        // return", after the method's name.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Dividend discount",
                of: Term::DividendDiscount,
            },
            Piece::Said(" required return"),
        ]),
        // The record, "The settings", the table's meaning.
        meaning: Part::Written(&[
            Piece::Said("The annual rate "),
            Piece::Term {
                words: "equity",
                of: Term::Equity,
            },
            Piece::Said(" investors require of the "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(", which the "),
            Piece::Term {
                words: "perpetuity",
                of: Term::Perpetuity,
            },
            Piece::Said(" is divided by after the "),
            Piece::Term {
                words: "growth rate",
                of: Term::AssumedGrowthRate,
            },
            Piece::Said(" is taken from it."),
        ]),
        // The record, "The settings", the table's unit.
        unit: Part::Written(&[
            Piece::Said("A rate per year, "),
            Piece::Term {
                words: "a fraction of one",
                of: Term::FractionOfOne,
            },
            Piece::Said("."),
        ]),
        domain: ABOVE_ZERO,
        // The record, "The presets and their reasons", "What it is not",
        // "Why the column" and "Why this row", with the preset filled in as
        // analyze writes it and the row said as the market it is of.
        reason: Part::Written(&[
            Piece::Said("Its preset, "),
            Piece::Preset("dividend_discount_required_return"),
            Piece::Said(", is the "),
            Piece::Term {
                words: "cost of equity",
                of: Term::CostOfEquity,
            },
            Piece::Said(" of the United States "),
            Piece::Term {
                words: "market",
                of: Term::Market,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "financial firms",
                of: Term::FinancialFirm,
            },
            Piece::Said(" included. It is the market's rate, not the "),
            Piece::Term {
                words: "filer",
                of: Term::Filer,
            },
            Piece::Said("'s: no "),
            Piece::Term {
                words: "filing",
                of: Term::Filing,
            },
            Piece::Said(" carries the "),
            Piece::Term {
                words: "beta",
                of: Term::Beta,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "riskless rate",
                of: Term::RisklessRate,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "risk premium",
                of: Term::RiskPremium,
            },
            Piece::Said(" a filer's own would be built from. The "),
            Piece::Term {
                words: "dividend discount",
                of: Term::DividendDiscount,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "valuation",
                of: Term::Valuation,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "discounts",
                of: Term::Discounted,
            },
            Piece::Said(" a "),
            Piece::Term {
                words: "flow to equity",
                of: Term::Flow,
            },
            Piece::Said(", so its rate is the cost of equity, and not the "),
            Piece::Term {
                words: "cost of capital",
                of: Term::CostOfCapital,
            },
            Piece::Said(" the "),
            Piece::Term {
                words: "discounted cash flow",
                of: Term::DiscountedCashFlow,
            },
            Piece::Said(
                "'s preset reads, which serves a flow to the firm. Financial firms are included \
                 because the valuation is computed for every kind of filer, and its form is the \
                 one Damodaran says is widely used for financial firms: ",
            ),
            Piece::Quoted {
                words: "There are two reasons why dividend discount model remain widely used \
                        to value financial service companies. The first is that estimating \
                        capital expenditures and working capital for a bank, an investment \
                        bank or an insurance company is difficult to do.",
                cited: SURVEY_FINANCIAL_FIRMS_CITED,
            },
            Piece::Beside(&[
                Term::DividendDiscount,
                Term::FinancialFirm,
                Term::CapitalExpenditure,
                Term::WorkingCapital,
                Term::Bank,
                Term::InvestmentBank,
                Term::Insurer,
            ]),
        ]),
        // The record, "The presets and their reasons" and "Sources": the
        // table by its name, its row and its column, and the two lines the
        // page dates itself by.
        source: Some(Part::Written(&[
            Piece::Shared(COST_OF_CAPITAL_TABLE_SAID),
            Piece::Said(". The preset is the "),
            Piece::Quoted {
                words: "Cost of Equity",
                cited: COST_OF_CAPITAL_TABLE_CITED,
            },
            Piece::Beside(&[Term::CostOfEquity]),
            Piece::Said(" of the row "),
            Piece::Quoted {
                words: "Total Market",
                cited: COST_OF_CAPITAL_TABLE_CITED,
            },
            Piece::Beside(&[Term::Market]),
            Piece::Said(", written as "),
            Piece::Term {
                words: "a fraction of one",
                of: Term::FractionOfOne,
            },
            Piece::Said(". The page says: "),
            Piece::Quoted {
                words: "Data used is as of January 2026",
                cited: COST_OF_CAPITAL_TABLE_CITED,
            },
            Piece::Said(" and "),
            Piece::Quoted {
                words: "Last Updated in January 2026",
                cited: COST_OF_CAPITAL_TABLE_CITED,
            },
            Piece::Said(". The source republishes each January."),
        ])),
    };
}

impl Says for PerpetualGrowthRate {
    const SAID: Described = Described {
        // The record, "The derivation, in formula order": "g, the growth
        // rate", after the method's name.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Dividend discount",
                of: Term::DividendDiscount,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "growth rate",
                of: Term::AssumedGrowthRate,
            },
        ]),
        // The record, "The settings", the table's meaning.
        meaning: Part::Written(&[
            Piece::Said("The annual rate the "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" grows at for ever, from "),
            Piece::Term {
                words: "the base",
                of: Term::BaseDividend,
            },
            Piece::Said("."),
        ]),
        // The record, "The settings", the table's unit.
        unit: Part::Written(&[
            Piece::Said("A rate per year, "),
            Piece::Term {
                words: "a fraction of one",
                of: Term::FractionOfOne,
            },
            Piece::Said("."),
        ]),
        domain: ABOVE_MINUS_ONE,
        // The record, "The presets and their reasons", with the preset filled
        // in as analyze writes it, the survey's page in its citation and the
        // other setting said by its name for a reader.
        reason: Part::Written(&[
            Piece::Said("Its preset, "),
            Piece::Preset("dividend_discount_growth_rate"),
            Piece::Said(", is the "),
            Piece::Term {
                words: "inflation",
                of: Term::Inflation,
            },
            Piece::Said(" the "),
            Piece::Term {
                words: "Federal Reserve",
                of: Term::FederalReserve,
            },
            Piece::Said(" takes as its goal. A "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" growing at expected inflation holds its "),
            Piece::Term {
                words: "purchasing power",
                of: Term::PurchasingPower,
            },
            Piece::Said(" for ever and grows at no "),
            Piece::Term {
                words: "real",
                of: Term::Real,
            },
            Piece::Said(" rate, which is below the "),
            Piece::Term {
                words: "nominal",
                of: Term::Nominal,
            },
            Piece::Said(
                " growth of any economy that grows in real terms. That is the limit Damodaran \
                 states of this rate: ",
            ),
            Piece::Quoted {
                words: "it cannot exceed the growth rate of the economy in which the firm \
                        operates",
                cited: SURVEY_GROWTH_LIMIT_CITED,
            },
            Piece::Said(". The "),
            Piece::Term {
                words: "required return",
                of: Term::RequiredReturn,
            },
            Piece::Said(
                "'s preset is nominal, so the growth beside it is too, and the preset credits no ",
            ),
            Piece::Term {
                words: "filer",
                of: Term::Filer,
            },
            Piece::Said(
                " with growth it has not shown. The preset is this setting's own value, and it is \
                 not read from the ",
            ),
            Piece::Term {
                words: "discounted cash flow",
                of: Term::DiscountedCashFlow,
            },
            Piece::Said("'s "),
            Piece::Term {
                words: "terminal growth rate",
                of: Term::TerminalGrowthRate,
            },
            Piece::Said(", which is the rate of a firm's "),
            Piece::Term {
                words: "flow",
                of: Term::Flow,
            },
            Piece::Said(" after a "),
            Piece::Term {
                words: "forecast",
                of: Term::Forecast,
            },
            Piece::Said(". Moving one does not move the other."),
        ]),
        // The record, "The presets and their reasons": the statement by its
        // name, and the sentence of it that states the goal.
        source: Some(Part::Written(&[
            Piece::Said(LONGER_RUN_GOALS_SAID),
            Piece::Said(": "),
            Piece::Quoted {
                words: "The Committee reaffirms its judgment that inflation at the rate of 2 \
                        percent, as measured by the annual change in the price index for \
                        personal consumption expenditures, is most consistent over the longer \
                        run with the Federal Reserve’s statutory maximum employment and price \
                        stability mandates.",
                cited: LONGER_RUN_GOALS_CITED,
            },
            Piece::Beside(&[
                Term::Inflation,
                Term::ConsumptionPriceIndex,
                Term::FederalReserve,
                Term::FederalReserveMandates,
            ]),
        ])),
    };
}

impl Says for BaseYears {
    const SAID: Described = Described {
        // The record, "The derivation, in formula order": "n, the base
        // years", after the method's name.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Dividend discount",
                of: Term::DividendDiscount,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "base",
                of: Term::BaseDividend,
            },
            Piece::Said(" years"),
        ]),
        // The record, "The settings", the table's meaning.
        meaning: Part::Written(&[
            Piece::Said("How many years the "),
            Piece::Term {
                words: "base dividend",
                of: Term::BaseDividend,
            },
            Piece::Said(" is "),
            Piece::Term {
                words: "the mean",
                of: Term::Mean,
            },
            Piece::Said(" of, ending at "),
            Piece::Term {
                words: "the year computed at",
                of: Term::YearComputedAt,
            },
            Piece::Said("."),
        ]),
        // The record, "The settings", the table's unit.
        unit: Part::Written(&[Piece::Said("Years.")]),
        domain: FROM_TWO,
        // The record, "The presets and their reasons", with the preset filled
        // in, the count that is one more than it and the year of the phase-in
        // left out, and the other setting said by what it is of.
        reason: Part::Written(&[
            Piece::Preset("dividend_discount_base_years"),
            Piece::Said(" annual steps hold "),
            Piece::Preset("dividend_discount_base_years"),
            Piece::Said(" "),
            Piece::Term {
                words: "dividend decisions",
                of: Term::DividendDecision,
            },
            Piece::Said(", and "),
            Piece::Preset("dividend_discount_base_years"),
            Piece::Said(" "),
            Piece::Term {
                words: "fiscal years",
                of: Term::FiscalYear,
            },
            Piece::Said(" are inside the "),
            Piece::Term {
                words: "structured history",
                of: Term::StructuredHistory,
            },
            Piece::Said(" of any "),
            Piece::Term {
                words: "filer",
                of: Term::Filer,
            },
            Piece::Said(" that has "),
            Piece::Term {
                words: "filed",
                of: Term::Filing,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "XBRL",
                of: Term::Xbrl,
            },
            Piece::Said(" since its "),
            Piece::Term {
                words: "phase-in",
                of: Term::PhaseIn,
            },
            Piece::Said(". One year's "),
            Piece::Term {
                words: "special dividend",
                of: Term::SpecialDividend,
            },
            Piece::Said(" then moves "),
            Piece::Term {
                words: "the base",
                of: Term::BaseDividend,
            },
            Piece::Said(" by 1/"),
            Piece::Preset("dividend_discount_base_years"),
            Piece::Said(" of itself. It is a setting of its own, and not the years the "),
            Piece::Term {
                words: "dividend growth rate",
                of: Term::DividendGrowthRate,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "compounds",
                of: Term::Compounding,
            },
            Piece::Said(" over."),
        ]),
        // The record, "The presets and their reasons": "No source fixes it".
        source: Some(Part::Written(&[Piece::Said(
            "No source fixes it, so this is the tool's own decision.",
        )])),
    };
}

/// The fewest years `dividend_discount_base_years` admits.
const FEWEST_BASE_YEARS: u16 = 2;

impl RequiredReturn {
    const PRESET: &'static str = "0.0802";

    pub(super) fn preset() -> RequiredReturn {
        RequiredReturn(read_above_zero(RequiredReturn::PRESET).expect("the preset is above zero"))
    }
}

impl PerpetualGrowthRate {
    const PRESET: &'static str = "0.02";

    pub(super) fn preset() -> PerpetualGrowthRate {
        PerpetualGrowthRate(
            read_above_minus_one(PerpetualGrowthRate::PRESET)
                .expect("the preset is above minus one"),
        )
    }
}

impl BaseYears {
    pub(super) const PRESET: BaseYears = BaseYears(NonZeroU16::new(5).expect("five is positive"));
}

/// Every rate is within `SIGNIFICANT_DIGITS`, so the value written is the
/// value used.
impl Written for RequiredReturn {
    fn written(&self) -> Box<str> {
        self.0.written()
    }
}

impl Written for PerpetualGrowthRate {
    fn written(&self) -> Box<str> {
        self.0.written()
    }
}

/// The integer's decimal characters, which are in the reading grammar, read
/// and written by the one reader and writer. Every `u16` has fewer digits than
/// a figure is written to, so the value written is the value used.
impl Written for BaseYears {
    fn written(&self) -> Box<str> {
        Number::read(&self.0.get().to_string())
            .expect("an integer's decimal characters are in the reading grammar")
            .written()
    }
}

impl Settings {
    /// These settings with `dividend_discount_required_return` at the rate
    /// `rate` states, or refused where it is outside its domain. It is never
    /// clamped.
    pub fn with_dividend_discount_required_return(
        mut self,
        rate: &str,
    ) -> Result<Settings, Refused> {
        self.dividend_discount_required_return = RequiredReturn(read_above_zero(rate)?);
        Ok(self)
    }

    /// These settings with `dividend_discount_growth_rate` at the rate `rate`
    /// states, or refused where it is outside its domain. It is never clamped.
    pub fn with_dividend_discount_growth_rate(mut self, rate: &str) -> Result<Settings, Refused> {
        self.dividend_discount_growth_rate = PerpetualGrowthRate(read_above_minus_one(rate)?);
        Ok(self)
    }

    /// These settings with `dividend_discount_base_years` at `years`, or
    /// refused where `years` is outside its domain. It is never clamped.
    pub fn with_dividend_discount_base_years(mut self, years: u16) -> Result<Settings, Refused> {
        self.dividend_discount_base_years = BaseYears(
            NonZeroU16::new(years)
                .filter(|years| years.get() >= FEWEST_BASE_YEARS)
                .ok_or_else(|| Refused::of(FROM_TWO, years))?,
        );
        Ok(self)
    }

    pub(crate) fn dividend_discount_required_return(&self) -> &Number {
        &self.dividend_discount_required_return.0
    }

    pub(crate) fn dividend_discount_growth_rate(&self) -> &Number {
        &self.dividend_discount_growth_rate.0
    }

    pub(crate) fn dividend_discount_base_years(&self) -> NonZeroU16 {
        self.dividend_discount_base_years.0
    }
}

#[cfg(test)]
mod tests {
    use super::FROM_TWO;
    use crate::arithmetic::Number;
    use crate::settings::{ABOVE_MINUS_ONE, ABOVE_ZERO, Refused, Settings};

    const THIRTY_FIVE_DIGITS: &str = "0.12345678901234567890123456789012345";

    fn number(characters: &str) -> Number {
        Number::read(characters).expect("a decimal")
    }

    fn written(settings: &Settings, name: &str) -> Box<str> {
        settings
            .used()
            .into_iter()
            .find(|setting| &*setting.name == name)
            .expect("the setting is recorded")
            .value
    }

    fn refused(refused: Refused, domain: &str, value: &str) {
        assert_eq!((refused.domain(), refused.value()), (domain, value));
    }

    #[test]
    fn the_presets_are_the_records() {
        let preset = Settings::preset();
        assert_eq!(
            preset.dividend_discount_required_return(),
            &number("0.0802")
        );
        assert_eq!(preset.dividend_discount_growth_rate(), &number("0.02"));
        assert_eq!(preset.dividend_discount_base_years().get(), 5);
        for (name, value) in [
            ("dividend_discount_required_return", "0.0802"),
            ("dividend_discount_growth_rate", "0.02"),
            ("dividend_discount_base_years", "5"),
        ] {
            assert_eq!(&*written(&preset, name), value);
        }
    }

    #[test]
    fn a_required_return_not_above_zero_is_refused_and_never_clamped() {
        for rate in ["0", "-0.01", "-1", "-0"] {
            let refusal = Settings::preset()
                .with_dividend_discount_required_return(rate)
                .expect_err("a rate not above zero");
            refused(refusal, ABOVE_ZERO, rate);
        }
    }

    #[test]
    fn a_growth_rate_not_above_minus_one_is_refused_and_never_clamped() {
        for rate in ["-1", "-1.0", "-2"] {
            let refusal = Settings::preset()
                .with_dividend_discount_growth_rate(rate)
                .expect_err("a rate not above minus one");
            refused(refusal, ABOVE_MINUS_ONE, rate);
        }
    }

    #[test]
    fn base_years_below_two_are_refused_and_never_clamped() {
        for (years, value) in [(0, "0"), (1, "1")] {
            let refusal = Settings::preset()
                .with_dividend_discount_base_years(years)
                .expect_err("below two");
            refused(refusal, FROM_TWO, value);
        }
        assert_eq!(FROM_TWO, "the integers from two up");
    }

    #[test]
    fn a_rate_with_more_digits_than_a_figure_or_outside_the_grammar_is_refused() {
        for rate in [
            THIRTY_FIVE_DIGITS,
            "1e-2",
            "0.05%",
            ".05",
            "0.",
            "",
            " 0.05",
            "+0.05",
        ] {
            refused(
                Settings::preset()
                    .with_dividend_discount_required_return(rate)
                    .expect_err("unreadable"),
                ABOVE_ZERO,
                rate,
            );
            refused(
                Settings::preset()
                    .with_dividend_discount_growth_rate(rate)
                    .expect_err("unreadable"),
                ABOVE_MINUS_ONE,
                rate,
            );
        }
    }

    #[test]
    fn a_rate_inside_its_domain_is_the_value_used_and_written() {
        for rate in [
            "0.0001",
            "0.09",
            "1",
            "0.1234567890123456789012345678901234",
        ] {
            let settings = Settings::preset()
                .with_dividend_discount_required_return(rate)
                .expect("a rate above zero");
            assert_eq!(settings.dividend_discount_required_return(), &number(rate));
            assert_eq!(
                &*written(&settings, "dividend_discount_required_return"),
                rate
            );
        }
        for rate in ["-0.9999", "-0.5", "0", "0.0802", "3"] {
            let settings = Settings::preset()
                .with_dividend_discount_growth_rate(rate)
                .expect("a rate above minus one");
            assert_eq!(settings.dividend_discount_growth_rate(), &number(rate));
            assert_eq!(&*written(&settings, "dividend_discount_growth_rate"), rate);
        }
    }

    #[test]
    fn base_years_from_two_are_the_value_used_and_written() {
        for (years, value) in [(2, "2"), (5, "5"), (40, "40"), (u16::MAX, "65535")] {
            let settings = Settings::preset()
                .with_dividend_discount_base_years(years)
                .expect("two or more");
            assert_eq!(settings.dividend_discount_base_years().get(), years);
            let recorded = written(&settings, "dividend_discount_base_years");
            assert_eq!(&*recorded, value);
            assert!(
                Number::read(&recorded).is_some_and(|number| number.within_significant_digits())
            );
        }
    }

    #[test]
    fn the_preset_growth_rate_is_its_own_and_not_the_terminal_growth_rates() {
        let settings = Settings::preset()
            .with_discounted_cash_flow_terminal_growth_rate("0.03")
            .expect("a rate above minus one");
        assert_eq!(settings.dividend_discount_growth_rate(), &number("0.02"));
    }

    #[test]
    fn a_required_return_not_above_the_growth_rate_is_no_constructors_to_refuse() {
        for (required, growth) in [("0.0802", "0.0802"), ("0.0802", "0.09")] {
            let one_way = Settings::preset()
                .with_dividend_discount_required_return(required)
                .and_then(|settings| settings.with_dividend_discount_growth_rate(growth));
            let other_way = Settings::preset()
                .with_dividend_discount_growth_rate(growth)
                .and_then(|settings| settings.with_dividend_discount_required_return(required));
            assert_eq!(one_way, other_way);
            assert!(one_way.is_ok());
        }
    }
}
