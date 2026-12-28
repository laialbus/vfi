//! The numbers the arithmetic cannot do without: the radix a figure is read
//! and written in, the precision it is written to, and the two a figure's
//! shorter form is written with. Why each of the first two is this number is
//! `docs/adr/how-analyze-computes-and-writes-a-figure.md`'s, and each of the
//! last two `docs/adr/how-a-figure-is-written-shorter-for-a-reader.md`'s.

/// The radix every amount and close is read in and every figure is written in.
///
/// Source: Bray, T., ed., *The JavaScript Object Notation (JSON) Data
/// Interchange Format*, RFC 8259, IETF, 2017, §6: "A number is represented in
/// base 10 using decimal digits." That is the grammar EDGAR's amounts and the
/// source's closes are published in, and a figure is written back in it.
pub(crate) const RADIX: u32 = 10;

/// How many significant digits a figure is written to.
///
/// Source: the precision `p` of the decimal128 format. IEEE Computer Society,
/// *IEEE Standard for Floating-Point Arithmetic*, IEEE Std 754-2008, 2008,
/// §3.6, Table 3.6 "Decimal interchange format parameters", p. 13: `p`,
/// precision in digits, is 34 for decimal128.
///
/// Why this format and not a narrower one: a figure is what store keeps and
/// what ranking composes late, over stored results, and it is never
/// recomputed from the exact value, so it should carry more digits than any
/// input states. decimal128 is the widest basic decimal format the standard
/// defines, so choosing it needs no argument about which narrower width is
/// enough. At this width no amount a filing states at a scale of one, and no
/// sum or difference of such amounts, is rounded when written; only a
/// quotient that does not terminate, and a root, are.
pub(crate) const SIGNIFICANT_DIGITS: u32 = 34;

/// What a figure is multiplied by where its shorter form is written per
/// hundred, with `%` after its digits. The figure itself stays a fraction of
/// one.
///
/// Source: Unicode Consortium, *Unicode Technical Standard #35: Unicode
/// Common Locale Data & Rules (CLDR), Part 3: Numbers*, CLDR version 49,
/// dated 2026-10-21, <https://unicode.org/reports/tr35/tr35-numbers.html>,
/// under "Number Elements", "Number Symbols", of `percentSign`: "(If present,
/// the value is also multiplied by 100 before formatting. That way 1.23 →
/// 123%)".
///
/// And National Institute of Standards and Technology, *Guide for the Use of
/// the International System of Units (SI)*, NIST Special Publication 811,
/// chapter 7, §7.10.2, "%, percentage by, fraction",
/// <https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-7-rules-and-style-conventions-expressing-values>:
/// "the internationally recognized symbol % (percent) for the number 0.01".
///
/// Each page was opened on 2026-12-28.
pub(crate) const PER_HUNDRED: u32 = 100;

/// How many digits stand between two group marks in a whole part.
///
/// Source: the Unicode page cited at [`PER_HUNDRED`], under "Number
/// Elements", "Number Symbols", of `group`: "separates clusters of integer
/// digits to make large numbers more legible; commonly used for thousands
/// (grouping size 3, e.g. "100,000,000")".
///
/// And the NIST guide cited there, chapter 10, §10.5.3, "Grouping digits",
/// <https://www.nist.gov/pml/special-publication-811/nist-guide-si-chapter-10-more-printing-and-using-symbols-and-numbers>:
/// "digits should be separated into groups of three". That section sets the
/// groups apart by a space and not a comma, and groups to the right of the
/// point too; the record cited above follows the Unicode page on both, and
/// says why.
///
/// Each page was opened on 2026-12-28.
pub(crate) const DIGITS_IN_A_GROUP: usize = 3;
