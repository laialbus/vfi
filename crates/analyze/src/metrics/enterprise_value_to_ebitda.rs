//! EV/EBITDA: enterprise value, averaged over the instants a year opens and
//! closes at, over EBITDA for the year, operating income plus depreciation
//! and amortisation. Its form, its year, its five conditions and how its
//! absence composes are `docs/adr/enterprise-value-and-its-multiples.md`'s,
//! under the method version.
//!
//! It is stated over a year, as
//! `docs/adr/which-duration-precedes-a-duration.md` defines one, so at a
//! duration that is not one it gives the year test's one reason and makes no
//! read. At a year it reads the count, the two debts, cash and short-term
//! investments, each at the opening instant and then the closing instant,
//! then operating income and then depreciation and amortisation at the year,
//! and the close through the one price read, E being the year's end, which is
//! the date of the closing instant: the share-basis rule is asked once and not
//! per figure. Every read is made and none stops another: the reads' reasons,
//! if any, come first in input order, and the price read's follows. Every
//! year's multiple is that year's EBITDA and balances against the one close.
//! It reads no setting and no `preferred_equity`.
//!
//! The numerator is formed in [`super::enterprise_value`], at each of the two
//! instants and before the mean, so it is the mean of the two terms. The
//! denominator is formed in [`super::ebitda`], where the form of EBITDA as
//! EBIT plus depreciation and amortisation is cited, the chapter's pages 49
//! and 50. Neither addition is written here.
//!
//! Source: Damodaran, A., *Investment Valuation*, 2nd ed., John Wiley and
//! Sons, 2002, chapter 18, "Earnings Multiples", read from the author's own
//! copy of the chapter,
//! <https://pages.stern.nyu.edu/~adamodar/pdfiles/valn2ed/ch18.pdf>, 59 pages
//! whose printed numbers match their positions, 198,889 bytes, sha256
//! `a864e654892586e6d0ab936c5c0777cfd7fe1a23c4b8e9bd81dffc89e1652e28`.
//!
//! The form is the chapter's own. Page 46: "Unlike the earnings multiples
//! discussed so far in this chapter, the enterprise value to EBITDA multiple
//! is a firm value multiple." And: "The enterprise value to EBITDA multiple
//! relates the total market value of the firm, net of cash, to the earnings
//! before interest, taxes and depreciation of the firm." The equation beneath
//! it is set as an object whose words the extraction prints one to a line:
//! `Market`, `Value`, `of`, `Equity`, `+`, `Market`, `Value`, `of`, `-Debt`,
//! `Cash`, over `EBITDA`. How the numerator is read from it is
//! [`super::enterprise_value`]'s to say.
//!
//! Cash netted, on the same page: "Since the interest income from the cash is
//! not counted as part of the EBITDA, not netting out the cash will result in
//! an overstatement of the true value to EBITDA multiple." v2's
//! `operating_income` excludes interest and investment income, so the EBITDA
//! formed from it does not count that income either.
//!
//! Leverage, which the equity multiples carry and this one removes. Page 46:
//! "this multiple can be compared far more easily across firms with different
//! financial leverage".
//!
//! The year. Page 47: "LatinWorks is a private firm with an EBITDA of $120
//! million on capital invested of $250 million in the current year". Page 51:
//! "The firm is in stable growth and its operating income is expected to grow
//! 5% a year in perpetuity." Page 55, of the dataset: "multiples and
//! fundamentals by industry group in the United States for the most recent
//! year". A quarter's EBITDA under the same enterprise value would give about
//! four times a year's multiple with nothing to mark it.
//!
//! Beside it: Damodaran, A., *Valuation Approaches and Metrics: A Survey of
//! the Theory and Evidence*, Stern School of Business, New York University,
//! November 2006,
//! <https://pages.stern.nyu.edu/~adamodar/pdfiles/papers/valuesurvey.pdf>, 77
//! pages, 1,602,127 bytes, sha256
//! `9bb7f22c1a7a6b10e37421e126ff0c07b062425fe0b1f23d409516c3386897eb`. The
//! sentence that opens at the foot of page 59, "When buying a business,", and
//! runs on at the head of page 60: "as opposed to just the equity in the
//! business, it is common to examine the value of the firm as a multiple of
//! the operating income or the earnings before interest, taxes, depreciation
//! and amortization (EBITDA)."
//!
//! What no source fixes, and the record decides. A zero EBITDA as a
//! condition. An enterprise value of zero or below as a condition. And every
//! balance averaged, where
//! `docs/adr/which-other-period-a-metric-reads.md`'s rule reaches it as
//! written, "Every other metric that pairs a flow with a balance reads the
//! average": the averaged term is the value of the firm at no date, and where
//! the count or net debt rose over the year it is understated, so the
//! multiple reads low, which flatters. What the record decides of the term
//! itself is [`super::enterprise_value`]'s to say.
//!
//! The rule is asked with E at the year's end and does not see the opening
//! count: a split dated after the opening instant and before E passes it,
//! and the average then mixes two share bases in the equity part of the
//! term. The record leaves that open, and the averaging beside it, each to a
//! superseding record of its own.
//!
//! What no check can see: v2 reads `depreciation_and_amortization` from the
//! cash flow statement's reconciliation where the income statement does not
//! present it. A charge in that line that `operating_income` never bore is
//! added back all the same, EBITDA is then overstated, and the multiple reads
//! low.
//!
//! By kind: `operating_income` applies to `operating` and `reit` filers
//! alone, so a `bank`, an `insurer` and an `investment_company` are absent
//! with `input_not_applicable` for it. A `reit`'s `short_term_investments`
//! contribute nothing, so securities it holds outside cash are not netted.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::capital::NOTHING_WHERE_NOT_APPLICABLE;
use super::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
use super::ebitda::{ZERO_EBITDA, ebitda};
use super::enterprise_value::{NON_POSITIVE_ENTERPRISE_VALUE, enterprise_value};
use super::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
use super::reading::price::{SHARE_BASIS_DATE_NOT_A_DATE, beside_the_close};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::reading::{Reading, read_at, reads_with_nothing};
use super::{Computing, Derivation, Entry, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::words::{Part, Sentence};

/// EBITDA over the year is below zero. The one rule
/// `docs/adr/market-capitalisation-and-the-equity-multiples.md` settled for a
/// negative denominator decides it: "A multiple is the price paid for a unit
/// of what the denominator measures. Over a negative denominator it is a
/// price for no unit, and its sign is the denominator's, not the price's."
///
/// Beside it, page 46 of the chapter cited above: "there are far fewer firms
/// with negative EBITDA than there are firms with negative earnings per share
/// and thus fewer firms are lost from the analysis." A firm with negative
/// EBITDA is lost from the analysis, and a lost firm is an absent one and not
/// a negative multiple. The cost: every year whose operating loss exceeds its
/// depreciation and amortisation is absent.
const NEGATIVE_EBITDA: &str = "negative_ebitda";

pub(super) const NEGATIVE_EBITDA_SAID: Sentence = Sentence {
    name: NEGATIVE_EBITDA,
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

pub(super) const ENTERPRISE_VALUE_TO_EBITDA: Derivation = Derivation {
    entry: Entry {
        name: "enterprise_value_to_ebitda",
        meaning: "Enterprise value over operating income plus depreciation and amortisation for \
                  the year. Enterprise value is the average, at the instants the year opens and \
                  closes at, of market capitalisation, the unadjusted close at the valuation \
                  date times common shares outstanding, plus net debt, short-term and long-term \
                  debt less cash and equivalents and short-term investments; the preferred claim \
                  and non-controlling interests are not counted.",
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::Multiple,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[
            Concept::SharesOutstanding,
            Concept::ShortTermDebt,
            Concept::LongTermDebt,
            Concept::CashAndEquivalents,
            Concept::ShortTermInvestments,
            Concept::OperatingIncome,
            Concept::DepreciationAndAmortization,
        ],
        conditions: &[
            NON_POSITIVE_CLOSE,
            NON_POSITIVE_SHARES_OUTSTANDING,
            NON_POSITIVE_ENTERPRISE_VALUE,
            ZERO_EBITDA,
            NEGATIVE_EBITDA,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            SHARE_BASIS_DATE_NOT_A_DATE,
        ],
    },
    readings: &[
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        None,
        None,
    ],
    derived: enterprise_value_to_ebitda,
};

/// The year test, so that a year's price is the only one read, then the
/// reads and the price read side by side, then the market capitalisation
/// term's two conditions where the term is formed, then the averaged
/// enterprise value's one, then EBITDA's two, then the one division.
fn enterprise_value_to_ebitda(computing: &Computing) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let (
        [
            shares_outstanding,
            short_term_debt,
            long_term_debt,
            cash_and_equivalents,
            short_term_investments,
            operating_income,
            depreciation_and_amortization,
        ],
        close,
    ) = beside_the_close(
        reads_with_nothing(
            computing,
            &ENTERPRISE_VALUE_TO_EBITDA,
            NOTHING_WHERE_NOT_APPLICABLE,
        ),
        computing.close_at_valuation_date_beside(&read_at(computing, &ENTERPRISE_VALUE_TO_EBITDA)),
    )?;
    let enterprise_value = enterprise_value(
        &close,
        &shares_outstanding,
        &short_term_debt,
        &long_term_debt,
        &cash_and_equivalents,
        &short_term_investments,
    )?
    .mean();
    if enterprise_value.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_ENTERPRISE_VALUE));
    }
    let ebitda = ebitda(
        &operating_income.mean(),
        &depreciation_and_amortization.mean(),
    );
    match ebitda.sign() {
        Ordering::Equal => Err(declined(ZERO_EBITDA)),
        Ordering::Less => Err(declined(NEGATIVE_EBITDA)),
        Ordering::Greater => Ok(enterprise_value
            .divided(&ebitda)
            .expect("EBITDA is above zero")),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::{ENTERPRISE_VALUE_TO_EBITDA, NEGATIVE_EBITDA};
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::date::START_NOT_A_DATE;
    use crate::metrics::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
    use crate::metrics::ebitda::ZERO_EBITDA;
    use crate::metrics::enterprise_value::NON_POSITIVE_ENTERPRISE_VALUE;
    use crate::metrics::enterprise_value_to_ebit::ENTERPRISE_VALUE_TO_EBIT;
    use crate::metrics::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
    use crate::metrics::reading::Reading;
    use crate::metrics::reading::price::SHARE_BASIS_DATE_NOT_A_DATE;
    use crate::metrics::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
    use crate::metrics::{DERIVATIONS, Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &ENTERPRISE_VALUE_TO_EBITDA.entry;
        assert_eq!(entry.name, "enterprise_value_to_ebitda");
        assert_eq!(
            entry.meaning,
            "Enterprise value over operating income plus depreciation and amortisation for the \
             year. Enterprise value is the average, at the instants the year opens and closes \
             at, of market capitalisation, the unadjusted close at the valuation date times \
             common shares outstanding, plus net debt, short-term and long-term debt less cash \
             and equivalents and short-term investments; the preferred claim and non-controlling \
             interests are not counted."
        );
        assert_eq!(entry.unit, Unit::Multiple);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [
                Concept::SharesOutstanding,
                Concept::ShortTermDebt,
                Concept::LongTermDebt,
                Concept::CashAndEquivalents,
                Concept::ShortTermInvestments,
                Concept::OperatingIncome,
                Concept::DepreciationAndAmortization
            ]
        );
        assert_eq!(
            ENTERPRISE_VALUE_TO_EBITDA.readings,
            [
                Some(Reading::Averaged),
                Some(Reading::Averaged),
                Some(Reading::Averaged),
                Some(Reading::Averaged),
                Some(Reading::Averaged),
                None,
                None
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "non_positive_close",
                "non_positive_shares_outstanding",
                "non_positive_enterprise_value",
                "zero_ebitda",
                "negative_ebitda",
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "share_basis_date_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    #[test]
    fn each_condition_it_reaches_is_listed_by_its_one_constant() {
        assert_eq!(
            ENTERPRISE_VALUE_TO_EBITDA.entry.conditions,
            [
                NON_POSITIVE_CLOSE,
                NON_POSITIVE_SHARES_OUTSTANDING,
                NON_POSITIVE_ENTERPRISE_VALUE,
                ZERO_EBITDA,
                NEGATIVE_EBITDA,
                START_NOT_A_DATE,
                END_NOT_A_DATE,
                NOT_A_YEAR,
                OVERLAPS_ANOTHER_YEAR,
                SHARE_BASIS_DATE_NOT_A_DATE,
            ]
        );
    }

    #[test]
    fn it_lists_neither_condition_on_operating_income_alone() {
        for condition in ENTERPRISE_VALUE_TO_EBITDA.entry.declined() {
            assert!(!condition.contains("operating_income"), "{condition}");
        }
    }

    #[test]
    fn it_does_not_read_the_preferred_claim() {
        assert!(
            !ENTERPRISE_VALUE_TO_EBITDA
                .entry
                .inputs
                .contains(&Concept::PreferredEquity)
        );
    }

    #[test]
    fn its_meaning_differs_from_the_other_multiples_in_its_first_sentence_alone() {
        let [this, other] = [
            ENTERPRISE_VALUE_TO_EBITDA.entry.meaning,
            ENTERPRISE_VALUE_TO_EBIT.entry.meaning,
        ]
        .map(|meaning| {
            meaning
                .split_once(". ")
                .expect("a meaning of two sentences")
        });
        assert_ne!(this.0, other.0);
        assert_eq!(this.1, other.1);
    }

    #[test]
    fn its_name_says_neither_common_nor_per_share() {
        let name = ENTERPRISE_VALUE_TO_EBITDA.entry.name;
        assert!(!name.contains("common"));
        assert!(!name.contains("per_share"));
    }

    #[test]
    fn the_hand_over_carries_the_entrys_name_once() {
        let named = DERIVATIONS
            .iter()
            .filter(|derivation| derivation.entry.name == ENTERPRISE_VALUE_TO_EBITDA.entry.name)
            .count();
        assert_eq!(named, 1);
    }
}
