//! The one reader of a date in the derivation. It reads a date, steps it back
//! one day, counts the days between two and writes it in the grammar it was
//! read in. Why a metric reads a date, and only so, is
//! `docs/adr/which-other-period-a-metric-reads.md`'s, under the method
//! version. Whether a date ends its month and whether two dates are a year
//! apart in one month are `docs/adr/which-duration-precedes-a-duration.md`'s,
//! for the test of whether a duration is a year and for nothing else. The
//! count of days is
//! `docs/adr/what-a-ranking-over-the-whole-corpus-costs-and-what-the-landing-view-is-handed.md`'s,
//! for the two lengths in weeks of that same test and for nothing else: no
//! rule reads a window of days through it. Whether one date is on or before
//! another is that record's and `docs/adr/share-basis-rule-dates.md`'s: the
//! ordering is used by that record's alone clause and by the share-basis rule
//! with its covered range. `docs/adr/how-a-ranking-scores-and-orders-companies.md`
//! gives it a third use, picking each company's latest year and comparing it
//! with the ranking's date, and reads a date's year and month for how old a
//! latest year may be.

use crate::constants::calendar::{
    CENTURY_DIVISOR, DAY_DIGITS, LEAP_CENTURY_DIVISOR, LEAP_DIVISOR, MONTH_DIGITS, MONTH_LENGTHS,
    MONTHS, YEAR_DIGITS,
};
use crate::constants::figure::RADIX;
use crate::words::{Part, Piece, Sentence};

/// The `declined` condition of a read whose duration's start states no day
/// with one before it: a start outside the grammar, or `0000-01-01`, the one
/// start in it with no day before it.
pub(crate) const START_NOT_A_DATE: &str = "start_not_a_date";

pub(crate) const START_NOT_A_DATE_SAID: Sentence = Sentence {
    name: START_NOT_A_DATE,
    carries: &[],
    // The meaning of the condition in "The date reading, defined once" of
    // `docs/adr/which-other-period-a-metric-reads.md`, and "A duration that is
    // not a year" of `docs/adr/which-duration-precedes-a-duration.md`.
    said: Part::Written(&[Piece::Said(
        "The first day of the period is not given as a date the tool can work from.",
    )]),
    account: Some(Part::Written(&[Piece::Said(
        "This figure needs the day before the period starts, either to read an \
         amount on that day or to tell whether the period is a full year. What is \
         given as the first day does not let the tool name the day before it. The \
         tool does not guess the day, so the figure is blank.",
    )])),
};

/// What stands between the fields, RFC 3339 §5.6's `full-date`.
const SEPARATOR: &str = "-";

/// The day before the day `start` states, written as `start` is, or none
/// where `start` states no day with one before it, which is
/// `START_NOT_A_DATE`.
///
/// This is the instant a duration starting at `start` opens at. Source:
/// Engel, P., Hamscher, W., Shuetrim, G., vun Kannon, D., and Wallis, H.,
/// *Extensible Business Reporting Language (XBRL) 2.1*, XBRL International,
/// Recommendation 2003-12-31 with errata corrections to 2013-02-20, §4.7.2:
/// "A date, with no time part, in the content of an startDate element is
/// defined to be equivalent to specifying a dateTime of the same date, and
/// T00:00:00 (midnight at the start of the day). A date, with no time part,
/// in the endDate or instant element is defined to be equivalent to
/// specifying a dateTime of the same date plus P1D and with a time part of
/// T00:00:00. This represents midnight at the end of the day." So an instant
/// dated the day before a start is the moment that start begins at.
pub(crate) fn day_before(start: &str) -> Option<Box<str>> {
    Date::read(start)?.previous().map(Date::written)
}

/// A day on the proleptic Gregorian calendar, as its three calendar fields.
/// They are not amounts, and no figure is made of them.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Date {
    year: u32,
    month: u32,
    day: u32,
}

impl Date {
    /// The date the characters state in RFC 3339's `full-date`, or none where
    /// they are outside it: the year, month and day each in exactly their
    /// field's digits, joined by `SEPARATOR`, with a month from the first to
    /// the `MONTHS`th and a day from the first to that month's length in
    /// that year.
    pub(crate) fn read(characters: &str) -> Option<Date> {
        let mut fields = characters.split(SEPARATOR);
        let year = field(fields.next()?, YEAR_DIGITS)?;
        let month = field(fields.next()?, MONTH_DIGITS)?;
        let day = field(fields.next()?, DAY_DIGITS)?;
        let in_grammar = fields.next().is_none()
            && (1..=MONTHS).contains(&month)
            && (1..=days_in(year, month)).contains(&day);
        in_grammar.then_some(Date { year, month, day })
    }

    /// The day before, or none before the first day of year zero. Across a
    /// month it is the previous month's last day, and across a year
    /// December's.
    pub(crate) fn previous(self) -> Option<Date> {
        if self.day > 1 {
            Some(Date {
                day: self.day - 1,
                ..self
            })
        } else if self.month > 1 {
            let month = self.month - 1;
            Some(Date {
                month,
                day: days_in(self.year, month),
                ..self
            })
        } else {
            let year = self.year.checked_sub(1)?;
            Some(Date {
                year,
                month: MONTHS,
                day: days_in(year, MONTHS),
            })
        }
    }

