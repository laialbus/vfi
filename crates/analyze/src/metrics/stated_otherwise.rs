//! The notes a figure carries: `stated_otherwise`, for each `Value` its
//! derivation read whose filing states, beside it, a figure that is another
//! number. What is compared, the two shapes and why no threshold enters is
//! `docs/adr/what-a-reader-is-told-where-a-filers-own-tags-disagree.md`'s,
//! under the method version.
//!
//! A note follows a read. Nothing here names a metric, a concept or an
//! element: which values a figure was derived from is what `reading.rs` kept
//! as read, and which of them carry a figure beside them is the history's.
//! No note moves a figure, and the figure kept beside enters no formula.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::{Note, Notes};
use vfi_contracts::canonical_concepts::{Concept, Resolution, Row, SetBy};

use crate::arithmetic::Number;

/// The notes that hold of a figure derived from `read`, each `Value` its
/// derivation read with the row it was read at: each note once, however
/// many times its value was read and however many figures kept beside it
/// show its shape.
pub(super) fn notes(read: &[(&Row, Concept)]) -> Notes {
    let notes = read
        .iter()
        .flat_map(|(row, concept)| stated_otherwise(row, *concept))
        .fold(Vec::new(), |mut notes, note| {
            if !notes.contains(&note) {
                notes.push(note);
            }
            notes
        });
    Notes::of(notes).expect("a note already taken is not taken again")
}

/// A note for each figure kept beside `concept`'s `Value` at `row` that is
/// another number than its amount, in the order they are kept. The two are
/// compared as the numbers the one reader reads, so two spellings of one
/// number are equal, and any difference is a difference.
///
/// Characters that state no number are no other number: a figure kept beside
/// that the reader cannot read gives no note.
fn stated_otherwise(row: &Row, concept: Concept) -> Vec<Note> {
    let Resolution::Value {
        amount,
        set_by: SetBy::Read { kept_beside, .. },
    } = row.of(concept)
    else {
        return Vec::new();
    };
    let Some(amount) = Number::read(amount) else {
        return Vec::new();
    };
    kept_beside
        .iter()
        .filter_map(|kept| Number::read(&kept.amount))
        .filter(|kept| *kept != amount)
        .map(|kept| {
            if on_either_side_of_zero(&amount, &kept) {
                Note::other_sign(row, concept)
            } else {
                Note::other_size(row, concept)
            }
            .expect("the value was read with a figure kept beside it")
        })
        .collect()
}

/// Whether one number is above zero and the other below. Zero is on neither
/// side.
fn on_either_side_of_zero(one: &Number, other: &Number) -> bool {
    matches!(
        (one.sign(), other.sign()),
        (Ordering::Greater, Ordering::Less) | (Ordering::Less, Ordering::Greater)
    )
}
