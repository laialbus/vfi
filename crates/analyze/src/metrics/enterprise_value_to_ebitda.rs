//! EV/EBITDA: enterprise value, averaged over the instants a year opens and
//! closes at, over EBITDA for the year, operating income plus depreciation
//! and amortisation. Its form, its year, its five conditions and how its
//! absence composes are `docs/adr/enterprise-value-and-its-multiples.md`'s,
//! under the method version.
//!
//! It is stated over a year, as
//! `docs/adr/which-duration-precedes-a-duration.md` defines one, so at a
//! duration that is not one it gives the year test's one reason and makes no
//! read. At a year it reads the count, the two debts, cash and short-term
//! investments, each at the opening instant and then the closing instant,
//! then operating income and then depreciation and amortisation at the year,
//! and the close through the one price read, E being the year's end, which is
//! the date of the closing instant: the share-basis rule is asked once and not
//! per figure. Every read is made and none stops another: the reads' reasons,
//! if any, come first in input order, and the price read's follows. Every
//! year's multiple is that year's EBITDA and balances against the one close.
//! It reads no setting and no `preferred_equity`.
//!
//! The numerator is formed in [`super::enterprise_value`], at each of the two
//! instants and before the mean, so it is the mean of the two terms. The
//! denominator is formed in [`super::ebitda`], where the form of EBITDA as
//! EBIT plus depreciation and amortisation is cited, the chapter's pages 49
//! and 50. Neither addition is written here.
//!
//! Source: the chapter [`earnings_multiples_cited`] names, once, for these
//! comments and for the source a reader is shown, read again on 2026-12-30.
//!
//! The form is the chapter's own. Page 46: "Unlike the earnings multiples
//! discussed so far in this chapter, the enterprise value to EBITDA multiple
//! is a firm value multiple." And: "The enterprise value to EBITDA multiple
//! relates the total market value of the firm, net of cash, to the earnings
//! before interest, taxes and depreciation of the firm." The equation beneath
//! it is set as an object whose words the extraction prints one to a line:
//! `Market`, `Value`, `of`, `Equity`, `+`, `Market`, `Value`, `of`, `-Debt`,
//! `Cash`, over `EBITDA`. How the numerator is read from it is
//! [`super::enterprise_value`]'s to say.
//!
//! Cash netted, on the same page: "Since the interest income from the cash is
//! not counted as part of the EBITDA, not netting out the cash will result in
//! an overstatement of the true value to EBITDA multiple." v2's
//! `operating_income` excludes interest and investment income, so the EBITDA
//! formed from it does not count that income either.
//!
//! Leverage, which the equity multiples carry and this one removes. Page 46:
//! "this multiple can be compared far more easily across firms with different
//! financial leverage".
//!
//! The year. Page 47: "LatinWorks is a private firm with an EBITDA of $120
//! million on capital invested of $250 million in the current year". Page 51:
//! "The firm is in stable growth and its operating income is expected to grow
//! 5% a year in perpetuity." Page 55, of the dataset: "multiples and
//! fundamentals by industry group in the United States for the most recent
//! year". A quarter's EBITDA under the same enterprise value would give about
//! four times a year's multiple with nothing to mark it.
//!
//! Beside it, the survey [`crate::settings::sources::survey_cited`] names,
//! once, read again the same day. The
//! sentence that opens at the foot of page 59, "When buying a business,", and
//! runs on at the head of page 60: "as opposed to just the equity in the
//! business, it is common to examine the value of the firm as a multiple of
//! the operating income or the earnings before interest, taxes, depreciation
//! and amortization (EBITDA)."
//!
//! What no source fixes, and the record decides. A zero EBITDA as a
//! condition. An enterprise value of zero or below as a condition. And every
//! balance averaged, where
//! `docs/adr/which-other-period-a-metric-reads.md`'s rule reaches it as
//! written, "Every other metric that pairs a flow with a balance reads the
//! average": the averaged term is the value of the firm at no date, and where
//! the count or net debt rose over the year it is understated, so the
//! multiple reads low, which flatters. What the record decides of the term
//! itself is [`super::enterprise_value`]'s to say.
//!
//! The rule is asked with E at the year's end and does not see the opening
//! count: a split dated after the opening instant and before E passes it,
//! and the average then mixes two share bases in the equity part of the
//! term. The record leaves that open, and the averaging beside it, each to a
//! superseding record of its own.
//!
//! What no check can see: v2 reads `depreciation_and_amortization` from the
//! cash flow statement's reconciliation where the income statement does not
//! present it. A charge in that line that `operating_income` never bore is
//! added back all the same, EBITDA is then overstated, and the multiple reads
//! low.
//!
//! By kind: `operating_income` applies to `operating` and `reit` filers
//! alone, so a `bank`, an `insurer` and an `investment_company` are absent
//! with `input_not_applicable` for it. A `reit`'s `short_term_investments`
//! contribute nothing, so securities it holds outside cash are not netted.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::capital::NOTHING_WHERE_NOT_APPLICABLE;
use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::ebitda::{WHAT_EBITDA_ADDS_BACK, ZERO_EBITDA, ebitda};
use super::enterprise_value::{
    A_LOWER_MULTIPLE, A_SMALLER_HOLDING, ALL_CASH_IS_TAKEN_OFF, BLANK_WITHOUT_THE_BALANCES,
    DEBT_AND_CASH_ARE_AVERAGES, DEBT_AS_THE_BOOKS_HAVE_IT, NON_POSITIVE_ENTERPRISE_VALUE,
    OWNED_IN_PART, PENSIONS_AND_LEASES, PREFERRED_IS_NOT_COUNTED, THE_TOOLS_OWN_CHOICES,
    WHAT_A_MULTIPLE_IS, WHAT_ENTERPRISE_VALUE_IS, WHICH_LIES_BEHIND_IT, enterprise_value,
};
use super::market_capitalisation::{
    AN_OLDER_FIGURE, BELOW_EVERY_REAL_FIGURE, BLANK_WITHOUT_A_PRICE, MORE_THAN_ONE_CLASS,
    NON_POSITIVE_SHARES_OUTSTANDING, ONE_ACCOUNT_AND_NOT_ADVICE, THE_COUNT_IS_AN_AVERAGE,
};
use super::price_to_earnings_per_share::earnings_multiples_cited;
use super::price_to_sales::{INVENTED_CLOSING, INVENTED_OPENING, INVENTED_YEAR};
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::reading::{Reading, read_at, reads_with_nothing};
use super::{Computing, Derivation, Entry, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::words::{Example, Invented, Part, Piece, Sentence, Told};

// E, here and below, is `docs/adr/enterprise-value-and-its-multiples.md`.

/// Where the chapter states the form, why cash is taken off, and what debt
/// does and does not do to the multiple.
const VALUE_TO_EBITDA_CITED: &str = earnings_multiples_cited!("46");

/// Where the chapter says what a company owned in part does to the multiple.
const OWNED_IN_PART_CITED: &str = earnings_multiples_cited!("47");

/// Where the chapter's caution on rules of thumb stands.
const RULES_OF_THUMB_CITED: &str = earnings_multiples_cited!("49");

/// Where the chapter says why one company's multiple differs from another's.
const WHY_MULTIPLES_DIFFER_CITED: &str = earnings_multiples_cited!("50");

/// Where the chapter says EBITDA is not a company's cash flow.
const NOT_THE_CASH_FLOW_CITED: &str = earnings_multiples_cited!("53");

/// The author's caution on a level of the multiple.
const RULES_OF_THUMB: Piece = Piece::Quoted {
    words: "rules of thumb should be used with caution",
    cited: RULES_OF_THUMB_CITED,
};

/// EBITDA over the year is below zero. The one rule
/// `docs/adr/market-capitalisation-and-the-equity-multiples.md` settled for a
/// negative denominator decides it: "A multiple is the price paid for a unit
/// of what the denominator measures. Over a negative denominator it is a
/// price for no unit, and its sign is the denominator's, not the price's."
///
/// Beside it, page 46 of the chapter cited above: "there are far fewer firms
/// with negative EBITDA than there are firms with negative earnings per share
/// and thus fewer firms are lost from the analysis." A firm with negative
/// EBITDA is lost from the analysis, and a lost firm is an absent one and not
/// a negative multiple. The cost: every year whose operating loss exceeds its
/// depreciation and amortisation is absent.
const NEGATIVE_EBITDA: &str = "negative_ebitda";

pub(super) const NEGATIVE_EBITDA_SAID: Sentence = Sentence {
    name: NEGATIVE_EBITDA,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[Piece::Said(
        "Earnings before interest, taxes, depreciation and amortization (EBITDA) were below zero \
         for the year.",
    )]),
    // E, "The two denominators", and "The `declined` conditions", "A negative
    // denominator is a condition, and not a signed figure".
    account: Some(Part::Written(&[
        WHAT_EBITDA_ADDS_BACK,
        Piece::Said(
            "Here the company made an operating loss that was more than those charges. This figure \
             is the price of the whole company for each $1 of EBITDA, and there was none to pay \
             for. ",
        ),
        BELOW_EVERY_REAL_FIGURE,
    ])),
};

