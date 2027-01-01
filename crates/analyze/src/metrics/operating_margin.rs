//! Operating margin: operating income as a fraction of revenue, over one
//! period.
//!
//! Both are flows `canonical-concepts` v2 states at a duration, so the metric
//! reads one row and no other period. A filer whose kind `operating_income`
//! does not apply to is absent with `input_not_applicable`, and an operating
//! loss is a value that gives a negative figure.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::gross_margin::{
    DEFINED_IN_MANY_WAYS, HIS_ATTEMPT, OPERATING_INCOME_CITED, OPERATING_MARGIN_CITED,
};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Shape, Unit, ZERO_REVENUE, declined, read};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Told};

/// The year the example is worked over.
const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

pub(super) const OPERATING_MARGIN: Derivation = Derivation {
    entry: Entry {
        name: "operating_margin",
        meaning: "Operating income over revenue for the period: the fraction of each unit of \
                  revenue left once the costs of running the business are met, before \
                  interest and tax.",
        meaning_terms: &[
            Term::OperatingIncome,
            Term::Revenue,
            Term::InterestExpense,
            Term::IncomeTaxExpense,
        ],
        // The page `gross_margin` names, here and below, row "Operating
        // Margin (Pre-tax)".
        plain_name: Part::Written(&[
            Piece::Said("Operating "),
            Piece::Term {
                words: "margin",
                of: Term::Margin,
            },
        ]),
        measures: Part::Written(&[
            // The same row: what it measures, and "prior to financial
            // expenses and taxes".
            Piece::Said("What part of its "),
            Piece::Term {
                words: "sales",
                of: Term::Revenue,
            },
            Piece::Said(" a company has left after the costs of running the business, before "),
            Piece::Term {
                words: "interest",
                of: Term::InterestExpense,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "taxes",
                of: Term::IncomeTaxExpense,
            },
            Piece::Said(". "),
            // The form, operating income over sales, at an operating loss.
            Piece::Said("It is below 0 when those costs are more than the sales. "),
            // The same row, its note.
            Piece::Said("Damodaran says operating "),
            Piece::Term {
                words: "margins",
                of: Term::Margin,
            },
            Piece::Said(" "),
            Piece::Quoted {
                words: "can be compared across companies with different debt ratios and tax \
                        rates, since it is prior to financial expenses and taxes",
                cited: OPERATING_MARGIN_CITED,
            },
            Piece::Beside(&[Term::Debt, Term::IncomeTaxExpense]),
            Piece::Said(". "),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company with sales of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::Revenue,
                        at: INVENTED_YEAR,
                        amount: "1000",
                    }),
                    Told::Said(" and an "),
                    Told::Term {
                        words: "operating income",
                        of: Term::OperatingIncome,
                    },
                    Told::Said(" of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::OperatingIncome,
                        at: INVENTED_YEAR,
                        amount: "150",
                    }),
                    Told::Said(" has an operating margin of "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // Neither copy says how either is read.
        high: Part::Written(&[
            Piece::Said(
                "Damodaran's account, where this figure comes from, does not say how to read a \
                 high operating ",
            ),
            Piece::Term {
                words: "margin",
                of: Term::Margin,
            },
            Piece::Said(", so the tool does not know."),
        ]),
        low: Part::Written(&[
            Piece::Said(
                "Damodaran's account, where this figure comes from, does not say how to read a \
                 low operating ",
            ),
            Piece::Term {
                words: "margin",
                of: Term::Margin,
            },
            Piece::Said(", so the tool does not know."),
        ]),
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
            Piece::Said(", so a company with an operating "),
            Piece::Term {
                words: "margin",
                of: Term::Margin,
            },
            Piece::Said(" above 0 can still make a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(". "),
            // The page, row "Operating Income", its note, and what follows
            // for a figure those costs are taken off.
            Piece::Said("Damodaran warns that accountants "),
            Piece::Quoted {
                words: "treat capital expenditures in some businesses as operating expenses",
                cited: OPERATING_INCOME_CITED,
            },
            Piece::Beside(&[Term::CapitalExpenditure, Term::OperatingExpenses]),
            Piece::Said(
                ", such as research and development at technology firms, and that lowers this \
                 figure. ",
            ),
            // Follows from the definition: which period it reads, and for
            // which kinds of company it is blank.
            Piece::Said("It reads one period alone. There is no figure for a company with no "),
            Piece::Term {
                words: "sales",
                of: Term::Revenue,
            },
            Piece::Said(", or for "),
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
        // The same row, and the paragraph above the page's table.
        source: Part::Written(&[
            Piece::Said("Damodaran's own table of financial ratios, which has it as "),
            Piece::Quoted {
                words: "Operating Income/ Sales",
                cited: OPERATING_MARGIN_CITED,
            },
            Piece::Beside(&[Term::OperatingIncome, Term::Revenue]),
            Piece::Said(". It is one author's account. He calls the table "),
            HIS_ATTEMPT,
            Piece::Said(" and says such ratios are "),
            DEFINED_IN_MANY_WAYS,
            Piece::Said("."),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::OperatingIncome, Concept::Revenue],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_REVENUE],
    },
    readings: &[None, None],
    derived: operating_margin,
};

fn operating_margin(computing: &Computing) -> Result<Number, Reasons> {
    let [operating_income, revenue] = read(computing, &OPERATING_MARGIN)?;
    in_one_currency(&[&read_at(computing, &OPERATING_MARGIN)])?;
    operating_income
        .divided(&revenue)
        .ok_or_else(|| declined(ZERO_REVENUE))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::OPERATING_MARGIN;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &OPERATING_MARGIN.entry;
        assert_eq!(entry.name, "operating_margin");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::OperatingIncome, Concept::Revenue]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            ["not_in_one_currency", "zero_revenue", INPUT_NOT_A_DECIMAL]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &OPERATING_MARGIN.entry;
        let used = [
            ("Operating income", Term::OperatingIncome),
            ("revenue", Term::Revenue),
            ("interest", Term::InterestExpense),
            ("tax", Term::IncomeTaxExpense),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
