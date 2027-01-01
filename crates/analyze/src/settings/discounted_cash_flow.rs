//! The discounted cash flow's four settings. Each one's meaning, unit, domain,
//! preset and the preset's reason is
//! `docs/adr/discounted-cash-flow-and-margin-of-safety.md`'s.
//!
//! That the discount rate is above the terminal growth rate is not a domain.
//! Each constructor sees one value, so the metric asks it, as the `declined`
//! condition `discount_rate_not_above_terminal_growth`.

use std::num::NonZeroUsize;

use super::sources::{
    COST_OF_CAPITAL_TABLE_CITED, COST_OF_CAPITAL_TABLE_SAID, LONGER_RUN_GOALS_CITED,
    LONGER_RUN_GOALS_SAID, SURVEY_FINANCIAL_FIRMS_CITED,
};
use super::{
    ABOVE_MINUS_ONE, ABOVE_ZERO, Refused, Says, Settings, Written, read_above_minus_one,
    read_above_zero,
};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Described, Part, Piece};

/// `discounted_cash_flow_discount_rate`. Its meaning, its unit, its preset's
/// reason and the preset's source are what it says of itself below.
///
/// Domain: [`super::ABOVE_ZERO`]. At zero or below, a later flow is worth at
/// least as much as an earlier one, which is no required return.
///
/// Preset: [`DiscountRate::PRESET`], which the table prints as 7.72%. The
/// survey its reason quotes is quoted as the record read it, and is not read
/// from the workspace. Moving the preset to a later figure of the table's is
/// a preset change, not a version bump, since every result records the value
/// it used.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DiscountRate(Number);

/// `discounted_cash_flow_growth_rate`. Its meaning, its unit and its preset's
/// reason are what it says of itself below.
///
/// Domain: [`super::ABOVE_MINUS_ONE`]. At minus one every later flow is zero,
/// and below it the flows alternate in sign. Neither is a rate of growth.
///
/// Preset: [`GrowthRate::PRESET`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GrowthRate(Number);

/// `discounted_cash_flow_years`. Its meaning, its unit and its preset's
/// reason are what it says of itself below.
///
/// Domain: [`POSITIVE_INTEGERS`]. Zero years would leave the forecast rate
/// unread.
///
/// Preset: [`ForecastYears::PRESET`]. The looking back its reason sets it
/// beside is `dividend_growth_years`. The years change nothing wherever
/// `discounted_cash_flow_growth_rate` is the terminal growth rate, which the
/// record states of the growth rate's preset.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ForecastYears(NonZeroUsize);

/// `discounted_cash_flow_terminal_growth_rate`. Its meaning, its unit, its
/// preset's reason and the preset's source are what it says of itself below.
///
/// Domain: [`super::ABOVE_MINUS_ONE`], for the growth rate's reason.
///
/// Preset: [`TerminalGrowthRate::PRESET`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TerminalGrowthRate(Number);

/// The values `discounted_cash_flow_years` admits.
const POSITIVE_INTEGERS: &str = "the positive integers";

