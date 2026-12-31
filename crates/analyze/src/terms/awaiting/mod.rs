//! What is excused from naming a term it uses, one file for each family: the
//! parts that await their pass, and the words used in another sense than the
//! term's.
//!
//! A family is a set of entries whose words no other family's pass has to open
//! a file for, so that two passes can be written side by side. A pass over a
//! family opens the family's file here and the files its words stand in.

use super::Term;

mod altman;
mod enterprise_value_multiples;
mod graham;
mod growth_and_streak;
mod leverage_and_liquidity;
mod margins_and_coverage;
mod margins_of_safety;
mod names_and_units;
mod payouts;
mod piotroski;
mod price_multiples;
mod ranking;
mod returns_on_assets;
mod returns_on_capital;
mod returns_on_equity;
mod rises;
mod settings;
mod valuations;
mod yields;

/// A family whose parts have all had their pass stays, with none listed.
struct Family {
    /// The parts written before terms had entries, by entry and by the names
    /// of its parts. Each is excused for one reason: it has not had its pass
    /// yet, in which the terms it uses are named. That pass is the record's
    /// task 3, and a part that has had it leaves this list. No part written
    /// since joins it.
    not_yet_passed: &'static [(&'static str, &'static str)],
    excused: &'static [Excused],
}

/// A part that holds a form of a term in another sense, and so does not name
/// the term.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Excused {
    pub(super) term: Term,
    pub(super) form: &'static str,
    /// The entry and the part, as the walk of every part names them.
    pub(super) of: &'static str,
    pub(super) part: &'static str,
    pub(super) reason: &'static str,
}

const FAMILIES: &[Family] = &[
    altman::FAMILY,
    enterprise_value_multiples::FAMILY,
    graham::FAMILY,
    growth_and_streak::FAMILY,
    leverage_and_liquidity::FAMILY,
    margins_and_coverage::FAMILY,
    margins_of_safety::FAMILY,
    names_and_units::FAMILY,
    payouts::FAMILY,
    piotroski::FAMILY,
    price_multiples::FAMILY,
    ranking::FAMILY,
    returns_on_assets::FAMILY,
    returns_on_capital::FAMILY,
    returns_on_equity::FAMILY,
    rises::FAMILY,
    settings::FAMILY,
    valuations::FAMILY,
    yields::FAMILY,
];

/// The parts that await their pass, over every family.
pub(super) fn not_yet_passed() -> impl Iterator<Item = (&'static str, &'static str)> {
    FAMILIES
        .iter()
        .flat_map(|family| family.not_yet_passed.iter().copied())
}

/// Every excuse for a word used in another sense, over every family.
pub(super) fn excused() -> impl Iterator<Item = Excused> {
    FAMILIES
        .iter()
        .flat_map(|family| family.excused.iter().copied())
}
