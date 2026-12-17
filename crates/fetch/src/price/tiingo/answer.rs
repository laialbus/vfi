//! Tiingo's answer, read: a JSON array, one object per trading day, of which
//! `date`, `close` and `splitFactor` are read and nothing else.
//!
//! A row that cannot be read may be the close sought or a split, so it makes
//! the whole answer unreadable rather than going missing. Why that is, and the
//! one form a date is read in, is `docs/adr/how-a-price-date-reaches-analyze.md`.

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::value::RawValue;
use vfi_contracts::fetch_analyze::{Answer, Reason, SplitFactor, Splits};

use crate::price::close::last_close;
use crate::price::{Answers, Ask, Date, TickerList};
use crate::source::Source;

/// One trading day as published. Every other field it carries goes unread,
/// whatever its value.
#[derive(Deserialize)]
struct Row<'body> {
    #[serde(borrow)]
    date: Cow<'body, str>,
    #[serde(borrow)]
    close: &'body RawValue,
    #[serde(rename = "splitFactor", borrow)]
    split_factor: &'body RawValue,
}

/// A trading day's close and split factor, as the characters published.
struct Day<'body> {
    close: &'body str,
    factor: &'body str,
}

/// The answer to `ask` that `body` holds, where the request that produced it
/// was `source` and covered `start` through the valuation date, beside the
/// currency `tickers` states for the closes it answers.
pub(super) fn read(
    body: &[u8],
    ask: &Ask,
    start: Date,
    source: &Source,
    tickers: &TickerList,
) -> Answers {
    match days(body, start, ask.valuation_date()) {
        Ok(days) => answered(&days, ask, source, tickers),
        Err(why) => Answers::absent(ask, &Reason::Unreadable { why: why.into() }, tickers),
    }
}

/// Every trading day in `body`, each read and each inside `start` to `end`, or
/// why not.
fn days(body: &[u8], start: Date, end: Date) -> Result<BTreeMap<Date, Day<'_>>, String> {
    let rows: Vec<&RawValue> =
        serde_json::from_slice(body).map_err(|error| not_an_array(body, &error))?;

    let mut days = BTreeMap::new();
    for (nth, row) in rows.into_iter().enumerate() {
        // A struct is also read out of an array of its fields in order.
        if !row.get().starts_with('{') {
            return Err(format!("row {nth} is not an object"));
        }
        let row: Row<'_> = serde_json::from_str(row.get())
            .map_err(|error| format!("row {nth} is not a daily row: {error}"))?;
        let published = &*row.date;
        let date = Date::read_at_midnight_utc(published).ok_or_else(|| {
            format!("the date {published:?} is not a day written YYYY-MM-DDT00:00:00.000Z")
        })?;
        let close = number(row.close)
            .ok_or_else(|| format!("the close dated {published:?} is not a number"))?;
        let factor = number(row.split_factor)
            .ok_or_else(|| format!("the split factor dated {published:?} is not a number"))?;
        if date < start || date > end {
            return Err(format!(
                "the date {published:?} is outside the range asked, {start} to {end}"
            ));
        }
        if days.insert(date, Day { close, factor }).is_some() {
            return Err(format!("two rows are dated {published:?}"));
        }
    }
    Ok(days)
}

/// Why `body` is not a JSON array, quoting none of it.
///
/// serde_json quotes a value of the wrong type in its message, so that case is
/// named by the kind of value instead. It reports one only once the first byte
/// has started a value, so that byte says which kind.
fn not_an_array(body: &[u8], error: &serde_json::Error) -> String {
    if !error.is_data() {
        return format!("not a JSON array: {error}");
    }
    let kind = match body.trim_ascii_start().first() {
        Some(b'{') => "an object",
        Some(b'"') => "a string",
        Some(b't' | b'f') => "a boolean",
        Some(b'n') => "null",
        _ => "a number",
    };
    format!("not a JSON array but {kind}")
}

/// The characters of `value` if it is a JSON number. It is valid JSON already,
/// and only a number starts with a minus sign or a digit.
fn number(value: &RawValue) -> Option<&str> {
    let written = value.get();
    written
        .starts_with(|first: char| first == '-' || first.is_ascii_digit())
        .then_some(written)
}

fn answered(
    days: &BTreeMap<Date, Day<'_>>,
    ask: &Ask,
    source: &Source,
    tickers: &TickerList,
) -> Answers {
    let mut traded = Vec::new();
    let mut answer = |asked: Date| {
        let date_asked = asked.to_string().into();
        match last_close(days, asked) {
            Ok((trading, day)) => {
                traded.push(trading);
                Answer::Price {
                    date_asked,
                    trading_date: trading.to_string().into(),
                    close: day.close.into(),
                    retrieved_from: source.url().into(),
                }
            }
            Err(reason) => Answer::Absence { date_asked, reason },
        }
    };
    let at_valuation_date = answer(ask.valuation_date());
    let at_earlier_dates = ask.earlier_dates().map(&mut answer).collect();

    let factors = days
        .iter()
        .filter(|(_, day)| !is_one(day.factor))
        .map(|(date, day)| SplitFactor {
            date: date.to_string().into(),
            factor: day.factor.into(),
        })
        .collect();

    Answers {
        at_valuation_date,
        at_earlier_dates,
        splits: Splits::Listed { factors },
        close_currency: tickers.currency(ask.ticker(), traded),
    }
}

/// Whether the JSON number `written` is exactly one, however it is spelled,
/// which is how a day with no split is marked.
///
/// Read digit by digit and never through a binary float, so a factor a float
/// would round to one is still a split.
fn is_one(written: &str) -> bool {
    if written.starts_with('-') {
        return false;
    }
    let (mantissa, exponent) = match written.split_once(['e', 'E']) {
        Some((mantissa, exponent)) => match exponent.parse::<i64>() {
            Ok(exponent) => (mantissa, exponent),
            Err(_) => return false,
        },
        None => (written, 0),
    };
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));

    let digits = || whole.bytes().chain(fraction.bytes());
    let mut significant = digits().enumerate().filter(|&(_, digit)| digit != b'0');
    let (Some((at, b'1')), None) = (significant.next(), significant.next()) else {
        return false;
    };

    // The power of ten the one digit stands at.
    let Ok(at) = i64::try_from(at) else {
        return false;
    };
    let Ok(units) = i64::try_from(whole.len()) else {
        return false;
    };
    exponent.checked_add(units - 1 - at) == Some(0)
}

#[cfg(test)]
mod tests {
    use super::is_one;

    #[test]
    fn one_is_one_however_it_is_spelled() {
        for written in ["1", "1.0", "1.00000", "01.0", "1e0", "1E+0", "10e-1", "0.1e1"] {
            assert!(is_one(written), "{written}");
        }
    }

    #[test]
    fn nothing_else_is_one() {
        for written in [
            "0",
            "0.0",
            "-1",
            "-1.0",
            "10",
            "10.0",
            "0.1",
            "0.125",
            "11",
            "1.000000000000000001",
            "0.99999999999999999999",
            "1e1",
            "1e-1",
            "1e99999999999999999999",
            "1e9223372036854775807",
        ] {
            assert!(!is_one(written), "{written}");
        }
    }
}
