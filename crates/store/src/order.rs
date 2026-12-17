//! The order key a value cell holds beside its figure: bytes read exactly off
//! the figure's characters, so that comparing two keys byte by byte orders
//! them as their numbers, and equal numbers have equal keys.
//!
//! The grammar is the one `docs/adr/how-analyze-computes-and-writes-a-figure.md`
//! fixes for reading: an optional `-`, one or more ASCII digits, and optionally
//! a `.` and one or more ASCII digits. Reading never rounds, so a leading or
//! trailing zero changes nothing and `-0` is zero.

const NEGATIVE: u8 = 0x01;
const ZERO: u8 = 0x02;
const POSITIVE: u8 = 0x03;

/// The power of ten of the first significant digit is signed, and bytes
/// compare unsigned. Adding 2^31 maps `i32::MIN` to zero and `i32::MAX` to
/// `u32::MAX` in order, so its four bytes, most significant first, sort as the
/// powers do.
const POWER_OFFSET: u32 = 1 << 31;

/// Closes a negative's complemented magnitude. It is above every complemented
/// digit, so where one magnitude's digits begin the other's, the shorter, which
/// is the smaller magnitude and so the larger number, sorts after.
const NEGATIVE_END: u8 = 0xFF;

/// The key of `figure`, or nothing where it is outside the grammar or its
/// power of ten does not fit in four bytes, which takes some two thousand
/// million characters.
///
/// A key is the sign's byte, then for a number other than zero the power and
/// the significant digits as ASCII with trailing zeros dropped. For a negative
/// those magnitude bytes are complemented and closed, so a larger magnitude
/// sorts first.
pub(crate) fn key(figure: &str) -> Option<Vec<u8>> {
    let (negative, unsigned) = match figure.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, figure),
    };
    let (whole, fraction) = match unsigned.split_once('.') {
        Some((whole, fraction)) => (whole, fraction),
        None => (unsigned, ""),
    };
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(whole) || (unsigned.contains('.') && !digits(fraction)) {
        return None;
    }

    let whole = whole.trim_start_matches('0');
    let (power, significant) = if whole.is_empty() {
        let rest = fraction.trim_start_matches('0');
        let leading = fraction.len() - rest.len();
        let power = i32::try_from(leading).ok()?.checked_add(1)?.checked_neg()?;
        (power, rest.as_bytes().to_vec())
    } else {
        let power = i32::try_from(whole.len() - 1).ok()?;
        (power, [whole.as_bytes(), fraction.as_bytes()].concat())
    };
    let kept = significant
        .iter()
        .rposition(|&digit| digit != b'0')
        .map_or(0, |last| last + 1);
    let significant = &significant[..kept];

    if significant.is_empty() {
        return Some(vec![ZERO]);
    }
    let power = (power as u32).wrapping_add(POWER_OFFSET).to_be_bytes();
    let magnitude = power.iter().chain(significant);
    Some(if negative {
        std::iter::once(NEGATIVE)
            .chain(magnitude.map(|byte| !byte))
            .chain(std::iter::once(NEGATIVE_END))
            .collect()
    } else {
        std::iter::once(POSITIVE)
            .chain(magnitude.copied())
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::key;

    /// Ascending, each strictly above the one before.
    const ASCENDING: &[&str] = &[
        "-1000000000000000000000000000000000000000",
        "-100",
        "-99.5",
        "-10",
        "-9.99",
        "-1.5000001",
        "-1.5",
        "-1.234567890123456789012345678901235",
        "-1.234567890123456789012345678901234",
        "-1",
        "-0.9999999999999999999999999999999999",
        "-0.5",
        "-0.05",
        "-0.0000000000000000000000000000000000000001",
        "0",
        "0.0000000000000000000000000000000000000001",
        "0.05",
        "0.5",
        "0.9999999999999999999999999999999999",
        "1",
        "1.234567890123456789012345678901234",
        "1.234567890123456789012345678901235",
        "1.5",
        "1.5000001",
        "9",
        "9.99",
        "10",
        "15",
        "150",
        "1000000000000000000000000000000000000000",
    ];

    #[test]
    fn keys_sort_as_the_numbers_do() {
        let keys: Vec<Vec<u8>> = ASCENDING
            .iter()
            .map(|figure| key(figure).unwrap_or_else(|| panic!("{figure} has a key")))
            .collect();
        for (at, pair) in keys.windows(2).enumerate() {
            assert!(
                pair[0] < pair[1],
                "{} does not sort below {}",
                ASCENDING[at],
                ASCENDING[at + 1]
            );
        }
    }

    #[test]
    fn equal_numbers_have_equal_keys() {
        for (one, other) in [
            ("-0", "0"),
            ("-0.000", "0"),
            ("0.0", "0"),
            ("007", "7"),
            ("6.10", "6.1"),
            ("0.50", "0.5"),
            ("100.000", "100"),
            ("-012.340", "-12.34"),
        ] {
            assert_eq!(key(one), key(other), "{one} and {other}");
        }
    }

    #[test]
    fn characters_outside_the_grammar_have_no_key() {
        for figure in [
            "", "-", "+1", ".5", "5.", "-.5", "1.2.3", "1e5", "1E5", "1,000", " 1", "1 ", "--1",
            "0x10", "NaN", "inf", "\u{661}", "1_000",
        ] {
            assert_eq!(key(figure), None, "{figure:?} has a key");
        }
    }
}
