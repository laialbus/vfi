//! Return on invested capital: net operating profit after tax over a duration
//! as a fraction of the average of invested capital at the instants the
//! duration opens and closes at.
//!
//! Operating income, income tax expense and pretax income are flows
//! `canonical-concepts` v2 states at a duration, and the five balances of
//! invested capital it states at an instant. So the metric is stated at the
//! duration, reads the three flows at its row, and reads each balance
//! averaged, which `docs/adr/which-other-period-a-metric-reads.md` fixes for
//! return on invested capital in its table. Invested capital is formed in
//! [`super::capital`] at each instant before the average, and the effective
//! tax rate and net operating profit after tax there over the duration.
//!
//! Short-term investments, read for net debt alone, are the one term that
//! contributes nothing where they are `NotApplicable`, so a REIT has a
//! figure. Every other input is absent where it is absent. A negative
//! average invested capital is a condition, asked after the rate's two and
//! beside the one at zero, which
//! `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`
//! decides.
//!
//! The formula is `docs/adr/capital-employed-invested-capital-and-nopat.md`'s,
//! whose sources are cited beside the terms.
//!
//! Its two groups are
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version: income tax expense with pretax income, which form the
//! rate, a pure number; and every other amount it reads, each balance at both
//! instants. Short-term investments `NotApplicable` at an instant are read
//! as nothing there and are in neither.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::capital::{
    AVERAGE_CAPITAL_CITED, CAPITAL_BELOW_ZERO_AT_ONE_END, CAPITAL_JUST_ABOVE_ZERO,
    FORM_ON_ONE_LINE_CITED, GOODWILL_CITED, NEGATIVE_INVESTED_CAPITAL, NON_POSITIVE_PRETAX_INCOME,
    NOTHING_WHERE_NOT_APPLICABLE, RESTRUCTURING_CHARGE_CITED, RETURN_ON_INVESTED_CAPITAL_CITED,
    TAX_RATE_OUTSIDE_ZERO_TO_ONE, THE_CAPITAL_IS_AN_AVERAGE, WHAT_THE_RETURN_IS_FOR_CITED,
    ZERO_INVESTED_CAPITAL, effective_tax_rate, invested_capital, net_operating_profit_after_tax,
};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::{read_at, reads_with_nothing};
use super::return_on_assets::{
    A_QUARTER_BESIDE_A_YEAR, INVENTED_CLOSING, INVENTED_OPENING, INVENTED_YEAR,
};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::words::{Example, Invented, Part, Piece, Told};

