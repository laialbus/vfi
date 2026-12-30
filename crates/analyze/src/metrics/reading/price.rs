//! The one place the derivation reaches the crossing, as `reading.rs` is the
//! one place it reaches the history. The share-basis rule's three clauses are
//! `docs/adr/what-analyze-takes-and-returns.md`'s, and the comparisons it
//! makes and the condition it declines under are
//! `docs/adr/share-basis-rule-dates.md`'s, all under the method version. The
//! currency rule beside it, and the order its reasons take, are
//! `docs/adr/which-currency-a-close-may-stand-beside.md`'s.
//!
//! Every date is read through `Date::read` and compared through
//! `Date::on_or_before`. Nothing is sorted, no row of the history is found,
//! and no date asked is read as a date: a past period end's answer is found
//! by the characters of its date asked.

use std::cmp::Ordering;
use std::iter;

use vfi_contracts::analyze_store::{CoveredRange, Names, Prices, Reason, Reasons};
use vfi_contracts::canonical_concepts::{Concept, Period, Resolution, Row, Unit};
use vfi_contracts::fetch_analyze::{Answer, Crossing, Splits};

use super::Computing;
use crate::arithmetic::{INPUT_NOT_A_DECIMAL, Number};
use crate::date::Date;
use crate::terms::Term;
use crate::words::{Part, Piece, Sentence};

/// The `declined` condition of the share-basis rule at a date it compares
/// that is outside the grammar. It is `declined` because the price was
/// answered and the rule is undefined at a date that states no day, as
/// `docs/adr/share-basis-rule-dates.md` names it.
pub(in crate::metrics) const SHARE_BASIS_DATE_NOT_A_DATE: &str = "share_basis_date_not_a_date";

pub(in crate::metrics) const SHARE_BASIS_DATE_NOT_A_DATE_SAID: Sentence = Sentence {
    name: SHARE_BASIS_DATE_NOT_A_DATE,
    carries: &[],
    // "A date outside the grammar" of `docs/adr/share-basis-rule-dates.md`.
    said: Part::Written(&[
        Piece::Said("A day the tool needs in order to check for "),
        Piece::Term {
            words: "splits",
            of: Term::Split,
        },
        Piece::Said(" is not given as a date it can read."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said(
            "Before it sets a price beside the company's amounts, the tool checks that \
             no ",
        ),
        Piece::Term {
            words: "split",
            of: Term::Split,
        },
        Piece::Said(
            " gets in the way. For that it compares the day the amounts run to, the \
             days of the prices and the days of any splits. At least one of them is no \
             date it can read, so the check cannot be made and the figure is blank.",
        ),
    ])),
};

/// Nothing where a close traded `trading_date` can be put beside a figure
/// whose period ends `period_end`; otherwise the one reason of the first
/// clause that fails or cannot be read. This is "the one function every
/// price-dependent metric calls", `docs/adr/what-analyze-takes-and-returns.md`
/// says, and its clauses are that record's:
///
/// 1. The split list is present. No date is read.
/// 2. The covered range, among the trading dates of the prices `crossing`
///    carries, an absence widening nothing, starts on or before the earlier
///    of `period_end` and `trading_date` and ends on or after the later.
/// 3. The list holds no split dated on or after the earlier. The first the
///    list holds, in its order, is the one named.
///
/// The close traded `trading_date` is a price in `crossing`, so a covered
/// range exists. `docs/adr/share-basis-rule-dates.md` fixes the comparisons
/// and that each clause reads its dates before comparing any.
pub(in crate::metrics) fn share_basis(
    crossing: &Crossing,
    trading_date: &str,
    period_end: &str,
) -> Result<(), Reason> {
    let Splits::Listed { factors } = &crossing.splits else {
        return Err(Reason::splits_absent(crossing).expect("the split list is an absence"));
    };

    let read = |date: &str| {
        Date::read(date).ok_or_else(|| Reason::declined(SHARE_BASIS_DATE_NOT_A_DATE.into()))
    };

    let end = read(period_end)?;
    let traded = read(trading_date)?;
    let prices = iter::once(&crossing.at_valuation_date)
        .chain(&crossing.at_earlier_dates)
        .filter_map(|answer| match answer {
            Answer::Price {
                trading_date: date, ..
            } => Some(read(date)),
            Answer::Absence { .. } => None,
        })
        .collect::<Result<Vec<Date>, Reason>>()?;
    let (earlier, later) = if end.on_or_before(traded) {
        (end, traded)
    } else {
        (traded, end)
    };
    let (from, through) = prices
        .into_iter()
        .map(|date| (date, date))
        .reduce(|(from, through), (date, _)| {
            (
                if from.on_or_before(date) { from } else { date },
                if date.on_or_before(through) {
                    through
                } else {
                    date
                },
            )
        })
        .expect("the close traded `trading_date` is a price in the crossing");
    if !(from.on_or_before(earlier) && later.on_or_before(through)) {
        return Err(Reason::not_covered(
            CoveredRange {
                from: from.written(),
                through: through.written(),
            },
            period_end.into(),
            trading_date.into(),
        ));
    }

    let splits = factors
        .iter()
        .map(|split| Ok((split, read(&split.date)?)))
        .collect::<Result<Vec<_>, Reason>>()?;
    splits
        .iter()
        .find(|(_, date)| earlier.on_or_before(*date))
        .map_or(Ok(()), |(split, _)| {
            Err(
                Reason::split_within(crossing, split, period_end.into(), trading_date.into())
                    .expect("the split is one the list holds"),
            )
        })
}

