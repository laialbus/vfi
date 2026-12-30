//! Graham's one setting. Its meaning, unit, domain, preset and the preset's
//! reason is `docs/adr/graham-simple-criteria.md`'s.

use super::{ABOVE_ZERO, Refused, Says, Settings, Written, read_above_zero};
use crate::arithmetic::Number;
use crate::constants::graham::{
    GRAHAM_MULTIPLE_CEILING, GRAHAM_MULTIPLE_FLOOR, GRAHAM_YIELD_MULTIPLE,
};
use crate::terms::Term;
use crate::words::{Described, Part, Piece, Stated};

/// `graham_aaa_bond_yield`: "the current yield on AAA-rated bonds, which the
/// earnings rule doubles".
///
/// Unit: "a rate per year, a fraction of one: `0.08` is 8 percent". Domain:
/// [`super::ABOVE_ZERO`]. The doubling divides by the yield, and "No yield at
/// or below zero is one the rule was stated over."
///
/// It is a setting and no constant: the source fixes it as "the current AAA
/// interest rate", a market value that moves, and analyze has no clock and no
/// network to look one up.
///
/// Preset: [`AaaBondYield::PRESET`], `0.08`. No source fixes it, so this is
/// the record's own decision. This is not today's AAA yield. It is "a yield
/// high enough that the earnings rule pays its least, 7 times earnings, so
/// every earnings buying point at the preset is the lowest the rule ever sets,
/// and no filer passes at the preset that would fail at the current yield."
/// The user replaces it with the current AAA yield to see the rule as Graham
/// stated it. One series a user can look up is Moody's Seasoned Aaa Corporate
/// Bond Yield.
///
/// The preset never goes stale, since it claims no current rate. A yield the
/// user sets does, and only the user can see its age. A change to the preset
/// is not a version bump.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AaaBondYield(Number);

impl Says for AaaBondYield {
    const SAID: Described = Described {
        // The record, "The catalogue entries' meanings": "the set AAA bond
        // yield".
        plain_name: Part::Written(&[
            Piece::Term {
                words: "AAA",
                of: Term::Aaa,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "bond yield",
                of: Term::BondYield,
            },
        ]),
        // G, the setting's paragraph, its first three sentences.
        meaning: Part::Written(&[
            Piece::Said("What the safest "),
            Piece::Term {
                words: "corporate bonds",
                of: Term::Bond,
            },
            Piece::Said(" pay a year. Graham asks a "),
            Piece::Term {
                words: "stock",
                of: Term::Stock,
            },
            Piece::Said(" to earn, for each dollar of its price, "),
            Piece::Constant(Stated::Decimal(GRAHAM_YIELD_MULTIPLE)),
            Piece::Said(" times what such a bond pays. The higher the "),
            Piece::Term {
                words: "yield",
                of: Term::BondYield,
            },
            Piece::Said(", the less he pays for a dollar of "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(", never less than "),
            Piece::Constant(Stated::Decimal(GRAHAM_MULTIPLE_FLOOR)),
            Piece::Said(" dollars and never more than "),
            Piece::Constant(Stated::Decimal(GRAHAM_MULTIPLE_CEILING)),
            Piece::Said("."),
        ]),
        // The record, "The setting `graham_aaa_bond_yield`", "Unit", without
        // the preset said per hundred.
        unit: Part::Written(&[
            Piece::Said("A rate per year, "),
            Piece::Term {
                words: "a fraction of one",
                of: Term::FractionOfOne,
            },
            Piece::Said("."),
        ]),
        domain: ABOVE_ZERO,
        reason: Part::Written(&[
            // G, the setting's paragraph, its last two sentences.
            Piece::Said("Its preset is not today's "),
            Piece::Term {
                words: "yield",
                of: Term::BondYield,
            },
            Piece::Said(
                ": it is a yield high enough that the rule pays its least. Replace it with the \
                 current one. ",
            ),
            // The record, "The setting `graham_aaa_bond_yield`", "Reason, as
            // a user reads it".
            Piece::Said("One series a user can look up is Moody's Seasoned "),
            Piece::Term {
                words: "Aaa",
                of: Term::Aaa,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "Corporate Bond",
                of: Term::Bond,
            },
            Piece::Said(" Yield."),
        ]),
        // The record, "The setting `graham_aaa_bond_yield`", "Preset".
        source: Some(Part::Written(&[Piece::Said(
            "No source fixes it, so this is the tool's own decision.",
        )])),
    };
}

impl AaaBondYield {
    const PRESET: &'static str = "0.08";

    fn read(rate: &str) -> Result<AaaBondYield, Refused> {
        read_above_zero(rate).map(AaaBondYield)
    }

    pub(super) fn preset() -> AaaBondYield {
        AaaBondYield::read(AaaBondYield::PRESET).expect("the preset is above zero")
    }
}

/// Every rate is within `SIGNIFICANT_DIGITS`, so the value written is the
/// value used.
impl Written for AaaBondYield {
    fn written(&self) -> Box<str> {
        self.0.written()
    }
}

impl Settings {
    /// These settings with `graham_aaa_bond_yield` at the rate `rate` states,
    /// or refused where it is outside its domain. It is never clamped.
    pub fn with_graham_aaa_bond_yield(mut self, rate: &str) -> Result<Settings, Refused> {
        self.graham_aaa_bond_yield = AaaBondYield::read(rate)?;
        Ok(self)
    }

    pub(crate) fn graham_aaa_bond_yield(&self) -> &Number {
        &self.graham_aaa_bond_yield.0
    }
}

#[cfg(test)]
mod tests {
    use crate::arithmetic::Number;
    use crate::settings::{ABOVE_ZERO, Settings};

    fn number(characters: &str) -> Number {
        Number::read(characters).expect("a decimal")
    }

    fn written(settings: &Settings) -> Box<str> {
        settings
            .used()
            .into_iter()
            .find(|setting| &*setting.name == "graham_aaa_bond_yield")
            .expect("the setting is recorded")
            .value
    }

    #[test]
    fn the_preset_is_eight_hundredths() {
        let preset = Settings::preset();
        assert_eq!(preset.graham_aaa_bond_yield(), &number("0.08"));
        assert_eq!(&*written(&preset), "0.08");
    }

    #[test]
    fn a_yield_not_above_zero_is_refused_and_never_clamped() {
        for rate in ["0", "-0", "-0.01", "-1"] {
            let refused = Settings::preset()
                .with_graham_aaa_bond_yield(rate)
                .expect_err("a rate not above zero");
            assert_eq!((refused.domain(), refused.value()), (ABOVE_ZERO, rate));
        }
    }

    #[test]
    fn a_yield_above_zero_is_the_value_used_and_written() {
        for rate in ["0.0001", "0.0625", "0.0714", "0.08", "1"] {
            let settings = Settings::preset()
                .with_graham_aaa_bond_yield(rate)
                .expect("a rate above zero");
            assert_eq!(settings.graham_aaa_bond_yield(), &number(rate));
            assert_eq!(&*written(&settings), rate);
        }
    }
}
