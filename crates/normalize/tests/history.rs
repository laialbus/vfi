//! One filer's history, as `canonical-concepts` v4 publishes it.
//!
//! The fixture cases run the three merged fetch fixtures the milestone names
//! through the crate's surface against the committed registry, and pin what
//! `docs/adr/what-normalize-emits.md` and
//! `docs/adr/silence-zero-only-at-the-concepts-own-shape.md` claim of them.
//! One more runs a merged bank fixture under a copy of the registry without its
//! file, and pins what `docs/adr/how-a-filer-with-no-kind-file-is-normalized.md`
//! claims of it. The hand-written cases pin what no merged fixture reaches: a
//! filer with no kind, facts that admit no period, an assertion, a tie, a
//! `filed` that does not read as a date, a fact on a form the registry does not
//! list, a transition report on a 10-QT, the order of the rows where a fact on
//! an unlisted form is the first to carry a period, a filing whose facts state
//! two dates of `filed`, one whose facts state two ends of its period of report,
//! one whose facts state two forms where a form would break a tie, and a period
//! one filing's own count admits where a later filing's cover-page count sets
//! the value.

mod fixture;

use vfi_contracts::canonical_concepts::{
    Attempted, Concept, History, Kind, Measure, Period, Resolution, Row, SetBy, Silence, SourceTag,
    Unit,
};
use vfi_contracts::fetch_normalize::{self, Fact, Filer};
use vfi_normalize::history::history;
use vfi_normalize::registry::{Outcome, Registry};
use vfi_normalize::settling;
use vfi_normalize::standing::{Stands, Undecided, stands};

use fixture::{CASE, FILER, committed, duration, instant, overriding, planted, read, recorded_in};

fn run(registry: &Registry, filer: &Filer) -> History {
    history(registry, filer).unwrap_or_else(|why| panic!("{why}"))
}

fn at(date: &str) -> Period {
    Period::Instant { at: date.into() }
}

fn between(start: &str, end: &str) -> Period {
    Period::Duration {
        start: start.into(),
        end: end.into(),
    }
}

fn row<'h>(history: &'h History, period: &Period) -> &'h Row {
    history
        .periods()
        .iter()
        .find(|row| row.period() == period)
        .unwrap_or_else(|| panic!("{period:?} is not a period of the history"))
}

fn own_shape(concept: Concept, period: &Period) -> bool {
    matches!(
        (concept.definition().measure, period),
        (Measure::Flow, Period::Duration { .. }) | (Measure::Balance, Period::Instant { .. })
    )
}

fn attempts(resolution: &Resolution) -> Vec<&Attempted> {
    match resolution {
        Resolution::Unknown { attempted } => attempted.in_each_filing().collect(),
        other => panic!("expected an Unknown, got {other:?}"),
    }
}

fn accessions(resolution: &Resolution) -> Vec<&str> {
    attempts(resolution)
        .iter()
        .map(|held| held.accession())
        .collect()
}

fn declined(attempted: &Attempted) -> Vec<(&str, &str)> {
    attempted
        .attempt()
        .declined()
        .iter()
        .map(|held| (&*held.candidate, &*held.rule))
        .collect()
}

fn tag(taxonomy: &str, tag: &str, currency: Option<&str>) -> SourceTag {
    SourceTag {
        taxonomy: taxonomy.into(),
        tag: tag.into(),
        currency: currency.map(Into::into),
    }
}

/// The 10-Q filed 2025-05-14, which restated the half-year's diluted loss per
/// share.
const RESTATING: &str = "0001213900-25-042964";

/// The 10-Q filed 2025-08-20, quoting one comparative line of the quarter.
const QUOTING: &str = "0001213900-25-078735";

/// The 10-Q/A filed 2025-08-15, the later of the two filings stating
/// `PreferredStockValue` at 2024-12-31 on CIK 0001859199.
const AMENDED_QUARTER: &str = "0002008589-25-000033";

/// The counts the silence-shape record re-states for the restatement fixture,
/// with the 422 the 2026-09-24 stop re-derived: 32 periods, each with all
/// twenty-eight concepts, 51 silence values each at a period of the concept's
/// own shape, 576 `Unknown`s, 269 `read`, no assertion and no `NotApplicable`.
#[test]
fn the_restatement_filer_comes_to_the_counts_the_record_restates() {
    let registry = read(&committed());
    let history = run(&registry, &recorded_in(CASE));
    assert_eq!(history.filer(), FILER);
    assert_eq!(history.periods().len(), 32);

    let (mut read, mut asserted, mut silence, mut unknown, mut across, mut excluded) =
        (0, 0, 0, 0, 0, 0);
    for row in history.periods() {
        let concepts: Vec<Concept> = row.concepts().map(|(concept, _)| concept).collect();
        assert_eq!(concepts, Concept::ALL, "{:?}", row.period());

        for (concept, resolution) in row.concepts() {
            match resolution {
                Resolution::Value { set_by, .. } => match set_by {
                    SetBy::Read { .. } => read += 1,
                    SetBy::Asserted { .. } => asserted += 1,
                    SetBy::Silence { .. } => {
                        assert!(own_shape(concept, row.period()), "{concept:?} {row:?}");
                        silence += 1;
                    }
                },
                Resolution::Unknown { attempted } => {
                    unknown += 1;
                    if attempted.in_each_filing().count() > 1 {
                        across += 1;
                    }
                }
                Resolution::NotApplicable { .. } => excluded += 1,
            }
        }
    }
    assert_eq!(
        (read, asserted, silence, unknown, across, excluded),
        (269, 0, 51, 576, 422, 0)
    );
}

enum Stood {
    Read(&'static str, &'static str),
    Silence,
    Unknown,
}

/// The rows of the Rule 3 record's two tables, the `short_term_investments` row
/// of each as the silence-shape record supersedes it.
const HALF_YEAR: [(Concept, Stood); 15] = [
    (Concept::Revenue, Stood::Read("264956", RESTATING)),
    (Concept::GrossProfit, Stood::Read("103206", RESTATING)),
    (Concept::OperatingIncome, Stood::Read("-76928", RESTATING)),
    (Concept::PretaxIncome, Stood::Read("-77035", RESTATING)),
    (Concept::IncomeTaxExpense, Stood::Read("367", RESTATING)),
    (Concept::NetIncome, Stood::Read("-77402", RESTATING)),
    (Concept::InterestExpense, Stood::Read("536", RESTATING)),
    (
        Concept::DepreciationAndAmortization,
        Stood::Read("401", RESTATING),
    ),
    (
        Concept::OperatingCashFlow,
        Stood::Read("-127584", RESTATING),
    ),
    (Concept::CapitalExpenditure, Stood::Read("3729", RESTATING)),
    (
        Concept::DilutedSharesWeightedAverage,
        Stood::Read("50301639", RESTATING),
    ),
    (
        Concept::EarningsPerShareDiluted,
        Stood::Read("-0.0015", RESTATING),
    ),
    (Concept::ShortTermInvestments, Stood::Unknown),
    (Concept::DividendsDeclaredPerShare, Stood::Silence),
    (Concept::DividendsPaid, Stood::Silence),
];

const QUARTER_OF_IT: [(Concept, Stood); 11] = [
    (Concept::Revenue, Stood::Read("140986", RESTATING)),
    (Concept::GrossProfit, Stood::Read("55075", RESTATING)),
    (Concept::OperatingIncome, Stood::Read("-24626", RESTATING)),
    (Concept::PretaxIncome, Stood::Read("-24626", RESTATING)),
    (Concept::IncomeTaxExpense, Stood::Read("282", RESTATING)),
    (
        Concept::DilutedSharesWeightedAverage,
        Stood::Read("60000000", RESTATING),
    ),
    (
        Concept::EarningsPerShareDiluted,
        Stood::Read("-0.0004", RESTATING),
    ),
    (Concept::NetIncome, Stood::Read("-24908", QUOTING)),
    (Concept::ShortTermInvestments, Stood::Unknown),
    (Concept::DividendsDeclaredPerShare, Stood::Silence),
    (Concept::DividendsPaid, Stood::Silence),
];

fn pins(period: &Period, table: &[(Concept, Stood)], reads: usize) {
    let registry = read(&committed());
    let version = registry.version().rendered();
    let history = run(&registry, &recorded_in(CASE));
    let row = row(&history, period);

    for (concept, expected) in table {
        let resolution = row.of(*concept);
        match (expected, resolution) {
            (
                Stood::Read(amount, accession),
                Resolution::Value {
                    amount: held,
                    set_by:
                        SetBy::Read {
                            source_tags,
                            filing,
                            rule,
                            ..
                        },
                },
            ) => {
                assert_eq!(&**held, *amount, "{concept:?}");
                assert_eq!(&**filing, *accession, "{concept:?}");
                assert!(!source_tags.is_empty(), "{concept:?}");
                assert_eq!(*rule.registry, *version, "{concept:?}");
            }
            (
                Stood::Silence,
                Resolution::Value {
                    amount,
                    set_by: SetBy::Silence { reading, registry },
                },
            ) => {
                assert_eq!(&**amount, "0", "{concept:?}");
                assert_eq!(*reading, Silence::Conditional, "{concept:?}");
                assert_eq!(**registry, *version, "{concept:?}");
            }
            (Stood::Unknown, Resolution::Unknown { .. }) => {}
            (_, other) => panic!("{concept:?}: {other:?}"),
        }
    }

    let read = row
        .concepts()
        .filter(|(_, resolution)| {
            matches!(
                resolution,
                Resolution::Value {
                    set_by: SetBy::Read { .. },
                    ..
                }
            )
        })
        .count();
    assert_eq!(read, reads);
}

