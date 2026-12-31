//! Relative yield's one setting. Its meaning, unit, domain, preset and the
//! preset's reason is `docs/adr/relative-dividend-yield.md`'s.

use std::num::NonZeroU16;

use super::{Refused, Says, Settings, Written};
use crate::arithmetic::Number;
use crate::constants::select_blue_chip::INVESTMENT_QUALITY_TRENDS_YIELDS_CITED;
use crate::terms::Term;
use crate::words::{Described, Part, Piece};

/// `relative_dividend_yield_years`. Its meaning, its unit and its preset's
/// reason are what it says of itself below.
///
/// Domain: [`DOMAIN`]. Zero years have no mean. One is admitted: "the current
/// yield over last year's is defined, and no record forbids it as answer 6
/// forbids a base of one year".
///
/// It is a setting and no constant: "Two careful users could choose
/// differently and the figure would still mean a current yield against the
/// filer's own past yields."
///
/// Preset: [`RelativeYieldYears::PRESET`]. The years its reason says the
/// history holds are the record's "n + 1 years, six at the preset", and the
/// phase-in is "the 2011 phase-in" of the words
/// `docs/adr/dividend-growth-rate.md` quotes for `dividend_growth_years`. The
/// two settings its reason says it is not are `dividend_growth_years` and
/// `dividend_discount_base_years`. "A change to the preset is not a version
/// bump."
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RelativeYieldYears(NonZeroU16);

/// The values `relative_dividend_yield_years` admits.
const DOMAIN: &str = "the positive integers";

impl Says for RelativeYieldYears {
    const SAID: Described = Described {
        // The record, "One metric, one term, one setting": relative yield's
        // n, after the figure's name.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Relative dividend yield",
                of: Term::RelativeDividendYield,
            },
            Piece::Said(" years"),
        ]),
        // The record, "The setting", the table's meaning.
        meaning: Part::Written(&[
            Piece::Said("How many years before "),
            Piece::Term {
                words: "the year stated at",
                of: Term::YearStatedAt,
            },
            Piece::Said(" have their "),
            Piece::Term {
                words: "yields",
                of: Term::DividendYield,
            },
            Piece::Said(", each at its own "),
            Piece::Term {
                words: "year's end",
                of: Term::YearEnd,
            },
            Piece::Said(", taken into "),
            Piece::Term {
                words: "the mean",
                of: Term::Mean,
            },
            Piece::Said(" the current yield is set over."),
        ]),
        // The record, "The setting", the table's unit.
        unit: Part::Written(&[Piece::Said("Years.")]),
        domain: DOMAIN,
        // The record, "The setting", "The preset, 5, and its reason", "What
        // the preset does not claim" and the bullet after it, with the preset
        // filled in, the count that is one more than it said as the years
        // read, the year of the phase-in left out and each other setting
        // said by what it is of.
        reason: Part::Written(&[
            Piece::Said("The history holds it: the figure reads "),
            Piece::Term {
                words: "the year stated at",
                of: Term::YearStatedAt,
            },
            Piece::Said(" and the "),
            Piece::Preset("relative_dividend_yield_years"),
            Piece::Said(" years before it, and those are inside the "),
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
            Piece::Said(". A "),
            Piece::Term {
                words: "special dividend",
                of: Term::SpecialDividend,
            },
            Piece::Said(" in one past year moves "),
            Piece::Term {
                words: "the mean",
                of: Term::Mean,
            },
            Piece::Said(" by 1/"),
            Piece::Preset("relative_dividend_yield_years"),
            Piece::Said(" of itself. Each further year widens the "),
            Piece::Term {
                words: "split exposure",
                of: Term::SplitExposure,
            },
            Piece::Said(": a "),
            Piece::Term {
                words: "split",
                of: Term::Split,
            },
            Piece::Said(" dated after the earliest past "),
            Piece::Term {
                words: "period end",
                of: Term::PeriodEnd,
            },
            Piece::Said(" read "),
            Piece::Term {
                words: "makes the figure absent",
                of: Term::AbsentFigure,
            },
            Piece::Said(
                ", so a longer window makes more filers absent, for longer. What the preset does \
                 not claim: Investment Quality Trends says ",
            ),
            Piece::Quoted {
                words: "The dividend yields indicating the Undervalue area have been \
                        established over multiple market cycles.",
                cited: INVESTMENT_QUALITY_TRENDS_YIELDS_CITED,
            },
            Piece::Beside(&[Term::DividendYield, Term::UndervalueArea, Term::MarketCycle]),
            Piece::Said(" "),
            Piece::Preset("relative_dividend_yield_years"),
            Piece::Said(" "),
            Piece::Term {
                words: "year-ends",
                of: Term::YearEnd,
            },
            Piece::Said(
                " are not shown to span that. A user who wants a longer history sets it, and the \
                 result records the value used. It is a setting of its own, and not the years the ",
            ),
            Piece::Term {
                words: "dividend growth rate",
                of: Term::DividendGrowthRate,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "compounds",
                of: Term::Compounding,
            },
            Piece::Said(" over or the "),
            Piece::Term {
                words: "dividend discount",
                of: Term::DividendDiscount,
            },
            Piece::Said("'s "),
            Piece::Term {
                words: "base",
                of: Term::BaseDividend,
            },
            Piece::Said(" years. Moving one moves no other."),
        ]),
        // The record, "The setting": "No source fixes it".
        source: Some(Part::Written(&[Piece::Said(
            "No source fixes it, so this is the tool's own decision.",
        )])),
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
