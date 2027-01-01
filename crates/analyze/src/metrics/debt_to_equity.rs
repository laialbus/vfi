//! Debt to equity: the filer's borrowings, short and long together, as a
//! ratio to its shareholders' equity, at one instant.
//!
//! All three are balances `canonical-concepts` v2 states at an instant and
//! applies to every kind, so the metric reads one row and no other period.
//! The denominator is `shareholders_equity` as v2 carries it, preferred claim
//! included: the open-questions record forms common equity only for the
//! common-shareholder forms of return on equity, price/book and sustainable
//! growth. The two debts are summed as total debt in [`super::capital`].
//! Neither debt is a term that contributes nothing where it is absent, and a
//! negative equity is a value that gives a negative figure.
//!
//! Source: the item [`DEBT_TO_EQUITY_CITED`] names.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::capital::total_debt;
use super::liabilities_to_assets::{INVENTED_DAY, ONE_DAY};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::{read_at, reads};
use super::{Computing, Derivation, Entry, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::constants::financial_ratio_list::DEBT_TO_EQUITY_CITED;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Sentence, Told};

// R, here and below, is "In plain words" of
// `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`, and K
// the same section of
// `docs/adr/how-a-ranking-scores-and-orders-companies.md`.

/// Shareholders' equity is zero, and no ratio to zero is defined.
const ZERO_SHAREHOLDERS_EQUITY: &str = "zero_shareholders_equity";

pub(super) const ZERO_SHAREHOLDERS_EQUITY_SAID: Sentence = Sentence {
    name: ZERO_SHAREHOLDERS_EQUITY,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[Piece::Said(
        "The owners' stake was zero on the day this figure is for.",
    )]),
    // R, "What a return on equity is", and its record, under Alternatives: at
    // zero, "an undefined division".
    account: Some(Part::Written(&[
        Piece::Said("The owners' stake in a company is what it owns, less what it owes. "),
        Piece::Term {
            words: "Debt to equity",
            of: Term::DebtToEquity,
        },
        Piece::Said(
            " is what the company has borrowed for each dollar of that stake, and nothing can be \
             divided by zero.",
        ),
    ])),
};

