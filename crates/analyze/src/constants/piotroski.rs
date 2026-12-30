//! The count Piotroski's score cannot do without: how many signals it sums.
//! Why the signals and the score are formed as they are is
//! `docs/adr/piotroski-signals-and-score.md`'s.
//!
//! Source: the origin and the copy `cited` names, once, for these comments, for
//! the comments of the metrics and for the source a reader is shown. The copy
//! was read on 2026-12-30: 42 sheets, 206,371 bytes, sha256
//! `670a994c641312fb184335c3cba9a7aa4f03679be480600f417dab6b62802682`.
//! Printed page *n* of the paper is sheet *n* + 2. The section numbers below
//! are the copy's, and its printed page numbers.

/// Where a passage of the paper stands: the origin as
/// `docs/adr/which-other-period-a-metric-reads.md` names it, the section and
/// the printed page of the open copy, and the copy it was read from.
macro_rules! cited {
    ($section:literal, $page:literal) => {
        concat!(
            "Piotroski, J. D., \"Value Investing: The Use of Historical Financial Statement ",
            "Information to Separate Winners from Losers\", Journal of Accounting Research 38, ",
            "Supplement, 2000, pp. 1–41, which was not read; quoted from the open copy beside it, ",
            "Selected Paper 84, The University of Chicago Graduate School of Business, 2002, ",
            "section ",
            $section,
            ", printed page ",
            $page,
            ", read from ",
            "https://www.chicagobooth.edu/~/media/FE874EE65F624AAEBD0166B1974FD74D.pdf",
        )
    };
}

/// Where the signals are chosen, and the score is defined as their sum.
pub(crate) const PIOTROSKI_SIGNALS_CITED: &str = cited!("2.3", "6");

/// Where the signals of profit and cash stand.
pub(crate) const PIOTROSKI_PROFITABILITY_CITED: &str = cited!("2.3.1", "7");

/// Where the signals of debt, liquidity and shares issued stand.
pub(crate) const PIOTROSKI_FUNDS_CITED: &str = cited!("2.3.2", "8");

/// Where the signals of margin and turnover stand.
pub(crate) const PIOTROSKI_EFFICIENCY_CITED: &str = cited!("2.3.3", "8");

/// How many signals Piotroski's score sums, so that it runs from zero to this
/// many and the signals are held as `[bool; PIOTROSKI_SIGNALS]`.
///
/// Source: the copy, §2.3, p. 6, "I chose nine fundamental signals to measure
/// three areas of the firm's financial condition: profitability, financial
/// leverage/liquidity, and operating efficiency.", and §2.3.4, p. 9, "Given
/// the nine underlying signals, F_SCORE can range from a low of 0 to a high
/// of 9".
pub(crate) const PIOTROSKI_SIGNALS: usize = 9;
