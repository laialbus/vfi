//! Stopping a pass, carrying it on, and what it says as it goes.
//!
//! The record: "Handed the same run marked as resuming, the pass sends the seed
//! request again and hands each step only the filers with no verdict at that
//! step in this run, and the facts step those admitted with no `stored`
//! verdict." And before any request, a resume under premises other than the
//! run's is `Unresumable`.

mod support;

use vfi_analyze::Settings;
use vfi_corpus::{Ended, Halt, Unpassed, Unresumable};
use vfi_fetch::ledger::Step;

use support::*;

const REVENUE: &str = "1000000";

/// Three filers, each admitted at every step. The third's facts carry no
/// element any rule reads, so it is written with no rows.
fn three(test: &str) -> World {
    let mut edgar = Edgar::default().to(MAP, 200, map(&[EXHD, SECOND, THIRD]));
    for cik in [EXHD, SECOND] {
        edgar = admitted(edgar, cik, &[K_2028, K_2029], REVENUE);
    }
    edgar = admitted_unread(edgar, THIRD, &[K_2028, K_2029]);
    World::new(test, edgar)
}

/// Pass 300 over [`three`], stopped once `url` has been sent.
fn stopped_once_sent(test: &str, url: String) -> World {
    let mut world = three(test);
    let stop = world.edgar.once_sent(url);
    let ended = world.run(new(300), &Settings::preset(), stop, |_, _| {});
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
    world
}

/// Stopped at the facts step, once the first filer is written and before the
/// second is asked anything there.
fn stopped_after_the_first_is_stored(test: &str) -> World {
    let world = stopped_once_sent(test, facts_url(EXHD));
    assert_eq!(world.stored(EXHD).len(), 1);
    assert!(world.stored(SECOND).is_empty());
    world
}

fn verdicts_in_300(world: &World, cik: u64) -> Vec<Step> {
    world
        .verdicts(cik)
        .iter()
        .filter(|record| record.when().pass().as_number() == 300)
        .map(|record| record.step())
        .collect()
}

fn every_verdict(world: &World) -> usize {
    [EXHD, SECOND, THIRD]
        .iter()
        .map(|cik| world.verdicts(*cik).len())
        .sum()
}

#[test]
fn a_resume_asks_nothing_the_stopped_pass_already_did() {
    let mut world = stopped_after_the_first_is_stored("resume-after-facts");
    let first = world.kept(EXHD);
    world.edgar.forget();

    let ended = world.run(resuming(300), &Settings::preset(), || false, |_, _| {});

    assert!(matches!(ended, Ok(Ended::Complete { .. })), "{ended:?}");
    assert_eq!(
        world.edgar.sent(),
        [
            MAP.to_owned(),
            facts_url(SECOND),
            submissions_url(SECOND),
            facts_url(THIRD),
            submissions_url(THIRD),
        ]
    );
    assert_eq!(world.kept(EXHD), first);
    for cik in [EXHD, SECOND, THIRD] {
        assert!(world.kept(cik).is_some());
        assert_eq!(
            verdicts_in_300(&world, cik),
            [
                Step::Seed,
                Step::Metadata,
                Step::History,
                Step::Facts,
                Step::Stored
            ]
        );
    }
}

/// A run stopped at the gate has stored nothing, so it goes on, and each step
/// is handed only the filers it has not judged.
#[test]
fn a_resume_of_a_run_with_no_admitted_verdict_goes_on() {
    let mut world = stopped_once_sent("resume-after-gate", submissions_url(EXHD));
    assert_eq!(verdicts_in_300(&world, EXHD), [Step::Seed, Step::Metadata]);
    assert_eq!(verdicts_in_300(&world, SECOND), [Step::Seed]);
    world.edgar.forget();

    let ended = world.run(resuming(300), &Settings::preset(), || false, |_, _| {});

    assert!(matches!(ended, Ok(Ended::Complete { .. })), "{ended:?}");
    let sent = world.edgar.sent();
    assert_eq!(
        sent[..3],
        [
            MAP.to_owned(),
            submissions_url(SECOND),
            submissions_url(THIRD),
        ]
    );
    assert_eq!(
        sent.iter()
            .filter(|url| **url == submissions_url(EXHD))
            .count(),
        2,
        "the history and facts steps, and not the gate again: {sent:?}"
    );
    for cik in [EXHD, SECOND, THIRD] {
        assert_eq!(world.stored(cik).len(), 1);
    }
}

