//! The list read, and the currency chosen from its rows.
//!
//! Every archive and every row here is invented, and none is a row of the
//! list Tiingo publishes. Nothing here reaches a real source, and no key is
//! used.

use std::io;

use miniz_oxide::deflate::compress_to_vec;

use super::archive::{LONGEST_INFLATED, crc32};
use super::{CloseCurrency, HEADER, TickerList, Unstated, ticker_list};
use crate::company::Ticker;
use crate::edgar::Unretrieved;
use crate::egress::{Cleared, Response, Transport};
use crate::pace::{Pace, SystemClock};
use crate::price::Date;
use crate::source::Source;

const URL: &str = "https://apimedia.tiingo.com/docs/tiingo/daily/supported_tickers.zip";

/// One file of an archive, as the archive will state it.
#[derive(Clone)]
struct File {
    name: &'static str,
    method: u16,
    flags: u16,
    crc: u32,
    size: u32,
    data: Vec<u8>,
}

impl File {
    fn deflated(content: &[u8]) -> Self {
        Self {
            name: "tickers.csv",
            method: 8,
            flags: 0,
            crc: crc32(content),
            size: u32::try_from(content.len()).expect("an invented file is small"),
            data: compress_to_vec(content, 6),
        }
    }

    fn stored(content: &[u8]) -> Self {
        Self {
            method: 0,
            data: content.to_vec(),
            ..Self::deflated(content)
        }
    }
}

/// A zip archive of `files`, laid out as APPNOTE.TXT lays one out.
fn zip(files: &[File]) -> Vec<u8> {
    let mut archive = Vec::new();
    let mut directory = Vec::new();
    for file in files {
        let local = u32::try_from(archive.len()).expect("an invented archive is small");
        let name = u16::try_from(file.name.len()).expect("a short name");
        let compressed = u32::try_from(file.data.len()).expect("an invented file is small");

        archive.extend(0x0403_4b50_u32.to_le_bytes());
        for half in [20, file.flags, file.method, 0, 0] {
            archive.extend(half.to_le_bytes());
        }
        for word in [file.crc, compressed, file.size] {
            archive.extend(word.to_le_bytes());
        }
        archive.extend(name.to_le_bytes());
        archive.extend(0_u16.to_le_bytes());
        archive.extend(file.name.as_bytes());
        archive.extend(&file.data);

        directory.extend(0x0201_4b50_u32.to_le_bytes());
        for half in [20, 20, file.flags, file.method, 0, 0] {
            directory.extend(half.to_le_bytes());
        }
        for word in [file.crc, compressed, file.size] {
            directory.extend(word.to_le_bytes());
        }
        for half in [name, 0, 0, 0, 0] {
            directory.extend(half.to_le_bytes());
        }
        directory.extend(0_u32.to_le_bytes());
        directory.extend(local.to_le_bytes());
        directory.extend(file.name.as_bytes());
    }

    let central = u32::try_from(archive.len()).expect("an invented archive is small");
    let length = u32::try_from(directory.len()).expect("an invented directory is small");
    let count = u16::try_from(files.len()).expect("a few files");
    archive.extend(directory);
    archive.extend(0x0605_4b50_u32.to_le_bytes());
    for half in [0, 0, count, count] {
        archive.extend(half.to_le_bytes());
    }
    archive.extend(length.to_le_bytes());
    archive.extend(central.to_le_bytes());
    archive.extend(0_u16.to_le_bytes());
    archive
}

/// The list's file: its header, then `rows`, each ended by a line feed.
fn csv(rows: &[&str]) -> Vec<u8> {
    let mut text = format!("{HEADER}\n");
    for row in rows {
        text.push_str(row);
        text.push('\n');
    }
    text.into_bytes()
}

fn source() -> Source {
    Source::new(URL)
}

fn read(archive: &[u8]) -> Result<TickerList, String> {
    TickerList::read(archive, source())
}

fn list(rows: &[&str]) -> TickerList {
    read(&zip(&[File::deflated(&csv(rows))])).expect("the invented list reads")
}

fn unreadable(archive: &[u8]) -> String {
    match read(archive) {
        Ok(list) => panic!("read as {list:?}"),
        Err(why) => why,
    }
}

fn date(written: &str) -> Date {
    Date::read(written).unwrap_or_else(|| panic!("{written} is a date"))
}

fn currency(list: &TickerList, ticker: &str, traded: &[&str]) -> CloseCurrency {
    list.currency(
        &Ticker::new(ticker),
        traded.iter().map(|written| date(written)),
    )
}