pub(super) const RETURN_ON_INVESTED_CAPITAL: Derivation = Derivation {
    entry: Entry {
        name: "return_on_invested_capital",
        meaning: "Operating income over the duration times one less the effective tax rate, \
                  income tax expense over pretax income, divided by the average of \
                  shareholders' equity plus short-term and long-term debt less cash and \
                  short-term investments at the instants it opens and closes at: the profit \
                  the business earned after tax for each unit of the capital its owners and \
                  lenders invested in it, the preferred claim included and cash and \
                  short-term investments netted.",
        meaning_terms: &[],
        // K and R, here and below, are as `capital.rs` has them, and the paper
        // is the one cited there. K, "The two metrics".
        plain_name: Part::Written(&[Piece::Said("Return on invested capital")]),
        measures: Part::Written(&[
            // K, "Invested capital" and "Net operating profit after tax".
            Piece::Said(
                "The year's profit from the business, after tax and before interest, for each \
                 dollar its owners and lenders have in it. That money is the owners' stake and the \
                 company's debt, less its cash and short-term investments. Those are left out \
                 because the profit does not count what they earn. ",
            ),
            // Invented over the terms K forms.
            Piece::Example(Example {
                said: &[
                    Told::Said("All year, the owners of an invented company have a stake of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::ShareholdersEquity,
                        at: INVENTED_OPENING,
                        amount: "700",
                    }),
                    Told::Said(" in it, its debt is $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::LongTermDebt,
                        at: INVENTED_OPENING,
                        amount: "300",
                    }),
                    Told::Said(" and its cash is $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::CashAndEquivalents,
                        at: INVENTED_OPENING,
                        amount: "100",
                    }),
                    Told::Said(
                        ", with no short-term investments. The business makes a profit of $",
                    ),
                    Told::Shown(Invented::Amount {
                        of: Concept::OperatingIncome,
                        at: INVENTED_YEAR,
                        amount: "120",
                    }),
                    Told::Said(" before interest and tax. After interest that is $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::PretaxIncome,
                        at: INVENTED_YEAR,
                        amount: "100",
                    }),
                    Told::Said(", and the tax on it is $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::IncomeTaxExpense,
                        at: INVENTED_YEAR,
                        amount: "25",
                    }),
                    Told::Said(". Its return on invested capital is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[
                    Invented::Amount {
                        of: Concept::ShortTermDebt,
                        at: INVENTED_OPENING,
                        amount: "0",
                    },
                    Invented::Amount {
                        of: Concept::ShortTermInvestments,
                        at: INVENTED_OPENING,
                        amount: "0",
                    },
                    Invented::Amount {
                        of: Concept::ShareholdersEquity,
                        at: INVENTED_CLOSING,
                        amount: "700",
                    },
                    Invented::Amount {
                        of: Concept::ShortTermDebt,
                        at: INVENTED_CLOSING,
                        amount: "0",
                    },
                    Invented::Amount {
                        of: Concept::LongTermDebt,
                        at: INVENTED_CLOSING,
                        amount: "300",
                    },
                    Invented::Amount {
                        of: Concept::CashAndEquivalents,
                        at: INVENTED_CLOSING,
                        amount: "100",
                    },
                    Invented::Amount {
                        of: Concept::ShortTermInvestments,
                        at: INVENTED_CLOSING,
                        amount: "0",
                    },
                ],
                at: INVENTED_YEAR,
            }),
        ]),
        high: Part::Written(&[
            // The paper, page 11, "Final Thoughts".
            Piece::Said(
                "This is one author's account, and not advice to buy or sell. Damodaran says that \
                 if the figure works as it should, it is ",
            ),
            Piece::Quoted {
                words: "a measure of the return earned on the capital invested on all of the \
                        projects that the firm has on its books",
                cited: WHAT_THE_RETURN_IS_FOR_CITED,
            },
            Piece::Said(". He says it "),
            Piece::Quoted {
                words: "can then be compared to the firm’s cost of capital to conclude whether the \
                        firm has collectively invested in good projects",
                cited: WHAT_THE_RETURN_IS_FOR_CITED,
            },
            // The paper, page 3: "the costs of raising capital from both debt
            // and equity". And the definition: the figure leaves that out.
            Piece::Said(
                ". The cost of capital is what it costs a company to raise money from its lenders \
                 and owners. The tool does not work that out for a company, so it cannot say \
                 whether a figure is high enough.",
            ),
        ]),
        low: Part::Written(&[
            // R's record, "The average, not each balance", of the profit K
            // forms, whose rate is never above one.
            Piece::Said(
                "A figure below zero means the business made a loss before interest and tax. ",
            ),
            // The paper, page 11, as under a high figure.
            Piece::Said(
                "Damodaran reads a figure beside the company's cost of capital, which is what it \
                 costs to raise money from its lenders and owners. The tool does not work that out \
                 for a company, so it cannot say whether a figure is too low.",
            ),
        ]),
        misleads: Part::Written(&[
            // The paper, page 11, "Final Thoughts".
            Piece::Said("Damodaran warns that the figure "),
            Piece::Quoted {
                words: "can be a poor measure of the quality of a firm’s assets in place",
                cited: WHAT_THE_RETURN_IS_FOR_CITED,
            },
            // The paper, page 14, "Assessment of Accounting Returns".
            Piece::Said(". Old choices in the accounts stay in it. By his account, "),
            Piece::Quoted {
                words: "a restructuring charge taken 10 years ago can result in a lower book value \
                        of equity and a higher return on capital",
                cited: RESTRUCTURING_CHARGE_CITED,
            },
            // The paper, page 40, "Acquisitions and the Aftermath", for what
            // goodwill is and for what it does.
            Piece::Said(
                ". Goodwill is the part of the price paid for another company that is above what \
                 its assets stand at in the books. He says it ",
            ),
            Piece::Quoted {
                words: "can inflate capital invested in subsequent years and reduce both returns \
                        on equity and capital",
                cited: GOODWILL_CITED,
            },
            Piece::Said(". "),
            // K, "What no check can see", its item on cash.
            Piece::Said(
                "All of the company's cash is left out of the capital, even the cash it needs to \
                 run. For a profitable company that makes the figure higher. ",
            ),
            // K, "What v2 cannot carry".
            Piece::Said(
                "Where outside owners hold part of a company it controls, the profit counts their \
                 part and the capital does not, which also makes it higher. So does preferred \
                 stock that a company keeps outside its owners' stake. ",
            ),
            // K, "What no check can see", its items on a rate inside the
            // bounds and on an operating loss.
            Piece::Said(
                "The tax rate is the company's own for the period, and a one-off tax item can move \
                 it. Where the business made a loss, the same rate makes the loss smaller, as if \
                 the company got that tax back, and it may never do so. ",
            ),
            // K, "The effective tax rate at its edges" and "How absence
            // composes"; and R, "Why one over a negative equity misleads".
            Piece::Said(
                "There is no figure where the company made no profit before tax, where its tax was \
                 below zero or more than that whole profit, or where the capital was zero or below \
                 zero on average. Dividing by a capital below zero would make a loss come out as a \
                 gain. Where both the tax and the capital leave no figure, only the tax is given as \
                 the reason. ",
            ),
            CAPITAL_BELOW_ZERO_AT_ONE_END,
            CAPITAL_JUST_ABOVE_ZERO,
            // K, "How absence composes": neither debt "contributes nothing
            // where it is `Unknown`". And its "By kind".
            Piece::Said(
                "Where a company's filings say nothing of its debt, the tool does not read that as \
                 none, and there is no figure. There is none for banks, insurers and investment \
                 companies either, for which the tool reads no profit before interest and tax. A \
                 property trust (REIT) has one, with no short-term investments taken off. ",
            ),
            A_QUARTER_BESIDE_A_YEAR,
            THE_CAPITAL_IS_AN_AVERAGE,
        ]),
        source: Part::Written(&[
            // The paper, page 65, and page 7 for what its letters stand for.
            Piece::Said("Damodaran's paper on measuring returns, which has it as "),
            Piece::Quoted {
                words: "EBIT (1-t)/ (BV of Debt + BV of Equity – Cash)",
                cited: FORM_ON_ONE_LINE_CITED,
            },
            Piece::Said(
                ": the profit before interest and tax, less tax, over the debt and the owners' \
                 stake as the books have them, less cash. It is one author's account. The tool \
                 differs from it on when the capital is read. In his form ",
            ),
            Piece::Quoted {
                words: "the capital invested is from the end of the prior year",
                cited: RETURN_ON_INVESTED_CAPITAL_CITED,
            },
            // `docs/adr/which-other-period-a-metric-reads.md`, its table.
            Piece::Said(
                ". The tool takes the average of the start and the end of the period, which he \
                 says ",
            ),
            Piece::Quoted {
                words: "some analysts",
                cited: AVERAGE_CAPITAL_CITED,
            },
            // `docs/adr/canonical-concepts-open-questions.md`, net debt.
            Piece::Said(
                " prefer. Taking off short-term investments beside the cash is the tool's own \
                 choice.",
            ),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[
            Concept::OperatingIncome,
            Concept::IncomeTaxExpense,
            Concept::PretaxIncome,
            Concept::ShareholdersEquity,
            Concept::ShortTermDebt,
            Concept::LongTermDebt,
            Concept::CashAndEquivalents,
            Concept::ShortTermInvestments,
        ],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            NON_POSITIVE_PRETAX_INCOME,
            TAX_RATE_OUTSIDE_ZERO_TO_ONE,
            ZERO_INVESTED_CAPITAL,
            NEGATIVE_INVESTED_CAPITAL,
            START_NOT_A_DATE,
        ],
    },
    readings: &[
        None,
        None,
        None,
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        Some(Reading::Averaged),
    ],
    derived: return_on_invested_capital,
};

