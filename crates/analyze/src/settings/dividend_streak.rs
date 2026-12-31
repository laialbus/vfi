//! The dividend streak's one setting. Why the window is a setting and not a
//! constant, and the preset's reason, is
//! `docs/adr/which-duration-precedes-a-duration.md`'s.

use std::num::NonZeroUsize;

use super::{Refused, Says, Settings, Written};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Described, Part, Piece};

/// `dividend_streak_years`. Its meaning, its unit and its preset's reason are
/// what it says of itself below.
///
/// Domain: [`DOMAIN`]. Preset: [`DividendStreakYears::PRESET`]. The phase-in
/// its reason names is the record's "since 2011".
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct DividendStreakYears(NonZeroUsize);

/// The values `dividend_streak_years` admits.
const DOMAIN: &str = "the positive integers";

impl Says for DividendStreakYears {
    const SAID: Described = Described {
        // The record, "A series of years": "The dividend streak", whose N "is
        // a setting".
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Dividend streak",
                of: Term::DividendStreak,
            },
            Piece::Said(" years"),
        ]),
        // The record, "A series of years", the streak's count and "A run
        // longer than N".
        meaning: Part::Written(&[
            Piece::Said("How many "),
            Piece::Term {
                words: "consecutive paying years",
                of: Term::ConsecutivePayingYears,
            },
            Piece::Said(", ending at "),
            Piece::Term {
                words: "the year the streak is computed at",
                of: Term::YearComputedAt,
            },
            Piece::Said(", the "),
            Piece::Term {
                words: "dividend streak",
                of: Term::DividendStreak,
            },
            Piece::Said(" counts to at most. A run longer than this reads as this."),
        ]),
        // The record, "A series of years": the count is of years.
        unit: Part::Written(&[Piece::Said("Years.")]),
        domain: DOMAIN,
        // The record, "A series of years", "The preset's reason", with the
        // preset filled in and the year of the phase-in left out.
        reason: Part::Written(&[
            Piece::Preset("dividend_streak_years"),
            Piece::Said(" years spans a "),
            Piece::Term {
                words: "business cycle",
                of: Term::BusinessCycle,
            },
            Piece::Said(" with its "),
            Piece::Term {
                words: "downturn",
                of: Term::Downturn,
            },
            Piece::Said(", which is when a "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" is "),
            Piece::Term {
                words: "cut",
                of: Term::Cut,
            },
            Piece::Said(". And "),
            Piece::Preset("dividend_streak_years"),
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
            Piece::Said(", so most filers are "),
            Piece::Term {
                words: "measured rather than absent",
                of: Term::MeasuredRatherThanAbsent,
            },
            Piece::Said("."),
        ]),
        // The record gives the reason as its own and cites no source for it.
        source: Some(Part::Written(&[Piece::Said(
            "No source fixes it, so this is the tool's own decision.",
        )])),
    };
}

impl DividendStreakYears {
    pub(super) const PRESET: DividendStreakYears =
        DividendStreakYears(NonZeroUsize::new(10).expect("ten is positive"));

    /// How many years the streak counts to at most.
    pub(crate) fn years(self) -> NonZeroUsize {
        self.0
    }
}

/// The integer's decimal characters, which are in the reading grammar, read
/// and written by the one reader and writer. Every `usize` has fewer digits
/// than a figure is written to, so the value written is the value used.
impl Written for DividendStreakYears {
    fn written(&self) -> Box<str> {
        Number::read(&self.0.get().to_string())
            .expect("an integer's decimal characters are in the reading grammar")
            .written()
    }
}

impl Settings {
    /// These settings with `dividend_streak_years` at `years`, or refused
    /// where `years` is outside its domain. It is never clamped.
    pub fn with_dividend_streak_years(mut self, years: usize) -> Result<Settings, Refused> {
        self.dividend_streak_years = DividendStreakYears(
            NonZeroUsize::new(years).ok_or_else(|| Refused::of(DOMAIN, years))?,
        );
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::DOMAIN;
    use crate::arithmetic::Number;
    use crate::settings::Settings;

    #[test]
    fn the_preset_is_ten_years() {
        let preset = Settings::preset();
        assert_eq!(preset.dividend_streak_years.years().get(), 10);
        assert_eq!(&*preset.used()[0].value, "10");
    }

    #[test]
    fn zero_is_refused_and_never_clamped() {
        let refused = Settings::preset()
            .with_dividend_streak_years(0)
            .expect_err("zero is not a positive integer");
        assert_eq!(refused.domain(), DOMAIN);
        assert_eq!(refused.value(), "0");
        assert_eq!(DOMAIN, "the positive integers");
    }

    #[test]
    fn a_positive_integer_is_the_value_used_and_written() {
        for (years, written) in [(1, "1"), (2, "2"), (40, "40"), (1000, "1000")] {
            let settings = Settings::preset()
                .with_dividend_streak_years(years)
                .expect("a positive integer is admitted");
            assert_eq!(settings.dividend_streak_years.years().get(), years);
            let value = &settings.used()[0].value;
            assert_eq!(&**value, written);
            assert!(Number::read(value).is_some_and(|number| number.within_significant_digits()));
        }
    }
}
