//! Where each figure of a series stands in a drawing of it: a whole number of
//! steps from a zero line, with the range, the line and the height the
//! drawing is made by.
//!
//! The places are worked out from the figures as written when a view is made,
//! and are kept nowhere. Nothing analyze computes reads one: the types here
//! offer whole numbers and characters for showing, and no function takes one
//! in. The rule is `docs/adr/what-each-view-shows-and-how-it-is-laid-out.md`'s,
//! under "A trend", read for a series on both sides of zero by the ruling in
//! `sessions/2026-12-29-decider-1.md`, "M7-29's escalation, answered".

use std::cmp::Ordering;
use std::fmt;

use vfi_contracts::canonical_concepts::SourceTag;

use super::natural::Natural;
use super::shorter::{Figure, Kind, grouped, kind_of, shown};
use super::{Number, rounded};
use crate::constants::figure::RADIX;
use crate::settings::ShownDigits;
use crate::words::{Part, Piece, Sentence};

/// What a series is of, which says whether it is placed and how the ends of
/// its range are shown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SeriesOf<'name> {
    /// A figure analyze wrote, as [`shorter`](super::shorter::shorter) is
    /// told of one.
    Figure(Figure<'name>),
    /// An amount of a statement, as its source published it.
    Amount,
}

/// One figure of a series, as a caller hands it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Written<'series> {
    /// Its characters, in the reading grammar.
    pub figure: &'series str,
    /// Every tag it was read from, each with the currency code of its fact.
    /// A figure analyze wrote has none, and neither has an amount set another
    /// way than by reading: such a figure is handed no code.
    pub source_tags: &'series [SourceTag],
}

impl<'series> Written<'series> {
    /// The currency code each of its tags carries, or none for a tag that
    /// carries none, as for a figure with no tag.
    fn codes(self) -> impl Iterator<Item = Option<&'series str>> {
        let untagged = self.source_tags.is_empty().then_some(None);
        self.source_tags
            .iter()
            .map(|tag| tag.currency.as_deref())
            .chain(untagged)
    }
}

/// What a series is handed back as.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Places {
    Placed(Plot),
    /// The series is of a whole number that counts. It has no place and no
    /// range, and its numbers are shown as written.
    ACount,
    /// The figures were not all handed the same currency code, and two
    /// currencies share no scale. One figure whose own tags carry two codes is
    /// enough, and a figure handed none, beside one handed a code, differs from
    /// it. There is no place and no range.
    InMoreThanOneCurrency,
}

impl Places {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Places::Placed(_) => "placed",
            Places::ACount => "counted",
            Places::InMoreThanOneCurrency => IN_MORE_THAN_ONE_CURRENCY.name,
        }
    }

    /// What a reader is told of why the series is not drawn, or none where
    /// nothing of it is missing.
    pub(crate) fn undrawn(&self) -> Option<&'static Sentence> {
        match self {
            Places::Placed(_) | Places::ACount => None,
            Places::InMoreThanOneCurrency => Some(&IN_MORE_THAN_ONE_CURRENCY),
        }
    }
}

/// Every reason a series is not drawn, each once.
pub(crate) const UNDRAWN: &[&Sentence] = &[&IN_MORE_THAN_ONE_CURRENCY];

