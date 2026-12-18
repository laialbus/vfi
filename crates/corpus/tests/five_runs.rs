//! "One filer through five runs", the record's table, as four passes over the
//! invented Example Holdings and the shortlist run between the first two, a
//! call of `value_shortlist`.
//!
//! No price transport is handed to any pass here, since `pass` takes none.
//! What a run sent is every request the stand-ins for EDGAR and Tiingo
//! answered.

mod support;

use vfi_analyze::Settings;
use vfi_contracts::analyze_store::Prices;
use vfi_contracts::canonical_concepts::{Resolution, Row};
use vfi_corpus::Ended;
use vfi_fetch::ledger::Verdict;

use support::*;

const REVENUE: &str = "1000000";
const VALUED: &str = "2030-03-02";

/// What one pass sends for the one filer the map names: the map, then the
/// submissions document at the gate and the history step, then the facts and
/// the submissions document beside them. EDGAR 4 beside the map.
fn four_and_the_map() -> Vec<String> {
    vec![
        MAP.to_owned(),
        submissions_url(EXHD),
        submissions_url(EXHD),
        facts_url(EXHD),
        submissions_url(EXHD),
    ]
}

/// Example Holdings with its 2028 and 2029 annual reports, through pass 100
/// and priced by the shortlist, run 120, at 2030-03-02: EDGAR's map and
/// Tiingo's list once, and Tiingo once for `EXHD`.
fn priced_by_run_120(test: &str) -> World {
    let edgar = admitted(
        Edgar::default().to(MAP, 200, map(&[EXHD])),
        EXHD,
        &[K_2028, K_2029],
        REVENUE,
    );
    let mut world = World::new(test, edgar);
    let complete = world.pass(100, &Settings::preset());
    assert!(
        matches!(complete, Ok(Ended::Complete { .. })),
        "{complete:?}"
    );
    world.edgar.forget();
    world.priced(EXHD, 120, VALUED, &Settings::preset());
    assert_eq!(
        asked(&world.edgar),
        [MAP.to_owned(), LIST.to_owned(), prices_url("EXHD")]
    );
    world.edgar.forget();
    world
}

fn complete(ended: Result<Ended, vfi_corpus::Unpassed>) {
    assert!(matches!(ended, Ok(Ended::Complete { .. })), "{ended:?}");
}

/// The filer's last `stored` verdict, which must be of `pass`.
fn last_stored(world: &World, pass: u64) -> vfi_fetch::ledger::Record {
    let last = world.stored(EXHD).pop().expect("a stored verdict");
    assert_eq!(last.when().pass().as_number(), pass);
    last
}

/// Pass 100: EDGAR 4, no price; the filer whole, prices `not_asked`, `written`
/// naming pass 100; Admitted, written.
#[test]
fn a_first_pass_writes_the_filer_whole_and_unpriced() {
    let edgar = admitted(
        Edgar::default().to(MAP, 200, map(&[EXHD])),
        EXHD,
        &[K_2028, K_2029],
        REVENUE,
    );
    let mut world = World::new("first-pass", edgar);

    complete(world.pass(100, &Settings::preset()));

    assert_eq!(world.edgar.sent(), four_and_the_map());
    let kept = world.kept(EXHD).expect("the filer is held");
    assert_eq!(kept.written(), "pass 100 at 2030-03-04T00:00:00Z");
    assert_eq!(kept.handover().prices(), &Prices::NotAsked {});
    assert_eq!(kept.handover().results().len(), 4);
    assert!(!priced_at_2029(kept.handover()));

    let [stored] = <[_; 1]>::try_from(world.stored(EXHD)).expect("one stored verdict");
    assert!(is_admitted(&stored));
    assert_eq!(reason(&stored).0, "written");
    assert_eq!(evidence(&stored, "periods").as_deref(), Some("4"));
    assert_eq!(
        evidence(&stored, "likeness").as_deref(),
        Some("nothing held")
    );
    assert!(evidence(&stored, "registry").is_some());
}