pub(super) const ENTERPRISE_VALUE_TO_EBITDA: Derivation = Derivation {
    entry: Entry {
        name: "enterprise_value_to_ebitda",
        meaning: "Enterprise value over operating income plus depreciation and amortisation for \
                  the year. Enterprise value is the average, at the instants the year opens and \
                  closes at, of market capitalisation, the unadjusted close at the valuation \
                  date times common shares outstanding, plus net debt, short-term and long-term \
                  debt less cash and equivalents and short-term investments; the preferred claim \
                  and non-controlling interests are not counted.",
        meaning_terms: &[],
        // E, its title and "The names".
        plain_name: Part::Written(&[Piece::Said("Enterprise value to EBITDA")]),
        measures: Part::Written(&[
            // E, "Two metrics and two terms".
            Piece::Said("The price of a whole company, compared with its EBITDA in a year. "),
            WHAT_ENTERPRISE_VALUE_IS,
            // The survey, page 60, "the earnings before interest, taxes,
            // depreciation and amortization (EBITDA)".
            Piece::Said(
                "EBITDA is short for earnings before interest, taxes, depreciation and \
                 amortization. ",
            ),
            WHAT_EBITDA_ADDS_BACK,
            // The form, at 1; E, "Consequences", "Easier", for the debt; and
            // the chapter, page 46.
            Piece::Said(
                "At 1 that price is the same as the year's EBITDA. Debt is counted beside the \
                 shares, and EBITDA is taken before any interest is paid. So Damodaran writes that \
                 the figure ",
            ),
            Piece::Quoted {
                words: "can be compared far more easily across firms with different financial \
                        leverage",
                cited: VALUE_TO_EBITDA_CITED,
            },
            Piece::Said(", which means with more or with less debt. "),
            // Invented, and worked by the derivation.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company has "),
                    Told::Shown(Invented::Amount {
                        of: Concept::SharesOutstanding,
                        at: INVENTED_OPENING,
                        amount: "100",
                    }),
                    Told::Said(" shares, $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::LongTermDebt,
                        at: INVENTED_OPENING,
                        amount: "1000",
                    }),
                    Told::Said(" of debt and $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::CashAndEquivalents,
                        at: INVENTED_OPENING,
                        amount: "200",
                    }),
                    Told::Said(
                        " of cash, the same at the start and the end of the year. Its operating \
                         income is $",
                    ),
                    Told::Shown(Invented::Amount {
                        of: Concept::OperatingIncome,
                        at: INVENTED_YEAR,
                        amount: "800",
                    }),
                    Told::Said(", after $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::DepreciationAndAmortization,
                        at: INVENTED_YEAR,
                        amount: "200",
                    }),
                    Told::Said(" of depreciation and amortization"),
                    Told::Said(". At a share price of $"),
                    Told::Shown(Invented::Close {
                        asked: "2025-06-30",
                        traded: "2025-06-30",
                        close: "60",
                    }),
                    Told::Said(", its enterprise value to EBITDA is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[
                    Invented::Amount {
                        of: Concept::SharesOutstanding,
                        at: INVENTED_CLOSING,
                        amount: "100",
                    },
                    Invented::Amount {
                        of: Concept::LongTermDebt,
                        at: INVENTED_CLOSING,
                        amount: "1000",
                    },
                    Invented::Amount {
                        of: Concept::CashAndEquivalents,
                        at: INVENTED_CLOSING,
                        amount: "200",
                    },
                    Invented::Amount {
                        of: Concept::ShortTermDebt,
                        at: INVENTED_OPENING,
                        amount: "0",
                    },
                    Invented::Amount {
                        of: Concept::ShortTermDebt,
                        at: INVENTED_CLOSING,
                        amount: "0",
                    },
                    Invented::Amount {
                        of: Concept::ShortTermInvestments,
                        at: INVENTED_OPENING,
                        amount: "0",
                    },
                    Invented::Amount {
                        of: Concept::ShortTermInvestments,
                        at: INVENTED_CLOSING,
                        amount: "0",
                    },
                    Invented::Close {
                        asked: "2024-12-31",
                        traded: "2024-12-31",
                        close: "50",
                    },
                ],
                at: INVENTED_YEAR,
            }),
        ]),
        high: Part::Written(&[
            // The form; then the survey, page 60, which speaks of both
            // multiples.
            Piece::Said(
                "A high figure means a high price for each $1 of EBITDA. Damodaran writes of this \
                 figure and of enterprise value to operating income: ",
            ),
            A_LOWER_MULTIPLE,
            WHAT_A_MULTIPLE_IS,
            // The chapter, pages 50 and 49.
            Piece::Said("He also writes of this figure: "),
            Piece::Quoted {
                words: "Other things remaining equal, firms with higher expected growth should \
                        trade at much higher multiples of EBITDA.",
                cited: WHY_MULTIPLES_DIFFER_CITED,
            },
            Piece::Said(" And he adds that "),
            RULES_OF_THUMB,
            Piece::Said("."),
            WHICH_LIES_BEHIND_IT,
            ONE_ACCOUNT_AND_NOT_ADVICE,
        ]),
        low: Part::Written(&[
            // As under a high figure.
            Piece::Said(
                "A low figure means a low price for each $1 of EBITDA. Damodaran writes of this \
                 figure and of enterprise value to operating income: ",
            ),
            A_LOWER_MULTIPLE,
            WHAT_A_MULTIPLE_IS,
            // The survey, page 62, of every multiple: "firms with higher growth
            // rates, less risk and greater cash flow generating potential
            // should trade at higher multiples than firms with lower growth,
            // higher risk and less cash flow potential." Then the chapter,
            // page 50.
            Piece::Said(
                "By his account, slower growth or higher risk goes with a lower figure. He also \
                 writes of this figure: ",
            ),
            Piece::Quoted {
                words: "Other things remaining equal, firms that derive a greater portion of their \
                        EBITDA from depreciation and amortization should trade at lower multiples \
                        of EBITDA than otherwise similar firms.",
                cited: WHY_MULTIPLES_DIFFER_CITED,
            },
            // The chapter, page 49, of companies in the United States at one
            // date.
            Piece::Said(
                " Looking at companies in the United States at one past date, he found a large \
                 number at very low figures, and took from it that ",
            ),
            RULES_OF_THUMB,
            Piece::Said("."),
            WHICH_LIES_BEHIND_IT,
            ONE_ACCOUNT_AND_NOT_ADVICE,
        ]),
        misleads: Part::Written(&[
            // Follows from the definition: what the figure leaves out.
            Piece::Said(
                "It leaves out interest, taxes, depreciation and amortization, so a company with a \
                 figure can still have made a loss. ",
            ),
            // The chapter, page 53; and what capital expenditure is, as
            // `price_to_free_cash_flow` says it.
            Piece::Said(
                "It is sometimes used as if EBITDA were the cash a business brings in. Damodaran \
                 says that ",
            ),
            Piece::Quoted {
                words: "does not really hold up, because many of these firms also tend to have \
                        capital expenditure needs that drain cash flows",
                cited: NOT_THE_CASH_FLOW_CITED,
            },
            Piece::Said(
                ". He writes it of companies that build a great deal. Capital expenditure is what \
                 a company spends on things such as property and equipment. ",
            ),
            // E, "What no check can see", "Whether the depreciation and
            // amortisation read was all charged above operating income."
            Piece::Said(
                "The tool can add back a charge that was never taken off the operating income, and \
                 nothing marks it. EBITDA is then too high and the figure reads low. ",
            ),
            // The same, "What `operating_income` holds."
            Piece::Said(
                "A charge that is not an ordinary one, such as the cost of a restructuring, is \
                 inside the operating income. The tool does not take it out, and the figure is \
                 higher for it. ",
            ),
            OWNED_IN_PART,
            // The chapter, page 47.
            Piece::Said("Damodaran writes that the figure then "),
            Piece::Quoted {
                words: "will be too low, leading it to be categorized as an undervalued stock",
                cited: OWNED_IN_PART_CITED,
            },
            Piece::Said(". "),
            A_SMALLER_HOLDING,
            PREFERRED_IS_NOT_COUNTED,
            PENSIONS_AND_LEASES,
            ALL_CASH_IS_TAKEN_OFF,
            DEBT_AS_THE_BOOKS_HAVE_IT,
            THE_COUNT_IS_AN_AVERAGE,
            DEBT_AND_CASH_ARE_AVERAGES,
            MORE_THAN_ONE_CLASS,
            AN_OLDER_FIGURE,
            // E, "Which periods".
            Piece::Said(
                "It is worked out for a whole year alone, because a quarter's EBITDA against the \
                 same price would give a much higher figure with nothing to mark it. ",
            ),
            // Follows from the definition: for which company it is blank. E,
            // "By kind", for a company silent on the charges.
            Piece::Said(
                "There is no figure where EBITDA was zero or below, or where a company's cash and \
                 short-term investments came to as much as the price of its shares and its debt \
                 together, or more, on average over the year. Where the filings do not give \
                 depreciation and amortization there is none here, while enterprise value to \
                 operating income can still be shown. ",
            ),
            BLANK_WITHOUT_THE_BALANCES,
            BLANK_WITHOUT_A_PRICE,
        ]),
        source: Part::Written(&[
            // The chapter, page 46, twice.
            Piece::Said("Damodaran's book Investment Valuation, which says it "),
            Piece::Quoted {
                words: "relates the total market value of the firm, net of cash, to the earnings \
                        before interest, taxes and depreciation of the firm",
                cited: VALUE_TO_EBITDA_CITED,
            },
            Piece::Said(". He takes the cash off because "),
            Piece::Quoted {
                words: "the interest income from the cash is not counted as part of the EBITDA",
                cited: VALUE_TO_EBITDA_CITED,
            },
            Piece::Said(". "),
            THE_TOOLS_OWN_CHOICES,
        ]),
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[
            Concept::SharesOutstanding,
            Concept::ShortTermDebt,
            Concept::LongTermDebt,
            Concept::CashAndEquivalents,
            Concept::ShortTermInvestments,
            Concept::OperatingIncome,
            Concept::DepreciationAndAmortization,
        ],
        conditions: &[
            NON_POSITIVE_CLOSE,
            NON_POSITIVE_SHARES_OUTSTANDING,
            NON_POSITIVE_ENTERPRISE_VALUE,
            ZERO_EBITDA,
            NEGATIVE_EBITDA,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: &[
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        None,
        None,
    ],
    derived: enterprise_value_to_ebitda,
};

