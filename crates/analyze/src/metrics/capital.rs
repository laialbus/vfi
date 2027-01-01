//! The capital terms: capital employed, total debt, net debt, invested
//! capital, the effective tax rate and net operating profit after tax, each
//! formed once, here. Every metric that reads one reads it from this module,
//! and none writes any part of one itself. What each term is, is
//! `docs/adr/capital-employed-invested-capital-and-nopat.md`'s, under the
//! method version.
//!
//! Each term is formed at each row its inputs were read at, before any mean,
//! so an averaged term is the average of the term.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::declined;
use super::reading::Reads;
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Part, Piece, Sentence};

/// The paper invested capital and net operating profit after tax come from,
/// by page. The copy is 69 pages, 7,914,220 bytes, sha256
/// `aa3bd7206936ef4f6219c97dcc5bfe358363a6f14c08572731f2a6d37c612af6`, and
/// the number printed on each page is its place in the file. A quotation is
/// as printed, a line's break taken as a space.
macro_rules! cited {
    ($page:literal) => {
        concat!(
            "Damodaran, A., \"Return on Capital (ROC), Return on Invested Capital (ROIC) and ",
            "Return on Equity (ROE): Measurement and Implications\", Stern School of Business, ",
            "New York University, July 2007, ",
            $page,
            ", read on 2026-12-30 at ",
            "https://pages.stern.nyu.edu/~adamodar/pdfiles/papers/returnmeasures.pdf",
        )
    };
}

/// Where the return on invested capital is defined, over the capital at the
/// start of the year.
pub(super) const RETURN_ON_INVESTED_CAPITAL_CITED: &str = cited!("page 7");

/// Where the average of the capital at the two ends of the year is given.
pub(super) const AVERAGE_CAPITAL_CITED: &str = cited!("pages 10 and 11");

/// Where what the return should measure, and that it can fail to, are said.
pub(super) const WHAT_THE_RETURN_IS_FOR_CITED: &str = cited!("page 11");

/// Where what a past charge does to the return is said.
pub(super) const RESTRUCTURING_CHARGE_CITED: &str = cited!("page 14");

/// Where what goodwill is, and does to the return, is said.
pub(super) const GOODWILL_CITED: &str = cited!("page 40");

/// Where the return's form stands on one line.
pub(super) const FORM_ON_ONE_LINE_CITED: &str = cited!("page 65, Table 3");

// K, here and below, is
// `docs/adr/capital-employed-invested-capital-and-nopat.md`, and R is "In
// plain words" of
// `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`, which
// says the returns over these two capitals "go wrong the same way" as one over
// an equity below zero.

/// R's record, "The average, not each balance".
pub(super) const CAPITAL_BELOW_ZERO_AT_ONE_END: Piece = Piece::Shared(&[
    Piece::Said("If the "),
    Piece::Term {
        words: "capital",
        of: Term::Capital,
    },
    Piece::Said(
        " was below zero at the start or at the end but above zero on average, there is a figure, \
         and a ",
    ),
    Piece::Term {
        words: "loss",
        of: Term::Loss,
    },
    Piece::Said(" reads as a loss. "),
]);

/// R's record, "Left open": "A capital just above zero gives a very large
/// return of the right sign".
pub(super) const CAPITAL_JUST_ABOVE_ZERO: Piece = Piece::Shared(&[
    Piece::Said("A "),
    Piece::Term {
        words: "capital",
        of: Term::Capital,
    },
    Piece::Said(" just above zero gives a very large figure, above zero for a "),
    Piece::Term {
        words: "profit",
        of: Term::Profit,
    },
    Piece::Said(" and below zero for a "),
    Piece::Term {
        words: "loss",
        of: Term::Loss,
    },
    Piece::Said(". "),
]);

/// Follows from the definition: which period the capital is read over.
pub(super) const THE_CAPITAL_IS_AN_AVERAGE: Piece = Piece::Shared(&[
    Piece::Said("The "),
    Piece::Term {
        words: "capital",
        of: Term::Capital,
    },
    Piece::Said(
        " is the average of the start and the end of the period, so a change that came and went \
         in between is not seen.",
    ),
]);