#[test]
fn a_resume_under_a_changed_setting_is_unresumable_and_does_nothing() {
    let mut world = stopped_after_the_first_is_stored("resume-changed-setting");
    let kept = [EXHD, SECOND, THIRD].map(|cik| world.kept(cik));
    let verdicts = every_verdict(&world);
    world.edgar.forget();
    let changed = Settings::preset()
        .with_discounted_cash_flow_discount_rate("0.12")
        .expect("a rate the setting takes");

    let ended = world.run(resuming(300), &changed, || false, |_, _| {});

    assert!(
        matches!(
            ended,
            Err(Unpassed::Unresumable {
                because: Unresumable::Differs {
                    premises: true,
                    registry: false
                },
                ..
            })
        ),
        "{ended:?}"
    );
    assert!(world.edgar.sent().is_empty());
    assert_eq!([EXHD, SECOND, THIRD].map(|cik| world.kept(cik)), kept);
    assert_eq!(every_verdict(&world), verdicts);
}

#[test]
fn a_resume_after_a_registry_file_changed_is_unresumable_and_does_nothing() {
    let mut world = stopped_after_the_first_is_stored("resume-changed-registry");
    let kept = [EXHD, SECOND, THIRD].map(|cik| world.kept(cik));
    let verdicts = every_verdict(&world);
    world.edgar.forget();
    another_filers_override(&world.registry);

    let ended = world.run(resuming(300), &Settings::preset(), || false, |_, _| {});

    assert!(
        matches!(
            ended,
            Err(Unpassed::Unresumable {
                because: Unresumable::Differs {
                    premises: false,
                    registry: true
                },
                ..
            })
        ),
        "{ended:?}"
    );
    assert!(world.edgar.sent().is_empty());
    assert_eq!([EXHD, SECOND, THIRD].map(|cik| world.kept(cik)), kept);
    assert_eq!(every_verdict(&world), verdicts);
}

/// Every filer the stopped run wrote has been rewritten since by a shortlist,
/// which recorded its own verdicts, so none can be compared.
#[test]
fn a_resume_after_a_shortlist_rewrote_every_filer_it_stored_is_unresumable() {
    let mut world = stopped_after_the_first_is_stored("resume-rewritten");
    world.priced(EXHD, 320, "2030-03-02", &Settings::preset());
    let kept = [EXHD, SECOND, THIRD].map(|cik| world.kept(cik));
    let verdicts = every_verdict(&world);
    world.edgar.forget();

    let ended = world.run(resuming(300), &Settings::preset(), || false, |_, _| {});

    assert!(
        matches!(
            ended,
            Err(Unpassed::Unresumable {
                because: Unresumable::NoneComparable,
                ..
            })
        ),
        "{ended:?}"
    );
    assert!(world.edgar.sent().is_empty());
    assert_eq!([EXHD, SECOND, THIRD].map(|cik| world.kept(cik)), kept);
    assert_eq!(every_verdict(&world), verdicts);
}

/// Each record is one call: the step, and how many filers have a verdict at
/// it in this run. The stop check is asked more often than that and counts
/// nothing.
#[test]
fn progress_is_told_each_verdict_recorded_and_how_many_the_step_holds() {
    let mut world = three("progress");
    let mut told = Vec::new();
    let mut asked = 0;

    let ended = world.run(
        new(300),
        &Settings::preset(),
        || {
            asked += 1;
            false
        },
        |step, count| told.push((step, count)),
    );

    assert!(matches!(ended, Ok(Ended::Complete { .. })), "{ended:?}");
    assert_eq!(
        told,
        [
            (Step::Seed, 1),
            (Step::Seed, 2),
            (Step::Seed, 3),
            (Step::Metadata, 1),
            (Step::Metadata, 2),
            (Step::Metadata, 3),
            (Step::History, 1),
            (Step::History, 2),
            (Step::History, 3),
            (Step::Facts, 1),
            (Step::Stored, 1),
            (Step::Facts, 2),
            (Step::Stored, 2),
            (Step::Facts, 3),
            (Step::Stored, 3),
        ]
    );
    assert_eq!(asked, 12);
}

/// A resume counts from what the run already holds, and the seed step, which
/// meets every entry again, records nothing twice and so tells nothing.
#[test]
fn a_resumes_progress_counts_from_what_the_run_holds() {
    let mut world = three("progress-resumed");
    let mut told = Vec::new();
    let stop = world.edgar.once_sent(facts_url(EXHD));
    let ended = world.run(new(300), &Settings::preset(), stop, |step, count| {
        told.push((step, count))
    });
    assert!(matches!(ended, Ok(Ended::Stopped { .. })), "{ended:?}");
    assert_eq!(
        told[told.len() - 2..],
        [(Step::Facts, 1), (Step::Stored, 1)]
    );

    let mut resumed = Vec::new();
    let ended = world.run(
        resuming(300),
        &Settings::preset(),
        || false,
        |step, count| resumed.push((step, count)),
    );

    assert!(matches!(ended, Ok(Ended::Complete { .. })), "{ended:?}");
    assert_eq!(
        resumed,
        [
            (Step::Facts, 2),
            (Step::Stored, 2),
            (Step::Facts, 3),
            (Step::Stored, 3),
        ]
    );
}
