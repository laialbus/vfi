//! The closes' currency, read off Tiingo's ticker list once per call and
//! carried in each crossing, and a call that cannot have the list asking no
//! price at all.
//!
//! Every filer, ticker, row of the list, close and figure here is invented.
//! None is a row Tiingo publishes.

mod support;

use std::fs;

use support::*;
use vfi_analyze::Settings;
use vfi_contracts::analyze_store::{HandOver, Notes, Outcome, Prices};
use vfi_contracts::canonical_concepts::{History, Period};
use vfi_contracts::fetch_analyze::{Answer, CloseCurrency, Crossing, Unstated};
use vfi_fetch::{Transport, Unretrieved};
use vfi_valuation::{Priced, Unpriced, Valuation, value};

/// Invented, one ticker each.
const FILERS: [(u64, &str); 3] = [
    (9_000_001, "VFIA"),
    (9_000_002, "VFIB"),
    (9_000_003, "VFIC"),
];

/// Invented, and priced alone.
const CIK: u64 = 9_000_001;

const MAP: &str = "https://www.sec.gov/files/company_tickers.json";

fn histories() -> Vec<History> {
    FILERS
        .iter()
        .map(|(cik, _)| history(*cik, &[year_2029()]))
        .collect()
}

fn crossing(hand_over: &HandOver) -> &Crossing {
    let Prices::Asked { crossing } = hand_over.prices() else {
        panic!("a price was asked");
    };
    crossing
}

fn stated(code: &str) -> CloseCurrency {
    CloseCurrency::Stated {
        code: code.into(),
        retrieved_from: LIST.into(),
    }
}

const DISAGREE: CloseCurrency = CloseCurrency::Unstated {
    reason: Unstated::RowsDisagree {},
};

/// A call over every filer in [`FILERS`] whose list is asked for through
/// `list`, and which must send Tiingo nothing.
fn without_the_list(test: &str, list: impl Transport) -> Valuation {
    let (edgar, _) = edgar(&FILERS);
    let record = record_path(test);
    let request = listed_request(edgar, Forbidden, list, &[], &record);

    let valuation = value(histories(), &Settings::preset(), Some(request), never)
        .expect("the valuation date reads");

    let spent = fs::read(&record).unwrap_or_default();
    assert!(spent.is_empty(), "{test}: the record holds an entry");
    valuation
}

#[test]
fn a_list_that_cannot_be_had_asks_no_price_for_anyone() {
    let to_list = Sent::default();
    for (test, valuation) in [
        (
            "refused",
            without_the_list("list_refused", Answering::onto(&to_list, 404, Vec::new())),
        ),
        (
            "unreachable",
            without_the_list("list_unreached", Unreached(to_list.clone())),
        ),
        (
            "unreadable",
            without_the_list(
                "list_unreadable",
                Answering::onto(&to_list, 200, b"not an archive".to_vec()),
            ),
        ),
    ] {
        assert!(valuation.unwritten.is_empty(), "{test}");
        assert_eq!(valuation.filers.len(), FILERS.len(), "{test}");
        for (filer, history) in valuation.filers.into_iter().zip(histories()) {
            let (hand_over, price) = reached(filer);
            assert_eq!(hand_over, unpriced(history), "{test}");
            let Priced::NotAsked {
                reason: Unpriced::CurrenciesUnretrieved(why),
            } = price
            else {
                panic!("{test}: {price:?}");
            };
            assert_eq!(why.request().url(), LIST, "{test}");
            let matched = match test {
                "refused" => matches!(*why, Unretrieved::Refused { status: 404, .. }),
                "unreachable" => matches!(*why, Unretrieved::Unfetched { .. }),
                _ => matches!(*why, Unretrieved::Unreadable { .. }),
            };
            assert!(matched, "{test}: {why:?}");
        }
    }
    assert_eq!(urls(&to_list), [LIST, LIST, LIST]);
}

/// The list is asked for after EDGAR's map and before the first filer's
/// price, and once for every filer in the call.
#[test]
fn a_call_over_several_filers_asks_for_the_list_once() {
    let sent = Sent::default();
    let edgar = Answering::onto(&sent, 200, map(&FILERS));
    let tiingo = Answering::onto(&sent, 200, TIINGO.to_vec());
    let rows: Vec<String> = FILERS
        .iter()
        .map(|(_, ticker)| format!("{ticker},EXCH,Stock,USD,2000-01-03,2030-12-31"))
        .collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let list = Answering::onto(&sent, 200, ticker_list(&rows));
    let record = record_path("list_once");
    let request = listed_request(edgar, tiingo, list, &[], &record);

    let valuation = value(histories(), &Settings::preset(), Some(request), never)
        .expect("the valuation date reads");

    let sent = urls(&sent);
    assert_eq!(sent.len(), 2 + FILERS.len(), "{sent:?}");
    assert_eq!(sent[..2], [MAP, LIST]);
    for ((_, ticker), url) in FILERS.iter().zip(&sent[2..]) {
        assert!(url.contains(&format!("/{ticker}/")), "{url}");
    }
    for filer in valuation.filers {
        let (hand_over, _) = reached(filer);
        assert_eq!(crossing(&hand_over).close_currency, stated("USD"));
    }
}

