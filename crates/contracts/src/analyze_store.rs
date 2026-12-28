//! The analyze → store contract at v6: what the caller of analyze hands store
//! for one filer.
//!
//! `contracts/analyze-store/v6.toml` is the surface and it is frozen. This is
//! that surface as Rust — the [`HandOver`], the [`Premises`] its results were
//! computed under, the [`Results`] at each period, the two shapes an
//! [`Outcome`] takes, the closed set a [`Reason`] names and the closed set a
//! [`Note`] names. Why a result
//! crosses this way is `docs/adr/what-analyze-takes-and-returns.md`, why v2
//! carries `fetch-analyze` v2 is `docs/adr/how-a-price-date-reaches-analyze.md`,
//! why v3 carries `fetch-analyze` v3 is `docs/adr/how-old-a-close-may-be.md`,
//! why v4 carries `canonical-concepts` v3 and v5 carries `fetch-analyze` v4
//! with the reason `currency_unproven` is
//! `docs/adr/which-currency-a-close-may-stand-beside.md`, why v6 carries
//! `canonical-concepts` v4 and a figure's notes is
//! `docs/adr/what-a-reader-is-told-where-a-filers-own-tags-disagree.md`, and
//! none of that argument is repeated here.
//!
//! The history and the crossing are not restated. They are the
//! [`canonical_concepts`](crate::canonical_concepts) and
//! [`fetch_analyze`](crate::fetch_analyze) types, carried whole, so each stays
//! in one copy and a reason can name a state in them rather than copy it. A
//! period is that first contract's [`Period`], which the published bytes
//! restate and the comparison below holds them to.
//!
//! A [`Reason`] is had only from its constructors, and anything can build the
//! [`Names`] store reads off one. Where this crate holds the state a reason
//! names — a concept's state in a [`Row`], the hand-over's [`Prices`], the
//! crossing's answers, split list and closes' currency — the constructor takes
//! that state and hands out nothing when it is some other one, the way
//! `canonical-concepts` v4's two absences are built. Where it holds no such
//! state, the constructor says so.
//!
//! A [`Note`] is had the same way: only from a concept the history holds as a
//! value read with a figure kept beside it.

use std::num::NonZeroU32;

use crate::canonical_concepts::{Concept, History, Period, Resolution, Row, SetBy};
use crate::fetch_analyze::{Answer, CloseCurrency, Crossing, SplitFactor, Splits};

carries! {
    /// What the caller of analyze hands store for one filer.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct HandOver {
        fields {
            /// The history analyze read. Its CIK names the filer, and is stated
            /// nowhere else here, so the two cannot disagree.
            history: History,
            prices: Prices,
            premises: Premises,
            /// Each period once. The order means nothing.
            results: Vec<Results>,
        }
    }
}

impl HandOver {
    /// The hand-over, or nothing where the crossing names a filer other than
    /// the history's or two of the results share a period.
    pub fn of(
        history: History,
        prices: Prices,
        premises: Premises,
        results: Vec<Results>,
    ) -> Option<Self> {
        let one_filer = match &prices {
            Prices::Asked { crossing } => *crossing.cik == *history.filer(),
            Prices::NotAsked {} => true,
        };
        (one_filer && each_once(results.iter().map(Results::period))).then_some(HandOver {
            history,
            prices,
            premises,
            results,
        })
    }

    /// The filer, as the ten digits its history carries.
    pub fn filer(&self) -> &str {
        self.history.filer()
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn prices(&self) -> &Prices {
        &self.prices
    }

    pub fn premises(&self) -> &Premises {
        &self.premises
    }

    /// Each period once. The order means nothing.
    pub fn results(&self) -> &[Results] {
        &self.results
    }
}

shapes! {
    /// The price crossing analyze read, or that none was asked: one of these,
    /// never both and never neither.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum Prices {
        Asked { crossing: Crossing },
        NotAsked {},
    }
}

carries! {
    /// What every result in a hand-over was computed under, so that a replay
    /// reads the settings used and never the presets.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct Premises {
        fields {
            method_version: NonZeroU32,
            /// Each name once. The order means nothing.
            settings: Vec<Setting>,
        }
    }
}

impl Premises {
    /// The premises, or nothing where two settings share a name.
    pub fn under(method_version: NonZeroU32, settings: Vec<Setting>) -> Option<Self> {
        each_once(settings.iter().map(|setting| &setting.name)).then_some(Premises {
            method_version,
            settings,
        })
    }

    pub fn method_version(&self) -> NonZeroU32 {
        self.method_version
    }

    /// Each name once. The order means nothing.
    pub fn settings(&self) -> &[Setting] {
        &self.settings
    }
}

carries! {
    /// One setting by name, with the value used, preset or chosen alike.
    ///
    /// The value crosses as the characters analyze writes, for the reason a
    /// figure does: this crate depends on nothing that could hold one
    /// losslessly.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct Setting {
        fields {
            pub name: Box<str>,
            pub value: Box<str>,
        }
    }
}

