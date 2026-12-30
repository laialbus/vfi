//! The settings: every free parameter of the derivation, each a field of the
//! one [`Settings`] a caller hands analyze on every call.
//!
//! What a setting is, and what each defines beside it — its meaning, unit,
//! domain, preset and the preset's reason — is
//! `docs/adr/what-analyze-takes-and-returns.md`'s. A method that has settings
//! adds its file here and its fields to the one declaration below.
//!
//! Beside them stand two presets that are not settings: [`default_composite`],
//! the default ranking a caller hands `rank`, and [`ShownDigits`], the count
//! of digits a caller hands `shorter`. Neither is a field of `Settings`, so no
//! result's premises name it.
//!
//! What a reader is shown about a setting stands beside it, in its own file,
//! as `Says`. Why is
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s. A source that
//! more than one of those files cites is named in `sources`. The catalogue
//! reads the presets here, through `catalogued`, `preset_written` and
//! `examples_under`, and nothing a figure is worked out from calls one of
//! them.

use std::cmp::Ordering;
use std::fmt;

use vfi_contracts::analyze_store::Setting;

use crate::arithmetic::Number;
use crate::catalogue;
use crate::words::{Described, HELD, named_in, plain};
use discounted_cash_flow::{DiscountRate, ForecastYears, GrowthRate, TerminalGrowthRate};
use dividend_discount::{BaseYears, PerpetualGrowthRate, RequiredReturn};
use dividend_growth_rate::DividendGrowthYears;
use dividend_streak::DividendStreakYears;
use graham::AaaBondYield;
use relative_dividend_yield::RelativeYieldYears;

pub use default_composite::default_composite;
pub use shown_digits::ShownDigits;

mod default_composite;
mod discounted_cash_flow;
mod dividend_discount;
mod dividend_growth_rate;
mod dividend_streak;
mod graham;
mod relative_dividend_yield;
mod shown_digits;
pub(crate) mod sources;

/// A setting's value as the characters analyze writes it, which is how the
/// premises carry it. How a value is written is under the method version, so
/// a setting's type implements this where that writing is defined.
pub trait Written {
    fn written(&self) -> Box<str>;
}

/// What a setting says of itself for a reader, kept beside the setting's
/// type. Every field of [`Settings`] has one, or the declaration below does
/// not build.
trait Says {
    const SAID: Described;
}

