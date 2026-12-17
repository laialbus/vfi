//! The one file a zip archive holds, inflated and checked against the size and
//! CRC-32 the archive states for it.
//!
//! Read by hand, after PKWARE's APPNOTE.TXT, and only as far as an archive of
//! one stored or deflated file goes: the end record, the one central header it
//! points to, and the local header that header points to. Anything else an
//! archive can be, split, encrypted, ZIP64 or of many files, is not read, and
//! the inflating is `miniz_oxide`'s.

use miniz_oxide::inflate::decompress_to_vec_with_limit;

/// The most bytes the file may inflate to.
///
/// The list as served on 2026-12-16 inflated to 5,072,239 bytes, for 109,695
/// rows. This is about thirteen times that. An archive that states more is
/// refused before anything is inflated, and inflating stops at the size the
/// archive states, so a small hostile or corrupt archive holds at most this
/// much, and the buffer growing to it at most twice this.
pub(super) const LONGEST_INFLATED: usize = 64 << 20;

const END_SIGNATURE: u32 = 0x0605_4b50;
const CENTRAL_SIGNATURE: u32 = 0x0201_4b50;
const LOCAL_SIGNATURE: u32 = 0x0403_4b50;

/// The fixed part of each record, before the names and fields it counts.
const END_LENGTH: usize = 22;
const CENTRAL_LENGTH: usize = 46;
const LOCAL_LENGTH: usize = 30;

const STORED: u16 = 0;
const DEFLATED: u16 = 8;

/// The general purpose flag bit that says the file is encrypted.
const ENCRYPTED: u16 = 1;

/// The bytes of the one file in `archive`, or why there are none to trust.
pub(super) fn only_file(archive: &[u8]) -> Result<Vec<u8>, String> {
    let end = end_record(archive)?;
    let on_this_disk = u16_at(archive, end + 8);
    let in_all = u16_at(archive, end + 10);
    if (on_this_disk, in_all) != (Some(1), Some(1)) {
        return Err(format!(
            "the archive holds {} files, not one",
            in_all.map_or_else(|| "an unread number of".to_owned(), |n| n.to_string())
        ));
    }
    if u16_at(archive, end + 4) != Some(0) || u16_at(archive, end + 6) != Some(0) {
        return Err("the archive is split over disks".to_owned());
    }

    let directory_length = to_usize(u32_at(archive, end + 12));
    let central = to_usize(u32_at(archive, end + 16));
    let header = Central::read(archive, central)?;
    if central.checked_add(directory_length) != Some(end)
        || CENTRAL_LENGTH.checked_add(header.trailing) != Some(directory_length)
    {
        return Err("the central directory is not the one header before the end record".to_owned());
    }

    if header.flags & ENCRYPTED != 0 {
        return Err("the file is encrypted".to_owned());
    }
    if header.inflated > LONGEST_INFLATED {
        return Err(format!(
            "the file inflates to {} bytes, more than the {LONGEST_INFLATED} this reads",
            header.inflated
        ));
    }

    let data = local_data(archive, header.local, header.compressed, central)?;
    let file = match header.method {
        STORED => data.to_vec(),
        DEFLATED => decompress_to_vec_with_limit(data, header.inflated).map_err(|error| {
            format!(
                "the file does not inflate to the {} bytes the archive states: {error}",
                header.inflated
            )
        })?,
        method => return Err(format!("the file is compressed by method {method}")),
    };

    if file.len() != header.inflated {
        return Err(format!(
            "the file is {} bytes and the archive states {}",
            file.len(),
            header.inflated
        ));
    }
    if crc32(&file) != header.crc {
        return Err("the file's CRC-32 is not the one the archive states".to_owned());
    }
    Ok(file)
}

