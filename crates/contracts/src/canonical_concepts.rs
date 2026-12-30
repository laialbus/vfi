//! The canonical concept vocabulary at v4: what normalize resolves and analyze
//! consumes.
//!
//! `contracts/canonical-concepts/v4.toml` is the surface and it is frozen. This
//! is that surface as Rust — the two shapes a period takes, the three states a
//! concept resolves to, the five filer kinds, and the twenty-eight concepts,
//! each read on the four axes the file defines once and names once per concept,
//! and the [`History`] of one filer that the boundary carries. Why each concept is in the set and what each reading was argued against is
//! `docs/adr/canonical-concepts.md` and the open-questions record beside it,
//! what v2 reshaped is `docs/adr/what-normalize-emits.md`, why v3 carries a
//! source tag's currency is
//! `docs/adr/which-currency-a-close-may-stand-beside.md`, why v4 carries the
//! stand-in kept beside a read value is
//! `docs/adr/what-a-reader-is-told-where-a-filers-own-tags-disagree.md`, and
//! none of that argument is repeated here.
//!
//! What the type states is the shape; what the file states is the content. A
//! concept's meaning, a kind's accounting shape, revenue's reading per kind and
//! the two conditional silence clauses are prose, so they stay in the bytes: a
//! copy of them here would be a transcription nothing compares.
//!
//! [`Period`] is stated here rather than borrowed from the fetch → normalize
//! boundary, because the stage that consumes this contract reads this one and
//! no other. Both surfaces are frozen, so the two statements cannot drift in
//! place.
//!
//! A [`Value`](Resolution::Value) names the way it was set rather than leaving
//! it to be read off which of its fields are filled in. [`SetBy`] is that name,
//! and it is an enum for the reason the states are: a writer that dropped a
//! source tag would otherwise turn a read figure into an asserted one, a
//! well-formed value of another way that nothing would flag.
//!
//! The two absences are kept apart by what each can be built from, which is the
//! reason for compiling the vocabulary rather than remembering it.
//! `NotApplicable` takes an [`Excluded`], which only a concept's own
//! applicability clause hands out and only for a kind that clause omits.
//! `Unknown` takes [`Attempts`], which is at least one [`Attempt`] under the
//! accession of the filing it ran in — what a resolution that ran has to show
//! for itself. The two witnesses come from disjoint inputs, so neither absence
//! is reachable from the other's evidence — and a filer whose kind has not been
//! established has no `Kind` to ask a clause about at all, so it resolves
//! through the attempt and never to a correct absence nobody established.

shapes! {
    /// A period of the filer's history, which is what a row of resolved
    /// concepts is keyed by: one of these, never both and never neither.
    ///
    /// Its dates are the whole of its name. Nothing here carries a year, a
    /// quarter, a fiscal label, a length or an ordinal, and two periods are one
    /// exactly when their dates are equal character for character — so an
    /// instant and a duration are never one, whatever dates they share.
    ///
    /// The dates cross as the characters the facts carried them, for the reason
    /// the amounts do: a date parsed on the way out is a reading the consumer
    /// cannot check against what was filed.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum Period {
        /// The date the period is stated at.
        Instant { at: Box<str> },
        /// The date the period starts and the date it ends.
        Duration { start: Box<str>, end: Box<str> },
    }
}

names! {
    /// The accounting shape a filer presents, which decides which concepts
    /// apply to it and, for revenue, what one means.
    ///
    /// A fact about the filer, established before any concept is looked up. A
    /// filer whose shape fits none of these is assigned none, which is why the
    /// producer holds an optional kind and this type has no member for it.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Kind {
        Operating,
        Bank,
        Insurer,
        Reit,
        InvestmentCompany,
    }
}

names! {
    /// Whether a concept is measured over a period or at an instant.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Measure {
        Flow,
        Balance,
    }
}

names! {
    /// What a concept's figure counts.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Unit {
        Currency,
        CurrencyPerShare,
        Shares,
    }
}

names! {
    /// How a concept's figure is signed.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Sign {
        AsPresented,
        Magnitude,
    }
}