#[test]
fn the_restatement_half_year_crosses_as_the_record_states_it() {
    pins(&between("2023-10-01", "2024-03-31"), &HALF_YEAR, 12);
}

#[test]
fn the_restatement_quarter_crosses_as_the_record_states_it() {
    pins(&between("2024-01-01", "2024-03-31"), &QUARTER_OF_IT, 8);
}

#[test]
fn a_read_zero_and_a_silence_zero_cross_as_two_ways_at_one_instant() {
    let registry = read(&committed());
    let version = registry.version().rendered();
    let history = run(
        &registry,
        &recorded_in("a-filer-that-changed-its-fiscal-year"),
    );
    assert_eq!(history.filer(), "0001859199");
    let row = row(&history, &at("2024-12-31"));

    let Resolution::Value {
        amount,
        set_by:
            SetBy::Read {
                source_tags,
                filing,
                rule,
                ..
            },
    } = row.of(Concept::PreferredEquity)
    else {
        panic!("{:?}", row.of(Concept::PreferredEquity));
    };
    assert_eq!(&**amount, "0");
    assert_eq!(
        source_tags,
        &[tag("us-gaap", "PreferredStockValue", Some("USD"))]
    );
    assert_eq!(&**filing, AMENDED_QUARTER);
    assert_eq!(*rule.registry, *version);

    assert_eq!(
        row.of(Concept::ShortTermInvestments),
        &Resolution::Value {
            amount: "0".into(),
            set_by: SetBy::Silence {
                reading: Silence::Zero,
                registry: version.into(),
            },
        }
    );
}

#[test]
fn a_concept_the_registrys_kind_excludes_is_not_applicable_at_every_period() {
    let registry = read(&committed());
    let history = run(
        &registry,
        &recorded_in("a-filer-that-suspended-its-dividend"),
    );
    assert_eq!(history.filer(), "0001778784");
    assert_eq!(registry.kind_of("0001778784"), Some(Kind::Bank));
    assert!(!history.periods().is_empty());

    for row in history.periods() {
        let Resolution::NotApplicable { excluded } = row.of(Concept::ShortTermInvestments) else {
            panic!("{row:?}");
        };
        assert_eq!(excluded.kind(), Kind::Bank);
        assert_eq!(
            excluded.clause(),
            Concept::ShortTermInvestments.definition().applies_to
        );
    }
}

/// A balance sheet date no merged fixture reaches.
const AT: &str = "2030-06-30";

const EARLIER: &str = "0000000001-30-000001";
const LATER: &str = "0000000001-31-000001";
const SAME_DAY: &str = "0000000000-31-000001";

const EARLIER_FILED: &str = "2030-08-01";
const LATER_FILED: &str = "2031-08-01";

/// No file in the registry names this filer, so it holds no kind for it.
const UNASSIGNED: &str = "0000000001";

fn fact(tag: &str, value: &str, filing: (&str, &str, &str)) -> Fact {
    let (accession, form, filed) = filing;
    Fact {
        taxonomy: "us-gaap".into(),
        tag: tag.into(),
        unit: "USD".into(),
        period: instant(AT),
        value: value.into(),
        accession: accession.into(),
        form: form.into(),
        filed: filed.into(),
        report_period_end: "".into(),
    }
}

fn filer(cik: &str, facts: Vec<Fact>) -> Filer {
    Filer {
        cik: cik.into(),
        retrieved_from: "written for the case".into(),
        facts,
    }
}

fn earlier() -> (&'static str, &'static str, &'static str) {
    (EARLIER, "10-Q", EARLIER_FILED)
}

fn later() -> (&'static str, &'static str, &'static str) {
    (LATER, "10-Q", LATER_FILED)
}

/// Filed the day the later filing was, under a form that is not its with `/A`
/// appended.
fn same_day() -> (&'static str, &'static str, &'static str) {
    (SAME_DAY, "10-K", LATER_FILED)
}

#[test]
fn a_filer_the_registry_holds_no_kind_for_is_run_with_none_and_its_assets_alone_make_one_period() {
    let registry = read(&committed());
    let facts = vec![fact("Assets", "900", earlier())];
    assert_eq!(registry.kind_of(UNASSIGNED), None);

    let unassigned = run(&registry, &filer(UNASSIGNED, facts.clone()));
    assert_eq!(unassigned.filer(), UNASSIGNED);
    assert_eq!(unassigned.periods().len(), 1);
    assert_eq!(unassigned.periods()[0].period(), &at(AT));

    let operating = run(&registry, &filer(FILER, facts));
    assert_eq!(operating.periods().len(), 1);
}

/// The bank the shape fixture records, under a copy of the registry holding no
/// file for it.
#[test]
fn a_bank_whose_file_is_withheld_has_its_32_periods_and_no_concept_not_applicable() {
    const BANK: &str = "0002033615";
    let recorded = recorded_in("a-filer-whose-shape-has-no-gross-profit");
    assert_eq!(&*recorded.cik, BANK);
    let kept = read(&committed());
    assert_eq!(kept.kind_of(BANK), Some(Kind::Bank), "the premise");
    let root = planted("a_bank_whose_file_is_withheld");
    std::fs::remove_file(root.join("filers").join(format!("{BANK}.toml")))
        .expect("the copy holds the bank's file");
    let withheld = read(&root);
    assert_eq!(withheld.kind_of(BANK), None, "the premise");

    let under_its_kind = run(&kept, &recorded);
    let with_none = run(&withheld, &recorded);
    let periods = |history: &History| -> Vec<Period> {
        history
            .periods()
            .iter()
            .map(|row| row.period().clone())
            .collect()
    };
    assert_eq!(under_its_kind.periods().len(), 32, "the premise");
    assert_eq!(periods(&with_none), periods(&under_its_kind));

    let (mut durations, mut instants) = (0, 0);
    for row in with_none.periods() {
        for (concept, resolution) in row.concepts() {
            assert!(
                !matches!(resolution, Resolution::NotApplicable { .. }),
                "{concept:?} at {:?}",
                row.period()
            );
        }
        assert!(
            !matches!(row.of(Concept::Revenue), Resolution::Value { .. }),
            "revenue at {:?}",
            row.period()
        );
        for concept in [
            Concept::CurrentAssets,
            Concept::CurrentLiabilities,
            Concept::GrossProfit,
            Concept::Inventory,
            Concept::OperatingIncome,
        ] {
            assert!(
                matches!(row.of(concept), Resolution::Unknown { .. }),
                "{concept:?} at {:?}: {:?}",
                row.period(),
                row.of(concept)
            );
        }
        match row.period() {
            Period::Duration { .. } => {
                durations += 1;
                assert!(
                    matches!(row.of(Concept::Revenue), Resolution::Unknown { .. }),
                    "revenue at {:?}: {:?}",
                    row.period(),
                    row.of(Concept::Revenue)
                );
            }
            Period::Instant { .. } => {
                instants += 1;
                assert!(
                    matches!(
                        row.of(Concept::ShortTermInvestments),
                        Resolution::Value {
                            amount,
                            set_by: SetBy::Silence {
                                reading: Silence::Zero,
                                ..
                            },
                        } if &**amount == "0"
                    ),
                    "short-term investments at {:?}: {:?}",
                    row.period(),
                    row.of(Concept::ShortTermInvestments)
                );
            }
        }
    }
    assert_eq!((durations, instants), (18, 14));
}

#[test]
fn a_filer_whose_facts_admit_no_period_has_none() {
    let registry = read(&committed());
    let history = run(
        &registry,
        &filer(FILER, vec![fact("ElementNoRuleReads", "900", earlier())]),
    );
    assert_eq!(history.filer(), FILER);
    assert!(history.periods().is_empty());
}

#[test]
fn an_asserted_value_carries_its_rule_pair_and_cited_filing_and_no_tag() {
    let root = planted("history-assertion");
    overriding(
        &root,
        &format!(
            "\n[[assert]]\nconcept = \"short_term_investments\"\n\
             period = {{ instant = \"{AT}\" }}\n\
             value = \"750\"\n\
             source = {{ accession = \"{EARLIER}\", line = \"12\" }}\n"
        ),
    );
    let registry = read(&root);
    let Outcome::Asserted(assertion) = registry
        .answer(
            FILER,
            Some(Kind::Operating),
            Concept::ShortTermInvestments,
            &instant(AT),
        )
        .outcome
    else {
        panic!("the registry asserts nothing");
    };

    let history = run(
        &registry,
        &filer(FILER, vec![fact("Assets", "900", later())]),
    );
    assert_eq!(
        row(&history, &at(AT)).of(Concept::ShortTermInvestments),
        &Resolution::Value {
            amount: "750".into(),
            set_by: SetBy::Asserted {
                rule: vfi_contracts::canonical_concepts::Rule {
                    registry: registry.version().rendered().into(),
                    id: assertion.rule().into(),
                },
                filing: EARLIER.into(),
            },
        }
    );
}

