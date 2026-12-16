//! A calendar date, as an ask of a price source names one and as an answer
//! dates a row.

use std::fmt;

/// A day of the Gregorian calendar. Later days compare greater.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Date {
    // In this order, because the derived comparison reads them in it.
    year: u16,
    month: u8,
    day: u8,
}

impl Date {
    /// The date `written` is, if it is one, written `YYYY-MM-DD`.
    pub(super) fn read(written: &str) -> Option<Self> {
        let written: [u8; 10] = written.as_bytes().try_into().ok()?;
        let [y1, y2, y3, y4, b'-', m1, m2, b'-', d1, d2] = written else {
            return None;
        };

        let year = number(&[y1, y2, y3, y4])?;
        let month = u8::try_from(number(&[m1, m2])?).ok()?;
        let day = u8::try_from(number(&[d1, d2])?).ok()?;

        let exists = (1..=12).contains(&month) && (1..=days_in(year, month)).contains(&day);
        exists.then_some(Self { year, month, day })
    }

    /// The date `written` is, if it is one written `YYYY-MM-DD` and followed by
    /// exactly `T00:00:00.000Z`, the one form
    /// `docs/adr/how-a-price-date-reaches-analyze.md` accepts of Tiingo.
    ///
    /// Any other time, offset or precision leaves open which day is meant, so
    /// it is not read as one.
    pub(super) fn read_at_midnight_utc(written: &str) -> Option<Self> {
        written
            .strip_suffix("T00:00:00.000Z")
            .and_then(Self::read)
    }

    /// The date `days` before this one, and no earlier than the first one that
    /// can be written.
    pub(super) fn days_before(self, days: u32) -> Self {
        (0..days).fold(self, |date, _| date.day_before())
    }

    /// The same day `years` earlier. 29 February becomes 1 March where that year
    /// has none, so the range between the two is never over `years`.
    pub(super) fn years_before(self, years: u16) -> Self {
        let year = self.year.saturating_sub(years);
        if self.day > days_in(year, self.month) {
            return Self {
                year,
                month: 3,
                day: 1,
            };
        }
        Self { year, ..self }
    }

    fn day_before(self) -> Self {
        let Self { year, month, day } = self;
        match (year, month, day) {
            (0, 1, 1) => self,
            (_, 1, 1) => Self {
                year: year - 1,
                month: 12,
                day: 31,
            },
            (_, _, 1) => Self {
                year,
                month: month - 1,
                day: days_in(year, month - 1),
            },
            _ => Self {
                day: day - 1,
                ..self
            },
        }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn number(digits: &[u8]) -> Option<u16> {
    digits.iter().try_fold(0, |number, digit| {
        digit
            .is_ascii_digit()
            .then(|| number * 10 + u16::from(digit - b'0'))
    })
}

fn days_in(year: u16, month: u8) -> u8 {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::Date;

    fn date(written: &str) -> Date {
        Date::read(written).unwrap_or_else(|| panic!("{written} is a date"))
    }

    #[test]
    fn a_calendar_date_reads_and_prints_as_it_was_written() {
        for written in ["2030-01-02", "2028-02-29", "2000-02-29", "0000-12-31"] {
            assert_eq!(date(written).to_string(), written);
        }
    }

    #[test]
    fn what_is_not_a_calendar_date_is_not_read_as_one() {
        for written in [
            "",
            "2030-1-2",
            "2030-01-02T00:00:00.000Z",
            " 2030-01-02",
            "2030/01/02",
            "20300102",
            "+030-01-02",
            "2030-00-01",
            "2030-13-01",
            "2030-01-00",
            "2030-01-32",
            "2030-04-31",
            "2030-02-29",
            "1900-02-29",
            "２0-01-02",
        ] {
            assert_eq!(Date::read(written), None, "{written:?}");
        }
    }

    #[test]
    fn midnight_utc_after_a_calendar_date_reads_as_that_date_and_nothing_else_does() {
        assert_eq!(
            Date::read_at_midnight_utc("2030-01-02T00:00:00.000Z"),
            Some(date("2030-01-02"))
        );
        for written in [
            "2030-01-02",
            "2030-01-02T05:00:00.000Z",
            "2030-01-02T00:00:00.000+00:00",
            "2030-01-02T00:00:00.000-05:00",
            "2030-01-02T00:00:00Z",
            "2030-01-02T00:00:00.0Z",
            "2030-01-02T00:00:00.000000Z",
            "2030-01-02t00:00:00.000z",
            "2030-01-02 00:00:00.000Z",
            "2030-02-30T00:00:00.000Z",
            "2030-1-2T00:00:00.000Z",
            "T00:00:00.000Z",
        ] {
            assert_eq!(Date::read_at_midnight_utc(written), None, "{written:?}");
        }
    }

    #[test]
    fn days_are_counted_back_over_the_end_of_a_month_and_of_a_year() {
        assert_eq!(date("2030-03-03").days_before(3), date("2030-02-28"));
        assert_eq!(date("2028-03-03").days_before(3), date("2028-02-29"));
        assert_eq!(date("2030-05-01").days_before(1), date("2030-04-30"));
        assert_eq!(date("2030-01-03").days_before(7), date("2029-12-27"));
        assert_eq!(date("0000-01-02").days_before(7), date("0000-01-01"));
    }

    #[test]
    fn years_are_counted_back_to_a_day_that_exists() {
        assert_eq!(date("2030-06-28").years_before(30), date("2000-06-28"));
        assert_eq!(date("2028-02-29").years_before(28), date("2000-02-29"));
        assert_eq!(date("2028-02-29").years_before(30), date("1998-03-01"));
        assert_eq!(date("0010-06-28").years_before(30), date("0000-06-28"));
    }
}
