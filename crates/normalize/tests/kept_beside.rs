//! The stand-in a filing also states, kept beside the value an exact reading
//! set.
//!
//! `docs/adr/what-a-reader-is-told-where-a-filers-own-tags-disagree.md`: "Where
//! step 2 drops a stand-in that the registry marks to be kept, the resolved
//! `Value` carries it beside: its amount, its source tags and its rule, from
//! the same filing at the same period. It is kept whether or not it equals the
//! value. Normalize compares nothing."
//!
//! Every fact here is written for its case, and every registry is a copy of the
//! committed one with entries added to `total_assets`, a concept the committed
//! registry marks nothing under. So what is kept below is kept by the mark
//! the copy states and by nothing the crate knows of a concept or an element.

mod fixture;

use vfi_contracts::canonical_concepts::{
    Concept, History, KeptBeside, Period, Resolution, Rule, SetBy, SourceTag,
};
use vfi_contracts::fetch_normalize::{Fact, Filer};
use vfi_normalize::answering::Admits;
use vfi_normalize::history::history;
use vfi_normalize::registry::Registry;
use vfi_normalize::settling::{self, Settled};

use fixture::{FILER, adding, instant, overriding, planted, read};

const AT: &str = "2030-06-30";

const EARLIER: (&str, &str, &str) = ("0000000001-30-000001", "10-Q", "2030-08-01");
const LATER: (&str, &str, &str) = ("0000000001-31-000001", "10-Q", "2031-08-01");

const EXACT: &str = "total_assets|*|tag|element:us-gaap:Assets";
const MARKED: &str = "total_assets|*|tag|element:us-gaap:InventedAssetsMarked";
const MARKED_SUM: &str =
    "total_assets|*|sum|element:us-gaap:InventedAssetsHeld+element:us-gaap:InventedAssetsLent";

fn stand_in(tags: &[&str], marked: bool) -> String {
    let form = if tags.len() == 1 { "tag" } else { "sum" };
    let mark = if marked { "kept_beside = true\n" } else { "" };
    let operands: String = tags
        .iter()
        .map(|tag| format!("  {{ taxonomy = \"us-gaap\", tag = \"{tag}\" }},\n"))
        .collect();
    format!(
        "\n[[entry]]\nform = \"{form}\"\nreading = \"stand_in\"\n{mark}operands = [\n{operands}]\n"
    )
}

/// The committed registry with a marked and an unmarked stand-in added to
/// `total_assets`, each one element.
fn marking(case: &str) -> Registry {
    let root = planted(case);
    adding(
        &root,
        "total_assets",
        &stand_in(&["InventedAssetsMarked"], true),
    );
    adding(
        &root,
        "total_assets",
        &stand_in(&["InventedAssetsUnmarked"], false),
    );
    read(&root)
}

fn states(tag: &str, value: &str, filing: (&str, &str, &str)) -> Fact {
    stated_in("USD", tag, value, filing)
}

fn stated_in(unit: &str, tag: &str, value: &str, filing: (&str, &str, &str)) -> Fact {
    let (accession, form, filed) = filing;
    Fact {
        taxonomy: "us-gaap".into(),
        tag: tag.into(),
        unit: unit.into(),
        period: instant(AT),
        value: value.into(),
        accession: accession.into(),
        form: form.into(),
        filed: filed.into(),
        report_period_end: "".into(),
    }
}

fn run(registry: &Registry, facts: Vec<Fact>) -> History {
    let filer = Filer {
        cik: FILER.into(),
        retrieved_from: "written for the case".into(),
        facts,
    };
    history(registry, &filer).unwrap_or_else(|why| panic!("{why}"))
}

fn total_assets(history: &History) -> &Resolution {
    history
        .periods()
        .iter()
        .find(|row| *row.period() == Period::Instant { at: AT.into() })
        .unwrap_or_else(|| panic!("{AT} is not a period of the history"))
        .of(Concept::TotalAssets)
}

/// What a read `total_assets` came to: its amount, the rule that set it, the
/// filing, and what is kept beside it.
fn read_as(history: &History) -> (&str, &str, &str, &[KeptBeside]) {
    match total_assets(history) {
        Resolution::Value {
            amount,
            set_by:
                SetBy::Read {
                    filing,
                    rule,
                    kept_beside,
                    ..
                },
        } => (amount, &rule.id, filing, kept_beside),
        other => panic!("expected a read Value, got {other:?}"),
    }
}

fn kept(registry: &Registry, amount: &str, tags: &[(&str, Option<&str>)], id: &str) -> KeptBeside {
    KeptBeside {
        amount: amount.into(),
        source_tags: tags
            .iter()
            .map(|(tag, currency)| SourceTag {
                taxonomy: "us-gaap".into(),
                tag: (*tag).into(),
                currency: currency.map(Into::into),
            })
            .collect(),
        rule: Rule {
            registry: registry.version().rendered().into(),
            id: id.into(),
        },
    }
}

