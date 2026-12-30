//! Graham's working capital buying point: two-thirds of working capital, per
//! common share outstanding, at one instant. Its form, its instant, its
//! conditions and its reading of working capital are
//! `docs/adr/graham-simple-criteria.md`'s, under the method version, and its
//! constants are `constants/graham.rs`'s.
//!
//! Working capital is the term [`super::working_capital`] forms, current
//! assets less current liabilities, and no subtraction is written here. The
//! record's copy says "working capital" and subtracts no other liability, so
//! none is read: not long-term debt, and not the preferred claim.
//!
//! It is stated at an instant and reads three balances at its own row and at
//! no other, as `price_to_common_book` does, so it is computed at every
//! instant the history holds, a quarter's balance sheet date included. It
//! reads no price and no setting, so it asks no share-basis rule. Every step
//! is exact, so nothing rounds until the figure is written.
//!
//! Its one group, the two balances, since the count has no currency, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::working_capital::working_capital;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::constants::graham::{
    GRAHAM_WORKING_CAPITAL_DENOMINATOR, GRAHAM_WORKING_CAPITAL_NUMERATOR,
    GRAHAM_WORKING_CAPITAL_RULE_CITED,
};
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Sentence, Stated, Told};

/// The instant an example of the working capital pair is worked at.
pub(super) const INVENTED_INSTANT: Dated = Dated::At("2024-12-31");

/// What an example of the working capital pair invents of a balance sheet:
/// working capital of 50 a share, as the source's own case has it.
pub(super) const INVENTED_CURRENT_ASSETS: Invented = Invented::Amount {
    of: Concept::CurrentAssets,
    at: INVENTED_INSTANT,
    amount: "900",
};

pub(super) const INVENTED_CURRENT_LIABILITIES: Invented = Invented::Amount {
    of: Concept::CurrentLiabilities,
    at: INVENTED_INSTANT,
    amount: "400",
};

pub(super) const INVENTED_SHARES_OUTSTANDING: Invented = Invented::Amount {
    of: Concept::SharesOutstanding,
    at: INVENTED_INSTANT,
    amount: "10",
};

/// Working capital is zero. A buying point of zero is a price no seller
/// takes.
pub(super) const ZERO_WORKING_CAPITAL: &str = "zero_working_capital";

pub(super) const ZERO_WORKING_CAPITAL_SAID: Sentence = Sentence {
    name: ZERO_WORKING_CAPITAL,
    carries: &[],
    // Follows from the definition: for which filer the figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Current assets",
            of: Term::CurrentAssets,
        },
        Piece::Said(" equal "),
        Piece::Term {
            words: "current liabilities",
            of: Term::CurrentLiabilities,
        },
        Piece::Said(", so "),
        Piece::Term {
            words: "working capital",
            of: Term::WorkingCapital,
        },
        Piece::Said(" is zero."),
    ]),
    // The record, "Conditions, periods and the share-basis rule".
    account: Some(Part::Written(&[Piece::Said(
        "A buying point of zero is a price no seller takes.",
    )])),
};

/// Working capital is below zero. A buying point below zero is a price no
/// seller takes, and a close over it is a negative ratio, which would sort
/// below every real one, so a screen for low ratios would pass the filer
/// whose current liabilities exceed its current assets by most.
pub(super) const NEGATIVE_WORKING_CAPITAL: &str = "negative_working_capital";

pub(super) const NEGATIVE_WORKING_CAPITAL_SAID: Sentence = Sentence {
    name: NEGATIVE_WORKING_CAPITAL,
    carries: &[],
    // Follows from the definition: for which filer the figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Current liabilities",
            of: Term::CurrentLiabilities,
        },
        Piece::Said(" exceed "),
        Piece::Term {
            words: "current assets",
            of: Term::CurrentAssets,
        },
        Piece::Said(", so "),
        Piece::Term {
            words: "working capital",
            of: Term::WorkingCapital,
        },
        Piece::Said(" is below zero."),
    ]),
    // The record, "Conditions, periods and the share-basis rule", the close
    // said as G says it.
    account: Some(Part::Written(&[
        Piece::Said(
            "A buying point below zero is a price no seller takes. A price over a negative point \
             is a negative ratio, which would sort below every real one, so a ",
        ),
        Piece::Term {
            words: "screen",
            of: Term::Screen,
        },
        Piece::Said(" for low ratios would pass the "),
        Piece::Term {
            words: "filer",
            of: Term::Filer,
        },
        Piece::Said(" whose "),
        Piece::Term {
            words: "current liabilities",
            of: Term::CurrentLiabilities,
        },
        Piece::Said(" exceed its "),
        Piece::Term {
            words: "current assets",
            of: Term::CurrentAssets,
        },
        Piece::Said(" by most."),
    ])),
};