#[test]
fn a_tie_crosses_as_each_tied_filings_attempt_with_what_it_declined_beside_the_tie() {
    let registry = read(&committed());
    let named = |id: &str| {
        settling::named(
            registry.version(),
            &format!("short_term_investments|*|tag|element:us-gaap:{id}"),
        )
    };
    let history = run(
        &registry,
        &filer(
            FILER,
            vec![
                fact("ShortTermInvestments", "500", same_day()),
                fact("MarketableSecuritiesCurrent", "200", same_day()),
                fact("ShortTermInvestments", "600", later()),
                fact("Assets", "900", later()),
                fact("ShortTermInvestments", "700", earlier()),
            ],
        ),
    );
    let resolution = row(&history, &at(AT)).of(Concept::ShortTermInvestments);

    let Resolution::Unknown { attempted } = resolution else {
        panic!("{resolution:?}");
    };
    let tied: Vec<&str> = attempted
        .tie()
        .expect("the two same-day filings tie")
        .accessions()
        .iter()
        .map(|held| &**held)
        .collect();
    assert_eq!(tied, [SAME_DAY, LATER]);
    assert_eq!(accessions(resolution), [SAME_DAY, LATER]);

    let no_fact = "no fact answering the period asked for";
    let (afs, marketable, other) = (
        named("AvailableForSaleSecuritiesDebtSecuritiesCurrent"),
        named("MarketableSecuritiesCurrent"),
        named("OtherShortTermInvestments"),
    );
    let each = attempts(resolution);
    assert_eq!(
        declined(each[0]),
        [
            (&*afs, no_fact),
            (&*other, no_fact),
            (&*marketable, "a stand-in dropped behind an exact reading"),
        ]
    );
    assert_eq!(
        declined(each[1]),
        [
            (&*afs, no_fact),
            (&*marketable, no_fact),
            (&*other, no_fact)
        ]
    );
}

#[test]
fn a_filed_that_does_not_read_as_a_date_is_a_failure_naming_the_filing() {
    let registry = read(&committed());
    let undated = (LATER, "10-Q", "2031-13-01");

    // Alone at the instant, so Rule 1 admits no period and the run meets the
    // filing only through Rule 1's own question.
    let unadmitted = history(
        &registry,
        &filer(
            FILER,
            vec![
                fact("ShortTermInvestments", "500", earlier()),
                fact("ShortTermInvestments", "600", undated),
            ],
        ),
    )
    .expect_err("an undated filing is a stop");
    assert_eq!(unadmitted.accessions(), [Box::<str>::from(LATER)]);

    // Beside a figure that admits the instant.
    let admitted = history(
        &registry,
        &filer(
            FILER,
            vec![
                fact("ShortTermInvestments", "500", earlier()),
                fact("Assets", "900", earlier()),
                fact("ShortTermInvestments", "600", undated),
            ],
        ),
    )
    .expect_err("an undated filing is a stop");
    assert_eq!(admitted.accessions(), [Box::<str>::from(LATER)]);
}

/// Each date reads as one, so it is the disagreement that stops the run.
#[test]
fn a_filing_whose_facts_state_two_dates_of_filed_is_a_failure_naming_the_filing() {
    let registry = read(&committed());
    let stated_with = |other_filed: &str| {
        history(
            &registry,
            &filer(
                UNASSIGNED,
                vec![
                    fact("Assets", "900", earlier()),
                    fact("Assets", "800", later()),
                    fact("Liabilities", "300", (LATER, "10-Q", other_filed)),
                ],
            ),
        )
    };

    assert!(stated_with(LATER_FILED).is_ok(), "the premise");
    let stopped = stated_with("2031-08-02").expect_err("two dates of filed are a stop");
    assert_eq!(stopped.accessions(), [Box::<str>::from(LATER)]);
}

/// Holds total assets at the instant to a tie of the two same-day filings.
#[track_caller]
fn assets_tie(history: &History) {
    let resolution = row(history, &at(AT)).of(Concept::TotalAssets);
    let Resolution::Unknown { attempted } = resolution else {
        panic!("{resolution:?}");
    };
    let tie = attempted.tie().expect("the two same-day filings tie");
    let tied: Vec<&str> = tie.accessions().iter().map(|held| &**held).collect();
    assert_eq!(tied, [SAME_DAY, LATER]);
    assert_eq!(accessions(resolution), [SAME_DAY, LATER]);
}

/// Each filing's second fact is its alone, so it settles whatever the forms are
/// and admits the instant where total assets tie.
#[test]
fn a_filing_whose_facts_state_two_forms_neither_amends_nor_is_amended_at_a_tie() {
    let registry = read(&committed());
    let stated_with = |originals_other: &str, amendments_other: &str| {
        let facts = vec![
            fact("Assets", "900", (LATER, "10-Q", LATER_FILED)),
            fact("Liabilities", "300", (LATER, originals_other, LATER_FILED)),
            fact("Assets", "800", (SAME_DAY, "10-Q/A", LATER_FILED)),
            fact(
                "StockholdersEquity",
                "500",
                (SAME_DAY, amendments_other, LATER_FILED),
            ),
        ];
        run(&registry, &filer(UNASSIGNED, facts))
    };

    let premise = stated_with("10-Q", "10-Q/A");
    let resolution = row(&premise, &at(AT)).of(Concept::TotalAssets);
    let Resolution::Value {
        amount,
        set_by: SetBy::Read { filing, .. },
    } = resolution
    else {
        panic!("the premise: {resolution:?}");
    };
    assert_eq!((&**amount, &**filing), ("800", SAME_DAY), "the premise");

    assets_tie(&stated_with("10-Q", "10-K"));
    assets_tie(&stated_with("10-K", "10-Q/A"));
}

/// The periods cross as the characters the facts carried them.
#[test]
fn a_period_crosses_as_its_dates() {
    let registry = read(&committed());
    let history = run(&registry, &recorded_in(CASE));
    let carried: Vec<Period> = recorded_in(CASE)
        .facts
        .iter()
        .map(|fact| match &fact.period {
            fetch_normalize::Period::Instant { at: date } => at(date),
            fetch_normalize::Period::Duration { start, end } => between(start, end),
        })
        .collect();
    for row in history.periods() {
        assert!(carried.contains(row.period()), "{:?}", row.period());
    }
}

/// A year no merged fixture reaches, ending on [`AT`].
const YEAR_START: &str = "2029-07-01";

fn stated_in(unit: &str, tag: &str, value: &str, period: fetch_normalize::Period) -> Fact {
    Fact {
        unit: unit.into(),
        period,
        ..fact(tag, value, earlier())
    }
}

fn read_tags(resolution: &Resolution) -> &[SourceTag] {
    match resolution {
        Resolution::Value {
            set_by: SetBy::Read { source_tags, .. },
            ..
        } => source_tags,
        other => panic!("expected a read Value, got {other:?}"),
    }
}

#[test]
fn a_fact_under_a_currency_or_a_currency_per_share_gives_its_code_and_a_count_none() {
    let registry = read(&committed());
    let year = || duration(YEAR_START, AT);
    let history = run(
        &registry,
        &filer(
            FILER,
            vec![
                stated_in("CAD", "Assets", "900", instant(AT)),
                stated_in("CAD/shares", "EarningsPerShareDiluted", "1.25", year()),
                stated_in(
                    "shares",
                    "WeightedAverageNumberOfDilutedSharesOutstanding",
                    "4000",
                    year(),
                ),
            ],
        ),
    );

    assert_eq!(
        read_tags(row(&history, &at(AT)).of(Concept::TotalAssets)),
        [tag("us-gaap", "Assets", Some("CAD"))]
    );
    let year = row(&history, &between(YEAR_START, AT));
    assert_eq!(
        read_tags(year.of(Concept::EarningsPerShareDiluted)),
        [tag("us-gaap", "EarningsPerShareDiluted", Some("CAD"))]
    );
    assert_eq!(
        read_tags(year.of(Concept::DilutedSharesWeightedAverage)),
        [tag(
            "us-gaap",
            "WeightedAverageNumberOfDilutedSharesOutstanding",
            None
        )]
    );
}

#[test]
fn each_tag_of_a_value_read_from_several_facts_carries_its_own_facts_code() {
    let registry = read(&committed());
    let history = run(
        &registry,
        &filer(
            FILER,
            vec![
                stated_in("CAD", "LongTermDebtNoncurrent", "300", instant(AT)),
                stated_in("CAD", "FinanceLeaseLiabilityNoncurrent", "20", instant(AT)),
            ],
        ),
    );

    let resolution = row(&history, &at(AT)).of(Concept::LongTermDebt);
    let Resolution::Value { amount, .. } = resolution else {
        panic!("{resolution:?}");
    };
    assert_eq!(&**amount, "320");
    assert_eq!(
        read_tags(resolution),
        [
            tag("us-gaap", "LongTermDebtNoncurrent", Some("CAD")),
            tag("us-gaap", "FinanceLeaseLiabilityNoncurrent", Some("CAD")),
        ]
    );
}

