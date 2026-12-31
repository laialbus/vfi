//! The one-currency rule, stated once: a metric that reads no price stands
//! only where each group of amounts it joins is in one currency. The rule,
//! what joins, and where a metric asks it are
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the method
//! version:
//!
//! > A metric's figure stands only where each group of amounts it joins is in
//! > one currency. A **group** is the smallest set of amounts that must share a
//! > currency for the figure to come out the same at every exchange rate. A group
//! > is in one currency where one code holds every non-zero `Value` in it. A code
//! > holds a `Value` that was read where each of its source tags carries that
//! > code, character for character. Where a group is not in one currency, the
//! > metric is absent: `declined`, with `not_in_one_currency`.
//!
//! Each metric names its own groups, as rows and concepts, and asks once every
//! read gave a number, after the year test where it has one, and before any
//! other `declined` condition. No code is named here and none is listed: the
//! only comparison is equality of the characters two source tags carry.
//!
//! The same rule says which code holds a group, for a drawing of a figure per
//! share over the years, as
//! `docs/adr/which-currency-a-series-over-years-is-drawn-in.md` decides.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::{Concept, Resolution, Row, SetBy, Unit};

use super::super::declined;
use crate::arithmetic::Number;
use crate::terms::Term;
use crate::words::{Part, Piece, Sentence};

/// The `declined` condition of a metric that reads no price, where a group of
/// amounts it joins is not in one currency.
pub(in crate::metrics) const NOT_IN_ONE_CURRENCY: &str = "not_in_one_currency";

pub(in crate::metrics) const NOT_IN_ONE_CURRENCY_SAID: Sentence = Sentence {
    name: NOT_IN_ONE_CURRENCY,
    carries: &[],
    // The rule and "In plain words" of
    // `docs/adr/figures-in-two-currencies-without-a-price.md`.
    said: Part::Written(&[
        Piece::Said(
            "The tool cannot show that the amounts this figure puts together are all in one ",
        ),
        Piece::Term {
            words: "currency",
            of: Term::Currency,
        },
        Piece::Said("."),
    ]),
    account: Some(Part::Written(&[
        Piece::Said("Putting two "),
        Piece::Term {
            words: "currencies",
            of: Term::Currency,
        },
        Piece::Said(
            " together, as if they were the same money, gives a wrong answer that can look \
             right. A company may have changed the currency it reports in, and this figure may \
             read years from both sides of the change. An amount typed into the tool by hand \
             also states no currency. The tool does not convert. That would need an ",
        ),
        Piece::Term {
            words: "exchange rate",
            of: Term::ExchangeRate,
        },
        Piece::Said(" for each date, from a source the tool does not have."),
    ])),
};

/// Nothing where each of `groups` is in one currency, each group the rows and
/// concepts of the amounts a metric joins in it; otherwise the one reason,
/// `declined` with `NOT_IN_ONE_CURRENCY`, however many groups fail.
pub(in crate::metrics) fn in_one_currency(groups: &[&[(&Row, Concept)]]) -> Result<(), Reasons> {
    if groups.iter().all(|group| one_code_holds(group)) {
        Ok(())
    } else {
        Err(declined(NOT_IN_ONE_CURRENCY))
    }
}

/// The one code that holds every `Value` of `group` that is asked about; or
/// none, where no one code does and where nothing is asked about.
pub(in crate::metrics) fn code_of<'row>(group: &[(&'row Row, Concept)]) -> Option<&'row str> {
    match held(group) {
        Held::By(code) => Some(code),
        Held::NothingAsked | Held::ByNone => None,
    }
}

fn one_code_holds(group: &[(&Row, Concept)]) -> bool {
    match held(group) {
        Held::NothingAsked | Held::By(_) => true,
        Held::ByNone => false,
    }
}

/// What the rule finds of a group.
enum Held<'row> {
    /// No `Value` of it is asked about, so it is the same in any currency.
    NothingAsked,
    By(&'row str),
    ByNone,
}

