//! What a reader is shown in place of a figure's full characters: its shorter
//! form, and the grouping of a whole part by itself.
//!
//! A shorter form is written from the figure when a view is made, and is kept
//! nowhere. It is a rounding of the figure as written, and not of the exact
//! number the figure was rounded from, so it can differ by one in its last
//! digit from one rounding of that number. Nothing analyze computes reads a
//! form: the types here offer characters for showing, and no function takes
//! one in. The rule, whole, is
//! `docs/adr/how-a-figure-is-written-shorter-for-a-reader.md`'s.

use std::cmp::Ordering;
use std::fmt;

use super::natural::Natural;
use super::{Number, rounded};
use crate::constants::figure::{DIGITS_IN_A_GROUP, PER_HUNDRED, RADIX, SIGNIFICANT_DIGITS};
use crate::metrics;
use crate::settings::ShownDigits;
use crate::words::{Part, Piece, Stated};

/// What tells a reader that a figure shown is rounded, and that the full
/// figure stands behind it. It is said once, for every figure, and never per
/// metric.
pub(crate) const ROUNDED: Part = Part::Written(&[
    // The record this file's head names, "The shorter form, whole", 3 and 4.
    Piece::Said(
        "Rounding takes the full figure to the nearest number that fits the digits shown, and a \
         figure exactly halfway between two goes to the one further from zero. A figure is never \
         rounded further than to a whole number, so a large one can show more digits. ",
    ),
    // "What a reader is told", its last item, and "How the full figure stays
    // reachable". A figure of fewer digits is written with those it has.
    Piece::Said("The tool keeps the full figure, of up to "),
    Piece::Constant(Stated::Count(SIGNIFICANT_DIGITS as usize)),
    Piece::Said(" digits, and can show it."),
]);

const MINUS: char = '-';
const POINT: char = '.';
const ZERO: char = '0';
const GROUP_MARK: char = ',';
const PERCENT: char = '%';

/// What a figure is, which says how its shorter form is written.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Figure<'name> {
    /// A metric's figure, by the name the catalogue holds the metric under.
    Metric(&'name str),
    /// A ranking's score, a fraction of one.
    Score,
    /// A criterion's share, a fraction of one.
    Share,
}

/// How a figure is shown to a reader.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Kind {
    /// A whole number that counts, shown as the characters written.
    AsWritten,
    /// Shortened, at the scale the figure is written at.
    Shorter,
    /// Shortened, and written per hundred: a fraction of one whose entry says
    /// so.
    PerHundred,
}

/// A figure's shorter form. It offers its characters for showing and is
/// handed to no function of analyze.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Shorter {
    characters: Box<str>,
    states_another_number: bool,
}

impl Shorter {
    /// The characters a view shows. One written per hundred or with a group
    /// mark is outside the reading grammar.
    pub fn characters(&self) -> &str {
        &self.characters
    }

    /// Whether the characters state another number than the figure does. For
    /// a form written per hundred, the number compared is the one before it
    /// was multiplied.
    pub fn states_another_number(&self) -> bool {
        self.states_another_number
    }
}

/// The characters of a number with its whole part grouped and nothing else
/// changed. It offers its characters for showing and is handed to no function
/// of analyze.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grouped {
    characters: Box<str>,
}

impl Grouped {
    /// The characters a view shows. With a group mark they are outside the
    /// reading grammar.
    pub fn characters(&self) -> &str {
        &self.characters
    }
}

/// Why a figure has no shorter form.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NoShorterForm {
    /// The catalogue holds no metric of the name handed in. The name is never
    /// taken for some unit.
    NoSuchMetric,
    /// The characters are outside the reading grammar, so they state no
    /// number. A view shows them as kept.
    NotANumber,
}

impl fmt::Display for NoShorterForm {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            NoShorterForm::NoSuchMetric => "the catalogue holds no metric of that name",
            NoShorterForm::NotANumber => "the characters are outside the reading grammar",
        })
    }
}

impl std::error::Error for NoShorterForm {}

