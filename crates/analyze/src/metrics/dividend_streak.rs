//! The dividend streak: how many consecutive years, ending at the year it is
//! computed at, declared a dividend per common share above zero, counted to
//! at most `dividend_streak_years` years. What it reads, where it stops and
//! how its absence composes is
//! `docs/adr/which-duration-precedes-a-duration.md`'s.
//!
//! It counts paying years, not raising ones. A `Value` of zero at a year read
//! did not pay, however the zero was set, and how it was set is not read. A
//! wrong zero shortens a streak and never lengthens one.

use std::cmp::Ordering;
use std::ops::ControlFlow;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::reading::yearly;
use super::{Computing, Derivation, Entry, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::constants::select_blue_chip::SELECT_BLUE_CHIP_UNINTERRUPTED_DIVIDENDS_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Sentence, Told};

// S, here and below, is "A series of years" of
// `docs/adr/which-duration-precedes-a-duration.md`, O is
// `docs/adr/canonical-concepts-open-questions.md` and D is
// `docs/adr/dividend-quality-heuristics.md`. The publisher's page is the one
// `SELECT_BLUE_CHIP_UNINTERRUPTED_DIVIDENDS_CITED` names.

/// How many years the streak counts to at most, as a sentence fills it in.
const YEARS: Piece = Piece::Preset("dividend_streak_years");

/// The publisher's claim. It never stands without
/// [`WHAT_THE_PUBLISHER_LACKS`] after it.
const SHORTER_TRACK_RECORDS: Piece = Piece::Quoted {
    words: "In a sufficient number of instances, our research indicates there is a greater \
            likelihood for price volatility and less reliability in the trends of earnings and \
            dividends for companies with shorter track records of uninterrupted dividend \
            payments.",
    cited: SELECT_BLUE_CHIP_UNINTERRUPTED_DIVIDENDS_CITED,
};

const SHORTER_TRACK_RECORDS_TERMS: Piece =
    Piece::Beside(&[Term::PriceVolatility, Term::Earnings, Term::Dividend]);

const BUT_IT_ALSO_WRITES: Piece = Piece::Said(" But it also writes: ");

const WHAT_THE_PUBLISHER_LACKS: Piece = Piece::Quoted {
    words: "we lack a single empirical measurement that explains this phenomenon",
    cited: SELECT_BLUE_CHIP_UNINTERRUPTED_DIVIDENDS_CITED,
};

/// The plain-words record's review, its third condition; and that record's
/// "What plain means", its fourth item.
const ONE_PUBLISHERS_VIEW: Piece = Piece::Said(
    ". That is one publisher's view, and not advice to buy or sell. Beyond it, the tool does not \
     know how to read the figure, and it gives no level of its own.",
);

/// What the example's company declared a share in the year `at`.
const fn invented_dividend(at: Dated, amount: &'static str) -> Told {
    Told::Shown(Invented::Amount {
        of: Concept::DividendsDeclaredPerShare,
        at,
        amount,
    })
}

/// The year the example is worked at.
const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

/// A year read declared a negative dividend per common share, and no streak
/// of paying years is defined across it, nor any rate of growth from or to
/// it, nor any mean of dividends over it, nor any rise or fall from or to it.
/// The dividend growth rate, the dividend discount value, the dividend yield
/// and the count of years the dividend rose reach this one definition.
pub(super) const NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE: &str =
    "negative_dividends_declared_per_share";

