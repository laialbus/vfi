//! What a caller of analyze is given to read for each line of a statement,
//! each unit and each shape of period, and for the three conditions under
//! which a figure would be divided by zero, held through the catalogue alone.
//!
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`. Every date here
//! is invented.

use std::collections::BTreeSet;

use vfi_analyze::catalogue;
use vfi_analyze::catalogue::{Place, Run, Shape, Told, Words};

const FIRST_DAY: &str = "2031-04-01";
const LAST_DAY: &str = "2032-03-31";

/// The three conditions, each with the line it says a figure is divided by.
const DIVIDED_BY: &[(&str, &str)] = &[
    ("zero_revenue", "revenue"),
    ("zero_current_liabilities", "current liabilities"),
    ("zero_average_total_assets", "total assets"),
];

/// `words` with each place filled by `filled`.
fn read_with(words: &Words, filled: impl Fn(Place) -> &'static str, of: &str) -> String {
    let Words::Written(runs) = words else {
        panic!("{of} is not yet written");
    };
    runs.iter()
        .map(|run| match run {
            Run::Said(text) | Run::Term { words: text, .. } => &**text,
            Run::Place(place) => filled(*place),
            Run::Quoted { .. } => panic!("{of} is given as a source's own words"),
        })
        .collect()
}

/// `words`, which hold no place.
fn read(words: &Words, of: &str) -> String {
    read_with(words, |place| panic!("{of} holds {place:?}"), of)
}

fn names() -> Vec<String> {
    catalogue()
        .concepts
        .iter()
        .map(|line| read(&line.plain_name, &format!("{:?}", line.concept)))
        .collect()
}

fn condition(name: &str) -> Told {
    catalogue()
        .conditions
        .into_iter()
        .find(|condition| condition.name == name)
        .expect("the catalogue gives the condition")
}

/// A period of the shape, said with the dates it carries.
fn dated(shape: Shape) -> String {
    let catalogue = catalogue();
    let said = catalogue
        .shapes
        .iter()
        .find(|said| said.shape == shape)
        .expect("the catalogue gives the shape");
    read_with(
        &said.dated,
        |place| match place {
            Place::Start => FIRST_DAY,
            Place::End | Place::At => LAST_DAY,
            other => panic!("{shape:?} holds {other:?}"),
        },
        &format!("{shape:?}"),
    )
}

#[test]
fn each_of_the_28_lines_has_a_name_of_its_own() {
    let names = names();
    assert_eq!(names.len(), 28);
    let distinct: BTreeSet<String> = names.iter().map(|name| name.to_lowercase()).collect();
    assert_eq!(distinct.len(), names.len(), "{names:?}");
}

#[test]
fn a_lines_name_is_a_name_and_no_sentence() {
    for name in names() {
        assert_eq!(name, name.trim());
        assert!(name.starts_with(char::is_uppercase), "{name}");
        assert!(!name.contains(['.', ':', ';', '?', '!']), "{name}");
    }
}

#[test]
fn every_unit_and_every_shape_has_words_of_its_own() {
    let catalogue = catalogue();
    let said: Vec<String> = catalogue
        .units
        .iter()
        .map(|unit| read(&unit.said, &format!("{:?}", unit.unit)))
        .chain(
            catalogue
                .shapes
                .iter()
                .map(|shape| read(&shape.said, &format!("{:?}", shape.shape))),
        )
        .collect();
    assert_eq!(catalogue.units.len(), 6);
    assert_eq!(catalogue.shapes.len(), 2);
    let distinct: BTreeSet<&String> = said.iter().collect();
    assert_eq!(distinct.len(), said.len(), "{said:?}");
}

#[test]
fn a_period_of_each_shape_is_said_with_its_own_dates_in_their_order() {
    for shape in &catalogue().shapes {
        let Words::Written(runs) = &shape.dated else {
            panic!("a period of {:?} is not yet written", shape.shape);
        };
        let held: Vec<Place> = runs
            .iter()
            .filter_map(|run| match run {
                Run::Place(place) => Some(*place),
                Run::Said(_) | Run::Quoted { .. } | Run::Term { .. } => None,
            })
            .collect();
        assert_eq!(held, shape.carries, "{:?}", shape.shape);
    }

    assert_eq!(dated(Shape::Instant), "the day 2032-03-31");
    assert_eq!(
        dated(Shape::Duration),
        "the time from 2031-04-01 to 2032-03-31"
    );
}

#[test]
fn each_of_the_three_conditions_says_what_the_figure_would_be_divided_by() {
    for (name, line) in DIVIDED_BY {
        let told = condition(name);
        let account = told.account.as_ref().expect("the condition has an account");
        for said in [read(&told.said, name), read(account, name)] {
            assert!(said.to_lowercase().contains(line), "{name}: {said}");
            assert!(said.contains("divided by zero"), "{name}: {said}");
        }
        assert!(read(account, name).contains("blank"), "{name}");
    }
}