/// Nothing where an answered close in `crossing` can be put beside `figure`,
/// each concept a metric's figure reads beside the close at a row it reads it
/// at; otherwise the currency rule's reasons. The rule:
///
/// > A price, or anything derived from one, can be put beside a figure whose
/// > unit is `currency` or `currency_per_share`, or beside anything derived
/// > from one, only when the crossing states the close's currency and every
/// > `Value` the figure reads is in it. A `Value` is in it when its amount is
/// > zero, or when it was read and each source tag's code is the close's
/// > code, character for character.
///
/// A count of shares is never asked about, so a figure of counts alone asks
/// nothing. Where the crossing states no currency, the one reason is
/// `close_currency_unstated`, whatever the figure's amounts. Otherwise there
/// is one reason per `Value` that fails, in `figure`'s order, a `Value` named
/// twice giving one. An amount outside the reader's grammar is not asked
/// about: its read already gives `INPUT_NOT_A_DECIMAL`.
fn currency(crossing: &Crossing, figure: &[(&Row, Concept)]) -> Vec<Reason> {
    let asked: Vec<&(&Row, Concept)> = figure
        .iter()
        .filter(|(_, concept)| {
            matches!(
                concept.definition().unit,
                Unit::Currency | Unit::CurrencyPerShare
            )
        })
        .collect();
    if asked.is_empty() {
        return Vec::new();
    }
    if let Some(unstated) = Reason::close_currency_unstated(crossing) {
        return vec![unstated];
    }
    asked
        .into_iter()
        .filter(|(row, concept)| match row.of(*concept) {
            Resolution::Value { amount, .. } => {
                Number::read(amount).is_some_and(|amount| amount.sign() != Ordering::Equal)
            }
            Resolution::NotApplicable { .. } | Resolution::Unknown { .. } => false,
        })
        .filter_map(|(row, concept)| {
            Reason::currency_differs(crossing, row, *concept)
                .or_else(|| Reason::currency_unstated(row, *concept))
        })
        .fold(Vec::new(), |mut once, reason| {
            if !once.contains(&reason) {
                once.push(reason);
            }
            once
        })
}

/// `close`, a price read's outcome from `crossing`, beside `figure`: the close
/// where the read gave one and the currency rule passes; otherwise the rule's
/// reasons and then the read's one. With no price for the date, the read's
/// `no_price` alone: the rule is asked only of a price that was answered.
fn in_currency(
    crossing: Option<&Crossing>,
    figure: &[(&Row, Concept)],
    close: Result<Number, Reason>,
) -> Result<Number, Reasons> {
    let answered = match &close {
        Err(reason) if matches!(reason.names(), Names::NoPrice { .. }) => None,
        _ => crossing,
    };
    let mut reasons = answered
        .map_or_else(Vec::new, |crossing| currency(crossing, figure))
        .into_iter()
        .chain(close.clone().err());
    match reasons.next() {
        Some(first) => Err(Reasons::of(first, reasons.collect())),
        None => Ok(close.expect("the price read gave no reason")),
    }
}

