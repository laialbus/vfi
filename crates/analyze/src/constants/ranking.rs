//! The numbers a ranking reads beyond zero and one: its version, and the month
//! from whose first day a cross-section reads years ending in the calendar
//! year before. Why the month, and how old a latest year may be, is
//! `docs/adr/how-a-ranking-scores-and-orders-companies.md`'s, under
//! `RANKING_VERSION`.
//!
//! The month's origin, named as the record names it: Asness, C. S.,
//! Frazzini, A., and Pedersen, L. H., "Quality Minus Junk", *Review of
//! Accounting Studies* 24(1), 2019, pp. 34–112. Read from the publisher's
//! version as the Copenhagen Business School's research portal serves it, at
//! <https://research-api.cbs.dk/ws/portalfiles/portal/60211462/lasse_heje_pedersen_et_al_quality_minus_junk_publishersversion.pdf>,
//! 80 pages, 2,297,561 bytes, sha256
//! `7b6920019a6e9b37fca9682291f0c3cbb40c4fae602ec17ba28918504f2587e8`. A page
//! is the journal's, as printed at its foot; the portal's cover sheet comes
//! first, so the journal's page 42 is the file's tenth.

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
