//! Graham's earnings buying point: diluted earnings per common share for a
//! year, as the filer reports them, times the most his 1976 rule pays for a
//! unit of earnings at the AAA bond yield handed in. Its form, its year, its
//! conditions and its multiple are `docs/adr/graham-simple-criteria.md`'s,
//! under the method version, and its constants are `constants/graham.rs`'s.
//!
//! It reads the figure `price_to_earnings_per_share` reads, over a year as
//! that ratio is stated, so at a duration that is not one it gives the year
//! test's one reason and makes no read. It reads no price, so it asks no
//! share-basis rule. A loss is no earnings yield to set against the bond, so
//! zero and negative earnings decline as they do for price/earnings.
//!
//! The multiple at a yield *r* is min(10, max(7, 1 ÷ (2 × *r*))), formed in
//! [`multiple`] and nowhere else. Page 37 states the doubling "with a maximum
//! multiplier between 10 and 7", and the record reads that as a clamp: where
//! neither limit binds, the doubling sets the multiple. Every step is exact,
//! so nothing rounds until the figure is written.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::dividend_payout_per_share::ZERO_EARNINGS_PER_SHARE_DILUTED;
use super::price_to_earnings_per_share::NEGATIVE_EARNINGS_PER_SHARE_DILUTED;
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::constants::graham::{
    GRAHAM_EARNINGS_RULE_CITED, GRAHAM_MULTIPLE_CEILING, GRAHAM_MULTIPLE_FLOOR,
    GRAHAM_YIELD_MULTIPLE,
};
use crate::date::START_NOT_A_DATE;
use crate::settings::Settings;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Stated, Told};

/// The year an example of the earnings pair is worked at.
pub(super) const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

