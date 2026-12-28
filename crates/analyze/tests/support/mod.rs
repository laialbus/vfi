//! A figure built the way normalize emits one, for the cases that set a price
//! beside it and for those whose metric joins amounts in one currency.
//!
//! Normalize emits a figure as `read`, naming on each source tag the currency
//! its fact's unit key names where the concept is measured in currency, and
//! none on a count of shares. An `asserted` figure names no currency at all.
//! These cases state every figure in US dollars, the currency of the closes they
//! put it beside, so a rule comparing the two, or comparing a figure with
//! another, meets figures like those normalize emits.

use vfi_contracts::canonical_concepts::{
    Concept, Period, Resolution, Row, Rule, SetBy, SourceTag, Unit,
};
use vfi_contracts::fetch_analyze::CloseCurrency;

/// The currency every figure here is stated in.
const CURRENCY: &str = "USD";

/// The closes' currency every crossing here carries: [`CURRENCY`], as an
/// invented ticker list states it.
#[allow(
    dead_code,
    reason = "a case that sets no price beside a figure asks for no close"
)]
pub fn close_currency() -> CloseCurrency {
    CloseCurrency::Stated {
        code: CURRENCY.into(),
        retrieved_from: "https://example.invalid/tickers.zip".into(),
    }
}

/// `amount`, read from one fact stated in [`CURRENCY`].
pub fn read(amount: &str) -> Resolution {
    Resolution::Value {
        amount: amount.into(),
        set_by: SetBy::Read {
            source_tags: vec![SourceTag {
                taxonomy: "us-gaap".into(),
                tag: "WrittenForTheCase".into(),
                currency: Some(CURRENCY.into()),
            }],
            filing: "0000320193-25-000079".into(),
            rule: Rule {
                registry: "1".into(),
                id: "read".into(),
            },
            kept_beside: Vec::new(),
        },
    }
}

/// [`Row::at`], with each read count of shares naming no currency, as
/// normalize emits one.
pub fn row_at(period: Period, stated: [Resolution; Concept::ALL.len()]) -> Row {
    let mut concepts = Concept::ALL.iter();
    Row::at(
        period,
        stated.map(|state| {
            let concept = concepts.next().expect("one state per concept");
            in_its_unit(*concept, state)
        }),
    )
}

fn in_its_unit(concept: Concept, stated: Resolution) -> Resolution {
    match stated {
        Resolution::Value {
            amount,
            set_by:
                SetBy::Read {
                    source_tags,
                    filing,
                    rule,
                    kept_beside,
                },
        } if concept.definition().unit == Unit::Shares => Resolution::Value {
            amount,
            set_by: SetBy::Read {
                source_tags: source_tags
                    .into_iter()
                    .map(|tag| SourceTag {
                        currency: None,
                        ..tag
                    })
                    .collect(),
                filing,
                rule,
                kept_beside,
            },
        },
        other => other,
    }
}
