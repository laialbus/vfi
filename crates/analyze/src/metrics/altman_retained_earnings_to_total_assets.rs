//! Altman's second ratio: retained earnings as a fraction of total assets,
//! each balance at the instant a year closes at. The ratio is formed in
//! `altman.rs`, which cites its source, and is stated over a year as
//! `docs/adr/altman-z-score.md` fixes it.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::altman::{
    FITTED_ON_MANUFACTURERS, HIGH_NOT_KNOWN, LOW_NOT_KNOWN, NEGATIVE_TOTAL_ASSETS,
    ONE_AUTHORS_METHOD, over_a_year, retained_earnings_to_total_assets,
};
use super::liabilities_to_assets::ZERO_TOTAL_ASSETS;
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::constants::altman::{ALTMAN_FUNCTION_CITED, ALTMAN_RETAINED_EARNINGS_CITED};
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Told};

/// The year the example is worked over, and the instant it closes at.
const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");
const INVENTED_CLOSE: Dated = Dated::At("2024-12-31");

pub(super) const ALTMAN_RETAINED_EARNINGS_TO_TOTAL_ASSETS: Derivation = Derivation {
    entry: Entry {
        name: "altman_retained_earnings_to_total_assets",
        meaning: "Altman's second ratio, as a fraction of one: retained earnings over total \
                  assets, each at the instant the year closes at.",
        meaning_terms: &[
            Term::FractionOfOne,
            Term::RetainedEarnings,
            Term::TotalAssets,
            Term::Instant,
        ],
        // The copy's page 9, X2.
        plain_name: Part::Written(&[
            Piece::Said("Altman's "),
            Piece::Term {
                words: "retained earnings",
                of: Term::RetainedEarnings,
            },
            Piece::Said(" to "),
            Piece::Term {
                words: "total assets",
                of: Term::TotalAssets,
            },
        ]),
        measures: Part::Written(&[
            // The copy's page 10, "the total amount of reinvested earnings
            // and/or losses of a firm over its entire life", and
            // `canonical-concepts` on what is retained.
            Piece::Said("How the "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(
                " a company has kept over its whole life, and not paid out, compares with \
                 everything it owns. It is below 0 when its ",
            ),
            Piece::Term {
                words: "losses",
                of: Term::Loss,
            },
            Piece::Said(" over the years are more than its profits. "),
            // The copy's page 9, "The final discriminant function".
            Piece::Said("It is one of the ratios in "),
            Piece::Term {
                words: "Altman's Z-score",
                of: Term::AltmanZScore,
            },
            Piece::Said(". "),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company with "),
                    Told::Term {
                        words: "retained earnings",
                        of: Term::RetainedEarnings,
                    },
                    Told::Said(" of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::RetainedEarnings,
                        at: INVENTED_CLOSE,
                        amount: "300",
                    }),
                    Told::Said(" and "),
                    Told::Term {
                        words: "total assets",
                        of: Term::TotalAssets,
                    },
                    Told::Said(" of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::TotalAssets,
                        at: INVENTED_CLOSE,
                        amount: "1000",
                    }),
                    Told::Said(" has a figure of "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        high: HIGH_NOT_KNOWN,
        low: LOW_NOT_KNOWN,
        misleads: Part::Written(&[
            // The copy's page 10.
            Piece::Said("Altman warns that the "),
            Piece::Term {
                words: "retained earnings",
                of: Term::RetainedEarnings,
            },
            Piece::Said(" a company reports are open to "),
            Piece::Quoted {
                words: "\"manipulation\" via corporate quasi-reorganizations and stock dividend \
                        declarations",
                cited: ALTMAN_RETAINED_EARNINGS_CITED,
            },
            Piece::Beside(&[Term::Stock, Term::Dividend, Term::Declared]),
            Piece::Said(", and the tool corrects for neither. "),
            FITTED_ON_MANUFACTURERS,
            // The record, "By kind".
            Piece::Said("It is worked out for "),
            Piece::Term {
                words: "banks",
                of: Term::Bank,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "insurers",
                of: Term::Insurer,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "investment companies",
                of: Term::InvestmentCompany,
            },
            Piece::Said(" too, and the tool cannot say whether it means the same for them. "),
            // Follows from the definition: which period it reads, and for
            // which company it is blank.
            Piece::Said(
                "It is a picture of one day, the last of the company's year. There is no figure \
                 for a company whose ",
            ),
            Piece::Term {
                words: "total assets",
                of: Term::TotalAssets,
            },
            Piece::Said(" are zero or less."),
        ]),
        source: Part::Written(&[
            // The copy's page 9.
            Piece::Said("Altman's own later paper on his "),
            Piece::Term {
                words: "Z-score",
                of: Term::AltmanZScore,
            },
            Piece::Said(", which has it as "),
            Piece::Quoted {
                words: "retained earnings/total assets",
                cited: ALTMAN_FUNCTION_CITED,
            },
            Piece::Beside(&[Term::RetainedEarnings, Term::TotalAssets]),
            ONE_AUTHORS_METHOD,
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::RetainedEarnings, Concept::TotalAssets],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            ZERO_TOTAL_ASSETS,
            NEGATIVE_TOTAL_ASSETS,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
        ],
    },
    readings: &[Some(Reading::Closing), Some(Reading::Closing)],
    derived: altman_retained_earnings_to_total_assets,
};

fn altman_retained_earnings_to_total_assets(computing: &Computing) -> Result<Number, Reasons> {
    let [retained_earnings, total_assets] =
        over_a_year(computing, &ALTMAN_RETAINED_EARNINGS_TO_TOTAL_ASSETS)?;
    in_one_currency(&[&read_at(
        computing,
        &ALTMAN_RETAINED_EARNINGS_TO_TOTAL_ASSETS,
    )])?;
    retained_earnings_to_total_assets(&retained_earnings, &total_assets)
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::ALTMAN_RETAINED_EARNINGS_TO_TOTAL_ASSETS;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &ALTMAN_RETAINED_EARNINGS_TO_TOTAL_ASSETS.entry;
        assert_eq!(entry.name, "altman_retained_earnings_to_total_assets");
        assert!(!entry.name.contains("common"));
        assert!(!entry.name.contains("per_share"));
        assert_eq!(
            entry.meaning,
            "Altman's second ratio, as a fraction of one: retained earnings over total assets, \
             each at the instant the year closes at."
        );
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [Concept::RetainedEarnings, Concept::TotalAssets]
        );
        assert_eq!(
            ALTMAN_RETAINED_EARNINGS_TO_TOTAL_ASSETS.readings,
            [Some(Reading::Closing), Some(Reading::Closing)]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_total_assets",
                "negative_total_assets",
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &ALTMAN_RETAINED_EARNINGS_TO_TOTAL_ASSETS.entry;
        let used = [
            ("a fraction of one", Term::FractionOfOne),
            ("retained earnings", Term::RetainedEarnings),
            ("total assets", Term::TotalAssets),
            ("instant", Term::Instant),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