/// The shorter form of `figure`, the characters of a written figure, which is
/// `what`, to `digits` significant digits; or why it has none.
///
/// The characters are read by the one reader, as the exact number they state.
/// A metric's figure that is a whole number that counts is handed back as
/// written. Every other number is written per hundred where its entry says
/// so, multiplied by `PER_HUNDRED` exactly and with `%` after its digits, and
/// then:
///
/// - rounded to `digits` significant digits, to the nearest with a tie away
///   from zero, as a figure is, and never to the left of the point: a number
///   whose whole part has `digits` digits or more is rounded to a whole
///   number;
/// - written with every one of those digits, so zeros after the point are
///   kept to make up the count, and none is added to the whole part;
/// - written positionally, with `-` before a negative number and nothing
///   before any other, exactly one `0` before the point where the magnitude
///   is below one, and no exponent;
/// - grouped in its whole part by a comma before each `DIGITS_IN_A_GROUP`
///   digits, counted leftward from the point, and nowhere after the point.
///
/// Zero is written `0`, and a number that is not zero is never shown as zero.
/// Equal numbers of one kind give equal characters at one count.
///
/// It reads nothing but what it is handed, and keeps nothing.
pub fn shorter(
    figure: &str,
    what: Figure<'_>,
    digits: ShownDigits,
) -> Result<Shorter, NoShorterForm> {
    let kind = kind_of(what).ok_or(NoShorterForm::NoSuchMetric)?;
    shown(figure, kind, digits).ok_or(NoShorterForm::NotANumber)
}

/// How a reader is shown a figure that is `what`, or none where it is a
/// metric's and the catalogue holds no metric of that name.
pub(super) fn kind_of(what: Figure<'_>) -> Option<Kind> {
    match what {
        Figure::Metric(name) => metrics::kind(name),
        Figure::Score | Figure::Share => Some(Kind::Shorter),
    }
}

/// `characters` with the whole part grouped as a shorter form's is, and no
/// digit, sign or point changed; or none where they are outside the reading
/// grammar.
///
/// It is for the numbers that have no shorter form and can be long: an amount
/// or a close as its source published it, and a whole number that counts.
pub fn grouped(characters: &str) -> Option<Grouped> {
    Number::read(characters)?;
    let (sign, unsigned) = match characters.strip_prefix(MINUS) {
        Some(unsigned) => (Some(MINUS), unsigned),
        None => (None, characters),
    };
    let (whole, after) = unsigned.split_at(unsigned.find(POINT).unwrap_or(unsigned.len()));
    let whole: Vec<char> = whole.chars().collect();

    Some(Grouped {
        characters: sign
            .into_iter()
            .chain(in_groups(&whole))
            .chain(after.chars())
            .collect(),
    })
}

/// The form a figure of `kind` is shown in, or none where its characters are
/// outside the reading grammar.
pub(crate) fn shown(figure: &str, kind: Kind, digits: ShownDigits) -> Option<Shorter> {
    let number = Number::read(figure)?;
    Some(match kind {
        Kind::AsWritten => Shorter {
            characters: figure.into(),
            states_another_number: false,
        },
        Kind::Shorter => shortened(&number, None, digits),
        Kind::PerHundred => shortened(&number, Some(PERCENT), digits),
    })
}

/// `number` to `digits` significant digits. Where `sign_after` is given the
/// number is first multiplied by `PER_HUNDRED`, and the sign stands after its
/// digits.
fn shortened(number: &Number, sign_after: Option<char>, digits: ShownDigits) -> Shorter {
    let scaled = match sign_after {
        Some(_) => number.times(&Number::of(
            false,
            Natural::of(u64::from(PER_HUNDRED)),
            Natural::one(),
        )),
        None => number.clone(),
    };
    let (magnitude, states_another_number) = match Rounded::of(&scaled, digits) {
        Some(rounded) => (rounded.positional(), rounded.dropped),
        None => (ZERO.to_string(), false),
    };
    let negative = scaled.sign() == Ordering::Less;

    Shorter {
        characters: negative
            .then_some(MINUS)
            .into_iter()
            .chain(magnitude.chars())
            .chain(sign_after)
            .collect(),
        states_another_number,
    }
}