pub(super) const GRAHAM_EARNINGS_BUYING_POINT: Derivation = Derivation {
    entry: Entry {
        name: "graham_earnings_buying_point",
        meaning: "Graham's earnings buying point: diluted earnings per common share for a year, \
                  as the filer reports it, times the price/earnings multiple his 1976 rule \
                  allows at the set AAA bond yield, one over twice the yield, kept between 7 \
                  and 10.",
        meaning_terms: &[
            Term::Earnings,
            Term::Diluted,
            Term::EarningsPerShare,
            Term::Common,
            Term::Filer,
            Term::PriceToEarnings,
            Term::Aaa,
            Term::BondYield,
        ],
        // The record, "The catalogue entries' meanings".
        plain_name: Part::Written(&[
            Piece::Said("Graham's "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" buying point"),
        ]),
        measures: Part::Written(&[
            // G, "Measures".
            Piece::Said("The highest "),
            Piece::Term {
                words: "price per share",
                of: Term::SharePrice,
            },
            Piece::Said(" Graham's "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" rule pays for this year's earnings, at the "),
            Piece::Term {
                words: "yield",
                of: Term::BondYield,
            },
            Piece::Said(" set. "),
            // G, "Measures": its worked case, given at the preset and worked.
            Piece::Said("At the preset yield of "),
            Piece::Preset("graham_aaa_bond_yield"),
            Piece::Said(", where the "),
            Piece::Term {
                words: "multiple",
                of: Term::Multiple,
            },
            Piece::Said(" is "),
            Piece::Constant(Stated::Decimal(GRAHAM_MULTIPLE_FLOOR)),
            Piece::Said(", "),
            Piece::Example(Example {
                said: &[
                    Told::Said("an invented year's earnings of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::EarningsPerShareDiluted,
                        at: INVENTED_YEAR,
                        amount: "2",
                    }),
                    Told::Said(" a "),
                    Told::Term {
                        words: "share",
                        of: Term::Share,
                    },
                    Told::Said(" give a buying point of $"),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // G, "High and low", its first sentence.
        high: Part::Written(&[
            Piece::Said("Higher means more "),
            Piece::Term {
                words: "earnings per share",
                of: Term::EarningsPerShare,
            },
            Piece::Said(" or a lower "),
            Piece::Term {
                words: "yield",
                of: Term::BondYield,
            },
            Piece::Said("."),
        ]),
        low: Part::Written(&[
            // G, "High and low", its second sentence.
            Piece::Said("It is "),
            Piece::Term {
                words: "per share",
                of: Term::Share,
            },
            Piece::Said(", so it compares only with the same "),
            Piece::Term {
                words: "filer",
                of: Term::Filer,
            },
            Piece::Said("'s own price. "),
            // The record, "What each figure shows without a price", for G's
            // third sentence, which holds two amounts.
            Piece::Said("It does not rank filers against one another."),
        ]),
        misleads: Part::Written(&[
            // G, "Misleads".
            Piece::Said("It is one year, "),
            Piece::Term {
                words: "as reported",
                of: Term::AsReported,
            },
            Piece::Said(". A "),
            Piece::Term {
                words: "one-time gain",
                of: Term::OneTimeGain,
            },
            Piece::Said(" raises it, and a "),
            Piece::Term {
                words: "peak year",
                of: Term::PeakYear,
            },
            Piece::Said(" of a "),
            Piece::Term {
                words: "cyclical",
                of: Term::Cyclical,
            },
            Piece::Said(" business raises it just before "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" fall. At the preset it is the lowest point the rule ever sets: "),
            // The record, "What the preset costs", for G's "up to 30 percent".
            Piece::Constant(Stated::Decimal(GRAHAM_MULTIPLE_FLOOR)),
            Piece::Said(" times the year's earnings, where at any "),
            Piece::Term {
                words: "yield",
                of: Term::BondYield,
            },
            Piece::Said(" the rule allows at most "),
            Piece::Constant(Stated::Decimal(GRAHAM_MULTIPLE_CEILING)),
            Piece::Said(" times. "),
            // G, "Misleads".
            Piece::Said("A stale yield moves every figure. A "),
            Piece::Term {
                words: "filer",
                of: Term::Filer,
            },
            Piece::Said(" reporting in another "),
            Piece::Term {
                words: "currency",
                of: Term::Currency,
            },
            Piece::Said(" is set against a United States bond yield. A "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" gives no buying point."),
        ]),
        // The record, "What the interview says", cited as the constants name
        // the origin.
        source: Part::Written(&[
            Piece::Quoted {
                words: "So typically my buying point would be double the current AAA interest rate \
                    with a maximum multiplier between 10 and 7.",
                cited: GRAHAM_EARNINGS_RULE_CITED,
            },
            Piece::Beside(&[Term::Aaa, Term::InterestRate, Term::Multiple]),
        ]),
        unit: Unit::CurrencyPerShare,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::EarningsPerShareDiluted],
        conditions: &[
            ZERO_EARNINGS_PER_SHARE_DILUTED,
            NEGATIVE_EARNINGS_PER_SHARE_DILUTED,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
        ],
    },
    readings: &[None],
    derived: graham_earnings_buying_point,
};

/// The year test, then the one read, then the point.
fn graham_earnings_buying_point(computing: &Computing) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let [earnings_per_share_diluted] = read(computing, &GRAHAM_EARNINGS_BUYING_POINT)?;
    buying_point(&earnings_per_share_diluted, computing.settings())
}

/// The point over `earnings_per_share_diluted`, a year's figure as read, at
/// the yield `settings` holds; or the one condition its sign gives, in the
/// entry's order. The ratio over the point reaches the point through this.
pub(super) fn buying_point(
    earnings_per_share_diluted: &Number,
    settings: &Settings,
) -> Result<Number, Reasons> {
    match earnings_per_share_diluted.sign() {
        Ordering::Equal => Err(declined(ZERO_EARNINGS_PER_SHARE_DILUTED)),
        Ordering::Less => Err(declined(NEGATIVE_EARNINGS_PER_SHARE_DILUTED)),
        Ordering::Greater => {
            Ok(earnings_per_share_diluted.times(&multiple(settings.graham_aaa_bond_yield())))
        }
    }
}

/// min(10, max(7, 1 ÷ (2 × `aaa_bond_yield`))), which is at least 7 and so
/// above zero at every yield. The yield is above zero, as its domain holds.
fn multiple(aaa_bond_yield: &Number) -> Number {
    let constant =
        |characters| Number::read(characters).expect("a constant is in the reading grammar");
    let doubled = Number::one()
        .divided(&constant(GRAHAM_YIELD_MULTIPLE).times(aaa_bond_yield))
        .expect("the yield is above zero");
    let floor = constant(GRAHAM_MULTIPLE_FLOOR);
    let ceiling = constant(GRAHAM_MULTIPLE_CEILING);
    if doubled.minus(&floor).sign() == Ordering::Less {
        floor
    } else if doubled.minus(&ceiling).sign() == Ordering::Greater {
        ceiling
    } else {
        doubled
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{GRAHAM_EARNINGS_BUYING_POINT, multiple};
    use crate::arithmetic::{INPUT_NOT_A_DECIMAL, Number};
    use crate::date::START_NOT_A_DATE;
    use crate::metrics::dividend_payout_per_share::ZERO_EARNINGS_PER_SHARE_DILUTED;
    use crate::metrics::price_to_earnings_per_share::NEGATIVE_EARNINGS_PER_SHARE_DILUTED;
    use crate::metrics::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
    use crate::metrics::{DERIVATIONS, Shape, Unit};

    fn number(characters: &str) -> Number {
        Number::read(characters).expect("a decimal")
    }

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &GRAHAM_EARNINGS_BUYING_POINT.entry;
        assert_eq!(entry.name, "graham_earnings_buying_point");
        assert_eq!(
            entry.meaning,
            "Graham's earnings buying point: diluted earnings per common share for a year, as \
             the filer reports it, times the price/earnings multiple his 1976 rule allows at the \
             set AAA bond yield, one over twice the yield, kept between 7 and 10."
        );
        assert_eq!(entry.unit, Unit::CurrencyPerShare);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::EarningsPerShareDiluted]);
        assert_eq!(GRAHAM_EARNINGS_BUYING_POINT.readings, [None]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "zero_earnings_per_share_diluted",
                "negative_earnings_per_share_diluted",
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    #[test]
    fn each_condition_it_reaches_is_listed_by_its_one_constant() {
        assert_eq!(
            GRAHAM_EARNINGS_BUYING_POINT.entry.conditions,
            [
                ZERO_EARNINGS_PER_SHARE_DILUTED,
                NEGATIVE_EARNINGS_PER_SHARE_DILUTED,
                START_NOT_A_DATE,
                END_NOT_A_DATE,
                NOT_A_YEAR,
                OVERLAPS_ANOTHER_YEAR,
            ]
        );
    }

    /// The doubling between the limits, each limit where it binds, and the
    /// two yields at which a limit meets the doubling.
    #[test]
    fn the_multiple_is_the_doubling_kept_between_seven_and_ten() {
        for (aaa_bond_yield, expected) in [
            ("0.01", number("10")),
            ("0.04", number("10")),
            ("0.05", number("10")),
            ("0.0625", number("8")),
            (
                "0.07",
                number("1").divided(&number("0.14")).expect("a divisor"),
            ),
            (
                "0.0714",
                number("1").divided(&number("0.1428")).expect("a divisor"),
            ),
            ("0.08", number("7")),
            ("1", number("7")),
        ] {
            assert_eq!(
                multiple(&number(aaa_bond_yield)),
                expected,
                "{aaa_bond_yield}"
            );
        }
        let meeting = number("1").divided(&number("14")).expect("a divisor");
        assert_eq!(multiple(&meeting), number("7"));
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| derivation.entry.name == GRAHAM_EARNINGS_BUYING_POINT.entry.name)
            .count();
        assert_eq!(named, 1);
    }
}
