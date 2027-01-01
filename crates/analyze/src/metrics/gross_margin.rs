//! Gross margin: gross profit as a fraction of revenue, over one period.
//!
//! Both are flows `canonical-concepts` v2 states at a duration, so the metric
//! reads one row and no other period. A filer whose kind `gross_profit` does
//! not apply to is absent with `input_not_applicable`, and a negative gross
//! profit is a value that gives a negative figure.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.
//!
//! Source: A. Damodaran's page "Financial Ratios and Measures", which `cited`
//! names once, for these comments and for the sources a reader is shown of
//! this figure, of the other two margins and of interest coverage. It is
//! undated live HTML with no stable digest, 104,742 bytes on 2026-12-30, when
//! it was read, and is quoted as it stood that day, its spelling included. It
//! is his own account of ratios he did not devise, so a sentence that rests on
//! it says whose reading it is.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Shape, Unit, ZERO_REVENUE, declined, read};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Told};

/// Where a passage of the page stands.
macro_rules! cited {
    ($stands:literal) => {
        concat!(
            "Damodaran, A., Financial Ratios and Measures, Stern School of Business, New York ",
            "University, undated, ",
            "https://pages.stern.nyu.edu/~adamodar/New_Home_Page/definitions.html, read on ",
            "2026-12-30 and quoted as it stood that day, ",
            $stands,
        )
    };
}

const INTRODUCTION_CITED: &str = cited!("the paragraph above the table");
const GROSS_MARGIN_CITED: &str = cited!("row \"Gross Margin\"");
const GROSS_PROFIT_CITED: &str = cited!("row \"Gross Profit\"");
pub(super) const OPERATING_INCOME_CITED: &str = cited!("row \"Operating Income\"");
pub(super) const OPERATING_MARGIN_CITED: &str = cited!("row \"Operating Margin (Pre-tax)\"");
pub(super) const NET_MARGIN_CITED: &str = cited!("row \"Net Margin\"");
pub(super) const INTEREST_COVERAGE_CITED: &str = cited!("row \"Interest coverage ratio\"");
pub(super) const DIVIDEND_PAYOUT_CITED: &str = cited!("row \"Dividend Payout\"");

/// What the author calls his table, and what he says of such ratios: the
/// words that tell a reader the account is one author's.
pub(super) const HIS_ATTEMPT: Piece = Piece::Quoted {
    words: "my attempt to provide some underlying rationale",
    cited: INTRODUCTION_CITED,
};
pub(super) const DEFINED_IN_MANY_WAYS: Piece = Piece::Quoted {
    words: "defined in many different (and contradictory) ways by practitioners and academics",
    cited: INTRODUCTION_CITED,
};

/// The year the example is worked over.
const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

pub(super) const GROSS_MARGIN: Derivation = Derivation {
    entry: Entry {
        name: "gross_margin",
        meaning: "Gross profit over revenue for the period: the fraction of each unit of \
                  revenue left once the cost of producing what was sold is met.",
        meaning_terms: &[Term::GrossProfit, Term::Revenue],
        // The page, row "Gross Margin".
        plain_name: Part::Written(&[
            Piece::Said("Gross "),
            Piece::Term {
                words: "margin",
                of: Term::Margin,
            },
        ]),
        measures: Part::Written(&[
            // The page, row "Gross Profit": what it measures, and the costs
            // its note names on each side of the line.
            Piece::Said("What part of its "),
            Piece::Term {
                words: "sales",
                of: Term::Revenue,
            },
            Piece::Said(
                " a company has left after the direct costs of what it sold. Costs such as selling \
                 and administration, ",
            ),
            Piece::Term {
                words: "interest",
                of: Term::InterestExpense,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "taxes",
                of: Term::IncomeTaxExpense,
            },
            Piece::Said(" are not taken off yet. "),
            // The form, gross profit over sales, at a gross loss.
            Piece::Said("It is below 0 when those direct costs are more than the sales. "),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company with sales of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::Revenue,
                        at: INVENTED_YEAR,
                        amount: "1000",
                    }),
                    Told::Said(" and a "),
                    Told::Term {
                        words: "gross profit",
                        of: Term::GrossProfit,
                    },
                    Told::Said(" of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::GrossProfit,
                        at: INVENTED_YEAR,
                        amount: "400",
                    }),
                    Told::Said(" has a gross "),
                    Told::Term {
                        words: "margin",
                        of: Term::Margin,
                    },
                    Told::Said(" of "),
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
                 high gross ",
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
                 low gross ",
            ),
            Piece::Term {
                words: "margin",
                of: Term::Margin,
            },
            Piece::Said(", so the tool does not know."),
        ]),
        misleads: Part::Written(&[
            // The page, row "Gross Profit", its note.
            Piece::Said("Which costs count as direct is not clear-cut. Damodaran writes: "),
            Piece::Quoted {
                words: "The line between gross and operating profit is an artifical one.",
                cited: GROSS_PROFIT_CITED,
            },
            Piece::Beside(&[Term::GrossProfit, Term::OperatingIncome, Term::Profit]),
            // Follows from the definition: what the figure leaves out.
            Piece::Said(" This figure leaves out every other cost, so a company with a gross "),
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
            Piece::Said(", "),
            Piece::Term {
                words: "investment companies",
                of: Term::InvestmentCompany,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "real estate investment trusts",
                of: Term::Reit,
            },
            Piece::Said(", for which the tool reads no "),
            Piece::Term {
                words: "gross profit",
                of: Term::GrossProfit,
            },
            Piece::Said("."),
        ]),
        // The page, row "Gross Margin", and the paragraph above the table.
        source: Part::Written(&[
            Piece::Said("Damodaran's own table of financial ratios, which has it as "),
            Piece::Quoted {
                words: "Gross Profit/ Sales",
                cited: GROSS_MARGIN_CITED,
            },
            Piece::Beside(&[Term::GrossProfit, Term::Revenue]),
            Piece::Said(". It is one author's account. He calls the table "),
            HIS_ATTEMPT,
            Piece::Said(" and says such ratios are "),
            DEFINED_IN_MANY_WAYS,
            Piece::Said("."),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::GrossProfit, Concept::Revenue],
        conditions: &[NOT_IN_ONE_CURRENCY, ZERO_REVENUE],
    },
    readings: &[None, None],
    derived: gross_margin,
};

fn gross_margin(computing: &Computing) -> Result<Number, Reasons> {
    let [gross_profit, revenue] = read(computing, &GROSS_MARGIN)?;
    in_one_currency(&[&read_at(computing, &GROSS_MARGIN)])?;
    gross_profit
        .divided(&revenue)
        .ok_or_else(|| declined(ZERO_REVENUE))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::GROSS_MARGIN;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &GROSS_MARGIN.entry;
        assert_eq!(entry.name, "gross_margin");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::GrossProfit, Concept::Revenue]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            ["not_in_one_currency", "zero_revenue", INPUT_NOT_A_DECIMAL]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &GROSS_MARGIN.entry;
        let used = [
            ("Gross profit", Term::GrossProfit),
            ("revenue", Term::Revenue),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