/// The average capital employed a metric divides by is zero, and no ratio to
/// zero is defined. Every metric over capital employed is undefined under
/// this one condition.
pub(super) const ZERO_CAPITAL_EMPLOYED: &str = "zero_capital_employed";

pub(super) const ZERO_CAPITAL_EMPLOYED_SAID: Sentence = Sentence {
    name: ZERO_CAPITAL_EMPLOYED,
    carries: &[],
    // R, "What you see instead", said of K's capital employed at zero.
    said: Part::Written(&[Piece::Said(
        "What the company owns, less its bills due within a year, was zero on average over the \
         period.",
    )]),
    // K, "Capital employed"; and R's record, under Alternatives: at zero, "an
    // undefined division".
    account: Some(Part::Written(&[
        Piece::Said("What a company owns, less its bills due within a year, is called its "),
        Piece::Term {
            words: "capital employed",
            of: Term::CapitalEmployed,
        },
        Piece::Said(". The "),
        Piece::Term {
            words: "return",
            of: Term::Return,
        },
        Piece::Said(" on it is the "),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said(" for each dollar of that "),
        Piece::Term {
            words: "capital",
            of: Term::Capital,
        },
        Piece::Said(", and nothing can be divided by zero."),
    ])),
};

/// The average capital employed a metric divides by is below zero. A return
/// over it is profit for no unit of capital, and its sign is the capital's and
/// not the profit's, so a loss would read as a gain. Every metric over capital
/// employed is undefined under this one condition, which is
/// `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`'s.
pub(super) const NEGATIVE_CAPITAL_EMPLOYED: &str = "negative_capital_employed";

pub(super) const NEGATIVE_CAPITAL_EMPLOYED_SAID: Sentence = Sentence {
    name: NEGATIVE_CAPITAL_EMPLOYED,
    carries: &[],
    // R, "What you see instead", said of K's capital employed.
    said: Part::Written(&[Piece::Said(
        "What the company owns, less its bills due within a year, was below zero on average over \
         the period.",
    )]),
    // R, "Why one over a negative equity misleads", of K's capital employed.
    account: Some(Part::Written(&[
        Piece::Said("What a company owns, less its bills due within a year, is called its "),
        Piece::Term {
            words: "capital employed",
            of: Term::CapitalEmployed,
        },
        Piece::Said(
            ". It is below zero where those bills come to more than everything the company owns. \
             Dividing by a number below zero flips the sign, so a ",
        ),
        Piece::Term {
            words: "loss",
            of: Term::Loss,
        },
        Piece::Said(" comes out as a gain."),
    ])),
};

/// The average invested capital a metric divides by is zero, and no ratio to
/// zero is defined. Every metric over invested capital is undefined under
/// this one condition.
pub(super) const ZERO_INVESTED_CAPITAL: &str = "zero_invested_capital";

pub(super) const ZERO_INVESTED_CAPITAL_SAID: Sentence = Sentence {
    name: ZERO_INVESTED_CAPITAL,
    carries: &[],
    // R, "What you see instead", said of K's invested capital at zero.
    said: Part::Written(&[
        Piece::Said("The owners' stake and the "),
        Piece::Term {
            words: "debt",
            of: Term::Debt,
        },
        Piece::Said(", less cash and "),
        Piece::Term {
            words: "short-term investments",
            of: Term::ShortTermInvestments,
        },
        Piece::Said(", came to zero on average over the period."),
    ]),
    // K, "Invested capital"; and R's record, under Alternatives: at zero, "an
    // undefined division".
    account: Some(Part::Written(&[
        Piece::Said("The owners' stake in a company and its "),
        Piece::Term {
            words: "debt",
            of: Term::Debt,
        },
        Piece::Said(", less its cash and "),
        Piece::Term {
            words: "short-term investments",
            of: Term::ShortTermInvestments,
        },
        Piece::Said(", are called its "),
        Piece::Term {
            words: "invested capital",
            of: Term::InvestedCapital,
        },
        Piece::Said(". The "),
        Piece::Term {
            words: "return",
            of: Term::Return,
        },
        Piece::Said(" on it is the "),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said(" for each dollar of that "),
        Piece::Term {
            words: "capital",
            of: Term::Capital,
        },
        Piece::Said(", and nothing can be divided by zero."),
    ])),
};