const IN_MORE_THAN_ONE_CURRENCY: Sentence = Sentence {
    name: "in_more_than_one_currency",
    carries: &[],
    // `what-each-view-shows-and-how-it-is-laid-out.md`, "A series in more than
    // one currency is not placed". "Not all known", since a figure handed no
    // code differs from one handed a code, by the ruling in
    // `sessions/2026-12-29-decider-1.md`: "Not known is not the same."
    said: Part::Written(&[Piece::Said(
        "Not drawn: these amounts are not all known to be in one currency, so no one scale fits \
         them. The amounts themselves are still shown.",
    )]),
    account: Some(Part::Written(&[
        // The same record, under "What the shell does": "One column for each
        // year", from a range that always holds zero.
        Piece::Said(
            "A drawing of a company's amounts over the years stands them side by side on one \
             scale, so that the length of each bar says how large its amount is. ",
        ),
        // The same record: "two currencies share no scale".
        Piece::Said(
            "That works only where every amount is in the same currency, such as US dollars. \
             Here the amounts are not all known to be. ",
        ),
        // The same record: "A filer's amounts may change currency between
        // years". `figures-in-two-currencies-without-a-price.md`, under "The
        // rule": one amount "read from source tags of two codes", and an
        // asserted one that "states no code".
        Piece::Said(
            "A company can change the currency it reports in, one amount can be made up of parts \
             in different currencies, or the tool can have an amount with no currency stated for \
             it. ",
        ),
        // That record, "In plain words": "Converting would need an exchange
        // rate for each date, from a source the tool does not have."
        Piece::Said(
            "Putting them all in one currency would need an exchange rate for each date, from a \
             source the tool does not have. ",
        ),
        // The views' record: "The years' amounts are still shown as numbers."
        Piece::Said("So nothing is drawn. The amounts themselves are still shown."),
    ])),
};

/// A series placed. Its places and its range are for showing, and are handed
/// to no function of analyze.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plot {
    least: End,
    greatest: End,
    places: Vec<Option<Place>>,
    line: u32,
    height: u64,
}

impl Plot {
    /// The lower end of the range: zero, or the lowest figure where that is
    /// below zero.
    pub fn least(&self) -> &End {
        &self.least
    }

    /// The upper end of the range: zero, or the highest figure where that is
    /// above zero.
    pub fn greatest(&self) -> &End {
        &self.greatest
    }

    /// The place of each figure, in the order the series was handed in, with
    /// none where it held an absence.
    pub fn places(&self) -> &[Option<Place>] {
        &self.places
    }

    /// How many steps the zero line stands from the foot of the plot.
    pub fn line(&self) -> u32 {
        self.line
    }

    /// How many steps tall the plot is: those below the line and those above
    /// it together. It is the count handed in for a series on one side of
    /// zero and for zeros or absences alone, and more than the count and at
    /// most twice it for a series on both sides.
    pub fn height(&self) -> u64 {
        self.height
    }
}

/// One end of a range: a figure as written, and as a reader is shown it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct End {
    written: Box<str>,
    shown: Box<str>,
    states_another_number: bool,
}

impl End {
    /// The characters of the figure, as they were handed in. Zero is written
    /// as a figure is.
    pub fn written(&self) -> &str {
        &self.written
    }

    /// The characters a view shows: the shorter form of a figure that has
    /// one, and an amount with its whole part grouped. They can be outside
    /// the reading grammar.
    pub fn shown(&self) -> &str {
        &self.shown
    }

    /// Whether the characters shown state another number than the figure
    /// does, as its shorter form says.
    pub fn states_another_number(&self) -> bool {
        self.states_another_number
    }

    fn of(written: &str, form: Form, digits: ShownDigits) -> End {
        const READ: &str = "the series was read by the one reader";
        let (shown, states_another_number) = match form {
            Form::Of(kind) => {
                let shorter = shown(written, kind, digits).expect(READ);
                (shorter.characters().into(), shorter.states_another_number())
            }
            Form::Grouped => (grouped(written).expect(READ).characters().into(), false),
        };
        End {
            written: written.into(),
            shown,
            states_another_number,
        }
    }
}

/// Where a figure stands: a whole number of steps from the zero line, above
/// it or below.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Place {
    below: bool,
    steps: u32,
}

impl Place {
    const ON_THE_LINE: Place = Place {
        below: false,
        steps: 0,
    };

    /// How many steps from the zero line: none for zero, one or more for any
    /// other figure, and never more than the count handed in.
    pub fn steps(&self) -> u32 {
        self.steps
    }

    /// Whether it stands below the line, which is where the figure is below
    /// zero.
    pub fn below(&self) -> bool {
        self.below
    }