names! {
    /// What a period's facts carrying nothing a concept resolves from reads as.
    ///
    /// `Conditional` names the reading, not the condition: the file publishes
    /// that with the concept, as `zero_when` and `unknown_when`.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Silence {
        Unknown,
        Zero,
        Conditional,
    }
}

names! {
    /// The concepts the vocabulary publishes, in the order it publishes them.
    ///
    /// The set is what M5's metrics consume and nothing else, so a concept is
    /// added by publishing a version rather than by declaring a member here.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum Concept {
        Revenue,
        GrossProfit,
        OperatingIncome,
        PretaxIncome,
        IncomeTaxExpense,
        NetIncome,
        InterestExpense,
        DepreciationAndAmortization,
        PreferredDividends,
        EarningsPerShareDiluted,
        DilutedSharesWeightedAverage,
        SharesOutstanding,
        DividendsDeclaredPerShare,
        TotalAssets,
        CurrentAssets,
        Inventory,
        CashAndEquivalents,
        ShortTermInvestments,
        TotalLiabilities,
        CurrentLiabilities,
        ShortTermDebt,
        LongTermDebt,
        ShareholdersEquity,
        PreferredEquity,
        RetainedEarnings,
        OperatingCashFlow,
        CapitalExpenditure,
        DividendsPaid,
    }
}

/// The kinds a concept applies to.
///
/// Obtainable only from a concept, because it is half of what `NotApplicable`
/// is built from and a clause assembled anywhere else would be one the
/// vocabulary never published.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Applicability(&'static [Kind]);

impl Applicability {
    pub fn kinds(self) -> &'static [Kind] {
        self.0
    }

    pub fn admits(self, kind: Kind) -> bool {
        self.0.contains(&kind)
    }

    /// The witness that this clause excludes `kind`, and nothing where it
    /// admits it. The only way to obtain one.
    ///
    /// It takes a kind rather than an optional one on purpose: where the kind
    /// has not been established there is nothing to ask, so the call cannot be
    /// made and the absence cannot be built.
    pub fn excluding(self, kind: Kind) -> Option<Excluded> {
        (!self.admits(kind)).then_some(Excluded { kind, clause: self })
    }
}

/// A filer's kind together with the applicability clause that excludes it: the
/// whole of what `NotApplicable` is built from, and reachable only through
/// [`Applicability::excluding`].
///
/// Two fields rather than one value because the state carries both, and one
/// value rather than two fields on the state because a kind and a clause put
/// side by side are a pair anyone can make, including a pair where the clause
/// admits the kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Excluded {
    kind: Kind,
    clause: Applicability,
}

impl Excluded {
    pub fn kind(self) -> Kind {
        self.kind
    }

    pub fn clause(self) -> Applicability {
        self.clause
    }
}

/// One candidate a resolution attempt considered, and the rule that declined
/// it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Declined {
    pub candidate: Box<str>,
    pub rule: Box<str>,
}

/// What a resolution attempt that ran has to show for itself, which is what
/// `Unknown` is built from, one of these per filing that answered the period.
///
/// This crate holds no logic and cannot watch an attempt run. What it holds is
/// that this witness and [`Excluded`] are made from disjoint inputs — candidates
/// and rules on one side, a kind and a clause on the other — so a lookup that
/// failed has nothing to build a correct absence out of, and a kind that
/// excludes a concept has nothing to build a failure out of.
///
/// An attempt that considered no candidate is one of these with nothing
/// declined. It is not an empty case: it still ran, and the filing it ran in is
/// what [`Attempted`] puts beside it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Attempt {
    declined: Vec<Declined>,
}

impl Attempt {
    pub fn that_ran(declined: Vec<Declined>) -> Self {
        Attempt { declined }
    }

    pub fn declined(&self) -> &[Declined] {
        &self.declined
    }
}

/// One filing's attempt, under the accession of the filing it ran in.
///
/// Inside one filing a candidate is named by its rule and that is enough.
/// Across the filings that answer one period the same rules decline the same
/// way in each, so a flat list of candidates could not say which filing tried
/// what, and an attempt that considered none would be nothing at all.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Attempted {
    accession: Box<str>,
    attempt: Attempt,
}

impl Attempted {
    pub fn in_filing(accession: Box<str>, attempt: Attempt) -> Self {
        Attempted { accession, attempt }
    }

