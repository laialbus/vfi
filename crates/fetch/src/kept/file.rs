//! One kept file, and the only place its format is written or read.
//!
//! A file is one line of text, then the body compressed with DEFLATE in zlib's
//! wrapping. The line is
//!
//! ```text
//! vfi-kept 1 <url> 200 <retrieved> pass <n> <length>
//! ```
//!
//! `<retrieved>` is RFC 3339's `date-time` in UTC to the second and `<length>`
//! the body's length as it arrived. A URL kept here has no space in it, since
//! every segment of one is a plain name, so the line splits on spaces.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use miniz_oxide::deflate::compress_to_vec_zlib;
use miniz_oxide::inflate::decompress_to_vec_zlib_with_limit;

use crate::epoch;
use crate::ledger::Pass;

/// The word a kept file opens with, so a file of any other kind is not read as
/// one.
const FORMAT: &str = "vfi-kept";

/// The version of the line and of what follows it. A file of another version
/// reads as not kept, which costs one pass that asks EDGAR to fill again.
const VERSION: &str = "1";

/// The only status kept, written so the file says it.
pub(super) const DOCUMENT: u16 = 200;

/// The scheme every URL a fetch asks for is spelled with.
const SCHEME: &str = "https://";

/// What a kept file's name ends with.
pub(super) const KEPT: &str = ".kept";

/// What a file being written ends with, until it is renamed over the old one.
pub(super) const PART: &str = ".part";

/// The DEFLATE level a document is compressed at: the level
/// `what-a-pass-keeps-of-what-it-retrieves.md` estimated the folder's bytes at,
/// which is the level store compresses its hand-over at.
const LEVEL: u8 = 6;

const SECONDS_PER_DAY: i64 = 86_400;
const SECONDS_PER_HOUR: i64 = 3_600;
const SECONDS_PER_MINUTE: i64 = 60;

/// The file `url` is kept at under `folder`: `<host>/<path>.kept`, segment by
/// segment, the way `record.rs` and the golden harness spell a URL as a path.
///
/// `None` where the URL names no host and path, or where a segment is empty,
/// `.`, `..` or anything but letters, digits, `-`, `_` and `.`. Such a URL is
/// not kept: `..` would reach out of the folder, and a name a file system reads
/// otherwise than it is written is a file read back for another request.
pub(super) fn place(folder: &Path, url: &str) -> Option<PathBuf> {
    let named = url.strip_prefix(SCHEME)?;
    let (_, path) = named.split_once('/')?;
    if path.is_empty() {
        return None;
    }

    let mut place = folder.to_owned();
    let mut segments = named.split('/').peekable();
    while let Some(segment) = segments.next() {
        if !plain(segment) {
            return None;
        }
        if segments.peek().is_some() {
            place.push(segment);
        } else {
            place.push(format!("{segment}{KEPT}"));
        }
    }

    Some(place)
}

fn plain(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && segment != ".."
        && segment
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// The URL a file at `path` under `folder` is kept for, read off its place.
pub(super) fn url_of(folder: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(folder).ok()?;
    let mut url = String::from(SCHEME);
    for (at, segment) in relative.iter().enumerate() {
        if at > 0 {
            url.push('/');
        }
        url.push_str(segment.to_str()?);
    }
    url.strip_suffix(KEPT).map(str::to_owned)
}

/// `path` with [`PART`] after its name.
pub(super) fn part_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(PART);
    PathBuf::from(name)
}

/// What a kept file's line says.
pub(super) struct Line {
    pub(super) url: String,
    pub(super) retrieved: SystemTime,
    pub(super) run: Pass,
    pub(super) length: u64,
}