/// Declares [`Settings`] and, from the same fields, every setting a result
/// records: each field by its name, with its value written, and with what it
/// says of itself.
///
/// The names are read off the declaration, so a setting added is recorded by
/// adding its field, and there is no second list to leave it out of.
macro_rules! settings {
    (
        $(#[$type_doc:meta])*
        pub struct Settings {
            $( $(#[$field_doc:meta])* $field:ident : $field_type:ty, )*
        }
    ) => {
        $(#[$type_doc])*
        pub struct Settings {
            $( $(#[$field_doc])* $field: $field_type, )*
        }

        impl Settings {
            /// Every setting by name, with the value used.
            pub(crate) fn used(&self) -> Vec<Setting> {
                vec![$(
                    Setting {
                        name: stringify!($field).into(),
                        value: Written::written(&self.$field),
                    },
                )*]
            }

            /// What every setting says of itself, in the order of `used`.
            fn described() -> Vec<Described> {
                vec![$( <$field_type as Says>::SAID, )*]
            }
        }
    };
}

settings! {
    /// Every setting the derivation reads.
    ///
    /// `non_exhaustive` keeps the struct literal out of other crates, so a
    /// caller has one only from a constructor here.
    #[non_exhaustive]
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct Settings {
        dividend_streak_years: DividendStreakYears,
        discounted_cash_flow_discount_rate: DiscountRate,
        discounted_cash_flow_growth_rate: GrowthRate,
        discounted_cash_flow_years: ForecastYears,
        discounted_cash_flow_terminal_growth_rate: TerminalGrowthRate,
        dividend_growth_years: DividendGrowthYears,
        dividend_discount_required_return: RequiredReturn,
        dividend_discount_growth_rate: PerpetualGrowthRate,
        dividend_discount_base_years: BaseYears,
        relative_dividend_yield_years: RelativeYieldYears,
        graham_aaa_bond_yield: AaaBondYield,
    }
}

impl Settings {
    /// Every setting at its preset value. The caller calls this, and the
    /// derivation never does.
    pub fn preset() -> Self {
        Settings {
            dividend_streak_years: DividendStreakYears::PRESET,
            discounted_cash_flow_discount_rate: DiscountRate::preset(),
            discounted_cash_flow_growth_rate: GrowthRate::preset(),
            discounted_cash_flow_years: ForecastYears::PRESET,
            discounted_cash_flow_terminal_growth_rate: TerminalGrowthRate::preset(),
            dividend_growth_years: DividendGrowthYears::PRESET,
            dividend_discount_required_return: RequiredReturn::preset(),
            dividend_discount_growth_rate: PerpetualGrowthRate::preset(),
            dividend_discount_base_years: BaseYears::PRESET,
            relative_dividend_yield_years: RelativeYieldYears::PRESET,
            graham_aaa_bond_yield: AaaBondYield::preset(),
        }
    }

    pub(crate) fn dividend_streak_years(&self) -> DividendStreakYears {
        self.dividend_streak_years
    }
}

/// What the catalogue states of every setting, each at its preset.
pub(crate) fn catalogued() -> Vec<catalogue::Setting> {
    Settings::preset()
        .used()
        .into_iter()
        .zip(Settings::described())
        .map(|(used, said)| {
            let plain_name = plain(said.plain_name).expect(HELD);
            let meaning = plain(said.meaning).expect(HELD);
            let unit = plain(said.unit).expect(HELD);
            let reason = plain(said.reason).expect(HELD);
            let source = said.source.map(|source| plain(source).expect(HELD));
            catalogue::Setting {
                name: used.name,
                terms_named: named_in(
                    [&plain_name, &meaning, &unit, &reason]
                        .into_iter()
                        .chain(&source),
                ),
                plain_name,
                meaning,
                unit,
                domain: said.domain,
                preset_value: used.value,
                reason,
                source,
            }
        })
        .collect()
}

/// The preset of the setting named, as analyze writes it, or none where no
/// setting has that name. It is what a sentence that states a preset is
/// filled with.
pub(crate) fn preset_written(name: &str) -> Option<Box<str>> {
    Settings::preset()
        .used()
        .into_iter()
        .find(|used| &*used.name == name)
        .map(|used| used.value)
}

/// What an example in the catalogue is worked under: every setting at its
/// preset, and the preset count of digits its figure is shown to.
pub(crate) fn examples_under() -> (Settings, ShownDigits) {
    (Settings::preset(), ShownDigits::preset())
}

/// The values a rate that must be above zero admits.
const ABOVE_ZERO: &str =
    "rates above zero, each a decimal of no more significant digits than a figure is written to";

/// The values a rate that must be above minus one admits.
const ABOVE_MINUS_ONE: &str = "rates above minus one, each a decimal of no more significant digits than a figure is written to";

/// The rate the characters state, or refused where they are outside the
/// reading grammar, have more significant digits than a figure is written to,
/// or state a rate that `admits` does not.
///
/// A rate is handed as characters and read by the one reader, so a value
/// outside the reading grammar is outside the domain, as is one that the one
/// writer could not write back as itself.
fn read_rate(
    rate: &str,
    domain: &'static str,
    admits: fn(&Number) -> bool,
) -> Result<Number, Refused> {
    Number::read(rate)
        .filter(|read| read.within_significant_digits() && admits(read))
        .ok_or_else(|| Refused::of(domain, rate))
}

fn read_above_zero(rate: &str) -> Result<Number, Refused> {
    read_rate(rate, ABOVE_ZERO, |rate| rate.sign() == Ordering::Greater)
}

fn read_above_minus_one(rate: &str) -> Result<Number, Refused> {
    read_rate(rate, ABOVE_MINUS_ONE, |rate| {
        Number::one().plus(rate).sign() == Ordering::Greater
    })
}

/// A value outside a setting's domain, which the setting's constructor
/// refuses and never clamps. It is the caller's error, raised before analyze
/// runs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Refused {
    domain: &'static str,
    value: Box<str>,
}

impl Refused {
    fn of(domain: &'static str, value: impl fmt::Display) -> Self {
        Refused {
            domain,
            value: value.to_string().into(),
        }
    }

    /// The values the setting admits, in words.
    pub fn domain(&self) -> &str {
        self.domain
    }

    /// The value refused, as the caller handed it.
    pub fn value(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "the setting admits {}, and {} is not among them",
            self.domain, self.value
        )
    }
}

impl std::error::Error for Refused {}

#[cfg(test)]
mod tests {
    use super::{Refused, Settings, catalogued, preset_written};
    use crate::catalogue::Words;

    /// Each setting by name with the refusal of a value outside its domain,
    /// in the order a result records the settings.
    fn refusals() -> Vec<(&'static str, Result<Settings, Refused>)> {
        let settings = Settings::preset;
        vec![
            (
                "dividend_streak_years",
                settings().with_dividend_streak_years(0),
            ),
            (
                "discounted_cash_flow_discount_rate",
                settings().with_discounted_cash_flow_discount_rate("0"),
            ),
            (
                "discounted_cash_flow_growth_rate",
                settings().with_discounted_cash_flow_growth_rate("-1"),
            ),
            (
                "discounted_cash_flow_years",
                settings().with_discounted_cash_flow_years(0),
            ),
            (
                "discounted_cash_flow_terminal_growth_rate",
                settings().with_discounted_cash_flow_terminal_growth_rate("-1"),
            ),
            (
                "dividend_growth_years",
                settings().with_dividend_growth_years(0),
            ),
            (
                "dividend_discount_required_return",
                settings().with_dividend_discount_required_return("0"),
            ),
            (
                "dividend_discount_growth_rate",
                settings().with_dividend_discount_growth_rate("-1"),
            ),
            (
                "dividend_discount_base_years",
                settings().with_dividend_discount_base_years(1),
            ),
            (
                "relative_dividend_yield_years",
                settings().with_relative_dividend_yield_years(0),
            ),
            (
                "graham_aaa_bond_yield",
                settings().with_graham_aaa_bond_yield("0"),
            ),
        ]
    }

    #[test]
    fn the_catalogue_gives_each_setting_its_name_its_preset_and_the_domain_a_refusal_states() {
        let catalogued = catalogued();
        let used = Settings::preset().used();
        let refusals = refusals();
        assert_eq!(catalogued.len(), used.len());
        assert_eq!(catalogued.len(), refusals.len());

        for ((setting, used), (name, refusal)) in catalogued.iter().zip(&used).zip(&refusals) {
            assert_eq!(setting.name, used.name);
            assert_eq!(&*setting.name, *name);
            assert_eq!(setting.preset_value, used.value);
            let refused = refusal
                .as_ref()
                .expect_err("the value is outside the setting's domain");
            assert_eq!(setting.domain, refused.domain(), "{name}");
        }
    }

    #[test]
    fn what_stands_in_a_comment_alone_is_a_part_of_each_setting() {
        for setting in catalogued() {
            for part in [
                &setting.plain_name,
                &setting.meaning,
                &setting.unit,
                &setting.reason,
            ]
            .into_iter()
            .chain(&setting.source)
            {
                assert!(
                    matches!(part, Words::NotYetWritten | Words::Written(_)),
                    "{}",
                    setting.name
                );
            }
        }
    }

    #[test]
    fn a_preset_is_written_for_a_sentence_as_a_result_records_it() {
        for used in Settings::preset().used() {
            assert_eq!(preset_written(&used.name), Some(used.value));
        }
        assert_eq!(preset_written("an_invented_setting"), None);
    }
}