/// A magnitude that is not zero, rounded for showing.
struct Rounded {
    /// Its digits, the most significant first, with no leading zero.
    digits: Vec<u32>,
    /// How many of the digits stand after the point. It can be more than
    /// there are digits, where the magnitude is below one.
    places: usize,
    /// Whether rounding dropped anything, which is where the rounded number
    /// is another number than the one rounded. Multiplying by `PER_HUNDRED`
    /// is exact, so it then also differs from the number before that.
    dropped: bool,
}

impl Rounded {
    /// The magnitude of `number` rounded to `digits` significant digits and
    /// never to the left of the point, or none for zero.
    ///
    /// The rounding is a figure's own: the magnitude is cut at a place and
    /// `rounded` decides on what is left, so a tie goes away from zero.
    fn of(number: &Number, digits: ShownDigits) -> Option<Rounded> {
        if number.sign() == Ordering::Equal {
            return None;
        }
        let count = usize::try_from(digits.count()).expect("a count of digits fits in memory");
        let scale = (i64::from(digits.count()) - 1 - number.exponent()).max(0);
        let places = usize::try_from(scale).expect("a figure fits in memory");
        let (floor, remainder, divisor) = number.floor_scaled(scale);
        let kept = rounded(floor, &remainder, &divisor);

        // A magnitude cut after the point is cut to `count` digits. Rounding
        // it up from all nines carries into one digit more, a one and then
        // zeros, and the last of them is dropped to keep the count. A carry
        // in a whole number adds place value, which stays.
        let carried = usize::from(places > 0 && kept.places() > count);

        Some(Rounded {
            digits: kept.digits()[carried..].iter().rev().copied().collect(),
            places: places - carried,
            dropped: !remainder.is_zero(),
        })
    }

    /// The magnitude's characters: positional, its whole part grouped, one
    /// `0` before the point where it is below one, and every digit after the
    /// point kept.
    fn positional(&self) -> String {
        let character =
            |digit: &u32| char::from_digit(*digit, RADIX).expect("a digit is below the radix");
        let (whole, fraction) = self
            .digits
            .split_at(self.digits.len().saturating_sub(self.places));
        let whole: Vec<char> = if whole.is_empty() {
            vec![ZERO]
        } else {
            whole.iter().map(character).collect()
        };
        let after_point = (self.places > 0).then_some(POINT).into_iter().chain(
            std::iter::repeat_n(ZERO, self.places - fraction.len())
                .chain(fraction.iter().map(character)),
        );

        in_groups(&whole).chain(after_point).collect()
    }
}

/// The digits of a whole part with a group mark before each
/// `DIGITS_IN_A_GROUP` of them, counted leftward from its end. A whole part
/// of no more digits than one group gains no mark.
fn in_groups(whole: &[char]) -> impl Iterator<Item = char> {
    let before_first_mark = whole.len() % DIGITS_IN_A_GROUP;
    whole.iter().enumerate().flat_map(move |(at, digit)| {
        let marked = at > 0 && at % DIGITS_IN_A_GROUP == before_first_mark;
        marked.then_some(GROUP_MARK).into_iter().chain([*digit])
    })
}

#[cfg(test)]
mod tests {
    use super::{Kind, Number, shortened, shown};
    use crate::settings::ShownDigits;

    fn digits(count: u32) -> ShownDigits {
        ShownDigits::of(count).expect("the count is in the domain")
    }

    fn form(figure: &str, kind: Kind, count: u32) -> (String, bool) {
        let shorter = shown(figure, kind, digits(count)).expect("the figure is in the grammar");
        (shorter.characters().into(), shorter.states_another_number())
    }

    /// The number a form states, with its marks taken off: the group marks,
    /// and the percent sign with the hundred it stands for.
    fn stated(form: &str) -> Number {
        let plain: String = form.chars().filter(|character| *character != ',').collect();
        match plain.strip_suffix('%') {
            Some(per_hundred) => Number::read(per_hundred)
                .expect("a form with its marks off is in the grammar")
                .divided(&Number::read("100").expect("a hundred is in the grammar"))
                .expect("a hundred is not zero"),
            None => Number::read(&plain).expect("a form with its marks off is in the grammar"),
        }
    }

