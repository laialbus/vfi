//! "What becomes of a filer that yields no row", the record's table: one test
//! per row, in each column the row fills. A filer store held is Example
//! Holdings after a first pass wrote it; a filer it did not hold is one no pass
//! has written.
//!
//! The record: "A failure is never stored as an absence of data: nothing is
//! removed or blanked for a filer the run could not judge."

mod support;

use vfi_analyze::Settings;
use vfi_contracts::canonical_concepts::Period;
use vfi_corpus::{Ended, Halt, Unpassed};
use vfi_fetch::ledger::{Record, Step, Verdict};
use vfi_store::{Filers, Query, Reads, Refusal, Unwritten};

use support::*;

const REVENUE: &str = "1000000";

/// `filers` in the map, each admitted at every step with its 2028 and 2029
/// annual reports, after a first pass, 100, wrote every one of them.
fn held(test: &str, filers: &[u64]) -> World {
    let mut edgar = Edgar::default().to(MAP, 200, map(filers));
    for cik in filers {
        edgar = admitted(edgar, *cik, &[K_2028, K_2029], REVENUE);
    }
    let mut world = World::new(test, edgar);
    complete(world.pass(100, &Settings::preset()));
    for cik in filers {
        assert!(world.kept(*cik).is_some());
    }
    world.edgar.forget();
    world
}

/// The same answers with no pass run yet, so store holds nothing.
fn unheld(test: &str, filers: &[u64]) -> World {
    let mut edgar = Edgar::default().to(MAP, 200, map(filers));
    for cik in filers {
        edgar = admitted(edgar, *cik, &[K_2028, K_2029], REVENUE);
    }
    World::new(test, edgar)
}

fn complete(ended: Result<Ended, Unpassed>) {
    assert!(matches!(ended, Ok(Ended::Complete { .. })), "{ended:?}");
}

/// `cik`'s `stored` verdicts in `pass`.
fn stored_in(world: &World, cik: u64, pass: u64) -> Vec<Record> {
    world
        .stored(cik)
        .into_iter()
        .filter(|record| record.when().pass().as_number() == pass)
        .collect()
}

/// The one `stored` verdict `cik` has in `pass`.
fn the_stored(world: &World, cik: u64, pass: u64) -> Record {
    let [one] = <[_; 1]>::try_from(stored_in(world, cik, pass)).expect("one stored verdict");
    one
}

fn unjudged(record: &Record) -> bool {
    matches!(record.verdict(), Verdict::Unjudged(_))
}

fn rejected(record: &Record) -> bool {
    matches!(record.verdict(), Verdict::Rejected(_))
}

/// `cik`'s latest verdict at `step`.
fn at_step(world: &World, cik: u64, step: Step) -> Record {
    world
        .verdicts(cik)
        .into_iter()
        .rev()
        .find(|record| record.step() == step)
        .expect("a verdict at the step")
}

// Facts not retrieved, or any step `Unjudged`.

#[test]
fn held_whose_facts_did_not_arrive_is_kept_and_unjudged_naming_the_step() {
    let mut world = held("held-facts-unretrieved", &[EXHD]);
    let before = world.kept(EXHD);
    world.edgar.answer(&facts_url(EXHD), 500, "");

    complete(world.pass(101, &Settings::preset()));

    assert_eq!(world.kept(EXHD), before);
    let stored = the_stored(&world, EXHD, 101);
    assert!(unjudged(&stored));
    assert_eq!(reason(&stored).0, "kept");
    assert_eq!(evidence(&stored, "unjudged at").as_deref(), Some("facts"));
    assert_eq!(
        evidence(&stored, "rule"),
        Some(
            at_step(&world, EXHD, Step::Facts)
                .verdict()
                .reason()
                .name()
                .to_owned()
        )
    );
}

#[test]
fn held_the_gate_cannot_judge_is_kept_and_unjudged_naming_the_step() {
    let mut world = held("held-gate-unjudged", &[EXHD]);
    let before = world.kept(EXHD);
    let quarterly = Filing {
        accession: "0009999999-30-000002",
        form: "10-Q",
        filed: "2030-05-10",
        report: "2030-03-31",
    };
    world
        .edgar
        .answer(&submissions_url(EXHD), 200, submissions(EXHD, &[quarterly]));

    complete(world.pass(101, &Settings::preset()));

    assert_eq!(world.kept(EXHD), before);
    let stored = the_stored(&world, EXHD, 101);
    assert!(unjudged(&stored));
    assert_eq!(
        evidence(&stored, "unjudged at").as_deref(),
        Some("metadata")
    );
    assert!(!world.edgar.sent().contains(&facts_url(EXHD)));
    assert_eq!(
        evidence(&stored, "rule").as_deref(),
        Some("the metadata names no annual report")
    );
}

