//! The words a reader is shown about a figure, a setting or a reason: what a
//! part is held in, and how one is finished.
//!
//! Where each kind of words is kept, what a sentence may hold and why analyze
//! finishes it is `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s.
//! A part stands beside the one thing it describes, and is finished here each
//! time it is asked for. Nothing a figure is worked out from reads a word.
//!
//! A sentence holds no number of its own but zero and one. Any other number
//! in it is a piece of its own kind: a constant read from its one definition,
//! a setting's preset, a source's own words given as the source's, or an
//! example that says it is invented and whose result the metric's own
//! derivation gives. A month is such a constant, and is said by its name.
//!
//! A part does not explain a term of the trade. It names the term where it
//! uses it, and the entry `terms` holds for that term explains it.

use vfi_contracts::analyze_store::{
    BasisUnproven, CurrencyUnproven, Names, NoPrice, Noted, StatedOtherwise,
};
use vfi_contracts::canonical_concepts::{Concept, Period};
use vfi_contracts::fetch_analyze;

use crate::arithmetic::shorter::grouped;
use crate::constants::calendar::MONTH_NAMES;
use crate::rank::{Range, Refusal, Struck, Use, Why};
use crate::settings;
use crate::terms::{ExplainedBy, Term};

/// A part of an entry: its words, or that they are not yet written.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Part {
    NotYetWritten,
    /// Its words, in order. Together they are never an empty text.
    Written(&'static [Piece]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Piece {
    /// Words typed here. They hold no number but zero and one, and no name
    /// from the code.
    Said(&'static str),
    /// A constant of the method, read from its one cited definition.
    Constant(Stated),
    /// A setting's preset, by the setting's name, read from the settings
    /// layer.
    Preset(&'static str),
    /// A source's own words, given as the source's, and where they stand.
    Quoted {
        words: &'static str,
        cited: &'static str,
    },
    /// Words typed here that use a term, held as `Said` is. They read on from
    /// what stands before them and into what follows.
    Term { words: &'static str, of: Term },
    /// The terms the passage quoted just before this uses, named beside it. It
    /// adds no word.
    Beside(&'static [Term]),
    /// An example over invented amounts. Only a metric's part holds one.
    Example(Example),
    /// What the thing the sentence is of carries there.
    Place(Place),
    /// A sentence more than one part uses, stated once and held in pieces of
    /// its own, which stand here as if the part held each.
    Shared(&'static [Piece]),
}

/// A constant, as its one definition states it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Stated {
    /// The characters of a decimal.
    Decimal(&'static str),
    Count(usize),
    /// A month's place in the year, the first at one. It is said by the
    /// month's name.
    Month(u32),
}

/// An example. It says that it is invented, each thing it invents is typed
/// once, and its result is the figure the metric's own derivation gives over
/// what it invents, under the presets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Example {
    pub(crate) said: &'static [Told],
    /// What it invents and does not show, such as a close the share-basis
    /// rule reads and the figure does not.
    pub(crate) unshown: &'static [Invented],
    /// The period the figure is worked out at.
    pub(crate) at: Dated,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Told {
    /// Words typed here, held as [`Piece::Said`] is.
    Said(&'static str),
    /// Words typed here that use a term, held as [`Piece::Term`] is.
    Term { words: &'static str, of: Term },
    /// What is invented, its number shown where this stands.
    Shown(Invented),
    /// The figure the derivation gives, as a reader is shown a figure of the
    /// metric.
    Result,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Invented {
    /// An amount of `of` at `at`.
    Amount {
        of: Concept,
        at: Dated,
        amount: &'static str,
    },
    /// A close traded on `traded`, answering the date `asked`. The first an
    /// example holds, among what it says and then what it does not show,
    /// answers the valuation date.
    Close {
        asked: &'static str,
        traded: &'static str,
        close: &'static str,
    },
}

impl Invented {
    fn number(self) -> &'static str {
        match self {
            Invented::Amount { amount, .. } => amount,
            Invented::Close { close, .. } => close,
        }
    }
}

impl Example {
    /// Everything the example invents: what it says, in order, and then what
    /// it does not show.
    pub(crate) fn invented(&self) -> impl Iterator<Item = Invented> {
        self.said
            .iter()
            .filter_map(|told| match told {
                Told::Shown(invented) => Some(*invented),
                Told::Said(_) | Told::Term { .. } | Told::Result => None,
            })
            .chain(self.unshown.iter().copied())
    }
}

/// An invented period, by its dates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Dated {
    At(&'static str),
    Over(&'static str, &'static str),
}

/// A thing a reason, a note, a period, a company listed apart or a refused
/// request carries, which a sentence of it has a place for.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Place {
    /// A concept, said by its name for a reader.
    Concept,
    /// A period, said as its shape says a period.
    Period,
    /// The period a metric was computing at, said the same way.
    ComputingAt,
    /// The rule that sought another period, said by its own sentence.
    SoughtBy,
    /// The shape the reason or the note takes, said by its own sentence.
    Shape,
    /// The condition a metric declined under, said by its own sentence.
    Condition,
    Date,
    DateAsked,
    CoveredFrom,
    CoveredThrough,
    PeriodEnd,
    TradingDate,
    SplitDate,
    SplitFactor,
    Allowance,
    Status,
    Why,
    LastTraded,
    /// The date an instant is stated at.
    At,
    /// The date a duration starts.
    Start,
    /// The date a duration ends.
    End,
    YearEnd,
    /// A metric, said by its name for a reader.
    Metric,
    /// Why a metric has no figure that can be placed, said by its own
    /// sentence.
    Struck,
    /// The range a figure reads the right way in, said by its own sentence.
    Range,
    Figure,
    ValuationDate,
    /// The day a list is made, as typed.
    AsOf,
    /// A metric's name as typed, which the catalogue does not hold.
    MetricTyped,
    /// What a metric may be used for, said by its own sentence.
    Use,
    /// A weight, as typed.
    Weight,
    /// One end of a range asked for, as typed.
    Bound,
    /// A company, by the number it was handed in by.
    Company,
    /// Each of some metrics, said by its name for a reader.
    Metrics,
}

/// What a reader is told of a reason, a shape of one, a rule that sought a
/// period, a `declined` condition, a note, a reason a company is listed apart
/// or a reason a request is refused.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Sentence {
    /// The name the contract states, or the constant's.
    pub(crate) name: &'static str,
    /// Each thing it carries. Its sentence may hold a place for each, and
    /// for nothing else.
    pub(crate) carries: &'static [Place],
    /// Short enough to stand in a cell.
    pub(crate) said: Part,
    /// A longer account of what it usually means, or none where none is
    /// written.
    pub(crate) account: Option<Part>,
}

/// What a reader is told of a figure that is no metric's: a ranking's score
/// and a criterion's share. A metric's entry holds the same six parts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Parts {
    pub(crate) plain_name: Part,
    pub(crate) measures: Part,
    pub(crate) high: Part,
    pub(crate) low: Part,
    pub(crate) misleads: Part,
    pub(crate) source: Part,
}

/// What a setting says of itself beside its name and its preset's value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Described {
    pub(crate) plain_name: Part,
    pub(crate) meaning: Part,
    pub(crate) unit: Part,
    /// The values the setting admits, as a refusal states them.
    pub(crate) domain: &'static str,
    /// Why the preset is the value it is.
    pub(crate) reason: Part,
    /// The preset's source, or none where none exists.
    pub(crate) source: Option<Part>,
}

/// A part as a reader is shown it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Words {
    /// The words are not yet written. A view says so in words, as it shows
    /// an absence, and never shows a blank.
    NotYetWritten,
    /// The words, in order, with every number in them filled in.
    Written(Vec<Run>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Run {
    /// The tool's own words.
    Said(Box<str>),
    /// A source's own words, where they stand, and the entry that explains
    /// each term they use.
    Quoted {
        words: Box<str>,
        cited: Box<str>,
        terms_named: Vec<ExplainedBy>,
    },
    /// The tool's own words where they use a term, and the entry that explains
    /// it.
    Term {
        words: Box<str>,
        explained_by: ExplainedBy,
    },
    /// A place analyze fills from what one reason carries. Only a sentence
    /// the catalogue gives holds one: a sentence handed back for one reason,
    /// one note, one company or one refusal holds none.
    Place(Place),
}

impl Words {
    /// The entries that explain the terms the words use, each once, in the
    /// order they first stand there. Words not yet written name none.
    pub fn terms_named(&self) -> Vec<ExplainedBy> {
        named_in([self])
    }
}

/// The entries that explain the terms `parts` use, each once, in the order
/// they first stand there.
pub(crate) fn named_in<'a>(parts: impl IntoIterator<Item = &'a Words>) -> Vec<ExplainedBy> {
    let named = parts
        .into_iter()
        .flat_map(|words| match words {
            Words::NotYetWritten => &[][..],
            Words::Written(runs) => &runs[..],
        })
        .flat_map(|run| match run {
            Run::Term { explained_by, .. } => std::slice::from_ref(explained_by),
            Run::Quoted { terms_named, .. } => terms_named,
            Run::Said(_) | Run::Place(_) => &[],
        });
    each_once(named.copied())
}

/// The entries that explain `terms`, each once, in order.
pub(crate) fn explaining(terms: &[Term]) -> Vec<ExplainedBy> {
    each_once(terms.iter().map(|term| term.explained_by()))
}

pub(crate) fn each_once(named: impl IntoIterator<Item = ExplainedBy>) -> Vec<ExplainedBy> {
    named.into_iter().fold(Vec::new(), |mut once, entry| {
        if !once.contains(&entry) {
            once.push(entry);
        }
        once
    })
}

/// Why a part cannot be finished.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Fault {
    /// A part written as no words.
    Empty,
    /// A number other than zero and one typed into the words.
    NumberTyped,
    /// A name from the code, or a backtick, typed into the words.
    NameFromTheCode,
    /// Terms named beside a passage where none was quoted just before.
    BesideNoPassage,
    /// A preset of no setting.
    NoSuchSetting,
    /// A constant, an amount or a close whose characters state no number.
    NotANumber,
    /// A month at no place the year has.
    NoSuchMonth,
    /// An example where no metric's derivation can work it.
    ExampleOfNoMetric,
    /// An example that does not say it is invented.
    ExampleNotSaidInvented,
    /// An example the derivation gives no figure for.
    ExampleGivesNoFigure,
    /// A place for a thing the sentence's subject does not carry.
    PlaceNotCarried(Place),
    /// A condition, a rule or a metric named that the catalogue does not
    /// hold, as a result worked out under another method version can name.
    NotHeld(Unheld),
}

/// What a reason, a reason a company is listed apart or a refusal names that
/// this catalogue does not hold. A stored result worked out under another
/// method version can name one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unheld {
    Condition,
    Rule,
    Metric,
}

/// What stands in a sentence's place.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Filling {
    /// Characters as they were carried: a date, a number as its source
    /// published it, or the provider's own text.
    Characters(Box<str>),
    /// Words finished elsewhere, or not yet written there.
    Words(Words),
}

