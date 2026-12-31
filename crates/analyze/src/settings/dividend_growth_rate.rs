//! The dividend growth rate's one setting. Why the window is a setting and not
//! a constant, and the preset's reason, is
//! `docs/adr/which-duration-precedes-a-duration.md`'s, which
//! `docs/adr/dividend-growth-rate.md` quotes.

use std::num::NonZeroU32;

use super::{Refused, Says, Settings, Written};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Described, Part, Piece};

/// `dividend_growth_years`. Its meaning, its unit and its preset's reason are
/// what it says of itself below.
///
/// Domain: [`DOMAIN`]. Preset: [`DividendGrowthYears::PRESET`]. The years its
/// reason says the history holds are the record's "six fiscal years", one
/// more than the preset, and the phase-in is the record's "the 2011
/// phase-in".
///
/// The value is the index of the root the rate takes, which is why its type
/// is the root's.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct DividendGrowthYears(NonZeroU32);

/// The values `dividend_growth_years` admits.
const DOMAIN: &str = "the positive integers";

impl Says for DividendGrowthYears {
    const SAID: Described = Described {
        // The growth-rate record, "The setting": the rate's years.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Dividend",
                of: Term::Dividend,
            },
            Piece::Said(" growth years"),
        ]),
        // The growth-rate record, "The setting", "the meaning", and "Which
        // years are read".
        meaning: Part::Written(&[
            Piece::Said("How many years the "),
            Piece::Term {
                words: "dividend growth rate",
                of: Term::DividendGrowthRate,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "compounds",
                of: Term::Compounding,
            },
            Piece::Said(" over, ending at "),
            Piece::Term {
                words: "the year it is computed at",
                of: Term::YearComputedAt,
            },
            Piece::Said(". The rate reads that year and the year this many years before it."),
        ]),
        // The growth-rate record, "The setting", "the unit".
        unit: Part::Written(&[Piece::Said("Years.")]),
        domain: DOMAIN,
        // The series record, "A series of years", "The preset's reason", with
        // the preset filled in, the count that is one more than it said as
        // the years the rate reaches over, and the year of the phase-in left
        // out.
        reason: Part::Written(&[
            Piece::Preset("dividend_growth_years"),
            Piece::Said(" annual steps hold "),
            Piece::Preset("dividend_growth_years"),
            Piece::Said(" "),
            Piece::Term {
                words: "dividend decisions",
                of: Term::DividendDecision,
            },
            Piece::Said(", so one year's "),
            Piece::Term {
                words: "special dividend",
                of: Term::SpecialDividend,
            },
            Piece::Said(" or one "),
            Piece::Term {
                words: "skipped raise",
                of: Term::SkippedRaise,
            },
            Piece::Said(" moves the rate through one step of "),
            Piece::Preset("dividend_growth_years"),
            Piece::Said(" rather than through the whole rate. And "),
            Piece::Term {
                words: "the year the rate is computed at",
                of: Term::YearComputedAt,
            },
            Piece::Said(" and the "),
            Piece::Preset("dividend_growth_years"),
            Piece::Said(" years before it are inside the "),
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
            Piece::Said("."),
        ]),
        // The series record, "A series of years": "No source fixes the
        // window".
        source: Some(Part::Written(&[Piece::Said(
            "No source fixes it, so this is the tool's own decision.",
        )])),
    };
}

/// Every value, and one more, fits a `usize`, so a series of years that many
/// years back is taken without overflow at the largest value.
const _: () = assert!(
    u32::BITS < usize::BITS,
    "dividend_growth_years and one more fit a usize"
);

impl DividendGrowthYears {
    pub(super) const PRESET: DividendGrowthYears =
        DividendGrowthYears(NonZeroU32::new(5).expect("five is positive"));
}

/// The integer's decimal characters, which are in the reading grammar, read
/// and written by the one reader and writer. Every `u32` has fewer digits than
/// a figure is written to, so the value written is the value used.
impl Written for DividendGrowthYears {
    fn written(&self) -> Box<str> {
        Number::read(&self.0.get().to_string())
            .expect("an integer's decimal characters are in the reading grammar")
            .written()
    }
}

impl Settings {
    /// These settings with `dividend_growth_years` at `years`, or refused
    /// where `years` is outside its domain. It is never clamped.
    pub fn with_dividend_growth_years(mut self, years: u32) -> Result<Settings, Refused> {
        self.dividend_growth_years =
            DividendGrowthYears(NonZeroU32::new(years).ok_or_else(|| Refused::of(DOMAIN, years))?);
        Ok(self)
    }

    /// How many years the dividend growth rate compounds over.
    pub(crate) fn dividend_growth_years(&self) -> NonZeroU32 {
        self.dividend_growth_years.0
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
            .find(|setting| &*setting.name == "dividend_growth_years")
            .expect("the setting is recorded")
            .value
    }

    #[test]
    fn the_preset_is_five_years() {
        let preset = Settings::preset();
        assert_eq!(preset.dividend_growth_years().get(), 5);
        assert_eq!(&*written(&preset), "5");
    }

    #[test]
    fn zero_is_refused_and_never_clamped() {
        let refused = Settings::preset()
            .with_dividend_growth_years(0)
            .expect_err("zero is not a positive integer");
        assert_eq!(refused.domain(), DOMAIN);
        assert_eq!(refused.value(), "0");
        assert_eq!(DOMAIN, "the positive integers");
    }

    #[test]
    fn a_positive_integer_is_the_value_used_and_written() {
        for (years, value) in [(1, "1"), (2, "2"), (40, "40"), (u32::MAX, "4294967295")] {
            let settings = Settings::preset()
                .with_dividend_growth_years(years)
                .expect("a positive integer is admitted");
            assert_eq!(settings.dividend_growth_years().get(), years);
            let recorded = written(&settings);
            assert_eq!(&*recorded, value);
            assert!(
                Number::read(&recorded).is_some_and(|number| number.within_significant_digits())
            );
        }
    }
}
