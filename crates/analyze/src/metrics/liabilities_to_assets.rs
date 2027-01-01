//! Liabilities to assets: total liabilities as a fraction of total assets, at
//! one instant.
//!
//! Both are balances `canonical-concepts` v2 states at an instant and applies
//! to every kind, so the metric reads one row and no other period.
//!
//! No source opened for it defines it, and the form is
//! `docs/adr/which-criteria-the-default-composite-weighs.md`'s reasoning.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Sentence, Told};

// C, here and below, is "In plain words" of
// `docs/adr/which-criteria-the-default-composite-weighs.md`.

/// The day an example over one day's balances is worked at.
pub(super) const INVENTED_DAY: Dated = Dated::At("2024-12-31");

/// Follows from the definition: which period a figure stated at an instant
/// reads.
pub(super) const ONE_DAY: Piece = Piece::Shared(&[
    Piece::Said("It is a picture of one day, the last of the company's year or "),
    Piece::Term {
        words: "quarter",
        of: Term::Quarter,
    },
    Piece::Said(", so a change that came and went before that day is not seen."),
]);

/// Total assets are zero, and no fraction of zero is defined.
pub(super) const ZERO_TOTAL_ASSETS: &str = "zero_total_assets";

pub(super) const ZERO_TOTAL_ASSETS_SAID: Sentence = Sentence {
    name: ZERO_TOTAL_ASSETS,
    carries: &[],
    // Follows from the definition: for which company a figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Total assets",
            of: Term::TotalAssets,
        },
        Piece::Said(" are zero, so there is nothing to measure against."),
    ]),
    // The same, said so as to hold for each of Altman's ratios and for his
    // score, which is made of several.
    account: Some(Part::Written(&[
        Piece::Term {
            words: "Total assets",
            of: Term::TotalAssets,
        },
        Piece::Said(
            " are everything the company owns. This figure, or a part of it, is measured against \
             them, and nothing can be divided by zero.",
        ),
    ])),
};

pub(super) const LIABILITIES_TO_ASSETS: Derivation = Derivation {
    entry: Entry {
        name: "liabilities_to_assets",
        meaning: "Total liabilities over total assets at the period's end: the fraction of \
                  what the business holds that is owed to others.",
        meaning_terms: &[Term::TotalLiabilities, Term::TotalAssets, Term::PeriodEnd],
        // C, the measure's heading.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Liabilities",
                of: Term::TotalLiabilities,
            },
            Piece::Said(" to "),
            Piece::Term {
                words: "assets",
                of: Term::TotalAssets,
            },
        ]),
        // C, "Liabilities to assets", its worked case with it.
        measures: Part::Written(&[
            Piece::Said("For each dollar the company owns, how much it owes: to "),
            Piece::Term {
                words: "lenders",
                of: Term::Lender,
            },
            Piece::Said(", suppliers, staff and tax authorities. "),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company owns $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::TotalAssets,
                        at: INVENTED_DAY,
                        amount: "1000",
                    }),
                    Told::Said(" and owes $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::TotalLiabilities,
                        at: INVENTED_DAY,
                        amount: "450",
                    }),
                    Told::Said(", so the figure is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_DAY,
            }),
        ]),
        // C, "Liabilities to assets".
        high: Part::Written(&[Piece::Said("Above 1, the company owes more than it owns.")]),
        // C, "What the default list shows", "Liabilities to assets" and "What
        // the list does not tell you".
        low: Part::Written(&[Piece::Said(
            "In the tool's default ranking, lower is better. That is how the ranking counts this \
             figure, and it is not advice to buy or sell. A lower figure leaves more of what the \
             company owns to its owners, and more room to get through a bad year.",
        )]),
        misleads: Part::Written(&[
            // C, "Who is not on the list", its first item, said of this
            // measure alone.
            Piece::Said("Most of what a "),
            Piece::Term {
                words: "bank",
                of: Term::Bank,
            },
            Piece::Said(" owes is its customers' "),
            Piece::Term {
                words: "deposits",
                of: Term::Deposits,
            },
            Piece::Said(", which is how a bank is funded. Comparing banks, "),
            Piece::Term {
                words: "insurers",
                of: Term::Insurer,
            },
            Piece::Said(", property trusts ("),
            Piece::Term {
                words: "REITs",
                of: Term::Reit,
            },
            Piece::Said(") and "),
            Piece::Term {
                words: "investment funds",
                of: Term::InvestmentCompany,
            },
            Piece::Said(" with shops and factories on this figure would mislead. "),
            // Follows from the definition: what the figure leaves out.
            Piece::Said(
                "It counts everything owed alike. It does not say how much of it was borrowed, or \
                 when it has to be paid. ",
            ),
            // C's record, "Debt, and a payout read zero by silence": "a filer
            // that does not tag that total is listed apart".
            Piece::Said("Where a company's "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(
                " give no total of what it owes, the tool does not add one up, and there is no \
                 figure. ",
            ),
            ONE_DAY,
        ]),
        // C's record, "The reason for each criterion and its direction": "The
        // measure is this record's reasoning".
        source: Part::Written(&[
            Piece::Said(
                "No source opened for this figure defines it. The CFA Institute's list of \
                 financial ratios, where ",
            ),
            Piece::Term {
                words: "debt to equity",
                of: Term::DebtToEquity,
            },
            Piece::Said(" and the "),
            Piece::Term {
                words: "current ratio",
                of: Term::CurrentRatio,
            },
            Piece::Said(" come from, does not have it. The form is the tool's own."),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Instant,
        inputs: &[Concept::TotalLiabilities, Concept::TotalAssets],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_TOTAL_ASSETS],
    },
    readings: &[None, None],
    derived: liabilities_to_assets,
};

fn liabilities_to_assets(computing: &Computing) -> Result<Number, Reasons> {
    let [total_liabilities, total_assets] = read(computing, &LIABILITIES_TO_ASSETS)?;
    in_one_currency(&[&read_at(computing, &LIABILITIES_TO_ASSETS)])?;
    total_liabilities
        .divided(&total_assets)
        .ok_or_else(|| declined(ZERO_TOTAL_ASSETS))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::LIABILITIES_TO_ASSETS;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &LIABILITIES_TO_ASSETS.entry;
        assert_eq!(entry.name, "liabilities_to_assets");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Instant);
        assert_eq!(
            entry.inputs,
            [Concept::TotalLiabilities, Concept::TotalAssets]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_total_assets",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &LIABILITIES_TO_ASSETS.entry;
        let used = [
            ("Total liabilities", Term::TotalLiabilities),
            ("total assets", Term::TotalAssets),
            ("period's end", Term::PeriodEnd),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
