//! The types the stages compile against at the boundaries between them.
//!
//! A contract is data: `contracts/<name>/v<N>.<ext>`, frozen the moment its
//! digest reaches `contracts/<name>/versions` and kept frozen by the contracts
//! gate. This crate is the code beside those bytes — one module per contract,
//! holding the Rust the stages on either side of it are written against.
//!
//! Nothing here retrieves, maps or computes. The crate depends on no other, so
//! the stage that produces a value and the stage that consumes it can both name
//! the same type without either learning anything about the other, which is
//! what anchor 3 asks of a boundary and what a stage-to-stage edge would break.
//!
//! The published bytes stay the single source, and a transcription nothing
//! compares is the unchecked duplication the one-source-of-truth invariant
//! bans. So each module carries the comparison as its own test: what a type
//! holds read off its own declaration by the macros below, what the contract
//! states read out of the contract file, and both printed when they part. `cargo test`
//! runs it, which is the tests gate — no gate was added for it.
//!
//! Each closed set offers its names as text, spelled as its contract's file
//! spells them: `published_name` for the case it is handed, and
//! `PUBLISHED_NAMES` for the set in the order the type declares it. A name is a
//! label the parts of the system pass to one another and not words for a
//! reader. Why it is offered here is
//! `docs/adr/how-the-names-a-contract-states-reach-the-shell.md`.
//!
//! The macros, and the reading of TOML those tests share, sit here rather than
//! in whichever module needed them first, so that a second contract compiles
//! against one reader rather than a copy of one.

