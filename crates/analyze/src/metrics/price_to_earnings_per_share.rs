//! Price/earnings: the unadjusted close at the valuation date over diluted
//! earnings per common share for a year, as the filer reports them. Its form,
//! its year, its three conditions and how its absence composes are
//! `docs/adr/market-capitalisation-and-the-equity-multiples.md`'s, under the
//! method version.
//!
//! It is stated over a year, as
//! `docs/adr/which-duration-precedes-a-duration.md` defines one, so at a
//! duration that is not one it gives the year test's one reason and makes no
//! read. At a year it reads the one figure at that year and the close through
//! the one price read, E being the year's end, and neither read stops the
//! other: the figure's reason, if any, comes first and the price read's
//! follows. Every year's multiple is that year's earnings against the one
//! close, and the figure is never rolled forward to the valuation date. It
//! reads no count, forms no market capitalisation and reads no setting.
//!
//! Source of the form and the year: the chapter `cited` names, once, for
//! these comments and for the source a reader is shown. Its printed page
//! numbers match their positions. The copy is 198,889 bytes and was read again
//! on 2026-12-30. Page 1:
//! "The price earnings ratio is the ratio of the market price per share to
//! the earnings per share." The equation that follows is set as an object
//! whose words the page's text carries one to a line: the market price per
//! share over the earnings per share. The same page: "The PE ratio is
//! consistently defined, with the numerator being the value of equity per
//! share and the denominator measuring earnings per share". The diluted
//! figure is one of the variants that page names: "PE ratios could be
//! computed using current earnings per share, trailing earnings per share,
//! forward earnings per share, fully diluted earnings per share and primary
//! earnings per share." Page 27, for the figure being the current P/E, over a
//! fiscal year: "If the expected growth rate in earnings per share is based
//! upon earnings in the most recent year (current earnings), the PE ratio
//! that should be used is the current PE ratio."
//!
//! Beside it: Damodaran, A., *Valuation Approaches and Metrics: A Survey of
//! the Theory and Evidence*, Stern School of Business, New York University,
//! November 2006,
//! <https://pages.stern.nyu.edu/~adamodar/pdfiles/papers/valuesurvey.pdf>, 77
//! pages, 1,602,127 bytes, sha256
//! `9bb7f22c1a7a6b10e37421e126ff0c07b062425fe0b1f23d409516c3386897eb`. Page
//! 59: "This price/earnings ratio can be estimated using current earnings per
//! share, yielding a current PE, earnings over the last 4 quarters, resulting
//! in a trailing PE, or an expected earnings per share in the next year,
//! providing a forward PE." The record reads each figure named there as a
//! year's and none as a quarter's. A forward figure is a forecast and not in
//! filings, and a trailing figure adds four quarters, which no record forms.
//!
//! The chapter's page 43: "The price earnings ratio cannot be estimated for
//! firms with negative earnings per share." The example
//! `docs/adr/what-analyze-takes-and-returns.md` gives of `declined` is "P/E
//! on non-positive earnings". That a negative denominator is a condition and
//! not a signed figure is the record's decision on those two, for the one
//! reason [`NEGATIVE_EARNINGS_PER_SHARE_DILUTED`] states.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::dividend_payout_per_share::{WHAT_EARNINGS_LEAVE_OUT, ZERO_EARNINGS_PER_SHARE_DILUTED};
use super::market_capitalisation::{
    AN_OLDER_FIGURE, BLANK_WITHOUT_A_PRICE, ONE_ACCOUNT_AND_NOT_ADVICE,
};
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::read_at;
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Sentence, Told};

/// Where a passage of the chapter stands, by its page.
macro_rules! cited {
    ($page:literal) => {
        concat!(
            "Damodaran, A., Investment Valuation, 2nd ed., John Wiley and Sons, 2002, chapter ",
            "18, \"Earnings Multiples\", the author's own copy, ",
            "https://pages.stern.nyu.edu/~adamodar/pdfiles/valn2ed/ch18.pdf, 59 pages, ",
            "sha256 a864e654892586e6d0ab936c5c0777cfd7fe1a23c4b8e9bd81dffc89e1652e28, page ",
            $page,
        )
    };
}

/// The one naming of the chapter, for the files of enterprise value.
pub(super) use cited as earnings_multiples_cited;