/// The average invested capital a metric divides by is below zero. A return
/// over it is profit for no unit of capital, and its sign is the capital's and
/// not the profit's, so a loss would read as a gain. Every metric over
/// invested capital is undefined under this one condition, which is
/// `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`'s.
pub(super) const NEGATIVE_INVESTED_CAPITAL: &str = "negative_invested_capital";

pub(super) const NEGATIVE_INVESTED_CAPITAL_SAID: Sentence = Sentence {
    name: NEGATIVE_INVESTED_CAPITAL,
    carries: &[],
    // R, "What you see instead", said of K's invested capital.
    said: Part::Written(&[
        Piece::Said("The owners' stake and the "),
        Piece::Term {
            words: "debt",
            of: Term::Debt,
        },
        Piece::Said(", less cash and "),
        Piece::Term {
            words: "short-term investments",
            of: Term::ShortTermInvestments,
        },
        Piece::Said(", came to below zero on average over the period."),
    ]),
    // K, "Invested capital"; and R, "Why one over a negative equity
    // misleads".
    account: Some(Part::Written(&[
        Piece::Said("The owners' stake in a company and its "),
        Piece::Term {
            words: "debt",
            of: Term::Debt,
        },
        Piece::Said(", less its cash and "),
        Piece::Term {
            words: "short-term investments",
            of: Term::ShortTermInvestments,
        },
        Piece::Said(", are called its "),
        Piece::Term {
            words: "invested capital",
            of: Term::InvestedCapital,
        },
        Piece::Said(
            ". It is below zero where a company's cash and short-term investments come to more \
             than its owners' stake and its debt. Dividing by a number below zero flips the sign, \
             so a ",
        ),
        Piece::Term {
            words: "loss",
            of: Term::Loss,
        },
        Piece::Said(" comes out as a gain."),
    ])),
};

/// Pretax income is zero or negative: there is no profit for the effective
/// tax rate to be a share of.
pub(super) const NON_POSITIVE_PRETAX_INCOME: &str = "non_positive_pretax_income";

pub(super) const NON_POSITIVE_PRETAX_INCOME_SAID: Sentence = Sentence {
    name: NON_POSITIVE_PRETAX_INCOME,
    carries: &[],
    // K, "The effective tax rate at its edges", its first two edges.
    said: Part::Written(&[
        Piece::Said("The company made no "),
        Piece::Term {
            words: "profit before tax",
            of: Term::PretaxIncome,
        },
        Piece::Said(", so there is no "),
        Piece::Term {
            words: "tax rate",
            of: Term::EffectiveTaxRate,
        },
        Piece::Said(" to use."),
    ]),
    // The same, and "No rate is a setting."
    account: Some(Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "tax rate",
            of: Term::EffectiveTaxRate,
        },
        Piece::Said(" here is the part of a company's "),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said(" that is charged as "),
        Piece::Term {
            words: "tax",
            of: Term::IncomeTaxExpense,
        },
        Piece::Said(". Where the "),
        Piece::Term {
            words: "profit before tax",
            of: Term::PretaxIncome,
        },
        Piece::Said(" was zero, or was a "),
        Piece::Term {
            words: "loss",
            of: Term::Loss,
        },
        Piece::Said(
            ", there is no profit for tax to be a part of. The tool does not put another rate in \
             its place.",
        ),
    ])),
};

/// Pretax income is positive and the effective tax rate is below zero or
/// above one, so the period's charge is not a share of its profit.
pub(super) const TAX_RATE_OUTSIDE_ZERO_TO_ONE: &str = "tax_rate_outside_zero_to_one";