pub(super) const DEBT_TO_EQUITY: Derivation = Derivation {
    entry: Entry {
        name: "debt_to_equity",
        meaning: "Short-term and long-term debt together over shareholders' equity at the \
                  period's end: the borrowing the business carries for each unit of its \
                  owners' claim.",
        meaning_terms: &[
            Term::ShortTermDebt,
            Term::LongTermDebt,
            Term::ShareholdersEquity,
            Term::PeriodEnd,
        ],
        // K, "Some figures read the wrong way".
        plain_name: Part::Written(&[Piece::Said("Debt to equity")]),
        measures: Part::Written(&[
            // R, "What a return on equity is".
            Piece::Term {
                words: "Equity",
                of: Term::Equity,
            },
            Piece::Said(" is the owners' stake in a company: what it owns, less what it owes. "),
            // The `meaning` above, said for each dollar as R says a return on
            // equity.
            Piece::Said(
                "Debt to equity is what the company has borrowed for each dollar of that stake. ",
            ),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company has borrowed $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::ShortTermDebt,
                        at: INVENTED_DAY,
                        amount: "50",
                    }),
                    Told::Said(" that it must pay back within a year and $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::LongTermDebt,
                        at: INVENTED_DAY,
                        amount: "150",
                    }),
                    Told::Said(" due later, and its owners' stake is $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::ShareholdersEquity,
                        at: INVENTED_DAY,
                        amount: "400",
                    }),
                    Told::Said(". Its debt to equity is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_DAY,
            }),
        ]),
        // The plain-words record's review, its third condition: no record and
        // no source opened says. So too the end of the low figure.
        high: Part::Written(&[Piece::Said(
            "The tool does not know how to read a high figure. No source it has read says.",
        )]),
        low: Part::Written(&[
            // R's record, "Debt to equity keeps its signed figure": "a figure
            // below zero says that the equity is below zero". And R, "Why one
            // over a negative equity misleads".
            Piece::Said("A figure below zero does not mean little "),
            Piece::Term {
                words: "debt",
                of: Term::Debt,
            },
            Piece::Said(
                ". It means the owners' stake is below zero: the company owes more than it owns. \
                 Beyond that, the tool does not know how to read a low figure. No source it has \
                 read says.",
            ),
        ]),
        misleads: Part::Written(&[
            // K, "Some figures read the wrong way".
            Piece::Said("A company with "),
            Piece::Term {
                words: "debts",
                of: Term::Debt,
            },
            Piece::Said(
                " larger than everything it owns shows a negative debt-to-equity figure. That \
                 looks like no debt at all. ",
            ),
            // Follows from the definition of the two debts in
            // `canonical-concepts`: what the figure leaves out.
            Piece::Said(
                "It counts what the company has borrowed, and not all that it owes. What it owes \
                 its suppliers, what it owes on ",
            ),
            Piece::Term {
                words: "operating leases",
                of: Term::OperatingLease,
            },
            Piece::Said(" and, for a "),
            Piece::Term {
                words: "bank",
                of: Term::Bank,
            },
            Piece::Said(", its customers' "),
            Piece::Term {
                words: "deposits",
                of: Term::Deposits,
            },
            Piece::Said(" are not counted as debt. "),
            // K, "Industries differ", of debt alone.
            Piece::Term {
                words: "Industries",
                of: Term::Industry,
            },
            Piece::Said(" differ. A shop and a "),
            Piece::Term {
                words: "utility",
                of: Term::Utility,
            },
            Piece::Said(" have different normal debt. "),
            // Follows from the definition: for which company it is blank. And
            // `docs/adr/which-criteria-the-default-composite-weighs.md`, "What
            // is fixed", its flag: "the tool does not read silence as zero".
            Piece::Said("Where a company's "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(
                " say nothing of its borrowings, the tool does not read that as none, and there \
                 is no figure. So a company with no debt can have a blank here. ",
            ),
            ONE_DAY,
        ]),
        source: Part::Written(&[
            Piece::Said("The CFA Institute's list of financial ratios: "),
            Piece::Quoted {
                words: "Debt-to-equity ratio = Total debt ÷ Total shareholders’ equity",
                cited: DEBT_TO_EQUITY_CITED,
            },
            Piece::Beside(&[
                Term::Debt,
                Term::ShareholdersEquity,
                Term::Shareholder,
                Term::Equity,
            ]),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Instant,
        inputs: &[
            Concept::ShortTermDebt,
            Concept::LongTermDebt,
            Concept::ShareholdersEquity,
        ],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_SHAREHOLDERS_EQUITY],
    },
    readings: &[None, None, None],
    derived: debt_to_equity,
};

fn debt_to_equity(computing: &Computing) -> Result<Number, Reasons> {
    let [short_term_debt, long_term_debt, shareholders_equity] = reads(computing, &DEBT_TO_EQUITY)?;
    in_one_currency(&[&read_at(computing, &DEBT_TO_EQUITY)])?;
    total_debt(&short_term_debt, &long_term_debt)
        .mean()
        .divided(&shareholders_equity.mean())
        .ok_or_else(|| declined(ZERO_SHAREHOLDERS_EQUITY))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DEBT_TO_EQUITY;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DEBT_TO_EQUITY.entry;
        assert_eq!(entry.name, "debt_to_equity");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Instant);
        assert_eq!(
            entry.inputs,
            [
                Concept::ShortTermDebt,
                Concept::LongTermDebt,
                Concept::ShareholdersEquity
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_shareholders_equity",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DEBT_TO_EQUITY.entry;
        let used = [
            ("Short-term", Term::ShortTermDebt),
            ("long-term debt", Term::LongTermDebt),
            ("shareholders' equity", Term::ShareholdersEquity),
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