/// Write `body`, the answer to `url`, at `path`, as retrieved at `retrieved`
/// by `run`, and give the file's length.
///
/// Written beside it first and renamed over it, so a kill leaves the old file or
/// the new one whole. Nothing is synced: a file a crash damaged fails its length
/// or check value and is read as not kept.
pub(super) fn write(
    path: &Path,
    url: &str,
    body: &[u8],
    retrieved: SystemTime,
    run: Pass,
) -> io::Result<u64> {
    let stamp = stamp(retrieved).map_err(io::Error::other)?;
    let line = format!(
        "{FORMAT} {VERSION} {url} {DOCUMENT} {stamp} pass {} {}\n",
        run.as_number(),
        body.len()
    );
    let compressed = compress_to_vec_zlib(body, LEVEL);

    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let part = part_of(path);
    let written = File::create(&part)
        .and_then(|mut file| {
            file.write_all(line.as_bytes())?;
            file.write_all(&compressed)
        })
        .and_then(|()| fs::rename(&part, path));
    if let Err(why) = written {
        let _ = fs::remove_file(&part);
        return Err(why);
    }

    Ok((line.len() + compressed.len()) as u64)
}

/// Why a kept file gave no body.
pub(super) enum Unread {
    /// No file, or one whose line names another URL.
    Absent,
    /// Retrieved after the moment it may be read as of.
    Later,
    /// Its line, length or check value does not hold.
    Damaged,
    /// The file is there and could not be read.
    Unopened(io::Error),
}

/// The body kept for `url` at `path`, with its line and the file's length, if
/// it was retrieved no later than `not_after` and holds.
pub(super) fn read(
    path: &Path,
    url: &str,
    not_after: SystemTime,
) -> Result<(Vec<u8>, Line, u64), Unread> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(why) if why.kind() == io::ErrorKind::NotFound => return Err(Unread::Absent),
        Err(why) => return Err(Unread::Unopened(why)),
    };
    let end = bytes
        .iter()
        .position(|byte| *byte == b'\n')
        .ok_or(Unread::Damaged)?;
    let line = parse(&bytes[..end]).ok_or(Unread::Damaged)?;

    if line.url != url {
        return Err(Unread::Absent);
    }
    if line.retrieved > not_after {
        return Err(Unread::Later);
    }

    let length = usize::try_from(line.length).map_err(|_| Unread::Damaged)?;
    let body = decompress_to_vec_zlib_with_limit(&bytes[end + 1..], length)
        .map_err(|_| Unread::Damaged)?;
    if body.len() != length {
        return Err(Unread::Damaged);
    }

    Ok((body, line, bytes.len() as u64))
}

/// The line of the file at `path`, reading no further than it, or `None` where
/// the file opens and no line reads.
pub(super) fn line_of(path: &Path) -> io::Result<Option<Line>> {
    let mut first = Vec::new();
    BufReader::new(File::open(path)?).read_until(b'\n', &mut first)?;
    match first.pop() {
        Some(b'\n') => Ok(parse(&first)),
        _ => Ok(None),
    }
}

fn parse(line: &[u8]) -> Option<Line> {
    let line = std::str::from_utf8(line).ok()?;
    let mut words = line.split(' ');
    let mut next = || words.next();

    let (format, version, url, status, stamp, pass, run, length) = (
        next()?,
        next()?,
        next()?,
        next()?,
        next()?,
        next()?,
        next()?,
        next()?,
    );
    if next().is_some()
        || format != FORMAT
        || version != VERSION
        || pass != "pass"
        || status.parse::<u16>().ok()? != DOCUMENT
    {
        return None;
    }

    Some(Line {
        url: url.to_owned(),
        retrieved: moment(stamp)?,
        run: Pass::new(run.parse().ok()?),
        length: length.parse().ok()?,
    })
}

/// `moment` in UTC to the second, as RFC 3339 §5.6's `date-time` writes it,
/// the part of a second after it dropped.
fn stamp(moment: SystemTime) -> Result<String, String> {
    let (seconds, _) = epoch::since_epoch(moment)?;
    let (year, month, day) = civil(seconds.div_euclid(SECONDS_PER_DAY));
    let of_day = seconds.rem_euclid(SECONDS_PER_DAY);
    Ok(format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        of_day / SECONDS_PER_HOUR,
        of_day % SECONDS_PER_HOUR / SECONDS_PER_MINUTE,
        of_day % SECONDS_PER_MINUTE,
    ))
}