pub(super) const TAX_RATE_OUTSIDE_ZERO_TO_ONE_SAID: Sentence = Sentence {
    name: TAX_RATE_OUTSIDE_ZERO_TO_ONE,
    carries: &[],
    // K, "The effective tax rate at its edges", its last two edges.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "tax",
            of: Term::IncomeTaxExpense,
        },
        Piece::Said(" charged was below zero, or was more than the whole "),
        Piece::Term {
            words: "profit before tax",
            of: Term::PretaxIncome,
        },
        Piece::Said("."),
    ]),
    // The same: "A share of a profit lies between none of it and all of it."
    account: Some(Part::Written(&[
        Piece::Said("The part of a "),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said(" that is charged as "),
        Piece::Term {
            words: "tax",
            of: Term::IncomeTaxExpense,
        },
        Piece::Said(
            " lies between none of it and all of it. Outside that, the period's tax is made up \
             mostly of amounts that belong to other periods, so it is not a tax on this period's \
             profit. The tool does not put another rate in its place.",
        ),
    ])),
};

/// The one concept a `NotApplicable` lets contribute nothing, and only inside
/// net debt: short-term investments, which apply to `operating` filers alone.
/// A metric reads it so only where it reads it for net debt. At an instant
/// where it is `NotApplicable` it is summed as nothing, and the instant is
/// still counted. The exception is
/// `docs/adr/canonical-concepts-open-questions.md`'s.
pub(super) const NOTHING_WHERE_NOT_APPLICABLE: Concept = Concept::ShortTermInvestments;

/// Capital employed: total assets less current liabilities, at each instant
/// both were read at. It is the long-term funding of the business, total
/// equity and every non-current liability.
///
/// Source: Atrill, P., and McLaney, E., *Accounting and Finance for
/// Non-Specialists*, 9th ed., Pearson, 2015, the chapter "Analysing and
/// interpreting financial statements", not read from the workspace, which
/// the record reads as stating return on capital employed as operating profit
/// over share capital, reserves and non-current liabilities, a sum equal to
/// total assets less current liabilities.
pub(super) fn capital_employed(total_assets: &Reads, current_liabilities: &Reads) -> Reads {
    total_assets.with(current_liabilities, Number::minus)
}

/// Total debt: short-term debt plus long-term debt, at each instant both were
/// read at.
pub(super) fn total_debt(short_term_debt: &Reads, long_term_debt: &Reads) -> Reads {
    short_term_debt.with(long_term_debt, Number::plus)
}

/// Net debt: total debt less cash and equivalents and less short-term
/// investments, at each instant all four were read at.
///
/// Source: `docs/adr/canonical-concepts-open-questions.md`, which forms net
/// debt in analysis from both cash concepts beside the debt. Damodaran,
/// cited at [`invested_capital`], nets cash and names no marketable
/// securities beside it, so the second netting is that record's.
pub(super) fn net_debt(
    short_term_debt: &Reads,
    long_term_debt: &Reads,
    cash_and_equivalents: &Reads,
    short_term_investments: &Reads,
) -> Reads {
    total_debt(short_term_debt, long_term_debt)
        .with(cash_and_equivalents, Number::minus)
        .with(short_term_investments, Number::minus)
}

/// Invested capital: shareholders' equity plus net debt, at each instant all
/// five were read at. The preferred claim is inside, as shareholders' equity
/// carries it, and the cash whose income operating income excludes is
/// netted.
///
/// Source: the paper [`RETURN_ON_INVESTED_CAPITAL_CITED`] names, page 9, under
/// "II. Invested Capital": "The reason we net out cash is to be consistent
/// with the use of operating income as our measure of earnings. The interest
/// income from cash is not part of operating income."; and
/// [`FORM_ON_ONE_LINE_CITED`], the row for Return on Invested Capital,
/// "Measured as" "EBIT (1-t)/ (BV of Debt + BV of Equity – Cash)".
pub(super) fn invested_capital(
    shareholders_equity: &Reads,
    short_term_debt: &Reads,
    long_term_debt: &Reads,
    cash_and_equivalents: &Reads,
    short_term_investments: &Reads,
) -> Reads {
    shareholders_equity.with(
        &net_debt(
            short_term_debt,
            long_term_debt,
            cash_and_equivalents,
            short_term_investments,
        ),
        Number::plus,
    )
}

