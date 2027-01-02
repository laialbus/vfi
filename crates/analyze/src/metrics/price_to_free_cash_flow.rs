//! Price/free cash flow: market capitalisation, the unadjusted close at the
//! valuation date times the average of common shares outstanding at the
//! instants a year opens and closes at, over free cash flow for the year,
//! operating cash flow less capital expenditure. Its form, its year, its four
//! conditions and how its absence composes are
//! `docs/adr/market-capitalisation-and-the-equity-multiples.md`'s, under the
//! method version.
//!
//! No copy the task opens defines the multiple. Its form, market
//! capitalisation over free cash flow, and its year are the record's own
//! decisions, on `docs/adr/discounted-cash-flow-and-margin-of-safety.md`'s
//! naming of "the price/free-cash-flow multiple" and its placing of free cash
//! flow in the one module. The record sets the market value of equity over
//! the flow for three reasons. It reuses the one term and the one module, so
//! no second product and no second subtraction is written. v2 carries no free
//! cash flow per share, and the close over free cash flow per share, divided
//! by the same count, is the same exact number by one more division. And the
//! flow is the firm's while the numerator is equity alone, as the chapter
//! cited below says of price/sales. The year is the record's too, for
//! price/sales' reason: a quarter's flow would give about four times a year's
//! multiple with nothing to mark it.
//!
//! It is stated over a year, as
//! `docs/adr/which-duration-precedes-a-duration.md` defines one, so at a
//! duration that is not one it gives the year test's one reason and makes no
//! read. At a year it reads the count at the opening instant and then the
//! closing instant, then operating cash flow and capital expenditure at the
//! year, and the close through the one price read, E being the year's end,
//! which is the date of the closing instant: the share-basis rule is asked
//! once and not per figure. Every read is made and none stops another: the
//! reads' reasons, if any, come first in input order, and the price read's
//! follows. Every year's multiple is that year's free cash flow against the
//! one close. It reads no setting.
//!
//! The numerator is formed in [`super::market_capitalisation`], at each
//! instant the count was read at and before the mean, so it is the mean of
//! the two terms. The denominator is formed in [`super::free_cash_flow`],
//! where its form is cited, the Commission's C&DI 102.07, and nothing more is
//! opened for it here. Neither the product nor the subtraction is written
//! here.
//!
//! Source of the reasons the record borrows: the chapter
//! [`super::price_to_sales`] names, once, for these comments too and for the
//! caution a reader is shown.
//! Page 2, for the third reason: "The price to sales ratio divides an equity
//! value by revenues that are generated for the firm. Consequently, it will
//! yield lower values for more highly levered firms". Page 1 is quoted at the
//! negative condition below.
//!
//! The averaged count is `docs/adr/which-other-period-a-metric-reads.md`'s
//! rule as written, "Every other metric that pairs a flow with a balance
//! reads the average", read as reaching a count the price multiplies. Its
//! cost is the record's to name: the averaged term is the market value at no
//! date, and where the count rose over the year it is understated, so the
//! multiple reads low, which flatters. The rule is asked with E at the
//! year's end and does not see the opening count: a split dated after the
//! opening instant and before E passes it, and the average then mixes two
//! share bases. The record leaves both open, each to a superseding record of
//! its own.
//!
//! What no check can see: leverage. The flow is the firm's, before debt
//! service where the filer classifies interest in financing, and the
//! numerator is equity alone, so the multiple reads lower for a more levered
//! filer, as the chapter's page 2, quoted above, says of price/sales.
//!
//! And the kind, where the method is weakest. Damodaran, A., *Valuation
//! Approaches and Metrics: A Survey of the Theory and Evidence*, Stern School
//! of Business, New York University, November 2006,
//! <https://pages.stern.nyu.edu/~adamodar/pdfiles/papers/valuesurvey.pdf>, 77
//! pages, 1,602,127 bytes, sha256
//! `9bb7f22c1a7a6b10e37421e126ff0c07b062425fe0b1f23d409516c3386897eb`. Page
//! 15: "estimating capital expenditures and working capital for a bank, an
//! investment bank or an insurance company is difficult to do." The
//! discounted cash flow record says of the same flow that a bank's operating
//! cash flow carries flows that are its business and not its reinvestment.
//! So for a `bank`, an `insurer` or an `investment_company` the figure is
//! computed and its error has no known direction.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::free_cash_flow::{FREE_CASH_FLOW_FORM, ZERO_FREE_CASH_FLOW, free_cash_flow};
use super::market_capitalisation::{
    AN_OLDER_FIGURE, BELOW_EVERY_REAL_FIGURE, BLANK_WITHOUT_A_PRICE, MORE_THAN_ONE_CLASS,
    NON_POSITIVE_SHARES_OUTSTANDING, THE_COUNT_IS_AN_AVERAGE, market_capitalisation,
};
use super::price_to_sales::{
    INVENTED_CLOSING, INVENTED_OPENING, INVENTED_YEAR, LOWER_FOR_MORE_LEVERED,
};
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::reading::{Reading, read_at, reads};
use super::{Computing, Derivation, Entry, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Sentence, Told};