/// The merged fetch fixtures the normalize golden cases are recorded from.
fn golden_cases() -> Vec<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/normalize");
    let mut cases: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|why| panic!("{}: {why}", dir.display()))
        .map(|entry| {
            entry
                .expect("an entry of the fixtures can be read")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    cases.sort();
    assert!(!cases.is_empty(), "{}: holds no case", dir.display());
    cases
}

/// Over every recorded filer the golden cases read, a read figure measured in
/// currency carries, on each tag, a code that a fact of its filing under that
/// tag names, and a count carries none.
#[test]
fn every_read_figure_of_the_recorded_filers_carries_its_facts_code_and_a_count_none() {
    let registry = read(&committed());
    let (mut coded, mut counts) = (0, 0);
    for case in golden_cases() {
        let filer = recorded_in(&case);
        let history = run(&registry, &filer);
        for row in history.periods() {
            for (concept, resolution) in row.concepts() {
                let Resolution::Value {
                    set_by:
                        SetBy::Read {
                            source_tags,
                            filing,
                            ..
                        },
                    ..
                } = resolution
                else {
                    continue;
                };
                for source in source_tags {
                    if concept.definition().unit == Unit::Shares {
                        assert_eq!(source.currency, None, "{case} {concept:?} {source:?}");
                        counts += 1;
                        continue;
                    }
                    let code = source
                        .currency
                        .as_deref()
                        .unwrap_or_else(|| panic!("{case} {concept:?} {source:?}"));
                    let named = filer.facts.iter().any(|fact| {
                        fact.accession == *filing
                            && fact.taxonomy == source.taxonomy
                            && fact.tag == source.tag
                            && (&*fact.unit == code
                                || fact.unit.strip_suffix("/shares") == Some(code))
                    });
                    assert!(named, "{case} {concept:?} {source:?} in {filing}");
                    coded += 1;
                }
            }
        }
    }
    assert!(coded > 0 && counts > 0, "{coded} coded, {counts} counts");
}

/// `history::likeness`, over histories written by hand in the contract's types,
/// each naming registry versions that registries read here gave.
mod likened {
    use std::sync::OnceLock;

    use vfi_contracts::canonical_concepts::{
        Attempt, Attempted, Attempts, Concept, Declined, History, KeptBeside, Kind, Period,
        Resolution, Row, Rule, SetBy, Silence, SourceTag, Tie,
    };
    use vfi_normalize::history::{Likeness, history, likeness};
    use vfi_normalize::registry::Version;
    use vfi_normalize::rendering;
    use vfi_normalize::settling::named;

    use super::fixture::adding;
    use super::{
        AT, CASE, EARLIER, FILER, LATER, SAME_DAY, at, between, committed, overriding, planted,
        read, recorded_in,
    };

    /// The committed registry's version, and that of a copy with a comment
    /// added, which is a registry edit that reads no filer differently.
    fn versions() -> (Version, Version) {
        static HELD: OnceLock<(Version, Version)> = OnceLock::new();
        *HELD.get_or_init(|| {
            let root = planted("likeness-another-registry");
            overriding(&root, "\n# a comment, and nothing else\n");
            let versions = (read(&committed()).version(), read(&root).version());
            assert_ne!(versions.0, versions.1);
            versions
        })
    }

    /// Everything an invented history is made of but the versions it names, so
    /// that a case changes one thing.
    #[derive(Clone)]
    struct Made {
        filer: String,
        periods: Vec<Period>,
        amount: String,
        filing: String,
        tag: String,
        currency: String,
        rule: String,
        reason: String,
        /// Each candidate declined after the first, which is the rule.
        declined: Vec<String>,
        /// Each filing an `Unknown` was sought in.
        sought: Vec<String>,
        tied: bool,
        /// The kind gross profit is not applicable to, or none where it is
        /// unknown instead.
        excluded: Option<Kind>,
        /// Each figure kept beside the read one.
        beside: Vec<Beside>,
    }

    #[derive(Clone)]
    struct Beside {
        amount: String,
        tag: String,
        currency: String,
        rule: String,
    }

    fn beside() -> Beside {
        Beside {
            amount: "740".into(),
            tag: "SalesRevenueNet".into(),
            currency: "USD".into(),
            rule: "revenue|*|tag|element:us-gaap:SalesRevenueNet".into(),
        }
    }

    /// [`made`], with one figure kept beside the read one.
    fn made_beside() -> Made {
        Made {
            beside: vec![beside()],
            ..made()
        }
    }

    fn made() -> Made {
        Made {
            filer: FILER.into(),
            periods: vec![at(AT), between("2030-01-01", AT)],
            amount: "750".into(),
            filing: EARLIER.into(),
            tag: "Revenues".into(),
            currency: "USD".into(),
            rule: "revenue|*|tag|element:us-gaap:Revenues".into(),
            reason: "no fact answering the period asked for".into(),
            declined: vec!["income_tax_expense|*|tag|element:us-gaap:Taxes".into()],
            sought: vec![EARLIER.into(), LATER.into()],
            tied: false,
            excluded: Some(Kind::Bank),
            beside: Vec::new(),
        }
    }

    /// The version each place names, or none where the place is left out. A
    /// figure kept beside the read one is left out with it, and names the read
    /// figure's version where `beside` names none.
    #[derive(Clone, Copy, Default)]
    struct Under {
        read: Option<Version>,
        beside: Option<Version>,
        asserted: Option<Version>,
        silence: Option<Version>,
        candidate: Option<Version>,
        reason: Option<Version>,
    }

    fn all(version: Version) -> Under {
        Under {
            read: Some(version),
            beside: Some(version),
            asserted: Some(version),
            silence: Some(version),
            candidate: Some(version),
            reason: Some(version),
        }
    }

    fn invented(made: &Made, under: Under) -> History {
        let rows = made
            .periods
            .iter()
            .map(|period| {
                Row::at(
                    period.clone(),
                    std::array::from_fn(|at| state(made, under, Concept::ALL[at])),
                )
            })
            .collect();
        History::of(made.filer.as_str().into(), rows)
    }

    /// Revenue read, gross profit not applicable, operating income asserted,
    /// pretax income a silence zero and income tax unknown with the rule and
    /// each of `made.declined` declined in each filing, each place under the
    /// version `under` names there; every other concept, and a place that names
    /// none, unknown with nothing declined.
    fn state(made: &Made, under: Under, concept: Concept) -> Resolution {
        let pair = |version: Version, id: &str| Rule {
            registry: version.rendered().into(),
            id: id.into(),
        };
        let candidate = |id: &str| match under.candidate {
            Some(version) => named(version, id),
            None => id.to_owned(),
        };
        let value = |set_by| Resolution::Value {
            amount: made.amount.as_str().into(),
            set_by,
        };
        match (concept, under) {
            (Concept::Revenue, Under { read: Some(at), .. }) => value(SetBy::Read {
                source_tags: vec![SourceTag {
                    taxonomy: "us-gaap".into(),
                    tag: made.tag.as_str().into(),
                    currency: Some(made.currency.as_str().into()),
                }],
                filing: made.filing.as_str().into(),
                rule: pair(at, &made.rule),
                kept_beside: made
                    .beside
                    .iter()
                    .map(|kept| KeptBeside {
                        amount: kept.amount.as_str().into(),
                        source_tags: vec![SourceTag {
                            taxonomy: "us-gaap".into(),
                            tag: kept.tag.as_str().into(),
                            currency: Some(kept.currency.as_str().into()),
                        }],
                        rule: pair(under.beside.unwrap_or(at), &kept.rule),
                    })
                    .collect(),
            }),
            (Concept::GrossProfit, _) => match made.excluded {
                Some(kind) => Resolution::NotApplicable {
                    excluded: concept
                        .definition()
                        .applies_to
                        .excluding(kind)
                        .expect("gross profit applies to operating filers alone"),
                },
                None => unknown(made, Vec::new(), false),
            },
            (
                Concept::OperatingIncome,
                Under {
                    asserted: Some(at), ..
                },
            ) => value(SetBy::Asserted {
                rule: pair(at, "operating_income|asserted"),
                filing: made.filing.as_str().into(),
            }),
            (
                Concept::PretaxIncome,
                Under {
                    silence: Some(at), ..
                },
            ) => value(SetBy::Silence {
                reading: Silence::Zero,
                registry: at.rendered().into(),
            }),
            (Concept::IncomeTaxExpense, _) => {
                let first = Declined {
                    candidate: candidate(&made.rule).into(),
                    rule: made.reason.as_str().into(),
                };
                let rest = made.declined.iter().map(|id| Declined {
                    candidate: candidate(id).into(),
                    rule: match under.reason {
                        Some(version) => format!(
                            "undecided among survivors, which names the others: {}",
                            named(version, &made.rule)
                        ),
                        None => made.reason.clone(),
                    }
                    .into(),
                });
                unknown(
                    made,
                    std::iter::once(first).chain(rest).collect(),
                    made.tied,
                )
            }
            _ => unknown(made, Vec::new(), false),
        }
    }

    /// Unknown, with `declined` declined in each filing it was sought in, and
    /// those filings tied where `tied` says so.
    fn unknown(made: &Made, declined: Vec<Declined>, tied: bool) -> Resolution {
        let mut each = made.sought.iter().map(|accession| {
            Attempted::in_filing(
                accession.as_str().into(),
                Attempt::that_ran(declined.clone()),
            )
        });
        let first = each.next().expect("an Unknown is sought in a filing");
        let attempted = Attempts::in_filings(first, each.collect());
        Resolution::Unknown {
            attempted: match tied {
                true => attempted.undecided_by(Tie::between(
                    made.sought
                        .iter()
                        .map(|held| held.as_str().into())
                        .collect(),
                )),
                false => attempted,
            },
        }
    }

    /// Asserts `one` likened to `other` and `other` to `one`.
    fn both_ways(one: &History, other: &History, expected: Likeness) {
        assert_eq!(likeness(one, other), expected, "one against the other");
        assert_eq!(likeness(other, one), expected, "the other against the one");
    }

    /// `under` and the same places under the other version are
    /// `OtherRegistry`, and `under` against itself is `Equal`.
    fn set_aside(under: fn(Version) -> Under) {
        let (one, other) = versions();
        let history = invented(&made(), under(one));
        both_ways(&history, &history.clone(), Likeness::Equal);
        both_ways(
            &history,
            &invented(&made(), under(other)),
            Likeness::OtherRegistry,
        );
    }

    #[test]
    fn a_version_in_the_rule_of_a_read_figure_is_set_aside() {
        set_aside(|version| Under {
            read: Some(version),
            ..Under::default()
        });
    }

    #[test]
    fn a_version_in_the_rule_of_an_asserted_figure_is_set_aside() {
        set_aside(|version| Under {
            asserted: Some(version),
            ..Under::default()
        });
    }

    #[test]
    fn a_version_beside_a_silence_is_set_aside() {
        set_aside(|version| Under {
            silence: Some(version),
            ..Under::default()
        });
    }

    #[test]
    fn a_version_in_a_declined_candidate_is_set_aside() {
        set_aside(|version| Under {
            candidate: Some(version),
            ..Under::default()
        });
    }

    #[test]
    fn a_version_in_the_reason_a_candidate_was_declined_is_set_aside() {
        set_aside(|version| Under {
            reason: Some(version),
            ..Under::default()
        });
    }

    #[test]
    fn a_version_in_every_place_at_once_is_set_aside() {
        set_aside(all);
    }

    #[test]
    fn each_change_alone_is_unlike_under_the_same_version_and_under_another() {
        let (one, other) = versions();
        let changes: [(&str, fn(&mut Made)); 14] = [
            ("another amount", |made| made.amount = "751".into()),
            ("another filing", |made| made.filing = LATER.into()),
            ("another source tag", |made| {
                made.tag = "SalesRevenueNet".into()
            }),
            ("another currency on a source tag", |made| {
                made.currency = "CAD".into()
            }),
            ("another rule id", |made| {
                made.rule = "revenue|*|tag|element:us-gaap:SalesRevenueNet".into()
            }),
            ("a concept in another state", |made| made.excluded = None),
            ("another exclusion", |made| {
                made.excluded = Some(Kind::Insurer)
            }),
            ("a filing more among those sought", |made| {
                made.sought.push(SAME_DAY.into())
            }),
            ("a filing fewer among those sought", |made| {
                made.sought.pop();
            }),
            ("another accession among those sought", |made| {
                *made.sought.last_mut().expect("two filings") = SAME_DAY.into()
            }),
            ("a tie where there was none", |made| made.tied = true),
            // Each last in the order of the dates, where a comparison that
            // stopped at the shorter history would miss it.
            ("a period more", |made| made.periods.push(at("2031-06-30"))),
            ("a period fewer", |made| {
                made.periods.retain(|period| *period != at(AT));
            }),
            ("another filer", |made| made.filer = "0000000002".into()),
        ];

        let history = invented(&made(), all(one));
        for (change, applied) in changes {
            let mut changed = made();
            applied(&mut changed);
            for version in [one, other] {
                let likened = invented(&changed, all(version));
                assert_eq!(likeness(&history, &likened), Likeness::Unlike, "{change}");
                assert_eq!(likeness(&likened, &history), Likeness::Unlike, "{change}");
            }
        }
    }

    #[test]
    fn each_change_to_what_was_declined_is_unlike_under_one_version_and_other_registry_under_two() {
        let (one, other) = versions();
        let changes: [(&str, fn(&mut Made)); 4] = [
            ("another reason for a declined candidate", |made| {
                made.reason = "a stand-in dropped behind an exact reading".into()
            }),
            ("another declined candidate", |made| {
                made.declined[0] =
                    "income_tax_expense|*|tag|element:us-gaap:IncomeTaxExpenseBenefit".into()
            }),
            ("a declined candidate more", |made| {
                made.declined
                    .push("income_tax_expense|*|tag|element:us-gaap:IncomeTaxesPaid".into())
            }),
            ("a declined candidate fewer", |made| made.declined.clear()),
        ];

        let history = invented(&made(), all(one));
        for (change, applied) in changes {
            let mut changed = made();
            applied(&mut changed);
            for (version, expected) in [(one, Likeness::Unlike), (other, Likeness::OtherRegistry)] {
                let likened = invented(&changed, all(version));
                assert_eq!(likeness(&history, &likened), expected, "{change}");
                assert_eq!(likeness(&likened, &history), expected, "{change}");
            }
        }
    }

    #[test]
    fn a_version_in_the_rule_of_a_figure_kept_beside_is_set_aside() {
        let (one, other) = versions();
        let under = |version| Under {
            read: Some(version),
            beside: Some(version),
            ..Under::default()
        };
        let history = invented(&made_beside(), under(one));
        both_ways(&history, &history.clone(), Likeness::Equal);
        both_ways(
            &history,
            &invented(&made_beside(), under(other)),
            Likeness::OtherRegistry,
        );
        both_ways(
            &invented(&made_beside(), all(one)),
            &invented(&made_beside(), all(other)),
            Likeness::OtherRegistry,
        );
    }

    #[test]
    fn each_change_to_a_figure_kept_beside_is_unlike_under_the_same_version_and_under_another() {
        let (one, other) = versions();
        let changes: [(&str, fn(&mut Made)); 7] = [
            ("another amount kept beside", |made| {
                made.beside[0].amount = "741".into()
            }),
            ("another source tag kept beside", |made| {
                made.beside[0].tag = "Revenue".into()
            }),
            ("another currency on a source tag kept beside", |made| {
                made.beside[0].currency = "CAD".into()
            }),
            ("another rule id kept beside", |made| {
                made.beside[0].rule = "revenue|*|tag|element:us-gaap:Revenue".into()
            }),
            ("a figure more kept beside", |made| {
                made.beside.push(Beside {
                    amount: "730".into(),
                    ..beside()
                })
            }),
            ("no figure kept beside", |made| made.beside.clear()),
            ("the amount kept beside where it was the value's", |made| {
                made.beside[0].amount = made.amount.clone()
            }),
        ];

        let history = invented(&made_beside(), all(one));
        for (change, applied) in changes {
            let mut changed = made_beside();
            applied(&mut changed);
            for version in [one, other] {
                let likened = invented(&changed, all(version));
                assert_eq!(likeness(&history, &likened), Likeness::Unlike, "{change}");
                assert_eq!(likeness(&likened, &history), Likeness::Unlike, "{change}");
            }
        }
    }

    /// A history naming one version everywhere but in the rule of a figure
    /// kept beside, which names the other.
    #[test]
    fn a_version_in_the_rule_of_a_figure_kept_beside_counts() {
        let (one, other) = versions();
        let twice = invented(
            &made_beside(),
            Under {
                beside: Some(other),
                ..all(one)
            },
        );
        both_ways(&twice, &twice.clone(), Likeness::Equal);
        for version in [one, other] {
            both_ways(
                &twice,
                &invented(&made_beside(), all(version)),
                Likeness::Unlike,
            );
        }
    }

    /// A history naming one version everywhere but in one half of a declined
    /// pair, which names the other.
    #[test]
    fn a_version_in_a_declined_pair_counts_though_the_pair_is_set_aside() {
        let (one, other) = versions();
        let in_candidate = Under {
            candidate: Some(other),
            ..all(one)
        };
        let in_reason = Under {
            reason: Some(other),
            ..all(one)
        };
        for under in [in_candidate, in_reason] {
            let twice = invented(&made(), under);
            for version in [one, other] {
                both_ways(&twice, &invented(&made(), all(version)), Likeness::Unlike);
            }
        }
    }

    /// Where either history names no version, nothing shows two registries.
    #[test]
    fn where_a_history_names_no_version_what_was_declined_counts() {
        let (one, _) = versions();
        let none = invented(&made(), Under::default());
        let mut changed = made();
        changed.reason = "a stand-in dropped behind an exact reading".into();

        both_ways(
            &none,
            &invented(&changed, Under::default()),
            Likeness::Unlike,
        );
        both_ways(
            &none,
            &invented(
                &changed,
                Under {
                    candidate: Some(one),
                    ..Under::default()
                },
            ),
            Likeness::Unlike,
        );
    }

    /// The rows of `history` in the reverse of the order it holds them.
    fn reversed(history: &History) -> History {
        let mut rows = history.periods().to_vec();
        rows.reverse();
        History::of(history.filer().into(), rows)
    }

    #[test]
    fn the_same_rows_in_another_order_are_equal_under_one_version_and_other_registry_under_two() {
        let (one, other) = versions();
        let history = invented(&made(), all(one));
        let reordered = reversed(&history);
        assert_ne!(history, reordered);

        both_ways(&history, &reordered, Likeness::Equal);
        both_ways(
            &invented(&made(), all(other)),
            &reordered,
            Likeness::OtherRegistry,
        );
    }

    #[test]
    fn a_history_naming_two_versions_is_never_other_registry() {
        let (one, other) = versions();
        let named_twice = |first: Version, second: Version| {
            let mut under = all(first);
            under.silence = Some(second);
            invented(&made(), under)
        };
        let twice = named_twice(one, other);

        both_ways(&twice, &twice.clone(), Likeness::Equal);
        for likened in [
            invented(&made(), all(one)),
            invented(&made(), all(other)),
            named_twice(other, one),
        ] {
            both_ways(&twice, &likened, Likeness::Unlike);
        }
    }

    #[test]
    fn a_declined_pair_naming_two_versions_is_never_other_registry() {
        let (one, other) = versions();
        let named_twice = |first: Version, second: Version| {
            invented(
                &made(),
                Under {
                    candidate: Some(first),
                    reason: Some(second),
                    ..Under::default()
                },
            )
        };
        let twice = named_twice(one, other);

        both_ways(&twice, &twice.clone(), Likeness::Equal);
        for likened in [
            named_twice(one, one),
            named_twice(other, other),
            named_twice(other, one),
        ] {
            both_ways(&twice, &likened, Likeness::Unlike);
        }
    }

    #[test]
    fn two_histories_of_one_filer_with_no_period_are_equal() {
        let mut empty = made();
        empty.periods.clear();
        let (one, other) = versions();
        both_ways(
            &invented(&empty, all(one)),
            &invented(&empty, all(other)),
            Likeness::Equal,
        );
    }

    /// A reason holding its history's version's characters where no version
    /// stands: at its end with nothing after them, and inside a longer word
    /// with the pair's separator after it.
    #[test]
    fn a_versions_characters_where_no_version_stands_are_compared_as_they_are() {
        let (one, other) = versions();
        let spelled: [fn(Version) -> String; 2] = [
            |version| format!("an operand with no fact answering it: us-gaap:{version}"),
            |version| format!("an operand with no fact answering it: x{version}|revenue"),
        ];
        for text in spelled {
            let under = |version: Version| {
                let mut made = made();
                made.reason = text(version);
                invented(&made, all(version))
            };
            let mut elsewhere = made();
            elsewhere.reason = text(other);
            both_ways(
                &under(one),
                &invented(&elsewhere, all(one)),
                Likeness::Unlike,
            );

            let mut alike = made();
            alike.reason = text(one);
            both_ways(
                &under(one),
                &invented(&alike, all(other)),
                Likeness::OtherRegistry,
            );
        }
    }

    #[test]
    fn histories_rendered_the_same_whose_currencies_differ_are_unlike() {
        let (one, _) = versions();
        let mut canadian = made();
        canadian.currency = "CAD".into();
        let (dollars, loonies) = (invented(&made(), all(one)), invented(&canadian, all(one)));

        let (mut written, mut also) = (String::new(), String::new());
        rendering::history(&dollars, one, &mut written);
        rendering::history(&loonies, one, &mut also);
        assert_eq!(written, also);

        both_ways(&dollars, &loonies, Likeness::Unlike);
    }

    #[test]
    fn a_recorded_filer_read_under_a_registry_edited_elsewhere_is_other_registry() {
        let root = planted("likeness-a-recorded-filer");
        overriding(&root, "\n# a comment, and nothing else\n");
        let filer = recorded_in(CASE);
        let run = |registry| history(&read(registry), &filer).unwrap_or_else(|why| panic!("{why}"));
        let (committed, edited) = (run(&committed()), run(&root));
        assert!(!committed.periods().is_empty());

        both_ways(&committed, &committed.clone(), Likeness::Equal);
        both_ways(&committed, &edited, Likeness::OtherRegistry);
    }

    #[test]
    fn a_recorded_filer_read_under_a_general_mapping_with_an_entry_more_is_other_registry() {
        const NEVER_REPORTED: &str = "InventoryNobodyReports";
        let root = planted("likeness-an-entry-more");
        adding(
            &root,
            "inventory",
            &format!(
                "\n[[entry]]\nform = \"tag\"\nreading = \"exact\"\noperands = [\n  \
                 {{ taxonomy = \"us-gaap\", tag = \"{NEVER_REPORTED}\" }},\n]\n"
            ),
        );
        let filer = recorded_in(CASE);
        assert!(filer.facts.iter().all(|fact| &*fact.tag != NEVER_REPORTED));
        let run = |registry| history(&read(registry), &filer).unwrap_or_else(|why| panic!("{why}"));
        let (committed, edited) = (run(&committed()), run(&root));

        let declining = |history: &History| {
            history
                .periods()
                .iter()
                .flat_map(Row::concepts)
                .filter_map(|(_, resolution)| match resolution {
                    Resolution::Unknown { attempted } => Some(attempted),
                    _ => None,
                })
                .flat_map(|attempted| attempted.in_each_filing())
                .flat_map(|filing| filing.attempt().declined())
                .any(|declined| declined.candidate.contains(NEVER_REPORTED))
        };
        assert!(!declining(&committed) && declining(&edited));

        both_ways(&committed, &edited, Likeness::OtherRegistry);
    }
}

// Every filer, accession, date and figure from here down is invented. The three
// cases are those `docs/adr/which-filings-may-set-a-value.md` tables under "What
// stands under the proposal, over invented facts".

const PRETAX: &str =
    "IncomeLossFromContinuingOperationsBeforeIncomeTaxesExtraordinaryItemsNoncontrollingInterest";

const YEARS: [&str; 3] = ["2023", "2024", "2025"];

/// The suffixes the record gives the 10-K and the 10-K/A.
const ANNUAL_REPORT: &str = "-26-000010";
const AMENDMENT: &str = "-26-000030";

const LOSSES: [&str; 3] = ["-700000", "-900000", "-1200000"];
const SIGN_TURNED: [&str; 3] = ["700000", "900000", "1200000"];

#[derive(Clone, Copy)]
struct Invented<'a> {
    accession: &'a str,
    form: &'a str,
    filed: &'a str,
    report_period_end: &'a str,
}