/// How a sentence's places are finished.
#[derive(Clone, Copy)]
pub(crate) enum Places<'a> {
    /// Left as places, each of which must be among these.
    Kept(&'a [Place]),
    Filled(&'a [(Place, Filling)]),
}

/// What an example's figure comes to, or none where its derivation gives
/// none.
pub(crate) type Worked<'a> = &'a dyn Fn(&Example) -> Option<Box<str>>;

/// What a sentence is of, for one that is finished with its places filled.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Of<'a> {
    /// A concept's name for a reader.
    Concept(Concept),
    /// How a period of this one's shape is said.
    Period(&'a Period),
    /// The name a person reads of the metric named.
    Metric(&'a str),
    Condition(&'a str),
    Rule(&'a str),
    Reason(&'a Names),
    NoPrice(&'a NoPrice),
    BasisUnproven(&'a BasisUnproven),
    CurrencyUnproven(&'a CurrencyUnproven),
    Note(&'a Noted),
    StatedOtherwise(&'a StatedOtherwise),
    PriceReason(&'a fetch_analyze::Reason),
    Unstated(fetch_analyze::Unstated),
    Why(&'a Why),
    Struck(&'a Struck),
    Range(Range),
    Refusal(&'a Refusal),
    Use(Use),
}

/// Where the words a sentence is finished from are read: analyze's own
/// entries, or the ones a test plants.
pub(crate) type Entries<'a> = &'a dyn Fn(Of<'_>) -> Result<Part, Unheld>;

/// The sentence of `of` whole: each place it holds filled from `carried`.
pub(crate) fn told(
    of: Of<'_>,
    carried: &[(Place, Filling)],
    kept: Entries<'_>,
) -> Result<Words, Fault> {
    finish(
        kept(of).map_err(Fault::NotHeld)?,
        Places::Filled(carried),
        None,
    )
}

/// `place` filled with the sentence of `of`, which carries nothing.
pub(crate) fn said_in(
    place: Place,
    of: Of<'_>,
    kept: Entries<'_>,
) -> Result<(Place, Filling), Fault> {
    Ok((place, Filling::Words(told(of, &[], kept)?)))
}

/// `place` filled with the name for a reader of each of `metrics`, in order.
/// One name not yet written leaves the whole so.
pub(crate) fn metrics_in(
    place: Place,
    metrics: &[Box<str>],
    kept: Entries<'_>,
) -> Result<(Place, Filling), Fault> {
    let names = metrics
        .iter()
        .map(|metric| told(Of::Metric(metric), &[], kept))
        .collect::<Result<Vec<_>, _>>()?;
    let mut listed = Vec::new();
    for (at, name) in names.iter().enumerate() {
        let Words::Written(name) = name else {
            return Ok((place, Filling::Words(Words::NotYetWritten)));
        };
        if at > 0 {
            say(&mut listed, BETWEEN_NAMES);
        }
        append(&mut listed, name);
    }
    Ok((place, Filling::Words(Words::Written(listed))))
}

/// `place` filled with `period` as its shape says a period, each date the
/// characters the period carries.
pub(crate) fn period_in(
    place: Place,
    period: &Period,
    kept: Entries<'_>,
) -> Result<(Place, Filling), Fault> {
    let dates = match period {
        Period::Instant { at } => vec![carried_in(Place::At, at)],
        Period::Duration { start, end } => {
            vec![carried_in(Place::Start, start), carried_in(Place::End, end)]
        }
    };
    Ok((
        place,
        Filling::Words(told(Of::Period(period), &dates, kept)?),
    ))
}

/// `place` filled with `characters` as they were carried.
pub(crate) fn carried_in(place: Place, characters: &str) -> (Place, Filling) {
    (place, Filling::Characters(characters.into()))
}

/// `place` filled with a number as its source published it: its whole part
/// grouped and no digit changed where the characters state a number, and the
/// characters as they were carried where they state none.
pub(crate) fn number_in(place: Place, characters: &str) -> (Place, Filling) {
    match grouped(characters) {
        Some(grouped) => carried_in(place, grouped.characters()),
        None => carried_in(place, characters),
    }
}

/// A name may hold a comma of its own.
const BETWEEN_NAMES: &str = "; ";

const INVENTED: &str = "invented";

/// Why finishing a part the entries hold cannot fail.
pub(crate) const HELD: &str = "a test holds every part to what a sentence may hold";

/// `part` as a reader is shown it: not yet written where it is not, and
/// otherwise its words with every constant, preset and example's result
/// filled in and each place finished as `places` says. `worked` gives an
/// example's figure, for a metric's part, and is none for any other.
///
/// A place filled by words that are not yet written leaves the whole part
/// not yet written.
pub(crate) fn finish(
    part: Part,
    places: Places<'_>,
    worked: Option<Worked<'_>>,
) -> Result<Words, Fault> {
    let Part::Written(pieces) = part else {
        return Ok(Words::NotYetWritten);
    };
    let mut runs = Vec::new();
    if !lay(&mut runs, pieces, places, worked)? {
        return Ok(Words::NotYetWritten);
    }
    if runs.iter().all(blank) {
        return Err(Fault::Empty);
    }
    Ok(Words::Written(runs))
}

/// `pieces` finished after the runs so far, or false where a place among them
/// is filled by words that are not yet written.
fn lay(
    runs: &mut Vec<Run>,
    pieces: &[Piece],
    places: Places<'_>,
    worked: Option<Worked<'_>>,
) -> Result<bool, Fault> {
    for piece in pieces {
        match piece {
            Piece::Said(text) => say(runs, typed(text)?),
            Piece::Constant(stated) => say(runs, &written(*stated)?),
            Piece::Preset(setting) => say(
                runs,
                &number(&settings::preset_written(setting).ok_or(Fault::NoSuchSetting)?)?,
            ),
            Piece::Quoted { words, cited } => runs.push(Run::Quoted {
                words: (*words).into(),
                cited: (*cited).into(),
                terms_named: Vec::new(),
            }),
            Piece::Term { words, of } => runs.push(naming(words, *of)?),
            Piece::Beside(terms) => match runs.last_mut() {
                Some(Run::Quoted { terms_named, .. }) => *terms_named = explaining(terms),
                _ => return Err(Fault::BesideNoPassage),
            },
            Piece::Example(example) => append(runs, &example_said(example, worked)?),
            Piece::Place(place) => match places {
                Places::Kept(carried) if carried.contains(place) => runs.push(Run::Place(*place)),
                Places::Kept(_) => return Err(Fault::PlaceNotCarried(*place)),
                Places::Filled(fillings) => {
                    match fillings.iter().find(|(filled, _)| filled == place) {
                        None => return Err(Fault::PlaceNotCarried(*place)),
                        Some((_, Filling::Characters(characters))) => say(runs, characters),
                        Some((_, Filling::Words(Words::NotYetWritten))) => {
                            return Ok(false);
                        }
                        Some((_, Filling::Words(Words::Written(filled)))) => {
                            append(runs, filled);
                        }
                    }
                }
            },
            Piece::Shared(shared) => {
                if !lay(runs, shared, places, worked)? {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}

/// A part that holds no place and no example.
pub(crate) fn plain(part: Part) -> Result<Words, Fault> {
    finish(part, Places::Kept(&[]), None)
}

/// `text` after the tool's own words so far.
fn say(runs: &mut Vec<Run>, text: &str) {
    match runs.last_mut() {
        Some(Run::Said(said)) => *said = [said, text].concat().into(),
        _ => runs.push(Run::Said(text.into())),
    }
}

/// `words` after the runs so far.
fn append(runs: &mut Vec<Run>, words: &[Run]) {
    for run in words {
        match run {
            Run::Said(text) => say(runs, text),
            Run::Quoted { .. } | Run::Term { .. } | Run::Place(_) => runs.push(run.clone()),
        }
    }
}

fn blank(run: &Run) -> bool {
    match run {
        Run::Said(text) | Run::Quoted { words: text, .. } | Run::Term { words: text, .. } => {
            text.trim().is_empty()
        }
        Run::Place(_) => false,
    }
}

/// `words` as they use `of`. A term is named by words, and never by none.
fn naming(words: &str, of: Term) -> Result<Run, Fault> {
    if words.trim().is_empty() {
        return Err(Fault::Empty);
    }
    Ok(Run::Term {
        words: typed(words)?.into(),
        explained_by: of.explained_by(),
    })
}

/// `text`, where it is words a sentence may hold as typed.
fn typed(text: &str) -> Result<&str, Fault> {
    if text.contains(['`', '_']) {
        return Err(Fault::NameFromTheCode);
    }
    if numbers(text)
        .iter()
        .any(|number| !matches!(*number, "0" | "1"))
    {
        return Err(Fault::NumberTyped);
    }
    Ok(text)
}

/// Each number `text` holds, as its characters: a run of digits, taking in
/// a point or a comma that stands between two of them.
fn numbers(text: &str) -> Vec<&str> {
    let characters: Vec<(usize, char)> = text.char_indices().collect();
    let digit = |at: usize| characters.get(at).is_some_and(|(_, c)| c.is_numeric());
    let within = |at: usize| {
        digit(at)
            || (characters
                .get(at)
                .is_some_and(|(_, c)| matches!(c, '.' | ','))
                && digit(at + 1))
    };
    let mut found = Vec::new();
    let mut at = 0;
    while at < characters.len() {
        if !digit(at) {
            at += 1;
            continue;
        }
        let mut end = at + 1;
        while within(end) {
            end += 1;
        }
        let from = characters[at].0;
        let to = characters.get(end).map_or(text.len(), |(byte, _)| *byte);
        found.push(&text[from..to]);
        at = end;
    }
    found
}

/// A constant as a reader is shown it: a number as [`number`] writes one,
/// and a month by its name.
fn written(stated: Stated) -> Result<Box<str>, Fault> {
    match stated {
        Stated::Decimal(characters) => number(characters),
        Stated::Count(count) => number(&count.to_string()),
        Stated::Month(place) => month_at(place).map(Into::into).ok_or(Fault::NoSuchMonth),
    }
}

/// The name of the month at `place` in the year, the first at one.
fn month_at(place: u32) -> Option<&'static str> {
    let before = usize::try_from(place.checked_sub(1)?).ok()?;
    MONTH_NAMES.get(before).copied()
}

/// A number the tool fills in that has no shorter form, with its whole part
/// grouped and no digit changed.
fn number(characters: &str) -> Result<Box<str>, Fault> {
    grouped(characters)
        .map(|grouped| grouped.characters().into())
        .ok_or(Fault::NotANumber)
}

fn example_said(example: &Example, worked: Option<Worked<'_>>) -> Result<Vec<Run>, Fault> {
    let says_invented = example.said.iter().any(|told| match told {
        Told::Said(text) | Told::Term { words: text, .. } => text.to_lowercase().contains(INVENTED),
        Told::Shown(_) | Told::Result => false,
    });
    if !says_invented {
        return Err(Fault::ExampleNotSaidInvented);
    }
    let figure =
        worked.ok_or(Fault::ExampleOfNoMetric)?(example).ok_or(Fault::ExampleGivesNoFigure)?;
    let mut runs = Vec::new();
    for told in example.said {
        match told {
            Told::Said(text) => say(&mut runs, typed(text)?),
            Told::Term { words, of } => runs.push(naming(words, *of)?),
            Told::Shown(invented) => say(&mut runs, &number(invented.number())?),
            Told::Result => say(&mut runs, &figure),
        }
    }
    Ok(runs)
}

#[cfg(test)]
mod tests {
    use super::{
        Dated, Example, Fault, Filling, Invented, Part, Piece, Place, Places, Run, Stated, Told,
        Words, finish, numbers, plain,
    };
    use crate::constants::calendar::{MONTH_NAMES, MONTHS};
    use crate::constants::select_blue_chip::SELECT_BLUE_CHIP_YEARS;
    use crate::terms::{ExplainedBy, Term};
    use vfi_contracts::canonical_concepts::Concept;

    /// A part of the pieces a test puts together as it runs.
    fn part(pieces: Vec<Piece>) -> Part {
        Part::Written(Box::leak(pieces.into_boxed_slice()))
    }

    fn said(words: &Words) -> String {
        match words {
            Words::NotYetWritten => panic!("the part is not yet written"),
            Words::Written(runs) => runs
                .iter()
                .map(|run| match run {
                    Run::Said(text) => text.to_string(),
                    Run::Quoted { words, cited, .. } => format!("<{words}|{cited}>"),
                    Run::Term { words, .. } => format!("[{words}]"),
                    Run::Place(place) => format!("{{{place:?}}}"),
                })
                .collect(),
        }
    }

    #[test]
    fn a_part_not_yet_written_is_handed_back_as_that_and_never_as_a_blank() {
        assert_eq!(plain(Part::NotYetWritten), Ok(Words::NotYetWritten));
        assert_eq!(
            finish(Part::NotYetWritten, Places::Filled(&[]), None),
            Ok(Words::NotYetWritten)
        );
    }

    #[test]
    fn a_part_written_as_no_words_is_refused() {
        for empty in [
            Part::Written(&[]),
            Part::Written(&[Piece::Said("")]),
            Part::Written(&[Piece::Said("  "), Piece::Said("\n")]),
            Part::Written(&[Piece::Quoted {
                words: " ",
                cited: "an invented page",
            }]),
        ] {
            assert_eq!(plain(empty), Err(Fault::Empty), "{empty:?}");
        }
    }

    #[test]
    fn typed_words_hold_zero_and_one_and_no_other_number() {
        for held in [
            "An invented sentence with no number.",
            "Below 1, and never below 0.",
            "It is 0 or it is 1.",
        ] {
            assert!(plain(part(vec![Piece::Said(held)])).is_ok(), "{held}");
        }
        for refused in [
            "An invented 2.",
            "Above 10 it is invented.",
            "An invented 0.5 of it.",
            "An invented 1,000.",
            "An invented 01.",
            "An invented 1.0.",
            "Invented, to the power \u{b2}.",
            "An invented \u{bd} of it.",
        ] {
            assert_eq!(
                plain(part(vec![Piece::Said(refused)])),
                Err(Fault::NumberTyped),
                "{refused}"
            );
        }
    }

    #[test]
    fn the_numbers_of_a_text_are_read_whole() {
        assert_eq!(numbers("no number"), Vec::<&str>::new());
        assert_eq!(numbers("1, and 0."), ["1", "0"]);
        assert_eq!(numbers("0.25 of 1,000.5, then 7"), ["0.25", "1,000.5", "7"]);
        assert_eq!(numbers("12"), ["12"]);
    }

    #[test]
    fn typed_words_hold_no_name_from_the_code() {
        for refused in [
            "An invented gross_margin is high.",
            "It is `declined` here.",
            "An invented zero_revenue.",
        ] {
            assert_eq!(
                plain(part(vec![Piece::Said(refused)])),
                Err(Fault::NameFromTheCode),
                "{refused}"
            );
        }
    }

    #[test]
    fn a_constant_is_filled_from_its_definition_and_grouped() {
        let part = Part::Written(&[
            Piece::Said("An invented sentence over "),
            Piece::Constant(Stated::Count(SELECT_BLUE_CHIP_YEARS)),
            Piece::Said(" years, at "),
            Piece::Constant(Stated::Decimal("1234.50")),
            Piece::Said(" and "),
            Piece::Constant(Stated::Count(1_000_000)),
            Piece::Said("."),
        ]);
        assert_eq!(
            said(&plain(part).expect("every piece is one a sentence may hold")),
            format!(
                "An invented sentence over {SELECT_BLUE_CHIP_YEARS} years, at 1,234.50 and 1,000,000."
            )
        );
        assert_eq!(
            plain(Part::Written(&[Piece::Constant(Stated::Decimal("a half"))])),
            Err(Fault::NotANumber)
        );
    }

    #[test]
    fn a_month_is_said_by_the_name_of_its_place_in_the_year() {
        let month = |place| plain(part(vec![Piece::Constant(Stated::Month(place))]));
        let names: Vec<String> = (1..=MONTHS)
            .map(|place| said(&month(place).expect("the year has the place")))
            .collect();
        assert_eq!(names, MONTH_NAMES);
        for (at, name) in names.iter().enumerate() {
            assert_eq!(
                names.iter().position(|other| other == name),
                Some(at),
                "{name}"
            );
        }
        for outside in [0, MONTHS + 1, u32::MAX] {
            assert_eq!(month(outside), Err(Fault::NoSuchMonth), "{outside}");
        }
    }

    #[test]
    fn a_preset_is_filled_from_the_settings_layer() {
        let part = Part::Written(&[
            Piece::Said("An invented sentence at "),
            Piece::Preset("dividend_streak_years"),
            Piece::Said(" years."),
        ]);
        let streak = crate::settings::Settings::preset().used()[0].value.clone();
        assert_eq!(
            said(&plain(part).expect("the setting is one of the settings")),
            format!("An invented sentence at {streak} years.")
        );
        assert_eq!(
            plain(Part::Written(&[Piece::Preset("an_invented_setting")])),
            Err(Fault::NoSuchSetting)
        );
    }

    #[test]
    fn a_quotation_holds_the_sources_own_numbers_and_is_given_as_the_sources() {
        let part = Part::Written(&[
            Piece::Said("An invented source has it so: "),
            Piece::Quoted {
                words: "an invented level of 2.5 or more, 9 years in 12",
                cited: "an invented page 42",
            },
        ]);
        assert_eq!(
            plain(part),
            Ok(Words::Written(vec![
                Run::Said("An invented source has it so: ".into()),
                Run::Quoted {
                    words: "an invented level of 2.5 or more, 9 years in 12".into(),
                    cited: "an invented page 42".into(),
                    terms_named: Vec::new(),
                },
            ]))
        );
    }

    #[test]
    fn a_part_names_each_term_it_uses_once_in_the_order_they_first_stand() {
        let quoted = Piece::Quoted {
            words: "an invented passage on margins and shares",
            cited: "an invented page",
        };
        let words = plain(part(vec![
            Piece::Said("An invented sentence on "),
            Piece::Term {
                words: "working capital",
                of: Term::WorkingCapital,
            },
            Piece::Said(": "),
            quoted,
            Piece::Beside(&[Term::Margin, Term::CurrentAssets, Term::WorkingCapital]),
            Piece::Said(", and "),
            Piece::Term {
                words: "Margins",
                of: Term::Margin,
            },
            Piece::Said(" again."),
        ]))
        .expect("the part holds what a part may");
        assert_eq!(
            said(&words),
            "An invented sentence on [working capital]: \
             <an invented passage on margins and shares|an invented page>, and [Margins] again."
        );
        assert_eq!(
            words.terms_named(),
            [
                ExplainedBy::Term("working_capital"),
                ExplainedBy::Term("margin"),
                ExplainedBy::Concept(Concept::CurrentAssets),
            ]
        );
        assert_eq!(Words::NotYetWritten.terms_named(), []);

        for astray in [
            vec![Piece::Beside(&[Term::Margin])],
            vec![quoted, Piece::Said(", "), Piece::Beside(&[Term::Margin])],
        ] {
            assert_eq!(plain(part(astray)), Err(Fault::BesideNoPassage));
        }
    }

    /// A sentence parts share is finished, and refused, as its pieces are where
    /// a part holds each itself.
    #[test]
    fn a_shared_sentence_reads_as_its_pieces_do() {
        const PASSAGE: Piece = Piece::Quoted {
            words: "an invented passage on margins",
            cited: "an invented page",
        };
        const TERM: Piece = Piece::Term {
            words: "margin",
            of: Term::Margin,
        };
        let shared: [&[Piece]; 9] = [
            &[Piece::Said("an invented "), TERM, Piece::Said(". ")],
            &[PASSAGE, Piece::Beside(&[Term::Margin, Term::Share])],
            &[Piece::Shared(&[Piece::Said("an invented "), TERM])],
            &[Piece::Said("of "), Piece::Place(Place::Concept)],
            &[Piece::Place(Place::Date)],
            &[Piece::Said("an invented 2")],
            &[Piece::Beside(&[Term::Margin])],
            &[Piece::Preset("an_invented_setting")],
            &[Piece::Example(EXAMPLE)],
        ];
        let filled = [(Place::Concept, Filling::Words(Words::NotYetWritten))];
        for pieces in shared {
            let within = |middle: &[Piece]| {
                let ends = [Piece::Said("First, "), Piece::Said("and last.")];
                part([&ends[..1], middle, &ends[1..]].concat())
            };
            let (whole, apart) = (within(&[Piece::Shared(pieces)]), within(pieces));
            for places in [
                Places::Kept(&[]),
                Places::Kept(&[Place::Concept]),
                Places::Filled(&filled),
            ] {
                assert_eq!(
                    finish(whole, places, None),
                    finish(apart, places, None),
                    "{pieces:?}"
                );
            }
        }
        for empty in [&[][..], &[Piece::Said(" ")]] {
            assert_eq!(plain(part(vec![Piece::Shared(empty)])), Err(Fault::Empty));
        }

        let twice = plain(part(vec![
            Piece::Shared(shared[0]),
            Piece::Shared(shared[0]),
        ]))
        .expect("the part holds what a part may");
        assert_eq!(said(&twice), "an invented [margin]. an invented [margin]. ");
        assert_eq!(twice.terms_named(), [ExplainedBy::Term("margin")]);
    }

    #[test]
    fn a_sentence_filled_into_another_brings_the_terms_it_names() {
        let named = plain(Part::Written(&[
            Piece::Said("an invented "),
            Piece::Term {
                words: "margin",
                of: Term::Margin,
            },
        ]))
        .expect("the part holds what a part may");
        let whole = finish(
            Part::Written(&[Piece::Said("On "), Piece::Place(Place::Metric)]),
            Places::Filled(&[(Place::Metric, Filling::Words(named))]),
            None,
        )
        .expect("the place is filled");
        assert_eq!(said(&whole), "On an invented [margin]");
        assert_eq!(whole.terms_named(), [ExplainedBy::Term("margin")]);
    }

    #[test]
    fn a_place_is_kept_filled_or_refused() {
        let part = Part::Written(&[
            Piece::Said("An invented sentence on "),
            Piece::Place(Place::Date),
            Piece::Said(" of "),
            Piece::Place(Place::Concept),
            Piece::Said("."),
        ]);
        let kept = finish(part, Places::Kept(&[Place::Date, Place::Concept]), None)
            .expect("each place is carried");
        assert_eq!(said(&kept), "An invented sentence on {Date} of {Concept}.");

        assert_eq!(
            finish(part, Places::Kept(&[Place::Date]), None),
            Err(Fault::PlaceNotCarried(Place::Concept))
        );

        let date = (Place::Date, Filling::Characters("2024-12-31".into()));
        let name = |words| (Place::Concept, Filling::Words(words));
        let filled = finish(
            part,
            Places::Filled(&[
                date.clone(),
                name(Words::Written(vec![Run::Said("an invented name".into())])),
            ]),
            None,
        )
        .expect("each place is filled");
        assert_eq!(
            filled,
            Words::Written(vec![Run::Said(
                "An invented sentence on 2024-12-31 of an invented name.".into()
            )])
        );

        assert_eq!(
            finish(
                part,
                Places::Filled(&[date.clone(), name(Words::NotYetWritten)]),
                None
            ),
            Ok(Words::NotYetWritten)
        );
        assert_eq!(
            finish(part, Places::Filled(&[date]), None),
            Err(Fault::PlaceNotCarried(Place::Concept))
        );
    }

    const EXAMPLE: Example = Example {
        said: &[
            Told::Said("In an invented year, a profit of "),
            Told::Shown(Invented::Amount {
                of: Concept::GrossProfit,
                at: Dated::Over("2024-01-01", "2024-12-31"),
                amount: "4000",
            }),
            Told::Said(" gives "),
            Told::Result,
            Told::Said("."),
        ],
        unshown: &[],
        at: Dated::Over("2024-01-01", "2024-12-31"),
    };

    #[test]
    fn an_example_shows_its_amounts_and_the_figure_it_is_handed() {
        let part = Part::Written(&[Piece::Example(EXAMPLE)]);
        let worked = |example: &Example| {
            assert_eq!(*example, EXAMPLE);
            Some("0.400".into())
        };
        assert_eq!(
            said(&finish(part, Places::Kept(&[]), Some(&worked)).expect("the example is worked")),
            "In an invented year, a profit of 4,000 gives 0.400."
        );

        const NAMING: Example = Example {
            said: &[
                Told::Said("In an invented year, a "),
                Told::Term {
                    words: "profit",
                    of: Term::Profit,
                },
                Told::Said(" gives "),
                Told::Result,
            ],
            ..EXAMPLE
        };
        let named = finish(
            Part::Written(&[Piece::Example(NAMING)]),
            Places::Kept(&[]),
            Some(&|_| Some("0.400".into())),
        )
        .expect("the example is worked");
        assert_eq!(said(&named), "In an invented year, a [profit] gives 0.400");
        assert_eq!(named.terms_named(), [ExplainedBy::Term("profit")]);
    }

    #[test]
    fn an_example_no_derivation_works_is_refused() {
        let part = Part::Written(&[Piece::Example(EXAMPLE)]);
        assert_eq!(plain(part), Err(Fault::ExampleOfNoMetric));
        assert_eq!(
            finish(part, Places::Kept(&[]), Some(&|_| None)),
            Err(Fault::ExampleGivesNoFigure)
        );
    }

    #[test]
    fn an_example_that_does_not_say_it_is_invented_or_types_a_number_is_refused() {
        let worked = |_: &Example| Some("0.400".into());
        let unsaid = Example {
            said: &[Told::Said("In a year it gives "), Told::Result],
            ..EXAMPLE
        };
        assert_eq!(
            finish(
                part(vec![Piece::Example(unsaid)]),
                Places::Kept(&[]),
                Some(&worked)
            ),
            Err(Fault::ExampleNotSaidInvented)
        );
        let typed = Example {
            said: &[
                Told::Said("An invented profit of 4000 gives "),
                Told::Result,
            ],
            ..EXAMPLE
        };
        assert_eq!(
            finish(
                part(vec![Piece::Example(typed)]),
                Places::Kept(&[]),
                Some(&worked)
            ),
            Err(Fault::NumberTyped)
        );
        let unread = Example {
            said: &[
                Told::Said("An invented profit of "),
                Told::Shown(Invented::Amount {
                    of: Concept::GrossProfit,
                    at: Dated::Over("2024-01-01", "2024-12-31"),
                    amount: "a lot",
                }),
            ],
            ..EXAMPLE
        };
        assert_eq!(
            finish(
                part(vec![Piece::Example(unread)]),
                Places::Kept(&[]),
                Some(&worked)
            ),
            Err(Fault::NotANumber)
        );
    }
}