/// Shortlist run 120, valued at 2030-03-02: nothing normalized, the stored
/// history valued with the crossing, and the filer written whole and priced
/// under `written` naming run 120; Admitted, written.
#[test]
fn a_shortlist_writes_the_filer_whole_and_priced() {
    let world = priced_by_run_120("shortlist-120");

    let kept = world.kept(EXHD).expect("the filer is held");
    assert_eq!(kept.written(), "pass 120 at 2030-03-04T00:00:00Z");
    assert_eq!(valued_at(kept.handover()).as_deref(), Some(VALUED));
    assert_eq!(kept.handover().results().len(), 4);
    assert!(priced_at_2029(kept.handover()));

    let stored = last_stored(&world, 120);
    assert!(is_admitted(&stored));
    assert_eq!(
        reason(&stored),
        (
            "written".to_owned(),
            vec![
                ("periods".to_owned(), "4".to_owned()),
                ("likeness".to_owned(), "Equal".to_owned()),
            ]
        )
    );
}

/// Pass 150, nothing filed since: `Equal`, and the premises equal store's, so
/// nothing is written and the priced rows of run 120 stand; Admitted,
/// unchanged since run 120.
#[test]
fn a_pass_that_finds_nothing_new_leaves_the_priced_filer_as_it_was() {
    let mut world = priced_by_run_120("nothing-new");
    let before = world.kept(EXHD).expect("the filer is held");

    complete(world.pass(150, &Settings::preset()));

    assert_eq!(world.edgar.sent(), four_and_the_map());
    let after = world.kept(EXHD).expect("the filer is held");
    assert_eq!(after, before);
    assert_eq!(after.written(), "pass 120 at 2030-03-04T00:00:00Z");
    assert!(priced_at_2029(after.handover()));

    let stored = last_stored(&world, 150);
    assert!(is_admitted(&stored));
    assert_eq!(reason(&stored).0, "unchanged");
    assert_eq!(
        evidence(&stored, "rows written").as_deref(),
        Some("pass 120 at 2030-03-04T00:00:00Z")
    );
}

/// A changed setting alone: the history is `Equal` and the premises are not,
/// so the filer is written under the new settings with run 120's crossing.
#[test]
fn a_changed_setting_rewrites_the_filer_still_priced() {
    let mut world = priced_by_run_120("changed-setting");
    let changed = Settings::preset()
        .with_discounted_cash_flow_discount_rate("0.12")
        .expect("a rate the setting takes");

    complete(world.pass(160, &changed));

    assert_eq!(world.edgar.sent(), four_and_the_map());
    let kept = world.kept(EXHD).expect("the filer is held");
    assert_eq!(kept.written(), "pass 160 at 2030-03-04T00:00:00Z");
    assert_eq!(valued_at(kept.handover()).as_deref(), Some(VALUED));
    assert!(priced_at_2029(kept.handover()));
    let ours = vfi_analyze::analyze(kept.handover().history().clone(), None, &changed)
        .expect("no crossing");
    assert_eq!(kept.handover().premises(), ours.premises());

    let stored = last_stored(&world, 160);
    assert_eq!(reason(&stored).0, "written");
    assert_eq!(evidence(&stored, "likeness").as_deref(), Some("Equal"));
    assert_eq!(
        evidence(&stored, "crossing carried, valued at").as_deref(),
        Some(VALUED)
    );
}

