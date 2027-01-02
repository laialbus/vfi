//! Price/book: market capitalisation, the unadjusted close at the valuation
//! date times common shares outstanding at an instant, over common equity at
//! that instant, shareholders' equity less preferred equity. Its form, its
//! instant, its four conditions and how its absence composes are
//! `docs/adr/market-capitalisation-and-the-equity-multiples.md`'s, under the
//! method version.
//!
//! It is stated at an instant, because it reads three balances and no flow,
//! and `docs/adr/which-other-period-a-metric-reads.md` says "A metric stated
//! at an instant reads only balances, at its own row." So it is computed at
//! every instant the history holds, a quarter's balance sheet date included,
//! and makes no year test. The three balances are read at that instant and at
//! no other row, and the close through the one price read, E being the
//! instant's date. Every read is made and none stops another: the balances'
//! reasons, if any, come first in input order, and the price read's follows.
//! Every instant's multiple is that instant's book against the one close. It
//! reads no setting.
//!
//! The numerator is formed in [`super::market_capitalisation`] and the
//! denominator in [`super::common_shareholder`]. Neither the product nor the
//! subtraction is written here.
//!
//! Source of the form: the chapter `cited` names, once, for these comments
//! and for the source a reader is shown. Its printed page numbers match their
//! positions. The copy is 106,558 bytes and was read again on 2026-12-30.
//! Page 1:
//! "The book value of equity is the difference between the book value of
//! assets and the book value of liabilities, a number that is largely
//! determined by accounting conventions." Page 2: "The price to book ratio is
//! computed by dividing the market price per share by the current book value
//! of equity per share." The common form is that page's: "You should not
//! include the portion of the equity that is attributable to preferred stock
//! in computing the book value of equity, since the price per share refers
//! only to common equity." The total form, which the metric takes and which
//! needs no book value per share, is that page's too: "Some of the problems
//! can be alleviated by computing the price to book ratio using the total
//! market value of equity and book value of equity, rather than per share
//! values." The equation that follows is set as an object whose words the
//! page's text carries one to a line: "Market Value of Equity" over "Book
//! value of equity".
//!
//! The chapter states a negative book value twice. Page 2: "the book value of
//! equity can become negative if a firm has a sustained string of negative
//! earnings reports, leading to a negative price-book value ratio." Page 5:
//! "there are firms with negative book values of equity – the result of
//! continuously losing money – where price to book ratios cannot be
//! computed." The record takes page 5's: page 2 states what the arithmetic
//! gives, and page 5 what the chapter does with it. So a negative common
//! equity is [`NEGATIVE_COMMON_EQUITY`] and not a signed figure.
//! `return_on_common_equity` is absent there under the same condition, which
//! `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`
//! decides.
//!
//! Where the method is strongest by kind: Damodaran, A., *Valuation
//! Approaches and Metrics: A Survey of the Theory and Evidence*, Stern School
//! of Business, New York University, November 2006,
//! <https://pages.stern.nyu.edu/~adamodar/pdfiles/papers/valuesurvey.pdf>, 77
//! pages, 1,602,127 bytes, sha256
//! `9bb7f22c1a7a6b10e37421e126ff0c07b062425fe0b1f23d409516c3386897eb`. Page
//! 61: "price to book ratios common in financial service company valuations".
//! Its page 59 is the term's source, quoted beside the term.
//!
//! What no check can see: the class of a share. The chapter's page 2: "If
//! there are multiple classes of shares outstanding, the price per share can
//! be different for different classes of shares". The count may be of every
//! common class while the close is one class's, and nothing in v2 or the
//! crossing names the class.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::common_shareholder::{ZERO_COMMON_EQUITY, common_equity};
use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::market_capitalisation::{
    AN_OLDER_FIGURE, BLANK_WITHOUT_A_PRICE, MORE_THAN_ONE_CLASS, NON_POSITIVE_SHARES_OUTSTANDING,
    ONE_ACCOUNT_AND_NOT_ADVICE, THE_PRODUCT_IS_THE_TOOLS_READING, market_capitalisation,
};
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::{read_at, reads};
use super::{Computing, Derivation, Entry, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Sentence, Told};

