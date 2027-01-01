//! The dividend yield: the dividends declared per common share for a year,
//! regular and special together, over the unadjusted close at the valuation
//! date. Its form, its year, its two conditions and how its absence composes
//! are `docs/adr/dividend-yield.md`'s, under the method version.
//!
//! It is stated over a year, as
//! `docs/adr/which-duration-precedes-a-duration.md` defines one, so at a
//! duration that is not one it gives the year test's one reason and makes no
//! read. At a year it reads the one figure at that year, its own row and no
//! other, and the close through the one price read, E being the year's end,
//! and neither read stops the other: the figure's reason, if any, comes first
//! and the price read's follows. Every year's yield is that year's dividend
//! against the one close, so a past year's figure is that year's dividend at
//! today's price and not the yield a buyer had that year. It reads no
//! setting, no count and no other concept. The dividend is the filing's and
//! never the provider's, and it is never formed from `dividends_paid`.
//!
//! Source of the form and the year: the chapter `cited` names, once, for
//! these comments, for those of the metrics that stand on this one and for the
//! source a reader is shown. The copy is 4,678,827 bytes and was read again on
//! 2026-12-30. The file prints "CHAPTER 10" and "DIVIDEND POLICY" and names
//! no book, edition or year. What ties it to the book is its path on the
//! author's site and the author's page for that edition,
//! <https://pages.stern.nyu.edu/~adamodar/New_Home_Page/ACF3E/appldCF3E.htm>,
//! which reads "This web site is designed to support the third edition of
//! "Applied Corporate Finance: A User's Manual". The publisher is John Wiley
//! and Sons." No year of publication was read, and none is written here.
//!
//! Each sheet carries two printed pages side by side, each printing its own
//! number, so a quotation is located by its printed page and read from that
//! half: page 3 is the left half of sheet 2, page 4 its right half, and page
//! 16 the right half of sheet 8.
//!
//! Page 3, for the form, and for the year on its word "Annual": "We generally
//! measure the dividends paid by a firm using one of two measures. The first
//! is the dividend yield, which relates the dividend paid to the price of the
//! stock:", followed by the line "Dividend Yield = Annual Dividends per
//! Share/Price per Share".
//!
//! Page 4, the margin note, for the close at the valuation date, beside
//! `docs/adr/price-provider.md`, which lists the yield under that date. The
//! copy breaks it over three lines: "Dividend Yield: The dollar dividend
//! per", "share divided by the current price per" and "share."
//!
//! Page 4, for a zero dividend giving the figure `0` and no condition: "In
//! both time periods, almost 65% of the overall sample of 7200 companies paid
//! no dividends, making zero the median dividend yield across all companies."
//!
//! Page 16: "For each year we will also compute the dividend yield and
//! dividend payout ratio for each firm." That illustration's table sets each
//! year's dividend over that year's "Stock price at end of year", which is a
//! past year's yield at that year's own close. This metric forms no such
//! figure: the provider record lists the past period ends "for relative yield
//! only", and no past period end's close enters a figure here.
//!
//! What no source fixes, and the record decides: the fiscal year as the
//! chapter's "Annual"; the declared figure where page 3 says "the dividend
//! paid"; a negative dividend as a condition and not a signed figure; and the
//! order of the two conditions, the dividend's before the close's, which is
//! formula order with the close as the divisor.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::dividend_streak::NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE;
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::read_at;
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::constants::select_blue_chip::INVESTMENT_QUALITY_TRENDS_DATA_TABLES_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Told};

/// Where a passage of the chapter stands, by its printed page.
macro_rules! cited {
    ($page:literal) => {
        concat!(
            "Damodaran, A., Applied Corporate Finance: A User's Manual, 3rd ed., John Wiley and ",
            "Sons, chapter 10, \"Dividend Policy\", the author's own copy, ",
            "https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch10.pdf, 27 sheets, ",
            "sha256 48ee94e4a9f200d5afc5ae51a0d9c876068c715aebd3992360ca136b648117d6, printed ",
            "page ",
            $page,
        )
    };
}

/// Where the chapter states the yield's form and says what it measures.
const DIVIDEND_YIELD_CITED: &str = cited!("3");

/// Where the chapter sets each year's dividend over that year's own price.
pub(super) const YEAR_END_PRICE_CITED: &str = cited!("16");

/// The form, in the chapter's own words.
pub(super) const DIVIDEND_YIELD_FORM: Piece = Piece::Quoted {
    words: "Dividend Yield = Annual Dividends per Share/Price per Share",
    cited: DIVIDEND_YIELD_CITED,
};

/// The publisher's caution, in its own words.
pub(super) const UNUSUALLY_HIGH: Piece = Piece::Quoted {
    words: "A yield that is unusually high may indicate a company has a problem and is being \
            sold off.",
    cited: INVESTMENT_QUALITY_TRENDS_DATA_TABLES_CITED,
};

/// The year the example is worked over.
const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