impl Invented<'_> {
    fn states(self, tag: &str, value: &str, period: fetch_normalize::Period) -> Fact {
        Fact {
            period,
            report_period_end: self.report_period_end.into(),
            ..fact(tag, value, (self.accession, self.form, self.filed))
        }
    }

    /// `tag` at each of the three years, in their order.
    fn over_the_years(self, tag: &str, values: [&str; 3]) -> Vec<Fact> {
        YEARS
            .iter()
            .zip(values)
            .map(|(year, value)| self.states(tag, value, calendar(year)))
            .collect()
    }
}

fn calendar(year: &str) -> fetch_normalize::Period {
    duration(&format!("{year}-01-01"), &format!("{year}-12-31"))
}

/// The facts the record gives each case: a 10-K stating three years of net
/// income, pretax income and tax, and a DEF 14A filed later stating net income
/// for the same three.
fn a_case(cik: &str, annual: [&str; 3], proxy: [&str; 3]) -> Vec<Fact> {
    let annual_report = Invented {
        accession: &format!("{cik}{ANNUAL_REPORT}"),
        form: "10-K",
        filed: "2026-03-02",
        report_period_end: "2025-12-31",
    };
    let proxy_statement = Invented {
        accession: &format!("{cik}-26-000020"),
        form: "DEF 14A",
        filed: "2026-04-20",
        report_period_end: "2026-06-10",
    };
    [
        annual_report.over_the_years("NetIncomeLoss", annual),
        annual_report.over_the_years(PRETAX, ["-690000", "-880000", "-1180000"]),
        annual_report.over_the_years("IncomeTaxExpenseBenefit", ["10000", "20000", "20000"]),
        proxy_statement.over_the_years("NetIncomeLoss", proxy),
    ]
    .concat()
}

