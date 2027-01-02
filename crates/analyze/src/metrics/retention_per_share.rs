//! Retention per share: one less the dividend declared per share as a
//! fraction of diluted earnings per share, over one period. It is the
//! complement of `dividend_payout_per_share` at the same row, in exact
//! arithmetic, which `docs/adr/common-shareholder-forms.md` fixes.
//!
//! Both are flows `canonical-concepts` v2 states at a duration and applies to
//! every kind of filer, so the metric reads one row and no other period, and
//! no price and no share count. Diluted earnings per share are already after
//! preferred dividends, so it reads no preferred concept. A
//! `dividends_declared_per_share` a silence reading set to zero gives a
//! retention of one. A loss is a condition, beside the one at zero, and the
//! payout's, which
//! `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`
//! decides. A retention below zero over a profit is a figure: the filer kept
//! less than nothing.
//!
//! Source: the origins and the item [`RETENTION_RATE_CITED`] names. The
//! payout that item takes from one is the same list's item 35, "Dividend
//! payout ratio = Common share dividends ÷ Net income attributable to common
//! shares". The list states the ratio over totals; the record forms it per
//! share, over the one common pair v2 carries.
//!
//! Its one group, every amount it reads, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::dividend_payout_per_share::ZERO_EARNINGS_PER_SHARE_DILUTED;
use super::price_to_earnings_per_share::NEGATIVE_EARNINGS_PER_SHARE_DILUTED;
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::return_on_assets::INVENTED_YEAR;
use super::{Computing, Derivation, Entry, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::constants::financial_ratio_list::RETENTION_RATE_CITED;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Told};