pub(super) const DIVIDEND_YIELD_PER_SHARE: Derivation = Derivation {
    entry: Entry {
        name: "dividend_yield_per_share",
        meaning: "The dividends declared per common share for a year, regular and special \
                  together, over the unadjusted close at the valuation date.",
        meaning_terms: &[
            Term::Dividend,
            Term::Declared,
            Term::Common,
            Term::Regular,
            Term::SpecialDividend,
            Term::UnadjustedClose,
            Term::ValuationDate,
        ],
        // The record, its title and "The name"; the chapter, page 3.
        plain_name: Part::Written(&[Piece::Said("Dividend yield")]),
        measures: Part::Written(&[
            // The record, "The derivation, in formula order".
            Piece::Said("How much a company "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" in "),
            Piece::Term {
                words: "dividends",
                of: Term::Dividend,
            },
            Piece::Said(" on one "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(" in a year, compared with the "),
            Piece::Term {
                words: "share's price",
                of: Term::SharePrice,
            },
            Piece::Said(" on the day chosen for prices. Damodaran writes: "),
            // The chapter, page 3.
            Piece::Quoted {
                words: "The dividend yield is significant because it provides a measure of that \
                        component of the total return that comes from dividends, with the \
                        balance coming from price appreciation.",
                cited: DIVIDEND_YIELD_CITED,
            },
            Piece::Beside(&[Term::TotalReturn, Term::Dividend, Term::PriceAppreciation]),
            // Follows from the definition: what the figure leaves out.
            Piece::Said(" So it leaves out any rise or fall in the share's price. "),
            // The record, "The `declined` conditions", a dividend of zero,
            // and the form, at one dividend over a lower price.
            Piece::Said(
                "It is 0 when the company declared no dividend in the year. The same dividend \
                 at a lower share price gives a higher figure. ",
            ),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company that declared $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::DividendsDeclaredPerShare,
                        at: INVENTED_YEAR,
                        amount: "2",
                    }),
                    Told::Said(" a share, at a share price of $"),
                    Told::Shown(Invented::Close {
                        asked: "2025-06-30",
                        traded: "2025-06-30",
                        close: "50",
                    }),
                    Told::Said(", has a dividend yield of "),
                    Told::Result,
                    Told::Said(", which is $"),
                    Told::Result,
                    Told::Said(" of dividends for each $1 of the price."),
                ],
                unshown: &[Invented::Close {
                    asked: "2024-12-31",
                    traded: "2024-12-31",
                    close: "45",
                }],
                at: INVENTED_YEAR,
            }),
        ]),
        // The publisher's page on its tables, what it says of the yield.
        high: Part::Written(&[
            Piece::Said("Investment Quality Trends, a newsletter on "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(", gives a good reading and a bad one. The good one: "),
            Piece::Quoted {
                words: "High yields can translate into income and a safety cushion to comfort \
                        investors (even when the price may drop slightly).",
                cited: INVESTMENT_QUALITY_TRENDS_DATA_TABLES_CITED,
            },
            Piece::Said(" The bad one: "),
            UNUSUALLY_HIGH,
            Piece::Said(" The newsletter also says "),
            Piece::Quoted {
                words: "There are no black and white guidelines on what yields are acceptable.",
                cited: INVESTMENT_QUALITY_TRENDS_DATA_TABLES_CITED,
            },
            Piece::Said(" The tool gives no level of its own either."),
        ]),
        // The same page, the sentence after its caution.
        low: Part::Written(&[
            Piece::Said("Investment Quality Trends, a newsletter on "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(", writes that "),
            Piece::Quoted {
                words: "a very low yield will be a good indication that a company is being \
                        over-purchased and doesn't have a lot of remaining value or upside",
                cited: INVESTMENT_QUALITY_TRENDS_DATA_TABLES_CITED,
            },
            Piece::Beside(&[Term::Upside]),
            Piece::Said(
                ". That is one publisher's view, and it speaks only of a yield that is very low.",
            ),
        ]),
        misleads: Part::Written(&[
            // The record, "What no check can see", "A high yield from a
            // fallen price."
            Piece::Said("It cannot tell a generous "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" from a "),
            Piece::Term {
                words: "share price",
                of: Term::SharePrice,
            },
            Piece::Said(" that has collapsed. Both give a high figure. "),
            // The same, "A special dividend.", and the chapter, page 3.
            Piece::Said("A "),
            Piece::Term {
                words: "special dividend",
                of: Term::SpecialDividend,
            },
            Piece::Said(", which Damodaran says is "),
            Piece::Quoted {
                words: "paid in addition to the regular dividend",
                cited: DIVIDEND_YIELD_CITED,
            },
            Piece::Beside(&[Term::Regular, Term::Dividend]),
            Piece::Said(
                ", lifts one year's figure and falls out of the next, and nothing here marks \
                 it. ",
            ),
            // The same, "The figure is a fiscal year's declared dividend".
            Piece::Said("The dividend is the one "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(
                " for a year that has ended, and not what the company will pay in the next. A ",
            ),
            Piece::Term {
                words: "cut",
                of: Term::Cut,
            },
            Piece::Said(" announced after that year is not in it. "),
            // The same, "The age of a past year's yield."
            Piece::Said(
                "An older year's dividend is also set against the share price on the day chosen \
                 for prices, so an older year's figure is not the yield a buyer had in that \
                 year. ",
            ),
            // Follows from the definition: for which company it is blank.
            Piece::Said("There is no figure without a share price, or for a company that "),
            Piece::Term {
                words: "split",
                of: Term::Split,
            },
            Piece::Said(" its "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(" between the end of the year and the day of the price."),
        ]),
        source: Part::Written(&[
            // The chapter, page 3.
            Piece::Said("Damodaran's own book, which has it as "),
            DIVIDEND_YIELD_FORM,
            Piece::Beside(&[Term::DividendPerShare, Term::SharePrice]),
            // The record, "Source", "Where no source fixes a period or a
            // condition".
            Piece::Said(". He speaks of the "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" paid. Taking the dividend "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(", over the company's own "),
            Piece::Term {
                words: "financial year",
                of: Term::FiscalYear,
            },
            Piece::Said(
                ", is the tool's choice. The form is one author's account, and how a high or a low \
                 figure is read is one publisher's, Investment Quality Trends.",
            ),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::DividendsDeclaredPerShare],
        conditions: &[
            NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
            NON_POSITIVE_CLOSE,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: &[None],
    derived: dividend_yield_per_share,
};

/// The year test, so that a year's price is the only one read, then the
/// figure and the price read side by side, then the quotient.
fn dividend_yield_per_share(computing: &Computing) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let ([dividends_declared_per_share], close) = beside_the_close(
        read(computing, &DIVIDEND_YIELD_PER_SHARE),
        computing.close_at_valuation_date_beside(&read_at(computing, &DIVIDEND_YIELD_PER_SHARE)),
    )?;
    dividend_yield(&dividends_declared_per_share, &close)
}

/// A year's dividends declared per common share over `close`, or the first of
/// the two conditions that holds, in formula order. A dividend of zero is no
/// condition: over a close above zero it is the figure zero.
///
/// This is the one place a dividend is set over a close. The caller says
/// which close: the valuation date's for a year's current yield, and a year's
/// own in [`super::dividend_yield_at_own_close`].
pub(super) fn dividend_yield(
    dividends_declared_per_share: &Number,
    close: &Number,
) -> Result<Number, Reasons> {
    if dividends_declared_per_share.sign() == Ordering::Less {
        return Err(declined(NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE));
    }
    if close.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_CLOSE));
    }
    Ok(dividends_declared_per_share
        .divided(close)
        .expect("the close is above zero"))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DIVIDEND_YIELD_PER_SHARE;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::date::START_NOT_A_DATE;
    use crate::metrics::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
    use crate::metrics::dividend_coverage_per_share::ZERO_DIVIDENDS_DECLARED_PER_SHARE;
    use crate::metrics::dividend_streak::NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
    use crate::metrics::{DERIVATIONS, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_YIELD_PER_SHARE.entry;
        assert_eq!(entry.name, "dividend_yield_per_share");
        assert_eq!(
            entry.meaning,
            "The dividends declared per common share for a year, regular and special together, \
             over the unadjusted close at the valuation date."
        );
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::DividendsDeclaredPerShare]);
        assert_eq!(DIVIDEND_YIELD_PER_SHARE.readings, [None]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "negative_dividends_declared_per_share",
                "non_positive_close",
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
            DIVIDEND_YIELD_PER_SHARE.entry.conditions,
            [
                NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
                NON_POSITIVE_CLOSE,
                START_NOT_A_DATE,
                END_NOT_A_DATE,
                NOT_A_YEAR,
                OVERLAPS_ANOTHER_YEAR,
                SHARE_BASIS_DATE_NOT_A_DATE,
            ]
        );
    }

    #[test]
    fn a_zero_dividend_is_no_condition_of_it() {
        assert!(
            !DIVIDEND_YIELD_PER_SHARE
                .entry
                .declined()
                .any(|condition| condition == ZERO_DIVIDENDS_DECLARED_PER_SHARE)
        );
    }

    #[test]
    fn it_reads_no_total_and_no_count_and_its_name_says_per_share_and_not_common() {
        let entry = &DIVIDEND_YIELD_PER_SHARE.entry;
        for unread in [Concept::DividendsPaid, Concept::SharesOutstanding] {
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
            .filter(|derivation| derivation.entry.name == DIVIDEND_YIELD_PER_SHARE.entry.name)
            .count();
        assert_eq!(named, 1);
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DIVIDEND_YIELD_PER_SHARE.entry;
        let used = [
            ("dividends", Term::Dividend),
            ("declared", Term::Declared),
            ("common share", Term::Common),
            ("regular", Term::Regular),
            ("special", Term::SpecialDividend),
            ("unadjusted close", Term::UnadjustedClose),
            ("valuation date", Term::ValuationDate),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