/// The year test, so that a year's price is the only one read, then the
/// reads and the price read side by side, then the market capitalisation
/// term's two conditions where the term is formed, then the averaged
/// enterprise value's one, then EBITDA's two, then the one division.
fn enterprise_value_to_ebitda(computing: &Computing) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let (
        [
            shares_outstanding,
            short_term_debt,
            long_term_debt,
            cash_and_equivalents,
            short_term_investments,
            operating_income,
            depreciation_and_amortization,
        ],
        close,
    ) = beside_the_close(
        reads_with_nothing(
            computing,
            &ENTERPRISE_VALUE_TO_EBITDA,
            NOTHING_WHERE_NOT_APPLICABLE,
        ),
        computing.close_at_valuation_date_beside(&read_at(computing, &ENTERPRISE_VALUE_TO_EBITDA)),
    )?;
    let enterprise_value = enterprise_value(
        &close,
        &shares_outstanding,
        &short_term_debt,
        &long_term_debt,
        &cash_and_equivalents,
        &short_term_investments,
    )?
    .mean();
    if enterprise_value.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_ENTERPRISE_VALUE));
    }
    let ebitda = ebitda(
        &operating_income.mean(),
        &depreciation_and_amortization.mean(),
    );
    match ebitda.sign() {
        Ordering::Equal => Err(declined(ZERO_EBITDA)),
        Ordering::Less => Err(declined(NEGATIVE_EBITDA)),
        Ordering::Greater => Ok(enterprise_value
            .divided(&ebitda)
            .expect("EBITDA is above zero")),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{ENTERPRISE_VALUE_TO_EBITDA, NEGATIVE_EBITDA};
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::date::START_NOT_A_DATE;
    use crate::metrics::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
    use crate::metrics::ebitda::ZERO_EBITDA;
    use crate::metrics::enterprise_value::NON_POSITIVE_ENTERPRISE_VALUE;
    use crate::metrics::enterprise_value_to_ebit::ENTERPRISE_VALUE_TO_EBIT;
    use crate::metrics::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
    use crate::metrics::reading::Reading;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
    use crate::metrics::{DERIVATIONS, Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &ENTERPRISE_VALUE_TO_EBITDA.entry;
        assert_eq!(entry.name, "enterprise_value_to_ebitda");
        assert_eq!(
            entry.meaning,
            "Enterprise value over operating income plus depreciation and amortisation for the \
             year. Enterprise value is the average, at the instants the year opens and closes \
             at, of market capitalisation, the unadjusted close at the valuation date times \
             common shares outstanding, plus net debt, short-term and long-term debt less cash \
             and equivalents and short-term investments; the preferred claim and non-controlling \
             interests are not counted."
        );
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [
                Concept::SharesOutstanding,
                Concept::ShortTermDebt,
                Concept::LongTermDebt,
                Concept::CashAndEquivalents,
                Concept::ShortTermInvestments,
                Concept::OperatingIncome,
                Concept::DepreciationAndAmortization
            ]
        );
        assert_eq!(
            ENTERPRISE_VALUE_TO_EBITDA.readings,
            [
                Some(Reading::Averaged),
                Some(Reading::Averaged),
                Some(Reading::Averaged),
                Some(Reading::Averaged),
                Some(Reading::Averaged),
                None,
                None
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "non_positive_close",
                "non_positive_shares_outstanding",
                "non_positive_enterprise_value",
                "zero_ebitda",
                "negative_ebitda",
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "share_basis_date_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    #[test]
    fn each_condition_it_reaches_is_listed_by_its_one_constant() {
        assert_eq!(
            ENTERPRISE_VALUE_TO_EBITDA.entry.conditions,
            [
                NON_POSITIVE_CLOSE,
                NON_POSITIVE_SHARES_OUTSTANDING,
                NON_POSITIVE_ENTERPRISE_VALUE,
                ZERO_EBITDA,
                NEGATIVE_EBITDA,
                START_NOT_A_DATE,
                END_NOT_A_DATE,
                NOT_A_YEAR,
                OVERLAPS_ANOTHER_YEAR,
                SHARE_BASIS_DATE_NOT_A_DATE,
            ]
        );
    }

    #[test]
    fn it_lists_neither_condition_on_operating_income_alone() {
        for condition in ENTERPRISE_VALUE_TO_EBITDA.entry.declined() {
            assert!(!condition.contains("operating_income"), "{condition}");
        }
    }

    #[test]
    fn it_does_not_read_the_preferred_claim() {
        assert!(
            !ENTERPRISE_VALUE_TO_EBITDA
                .entry
                .inputs
                .contains(&Concept::PreferredEquity)
        );
    }

    #[test]
    fn its_meaning_differs_from_the_other_multiples_in_its_first_sentence_alone() {
        let [this, other] = [
            ENTERPRISE_VALUE_TO_EBITDA.entry.meaning,
            ENTERPRISE_VALUE_TO_EBIT.entry.meaning,
        ]
        .map(|meaning| {
            meaning
                .split_once(". ")
                .expect("a meaning of two sentences")
        });
        assert_ne!(this.0, other.0);
        assert_eq!(this.1, other.1);
    }

    #[test]
    fn its_name_says_neither_common_nor_per_share() {
        let name = ENTERPRISE_VALUE_TO_EBITDA.entry.name;
        assert!(!name.contains("common"));
        assert!(!name.contains("per_share"));
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| derivation.entry.name == ENTERPRISE_VALUE_TO_EBITDA.entry.name)
            .count();
        assert_eq!(named, 1);
    }
}