fn stated(code: &str) -> CloseCurrency {
    CloseCurrency::Stated {
        code: code.into(),
        source: source(),
    }
}

const DISAGREE: CloseCurrency = CloseCurrency::Unstated(Unstated::RowsDisagree);

/// A ticker reused: dollars once, then Australian dollars.
const REUSED: [&str; 2] = [
    "VFIQ,EXCH,Stock,USD,2010-10-15,2017-09-18",
    "VFIQ,EXCH,Stock,AUD,2026-05-04,2030-12-31",
];

#[test]
fn one_code_in_one_row_is_stated_whatever_the_closes_dates() {
    let list = list(&["VFIQ,EXCH,Stock,USD,2010-01-04,2020-12-31"]);

    assert_eq!(currency(&list, "VFIQ", &["2030-06-28"]), stated("USD"));
    assert_eq!(currency(&list, "VFIQ", &[]), stated("USD"));
}

#[test]
fn one_code_in_two_rows_is_stated_with_a_close_outside_both() {
    let list = list(&[
        "VFIQ,EXCH,Stock,CNY,2001-01-02,2005-12-30",
        "VFIR,EXCH,Stock,USD,2001-01-02,2030-12-31",
        "VFIQ,EXCH,Stock,CNY,2010-01-04,2015-12-31",
    ]);

    assert_eq!(
        currency(&list, "VFIQ", &["2008-06-30", "2030-06-28"]),
        stated("CNY")
    );
}

/// The dates of a ticker of one code are not read, so one that does not read
/// as a date changes nothing.
#[test]
fn one_code_is_stated_where_its_rows_dates_do_not_read() {
    let list = list(&["VFIQ,EXCH,Stock,USD,,someday"]);

    assert_eq!(currency(&list, "VFIQ", &["2030-06-28"]), stated("USD"));
}

#[test]
fn a_ticker_with_no_row_is_unstated() {
    let list = list(&["VFIQ,EXCH,Stock,USD,2010-01-04,2030-12-31"]);

    for ticker in ["VFIR", "VFI", "VFIQQ", " VFIQ", "VFIQ "] {
        assert_eq!(
            currency(&list, ticker, &["2020-06-30"]),
            CloseCurrency::Unstated(Unstated::NoRow),
            "{ticker:?}"
        );
    }
}

#[test]
fn two_codes_are_cleared_where_every_close_is_inside_rows_of_one() {
    let list = list(&REUSED);

    assert_eq!(
        currency(&list, "VFIQ", &["2026-05-04", "2030-06-28"]),
        stated("AUD")
    );
    assert_eq!(
        currency(&list, "VFIQ", &["2010-10-15", "2017-09-18"]),
        stated("USD")
    );
}

#[test]
fn two_codes_are_not_cleared_by_closes_inside_a_row_of_each() {
    let list = list(&REUSED);

    assert_eq!(
        currency(&list, "VFIQ", &["2015-06-30", "2030-06-28"]),
        DISAGREE
    );
}

#[test]
fn two_codes_are_not_cleared_by_one_close_inside_two_rows_of_each() {
    let list = list(&[
        "VFIQ,EXCH,Stock,USD,2010-01-04,2020-12-31",
        "VFIQ,EXCH,Stock,HKD,2020-01-02,2030-12-31",
    ]);

    assert_eq!(currency(&list, "VFIQ", &["2020-06-30"]), DISAGREE);
}

/// A close after the list's last end date, as one traded after the list was
/// written would be, is inside no row.
#[test]
fn two_codes_are_not_cleared_by_a_close_inside_none() {
    let list = list(&REUSED);

    assert_eq!(
        currency(&list, "VFIQ", &["2020-06-30", "2030-06-28"]),
        DISAGREE
    );
    assert_eq!(
        currency(&list, "VFIQ", &["2026-05-04", "2031-01-02"]),
        DISAGREE
    );
}

#[test]
fn two_codes_and_no_close_are_not_cleared() {
    assert_eq!(currency(&list(&REUSED), "VFIQ", &[]), DISAGREE);
}

#[test]
fn a_row_whose_date_does_not_read_holds_no_close_where_the_codes_are_two() {
    let list = list(&[
        "VFIQ,EXCH,Stock,USD,,2017-09-18",
        "VFIQ,EXCH,Stock,AUD,2026-05-04,2030-12-31",
    ]);

    assert_eq!(currency(&list, "VFIQ", &["2030-06-28"]), stated("AUD"));
    assert_eq!(
        currency(&list, "VFIQ", &["2015-06-30", "2030-06-28"]),
        DISAGREE
    );
}