/// Where the chapter states the form, and what it says of the multiple's use.
pub(super) const PRICE_EARNINGS_RATIO_CITED: &str = cited!("1");

/// Where the chapter says why one company's ratio differs from another's.
const WHY_PRICE_EARNINGS_RATIOS_DIFFER_CITED: &str = cited!("12");

/// Where the chapter leaves out a company that made a loss.
const NEGATIVE_EARNINGS_CITED: &str = cited!("43");

/// The author's caution on setting one company's ratio beside another's.
const CONTROL_FOR_THESE_DIFFERENCES: Piece = Piece::Quoted {
    words: "When comparisons are made, you have to control for these differences in risk, growth \
            rates and payout ratios.",
    cited: WHY_PRICE_EARNINGS_RATIOS_DIFFER_CITED,
};

/// The year the example is worked over.
const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

/// Diluted earnings per share are below zero. A negative multiple is a price
/// for no unit of earnings, and its sign is the denominator's and not the
/// price's. Stored as a figure it would sort below every real multiple, so a
/// screen for low multiples would rank the filer losing the most first. A
/// payout or a retention per share is undefined under it too: at a loss there
/// are no earnings for a dividend to be a share of.
pub(super) const NEGATIVE_EARNINGS_PER_SHARE_DILUTED: &str = "negative_earnings_per_share_diluted";

pub(super) const NEGATIVE_EARNINGS_PER_SHARE_DILUTED_SAID: Sentence = Sentence {
    name: NEGATIVE_EARNINGS_PER_SHARE_DILUTED,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Earnings",
            of: Term::Earnings,
        },
        Piece::Said(" for each "),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(" were below zero."),
    ]),
    // `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`,
    // "What you see instead", and M, "The `declined` conditions", "That is a
    // wrong number that looks right." It is said so as to hold for a price, for
    // a payout and what is worked out from one, and for a price Graham's rule
    // sets, since all ask this condition.
    account: Some(Part::Written(&[
        Piece::Said("This figure, or a part of it, rests on what the company earned for each "),
        Piece::Term {
            words: "common share",
            of: Term::Common,
        },
        Piece::Said(". The company reported a "),
        Piece::Term {
            words: "loss",
            of: Term::Loss,
        },
        Piece::Said(" for each "),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(", so there are no "),
        Piece::Term {
            words: "earnings",
            of: Term::Earnings,
        },
        Piece::Said(
            " for the figure to rest on. Worked out from a loss, it would be a wrong number that \
             looks right.",
        ),
    ])),
};