/// Holds `net_income` at each year to the figure and the filing suffix given,
/// and pretax income and tax to the 10-K's.
fn nets(cik: &str, facts: Vec<Fact>, expected: [(&str, &str); 3]) {
    let history = run(&read(&committed()), &filer(cik, facts));
    assert_eq!(history.periods().len(), YEARS.len());

    let came_to = |concept: Concept| -> Vec<(String, String)> {
        YEARS
            .iter()
            .map(|year| {
                let period = between(&format!("{year}-01-01"), &format!("{year}-12-31"));
                match row(&history, &period).of(concept) {
                    Resolution::Value {
                        amount,
                        set_by: SetBy::Read { filing, .. },
                    } => (amount.to_string(), filing.to_string()),
                    other => panic!("{concept:?} over {year}: {other:?}"),
                }
            })
            .collect()
    };
    let stated = |figures: [(&str, &str); 3]| -> Vec<(String, String)> {
        figures
            .iter()
            .map(|(amount, suffix)| (amount.to_string(), format!("{cik}{suffix}")))
            .collect()
    };
    let annual = |figures: [&'static str; 3]| stated(figures.map(|held| (held, ANNUAL_REPORT)));

    assert_eq!(came_to(Concept::NetIncome), stated(expected));
    assert_eq!(
        came_to(Concept::PretaxIncome),
        annual(["-690000", "-880000", "-1180000"])
    );
    assert_eq!(
        came_to(Concept::IncomeTaxExpense),
        annual(["10000", "20000", "20000"])
    );
}

#[test]
fn case_a_a_later_def_14a_with_the_sign_turned_sets_no_year() {
    let cik = "9999999901";
    nets(
        cik,
        a_case(cik, LOSSES, SIGN_TURNED),
        [
            ("-700000", ANNUAL_REPORT),
            ("-900000", ANNUAL_REPORT),
            ("-1200000", ANNUAL_REPORT),
        ],
    );
}

#[test]
fn case_b_a_later_def_14a_a_thousand_times_out_sets_no_year() {
    let cik = "9999999902";
    nets(
        cik,
        a_case(
            cik,
            ["-700000", "-900000", "-850000"],
            ["-700000", "-900000", "-850000000"],
        ),
        [
            ("-700000", ANNUAL_REPORT),
            ("-900000", ANNUAL_REPORT),
            ("-850000", ANNUAL_REPORT),
        ],
    );
}

#[test]
fn case_c_a_later_amendment_of_a_listed_form_sets_the_year_it_states() {
    let cik = "9999999903";
    let mut facts = a_case(cik, LOSSES, SIGN_TURNED);
    facts.push(
        Invented {
            accession: &format!("{cik}{AMENDMENT}"),
            form: "10-K/A",
            filed: "2026-06-15",
            report_period_end: "2025-12-31",
        }
        .states("NetIncomeLoss", "-1150000", calendar("2025")),
    );
    nets(
        cik,
        facts,
        [
            ("-700000", ANNUAL_REPORT),
            ("-900000", ANNUAL_REPORT),
            ("-1150000", AMENDMENT),
        ],
    );
}

/// Two forms the registry does not list.
const UNLISTED: [&str; 2] = ["DEF 14A", "PRER14A"];

/// The later filing, on `form`, whose own period of report ends on [`AT`].
fn later_on(form: &str) -> Invented<'_> {
    Invented {
        accession: LATER,
        form,
        filed: LATER_FILED,
        report_period_end: AT,
    }
}

