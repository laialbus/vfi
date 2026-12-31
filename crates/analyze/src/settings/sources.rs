//! The sources more than one file of settings cites, each named once. A
//! metric that cites the survey names it here too, by [`survey_cited`].
//!
//! The names, the addresses, the survey's date, page count and digest, and
//! the statement's own words are those of
//! `docs/adr/discounted-cash-flow-and-margin-of-safety.md` and
//! `docs/adr/dividend-discount-valuation-and-margin-of-safety.md`.

use crate::terms::Term;
use crate::words::Piece;

macro_rules! cost_of_capital_table {
    () => {
        concat!(
            "Damodaran, A., Cost of Equity and Capital (US), Stern School of Business, New York ",
            "University",
        )
    };
}

/// Damodaran's table of costs of equity and capital, as a sentence a reader
/// is shown names it, cut where its title uses a term.
pub(super) const COST_OF_CAPITAL_TABLE_SAID: &[Piece] = &{
    let (author, title) = cost_of_capital_table!().split_at("Damodaran, A., ".len());
    let (equity, rest) = title.split_at("Cost of Equity".len());
    let (and, rest) = rest.split_at(" and ".len());
    let (capital, rest) = rest.split_at("Capital".len());
    [
        Piece::Said(author),
        Piece::Term {
            words: equity,
            of: Term::CostOfEquity,
        },
        Piece::Said(and),
        Piece::Term {
            words: capital,
            of: Term::CostOfCapital,
        },
        Piece::Said(rest),
    ]
};

/// Where that table stands.
pub(super) const COST_OF_CAPITAL_TABLE_CITED: &str = concat!(
    cost_of_capital_table!(),
    ", https://pages.stern.nyu.edu/~adamodar/New_Home_Page/datafile/wacc.html",
);

/// Where a passage of Damodaran's survey stands: the survey, the copy read
/// and the page.
macro_rules! survey_cited {
    ($page:literal) => {
        concat!(
            "Damodaran, A., Valuation Approaches and Metrics: A Survey of the Theory and ",
            "Evidence, Stern School of Business, New York University, November 2006, ",
            "https://pages.stern.nyu.edu/~adamodar/pdfiles/papers/valuesurvey.pdf, 77 pages, ",
            "sha256 9bb7f22c1a7a6b10e37421e126ff0c07b062425fe0b1f23d409516c3386897eb, page ",
            $page,
        )
    };
}

pub(crate) use survey_cited;

/// Where the survey says what makes a flow to the firm hard to estimate for a
/// financial firm, and why the dividend discount model is used of one.
pub(super) const SURVEY_FINANCIAL_FIRMS_CITED: &str = survey_cited!("15");

/// Where the survey states the limit on a growth rate that lasts for ever.
pub(super) const SURVEY_GROWTH_LIMIT_CITED: &str = survey_cited!("11");

macro_rules! longer_run_goals {
    () => {
        concat!(
            "Federal Open Market Committee, Statement on Longer-Run Goals and Monetary Policy ",
            "Strategy",
        )
    };
}

/// The Federal Open Market Committee's statement of its goals, as a sentence
/// a reader is shown names it.
pub(super) const LONGER_RUN_GOALS_SAID: &str = longer_run_goals!();

/// Where that statement stands.
pub(super) const LONGER_RUN_GOALS_CITED: &str = concat!(
    longer_run_goals!(),
    ", https://www.federalreserve.gov/monetarypolicy/files/FOMC_LongerRunGoals.pdf, 2 pages, ",
    "\"Adopted effective January 24, 2012; as reaffirmed effective January 27, 2026\"",
);