carries! {
    /// The results at one period.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct Results {
        fields {
            period: Period,
            /// Each metric once. The order means nothing.
            metrics: Vec<Metric>,
        }
    }
}

impl Results {
    /// The results at `period`, or nothing where two metrics share a name.
    pub fn at(period: Period, metrics: Vec<Metric>) -> Option<Self> {
        each_once(metrics.iter().map(|metric| &metric.name)).then_some(Results { period, metrics })
    }

    pub fn period(&self) -> &Period {
        &self.period
    }

    /// Each metric once. The order means nothing.
    pub fn metrics(&self) -> &[Metric] {
        &self.metrics
    }
}

carries! {
    /// One metric and its outcome. The name is the method's: this crate knows
    /// no metric.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct Metric {
        fields {
            pub name: Box<str>,
            pub outcome: Outcome,
        }
    }
}

shapes! {
    /// What a metric came to at a period: one of these, never both and never
    /// neither.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum Outcome {
        /// The figure, as the characters analyze writes. Its unit is the
        /// metric's catalogue entry's. Beside it, the notes that hold of it.
        Value { figure: Box<str>, notes: Notes },
        /// One reason per absent input, in the metric's own input order. An
        /// absence carries no note.
        Absent { reasons: Reasons },
    }
}

/// The notes a figure carries: each once, and none where none holds. The
/// order means nothing.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Notes(Vec<Note>);

impl Notes {
    pub fn none() -> Self {
        Notes(Vec::new())
    }

    /// The notes, or nothing where one of them is given twice.
    pub fn of(notes: Vec<Note>) -> Option<Self> {
        each_once(notes.iter()).then_some(Notes(notes))
    }

    /// Every note, in the order they were given.
    pub fn each(&self) -> impl Iterator<Item = &Note> {
        self.0.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// What is told of a figure beside it, as one of the closed set [`Noted`]
/// states. A note moves no figure and is no reason.
///
/// The field is private so that the constructors below are the only way to
/// have one, which is what lets each hold its witness.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Note(Noted);

shapes! {
    /// What a note names: one of these. The set is closed.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum Noted {
        StatedOtherwise { stated_otherwise: StatedOtherwise },
    }
}

shapes! {
    /// How a figure kept beside a value the metric read is another number
    /// than that value's amount: one of these.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum StatedOtherwise {
        /// One figure is above zero and the other below.
        OtherSign { concept: Concept, period: Period },
        /// The two differ in any other way.
        OtherSize { concept: Concept, period: Period },
    }
}

impl Note {
    /// `concept` is a `Value` at `row`'s period, read with a figure kept
    /// beside it, or nothing where it is in another state, was set another
    /// way or holds none.
    ///
    /// The amounts are numbers, which this crate does not read, so that one is
    /// above zero and the other below is not checked here. Neither is copied.
    pub fn other_sign(row: &Row, concept: Concept) -> Option<Self> {
        read_with_a_figure_beside(row, concept).then(|| {
            Note(Noted::StatedOtherwise {
                stated_otherwise: StatedOtherwise::OtherSign {
                    concept,
                    period: row.period().clone(),
                },
            })
        })
    }

    /// As [`other_sign`](Self::other_sign), for two figures that differ in any
    /// other way. That they differ is not checked here.
    pub fn other_size(row: &Row, concept: Concept) -> Option<Self> {
        read_with_a_figure_beside(row, concept).then(|| {
            Note(Noted::StatedOtherwise {
                stated_otherwise: StatedOtherwise::OtherSize {
                    concept,
                    period: row.period().clone(),
                },
            })
        })
    }

    /// What this note names.
    pub fn names(&self) -> &Noted {
        &self.0
    }
}

fn read_with_a_figure_beside(row: &Row, concept: Concept) -> bool {
    matches!(
        row.of(concept),
        Resolution::Value {
            set_by: SetBy::Read { kept_beside, .. },
            ..
        } if !kept_beside.is_empty()
    )
}

/// The reasons a metric is absent: at least one, which the split into a first
/// and the rest holds rather than checks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reasons {
    first: Reason,
    rest: Vec<Reason>,
}

impl Reasons {
    pub fn of(first: Reason, rest: Vec<Reason>) -> Self {
        Reasons { first, rest }
    }

    /// Every reason, in the order they were given.
    pub fn each(&self) -> impl Iterator<Item = &Reason> {
        std::iter::once(&self.first).chain(&self.rest)
    }
}

/// Why a metric is absent, as one of the closed set [`Names`] states.
///
/// The field is private so that the constructors below are the only way to
/// have one, which is what lets each hold its witness.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reason(Names);

shapes! {
    /// What a reason names: one of these. The set is closed, and none of them
    /// is an error.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum Names {
        InputNotApplicable { concept: Concept, period: Period },
        InputUnknown { concept: Concept, period: Period },
        NoPeriod { computing_at: Period, sought_by: Box<str> },
        NoPrice { no_price: NoPrice },
        BasisUnproven { basis_unproven: BasisUnproven },
        Declined { condition: Box<str> },
        CurrencyUnproven { currency_unproven: CurrencyUnproven },
    }
}

