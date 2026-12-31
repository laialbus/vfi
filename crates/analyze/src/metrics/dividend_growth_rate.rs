//! The dividend growth rate: the compound rate per year at which the dividend
//! declared per common share grew over `dividend_growth_years` years, ending
//! at the year it is computed at. Its formula, the two years it reads, its
//! conditions and how its absence composes are
//! `docs/adr/dividend-growth-rate.md`'s, its window
//! `docs/adr/which-duration-precedes-a-duration.md`'s, and its one group,
//! the two years it reads,
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the method
//! version.
//!
//! It reads the computing year and the base year, the year
//! `dividend_growth_years` years before it, which is reached only through the
//! series of years before. Every year between is found as a year and none is
//! read, so an excess, a gap in a figure or a suspension there moves nothing.
//! An excess at either end moves the rate, up at the computing year and down
//! at the base year, and nothing marks it. A zero at the computing year is the
//! figure `-1`: a dividend that fell to nothing fell by all of itself.
//!
//! Source: the chapter `cited` names, once, for these comments and for the
//! source a reader is shown. Its printed page numbers match their positions.
//! The copy is 129,946 bytes and was read again on 2026-12-30. Page 3:
//! "the geometric mean takes into account the compounding that occurs from
//! period to period". The geometric average that sentence introduces is set
//! as a fraction with a superscript: earnings now over earnings n years ago,
//! to the power one over n, less one. The same page: "The geometric average is
//! a much more accurate measure of true growth in past earnings, especially
//! when year-to-year growth has been erratic." Page 4: "The geometric mean
//! considers compounding but focuses on the first and the last earnings
//! observations in the series - it ignores the information in the
//! intermediate observations and any trend in growth rates that may have
//! developed over the period." Page 7: "If the EPS in the initial time period
//! is negative or zero, the geometric mean is not meaningful."
//!
//! The source states the form for earnings, and says on page 3 that it "also
//! applies to revenues". It does not state it for dividends. Applying it to
//! `dividends_declared_per_share` is the record's own decision: a dividend per
//! share is a per-share flow stated once a year, like the earnings per share
//! the source reads, and what page 4 counts as the form's cost, reading the
//! first and the last alone, is what keeps an excess between from moving it.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::dividend_streak::NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE;
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::reading::{first_and_last, first_and_last_at};
use super::{Computing, Derivation, Entry, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Sentence, Told};

/// Where a passage of the chapter stands, by its page.
macro_rules! cited {
    ($page:literal) => {
        concat!(
            "Damodaran, A., Investment Valuation, 2nd ed., John Wiley and Sons, 2002, chapter ",
            "11, \"Estimating Growth\", the author's own copy, ",
            "https://pages.stern.nyu.edu/~adamodar/pdfiles/valn2ed/ch11.pdf, 52 pages, ",
            "sha256 df01bdb8fc7706c1038c62b04aaebb7878f6b66acca85eeef3c8297020a44bf2, page ",
            $page,
        )
    };
}

/// Where the chapter says how far past growth tells of growth to come.
const PAST_AND_FUTURE_GROWTH_CITED: &str = cited!("2");

/// Where the chapter states the form, and what it is the better measure of.
const GEOMETRIC_AVERAGE_CITED: &str = cited!("3");

/// Where the chapter says what the form does not see.
const YEARS_BETWEEN_CITED: &str = cited!("4");

// G, here and below, is `docs/adr/dividend-growth-rate.md`, T is "In plain
// words" of `docs/adr/figures-in-two-currencies-without-a-price.md`, O is
// `docs/adr/canonical-concepts-open-questions.md` and D is
// `docs/adr/dividend-quality-heuristics.md`.

/// How many years the rate compounds over, as a sentence fills it in.
const YEARS: Piece = Piece::Preset("dividend_growth_years");

/// O, "What supports the two zeroes": this, [`FILINGS`] and
/// [`SILENCE_IS_NONE`] are one sentence, in that order.
const IN_A_COMPANYS: Piece = Piece::Said("Where a company's ");

const FILINGS: Piece = Piece::Term {
    words: "filings",
    of: Term::Filing,
};

const SILENCE_IS_NONE: Piece =
    Piece::Said(" for a year say nothing at all of dividends, the tool reads that as none. ");

/// The two years the example's rate reads.
const INVENTED_EARLIER_YEAR: Dated = Dated::Over("2019-01-01", "2019-12-31");
const INVENTED_LATER_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