impl Says for DiscountRate {
    const SAID: Described = Described {
        // The record, "The derivation, in formula order": "r, the discount
        // rate", after the method's name.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Discounted cash flow",
                of: Term::DiscountedCashFlow,
            },
            Piece::Said(" discount rate"),
        ]),
        // The record, "The settings", the table's meaning.
        meaning: Part::Written(&[
            Piece::Said("The annual rate each year's "),
            Piece::Term {
                words: "flow",
                of: Term::Flow,
            },
            Piece::Said(" and the "),
            Piece::Term {
                words: "terminal value",
                of: Term::TerminalValue,
            },
            Piece::Said(" are "),
            Piece::Term {
                words: "discounted",
                of: Term::Discounted,
            },
            Piece::Said(" at, the "),
            Piece::Term {
                words: "return required",
                of: Term::RequiredReturn,
            },
            Piece::Said(" of the "),
            Piece::Term {
                words: "capital",
                of: Term::Capital,
            },
            Piece::Said(" the flow serves."),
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
        // The record, "The presets and their reasons", with the preset filled
        // in as analyze writes it, and "By kind" for the survey's own words.
        reason: Part::Written(&[
            Piece::Said("Its preset, "),
            Piece::Preset("discounted_cash_flow_discount_rate"),
            Piece::Said(", is the "),
            Piece::Term {
                words: "cost of capital",
                of: Term::CostOfCapital,
            },
            Piece::Said(" of the United States "),
            Piece::Term {
                words: "market",
                of: Term::Market,
            },
            Piece::Said(" outside "),
            Piece::Term {
                words: "financial firms",
                of: Term::FinancialFirm,
            },
            Piece::Said(". A "),
            Piece::Term {
                words: "filer",
                of: Term::Filer,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "valued",
                of: Term::Valuation,
            },
            Piece::Said(" at the preset is asked to earn what the average non-financial firm's "),
            Piece::Term {
                words: "capital",
                of: Term::Capital,
            },
            Piece::Said(" costs. Financial firms are left out because the "),
            Piece::Term {
                words: "discounted cash flow",
                of: Term::DiscountedCashFlow,
            },
            Piece::Said("'s form is the one Damodaran says is hard to apply to them: "),
            Piece::Quoted {
                words: "estimating capital expenditures and working capital for a bank, an \
                        investment bank or an insurance company is difficult to do.",
                cited: SURVEY_FINANCIAL_FIRMS_CITED,
            },
            Piece::Beside(&[
                Term::CapitalExpenditure,
                Term::WorkingCapital,
                Term::Bank,
                Term::InvestmentBank,
                Term::Insurer,
            ]),
        ]),
        // The record, "The presets and their reasons": the table by its
        // name, its row and its column, and the line the page dates itself
        // by.
        source: Some(Part::Written(&[
            Piece::Shared(COST_OF_CAPITAL_TABLE_SAID),
            Piece::Said(". The preset is the "),
            Piece::Quoted {
                words: "Cost of Capital",
                cited: COST_OF_CAPITAL_TABLE_CITED,
            },
            Piece::Beside(&[Term::CostOfCapital]),
            Piece::Said(" of the row "),
            Piece::Quoted {
                words: "Total Market (without financials)",
                cited: COST_OF_CAPITAL_TABLE_CITED,
            },
            Piece::Beside(&[Term::Market, Term::FinancialFirm]),
            Piece::Said(", written as "),
            Piece::Term {
                words: "a fraction of one",
                of: Term::FractionOfOne,
            },
            Piece::Said(". The page says: "),
            Piece::Quoted {
                words: "Date of Analysis: Data used is as of January 2026",
                cited: COST_OF_CAPITAL_TABLE_CITED,
            },
            Piece::Said(". The source republishes each January."),
        ])),
    };
}