#[test]
fn a_stored_file_and_lines_ended_by_carriage_returns_read_the_same() {
    let rows = ["VFIQ,EXCH,Stock,USD,2010-01-04,2030-12-31"];
    let crlf = String::from_utf8(csv(&rows))
        .expect("invented text")
        .replace('\n', "\r\n");
    let unended = String::from_utf8(csv(&rows)).expect("invented text");
    let unended = unended.trim_end();

    for archive in [
        zip(&[File::stored(&csv(&rows))]),
        zip(&[File::deflated(crlf.as_bytes())]),
        zip(&[File::deflated(unended.as_bytes())]),
    ] {
        let list = read(&archive).expect("the invented list reads");
        assert_eq!(currency(&list, "VFIQ", &[]), stated("USD"));
    }
}

#[test]
fn a_quoted_field_a_wrong_header_and_a_row_not_of_six_fields_are_unreadable() {
    let row = "VFIQ,EXCH,Stock,USD,2010-01-04,2030-12-31";
    for (text, why) in [
        (
            csv(&[row, "\"VFIR\",EXCH,Stock,USD,2010-01-04,2030-12-31"]),
            "line 3 holds a quotation mark",
        ),
        (
            csv(&["VFIR,EXCH,\"Stock\",USD,2010-01-04,2030-12-31"]),
            "line 2 holds a quotation mark",
        ),
        (
            csv(&[row, "VFIR,EXCH,Stock,USD,2010-01-04"]),
            "line 3 has fewer than six fields",
        ),
        (
            csv(&["VFIR,EXCH,Stock,USD,2010-01-04,2030-12-31,"]),
            "line 2 has more than six fields",
        ),
        (csv(&[row, "", row]), "line 3 has fewer than six fields"),
        (
            csv(&["VFIR,EXCH,Stock,usd,2010-01-04,2030-12-31"]),
            "priceCurrency",
        ),
        (
            csv(&["VFIR,EXCH,Stock,USDT,2010-01-04,2030-12-31"]),
            "priceCurrency",
        ),
        (
            csv(&["VFIR,EXCH,Stock,,2010-01-04,2030-12-31"]),
            "priceCurrency",
        ),
        (format!("{row}\n").into_bytes(), "the header"),
        (
            b"ticker,exchange,assetType,startDate,endDate\n".to_vec(),
            "the header",
        ),
        (
            b"ticker,exchange,assetType,priceCurrency,startDate,endDate,x\n".to_vec(),
            "the header",
        ),
        (
            b"\"ticker\",exchange,assetType,priceCurrency,startDate,endDate\n".to_vec(),
            "the header",
        ),
        (
            b"Ticker,Exchange,AssetType,PriceCurrency,StartDate,EndDate\n".to_vec(),
            "the header",
        ),
        (Vec::new(), "the header"),
        (
            [&csv(&[])[..], b"VFIR,\xff,Stock,USD,,\n"].concat(),
            "UTF-8",
        ),
    ] {
        let found = unreadable(&zip(&[File::deflated(&text)]));
        assert!(found.contains(why), "{found:?} is not {why:?}");
        assert!(!found.contains("VFI"), "{found:?} quotes a row");
    }
}

#[test]
fn a_broken_archive_is_unreadable() {
    let good = zip(&[File::deflated(&csv(&[
        "VFIQ,EXCH,Stock,USD,2010-01-04,2030-12-31",
    ]))]);
    let mut stray = good.clone();
    stray[0] = b'Q';
    let mut stream = good.clone();
    stream[40..60].fill(0xff);

    for archive in [
        Vec::new(),
        b"PK".to_vec(),
        b"not an archive at all, and longer than an end record".to_vec(),
        good[..good.len() - 1].to_vec(),
        good[..good.len() / 2].to_vec(),
        good[1..].to_vec(),
        stray,
        stream,
    ] {
        unreadable(&archive);
    }
}

#[test]
fn an_archive_of_other_than_one_file_is_unreadable() {
    let file = File::deflated(&csv(&["VFIQ,EXCH,Stock,USD,2010-01-04,2030-12-31"]));

    assert!(unreadable(&zip(&[])).contains("0 files"));
    assert!(unreadable(&zip(&[file.clone(), file])).contains("2 files"));
}

