//! The stop check, called between one filer and the next: the filers it cuts
//! off come back as not reached, holding their histories, and nothing is sent
//! for them.
//!
//! The filers, their tickers and Tiingo's answer are invented.

mod support;

use std::cell::Cell;

use support::*;
use vfi_analyze::Settings;
use vfi_contracts::canonical_concepts::History;
use vfi_valuation::{Priced, Valued, value};

/// Invented, one ticker each.
const FILERS: [(u64, &str); 3] = [
    (9_000_001, "VFIA"),
    (9_000_002, "VFIB"),
    (9_000_003, "VFIC"),
];

fn histories() -> Vec<History> {
    FILERS
        .iter()
        .map(|(cik, _)| history(*cik, &[year_2029()]))
        .collect()
}

#[test]
fn filers_after_the_check_says_stop_are_not_reached_and_nothing_is_asked_for_them() {
    let (edgar, _) = edgar(&FILERS);
    let (tiingo, to_tiingo) = tiingo();
    let record = record_path("stopped");
    let request = request(edgar, tiingo, &[], &record);
    let checks = Cell::new(0);
    let stop = || {
        checks.set(checks.get() + 1);
        true
    };

    let valuation = value(histories(), &Settings::preset(), Some(request), stop)
        .expect("the valuation date reads");

    assert_eq!(checks.get(), 1, "it is not called again once it said stop");
    let sent = urls(&to_tiingo);
    assert_eq!(sent.len(), 1);
    assert!(sent[0].contains("/VFIA/"), "{sent:?}");

    let mut filers = valuation.filers.into_iter();
    let (_, price) = reached(filers.next().expect("the first filer comes back"));
    assert!(matches!(price, Priced::Asked { .. }), "{price:?}");
    let cut_off: Vec<History> = filers
        .map(|filer| match filer {
            Valued::NotReached { history } => history,
            Valued::Reached { .. } => panic!("the check said stop before this filer"),
        })
        .collect();
    assert_eq!(cut_off, histories()[1..]);
}

#[test]
fn a_check_that_never_says_stop_is_called_between_each_two_filers_and_never_before_the_first() {
    let checks = Cell::new(0);
    let stop = || {
        checks.set(checks.get() + 1);
        false
    };

    let valuation = value(
        histories(),
        &Settings::preset(),
        None::<vfi_valuation::PriceRequest<Forbidden, Forbidden, Time, Time, Forbidden>>,
        stop,
    )
    .expect("with no request there is no date to refuse");

    assert_eq!(checks.get(), FILERS.len() - 1);
    assert!(
        valuation
            .filers
            .iter()
            .all(|filer| matches!(filer, Valued::Reached { .. }))
    );
}