/// Free cash flow over the year is below zero. No source states the multiple
/// at a negative denominator. Page 1 of the chapter cited above says of the
/// other multiples: "unlike earnings and book value ratios, which can become
/// negative for many firms and thus not meaningful, revenue multiples are
/// available even for the most troubled firms and for very young firms." The
/// record applies "not meaningful" here as its own decision, for one rule
/// over four multiples: a negative multiple is a price for no unit of free
/// cash flow, and its sign is the denominator's and not the price's. Stored
/// as a figure it would sort below every real multiple.
///
/// The condition is this metric's own. It is not the discounted cash flow
/// value's `non_positive_free_cash_flow`, which holds at zero too, where this
/// metric reaches [`ZERO_FREE_CASH_FLOW`].
const NEGATIVE_FREE_CASH_FLOW: &str = "negative_free_cash_flow";

pub(super) const NEGATIVE_FREE_CASH_FLOW_SAID: Sentence = Sentence {
    name: NEGATIVE_FREE_CASH_FLOW,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Free cash flow",
            of: Term::FreeCashFlow,
        },
        Piece::Said(" for the year was below zero."),
    ]),
    account: Some(Part::Written(&[
        // `docs/adr/discounted-cash-flow-and-margin-of-safety.md`, "Free cash
        // flow, formed once", in the words of `canonical-concepts`; and M,
        // "The `declined` conditions", "The cost."
        Piece::Said(
            "The company spent more on property, equipment and software than its business brought \
             in. That can happen in a year of heavy investment. This figure is the price paid for \
             each $1 of ",
        ),
        Piece::Term {
            words: "free cash flow",
            of: Term::FreeCashFlow,
        },
        Piece::Said(", and here there was none to pay for. "),
        // M, the same, "The one reason."
        BELOW_EVERY_REAL_FIGURE,
    ])),
};