pub(super) const GRAHAM_WORKING_CAPITAL_BUYING_POINT: Derivation = Derivation {
    entry: Entry {
        name: "graham_working_capital_buying_point",
        meaning: "Graham's working capital buying point: two-thirds of current assets less \
                  current liabilities, per common share outstanding, at one instant. No other \
                  liability is subtracted.",
        meaning_terms: &[
            Term::WorkingCapital,
            Term::CurrentAssets,
            Term::CurrentLiabilities,
            Term::Common,
            Term::SharesOutstanding,
            Term::Instant,
            Term::TotalLiabilities,
        ],
        // The record, "The catalogue entries' meanings".
        plain_name: Part::Written(&[
            Piece::Said("Graham's "),
            Piece::Term {
                words: "working capital",
                of: Term::WorkingCapital,
            },
            Piece::Said(" buying point"),
        ]),
        measures: Part::Written(&[
            // G, "Measures".
            Piece::Constant(Stated::Decimal(GRAHAM_WORKING_CAPITAL_NUMERATOR)),
            Piece::Said("/"),
            Piece::Constant(Stated::Decimal(GRAHAM_WORKING_CAPITAL_DENOMINATOR)),
            Piece::Said(" of what the "),
            Piece::Term {
                words: "filer",
                of: Term::Filer,
            },
            Piece::Said(" would have left "),
            Piece::Term {
                words: "per share",
                of: Term::Share,
            },
            Piece::Said(" if its "),
            Piece::Term {
                words: "current assets",
                of: Term::CurrentAssets,
            },
            Piece::Said(" became cash and paid its "),
            Piece::Term {
                words: "current liabilities",
                of: Term::CurrentLiabilities,
            },
            Piece::Said(". "),
            // G, "Measures": its worked case, given over what the figure
            // reads and worked.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented filer with current assets of $"),
                    Told::Shown(INVENTED_CURRENT_ASSETS),
                    Told::Said(", current liabilities of $"),
                    Told::Shown(INVENTED_CURRENT_LIABILITIES),
                    Told::Said(" and "),
                    Told::Shown(INVENTED_SHARES_OUTSTANDING),
                    Told::Said(" shares has a buying point of $"),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_INSTANT,
            }),
        ]),
        // G, "High and low", its first sentence.
        high: Part::Written(&[
            Piece::Said("Higher means more "),
            Piece::Term {
                words: "current assets",
                of: Term::CurrentAssets,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "per share",
                of: Term::Share,
            },
            Piece::Said(" beyond what is due within a year."),
        ]),
        // G, "High and low", its second sentence.
        low: Part::Written(&[
            Piece::Term {
                words: "Per share",
                of: Term::Share,
            },
            Piece::Said(", so it compares only with the "),
            Piece::Term {
                words: "filer",
                of: Term::Filer,
            },
            Piece::Said("'s own price."),
        ]),
        // G, "Misleads".
        misleads: Part::Written(&[
            Piece::Term {
                words: "Long-term debt",
                of: Term::LongTermDebt,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "preferred stock",
                of: Term::PreferredStock,
            },
            Piece::Said(" are not subtracted, so a "),
            Piece::Term {
                words: "filer",
                of: Term::Filer,
            },
            Piece::Said(" whose "),
            Piece::Term {
                words: "lenders",
                of: Term::Lender,
            },
            Piece::Said(" are owed more than its "),
            Piece::Term {
                words: "working capital",
                of: Term::WorkingCapital,
            },
            Piece::Said(" can show a high point. "),
            Piece::Term {
                words: "Current assets",
                of: Term::CurrentAssets,
            },
            Piece::Said(" are "),
            Piece::Term {
                words: "at book",
                of: Term::AtBook,
            },
            Piece::Said(": "),
            Piece::Term {
                words: "inventory",
                of: Term::Inventory,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "receivables",
                of: Term::Receivables,
            },
            Piece::Said(" may fetch less. A "),
            Piece::Term {
                words: "quarter",
                of: Term::Quarter,
            },
            Piece::Said("'s "),
            Piece::Term {
                words: "balance sheet",
                of: Term::BalanceSheet,
            },
            Piece::Said(" can differ from the year's, with seasonal inventory. A filer "),
            Piece::Term {
                words: "losing money",
                of: Term::Loss,
            },
            Piece::Said(" spends its working capital down. There is no figure for "),
            Piece::Term {
                words: "banks",
                of: Term::Bank,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "insurers",
                of: Term::Insurer,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "investment companies",
                of: Term::InvestmentCompany,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "REITs",
                of: Term::Reit,
            },
            Piece::Said(", for which the tool reads no "),
            Piece::Term {
                words: "current subtotals",
                of: Term::CurrentSubtotals,
            },
            Piece::Said("."),
        ]),
        // The constants' own citation, cited as they name the origin.
        source: Part::Written(&[
            Piece::Quoted {
                words: "if you buy stocks at two-thirds of the working capital value",
                cited: GRAHAM_WORKING_CAPITAL_RULE_CITED,
            },
            Piece::Beside(&[Term::Stock, Term::WorkingCapital]),
        ]),
        unit: Unit::CurrencyPerShare,
        read_as: None,
        stated_at: Shape::Instant,
        inputs: &[
            Concept::SharesOutstanding,
            Concept::CurrentAssets,
            Concept::CurrentLiabilities,
        ],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            NON_POSITIVE_SHARES_OUTSTANDING,
            ZERO_WORKING_CAPITAL,
            NEGATIVE_WORKING_CAPITAL,
        ],
    },
    readings: &[None, None, None],
    derived: graham_working_capital_buying_point,
};