#[test]
fn unheld_whose_facts_did_not_arrive_has_only_the_steps_own_verdict() {
    let mut world = unheld("unheld-facts-unretrieved", &[EXHD]);
    world.edgar.answer(&facts_url(EXHD), 500, "");

    complete(world.pass(101, &Settings::preset()));

    assert_eq!(world.kept(EXHD), None);
    assert!(world.stored(EXHD).is_empty());
    assert!(matches!(
        at_step(&world, EXHD, Step::Facts).verdict(),
        Verdict::Unjudged(_)
    ));
}

// Normalize stopped on `Undated`.

#[test]
fn held_that_normalize_cannot_date_is_kept_and_unjudged_with_the_accessions() {
    let mut world = held("held-undated", &[EXHD]);
    let before = world.kept(EXHD);
    undated(&mut world.edgar, EXHD);

    complete(world.pass(101, &Settings::preset()));

    assert_eq!(world.kept(EXHD), before);
    let stored = the_stored(&world, EXHD, 101);
    assert!(unjudged(&stored));
    assert_eq!(
        evidence(&stored, "undated filings").as_deref(),
        Some(UNDATED.accession)
    );
}

#[test]
fn unheld_that_normalize_cannot_date_is_unjudged_with_the_accessions() {
    let mut world = unheld("unheld-undated", &[EXHD]);
    undated(&mut world.edgar, EXHD);

    complete(world.pass(101, &Settings::preset()));

    assert_eq!(world.kept(EXHD), None);
    let stored = the_stored(&world, EXHD, 101);
    assert!(unjudged(&stored));
    assert_eq!(
        evidence(&stored, "undated filings").as_deref(),
        Some(UNDATED.accession)
    );
}

// The gate rejected it, the history step found no filing, or the facts
// document held no fact.

fn foreign_filing() -> Filing {
    Filing {
        accession: "0009999999-30-000009",
        form: "20-F",
        filed: "2030-04-30",
        report: "2029-12-31",
    }
}

/// `cik` rejected this pass at the gate, the history step and the facts step
/// in turn, each in a world of its own made by `world`.
fn rejected_at_each_step(world: impl Fn(&str) -> World, test: &str) -> Vec<(World, Step)> {
    let mut gate = world(&format!("{test}-gate"));
    gate.edgar.answer(
        &submissions_url(EXHD),
        200,
        submissions(EXHD, &[foreign_filing()]),
    );

    let mut history = world(&format!("{test}-history"));
    let filed = submissions(EXHD, &[K_2028, K_2029]);
    let nothing = submissions(EXHD, &[]);
    history
        .edgar
        .in_turn(&submissions_url(EXHD), &[(200, &filed), (200, &nothing)]);

    let mut facts = world(&format!("{test}-facts"));
    facts.edgar.answer(&facts_url(EXHD), 200, no_fact(EXHD));

    vec![
        (gate, Step::Metadata),
        (history, Step::History),
        (facts, Step::Facts),
    ]
}

#[test]
fn held_that_a_step_rejected_is_removed_and_rejected_naming_the_rule() {
    for (mut world, step) in rejected_at_each_step(|test| held(test, &[EXHD]), "held-rejected") {
        complete(world.pass(101, &Settings::preset()));

        let rejecting = at_step(&world, EXHD, step);
        assert!(rejected(&rejecting), "{step:?}");
        if step != Step::Facts {
            assert!(!world.edgar.sent().contains(&facts_url(EXHD)), "{step:?}");
        }
        assert_eq!(world.kept(EXHD), None, "{step:?}");
        let stored = the_stored(&world, EXHD, 101);
        assert!(rejected(&stored), "{step:?}");
        assert_eq!(reason(&stored).0, "removed");
        assert_eq!(
            evidence(&stored, "rejected at").as_deref(),
            Some(match step {
                Step::Metadata => "metadata",
                Step::History => "history",
                _ => "facts",
            })
        );
        assert_eq!(
            evidence(&stored, "rule").as_deref(),
            Some(rejecting.verdict().reason().name())
        );
    }
}

#[test]
fn unheld_that_a_step_rejected_has_nothing_more() {
    for (mut world, step) in rejected_at_each_step(|test| unheld(test, &[EXHD]), "unheld-rejected")
    {
        complete(world.pass(101, &Settings::preset()));

        assert!(rejected(&at_step(&world, EXHD, step)), "{step:?}");
        assert_eq!(world.kept(EXHD), None);
        assert!(world.stored(EXHD).is_empty(), "{step:?}");
    }
}

// The seed set no longer names it.

