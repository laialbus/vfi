//! Tiingo's list of every ticker it prices, and which currency a ticker's
//! closes are in by it.
//!
//! Why the list is read, which rows answer, and how the list is fetched are
//! `docs/adr/which-currency-a-close-may-stand-beside.md`. The list is a zip
//! archive of one CSV file, served with no key, and asked for naming nobody.
//! Asking costs no allowance the key is charged for, so nothing goes on a spent
//! record.

mod archive;
#[cfg(test)]
mod tests;

use std::fmt;

use super::date::Date;
use crate::company::Ticker;
use crate::edgar::Unretrieved;
use crate::egress::{Egress, Response, Transport, Unnamed};
use crate::hosts::TIINGO_MEDIA_HOST;
use crate::pace::Pace;
use crate::source::Source;

/// Where the list is published.
const LIST_PATH: &str = "/docs/tiingo/daily/supported_tickers.zip";

/// The one status whose body is the list.
const OK: u16 = 200;

/// The header the list is read under, and the only one.
const HEADER: &str = "ticker,exchange,assetType,priceCurrency,startDate,endDate";

/// How many fields each row has: one per column of [`HEADER`].
const FIELDS: usize = 6;

/// The list, as served when it was asked for, or why it cannot be had: refused,
/// unreachable or unreadable.
///
/// Asked once, at `pace`, which is the one shared by everything asking for
/// Tiingo's published files.
pub fn ticker_list<T: Transport>(
    transport: T,
    pace: Pace<Unnamed>,
) -> Result<TickerList, Unretrieved> {
    let url = format!("https://{TIINGO_MEDIA_HOST}{LIST_PATH}");
    let source = Source::new(&url);
    match Egress::tiingo_media(transport, pace).fetch(&url) {
        Ok(Response { status: OK, body }) => match TickerList::read(&body, source.clone()) {
            Ok(list) => Ok(list),
            Err(why) => Err(Unretrieved::Unreadable { source, why }),
        },
        Ok(Response { status, .. }) => Err(Unretrieved::Refused { source, status }),
        Err(why) => Err(Unretrieved::Unfetched { source, why }),
    }
}

/// The list, every row of it read.
pub struct TickerList {
    /// The CSV file the archive held.
    text: Box<str>,
    /// Where each row's line lies in `text`, ordered by ticker.
    rows: Vec<(usize, usize)>,
    /// The request the list came from.
    source: Source,
}

impl fmt::Debug for TickerList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TickerList")
            .field("rows", &self.rows.len())
            .field("source", &self.source)
            .finish_non_exhaustive()
    }
}

/// Which currency a ticker's closes are in, by the list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CloseCurrency {
    /// The list states one currency for the closes.
    Stated {
        /// The currency's code, three capital letters, as the list writes it.
        code: Box<str>,
        /// The list that states it.
        source: Source,
    },
    /// The list states none for them, for this reason.
    Unstated(Unstated),
}

/// Why the list states no one currency for a ticker's closes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unstated {
    /// No row of the list is the ticker's.
    NoRow,
    /// The ticker's rows state more than one currency, and the closes do not
    /// all trade inside rows of one of them.
    RowsDisagree,
}

/// One row of the list, as the fields it was written with.
struct Row<'list> {
    code: &'list str,
    start: &'list str,
    end: &'list str,
}

impl Row<'_> {
    /// Whether `date` is inside this row's dates, both included. A date that
    /// does not read as one holds nothing.
    fn holds(&self, date: Date) -> bool {
        match (Date::read(self.start), Date::read(self.end)) {
            (Some(start), Some(end)) => start <= date && date <= end,
            _ => false,
        }
    }
}

