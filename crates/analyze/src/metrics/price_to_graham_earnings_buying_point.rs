//! The unadjusted close at the valuation date over Graham's earnings buying
//! point for a year. Its form, its year and its conditions are
//! `docs/adr/graham-simple-criteria.md`'s, under the method version. It
//! carries no threshold: the 1 a screen compares it with is M6's.
//!
//! It is built on [`GRAHAM_EARNINGS_BUYING_POINT`]: it reads the point's one
//! figure as the point reads it, and its divisor is the point
//! [`buying_point`] forms, with the point's reasons where there is none. So
//! the multiple is formed once, in the point's file.
//!
//! The record has it "absent exactly where the price/earnings ratio is, for
//! the same reasons, in the same order", which holds because it asks what
//! `price_to_earnings_per_share` asks, in that order: the year test, then the
//! figure and the price read side by side, neither stopping the other, then
//! the close, then the figure's sign. The point's sign conditions are asked
//! only after the close, so a zero figure beside no price, or beside a close
//! of zero, gives the price read's reason or `non_positive_close` alone, as
//! the price/earnings ratio does. Where both are figures, this is that ratio
//! over the multiple, which is above zero at every yield.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::dividend_payout_per_share::ZERO_EARNINGS_PER_SHARE_DILUTED;
use super::graham_earnings_buying_point::{
    GRAHAM_EARNINGS_BUYING_POINT, INVENTED_YEAR, buying_point,
};
use super::price_to_earnings_per_share::NEGATIVE_EARNINGS_PER_SHARE_DILUTED;
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::read_at;
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::constants::graham::GRAHAM_METHOD_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Told};

pub(super) const PRICE_TO_GRAHAM_EARNINGS_BUYING_POINT: Derivation = Derivation {
    entry: Entry {
        name: "price_to_graham_earnings_buying_point",
        meaning: "The unadjusted close at the valuation date over Graham's earnings buying point \
                  for a year. At 1 or below, the price is at or under the point.",
        meaning_terms: &[
            Term::UnadjustedClose,
            Term::ValuationDate,
            Term::GrahamEarningsBuyingPoint,
        ],
        // The record, "The catalogue entries' meanings", the close said as G
        // says it.
        plain_name: Part::Written(&[
            Piece::Said("Price over "),
            Piece::Term {
                words: "Graham's earnings buying point",
                of: Term::GrahamEarningsBuyingPoint,
            },
        ]),
        measures: Part::Written(&[
            // G, "Measures".
            Piece::Said("Today's price as a "),
            Piece::Term {
                words: "multiple",
                of: Term::Multiple,
            },
            Piece::Said(" of "),
            Piece::Term {
                words: "Graham's earnings buying point",
                of: Term::GrahamEarningsBuyingPoint,
            },
            Piece::Said(", which is the "),
            Piece::Term {
                words: "price/earnings ratio",
                of: Term::PriceToEarnings,
            },
            Piece::Said(" over the most Graham pays. "),
            // G, "Measures": its worked case, given at the preset and worked.
            Piece::Example(Example {
                said: &[
                    Told::Said("In an invented case, a $"),
                    Told::Shown(Invented::Close {
                        asked: "2025-06-30",
                        traded: "2025-06-30",
                        close: "12",
                    }),
                    Told::Said(" price against the point that a year's "),
                    Told::Term {
                        words: "earnings",
                        of: Term::Earnings,
                    },
                    Told::Said(" of $"),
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
                    Told::Said(" give at the preset "),
                    Told::Term {
                        words: "yield",
                        of: Term::BondYield,
                    },
                    Told::Said(" is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[Invented::Close {
                    asked: "2024-12-31",
                    traded: "2024-12-31",
                    close: "11",
                }],
                at: INVENTED_YEAR,
            }),
        ]),
        // G, "High and low", from its second sentence on.
        high: Part::Written(&[
            Piece::Said("Above 1 is above Graham's buying point. At one "),
            Piece::Term {
                words: "yield",
                of: Term::BondYield,
            },
            Piece::Said(" it orders "),
            Piece::Term {
                words: "filers",
                of: Term::Filer,
            },
            Piece::Said(" exactly as the "),
            Piece::Term {
                words: "price/earnings ratio",
                of: Term::PriceToEarnings,
            },
            Piece::Said(" does. Only the line at 1 is new."),
        ]),
        // G, "High and low", its first sentence.
        low: Part::Written(&[Piece::Said(
            "1 or below is at or under Graham's buying point.",
        )]),
        misleads: Part::Written(&[
            // G, "Misleads".
            Piece::Said("As "),
            Piece::Term {
                words: "Graham's earnings buying point",
                of: Term::GrahamEarningsBuyingPoint,
            },
            Piece::Said(" does. Graham meant the rule for groups, "),
            Piece::Quoted {
                words: "with very little attention to the individual company",
                cited: GRAHAM_METHOD_CITED,
            },
            Piece::Said(". One "),
            Piece::Term {
                words: "filer",
                of: Term::Filer,
            },
            Piece::Said(
                " under 1 is a member of the group he would buy, and no more. A business whose ",
            ),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" are about to fall passes on the year before."),
        ]),
        // The point's: the ratio is the same rule's.
        source: GRAHAM_EARNINGS_BUYING_POINT.entry.source,
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: GRAHAM_EARNINGS_BUYING_POINT.entry.inputs,
        conditions: &[
            NON_POSITIVE_CLOSE,
            ZERO_EARNINGS_PER_SHARE_DILUTED,
            NEGATIVE_EARNINGS_PER_SHARE_DILUTED,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: GRAHAM_EARNINGS_BUYING_POINT.readings,
    derived: price_to_graham_earnings_buying_point,
};

/// The year test, so that a year's price is the only one read, then the
/// point's figure and the price read side by side, then the close, then the
/// point and the one division.
fn price_to_graham_earnings_buying_point(computing: &Computing) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let ([earnings_per_share_diluted], close) = beside_the_close(
        read(computing, &GRAHAM_EARNINGS_BUYING_POINT),
        computing
            .close_at_valuation_date_beside(&read_at(computing, &GRAHAM_EARNINGS_BUYING_POINT)),
    )?;
    if close.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_CLOSE));
    }
    let point = buying_point(&earnings_per_share_diluted, computing.settings())?;
    Ok(close.divided(&point).expect("the point is above zero"))
}

