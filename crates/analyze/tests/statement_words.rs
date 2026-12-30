//! What a caller of analyze is given to read of a statement: what each line
//! is, what each state of a concept means and what each way a value is set
//! means, held through the catalogue alone.
//!
//! `docs/adr/what-each-view-shows-and-how-it-is-laid-out.md`, the owner's
//! tenth answer, and
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`. Every amount,
//! filing, rule and candidate here is invented.

use std::collections::{BTreeMap, BTreeSet};

use vfi_analyze::catalogue;
use vfi_analyze::catalogue::{ExplainedBy, Run, Told, Words, state_said, way_said};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, Kind, Resolution, Rule, SetBy, Silence,
};

const FILING: &str = "0000000000-31-000001";

/// `words`, which hold no place and no passage of a source's.
fn read(words: &Words, of: &str) -> String {
    let Words::Written(runs) = words else {
        panic!("{of} is not yet written");
    };
    runs.iter()
        .map(|run| match run {
            Run::Said(text) | Run::Term { words: text, .. } => &**text,
            Run::Place(place) => panic!("{of} holds {place:?}"),
            Run::Quoted { .. } => panic!("{of} is given as a source's own words"),
        })
        .collect()
}

/// What each line is, by its concept, in the vocabulary's order.
fn lines() -> Vec<(Concept, String)> {
    catalogue()
        .concepts
        .iter()
        .map(|line| {
            let of = line.concept.published_name();
            (line.concept, read(&line.what_it_is, of))
        })
        .collect()
}

fn line(concept: Concept) -> String {
    let (_, said) = lines()
        .into_iter()
        .find(|(held, _)| *held == concept)
        .expect("the catalogue gives every concept");
    said
}

fn entry(told: &[Told], name: &str) -> (String, String) {
    let entry = told
        .iter()
        .find(|entry| entry.name == name)
        .expect("the catalogue gives the entry");
    let account = entry.account.as_ref().expect("the entry has an account");
    (read(&entry.said, name), read(account, name))
}

fn rule() -> Rule {
    Rule {
        registry: "invented".into(),
        id: "invented".into(),
    }
}

/// One value of each way.
fn ways() -> [SetBy; 3] {
    [
        SetBy::Read {
            source_tags: Vec::new(),
            filing: FILING.into(),
            rule: rule(),
            kept_beside: Vec::new(),
        },
        SetBy::Asserted {
            rule: rule(),
            filing: FILING.into(),
        },
        SetBy::Silence {
            reading: Silence::Zero,
            registry: "invented".into(),
        },
    ]
}

/// One value of each state.
fn states() -> [Resolution; 3] {
    let [set_by, ..] = ways();
    let excluded = Concept::CurrentAssets
        .definition()
        .applies_to
        .excluding(Kind::Bank)
        .expect("a bank has no current assets");
    [
        Resolution::Value {
            amount: "5".into(),
            set_by,
        },
        Resolution::NotApplicable { excluded },
        Resolution::Unknown {
            attempted: Attempts::in_filings(
                Attempted::in_filing(FILING.into(), Attempt::that_ran(Vec::new())),
                Vec::new(),
            ),
        },
    ]
}

/// The catalogue's entries `told` are those of `offered`, every name the
/// contracts crate offers of a set, and each of `cases`, the names with what
/// is said of a value of each, has the sentence of its own name's entry.
fn each_has_its_entry(told: &[Told], offered: &[&str], cases: &[(&str, Words)]) {
    let named: Vec<&str> = told.iter().map(|entry| entry.name).collect();
    assert_eq!(named, offered);
    let walked: Vec<&str> = cases.iter().map(|(name, _)| *name).collect();
    assert_eq!(walked, offered, "the cases walked are not the whole set");
    for (entry, (name, said)) in told.iter().zip(cases) {
        assert_eq!(entry.said, *said, "{name}");
    }
}

#[test]
fn every_state_and_every_way_the_contract_states_has_its_entry_by_its_name() {
    let catalogue = catalogue();
    each_has_its_entry(
        &catalogue.states,
        Resolution::PUBLISHED_NAMES,
        &states().map(|state| (state.published_name(), state_said(&state))),
    );
    each_has_its_entry(
        &catalogue.ways,
        SetBy::PUBLISHED_NAMES,
        &ways().map(|way| (way.published_name(), way_said(&way))),
    );
}

#[test]
fn each_line_says_what_it_is_in_words_of_its_own() {
    let lines = lines();
    let held: Vec<Concept> = lines.iter().map(|(concept, _)| *concept).collect();
    assert_eq!(held, Concept::ALL);
    for (concept, said) in &lines {
        assert!(said.starts_with(char::is_uppercase), "{concept:?}: {said}");
        assert!(said.ends_with('.'), "{concept:?}: {said}");
        assert!(!said.contains("  "), "{concept:?}: {said}");
    }
    let distinct: BTreeSet<String> = lines.iter().map(|(_, said)| said.to_lowercase()).collect();
    assert_eq!(distinct.len(), lines.len(), "two lines are said to be one");
}

#[test]
fn no_line_says_how_a_high_or_a_low_amount_is_read() {
    for (concept, said) in lines() {
        let words: Vec<String> = said
            .split(|character: char| !character.is_alphabetic())
            .map(str::to_lowercase)
            .collect();
        for judged in [
            "high", "higher", "low", "lower", "good", "bad", "better", "worse",
        ] {
            assert!(!words.iter().any(|word| word == judged), "{concept:?}");
        }
    }
}

#[test]
fn revenue_says_what_it_is_for_each_kind_of_company() {
    let said = line(Concept::Revenue);
    for (kind, counted) in Kind::ALL.iter().zip([
        ("an ordinary one", "its sales alone"),
        ("a bank", "earns in interest less the interest it pays"),
        ("an insurer", "the premiums it earned"),
        ("a REIT", "all that it reports as revenue"),
        ("an investment company", "the income from its investments"),
    ]) {
        let (named, reading) = counted;
        let (_, after) = said
            .split_once(&format!("for {named}"))
            .unwrap_or_else(|| panic!("revenue does not say what it is for {kind:?}"));
        let own = after.split(';').next().expect("a split gives one at least");
        assert!(own.contains(reading), "{kind:?}: {own}");
    }
}

#[test]
fn no_line_is_explained_through_itself() {
    let named: BTreeMap<&str, Vec<&str>> = catalogue()
        .concepts
        .iter()
        .map(|line| {
            let lines = line.terms_named.iter().filter_map(|entry| match entry {
                ExplainedBy::Concept(concept) => Some(concept.published_name()),
                ExplainedBy::Term(_) | ExplainedBy::Metric(_) | ExplainedBy::Setting(_) => None,
            });
            (line.concept.published_name(), lines.collect())
        })
        .collect();
    assert!(named.values().any(|lines| !lines.is_empty()));
    for (from, lines) in &named {
        let mut reached = lines.clone();
        let mut at = 0;
        while let Some(line) = reached.get(at) {
            for next in &named[line] {
                if !reached.contains(next) {
                    reached.push(next);
                }
            }
            at += 1;
        }
        assert!(!reached.contains(from), "{from} is explained by itself");
    }
}

#[test]
fn each_state_and_each_way_is_said_in_a_cell_and_in_an_account_of_its_own() {
    let catalogue = catalogue();
    let mut every = BTreeSet::new();
    for (told, sentences) in [
        (
            &catalogue.states,
            [
                "The tool has an amount for this line.",
                "A company of this kind has no such line.",
                "The tool looked for this amount and could not settle one.",
            ],
        ),
        (
            &catalogue.ways,
            [
                "Read from a filing.",
                "Stated for a filing by a rule of the tool's own, and not read from it.",
                "No filing states this amount. The tool took it as zero by a stated rule.",
            ],
        ),
    ] {
        assert_eq!(told.len(), sentences.len());
        for (each, sentence) in told.iter().zip(sentences) {
            let (said, account) = entry(told, each.name);
            assert_eq!(said, sentence);
            assert_eq!(each.carries, [], "{}", each.name);
            assert!(account.len() > said.len(), "{}: {account}", each.name);
            assert!(every.insert(said) && every.insert(account), "{}", each.name);
        }
    }
}

#[test]
fn the_two_absences_are_told_apart_and_neither_is_a_small_amount_or_a_fault() {
    let states = catalogue().states;
    let (_, no_such_line) = entry(&states, "NotApplicable");
    let (_, not_settled) = entry(&states, "Unknown");

    assert!(no_such_line.contains("A company of this kind has no such line"));
    assert!(no_such_line.contains("the tool did not look for an amount"));
    assert!(no_such_line.contains("not the same as an amount the tool looked for"));
    assert!(no_such_line.contains("or that the company left something out"));

    assert!(not_settled.contains("The tool looked for this line"));
    assert!(not_settled.contains("came away with no amount it could use"));
    assert!(!not_settled.contains("no such line"));
    assert!(not_settled.contains("or that the company did anything wrong"));

    for account in [no_such_line, not_settled] {
        let denied = "not mean that the amount is zero or small";
        assert!(account.contains(denied), "{account}");
        assert_eq!(account.matches("zero").count(), 1, "{account}");
        assert_eq!(account.matches("small").count(), 1, "{account}");
    }
}

#[test]
fn an_amount_no_filing_gave_is_not_said_to_have_been_read() {
    let ways = catalogue().ways;
    let (_, read_from_one) = entry(&ways, "read");
    assert!(read_from_one.contains("comes from one of the company's filings"));

    let (_, asserted) = entry(&ways, "asserted");
    assert!(asserted.contains("The tool did not read this amount"));
    assert!(asserted.contains("A rule in the tool's own data states it"));

    let (_, silence) = entry(&ways, "silence");
    assert!(silence.contains("The tool found nothing for this line"));
    assert!(silence.contains("a stated rule of the tool's takes the amount as zero"));
    assert!(silence.contains("The zero is the tool's and not the company's"));

    for account in [asserted, silence] {
        assert!(!account.contains("comes from"), "{account}");
    }
}
