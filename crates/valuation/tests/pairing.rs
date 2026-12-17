//! Each way the pairing of a filer with a ticker fails: the reason comes back
//! beside analyze's hand-over with no crossing, and nothing is sent to Tiingo.
//!
//! Every filer, ticker and map here is invented.

mod support;

use support::*;
use vfi_analyze::Settings;
use vfi_contracts::analyze_store::Prices;
use vfi_fetch::price::Unaskable;
use vfi_fetch::{Cik, Ticker};
use vfi_valuation::{Priced, Unpriced, value};

/// Invented, as is every other filer here.
const CIK: u64 = 9_000_001;
const OTHER: u64 = 9_000_002;

/// The one filer's reason, from a map of `rows` with `chosen` as the user's
/// choices, through a Tiingo that fails the test if it is sent anything.
fn reason(test: &str, rows: &[(u64, &str)], chosen: &[(u64, &str)]) -> Unpriced {
    let (edgar, to_edgar) = edgar(rows);
    let record = record_path(test);
    let request = request(edgar, Forbidden, chosen, &record);
    let history = history(CIK, &[year_2029()]);

    let valuation = value(
        vec![history.clone()],
        &Settings::preset(),
        Some(request),
        never,
    )
    .expect("the valuation date reads");
    let (hand_over, price) = the_one(valuation);

    assert_eq!(urls(&to_edgar).len(), 1, "the map is read once");
    assert_eq!(hand_over.prices(), &Prices::NotAsked {});
    assert_eq!(hand_over, unpriced(history));
    match price {
        Priced::NotAsked { reason } => reason,
        other => panic!("no price was asked, and the call says {other:?}"),
    }
}

fn tickers(symbols: &[&str]) -> Vec<Ticker> {
    symbols.iter().map(|symbol| Ticker::new(symbol)).collect()
}

#[test]
fn a_filer_the_map_lists_no_ticker_for_is_no_ticker() {
    let reason = reason("no_ticker", &[(OTHER, "VFIB")], &[]);
    assert!(matches!(reason, Unpriced::NoTicker), "{reason:?}");
}

/// The map's order is not the alphabet's here, so a list in the alphabet's
/// order would fail.
#[test]
fn several_tickers_with_no_choice_are_named_all_in_the_maps_order() {
    let rows = [(CIK, "VFIC"), (OTHER, "VFIB"), (CIK, "VFIA"), (CIK, "VFID")];
    let reason = reason("several_tickers", &rows, &[]);
    let Unpriced::SeveralTickers { listed } = reason else {
        panic!("{reason:?}");
    };
    assert_eq!(listed, tickers(&["VFIC", "VFIA", "VFID"]));
}

#[test]
fn a_chosen_ticker_the_map_lists_for_another_filer_is_not_listed() {
    let rows = [(CIK, "VFIA"), (CIK, "VFIC"), (OTHER, "VFIB")];
    let reason = reason("chosen_for_another", &rows, &[(CIK, "VFIB")]);
    let Unpriced::TickerNotListed { chosen, listed } = reason else {
        panic!("{reason:?}");
    };
    assert_eq!(chosen, Ticker::new("VFIB"));
    assert_eq!(listed, tickers(&["VFIA", "VFIC"]));
}

#[test]
fn a_chosen_ticker_the_map_lists_for_no_filer_is_not_listed() {
    let reason = reason("chosen_for_none", &[(CIK, "VFIA")], &[(CIK, "VFIZ")]);
    let Unpriced::TickerNotListed { chosen, listed } = reason else {
        panic!("{reason:?}");
    };
    assert_eq!(chosen, Ticker::new("VFIZ"));
    assert_eq!(listed, tickers(&["VFIA"]));
}

#[test]
fn a_ticker_that_also_names_another_filer_is_shared_chosen_or_not() {
    let rows = [(OTHER, "VFIA"), (CIK, "VFIA")];
    for (test, chosen) in [
        ("shared_unchosen", &[][..]),
        ("shared_chosen", &[(CIK, "VFIA")]),
    ] {
        let reason = reason(test, &rows, chosen);
        let Unpriced::TickerShared { ticker, filers } = reason else {
            panic!("{test}: {reason:?}");
        };
        assert_eq!(ticker, Ticker::new("VFIA"), "{test}");
        assert_eq!(filers, [Cik::new(OTHER)], "{test}");
    }
}

/// An empty symbol is one the ask refuses, wherever it was listed.
#[test]
fn a_ticker_the_ask_refuses_is_unaskable() {
    let reason = reason("unaskable", &[(CIK, "")], &[]);
    let Unpriced::Unaskable(unaskable) = reason else {
        panic!("{reason:?}");
    };
    assert_eq!(
        unaskable,
        Unaskable::NotATicker {
            ticker: Ticker::new("")
        }
    );
}

#[test]
fn a_map_edgar_refuses_asks_no_price_for_any_filer() {
    let (edgar, to_edgar) = Answering::with(503, Vec::new());
    let record = record_path("map_unretrieved");
    let request = request(edgar, Forbidden, &[], &record);
    let histories = vec![history(CIK, &[year_2029()]), history(OTHER, &[year_2029()])];

    let valuation = value(histories.clone(), &Settings::preset(), Some(request), never)
        .expect("the valuation date reads");

    assert_eq!(urls(&to_edgar).len(), 1);
    for (filer, history) in valuation.filers.into_iter().zip(histories) {
        let (hand_over, price) = reached(filer);
        assert_eq!(hand_over, unpriced(history));
        let Priced::NotAsked {
            reason: Unpriced::MapUnretrieved(unretrieved),
        } = price
        else {
            panic!("{price:?}");
        };
        assert!(
            matches!(
                *unretrieved,
                vfi_fetch::Unretrieved::Refused { status: 503, .. }
            ),
            "{unretrieved:?}"
        );
    }
}