pub(super) const PRICE_TO_FREE_CASH_FLOW: Derivation = Derivation {
    entry: Entry {
        name: "price_to_free_cash_flow",
        meaning: "Market capitalisation, the unadjusted close at the valuation date times the \
                  average of common shares outstanding at the instants the year opens and closes \
                  at, over free cash flow for the year, operating cash flow less capital \
                  expenditure.",
        meaning_terms: &[
            Term::MarketCapitalisation,
            Term::UnadjustedClose,
            Term::ValuationDate,
            Term::SharesOutstanding,
            Term::Instant,
            Term::FreeCashFlow,
            Term::OperatingCashFlow,
            Term::CapitalExpenditure,
        ],
        // M, here and below, is as `market_capitalisation.rs` has it, and F is
        // `docs/adr/discounted-cash-flow-and-margin-of-safety.md`. M, "The
        // derivations, in formula order".
        plain_name: Part::Written(&[Piece::Said("Price to free cash flow")]),
        measures: Part::Written(&[
            // M, "Four metrics and one term"; F, "Free cash flow, formed
            // once", as `dividend_payout_on_free_cash_flow` says it; and the
            // form, at 1.
            Piece::Said("What all of a company's "),
            Piece::Term {
                words: "common shares",
                of: Term::Common,
            },
            Piece::Said(" are worth at the "),
            Piece::Term {
                words: "share price",
                of: Term::SharePrice,
            },
            Piece::Said(", compared with its "),
            Piece::Term {
                words: "free cash flow",
                of: Term::FreeCashFlow,
            },
            Piece::Said(
                " in a year. Free cash flow is the cash a company's business brings in, less what \
                 it spends on property, equipment and software. At 1 the two are the same. ",
            ),
            // M, "The proof the implementing tasks bring", its worked case.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company has "),
                    Told::Shown(Invented::Amount {
                        of: Concept::SharesOutstanding,
                        at: INVENTED_OPENING,
                        amount: "90",
                    }),
                    Told::Said(" "),
                    Told::Term {
                        words: "shares",
                        of: Term::Share,
                    },
                    Told::Said(" at the start of the year and "),
                    Told::Shown(Invented::Amount {
                        of: Concept::SharesOutstanding,
                        at: INVENTED_CLOSING,
                        amount: "110",
                    }),
                    Told::Said(" at its end. In the year its business brings in $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::OperatingCashFlow,
                        at: INVENTED_YEAR,
                        amount: "800",
                    }),
                    Told::Said(" of cash, and it spends $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::CapitalExpenditure,
                        at: INVENTED_YEAR,
                        amount: "300",
                    }),
                    Told::Said(" on equipment. At a share price of $"),
                    Told::Shown(Invented::Close {
                        asked: "2025-06-30",
                        traded: "2025-06-30",
                        close: "60",
                    }),
                    Told::Said(", its price to free cash flow is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[Invented::Close {
                    asked: "2024-12-31",
                    traded: "2024-12-31",
                    close: "50",
                }],
                at: INVENTED_YEAR,
            }),
        ]),
        high: Part::Written(&[
            // The form.
            Piece::Said("A high figure means a high price for each $1 of "),
            Piece::Term {
                words: "free cash flow",
                of: Term::FreeCashFlow,
            },
            Piece::Said(". "),
            // The plain-words record's review, its third condition.
            Piece::Said(
                "Beyond that, the tool does not know how to read a high figure. No source it has \
                 read for this figure says.",
            ),
        ]),
        low: Part::Written(&[
            // The form.
            Piece::Said("A low figure means a low price for each $1 of "),
            Piece::Term {
                words: "free cash flow",
                of: Term::FreeCashFlow,
            },
            Piece::Said(". "),
            // The plain-words record's review, its third condition.
            Piece::Said(
                "Beyond that, the tool does not know how to read a low figure. No source it has \
                 read for this figure says.",
            ),
        ]),
        misleads: Part::Written(&[
            // F, "What no check can see", "One year's flow as the base."; and
            // M, "The `declined` conditions", "The cost."
            Piece::Said(
                "It moves with how much a company invests, and not only with its price. A year of \
                 heavy spending on equipment leaves little ",
            ),
            Piece::Term {
                words: "free cash flow",
                of: Term::FreeCashFlow,
            },
            Piece::Said(" and a high figure, or none, and then there is no figure. "),
            // M, "What no check can see", "Leverage."; the chapter
            // `price_to_sales` names, page 2, said there of price to sales.
            Piece::Said("A company with more "),
            Piece::Term {
                words: "debt",
                of: Term::Debt,
            },
            Piece::Said(" reads lower, because the price is of the "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(" alone and the cash is of the whole company. Damodaran writes of "),
            Piece::Term {
                words: "price to sales",
                of: Term::PriceToSales,
            },
            Piece::Said(", which is built the same way, that it "),
            LOWER_FOR_MORE_LEVERED,
            Piece::Said(". "),
            THE_COUNT_IS_AN_AVERAGE,
            MORE_THAN_ONE_CLASS,
            // M, "By kind".
            Piece::Said("For a "),
            Piece::Term {
                words: "bank",
                of: Term::Bank,
            },
            Piece::Said(", an "),
            Piece::Term {
                words: "insurer",
                of: Term::Insurer,
            },
            Piece::Said(" or an "),
            Piece::Term {
                words: "investment company",
                of: Term::InvestmentCompany,
            },
            Piece::Said(
                ", the cash that moves through its operations is partly its business itself, so \
                 the figure does not compare with a shop's. The tool still works it out, and does \
                 not know which way that makes it wrong. ",
            ),
            AN_OLDER_FIGURE,
            // M, "Which periods".
            Piece::Said("It is worked out for a whole year alone, because a "),
            Piece::Term {
                words: "quarter",
                of: Term::Quarter,
            },
            Piece::Said(
                "'s cash against the same price would give a much higher figure with nothing to \
                 mark it. ",
            ),
            // Follows from the definition: for which company it is blank. And
            // F, "No term contributes nothing."
            Piece::Said("There is no figure where free cash flow was zero or below, or where the "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(
                " do not say what the company spent on property and equipment, or do not give the \
                 number of shares at both ends of the year. ",
            ),
            BLANK_WITHOUT_A_PRICE,
        ]),
        source: Part::Written(&[
            // M, "Price/free cash flow's form is this record's own decision."
            Piece::Said(
                "No source opened for this figure defines it. The form is the tool's own. It sets \
                 what the ",
            ),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(" are worth against "),
            Piece::Term {
                words: "free cash flow",
                of: Term::FreeCashFlow,
            },
            Piece::Said(", as "),
            Piece::Term {
                words: "price to sales",
                of: Term::PriceToSales,
            },
            Piece::Said(" sets it against "),
            Piece::Term {
                words: "sales",
                of: Term::Revenue,
            },
            Piece::Said(". "),
            // F, "Free cash flow, formed once", "The source."
            Piece::Said(
                "What free cash flow is comes from the United States Securities and Exchange \
                 Commission, which says it is ",
            ),
            FREE_CASH_FLOW_FORM,
            Piece::Said("."),
        ]),
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[
            Concept::SharesOutstanding,
            Concept::OperatingCashFlow,
            Concept::CapitalExpenditure,
        ],
        conditions: &[
            NON_POSITIVE_CLOSE,
            NON_POSITIVE_SHARES_OUTSTANDING,
            ZERO_FREE_CASH_FLOW,
            NEGATIVE_FREE_CASH_FLOW,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: &[Some(Reading::Averaged), None, None],
    derived: price_to_free_cash_flow,
};

/// The year test, so that a year's price is the only one read, then the
/// reads and the price read side by side, then the term's two conditions,
/// then free cash flow's two, then the one division.
fn price_to_free_cash_flow(computing: &Computing) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let ([shares_outstanding, operating_cash_flow, capital_expenditure], close) = beside_the_close(
        reads(computing, &PRICE_TO_FREE_CASH_FLOW),
        computing.close_at_valuation_date_beside(&read_at(computing, &PRICE_TO_FREE_CASH_FLOW)),
    )?;
    let market_capitalisation = market_capitalisation(&close, &shares_outstanding)?.mean();
    let free_cash_flow = free_cash_flow(&operating_cash_flow.mean(), &capital_expenditure.mean());
    match free_cash_flow.sign() {
        Ordering::Equal => Err(declined(ZERO_FREE_CASH_FLOW)),
        Ordering::Less => Err(declined(NEGATIVE_FREE_CASH_FLOW)),
        Ordering::Greater => Ok(market_capitalisation
            .divided(&free_cash_flow)
            .expect("free cash flow is above zero")),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{NEGATIVE_FREE_CASH_FLOW, PRICE_TO_FREE_CASH_FLOW};
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::date::START_NOT_A_DATE;
    use crate::metrics::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
    use crate::metrics::discounted_cash_flow_value_per_share::NON_POSITIVE_FREE_CASH_FLOW;
    use crate::metrics::free_cash_flow::ZERO_FREE_CASH_FLOW;
    use crate::metrics::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
    use crate::metrics::reading::Reading;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
    use crate::metrics::{DERIVATIONS, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PRICE_TO_FREE_CASH_FLOW.entry;
        assert_eq!(entry.name, "price_to_free_cash_flow");
        assert_eq!(
            entry.meaning,
            "Market capitalisation, the unadjusted close at the valuation date times the average \
             of common shares outstanding at the instants the year opens and closes at, over free \
             cash flow for the year, operating cash flow less capital expenditure."
        );
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [
                Concept::SharesOutstanding,
                Concept::OperatingCashFlow,
                Concept::CapitalExpenditure
            ]
        );
        assert_eq!(
            PRICE_TO_FREE_CASH_FLOW.readings,
            [Some(Reading::Averaged), None, None]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "non_positive_close",
                "non_positive_shares_outstanding",
                "zero_free_cash_flow",
                "negative_free_cash_flow",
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
            PRICE_TO_FREE_CASH_FLOW.entry.conditions,
            [
                NON_POSITIVE_CLOSE,
                NON_POSITIVE_SHARES_OUTSTANDING,
                ZERO_FREE_CASH_FLOW,
                NEGATIVE_FREE_CASH_FLOW,
                START_NOT_A_DATE,
                END_NOT_A_DATE,
                NOT_A_YEAR,
                OVERLAPS_ANOTHER_YEAR,
                SHARE_BASIS_DATE_NOT_A_DATE,
            ]
        );
    }

    #[test]
    fn its_negative_condition_is_its_own_and_not_the_discounted_cash_flow_values() {
        let conditions = PRICE_TO_FREE_CASH_FLOW.entry.conditions;
        assert!(conditions.contains(&NEGATIVE_FREE_CASH_FLOW));
        assert!(!conditions.contains(&NON_POSITIVE_FREE_CASH_FLOW));
        assert_ne!(NEGATIVE_FREE_CASH_FLOW, NON_POSITIVE_FREE_CASH_FLOW);
    }

    #[test]
    fn its_name_says_neither_common_nor_per_share_and_its_meaning_says_common_shares() {
        let entry = &PRICE_TO_FREE_CASH_FLOW.entry;
        assert!(!entry.name.contains("common"));
        assert!(!entry.name.contains("per_share"));
        assert!(entry.meaning.contains("common shares outstanding"));
        for unread in [Concept::DilutedSharesWeightedAverage, Concept::NetIncome] {
            assert!(!entry.inputs.contains(&unread), "{unread:?}");
        }
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| derivation.entry.name == PRICE_TO_FREE_CASH_FLOW.entry.name)
            .count();
        assert_eq!(named, 1);
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &PRICE_TO_FREE_CASH_FLOW.entry;
        let used = [
            ("Market capitalisation", Term::MarketCapitalisation),
            ("unadjusted close", Term::UnadjustedClose),
            ("valuation date", Term::ValuationDate),
            ("common shares outstanding", Term::SharesOutstanding),
            ("instants", Term::Instant),
            ("free cash flow", Term::FreeCashFlow),
            ("operating cash flow", Term::OperatingCashFlow),
            ("capital expenditure", Term::CapitalExpenditure),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
