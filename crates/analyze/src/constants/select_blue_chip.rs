//! The window of the Criteria for Select Blue Chips that Investment Quality
//! Trends publishes, over which its first and sixth criteria count years. Which
//! criteria the tool reads, how, and why no threshold of the source enters
//! analyze is `docs/adr/dividend-quality-heuristics.md`'s, under the method
//! version.
//!
//! Source: the origin and the two pages `cited` names, once, for these
//! comments and for the source a reader is shown. The origin is named as
//! `docs/adr/relative-dividend-yield.md` names it. Each page is live HTML with
//! no stable digest, read whole on 2026-12-16 and quoted here as it stood that
//! day, whitespace collapsed.
//!
//! - The basics page, under "Criteria for Select Blue Chips": criterion 1,
//!   "Dividend increases 5 times in the last 12 years", and criterion 6,
//!   "Earnings improved in at least 7 of the last 12 years."
//! - The explanations page: "Both Criterions 1 and 6 reference 12 years;
//!   dividend increases in five of the last 12 years and earnings improvement
//!   in seven of the last 12 years." And: "The average business/economic cycle
//!   lasts approximately four years. Over the course of 12 years then, the
//!   economy and markets will go through three complete cycles."

/// Where a passage of the publisher's stands: the page it is on, the day that
/// page was read whole and its address, and the origin, which is not read
/// from the workspace. A criterion stands on the basics page.
macro_rules! cited {
    (criterion $criterion:literal) => {
        cited!(
            "\"Value Identification Basics\", under \"Criteria for Select Blue Chips\", ",
            "criterion ",
            $criterion,
            ", read whole on 2026-12-16 at ",
            "https://www.iqtrends.com/value_identification_basics.php"
        )
    };
    ($($stands:literal),+) => {
        concat!(
            "Investment Quality Trends, ",
            $($stands,)+
            " and quoted as it stood that day; the origin, Weiss and Lowe, Dividends Don't ",
            "Lie, 1988, was not read",
        )
    };
}

/// Where the criterion on dividend increases stands.
pub(crate) const SELECT_BLUE_CHIP_DIVIDEND_CRITERION_CITED: &str = cited!(criterion "1");

/// Where the criterion on earnings stands.
pub(crate) const SELECT_BLUE_CHIP_EARNINGS_CRITERION_CITED: &str = cited!(criterion "6");

/// Where the publisher says what twelve years of steady and improving
/// earnings and dividends are evidence of, on the explanations page. The
/// passage is quoted as `docs/adr/dividend-quality-heuristics.md` quotes it,
/// from that record's own reading of the page, the day before the reading
/// above.
pub(crate) const SELECT_BLUE_CHIP_MANAGEMENT_CITED: &str = cited!(
    "\"Blue Chip Criterion Explained\", read whole on 2026-12-15 at ",
    "https://www.iqtrends.com/blue_chip_criterion_explanations.php"
);

/// How many years, ending at the year computed at, a count of years above the
/// year before compares, each with the year before it, so that it reads one
/// year more than this.
///
/// Source: the basics page's criteria 1 and 6, "the last 12 years", and the
/// explanations page's "Both Criterions 1 and 6 reference 12 years", above.
pub(crate) const SELECT_BLUE_CHIP_YEARS: usize = 12;
