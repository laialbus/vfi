//! Interest coverage: how many times operating income covers interest
//! expense, over one period.
//!
//! Both are flows `canonical-concepts` v2 states at a duration, so the metric
//! reads one row and no other period. A filer whose kind `operating_income`
//! does not apply to is absent with `input_not_applicable`. `interest_expense`
//! is a magnitude, positive when it is a cost; one a statement nets and no one
//! decomposed is `Unknown`, and the coverage is absent with that reason rather
//! than computed over a gross figure nobody stated.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.
//!
//! Source: the page `gross_margin` names, and chapter 3 of the same author's
//! Investment Valuation, which `cited` names once, for these comments and for
//! the source a reader is shown. The chapter was read on 2026-12-30: 44
//! printed pages, 116,793 bytes. Both are his own account of a ratio he did
//! not devise, so a sentence that rests on either says whose reading it is.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::gross_margin::{DEFINED_IN_MANY_WAYS, HIS_ATTEMPT, INTEREST_COVERAGE_CITED};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::words::{Dated, Example, Invented, Part, Piece, Sentence, Told};

/// Where a passage of the chapter stands, by its printed page.
macro_rules! cited {
    ($page:literal) => {
        concat!(
            "Damodaran, A., Investment Valuation, 2nd ed., chapter 3, the author's own copy, ",
            "https://pages.stern.nyu.edu/~adamodar/pdfiles/valn2ed/ch3.pdf, 44 pages, sha256 ",
            "f6f503eb726fecb33549ad1b5252c22414fbb8a44d6996c91739ab30b0e71e44, page ",
            $page,
        )
    };
}

const OPERATING_INCOME_CITED: &str = cited!("23");
const COVERAGE_CITED: &str = cited!("31");
const PRINCIPAL_CITED: &str = cited!("33");

/// The year the example is worked over.
const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

/// Interest expense is zero, and nothing is a multiple of zero.
const ZERO_INTEREST_EXPENSE: &str = "zero_interest_expense";

pub(super) const ZERO_INTEREST_EXPENSE_SAID: Sentence = Sentence {
    name: ZERO_INTEREST_EXPENSE,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[Piece::Said(
        "Interest expense is zero, so there is no interest to cover.",
    )]),
    // The same.
    account: Some(Part::Written(&[Piece::Said(
        "A company with no interest expense has a blank here, and the blank is not a bad \
         figure. It was charged no interest in the period, so there is nothing to measure its \
         income against.",
    )])),
};

pub(super) const INTEREST_COVERAGE: Derivation = Derivation {
    entry: Entry {
        name: "interest_coverage",
        meaning: "Operating income over interest expense for the period: the times the \
                  income from running the business covers the interest owed on its debt.",
        meaning_terms: &[],
        // The page, row "Interest coverage ratio".
        plain_name: Part::Written(&[Piece::Said("Interest coverage")]),
        measures: Part::Written(&[
            // The chapter, page 31, "the capacity of the firm to meet
            // interest payments from pre-debt, pre-tax earnings".
            Piece::Said(
                "How many times over a company's income from running the business, before \
                 interest and taxes, would pay the interest it was charged. ",
            ),
            // The form, operating income over interest expense, at 1, below
            // it and at an operating loss.
            Piece::Said(
                "At 1 it is just enough. Below 1 it is not enough. Below 0 running the \
                 business made a loss. ",
            ),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company with an operating income of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::OperatingIncome,
                        at: INVENTED_YEAR,
                        amount: "600",
                    }),
                    Told::Said(" and an interest expense of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::InterestExpense,
                        at: INVENTED_YEAR,
                        amount: "200",
                    }),
                    Told::Said(" has an interest coverage of "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        high: Part::Written(&[
            // The chapter, page 31.
            Piece::Said("Damodaran reads a high figure as the safer one: "),
            Piece::Quoted {
                words: "The higher the interest coverage ratio, the more secure is the firm's \
                        capacity to make interest payments from earnings.",
                cited: COVERAGE_CITED,
            },
            // The page, the same row, what it measures.
            Piece::Said(" By his account such a company is safer "),
            Piece::Quoted {
                words: "(from the lender's perspective)",
                cited: INTEREST_COVERAGE_CITED,
            },
            Piece::Said("."),
        ]),
        // The page, the same row, "Measures the margin for error the firm has
        // in making its interest expenses", with the chapter's sentence above
        // read at its other end.
        low: Part::Written(&[
            Piece::Said("Damodaran takes the figure as "),
            Piece::Quoted {
                words: "the margin for error the firm has in making its interest expenses",
                cited: INTEREST_COVERAGE_CITED,
            },
            Piece::Said(
                ". By his account the lower it is, the less room there is before the company's \
                 income no longer pays its interest.",
            ),
        ]),
        misleads: Part::Written(&[
            // The chapter, page 31.
            Piece::Said("Damodaran warns that the income this figure is worked from "),
            Piece::Quoted {
                words: "can drop significantly if the economy enters a recession",
                cited: COVERAGE_CITED,
            },
            Piece::Said(", and that "),
            Piece::Quoted {
                words: "two firms can have the same interest coverage ratio but be viewed very \
                        differently in terms of risk",
                cited: COVERAGE_CITED,
            },
            // The chapter, page 33.
            Piece::Said(". He also says that such ratios "),
            Piece::Quoted {
                words: "do not examine whether it can pay back the principal on outstanding debt",
                cited: PRINCIPAL_CITED,
            },
            Piece::Said(", which is the money borrowed. "),
            // Follows from the definitions of operating income and interest
            // expense in `canonical-concepts`: what the figure leaves out.
            Piece::Said("It leaves out any interest the company itself earns. "),
            // Follows from the definition: which period it reads, and for
            // which kinds of company it is blank.
            Piece::Said(
                "It reads one period alone. There is no figure for a company with no interest \
                 expense, or for banks, insurers and investment companies, for which the tool \
                 reads no operating income.",
            ),
        ]),
        source: Part::Written(&[
            // The page, the same row.
            Piece::Said("Damodaran's own table of financial ratios, which has it as "),
            Piece::Quoted {
                words: "EBIT / Interest Expense",
                cited: INTEREST_COVERAGE_CITED,
            },
            // The chapter, page 23.
            Piece::Said(", and his own book, where EBIT is "),
            Piece::Quoted {
                words: "the accounting measure of operating income from the income statement",
                cited: OPERATING_INCOME_CITED,
            },
            // The paragraph above the page's table.
            Piece::Said(". It is one author's account. He calls the table "),
            HIS_ATTEMPT,
            Piece::Said(" and says such ratios are "),
            DEFINED_IN_MANY_WAYS,
            Piece::Said("."),
        ]),
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::OperatingIncome, Concept::InterestExpense],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_INTEREST_EXPENSE],
    },
    readings: &[None, None],
    derived: interest_coverage,
};

fn interest_coverage(computing: &Computing) -> Result<Number, Reasons> {
    let [operating_income, interest_expense] = read(computing, &INTEREST_COVERAGE)?;
    in_one_currency(&[&read_at(computing, &INTEREST_COVERAGE)])?;
    operating_income
        .divided(&interest_expense)
        .ok_or_else(|| declined(ZERO_INTEREST_EXPENSE))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::INTEREST_COVERAGE;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &INTEREST_COVERAGE.entry;
        assert_eq!(entry.name, "interest_coverage");
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [Concept::OperatingIncome, Concept::InterestExpense]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_interest_expense",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