    pub fn accession(&self) -> &str {
        &self.accession
    }

    pub fn attempt(&self) -> &Attempt {
        &self.attempt
    }
}

/// What left a concept undecided where the filings that produced a value tied
/// and nothing beneath the tie broke it: the tied filings, and the tie itself.
///
/// The reason is the tie, so nothing here names one. Which filings can tie, and
/// on what, is the ruleset's and not this contract's.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tie {
    accessions: Vec<Box<str>>,
}

impl Tie {
    pub fn between(accessions: Vec<Box<str>>) -> Self {
        Tie { accessions }
    }

    pub fn accessions(&self) -> &[Box<str>] {
        &self.accessions
    }
}

/// The whole of what `Unknown` is built from: every filing that answered the
/// period, each under its own accession, and the tie where one survived.
///
/// At least one, which the split into a first and the rest holds rather than
/// checks. A period no filing answered is a period alignment does not admit, so
/// an `Unknown` with nothing attempted is the empty case the published state
/// set closes itself against — and behind a plain `Vec` it would be a value
/// anyone could write.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Attempts {
    first: Attempted,
    rest: Vec<Attempted>,
    undecided: Option<Tie>,
}

impl Attempts {
    pub fn in_filings(first: Attempted, rest: Vec<Attempted>) -> Self {
        Attempts {
            first,
            rest,
            undecided: None,
        }
    }

    /// The same attempts, with the tie that left the concept undecided.
    pub fn undecided_by(self, tie: Tie) -> Self {
        Attempts {
            undecided: Some(tie),
            ..self
        }
    }

    /// Every filing's attempt, in the order they were given.
    pub fn in_each_filing(&self) -> impl Iterator<Item = &Attempted> {
        std::iter::once(&self.first).chain(&self.rest)
    }

    pub fn tie(&self) -> Option<&Tie> {
        self.undecided.as_ref()
    }
}

/// One element a rule read a figure out of, named the way the boundary on the
/// other side names it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceTag {
    pub taxonomy: Box<str>,
    pub tag: Box<str>,
    /// The currency code the fact's unit key names, as its characters: `CAD`
    /// for `CAD` and for `CAD/shares`. Present exactly where the concept's unit
    /// is a currency or a currency per share, and never for a count of shares.
    pub currency: Option<Box<str>>,
}

/// A rule as the pair that names it: the version of the registry it was read
/// under, and its id within that registry.
///
/// Both halves, because replaying a value means running that id against that
/// registry, and an id alone names a rule that may since have been edited.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Rule {
    pub registry: Box<str>,
    pub id: Box<str>,
}

carries! {
    /// A stand-in the registry marks to be kept, which candidate choice dropped
    /// behind an exact reading in the filing that set the value, at the value's
    /// period.
    ///
    /// It is kept whether or not its amount equals the value's: nothing here
    /// says the two differ, and nothing was compared to keep it.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct KeptBeside {
        fields {
            /// As the characters it was published as, the way the value's is.
            pub amount: Box<str>,
            /// Every element the stand-in's rule read, each with its currency
            /// where the value's own tags carry one.
            pub source_tags: Vec<SourceTag>,
            pub rule: Rule,
        }
    }
}

shapes! {
    /// The way a `Value` was set: one of three, never both and never neither.
    ///
    /// The way is carried, not inferred from which fields are filled in. Read
    /// off the fields instead, a value that lost its source tag would be a
    /// well-formed asserted one and a value that lost its rule a well-formed
    /// silence zero — each the plausible wrong answer, and each invisible to a
    /// reader checking only that the value is well formed.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum SetBy {
        /// A registry rule read the figure out of an answering filing's facts.
        ///
        /// Every element the rule read directly: one for a `tag`, one per
        /// operand for a `sum`, the element term for a `difference`. A
        /// difference's concept operand is a resolved concept rather than an
        /// element, and the rule's id names it, so a replay walks to it again
        /// rather than reading a copy kept here.
        ///
        /// Only this way holds figures kept beside it, because only a reading
        /// has a filing whose other candidates candidate choice ranked.
        Read {
            source_tags: Vec<SourceTag>,
            filing: Box<str>,
            rule: Rule,
            kept_beside: Vec<KeptBeside>,
        },
        /// An override in the filer's registry file stated the figure outright
        /// for the period.
        ///
        /// The filing is the one the assertion cites, and not the filing that
        /// answered the period: an assertion is total, so which answering
        /// filing was filed last says nothing about where the figure came from.
        /// No source tag, because it was read from none.
        Asserted { rule: Rule, filing: Box<str> },
        /// No filing answering the period reached the concept, and the
        /// concept's published silence reading supplied the figure.
        ///
        /// The registry is the version under which nothing reached the concept,
        /// which is what a replay of the figure needs and the only thing this
        /// way has to name. A version with no rule id beside it is not a rule,
        /// so this way still carries no tag, no filing and no rule.
        Silence {
            reading: Silence,
            registry: Box<str>,
        },
    }
}