/// `reasons` in their order, less each currency reason an earlier one
/// equals: where a metric reads several closes, a `Value` beside more than
/// one, or a crossing stating no currency, gives its reason once.
pub(in crate::metrics) fn currency_once(reasons: Vec<Reason>) -> Vec<Reason> {
    reasons
        .iter()
        .enumerate()
        .fold(Vec::new(), |mut once, (at, reason)| {
            let repeated = matches!(reason.names(), Names::CurrencyUnproven { .. })
                && reasons[..at].contains(reason);
            if !repeated {
                once.push(reason.clone());
            }
            once
        })
}

/// The close at the valuation date, to be put beside a figure whose period
/// ends `period_end`, or the one reason there is none, in the order
/// `docs/adr/discounted-cash-flow-and-margin-of-safety.md` lists under "The
/// price read": no crossing, an absence, the share-basis rule, then the
/// close's grammar.
///
/// The answer is read by its place in the crossing, so `date_not_asked` has
/// no witness here. No other date, adjusted close or stand-in is read.
pub(in crate::metrics) fn close_at_valuation_date(
    crossing: Option<&Crossing>,
    period_end: &str,
) -> Result<Number, Reason> {
    let crossing = crossing
        .ok_or_else(|| Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked"))?;
    match &crossing.at_valuation_date {
        Answer::Absence { .. } => Err(Reason::answered_absent(crossing, crossing.valuation_date())
            .expect("the valuation date's answer is an absence")),
        Answer::Price {
            trading_date,
            close,
            ..
        } => {
            share_basis(crossing, trading_date, period_end)?;
            Number::read(close).ok_or_else(|| Reason::declined(INPUT_NOT_A_DECIMAL.into()))
        }
    }
}

/// The close at a past period end, to be put beside a figure whose period
/// ends there, or the one reason there is none, in the order
/// `docs/adr/relative-dividend-yield.md` lists under "The reading of a past
/// period end's close": no crossing, no answer for the period end, an
/// absence, the share-basis rule, then the close's grammar.
///
/// The answer is the one whose date asked is `period_end` character for
/// character, and no near date's stands in for it. Where `period_end` is the
/// valuation date, that is the valuation date's answer: `date_not_asked` says
/// the crossing holds none for the date, and there it holds one.
fn close_at_past_period_end(
    crossing: Option<&Crossing>,
    period_end: &str,
) -> Result<Number, Reason> {
    let crossing = crossing
        .ok_or_else(|| Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked"))?;
    let answer = iter::once(&crossing.at_valuation_date)
        .chain(&crossing.at_earlier_dates)
        .find(|answer| answer.date_asked() == period_end)
        .ok_or_else(|| {
            Reason::date_not_asked(crossing, period_end)
                .expect("no answer's date asked is the period end")
        })?;
    match answer {
        Answer::Absence { date_asked, .. } => Err(Reason::answered_absent(crossing, date_asked)
            .expect("the period end's answer is an absence")),
        Answer::Price {
            trading_date,
            close,
            ..
        } => {
            share_basis(crossing, trading_date, period_end)?;
            Number::read(close).ok_or_else(|| Reason::declined(INPUT_NOT_A_DECIMAL.into()))
        }
    }
}

/// What a price read gives where it gives no close: the read's one reason,
/// or the currency rule's reasons and then the read's.
pub(in crate::metrics) trait NoClose {
    fn reasons(self) -> Vec<Reason>;
}

impl NoClose for Reason {
    fn reasons(self) -> Vec<Reason> {
        vec![self]
    }
}

impl NoClose for Reasons {
    fn reasons(self) -> Vec<Reason> {
        self.each().cloned().collect()
    }
}

/// What a metric's reads gave and the close, where both were given; otherwise
/// every reason either has, the reads' in their order and then the price
/// read's. Both are made before this is asked, so neither stops the other,
/// and this reads no row and no crossing.
pub(in crate::metrics) fn beside_the_close<T>(
    reads: Result<T, Reasons>,
    close: Result<Number, impl NoClose>,
) -> Result<(T, Number), Reasons> {
    match (reads, close) {
        (Ok(reads), Ok(close)) => Ok((reads, close)),
        (reads, close) => {
            let mut reasons = reads
                .err()
                .into_iter()
                .flat_map(|reasons| reasons.each().cloned().collect::<Vec<_>>())
                .chain(close.err().into_iter().flat_map(NoClose::reasons));
            let first = reasons.next().expect("a read or the price read is absent");
            Err(Reasons::of(first, reasons.collect()))
        }
    }
}

impl Computing<'_> {
    /// The close at the valuation date, to be put beside a figure at the
    /// period computed at: E is a duration's end, as
    /// `docs/adr/share-basis-rule-dates.md` fixes it, and an instant's date,
    /// as `docs/adr/market-capitalisation-and-the-equity-multiples.md` does.
    /// This is the price read alone, without the currency rule: a price
    /// metric reads its close through [`Self::close_at_valuation_date_beside`].
    pub(in crate::metrics) fn close_at_valuation_date(&self) -> Result<Number, Reason> {
        let period_end = match self.row.period() {
            Period::Duration { end, .. } => end,
            Period::Instant { at } => at,
        };
        close_at_valuation_date(self.crossing, period_end)
    }

    /// The close at the valuation date beside `figure`, each concept the
    /// metric's figure reads beside the close at a row it reads it at; or
    /// the currency rule's reasons and then the price read's. The crossing is
    /// private to `reading`, so a metric reaches it through this and in no
    /// other way.
    pub(in crate::metrics) fn close_at_valuation_date_beside(
        &self,
        figure: &[(&Row, Concept)],
    ) -> Result<Number, Reasons> {
        in_currency(self.crossing, figure, self.close_at_valuation_date())
    }

    /// The close at the end of `past`, a year the series found, beside
    /// `concept` read at it; or the currency rule's reasons and then the price
    /// read's. A metric reaches the crossing for it through this and in no
    /// other way.
    pub(in crate::metrics) fn close_at_the_end_of(
        &self,
        past: &Row,
        concept: Concept,
    ) -> Result<Number, Reasons> {
        let Period::Duration { end, .. } = past.period() else {
            unreachable!("a year is a duration")
        };
        in_currency(
            self.crossing,
            &[(past, concept)],
            close_at_past_period_end(self.crossing, end),
        )
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::analyze_store::{CoveredRange, Prices, Reason};
    use vfi_contracts::canonical_concepts::{Concept, Period, Resolution, Row, Rule, SetBy};
    use vfi_contracts::fetch_analyze::{self, Answer, Crossing, SplitFactor, Splits};

    use super::{
        SHARE_BASIS_DATE_NOT_A_DATE, close_at_past_period_end, close_at_valuation_date, currency,
        share_basis,
    };
    use crate::arithmetic::{INPUT_NOT_A_DECIMAL, Number};

    const E: &str = "2024-12-31";
    const T: &str = "2025-06-30";

    fn asked_and_traded(asked: &str, traded: &str, close: &str) -> Answer {
        Answer::Price {
            date_asked: asked.into(),
            trading_date: traded.into(),
            close: close.into(),
            retrieved_from: "https://example.invalid/prices".into(),
        }
    }

    fn traded(date: &str) -> Answer {
        asked_and_traded(date, date, "60")
    }

    fn absent(date: &str) -> Answer {
        Answer::Absence {
            date_asked: date.into(),
            reason: fetch_analyze::Reason::NoClose {},
        }
    }

    fn split(date: &str) -> SplitFactor {
        SplitFactor {
            date: date.into(),
            factor: "4.0".into(),
        }
    }

    fn listed(dates: &[&str]) -> Splits {
        Splits::Listed {
            factors: dates.iter().map(|date| split(date)).collect(),
        }
    }

    fn no_list() -> Splits {
        Splits::Absence {
            reason: fetch_analyze::Reason::NoKey {},
        }
    }

    fn crossing(valuation: Answer, earlier: Vec<Answer>, splits: Splits) -> Crossing {
        Crossing {
            cik: "0000000001".into(),
            ticker: "VFI".into(),
            at_valuation_date: valuation,
            at_earlier_dates: earlier,
            splits,
            close_currency: fetch_analyze::CloseCurrency::Stated {
                code: "USD".into(),
                retrieved_from: "https://example.invalid/tickers.zip".into(),
            },
        }
    }

    fn preset_with(splits: Splits) -> Crossing {
        crossing(traded(T), vec![traded(E)], splits)
    }

    fn preset() -> Crossing {
        preset_with(listed(&[]))
    }

    fn not_covered(from: &str, through: &str, end: &str, traded: &str) -> Result<(), Reason> {
        Err(Reason::not_covered(
            CoveredRange {
                from: from.into(),
                through: through.into(),
            },
            end.into(),
            traded.into(),
        ))
    }

    fn split_within(
        crossing: &Crossing,
        date: &str,
        end: &str,
        traded: &str,
    ) -> Result<(), Reason> {
        Err(
            Reason::split_within(crossing, &split(date), end.into(), traded.into())
                .expect("the split is one the list holds"),
        )
    }

    fn splits_absent(crossing: &Crossing) -> Result<(), Reason> {
        Err(Reason::splits_absent(crossing).expect("the split list is an absence"))
    }

    fn not_a_date() -> Result<(), Reason> {
        Err(Reason::declined(SHARE_BASIS_DATE_NOT_A_DATE.into()))
    }

    #[test]
    fn the_preset_crossing_passes() {
        assert_eq!(share_basis(&preset(), T, E), Ok(()));
    }

    #[test]
    fn an_absent_split_list_is_splits_absent() {
        let crossing = preset_with(no_list());
        assert_eq!(share_basis(&crossing, T, E), splits_absent(&crossing));
    }

    #[test]
    fn a_range_that_starts_after_the_period_end_is_not_covered() {
        let crossing = crossing(traded(T), vec![traded("2025-03-31")], listed(&[]));
        assert_eq!(
            share_basis(&crossing, T, E),
            not_covered("2025-03-31", T, E, T)
        );
    }

    #[test]
    fn a_split_inside_the_span_is_split_within() {
        let crossing = preset_with(listed(&["2025-03-14"]));
        assert_eq!(
            share_basis(&crossing, T, E),
            split_within(&crossing, "2025-03-14", E, T)
        );
    }

    #[test]
    fn a_split_dated_the_earlier_is_split_within() {
        let crossing = preset_with(listed(&[E]));
        assert_eq!(
            share_basis(&crossing, T, E),
            split_within(&crossing, E, E, T)
        );
    }

    #[test]
    fn a_split_the_day_before_the_earlier_passes() {
        assert_eq!(
            share_basis(&preset_with(listed(&["2024-12-30"])), T, E),
            Ok(())
        );
    }

    #[test]
    fn the_valuation_date_alone_is_a_one_day_range() {
        let crossing = crossing(traded(T), vec![], listed(&[]));
        assert_eq!(share_basis(&crossing, T, E), not_covered(T, T, E, T));
    }

    #[test]
    fn one_price_on_the_period_end_passes_until_a_split_is_dated_that_day() {
        let alone = crossing(traded(E), vec![], listed(&[]));
        assert_eq!(share_basis(&alone, E, E), Ok(()));

        let split_that_day = crossing(traded(E), vec![], listed(&[E]));
        assert_eq!(
            share_basis(&split_that_day, E, E),
            split_within(&split_that_day, E, E, E)
        );
    }

    #[test]
    fn a_period_end_after_every_price_is_not_covered() {
        let crossing = crossing(
            traded("2024-06-28"),
            vec![traded("2023-12-29")],
            listed(&[]),
        );
        assert_eq!(
            share_basis(&crossing, "2024-06-28", E),
            not_covered("2023-12-29", "2024-06-28", E, "2024-06-28")
        );
    }

    #[test]
    fn an_absence_widens_nothing() {
        let crossing = crossing(
            traded(T),
            vec![absent(E), traded("2025-03-31")],
            listed(&[]),
        );
        assert_eq!(
            share_basis(&crossing, T, E),
            not_covered("2025-03-31", T, E, T)
        );
    }

    #[test]
    fn each_date_outside_the_grammar_declines() {
        let paired = crossing(traded("2025-6-30"), vec![traded(E)], listed(&[]));
        assert_eq!(share_basis(&paired, "2025-6-30", E), not_a_date());

        let earlier = crossing(traded(T), vec![traded("20241231")], listed(&[]));
        assert_eq!(share_basis(&earlier, T, E), not_a_date());

        let split_date = preset_with(listed(&["2025-02-30"]));
        assert_eq!(share_basis(&split_date, T, E), not_a_date());

        assert_eq!(share_basis(&preset(), T, "2024-12-1"), not_a_date());
    }

    #[test]
    fn the_first_clause_reads_no_date() {
        let crossing = crossing(traded("2025-6-30"), vec![traded(E)], no_list());
        assert_eq!(
            share_basis(&crossing, "2025-6-30", E),
            splits_absent(&crossing)
        );
    }

    #[test]
    fn the_second_clause_comes_before_a_split_it_cannot_read() {
        let crossing = crossing(traded(T), vec![], listed(&["2025-02-30"]));
        assert_eq!(share_basis(&crossing, T, E), not_covered(T, T, E, T));
    }

    #[test]
    fn every_split_is_read_before_any_is_compared() {
        let crossing = preset_with(listed(&["2025-03-14", "2025-02-30"]));
        assert_eq!(share_basis(&crossing, T, E), not_a_date());
    }

    #[test]
    fn no_date_asked_is_read() {
        let valuation_asked = crossing(
            asked_and_traded("2025-6-30", T, "60"),
            vec![traded(E)],
            listed(&[]),
        );
        assert_eq!(share_basis(&valuation_asked, T, E), Ok(()));

        let earlier_asked = crossing(traded(T), vec![traded(E), absent("20241231")], listed(&[]));
        assert_eq!(share_basis(&earlier_asked, T, E), Ok(()));
    }

    #[test]
    fn the_earlier_answers_in_either_order_give_the_same_outcome() {
        let answers = [traded(E), traded("2025-03-31")];
        let reversed = [traded("2025-03-31"), traded(E)];
        for earlier in [answers, reversed] {
            let crossing = crossing(traded(T), earlier.to_vec(), listed(&[]));
            assert_eq!(share_basis(&crossing, T, E), Ok(()));
        }

        let answers = [traded("2025-03-31"), traded("2025-04-30")];
        let reversed = [traded("2025-04-30"), traded("2025-03-31")];
        for earlier in [answers, reversed] {
            let crossing = crossing(traded(T), earlier.to_vec(), listed(&[]));
            assert_eq!(
                share_basis(&crossing, T, E),
                not_covered("2025-03-31", T, E, T)
            );
        }
    }

    #[test]
    fn the_first_split_the_list_holds_is_named_in_each_order() {
        for dates in [["2025-01-15", "2025-03-14"], ["2025-03-14", "2025-01-15"]] {
            let crossing = preset_with(listed(&dates));
            assert_eq!(
                share_basis(&crossing, T, E),
                split_within(&crossing, dates[0], E, T)
            );
        }
    }

    #[test]
    fn no_crossing_is_not_asked() {
        assert_eq!(
            close_at_valuation_date(None, E),
            Err(Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked"))
        );
    }

    #[test]
    fn an_absence_at_the_valuation_date_is_answered_absent() {
        let crossing = crossing(absent(T), vec![traded(E)], listed(&[]));
        assert_eq!(
            close_at_valuation_date(Some(&crossing), E),
            Err(Reason::answered_absent(&crossing, T).expect("the answer is an absence"))
        );
    }

    #[test]
    fn the_preset_crossing_reads_the_close() {
        assert_eq!(
            close_at_valuation_date(Some(&preset()), E),
            Ok(Number::read("60").expect("60 is a decimal"))
        );
    }

    #[test]
    fn a_close_outside_the_grammar_declines() {
        let crossing = crossing(asked_and_traded(T, T, "1e2"), vec![traded(E)], listed(&[]));
        assert_eq!(
            close_at_valuation_date(Some(&crossing), E),
            Err(Reason::declined(INPUT_NOT_A_DECIMAL.into()))
        );
    }

    #[test]
    fn the_rule_comes_before_the_close_is_read() {
        let crossing = crossing(asked_and_traded(T, T, "1e2"), vec![traded(E)], no_list());
        assert_eq!(
            close_at_valuation_date(Some(&crossing), E),
            Err(Reason::splits_absent(&crossing).expect("the split list is an absence"))
        );
    }

    /// A past period end that was a Sunday, so its close traded the Friday
    /// before.
    const PAST: &str = "2023-12-31";

    const PAST_TRADED: &str = "2023-12-29";

    fn past_close(close: &str) -> Answer {
        asked_and_traded(PAST, PAST_TRADED, close)
    }

    /// The preset crossing beside `answer`, an earlier date's.
    fn preset_beside(answer: Answer, splits: Splits) -> Crossing {
        crossing(traded(T), vec![traded(E), answer], splits)
    }

    fn date_not_asked(crossing: &Crossing, date: &str) -> Result<Number, Reason> {
        Err(Reason::date_not_asked(crossing, date).expect("no answer is for the date"))
    }

    #[test]
    fn a_past_period_end_beside_no_crossing_is_not_asked() {
        assert_eq!(
            close_at_past_period_end(None, PAST),
            Err(Reason::not_asked(&Prices::NotAsked {}).expect("no price was asked"))
        );
    }

    #[test]
    fn a_past_period_ends_close_is_its_own_answers_and_no_other_dates() {
        let crossing = preset_beside(past_close("50"), listed(&[]));
        assert_eq!(
            close_at_past_period_end(Some(&crossing), PAST),
            Ok(Number::read("50").expect("50 is a decimal"))
        );
    }

    /// An answer asked a day near the period end, whose close is the one the
    /// period end's answer would carry, is not read for it.
    #[test]
    fn a_past_period_end_is_found_by_its_characters_and_by_no_nearness() {
        for asked in [PAST_TRADED, "2023-12-30", "2024-01-01", "20231231"] {
            let crossing = preset_beside(asked_and_traded(asked, PAST_TRADED, "50"), listed(&[]));
            assert_eq!(
                close_at_past_period_end(Some(&crossing), PAST),
                date_not_asked(&crossing, PAST),
                "{asked}"
            );
        }
    }

    #[test]
    fn a_date_a_close_traded_is_not_a_date_asked() {
        let crossing = preset_beside(past_close("50"), listed(&[]));
        assert_eq!(
            close_at_past_period_end(Some(&crossing), PAST_TRADED),
            date_not_asked(&crossing, PAST_TRADED)
        );
    }

    #[test]
    fn a_past_period_end_not_asked_and_one_answered_absent_each_come_before_the_rule() {
        let unasked = preset_with(no_list());
        assert_eq!(
            close_at_past_period_end(Some(&unasked), PAST),
            date_not_asked(&unasked, PAST)
        );

        let unanswered = preset_beside(absent(PAST), no_list());
        assert_eq!(
            close_at_past_period_end(Some(&unanswered), PAST),
            Err(Reason::answered_absent(&unanswered, PAST).expect("the answer is an absence"))
        );
    }

    /// The earlier of the two dates is the trading date here, so a split dated
    /// that day fails the rule and one dated the day before does not.
    #[test]
    fn the_rule_is_asked_of_a_past_period_end_and_its_own_trading_date_before_the_close_is_read() {
        let that_day = preset_beside(past_close("1e2"), listed(&[PAST_TRADED]));
        assert_eq!(
            close_at_past_period_end(Some(&that_day), PAST).map(|_| ()),
            split_within(&that_day, PAST_TRADED, PAST, PAST_TRADED)
        );

        let the_day_before = preset_beside(past_close("1e2"), listed(&["2023-12-28"]));
        assert_eq!(
            close_at_past_period_end(Some(&the_day_before), PAST),
            Err(Reason::declined(INPUT_NOT_A_DECIMAL.into()))
        );
    }

    #[test]
    fn a_past_period_end_that_is_the_valuation_date_reads_the_valuation_dates_answer() {
        let priced = crossing(asked_and_traded(E, E, "60"), vec![], listed(&[]));
        assert_eq!(
            close_at_past_period_end(Some(&priced), E),
            Ok(Number::read("60").expect("60 is a decimal"))
        );

        let unpriced = crossing(absent(E), vec![traded(PAST)], listed(&[]));
        assert_eq!(
            close_at_past_period_end(Some(&unpriced), E),
            Err(Reason::answered_absent(&unpriced, E).expect("the answer is an absence"))
        );
    }

    #[test]
    fn the_condition_is_named_as_the_record_names_it() {
        assert_eq!(SHARE_BASIS_DATE_NOT_A_DATE, "share_basis_date_not_a_date");
    }

    /// Every concept an invented amount set by assertion, which states no
    /// currency, so each one the rule asks about fails it.
    #[test]
    fn a_value_named_twice_gives_one_reason_and_a_count_is_never_asked_about() {
        let row = Row::at(
            Period::Instant { at: E.into() },
            std::array::from_fn(|_| Resolution::Value {
                amount: "7".into(),
                set_by: SetBy::Asserted {
                    rule: Rule {
                        registry: "1".into(),
                        id: "asserted".into(),
                    },
                    filing: "0000000001-25-000001".into(),
                },
            }),
        );
        let liabilities = Concept::TotalLiabilities;
        let shares = Concept::SharesOutstanding;
        assert_eq!(
            currency(
                &preset(),
                &[(&row, liabilities), (&row, shares), (&row, liabilities)]
            ),
            [Reason::currency_unstated(&row, liabilities).expect("the amount was asserted")]
        );
        assert_eq!(currency(&preset(), &[(&row, shares)]), []);
    }
}