#[test]
fn a_marked_stand_in_dropped_behind_an_exact_reading_is_kept_and_an_unmarked_one_is_not() {
    let registry = marking("kept-a-marked-stand-in");
    let history = run(
        &registry,
        vec![
            states("Assets", "900", EARLIER),
            states("InventedAssetsMarked", "880", EARLIER),
            states("InventedAssetsUnmarked", "870", EARLIER),
        ],
    );

    assert_eq!(
        read_as(&history),
        (
            "900",
            EXACT,
            EARLIER.0,
            &[kept(
                &registry,
                "880",
                &[("InventedAssetsMarked", Some("USD"))],
                MARKED
            )][..]
        )
    );
}

#[test]
fn an_unmarked_stand_in_alone_behind_an_exact_reading_leaves_nothing_kept() {
    let registry = marking("kept-nothing-unmarked");
    let history = run(
        &registry,
        vec![
            states("Assets", "900", EARLIER),
            states("InventedAssetsUnmarked", "870", EARLIER),
        ],
    );

    assert_eq!(read_as(&history), ("900", EXACT, EARLIER.0, &[][..]));
}

#[test]
fn nothing_is_kept_where_the_marked_stand_in_set_the_value() {
    let registry = marking("kept-nothing-where-it-set-the-value");
    let history = run(
        &registry,
        vec![states("InventedAssetsMarked", "880", EARLIER)],
    );

    assert_eq!(read_as(&history), ("880", MARKED, EARLIER.0, &[][..]));
}

/// Two exact readings survive, so the concept is `Unknown`, which has no place
/// for a figure beside it. The marked stand-in is declined as any other is.
/// The liabilities are there so that the instant is a period of the filer's.
#[test]
fn nothing_is_kept_where_the_concept_is_unknown() {
    let root = planted("kept-nothing-where-unknown");
    adding(
        &root,
        "total_assets",
        &stand_in(&["InventedAssetsMarked"], true),
    );
    adding(
        &root,
        "total_assets",
        "\n[[entry]]\nform = \"tag\"\nreading = \"exact\"\noperands = [\n  \
         { taxonomy = \"us-gaap\", tag = \"InventedAssetsExact\" },\n]\n",
    );
    let registry = read(&root);
    let history = run(
        &registry,
        vec![
            states("Assets", "900", EARLIER),
            states("InventedAssetsExact", "905", EARLIER),
            states("InventedAssetsMarked", "880", EARLIER),
            states("Liabilities", "400", EARLIER),
        ],
    );

    let Resolution::Unknown { attempted } = total_assets(&history) else {
        panic!("{:?}", total_assets(&history));
    };
    let declined: Vec<(&str, &str)> = attempted
        .in_each_filing()
        .flat_map(|filing| filing.attempt().declined())
        .map(|held| (&*held.candidate, &*held.rule))
        .collect();
    let marked = settling::named(registry.version(), MARKED);
    assert!(
        declined.contains(&(&*marked, "a stand-in dropped behind an exact reading")),
        "{declined:?}"
    );
}

#[test]
fn a_stand_in_is_kept_where_its_amount_is_the_values() {
    let registry = marking("kept-an-equal-amount");
    let history = run(
        &registry,
        vec![
            states("Assets", "900", EARLIER),
            states("InventedAssetsMarked", "900", EARLIER),
        ],
    );

    assert_eq!(
        read_as(&history),
        (
            "900",
            EXACT,
            EARLIER.0,
            &[kept(
                &registry,
                "900",
                &[("InventedAssetsMarked", Some("USD"))],
                MARKED
            )][..]
        )
    );
}

/// A marked stand-in that adds two elements is kept with both, each carrying
/// the currency code of its own fact, and with the amount they add to.
#[test]
fn a_kept_stand_in_carries_each_of_its_source_tags_and_their_currency() {
    let root = planted("kept-with-each-source-tag");
    adding(
        &root,
        "total_assets",
        &stand_in(&["InventedAssetsHeld", "InventedAssetsLent"], true),
    );
    let registry = read(&root);
    let history = run(
        &registry,
        vec![
            stated_in("CAD", "Assets", "900", EARLIER),
            stated_in("CAD", "InventedAssetsHeld", "600", EARLIER),
            stated_in("CAD", "InventedAssetsLent", "280", EARLIER),
        ],
    );

    assert_eq!(
        read_as(&history),
        (
            "900",
            EXACT,
            EARLIER.0,
            &[kept(
                &registry,
                "880",
                &[
                    ("InventedAssetsHeld", Some("CAD")),
                    ("InventedAssetsLent", Some("CAD"))
                ],
                MARKED_SUM
            )][..]
        )
    );
}