#[test]
fn held_the_seed_set_no_longer_names_is_removed_and_rejected() {
    let mut world = held("held-unnamed", &[EXHD, SECOND]);
    world.edgar.answer(MAP, 200, map(&[SECOND]));

    complete(world.pass(101, &Settings::preset()));

    assert_eq!(world.kept(EXHD), None);
    assert!(world.kept(SECOND).is_some());
    let stored = the_stored(&world, EXHD, 101);
    assert!(rejected(&stored));
    assert_eq!(reason(&stored).0, "removed");
    assert_eq!(
        evidence(&stored, "named by the seed set").as_deref(),
        Some("no")
    );
    let last_before = world.verdicts(EXHD)[world.verdicts(EXHD).len() - 2].clone();
    assert_eq!(stored.source(), last_before.source());
    assert_eq!(stored.filer(), last_before.filer());
}

// Store refused the write (`Refused`).

fn refusing(cik: u64) -> impl Fn(&str) -> Option<Unwritten> {
    move |held| {
        (held == digits(cik)).then(|| {
            Unwritten::Refused(Refusal::Figure {
                metric: "net_margin".into(),
                period: Period::Instant {
                    at: "2029-12-31".into(),
                },
                figure: "an invented figure outside the grammar".into(),
            })
        })
    }
}

#[test]
fn held_that_store_refused_is_kept_and_unjudged_and_the_pass_goes_on() {
    let mut world = held("held-refused", &[EXHD, SECOND]);
    let before = world.kept(EXHD);
    now_files(&mut world.edgar, EXHD, &[K_2028, K_2029], "1100000");
    now_files(&mut world.edgar, SECOND, &[K_2028, K_2029], "1100000");

    complete(world.failing(101, &Settings::preset(), refusing(EXHD)));

    assert_eq!(world.kept(EXHD), before);
    let stored = the_stored(&world, EXHD, 101);
    assert!(unjudged(&stored));
    assert_eq!(reason(&stored).0, "kept");
    assert!(evidence(&stored, "store refused").is_some());
    assert!(
        world
            .kept(SECOND)
            .expect("held")
            .written()
            .starts_with("pass 101 at ")
    );
}

#[test]
fn unheld_that_store_refused_is_unjudged_and_nothing_is_held() {
    let mut world = unheld("unheld-refused", &[EXHD, SECOND]);

    complete(world.failing(101, &Settings::preset(), refusing(EXHD)));

    assert_eq!(world.kept(EXHD), None);
    let stored = the_stored(&world, EXHD, 101);
    assert!(unjudged(&stored));
    assert!(evidence(&stored, "store refused").is_some());
    assert!(world.kept(SECOND).is_some());
}

// Store `Busy` or `Io`.

/// `Busy` stops the pass: the store is as it was, the filer has no `stored`
/// verdict in the run, the filer after it is asked nothing at the facts step,
/// and a filer that left the scope is not removed.
#[test]
fn held_whose_write_store_answers_busy_stops_the_pass() {
    let mut world = held("held-busy", &[EXHD, SECOND, THIRD]);
    let before: Vec<_> = [EXHD, SECOND, THIRD].map(|cik| world.kept(cik)).into();
    world.edgar.answer(MAP, 200, map(&[EXHD, SECOND]));
    now_files(&mut world.edgar, EXHD, &[K_2028, K_2029], "1100000");

    let ended = world.failing(101, &Settings::preset(), busy_for(EXHD));

    assert!(
        matches!(
            ended,
            Ok(Ended::Stopped {
                by: Halt::Unwritten(Unwritten::Busy),
                ..
            })
        ),
        "{ended:?}"
    );
    let after: Vec<_> = [EXHD, SECOND, THIRD].map(|cik| world.kept(cik)).into();
    assert_eq!(after, before);
    for cik in [EXHD, SECOND, THIRD] {
        assert!(stored_in(&world, cik, 101).is_empty());
    }
    assert!(!world.edgar.sent().contains(&facts_url(SECOND)));
}

#[test]
fn unheld_whose_write_store_answers_busy_stops_the_pass() {
    let mut world = unheld("unheld-busy", &[EXHD, SECOND]);

    let ended = world.failing(101, &Settings::preset(), busy_for(EXHD));

    assert!(
        matches!(
            ended,
            Ok(Ended::Stopped {
                by: Halt::Unwritten(Unwritten::Busy),
                ..
            })
        ),
        "{ended:?}"
    );
    assert_eq!(world.kept(EXHD), None);
    assert_eq!(world.kept(SECOND), None);
    assert!(world.stored(EXHD).is_empty());
    assert!(!world.edgar.sent().contains(&facts_url(SECOND)));
}