pub(super) const NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE_SAID: Sentence = Sentence {
    name: NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
    carries: &[],
    // `docs/adr/dividend-growth-rate.md`, "A zero, and a negative", the
    // condition's meaning.
    said: Part::Written(&[
        Piece::Said("In a year this figure rests on, the "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" for each "),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(" was below zero."),
    ]),
    // The same; and D, "`dividend_per_share_increase_years`": "No rise or fall
    // is defined across a dividend no share received." It is said so as to
    // hold for every metric that asks it: over one year or several, and
    // reading the dividend itself or a figure worked out from it.
    account: Some(Part::Written(&[
        Piece::Said("This figure, or a part of it, is worked out from the "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(" a company "),
        Piece::Term {
            words: "declared",
            of: Term::Declared,
        },
        Piece::Said(" for each "),
        Piece::Term {
            words: "common share",
            of: Term::Common,
        },
        Piece::Said(
            ". In at least one year it reads, that dividend stands as an amount below zero. No ",
        ),
        Piece::Term {
            words: "share",
            of: Term::Share,
        },
        Piece::Said(
            " receives such a dividend, so the tool works nothing out from it and leaves the \
             figure blank.",
        ),
    ])),
};

pub(super) const DIVIDEND_STREAK: Derivation = Derivation {
    entry: Entry {
        name: "dividend_streak",
        meaning: "The number of consecutive years, ending at this year, whose dividend \
                  declared per common share is above zero, counted to at most \
                  dividend_streak_years years. It is stated over a year, and reads this year, \
                  then each year before it in turn, until a year that is not above zero or \
                  the last of those years.",
        meaning_terms: &[Term::Dividend, Term::Declared, Term::Common, Term::Duration],
        // S, "The dividend streak".
        plain_name: Part::Written(&[Piece::Said("Dividend streak")]),
        measures: Part::Written(&[
            // S, "The dividend streak", its first sentence.
            Piece::Said(
                "How many years in a row, ending with the year the figure is for, the company ",
            ),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" a "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" on its "),
            Piece::Term {
                words: "common shares",
                of: Term::Common,
            },
            Piece::Said(". It counts to a limit, which is a setting and starts at "),
            YEARS,
            // S, "A run longer than N" and "A zero".
            Piece::Said(
                ". A streak at the limit means that many years or more. A streak of 0 means that \
                 the company declared no dividend in the year the figure is for. ",
            ),
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company declared $"),
                    invented_dividend(Dated::Over("2021-01-01", "2021-12-31"), "0"),
                    Told::Said(" a "),
                    Told::Term {
                        words: "share",
                        of: Term::Share,
                    },
                    Told::Said(" in one year, then $"),
                    invented_dividend(Dated::Over("2022-01-01", "2022-12-31"), "0.50"),
                    Told::Said(", then $"),
                    invented_dividend(Dated::Over("2023-01-01", "2023-12-31"), "0.60"),
                    Told::Said(", and then $"),
                    invented_dividend(INVENTED_YEAR, "0.40"),
                    Told::Said(". Its streak is "),
                    Told::Result,
                    Told::Said(" years."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        high: Part::Written(&[
            // S, "The dividend streak", its first sentence; then the
            // publisher's page, its criterion.
            Piece::Said("A high figure means that the company "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" a "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(
                " in every one of many years in a row. Investment Quality Trends, a newsletter on \
                 dividend ",
            ),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(", looks for a long run. What it asks for is "),
            Piece::Quoted {
                words: "At Least 25 Years of Uninterrupted Dividends",
                cited: SELECT_BLUE_CHIP_UNINTERRUPTED_DIVIDENDS_CITED,
            },
            Piece::Beside(&[Term::Dividend]),
            // D, "The three unread criteria", its criterion 5: "A streak of 10
            // says ten years. It says nothing of twenty-five."
            Piece::Said(". This figure starts out counting to "),
            YEARS,
            Piece::Said(
                " at most, so it does not say whether a company meets that. The newsletter's \
                 reason is what it says of short runs: ",
            ),
            SHORTER_TRACK_RECORDS,
            SHORTER_TRACK_RECORDS_TERMS,
            BUT_IT_ALSO_WRITES,
            WHAT_THE_PUBLISHER_LACKS,
            ONE_PUBLISHERS_VIEW,
        ]),
        low: Part::Written(&[
            // S, "A zero"; and O, "What the zero costs when it is wrong".
            Piece::Said("A low figure means that not many years ago there was a year with no "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(
                ", or one whose dividend the tool did not find. The dividend may be new, or it may \
                 have stopped and started again. At 0, the year with none is the year the figure \
                 is for. Investment Quality Trends, a newsletter on dividend ",
            ),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(", writes: "),
            SHORTER_TRACK_RECORDS,
            SHORTER_TRACK_RECORDS_TERMS,
            BUT_IT_ALSO_WRITES,
            WHAT_THE_PUBLISHER_LACKS,
            ONE_PUBLISHERS_VIEW,
        ]),
        misleads: Part::Written(&[
            // S, "It counts paying years, not raising ones."
            Piece::Said("It counts the years with a "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(", and not the years in which the dividend was "),
            Piece::Term {
                words: "raised",
                of: Term::Raise,
            },
            Piece::Said(". A "),
            Piece::Term {
                words: "cut",
                of: Term::Cut,
            },
            Piece::Said(" does not end the streak unless it is a cut to nothing. "),
            // Follows from the definition: what the figure leaves out.
            Piece::Said(
                "It does not show how large the dividend is, or whether the company can afford \
                 it. ",
            ),
            // O, answer 6, "regular and special together", and its movers "for
            // filers that declare a special only".
            Piece::Said("A year with a "),
            Piece::Term {
                words: "special dividend",
                of: Term::SpecialDividend,
            },
            Piece::Said(" alone counts like any other. "),
            // S, "A run longer than N"; and the same record's "What no check
            // can see", "A capped streak."
            Piece::Said("The count stops at its limit, which starts at "),
            YEARS,
            Piece::Said(" years. A company that has "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(
                " a dividend for far longer shows the same figure, so the longest streak shown \
                 here is not the longest there is. ",
            ),
            // S, "A zero"; and O, "What supports the two zeroes".
            Piece::Said("Where a company's "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(
                " for a year say nothing at all of dividends, the tool reads that year as one with \
                 none. If that is wrong, the streak reads shorter than it was, and never longer. ",
            ),
            // S, "The reads" and "A gap"; and the same record's
            // "Consequences": "A streak shorter than N needs a break inside
            // the history."
            Piece::Said(
                "A year missing from the company's history is not read as a year with none. If \
                 the count reaches such a year, or a year whose dividend the tool could not \
                 read, there is no figure. So a company with a short history that declared a \
                 dividend in every year of it has a blank here, and not a short streak. ",
            ),
            // The same record, "A duration that is not a year".
            Piece::Said("There is a figure for a whole year alone, and none for a "),
            Piece::Term {
                words: "quarter",
                of: Term::Quarter,
            },
            Piece::Said("."),
        ]),
        source: Part::Written(&[
            // The plain-words record, "How the missing words come to be
            // written": "Where no copy defines the figure".
            Piece::Said(
                "No source opened for this figure defines it. The form is the tool's own. ",
            ),
            // The publisher's page, and D, "The three unread criteria": "it
            // is not this criterion".
            Piece::Said(
                "Investment Quality Trends, whose words are given above, asks for a run of years \
                 with a ",
            ),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" too, but this figure is not its count."),
        ]),
        unit: Unit::Years,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::DividendsDeclaredPerShare],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
        ],
    },
    readings: &[None],
    derived: dividend_streak,
};

/// The years counted from the computing year back while each is above zero,
/// stopping at a year that is not, at the last year the setting admits, or at
/// the first read that gives a reason, which is then the one reason.
fn dividend_streak(computing: &Computing) -> Result<Number, Reasons> {
    let alone = |reason| Reasons::of(reason, Vec::new());
    let year = year(computing).map_err(alone)?;
    let &[dividends_declared_per_share] = DIVIDEND_STREAK.entry.inputs else {
        unreachable!("the streak reads one input")
    };
    let back = computing.settings().dividend_streak_years().years().get() - 1;
    let counted = yearly(&year, dividends_declared_per_share, back).try_fold(
        Number::zero(),
        |paying, read| match read.map(|figure| figure.sign()) {
            Err(reason) => ControlFlow::Break(Err(alone(reason))),
            Ok(Ordering::Greater) => ControlFlow::Continue(paying.plus(&Number::one())),
            Ok(Ordering::Equal) => ControlFlow::Break(Ok(paying)),
            Ok(Ordering::Less) => {
                ControlFlow::Break(Err(declined(NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE)))
            }
        },
    );
    match counted {
        ControlFlow::Continue(paying) => Ok(paying),
        ControlFlow::Break(stopped) => stopped,
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{DIVIDEND_STREAK, NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE};
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_STREAK.entry;
        assert_eq!(entry.name, "dividend_streak");
        assert_eq!(entry.unit, Unit::Years);
        assert_eq!(entry.stated_at, Shape::Duration);
        for words in [
            "over a year",
            "this year, then each year before it",
            "dividend declared per common share is above zero",
            "counted to at most dividend_streak_years years",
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
                "negative_dividends_declared_per_share",
                INPUT_NOT_A_DECIMAL
            ]
        );
        assert_eq!(
            NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
            "negative_dividends_declared_per_share"
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DIVIDEND_STREAK.entry;
        let used = [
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
