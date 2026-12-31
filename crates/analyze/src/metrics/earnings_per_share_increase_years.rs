//! The years, among the twelve ending at the year computed at, whose diluted
//! earnings per common share from continuing operations rose above the year
//! before's. What it counts, its window and its conditions are
//! `docs/adr/dividend-quality-heuristics.md`'s, its series
//! `docs/adr/which-duration-precedes-a-duration.md`'s, and its one group,
//! the whole window,
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the method
//! version.
//!
//! A count, and never a verdict: it judges no number of the source's
//! criterion. Every year before counts a rise from it, whatever its sign, so a
//! loss that narrows counts, and a zero, a negative or a flat year is a number
//! to compare and no condition. It reads no price, no setting and no split
//! list, and a split inside the window is read as the filings state each
//! year, which the record leaves open.
//!
//! Source: criterion 6 of the Criteria for Select Blue Chips of Investment
//! Quality Trends, on two pages of live HTML with no stable digest, each read
//! whole on 2026-12-16 and quoted as it stood that day, whitespace collapsed.
//!
//! - <https://www.iqtrends.com/value_identification_basics.php>, "Value
//!   Identification Basics", under "Criteria for Select Blue Chips":
//!   "Earnings improved in at least 7 of the last 12 years."
//! - <https://www.iqtrends.com/blue_chip_criterion_explanations.php>, "Blue
//!   Chip Criterion Explained": "Both Criterions 1 and 6 reference 12 years;
//!   dividend increases in five of the last 12 years and earnings improvement
//!   in seven of the last 12 years."
//!
//! Neither page says whether "earnings" is per share or a total. Reading it as
//! diluted earnings per share from continuing operations is the record's
//! reading, and not the page's.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::currency::NOT_IN_ONE_CURRENCY;
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::select_blue_chip::{window, years_above_the_year_before};
use super::{Computing, Derivation, Entry, Shape, Unit};
use crate::arithmetic::Number;
use crate::constants::select_blue_chip::{
    SELECT_BLUE_CHIP_EARNINGS_CRITERION_CITED, SELECT_BLUE_CHIP_MANAGEMENT_CITED,
    SELECT_BLUE_CHIP_YEARS,
};
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece, Stated};

/// The years of the window, as a sentence fills them in.
const YEARS: Piece = Piece::Constant(Stated::Count(SELECT_BLUE_CHIP_YEARS));

