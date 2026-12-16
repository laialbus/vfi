//! A choice among the tickers the map lists for one filer is taken as given:
//! the chosen one is asked and recorded, and the others are named beside it.
//!
//! The map listing `JPM` and `JPM-PC` for one filer borrows the record's
//! example and is invented, as is the filer's key, its history and Tiingo's
//! answer. Nothing here is JPMorgan's.

mod support;

use support::*;
use vfi_analyze::Settings;
use vfi_contracts::analyze_store::Prices;
use vfi_fetch::Ticker;
use vfi_valuation::{Priced, value};

/// Invented.
const CIK: u64 = 9_000_001;

/// What a call with `chosen` asks Tiingo for, the ticker its crossing records,
/// and the note beside it.
fn chosen(test: &str, rows: &[(u64, &str)], chosen: &str) -> (Vec<String>, String, Priced) {
    let (edgar, _) = edgar(rows);
    let (tiingo, to_tiingo) = tiingo();
    let record = record_path(test);
    let request = request(edgar, tiingo, &[(CIK, chosen)], &record);

    let valuation = value(
        vec![history(CIK, &[year_2029()])],
        &Settings::preset(),
        Some(request),
        never,
    )
    .expect("the valuation date reads");
    let (hand_over, price) = the_one(valuation);
    let Prices::Asked { crossing } = hand_over.prices() else {
        panic!("a price was asked");
    };
    (urls(&to_tiingo), crossing.ticker.to_string(), price)
}

fn among(price: Priced) -> Option<Vec<Ticker>> {
    match price {
        Priced::Asked { chosen_among } => chosen_among,
        other => panic!("a price was asked, and the call says {other:?}"),
    }
}

#[test]
fn either_of_two_is_asked_as_chosen_and_the_other_is_named_beside_it() {
    let rows = [(CIK, "JPM"), (CIK, "JPM-PC")];
    for (test, asked, other) in [
        ("chose_jpm_pc", "JPM-PC", "JPM"),
        ("chose_jpm", "JPM", "JPM-PC"),
    ] {
        let (sent, ticker, price) = chosen(test, &rows, asked);

        assert_eq!(sent.len(), 1, "{test}");
        assert!(
            sent[0].starts_with(&format!(
                "https://api.tiingo.com/tiingo/daily/{asked}/prices?"
            )),
            "{test}: {sent:?}"
        );
        assert_eq!(ticker, asked, "{test}");
        assert_eq!(among(price), Some(vec![Ticker::new(other)]), "{test}");
    }
}

#[test]
fn a_filers_one_ticker_chosen_carries_no_note() {
    let (sent, ticker, price) = chosen("chose_the_only_one", &[(CIK, "JPM")], "JPM");

    assert_eq!(sent.len(), 1);
    assert_eq!(ticker, "JPM");
    assert_eq!(among(price), None);
}
