//! The unadjusted close at the valuation date over Graham's working capital
//! buying point at an instant. Its form, its instant and its conditions are
//! `docs/adr/graham-simple-criteria.md`'s, under the method version. It
//! carries no threshold: the 1 a screen compares it with is M6's.
//!
//! It is built on [`GRAHAM_WORKING_CAPITAL_BUYING_POINT`]: it reads the
//! point's three balances as the point reads them, and its divisor is the
//! point [`buying_point`] forms, with the point's reasons where there is none.
//! So two-thirds enters in one place, the point's file.
//!
//! It asks what `price_to_common_book` asks, in that order: the three
//! balances and the price read side by side, neither stopping the other,
//! then the close, then the point's conditions. So the point's conditions are
//! asked only where all four reads gave numbers, and a negative working
//! capital beside no price, or beside a close of zero, gives the price read's
//! reason or `non_positive_close` alone. E is the instant's date.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;

use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::graham_working_capital_buying_point::{
    GRAHAM_WORKING_CAPITAL_BUYING_POINT, INVENTED_CURRENT_ASSETS, INVENTED_CURRENT_LIABILITIES,
    INVENTED_INSTANT, INVENTED_SHARES_OUTSTANDING, NEGATIVE_WORKING_CAPITAL, ZERO_WORKING_CAPITAL,
    buying_point,
};
use super::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::constants::graham::GRAHAM_WORKING_CAPITAL_RULE_CITED;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Told};

pub(super) const PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT: Derivation = Derivation {
    entry: Entry {
        name: "price_to_graham_working_capital_buying_point",
        meaning: "The unadjusted close at the valuation date over Graham's working capital \
                  buying point at an instant. At 1 or below, the price is at or under the point.",
        meaning_terms: &[
            Term::UnadjustedClose,
            Term::ValuationDate,
            Term::GrahamWorkingCapitalBuyingPoint,
            Term::Instant,
        ],
        // The record, "The catalogue entries' meanings", the close said as G
        // says it.
        plain_name: Part::Written(&[
            Piece::Said("Price over "),
            Piece::Term {
                words: "Graham's working capital buying point",
                of: Term::GrahamWorkingCapitalBuyingPoint,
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
                words: "Graham's working capital buying point",
                of: Term::GrahamWorkingCapitalBuyingPoint,
            },
            Piece::Said(". Graham's own case was "),
            // G, "Measures": page 38's case in the source's own words, then
            // worked over invented amounts that make the same case.
            Piece::Quoted {
                words: "a stock with $50 working capital sells at $32",
                cited: GRAHAM_WORKING_CAPITAL_RULE_CITED,
            },
            Piece::Beside(&[Term::Stock, Term::WorkingCapital]),
            Piece::Said(". "),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented "),
                    Told::Term {
                        words: "filer",
                        of: Term::Filer,
                    },
                    Told::Said(" in that position, with "),
                    Told::Term {
                        words: "current assets",
                        of: Term::CurrentAssets,
                    },
                    Told::Said(" of $"),
                    Told::Shown(INVENTED_CURRENT_ASSETS),
                    Told::Said(", "),
                    Told::Term {
                        words: "current liabilities",
                        of: Term::CurrentLiabilities,
                    },
                    Told::Said(" of $"),
                    Told::Shown(INVENTED_CURRENT_LIABILITIES),
                    Told::Said(" and "),
                    Told::Shown(INVENTED_SHARES_OUTSTANDING),
                    Told::Said(" "),
                    Told::Term {
                        words: "shares",
                        of: Term::Share,
                    },
                    Told::Said(" at a price of $"),
                    Told::Shown(Invented::Close {
                        asked: "2025-06-30",
                        traded: "2025-06-30",
                        close: "32",
                    }),
                    Told::Said(", gives "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[Invented::Close {
                    asked: "2024-12-31",
                    traded: "2024-12-31",
                    close: "31",
                }],
                at: INVENTED_INSTANT,
            }),
        ]),
        // G, "High and low", its second sentence.
        high: Part::Written(&[
            Piece::Said("Most "),
            Piece::Term {
                words: "filers",
                of: Term::Filer,
            },
            Piece::Said(" are far above Graham's buying point, and a high figure does not mean "),
            Piece::Term {
                words: "overpriced",
                of: Term::Overpriced,
            },
            Piece::Said(": a business whose value is in its "),
            Piece::Term {
                words: "plant",
                of: Term::Plant,
            },
            Piece::Said(", brands or people holds little "),
            Piece::Term {
                words: "working capital",
                of: Term::WorkingCapital,
            },
            Piece::Said("."),
        ]),
        // G, "High and low", its first sentence.
        low: Part::Written(&[Piece::Said(
            "1 or below is at or under Graham's buying point.",
        )]),
        misleads: Part::Written(&[
            // G, "Misleads".
            Piece::Said("As "),
            Piece::Term {
                words: "Graham's working capital buying point",
                of: Term::GrahamWorkingCapitalBuyingPoint,
            },
            Piece::Said(" does. Graham's claim was for "),
            Piece::Quoted {
                words: "30 companies of that sort",
                cited: GRAHAM_WORKING_CAPITAL_RULE_CITED,
            },
            Piece::Said(", together: "),
            Piece::Quoted {
                words: "a dependable indication of group undervaluation",
                cited: GRAHAM_WORKING_CAPITAL_RULE_CITED,
            },
            Piece::Beside(&[Term::Undervaluation]),
            Piece::Said(". One "),
            Piece::Term {
                words: "stock",
                of: Term::Stock,
            },
            Piece::Said(
                " this cheap may be cheap for a reason the figure cannot see; the claim is about \
                 that many bought together.",
            ),
        ]),
        // The point's: the ratio is the same rule's.
        source: GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry.source,
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Instant,
        inputs: GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry.inputs,
        conditions: &[
            NON_POSITIVE_CLOSE,
            NON_POSITIVE_SHARES_OUTSTANDING,
            ZERO_WORKING_CAPITAL,
            NEGATIVE_WORKING_CAPITAL,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: GRAHAM_WORKING_CAPITAL_BUYING_POINT.readings,
    derived: price_to_graham_working_capital_buying_point,
};

/// The three balances and the price read side by side, then the close, then
/// the point and the one division.
fn price_to_graham_working_capital_buying_point(computing: &Computing) -> Result<Number, Reasons> {
    let ([shares_outstanding, current_assets, current_liabilities], close) = beside_the_close(
        read(computing, &GRAHAM_WORKING_CAPITAL_BUYING_POINT),
        computing.close_at_valuation_date_beside(&read_at(
            computing,
            &GRAHAM_WORKING_CAPITAL_BUYING_POINT,
        )),
    )?;
    if close.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_CLOSE));
    }
    let point = buying_point(&shares_outstanding, &current_assets, &current_liabilities)?;
    Ok(close.divided(&point).expect("the point is above zero"))
}