/// A type that carries what one side of a boundary hands the other, together
/// with the names of the fields it carries.
///
/// The names come from the declaration itself, so the comparison this crate
/// makes is against the type. Writing them out a second time would put a third
/// reading between the published bytes and the code, and a field renamed in the
/// struct alone would then still agree with it.
///
/// `fields { … }` are the fields the contract names, and are what is compared.
/// A contract that says a value holds its fields *and* something else — a
/// collection the boundary carries rather than a named field — declares that in
/// `and { … }`, which the comparison leaves alone.
///
/// A field without `pub` is private, for a type whose constructor holds what
/// the contract states of the whole — one filer, each name once — which a
/// public field would be a way around.
macro_rules! carries {
    (
        $(#[$type_doc:meta])*
        pub struct $name:ident {
            fields {
                $( $(#[$field_doc:meta])* $vis:vis $field:ident : $field_type:ty, )+
            }
            $(
                and {
                    $( $(#[$held_doc:meta])* pub $held:ident : $held_type:ty, )+
                }
            )?
        }
    ) => {
        $(#[$type_doc])*
        pub struct $name {
            $( $(#[$field_doc])* $vis $field: $field_type, )+
            $( $( $(#[$held_doc])* pub $held: $held_type, )+ )?
        }

        #[cfg(test)]
        impl $name {
            const FIELDS: &'static [&'static str] = &[$(stringify!($field)),+];
        }
    };
}

/// The rule that turns a declared name into the one the published bytes state:
/// `AllowanceSpent` is `allowance_spent`, and that is the whole of it. A name
/// the rule does not cover leaves the crate's comparisons unequal, which is the
/// direction to be wrong in: it reports a difference that is only a spelling,
/// and never passes over one that is not.
mod spelling {
    const fn opens_a_word(declared: &[u8], at: usize) -> bool {
        at > 0 && declared[at].is_ascii_uppercase()
    }

    pub(crate) const fn length(declared: &str) -> usize {
        let declared = declared.as_bytes();
        let mut length = 0;
        let mut at = 0;
        while at < declared.len() {
            length += if opens_a_word(declared, at) { 2 } else { 1 };
            at += 1;
        }
        length
    }

    /// `declared` as published, where `LENGTH` is its [`length`].
    pub(crate) const fn published<const LENGTH: usize>(declared: &str) -> [u8; LENGTH] {
        let declared = declared.as_bytes();
        let mut spelled = [0; LENGTH];
        let mut end = 0;
        let mut at = 0;
        while at < declared.len() {
            if opens_a_word(declared, at) {
                spelled[end] = b'_';
                end += 1;
            }
            spelled[end] = declared[at].to_ascii_lowercase();
            end += 1;
            at += 1;
        }
        spelled
    }

    pub(crate) const fn text(spelled: &[u8]) -> &str {
        match std::str::from_utf8(spelled) {
            Ok(text) => text,
            Err(_) => panic!("a declared name is text, and the rule keeps it so"),
        }
    }
}

/// The published name of one declared case, made at compile time: by the rule
/// in [`spelling`], or `as_declared` for a set whose file states its names the
/// way the type does.
macro_rules! spelled {
    (by_rule $declared:ident) => {
        const {
            const DECLARED: &str = stringify!($declared);
            const SPELLED: [u8; $crate::spelling::length(DECLARED)] =
                $crate::spelling::published(DECLARED);
            $crate::spelling::text(&SPELLED)
        }
    };
    (as_declared $declared:ident) => {
        stringify!($declared)
    };
}

/// A type whose value takes one of several shapes, together with each shape's
/// name and the names of the fields it carries.
///
/// The enum is what makes it one shape and never both and never neither: there
/// is no state to check for at run time, because none can be constructed. What
/// the comparison checks is that the shapes are the ones the contract names.
///
/// A shape may carry nothing, written `Shape {}`, where its name is the whole
/// of what it says.
///
/// The names are offered as `names!` offers its own. A set whose file states
/// them unchanged from the declaration opens with `published as declared;`.
macro_rules! shapes {
    (published as declared; $($set:tt)+) => {
        shapes! { @spelled as_declared; $($set)+ }
    };
    (# $($set:tt)+) => {
        shapes! { @spelled by_rule; # $($set)+ }
    };
    (
        @spelled $spelling:ident;
        $(#[$type_doc:meta])*
        pub enum $name:ident {
            $(
                $(#[$shape_doc:meta])*
                $shape:ident { $( $carried:ident : $carried_type:ty ),* $(,)? },
            )+
        }
    ) => {
        $(#[$type_doc])*
        pub enum $name {
            $(
                $(#[$shape_doc])*
                $shape { $( $carried: $carried_type, )* },
            )+
        }

        impl $name {
            /// The name of every shape, as the contract's file spells it, in
            /// the order this type declares them.
            pub const PUBLISHED_NAMES: &'static [&'static str] =
                &[$( spelled!($spelling $shape), )+];

            /// The name of this shape, as the contract's file spells it.
            pub const fn published_name(&self) -> &'static str {
                match self {
                    $( Self::$shape { .. } => spelled!($spelling $shape), )+
                }
            }
        }

        #[cfg(test)]
        impl $name {
            /// Each name offered, with the names of the fields its shape
            /// carries.
            pub(crate) fn offered() -> Vec<(&'static str, Vec<&'static str>)> {
                let carried = [$( vec![$(stringify!($carried)),*], )+];
                assert_eq!(Self::PUBLISHED_NAMES.len(), carried.len());
                Self::PUBLISHED_NAMES.iter().copied().zip(carried).collect()
            }
        }
    };
}

/// A type whose fields are its own, together with the clauses of a contract's
/// prose that each field holds.
///
/// Some contracts state what a value holds as one sentence rather than as named
/// fields, and the sentence is then what the type is compared against. Each
/// field is declared with the clauses of it that it holds, word for word, so a
/// field dropped leaves its clauses held by nothing and a field added holds one
/// the sentence does not state.
///
/// The fields are private, unlike `carries!`'s, because what such a sentence
/// states of the whole — each member once, every concept present — is held by
/// how the type is built, and a public field is a way around that.
macro_rules! holds {
    (
        $(#[$type_doc:meta])*
        pub struct $name:ident {
            $(
                $(#[$field_doc:meta])*
                $field:ident : $field_type:ty => [ $( $clause:literal ),+ $(,)? ],
            )+
        }
    ) => {
        $(#[$type_doc])*
        pub struct $name {
            $( $(#[$field_doc])* $field: $field_type, )+
        }

        #[cfg(test)]
        impl $name {
            const HOLDS: &'static [(&'static str, &'static str)] =
                &[$( $( (stringify!($field), $clause), )+ )+];
        }
    };
}

/// A set of names a contract closes, none of which carries anything.
///
/// The enum is the closure, the way it is in `shapes!`: a value is one of these
/// names or it does not exist, so there is no default member, no empty case,
/// and nothing to check for at run time.
///
/// `ALL` is the set in declaration order, generated rather than written out
/// because a hand-kept list is one a new member can be left out of, and the
/// comparison would then read a set the type no longer has. `PUBLISHED_NAMES` is
/// that set as text, and `published_name` those same names one value at a time.
macro_rules! names {
    (
        $(#[$type_doc:meta])*
        pub enum $name:ident {
            $( $(#[$member_doc:meta])* $member:ident, )+
        }
    ) => {
        $(#[$type_doc])*
        pub enum $name {
            $( $(#[$member_doc])* $member, )+
        }

        impl $name {
            /// Every member, in the order this type declares them.
            pub const ALL: &'static [$name] = &[$( $name::$member, )+];

            /// The name of every member, as the contract's file spells it, in
            /// the order this type declares them.
            pub const PUBLISHED_NAMES: &'static [&'static str] =
                &[$( spelled!(by_rule $member), )+];

            /// The name of this member, as the contract's file spells it.
            pub const fn published_name(&self) -> &'static str {
                match self {
                    $( Self::$member => spelled!(by_rule $member), )+
                }
            }
        }
    };
}

/// One contract's published bytes, and enough TOML to read them.
///
/// Enough to read a frozen file of a known shape, and no more: full lines, a
/// `#` only at the start of one, and one value per key. Anything it does not
/// understand inside a table it is reading stops the test, because a reader
/// that skipped a line it could not parse would agree with a type that had
/// dropped the same field.
#[cfg(test)]
mod published {
    pub struct Contract {
        path: &'static str,
        text: String,
    }

    impl Contract {
        /// The bytes the contracts gate freezes, read from the crate's own
        /// directory rather than the working one, so what the check reads does
        /// not depend on where the runner was standing.
        pub fn at(path: &'static str) -> Self {
            let full = format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"));
            let text = std::fs::read_to_string(&full)
                .unwrap_or_else(|why| panic!("{path} could not be read: {why}"));
            Contract { path, text }
        }

        /// Every occurrence of the array-of-tables `table`, each as the
        /// key/value pairs it states, in the order the file states them.
        pub fn occurrences(&self, table: &str) -> Vec<Vec<(&str, &str)>> {
            self.entries(&format!("[[{table}]]"))
        }

        /// The one table `table`, as the key/value pairs it states.
        pub fn keys_of(&self, table: &str) -> Vec<(&str, &str)> {
            let mut stated = self.entries(&format!("[{table}]"));
            assert_eq!(
                stated.len(),
                1,
                "{} states [{table}] {} times, and one is what this reads",
                self.path,
                stated.len()
            );
            stated.remove(0)
        }

        /// The `name` of every entry under `table`, in the order the file
        /// states them.
        pub fn names_under(&self, table: &str) -> Vec<&str> {
            self.occurrences(table)
                .iter()
                .map(|pairs| self.unquoted(self.value_of(pairs, "name", table)))
                .collect()
        }

        /// The name of every `[prefix.name]` table, in the order the file
        /// states them — the shape a set takes when each member is a definition
        /// rather than an entry.
        pub fn tables_under(&self, prefix: &str) -> Vec<&str> {
            let opening = format!("[{prefix}.");
            let mut found = Vec::new();

            for line in self.text.lines() {
                let line = line.trim();
                if line.starts_with('#') {
                    continue;
                }
                if let Some(name) = line
                    .strip_prefix(&opening)
                    .and_then(|rest| rest.strip_suffix(']'))
                {
                    found.push(name);
                }
            }

            assert!(
                !found.is_empty(),
                "{} states no [{prefix}.…] table, so this reading of it is unusable",
                self.path
            );
            found
        }

        pub fn value_of<'a>(
            &self,
            pairs: &[(&'a str, &'a str)],
            key: &str,
            table: &str,
        ) -> &'a str {
            let mut stated = pairs.iter().filter(|(name, _)| *name == key);
            let value = stated
                .next()
                .unwrap_or_else(|| {
                    panic!("an entry under {table} in {} states no `{key}`", self.path)
                })
                .1;
            assert!(
                stated.next().is_none(),
                "an entry under {table} in {} states `{key}` more than once",
                self.path
            );
            value
        }

        pub fn unquoted<'a>(&self, value: &'a str) -> &'a str {
            value
                .strip_prefix('"')
                .and_then(|inner| inner.strip_suffix('"'))
                .unwrap_or_else(|| {
                    panic!(
                        "{} states `{value}` where a quoted string was expected",
                        self.path
                    )
                })
        }

        /// The members of an inline array, each as the file states it.
        pub fn members<'a>(&self, value: &'a str) -> Vec<&'a str> {
            value
                .strip_prefix('[')
                .and_then(|inner| inner.strip_suffix(']'))
                .unwrap_or_else(|| {
                    panic!("{} states `{value}` where an array was expected", self.path)
                })
                .split(',')
                .map(str::trim)
                .filter(|member| !member.is_empty())
                .collect()
        }

        fn entries(&self, header: &str) -> Vec<Vec<(&str, &str)>> {
            let mut found: Vec<Vec<(&str, &str)>> = Vec::new();
            let mut inside = false;

            for line in self.text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if line.starts_with('[') {
                    inside = line == header;
                    if inside {
                        found.push(Vec::new());
                    }
                    continue;
                }
                if !inside {
                    continue;
                }
                let Some((key, value)) = line.split_once('=') else {
                    panic!(
                        "{} states `{line}` under {header}, which is not a key and a value",
                        self.path
                    );
                };
                found
                    .last_mut()
                    .expect("a table was entered before its keys were read")
                    .push((key.trim(), value.trim()));
            }

            assert!(
                !found.is_empty(),
                "{} states no {header}, so this reading of it is unusable",
                self.path
            );
            found
        }
    }
}

pub mod analyze_store;
pub mod canonical_concepts;
pub mod fetch_analyze;
pub mod fetch_normalize;

/// The name of a case handed over against the names of its set, which each
/// module compares with the published bytes. A case with no value below leaves
/// the two unequal.
#[cfg(test)]
mod a_case_handed_over_has_its_name_in_the_set {
    use crate::analyze_store::{
        BasisUnproven, CoveredRange, CurrencyUnproven, Names, NoPrice, Noted, Notes, Outcome,
        Prices, Reason as Absent, Reasons, StatedOtherwise,
    };
    use crate::canonical_concepts::{
        Attempt, Attempted, Attempts, Concept, Kind, Measure, Period, Resolution, Rule, SetBy,
        Sign, Silence, Unit,
    };
    use crate::fetch_analyze::{
        Answer, CloseCurrency, Crossing, Reason, SplitFactor, Splits, Unstated,
    };
    use crate::fetch_normalize;

    const CONCEPT: Concept = Concept::NetIncome;

    fn at() -> Period {
        Period::Instant {
            at: "2030-12-31".into(),
        }
    }

    fn rule() -> Rule {
        Rule {
            registry: "1".into(),
            id: "a".into(),
        }
    }

    fn by_silence() -> SetBy {
        SetBy::Silence {
            reading: Silence::Zero,
            registry: "1".into(),
        }
    }

    fn absence() -> Answer {
        Answer::Absence {
            date_asked: "2030-12-31".into(),
            reason: Reason::NoClose {},
        }
    }

    fn split() -> SplitFactor {
        SplitFactor {
            date: "2030-06-01".into(),
            factor: "2:1".into(),
        }
    }

    fn crossing() -> Crossing {
        Crossing {
            cik: "0000000000".into(),
            ticker: "INVENTED".into(),
            at_valuation_date: absence(),
            at_earlier_dates: Vec::new(),
            splits: Splits::Listed {
                factors: Vec::new(),
            },
            close_currency: CloseCurrency::Unstated {
                reason: Unstated::NoRow {},
            },
        }
    }

    macro_rules! each_member_is_named {
        ($( $set:ident ),+ $(,)?) => {
            $(
                let handed: Vec<&str> = $set::ALL.iter().map($set::published_name).collect();
                assert_eq!(handed, $set::PUBLISHED_NAMES, "{}", stringify!($set));
            )+
        };
    }

    macro_rules! each_shape_is_named {
        ($( $set:ty: [ $( $case:expr ),+ $(,)? ] )+) => {
            $(
                let handed = [$( $case.published_name() ),+];
                let offered: Vec<&str> =
                    <$set>::offered().into_iter().map(|(name, _)| name).collect();
                assert_eq!(handed.as_slice(), offered, "{}", stringify!($set));
            )+
        };
    }

    #[test]
    fn in_every_set_whose_cases_carry_nothing() {
        each_member_is_named!(Kind, Measure, Unit, Sign, Silence, Concept);
    }

    #[test]
    fn in_every_set_whose_cases_carry_fields() {
        each_shape_is_named! {
            Period: [at(), Period::Duration { start: "2030-01-01".into(), end: "2030-12-31".into() }]
            fetch_normalize::Period: [
                fetch_normalize::Period::Instant { at: "2030-12-31".into() },
                fetch_normalize::Period::Duration {
                    start: "2030-01-01".into(),
                    end: "2030-12-31".into(),
                },
            ]
            SetBy: [
                SetBy::Read {
                    source_tags: Vec::new(),
                    filing: "a".into(),
                    rule: rule(),
                    kept_beside: Vec::new(),
                },
                SetBy::Asserted { rule: rule(), filing: "a".into() },
                by_silence(),
            ]
            Resolution: [
                Resolution::Value { amount: "0".into(), set_by: by_silence() },
                Resolution::NotApplicable {
                    excluded: Concept::GrossProfit
                        .definition()
                        .applies_to
                        .excluding(Kind::Bank)
                        .expect("gross_profit applies to operating filers alone"),
                },
                Resolution::Unknown {
                    attempted: Attempts::in_filings(
                        Attempted::in_filing("a".into(), Attempt::that_ran(Vec::new())),
                        Vec::new(),
                    ),
                },
            ]
            Prices: [Prices::Asked { crossing: crossing() }, Prices::NotAsked {}]
            Outcome: [
                Outcome::Value { figure: "0".into(), notes: Notes::none() },
                Outcome::Absent { reasons: Reasons::of(Absent::declined("a".into()), Vec::new()) },
            ]
            Noted: [Noted::StatedOtherwise {
                stated_otherwise: StatedOtherwise::OtherSign { concept: CONCEPT, period: at() },
            }]
            StatedOtherwise: [
                StatedOtherwise::OtherSign { concept: CONCEPT, period: at() },
                StatedOtherwise::OtherSize { concept: CONCEPT, period: at() },
            ]
            Names: [
                Names::InputNotApplicable { concept: CONCEPT, period: at() },
                Names::InputUnknown { concept: CONCEPT, period: at() },
                Names::NoPeriod { computing_at: at(), sought_by: "a".into() },
                Names::NoPrice { no_price: NoPrice::NotAsked {} },
                Names::BasisUnproven { basis_unproven: BasisUnproven::SplitsAbsent {} },
                Names::Declined { condition: "a".into() },
                Names::CurrencyUnproven {
                    currency_unproven: CurrencyUnproven::CloseCurrencyUnstated {},
                },
            ]
            NoPrice: [
                NoPrice::NotAsked {},
                NoPrice::DateNotAsked { date: "2030-12-31".into() },
                NoPrice::AnsweredAbsent { date_asked: "2030-12-31".into() },
            ]
            BasisUnproven: [
                BasisUnproven::SplitsAbsent {},
                BasisUnproven::NotCovered {
                    covered_range: CoveredRange {
                        from: "2030-01-01".into(),
                        through: "2030-06-01".into(),
                    },
                    period_end: "2030-12-31".into(),
                    trading_date: "2030-06-01".into(),
                },
                BasisUnproven::SplitWithin {
                    split: split(),
                    period_end: "2030-01-01".into(),
                    trading_date: "2030-12-31".into(),
                },
            ]
            CurrencyUnproven: [
                CurrencyUnproven::CurrencyDiffers { concept: CONCEPT, period: at() },
                CurrencyUnproven::CurrencyUnstated { concept: CONCEPT, period: at() },
                CurrencyUnproven::CloseCurrencyUnstated {},
            ]
            Answer: [
                Answer::Price {
                    date_asked: "2030-12-31".into(),
                    trading_date: "2030-12-31".into(),
                    close: "1".into(),
                    retrieved_from: "a".into(),
                },
                absence(),
            ]
            Splits: [
                Splits::Listed { factors: vec![split()] },
                Splits::Absence { reason: Reason::NoKey {} },
            ]
            CloseCurrency: [
                CloseCurrency::Stated { code: "USD".into(), retrieved_from: "a".into() },
                CloseCurrency::Unstated { reason: Unstated::NoRow {} },
            ]
            Unstated: [Unstated::NoRow {}, Unstated::RowsDisagree {}]
            Reason: [
                Reason::NoKey {},
                Reason::KeyNotAHeaderValue {},
                Reason::AllowanceSpent { allowance: "a".into() },
                Reason::Refused { status: 500 },
                Reason::Unreachable { why: "a".into() },
                Reason::Unreadable { why: "a".into() },
                Reason::NoClose {},
                Reason::CloseTooOld { last_traded: "2030-01-01".into() },
            ]
        }
    }

    #[test]
    fn and_a_constant_can_hold_one() {
        const MEMBER: &str = Kind::InvestmentCompany.published_name();
        const SHAPE: &str = Unstated::RowsDisagree {}.published_name();
        const WAYS: &[&str] = SetBy::PUBLISHED_NAMES;

        assert_eq!(Kind::PUBLISHED_NAMES.last(), Some(&MEMBER));
        assert_eq!(Unstated::PUBLISHED_NAMES.last(), Some(&SHAPE));
        assert_eq!(WAYS.last(), Some(&by_silence().published_name()));
    }
}
