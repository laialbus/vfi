//! The premises a store's filers are held under, as
//! `vfi_corpus::premises_held` gives them: invented hand-overs written
//! through `Writes` to a store in a temporary directory, and a ranking asked
//! under each set it gives.
//!
//! Every company, figure, setting and date here is invented.

mod support;

use std::num::NonZeroU32;

use vfi_analyze::rank::{Better, Criterion, Order, Ranking, Request};
use vfi_contracts::analyze_store::{
    HandOver, Metric, Notes, Outcome, Premises, Prices, Results, Setting,
};
use vfi_contracts::canonical_concepts::{History, Period};
use vfi_corpus::{premises_held, rank_stored};
use vfi_store::{LocalStore, Reads, Writes};

use support::*;

const RETURN_ON_ASSETS: &str = "return_on_assets";
const AS_OF: &str = "2026-12-17";
const YEAR: (&str, &str) = ("2025-01-01", "2025-12-31");

fn setting(name: &str, value: &str) -> Setting {
    Setting {
        name: name.into(),
        value: value.into(),
    }
}

fn under(method_version: u32, settings: Vec<Setting>) -> Premises {
    Premises::under(
        NonZeroU32::new(method_version).expect("a positive version"),
        settings,
    )
    .expect("each name once")
}

/// One invented set, its settings in the order of their names, as store
/// hands a filer's.
fn first() -> Premises {
    under(
        1,
        vec![
            setting("dividend_growth_years", "5"),
            setting("graham_aaa_bond_yield", "0.05"),
        ],
    )
}

/// The same settings under the next method version.
fn later_method() -> Premises {
    under(2, first().settings().to_vec())
}

/// The first method version under another value of one setting.
fn other_setting() -> Premises {
    under(
        1,
        vec![
            setting("dividend_growth_years", "7"),
            setting("graham_aaa_bond_yield", "0.05"),
        ],
    )
}

/// The ten digits of the `at`th company.
fn cik(at: u64) -> String {
    digits(9_999_999_900 + at)
}

fn store(test: &str) -> LocalStore {
    LocalStore::create(&scratch(test).join("store")).expect("a store can be made")
}

/// Writes the `at`th company under `premises`, holding one year's return on
/// assets.
fn write(store: &mut LocalStore, at: u64, premises: Premises, figure: &str) {
    let year = Period::Duration {
        start: YEAR.0.into(),
        end: YEAR.1.into(),
    };
    let results = Results::at(
        year,
        vec![Metric {
            name: RETURN_ON_ASSETS.into(),
            outcome: Outcome::Value {
                figure: figure.into(),
                notes: Notes::none(),
            },
        }],
    )
    .expect("one metric");
    let handover = HandOver::of(
        History::of(cik(at).into(), Vec::new()),
        Prices::NotAsked {},
        premises,
        vec![results],
    )
    .expect("one filer, one period");
    store
        .write(&handover, &format!("pass {at} at 2026-12-01T09:00:00Z"))
        .expect("the filer is written");
}

/// The companies a ranking by return on assets scores under `premises`.
fn scored_under(store: &LocalStore, premises: Premises) -> Vec<String> {
    let request = Request {
        as_of: AS_OF.into(),
        premises,
        screen: Vec::new(),
        ranking: Some(Ranking {
            criteria: vec![Criterion {
                metric: RETURN_ON_ASSETS.into(),
                better: Better::Higher,
                weight: "1".into(),
            }],
            valuation_date: None,
        }),
    };
    let answer = rank_stored(store, &request).expect("the request is ranked");
    let mut scored: Vec<String> = match answer.order {
        Order::Scored(scored) => scored
            .into_iter()
            .map(|scored| scored.company.cik.into())
            .collect(),
        other => panic!("not a ranking's order: {other:?}"),
    };
    scored.sort();
    scored
}

#[test]
fn a_store_that_holds_no_filer_gives_no_premises() {
    let store = store("premises_none");

    assert_eq!(premises_held(&store).expect("store reads"), Vec::new());
}

#[test]
fn a_set_many_filers_are_held_under_is_given_once() {
    let mut store = store("premises_once");
    for at in 1..=4 {
        write(&mut store, at, first(), "0.05");
    }

    assert_eq!(premises_held(&store).expect("store reads"), vec![first()]);
}

#[test]
fn each_set_is_given_in_the_order_of_the_first_filer_held_under_it_by_cik() {
    let mut store = store("premises_order");
    // Written last to first, so that the order given is not the order written.
    write(&mut store, 5, first(), "0.05");
    write(&mut store, 4, other_setting(), "0.04");
    write(&mut store, 3, later_method(), "0.03");
    write(&mut store, 2, other_setting(), "0.02");
    write(&mut store, 1, later_method(), "0.01");

    assert_eq!(
        premises_held(&store).expect("store reads"),
        vec![later_method(), other_setting(), first()]
    );
}

#[test]
fn settings_written_in_another_order_are_the_same_set() {
    let mut store = store("premises_any_order");
    let turned = under(1, first().settings().iter().rev().cloned().collect());
    assert_ne!(turned, first());
    write(&mut store, 1, first(), "0.05");
    write(&mut store, 2, turned, "0.04");

    assert_eq!(premises_held(&store).expect("store reads"), vec![first()]);
}

#[test]
fn every_set_given_is_one_a_filer_is_held_under_and_none_is_left_out() {
    let mut store = store("premises_held");
    write(&mut store, 1, first(), "0.05");
    write(&mut store, 2, later_method(), "0.04");
    write(&mut store, 3, first(), "0.03");

    let given = premises_held(&store).expect("store reads");
    let held = store.held().expect("store reads");

    for premises in &given {
        assert!(held.iter().any(|held| held.premises() == premises));
    }
    for held in &held {
        assert!(given.contains(held.premises()), "{}", held.cik());
    }
}

#[test]
fn a_ranking_under_a_set_given_reads_the_filers_held_under_it_and_no_other() {
    let mut store = store("premises_ranked");
    write(&mut store, 1, first(), "0.05");
    write(&mut store, 2, later_method(), "0.04");
    write(&mut store, 3, first(), "0.03");
    write(&mut store, 4, later_method(), "0.02");
    write(&mut store, 5, first(), "0.01");

    let given = premises_held(&store).expect("store reads");

    assert_eq!(given, vec![first(), later_method()]);
    assert_eq!(
        scored_under(&store, given[0].clone()),
        vec![cik(1), cik(3), cik(5)]
    );
    assert_eq!(scored_under(&store, given[1].clone()), vec![cik(2), cik(4)]);
}