#[test]
fn a_period_only_a_fact_on_an_unlisted_form_dates_is_not_the_filers() {
    let registry = read(&committed());
    for form in UNLISTED {
        let only = later_on(form).states("NetIncomeLoss", "700", duration(YEAR_START, AT));
        let beside = vec![fact("Assets", "900", earlier()), only.clone()];

        for cik in [FILER, UNASSIGNED] {
            let history = run(&registry, &filer(cik, beside.clone()));
            let periods: Vec<&Period> = history.periods().iter().map(Row::period).collect();
            assert_eq!(periods, [&at(AT)], "{form} {cik}");

            let alone = run(&registry, &filer(cik, vec![only.clone()]));
            assert!(alone.periods().is_empty(), "{form} {cik}");
        }
    }
}

/// This holds the order `history` returns today and makes no rule of it:
/// `periods::periods` says the order carries no meaning, and no reader may lean
/// on it.
#[test]
fn the_rows_come_in_the_order_any_fact_first_carries_their_periods_one_on_an_unlisted_form_too() {
    let registry = read(&committed());
    let listed = later_on("10-K");
    for form in UNLISTED {
        let unlisted = Invented {
            accession: EARLIER,
            ..later_on(form)
        };
        let history = run(
            &registry,
            &filer(
                UNASSIGNED,
                vec![
                    unlisted.states("NetIncomeLoss", "600", duration(YEAR_START, AT)),
                    listed.states("Assets", "900", instant(AT)),
                    listed.states("NetIncomeLoss", "700", duration(YEAR_START, AT)),
                ],
            ),
        );
        let periods: Vec<&Period> = history.periods().iter().map(Row::period).collect();
        assert_eq!(periods, [&between(YEAR_START, AT), &at(AT)], "{form}");
    }
}

/// The later filing's own period of report ends on the instant and it states a
/// fact there, which admits the cover-page count where its form is listed.
#[test]
fn a_fact_on_an_unlisted_form_at_an_instant_does_not_admit_the_cover_page_entry() {
    let registry = read(&committed());
    let shares = |form: &str| {
        let filing = later_on(form);
        let count = Fact {
            taxonomy: "dei".into(),
            unit: "shares".into(),
            ..filing.states(
                "EntityCommonStockSharesOutstanding",
                "4000",
                instant("2031-07-15"),
            )
        };
        let facts = vec![
            fact("Assets", "900", earlier()),
            filing.states("Assets", "900", instant(AT)),
            count,
        ];
        let history = run(&registry, &filer(FILER, facts));
        row(&history, &at(AT))
            .of(Concept::SharesOutstanding)
            .clone()
    };

    let Resolution::Value { amount, .. } = shares("10-K") else {
        panic!("the premise: a listed filing admits the entry");
    };
    assert_eq!(&*amount, "4000");
    for form in UNLISTED {
        assert_eq!(accessions(&shares(form)), [EARLIER], "{form}");
    }
}

/// `filing`'s cover-page count of 4000 shares, dated after its period of report.
fn cover_page_count(filing: Invented) -> Fact {
    Fact {
        taxonomy: "dei".into(),
        unit: "shares".into(),
        ..filing.states(
            "EntityCommonStockSharesOutstanding",
            "4000",
            instant("2031-07-15"),
        )
    }
}

/// The one fact that disagrees is stated for another period than the instant,
/// and stands after facts that agree.
#[test]
fn a_filing_whose_facts_state_two_ends_of_its_period_of_report_admits_no_cover_page_count() {
    let registry = read(&committed());
    let shares = |other_end: &str| {
        let filing = later_on("10-K");
        let other = Invented {
            report_period_end: other_end,
            ..filing
        };
        let facts = vec![
            filing.states("Assets", "900", instant(AT)),
            cover_page_count(filing),
            other.states("NetIncomeLoss", "700", duration(YEAR_START, AT)),
        ];
        let history = run(&registry, &filer(UNASSIGNED, facts));
        row(&history, &at(AT))
            .of(Concept::SharesOutstanding)
            .clone()
    };

    let Resolution::Value { amount, .. } = shares(AT) else {
        panic!("the premise: a filing stating one end admits the entry");
    };
    assert_eq!(&*amount, "4000");

    let resolution = shares("2030-09-30");
    assert_eq!(accessions(&resolution), [LATER]);
    let named = |id: &str| {
        settling::named(
            registry.version(),
            &format!("shares_outstanding|*|tag|element:{id}"),
        )
    };
    let no_fact = "no fact answering the period asked for";
    assert_eq!(
        declined(attempts(&resolution)[0]),
        [
            (&*named("dei:EntityCommonStockSharesOutstanding"), no_fact),
            (&*named("us-gaap:CommonStockSharesOutstanding"), no_fact),
        ]
    );
}

/// The later filing answers the instant with an element no rule reads, so the
/// earlier filing's count is all that admits it.
#[test]
fn a_period_an_earlier_filings_own_count_admits_stands_though_a_later_cover_page_count_sets_it() {
    let registry = read(&committed());
    let own_count = Fact {
        unit: "shares".into(),
        ..fact("CommonStockSharesOutstanding", "3900", earlier())
    };
    let filing = later_on("10-K");
    let covered = vec![
        filing.states("ElementNoRuleReads", "900", instant(AT)),
        cover_page_count(filing),
    ];
    let without = run(&registry, &filer(UNASSIGNED, covered.clone()));
    assert!(without.periods().is_empty(), "the premise");

    let history = run(
        &registry,
        &filer(UNASSIGNED, [vec![own_count], covered].concat()),
    );
    let periods: Vec<&Period> = history.periods().iter().map(Row::period).collect();
    assert_eq!(periods, [&at(AT)]);

    let resolution = row(&history, &at(AT)).of(Concept::SharesOutstanding);
    let Resolution::Value {
        amount,
        set_by: SetBy::Read { filing, .. },
    } = resolution
    else {
        panic!("{resolution:?}");
    };
    assert_eq!((&**amount, &**filing), ("4000", LATER));
    assert_eq!(
        read_tags(resolution),
        [tag("dei", "EntityCommonStockSharesOutstanding", None)]
    );
}

#[test]
fn an_unreadable_filed_on_an_unlisted_form_does_not_stop_the_filer() {
    let registry = read(&committed());
    let run_under = |form: &str| {
        let undated = (LATER, form, "2031-13-01");
        history(
            &registry,
            &filer(
                FILER,
                vec![
                    fact("Assets", "900", earlier()),
                    fact("Assets", "800", undated),
                ],
            ),
        )
    };

    assert!(run_under("10-K").is_err(), "the premise");
    for form in UNLISTED {
        let history = run_under(form).unwrap_or_else(|why| panic!("{form}: {why}"));
        let resolution = row(&history, &at(AT)).of(Concept::TotalAssets);
        let Resolution::Value {
            amount,
            set_by: SetBy::Read { filing, .. },
        } = resolution
        else {
            panic!("{form}: {resolution:?}");
        };
        assert_eq!((&**amount, &**filing), ("900", EARLIER), "{form}");
    }
}

#[test]
fn a_silence_zero_is_supplied_where_only_an_unlisted_filing_reached_the_concept() {
    let registry = read(&committed());
    let year = || duration(YEAR_START, AT);
    let zero = |reading| Resolution::Value {
        amount: "0".into(),
        set_by: SetBy::Silence {
            reading,
            registry: registry.version().rendered().into(),
        },
    };

    for form in UNLISTED {
        let filing = later_on(form);
        let history = run(
            &registry,
            &filer(
                FILER,
                vec![
                    fact("Assets", "900", earlier()),
                    stated_in("USD", "NetIncomeLoss", "700", year()),
                    filing.states("ShortTermInvestments", "500", instant(AT)),
                    filing.states("PaymentsOfDividends", "1000", year()),
                ],
            ),
        );

        assert_eq!(
            row(&history, &at(AT)).of(Concept::ShortTermInvestments),
            &zero(Silence::Zero),
            "{form}"
        );
        let over = row(&history, &between(YEAR_START, AT));
        for concept in [Concept::DividendsPaid, Concept::DividendsDeclaredPerShare] {
            assert_eq!(over.of(concept), &zero(Silence::Conditional), "{form}");
        }
    }
}

