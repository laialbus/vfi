//! How many significant digits a figure's shorter form is shown to: a preset
//! a caller hands [`shorter`](crate::shorter), and not a setting. It is no
//! field of [`Settings`](super::Settings), so the premises analyze records
//! with a result never name it and no stored result depends on it. Why it is
//! handed in and fixed nowhere, and the preset's reason, is
//! `docs/adr/how-a-figure-is-written-shorter-for-a-reader.md`'s.

use std::num::NonZeroU32;

use super::Refused;
use crate::constants::figure::SIGNIFICANT_DIGITS;

/// How many significant digits a figure's shorter form is written to.
///
/// Unit: significant digits. Domain: [`DOMAIN`]. A figure holds no more than
/// `SIGNIFICANT_DIGITS`, so a greater count would show nothing more.
///
/// Preset: three, the fewest digits at which no shown form is more than half
/// of one percent from its figure. The measure is that of National Institute
/// of Standards and Technology, *Guide for the Use of the International
/// System of Units (SI)*, NIST Special Publication 811, appendix B, §B.7.2,
/// "Rounding converted numerical values of quantities",
/// <https://www.nist.gov/pml/special-publication-811/nist-guide-si-appendix-b-conversion-factors>,
/// opened on 2026-12-28. It measures a rounded number by "a relative maximum
/// possible rounding error", and works it for a number of two digits: "± 0.5/36
/// = ± 1.4 %". By that measure a form of two digits can be 0.5 in 10 from its
/// figure, which is five percent; one of three digits 0.5 in 100, half of one
/// percent; and one of four 0.5 in 1000. No source the record read says how
/// many digits a reader of a ratio, a multiple or an amount per share needs,
/// which is why the count is handed in and is no constant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ShownDigits(NonZeroU32);

/// The counts a shorter form can be written to.
const DOMAIN: &str =
    "the whole numbers from one to the count of significant digits a figure is written to";

impl ShownDigits {
    /// The preset count. The caller calls this, and the function that writes
    /// a shorter form never does.
    pub fn preset() -> ShownDigits {
        ShownDigits(NonZeroU32::new(3).expect("three is positive"))
    }

    /// The count `digits`, or refused where it is outside the domain. It is
    /// never clamped.
    pub fn of(digits: u32) -> Result<ShownDigits, Refused> {
        NonZeroU32::new(digits)
            .filter(|digits| digits.get() <= SIGNIFICANT_DIGITS)
            .map(ShownDigits)
            .ok_or_else(|| Refused::of(DOMAIN, digits))
    }

    /// How many significant digits a shorter form is written to.
    pub fn count(self) -> u32 {
        self.0.get()
    }
}

#[cfg(test)]
mod tests {
    use super::{DOMAIN, ShownDigits};
    use crate::constants::figure::SIGNIFICANT_DIGITS;
    use crate::settings::Settings;

    #[test]
    fn the_preset_is_three_digits() {
        assert_eq!(ShownDigits::preset().count(), 3);
        assert_eq!(ShownDigits::of(3), Ok(ShownDigits::preset()));
    }

    #[test]
    fn every_count_from_one_to_a_figures_own_is_admitted() {
        for digits in 1..=SIGNIFICANT_DIGITS {
            let admitted = ShownDigits::of(digits).expect("the count is in the domain");
            assert_eq!(admitted.count(), digits);
        }
    }

    #[test]
    fn a_count_outside_the_domain_is_refused_and_never_clamped() {
        for digits in [0, SIGNIFICANT_DIGITS + 1, 100, u32::MAX] {
            let refused = ShownDigits::of(digits).expect_err("the count is outside the domain");
            assert_eq!(refused.domain(), DOMAIN);
            assert_eq!(refused.value(), digits.to_string());
        }
    }

    #[test]
    fn no_setting_a_result_records_names_the_count() {
        for setting in Settings::preset().used() {
            assert!(!setting.name.contains("digit"), "{}", setting.name);
        }
    }
}
