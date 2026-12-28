//! Every figure analyze writes over the five filers under
//! `fixtures/normalize/` reads back equal from a store: the test the storage
//! record leaves to "the first crate that depends on both". Store reads the
//! figure grammar with a reader of its own, and this holds the two readers to
//! every figure the fixtures give.
//!
//! The five go through one pass, EDGAR answering with the documents their fetch
//! fixtures recorded, under the committed registry. The map naming them is
//! invented; no figure here is committed.

mod support;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use vfi_analyze::{Settings, analyze};
use vfi_contracts::analyze_store::Outcome;
use vfi_corpus::Ended;
use vfi_store::{Filers, Found, Query, Reads};

use support::*;

/// The five, as `fixtures/normalize/` names them, each with its filer's key.
const FIVE: [(&str, u64); 5] = [
    ("a-filer-that-changed-its-fiscal-year", 1_859_199),
    ("a-filer-that-suspended-its-dividend", 1_778_784),
    ("a-filer-whose-shape-has-no-gross-profit", 2_033_615),
    ("a-filer-whose-shareholders-equity-is-negative", 2_011_954),
    ("every-fact-a-filer-reported", 2_003_750),
];

fn recorded(case: &str, document: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/fetch")
        .join(case)
        .join("data.sec.gov")
        .join(document);
    fs::read(&path).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
}

#[test]
fn every_figure_analyze_writes_over_the_five_reads_back_equal_from_store() {
    let normalized: BTreeSet<String> =
        fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/normalize"))
            .expect("the normalize fixtures can be listed")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
    assert_eq!(
        normalized,
        FIVE.iter().map(|(case, _)| (*case).to_owned()).collect()
    );

    let ciks: Vec<u64> = FIVE.iter().map(|(_, cik)| *cik).collect();
    let mut edgar = Edgar::default().to(MAP, 200, map(&ciks));
    for (case, cik) in FIVE {
        let document = format!("CIK{cik:010}.json");
        edgar = edgar
            .to(
                &submissions_url(cik),
                200,
                recorded(case, &format!("submissions/{document}")),
            )
            .to(
                &facts_url(cik),
                200,
                recorded(case, &format!("api/xbrl/companyfacts/{document}")),
            );
    }
    let mut world = World::new("figures", edgar);
    let preset = Settings::preset();

    let ended = world.pass(400, &preset);
    assert!(matches!(ended, Ok(Ended::Complete { .. })), "{ended:?}");

    let mut compared = 0;
    for (case, cik) in FIVE {
        let kept = world
            .kept(cik)
            .unwrap_or_else(|| panic!("{case}: the pass wrote the filer"));
        let analyzed = analyze(kept.handover().history().clone(), None, &preset)
            .expect("no crossing names no other filer");
        assert_eq!(kept.handover(), &analyzed, "{case}");
        assert!(!figures(&analyzed).is_empty(), "{case}");

        let metrics: Vec<Box<str>> = analyzed
            .results()
            .iter()
            .flat_map(|results| results.metrics().iter().map(|metric| metric.name.clone()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let answer = world
            .store
            .query(&Query {
                metrics: metrics.clone(),
                filers: Filers::Ciks(vec![digits(cik).into()]),
                ..Query::default()
            })
            .expect("the store answers");
        assert_eq!(answer.rows().len(), analyzed.results().len(), "{case}");

        for results in analyzed.results() {
            let row = answer
                .rows()
                .iter()
                .find(|row| row.period() == results.period())
                .unwrap_or_else(|| panic!("{case}: a row at {:?}", results.period()));
            for metric in results.metrics() {
                let at = metrics
                    .iter()
                    .position(|name| *name == metric.name)
                    .expect("every metric is asked");
                match (&metric.outcome, &row.cells()[at]) {
                    (Outcome::Value { figure, .. }, Found::Value { figure: read, .. }) => {
                        assert_eq!(
                            read,
                            figure,
                            "{case}: {} at {:?}",
                            metric.name,
                            row.period()
                        );
                        compared += 1;
                    }
                    (Outcome::Absent { .. }, Found::Absent { .. }) => {}
                    (written, read) => panic!(
                        "{case}: {} at {:?} was written {written:?} and read {read:?}",
                        metric.name,
                        row.period()
                    ),
                }
            }
        }
    }
    assert!(compared > 0);
}