fn return_on_invested_capital(computing: &Computing) -> Result<Number, Reasons> {
    let [
        operating_income,
        income_tax_expense,
        pretax_income,
        shareholders_equity,
        short_term_debt,
        long_term_debt,
        cash_and_equivalents,
        short_term_investments,
    ] = reads_with_nothing(
        computing,
        &RETURN_ON_INVESTED_CAPITAL,
        NOTHING_WHERE_NOT_APPLICABLE,
    )?;
    let (rate, capital): (Vec<_>, Vec<_>) = read_at(computing, &RETURN_ON_INVESTED_CAPITAL)
        .into_iter()
        .partition(|(_, concept)| {
            matches!(concept, Concept::IncomeTaxExpense | Concept::PretaxIncome)
        });
    in_one_currency(&[&rate, &capital])?;
    let rate = effective_tax_rate(&income_tax_expense.mean(), &pretax_income.mean())?;
    let average_invested_capital = invested_capital(
        &shareholders_equity,
        &short_term_debt,
        &long_term_debt,
        &cash_and_equivalents,
        &short_term_investments,
    )
    .mean();
    match average_invested_capital.sign() {
        Ordering::Equal => Err(declined(ZERO_INVESTED_CAPITAL)),
        Ordering::Less => Err(declined(NEGATIVE_INVESTED_CAPITAL)),
        Ordering::Greater => Ok(
            net_operating_profit_after_tax(&operating_income.mean(), &rate)
                .divided(&average_invested_capital)
                .expect("the average is above zero"),
        ),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::RETURN_ON_INVESTED_CAPITAL;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &RETURN_ON_INVESTED_CAPITAL.entry;
        assert_eq!(entry.name, "return_on_invested_capital");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        for term in [
            "Operating income over the duration times one less the effective tax rate",
            "income tax expense over pretax income",
            "shareholders' equity plus short-term and long-term debt less cash and \
             short-term investments",
            "the preferred claim included",
            "cash and short-term investments netted",
        ] {
            assert!(entry.meaning.contains(term), "{term}");
        }
        assert_eq!(
            entry.inputs,
            [
                Concept::OperatingIncome,
                Concept::IncomeTaxExpense,
                Concept::PretaxIncome,
                Concept::ShareholdersEquity,
                Concept::ShortTermDebt,
                Concept::LongTermDebt,
                Concept::CashAndEquivalents,
                Concept::ShortTermInvestments
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "non_positive_pretax_income",
                "tax_rate_outside_zero_to_one",
                "zero_invested_capital",
                "negative_invested_capital",
                "start_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