/// Where a passage of the chapter stands, by its page.
macro_rules! cited {
    ($page:literal) => {
        concat!(
            "Damodaran, A., Investment Valuation, 2nd ed., John Wiley and Sons, 2002, chapter ",
            "19, \"Book Value Multiples\", the author's own copy, ",
            "https://pages.stern.nyu.edu/~adamodar/pdfiles/valn2ed/ch19.pdf, 42 pages, ",
            "sha256 575088a41dcdf8d98b34101b96a0658545c31c2693783401005e811507db36d3, page ",
            $page,
        )
    };
}

/// Where the chapter says how a price above and below book value has been
/// read, and what book value rests on.
const BOOK_VALUE_CITED: &str = cited!("1");

/// Where the chapter states the form, over totals and without preferred
/// stock, and for which companies book value says little.
pub(super) const PRICE_TO_BOOK_RATIO_CITED: &str = cited!("2");

/// Where the chapter says which companies sell above book value and which
/// below.
const RETURNS_AND_BOOK_VALUE_CITED: &str = cited!("18");

/// Where the chapter says which low ratio could be a sign of too low a price.
const HIGH_RETURN_AND_LOW_RATIO_CITED: &str = cited!("30");

/// `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`,
/// "What a return on equity is".
const A_RETURN_ON_EQUITY_IS: Piece = Piece::Shared(&[
    Piece::Said(" A return on equity is the year's "),
    Piece::Term {
        words: "profit",
        of: Term::Profit,
    },
    Piece::Said(" for each dollar of the owners' stake."),
]);

/// The instant the example is worked at.
const INVENTED_INSTANT: Dated = Dated::At("2024-12-31");

/// Common equity is below zero. A negative multiple is a price for no unit of
/// book, and its sign is the denominator's and not the price's. Stored as a
/// figure it would sort below every real multiple, so a screen for low
/// multiples would rank the filer whose book is furthest below zero first. A
/// return over an average common equity below zero is undefined under it too,
/// since its sign would be the equity's and not the profit's.
pub(super) const NEGATIVE_COMMON_EQUITY: &str = "negative_common_equity";

pub(super) const NEGATIVE_COMMON_EQUITY_SAID: Sentence = Sentence {
    name: NEGATIVE_COMMON_EQUITY,
    carries: &[],
    // Follows from the definition: for which company the figure is blank. It
    // is said so as to hold for a stake averaged over a period and for one at
    // a single day, since both kinds of metric ask this condition.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "common",
            of: Term::Common,
        },
        Piece::Said(" "),
        Piece::Term {
            words: "shareholders",
            of: Term::Shareholder,
        },
        Piece::Said("' stake that this figure is measured against was below zero."),
    ]),
    // The stake as `ZERO_COMMON_EQUITY_SAID` says it; then "Why one over a
    // negative equity misleads" of
    // `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`,
    // and M, "The `declined` conditions", "its sign is the denominator's".
    account: Some(Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "common",
            of: Term::Common,
        },
        Piece::Said(" "),
        Piece::Term {
            words: "shareholders",
            of: Term::Shareholder,
        },
        Piece::Said(
            "' stake is what a company owns, less what it owes, less the part that belongs to ",
        ),
        Piece::Term {
            words: "preferred stock",
            of: Term::PreferredStock,
        },
        Piece::Said(
            ", which ranks ahead of common stock. Here what it owes and that part came to more \
             than what it owns. Dividing by a number below zero flips the sign, so the figure's \
             sign would come from the stake and not from what is set against it.",
        ),
    ])),
};