    /// Where `figure` stands by a step worth `step`, which is above zero: to
    /// the nearest whole step with a tie away from zero, as a figure is
    /// rounded, and at least one step where the figure is not zero.
    fn by(figure: &Number, step: &Number) -> Place {
        let (whole, left, divisor) = figure
            .absolute()
            .divided(step)
            .expect("a step is not zero")
            .floor_scaled(0);
        let nearest = rounded(whole, &left, &divisor);
        let steps = match figure.sign() {
            Ordering::Equal => nearest,
            Ordering::Less | Ordering::Greater => nearest.max(Natural::one()),
        };
        Place {
            below: figure.sign() == Ordering::Less,
            steps: counted(&steps),
        }
    }
}

/// Why a series is refused. Each is a broken call and no state of the data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefusedSeries {
    /// The catalogue holds no metric of the name handed in. The name is never
    /// taken for some unit.
    NoSuchMetric,
    /// The count of steps is below one. It is never clamped.
    NoSteps,
    /// The characters of a figure are outside the reading grammar, so they
    /// state no number. A shorter form and a grouped form can be.
    NotANumber,
}

impl fmt::Display for RefusedSeries {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            RefusedSeries::NoSuchMetric => "the catalogue holds no metric of that name",
            RefusedSeries::NoSteps => "the count of steps is below one",
            RefusedSeries::NotANumber => {
                "the characters of a figure are outside the reading grammar"
            }
        })
    }
}

impl std::error::Error for RefusedSeries {}

/// The places of `series`, the written figures of one thing in order, each a
/// figure or an absence, which is `of`, drawn `steps` steps fine, with the
/// ends of its range shown to `digits` significant digits; or why the series
/// is refused.
///
/// Every figure is read by the one reader, as the exact number its characters
/// state, and every comparison is made on those numbers. A series of a whole
/// number that counts is not placed, and neither is one whose figures were
/// not all handed the same currency code, by every tag of each. For any other:
///
/// - the range holds zero: its least is zero or the lowest figure, and its
///   greatest zero or the highest. Each end is handed back as it was handed
///   in, the first of equals, with its shorter form, or grouped where it is
///   an amount, which has none;
/// - one step is worth the distance from zero of the figure farthest from it,
///   over `steps`, so that figure stands `steps` from the line;
/// - each figure stands on its own side of the zero line, as many of that
///   one step from it as its distance from zero is worth: to the nearest
///   whole step with a tie away from zero, as a figure is rounded, and at
///   least one step where it is not zero. So no place passes `steps`;
/// - an absence has no place;
/// - the zero line stands as many steps from the foot as the lowest figure's
///   place below it, and at the foot where no figure is below zero;
/// - the plot is as tall as the steps below the line and the steps above it
///   together, and `steps` tall where the series holds zeros or absences
///   alone.
///
/// It reads nothing but what it is handed, and keeps nothing.
pub fn places(
    series: &[Option<Written<'_>>],
    of: SeriesOf<'_>,
    steps: u32,
    digits: ShownDigits,
) -> Result<Places, RefusedSeries> {
    let form = match of {
        SeriesOf::Figure(what) => Form::Of(kind_of(what).ok_or(RefusedSeries::NoSuchMetric)?),
        SeriesOf::Amount => Form::Grouped,
    };
    placed(series, form, steps, digits)
}

/// How the ends of a range are shown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Form {
    Of(Kind),
    Grouped,
}

/// A figure of a series with the number its characters state.
struct Read<'series> {
    written: Written<'series>,
    number: Number,
}