/// The last filer's write meets no stop check after it, and still stops the
/// pass before anything is removed.
#[test]
fn io_at_the_last_filer_stops_the_pass_before_removal() {
    let mut world = held("io-last", &[EXHD, THIRD]);
    world.edgar.answer(MAP, 200, map(&[EXHD]));
    now_files(&mut world.edgar, EXHD, &[K_2028, K_2029], "1100000");

    let ended = world.failing(101, &Settings::preset(), |held| {
        (held == digits(EXHD)).then(|| Unwritten::Io(std::io::Error::other("invented")))
    });

    assert!(
        matches!(
            ended,
            Ok(Ended::Stopped {
                by: Halt::Unwritten(Unwritten::Io(_)),
                ..
            })
        ),
        "{ended:?}"
    );
    assert!(world.kept(THIRD).is_some());
    assert!(stored_in(&world, THIRD, 101).is_empty());
}

// Normalize found no period: the filer's facts carry no element any rule reads.

#[test]
fn unheld_with_no_period_is_written_held_with_no_rows() {
    let mut world = unheld("unheld-no-period", &[THIRD]);
    now_files_unread(&mut world.edgar, THIRD, &[K_2028, K_2029]);

    complete(world.pass(101, &Settings::preset()));

    let kept = world.kept(THIRD).expect("held");
    assert!(kept.handover().results().is_empty());
    assert_no_rows(&world, THIRD);
    let stored = the_stored(&world, THIRD, 101);
    assert!(is_admitted(&stored));
    assert_eq!(evidence(&stored, "periods").as_deref(), Some("0"));
}

#[test]
fn held_with_no_period_now_is_written_held_with_no_rows() {
    let mut world = held("held-no-period", &[SECOND]);
    assert!(
        !world
            .kept(SECOND)
            .expect("held")
            .handover()
            .results()
            .is_empty()
    );
    now_files_unread(&mut world.edgar, SECOND, &[K_2028, K_2029]);

    complete(world.pass(101, &Settings::preset()));

    let kept = world.kept(SECOND).expect("held");
    assert!(kept.handover().results().is_empty());
    assert_no_rows(&world, SECOND);
    assert!(is_admitted(&the_stored(&world, SECOND, 101)));
}

#[test]
fn unheld_the_registry_holds_no_kind_for_is_written_with_rows() {
    let mut world = unheld("unheld-no-kind", &[THIRD]);
    assert!(
        !world
            .registry
            .join("filers")
            .join(format!("{}.toml", digits(THIRD)))
            .exists(),
        "the premise: the registry copy holds no file for the filer"
    );

    complete(world.pass(101, &Settings::preset()));

    let kept = world.kept(THIRD).expect("held");
    assert!(!kept.handover().results().is_empty());
    let answer = world
        .store
        .query(&Query {
            metrics: vec!["return_on_assets".into()],
            filers: Filers::Ciks(vec![digits(THIRD).into()]),
            ..Query::default()
        })
        .expect("the store answers");
    assert!(!answer.rows().is_empty());
    let stored = the_stored(&world, THIRD, 101);
    assert!(is_admitted(&stored));
    assert_eq!(evidence(&stored, "periods").as_deref(), Some("4"));
}

fn assert_no_rows(world: &World, cik: u64) {
    let answer = world
        .store
        .query(&Query {
            metrics: vec!["net_margin".into()],
            filers: Filers::Ciks(vec![digits(cik).into()]),
            ..Query::default()
        })
        .expect("the store answers");
    assert!(answer.rows().is_empty());
}

// Not reached: stopped or killed.

/// A pass stopped at the facts step once the first filer is done: the held
/// filer after it keeps its rows and has no verdict, the filer after that,
/// which store did not hold, has nothing, and the held filer the map no longer
/// names is not removed.
#[test]
fn a_stopped_pass_leaves_what_it_did_not_reach_and_removes_nothing() {
    let mut world = held("stopped", &[EXHD, THIRD]);
    let before = [EXHD, THIRD].map(|cik| world.kept(cik));
    world.edgar.answer(MAP, 200, map(&[SECOND, EXHD, FOURTH]));
    for cik in [SECOND, FOURTH] {
        world.edgar = admitted(world.edgar.clone(), cik, &[K_2028, K_2029], REVENUE);
    }

    let stop = world.edgar.once_sent(facts_url(SECOND));
    let ended = world.run(new(101), &Settings::preset(), stop, |_, _| {});

    assert!(
        matches!(
            ended,
            Ok(Ended::Stopped {
                by: Halt::Asked,
                ..
            })
        ),
        "{ended:?}"
    );
    assert!(world.kept(SECOND).is_some());
    assert_eq!([EXHD, THIRD].map(|cik| world.kept(cik)), before);
    assert_eq!(world.kept(FOURTH), None);
    for cik in [EXHD, THIRD, FOURTH] {
        assert!(stored_in(&world, cik, 101).is_empty());
    }
    assert!(!world.edgar.sent().contains(&facts_url(EXHD)));
    assert!(!world.edgar.sent().contains(&facts_url(FOURTH)));
}