#[test]
fn a_map_that_cannot_be_had_asks_for_no_list() {
    let (edgar, _) = Answering::with(503, Vec::new());
    let record = record_path("map_before_list");
    let request = listed_request(edgar, Forbidden, Forbidden, &[], &record);

    let valuation = value(histories(), &Settings::preset(), Some(request), never)
        .expect("the valuation date reads");

    for filer in valuation.filers {
        let (_, price) = reached(filer);
        assert!(
            matches!(
                price,
                Priced::NotAsked {
                    reason: Unpriced::MapUnretrieved(_)
                }
            ),
            "{price:?}"
        );
    }
}

/// The crossing one filer's call carries, its history ending at `periods`,
/// where Tiingo answers with `closes` and the list holds `rows`.
fn priced(test: &str, periods: &[Period], closes: &[u8], rows: &[&str]) -> HandOver {
    let (edgar, _) = edgar(&[(CIK, "VFIA")]);
    let (tiingo, to_tiingo) = Answering::with(200, closes.to_vec());
    let (list, _) = listing(rows);
    let record = record_path(test);
    let request = listed_request(edgar, tiingo, list, &[], &record);

    let valuation = value(
        vec![history(CIK, periods)],
        &Settings::preset(),
        Some(request),
        never,
    )
    .expect("the valuation date reads");

    assert_eq!(urls(&to_tiingo).len(), 1, "{test}: the price was asked");
    let (hand_over, _) = the_one(valuation);
    hand_over
}

/// One row, in dollars, which ended before the closes asked: where a ticker's
/// rows state one code, their dates are not read.
#[test]
fn one_dollar_row_that_ended_before_the_closes_states_dollars() {
    let hand_over = priced(
        "one_dollar_row",
        &[year_2029()],
        TIINGO,
        &["VFIA,EXCH,Stock,USD,1990-01-02,2029-06-29"],
    );

    assert_eq!(crossing(&hand_over).close_currency, stated("USD"));
    assert_eq!(
        outcome(&hand_over, &year_2029(), "price_to_earnings_per_share"),
        Outcome::Value {
            figure: "15".into(),
            notes: Notes::none(),
        }
    );
}

#[test]
fn a_ticker_with_no_row_is_still_priced_and_its_currency_is_unstated() {
    let hand_over = priced(
        "no_row",
        &[year_2029()],
        TIINGO,
        &["VFIR,EXCH,Stock,USD,1990-01-02,2030-12-31"],
    );

    let crossing = crossing(&hand_over);
    assert!(matches!(crossing.at_valuation_date, Answer::Price { .. }));
    assert_eq!(
        crossing.close_currency,
        CloseCurrency::Unstated {
            reason: Unstated::NoRow {}
        }
    );
}

/// An invented ticker reused: dollars once, then Australian dollars.
const REUSED: [&str; 2] = [
    "VFIA,EXCH,Stock,USD,2010-10-15,2017-09-18",
    "VFIA,EXCH,Stock,AUD,2026-05-04,2030-12-31",
];

/// Closes on each of `dates`, every one of 50 and no split.
fn closes(dates: &[&str]) -> Vec<u8> {
    let rows: Vec<String> = dates
        .iter()
        .map(|date| format!(r#"{{"date":"{date}T00:00:00.000Z","close":50,"splitFactor":1.0}}"#))
        .collect();
    format!("[{}]", rows.join(",")).into_bytes()
}

fn year_2015() -> Period {
    year("2015-01-01", "2015-12-31")
}

/// Each outcome of a ticker whose rows state two codes, as the list's reader
/// is tested for them, now carried in the crossing.
#[test]
fn a_ticker_with_two_codes_is_settled_only_by_the_closes_answered() {
    let both_in_one = priced("two_codes_cleared", &[year_2029()], TIINGO, &REUSED);
    assert_eq!(crossing(&both_in_one).close_currency, stated("AUD"));

    let one_in_each = priced(
        "two_codes_one_in_each",
        &[year_2015(), year_2029()],
        &closes(&["2015-12-31", "2029-12-31", "2030-01-02"]),
        &REUSED,
    );
    assert_eq!(crossing(&one_in_each).close_currency, DISAGREE);

    let inside_both = priced(
        "two_codes_inside_both",
        &[year_2029()],
        TIINGO,
        &[
            "VFIA,EXCH,Stock,USD,2010-01-04,2030-12-31",
            "VFIA,EXCH,Stock,HKD,2029-01-02,2030-12-31",
        ],
    );
    assert_eq!(crossing(&inside_both).close_currency, DISAGREE);

    let inside_none = priced(
        "two_codes_inside_none",
        &[year_2029()],
        TIINGO,
        &[
            "VFIA,EXCH,Stock,USD,2010-10-15,2017-09-18",
            "VFIA,EXCH,Stock,AUD,2026-05-04,2029-12-31",
        ],
    );
    assert_eq!(crossing(&inside_none).close_currency, DISAGREE);

    let no_close = priced("two_codes_no_close", &[year_2029()], b"[]", &REUSED);
    assert!(matches!(
        crossing(&no_close).at_valuation_date,
        Answer::Absence { .. }
    ));
    assert_eq!(crossing(&no_close).close_currency, DISAGREE);
}