pub(super) const PRICE_TO_EARNINGS_PER_SHARE: Derivation = Derivation {
    entry: Entry {
        name: "price_to_earnings_per_share",
        meaning: "The unadjusted close at the valuation date over diluted earnings per common \
                  share for a year, as the filer reports it.",
        meaning_terms: &[
            Term::UnadjustedClose,
            Term::ValuationDate,
            Term::Diluted,
            Term::EarningsPerShare,
            Term::Earnings,
            Term::Common,
            Term::Filer,
        ],
        // M, here and below, is as `market_capitalisation.rs` has it. M, its
        // title and "The derivations, in formula order".
        plain_name: Part::Written(&[Piece::Said("Price to earnings")]),
        measures: Part::Written(&[
            // M, "Four metrics and one term"; and the form, at 1 and at one
            // year's earnings under a higher price.
            Piece::Said("The price of one "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(
                " on the day chosen for prices, compared with what the company earned for that \
                 share in a year. At 1, the price is the same as the year's ",
            ),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(". The same earnings at a higher "),
            Piece::Term {
                words: "share price",
                of: Term::SharePrice,
            },
            Piece::Said(" give a higher figure. "),
            // M, "The proof the implementing tasks bring", its worked case.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company earned $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::EarningsPerShareDiluted,
                        at: INVENTED_YEAR,
                        amount: "4",
                    }),
                    Told::Said(" a share. At a share price of $"),
                    Told::Shown(Invented::Close {
                        asked: "2025-06-30",
                        traded: "2025-06-30",
                        close: "60",
                    }),
                    Told::Said(", its price to earnings is "),
                    Told::Result,
                    Told::Said(". That is how many dollars of price there are for each $1 earned."),
                ],
                unshown: &[Invented::Close {
                    asked: "2024-12-31",
                    traded: "2024-12-31",
                    close: "50",
                }],
                at: INVENTED_YEAR,
            }),
        ]),
        // The chapter, page 12.
        high: Part::Written(&[
            Piece::Said("A high figure means a high price for each $1 of "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(". Damodaran writes that "),
            Piece::Quoted {
                words: "higher growth, lower risk and higher payout generally result in higher \
                        PE ratios",
                cited: WHY_PRICE_EARNINGS_RATIOS_DIFFER_CITED,
            },
            Piece::Beside(&[Term::Payout]),
            // Payout as `dividend_payout_per_share` says it.
            Piece::Said(". PE is short for price to earnings, and payout is the part of its "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" that a company pays out as "),
            Piece::Term {
                words: "dividends",
                of: Term::Dividend,
            },
            Piece::Said(". He goes on: "),
            CONTROL_FOR_THESE_DIFFERENCES,
            ONE_ACCOUNT_AND_NOT_ADVICE,
        ]),
        // The same page, the sentence quoted above read at its other end.
        low: Part::Written(&[
            Piece::Said("A low figure means a low price for each $1 of "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(". By Damodaran's account, slower growth, higher risk or a lower "),
            Piece::Term {
                words: "payout",
                of: Term::Payout,
            },
            Piece::Said(" generally goes with a lower figure. Payout is the part of its "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" that a company pays out as "),
            Piece::Term {
                words: "dividends",
                of: Term::Dividend,
            },
            Piece::Said(". He writes: "),
            CONTROL_FOR_THESE_DIFFERENCES,
            Piece::Said(" The tool does not know which of them lies behind a company's figure."),
            ONE_ACCOUNT_AND_NOT_ADVICE,
        ]),
        misleads: Part::Written(&[
            // The chapter, page 1; and M, "The one reason.", for what a
            // multiple is.
            Piece::Said("Damodaran calls this figure "),
            Piece::Quoted {
                words: "the most widely used and misused of all multiples",
                cited: PRICE_EARNINGS_RATIO_CITED,
            },
            Piece::Beside(&[Term::Multiple]),
            Piece::Said(
                ". A multiple is the price paid for each $1 of something a company reports. ",
            ),
            // M, "Which periods".
            Piece::Said("The "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" are those of a year that has ended, and not a "),
            Piece::Term {
                words: "forecast",
                of: Term::Forecast,
            },
            Piece::Said(" of the next. "),
            AN_OLDER_FIGURE,
            // `docs/adr/common-shareholder-forms.md`, "Retention", "Dilution",
            // and what it says diluted shares count.
            Piece::Said("The earnings are "),
            Piece::Term {
                words: "diluted",
                of: Term::Diluted,
            },
            Piece::Said(", which counts "),
            Piece::Term {
                words: "options",
                of: Term::Options,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "convertibles",
                of: Term::Convertibles,
            },
            Piece::Said(" as well as "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(". That can make the figure higher, and never lower. "),
            WHAT_EARNINGS_LEAVE_OUT,
            // M, "Which periods": "nothing would mark it".
            Piece::Said("It is worked out for a whole year alone, because a "),
            Piece::Term {
                words: "quarter",
                of: Term::Quarter,
            },
            Piece::Said(
                "'s earnings against the same price would give a much higher figure with nothing \
                 to mark it. ",
            ),
            // Follows from the definition: for which company it is blank. The
            // chapter, page 43.
            Piece::Said("There is no figure where the company earned nothing or made a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(". Damodaran writes that it "),
            Piece::Quoted {
                words: "cannot be estimated for firms with negative earnings per share",
                cited: NEGATIVE_EARNINGS_CITED,
            },
            Piece::Beside(&[Term::EarningsPerShare]),
            Piece::Said(". "),
            BLANK_WITHOUT_A_PRICE,
        ]),
        source: Part::Written(&[
            // The chapter, page 1.
            Piece::Said("Damodaran's book Investment "),
            Piece::Term {
                words: "Valuation",
                of: Term::Valuation,
            },
            Piece::Said(", which has it as "),
            Piece::Quoted {
                words: "the ratio of the market price per share to the earnings per share",
                cited: PRICE_EARNINGS_RATIO_CITED,
            },
            Piece::Beside(&[Term::Market, Term::SharePrice, Term::EarningsPerShare]),
            // The same page, and M, "Which periods".
            Piece::Said(". He names several kinds of "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" it can be worked out over. Taking the "),
            Piece::Term {
                words: "diluted",
                of: Term::Diluted,
            },
            Piece::Said(
                " earnings of a year that has ended is the tool's choice. The form is one author's \
                 account.",
            ),
        ]),
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::EarningsPerShareDiluted],
        conditions: &[
            NON_POSITIVE_CLOSE,
            ZERO_EARNINGS_PER_SHARE_DILUTED,
            NEGATIVE_EARNINGS_PER_SHARE_DILUTED,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: &[None],
    derived: price_to_earnings_per_share,
};

/// The year test, so that a year's price is the only one read, then the
/// figure and the price read side by side, then the three conditions in
/// order and the one division.
fn price_to_earnings_per_share(computing: &Computing) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let ([earnings_per_share_diluted], close) = beside_the_close(
        read(computing, &PRICE_TO_EARNINGS_PER_SHARE),
        computing.close_at_valuation_date_beside(&read_at(computing, &PRICE_TO_EARNINGS_PER_SHARE)),
    )?;
    if close.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_CLOSE));
    }
    match earnings_per_share_diluted.sign() {
        Ordering::Equal => Err(declined(ZERO_EARNINGS_PER_SHARE_DILUTED)),
        Ordering::Less => Err(declined(NEGATIVE_EARNINGS_PER_SHARE_DILUTED)),
        Ordering::Greater => Ok(close
            .divided(&earnings_per_share_diluted)
            .expect("the figure is above zero")),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{NEGATIVE_EARNINGS_PER_SHARE_DILUTED, PRICE_TO_EARNINGS_PER_SHARE};
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::date::START_NOT_A_DATE;
    use crate::metrics::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
    use crate::metrics::dividend_payout_per_share::ZERO_EARNINGS_PER_SHARE_DILUTED;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
    use crate::metrics::{DERIVATIONS, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PRICE_TO_EARNINGS_PER_SHARE.entry;
        assert_eq!(entry.name, "price_to_earnings_per_share");
        assert_eq!(
            entry.meaning,
            "The unadjusted close at the valuation date over diluted earnings per common share \
             for a year, as the filer reports it."
        );
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::EarningsPerShareDiluted]);
        assert_eq!(PRICE_TO_EARNINGS_PER_SHARE.readings, [None]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "non_positive_close",
                "zero_earnings_per_share_diluted",
                "negative_earnings_per_share_diluted",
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
            PRICE_TO_EARNINGS_PER_SHARE.entry.conditions,
            [
                NON_POSITIVE_CLOSE,
                ZERO_EARNINGS_PER_SHARE_DILUTED,
                NEGATIVE_EARNINGS_PER_SHARE_DILUTED,
                START_NOT_A_DATE,
                END_NOT_A_DATE,
                NOT_A_YEAR,
                OVERLAPS_ANOTHER_YEAR,
                SHARE_BASIS_DATE_NOT_A_DATE,
            ]
        );
    }

    #[test]
    fn it_reads_no_count_and_no_total_and_its_name_says_per_share_and_not_common() {
        let entry = &PRICE_TO_EARNINGS_PER_SHARE.entry;
        for unread in [
            Concept::SharesOutstanding,
            Concept::NetIncome,
            Concept::DilutedSharesWeightedAverage,
        ] {
            assert!(!entry.inputs.contains(&unread), "{unread:?}");
        }
        assert!(entry.name.contains("per_share"));
        assert!(!entry.name.contains("common"));
        assert!(entry.meaning.contains("per common share"));
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| derivation.entry.name == PRICE_TO_EARNINGS_PER_SHARE.entry.name)
            .count();
        assert_eq!(named, 1);
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &PRICE_TO_EARNINGS_PER_SHARE.entry;
        let used = [
            ("unadjusted close", Term::UnadjustedClose),
            ("valuation date", Term::ValuationDate),
            ("diluted", Term::Diluted),
            ("earnings per common share", Term::EarningsPerShare),
            ("earnings", Term::Earnings),
            ("common share", Term::Common),
            ("filer", Term::Filer),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
