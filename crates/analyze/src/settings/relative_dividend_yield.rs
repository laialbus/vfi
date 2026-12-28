//! Relative yield's one setting. Its meaning, unit, domain, preset and the
//! preset's reason is `docs/adr/relative-dividend-yield.md`'s.

use std::num::NonZeroU16;

use super::{Refused, Says, Settings, Written};
use crate::arithmetic::Number;
use crate::words::{Described, Part};

/// `relative_dividend_yield_years`: "How many years before the year stated at
/// have their yields, each at its own year's end, taken into the mean the
/// current yield is set over".
///
/// Unit: years. Domain: [`DOMAIN`]. Zero years have no mean. One is admitted:
/// "the current yield over last year's is defined, and no record forbids it as
/// answer 6 forbids a base of one year".
///
/// It is a setting and no constant: "Two careful users could choose
/// differently and the figure would still mean a current yield against the
/// filer's own past yields."
///
/// Preset: [`RelativeYieldYears::PRESET`], five. No source fixes the count, so
/// the reason is the record's own decision, in three parts:
///
/// - The history holds it. The figure reads n + 1 years, six at the preset,
///   and "six fiscal years are inside the structured history of any filer that
///   has filed XBRL since the 2011 phase-in", the words
///   `docs/adr/dividend-growth-rate.md` quotes for `dividend_growth_years`.
/// - One year's excess is a fifth. A special dividend in one past year moves
///   the mean by a fifth of itself.
/// - Each further year widens the split exposure. "A split dated after the
///   earliest past period end read makes the figure absent", so "A longer
///   window makes more filers absent, for longer."
///
/// What the preset does not claim: Investment Quality Trends, "Dividend
/// Increases & Yields to Watch",
/// <https://www.iqtrends.com/dividends_yields.php>, live HTML with no stable
/// digest, read on 2026-12-14: "The dividend yields indicating the Undervalue
/// area have been established over multiple market cycles." Five year-ends are
/// not shown to span that. "A user who wants a longer history sets it, and the
/// result records the value used."
///
/// "It is a setting of its own, and not `dividend_growth_years` or
/// `dividend_discount_base_years`. Moving one moves no other. A change to the
/// preset is not a version bump."
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RelativeYieldYears(NonZeroU16);

/// The values `relative_dividend_yield_years` admits.
const DOMAIN: &str = "the positive integers";

impl Says for RelativeYieldYears {
    const SAID: Described = Described {
        plain_name: Part::NotYetWritten,
        meaning: Part::NotYetWritten,
        unit: Part::NotYetWritten,
        domain: DOMAIN,
        reason: Part::NotYetWritten,
        source: Some(Part::NotYetWritten),
    };
}

impl RelativeYieldYears {
    pub(super) const PRESET: RelativeYieldYears =
        RelativeYieldYears(NonZeroU16::new(5).expect("five is positive"));
}

/// The integer's decimal characters, which are in the reading grammar, read
/// and written by the one reader and writer. Every `u16` has fewer digits than
/// a figure is written to, so the value written is the value used.
impl Written for RelativeYieldYears {
    fn written(&self) -> Box<str> {
        Number::read(&self.0.get().to_string())
            .expect("an integer's decimal characters are in the reading grammar")
            .written()
    }
}

impl Settings {
    /// These settings with `relative_dividend_yield_years` at `years`, or
    /// refused where `years` is outside its domain. It is never clamped.
    pub fn with_relative_dividend_yield_years(mut self, years: u16) -> Result<Settings, Refused> {
        self.relative_dividend_yield_years =
            RelativeYieldYears(NonZeroU16::new(years).ok_or_else(|| Refused::of(DOMAIN, years))?);
        Ok(self)
    }

    pub(crate) fn relative_dividend_yield_years(&self) -> NonZeroU16 {
        self.relative_dividend_yield_years.0
    }
}

#[cfg(test)]
mod tests {
    use super::DOMAIN;
    use crate::arithmetic::Number;
    use crate::settings::Settings;

    fn written(settings: &Settings) -> Box<str> {
        settings
            .used()
            .into_iter()
            .find(|setting| &*setting.name == "relative_dividend_yield_years")
            .expect("the setting is recorded")
            .value
    }

    #[test]
    fn the_preset_is_five_years() {
        let preset = Settings::preset();
        assert_eq!(preset.relative_dividend_yield_years().get(), 5);
        assert_eq!(&*written(&preset), "5");
    }

    #[test]
    fn zero_is_refused_and_never_clamped() {
        let refused = Settings::preset()
            .with_relative_dividend_yield_years(0)
            .expect_err("zero is not a positive integer");
        assert_eq!((refused.domain(), refused.value()), (DOMAIN, "0"));
        assert_eq!(DOMAIN, "the positive integers");
    }

    #[test]
    fn a_positive_integer_is_the_value_used_and_written() {
        for (years, value) in [(1, "1"), (2, "2"), (5, "5"), (u16::MAX, "65535")] {
            let settings = Settings::preset()
                .with_relative_dividend_yield_years(years)
                .expect("a positive integer is admitted");
            assert_eq!(settings.relative_dividend_yield_years().get(), years);
            let recorded = written(&settings);
            assert_eq!(&*recorded, value);
            assert!(
                Number::read(&recorded).is_some_and(|number| number.within_significant_digits())
            );
        }
    }

    #[test]
    fn it_and_the_other_windows_of_years_move_apart() {
        let windows = |settings: Settings| {
            (
                settings.dividend_growth_years().get(),
                settings.dividend_discount_base_years().get(),
                settings.relative_dividend_yield_years().get(),
            )
        };
        let preset = Settings::preset;

        for (moved, expected) in [
            (preset().with_relative_dividend_yield_years(8), (5, 5, 8)),
            (preset().with_dividend_growth_years(8), (8, 5, 5)),
            (preset().with_dividend_discount_base_years(8), (5, 8, 5)),
        ] {
            assert_eq!(windows(moved.expect("inside each domain")), expected);
        }
    }
}