    /// The characters of the date in RFC 3339's `full-date`.
    pub(crate) fn written(self) -> Box<str> {
        [
            written_field(self.year, YEAR_DIGITS),
            written_field(self.month, MONTH_DIGITS),
            written_field(self.day, DAY_DIGITS),
        ]
        .join(SEPARATOR)
        .into()
    }
}

impl Date {
    /// Whether this is the last day of its month, by that month's length in
    /// its year.
    pub(crate) fn ends_its_month(self) -> bool {
        self.day == days_in(self.year, self.month)
    }

    /// Whether `later` is in this date's month, in the year after this
    /// date's year, read from the calendar fields alone.
    pub(crate) fn in_its_month_a_year_before(self, later: Date) -> bool {
        self.month == later.month && self.year.checked_add(1) == Some(later.year)
    }

    /// How many days after this date `later` is, or none where it is before
    /// it: stepping `later` back that many days gives this date.
    ///
    /// Read by the year test for the two lengths in weeks and by nothing
    /// else, as
    /// `docs/adr/what-a-ranking-over-the-whole-corpus-costs-and-what-the-landing-view-is-handed.md`
    /// has it.
    pub(crate) fn days_to(self, later: Date) -> Option<usize> {
        let days = later.day_number().checked_sub(self.day_number())?;
        Some(usize::try_from(days).expect("a count of days in the grammar is an index"))
    }

    /// Which day this is, the first day of year zero being the first.
    fn day_number(self) -> u32 {
        let leap_years = leap_years_before(self.year);
        let common_years = self.year - leap_years;
        let in_common: u32 = MONTH_LENGTHS.iter().map(|(common, _)| common).sum();
        let in_leap: u32 = MONTH_LENGTHS.iter().map(|(_, leap)| leap).sum();
        let in_months: u32 = (1..self.month).map(|month| days_in(self.year, month)).sum();
        common_years * in_common + leap_years * in_leap + in_months + self.day
    }

    /// Whether this date is on or before `other`: an earlier year, or the
    /// same year and an earlier month, or the same month and an earlier or
    /// the same day.
    ///
    /// The one ordering of dates in the derivation, used by the alone clause
    /// of `docs/adr/which-duration-precedes-a-duration.md`, by the
    /// share-basis rule of `docs/adr/what-analyze-takes-and-returns.md` with
    /// its covered range, and by a ranking to pick each company's latest year
    /// on or before its as-of date. It never seeks a row and never sorts. It
    /// picks the earliest and the latest only among the trading dates of one
    /// crossing's prices, the earlier and the later only of a figure's period
    /// end and a close's trading date, and the latest only among the years
    /// store holds for one filer.
    pub(crate) fn on_or_before(self, other: Date) -> bool {
        (self.year, self.month, self.day) <= (other.year, other.month, other.day)
    }

    pub(crate) fn year(self) -> u32 {
        self.year
    }

    /// From the first, January, to the `MONTHS`th.
    pub(crate) fn month(self) -> u32 {
        self.month
    }
}

/// The value of a field written in exactly `width` ASCII digits, or none.
/// Each digit is read as the amount reader reads it.
fn field(characters: &str, width: usize) -> Option<u32> {
    if characters.len() != width {
        return None;
    }
    characters.chars().try_fold(0, |value, character| {
        Some(value * RADIX + character.to_digit(RADIX)?)
    })
}

/// `value` in exactly `width` digits, led by zeros. Every field read or
/// stepped back fits its width.
fn written_field(value: u32, width: usize) -> String {
    let digits: Vec<char> = std::iter::successors(Some(value), |rest| Some(rest / RADIX))
        .take(width)
        .map(|rest| char::from_digit(rest % RADIX, RADIX).expect("a remainder is below the radix"))
        .collect();
    digits.into_iter().rev().collect()
}

/// How many days `month`, from the first to the `MONTHS`th, has in `year`.
fn days_in(year: u32, month: u32) -> u32 {
    let at = usize::try_from(month - 1).expect("a month is an index");
    let (common, leap) = MONTH_LENGTHS[at];
    if is_leap(year) { leap } else { common }
}

/// Whether `year` is a leap year, as RFC 3339 Appendix C reads it.
fn is_leap(year: u32) -> bool {
    year.is_multiple_of(LEAP_DIVISOR)
        && (!year.is_multiple_of(CENTURY_DIVISOR) || year.is_multiple_of(LEAP_CENTURY_DIVISOR))
}

/// How many of the years from zero to the one before `year` are leap years, as
/// `is_leap` has them. Year zero is a multiple of every divisor, so the
/// multiples of a divisor before `year` are `year` divided by it, rounded up.
fn leap_years_before(year: u32) -> u32 {
    year.div_ceil(LEAP_DIVISOR) - year.div_ceil(CENTURY_DIVISOR)
        + year.div_ceil(LEAP_CENTURY_DIVISOR)
}

