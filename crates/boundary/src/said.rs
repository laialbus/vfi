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
//! finishes for it. So is each reason and each note of a company handed over
//! whole.
//!
//! A sentence is handed over with the entries that explain the terms of the
//! trade it uses, as analyze names them. No sentence is searched for one.

use vfi_analyze::catalogue::{
    Catalogue, ExplainedBy, Run, Shaped, Unheld, Words, explained_by_named, explaining_entry_named,
    place_named, run_named, words_named,
};
use vfi_analyze::settings::ShownDigits;
use vfi_analyze::{Figure, NoShorterForm, grouped, shorter};

use crate::plain::Plain;

/// The state of a sentence the catalogue does not hold: this module's own,
/// and no case of [`Unheld`], which says what kind of thing was named.
const UNHELD: &str = "unheld";

/// The state of what there is none of, of a name there is, and of a number
/// analyze grouped. Each is this module's own: analyze and a contract say
/// each by an `Option`.
const NONE: &str = "none";
const NAMED: &str = "named";
const GROUPED: &str = "grouped";

/// What stands between a name store keeps and the shape it is kept with.
const NAME_FROM_SHAPE: char = '.';

/// `words`, as a record that says whether they are written.
pub(crate) fn sentence(words: &Words) -> Plain {
    let state = words_named(words);
    match words {
        Words::NotYetWritten => Plain::state(state),
        Words::Written(runs) => Plain::Record(vec![
            ("state", Plain::text(state)),
            ("runs", Plain::list(runs, one_run)),
            ("terms_named", terms_named(&words.terms_named())),
        ]),
    }
}

/// `words` as [`sentence`] gives them, or that there are none, which is not
/// that they are not yet written.
pub(crate) fn sentence_if_any(words: Option<&Words>) -> Plain {
    words.map_or_else(none, sentence)
}

/// The name given, or that there is none.
pub(crate) fn name_if_any(name: Option<&str>) -> Plain {
    match name {
        Some(name) => Plain::Record(vec![
            ("state", Plain::text(NAMED)),
            ("name", Plain::text(name)),
        ]),
        None => none(),
    }
}

/// The entries that explain the terms something uses, in the order analyze
/// gives them.
pub(crate) fn terms_named(named: &[ExplainedBy]) -> Plain {
    Plain::list(named, |entry| explained_by(*entry))
}

/// An entry of the catalogue, by which kind of thing it is of and by its name
/// among those.
fn explained_by(entry: ExplainedBy) -> Plain {
    Plain::Record(vec![
        ("kind", Plain::text(explained_by_named(entry))),
        ("name", Plain::text(explaining_entry_named(entry))),
    ])
}

fn one_run(run: &Run) -> Plain {
    let kind = ("kind", Plain::text(run_named(run)));
    Plain::Record(match run {
        Run::Said(words) => vec![kind, ("words", Plain::text(words))],
        Run::Quoted {
            words,
            cited,
            terms_named: named,
        } => vec![
            kind,
            ("words", Plain::text(words)),
            ("cited", Plain::text(cited)),
            ("terms_named", terms_named(named)),
        ],
        Run::Term {
            words,
            explained_by: entry,
        } => vec![
            kind,
            ("words", Plain::text(words)),
            ("explained_by", explained_by(*entry)),
        ],
        Run::Place(place) => vec![kind, ("place", Plain::text(place_named(*place)))],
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

/// That there is none of what the name beside it says.
pub(crate) fn none() -> Plain {
    Plain::state(NONE)
}

/// A number as its source published it, which has no shorter form: the
/// characters published, and the same with their whole part grouped by
/// analyze's `grouped`, or that they state no number to group.
pub(crate) fn published(written: &str) -> Plain {
    Plain::Record(vec![
        ("written", Plain::text(written)),
        (
            "grouped",
            grouped(written).map_or_else(none, |grouped| {
                Plain::Record(vec![
                    ("state", Plain::text(GROUPED)),
                    ("characters", Plain::text(grouped.characters())),
                ])
            }),
        ),
    ])
}