/// Which code holds every `Value` of `group` that is asked about: one whose
/// concept is measured in currency or currency per share and whose amount is
/// a number other than zero.
///
/// A zero is the same amount in every currency, a figure in another state is
/// no `Value`, and an amount outside the reader's grammar already gives
/// `INPUT_NOT_A_DECIMAL` where it is read, so none of these is asked about. A
/// `Value` set by assertion states no code, and one read from source tags of
/// two codes is held by none, so either fails its group.
fn held<'row>(group: &[(&'row Row, Concept)]) -> Held<'row> {
    let codes = group
        .iter()
        .filter_map(|(row, concept)| asked(row, *concept))
        .map(codes)
        .collect::<Option<Vec<Vec<&str>>>>();
    let Some(codes) = codes else {
        return Held::ByNone;
    };
    let mut every = codes.into_iter().flatten();
    match every.next() {
        None => Held::NothingAsked,
        Some(first) if every.all(|code| code == first) => Held::By(first),
        Some(_) => Held::ByNone,
    }
}

/// The code each source tag of a `Value` set as `set_by` carries, in tag
/// order; or none where it was not read or a tag carries no code.
fn codes(set_by: &SetBy) -> Option<Vec<&str>> {
    match set_by {
        SetBy::Read { source_tags, .. } => source_tags
            .iter()
            .map(|tag| tag.currency.as_deref())
            .collect(),
        SetBy::Asserted { .. } | SetBy::Silence { .. } => None,
    }
}