#[cfg(test)]
mod tests {
    use super::{Date, START_NOT_A_DATE, day_before};

    const STEPS: [(&str, &str); 7] = [
        ("2024-01-15", "2024-01-14"),
        ("2023-05-01", "2023-04-30"),
        ("2024-01-01", "2023-12-31"),
        ("2024-03-01", "2024-02-29"),
        ("2023-03-01", "2023-02-28"),
        ("2000-03-01", "2000-02-29"),
        ("2100-03-01", "2100-02-28"),
    ];

    const NO_DAY_BEFORE: [&str; 6] = [
        "2024-1-01",
        "20240101",
        "2024-13-01",
        "2023-02-29",
        "0000-01-01",
        "",
    ];

    #[test]
    fn each_start_gives_the_day_before() {
        for (start, opening) in STEPS {
            assert_eq!(day_before(start).as_deref(), Some(opening), "{start}");
        }
    }

    #[test]
    fn a_start_that_states_no_day_before_gives_none() {
        for start in NO_DAY_BEFORE {
            assert_eq!(day_before(start), None, "{start:?}");
        }
    }

    #[test]
    fn the_first_day_of_year_zero_is_in_the_grammar_and_has_no_day_before() {
        let first = Date::read("0000-01-01").expect("0000-01-01 is a full-date");
        assert!(first.previous().is_none());
    }

    fn date(characters: &str) -> Date {
        Date::read(characters).expect(characters)
    }

    #[test]
    fn a_month_ends_on_its_length_in_its_year() {
        for end in [
            "2024-12-31",
            "2024-09-30",
            "2024-02-29",
            "2023-02-28",
            "2100-02-28",
        ] {
            assert!(date(end).ends_its_month(), "{end}");
        }
        for not_an_end in ["2024-12-30", "2024-02-28", "2024-07-14", "2024-09-01"] {
            assert!(!date(not_an_end).ends_its_month(), "{not_an_end}");
        }
    }

    #[test]
    fn a_year_before_in_its_month_is_the_same_month_of_the_next_year() {
        let in_month = [
            ("2023-12-31", "2024-12-31"),
            ("2023-02-28", "2024-02-29"),
            ("2023-09-01", "2024-09-30"),
        ];
        for (earlier, later) in in_month {
            assert!(
                date(earlier).in_its_month_a_year_before(date(later)),
                "{earlier} {later}"
            );
        }
        let not_in_month = [
            ("2023-12-31", "2023-12-31"),
            ("2023-12-31", "2025-12-31"),
            ("2023-08-31", "2024-09-30"),
            ("2024-12-31", "2023-12-31"),
            ("9999-12-31", "9999-12-31"),
        ];
        for (earlier, later) in not_in_month {
            assert!(
                !date(earlier).in_its_month_a_year_before(date(later)),
                "{earlier} {later}"
            );
        }
    }

    #[test]
    fn a_date_is_on_or_before_itself_and_every_later_date() {
        let ordered = [
            ("2023-12-31", "2023-12-31"),
            ("2023-12-31", "2024-01-01"),
            ("2023-04-30", "2023-05-01"),
            ("2023-01-31", "2023-02-01"),
            ("2022-12-31", "2023-01-01"),
        ];
        for (earlier, later) in ordered {
            assert!(date(earlier).on_or_before(date(later)), "{earlier} {later}");
        }
        for (earlier, later) in ordered.iter().filter(|(one, other)| one != other) {
            assert!(
                !date(later).on_or_before(date(earlier)),
                "{later} {earlier}"
            );
        }
    }

    #[test]
    fn the_days_to_a_later_date_are_counted_across_months_and_leap_years() {
        for (earlier, later, days) in [
            ("2024-01-15", "2024-01-15", 0),
            ("2023-12-31", "2024-01-01", 1),
            ("2024-02-28", "2024-03-01", 2),
            ("2023-02-28", "2023-03-01", 1),
            ("1899-12-31", "1900-12-31", 365),
            ("1999-12-31", "2000-12-31", 366),
            ("2099-12-31", "2100-12-31", 365),
            ("0000-01-01", "0001-01-01", 366),
            ("0000-01-01", "9999-12-31", 3_652_424),
        ] {
            assert_eq!(
                date(earlier).days_to(date(later)),
                Some(days),
                "{earlier} {later}"
            );
        }
        assert_eq!(date("2024-01-01").days_to(date("2023-12-31")), None);
    }

    #[test]
    fn a_date_written_back_from_a_read_is_its_characters() {
        let dates = STEPS
            .iter()
            .flat_map(|(start, opening)| [*start, *opening])
            .chain(["0000-01-01", "9999-12-31"]);
        for date in dates {
            let read = Date::read(date).expect(date);
            assert_eq!(&*read.written(), date);
        }
    }

    #[test]
    fn the_condition_is_named_as_the_record_names_it() {
        assert_eq!(START_NOT_A_DATE, "start_not_a_date");
    }
}