impl Says for GrowthRate {
    const SAID: Described = Described {
        // The record, "The derivation, in formula order": "g, the growth
        // rate over the forecast", after the method's name.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Discounted cash flow",
                of: Term::DiscountedCashFlow,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "growth rate",
                of: Term::AssumedGrowthRate,
            },
            Piece::Said(" over the "),
            Piece::Term {
                words: "forecast",
                of: Term::Forecast,
            },
        ]),
        // The record, "The settings", the table's meaning.
        meaning: Part::Written(&[
            Piece::Said("The annual rate the "),
            Piece::Term {
                words: "base flow",
                of: Term::Flow,
            },
            Piece::Said(" grows at in each "),
            Piece::Term {
                words: "forecast",
                of: Term::Forecast,
            },
            Piece::Said(" year."),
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
        // in as analyze writes it.
        reason: Part::Written(&[
            Piece::Said("Its preset, "),
            Piece::Preset("discounted_cash_flow_growth_rate"),
            Piece::Said(", is the "),
            Piece::Term {
                words: "terminal growth rate",
                of: Term::TerminalGrowthRate,
            },
            Piece::Said("'s preset. No source fixes a "),
            Piece::Term {
                words: "filer",
                of: Term::Filer,
            },
            Piece::Said("'s "),
            Piece::Term {
                words: "excess growth",
                of: Term::ExcessGrowth,
            },
            Piece::Said(", and the "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(" state a past, not a "),
            Piece::Term {
                words: "forecast",
                of: Term::Forecast,
            },
            Piece::Said(
                ". A preset above the terminal rate would credit every filer with growth it has \
                 not shown, so the preset assumes none, and the forecast grows at the rate the ",
            ),
            Piece::Term {
                words: "perpetuity",
                of: Term::Perpetuity,
            },
            Piece::Said(
                " does. A user who expects more growth sets it, and the result records it.",
            ),
        ]),
        // The record, "The presets and their reasons": "No source fixes a
        // filer's excess growth".
        source: Some(Part::Written(&[Piece::Said(
            "No source fixes it, so this is the tool's own decision.",
        )])),
    };
}

impl Says for ForecastYears {
    const SAID: Described = Described {
        // The record, "The derivation, in formula order": "n, the forecast
        // years", after the method's name.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Discounted cash flow",
                of: Term::DiscountedCashFlow,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "forecast",
                of: Term::Forecast,
            },
            Piece::Said(" years"),
        ]),
        // The record, "The settings", the table's meaning.
        meaning: Part::Written(&[
            Piece::Said("How many years the "),
            Piece::Term {
                words: "forecast",
                of: Term::Forecast,
            },
            Piece::Said(" runs before the "),
            Piece::Term {
                words: "perpetuity",
                of: Term::Perpetuity,
            },
            Piece::Said("."),
        ]),
        // The record, "The settings", the table's unit.
        unit: Part::Written(&[Piece::Said("Years.")]),
        domain: POSITIVE_INTEGERS,
        // The record, "The presets and their reasons", with the preset filled
        // in and the setting it is set beside said by the figure it is of.
        reason: Part::Written(&[
            Piece::Said("A "),
            Piece::Term {
                words: "forecast",
                of: Term::Forecast,
            },
            Piece::Said(" of "),
            Piece::Preset("discounted_cash_flow_years"),
            Piece::Said(" years looks as far ahead as the "),
            Piece::Term {
                words: "dividend growth rate",
                of: Term::DividendGrowthRate,
            },
            Piece::Said(
                " looks back at its preset, so the forecast span a user starts from is the span \
                 over which the history shows growth at its preset. At the presets the years \
                 change nothing. They matter only once a user sets an ",
            ),
            Piece::Term {
                words: "excess growth",
                of: Term::ExcessGrowth,
            },
            Piece::Said("."),
        ]),
        // The record, "The presets and their reasons": "No source fixes it".
        source: Some(Part::Written(&[Piece::Said(
            "No source fixes it, so this is the tool's own decision.",
        )])),
    };
}