pub(super) const PRICE_TO_COMMON_BOOK: Derivation = Derivation {
    entry: Entry {
        name: "price_to_common_book",
        meaning: "Market capitalisation, the unadjusted close at the valuation date times \
                  common shares outstanding at the instant, over common equity at that instant, \
                  shareholders' equity less preferred equity.",
        meaning_terms: &[
            Term::MarketCapitalisation,
            Term::UnadjustedClose,
            Term::ValuationDate,
            Term::SharesOutstanding,
            Term::Instant,
            Term::Common,
            Term::ShareholdersEquity,
            Term::PreferredStock,
        ],
        // M, here and below, is as `market_capitalisation.rs` has it. M, "The
        // derivations, in formula order", and the chapter, page 2.
        plain_name: Part::Written(&[
            Piece::Said("Price to "),
            Piece::Term {
                words: "book",
                of: Term::BookValue,
            },
        ]),
        measures: Part::Written(&[
            // M, "Four metrics and one term"; the stake as
            // `ZERO_COMMON_EQUITY_SAID` says it; and the form, at 1 and below.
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
            Piece::Said(", compared with the common "),
            Piece::Term {
                words: "shareholders",
                of: Term::Shareholder,
            },
            Piece::Said(
                "' stake in its own books. That stake is what the company owns, less what it owes, \
                 less the part that belongs to ",
            ),
            Piece::Term {
                words: "preferred stock",
                of: Term::PreferredStock,
            },
            Piece::Said(", which ranks ahead of common stock. It is called "),
            Piece::Term {
                words: "book value",
                of: Term::BookValue,
            },
            Piece::Said(". At 1 the two are the same. Below 1 the "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(" are priced at less than the stake. "),
            // M, "The proof the implementing tasks bring", its worked case.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company has "),
                    Told::Shown(Invented::Amount {
                        of: Concept::SharesOutstanding,
                        at: INVENTED_INSTANT,
                        amount: "110",
                    }),
                    Told::Said(" shares at a price of $"),
                    Told::Shown(Invented::Close {
                        asked: "2025-06-30",
                        traded: "2025-06-30",
                        close: "60",
                    }),
                    Told::Said(". What it owns, less what it owes, is $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::ShareholdersEquity,
                        at: INVENTED_INSTANT,
                        amount: "2400",
                    }),
                    Told::Said(", and $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::PreferredEquity,
                        at: INVENTED_INSTANT,
                        amount: "200",
                    }),
                    Told::Said(" of that is preferred stock. Its price to book is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[Invented::Close {
                    asked: "2024-12-31",
                    traded: "2024-12-31",
                    close: "50",
                }],
                at: INVENTED_INSTANT,
            }),
        ]),
        high: Part::Written(&[
            // The chapter, page 1.
            Piece::Said("Damodaran writes that "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(" "),
            Piece::Quoted {
                words: "selling for more than book value have been targets for overvalued \
                        portfolios",
                cited: BOOK_VALUE_CITED,
            },
            Piece::Beside(&[Term::BookValue]),
            // The chapter, page 18.
            Piece::Said(". He also finds it no surprise to see "),
            Piece::Quoted {
                words: "firms which have high returns on equity selling for well above book value",
                cited: RETURNS_AND_BOOK_VALUE_CITED,
            },
            Piece::Beside(&[Term::ReturnOnEquity]),
            Piece::Said("."),
            A_RETURN_ON_EQUITY_IS,
            ONE_ACCOUNT_AND_NOT_ADVICE,
        ]),
        low: Part::Written(&[
            // The chapter, page 1.
            Piece::Said("Damodaran writes: "),
            Piece::Quoted {
                words: "Stocks selling for well below the book value of equity have generally \
                        been considered good candidates for undervalued portfolios",
                cited: BOOK_VALUE_CITED,
            },
            Piece::Beside(&[
                Term::Stock,
                Term::BookValue,
                Term::Equity,
                Term::Undervaluation,
            ]),
            // The chapter, page 30.
            Piece::Said(". He also writes that "),
            Piece::Quoted {
                words: "only firms with high return on equity and low price-book value ratio \
                        could be considered undervalued",
                cited: HIGH_RETURN_AND_LOW_RATIO_CITED,
            },
            Piece::Beside(&[Term::ReturnOnEquity]),
            Piece::Said("."),
            A_RETURN_ON_EQUITY_IS,
            ONE_ACCOUNT_AND_NOT_ADVICE,
        ]),
        misleads: Part::Written(&[
            // The chapter, pages 1 and 2.
            Piece::Said("Damodaran says "),
            Piece::Term {
                words: "book value",
                of: Term::BookValue,
            },
            Piece::Said(" is "),
            Piece::Quoted {
                words: "largely determined by accounting conventions",
                cited: BOOK_VALUE_CITED,
            },
            Piece::Said(", and that it "),
            Piece::Quoted {
                words: "may not carry much meaning for service and technology firms which do not \
                        have significant tangible assets",
                cited: PRICE_TO_BOOK_RATIO_CITED,
            },
            Piece::Said(". "),
            MORE_THAN_ONE_CLASS,
            // M, "What no check can see", "The count's date."
            Piece::Said("Shares "),
            Piece::Term {
                words: "issued",
                of: Term::Issue,
            },
            Piece::Said(" or "),
            Piece::Term {
                words: "bought back",
                of: Term::BuyingBackShares,
            },
            Piece::Said(" after the number was taken are not seen. "),
            AN_OLDER_FIGURE,
            // M, "What no check can see", "A quarter's price/book beside a
            // year's."
            Piece::Said("It is worked out at the end of a "),
            Piece::Term {
                words: "quarter",
                of: Term::Quarter,
            },
            Piece::Said(" as well as of a year, and nothing marks which. "),
            // M, "By kind".
            Piece::Said("Where a company's "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(" say nothing of "),
            Piece::Term {
                words: "preferred stock",
                of: Term::PreferredStock,
            },
            Piece::Said(
                ", the tool does not read that as none. There is then no figure here, while its ",
            ),
            Piece::Term {
                words: "price to earnings",
                of: Term::PriceToEarnings,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "price to sales",
                of: Term::PriceToSales,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "price to free cash flow",
                of: Term::PriceToFreeCashFlow,
            },
            Piece::Said(" can still be shown. "),
            // Follows from the definition: for which company it is blank.
            Piece::Said("There is no figure where the common "),
            Piece::Term {
                words: "shareholders",
                of: Term::Shareholder,
            },
            Piece::Said("' stake was zero or below. "),
            BLANK_WITHOUT_A_PRICE,
        ]),
        source: Part::Written(&[
            // The chapter, page 2.
            Piece::Said("Damodaran's book Investment "),
            Piece::Term {
                words: "Valuation",
                of: Term::Valuation,
            },
            Piece::Said(", which has a form of the price to book ratio "),
            Piece::Quoted {
                words: "using the total market value of equity and book value of equity, rather \
                        than per share values",
                cited: PRICE_TO_BOOK_RATIO_CITED,
            },
            Piece::Beside(&[
                Term::MarketCapitalisation,
                Term::Market,
                Term::Equity,
                Term::BookValue,
                Term::Share,
            ]),
            Piece::Said(". Leaving out "),
            Piece::Term {
                words: "preferred stock",
                of: Term::PreferredStock,
            },
            Piece::Said(" is his too: "),
            Piece::Quoted {
                words: "You should not include the portion of the equity that is attributable to \
                        preferred stock in computing the book value of equity",
                cited: PRICE_TO_BOOK_RATIO_CITED,
            },
            Piece::Said(". "),
            THE_PRODUCT_IS_THE_TOOLS_READING,
            Piece::Said("The form is one author's account."),
        ]),
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Instant,
        inputs: &[
            Concept::SharesOutstanding,
            Concept::ShareholdersEquity,
            Concept::PreferredEquity,
        ],
        conditions: &[
            NON_POSITIVE_CLOSE,
            NON_POSITIVE_SHARES_OUTSTANDING,
            ZERO_COMMON_EQUITY,
            NEGATIVE_COMMON_EQUITY,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: &[None, None, None],
    derived: price_to_common_book,
};

/// The three balances and the price read side by side, then the term's two
/// conditions, then the denominator's two, then the one division.
fn price_to_common_book(computing: &Computing) -> Result<Number, Reasons> {
    let ([shares_outstanding, shareholders_equity, preferred_equity], close) = beside_the_close(
        reads(computing, &PRICE_TO_COMMON_BOOK),
        computing.close_at_valuation_date_beside(&read_at(computing, &PRICE_TO_COMMON_BOOK)),
    )?;
    let market_capitalisation = market_capitalisation(&close, &shares_outstanding)?.mean();
    let common_equity = common_equity(&shareholders_equity, &preferred_equity).mean();
    match common_equity.sign() {
        Ordering::Equal => Err(declined(ZERO_COMMON_EQUITY)),
        Ordering::Less => Err(declined(NEGATIVE_COMMON_EQUITY)),
        Ordering::Greater => Ok(market_capitalisation
            .divided(&common_equity)
            .expect("common equity is above zero")),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{NEGATIVE_COMMON_EQUITY, PRICE_TO_COMMON_BOOK};
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::date::START_NOT_A_DATE;
    use crate::metrics::common_shareholder::ZERO_COMMON_EQUITY;
    use crate::metrics::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
    use crate::metrics::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
    use crate::metrics::{DERIVATIONS, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PRICE_TO_COMMON_BOOK.entry;
        assert_eq!(entry.name, "price_to_common_book");
        assert_eq!(
            entry.meaning,
            "Market capitalisation, the unadjusted close at the valuation date times common \
             shares outstanding at the instant, over common equity at that instant, \
             shareholders' equity less preferred equity."
        );
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Instant);
        assert_eq!(
            entry.inputs,
            [
                Concept::SharesOutstanding,
                Concept::ShareholdersEquity,
                Concept::PreferredEquity
            ]
        );
        assert_eq!(PRICE_TO_COMMON_BOOK.readings, [None, None, None]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "non_positive_close",
                "non_positive_shares_outstanding",
                "zero_common_equity",
                "negative_common_equity",
                "share_basis_date_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    #[test]
    fn each_condition_it_reaches_is_listed_by_its_one_constant() {
        assert_eq!(
            PRICE_TO_COMMON_BOOK.entry.conditions,
            [
                NON_POSITIVE_CLOSE,
                NON_POSITIVE_SHARES_OUTSTANDING,
                ZERO_COMMON_EQUITY,
                NEGATIVE_COMMON_EQUITY,
                SHARE_BASIS_DATE_NOT_A_DATE,
            ]
        );
    }

    #[test]
    fn it_makes_no_year_test_and_lists_none_of_the_four_year_conditions() {
        for year_condition in [
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
        ] {
            assert!(
                !PRICE_TO_COMMON_BOOK
                    .entry
                    .conditions
                    .contains(&year_condition),
                "{year_condition}"
            );
        }
    }

    #[test]
    fn its_name_says_common_and_not_per_share() {
        let entry = &PRICE_TO_COMMON_BOOK.entry;
        assert!(entry.name.contains("common"));
        assert!(!entry.name.contains("per_share"));
        for unread in [
            Concept::EarningsPerShareDiluted,
            Concept::DilutedSharesWeightedAverage,
            Concept::NetIncome,
        ] {
            assert!(!entry.inputs.contains(&unread), "{unread:?}");
        }
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| derivation.entry.name == PRICE_TO_COMMON_BOOK.entry.name)
            .count();
        assert_eq!(named, 1);
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &PRICE_TO_COMMON_BOOK.entry;
        let used = [
            ("Market capitalisation", Term::MarketCapitalisation),
            ("unadjusted close", Term::UnadjustedClose),
            ("valuation date", Term::ValuationDate),
            ("common shares outstanding", Term::SharesOutstanding),
            ("instant", Term::Instant),
            ("common equity", Term::Common),
            ("shareholders' equity", Term::ShareholdersEquity),
            ("preferred equity", Term::PreferredStock),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
