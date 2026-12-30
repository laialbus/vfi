//! The numbers a ranking reads beyond zero and one: its version, and the month
//! from whose first day a cross-section reads years ending in the calendar
//! year before. Why the month, and how old a latest year may be, is
//! `docs/adr/how-a-ranking-scores-and-orders-companies.md`'s, under
//! `RANKING_VERSION`.
//!
//! Source: the origin and the copy `cited` names, once, for these comments
//! and for the source a reader is shown. The origin is named as the record
//! names it. The copy is the publisher's version, 80 pages, 2,297,561 bytes.
//! The portal's downloads do not agree byte for byte, so no digest names it. A
//! page is the journal's, as printed at its foot; the portal's cover sheet
//! comes first, so the journal's page 42 is the file's tenth.

/// Where a passage of the paper stands: the origin, the journal's page, and
/// the open copy.
macro_rules! cited {
    ($page:literal) => {
        concat!(
            "Asness, C. S., Frazzini, A., and Pedersen, L. H., \"Quality Minus Junk\", ",
            "Review of Accounting Studies 24(1), 2019, pp. 34–112, page ",
            $page,
            " as the journal prints it, in the publisher's version as the Copenhagen ",
            "Business School's research portal serves it, at ",
            "https://research-api.cbs.dk/ws/portalfiles/portal/60211462/",
            "lasse_heje_pedersen_et_al_quality_minus_junk_publishersversion.pdf",
        )
    };
}

/// The paper, as a sentence a reader is shown names it. Its year, its
/// journal and its pages stand in a citation alone.
pub(crate) const QUALITY_MINUS_JUNK_SAID: &str =
    "the paper Quality Minus Junk, by Asness, Frazzini and Pedersen";

/// Where the paper aligns a year's figures to a month: the passage
/// [`ALIGNMENT_MONTH`] quotes.
pub(crate) const QUALITY_MINUS_JUNK_ALIGNMENT_CITED: &str = cited!("42");

/// Where the paper ranks its figures before it scores them. The passage is
/// quoted as `docs/adr/how-a-ranking-scores-and-orders-companies.md` quotes
/// it, under "How figures of different units become one score", which names
/// the page and no copy.
pub(crate) const QUALITY_MINUS_JUNK_RANKS_CITED: &str = cited!("43");

/// The ranking version: how a screen and a ranking read stored rows and
/// score companies, named once so that every answer records it. When it moves
/// is `docs/adr/how-a-ranking-scores-and-orders-companies.md`'s: when a rule
/// of that record changes.
///
/// Its value is set by
/// `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`,
/// which lets metrics 17 to 22 into the ranking's table: "`RANKING_VERSION`
/// moves once, in task 2."
pub(crate) const RANKING_VERSION: u32 = 2;

/// June, as the month's place in the year: from its first day, a company's
/// latest year must end in the calendar year before the as-of date or later,
/// and before it, in the year before that or later.
///
/// Source: page 42, "We follow the standard convention (Fama and French
/// (1992) and align accounting variables at the end of the firm’s fiscal year
/// ending anywhere in calendar year t-1 to June of calendar year t."
pub(crate) const ALIGNMENT_MONTH: u32 = 6;
