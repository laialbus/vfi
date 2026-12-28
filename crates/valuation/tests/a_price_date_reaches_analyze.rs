//! The test `docs/adr/how-a-price-date-reaches-analyze.md` leaves to the crate
//! that asks for prices and calls analyze: "An invented answer goes through
//! the provider and analyze and gives a figure."
//!
//! The filer, its ticker `VFIA`, its map, its earnings and Tiingo's answer are
//! all invented.

mod support;

use support::*;
use vfi_analyze::Settings;
use vfi_contracts::analyze_store::{Notes, Outcome, Prices};
use vfi_contracts::fetch_analyze::Answer;
use vfi_valuation::{Priced, value};

/// Invented.
const CIK: u64 = 9_000_001;

const URL: &str =
    "https://api.tiingo.com/tiingo/daily/VFIA/prices?startDate=2029-12-24&endDate=2030-01-02";

/// The year's diluted earnings per share are 4 and the close Tiingo dates
/// `2030-01-02T00:00:00.000Z` is 60, so price/earnings is 60 ÷ 4 = 15.
#[test]
fn an_invented_answer_goes_through_the_provider_and_analyze_and_gives_a_figure() {
    let (edgar, to_edgar) = edgar(&[(CIK, "VFIA")]);
    let (tiingo, to_tiingo) = tiingo();
    let record = record_path("an_invented_answer_gives_a_figure");
    let request = request(edgar, tiingo, &[], &record);

    let valuation = value(
        vec![history(CIK, &[year_2029()])],
        &Settings::preset(),
        Some(request),
        never,
    )
    .expect("the valuation date reads");
    assert!(valuation.unwritten.is_empty());
    let (hand_over, price) = the_one(valuation);

    assert_eq!(
        urls(&to_edgar),
        ["https://www.sec.gov/files/company_tickers.json"]
    );
    assert_eq!(urls(&to_tiingo), [URL]);
    assert!(
        matches!(price, Priced::Asked { chosen_among: None }),
        "{price:?}"
    );

    let Prices::Asked { crossing } = hand_over.prices() else {
        panic!("a price was asked");
    };
    assert_eq!(&*crossing.cik, "0009000001");
    assert_eq!(&*crossing.ticker, "VFIA");
    assert_eq!(
        crossing.at_valuation_date,
        Answer::Price {
            date_asked: "2030-01-02".into(),
            trading_date: "2030-01-02".into(),
            close: "60".into(),
            retrieved_from: URL.into(),
        }
    );
    assert_eq!(
        outcome(&hand_over, &year_2029(), "price_to_earnings_per_share"),
        Outcome::Value {
            figure: "15".into(),
            notes: Notes::none(),
        }
    );
}
