//! Dividend payout per share: the dividend declared per share as a fraction
//! of diluted earnings per share, over one period.
//!
//! Both are flows `canonical-concepts` v2 states at a duration and applies to
//! every kind of filer, so the metric reads one row and no other period, and
//! no price and no share count. Diluted earnings per share as the filer
//! reports them are already after preferred dividends, so the per-share form
//! is common-specific and reads no `preferred_dividends`. A
//! `dividends_declared_per_share` a silence reading set to zero is a value of
//! zero, and the payout is then zero. A loss is a condition, beside the one
//! at zero, which
//! `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`
//! decides: there are no earnings for a dividend to be a share of.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::price_to_earnings_per_share::NEGATIVE_EARNINGS_PER_SHARE_DILUTED;
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::words::{Part, Sentence};

/// Diluted earnings per share are zero, and no fraction of zero is defined.
/// Every metric over diluted earnings per share is undefined under this one
/// condition.
pub(super) const ZERO_EARNINGS_PER_SHARE_DILUTED: &str = "zero_earnings_per_share_diluted";

pub(super) const ZERO_EARNINGS_PER_SHARE_DILUTED_SAID: Sentence = Sentence {
    name: ZERO_EARNINGS_PER_SHARE_DILUTED,
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

pub(super) const DIVIDEND_PAYOUT_PER_SHARE: Derivation = Derivation {
    entry: Entry {
        name: "dividend_payout_per_share",
        meaning: "Dividends declared per share over diluted earnings per share for the \
                  period: the fraction of each common share's earnings declared to it as \
                  dividends.",
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[
            Concept::DividendsDeclaredPerShare,
            Concept::EarningsPerShareDiluted,
        ],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            ZERO_EARNINGS_PER_SHARE_DILUTED,
            NEGATIVE_EARNINGS_PER_SHARE_DILUTED,
        ],
    },
    readings: &[None, None],
    derived: dividend_payout_per_share,
};

fn dividend_payout_per_share(computing: &Computing) -> Result<Number, Reasons> {
    let [dividends_declared_per_share, earnings_per_share_diluted] =
        read(computing, &DIVIDEND_PAYOUT_PER_SHARE)?;
    in_one_currency(&[&read_at(computing, &DIVIDEND_PAYOUT_PER_SHARE)])?;
    match earnings_per_share_diluted.sign() {
        Ordering::Equal => Err(declined(ZERO_EARNINGS_PER_SHARE_DILUTED)),
        Ordering::Less => Err(declined(NEGATIVE_EARNINGS_PER_SHARE_DILUTED)),
        Ordering::Greater => Ok(dividends_declared_per_share
            .divided(&earnings_per_share_diluted)
            .expect("the figure is above zero")),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DIVIDEND_PAYOUT_PER_SHARE;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DIVIDEND_PAYOUT_PER_SHARE.entry;
        assert_eq!(entry.name, "dividend_payout_per_share");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [
                Concept::DividendsDeclaredPerShare,
                Concept::EarningsPerShareDiluted
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_earnings_per_share_diluted",
                "negative_earnings_per_share_diluted",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
