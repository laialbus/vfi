//! Altman's third ratio: operating income over a year as a fraction of total
//! assets at the instant the year closes at. The ratio is formed in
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
    ONE_AUTHORS_METHOD, ebit_to_total_assets, over_a_year,
};
use super::liabilities_to_assets::ZERO_TOTAL_ASSETS;
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::constants::altman::ALTMAN_FUNCTION_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Told};

/// The year the example is worked over, and the instant it closes at.
const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");
const INVENTED_CLOSE: Dated = Dated::At("2024-12-31");

pub(super) const ALTMAN_EBIT_TO_TOTAL_ASSETS: Derivation = Derivation {
    entry: Entry {
        name: "altman_ebit_to_total_assets",
        meaning: "Altman's third ratio, as a fraction of one: operating income for the year, \
                  which is earnings before interest and tax, over total assets at the instant \
                  the year closes at.",
        meaning_terms: &[
            Term::FractionOfOne,
            Term::OperatingIncome,
            Term::EarningsBeforeInterestAndTax,
            Term::TotalAssets,
            Term::Instant,
        ],
        // The copy's page 9, X3.
        plain_name: Part::Written(&[
            Piece::Said("Altman's "),
            Piece::Term {
                words: "earnings before interest and taxes",
                of: Term::EarningsBeforeInterestAndTax,
            },
            Piece::Said(" to "),
            Piece::Term {
                words: "total assets",
                of: Term::TotalAssets,
            },
        ]),
        measures: Part::Written(&[
            // The copy's page 9, X3, and `canonical-concepts` on operating
            // income.
            Piece::Said("What a company earned in the year from running its business, before "),
            Piece::Term {
                words: "interest",
                of: Term::InterestExpense,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "taxes",
                of: Term::IncomeTaxExpense,
            },
            Piece::Said(
                ", compared with everything it owns at the end of that year. It is below 0 when \
                 running the business made a ",
            ),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(". "),
            // The copy's page 9, "The final discriminant function".
            Piece::Said("It is one of the ratios in "),
            Piece::Term {
                words: "Altman's Z-score",
                of: Term::AltmanZScore,
            },
            Piece::Said(". "),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company with an "),
                    Told::Term {
                        words: "operating income",
                        of: Term::OperatingIncome,
                    },
                    Told::Said(" of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::OperatingIncome,
                        at: INVENTED_YEAR,
                        amount: "120",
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
            // Follows from the definition: what the figure leaves out.
            Piece::Said("It leaves out "),
            Piece::Term {
                words: "interest",
                of: Term::InterestExpense,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "taxes",
                of: Term::IncomeTaxExpense,
            },
            Piece::Said(", so a company with a figure above 0 can still make a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(". "),
            // The record, "What no check can see", on operating income.
            Piece::Said(
                "The income is read as the company presents it, so an impairment charged in the \
                 year is inside it. ",
            ),
            FITTED_ON_MANUFACTURERS,
            // Follows from the definition: which period it reads, and for
            // which company it is blank.
            Piece::Said("It reads one year alone. There is no figure for a company whose "),
            Piece::Term {
                words: "total assets",
                of: Term::TotalAssets,
            },
            Piece::Said(" are zero or less, or for "),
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
            Piece::Said(", for which the tool reads no "),
            Piece::Term {
                words: "operating income",
                of: Term::OperatingIncome,
            },
            Piece::Said("."),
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
                words: "earnings before interest and taxes/total assets",
                cited: ALTMAN_FUNCTION_CITED,
            },
            Piece::Beside(&[Term::EarningsBeforeInterestAndTax, Term::TotalAssets]),
            ONE_AUTHORS_METHOD,
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::OperatingIncome, Concept::TotalAssets],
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
    readings: &[None, Some(Reading::Closing)],
    derived: altman_ebit_to_total_assets,
};

fn altman_ebit_to_total_assets(computing: &Computing) -> Result<Number, Reasons> {
    let [operating_income, total_assets] = over_a_year(computing, &ALTMAN_EBIT_TO_TOTAL_ASSETS)?;
    in_one_currency(&[&read_at(computing, &ALTMAN_EBIT_TO_TOTAL_ASSETS)])?;
    ebit_to_total_assets(&operating_income, &total_assets)
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::ALTMAN_EBIT_TO_TOTAL_ASSETS;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &ALTMAN_EBIT_TO_TOTAL_ASSETS.entry;
        assert_eq!(entry.name, "altman_ebit_to_total_assets");
        assert!(!entry.name.contains("common"));
        assert!(!entry.name.contains("per_share"));
        assert_eq!(
            entry.meaning,
            "Altman's third ratio, as a fraction of one: operating income for the year, which \
             is earnings before interest and tax, over total assets at the instant the year \
             closes at."
        );
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [Concept::OperatingIncome, Concept::TotalAssets]
        );
        assert_eq!(
            ALTMAN_EBIT_TO_TOTAL_ASSETS.readings,
            [None, Some(Reading::Closing)]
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
        let entry = &ALTMAN_EBIT_TO_TOTAL_ASSETS.entry;
        let used = [
            ("a fraction of one", Term::FractionOfOne),
            ("operating income", Term::OperatingIncome),
            (
                "earnings before interest and tax",
                Term::EarningsBeforeInterestAndTax,
            ),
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
