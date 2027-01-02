//! Return on capital employed: operating income over a duration as a fraction
//! of the average of capital employed at the instants the duration opens and
//! closes at, before tax.
//!
//! Operating income is a flow `canonical-concepts` v2 states at a duration,
//! and total assets and current liabilities balances it states at an instant.
//! So the metric is stated at the duration, reads operating income at its
//! row, and reads both balances averaged, which
//! `docs/adr/which-other-period-a-metric-reads.md` fixes for return on capital
//! employed in its table. Capital employed is formed in [`super::capital`] at
//! each instant before the two are averaged. Neither operating income nor
//! current liabilities is a term that contributes nothing where it is absent,
//! so a filer they do not apply to has no figure. A negative average capital
//! employed is a condition, beside the one at zero, which
//! `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`
//! decides.
//!
//! The formula is `docs/adr/capital-employed-invested-capital-and-nopat.md`'s,
//! whose source is cited beside the term.
//!
//! Its one group, every amount it reads, each balance at both instants, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::capital::{
    CAPITAL_BELOW_ZERO_AT_ONE_END, CAPITAL_JUST_ABOVE_ZERO, NEGATIVE_CAPITAL_EMPLOYED,
    THE_CAPITAL_IS_AN_AVERAGE, ZERO_CAPITAL_EMPLOYED, capital_employed,
};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::{read_at, reads};
use super::return_on_assets::{
    A_QUARTER_BESIDE_A_YEAR, INVENTED_CLOSING, INVENTED_OPENING, INVENTED_YEAR,
};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Told};