/// Where the end of central directory record starts: the last one whose
/// comment runs exactly to the end of `archive`.
fn end_record(archive: &[u8]) -> Result<usize, String> {
    let last = archive
        .len()
        .checked_sub(END_LENGTH)
        .ok_or("the archive is too short to have an end record")?;
    (0..=usize::from(u16::MAX))
        .map_while(|comment| last.checked_sub(comment).map(|at| (at, comment)))
        .find(|&(at, comment)| {
            u32_at(archive, at) == Some(END_SIGNATURE)
                && u16_at(archive, at + 20).map(usize::from) == Some(comment)
        })
        .map(|(at, _)| at)
        .ok_or_else(|| "the archive has no end record".to_owned())
}

/// What the central directory says of the file.
struct Central {
    flags: u16,
    method: u16,
    crc: u32,
    compressed: usize,
    inflated: usize,
    /// The bytes of name, extra field and comment after the fixed part.
    trailing: usize,
    local: usize,
}

impl Central {
    fn read(archive: &[u8], at: usize) -> Result<Self, String> {
        let unread = || "the central directory is cut short".to_owned();
        if u32_at(archive, at) != Some(CENTRAL_SIGNATURE) {
            return Err("the end record does not point at a central header".to_owned());
        }
        let field = |offset| {
            u16_at(archive, at + offset)
                .map(usize::from)
                .ok_or_else(unread)
        };
        Ok(Self {
            flags: u16_at(archive, at + 8).ok_or_else(unread)?,
            method: u16_at(archive, at + 10).ok_or_else(unread)?,
            crc: u32_at(archive, at + 16).ok_or_else(unread)?,
            compressed: to_usize(u32_at(archive, at + 20)),
            inflated: to_usize(u32_at(archive, at + 24)),
            trailing: field(28)? + field(30)? + field(32)?,
            local: to_usize(u32_at(archive, at + 42)),
        })
    }
}

/// The `compressed` bytes after the local header at `at`, which must end
/// before the central directory at `central`.
fn local_data(
    archive: &[u8],
    at: usize,
    compressed: usize,
    central: usize,
) -> Result<&[u8], String> {
    if u32_at(archive, at) != Some(LOCAL_SIGNATURE) {
        return Err("the central header does not point at a local header".to_owned());
    }
    let name = u16_at(archive, at + 26).map(usize::from);
    let extra = u16_at(archive, at + 28).map(usize::from);
    let start = name.zip(extra).and_then(|(name, extra)| {
        at.checked_add(LOCAL_LENGTH)?
            .checked_add(name)?
            .checked_add(extra)
    });
    start
        .and_then(|start| Some(start..start.checked_add(compressed)?))
        .filter(|range| range.end <= central)
        .and_then(|range| archive.get(range))
        .ok_or_else(|| "the file's data runs past where the central directory starts".to_owned())
}

/// `usize::MAX` where there was nothing to read, which no length or offset
/// inside an archive this reads can be.
fn to_usize(value: Option<u32>) -> usize {
    value
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(usize::MAX)
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let end = at.checked_add(2)?;
    Some(u16::from_le_bytes(bytes.get(at..end)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let end = at.checked_add(4)?;
    Some(u32::from_le_bytes(bytes.get(at..end)?.try_into().ok()?))
}

/// The CRC-32 a zip archive states, which is ISO 3309's, reflected.
pub(super) fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0, |crc, &byte| {
        CRC_TABLE[usize::from(crc.to_le_bytes()[0] ^ byte)] ^ (crc >> 8)
    })
}

/// The reflected polynomial APPNOTE.TXT names, 0x04C11DB7, bit for bit
/// backwards.
const CRC_POLYNOMIAL: u32 = 0xEDB8_8320;

const CRC_TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut byte = 0;
    while byte < table.len() {
        let mut crc = byte as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = if crc & 1 == 1 {
                CRC_POLYNOMIAL ^ (crc >> 1)
            } else {
                crc >> 1
            };
            bit += 1;
        }
        table[byte] = crc;
        byte += 1;
    }
    table
};
