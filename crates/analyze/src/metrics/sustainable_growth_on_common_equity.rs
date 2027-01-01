//! Sustainable growth on common equity: return on common equity times
//! retention per share, at one duration, which
//! `docs/adr/common-shareholder-forms.md` fixes on the common claim.
//!
//! It is built on the two metrics and forms no term itself: each number is
//! the one that metric derives at the same row, through its own derivation,
//! and the product is taken exactly, before anything is written. Both are
//! derived and neither stops the other, so where either is absent its reasons
//! are given as that metric gives them, `return_on_common_equity`'s first. It
//! asks no condition of its own and has no total form.
//!
//! Nor does it ask the one-currency rule of
//! `docs/adr/figures-in-two-currencies-without-a-price.md`: it carries each
//! metric's groups as that metric asks them, so where both are absent under
//! the rule, `not_in_one_currency` is given once for each.
//!
//! Source: the origins and the item [`SUSTAINABLE_GROWTH_RATE_CITED`] names.
//! The list does not say which claim the return is on; the record takes the
//! common one, the claim the retention is kept for.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::common_shareholder::ZERO_COMMON_EQUITY;
use super::dividend_payout_per_share::ZERO_EARNINGS_PER_SHARE_DILUTED;
use super::price_to_common_book::NEGATIVE_COMMON_EQUITY;
use super::price_to_earnings_per_share::NEGATIVE_EARNINGS_PER_SHARE_DILUTED;
use super::reading::currency::NOT_IN_ONE_CURRENCY;
use super::retention_per_share::RETENTION_PER_SHARE;
use super::return_on_assets::A_QUARTER_BESIDE_A_YEAR;
use super::return_on_common_equity::RETURN_ON_COMMON_EQUITY;
use super::{Computing, Derivation, Entry, Reading, Shape, Unit};
use crate::arithmetic::Number;
use crate::constants::financial_ratio_list::SUSTAINABLE_GROWTH_RATE_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece};

