//! What a price source is asked: one ticker and the dates wanted of it.

use std::collections::BTreeSet;
use std::fmt;

use super::date::Date;
use crate::company::Ticker;

/// One ask of a price source. Everything in it is known to be askable, so no
/// later step has a malformed date or ticker to answer for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ask {
    ticker: Ticker,
    valuation_date: Date,
    earlier_dates: BTreeSet<Date>,
}

impl Ask {
    /// Ask about `ticker` at `valuation_date` and at each of `earlier_dates`,
    /// every date written `YYYY-MM-DD`.
    ///
    /// A date named twice is asked once, and an earlier date equal to the
    /// valuation date is the valuation date.
    pub fn new(
        ticker: &Ticker,
        valuation_date: &str,
        earlier_dates: &[&str],
    ) -> Result<Self, Unaskable> {
        // A dot segment addresses the path above it, and stays one however it is
        // percent-encoded.
        if matches!(ticker.as_str(), "" | "." | "..") {
            return Err(Unaskable::NotATicker {
                ticker: ticker.clone(),
            });
        }

        let valuation_date = read(valuation_date)?;
        let mut earlier = BTreeSet::new();
        for written in earlier_dates {
            let date = read(written)?;
            if date > valuation_date {
                return Err(Unaskable::AfterValuation {
                    date,
                    valuation_date,
                });
            }
            if date < valuation_date {
                earlier.insert(date);
            }
        }

        Ok(Self {
            ticker: ticker.clone(),
            valuation_date,
            earlier_dates: earlier,
        })
    }

    /// The ticker asked about.
    pub fn ticker(&self) -> &Ticker {
        &self.ticker
    }

    /// The date the valuation is for, and the latest one asked.
    pub fn valuation_date(&self) -> Date {
        self.valuation_date
    }

    /// Every other date asked, once each, oldest first.
    pub fn earlier_dates(&self) -> impl Iterator<Item = Date> {
        self.earlier_dates.iter().copied()
    }
}

fn read(written: &str) -> Result<Date, Unaskable> {
    Date::read(written).ok_or_else(|| Unaskable::NotADate {
        written: Box::from(written),
    })
}

/// Why there is no such ask. It is the caller's mistake and not a missing
/// price, so it is none of the reasons a date can be absent for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Unaskable {
    /// The ticker is empty, or is a path's way of naming the directory it is in
    /// or the one above.
    NotATicker {
        /// The ticker as it was given.
        ticker: Ticker,
    },
    /// A date is not a calendar date written `YYYY-MM-DD`.
    NotADate {
        /// The date as it was given.
        written: Box<str>,
    },
    /// An earlier date is later than the valuation date.
    AfterValuation {
        /// The date named as an earlier one.
        date: Date,
        /// The valuation date it is after.
        valuation_date: Date,
    },
}

impl fmt::Display for Unaskable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unaskable::NotATicker { ticker } => {
                write!(f, "{:?} is not a ticker to ask about", ticker.as_str())
            }
            Unaskable::NotADate { written } => {
                write!(f, "{written:?} is not a calendar date written YYYY-MM-DD")
            }
            Unaskable::AfterValuation {
                date,
                valuation_date,
            } => write!(
                f,
                "{date} is after the valuation date {valuation_date}, so it is not an earlier date"
            ),
        }
    }
}

impl std::error::Error for Unaskable {}

#[cfg(test)]
mod tests {
    use super::{Ask, Unaskable};
    use crate::company::Ticker;

    /// The ticker is invented.
    fn ask(valuation_date: &str, earlier_dates: &[&str]) -> Result<Ask, Unaskable> {
        Ask::new(&Ticker::new("VFIQ"), valuation_date, earlier_dates)
    }

    #[test]
    fn each_date_is_asked_once() {
        let ask = ask(
            "2030-06-28",
            &["2029-12-31", "2028-12-31", "2030-06-28", "2029-12-31"],
        )
        .expect("every one is a date on or before the valuation date");

        assert_eq!(ask.valuation_date().to_string(), "2030-06-28");
        let earlier: Vec<_> = ask.earlier_dates().map(|date| date.to_string()).collect();
        assert_eq!(earlier, ["2028-12-31", "2029-12-31"]);
    }

    #[test]
    fn a_date_that_is_not_one_is_refused_wherever_it_is_named() {
        for refused in [
            ask("2030-02-30", &[]),
            ask("2030-06-28", &["2029-12-31", "2030-02-30"]),
        ] {
            let written = Box::from("2030-02-30");
            assert_eq!(refused, Err(Unaskable::NotADate { written }));
        }
    }

    #[test]
    fn an_earlier_date_after_the_valuation_date_is_refused() {
        let refused = ask("2030-06-28", &["2030-06-29"]);

        assert!(
            matches!(refused, Err(Unaskable::AfterValuation { .. })),
            "{refused:?}"
        );
    }

    #[test]
    fn a_ticker_that_would_name_another_path_is_refused() {
        for symbol in ["", ".", ".."] {
            let ticker = Ticker::new(symbol);
            assert_eq!(
                Ask::new(&ticker, "2030-06-28", &[]),
                Err(Unaskable::NotATicker { ticker })
            );
        }
    }
}