shapes! {
    /// How a metric that reads a price at a date has none: one of these.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum NoPrice {
        NotAsked {},
        DateNotAsked { date: Box<str> },
        AnsweredAbsent { date_asked: Box<str> },
    }
}

shapes! {
    /// How an answered price cannot be shown to be on the figure's share
    /// basis: one of these.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum BasisUnproven {
        SplitsAbsent {},
        NotCovered {
            covered_range: CoveredRange,
            period_end: Box<str>,
            trading_date: Box<str>,
        },
        SplitWithin {
            split: SplitFactor,
            period_end: Box<str>,
            trading_date: Box<str>,
        },
    }
}

shapes! {
    /// How a figure an answered price is put beside cannot be shown to be in
    /// the close's currency: one of these.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum CurrencyUnproven {
        CurrencyDiffers { concept: Concept, period: Period },
        CurrencyUnstated { concept: Concept, period: Period },
        CloseCurrencyUnstated {},
    }
}

carries! {
    /// The covered range, by the earliest and latest trading dates the
    /// crossing's prices carry.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct CoveredRange {
        fields {
            pub from: Box<str>,
            pub through: Box<str>,
        }
    }
}

impl Reason {
    /// `concept` is `NotApplicable` at `row`'s period, or nothing where it is
    /// in another state. The kind and clause stay in the history.
    pub fn input_not_applicable(row: &Row, concept: Concept) -> Option<Self> {
        matches!(row.of(concept), Resolution::NotApplicable { .. }).then(|| {
            Reason(Names::InputNotApplicable {
                concept,
                period: row.period().clone(),
            })
        })
    }

    /// `concept` is `Unknown` at `row`'s period, or nothing where it is in
    /// another state. What was attempted stays in the history.
    pub fn input_unknown(row: &Row, concept: Concept) -> Option<Self> {
        matches!(row.of(concept), Resolution::Unknown { .. }).then(|| {
            Reason(Names::InputUnknown {
                concept,
                period: row.period().clone(),
            })
        })
    }

    /// The history holds no row for a period the metric reads.
    ///
    /// A missing row is no state the history holds, and the period sought is
    /// the metric's rule's, so this carries what the record names and checks
    /// nothing.
    pub fn no_period(computing_at: Period, sought_by: Box<str>) -> Self {
        Reason(Names::NoPeriod {
            computing_at,
            sought_by,
        })
    }

    /// No price was asked, or nothing where one was.
    pub fn not_asked(prices: &Prices) -> Option<Self> {
        matches!(prices, Prices::NotAsked {}).then(|| {
            Reason(Names::NoPrice {
                no_price: NoPrice::NotAsked {},
            })
        })
    }

    /// `crossing` holds no answer for `date`, or nothing where it holds one.
    /// A date asked is `date` when the two are equal character for character.
    pub fn date_not_asked(crossing: &Crossing, date: &str) -> Option<Self> {
        answer_at(crossing, date).is_none().then(|| {
            Reason(Names::NoPrice {
                no_price: NoPrice::DateNotAsked { date: date.into() },
            })
        })
    }

    /// `crossing`'s answer for `date` is an absence, or nothing where it is a
    /// price or there is none. The absence's reason stays in the crossing.
    pub fn answered_absent(crossing: &Crossing, date: &str) -> Option<Self> {
        match answer_at(crossing, date)? {
            Answer::Absence { date_asked, .. } => Some(Reason(Names::NoPrice {
                no_price: NoPrice::AnsweredAbsent {
                    date_asked: date_asked.clone(),
                },
            })),
            Answer::Price { .. } => None,
        }
    }

    /// `crossing`'s split list is an absence, or nothing where it is listed.
    /// The absence's reason stays in the crossing.
    pub fn splits_absent(crossing: &Crossing) -> Option<Self> {
        matches!(crossing.splits, Splits::Absence { .. }).then(|| {
            Reason(Names::BasisUnproven {
                basis_unproven: BasisUnproven::SplitsAbsent {},
            })
        })
    }

    /// The covered range does not contain both dates.
    ///
    /// The range and whether it contains a date are read by comparing dates,
    /// which this crate does not read, so this carries what the record names
    /// and checks nothing.
    pub fn not_covered(
        covered_range: CoveredRange,
        period_end: Box<str>,
        trading_date: Box<str>,
    ) -> Self {
        Reason(Names::BasisUnproven {
            basis_unproven: BasisUnproven::NotCovered {
                covered_range,
                period_end,
                trading_date,
            },
        })
    }

    /// `split` is in `crossing`'s list, or nothing where the list is absent or
    /// does not hold it.
    ///
    /// A split has no identity in its list but its date and factor, so it is
    /// named by them. Whether it falls inside the span the share-basis rule
    /// reads is a comparison of dates, which this crate does not read, so that
    /// half is not checked here.
    pub fn split_within(
        crossing: &Crossing,
        split: &SplitFactor,
        period_end: Box<str>,
        trading_date: Box<str>,
    ) -> Option<Self> {
        let listed = match &crossing.splits {
            Splits::Listed { factors } => factors.contains(split),
            Splits::Absence { .. } => false,
        };
        listed.then(|| {
            Reason(Names::BasisUnproven {
                basis_unproven: BasisUnproven::SplitWithin {
                    split: split.clone(),
                    period_end,
                    trading_date,
                },
            })
        })
    }

