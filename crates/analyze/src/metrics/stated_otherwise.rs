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

//!
//! What a reader is told by a note stands here too, beside where the note is
//! written: one sentence for the note and one for each shape it takes,
//! matched with no catch-all. Why is
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::{Note, Noted, Notes, StatedOtherwise};
use vfi_contracts::canonical_concepts::{Concept, Resolution, Row, SetBy};

use crate::arithmetic::Number;
use crate::catalogue;
use crate::terms::Term;
use crate::words::{
    Entries, Fault, Filling, HELD, Of, Part, Piece, Place, Sentence, Words, period_in, said_in,
    told,
};

/// How each account opens, up to the report.
const ONE_AMOUNT_IN_THE_SAME: Piece =
    Piece::Said("For one of the amounts this figure is worked out from, the same ");

const REPORT: Piece = Piece::Term {
    words: "report",
    of: Term::Report,
};

/// Which of the two amounts is used, as an account says it.
// The record this file's head names, Decision, 1, "Where step 2 drops a
// stand-in", and `docs/adr/candidate-choice.md`, "Exact before stand-in". That
// the tool does not know why: the first record, "How it stands to what is
// decided", "The tool does not say which tag is right, nor why they part."
const WHICH_IS_USED: Piece = Piece::Said(
    " The tool uses the one that is exactly what the figure calls for, and it does not know why \
     the two differ.",
);

/// What a difference may mean, said as an example and of no line's own.
// The same record, "The two figures may part with nothing wrong", and "For the
// owner", its first paragraph and "What the mark does not mean".
const WHAT_IT_MAY_MEAN: Piece = Piece::Said(
    " Both can be right. For example, one amount for a year's income can take in a business \
     the company sold or closed, and another can leave it out.",
);

const STATED_OTHERWISE: Sentence = Sentence {
    name: "stated_otherwise",
    carries: &[Place::Shape],
    // As `WHICH_IS_USED`.
    said: Part::Written(&[
        Piece::Place(Place::Shape),
        Piece::Said(
            " The tool uses the one that is exactly what this line stands for, and it does not \
             know why the two differ.",
        ),
    ]),
    account: Some(Part::Written(&[
        // The record, Decision, 1 and 2.
        ONE_AMOUNT_IN_THE_SAME,
        REPORT,
        Piece::Said(" also gives a second amount, which is a different number."),
        WHICH_IS_USED,
        WHAT_IT_MAY_MEAN,
    ])),
};

const OTHER_SIGN: Sentence = Sentence {
    name: "other_sign",
    carries: &[Place::Concept, Place::Period],
    // The record, Decision, 1, and 2, its first shape.
    said: Part::Written(&[
        Piece::Place(Place::Concept),
        Piece::Said(", for "),
        Piece::Place(Place::Period),
        Piece::Said(": the "),
        REPORT,
        Piece::Said(
            " this amount was read from also gives a second one, and one of the two is above \
             zero and the other below.",
        ),
    ]),
    account: Some(Part::Written(&[
        // The same.
        ONE_AMOUNT_IN_THE_SAME,
        REPORT,
        Piece::Said(
            " also gives a second amount, and one of the two is above zero and the other below.",
        ),
        WHICH_IS_USED,
        WHAT_IT_MAY_MEAN,
    ])),
};

const OTHER_SIZE: Sentence = Sentence {
    name: "other_size",
    carries: &[Place::Concept, Place::Period],
    // The record, Decision, 1, and 2, its second shape: "the two differ in any
    // other way". One of the two can be zero, so they are not said to stand on
    // one side of it.
    said: Part::Written(&[
        Piece::Place(Place::Concept),
        Piece::Said(", for "),
        Piece::Place(Place::Period),
        Piece::Said(": the "),
        REPORT,
        Piece::Said(
            " this amount was read from also gives a second one. The two are different numbers, \
             but not one above zero and the other below.",
        ),
    ]),
    account: Some(Part::Written(&[
        // The same.
        ONE_AMOUNT_IN_THE_SAME,
        REPORT,
        Piece::Said(
            " also gives a second amount. The two are different numbers, but not one above zero \
             and the other below.",
        ),
        WHICH_IS_USED,
        WHAT_IT_MAY_MEAN,
    ])),
};

pub(crate) fn noted(noted: &Noted) -> &'static Sentence {
    match noted {
        Noted::StatedOtherwise { .. } => &STATED_OTHERWISE,
    }
}

pub(crate) fn shaped(shape: &StatedOtherwise) -> &'static Sentence {
    match shape {
        StatedOtherwise::OtherSign { .. } => &OTHER_SIGN,
        StatedOtherwise::OtherSize { .. } => &OTHER_SIZE,
    }
}

/// What a reader is told by the note `noted` states, whole: each thing it
/// carries filled into its sentence, from the words `kept` gives.
pub(crate) fn said(noted: &Noted, kept: Entries<'_>) -> Result<Words, Fault> {
    let carried = match noted {
        Noted::StatedOtherwise { stated_otherwise } => {
            let (StatedOtherwise::OtherSign { concept, period }
            | StatedOtherwise::OtherSize { concept, period }) = stated_otherwise;
            let shape = told(
                Of::StatedOtherwise(stated_otherwise),
                &[
                    said_in(Place::Concept, Of::Concept(*concept), kept)?,
                    period_in(Place::Period, period, kept)?,
                ],
                kept,
            )?;
            vec![(Place::Shape, Filling::Words(shape))]
        }
    };
    told(Of::Note(noted), &carried, kept)
}

/// The note with the shapes it takes, as the catalogue states them.
pub(crate) fn catalogued() -> Vec<catalogue::Shaped> {
    vec![catalogue::Shaped::of(&STATED_OTHERWISE, &[&OTHER_SIGN, &OTHER_SIZE]).expect(HELD)]
}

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