// The six cases of `docs/adr/whether-10-qt-may-answer-a-period.md`, over its
// invented filer, each held to the column "under the proposal". The record gives
// no figure for the year before's net income or for the current balances, so
// those are this file's.

const CHANGED_YEAR_END: &str = "9999999904";

const LAST_ANNUAL: &str = "-25-000010";
const TRANSITION: &str = "-26-000020";
const TRANSITION_AMENDED: &str = "-26-000030";
const NEXT_ANNUAL: &str = "-27-000040";
const ANNUAL_AMENDED: &str = "-26-000050";

const YEAR_BEFORE_END: &str = "2024-08-31";
const LAST_YEAR_END: &str = "2025-08-31";
const TRANSITION_END: &str = "2025-12-31";

const LAST_YEAR: (&str, &str) = ("2024-09-01", LAST_YEAR_END);
const TRANSITION_PERIOD: (&str, &str) = ("2025-09-01", TRANSITION_END);
const SAME_MONTHS_BEFORE: (&str, &str) = ("2024-09-01", "2024-12-31");

/// What a filing suffixed `suffix` states: net income over each span, and at
/// each instant assets and, where given, liabilities. It states the current
/// balances wherever it states assets.
fn filing_of(
    (suffix, form, filed, report_period_end): (&str, &str, &str, &str),
    incomes: &[((&str, &str), &str)],
    balances: &[(&str, &str, Option<&str>)],
) -> Vec<Fact> {
    let accession = format!("{CHANGED_YEAR_END}{suffix}");
    let filing = Invented {
        accession: &accession,
        form,
        filed,
        report_period_end,
    };
    let mut facts = Vec::new();
    for ((start, end), value) in incomes {
        facts.push(filing.states("NetIncomeLoss", value, duration(start, end)));
    }
    for (date, assets, liabilities) in balances {
        facts.push(filing.states("Assets", assets, instant(date)));
        facts.push(filing.states("AssetsCurrent", "1500000", instant(date)));
        facts.push(filing.states("LiabilitiesCurrent", "800000", instant(date)));
        if let Some(liabilities) = liabilities {
            facts.push(filing.states("Liabilities", liabilities, instant(date)));
        }
    }
    facts
}

fn last_annual() -> Vec<Fact> {
    filing_of(
        (LAST_ANNUAL, "10-K", "2025-11-14", LAST_YEAR_END),
        &[
            (LAST_YEAR, "1000000"),
            (("2023-09-01", YEAR_BEFORE_END), "900000"),
        ],
        &[
            (LAST_YEAR_END, "5000000", Some("2000000")),
            (YEAR_BEFORE_END, "4000000", None),
        ],
    )
}

/// The 10-QT, stating `liabilities` at the last year's end and, beside the
/// transition period and the same months a year before, net income over `also`.
fn transition_report(liabilities: &str, also: &[((&str, &str), &str)]) -> Vec<Fact> {
    let mut incomes = vec![
        (TRANSITION_PERIOD, "300000"),
        (SAME_MONTHS_BEFORE, "250000"),
    ];
    incomes.extend_from_slice(also);
    filing_of(
        (TRANSITION, "10-QT", "2026-02-13", TRANSITION_END),
        &incomes,
        &[
            (TRANSITION_END, "5200000", Some("2100000")),
            (LAST_YEAR_END, "5000000", Some(liabilities)),
        ],
    )
}

fn history_of(filings: &[Vec<Fact>]) -> History {
    let registry = read(&committed());
    assert_eq!(registry.kind_of(CHANGED_YEAR_END), None);
    run(&registry, &filer(CHANGED_YEAR_END, filings.concat()))
}

/// Holds `concept` at `period` to the figure and the filing suffix given.
fn sets(history: &History, concept: Concept, period: &Period, amount: &str, suffix: &str) {
    match row(history, period).of(concept) {
        Resolution::Value {
            amount: held,
            set_by: SetBy::Read { filing, .. },
        } => assert_eq!(
            (&**held, &**filing),
            (amount, &*format!("{CHANGED_YEAR_END}{suffix}")),
            "{concept:?} {period:?}"
        ),
        other => panic!("{concept:?} {period:?}: {other:?}"),
    }
}

fn earns(history: &History, (start, end): (&str, &str), amount: &str, suffix: &str) {
    sets(
        history,
        Concept::NetIncome,
        &between(start, end),
        amount,
        suffix,
    );
}

#[test]
fn transition_case_a_a_10_qt_alone_answers_the_transition_period() {
    let history = history_of(&[last_annual(), transition_report("2000000", &[])]);

    earns(&history, TRANSITION_PERIOD, "300000", TRANSITION);
    earns(&history, SAME_MONTHS_BEFORE, "250000", TRANSITION);
    earns(&history, LAST_YEAR, "1000000", LAST_ANNUAL);
    let assets = Concept::TotalAssets;
    sets(&history, assets, &at(TRANSITION_END), "5200000", TRANSITION);
    sets(&history, assets, &at(LAST_YEAR_END), "5000000", TRANSITION);
}

#[test]
fn transition_case_b_a_10_qt_restating_the_last_year_replaces_the_10_ks_figures() {
    let restated = transition_report("2500000", &[(LAST_YEAR, "950000")]);
    let history = history_of(&[last_annual(), restated]);

    earns(&history, LAST_YEAR, "950000", TRANSITION);
    sets(
        &history,
        Concept::TotalLiabilities,
        &at(LAST_YEAR_END),
        "2500000",
        TRANSITION,
    );
}

#[test]
fn transition_case_c_the_next_10_k_sets_what_it_states_and_the_10_qt_the_rest() {
    let next_annual = filing_of(
        (NEXT_ANNUAL, "10-K", "2027-02-26", "2026-12-31"),
        &[
            (("2026-01-01", "2026-12-31"), "1200000"),
            (TRANSITION_PERIOD, "310000"),
        ],
        &[("2026-12-31", "6000000", None)],
    );
    let history = history_of(&[
        last_annual(),
        transition_report("2000000", &[]),
        next_annual,
    ]);

    earns(&history, TRANSITION_PERIOD, "310000", NEXT_ANNUAL);
    sets(
        &history,
        Concept::TotalAssets,
        &at(TRANSITION_END),
        "5200000",
        TRANSITION,
    );
}

#[test]
fn transition_case_d_a_10_qt_a_sets_what_it_states_and_the_10_qt_the_rest() {
    let amendment = filing_of(
        (TRANSITION_AMENDED, "10-QT/A", "2026-03-20", TRANSITION_END),
        &[(TRANSITION_PERIOD, "305000")],
        &[],
    );
    let history = history_of(&[last_annual(), transition_report("2000000", &[]), amendment]);

    earns(&history, TRANSITION_PERIOD, "305000", TRANSITION_AMENDED);
    sets(
        &history,
        Concept::TotalAssets,
        &at(TRANSITION_END),
        "5200000",
        TRANSITION,
    );
}

#[test]
fn transition_case_e_a_second_year_the_10_qt_dates_stands_beside_the_first() {
    let second_year = ("2025-01-01", TRANSITION_END);
    let history = history_of(&[
        last_annual(),
        transition_report("2000000", &[(second_year, "1050000")]),
    ]);

    earns(&history, LAST_YEAR, "1000000", LAST_ANNUAL);
    earns(&history, second_year, "1050000", TRANSITION);
}

/// Every concept stated at the last year's end is stated by both filings and
/// ties, so by Rule 1 the instant is no period of the history, and the tie is
/// read from Rule 3's own answer.
#[test]
fn transition_case_f_a_10_qt_and_a_10_k_a_of_one_day_tie_and_set_nothing() {
    let amendment = filing_of(
        (ANNUAL_AMENDED, "10-K/A", "2026-02-13", LAST_YEAR_END),
        &[],
        &[(LAST_YEAR_END, "5000000", Some("2100000"))],
    );
    let filings = [last_annual(), transition_report("2500000", &[]), amendment];

    let registry = read(&committed());
    let facts = filings.concat();
    let both = [TRANSITION, ANNUAL_AMENDED].map(|suffix| format!("{CHANGED_YEAR_END}{suffix}"));
    for concept in [Concept::TotalAssets, Concept::TotalLiabilities] {
        let stood = stands(
            &registry,
            CHANGED_YEAR_END,
            None,
            concept,
            &instant(LAST_YEAR_END),
            &facts,
        );
        let Some(Stands::Unknown(unsettled)) = stood else {
            panic!("{concept:?}: {stood:?}");
        };
        let Some(Undecided::Tie(tied)) = unsettled.undecided() else {
            panic!("{concept:?}: {unsettled:?}");
        };
        assert_eq!(tied, &both, "{concept:?}");
    }

    let history = history_of(&filings);
    assert!(
        history
            .periods()
            .iter()
            .all(|row| row.period() != &at(LAST_YEAR_END))
    );
    earns(&history, LAST_YEAR, "1000000", LAST_ANNUAL);
}