/// What the example's company declared a share in the year `at`.
const fn invented_dividend(at: Dated, amount: &'static str) -> Invented {
    Invented::Amount {
        of: Concept::DividendsDeclaredPerShare,
        at,
        amount,
    }
}

/// The base year declared no dividend per common share, and no rate of growth
/// from nothing is defined. It names a zero at the year
/// `dividend_growth_years` years before the year stated at, and not at that
/// year.
const ZERO_BASE_YEAR_DIVIDENDS_DECLARED_PER_SHARE: &str =
    "zero_base_year_dividends_declared_per_share";

pub(super) const ZERO_BASE_YEAR_DIVIDENDS_DECLARED_PER_SHARE_SAID: Sentence = Sentence {
    name: ZERO_BASE_YEAR_DIVIDENDS_DECLARED_PER_SHARE,
    carries: &[],
    // G, "A zero, and a negative", "A zero at the base year".
    said: Part::Written(&[
        Piece::Said("The company "),
        Piece::Term {
            words: "declared",
            of: Term::Declared,
        },
        Piece::Said(" no "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" in the year the growth is measured from."),
    ]),
    account: Some(Part::Written(&[
        // G, "Which years are read"; and "A zero, and a negative": "however
        // much it pays now".
        Piece::Said(
            "The growth is measured from an earlier year. Unless the setting is changed, that is \
             the one ",
        ),
        YEARS,
        Piece::Said(" years before. In that year there was no "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(", and there is no rate of growth from nothing, however much the company "),
        Piece::Term {
            words: "declares",
            of: Term::Declared,
        },
        Piece::Said(" now. "),
        // G, "Consequences": "has no rate until n years after it first paid".
        Piece::Said(
            "The figure can come back once the year it is measured from is one with a dividend. ",
        ),
        IN_A_COMPANYS,
        FILINGS,
        SILENCE_IS_NONE,
        // O, "What the zero costs when it is wrong".
        Piece::Said("So the blank can also be a dividend the tool did not find."),
    ])),
};

pub(super) const DIVIDEND_GROWTH_RATE: Derivation = Derivation {
    entry: Entry {
        name: "dividend_growth_rate",
        meaning: "The compound rate per year at which the dividend declared per common share \
                  grew over dividend_growth_years years, ending at this year: this year's \
                  figure divided by the figure of the year dividend_growth_years years before \
                  it, to the root of dividend_growth_years, less one. It is stated over a \
                  year, and reads this year and that year, finding each year between and \
                  reading none of them.",
        meaning_terms: &[
            Term::Compounding,
            Term::Dividend,
            Term::Declared,
            Term::Common,
            Term::Duration,
        ],
        // G, its title.
        plain_name: Part::Written(&[Piece::Said("Dividend growth rate")]),
        measures: Part::Written(&[
            // T, "What a growth rate is."
            Piece::Said("How fast the "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" a company "),
            Piece::Term {
                words: "declares",
                of: Term::Declared,
            },
            Piece::Said(" on each "),
            Piece::Term {
                words: "common share",
                of: Term::Common,
            },
            Piece::Said(" grew each year, on average, over a number of years. "),
            // G, "Which years are read" and "The setting".
            Piece::Said(
                "It compares two years: the year the figure is for, and an earlier one. How many \
                 years lie from the one to the other is a setting, which starts at ",
            ),
            YEARS,
            // The form, on each side of 0.
            Piece::Said(
                ". At 0 the two dividends are the same. Above 0 the later one is larger, and \
                 below 0 it is smaller. ",
            ),
            // T's invented case, its rate worked and said of each $1; and G,
            // "Why this form": "It is a rate per year that compounds back to
            // the figures it was read from".
            Piece::Example(Example {
                said: &[
                    Told::Said("In an invented case, the dividend was $"),
                    Told::Shown(invented_dividend(INVENTED_EARLIER_YEAR, "1.00")),
                    Told::Said(" a "),
                    Told::Term {
                        words: "share",
                        of: Term::Share,
                    },
                    Told::Said(" in the earlier year and is $"),
                    Told::Shown(invented_dividend(INVENTED_LATER_YEAR, "1.25")),
                    Told::Said(" now. The growth rate is "),
                    Told::Result,
                    Told::Said(". So each $1 of dividend grew by about $"),
                    Told::Result,
                    Told::Said(
                        " a year. Growing by that much every year, each year on top of the last, \
                         leads from the first dividend to the second.",
                    ),
                ],
                unshown: &[
                    invented_dividend(Dated::Over("2020-01-01", "2020-12-31"), "1.00"),
                    invented_dividend(Dated::Over("2021-01-01", "2021-12-31"), "1.00"),
                    invented_dividend(Dated::Over("2022-01-01", "2022-12-31"), "1.00"),
                    invented_dividend(Dated::Over("2023-01-01", "2023-12-31"), "1.00"),
                ],
                at: INVENTED_LATER_YEAR,
            }),
        ]),
        high: Part::Written(&[
            // T, "What a growth rate is."; then the chapter, page 2.
            Piece::Said("A high figure means that the "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(
                " grew fast from the earlier year to the later one. It does not say that it will \
                 go on growing. Damodaran writes: ",
            ),
            Piece::Quoted {
                words: "While past growth is not always a good indicator of future growth, it \
                        does convey information that can be valuable while making estimates for \
                        the future.",
                cited: PAST_AND_FUTURE_GROWTH_CITED,
            },
            // The plain-words record's review, its third condition; so too
            // the low figure.
            Piece::Said(" He says that of a company's "),
            Piece::Term {
                words: "revenues",
                of: Term::Revenue,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(
                ", and not of its dividend. It is one author's account, and not advice to buy or \
                 sell. Beyond that, the tool does not know how to read a high figure. No source it \
                 has read for this figure says.",
            ),
        ]),
        low: Part::Written(&[
            // The form below 0; and G, "A zero at the computing year": "a
            // dividend that fell to nothing fell by all of itself".
            Piece::Said("Below 0, the later "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(
                " is smaller than the earlier one. The figure is minus 1, the lowest it can be, \
                 when the company ",
            ),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(
                " a dividend in the earlier year and none in the later one. Beyond that, the tool \
                 does not know how to read a low figure. No source it has read for this figure \
                 says.",
            ),
        ]),
        misleads: Part::Written(&[
            // G, "The one-period excess"; and "What no check can see", "A
            // special dividend, or a declaration moved across a year end".
            Piece::Said("It reads only the two years at the ends. A "),
            Piece::Term {
                words: "special dividend",
                of: Term::SpecialDividend,
            },
            Piece::Said(" counted in the later year reads as growth. So does a "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(
                " a few weeks early, so that it falls in that year. In the earlier year either one \
                 reads as slower growth, or as a decline. Nothing here marks it. ",
            ),
            // G, "What no check can see", "The path between the ends."
            Piece::Said("The figure does not see the years between. A dividend "),
            Piece::Term {
                words: "cut",
                of: Term::Cut,
            },
            Piece::Said(
                " to nothing in one of them and then restored reads the same as one that was never \
                 cut. The ",
            ),
            Piece::Term {
                words: "dividend streak",
                of: Term::DividendStreak,
            },
            Piece::Said(" does show such a year, if it is among the years it counts. "),
            // The chapter, page 4.
            Piece::Said("Damodaran, writing of "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(", says this kind of average "),
            Piece::Quoted {
                words: "ignores the information in the intermediate observations",
                cited: YEARS_BETWEEN_CITED,
            },
            // G, "A zero at the computing year"; and "What no check can see",
            // "A wrong silence zero."
            Piece::Said(". A dividend stopped in the later year reads as minus 1. "),
            IN_A_COMPANYS,
            FILINGS,
            SILENCE_IS_NONE,
            Piece::Said("So minus 1 can also be a dividend the tool did not find. "),
            // D, "Splits"; and what its Context quotes of this rate, "reads
            // two years across the same exposure".
            Piece::Said("If the company "),
            Piece::Term {
                words: "split",
                of: Term::Split,
            },
            Piece::Said(" its "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(
                " between the two years, the earlier dividend can still be the one for a share \
                 before the split. The figure then reads lower than it should. After a reverse \
                 split it can read higher. ",
            ),
            // Follows from the definition: what the figure leaves out.
            Piece::Said("It says nothing of whether the company can afford the dividend. "),
            // G, "A zero at the base year", "Which years are read" and "How
            // absence composes".
            Piece::Said(
                "There is no figure where the company declared no dividend in the earlier year. \
                 There is none either where the dividend of one of the two years could not be \
                 read, or where any year from the earlier to the later is missing from the \
                 company's history, because the tool does not use fewer years instead. A year \
                 between that is there, but whose dividend could not be read, changes nothing. ",
            ),
            // T, "What fixing it means here."; and the record on which
            // duration is a year, "A duration that is not a year".
            Piece::Said("There is no figure either where the two dividends are in different "),
            Piece::Term {
                words: "currencies",
                of: Term::Currency,
            },
            Piece::Said(", or for a "),
            Piece::Term {
                words: "quarter",
                of: Term::Quarter,
            },
            Piece::Said("."),
        ]),
        source: Part::Written(&[
            // The chapter, page 3; and G, "What the source does not fix."
            Piece::Said("Damodaran's book, which gives the form for a company's "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(". He calls it the "),
            Piece::Term {
                words: "geometric average",
                of: Term::GeometricAverage,
            },
            Piece::Said(", and sets it against a simple average of each year's growth: "),
            Piece::Quoted {
                words: "The geometric average is a much more accurate measure of true growth in \
                        past earnings, especially when year-to-year growth has been erratic.",
                cited: GEOMETRIC_AVERAGE_CITED,
            },
            Piece::Beside(&[Term::GeometricAverage, Term::Earnings]),
            Piece::Said(" He says that the point "),
            Piece::Quoted {
                words: "also applies to revenues",
                cited: GEOMETRIC_AVERAGE_CITED,
            },
            Piece::Beside(&[Term::Revenue]),
            Piece::Said(". That is one author's account, and he does not give the form for "),
            Piece::Term {
                words: "dividends",
                of: Term::Dividend,
            },
            Piece::Said(". Using it for a dividend is the tool's own decision."),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::DividendsDeclaredPerShare],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            NOT_IN_ONE_CURRENCY,
            NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
            ZERO_BASE_YEAR_DIVIDENDS_DECLARED_PER_SHARE,
        ],
    },
    readings: &[None],
    derived: dividend_growth_rate,
};

/// The computing year's figure over the base year's, to the root of
/// `dividend_growth_years`, less one; or the year test's one reason, the
/// reasons of the two reads, or the first condition that holds of the two
/// figures read, the one-currency rule first. The two figures are the one
/// group the rate joins, and no year between is in it.
///
/// The conditions are asked before the root, so the root is never handed a
/// negative radicand, and the setting's domain gives it no zero index.
fn dividend_growth_rate(computing: &Computing) -> Result<Number, Reasons> {
    let year = year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let &[dividends_declared_per_share] = DIVIDEND_GROWTH_RATE.entry.inputs else {
        unreachable!("the rate reads one input")
    };
    let years = computing.settings().dividend_growth_years();
    let back = usize::try_from(years.get()).expect("the setting's every value fits a usize");
    let (computing_year, base_year) = first_and_last(&year, dividends_declared_per_share, back)?;
    in_one_currency(&[&first_and_last_at(
        &year,
        dividends_declared_per_share,
        back,
    )])?;
    if [&computing_year, &base_year]
        .into_iter()
        .any(|figure| figure.sign() == Ordering::Less)
    {
        return Err(declined(NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE));
    }
    if base_year.sign() == Ordering::Equal {
        return Err(declined(ZERO_BASE_YEAR_DIVIDENDS_DECLARED_PER_SHARE));
    }
    let growth = computing_year
        .divided(&base_year)
        .expect("the base year's figure is above zero")
        .root(years.get())
        .expect("the quotient is not below zero and the index is positive");
    Ok(growth.minus(&Number::one()))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{DIVIDEND_GROWTH_RATE, ZERO_BASE_YEAR_DIVIDENDS_DECLARED_PER_SHARE};
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_GROWTH_RATE.entry;
        assert_eq!(entry.name, "dividend_growth_rate");
        assert!(!entry.name.contains("common"));
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        for words in [
            "compound rate per year",
            "dividend declared per common share",
            "over dividend_growth_years years, ending at this year",
            "this year's figure divided by the figure of the year dividend_growth_years \
             years before it",
            "to the root of dividend_growth_years, less one",
            "over a year",
            "reads this year and that year, finding each year between and reading none",
        ] {
            assert!(entry.meaning.contains(words), "{words}");
        }
        assert_eq!(entry.inputs, [Concept::DividendsDeclaredPerShare]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "not_in_one_currency",
                "negative_dividends_declared_per_share",
                "zero_base_year_dividends_declared_per_share",
                INPUT_NOT_A_DECIMAL
            ]
        );
        assert_eq!(
            ZERO_BASE_YEAR_DIVIDENDS_DECLARED_PER_SHARE,
            "zero_base_year_dividends_declared_per_share"
        );
        assert_ne!(
            ZERO_BASE_YEAR_DIVIDENDS_DECLARED_PER_SHARE,
            "zero_dividends_declared_per_share"
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DIVIDEND_GROWTH_RATE.entry;
        let used = [
            ("compound rate", Term::Compounding),
            ("dividend", Term::Dividend),
            ("declared", Term::Declared),
            ("common share", Term::Common),
            ("stated over a year", Term::Duration),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
