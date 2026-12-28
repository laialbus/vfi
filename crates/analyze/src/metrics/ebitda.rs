//! EBITDA, formed once, here: operating income plus depreciation and
//! amortisation. Every metric that reads it reads it from this module, and
//! none writes the addition itself: `enterprise_value_to_ebitda`. What it is,
//! and which metrics read it, is
//! `docs/adr/enterprise-value-and-its-multiples.md`'s, under the method
//! version.
//!
//! It is no metric of the method and is handed over nowhere: it has no
//! catalogue entry, and no name crosses `analyze-store` for it. It is
//! formed at the duration its reader computes at, and no year test is made
//! here. Its reader makes both reads, and the term's reasons are theirs: no
//! outcome says the term was absent.

use crate::arithmetic::Number;
use crate::words::{Part, Sentence};

/// EBITDA over the year is zero, and no ratio to zero is defined. Every
/// metric over EBITDA is undefined under this one condition.
pub(super) const ZERO_EBITDA: &str = "zero_ebitda";

pub(super) const ZERO_EBITDA_SAID: Sentence = Sentence {
    name: ZERO_EBITDA,
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

/// EBITDA: operating income plus depreciation and amortisation, over one
/// duration. It gives a number with its sign and asks no condition: a
/// negative EBITDA is a value of the term. Neither input contributes nothing
/// where it is absent, so an `Unknown` depreciation and amortisation leaves no
/// EBITDA to form, and is never read as zero.
///
/// Source: Damodaran, A., *Investment Valuation*, 2nd ed., John Wiley and
/// Sons, 2002, chapter 18, "Earnings Multiples", read from the author's own
/// copy of the chapter,
/// <https://pages.stern.nyu.edu/~adamodar/pdfiles/valn2ed/ch18.pdf>, 59 pages
/// whose printed numbers match their positions, 198,889 bytes, sha256
/// `a864e654892586e6d0ab936c5c0777cfd7fe1a23c4b8e9bd81dffc89e1652e28`. Page
/// 49 writes the free cash flow to the firm from "FCFF = EBIT (1-t)", and page
/// 50, the next line of the same derivation, opens "= (EBITDA – DA) (1-t)", so
/// EBITDA is EBIT plus depreciation and amortisation. EBIT is v2's
/// `operating_income`, "profit from the ordinary business after all operating
/// costs and before interest and tax".
///
/// What no check can see: v2 reads `depreciation_and_amortization` from the
/// cash flow statement's reconciliation where the income statement does not
/// present it. A charge in that line that `operating_income` never bore is
/// added back all the same, EBITDA is then overstated, and a multiple of it
/// reads low.
pub(super) fn ebitda(operating_income: &Number, depreciation_and_amortization: &Number) -> Number {
    operating_income.plus(depreciation_and_amortization)
}

#[cfg(test)]
mod tests {
    use vfi_contracts::analyze_store::{Reason, Reasons};
    use vfi_contracts::canonical_concepts::{
        Attempt, Attempted, Attempts, Concept, Period, Resolution, Row, Rule, SetBy,
    };

    use super::{ZERO_EBITDA, ebitda};
    use crate::metrics::reading::{Computing, read};
    use crate::metrics::{DERIVATIONS, Derivation, Entry, Shape, Unit};
    use crate::settings::Settings;
    use crate::words::Part;

    /// EBITDA as a reader forms it at one duration, its two inputs in the
    /// record's order.
    const EBITDA: Derivation = Derivation {
        entry: Entry {
            name: "ebitda",
            meaning: "Operating income plus depreciation and amortisation for the period.",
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
                Concept::OperatingIncome,
                Concept::DepreciationAndAmortization,
            ],
            conditions: &[],
        },
        readings: &[None, None],
        derived: |computing| {
            let [operating_income, depreciation_and_amortization] = read(computing, &EBITDA)?;
            Ok(ebitda(&operating_income, &depreciation_and_amortization))
        },
    };

    fn value(amount: &str) -> Resolution {
        Resolution::Value {
            amount: amount.into(),
            set_by: SetBy::Asserted {
                rule: Rule {
                    registry: "1".into(),
                    id: "asserted".into(),
                },
                filing: "0000320193-25-000079".into(),
            },
        }
    }

    /// A row over a year where operating income and depreciation and
    /// amortisation state what is given, and every other concept states `1`.
    fn row(operating_income: Resolution, depreciation_and_amortization: Resolution) -> Row {
        Row::at(
            Period::Duration {
                start: "2024-01-01".into(),
                end: "2024-12-31".into(),
            },
            std::array::from_fn(|at| match Concept::ALL[at] {
                Concept::OperatingIncome => operating_income.clone(),
                Concept::DepreciationAndAmortization => depreciation_and_amortization.clone(),
                _ => value("1"),
            }),
        )
    }

    fn formed(row: &Row) -> Result<Box<str>, Reasons> {
        let history = std::slice::from_ref(row);
        (EBITDA.derived)(&Computing::at(row, history, None, &Settings::preset()))
            .map(|number| number.written())
    }

    #[test]
    fn ebitda_is_operating_income_plus_depreciation_and_amortisation_with_its_sign() {
        for (operating_income, sum) in [
            ("800", "1000"),
            ("0", "200"),
            ("-100", "100"),
            ("-200", "0"),
            ("-800", "-600"),
        ] {
            assert_eq!(
                formed(&row(value(operating_income), value("200"))),
                Ok(sum.into()),
                "{operating_income} plus 200"
            );
        }
    }

    #[test]
    fn an_unknown_depreciation_and_amortisation_is_never_read_as_zero() {
        let unknown = Resolution::Unknown {
            attempted: Attempts::in_filings(
                Attempted::in_filing("0000320193-25-000079".into(), Attempt::that_ran(Vec::new())),
                Vec::new(),
            ),
        };
        let at = row(value("800"), unknown);
        let reason = Reason::input_unknown(&at, Concept::DepreciationAndAmortization)
            .expect("depreciation and amortisation is Unknown at the row");
        assert_eq!(formed(&at), Err(Reasons::of(reason, Vec::new())));
    }

    #[test]
    fn the_condition_is_named_as_the_record_names_it() {
        assert_eq!(ZERO_EBITDA, "zero_ebitda");
    }

    #[test]
    fn no_entry_is_named_for_ebitda_and_one_multiple_holds_its_characters() {
        let holding: Vec<&str> = DERIVATIONS
            .iter()
            .map(|derivation| derivation.entry.name)
            .filter(|name| name.contains("ebitda"))
            .collect();
        assert_eq!(holding, ["enterprise_value_to_ebitda"]);
    }
}