/// An edit to another filer's override alone: `OtherRegistry`, so the filer is
/// written naming the new registry, with run 120's crossing.
#[test]
fn an_edit_to_another_filers_override_rewrites_the_filer_still_priced() {
    let mut world = priced_by_run_120("another-override");
    let before = world.kept(EXHD).expect("the filer is held");
    another_filers_override(&world.registry);

    complete(world.pass(170, &Settings::preset()));

    assert_eq!(world.edgar.sent(), four_and_the_map());
    let kept = world.kept(EXHD).expect("the filer is held");
    assert_eq!(kept.written(), "pass 170 at 2030-03-04T00:00:00Z");
    assert_ne!(kept.handover().history(), before.handover().history());
    assert_eq!(kept.handover().prices(), before.handover().prices());
    assert_eq!(figures(kept.handover()), figures(before.handover()));

    let stored = last_stored(&world, 170);
    assert_eq!(
        evidence(&stored, "likeness").as_deref(),
        Some("OtherRegistry")
    );
    assert_eq!(
        evidence(&stored, "crossing carried, valued at").as_deref(),
        Some(VALUED)
    );
    assert_ne!(
        evidence(&stored, "registry"),
        evidence(&world.stored(EXHD)[0], "registry")
    );
}

/// Pass 180 of the record: nothing filed, a new premise and another filer's
/// override edited. The filer is written whole, naming the new registry, still
/// priced at 2030-03-02; Admitted, written, `OtherRegistry`, crossing carried.
#[test]
fn new_premises_and_another_filers_edit_keep_the_filer_priced() {
    let mut world = priced_by_run_120("pass-180");
    let changed = Settings::preset()
        .with_dividend_streak_years(5)
        .expect("a count the setting takes");
    another_filers_override(&world.registry);

    complete(world.pass(180, &changed));

    assert_eq!(world.edgar.sent(), four_and_the_map());
    let kept = world.kept(EXHD).expect("the filer is held");
    assert_eq!(kept.written(), "pass 180 at 2030-03-04T00:00:00Z");
    assert_eq!(valued_at(kept.handover()).as_deref(), Some(VALUED));
    assert!(priced_at_2029(kept.handover()));

    let stored = last_stored(&world, 180);
    assert!(is_admitted(&stored));
    assert_eq!(reason(&stored).0, "written");
    assert_eq!(
        evidence(&stored, "likeness").as_deref(),
        Some("OtherRegistry")
    );
    assert_eq!(
        evidence(&stored, "crossing carried, valued at").as_deref(),
        Some(VALUED)
    );
}

/// An entry added to the general mapping for a tag nobody reports joins the
/// candidates the filer's inventory declined and changes no figure. That is
/// `OtherRegistry` under the decider's ruling, so the filer stays priced.
#[test]
fn a_declined_candidate_more_rewrites_the_filer_still_priced() {
    let mut world = priced_by_run_120("declined-candidate");
    let before = world.kept(EXHD).expect("the filer is held");
    an_entry_nobody_uses(&world.registry);

    complete(world.pass(190, &Settings::preset()));

    let kept = world.kept(EXHD).expect("the filer is held");
    let declines = |row: &Row| {
        row.concepts().any(|(_, resolution)| match resolution {
            Resolution::Unknown { attempted } => attempted.in_each_filing().any(|filing| {
                filing
                    .attempt()
                    .declined()
                    .iter()
                    .any(|declined| declined.candidate.contains(NEVER_REPORTED))
            }),
            _ => false,
        })
    };
    assert!(!before.handover().history().periods().iter().any(declines));
    assert!(kept.handover().history().periods().iter().any(declines));
    assert_eq!(figures(kept.handover()), figures(before.handover()));
    assert_eq!(kept.written(), "pass 190 at 2030-03-04T00:00:00Z");
    assert_eq!(valued_at(kept.handover()).as_deref(), Some(VALUED));

    let stored = last_stored(&world, 190);
    assert_eq!(
        evidence(&stored, "likeness").as_deref(),
        Some("OtherRegistry")
    );
    assert_eq!(
        evidence(&stored, "crossing carried, valued at").as_deref(),
        Some(VALUED)
    );
}

