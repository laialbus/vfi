//! The window of the Criteria for Select Blue Chips that Investment Quality
//! Trends publishes, over which its first and sixth criteria count years. Which
//! criteria the tool reads, how, and why no threshold of the source enters
//! analyze is `docs/adr/dividend-quality-heuristics.md`'s, under the method
//! version.
//!
//! The origin, named as `docs/adr/relative-dividend-yield.md` names it: Weiss
//! and Lowe, *Dividends Don't Lie*, 1988, not read from the workspace.
//!
//! Source: two pages of Investment Quality Trends, live HTML with no stable
//! digest, each read whole on 2026-12-16 and quoted as it stood that day,
//! whitespace collapsed.
//!
//! - <https://www.iqtrends.com/value_identification_basics.php>, "Value
//!   Identification Basics", under "Criteria for Select Blue Chips": criterion
//!   1, "Dividend increases 5 times in the last 12 years", and criterion 6,
//!   "Earnings improved in at least 7 of the last 12 years."
//! - <https://www.iqtrends.com/blue_chip_criterion_explanations.php>, "Blue
//!   Chip Criterion Explained": "Both Criterions 1 and 6 reference 12 years;
//!   dividend increases in five of the last 12 years and earnings improvement
//!   in seven of the last 12 years." And: "The average business/economic cycle
//!   lasts approximately four years. Over the course of 12 years then, the
//!   economy and markets will go through three complete cycles."

/// How many years, ending at the year computed at, a count of years above the
/// year before compares, each with the year before it, so that it reads one
/// year more than this.
///
/// Source: the basics page's criteria 1 and 6, "the last 12 years", and the
/// explanations page's "Both Criterions 1 and 6 reference 12 years", above.
pub(crate) const SELECT_BLUE_CHIP_YEARS: usize = 12;
