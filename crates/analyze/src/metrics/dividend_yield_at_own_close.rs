//! The dividend yield at a year's own close, formed once, here: a year's
//! dividends declared per common share over the unadjusted close on the last
//! trading day on or before that year's own end. One metric reads it,
//! `relative_dividend_yield_per_share`, at each year of its window. What it
//! is, and why it is no metric, is `docs/adr/relative-dividend-yield.md`'s,
//! under the method version.
//!
//! It is no metric of the method and is handed over nowhere: it has no
//! catalogue entry, and no name crosses `analyze-store` for it.
//! `docs/adr/price-provider.md` lists the past period ends "for relative
//! yield only", so a metric that stated this yield under a name of its own
//! would be a second consumer of them, which needs a record of its own.
//!
//! Its quotient is the yield's, with the yield's two conditions, reached from
//! [`super::dividend_yield_per_share`] and written no second time, and what
//! it divides is cited there. Only the close differs. Its reader makes the
//! dividend read at a found year and the price read at that year's end, and
//! the term's reasons are theirs: no outcome says the term was absent.
//!
//! Source of a past year's yield at that year's own close: Damodaran, A.,
//! *Applied Corporate Finance: A User's Manual*, 3rd ed., John Wiley and
//! Sons, chapter 10, "Dividend Policy", read from the author's own copy of
//! the chapter,
//! <https://pages.stern.nyu.edu/~adamodar/pdfiles/acf3E/book/ch10.pdf>, 27
//! sheets, 4,678,827 bytes, sha256
//! `48ee94e4a9f200d5afc5ae51a0d9c876068c715aebd3992360ca136b648117d6`. Each
//! sheet carries two printed pages side by side, and printed page 16 is the
//! right half of sheet 8. Page 16, "Illustration 10.1 Dividends, Dividend
//! Yields, and Payout Ratios": "For each year we will also compute the
//! dividend yield and dividend payout ratio for each firm." Its table has the
//! rows "Dividends per share" and "Stock price at end of year", and its first
//! firm reads $0.35 and $32.28 beside 1.08%, which 0.35 over 32.28 gives.
//! The year's end as each past close's date is the provider record's.

use vfi_contracts::analyze_store::{Reason, Reasons};
use vfi_contracts::canonical_concepts::Concept;

use super::dividend_yield_per_share::dividend_yield;
use super::reading::price::beside_the_close;
use super::reading::year::Year;
use super::reading::yearly;
use crate::arithmetic::Number;

/// What a past year's yield is formed of, both read.
pub(super) struct AtOwnClose {
    dividends_declared_per_share: Number,
    close: Number,
}

impl AtOwnClose {
    /// The year's yield at its own close, or the first of the yield's two
    /// conditions that holds.
    pub(super) fn dividend_yield(&self) -> Result<Number, Reasons> {
        dividend_yield(&self.dividends_declared_per_share, &self.close)
    }
}

/// What the term reads at each of the `years` years before `year`, in series
/// order: the dividend and the close at that year's own end, or the read's
/// reason and then the price read's. Neither stops the other. A year the
/// series does not find has no end to read a price at, so it gives its one
/// `no_period` and nothing more.
pub(super) fn reads_before(
    year: &Year,
    years: usize,
) -> impl Iterator<Item = Result<AtOwnClose, Reasons>> {
    let alone = |reason: Reason| Reasons::of(reason, Vec::new());
    year.series(years)
        .zip(yearly(year, Concept::DividendsDeclaredPerShare, years))
        .skip(1)
        .map(move |(found, dividend)| {
            let close = year
                .computing()
                .close_at_the_end_of(found.map_err(alone)?, Concept::DividendsDeclaredPerShare);
            let (dividends_declared_per_share, close) =
                beside_the_close(dividend.map_err(alone), close)?;
            Ok(AtOwnClose {
                dividends_declared_per_share,
                close,
            })
        })
}

#[cfg(test)]
mod tests {
    use crate::metrics::DERIVATIONS;

    #[test]
    fn no_entry_is_named_for_the_term() {
        let named: Vec<&str> = DERIVATIONS
            .iter()
            .map(|derivation| derivation.entry.name)
            .filter(|name| name.contains("dividend_yield"))
            .collect();
        assert_eq!(
            named,
            [
                "dividend_yield_per_share",
                "relative_dividend_yield_per_share"
            ]
        );
    }
}
