//! Which row each company is read at: its latest year, and a balance at that
//! year's end. Why is the record's "Which row each company is read at".

use vfi_contracts::canonical_concepts::Period;

use super::{Company, Found, Row, Struck};
use crate::constants::ranking::ALIGNMENT_MONTH;
use crate::date::Date;
use crate::metrics::{OVERLAPS_ANOTHER_YEAR, YearLong};

/// One company's rows, as a ranking reads them.
pub(super) struct Reading<'s> {
    year: &'s Row,
    end: Date,
    /// The row at the instant whose date is the year's end, character for
    /// character, where there is one.
    instant: Option<&'s Row>,
    passed_over: Vec<Period>,
}

/// A filer's latest year on or before a date.
struct Latest<'p> {
    /// The year's place among the periods handed.
    at: usize,
    year: &'p Period,
    end: Date,
    passed_over: Vec<Period>,
}

/// A filer's latest year on or before `as_of`, where `periods` are every
/// period it holds, or every duration: of the durations the year test passes
/// over every duration among them, the one whose end is latest. Where there
/// is none, the durations passed over.
fn latest<'p>(
    periods: impl Iterator<Item = &'p Period>,
    as_of: Date,
) -> Result<Latest<'p>, Vec<Period>> {
    let durations: Vec<((usize, &Period), Date, Result<YearLong, &str>)> = periods
        .enumerate()
        .filter_map(|(at, period)| match period {
            Period::Duration { start, end } => {
                Some(((at, period), Date::read(end)?, YearLong::read(start, end)))
            }
            Period::Instant { .. } => None,
        })
        .collect();
    let year_long: Vec<YearLong> = durations
        .iter()
        .filter_map(|(_, _, own)| own.ok())
        .collect();
    let tested: Vec<((usize, &Period), Date, Result<(), &str>)> = durations
        .iter()
        .filter(|(_, end, _)| end.on_or_before(as_of))
        .map(|(held, end, own)| {
            let test = own.and_then(|own| own.alone_among(year_long.iter().copied()));
            (*held, *end, test)
        })
        .collect();

    let latest = tested.iter().filter(|(_, _, test)| test.is_ok()).fold(
        None,
        |latest: Option<((usize, &Period), Date)>, (held, end, _)| match latest {
            Some((_, kept)) if end.on_or_before(kept) => latest,
            _ => Some((*held, *end)),
        },
    );

    let mut passed_over: Vec<Period> = tested
        .iter()
        .filter(|(_, end, test)| {
            *test == Err(OVERLAPS_ANOTHER_YEAR)
                && latest.is_none_or(|(_, kept)| !end.on_or_before(kept))
        })
        .map(|((_, period), _, _)| (*period).clone())
        .collect();
    passed_over.sort_by(|one, other| dates(one).cmp(&dates(other)));

    match latest {
        Some(((at, year), end)) => Ok(Latest {
            at,
            year,
            end,
            passed_over,
        }),
        None => Err(passed_over),
    }
}

/// The periods a filer that holds `durations` is read at as of `as_of`: its
/// latest year, and the instant whose date is that year's end, character for
/// character. None where it has no such year.
pub(super) fn read_at(durations: &[Period], as_of: Date) -> Vec<Period> {
    match latest(durations.iter(), as_of) {
        Ok(Latest { year, .. }) => vec![
            year.clone(),
            Period::Instant {
                at: dates(year).1.into(),
            },
        ],
        Err(_) => Vec::new(),
    }
}

impl<'s> Reading<'s> {
    /// The reading of a filer's `rows` at its latest year on or before
    /// `as_of`. Where there is none, the durations passed over.
    pub(super) fn latest(rows: &[&'s Row], as_of: Date) -> Result<Reading<'s>, Vec<Period>> {
        let Latest {
            at,
            end,
            passed_over,
            ..
        } = latest(rows.iter().map(|row| &row.period), as_of)?;
        let year = rows[at];
        let year_end = dates(&year.period).1;
        let instant = rows
            .iter()
            .copied()
            .find(|row| matches!(&row.period, Period::Instant { at } if **at == *year_end));
        Ok(Reading {
            year,
            end,
            instant,
            passed_over,
        })
    }

    pub(super) fn company(&self, cik: &str) -> Company {
        Company {
            cik: cik.into(),
            year: self.year.period.clone(),
            passed_over: self.passed_over.clone(),
        }
    }

    /// The cell for `metric` at the year, or where it is stated at an
    /// instant, at the year's end. A metric with no cell is not held there.
    pub(super) fn found(&self, metric: &str, instant: bool) -> Result<&'s Found, Struck> {
        let row = if instant {
            self.instant.ok_or_else(|| Struck::NoInstant {
                at: dates(&self.year.period).1.into(),
            })?
        } else {
            self.year
        };
        Ok(row
            .cells
            .iter()
            .find(|cell| *cell.metric == *metric)
            .map_or(&Found::NotHeld, |cell| &cell.found))
    }

    /// Whether the year ends before the first day of the calendar year
    /// `as_of` allows: from the first of `ALIGNMENT_MONTH` the year before
    /// `as_of`'s, and before it the year before that.
    pub(super) fn out_of_date(&self, as_of: Date) -> bool {
        let year_before = as_of.year().checked_sub(1);
        let limit = if as_of.month() < ALIGNMENT_MONTH {
            year_before.and_then(|year| year.checked_sub(1))
        } else {
            year_before
        };
        limit.is_some_and(|limit| self.end.year() < limit)
    }
}

/// A period's start and end as characters, an instant's date standing as
/// both.
fn dates(period: &Period) -> (&str, &str) {
    match period {
        Period::Duration { start, end } => (start, end),
        Period::Instant { at } => (at, at),
    }
}