    /// Every input was present and the metric's definition states it is
    /// undefined at them.
    ///
    /// The condition is the metric's catalogue entry's, which this crate does
    /// not hold, so this carries the name it is given and checks nothing.
    pub fn declined(condition: Box<str>) -> Self {
        Reason(Names::Declined { condition })
    }

    /// `crossing` states a currency for its closes, and `concept` is a `Value`
    /// at `row`'s period read from a source tag whose code is another or is
    /// missing. Nothing where the crossing states none, the concept is in
    /// another state or was set another way, or every tag it was read from
    /// carries the close's code, character for character.
    ///
    /// The amount is not read, so whether it is zero, which is in every
    /// currency, is not checked here.
    pub fn currency_differs(crossing: &Crossing, row: &Row, concept: Concept) -> Option<Self> {
        let CloseCurrency::Stated { code, .. } = &crossing.close_currency else {
            return None;
        };
        let Resolution::Value {
            set_by: SetBy::Read { source_tags, .. },
            ..
        } = row.of(concept)
        else {
            return None;
        };
        source_tags
            .iter()
            .any(|tag| tag.currency.as_deref() != Some(&**code))
            .then(|| {
                Reason(Names::CurrencyUnproven {
                    currency_unproven: CurrencyUnproven::CurrencyDiffers {
                        concept,
                        period: row.period().clone(),
                    },
                })
            })
    }

    /// `concept` is a `Value` at `row`'s period set by assertion, which states
    /// no currency, or nothing where it is in another state or was set another
    /// way.
    ///
    /// The amount is not read, so whether it is zero, which is in every
    /// currency, is not checked here.
    pub fn currency_unstated(row: &Row, concept: Concept) -> Option<Self> {
        matches!(
            row.of(concept),
            Resolution::Value {
                set_by: SetBy::Asserted { .. },
                ..
            }
        )
        .then(|| {
            Reason(Names::CurrencyUnproven {
                currency_unproven: CurrencyUnproven::CurrencyUnstated {
                    concept,
                    period: row.period().clone(),
                },
            })
        })
    }

    /// `crossing` states no currency for its closes, or nothing where it
    /// states one. Why it states none stays in the crossing.
    pub fn close_currency_unstated(crossing: &Crossing) -> Option<Self> {
        matches!(crossing.close_currency, CloseCurrency::Unstated { .. }).then(|| {
            Reason(Names::CurrencyUnproven {
                currency_unproven: CurrencyUnproven::CloseCurrencyUnstated {},
            })
        })
    }

    /// What this reason names.
    pub fn names(&self) -> &Names {
        &self.0
    }
}

/// `crossing`'s answer for `date`, of which a crossing holds at most one.
fn answer_at<'a>(crossing: &'a Crossing, date: &str) -> Option<&'a Answer> {
    std::iter::once(&crossing.at_valuation_date)
        .chain(&crossing.at_earlier_dates)
        .find(|answer| answer.date_asked() == date)
}

fn each_once<T: PartialEq>(items: impl Iterator<Item = T>) -> bool {
    let items: Vec<T> = items.collect();
    items
        .iter()
        .enumerate()
        .all(|(at, item)| !items[..at].contains(item))
}

/// The types above against the bytes they transcribe.
///
/// The contracts gate digests `v6.toml` and never reads it, so a type that
/// drifted from the surface it states would stay green on every other gate.
/// This is the comparison that closes that: a field, a shape, a reason or a
/// note renamed, added or dropped on either side leaves the two readings
/// unequal, and the failure prints both.
#[cfg(test)]
mod states_what_is_published {
    use super::{
        BasisUnproven, CoveredRange, CurrencyUnproven, HandOver, Metric, Names, NoPrice, Noted,
        Outcome, Premises, Prices, Results, Setting, StatedOtherwise,
    };
    use crate::canonical_concepts::Period;
    use crate::published::{as_published, Contract};

    /// The file this module states, relative to the repository root, named here
    /// and nowhere else in this module.
    const PATH: &str = "contracts/analyze-store/v6.toml";

    fn published() -> Contract {
        Contract::at(PATH)
    }

    #[test]
    fn each_value_carries_the_fields_the_published_bytes_name() {
        let published = published();
        for (declared, table) in [
            (HandOver::FIELDS, "handover.field"),
            (Premises::FIELDS, "premises.field"),
            (Setting::FIELDS, "setting.field"),
            (Results::FIELDS, "results.field"),
            (Metric::FIELDS, "metric.field"),
            (CoveredRange::FIELDS, "covered_range.field"),
        ] {
            assert_eq!(
                declared,
                published.names_under(table).as_slice(),
                "the fields declared are not the [[{table}]] names {PATH} states"
            );
        }
    }

