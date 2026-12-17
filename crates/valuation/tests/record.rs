//! A spent record that cannot be opened: no price is asked for any filer in
//! the call, nothing is sent to either source, and the reason names the path.
//!
//! The filers and the line in the record are invented.

mod support;

use support::*;
use vfi_analyze::Settings;
use vfi_fetch::price::spent::Unkept;
use vfi_valuation::{Priced, Unpriced, value};

/// Invented.
const FILERS: [u64; 2] = [9_000_001, 9_000_002];

#[test]
fn an_unreadable_record_asks_no_price_for_any_filer_and_names_its_path() {
    let record = unreadable_record("record_unread");
    let request = request(Forbidden, Forbidden, &[], &record);
    let histories: Vec<_> = FILERS
        .iter()
        .map(|cik| history(*cik, &[year_2029()]))
        .collect();

    let valuation = value(histories.clone(), &Settings::preset(), Some(request), never)
        .expect("the valuation date reads");

    assert!(valuation.unwritten.is_empty());
    assert_eq!(valuation.filers.len(), histories.len());
    for (filer, history) in valuation.filers.into_iter().zip(histories) {
        let (hand_over, price) = reached(filer);
        assert_eq!(hand_over, unpriced(history));
        let Priced::NotAsked {
            reason: Unpriced::RecordUnread(unkept),
        } = price
        else {
            panic!("{price:?}");
        };
        let Unkept::Unread { path, at, .. } = &*unkept else {
            panic!("{unkept:?}");
        };
        assert_eq!(path, &record);
        assert_eq!(*at, 0);
    }
}
