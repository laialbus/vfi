//! What a caller of analyze is given to read of the note `stated_otherwise`
//! and each shape of it, and of a figure shown rounded, held through the
//! catalogue and `note_said` alone.
//!
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`. Every company,
//! date and amount here is invented.

mod support;

use vfi_analyze::catalogue;
use vfi_analyze::catalogue::{ExplainedBy, Place, Run, Shaped, Told, Words, note_said};
use vfi_contracts::analyze_store::Note;
use vfi_contracts::canonical_concepts::{
    Concept, KeptBeside, Period, Resolution, Row, Rule, SetBy, SourceTag,
};

const FIRST_DAY: &str = "2031-04-01";
const LAST_DAY: &str = "2032-03-31";

/// How a note of each shape is made, by the shape's name.
const SHAPES: &[(&str, fn(&Row, Concept) -> Option<Note>)] = &[
    ("other_sign", Note::other_sign),
    ("other_size", Note::other_size),
];

/// `words`, which are written and hold no place.
fn read(words: &Words, of: &str) -> String {
    let Words::Written(runs) = words else {
        panic!("{of} is not yet written");
    };
    runs.iter()
        .map(|run| match run {
            Run::Said(text) | Run::Term { words: text, .. } => &**text,
            Run::Place(place) => panic!("{of} holds {place:?}"),
            Run::Quoted { .. } => panic!("{of} is given as a source's own words"),
        })
        .collect()
}

fn places(words: &Words, of: &str) -> Vec<Place> {
    let Words::Written(runs) = words else {
        panic!("{of} is not yet written");
    };
    runs.iter()
        .filter_map(|run| match run {
            Run::Place(place) => Some(*place),
            Run::Said(_) | Run::Quoted { .. } | Run::Term { .. } => None,
        })
        .collect()
}

fn the_note() -> Shaped {
    let mut notes = catalogue().notes;
    assert_eq!(notes.len(), 1);
    let note = notes.remove(0);
    assert_eq!(note.told.name, "stated_otherwise");
    note
}

fn account(told: &Told) -> String {
    read(
        told.account.as_ref().expect("it states an account"),
        told.name,
    )
}

/// The numbers `said` holds, each a run of digits.
fn numbers(said: &str) -> Vec<&str> {
    said.split(|character: char| !character.is_ascii_digit())
        .filter(|number| !number.is_empty())
        .collect()
}

/// A row at `period` whose `concept` was read with a second amount beside it.
fn row(period: Period, concept: Concept) -> Row {
    let read_as = |rule: &str| {
        (
            vec![SourceTag {
                taxonomy: "us-gaap".into(),
                tag: "InventedForTheCase".into(),
                currency: Some("USD".into()),
            }],
            Rule {
                registry: "1".into(),
                id: rule.into(),
            },
        )
    };
    let (source_tags, rule) = read_as("exact");
    let (beside_tags, beside_rule) = read_as("stand_in");
    let noted = Resolution::Value {
        amount: "60000".into(),
        set_by: SetBy::Read {
            source_tags,
            filing: "9999999901-32-000001".into(),
            rule,
            kept_beside: vec![KeptBeside {
                amount: "-45000".into(),
                source_tags: beside_tags,
                rule: beside_rule,
            }],
        },
    };
    support::row_at(
        period,
        std::array::from_fn(|at| {
            if Concept::ALL[at] == concept {
                noted.clone()
            } else {
                support::read("7")
            }
        }),
    )
}

#[test]
fn the_note_each_shape_of_it_and_the_rounding_are_written() {
    let note = the_note();
    let shapes: Vec<&str> = note.shapes.iter().map(|shape| shape.name).collect();
    assert_eq!(
        shapes,
        SHAPES.iter().map(|(name, _)| *name).collect::<Vec<_>>()
    );

    for told in std::iter::once(&note.told).chain(&note.shapes) {
        assert_eq!(places(&told.said, told.name), told.carries, "{}", told.name);
    }
    read(&catalogue().shown.rounded, "the rounded figure");
}

#[test]
fn a_note_is_finished_over_a_year_and_at_a_day_with_no_place_unfilled() {
    let over = Period::Duration {
        start: FIRST_DAY.into(),
        end: LAST_DAY.into(),
    };
    let at = Period::Instant {
        at: LAST_DAY.into(),
    };
    let cases = [
        (
            over,
            Concept::NetIncome,
            "Net income from continuing operations, for the time from 2031-04-01 to 2032-03-31: ",
        ),
        (
            at,
            Concept::TotalAssets,
            "Total assets, for the day 2032-03-31: ",
        ),
    ];
    for (period, concept, opens) in cases {
        let row = row(period, concept);
        let said: Vec<String> = SHAPES
            .iter()
            .map(|(name, shape)| {
                let note = shape(&row, concept).expect("a second amount is kept beside the value");
                read(&note_said(&note), name)
            })
            .collect();
        for said in &said {
            assert!(said.starts_with(opens), "{said}");
            assert!(said.contains("does not know why"), "{said}");
        }
        assert_ne!(said[0], said[1]);
    }
}

#[test]
fn each_account_tells_a_reader_alone_what_its_sign_means() {
    let note = the_note();
    let accounts: Vec<String> = std::iter::once(&note.told)
        .chain(&note.shapes)
        .map(account)
        .collect();
    for (at, said) in accounts.iter().enumerate() {
        assert!(
            said.contains("the same report also gives a second amount"),
            "{said}"
        );
        assert!(said.contains("The tool uses the one"), "{said}");
        assert!(said.contains("does not know why the two differ"), "{said}");
        assert_eq!(numbers(said), Vec::<&str>::new(), "{said}");
        assert!(!accounts[..at].contains(said), "{said}");
    }
}

#[test]
fn the_one_number_in_the_words_on_rounding_is_the_count_of_full_digits() {
    let shown = catalogue().shown;
    let said = read(&shown.rounded, "the rounded figure");
    assert_eq!(numbers(&said), [shown.full_digits.to_string()], "{said}");
}

/// Which way the two amounts differ is told by the shape alone, so the words
/// of one are never the other's.
#[test]
fn only_the_shape_of_two_signs_says_one_amount_is_above_zero_and_the_other_below() {
    for shape in &the_note().shapes {
        let Words::Written(runs) = &shape.said else {
            panic!("{} is not yet written", shape.name);
        };
        let said: String = runs
            .iter()
            .filter_map(|run| match run {
                Run::Said(text) => Some(&**text),
                Run::Term { .. } | Run::Quoted { .. } | Run::Place(_) => None,
            })
            .collect();
        for words in [said, account(shape)] {
            assert_eq!(
                words.contains("one of the two is above zero and the other below"),
                shape.name == "other_sign",
                "{words}"
            );
            assert_eq!(
                words.contains("not one above zero and the other below"),
                shape.name == "other_size",
                "{words}"
            );
        }
    }
}

/// The note's own sentence holds the shape's, which names the report.
#[test]
fn the_report_is_named_once_where_it_first_stands() {
    fn named(words: &Words) -> Vec<(&str, ExplainedBy)> {
        let Words::Written(runs) = words else {
            panic!("the part is not yet written");
        };
        runs.iter()
            .filter_map(|run| match run {
                Run::Term {
                    words,
                    explained_by,
                } => Some((&**words, *explained_by)),
                Run::Said(_) | Run::Quoted { .. } | Run::Place(_) => None,
            })
            .collect()
    }

    let note = the_note();
    let report = ExplainedBy::Term("report");
    assert_eq!(named(&note.told.said), []);
    for shape in &note.shapes {
        assert_eq!(named(&shape.said), [("report", report)], "{}", shape.name);
    }
    for told in std::iter::once(&note.told).chain(&note.shapes) {
        let account = told.account.as_ref().expect("it states an account");
        assert_eq!(named(account), [("report", report)], "{}", told.name);
        assert_eq!(told.terms_named, [report], "{}", told.name);
    }
}