    /// Which shapes each takes, and what each shape carries, against the
    /// entries that state a name and a carries line apiece.
    #[test]
    fn each_shape_and_reason_carries_what_the_published_bytes_name() {
        let published = published();
        for (shapes, table) in [
            (Prices::SHAPES, "prices.shape"),
            (Outcome::SHAPES, "outcome.shape"),
            (Names::SHAPES, "reason"),
            (NoPrice::SHAPES, "no_price.shape"),
            (BasisUnproven::SHAPES, "basis_unproven.shape"),
            (CurrencyUnproven::SHAPES, "currency_unproven.shape"),
            (Noted::SHAPES, "note"),
            (StatedOtherwise::SHAPES, "stated_otherwise.shape"),
        ] {
            let declared: Vec<(String, Vec<&str>)> = shapes
                .iter()
                .map(|(shape, carried)| (as_published(shape), carried.to_vec()))
                .collect();
            let stated: Vec<(String, Vec<&str>)> = published
                .occurrences(table)
                .iter()
                .map(|pairs| {
                    let name = published.unquoted(published.value_of(pairs, "name", table));
                    let carried = published
                        .members(published.value_of(pairs, "carries", table))
                        .into_iter()
                        .map(|field| published.unquoted(field))
                        .collect();
                    (name.to_owned(), carried)
                })
                .collect();

            assert_eq!(
                declared, stated,
                "the shapes declared are not the [[{table}]] entries {PATH} states"
            );
        }
    }

    /// The period is `canonical-concepts` v4's type, so what is compared is
    /// that the restatement in these bytes names the shapes and date counts
    /// that type declares.
    #[test]
    fn a_period_takes_the_shapes_the_published_bytes_restate() {
        let declared: Vec<(String, usize)> = Period::SHAPES
            .iter()
            .map(|(shape, dates)| (as_published(shape), dates.len()))
            .collect();

        let published = published();
        let stated: Vec<(String, usize)> = published
            .occurrences("period.shape")
            .iter()
            .map(|pairs| {
                let name = published
                    .unquoted(published.value_of(pairs, "name", "[[period.shape]]"))
                    .to_owned();
                let dates = published.value_of(pairs, "dates", "[[period.shape]]");
                let dates = dates.parse().unwrap_or_else(|_| {
                    panic!("{PATH} states `dates = {dates}`, which is no count")
                });
                (name, dates)
            })
            .collect();

        assert_eq!(
            declared, stated,
            "the shapes `Period` declares are not the [[period.shape]] entries {PATH} restates"
        );
    }

    /// Each enum closes what the file closes. An enum over a set the file had
    /// reopened would be wrong in a way no name comparison could show.
    #[test]
    fn the_sets_the_types_close_are_the_sets_the_published_bytes_close() {
        let published = published();
        for set in ["reason_set", "note_set"] {
            let stated = published.keys_of(set);
            assert_eq!(
                published.value_of(&stated, "closed", set),
                "true",
                "{PATH} no longer states [{set}] closed, and the enum closing it rests on that"
            );
        }
    }
}

/// What a note is built from, and what a figure's notes refuse.
#[cfg(test)]
mod the_notes_are_built_from_their_witness {
    use super::{Note, Noted, Notes, StatedOtherwise};
    use crate::canonical_concepts::{
        Attempt, Attempted, Attempts, Concept, KeptBeside, Kind, Period, Resolution, Row, Rule,
        SetBy, Silence, SourceTag,
    };

    const CONCEPT: Concept = Concept::NetIncome;
    const FILING: &str = "0000000000-30-000001";

    fn year() -> Period {
        Period::Duration {
            start: "2030-01-01".into(),
            end: "2030-12-31".into(),
        }
    }

    fn rule(id: &str) -> Rule {
        Rule {
            registry: "1".into(),
            id: id.into(),
        }
    }

    fn tag(tag: &str) -> SourceTag {
        SourceTag {
            taxonomy: "us-gaap".into(),
            tag: tag.into(),
            currency: Some("USD".into()),
        }
    }

    fn read(kept_beside: Vec<KeptBeside>) -> Resolution {
        Resolution::Value {
            amount: "60000".into(),
            set_by: SetBy::Read {
                source_tags: vec![tag("IncomeLossFromContinuingOperations")],
                filing: FILING.into(),
                rule: rule("exact"),
                kept_beside,
            },
        }
    }

    fn beside(amount: &str) -> KeptBeside {
        KeptBeside {
            amount: amount.into(),
            source_tags: vec![tag("NetIncomeLoss")],
            rule: rule("stand_in"),
        }
    }

    fn silence() -> Resolution {
        Resolution::Value {
            amount: "0".into(),
            set_by: SetBy::Silence {
                reading: Silence::Zero,
                registry: "1".into(),
            },
        }
    }

    fn row_where(state: &Resolution) -> Row {
        Row::at(
            year(),
            std::array::from_fn(|at| {
                if Concept::ALL[at] == CONCEPT {
                    state.clone()
                } else {
                    silence()
                }
            }),
        )
    }