/// Pass 200, after a new 10-K: normalize gives the new year, `Unlike`, and
/// the filer is written whole and unpriced; Admitted, written, `Unlike`,
/// replacing prices valued at 2030-03-02.
#[test]
fn a_new_filing_writes_the_filer_unpriced() {
    let mut world = priced_by_run_120("new-filing");
    now_files(&mut world.edgar, EXHD, &[K_2028, K_2029, K_2030], REVENUE);

    complete(world.pass(200, &Settings::preset()));

    assert_eq!(world.edgar.sent(), four_and_the_map());
    let kept = world.kept(EXHD).expect("the filer is held");
    assert_eq!(kept.written(), "pass 200 at 2030-03-04T00:00:00Z");
    assert_eq!(kept.handover().prices(), &Prices::NotAsked {});
    assert_eq!(kept.handover().results().len(), 6);
    assert!(!priced_at_2029(kept.handover()));

    let stored = last_stored(&world, 200);
    assert!(is_admitted(&stored));
    assert_eq!(evidence(&stored, "likeness").as_deref(), Some("Unlike"));
    assert_eq!(
        evidence(&stored, "crossing replaced, valued at").as_deref(),
        Some(VALUED)
    );
    assert_eq!(evidence(&stored, "crossing carried, valued at"), None);
}

/// The same periods, one figure restated: `Unlike`, so no crossing is carried
/// and a price is not left beside figures it was not asked for.
#[test]
fn a_history_that_differs_in_a_figure_writes_the_filer_unpriced() {
    let mut world = priced_by_run_120("restated");
    now_files(&mut world.edgar, EXHD, &[K_2028, K_2029], "1100000");

    complete(world.pass(210, &Settings::preset()));

    let kept = world.kept(EXHD).expect("the filer is held");
    assert_eq!(kept.handover().results().len(), 4);
    assert_eq!(kept.handover().prices(), &Prices::NotAsked {});
    assert!(!priced_at_2029(kept.handover()));

    let stored = last_stored(&world, 210);
    assert_eq!(evidence(&stored, "likeness").as_deref(), Some("Unlike"));
    assert_eq!(
        evidence(&stored, "crossing replaced, valued at").as_deref(),
        Some(VALUED)
    );
}

/// The record's four passes in order over one store and one ledger, each
/// verdict as its row says.
#[test]
fn one_filer_through_five_runs() {
    let mut world = priced_by_run_120("five-runs");
    let first = world.stored(EXHD);
    assert_eq!(reason(&first[0]).0, "written");
    assert_eq!(first[1].when().pass().as_number(), 120);
    assert_eq!(reason(&first[1]).0, "written");

    complete(world.pass(150, &Settings::preset()));
    assert_eq!(reason(&last_stored(&world, 150)).0, "unchanged");

    let changed = Settings::preset()
        .with_dividend_streak_years(5)
        .expect("a count the setting takes");
    another_filers_override(&world.registry);
    complete(world.pass(180, &changed));
    let stored = last_stored(&world, 180);
    assert_eq!(
        evidence(&stored, "likeness").as_deref(),
        Some("OtherRegistry")
    );
    assert_eq!(
        evidence(&stored, "crossing carried, valued at").as_deref(),
        Some(VALUED)
    );

    now_files(&mut world.edgar, EXHD, &[K_2028, K_2029, K_2030], REVENUE);
    complete(world.pass(200, &changed));
    let stored = last_stored(&world, 200);
    assert_eq!(evidence(&stored, "likeness").as_deref(), Some("Unlike"));
    assert_eq!(
        evidence(&stored, "crossing replaced, valued at").as_deref(),
        Some(VALUED)
    );
    assert!(!priced_at_2029(world.kept(EXHD).expect("held").handover()));

    let runs: Vec<u64> = world
        .stored(EXHD)
        .iter()
        .map(|record| record.when().pass().as_number())
        .collect();
    assert_eq!(runs, [100, 120, 150, 180, 200]);
    assert!(
        world
            .stored(EXHD)
            .iter()
            .all(|record| matches!(record.verdict(), Verdict::Admitted(_)))
    );
}
