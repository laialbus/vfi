//! A sentence and a figure, as the records the shell is handed. Every word of
//! a sentence is one analyze's catalogue gives, and every character of a
//! shorter form is one analyze's `shorter` wrote: nothing here writes a word
//! of a figure or of a reason, and nothing here reads a figure as a number.
//!
//! A ranking's answer holds an absence's reasons and a figure's notes by the
//! names store keeps, and not the reason or the note itself, which only a
//! filer's whole hand-over holds. So each of those is handed over as its
//! name and the sentence the catalogue holds under that name, with a place
//! where the reason itself would be filled in. A reason a company is listed
//! apart for is whole in the answer, and its sentence is the one analyze
//! finishes for it.

use vfi_analyze::catalogue::{Catalogue, Run, Shaped, Unheld, Words};
use vfi_analyze::settings::ShownDigits;
use vfi_analyze::{Figure, NoShorterForm, shorter};

use crate::plain::Plain;

const WRITTEN: &str = "written";
const NOT_YET_WRITTEN: &str = "not_yet_written";
const UNHELD: &str = "unheld";

/// What stands between a name store keeps and the shape it is kept with.
const NAME_FROM_SHAPE: char = '.';

/// `words`, as a record that says whether they are written.
fn sentence(words: &Words) -> Plain {
    match words {
        Words::NotYetWritten => Plain::state(NOT_YET_WRITTEN),
        Words::Written(runs) => Plain::Record(vec![
            ("state", Plain::text(WRITTEN)),
            ("runs", Plain::list(runs, one_run)),
        ]),
    }
}

fn one_run(run: &Run) -> Plain {
    Plain::Record(match run {
        Run::Said(words) => vec![("kind", Plain::text("said")), ("words", Plain::text(words))],
        Run::Quoted { words, cited } => vec![
            ("kind", Plain::text("quoted")),
            ("words", Plain::text(words)),
            ("cited", Plain::text(cited)),
        ],
        // The place is named as analyze names it.
        Run::Place(place) => vec![
            ("kind", Plain::text("place")),
            ("place", Plain::Text(format!("{place:?}").into())),
        ],
    })
}

/// A sentence analyze finished, or that it names what the catalogue does not
/// hold, which is never given another's sentence.
pub(crate) fn finished(said: Result<Words, Unheld>) -> Plain {
    match said {
        Ok(words) => sentence(&words),
        Err(_) => Plain::state(UNHELD),
    }
}

/// The sentences the catalogue holds by name, for the names an answer
/// carries.
pub(crate) struct Sentences {
    reasons: Vec<Shaped>,
    notes: Vec<Shaped>,
}

impl Sentences {
    pub(crate) fn of(catalogue: Catalogue) -> Self {
        Sentences {
            reasons: catalogue.reasons,
            notes: catalogue.notes,
        }
    }

    /// A reason of an absence, by the name store keeps it under.
    pub(crate) fn reason(&self, kept: &str) -> Plain {
        named(&self.reasons, "reason", kept)
    }

    /// A note a figure carries, by the name store keeps it under.
    pub(crate) fn note(&self, kept: &str) -> Plain {
        named(&self.notes, "note", kept)
    }
}

/// `kept`, under the name `what`, and the sentence `entries` hold under it:
/// the entry's own, or its shape's where `kept` names one.
fn named(entries: &[Shaped], what: &'static str, kept: &str) -> Plain {
    let (name, shape) = match kept.split_once(NAME_FROM_SHAPE) {
        Some((name, shape)) => (name, Some(shape)),
        None => (kept, None),
    };
    let entry = entries.iter().find(|entry| entry.told.name == name);
    let told = match shape {
        None => entry.map(|entry| &entry.told),
        Some(shape) => entry.and_then(|entry| entry.shapes.iter().find(|told| told.name == shape)),
    };
    Plain::Record(vec![
        (what, Plain::text(kept)),
        (
            "said",
            told.map_or_else(|| Plain::state(UNHELD), |told| sentence(&told.said)),
        ),
    ])
}

/// The three things every figure comes with: the characters analyze wrote,
/// their shorter form to `digits`, and whether the two state different
/// numbers.
pub(crate) fn figure(
    written: &str,
    what: Figure<'_>,
    digits: ShownDigits,
) -> Result<Plain, NoShorterForm> {
    let shorter = shorter(written, what, digits)?;
    Ok(Plain::Record(vec![
        ("written", Plain::text(written)),
        ("shorter", Plain::text(shorter.characters())),
        (
            "states_another_number",
            Plain::Truth(shorter.states_another_number()),
        ),
    ]))
}