    #[test]
    fn a_note_is_built_only_from_a_value_read_with_a_figure_beside_it() {
        let asserted = Resolution::Value {
            amount: "60000".into(),
            set_by: SetBy::Asserted {
                rule: rule("asserted"),
                filing: FILING.into(),
            },
        };
        let not_applicable = Resolution::NotApplicable {
            excluded: Concept::GrossProfit
                .definition()
                .applies_to
                .excluding(Kind::Bank)
                .expect("gross_profit applies to operating filers alone"),
        };
        let unknown = Resolution::Unknown {
            attempted: Attempts::in_filings(
                Attempted::in_filing(FILING.into(), Attempt::that_ran(Vec::new())),
                Vec::new(),
            ),
        };

        for (state, built) in [
            (read(vec![beside("-45000")]), true),
            (read(vec![beside("60000")]), true),
            (read(Vec::new()), false),
            (asserted, false),
            (silence(), false),
            (not_applicable, false),
            (unknown, false),
        ] {
            let row = row_where(&state);
            let named = |stated_otherwise| Noted::StatedOtherwise { stated_otherwise };
            assert_eq!(
                Note::other_sign(&row, CONCEPT).map(|note| note.names().clone()),
                built.then(|| named(StatedOtherwise::OtherSign {
                    concept: CONCEPT,
                    period: year(),
                })),
                "other_sign was not built exactly from {state:?}"
            );
            assert_eq!(
                Note::other_size(&row, CONCEPT).map(|note| note.names().clone()),
                built.then(|| named(StatedOtherwise::OtherSize {
                    concept: CONCEPT,
                    period: year(),
                })),
                "other_size was not built exactly from {state:?}"
            );
        }
    }

    #[test]
    fn a_figure_carries_each_note_once() {
        let row = row_where(&read(vec![beside("-45000")]));
        let sign = || Note::other_sign(&row, CONCEPT).expect("a figure is kept beside");
        let size = || Note::other_size(&row, CONCEPT).expect("a figure is kept beside");

        assert!(Notes::none().is_empty());
        assert_eq!(Notes::of(Vec::new()), Some(Notes::none()));
        let both = Notes::of(vec![sign(), size()]).expect("the two are not one note");
        assert_eq!(both.each().count(), 2);
        assert_eq!(
            Notes::of(vec![sign(), size(), sign()]),
            None,
            "a note was carried twice"
        );
    }
}

/// What each reason is built from, and what the hand-over refuses.
#[cfg(test)]
mod the_reasons_are_built_from_their_witnesses {
    use std::num::NonZeroU32;

    use super::{
        BasisUnproven, CurrencyUnproven, HandOver, Metric, Names, NoPrice, Notes, Outcome,
        Premises, Prices, Reason, Results, Setting,
    };
    use crate::canonical_concepts::{
        Attempt, Attempted, Attempts, Concept, History, Kind, Period, Resolution, Row, Rule,
        SetBy, Silence, SourceTag,
    };
    use crate::fetch_analyze::{
        self, Answer, CloseCurrency, Crossing, SplitFactor, Splits, Unstated,
    };

    const CIK: &str = "0000320193";
    const PRICED: &str = "2026-10-01";
    const ANSWERED_ABSENT: &str = "2025-12-31";
    const NOT_ASKED: &str = "2024-12-31";

    fn year_end() -> Period {
        Period::Instant {
            at: ANSWERED_ABSENT.into(),
        }
    }

    fn a_value() -> Resolution {
        Resolution::Value {
            amount: "0".into(),
            set_by: SetBy::Silence {
                reading: Silence::Zero,
                registry: "1".into(),
            },
        }
    }

    fn not_applicable() -> Resolution {
        Resolution::NotApplicable {
            excluded: Concept::GrossProfit
                .definition()
                .applies_to
                .excluding(Kind::Bank)
                .expect("gross_profit applies to operating filers alone"),
        }
    }

    fn unknown() -> Resolution {
        Resolution::Unknown {
            attempted: Attempts::in_filings(
                Attempted::in_filing(
                    "0000320193-25-000079".into(),
                    Attempt::that_ran(Vec::new()),
                ),
                Vec::new(),
            ),
        }
    }

    fn row_where(concept: Concept, state: &Resolution) -> Row {
        Row::at(
            year_end(),
            std::array::from_fn(|at| {
                if Concept::ALL[at] == concept {
                    state.clone()
                } else {
                    a_value()
                }
            }),
        )
    }

    fn split() -> SplitFactor {
        SplitFactor {
            date: "2026-06-02".into(),
            factor: "2:1".into(),
        }
    }

    fn crossing(cik: &str, splits: Splits) -> Crossing {
        Crossing {
            cik: cik.into(),
            ticker: "AAPL".into(),
            at_valuation_date: Answer::Price {
                date_asked: PRICED.into(),
                trading_date: "2026-09-30".into(),
                close: "254.63".into(),
                retrieved_from: "https://example.invalid/prices".into(),
            },
            at_earlier_dates: vec![Answer::Absence {
                date_asked: ANSWERED_ABSENT.into(),
                reason: fetch_analyze::Reason::NoClose {},
            }],
            splits,
            close_currency: stated_usd(),
        }
    }