impl TickerList {
    /// The list `archive` holds, where `source` is the request that answered
    /// with it, or why it is unreadable. No row is skipped, and nothing said of
    /// one quotes it.
    fn read(archive: &[u8], source: Source) -> Result<Self, String> {
        let file = archive::only_file(archive)?;
        let text = String::from_utf8(file)
            .map_err(|_| "the file is not UTF-8 text".to_owned())?
            .into_boxed_str();

        let mut lines = lines(&text);
        if lines.next().map(|(_, line)| line) != Some(HEADER) {
            return Err(format!("the header is not the six columns {HEADER}"));
        }

        let mut rows = Vec::new();
        for ((start, line), number) in lines.zip(2..) {
            row_of(line).map_err(|why| format!("line {number} {why}"))?;
            rows.push((start, start + line.len()));
        }
        rows.sort_by(|a, b| ticker_of(&text[a.0..a.1]).cmp(ticker_of(&text[b.0..b.1])));

        Ok(Self { text, rows, source })
    }

    /// Which currency the closes of `ticker` that traded on `traded` are in.
    ///
    /// Where the ticker's rows state one code, it is that code and the dates
    /// are not read. Where they state more, each date must be inside a row,
    /// and every row a date is inside must state one code.
    pub fn currency(
        &self,
        ticker: &Ticker,
        traded: impl IntoIterator<Item = Date>,
    ) -> CloseCurrency {
        let rows: Vec<Row<'_>> = self.rows_of(ticker.as_str()).collect();
        let Some(first) = rows.first() else {
            return CloseCurrency::Unstated(Unstated::NoRow);
        };
        if rows.iter().all(|row| row.code == first.code) {
            return self.stated(first.code);
        }

        let mut code = None;
        for date in traded {
            let mut held = false;
            for row in rows.iter().filter(|row| row.holds(date)) {
                held = true;
                if *code.get_or_insert(row.code) != row.code {
                    return CloseCurrency::Unstated(Unstated::RowsDisagree);
                }
            }
            if !held {
                return CloseCurrency::Unstated(Unstated::RowsDisagree);
            }
        }
        match code {
            Some(code) => self.stated(code),
            None => CloseCurrency::Unstated(Unstated::RowsDisagree),
        }
    }

    fn stated(&self, code: &str) -> CloseCurrency {
        CloseCurrency::Stated {
            code: code.into(),
            source: self.source.clone(),
        }
    }

    /// Every row whose ticker is `ticker`, character for character.
    fn rows_of<'list>(&'list self, ticker: &'list str) -> impl Iterator<Item = Row<'list>> {
        let line = |&(start, end): &(usize, usize)| &self.text[start..end];
        let first = self
            .rows
            .partition_point(|row| ticker_of(line(row)) < ticker);
        self.rows[first..]
            .iter()
            .map(line)
            .take_while(move |line| ticker_of(line) == ticker)
            .filter_map(|line| row_of(line).ok())
    }
}

/// Each line of `text` and where it starts, without its line ending. A final
/// line ending ends the last line and starts none.
fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    body.split('\n').scan(0, |start, line| {
        let at = *start;
        *start += line.len() + 1;
        Some((at, line.strip_suffix('\r').unwrap_or(line)))
    })
}

fn ticker_of(line: &str) -> &str {
    line.split_once(',').map_or(line, |(ticker, _)| ticker)
}

/// The row `line` is, or what about it is not one.
fn row_of(line: &str) -> Result<Row<'_>, &'static str> {
    if line.contains('"') {
        return Err("holds a quotation mark, so a field in it may be quoted");
    }
    let mut fields = [""; FIELDS];
    let mut split = line.split(',');
    for field in &mut fields {
        *field = split.next().ok_or("has fewer than six fields")?;
    }
    if split.next().is_some() {
        return Err("has more than six fields");
    }
    let [_, _, _, code, start, end] = fields;
    if code.len() != 3 || !code.bytes().all(|byte| byte.is_ascii_uppercase()) {
        return Err("has a priceCurrency that is not three capital letters");
    }
    Ok(Row { code, start, end })
}