/// The three reads, then the one-currency rule over the two balances, then
/// the point. The count has no currency, so the rule asks nothing of it.
fn graham_working_capital_buying_point(computing: &Computing) -> Result<Number, Reasons> {
    let [shares_outstanding, current_assets, current_liabilities] =
        read(computing, &GRAHAM_WORKING_CAPITAL_BUYING_POINT)?;
    in_one_currency(&[&read_at(computing, &GRAHAM_WORKING_CAPITAL_BUYING_POINT)])?;
    buying_point(&shares_outstanding, &current_assets, &current_liabilities)
}

/// The point over the three balances as read at one instant; or the first of
/// the entry's conditions after the one-currency rule that holds, in its
/// order. The ratio over the point reaches the point through this, and does
/// not ask the rule.
pub(super) fn buying_point(
    shares_outstanding: &Number,
    current_assets: &Number,
    current_liabilities: &Number,
) -> Result<Number, Reasons> {
    if shares_outstanding.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_SHARES_OUTSTANDING));
    }
    let working_capital = working_capital(current_assets, current_liabilities);
    match working_capital.sign() {
        Ordering::Equal => Err(declined(ZERO_WORKING_CAPITAL)),
        Ordering::Less => Err(declined(NEGATIVE_WORKING_CAPITAL)),
        Ordering::Greater => Ok(working_capital
            .times(&two_thirds())
            .divided(shares_outstanding)
            .expect("the count is above zero")),
    }
}

fn two_thirds() -> Number {
    let constant =
        |characters| Number::read(characters).expect("a constant is in the reading grammar");
    constant(GRAHAM_WORKING_CAPITAL_NUMERATOR)
        .divided(&constant(GRAHAM_WORKING_CAPITAL_DENOMINATOR))
        .expect("the denominator is not zero")
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{
        GRAHAM_WORKING_CAPITAL_BUYING_POINT, NEGATIVE_WORKING_CAPITAL, ZERO_WORKING_CAPITAL,
        two_thirds,
    };
    use crate::arithmetic::{INPUT_NOT_A_DECIMAL, Number};
    use crate::date::START_NOT_A_DATE;
    use crate::metrics::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
    use crate::metrics::reading::currency::NOT_IN_ONE_CURRENCY;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
    use crate::metrics::{DERIVATIONS, Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry;
        assert_eq!(entry.name, "graham_working_capital_buying_point");
        assert_eq!(
            entry.meaning,
            "Graham's working capital buying point: two-thirds of current assets less current \
             liabilities, per common share outstanding, at one instant. No other liability is \
             subtracted."
        );
        assert_eq!(entry.unit, Unit::CurrencyPerShare);
        assert_eq!(entry.stated_at, Shape::Instant);
        assert_eq!(
            entry.inputs,
            [
                Concept::SharesOutstanding,
                Concept::CurrentAssets,
                Concept::CurrentLiabilities
            ]
        );
        assert_eq!(
            GRAHAM_WORKING_CAPITAL_BUYING_POINT.readings,
            [None, None, None]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "non_positive_shares_outstanding",
                "zero_working_capital",
                "negative_working_capital",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    #[test]
    fn each_condition_it_reaches_is_listed_by_its_one_constant() {
        assert_eq!(
            GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry.conditions,
            [
                NOT_IN_ONE_CURRENCY,
                NON_POSITIVE_SHARES_OUTSTANDING,
                ZERO_WORKING_CAPITAL,
                NEGATIVE_WORKING_CAPITAL,
            ]
        );
    }

    #[test]
    fn it_reads_no_price_and_makes_no_year_test() {
        for condition in [
            SHARE_BASIS_DATE_NOT_A_DATE,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
        ] {
            assert!(
                !GRAHAM_WORKING_CAPITAL_BUYING_POINT
                    .entry
                    .conditions
                    .contains(&condition),
                "{condition}"
            );
        }
    }

    /// Three times two-thirds is two, which no rounded decimal of it gives.
    #[test]
    fn two_thirds_is_exact() {
        let number = |characters| Number::read(characters).expect("a decimal");
        assert_eq!(two_thirds().times(&number("3")), number("2"));
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| {
                derivation.entry.name == GRAHAM_WORKING_CAPITAL_BUYING_POINT.entry.name
            })
            .count();
        assert_eq!(named, 1);
    }
}