    fn stated_usd() -> CloseCurrency {
        CloseCurrency::Stated {
            code: "USD".into(),
            retrieved_from: "https://example.invalid/tickers.zip".into(),
        }
    }

    fn priced_in(close_currency: CloseCurrency) -> Crossing {
        Crossing {
            close_currency,
            ..crossing(CIK, listed())
        }
    }

    /// A `Value` read from one tag per code in `codes`, `None` for a tag
    /// carrying none.
    fn read_in(codes: &[Option<&str>]) -> Resolution {
        Resolution::Value {
            amount: "1".into(),
            set_by: SetBy::Read {
                source_tags: codes
                    .iter()
                    .map(|code| SourceTag {
                        taxonomy: "us-gaap".into(),
                        tag: "GrossProfit".into(),
                        currency: code.map(Box::from),
                    })
                    .collect(),
                filing: "0000320193-25-000079".into(),
                rule: Rule {
                    registry: "1".into(),
                    id: "gross_profit.tag".into(),
                },
                kept_beside: Vec::new(),
            },
        }
    }

    fn asserted(amount: &str) -> Resolution {
        Resolution::Value {
            amount: amount.into(),
            set_by: SetBy::Asserted {
                rule: Rule {
                    registry: "1".into(),
                    id: "asserted".into(),
                },
                filing: "0000320193-25-000079".into(),
            },
        }
    }

    fn listed() -> Splits {
        Splits::Listed {
            factors: vec![split()],
        }
    }

    fn absent_list() -> Splits {
        Splits::Absence {
            reason: fetch_analyze::Reason::NoKey {},
        }
    }

    #[test]
    fn an_input_absence_is_built_only_from_that_state_in_the_history() {
        let concept = Concept::GrossProfit;
        for state in [a_value(), not_applicable(), unknown()] {
            let row = row_where(concept, &state);
            let named = Names::InputNotApplicable {
                concept,
                period: year_end(),
            };
            assert_eq!(
                Reason::input_not_applicable(&row, concept).map(|reason| reason.names().clone()),
                matches!(state, Resolution::NotApplicable { .. }).then_some(named),
                "input_not_applicable was not built exactly from {state:?}"
            );

            let named = Names::InputUnknown {
                concept,
                period: year_end(),
            };
            assert_eq!(
                Reason::input_unknown(&row, concept).map(|reason| reason.names().clone()),
                matches!(state, Resolution::Unknown { .. }).then_some(named),
                "input_unknown was not built exactly from {state:?}"
            );
        }
    }

    /// One answer per date asked: a date with a price has no `no_price`, and
    /// every other date in a crossing has exactly one of the two built from
    /// it.
    #[test]
    fn a_date_in_a_crossing_meets_at_most_one_way_to_have_no_price() {
        let crossing = crossing(CIK, listed());
        let no_price = |reason: Option<Reason>| reason.map(|reason| reason.names().clone());

        for (date, expected_not_asked, expected_absent) in [
            (PRICED, None, None),
            (
                ANSWERED_ABSENT,
                None,
                Some(NoPrice::AnsweredAbsent {
                    date_asked: ANSWERED_ABSENT.into(),
                }),
            ),
            (
                NOT_ASKED,
                Some(NoPrice::DateNotAsked {
                    date: NOT_ASKED.into(),
                }),
                None,
            ),
        ] {
            let wrap = |no_price| Names::NoPrice { no_price };
            assert_eq!(
                no_price(Reason::date_not_asked(&crossing, date)),
                expected_not_asked.map(wrap),
                "date_not_asked at {date}"
            );
            assert_eq!(
                no_price(Reason::answered_absent(&crossing, date)),
                expected_absent.map(wrap),
                "answered_absent at {date}"
            );
        }
    }

    #[test]
    fn not_asked_is_built_only_from_prices_not_asked() {
        assert_eq!(
            Reason::not_asked(&Prices::NotAsked {}).map(|reason| reason.names().clone()),
            Some(Names::NoPrice {
                no_price: NoPrice::NotAsked {},
            })
        );
        let asked = Prices::Asked {
            crossing: crossing(CIK, listed()),
        };
        assert_eq!(Reason::not_asked(&asked), None);
    }

    #[test]
    fn a_split_reason_is_built_only_from_the_crossings_split_list() {
        let with_list = crossing(CIK, listed());
        let without = crossing(CIK, absent_list());

        assert_eq!(Reason::splits_absent(&with_list), None);
        assert_eq!(
            Reason::splits_absent(&without).map(|reason| reason.names().clone()),
            Some(Names::BasisUnproven {
                basis_unproven: BasisUnproven::SplitsAbsent {},
            })
        );

        let within = |crossing: &Crossing, split: &SplitFactor| {
            Reason::split_within(crossing, split, "2025-09-27".into(), "2026-09-30".into())
        };
        assert!(within(&with_list, &split()).is_some());
        assert_eq!(within(&without, &split()), None);
        let unlisted = SplitFactor {
            factor: "4:1".into(),
            ..split()
        };
        assert_eq!(
            within(&with_list, &unlisted),
            None,
            "a split the list does not hold built split_within"
        );
    }