    /// The record's worked case under "Two roundings", on its invented
    /// number: `0.1235` less one part in ten to the fortieth. The figure
    /// analyze writes for it is `0.1235`, a tie of the shorter form, which
    /// goes away from zero to `0.124`. One rounding of the exact number to
    /// three digits would give `0.123`. The shorter form is a rounding of the
    /// figure, so `0.124` is what a reader is shown.
    #[test]
    fn two_roundings_differ_from_one_in_the_records_worked_case() {
        let exact = Number::read("0.1235").expect("in the grammar").minus(
            &Number::read("10")
                .and_then(|ten| ten.power(-40))
                .expect("ten is not zero"),
        );
        let figure = exact.written();
        assert_eq!(&*figure, "0.1235");

        assert_eq!(form(&figure, Kind::Shorter, 3), ("0.124".into(), true));
        assert_eq!(&*shortened(&exact, None, digits(3)).characters, "0.123");
    }

    #[test]
    fn a_form_per_hundred_and_a_grouped_form_are_refused_by_the_one_reader() {
        let (per_hundred, _) = form("0.1841236", Kind::PerHundred, 3);
        assert_eq!(per_hundred, "18.4%");
        assert_eq!(Number::read(&per_hundred), None);

        let (grouped, _) = form("1437.2", Kind::Shorter, 3);
        assert_eq!(grouped, "1,437");
        assert_eq!(Number::read(&grouped), None);

        let (both, _) = form("12.3456", Kind::PerHundred, 3);
        assert_eq!(both, "1,235%");
        assert_eq!(Number::read(&both), None);

        for kind in [Kind::AsWritten, Kind::Shorter, Kind::PerHundred] {
            assert_eq!(shown(&per_hundred, kind, digits(3)), None);
            assert_eq!(shown(&grouped, kind, digits(3)), None);
        }
    }

    #[test]
    fn per_hundred_multiplies_before_it_rounds_and_carries_as_any_number_does() {
        for (figure, per_hundred, another) in [
            ("0.9996", "100%", true),
            ("0.09996", "10.0%", true),
            ("0.99949", "99.9%", true),
            ("0.5", "50.0%", false),
            ("1", "100%", false),
            ("-0.005", "-0.500%", false),
            ("10", "1,000%", false),
            ("0.0000001", "0.0000100%", false),
            ("-0", "0%", false),
        ] {
            assert_eq!(
                form(figure, Kind::PerHundred, 3),
                (per_hundred.into(), another),
                "{figure}"
            );
        }
    }

    #[test]
    fn the_mark_says_whether_the_form_states_the_figures_number() {
        for kind in [Kind::Shorter, Kind::PerHundred] {
            for count in [1, 2, 3, 4, 7, 34] {
                for figure in [
                    "0",
                    "0.87",
                    "0.1235",
                    "-0.1235",
                    "0.1841236",
                    "99.96",
                    "-999.6",
                    "1437.2",
                    "0.00004123",
                    "1234567.891",
                    "0.3333333333333333333333333333333333",
                    "-6666666666666666666666666666666667",
                ] {
                    let (characters, another) = form(figure, kind, count);
                    let number = Number::read(figure).expect("in the grammar");
                    assert_eq!(
                        another,
                        stated(&characters) != number,
                        "{figure} as {characters}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_form_is_within_half_a_unit_of_its_last_digit_and_never_zero_for_a_number_that_is_not() {
        let half = Number::read("0.5").expect("in the grammar");
        for figure in [
            "0.1235",
            "-0.1245",
            "0.00004123",
            "99.96",
            "0.0000000000000000000000000000000000000001",
            "-123456.5",
        ] {
            let number = Number::read(figure).expect("in the grammar");
            for count in 1..=6 {
                let (characters, _) = form(figure, Kind::Shorter, count);
                let shown = stated(&characters);
                assert_eq!(shown.sign(), number.sign(), "{figure} as {characters}");

                let after_point = characters
                    .split_once('.')
                    .map_or(0, |(_, after)| after.len());
                let unit = Number::read("10")
                    .and_then(|ten| ten.power(-i64::try_from(after_point).expect("a few places")))
                    .expect("ten is not zero");
                assert!(
                    shown.minus(&number).absolute() <= half.times(&unit),
                    "{figure} as {characters}"
                );
            }
        }
    }
}
