//! The years of a history: which of one filer's periods are years, earliest
//! first, each with the instant it closes at. The rule is
//! `docs/adr/what-each-view-shows-and-how-it-is-laid-out.md`'s, under "A
//! trend".
//!
//! Whether a duration is a year is the one year test, which
//! `metrics/reading/year.rs` holds, asked a third time: a metric stated over
//! a year asks it of the duration it computes at, and a ranking asks it for
//! each filer's latest year. The years are found afresh on each call and kept
//! nowhere, and nothing analyze computes reads what this hands back.

use vfi_contracts::canonical_concepts::Period;

use crate::metrics::YearLong;

/// A year one filer's periods hold, and the instant it closes at.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeldYear {
    year: Period,
    closes_at: Period,
}

impl HeldYear {
    /// The year: a duration, as it was handed in.
    pub fn year(&self) -> &Period {
        &self.year
    }

    /// The instant whose date is the year's end, character for character. It
    /// is named whether or not the periods handed hold it.
    pub fn closes_at(&self) -> &Period {
        &self.closes_at
    }
}

/// The years among `periods`, every period one filer holds, earliest first by
/// the day each ends: each duration the year test finds a year among them,
/// once however often it was handed.
///
/// An instant is no year, and neither is a duration the test declines: one
/// whose start or end is no date, one whose own length is not a year, and one
/// of a year's length that shares a day with another of them. Where the
/// periods lack a year, none is made up.
pub fn years(periods: &[Period]) -> Vec<HeldYear> {
    let year_long: Vec<(&Period, &str, YearLong)> = periods
        .iter()
        .filter_map(|period| match period {
            Period::Duration { start, end } => {
                Some((period, &**end, YearLong::read(start, end).ok()?))
            }
            Period::Instant { .. } => None,
        })
        .collect();
    let mut years: Vec<(&Period, &str)> = year_long
        .iter()
        .filter(|(_, _, own)| {
            own.alone_among(year_long.iter().map(|(_, _, other)| *other))
                .is_ok()
        })
        .map(|(year, end, _)| (*year, *end))
        .collect();

    // A year's end is a date in the grammar, each field in exactly its
    // digits, so the ends order by their characters as their days do. No two
    // years end on one day, since they would share it, so a year handed twice
    // stands together once they are ordered.
    years.sort_by_key(|(_, end)| *end);
    years.dedup();

    years
        .into_iter()
        .map(|(year, end)| HeldYear {
            year: year.clone(),
            closes_at: Period::Instant { at: end.into() },
        })
        .collect()
}
