//! The years, among the twelve ending at the year computed at, whose dividend
//! declared per common share rose above the year before's while the year
//! before's was above zero. What it counts, its window and its conditions are
//! `docs/adr/dividend-quality-heuristics.md`'s, its series
//! `docs/adr/which-duration-precedes-a-duration.md`'s, and its one group,
//! the whole window,
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the method
//! version.
//!
//! A count, and never a verdict: it judges no number of the source's
//! criterion. A rise from zero, a start or a restart, is not counted, so a zero set
//! by silence can only remove a rise and never add one. It reads no price and
//! no setting, and a split inside the window is read as the filings state
//! each year, which the record leaves open.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::dividend_streak::NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE;
use super::reading::currency::NOT_IN_ONE_CURRENCY;
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::select_blue_chip::{window, years_above_the_year_before};
use super::{Computing, Derivation, Entry, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::constants::select_blue_chip::{
    SELECT_BLUE_CHIP_DIVIDEND_CRITERION_CITED, SELECT_BLUE_CHIP_YEARS,
};
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece, Stated};

/// The years of the window, as a sentence fills them in.
const YEARS: Piece = Piece::Constant(Stated::Count(SELECT_BLUE_CHIP_YEARS));

pub(super) const DIVIDEND_PER_SHARE_INCREASE_YEARS: Derivation = Derivation {
    entry: Entry {
        name: "dividend_per_share_increase_years",
        meaning: "The number of years, among the 12 years ending at this year, whose dividends \
                  declared per common share, regular and special together, are above the year \
                  before's while the year before's are above zero. It is stated over a year, \
                  reads this year and the 12 years before it, and is absent unless every one \
                  of the 13 is read. It reads the criterion 'Dividend increases 5 times in the \
                  last 12 years' of Investment Quality Trends' Criteria for Select Blue Chips, \
                  and is not that criterion's count.",
        meaning_terms: &[
            Term::Dividend,
            Term::Declared,
            Term::Common,
            Term::Regular,
            Term::SpecialDividend,
            Term::Duration,
            Term::BlueChip,
        ],
        // D, here and below, is "Plain words for each figure" of
        // `docs/adr/dividend-quality-heuristics.md`. D, the figure's heading.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Dividend",
                of: Term::Dividend,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "raises",
                of: Term::Raise,
            },
            Piece::Said(" in "),
            YEARS,
            Piece::Said(" years"),
        ]),
        // D, "What it measures".
        measures: Part::Written(&[
            Piece::Said("In how many of the last "),
            YEARS,
            Piece::Said(" "),
            Piece::Term {
                words: "fiscal years",
                of: Term::FiscalYear,
            },
            Piece::Said(" the company "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" more "),
            Piece::Term {
                words: "dividend per share",
                of: Term::DividendPerShare,
            },
            Piece::Said(" than the year before. It runs from 0 to "),
            YEARS,
            Piece::Said("."),
        ]),
        // D, "A high figure", without its band.
        high: Part::Written(&[
            Piece::Said("A high figure means "),
            Piece::Term {
                words: "the board",
                of: Term::Board,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "raised",
                of: Term::Raise,
            },
            Piece::Said(" the "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(
                " in most years, through good years and bad. A habit of raising is a policy, and \
                 boards are slow to break it.",
            ),
        ]),
        // D, "A low figure", without its band.
        low: Part::Written(&[
            Piece::Said("A low figure means the "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" was flat, "),
            Piece::Term {
                words: "cut",
                of: Term::Cut,
            },
            Piece::Said(", irregular or new. A flat dividend is not a cut. A "),
            Piece::Term {
                words: "utility",
                of: Term::Utility,
            },
            Piece::Said(" may hold its dividend flat for years and still pay it safely."),
        ]),
        misleads: Part::Written(&[
            // D, "Where it misleads", its first item, each count of raises
            // said with no number but one.
            Piece::Said("It reads each year's total "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(", not the "),
            Piece::Term {
                words: "raises",
                of: Term::Raise,
            },
            Piece::Said(
                " announced. A raise in the middle of a year shows in that year's total and again \
                 in the next, so one raise can count more than once. More than one raise in one \
                 year counts once. So it can run above the source's count of raises, and reaching \
                 the source's ",
            ),
            // D, "Source", for the first item's number of the source's: the
            // source's own words.
            Piece::Quoted {
                words: "5 times in the last 12 years",
                cited: SELECT_BLUE_CHIP_DIVIDEND_CRITERION_CITED,
            },
            // D, "Where it misleads", the end of its first item, and its
            // second and third.
            Piece::Said(" here is not the source's pass. A "),
            Piece::Term {
                words: "special dividend",
                of: Term::SpecialDividend,
            },
            Piece::Said(" counts as a raise in its year, and the year after reads as a "),
            Piece::Term {
                words: "cut",
                of: Term::Cut,
            },
            Piece::Said(". A "),
            Piece::Term {
                words: "forward split",
                of: Term::Split,
            },
            Piece::Said(
                " can hide a raise, and a reverse split can show one that never happened. ",
            ),
            // D, its fourth item, each size said without its number.
            Piece::Said("A small raise counts the same as a large one. The "),
            Piece::Term {
                words: "growth rate",
                of: Term::DividendGrowthRate,
            },
            Piece::Said(" shows size. "),
            // D, its fifth and sixth items.
            Piece::Said("It says nothing of whether the "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" is affordable. "),
            Piece::Term {
                words: "Payout",
                of: Term::Payout,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "coverage",
                of: Term::Coverage,
            },
            Piece::Said(
                " do. A dividend that starts, or restarts after a year of nothing, is not counted \
                 as a raise. ",
            ),
            // The record, "The names, and what each catalogue entry says",
            // for the years D's seventh item counts, and then that item.
            Piece::Said("It reads this year and the "),
            YEARS,
            Piece::Said(
                " years before it. With fewer years of history than that it is absent, not low.",
            ),
        ]),
        source: Part::Written(&[
            // D, "Source".
            Piece::Said("Criterion 1 of the Criteria for Select "),
            Piece::Term {
                words: "Blue Chips",
                of: Term::BlueChip,
            },
            Piece::Said(", Investment Quality Trends. The source asks for increases "),
            Piece::Quoted {
                words: "5 times in the last 12 years",
                cited: SELECT_BLUE_CHIP_DIVIDEND_CRITERION_CITED,
            },
            Piece::Said(". This figure is the tool's reading of it, not the source's count."),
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
            NOT_IN_ONE_CURRENCY,
            NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE,
        ],
    },
    readings: &[None],
    derived: dividend_per_share_increase_years,
};

/// The year test, then every read of the window and the one-currency rule
/// over it, then the negative condition, then the count.
fn dividend_per_share_increase_years(computing: &Computing) -> Result<Number, Reasons> {
    let year = year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let &[dividends_declared_per_share] = DIVIDEND_PER_SHARE_INCREASE_YEARS.entry.inputs else {
        unreachable!("the count reads one input")
    };
    let dividends = window(&year, dividends_declared_per_share)?;
    if dividends
        .iter()
        .any(|dividend| dividend.sign() == Ordering::Less)
    {
        return Err(declined(NEGATIVE_DIVIDENDS_DECLARED_PER_SHARE));
    }
    Ok(years_above_the_year_before(&dividends, paid))
}

/// A year before that declared a dividend, from which a rise is a raise.
fn paid(dividend: &Number) -> bool {
    dividend.sign() == Ordering::Greater
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DIVIDEND_PER_SHARE_INCREASE_YEARS;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_PER_SHARE_INCREASE_YEARS.entry;
        assert_eq!(entry.name, "dividend_per_share_increase_years");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "The number of years, among the 12 years ending at this year, whose dividends \
             declared per common share, regular and special together, are above the year \
             before's while the year before's are above zero. It is stated over a year, reads \
             this year and the 12 years before it, and is absent unless every one of the 13 is \
             read. It reads the criterion 'Dividend increases 5 times in the last 12 years' of \
             Investment Quality Trends' Criteria for Select Blue Chips, and is not that \
             criterion's count."
        );
        assert_eq!(entry.unit, Unit::Years);
        assert_eq!(entry.stated_at, Shape::Duration);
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
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DIVIDEND_PER_SHARE_INCREASE_YEARS.entry;
        let used = [
            ("dividends", Term::Dividend),
            ("declared", Term::Declared),
            ("common share", Term::Common),
            ("regular", Term::Regular),
            ("special", Term::SpecialDividend),
            ("stated over a year", Term::Duration),
            ("Blue Chips", Term::BlueChip),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
