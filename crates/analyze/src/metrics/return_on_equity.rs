//! Return on equity, in its total form: net income over a duration as a
//! fraction of the average of shareholders' equity at the instants the
//! duration opens and closes at.
//!
//! Net income is a flow `canonical-concepts` v2 states at a duration, and
//! shareholders' equity a balance it states at an instant; both apply to every
//! kind of filer. So the metric is stated at the duration, reads net income at
//! its row, and reads shareholders' equity averaged, which
//! `docs/adr/which-other-period-a-metric-reads.md` fixes for return on equity
//! in its table. Both are read as v2 carries them: the equity with the
//! preferred claim included, and the income before any deduction for
//! preferred dividends. The common form waits on the record that forms common
//! equity, `docs/adr/common-shareholder-forms.md`. A net loss is a value that
//! gives a negative figure over a positive average equity. Below zero the
//! average is a condition, beside the one at zero, which
//! `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`
//! decides.
//!
//! Source: Robinson, T. R., Henry, E., Pirie, W. L., and Broihahn, M. A.,
//! *International Financial Statement Analysis*, 3rd ed., CFA Institute
//! Investment Series, Wiley, 2015, the chapter "Financial Analysis
//! Techniques", not read from the workspace. Beside it, the CFA Institute's
//! own definition, which the list's preface makes the one to use where
//! definitions differ: *CFA Program Level II Financial Ratio List*,
//! <https://www.cfainstitute.org/sites/default/files/-/media/documents/support/programs/cfa/cfa_program_level_ii_financial_ratio_list.pdf>,
//! item 21, "Return on equity = Net income ÷ Average shareholders' equity".
//!
//! Its one group, every amount it reads, each balance at both instants, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::{Computing, Derivation, Entry, Reading, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::words::{Part, Sentence};

/// The average of shareholders' equity at the instants a duration opens and
/// closes at is zero, and no ratio to zero is defined.
const ZERO_AVERAGE_SHAREHOLDERS_EQUITY: &str = "zero_average_shareholders_equity";

pub(super) const ZERO_AVERAGE_SHAREHOLDERS_EQUITY_SAID: Sentence = Sentence {
    name: ZERO_AVERAGE_SHAREHOLDERS_EQUITY,
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

/// The average of shareholders' equity at the instants a duration opens and
/// closes at is below zero. A return over it is profit for no unit of the
/// owners' claim, and its sign is the equity's and not the profit's, so a loss
/// would read as a gain.
const NEGATIVE_AVERAGE_SHAREHOLDERS_EQUITY: &str = "negative_average_shareholders_equity";

pub(super) const NEGATIVE_AVERAGE_SHAREHOLDERS_EQUITY_SAID: Sentence = Sentence {
    name: NEGATIVE_AVERAGE_SHAREHOLDERS_EQUITY,
    carries: &[],
    said: Part::NotYetWritten,
    account: Some(Part::NotYetWritten),
};

pub(super) const RETURN_ON_EQUITY: Derivation = Derivation {
    entry: Entry {
        name: "return_on_equity",
        meaning: "Net income over the duration, divided by the average of shareholders' \
                  equity, preferred claim included, at the instants it opens and closes at: \
                  the profit the business earned for each unit of its owners' claim while \
                  earning it.",
        plain_name: Part::NotYetWritten,
        measures: Part::NotYetWritten,
        high: Part::NotYetWritten,
        low: Part::NotYetWritten,
        misleads: Part::NotYetWritten,
        source: Part::NotYetWritten,
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::NetIncome, Concept::ShareholdersEquity],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            ZERO_AVERAGE_SHAREHOLDERS_EQUITY,
            NEGATIVE_AVERAGE_SHAREHOLDERS_EQUITY,
            START_NOT_A_DATE,
        ],
    },
    readings: &[None, Some(Reading::Averaged)],
    derived: return_on_equity,
};

fn return_on_equity(computing: &Computing) -> Result<Number, Reasons> {
    let [net_income, average_shareholders_equity] = read(computing, &RETURN_ON_EQUITY)?;
    in_one_currency(&[&read_at(computing, &RETURN_ON_EQUITY)])?;
    match average_shareholders_equity.sign() {
        Ordering::Equal => Err(declined(ZERO_AVERAGE_SHAREHOLDERS_EQUITY)),
        Ordering::Less => Err(declined(NEGATIVE_AVERAGE_SHAREHOLDERS_EQUITY)),
        Ordering::Greater => Ok(net_income
            .divided(&average_shareholders_equity)
            .expect("the average is above zero")),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::RETURN_ON_EQUITY;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &RETURN_ON_EQUITY.entry;
        assert_eq!(entry.name, "return_on_equity");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [Concept::NetIncome, Concept::ShareholdersEquity]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_average_shareholders_equity",
                "negative_average_shareholders_equity",
                "start_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
