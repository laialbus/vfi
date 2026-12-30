//! The window of the Criteria for Select Blue Chips that Investment Quality
//! Trends publishes, over which its first and sixth criteria count years. Which
//! criteria the tool reads, how, and why no threshold of the source enters
//! analyze is `docs/adr/dividend-quality-heuristics.md`'s, under the method
//! version. The publisher's other pages that analyze quotes are named here too,
//! each once.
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
//!
//! `docs/adr/relative-dividend-yield.md` rests on four pages more, each read
//! whole on 2026-12-14 and again on 2026-12-30, with every passage that record
//! quotes standing on both days. Two are named in constants below. No words a
//! reader is shown quote the other two:
//!
//! - "About", <https://www.iqtrends.com/about.php>.
//! - "Newsletter Content Overview",
//!   <https://www.iqtrends.com/content_overview.php>.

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

/// Where the publisher asks for a run of years with a dividend, says how a
/// short run is read, and says what it lacks to explain that. The page was
/// 37,917 bytes that day.
pub(crate) const SELECT_BLUE_CHIP_UNINTERRUPTED_DIVIDENDS_CITED: &str = cited!(
    "\"Blue Chip Criterion Explained\", under \"Criterion 5: At Least 25 Years of ",
    "Uninterrupted Dividends\", read whole on 2026-12-30 at ",
    "https://www.iqtrends.com/blue_chip_criterion_explanations.php"
);

/// Where the publisher says over what its own areas of yield were
/// established, and how far to trust them.
pub(crate) const INVESTMENT_QUALITY_TRENDS_YIELDS_CITED: &str = concat!(
    "Investment Quality Trends, \"Dividend Increases & Yields to Watch\", ",
    "https://www.iqtrends.com/dividends_yields.php, live HTML with no stable digest, read on ",
    "2026-12-14",
);

/// Where the publisher says what each column of its tables is, and how it
/// reads a high and a low yield.
pub(crate) const INVESTMENT_QUALITY_TRENDS_DATA_TABLES_CITED: &str = cited!(
    "\"Understanding IQT Data Tables\", read whole on 2026-12-30 at ",
    "https://www.iqtrends.com/understanding_data_tables.php"
);

/// How many years, ending at the year computed at, a count of years above the
/// year before compares, each with the year before it, so that it reads one
/// year more than this.
///
/// Source: the basics page's criteria 1 and 6, "the last 12 years", and the
/// explanations page's "Both Criterions 1 and 6 reference 12 years", above.
pub(crate) const SELECT_BLUE_CHIP_YEARS: usize = 12;