pub(super) const EARNINGS_PER_SHARE_INCREASE_YEARS: Derivation = Derivation {
    entry: Entry {
        name: "earnings_per_share_increase_years",
        meaning: "The number of years, among the 12 years ending at this year, whose diluted \
                  earnings per common share from continuing operations are above the year \
                  before's, a loss that narrows included. It is stated over a year, reads this \
                  year and the 12 years before it, and is absent unless every one of the 13 is \
                  read. It reads the criterion 'Earnings improved in at least 7 of the last 12 \
                  years' of Investment Quality Trends' Criteria for Select Blue Chips.",
        meaning_terms: &[
            Term::Diluted,
            Term::EarningsPerShare,
            Term::Common,
            Term::ContinuingOperations,
            Term::Loss,
            Term::Duration,
            Term::Earnings,
            Term::BlueChip,
        ],
        // D, here and below, is "Plain words for each figure" of
        // `docs/adr/dividend-quality-heuristics.md`. D, the figure's heading.
        plain_name: Part::Written(&[
            Piece::Term {
                words: "Earnings",
                of: Term::Earnings,
            },
            Piece::Said(" improvement in "),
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
            Piece::Said(" "),
            Piece::Term {
                words: "diluted",
                of: Term::Diluted,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "earnings per share",
                of: Term::EarningsPerShare,
            },
            Piece::Said(", from "),
            Piece::Term {
                words: "continuing operations",
                of: Term::ContinuingOperations,
            },
            Piece::Said(", were higher than the year before. It runs from 0 to "),
            YEARS,
            Piece::Said("."),
        ]),
        high: Part::Written(&[
            // D, "A high figure", without its band, the page said as the
            // source.
            Piece::Said("A high figure means "),
            Piece::Term {
                words: "earnings per share",
                of: Term::EarningsPerShare,
            },
            Piece::Said(" rose in most years, including through "),
            Piece::Term {
                words: "downturns",
                of: Term::Downturn,
            },
            Piece::Said(". That is rare, and the source reads it as "),
            Piece::Quoted {
                words: "evidence of strong and capable management",
                cited: SELECT_BLUE_CHIP_MANAGEMENT_CITED,
            },
            Piece::Said("."),
        ]),
        // D, "A low figure", without its band.
        low: Part::Written(&[
            Piece::Said("A low figure means "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" were flat, "),
            Piece::Term {
                words: "cyclical",
                of: Term::Cyclical,
            },
            Piece::Said(" or falling. A "),
            Piece::Term {
                words: "mature business",
                of: Term::MatureBusiness,
            },
            Piece::Said(" with steady, flat earnings scores low and may still pay a safe "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said("."),
        ]),
        misleads: Part::Written(&[
            // D, "Where it misleads", its first and second items.
            Piece::Said(
                "A one-off bad year followed by a normal one adds a rise. The recovery is counted \
                 as improvement. A ",
            ),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" that narrows counts as improvement. "),
            // D, its third item, each size and each count of years said
            // without its number.
            Piece::Said(
                "A small rise counts the same as a large one, and it says nothing of the \
                 level: a company can rise in most years and fall far in the others. ",
            ),
            // D, its fourth and fifth items.
            Piece::Term {
                words: "Buying back shares",
                of: Term::BuyingBackShares,
            },
            Piece::Said(" raises "),
            Piece::Term {
                words: "earnings per share",
                of: Term::EarningsPerShare,
            },
            Piece::Said(" without the business earning more. "),
            Piece::Term {
                words: "Splits",
                of: Term::Split,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "businesses discontinued",
                of: Term::DiscontinuedBusiness,
            },
            Piece::Said(" are "),
            Piece::Term {
                words: "restated",
                of: Term::Restated,
            },
            Piece::Said(" only for the years later "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(
                " quote, so the comparison at that boundary can be wrong in either direction. ",
            ),
            // The record, "The names, and what each catalogue entry says",
            // for the years D's sixth item counts, and then that item.
            Piece::Said("It reads this year and the "),
            YEARS,
            Piece::Said(
                " years before it. With fewer years of history than that it is absent, not low.",
            ),
        ]),
        source: Part::Written(&[
            // D, "Source", the criterion's place said as the record's table
            // of the six lists it, and the criteria named whole.
            Piece::Said("The last of the Criteria for Select "),
            Piece::Term {
                words: "Blue Chips",
                of: Term::BlueChip,
            },
            Piece::Said(", Investment Quality Trends: "),
            Piece::Quoted {
                words: "Earnings improved in at least 7 of the last 12 years.",
                cited: SELECT_BLUE_CHIP_EARNINGS_CRITERION_CITED,
            },
            Piece::Beside(&[Term::Earnings]),
            Piece::Said(" Whether \"earnings\" means "),
            Piece::Term {
                words: "per share",
                of: Term::Share,
            },
            Piece::Said(" is the tool's reading."),
        ]),
        unit: Unit::Years,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::EarningsPerShareDiluted],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            NOT_IN_ONE_CURRENCY,
        ],
    },
    readings: &[None],
    derived: earnings_per_share_increase_years,
};

/// The year test, then every read of the window and the one-currency rule
/// over it, then the count.
fn earnings_per_share_increase_years(computing: &Computing) -> Result<Number, Reasons> {
    let year = year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let &[earnings_per_share_diluted] = EARNINGS_PER_SHARE_INCREASE_YEARS.entry.inputs else {
        unreachable!("the count reads one input")
    };
    let earnings = window(&year, earnings_per_share_diluted)?;
    Ok(years_above_the_year_before(&earnings, whatever_its_sign))
}

/// A year before of any figure, from which a rise is an improvement.
fn whatever_its_sign(_: &Number) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::EARNINGS_PER_SHARE_INCREASE_YEARS;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &EARNINGS_PER_SHARE_INCREASE_YEARS.entry;
        assert_eq!(entry.name, "earnings_per_share_increase_years");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "The number of years, among the 12 years ending at this year, whose diluted \
             earnings per common share from continuing operations are above the year before's, \
             a loss that narrows included. It is stated over a year, reads this year and the 12 \
             years before it, and is absent unless every one of the 13 is read. It reads the \
             criterion 'Earnings improved in at least 7 of the last 12 years' of Investment \
             Quality Trends' Criteria for Select Blue Chips."
        );
        assert_eq!(entry.unit, Unit::Years);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::EarningsPerShareDiluted]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "not_in_one_currency",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &EARNINGS_PER_SHARE_INCREASE_YEARS.entry;
        let used = [
            ("diluted", Term::Diluted),
            ("earnings per common share", Term::EarningsPerShare),
            ("common share", Term::Common),
            ("continuing operations", Term::ContinuingOperations),
            ("loss", Term::Loss),
            ("stated over a year", Term::Duration),
            ("Earnings", Term::Earnings),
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