pub(super) const RETURN_ON_CAPITAL_EMPLOYED: Derivation = Derivation {
    entry: Entry {
        name: "return_on_capital_employed",
        meaning: "Operating income over the duration, divided by the average of total assets \
                  less current liabilities at the instants it opens and closes at: the \
                  profit the business earned before tax for each unit of the long-term \
                  capital it employed while earning it.",
        meaning_terms: &[
            Term::OperatingIncome,
            Term::Duration,
            Term::TotalAssets,
            Term::CurrentLiabilities,
            Term::Instant,
            Term::Profit,
            Term::IncomeTaxExpense,
            Term::Capital,
        ],
        // K and R, here and below, are as `capital.rs` has them. K, "The two
        // metrics".
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Return",
                of: Term::Return,
            },
            Piece::Said(" on "),
            Piece::Term {
                words: "capital employed",
                of: Term::CapitalEmployed,
            },
        ]),
        measures: Part::Written(&[
            // K, "Capital employed" and "The two metrics".
            Piece::Said("The year's "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" from the business, before "),
            Piece::Term {
                words: "interest",
                of: Term::InterestExpense,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "tax",
                of: Term::IncomeTaxExpense,
            },
            Piece::Said(", for each dollar of its "),
            Piece::Term {
                words: "capital employed",
                of: Term::CapitalEmployed,
            },
            Piece::Said(". That "),
            Piece::Term {
                words: "capital",
                of: Term::Capital,
            },
            Piece::Said(
                " is everything the company owns, less its bills due within a year. What is left \
                 was funded by the owners and by ",
            ),
            Piece::Term {
                words: "debts",
                of: Term::Debt,
            },
            Piece::Said(" that run for longer. "),
            // K, "The proof the implementing tasks bring", its first case.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company owns $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::TotalAssets,
                        at: INVENTED_OPENING,
                        amount: "1000",
                    }),
                    Told::Said(" at the start of the year and $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::TotalAssets,
                        at: INVENTED_CLOSING,
                        amount: "1400",
                    }),
                    Told::Said(" at the end. Its bills due within a year are $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::CurrentLiabilities,
                        at: INVENTED_OPENING,
                        amount: "200",
                    }),
                    Told::Said(" and then $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::CurrentLiabilities,
                        at: INVENTED_CLOSING,
                        amount: "400",
                    }),
                    Told::Said(". The business makes a profit of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::OperatingIncome,
                        at: INVENTED_YEAR,
                        amount: "135",
                    }),
                    Told::Said(" before interest and tax. Its "),
                    Told::Term {
                        words: "return",
                        of: Term::Return,
                    },
                    Told::Said(" on capital employed is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // R's record, "The average, not each balance": "Over a positive
        // divisor the figure's sign is the profit's". And the plain-words
        // record's review, its third condition. So too the low figure.
        high: Part::Written(&[
            Piece::Said("A figure above zero means the business made a "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" before "),
            Piece::Term {
                words: "interest",
                of: Term::InterestExpense,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "tax",
                of: Term::IncomeTaxExpense,
            },
            Piece::Said(
                ". Beyond that, the tool does not know how to read a high figure. No source it has \
                 read says.",
            ),
        ]),
        low: Part::Written(&[
            Piece::Said("A figure below zero means the business made a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" before "),
            Piece::Term {
                words: "interest",
                of: Term::InterestExpense,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "tax",
                of: Term::IncomeTaxExpense,
            },
            Piece::Said(
                ". Beyond that, the tool does not know how to read a low figure. No source it has \
                 read says.",
            ),
        ]),
        misleads: Part::Written(&[
            // Follows from the definition: what the figure leaves out.
            Piece::Said("The "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" leaves out "),
            Piece::Term {
                words: "interest",
                of: Term::InterestExpense,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "tax",
                of: Term::IncomeTaxExpense,
            },
            Piece::Said(", so a company with a figure above zero can still make a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(". "),
            // K, "What no check can see", its item on cash.
            Piece::Said("The "),
            Piece::Term {
                words: "capital",
                of: Term::Capital,
            },
            Piece::Said(
                " counts the company's cash, and the profit leaves out what that cash earns. So a \
                 profitable company with a lot of cash shows a lower figure. ",
            ),
            // K, "The two metrics" and "Invested capital".
            Piece::Said("The "),
            Piece::Term {
                words: "return on invested capital",
                of: Term::ReturnOnInvestedCapital,
            },
            Piece::Said(
                " is another figure: it is after tax, and it leaves cash out of the capital. ",
            ),
            // R, "Why one over a negative equity misleads" and "What you see
            // instead".
            Piece::Said(
                "There is no figure where the capital was zero or below zero on average over the \
                 period. Dividing by a capital below zero would make a loss come out as a gain. ",
            ),
            CAPITAL_BELOW_ZERO_AT_ONE_END,
            CAPITAL_JUST_ABOVE_ZERO,
            // K, "By kind"; and "Who is not on the list" of
            // `docs/adr/which-criteria-the-default-composite-weighs.md`.
            Piece::Term {
                words: "Banks",
                of: Term::Bank,
            },
            Piece::Said(", "),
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
            Piece::Said(" have no figure, because their "),
            Piece::Term {
                words: "balance sheets",
                of: Term::BalanceSheet,
            },
            Piece::Said(" do not split what is due within a year. "),
            A_QUARTER_BESIDE_A_YEAR,
            THE_CAPITAL_IS_AN_AVERAGE,
        ]),
        // The plain-words record, "How the missing words come to be written":
        // "Where no copy defines the figure, the source part says so, and that
        // the form is the tool's own." The book is the one `capital.rs` names
        // beside capital employed, with its edition and year.
        source: Part::Written(&[Piece::Said(
            "No source opened for this figure defines it, and the form is the tool's own. The \
             tool's record of the figure names a book, \"Accounting and Finance for \
             Non-Specialists\" by Atrill and McLaney, the chapter \"Analysing and interpreting \
             financial statements\". That book has not been read for this tool.",
        )]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[
            Concept::OperatingIncome,
            Concept::TotalAssets,
            Concept::CurrentLiabilities,
        ],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            ZERO_CAPITAL_EMPLOYED,
            NEGATIVE_CAPITAL_EMPLOYED,
            START_NOT_A_DATE,
        ],
    },
    readings: &[None, Some(Reading::Averaged), Some(Reading::Averaged)],
    derived: return_on_capital_employed,
};

fn return_on_capital_employed(computing: &Computing) -> Result<Number, Reasons> {
    let [operating_income, total_assets, current_liabilities] =
        reads(computing, &RETURN_ON_CAPITAL_EMPLOYED)?;
    in_one_currency(&[&read_at(computing, &RETURN_ON_CAPITAL_EMPLOYED)])?;
    let average_capital_employed = capital_employed(&total_assets, &current_liabilities).mean();
    match average_capital_employed.sign() {
        Ordering::Equal => Err(declined(ZERO_CAPITAL_EMPLOYED)),
        Ordering::Less => Err(declined(NEGATIVE_CAPITAL_EMPLOYED)),
        Ordering::Greater => Ok(operating_income
            .mean()
            .divided(&average_capital_employed)
            .expect("the average is above zero")),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::RETURN_ON_CAPITAL_EMPLOYED;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &RETURN_ON_CAPITAL_EMPLOYED.entry;
        assert_eq!(entry.name, "return_on_capital_employed");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        for term in [
            "Operating income over the duration",
            "total assets less current liabilities",
            "before tax",
        ] {
            assert!(entry.meaning.contains(term), "{term}");
        }
        assert_eq!(
            entry.inputs,
            [
                Concept::OperatingIncome,
                Concept::TotalAssets,
                Concept::CurrentLiabilities
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_capital_employed",
                "negative_capital_employed",
                "start_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &RETURN_ON_CAPITAL_EMPLOYED.entry;
        let used = [
            ("Operating income", Term::OperatingIncome),
            ("duration", Term::Duration),
            ("total assets", Term::TotalAssets),
            ("current liabilities", Term::CurrentLiabilities),
            ("instants", Term::Instant),
            ("profit", Term::Profit),
            ("tax", Term::IncomeTaxExpense),
            ("capital", Term::Capital),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