/// The moment [`stamp`] wrote as `written`, or `None` where `written` is not
/// what it writes.
fn moment(written: &str) -> Option<SystemTime> {
    let bytes = written.as_bytes();
    let shape = b"0000-00-00T00:00:00Z";
    if bytes.len() != shape.len()
        || !bytes
            .iter()
            .zip(shape)
            .all(|(byte, expected)| match expected {
                b'0' => byte.is_ascii_digit(),
                punctuation => byte == punctuation,
            })
    {
        return None;
    }

    let number = |from: usize, to: usize| written[from..to].parse::<i64>().ok();
    let days = days(number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let seconds = days * SECONDS_PER_DAY
        + number(11, 13)? * SECONDS_PER_HOUR
        + number(14, 16)? * SECONDS_PER_MINUTE
        + number(17, 19)?;
    let moment = epoch::moment(seconds, 0).ok()?;

    // Out of range fields count to some other moment, which writes otherwise.
    (stamp(moment).ok()? == written).then_some(moment)
}

/// The proleptic Gregorian date `days` after 1970-01-01: `civil_from_days`
/// from Howard Hinnant, "chrono-Compatible Low-Level Date Algorithms".
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// The days from 1970-01-01 to `year`-`month`-`day`: `days_from_civil` from
/// the same paper, the inverse of [`civil`].
fn days(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::time::{Duration, UNIX_EPOCH};

    use super::{moment, place, stamp, url_of};

    #[test]
    fn a_moment_is_written_in_utc_to_the_second_and_read_back() {
        for (seconds, written) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_767_225_599, "2025-12-31T23:59:59Z"),
            (1_898_553_600, "2030-03-01T00:00:00Z"),
        ] {
            let at = UNIX_EPOCH + Duration::from_secs(seconds);
            assert_eq!(
                stamp(at + Duration::from_millis(900)).as_deref(),
                Ok(written)
            );
            assert_eq!(moment(written), Some(at));
        }
        assert_eq!(
            stamp(UNIX_EPOCH - Duration::from_millis(1)).as_deref(),
            Ok("1969-12-31T23:59:59Z")
        );
    }

    #[test]
    fn what_is_not_a_written_moment_reads_as_none() {
        for written in [
            "2026-02-30T00:00:00Z",
            "2026-13-01T00:00:00Z",
            "2026-12-24T24:00:00Z",
            "2026-12-24T00:00:00",
            "2026-12-24 00:00:00Z",
            "2026-12-24T00:00:00+00:00",
            "",
        ] {
            assert_eq!(moment(written), None, "{written}");
        }
    }

    #[test]
    fn a_url_is_kept_under_its_host_and_path() {
        let folder = Path::new("kept");
        let url = "https://data.sec.gov/api/xbrl/companyfacts/CIK0000000001.json";
        let path = place(folder, url).expect("a plain URL");

        assert_eq!(
            path,
            PathBuf::from("kept/data.sec.gov/api/xbrl/companyfacts/CIK0000000001.json.kept")
        );
        assert_eq!(url_of(folder, &path).as_deref(), Some(url));
    }

    #[test]
    fn a_url_with_a_segment_that_is_not_a_plain_name_is_not_kept() {
        for url in [
            "http://www.sec.gov/files/x.json",
            "https://www.sec.gov",
            "https://www.sec.gov/",
            "https://www.sec.gov//x.json",
            "https://www.sec.gov/./x.json",
            "https://www.sec.gov/../x.json",
            "https://www.sec.gov/x.json?q=1",
            "https://www.sec.gov/x.json#top",
            "https://www.sec.gov/a b.json",
        ] {
            assert_eq!(place(Path::new("kept"), url), None, "{url}");
        }
    }
}