pub(super) const SUSTAINABLE_GROWTH_ON_COMMON_EQUITY: Derivation = Derivation {
    entry: Entry {
        name: "sustainable_growth_on_common_equity",
        meaning: "Return on common equity, income available to common, net income less \
                  preferred dividends, over the duration divided by the average of common \
                  equity, shareholders' equity less preferred equity, at the instants it opens \
                  and closes at, times retention per share, one less dividends declared per \
                  share over diluted earnings per share for the duration: the rate the common \
                  owners' claim can grow at from the part of each common share's earnings kept, \
                  at the return earned on that claim.",
        meaning_terms: &[
            Term::ReturnOnCommonEquity,
            Term::IncomeAvailableToCommon,
            Term::NetIncome,
            Term::PreferredDividends,
            Term::Duration,
            Term::Common,
            Term::ShareholdersEquity,
            Term::PreferredStock,
            Term::Instant,
            Term::Retention,
            Term::Dividend,
            Term::Declared,
            Term::Share,
            Term::Diluted,
            Term::EarningsPerShare,
            Term::Earnings,
            Term::Return,
        ],
        // F, here and below, is `docs/adr/common-shareholder-forms.md`, and R
        // is as `return_on_equity.rs` has it. F, "Sustainable growth".
        plain_name: Part::Written(&[Piece::Said("Sustainable growth rate")]),
        // The `meaning` above, its last clause, with the claim said as R says
        // equity.
        measures: Part::Written(&[
            Piece::Said("How fast the "),
            Piece::Term {
                words: "common",
                of: Term::Common,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "shareholders",
                of: Term::Shareholder,
            },
            Piece::Said("' stake can grow from the "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" the company keeps, at the "),
            Piece::Term {
                words: "return",
                of: Term::Return,
            },
            Piece::Said(" it earned on that stake."),
        ]),
        // The plain-words record's review, its third condition: no record and
        // no source opened says, here and in the low figure.
        high: Part::Written(&[Piece::Said(
            "The tool does not know how to read a high figure. No source it has read says.",
        )]),
        low: Part::Written(&[
            // R, "What still shows a sign", of the retention this multiplies
            // by, as F, "Sustainable growth", has it.
            Piece::Said("A company that made a "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" and paid out more than it earned shows a figure below zero. "),
            Piece::Said(
                "Beyond that, the tool does not know how to read a low figure. No source it has \
                 read says.",
            ),
        ]),
        misleads: Part::Written(&[
            // Follows from the definition: which period it reads, and what it
            // leaves out.
            Piece::Said("It reads the "),
            Piece::Term {
                words: "return",
                of: Term::Return,
            },
            Piece::Said(" and the "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(
                " kept of one period, and says nothing of whether they will last. It counts only \
                 growth from earnings kept, and leaves out money raised by selling new ",
            ),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(". "),
            A_QUARTER_BESIDE_A_YEAR,
            // R's record, "Sustainable growth", and F, "It is built on two
            // metrics".
            Piece::Said("It is worked out from the "),
            Piece::Term {
                words: "return on common equity",
                of: Term::ReturnOnCommonEquity,
            },
            Piece::Said(" and the "),
            Piece::Term {
                words: "retention rate",
                of: Term::Retention,
            },
            Piece::Said(
                ", so what misleads in either misleads here, and there is no figure where either \
                 has none. So there is none where the ",
            ),
            Piece::Term {
                words: "common",
                of: Term::Common,
            },
            Piece::Said(" "),
            Piece::Term {
                words: "shareholders",
                of: Term::Shareholder,
            },
            Piece::Said("' stake was zero or below zero on average, nor where the company made a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" or earned nothing."),
        ]),
        source: Part::Written(&[
            Piece::Said("The CFA Institute's list of financial ratios: "),
            Piece::Quoted {
                words: "Sustainable growth rate = Retention rate × Return on equity",
                cited: SUSTAINABLE_GROWTH_RATE_CITED,
            },
            Piece::Beside(&[Term::Retention, Term::ReturnOnEquity]),
            // F, "Sustainable growth", "Which return on equity".
            Piece::Said(
                ". The list does not say which return on equity it means. The tool takes the one \
                 on ",
            ),
            Piece::Term {
                words: "common equity",
                of: Term::Common,
            },
            Piece::Said(", because the "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" kept are the common "),
            Piece::Term {
                words: "shareholders",
                of: Term::Shareholder,
            },
            Piece::Said("'."),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[
            Concept::NetIncome,
            Concept::PreferredDividends,
            Concept::ShareholdersEquity,
            Concept::PreferredEquity,
            Concept::DividendsDeclaredPerShare,
            Concept::EarningsPerShareDiluted,
        ],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            ZERO_COMMON_EQUITY,
            NEGATIVE_COMMON_EQUITY,
            START_NOT_A_DATE,
            NOT_IN_ONE_CURRENCY,
            ZERO_EARNINGS_PER_SHARE_DILUTED,
            NEGATIVE_EARNINGS_PER_SHARE_DILUTED,
        ],
    },
    readings: &[
        None,
        None,
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        None,
        None,
    ],
    derived: sustainable_growth_on_common_equity,
};

fn sustainable_growth_on_common_equity(computing: &Computing) -> Result<Number, Reasons> {
    match (
        (RETURN_ON_COMMON_EQUITY.derived)(computing),
        (RETENTION_PER_SHARE.derived)(computing),
    ) {
        (Ok(return_on_common_equity), Ok(retention_per_share)) => {
            Ok(return_on_common_equity.times(&retention_per_share))
        }
        (return_on_common_equity, retention_per_share) => {
            let mut reasons = [return_on_common_equity.err(), retention_per_share.err()]
                .into_iter()
                .flatten()
                .flat_map(|reasons| reasons.each().cloned().collect::<Vec<_>>());
            let first = reasons.next().expect("one of the two metrics is absent");
            Err(Reasons::of(first, reasons.collect()))
        }
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::SUSTAINABLE_GROWTH_ON_COMMON_EQUITY;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::retention_per_share::RETENTION_PER_SHARE;
    use crate::metrics::return_on_common_equity::RETURN_ON_COMMON_EQUITY;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &SUSTAINABLE_GROWTH_ON_COMMON_EQUITY.entry;
        assert_eq!(entry.name, "sustainable_growth_on_common_equity");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        for words in [
            "Return on common equity",
            "retention per share",
            "net income less preferred dividends",
            "shareholders' equity less preferred equity",
            "each common share's",
        ] {
            assert!(entry.meaning.contains(words), "{words}");
        }
        assert_eq!(
            entry.inputs,
            [
                Concept::NetIncome,
                Concept::PreferredDividends,
                Concept::ShareholdersEquity,
                Concept::PreferredEquity,
                Concept::DividendsDeclaredPerShare,
                Concept::EarningsPerShareDiluted
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_common_equity",
                "negative_common_equity",
                "start_not_a_date",
                "not_in_one_currency",
                "zero_earnings_per_share_diluted",
                "negative_earnings_per_share_diluted",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    #[test]
    fn its_inputs_readings_and_conditions_are_the_two_metrics_in_order() {
        let built_on = [RETURN_ON_COMMON_EQUITY, RETENTION_PER_SHARE];
        let derivation = &SUSTAINABLE_GROWTH_ON_COMMON_EQUITY;
        assert_eq!(
            derivation.entry.inputs,
            built_on
                .iter()
                .flat_map(|metric| metric.entry.inputs)
                .copied()
                .collect::<Vec<_>>()
        );
        assert_eq!(
            derivation.readings,
            built_on
                .iter()
                .flat_map(|metric| metric.readings)
                .copied()
                .collect::<Vec<_>>()
        );
        assert_eq!(
            derivation.entry.conditions,
            built_on
                .iter()
                .flat_map(|metric| metric.entry.conditions)
                .copied()
                .collect::<Vec<_>>()
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &SUSTAINABLE_GROWTH_ON_COMMON_EQUITY.entry;
        let used = [
            ("Return on common equity", Term::ReturnOnCommonEquity),
            ("income available to common", Term::IncomeAvailableToCommon),
            ("net income", Term::NetIncome),
            ("preferred dividends", Term::PreferredDividends),
            ("duration", Term::Duration),
            ("common equity", Term::Common),
            ("shareholders' equity", Term::ShareholdersEquity),
            ("preferred equity", Term::PreferredStock),
            ("instants", Term::Instant),
            ("retention per share", Term::Retention),
            ("dividends", Term::Dividend),
            ("declared", Term::Declared),
            ("per share", Term::Share),
            ("diluted", Term::Diluted),
            ("earnings per share", Term::EarningsPerShare),
            ("share's earnings", Term::Earnings),
            ("return earned", Term::Return),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