shapes! {
    published as declared;

    /// What a concept resolves to: one of the three states, never both and
    /// never neither.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub enum Resolution {
        /// The concept resolved to an amount, with the provenance M4 requires
        /// of every resolved value: the way it was set, and what that way has
        /// to name.
        ///
        /// The amount crosses as the characters it was published as, for the
        /// reason it crossed into normalize that way: a binary float is a lossy
        /// reading of a published decimal, and this crate depends on nothing
        /// that could hold one losslessly.
        Value { amount: Box<str>, set_by: SetBy },
        /// The concept does not exist for this filer's accounting shape.
        NotApplicable { excluded: Excluded },
        /// A resolution attempt ran in every filing that answered the period
        /// and none of them returned a figure.
        Unknown { attempted: Attempts },
    }
}

/// What the vocabulary states about a concept besides its name, in the order a
/// published entry states its keys.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Definition {
    pub measure: Measure,
    pub unit: Unit,
    pub sign: Sign,
    pub applies_to: Applicability,
    pub silence: Silence,
}

impl Concept {
    /// This concept as the vocabulary reads it.
    pub fn definition(self) -> Definition {
        use Kind::{Operating, Reit};
        use Measure::{Balance, Flow};
        use Sign::{AsPresented, Magnitude};
        use Unit::{Currency, CurrencyPerShare, Shares};

        /// One published entry, its arguments in the order the entry states its
        /// keys, so an arm below reads against the lines it transcribes.
        const fn stated(
            measure: Measure,
            unit: Unit,
            sign: Sign,
            applies_to: &'static [Kind],
            silence: Silence,
        ) -> Definition {
            Definition {
                measure,
                unit,
                sign,
                applies_to: Applicability(applies_to),
                silence,
            }
        }

        match self {
            Concept::Revenue => stated(Flow, Currency, AsPresented, Kind::ALL, Silence::Unknown),
            Concept::GrossProfit => {
                stated(Flow, Currency, AsPresented, &[Operating], Silence::Unknown)
            }
            Concept::OperatingIncome => stated(
                Flow,
                Currency,
                AsPresented,
                &[Operating, Reit],
                Silence::Unknown,
            ),
            Concept::PretaxIncome => {
                stated(Flow, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::IncomeTaxExpense => {
                stated(Flow, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::NetIncome => stated(Flow, Currency, AsPresented, Kind::ALL, Silence::Unknown),
            Concept::InterestExpense => {
                stated(Flow, Currency, Magnitude, Kind::ALL, Silence::Unknown)
            }
            Concept::DepreciationAndAmortization => {
                stated(Flow, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::PreferredDividends => {
                stated(Flow, Currency, Magnitude, Kind::ALL, Silence::Unknown)
            }
            Concept::EarningsPerShareDiluted => stated(
                Flow,
                CurrencyPerShare,
                AsPresented,
                Kind::ALL,
                Silence::Unknown,
            ),
            Concept::DilutedSharesWeightedAverage => {
                stated(Flow, Shares, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::SharesOutstanding => {
                stated(Balance, Shares, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::DividendsDeclaredPerShare => stated(
                Flow,
                CurrencyPerShare,
                AsPresented,
                Kind::ALL,
                Silence::Conditional,
            ),
            Concept::TotalAssets => {
                stated(Balance, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::CurrentAssets => stated(
                Balance,
                Currency,
                AsPresented,
                &[Operating],
                Silence::Unknown,
            ),
            Concept::Inventory => stated(
                Balance,
                Currency,
                AsPresented,
                &[Operating],
                Silence::Unknown,
            ),
            Concept::CashAndEquivalents => {
                stated(Balance, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::ShortTermInvestments => {
                stated(Balance, Currency, AsPresented, &[Operating], Silence::Zero)
            }
            Concept::TotalLiabilities => {
                stated(Balance, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::CurrentLiabilities => stated(
                Balance,
                Currency,
                AsPresented,
                &[Operating],
                Silence::Unknown,
            ),
            Concept::ShortTermDebt => {
                stated(Balance, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::LongTermDebt => {
                stated(Balance, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::ShareholdersEquity => {
                stated(Balance, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::PreferredEquity => {
                stated(Balance, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::RetainedEarnings => {
                stated(Balance, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::OperatingCashFlow => {
                stated(Flow, Currency, AsPresented, Kind::ALL, Silence::Unknown)
            }
            Concept::CapitalExpenditure => {
                stated(Flow, Currency, Magnitude, Kind::ALL, Silence::Unknown)
            }
            Concept::DividendsPaid => {
                stated(Flow, Currency, Magnitude, Kind::ALL, Silence::Conditional)
            }
        }
    }
}

holds! {
    /// What normalize hands analyze for one filer: the filer, and a row per
    /// period the period-alignment ruleset admits.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct History {
        filer: Box<str> => [
            "per filer",
            "named by its CIK left-padded with zeros to ten digits",
        ],
        periods: Vec<Row> => [
            "the periods the period-alignment ruleset admits",
            "as a set whose order means nothing",
        ],
    }
}

impl History {
    /// `filer`'s history, with one row per period the ruleset admits. Which
    /// periods those are, and that each is there once, is the producer's.
    pub fn of(filer: Box<str>, periods: Vec<Row>) -> Self {
        History { filer, periods }
    }

    /// The filer, as the ten digits the fetch boundary carries.
    pub fn filer(&self) -> &str {
        &self.filer
    }

    /// Each period the ruleset admits, once. The order means nothing, and the
    /// last is not the latest.
    pub fn periods(&self) -> &[Row] {
        &self.periods
    }
}

holds! {
    /// One period, named by its dates alone, and every concept at it.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct Row {
        period: Period => [
            "each named by its dates alone in one of the two shapes below",
        ],
        /// One per concept, in the order the vocabulary publishes them, which is
        /// what makes every concept present exactly once.
        resolutions: Vec<Resolution> => [
            "and at each of them every concept below exactly once",
            "in one of the three states below",
        ],
    }
}

impl Row {
    /// `period`, with the state each concept takes at it in the order the
    /// vocabulary publishes them. One per concept is the array's length, so a
    /// row short of a concept cannot be built.
    pub fn at(period: Period, resolutions: [Resolution; Concept::ALL.len()]) -> Self {
        Row {
            period,
            resolutions: resolutions.into(),
        }
    }

    pub fn period(&self) -> &Period {
        &self.period
    }

    /// Every concept the vocabulary publishes, in the order it publishes them,
    /// with the state it takes here.
    pub fn concepts(&self) -> impl Iterator<Item = (Concept, &Resolution)> {
        Concept::ALL.iter().copied().zip(&self.resolutions)
    }

    /// The state `concept` takes here.
    pub fn of(&self, concept: Concept) -> &Resolution {
        let at = Concept::ALL
            .iter()
            .position(|held| *held == concept)
            .expect("every concept is a member of the set of all of them");
        &self.resolutions[at]
    }
}

/// The types above against the bytes they transcribe.
///
/// The contracts gate digests `v4.toml` and never reads it, so a type that
/// drifted from the surface it states would stay green on every gate this
/// repository has. This is the comparison that closes that: a name, a member or
/// a reading changed on either side leaves the two readings unequal, and the
/// failure prints both.
#[cfg(test)]
mod states_what_is_published {
    use super::{
        Concept, History, KeptBeside, Kind, Measure, Period, Resolution, Row, SetBy, Sign,
        Silence, Unit,
    };
    use crate::published::Contract;

    /// The file this module states, relative to the repository root, named here
    /// and nowhere else in this module.
    const PATH: &str = "contracts/canonical-concepts/v4.toml";

    fn published() -> Contract {
        Contract::at(PATH)
    }

    /// What the published bytes do not state is which fields a state carries, so
    /// the comparison is over the names.
    #[test]
    fn the_states_are_the_ones_the_published_bytes_name() {
        let published = published();

        assert_eq!(
            Resolution::PUBLISHED_NAMES,
            published.names_under("state"),
            "the shapes `Resolution` declares are not the [[state]] names {PATH} states"
        );
    }

    /// That a period is one shape and never both and never neither is the
    /// enum's, and the compiler holds it. What is compared here is which shapes
    /// there are and how many dates each takes.
    #[test]
    fn a_period_takes_the_shapes_the_published_bytes_name() {
        let declared: Vec<(&str, usize)> = Period::offered()
            .into_iter()
            .map(|(shape, dates)| (shape, dates.len()))
            .collect();

        let published = published();
        let stated: Vec<(&str, usize)> = published
            .occurrences("period.shape")
            .iter()
            .map(|pairs| {
                let name =
                    published.unquoted(published.value_of(pairs, "name", "[[period.shape]]"));
                let dates = published.value_of(pairs, "dates", "[[period.shape]]");
                let dates = dates.parse().unwrap_or_else(|_| {
                    panic!("{PATH} states `dates = {dates}`, which is no count")
                });
                (name, dates)
            })
            .collect();

        assert_eq!(
            declared, stated,
            "the shapes `Period` declares are not the [[period.shape]] entries {PATH} states"
        );
    }

    #[test]
    fn the_kinds_are_the_ones_the_published_bytes_name() {
        let published = published();

        assert_eq!(
            Kind::PUBLISHED_NAMES,
            published.names_under("kind"),
            "the members `Kind` declares are not the [[kind]] names {PATH} states"
        );
    }

    #[test]
    fn the_concepts_are_the_ones_the_published_bytes_name() {
        let published = published();

        assert_eq!(
            Concept::PUBLISHED_NAMES,
            published.names_under("concept"),
            "the members `Concept` declares are not the [[concept]] names {PATH} states"
        );
    }

    /// The four axes a concept is read on. Each is published as a set of
    /// definitions rather than a set of entries, so the members are the table
    /// names under the axis.
    #[test]
    fn the_readings_are_the_ones_the_published_bytes_define() {
        let published = published();
        let axes = [
            ("measure", Measure::PUBLISHED_NAMES),
            ("unit", Unit::PUBLISHED_NAMES),
            ("sign", Sign::PUBLISHED_NAMES),
            ("silence", Silence::PUBLISHED_NAMES),
        ];

        for (axis, offered) in axes {
            assert_eq!(
                offered,
                published.tables_under(axis),
                "the members declared for `{axis}` are not the [{axis}.…] tables {PATH} defines"
            );
        }
    }

    #[test]
    fn each_concept_is_read_as_the_published_bytes_read_it() {
        let published = published();
        let stated = published.occurrences("concept");
        assert_eq!(
            Concept::ALL.len(),
            stated.len(),
            "`Concept` declares a different number of members than {PATH} states entries"
        );

        for (concept, entry) in Concept::ALL.iter().zip(&stated) {
            let name = published.unquoted(published.value_of(entry, "name", "[[concept]]"));
            let read = concept.definition();

            for (axis, declared) in [
                ("measure", read.measure.published_name()),
                ("unit", read.unit.published_name()),
                ("sign", read.sign.published_name()),
                ("silence", read.silence.published_name()),
            ] {
                assert_eq!(
                    declared,
                    published.unquoted(published.value_of(entry, axis, "[[concept]]")),
                    "`{name}` is declared with a {axis} {PATH} does not state for it"
                );
            }

            let admitted: Vec<&str> = read
                .applies_to
                .kinds()
                .iter()
                .map(Kind::published_name)
                .collect();
            let stated_kinds: Vec<&str> = published
                .members(published.value_of(entry, "applies_to", "[[concept]]"))
                .into_iter()
                .map(|kind| published.unquoted(kind))
                .collect();

            assert_eq!(
                admitted, stated_kinds,
                "`{name}` is declared applicable to kinds {PATH} does not state for it"
            );
        }
    }

    /// What the `Value` state says of how a value was set, as the published
    /// bytes state it.
    fn carried_by_a_value(published: &Contract) -> &str {
        let value = published
            .occurrences("state")
            .into_iter()
            .find(|pairs| published.value_of(pairs, "name", "[[state]]") == "\"Value\"")
            .unwrap_or_else(|| panic!("{PATH} states no `Value` state"));
        published.unquoted(published.value_of(&value, "carries", "[[state]]"))
    }

    /// The `Value` state lists what a figure kept beside a read value carries
    /// at the end of one sentence: `its amount`, `its source tags …`, `and its
    /// rule …`. Each item opens with the field that holds it, spelled with
    /// spaces, and that opening is what is compared.
    #[test]
    fn a_figure_kept_beside_carries_what_the_published_bytes_list() {
        let published = published();
        let carries = carried_by_a_value(&published);

        let (_, listed) = carries
            .split_once("each carrying: ")
            .unwrap_or_else(|| panic!("{PATH} does not list what a figure kept beside carries"));
        let (listed, _) = listed
            .split_once(". ")
            .unwrap_or_else(|| panic!("{PATH} does not close that list with its sentence"));
        let stated: Vec<&str> = listed
            .split(", ")
            .map(|item| item.strip_prefix("and ").unwrap_or(item))
            .collect();

        assert_eq!(
            KeptBeside::FIELDS.len(),
            stated.len(),
            "`KeptBeside` declares {:?} and {PATH} lists {stated:?}",
            KeptBeside::FIELDS
        );
        for (field, item) in KeptBeside::FIELDS.iter().zip(&stated) {
            let opening = format!("its {}", field.replace('_', " "));
            assert!(
                item.starts_with(&opening),
                "`KeptBeside.{field}` is not what {PATH} lists as `{item}`"
            );
        }
    }

    /// The ways `carries` names, in its order: each opens a sentence of its own
    /// and stands before that sentence's first colon, and a sentence that names
    /// no way holds none.
    fn ways_named(carries: &str) -> Vec<&str> {
        carries
            .split(". ")
            .filter_map(|sentence| sentence.split_once(':'))
            .map(|(way, _)| way)
            .collect()
    }

    #[test]
    fn the_ways_a_value_was_set_are_the_ones_the_published_bytes_name() {
        let published = published();
        let carries = carried_by_a_value(&published);

        assert_eq!(
            SetBy::PUBLISHED_NAMES,
            ways_named(carries),
            "the ways `SetBy` declares are not the ones the `Value` state of {PATH} names"
        );
    }

    /// The comparison above over a copy of the line with a way more, at each
    /// place one can stand, and with each way taken out.
    #[test]
    fn a_way_more_or_fewer_in_the_published_line_is_not_the_ways_offered() {
        let published = published();
        let carries = carried_by_a_value(&published);
        let sentences: Vec<&str> = carries.split(". ").collect();

        for at in 0..=sentences.len() {
            let mut planted = sentences.clone();
            planted.insert(at, "invented: the filing, and no tag");
            assert_ne!(SetBy::PUBLISHED_NAMES, ways_named(&planted.join(". ")));
        }
        for way in SetBy::PUBLISHED_NAMES {
            let kept: Vec<&str> = sentences
                .iter()
                .copied()
                .filter(|sentence| !sentence.starts_with(&format!("{way}: ")))
                .collect();
            assert_eq!(kept.len() + 1, sentences.len(), "`{way}` was not taken out");
            assert_ne!(SetBy::PUBLISHED_NAMES, ways_named(&kept.join(". ")));
        }
    }

    /// The carries line names the three ways in order, each before a colon,
    /// and states the figures kept beside under `read` alone. The match names
    /// every field of the other two ways, so either of them gaining a place
    /// for such a figure stops this compiling.
    #[test]
    fn only_a_read_value_holds_a_figure_beside_it() {
        let published = published();
        let carries = carried_by_a_value(&published);

        let way = |name: &str| {
            carries
                .find(&format!(" {name}: "))
                .unwrap_or_else(|| panic!("{PATH} does not name the way `{name}`"))
        };
        let &[read, asserted, silence] = SetBy::PUBLISHED_NAMES else {
            panic!("`SetBy` declares {:?}", SetBy::PUBLISHED_NAMES);
        };
        let (read, asserted, silence) = (way(read), way(asserted), way(silence));
        assert!(read < asserted && asserted < silence);
        let beside: Vec<usize> = carries.match_indices("beside").map(|(at, _)| at).collect();
        assert!(
            !beside.is_empty() && beside.iter().all(|at| read < *at && *at < asserted),
            "{PATH} states a figure beside a value outside its read way"
        );

        let holds_one = |set_by: &SetBy| match set_by {
            SetBy::Read {
                source_tags: _,
                filing: _,
                rule: _,
                kept_beside: _,
            } => true,
            SetBy::Asserted { rule: _, filing: _ } => false,
            SetBy::Silence {
                reading: _,
                registry: _,
            } => false,
        };
        assert!(!holds_one(&SetBy::Silence {
            reading: Silence::Zero,
            registry: "1".into(),
        }));
    }

    /// The boundary states what one filer's history holds as one sentence, so
    /// the comparison is over its clauses: every clause the line states is held
    /// by exactly one field of `History` or `Row`, and no field holds a clause
    /// the line does not state. Order is not compared, because the line names
    /// the set of periods around the shape each one takes, and the type nests
    /// the one inside the other.
    #[test]
    fn a_history_holds_what_the_published_boundary_carries() {
        let published = published();
        let boundary = published.keys_of("boundary");
        let carries = published.unquoted(published.value_of(&boundary, "carries", "[boundary]"));
        let mut stated: Vec<&str> = carries.split([':', ';', ',']).map(str::trim).collect();

        let held: Vec<(String, &str)> = History::HOLDS
            .iter()
            .map(|(field, clause)| (format!("History.{field}"), *clause))
            .chain(
                Row::HOLDS
                    .iter()
                    .map(|(field, clause)| (format!("Row.{field}"), *clause)),
            )
            .collect();
        let mut declared: Vec<&str> = held.iter().map(|(_, clause)| *clause).collect();

        stated.sort_unstable();
        declared.sort_unstable();
        assert_eq!(
            declared, stated,
            "the clauses `History` and `Row` hold are not the clauses of [boundary] carries in \
             {PATH}, which they hold as {held:#?}"
        );
    }

    /// The enums close what the file closes. Nothing here compares a shape: it
    /// checks that the premise the shape rests on is still the published one,
    /// because an enum over a set the file had reopened would be wrong in a way
    /// no name comparison could show.
    #[test]
    fn the_sets_the_types_close_are_the_sets_the_published_bytes_close() {
        let published = published();

        for set in ["state_set", "kind_set"] {
            let stated = published.keys_of(set);
            assert_eq!(
                published.value_of(&stated, "closed", set),
                "true",
                "{PATH} no longer states [{set}] closed, and the enum closing it rests on that"
            );
        }
    }
}

/// The separation the milestone asks for, as what each absence can be built
/// from.
#[cfg(test)]
mod the_absences_are_built_from_disjoint_witnesses {
    use super::{Concept, Kind};

    /// The one route to `NotApplicable`, walked over every concept and every
    /// kind: a witness for exactly the kinds a clause omits, and none for the
    /// kinds it admits. A lookup that failed holds neither of these, so it has
    /// no route at all.
    #[test]
    fn a_clause_hands_out_a_witness_for_the_kinds_it_omits_and_no_others() {
        for concept in Concept::ALL {
            let clause = concept.definition().applies_to;
            for kind in Kind::ALL {
                match clause.excluding(*kind) {
                    Some(excluded) => {
                        assert!(
                            !clause.admits(*kind),
                            "{concept:?} handed out a witness against {kind:?}, which it applies to"
                        );
                        assert_eq!(excluded.kind(), *kind);
                        assert_eq!(excluded.clause(), clause);
                    }
                    None => assert!(
                        clause.admits(*kind),
                        "{concept:?} handed out no witness against {kind:?}, which it omits"
                    ),
                }
            }
        }
    }
}
