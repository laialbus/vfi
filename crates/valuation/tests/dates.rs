//! Which dates are asked: the valuation date, which is refused before anything
//! is sent if it does not read, and every period end that reads and is not
//! after it.
//!
//! The filer, its periods and Tiingo's answer are invented.

mod support;

use support::*;
use vfi_analyze::Settings;
use vfi_contracts::analyze_store::{Outcome, Prices, Reason};
use vfi_contracts::canonical_concepts::{History, Period};
use vfi_valuation::{Unvalued, value};

/// Invented.
const CIK: u64 = 9_000_001;

/// A metric that reads the close at each past year's own end.
const METRIC: &str = "relative_dividend_yield_per_share";

#[test]
fn ends_after_the_valuation_date_or_that_do_not_read_are_not_asked() {
    let after = year("2030-01-01", "2030-12-31");
    let later = year("2031-01-01", "2031-12-31");
    let unread = Period::Instant {
        at: "2029-13-31".into(),
    };
    let history = History::of(
        filer(CIK).into(),
        vec![
            row(year_2029()),
            row(after),
            row(later.clone()),
            unknown_row(unread),
        ],
    );
    let (edgar, _) = edgar(&[(CIK, "VFIA")]);
    let (tiingo, to_tiingo) = tiingo();
    let record = record_path("ends_not_asked");
    let request = request(edgar, tiingo, &[], &record);

    let valuation = value(vec![history], &Settings::preset(), Some(request), never)
        .expect("the valuation date reads");
    let (hand_over, _) = the_one(valuation);

    assert_eq!(urls(&to_tiingo).len(), 1);
    let Prices::Asked { crossing } = hand_over.prices() else {
        panic!("a price was asked");
    };
    let earlier: Vec<&str> = crossing
        .at_earlier_dates
        .iter()
        .map(|answer| answer.date_asked())
        .collect();
    assert_eq!(earlier, ["2029-12-31"]);

    for end in ["2030-12-31", "2031-12-31", "2029-13-31"] {
        assert!(Reason::date_not_asked(crossing, end).is_some(), "{end}");
    }

    // At 2031 the year before is 2030, whose close is read at its own end.
    let not_asked = Reason::date_not_asked(crossing, "2030-12-31").expect("the end was not asked");
    let Outcome::Absent { reasons } = outcome(&hand_over, &later, METRIC) else {
        panic!("the metric has no figure where a close it reads was not asked");
    };
    assert!(
        reasons.each().any(|reason| *reason == not_asked),
        "{reasons:?}"
    );
}

#[test]
fn a_valuation_date_that_does_not_read_is_refused_before_anything_is_sent() {
    let record = record_path("valuation_date_unread");
    let mut request = request(Forbidden, Forbidden, &[], &record);
    request.valuation_date = "2030-02-30".into();

    let refused = value(
        vec![history(CIK, &[year_2029()])],
        &Settings::preset(),
        Some(request),
        never,
    );

    assert!(
        matches!(&refused, Err(Unvalued::NotADate { written }) if &**written == "2030-02-30"),
        "{refused:?}"
    );
    assert!(!exists(&record));
}