pub(super) const RETENTION_PER_SHARE: Derivation = Derivation {
    entry: Entry {
        name: "retention_per_share",
        meaning: "One less dividends declared per share over diluted earnings per share for \
                  the period, the complement of the per-share payout: the fraction of each \
                  common share's earnings kept rather than declared to it as dividends.",
        meaning_terms: &[
            Term::Dividend,
            Term::Declared,
            Term::Share,
            Term::Diluted,
            Term::EarningsPerShare,
            Term::PayoutPerShare,
            Term::Common,
            Term::Earnings,
        ],
        // F, here and below, is `docs/adr/common-shareholder-forms.md`, and R
        // is as `return_on_equity.rs` has it. F, "Retention".
        plain_name: Part::Written(&[Piece::Said("Retention rate")]),
        measures: Part::Written(&[
            // R, "Retention at a loss".
            Piece::Said("Retention is the part of each "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said("'s "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" the company keeps rather than pays out. "),
            // R's worked case, made a profit, since at a loss there is no
            // figure to show.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company earns $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::EarningsPerShareDiluted,
                        at: INVENTED_YEAR,
                        amount: "2.00",
                    }),
                    Told::Said(" a share and "),
                    Told::Term {
                        words: "declares",
                        of: Term::Declared,
                    },
                    Told::Said(" a "),
                    Told::Term {
                        words: "dividend",
                        of: Term::Dividend,
                    },
                    Told::Said(" of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::DividendsDeclaredPerShare,
                        at: INVENTED_YEAR,
                        amount: "0.50",
                    }),
                    Told::Said(". Its retention rate is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // `docs/adr/how-a-ranking-scores-and-orders-companies.md`, "Which
        // metrics a ranking or a screen can use", its row for 21, of a
        // retention of one: "which reads as keeping everything". And the
        // plain-words record's review, its third condition.
        high: Part::Written(&[
            Piece::Said("A figure of 1 means the company kept all of its "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(
                ". Whether keeping more is better the tool does not know. No source it has read \
                 says.",
            ),
        ]),
        // R, "What still shows a sign". And the same condition.
        low: Part::Written(&[Piece::Said(
            "A company that paid out more than it earned shows a retention below zero, meaning it \
             kept less than nothing. Beyond that, the tool does not know how to read a low \
             figure. No source it has read says.",
        )]),
        misleads: Part::Written(&[
            // R, "What you see instead", and its record, "What retention
            // rests on".
            Piece::Said("There is no figure where the company made a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" or earned nothing, because there are then no "),
            Piece::Term {
                words: "earnings",
                of: Term::Earnings,
            },
            Piece::Said(" for a "),
            Piece::Term {
                words: "dividend",
                of: Term::Dividend,
            },
            Piece::Said(" to be a share of. "),
            // `docs/adr/canonical-concepts-open-questions.md`'s reading of a
            // silence on both dividends, as the head of this file has it.
            Piece::Said("Where a company's "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(
                " say nothing at all of dividends, the tool reads that as none, and the figure is \
                 1. ",
            ),
            // F, "Retention", "Declared, not paid".
            Piece::Said("It reads the dividends "),
            Piece::Term {
                words: "declared",
                of: Term::Declared,
            },
            Piece::Said(" for the period, and not the cash paid in it. "),
            // F, "Retention", "Dilution", and what F says diluted shares
            // count, under "The three terms, each formed once".
            Piece::Said("It is worked out over "),
            Piece::Term {
                words: "diluted",
                of: Term::Diluted,
            },
            Piece::Said(" earnings, which count "),
            Piece::Term {
                words: "options",
                of: Term::Options,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "convertibles",
                of: Term::Convertibles,
            },
            Piece::Said(" as well as "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(". That can make the figure lower, and never higher. "),
            // F, "Retention", "Why per share", and "What no check can see",
            // its item on the total ratio.
            Piece::Said(
                "It is worked out for each share and not over the company's totals, and nothing \
                 measures how far apart the results would be. ",
            ),
            // Follows from the definition: what the figure leaves out.
            Piece::Said("It says nothing of what the company does with what it keeps."),
        ]),
        source: Part::Written(&[
            Piece::Said("The CFA Institute's list of financial ratios: "),
            Piece::Quoted {
                words: "Retention rate = (Net income attributable to common shares – Common share \
                        dividends) ÷ Net income attributable to common shares = 1 – Payout ratio",
                cited: RETENTION_RATE_CITED,
            },
            Piece::Beside(&[Term::NetIncome, Term::Common, Term::Dividend, Term::Payout]),
            // F, "Retention", "Why per share".
            Piece::Said(
                ". The list states it over the company's totals. The tool works it out for each ",
            ),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(", because what it reads from "),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(" holds no total of the common dividend."),
        ]),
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
    derived: retention_per_share,
};

fn retention_per_share(computing: &Computing) -> Result<Number, Reasons> {
    let [dividends_declared_per_share, earnings_per_share_diluted] =
        read(computing, &RETENTION_PER_SHARE)?;
    in_one_currency(&[&read_at(computing, &RETENTION_PER_SHARE)])?;
    match earnings_per_share_diluted.sign() {
        Ordering::Equal => Err(declined(ZERO_EARNINGS_PER_SHARE_DILUTED)),
        Ordering::Less => Err(declined(NEGATIVE_EARNINGS_PER_SHARE_DILUTED)),
        Ordering::Greater => Ok(Number::one().minus(
            &dividends_declared_per_share
                .divided(&earnings_per_share_diluted)
                .expect("the figure is above zero"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::RETENTION_PER_SHARE;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &RETENTION_PER_SHARE.entry;
        assert_eq!(entry.name, "retention_per_share");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        for words in ["each common share's", "complement of the per-share payout"] {
            assert!(entry.meaning.contains(words), "{words}");
        }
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

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &RETENTION_PER_SHARE.entry;
        let used = [
            ("dividends", Term::Dividend),
            ("declared", Term::Declared),
            ("per share", Term::Share),
            ("diluted", Term::Diluted),
            ("earnings per share", Term::EarningsPerShare),
            ("per-share payout", Term::PayoutPerShare),
            ("common share", Term::Common),
            ("earnings", Term::Earnings),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