fn placed(
    series: &[Option<Written<'_>>],
    form: Form,
    steps: u32,
    digits: ShownDigits,
) -> Result<Places, RefusedSeries> {
    if steps < 1 {
        return Err(RefusedSeries::NoSteps);
    }
    let series = series
        .iter()
        .map(|at| {
            at.map(|written| {
                Number::read(written.figure)
                    .map(|number| Read { written, number })
                    .ok_or(RefusedSeries::NotANumber)
            })
            .transpose()
        })
        .collect::<Result<Vec<Option<Read<'_>>>, RefusedSeries>>()?;
    if form == Form::Of(Kind::AsWritten) {
        return Ok(Places::ACount);
    }
    let figures = || series.iter().flatten();
    let mut codes = figures().flat_map(|figure| figure.written.codes());
    if let Some(first) = codes.next()
        && codes.any(|code| code != first)
    {
        return Ok(Places::InMoreThanOneCurrency);
    }

    let lowest = figures()
        .min_by(|one, other| one.number.cmp(&other.number))
        .filter(|lowest| lowest.number.sign() == Ordering::Less);
    // The last of equals is the greatest `max_by` hands back, so the series
    // is read from its end to take the first.
    let highest = figures()
        .rev()
        .max_by(|one, other| one.number.cmp(&other.number))
        .filter(|highest| highest.number.sign() == Ordering::Greater);
    let step = lowest
        .iter()
        .chain(&highest)
        .map(|outermost| outermost.number.absolute())
        .max()
        .map(|farthest| {
            farthest
                .divided(&Number::of(
                    false,
                    Natural::of(u64::from(steps)),
                    Natural::one(),
                ))
                .expect("a count of one or more is not zero")
        });

    // With no step every figure is zero, and zero stands on the line.
    let place = |figure: &Read<'_>| {
        step.as_ref()
            .map_or(Place::ON_THE_LINE, |step| Place::by(&figure.number, step))
    };
    let reach = |outermost: Option<&Read<'_>>| outermost.map_or(Place::ON_THE_LINE, place).steps;
    let line = reach(lowest);
    let height = match step {
        Some(_) => u64::from(line) + u64::from(reach(highest)),
        None => u64::from(steps),
    };
    let zero = Number::zero().written();
    let end = |outermost: Option<&Read<'_>>| {
        End::of(
            outermost.map_or(&zero, |outermost| outermost.written.figure),
            form,
            digits,
        )
    };

    Ok(Places::Placed(Plot {
        least: end(lowest),
        greatest: end(highest),
        places: series.iter().map(|at| at.as_ref().map(place)).collect(),
        line,
        height,
    }))
}

/// The whole number a place's steps are handed back as. A place never passes
/// the count of steps, so it is never too great for one.
fn counted(steps: &Natural) -> u32 {
    steps
        .digits()
        .iter()
        .rev()
        .try_fold(0, |counted: u32, digit| {
            counted.checked_mul(RADIX)?.checked_add(*digit)
        })
        .expect("no place passes the count of steps")
}

#[cfg(test)]
mod tests {
    use super::{Form, Kind, Places, Written, placed};
    use crate::settings::ShownDigits;

    fn plot(figures: &[&str], kind: Kind) -> super::Plot {
        let series: Vec<_> = figures
            .iter()
            .map(|figure| {
                Some(Written {
                    figure,
                    source_tags: &[],
                })
            })
            .collect();
        let digits = ShownDigits::of(3).expect("the count is in the domain");
        match placed(&series, Form::Of(kind), 8, digits) {
            Ok(Places::Placed(plot)) => plot,
            other => panic!("the series is not placed: {other:?}"),
        }
    }

    /// No entry of the catalogue states "per hundred" yet, so only a kind
    /// handed in here reaches a range written so.
    #[test]
    fn a_range_per_hundred_is_written_per_hundred_at_each_end_and_placed_as_any_other() {
        let figures = ["-0.05", "0.1841236", "0.0921"];
        let per_hundred = plot(&figures, Kind::PerHundred);
        assert_eq!(
            (per_hundred.least().written(), per_hundred.least().shown()),
            ("-0.05", "-5.00%")
        );
        assert_eq!(
            (
                per_hundred.greatest().written(),
                per_hundred.greatest().shown()
            ),
            ("0.1841236", "18.4%")
        );
        assert!(!per_hundred.least().states_another_number());
        assert!(per_hundred.greatest().states_another_number());

        let fraction = plot(&figures, Kind::Shorter);
        assert_eq!(per_hundred.places(), fraction.places());
        assert_eq!(per_hundred.line(), fraction.line());
        assert_eq!(per_hundred.height(), fraction.height());

        let above = plot(&["0.25", "0.5"], Kind::PerHundred);
        assert_eq!(
            (above.least().written(), above.least().shown()),
            ("0", "0%")
        );
    }
}