#[cfg(test)]
mod tests {
    use super::PRICE_TO_GRAHAM_EARNINGS_BUYING_POINT;
    use crate::metrics::graham_earnings_buying_point::GRAHAM_EARNINGS_BUYING_POINT;
    use crate::metrics::price_to_earnings_per_share::PRICE_TO_EARNINGS_PER_SHARE;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::{DERIVATIONS, Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PRICE_TO_GRAHAM_EARNINGS_BUYING_POINT.entry;
        assert_eq!(entry.name, "price_to_graham_earnings_buying_point");
        assert_eq!(
            entry.meaning,
            "The unadjusted close at the valuation date over Graham's earnings buying point for \
             a year. At 1 or below, the price is at or under the point."
        );
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Duration);
    }

    #[test]
    fn its_conditions_are_the_price_earnings_ratios_in_its_order() {
        let ratio = &PRICE_TO_GRAHAM_EARNINGS_BUYING_POINT.entry;
        let price_to_earnings = &PRICE_TO_EARNINGS_PER_SHARE.entry;
        assert_eq!(ratio.conditions, price_to_earnings.conditions);
        assert_eq!(
            ratio.declined().collect::<Vec<_>>(),
            price_to_earnings.declined().collect::<Vec<_>>()
        );
        assert_eq!(ratio.inputs, price_to_earnings.inputs);
    }

    #[test]
    fn its_inputs_and_readings_are_the_points() {
        let ratio = &PRICE_TO_GRAHAM_EARNINGS_BUYING_POINT;
        let point = &GRAHAM_EARNINGS_BUYING_POINT;
        assert_eq!(ratio.entry.inputs, point.entry.inputs);
        assert_eq!(ratio.readings, point.readings);
    }

    #[test]
    fn only_the_ratio_asks_the_share_basis_rule() {
        let ratio = &PRICE_TO_GRAHAM_EARNINGS_BUYING_POINT.entry;
        let point = &GRAHAM_EARNINGS_BUYING_POINT.entry;
        assert!(ratio.conditions.contains(&SHARE_BASIS_DATE_NOT_A_DATE));
        assert!(!point.conditions.contains(&SHARE_BASIS_DATE_NOT_A_DATE));
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| {
                derivation.entry.name == PRICE_TO_GRAHAM_EARNINGS_BUYING_POINT.entry.name
            })
            .count();
        assert_eq!(named, 1);
    }
}
