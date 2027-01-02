//! Altman's fourth ratio: market capitalisation as a fraction of total
//! liabilities, the count and the liabilities each at the instant the year
//! closes at. The ratio is formed in `altman.rs`, which names its source and
//! cites its form, and is stated over a year as `docs/adr/altman-z-score.md`
//! fixes it. Pages below are that source's, as `altman.rs` locates them.
//!
//! The one ratio of Altman's that reads a price. Page 18: "The majority of
//! increase in average Z-Scores was due to the dramatic climb in stock prices
//! and its impact on X4." Page 22 says "the original model is only applicable
//! to publicly traded entities (since X1 requires stock price data)", which
//! the record calls a slip: by page 9's definitions the ratio that needs a
//! price is X4.
//!
//! The price is the close at the valuation date, which is the record's own
//! decision, the copy stating no date. Where it is absent nothing stands in
//! for it, a book value of equity included: the sentence that opens at the
//! foot of page 22, "And, to be perfectly correct, the Z-Score model is a
//! publicly traded firm model and ad hoc", runs on at the head of page 25,
//! "adjustments are not scientifically valid.", page 23 holding a table and
//! page 24 nothing the extraction gives.
//!
//! A fraction of one and no multiple: the copy writes the ratio as a
//! percentage. Page 13, Table 1, gives the two groups' means for X4 as
//! `40.1%` and `247.7%`.
//!
//! What no check can see:
//!
//! - The count is the closing instant's and the close the valuation date's,
//!   so the market value of equity is no value the market stated at the
//!   balance sheet's date. The figure moves with the close, as page 18 says
//!   above, and an old year's ratio stands beside today's close with nothing
//!   to mark it.
//! - The operating lease obligation is inside `total_liabilities`, which the
//!   copy's sample predates.
//! - The ratio is computed for a `bank`, an `insurer` and an
//!   `investment_company`, whose liabilities are mostly deposits or reserves
//!   and which have no score.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::altman::{
    FITTED_ON_MANUFACTURERS, NEGATIVE_TOTAL_LIABILITIES, ONE_AUTHORS_METHOD,
    ZERO_TOTAL_LIABILITIES, market_value_of_equity_to_total_liabilities,
};
use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::reading::{read_at, reads};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::constants::altman::{ALTMAN_FUNCTION_CITED, ALTMAN_MARKET_VALUE_OF_EQUITY_CITED};
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Told};

/// The year the example is worked over, and the instant it closes at.
const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");
const INVENTED_CLOSE: Dated = Dated::At("2024-12-31");