/// How `concept` at `row` was set, where the rule asks about it.
fn asked(row: &Row, concept: Concept) -> Option<&SetBy> {
    if !matches!(
        concept.definition().unit,
        Unit::Currency | Unit::CurrencyPerShare
    ) {
        return None;
    }
    match row.of(concept) {
        Resolution::Value { amount, set_by } => Number::read(amount)
            .is_some_and(|amount| amount.sign() != Ordering::Equal)
            .then_some(set_by),
        Resolution::NotApplicable { .. } | Resolution::Unknown { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::analyze_store::{Reason, Reasons};
    use vfi_contracts::canonical_concepts::{
        Attempt, Attempted, Attempts, Concept, Period, Resolution, Row, Rule, SetBy, Silence,
        SourceTag,
    };

    use super::{NOT_IN_ONE_CURRENCY, in_one_currency};

    const DIVIDENDS: Concept = Concept::DividendsDeclaredPerShare;

    const SHARES: Concept = Concept::SharesOutstanding;

    /// An invented amount read from one source tag per code `codes` names, a
    /// tag carrying none where a code is `None`.
    fn read(amount: &str, codes: &[Option<&str>]) -> Resolution {
        Resolution::Value {
            amount: amount.into(),
            set_by: SetBy::Read {
                source_tags: codes
                    .iter()
                    .map(|code| SourceTag {
                        taxonomy: "us-gaap".into(),
                        tag: "WrittenForTheCase".into(),
                        currency: code.map(Into::into),
                    })
                    .collect(),
                filing: "0000000001-25-000001".into(),
                rule: Rule {
                    registry: "1".into(),
                    id: "read".into(),
                },
                kept_beside: Vec::new(),
            },
        }
    }

    fn asserted(amount: &str) -> Resolution {
        Resolution::Value {
            amount: amount.into(),
            set_by: SetBy::Asserted {
                rule: Rule {
                    registry: "1".into(),
                    id: "asserted".into(),
                },
                filing: "0000000001-25-000001".into(),
            },
        }
    }

    fn silence_zero() -> Resolution {
        Resolution::Value {
            amount: "0".into(),
            set_by: SetBy::Silence {
                reading: Silence::Zero,
                registry: "1".into(),
            },
        }
    }

    fn unknown() -> Resolution {
        Resolution::Unknown {
            attempted: Attempts::in_filings(
                Attempted::in_filing("0000000001-25-000001".into(), Attempt::that_ran(Vec::new())),
                Vec::new(),
            ),
        }
    }

    /// A row at the year `at` where every concept is `state`.
    fn row(at: u16, state: &Resolution) -> Row {
        Row::at(
            Period::Duration {
                start: format!("{at}-01-01").into(),
                end: format!("{at}-12-31").into(),
            },
            std::array::from_fn(|_| state.clone()),
        )
    }

    /// The dividends of `rows`, as one group.
    fn dividends(rows: &[Row]) -> Result<(), Reasons> {
        let group: Vec<(&Row, Concept)> = rows.iter().map(|row| (row, DIVIDENDS)).collect();
        in_one_currency(&[&group])
    }

    fn not_in_one_currency() -> Result<(), Reasons> {
        Err(Reasons::of(
            Reason::declined(NOT_IN_ONE_CURRENCY.into()),
            Vec::new(),
        ))
    }

    #[test]
    fn the_condition_is_named_as_the_record_names_it() {
        assert_eq!(NOT_IN_ONE_CURRENCY, "not_in_one_currency");
    }

    #[test]
    fn a_group_read_in_one_code_passes_in_any_code() {
        for code in ["CAD", "USD"] {
            let rows = [
                row(2023, &read("1", &[Some(code)])),
                row(2024, &read("2", &[Some(code)])),
            ];
            assert_eq!(dividends(&rows), Ok(()), "{code}");
        }
    }

    #[test]
    fn a_group_read_in_two_codes_fails() {
        let rows = [
            row(2023, &read("1", &[Some("CAD")])),
            row(2024, &read("2", &[Some("USD")])),
        ];
        assert_eq!(dividends(&rows), not_in_one_currency());
    }

    #[test]
    fn codes_are_compared_character_for_character() {
        let rows = [
            row(2023, &read("1", &[Some("USD")])),
            row(2024, &read("2", &[Some("usd")])),
        ];
        assert_eq!(dividends(&rows), not_in_one_currency());
    }

    #[test]
    fn one_value_read_from_tags_of_two_codes_is_held_by_no_code() {
        let two = read("1", &[Some("USD"), Some("CAD")]);
        assert_eq!(dividends(&[row(2024, &two)]), not_in_one_currency());
        let both_usd = read("1", &[Some("USD"), Some("USD")]);
        assert_eq!(dividends(&[row(2024, &both_usd)]), Ok(()));
    }

    #[test]
    fn a_tag_that_carries_no_code_fails() {
        assert_eq!(
            dividends(&[row(2024, &read("1", &[None]))]),
            not_in_one_currency()
        );
    }

    #[test]
    fn a_zero_passes_however_it_was_set_and_in_whatever_code() {
        for zero in [silence_zero(), asserted("0"), read("0.00", &[Some("CAD")])] {
            let rows = [row(2023, &zero), row(2024, &read("2", &[Some("USD")]))];
            assert_eq!(dividends(&rows), Ok(()), "{zero:?}");
        }
    }

    #[test]
    fn an_asserted_amount_other_than_zero_fails() {
        assert_eq!(
            dividends(&[row(2024, &asserted("1"))]),
            not_in_one_currency()
        );
    }

    #[test]
    fn a_figure_that_is_no_value_or_no_decimal_is_not_asked_about() {
        for state in [unknown(), asserted("1e0")] {
            let rows = [row(2023, &state), row(2024, &read("2", &[Some("USD")]))];
            assert_eq!(dividends(&rows), Ok(()), "{state:?}");
        }
    }

    #[test]
    fn a_count_of_shares_is_never_asked_about() {
        let count = row(2024, &asserted("10"));
        assert_eq!(in_one_currency(&[&[(&count, SHARES)]]), Ok(()));
        let dividend = row(2024, &read("1", &[Some("USD")]));
        assert_eq!(
            in_one_currency(&[&[(&dividend, DIVIDENDS), (&count, SHARES)]]),
            Ok(())
        );
    }

    #[test]
    fn each_group_is_asked_alone_and_any_failing_gives_one_reason() {
        let cad = row(2023, &read("1", &[Some("CAD")]));
        let usd = row(2024, &read("2", &[Some("USD")]));
        assert_eq!(
            in_one_currency(&[&[(&cad, DIVIDENDS)], &[(&usd, DIVIDENDS)]]),
            Ok(())
        );
        let mixed: &[(&Row, Concept)] = &[(&cad, DIVIDENDS), (&usd, DIVIDENDS)];
        assert_eq!(in_one_currency(&[mixed, mixed]), not_in_one_currency());
        assert_eq!(in_one_currency(&[]), Ok(()));
    }
}