#[cfg(test)]
mod tests {
    use super::PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::graham_working_capital_buying_point::GRAHAM_WORKING_CAPITAL_BUYING_POINT;
    use crate::metrics::reading::currency::NOT_IN_ONE_CURRENCY;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::{DERIVATIONS, Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry;
        assert_eq!(entry.name, "price_to_graham_working_capital_buying_point");
        assert_eq!(
            entry.meaning,
            "The unadjusted close at the valuation date over Graham's working capital buying \
             point at an instant. At 1 or below, the price is at or under the point."
        );
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Instant);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "non_positive_close",
                "non_positive_shares_outstanding",
                "zero_working_capital",
                "negative_working_capital",
                "share_basis_date_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// The close first, then the point's conditions in the point's order,
    /// then the share-basis rule's. The one-currency rule is the point's
    /// alone: beside an answered close both balances already hold its code.
    #[test]
    fn its_conditions_hold_the_points_in_the_points_order() {
        let ratio = PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT
            .entry
            .conditions;
        let point: Vec<&str> = GRAHAM_WORKING_CAPITAL_BUYING_POINT
            .entry
            .conditions
            .iter()
            .copied()
            .filter(|condition| *condition != NOT_IN_ONE_CURRENCY)
            .collect();
        assert_eq!(ratio[1..=point.len()], point);
        assert!(!ratio.contains(&NOT_IN_ONE_CURRENCY));
    }

    #[test]
    fn its_inputs_and_readings_are_the_points() {
        let ratio = &PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT;
        let point = &GRAHAM_WORKING_CAPITAL_BUYING_POINT;
        assert_eq!(ratio.entry.inputs, point.entry.inputs);
        assert_eq!(ratio.readings, point.readings);
    }

    #[test]
    fn only_the_ratio_asks_the_share_basis_rule() {
        let ratio = &PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry;
        let point = &GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry;
        assert!(ratio.conditions.contains(&SHARE_BASIS_DATE_NOT_A_DATE));
        assert!(!point.conditions.contains(&SHARE_BASIS_DATE_NOT_A_DATE));
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| {
                derivation.entry.name == PRICE_TO_GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry.name
            })
            .count();
        assert_eq!(named, 1);
    }
}