pub(super) const ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES: Derivation = Derivation {
    entry: Entry {
        name: "altman_market_value_of_equity_to_total_liabilities",
        meaning: "Altman's fourth ratio, as a fraction of one: market capitalisation, the \
                  unadjusted close at the valuation date times common shares outstanding at the \
                  instant the year closes at, over total liabilities at that instant. The \
                  preferred claim is not counted.",
        meaning_terms: &[
            Term::FractionOfOne,
            Term::MarketCapitalisation,
            Term::UnadjustedClose,
            Term::ValuationDate,
            Term::SharesOutstanding,
            Term::Instant,
            Term::TotalLiabilities,
            Term::PreferredClaim,
        ],
        // The copy's page 9, X4.
        plain_name: Part::Written(&[
            Piece::Said("Altman's "),
            Piece::Term {
                words: "market value",
                of: Term::MarketCapitalisation,
            },
            Piece::Said(" of "),
            Piece::Term {
                words: "equity",
                of: Term::Equity,
            },
            Piece::Said(" to "),
            Piece::Term {
                words: "total liabilities",
                of: Term::TotalLiabilities,
            },
        ]),
        measures: Part::Written(&[
            // The copy's page 9, X4, and the record, "The five ratios, in
            // formula order". The form, at 1.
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
            Piece::Said(", compared with everything it owes. At 1 the two are the same. "),
            // The copy's page 11.
            Piece::Said("Altman writes that it "),
            Piece::Quoted {
                words: "shows how much the firm’s assets can decline in value (measured by market \
                        value of equity plus debt) before the liabilities exceed the assets and \
                        the firm becomes insolvent",
                cited: ALTMAN_MARKET_VALUE_OF_EQUITY_CITED,
            },
            Piece::Beside(&[
                Term::TotalAssets,
                Term::MarketCapitalisation,
                Term::Market,
                Term::Equity,
                Term::Debt,
                Term::TotalLiabilities,
            ]),
            Piece::Said(". "),
            // The copy's page 9, "The final discriminant function".
            Piece::Said("It is one of the ratios in "),
            Piece::Term {
                words: "Altman's Z-score",
                of: Term::AltmanZScore,
            },
            Piece::Said(". "),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company with "),
                    Told::Shown(Invented::Amount {
                        of: Concept::SharesOutstanding,
                        at: INVENTED_CLOSE,
                        amount: "10",
                    }),
                    Told::Said(" "),
                    Told::Term {
                        words: "shares",
                        of: Term::Share,
                    },
                    Told::Said(" at a price of $"),
                    Told::Shown(Invented::Close {
                        asked: "2025-06-30",
                        traded: "2025-06-30",
                        close: "60",
                    }),
                    Told::Said(" and "),
                    Told::Term {
                        words: "total liabilities",
                        of: Term::TotalLiabilities,
                    },
                    Told::Said(" of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::TotalLiabilities,
                        at: INVENTED_CLOSE,
                        amount: "500",
                    }),
                    Told::Said(" has a figure of "),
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
        // The copy's page 11, the sentence quoted above.
        high: Part::Written(&[Piece::Said(
            "By Altman's account, the higher the figure, the further what a company owns can fall \
             in value before it owes more than it owns.",
        )]),
        // The same sentence, read at its other end.
        low: Part::Written(&[Piece::Said(
            "By Altman's account, the lower the figure, the less what a company owns can fall in \
             value before it owes more than it owns.",
        )]),
        misleads: Part::Written(&[
            // The record, "What no check can see", on the pair's dates.
            Piece::Said("The number of "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(
                " and the amount owed are from the last day of the company's year, and the ",
            ),
            Piece::Term {
                words: "share price",
                of: Term::SharePrice,
            },
            Piece::Said(
                " is from the day chosen for prices. So the figure moves with the share price, and \
                 an old year's figure can stand beside a much later price. ",
            ),
            // The record, "Where the copy and the accepted records do not say
            // one thing", on the preferred claim.
            Piece::Said("Altman counts "),
            Piece::Term {
                words: "preferred shares",
                of: Term::PreferredStock,
            },
            Piece::Said(
                " too and the tool does not, so for a company that has them the figure is lower \
                 than his would be. ",
            ),
            FITTED_ON_MANUFACTURERS,
            // The record, "By kind".
            Piece::Said("It is worked out for "),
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
            Piece::Said(" too, and the tool cannot say whether it means the same for them. "),
            // Follows from the definition: for which company it is blank.
            Piece::Said("There is no figure without a share price, or for a company with no "),
            Piece::Term {
                words: "liabilities",
                of: Term::TotalLiabilities,
            },
            Piece::Said("."),
        ]),
        source: Part::Written(&[
            // The copy's page 9.
            Piece::Said("Altman's own later paper on his "),
            Piece::Term {
                words: "Z-score",
                of: Term::AltmanZScore,
            },
            Piece::Said(", which has it as "),
            Piece::Quoted {
                words: "market value equity/book value of total liabilities",
                cited: ALTMAN_FUNCTION_CITED,
            },
            Piece::Beside(&[
                Term::MarketCapitalisation,
                Term::Market,
                Term::Equity,
                Term::BookValue,
                Term::TotalLiabilities,
            ]),
            ONE_AUTHORS_METHOD,
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::SharesOutstanding, Concept::TotalLiabilities],
        conditions: &[
            NON_POSITIVE_CLOSE,
            NON_POSITIVE_SHARES_OUTSTANDING,
            ZERO_TOTAL_LIABILITIES,
            NEGATIVE_TOTAL_LIABILITIES,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: &[Some(Reading::Closing), Some(Reading::Closing)],
    derived: altman_market_value_of_equity_to_total_liabilities,
};

fn altman_market_value_of_equity_to_total_liabilities(
    computing: &Computing,
) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let ([shares_outstanding, total_liabilities], close) = beside_the_close(
        reads(
            computing,
            &ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES,
        ),
        computing.close_at_valuation_date_beside(&read_at(
            computing,
            &ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES,
        )),
    )?;
    market_value_of_equity_to_total_liabilities(
        &close,
        &shares_outstanding,
        &total_liabilities.mean(),
    )
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES.entry;
        assert_eq!(
            entry.name,
            "altman_market_value_of_equity_to_total_liabilities"
        );
        assert!(!entry.name.contains("common"));
        assert!(!entry.name.contains("per_share"));
        assert_eq!(
            entry.meaning,
            "Altman's fourth ratio, as a fraction of one: market capitalisation, the unadjusted \
             close at the valuation date times common shares outstanding at the instant the year \
             closes at, over total liabilities at that instant. The preferred claim is not \
             counted."
        );
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [Concept::SharesOutstanding, Concept::TotalLiabilities]
        );
        assert_eq!(
            ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES.readings,
            [Some(Reading::Closing), Some(Reading::Closing)]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "non_positive_close",
                "non_positive_shares_outstanding",
                "zero_total_liabilities",
                "negative_total_liabilities",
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
    fn it_reads_neither_the_preferred_claim_nor_debt_nor_total_assets() {
        let entry = &ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES.entry;
        for unread in [
            Concept::PreferredEquity,
            Concept::ShortTermDebt,
            Concept::LongTermDebt,
            Concept::TotalAssets,
        ] {
            assert!(!entry.inputs.contains(&unread), "{unread:?}");
        }
        for unasked in ["zero_total_assets", "negative_total_assets"] {
            assert!(!entry.conditions.contains(&unasked), "{unasked}");
        }
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &ALTMAN_MARKET_VALUE_OF_EQUITY_TO_TOTAL_LIABILITIES.entry;
        let used = [
            ("a fraction of one", Term::FractionOfOne),
            ("market capitalisation", Term::MarketCapitalisation),
            ("unadjusted close", Term::UnadjustedClose),
            ("valuation date", Term::ValuationDate),
            ("common shares outstanding", Term::SharesOutstanding),
            ("instant", Term::Instant),
            ("total liabilities", Term::TotalLiabilities),
            ("preferred claim", Term::PreferredClaim),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