/// Two filings answer the instant and each states both elements. The later
/// sets the value, and the figure kept is the later's own.
#[test]
fn the_figure_kept_is_that_of_the_filing_that_sets_the_value() {
    let registry = marking("kept-from-the-filing-that-sets");
    let history = run(
        &registry,
        vec![
            states("Assets", "900", EARLIER),
            states("InventedAssetsMarked", "880", EARLIER),
            states("Assets", "950", LATER),
            states("InventedAssetsMarked", "910", LATER),
        ],
    );

    assert_eq!(
        read_as(&history),
        (
            "950",
            EXACT,
            LATER.0,
            &[kept(
                &registry,
                "910",
                &[("InventedAssetsMarked", Some("USD"))],
                MARKED
            )][..]
        )
    );
}

/// The later filing states the exact element alone, so step 2 dropped nothing
/// in it. The earlier filing's stand-in is no figure of the filing that sets
/// the value, and is not carried over.
#[test]
fn a_stand_in_another_filing_states_is_not_kept() {
    let registry = marking("kept-nothing-from-another-filing");
    let history = run(
        &registry,
        vec![
            states("Assets", "900", EARLIER),
            states("InventedAssetsMarked", "880", EARLIER),
            states("Assets", "950", LATER),
        ],
    );

    assert_eq!(read_as(&history), ("950", EXACT, LATER.0, &[][..]));
}

/// The later filing states the marked stand-in alone, which sets the value
/// there. The earlier filing's exact reading is left behind on `filed`, and
/// nothing is kept.
#[test]
fn a_later_filing_stating_the_stand_in_alone_sets_the_value_with_nothing_kept() {
    let registry = marking("kept-nothing-under-a-later-stand-in");
    let history = run(
        &registry,
        vec![
            states("Assets", "900", EARLIER),
            states("InventedAssetsMarked", "880", EARLIER),
            states("InventedAssetsMarked", "910", LATER),
        ],
    );

    assert_eq!(read_as(&history), ("910", MARKED, LATER.0, &[][..]));
}

/// An assertion is total: no rule is looked up beneath it, so step 2 runs over
/// nothing and the asserted way has nowhere to hold a figure.
#[test]
fn an_asserted_value_keeps_nothing_though_the_filing_states_both() {
    let root = planted("kept-nothing-beside-an-assertion");
    adding(
        &root,
        "total_assets",
        &stand_in(&["InventedAssetsMarked"], true),
    );
    overriding(
        &root,
        &format!(
            "\n[[assert]]\nconcept = \"total_assets\"\n\
             period = {{ instant = \"{AT}\" }}\n\
             value = \"750\"\n\
             source = {{ accession = \"{}\", line = \"12\" }}\n",
            EARLIER.0
        ),
    );
    let registry = read(&root);
    let history = run(
        &registry,
        vec![
            states("Assets", "900", EARLIER),
            states("InventedAssetsMarked", "880", EARLIER),
        ],
    );

    assert!(
        matches!(
            total_assets(&history),
            Resolution::Value { amount, set_by: SetBy::Asserted { .. } } if &**amount == "750"
        ),
        "{:?}",
        total_assets(&history)
    );
}

/// Inside one filing, before any filing is weighed against another: the kept
/// candidate is the filing's own fact, and it is still declined by step 2.
#[test]
fn candidate_choice_keeps_the_marked_candidate_it_declines() {
    let registry = marking("kept-inside-one-filing");
    let facts = [
        states("Assets", "900", EARLIER),
        states("InventedAssetsMarked", "880", EARLIER),
        states("InventedAssetsUnmarked", "870", EARLIER),
    ];
    let filing: Vec<&Fact> = facts.iter().collect();

    let settled = settling::settle(
        &registry,
        FILER,
        registry.kind_of(FILER),
        Concept::TotalAssets,
        &instant(AT),
        &filing,
        Admits::EveryEntry,
    );
    let Settled::Value(value) = settled else {
        panic!("expected a value");
    };
    let settling::SetBy::Rule {
        rule, kept_beside, ..
    } = value.set_by()
    else {
        panic!("expected a value a rule read");
    };

    assert_eq!((value.amount(), rule.id()), ("900", EXACT));
    assert_eq!(kept_beside.len(), 1);
    assert_eq!(
        (kept_beside[0].amount(), kept_beside[0].rule().id()),
        ("880", MARKED)
    );
    assert!(std::ptr::eq(kept_beside[0].facts()[0], &facts[1]));
}