    fn currency_unproven(reason: Option<Reason>) -> Option<CurrencyUnproven> {
        reason.map(|reason| match reason.names() {
            Names::CurrencyUnproven { currency_unproven } => currency_unproven.clone(),
            other => panic!("a currency constructor built {other:?}"),
        })
    }

    #[test]
    fn currency_differs_is_built_only_from_a_read_value_with_a_tag_not_in_the_closes_code() {
        let concept = Concept::GrossProfit;
        let differs = Some(CurrencyUnproven::CurrencyDiffers {
            concept,
            period: year_end(),
        });
        let stated = priced_in(stated_usd());

        for (state, expected) in [
            (read_in(&[Some("USD")]), None),
            (read_in(&[Some("USD"), Some("USD")]), None),
            (read_in(&[Some("CAD")]), differs.clone()),
            (read_in(&[Some("USD"), Some("CAD")]), differs.clone()),
            (read_in(&[None]), differs.clone()),
            (read_in(&[Some("usd")]), differs.clone()),
            (asserted("5"), None),
            (a_value(), None),
            (not_applicable(), None),
            (unknown(), None),
        ] {
            let row = row_where(concept, &state);
            assert_eq!(
                currency_unproven(Reason::currency_differs(&stated, &row, concept)),
                expected,
                "currency_differs was not built exactly from {state:?}"
            );
        }

        let unstated = priced_in(CloseCurrency::Unstated {
            reason: Unstated::NoRow {},
        });
        let row = row_where(concept, &read_in(&[Some("CAD")]));
        assert_eq!(
            Reason::currency_differs(&unstated, &row, concept),
            None,
            "currency_differs was built where the crossing states no currency"
        );
    }

    #[test]
    fn currency_unstated_is_built_only_from_an_asserted_value() {
        let concept = Concept::GrossProfit;
        let unstated = Some(CurrencyUnproven::CurrencyUnstated {
            concept,
            period: year_end(),
        });

        for (state, expected) in [
            (asserted("5"), unstated.clone()),
            (asserted("0"), unstated.clone()),
            (read_in(&[None]), None),
            (read_in(&[Some("CAD")]), None),
            (a_value(), None),
            (not_applicable(), None),
            (unknown(), None),
        ] {
            let row = row_where(concept, &state);
            assert_eq!(
                currency_unproven(Reason::currency_unstated(&row, concept)),
                expected,
                "currency_unstated was not built exactly from {state:?}"
            );
        }
    }

    #[test]
    fn close_currency_unstated_is_built_only_from_a_crossing_stating_none() {
        assert_eq!(
            Reason::close_currency_unstated(&priced_in(stated_usd())),
            None
        );
        for reason in [Unstated::NoRow {}, Unstated::RowsDisagree {}] {
            let crossing = priced_in(CloseCurrency::Unstated { reason });
            assert_eq!(
                currency_unproven(Reason::close_currency_unstated(&crossing)),
                Some(CurrencyUnproven::CloseCurrencyUnstated {}),
                "{reason:?}"
            );
        }
    }

    fn premises() -> Premises {
        Premises::under(NonZeroU32::MIN, Vec::new()).expect("no settings share a name")
    }

    fn results_at(period: Period) -> Results {
        Results::at(period, Vec::new()).expect("no metrics share a name")
    }

    #[test]
    fn a_hand_over_is_one_filers_with_each_period_once() {
        let history = || History::of(CIK.into(), Vec::new());
        let asked = |cik: &str| Prices::Asked {
            crossing: crossing(cik, listed()),
        };

        let of = |prices: Prices, results: Vec<Results>| {
            HandOver::of(history(), prices, premises(), results)
        };
        assert!(of(asked(CIK), vec![results_at(year_end())]).is_some());
        assert!(of(Prices::NotAsked {}, Vec::new()).is_some());
        assert!(
            of(asked("0000789019"), Vec::new()).is_none(),
            "a crossing for another filer was handed over"
        );
        assert!(
            of(
                Prices::NotAsked {},
                vec![results_at(year_end()), results_at(year_end())]
            )
            .is_none(),
            "a period was handed over twice"
        );
    }

    #[test]
    fn a_name_is_stated_once_among_settings_and_among_metrics() {
        let setting = || Setting {
            name: "a".into(),
            value: "1".into(),
        };
        assert!(Premises::under(NonZeroU32::MIN, vec![setting(), setting()]).is_none());

        let metric = || Metric {
            name: "a".into(),
            outcome: Outcome::Value {
                figure: "1".into(),
                notes: Notes::none(),
            },
        };
        assert!(Results::at(year_end(), vec![metric(), metric()]).is_none());
    }
}