/// The effective tax rate: income tax expense over pretax income, over one
/// duration; or the one condition under which it is no share of a profit.
/// Pretax income at or below zero declines under
/// `NON_POSITIVE_PRETAX_INCOME`, and otherwise a rate below zero or above one,
/// the bounds inclusive, under `TAX_RATE_OUTSIDE_ZERO_TO_ONE`. A rate outside
/// the bounds is never clamped and no statutory rate stands in for it.
///
/// Sources: Robinson, T. R., Henry, E., Pirie, W. L., and Broihahn, M. A.,
/// *International Financial Statement Analysis*, 3rd ed., CFA Institute
/// Investment Series, Wiley, 2015, the chapter "Income Taxes", not read from
/// the workspace; and Financial Accounting Standards Board, ASC 740-10-50-12,
/// not read from the workspace. Beside them, Securities and Exchange
/// Commission, Regulation S-X, Rule 4-08(h)(2), 17 CFR 210.4-08(h)(2),
/// <https://www.law.cornell.edu/cfr/text/17/210.4-08>, whose first sentence
/// reads: "In the reconciliation between the amount of reported total income
/// tax expense (benefit) and the amount computed by multiplying the income
/// (loss) before tax by the applicable statutory Federal income tax rate, if
/// no individual reconciling item amounts to more than five percent of the
/// amount computed by multiplying the income before tax by the applicable
/// statutory Federal income tax rate, and the total difference to be
/// reconciled is less than five percent of such computed amount, no
/// reconciliation need be provided unless it would be significant in
/// appraising the trend of earnings." The rate is the filer's own two
/// figures, and no third number enters.
pub(super) fn effective_tax_rate(
    income_tax_expense: &Number,
    pretax_income: &Number,
) -> Result<Number, Reasons> {
    if pretax_income.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_PRETAX_INCOME));
    }
    let rate = income_tax_expense
        .divided(pretax_income)
        .expect("pretax income is positive");
    if rate.sign() == Ordering::Less || Number::one().minus(&rate).sign() == Ordering::Less {
        return Err(declined(TAX_RATE_OUTSIDE_ZERO_TO_ONE));
    }
    Ok(rate)
}

/// Net operating profit after tax: operating income times one less the
/// effective tax rate, over one duration.
///
/// Source: [`RETURN_ON_INVESTED_CAPITAL_CITED`], under "a. Return on
/// Invested Capital", introduced by "In practice, it is usually defined as
/// follows", whose formula, its layout flattened, reads "Return on Capital
/// (ROIC) = Operating Income t (1 - tax rate) Book Value of Invested Capital
/// t - 1", the last term its divisor.
pub(super) fn net_operating_profit_after_tax(
    operating_income: &Number,
    effective_tax_rate: &Number,
) -> Number {
    operating_income.times(&Number::one().minus(effective_tax_rate))
}

#[cfg(test)]
mod tests {
    use crate::metrics::DERIVATIONS;

    /// Each condition at a zero divisor, beside its twin below zero, as
    /// `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`
    /// pairs them.
    const TWINS: [(&str, &str); 5] = [
        (
            "zero_average_shareholders_equity",
            "negative_average_shareholders_equity",
        ),
        ("zero_common_equity", "negative_common_equity"),
        ("zero_capital_employed", "negative_capital_employed"),
        ("zero_invested_capital", "negative_invested_capital"),
        (
            "zero_earnings_per_share_diluted",
            "negative_earnings_per_share_diluted",
        ),
    ];

    #[test]
    fn every_entry_that_lists_one_of_the_five_zero_conditions_lists_its_twin_immediately_after_it()
    {
        for (zero, negative) in TWINS {
            let mut listing = 0;
            for derivation in DERIVATIONS {
                let conditions = derivation.entry.conditions;
                for (at, condition) in conditions.iter().enumerate() {
                    if *condition == zero {
                        listing += 1;
                        assert_eq!(
                            conditions.get(at + 1),
                            Some(&negative),
                            "{}: {zero}",
                            derivation.entry.name
                        );
                    }
                }
            }
            assert!(listing > 0, "{zero} is listed by no entry");
        }
    }
}