impl Says for TerminalGrowthRate {
    const SAID: Described = Described {
        // The record, "The derivation, in formula order": "the terminal
        // growth rate", after the method's name.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Discounted cash flow",
                of: Term::DiscountedCashFlow,
            },
            Piece::Said(" terminal growth rate"),
        ]),
        // The record, "The settings", the table's meaning.
        meaning: Part::Written(&[
            Piece::Said("The annual rate the "),
            Piece::Term {
                words: "flow",
                of: Term::Flow,
            },
            Piece::Said(" grows at for ever after the "),
            Piece::Term {
                words: "forecast",
                of: Term::Forecast,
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
        // in as analyze writes it.
        reason: Part::Written(&[
            Piece::Said("Its preset, "),
            Piece::Preset("discounted_cash_flow_terminal_growth_rate"),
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
                words: "perpetuity",
                of: Term::Perpetuity,
            },
            Piece::Said(" growing at expected inflation grows at no "),
            Piece::Term {
                words: "real",
                of: Term::Real,
            },
            Piece::Said(" rate for ever, which is below the "),
            Piece::Term {
                words: "nominal",
                of: Term::Nominal,
            },
            Piece::Said(" growth of any economy that grows in real terms. The "),
            Piece::Term {
                words: "discount rate",
                of: Term::DiscountRate,
            },
            Piece::Said("'s preset is nominal, so the growth beside it is nominal too."),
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

impl DiscountRate {
    const PRESET: &'static str = "0.0772";

    fn read(rate: &str) -> Result<DiscountRate, Refused> {
        read_above_zero(rate).map(DiscountRate)
    }

    pub(super) fn preset() -> DiscountRate {
        DiscountRate::read(DiscountRate::PRESET).expect("the preset is above zero")
    }
}

impl GrowthRate {
    const PRESET: &'static str = "0.02";

    pub(super) fn preset() -> GrowthRate {
        GrowthRate(read_above_minus_one(GrowthRate::PRESET).expect("the preset is above minus one"))
    }
}

impl ForecastYears {
    pub(super) const PRESET: ForecastYears =
        ForecastYears(NonZeroUsize::new(5).expect("five is positive"));
}

impl TerminalGrowthRate {
    const PRESET: &'static str = "0.02";

    pub(super) fn preset() -> TerminalGrowthRate {
        TerminalGrowthRate(
            read_above_minus_one(TerminalGrowthRate::PRESET)
                .expect("the preset is above minus one"),
        )
    }
}

/// Every rate is within `SIGNIFICANT_DIGITS`, so the value written is the
/// value used.
impl Written for DiscountRate {
    fn written(&self) -> Box<str> {
        self.0.written()
    }
}

impl Written for GrowthRate {
    fn written(&self) -> Box<str> {
        self.0.written()
    }
}

impl Written for TerminalGrowthRate {
    fn written(&self) -> Box<str> {
        self.0.written()
    }
}

/// The integer's decimal characters, which are in the reading grammar, read
/// and written by the one reader and writer. Every `usize` has fewer digits
/// than a figure is written to, so the value written is the value used.
impl Written for ForecastYears {
    fn written(&self) -> Box<str> {
        Number::read(&self.0.get().to_string())
            .expect("an integer's decimal characters are in the reading grammar")
            .written()
    }
}

impl Settings {
    /// These settings with `discounted_cash_flow_discount_rate` at the rate
    /// `rate` states, or refused where it is outside its domain. It is never
    /// clamped.
    pub fn with_discounted_cash_flow_discount_rate(
        mut self,
        rate: &str,
    ) -> Result<Settings, Refused> {
        self.discounted_cash_flow_discount_rate = DiscountRate::read(rate)?;
        Ok(self)
    }

    /// These settings with `discounted_cash_flow_growth_rate` at the rate
    /// `rate` states, or refused where it is outside its domain. It is never
    /// clamped.
    pub fn with_discounted_cash_flow_growth_rate(
        mut self,
        rate: &str,
    ) -> Result<Settings, Refused> {
        self.discounted_cash_flow_growth_rate = GrowthRate(read_above_minus_one(rate)?);
        Ok(self)
    }

    /// These settings with `discounted_cash_flow_years` at `years`, or refused
    /// where `years` is outside its domain. It is never clamped.
    pub fn with_discounted_cash_flow_years(mut self, years: usize) -> Result<Settings, Refused> {
        self.discounted_cash_flow_years = ForecastYears(
            NonZeroUsize::new(years).ok_or_else(|| Refused::of(POSITIVE_INTEGERS, years))?,
        );
        Ok(self)
    }

    /// These settings with `discounted_cash_flow_terminal_growth_rate` at the
    /// rate `rate` states, or refused where it is outside its domain. It is
    /// never clamped.
    pub fn with_discounted_cash_flow_terminal_growth_rate(
        mut self,
        rate: &str,
    ) -> Result<Settings, Refused> {
        self.discounted_cash_flow_terminal_growth_rate =
            TerminalGrowthRate(read_above_minus_one(rate)?);
        Ok(self)
    }

    pub(crate) fn discounted_cash_flow_discount_rate(&self) -> &Number {
        &self.discounted_cash_flow_discount_rate.0
    }

    pub(crate) fn discounted_cash_flow_growth_rate(&self) -> &Number {
        &self.discounted_cash_flow_growth_rate.0
    }

    pub(crate) fn discounted_cash_flow_years(&self) -> NonZeroUsize {
        self.discounted_cash_flow_years.0
    }

    pub(crate) fn discounted_cash_flow_terminal_growth_rate(&self) -> &Number {
        &self.discounted_cash_flow_terminal_growth_rate.0
    }
}

#[cfg(test)]
mod tests {
    use super::POSITIVE_INTEGERS;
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
            preset.discounted_cash_flow_discount_rate(),
            &number("0.0772")
        );
        assert_eq!(preset.discounted_cash_flow_growth_rate(), &number("0.02"));
        assert_eq!(preset.discounted_cash_flow_years().get(), 5);
        assert_eq!(
            preset.discounted_cash_flow_terminal_growth_rate(),
            &number("0.02")
        );
        for (name, value) in [
            ("discounted_cash_flow_discount_rate", "0.0772"),
            ("discounted_cash_flow_growth_rate", "0.02"),
            ("discounted_cash_flow_years", "5"),
            ("discounted_cash_flow_terminal_growth_rate", "0.02"),
        ] {
            assert_eq!(&*written(&preset, name), value);
        }
    }

    #[test]
    fn a_discount_rate_not_above_zero_is_refused_and_never_clamped() {
        for rate in ["0", "-0.01", "-1", "-0"] {
            let refusal = Settings::preset()
                .with_discounted_cash_flow_discount_rate(rate)
                .expect_err("a rate not above zero");
            refused(refusal, ABOVE_ZERO, rate);
        }
    }

    #[test]
    fn a_growth_rate_not_above_minus_one_is_refused_and_never_clamped() {
        for rate in ["-1", "-1.0", "-2"] {
            let growth = Settings::preset()
                .with_discounted_cash_flow_growth_rate(rate)
                .expect_err("a rate not above minus one");
            refused(growth, ABOVE_MINUS_ONE, rate);
            let terminal = Settings::preset()
                .with_discounted_cash_flow_terminal_growth_rate(rate)
                .expect_err("a rate not above minus one");
            refused(terminal, ABOVE_MINUS_ONE, rate);
        }
    }

    #[test]
    fn zero_years_are_refused_and_never_clamped() {
        let refusal = Settings::preset()
            .with_discounted_cash_flow_years(0)
            .expect_err("zero is not a positive integer");
        refused(refusal, POSITIVE_INTEGERS, "0");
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
            let preset = Settings::preset;
            refused(
                preset()
                    .with_discounted_cash_flow_discount_rate(rate)
                    .expect_err("unreadable"),
                ABOVE_ZERO,
                rate,
            );
            refused(
                preset()
                    .with_discounted_cash_flow_growth_rate(rate)
                    .expect_err("unreadable"),
                ABOVE_MINUS_ONE,
                rate,
            );
            refused(
                preset()
                    .with_discounted_cash_flow_terminal_growth_rate(rate)
                    .expect_err("unreadable"),
                ABOVE_MINUS_ONE,
                rate,
            );
        }
    }

    #[test]
    fn a_rate_inside_its_domain_is_the_value_used_and_written() {
        for rate in ["0.0001", "0.1", "1", "0.1234567890123456789012345678901234"] {
            let settings = Settings::preset()
                .with_discounted_cash_flow_discount_rate(rate)
                .expect("a rate above zero");
            assert_eq!(settings.discounted_cash_flow_discount_rate(), &number(rate));
            assert_eq!(
                &*written(&settings, "discounted_cash_flow_discount_rate"),
                rate
            );
        }
        for rate in ["-0.9999", "-0.5", "0", "0.1", "3"] {
            let settings = Settings::preset()
                .with_discounted_cash_flow_growth_rate(rate)
                .and_then(|settings| settings.with_discounted_cash_flow_terminal_growth_rate(rate))
                .expect("a rate above minus one");
            assert_eq!(settings.discounted_cash_flow_growth_rate(), &number(rate));
            assert_eq!(
                settings.discounted_cash_flow_terminal_growth_rate(),
                &number(rate)
            );
            for name in [
                "discounted_cash_flow_growth_rate",
                "discounted_cash_flow_terminal_growth_rate",
            ] {
                assert_eq!(&*written(&settings, name), rate);
            }
        }
    }

    #[test]
    fn positive_years_are_the_value_used_and_written() {
        for (years, value) in [(1, "1"), (10, "10"), (1000, "1000")] {
            let settings = Settings::preset()
                .with_discounted_cash_flow_years(years)
                .expect("a positive integer");
            assert_eq!(settings.discounted_cash_flow_years().get(), years);
            assert_eq!(&*written(&settings, "discounted_cash_flow_years"), value);
        }
    }

    #[test]
    fn a_discount_rate_not_above_the_terminal_growth_rate_is_no_constructors_to_refuse() {
        for (discount, terminal) in [("0.03", "0.01"), ("0.01", "0.03"), ("0.0772", "0.0772")] {
            let one_way = Settings::preset()
                .with_discounted_cash_flow_discount_rate(discount)
                .and_then(|settings| {
                    settings.with_discounted_cash_flow_terminal_growth_rate(terminal)
                });
            let other_way = Settings::preset()
                .with_discounted_cash_flow_terminal_growth_rate(terminal)
                .and_then(|settings| settings.with_discounted_cash_flow_discount_rate(discount));
            assert_eq!(one_way, other_way);
            assert!(one_way.is_ok());
        }
    }
}
