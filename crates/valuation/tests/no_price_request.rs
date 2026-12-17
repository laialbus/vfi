//! A call with no price request, such as screening: nothing is sent, no
//! record is opened, and each hand-over is the one analyze gives the same
//! history with no crossing.
//!
//! The filers and their histories are invented.

mod support;

use support::*;
use vfi_analyze::Settings;
use vfi_valuation::{PriceRequest, Priced, Valued, value};

/// Invented.
const FILERS: [u64; 2] = [9_000_001, 9_000_002];

/// The transports a request would carry are ones that fail the test when
/// handed anything. With no request there is none to hand, so the record's
/// path stays unmade.
type NoRequest = PriceRequest<Forbidden, Forbidden, Time, Time, Forbidden>;

#[test]
fn nothing_is_sent_no_record_is_opened_and_analyze_answers_as_with_no_crossing() {
    let record = record_path("no_price_request");
    let histories: Vec<_> = FILERS
        .iter()
        .map(|cik| history(*cik, &[year_2029()]))
        .collect();

    let valuation = value(
        histories.clone(),
        &Settings::preset(),
        None::<NoRequest>,
        never,
    )
    .expect("with no request there is no date to refuse");

    assert!(!exists(&record));
    assert!(valuation.unwritten.is_empty());
    assert_eq!(valuation.filers.len(), histories.len());
    for (filer, history) in valuation.filers.into_iter().zip(histories) {
        let Valued::Reached { hand_over, price } = filer else {
            panic!("nothing stopped the call");
        };
        assert!(matches!(price, Priced::NotRequested), "{price:?}");
        assert_eq!(hand_over, unpriced(history));
    }
}