#[test]
fn a_file_unlike_what_the_archive_states_of_it_is_unreadable() {
    let file = File::deflated(&csv(&["VFIQ,EXCH,Stock,USD,2010-01-04,2030-12-31"]));

    for (changed, why) in [
        (
            File {
                crc: file.crc ^ 1,
                ..file.clone()
            },
            "CRC-32",
        ),
        (
            File {
                size: file.size - 1,
                ..file.clone()
            },
            "inflate",
        ),
        (
            File {
                size: file.size + 1,
                ..file.clone()
            },
            "bytes",
        ),
        (
            File {
                crc: file.crc ^ 1,
                ..File::stored(&csv(&[]))
            },
            "CRC-32",
        ),
        (
            File {
                size: 0,
                ..File::stored(&csv(&[]))
            },
            "bytes",
        ),
        (
            File {
                flags: 1,
                ..file.clone()
            },
            "encrypted",
        ),
        (
            File {
                method: 12,
                ..file.clone()
            },
            "method 12",
        ),
    ] {
        let found = unreadable(&zip(&[changed]));
        assert!(found.contains(why), "{found:?} is not {why:?}");
    }
}

/// A few hundred bytes that would inflate to more than the bound are refused
/// before anything is inflated, whatever they hold.
#[test]
fn an_archive_stating_more_than_the_bound_is_refused_before_inflating() {
    let file = File::deflated(&vec![b'x'; 4096]);
    let size = u32::try_from(LONGEST_INFLATED + 1).expect("the bound fits a zip's size field");

    let found = unreadable(&zip(&[File { size, ..file }]));
    assert!(found.contains("more than"), "{found:?}");
}

/// Inflating stops at the size the archive states, so a file stated small
/// that inflates large holds no more than it states.
#[test]
fn a_file_inflating_past_its_stated_size_is_stopped_there() {
    let file = File::deflated(&vec![b'x'; 1 << 20]);

    let found = unreadable(&zip(&[File { size: 64, ..file }]));
    assert!(
        found.contains("does not inflate to the 64 bytes"),
        "{found:?}"
    );
}

/// The check value every CRC-32 of this kind gives for these nine bytes.
#[test]
fn the_crc_is_the_one_zip_states() {
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32(b""), 0);
}

/// Answers the one request it is sent with what the case gives it, and keeps
/// where it went and what it carried.
struct Held {
    answer: Option<io::Result<Response>>,
    sent: Vec<(String, String, usize)>,
}

impl Held {
    fn answering(answer: io::Result<Response>) -> Self {
        Self {
            answer: Some(answer),
            sent: Vec::new(),
        }
    }
}

impl Transport for &mut Held {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        self.sent.push((
            request.host().to_owned(),
            request.target().to_owned(),
            request.headers().len(),
        ));
        self.answer.take().expect("the list is asked for once")
    }
}

fn retrieved(held: &mut Held) -> Result<TickerList, Unretrieved> {
    ticker_list(held, Pace::tiingo_media(SystemClock))
}

#[test]
fn the_list_is_asked_for_once_with_no_header() {
    let body = zip(&[File::deflated(&csv(&REUSED))]);
    let mut held = Held::answering(Ok(Response { status: 200, body }));

    let list = retrieved(&mut held).expect("the invented list reads");

    assert_eq!(currency(&list, "VFIQ", &["2030-06-28"]), stated("AUD"));
    let request = (
        "apimedia.tiingo.com".to_owned(),
        "/docs/tiingo/daily/supported_tickers.zip".to_owned(),
        0,
    );
    assert_eq!(held.sent, [request]);
}

#[test]
fn a_list_refused_unreached_or_unreadable_is_an_error_naming_the_request() {
    let refused = Held::answering(Ok(Response {
        status: 404,
        body: Vec::new(),
    }));
    let unreached = Held::answering(Err(io::Error::other("no wire")));
    let unread = Held::answering(Ok(Response {
        status: 200,
        body: b"not an archive".to_vec(),
    }));

    for (mut held, kind) in [
        (refused, "refused"),
        (unreached, "unreached"),
        (unread, "unread"),
    ] {
        let error = retrieved(&mut held).expect_err(kind);
        assert_eq!(error.request().url(), URL, "{kind}");
        let matched = match kind {
            "refused" => matches!(error, Unretrieved::Refused { status: 404, .. }),
            "unreached" => matches!(error, Unretrieved::Unfetched { .. }),
            _ => matches!(error, Unretrieved::Unreadable { .. }),
        };
        assert!(matched, "{kind}: {error:?}");
    }
}
