//! The years of a history, as
//! `docs/adr/what-each-view-shows-and-how-it-is-laid-out.md` words them under
//! "A trend", through what analyze offers a caller: which periods are named,
//! in what order, with which instant, and that a ranking and a metric stated
//! over a year find the same years. Every filer, filing, period and amount
//! here is invented.

use vfi_analyze::rank::read_at;
use vfi_analyze::{HeldYear, Settings, analyze, years};
use vfi_contracts::analyze_store::{HandOver, Outcome, Reason};
use vfi_contracts::canonical_concepts::{History, Period, Resolution, Row, Rule, SetBy};

/// A filer's number and a filing's that no filer holds.
const FILER: &str = "0000000000";
const FILING: &str = "0000000000-00-000000";

/// A metric stated over a year, which asks the year test before it reads.
const STATED_OVER_A_YEAR: &str = "dividend_streak";

/// Each `declined` condition under which a duration is no year.
const NO_YEAR: [&str; 4] = [
    "start_not_a_date",
    "end_not_a_date",
    "not_a_year",
    "overlaps_another_year",
];

fn duration(start: &str, end: &str) -> Period {
    Period::Duration {
        start: start.into(),
        end: end.into(),
    }
}

fn instant(at: &str) -> Period {
    Period::Instant { at: at.into() }
}

fn durations(dates: &[(&str, &str)]) -> Vec<Period> {
    dates
        .iter()
        .map(|(start, end)| duration(start, end))
        .collect()
}

/// Years as they are handed back: each beside the instant it closes at, in
/// order.
type Named = Vec<(Period, Period)>;

/// What is named among `periods`.
fn named(periods: &[Period]) -> Named {
    years(periods)
        .iter()
        .map(|held| (held.year().clone(), held.closes_at().clone()))
        .collect()
}

/// Each of `dates` as a year is to be named: the duration, and the instant at
/// its end.
fn each_named(dates: &[(&str, &str)]) -> Named {
    dates
        .iter()
        .map(|(start, end)| (duration(start, end), instant(end)))
        .collect()
}

const YEAR_2041: (&str, &str) = ("2041-01-01", "2041-12-31");
const YEAR_2042: (&str, &str) = ("2042-01-01", "2042-12-31");
const YEAR_2043: (&str, &str) = ("2043-01-01", "2043-12-31");
const YEAR_2044: (&str, &str) = ("2044-01-01", "2044-12-31");

#[test]
fn a_year_of_twelve_months_to_a_months_end_is_named_with_the_instant_at_its_end() {
    for (start, end) in [
        YEAR_2041,
        ("2042-07-01", "2043-06-30"),
        ("2043-03-01", "2044-02-29"),
        ("2044-03-01", "2045-02-28"),
    ] {
        assert_eq!(
            named(&[duration(start, end)]),
            [(duration(start, end), instant(end))],
            "{start} {end}"
        );
    }
}

const FIFTY_TWO_WEEKS: (&str, &str) = ("2041-02-03", "2042-02-01");
const FIFTY_THREE_WEEKS: (&str, &str) = ("2043-02-01", "2044-02-06");

#[test]
fn a_year_of_fifty_two_weeks_and_one_of_fifty_three_are_each_named() {
    assert_eq!(
        named(&durations(&[FIFTY_TWO_WEEKS])),
        each_named(&[FIFTY_TWO_WEEKS])
    );
    assert_eq!(
        named(&durations(&[FIFTY_THREE_WEEKS])),
        each_named(&[FIFTY_THREE_WEEKS])
    );
    assert_eq!(
        named(&durations(&[FIFTY_THREE_WEEKS, FIFTY_TWO_WEEKS])),
        each_named(&[FIFTY_TWO_WEEKS, FIFTY_THREE_WEEKS])
    );
}

const QUARTERS_OF_2042: [(&str, &str); 4] = [
    ("2042-01-01", "2042-03-31"),
    ("2042-04-01", "2042-06-30"),
    ("2042-07-01", "2042-09-30"),
    ("2042-10-01", "2042-12-31"),
];

#[test]
fn a_quarter_is_no_year() {
    for quarter in QUARTERS_OF_2042 {
        assert!(named(&durations(&[quarter])).is_empty(), "{quarter:?}");
    }
    assert!(named(&durations(&QUARTERS_OF_2042)).is_empty());
    let beside_a_year: Vec<Period> = durations(&QUARTERS_OF_2042)
        .into_iter()
        .chain(durations(&[YEAR_2041]))
        .collect();
    assert_eq!(named(&beside_a_year), each_named(&[YEAR_2041]));
}

/// Durations whose own length is no year: a day, a half, nine months, twelve
/// months that end no month, fifteen months, fifty-one weeks and fifty-four.
const NOT_A_YEAR_LONG: [(&str, &str); 7] = [
    ("2041-12-31", "2041-12-31"),
    ("2041-01-01", "2041-06-30"),
    ("2041-01-01", "2041-09-30"),
    ("2041-07-15", "2042-07-14"),
    ("2041-01-01", "2042-03-31"),
    ("2041-02-03", "2042-01-25"),
    ("2041-02-03", "2042-02-15"),
];

#[test]
fn a_duration_whose_own_length_is_not_a_year_is_none() {
    for part in NOT_A_YEAR_LONG {
        assert!(named(&durations(&[part])).is_empty(), "{part:?}");
    }
    assert!(named(&durations(&NOT_A_YEAR_LONG)).is_empty());
}

#[test]
fn a_duration_whose_start_or_end_is_no_date_is_none_and_strikes_no_year() {
    for (start, end) in [
        ("2041-1-01", "2041-12-31"),
        ("2041-01-01", "2041-12-1"),
        ("2041-01-01", "2041-02-30"),
        ("2041-01-01T00:00:00Z", "2041-12-31"),
        ("0000-01-01", "0000-12-31"),
        ("", ""),
    ] {
        assert!(
            named(&[duration(start, end)]).is_empty(),
            "{start:?} {end:?}"
        );
        assert_eq!(
            named(&[duration(start, end), duration(YEAR_2041.0, YEAR_2041.1)]),
            each_named(&[YEAR_2041]),
            "{start:?} {end:?}"
        );
    }
}

#[test]
fn an_instant_is_no_year_and_a_history_of_instants_alone_holds_none() {
    let instants = [
        instant("2041-12-31"),
        instant("2040-12-31"),
        instant("2042-12-31"),
    ];
    assert!(named(&instants).is_empty());
    let beside_a_year: Vec<Period> = instants
        .iter()
        .cloned()
        .chain(durations(&[YEAR_2041]))
        .collect();
    assert_eq!(named(&beside_a_year), each_named(&[YEAR_2041]));
}

#[test]
fn a_history_with_no_year_hands_back_none() {
    assert!(named(&[]).is_empty());
    assert!(named(&no_year()).is_empty());
}

#[test]
fn a_year_that_follows_a_year_is_named_after_it() {
    for handed in [[YEAR_2042, YEAR_2041], [YEAR_2041, YEAR_2042]] {
        assert_eq!(
            named(&durations(&handed)),
            each_named(&[YEAR_2041, YEAR_2042])
        );
    }
}

#[test]
fn two_years_that_share_a_day_are_neither_named() {
    for (other, shares) in [
        (("2041-05-01", "2042-04-30"), "eight months"),
        (("2041-12-31", "2042-12-29"), "its last day alone"),
        (("2040-01-04", "2041-01-01"), "its first day alone"),
        (("2041-01-02", "2041-12-31"), "every day but its first"),
        (("2041-01-01", "2042-01-06"), "every day"),
    ] {
        assert!(
            named(&durations(&[YEAR_2041, other])).is_empty(),
            "{shares}"
        );
        assert_eq!(
            named(&durations(&[YEAR_2043, other, YEAR_2041])),
            each_named(&[YEAR_2043]),
            "{shares}"
        );
    }
}

#[test]
fn a_year_beside_a_shorter_duration_that_shares_its_end_is_named_and_the_shorter_is_not() {
    let shorter = [
        ("2041-10-01", "2041-12-31"),
        ("2041-07-01", "2041-12-31"),
        ("2041-04-01", "2041-12-31"),
        ("2041-12-31", "2041-12-31"),
    ];
    for part in shorter {
        assert_eq!(
            named(&durations(&[part, YEAR_2041])),
            each_named(&[YEAR_2041]),
            "{part:?}"
        );
    }
    let beside_them_all: Vec<Period> = durations(&shorter)
        .into_iter()
        .chain(durations(&[YEAR_2041]))
        .collect();
    assert_eq!(named(&beside_them_all), each_named(&[YEAR_2041]));
}

#[test]
fn a_period_handed_twice_is_named_once() {
    let handed = [
        duration(YEAR_2042.0, YEAR_2042.1),
        duration(YEAR_2041.0, YEAR_2041.1),
        instant(YEAR_2041.1),
        duration(YEAR_2042.0, YEAR_2042.1),
        duration(QUARTERS_OF_2042[3].0, QUARTERS_OF_2042[3].1),
        duration(YEAR_2041.0, YEAR_2041.1),
        instant(YEAR_2041.1),
        duration(QUARTERS_OF_2042[3].0, QUARTERS_OF_2042[3].1),
        duration(YEAR_2041.0, YEAR_2041.1),
    ];
    assert_eq!(named(&handed), each_named(&[YEAR_2041, YEAR_2042]));
}

#[test]
fn the_instant_is_the_years_end_whether_or_not_the_periods_hold_it() {
    let year = duration("2042-07-01", "2043-06-30");
    for beside in [
        vec![],
        vec![instant("2043-06-30")],
        vec![instant("2042-06-30"), instant("2042-07-01")],
        vec![
            instant("2042-06-30"),
            instant("2043-06-30"),
            instant("2043-07-01"),
        ],
    ] {
        let periods: Vec<Period> = beside.iter().cloned().chain([year.clone()]).collect();
        let held: Vec<HeldYear> = years(&periods);
        assert_eq!(held.len(), 1, "{beside:?}");
        assert_eq!(*held[0].year(), year, "{beside:?}");
        assert_eq!(
            *held[0].closes_at(),
            Period::Instant {
                at: "2043-06-30".into()
            },
            "{beside:?}"
        );
    }
}

/// A filer that changed its fiscal year: years to the end of April, then
/// calendar years. The last year of the old and the first of the new share
/// four months, with the part of a year between them and balances at some
/// ends.
fn changed_its_fiscal_year() -> Vec<Period> {
    vec![
        duration(YEAR_2043.0, YEAR_2043.1),
        instant(YEAR_2043.1),
        duration("2040-05-01", "2041-04-30"),
        duration(YEAR_2042.0, YEAR_2042.1),
        duration("2041-05-01", "2042-04-30"),
        duration("2042-05-01", "2042-12-31"),
        duration("2039-05-01", "2040-04-30"),
        instant("2040-04-30"),
        duration("2043-10-01", "2043-12-31"),
        duration(YEAR_2044.0, YEAR_2044.1),
        duration("2044-01-01", "2044-03-31"),
    ]
}

const YEARS_OF_THE_CHANGE: [(&str, &str); 4] = [
    ("2039-05-01", "2040-04-30"),
    ("2040-05-01", "2041-04-30"),
    YEAR_2043,
    YEAR_2044,
];

/// A filer whose years are of weeks, three of fifty-two and one of
/// fifty-three, each following the last, with thirteen weeks of the latest.
fn years_of_weeks() -> Vec<Period> {
    vec![
        duration(FIFTY_THREE_WEEKS.0, FIFTY_THREE_WEEKS.1),
        duration(FIFTY_TWO_WEEKS.0, FIFTY_TWO_WEEKS.1),
        duration("2044-02-07", "2045-02-04"),
        instant("2045-02-04"),
        duration("2042-02-02", "2043-01-31"),
        duration("2044-02-07", "2044-05-07"),
    ]
}

const YEARS_OF_WEEKS: [(&str, &str); 4] = [
    FIFTY_TWO_WEEKS,
    ("2042-02-02", "2043-01-31"),
    FIFTY_THREE_WEEKS,
    ("2044-02-07", "2045-02-04"),
];

/// A filer that holds no year 2042, only its quarters, and two durations
/// whose dates are outside the grammar.
fn with_a_gap() -> Vec<Period> {
    durations(&[YEAR_2044, YEAR_2041])
        .into_iter()
        .chain(durations(&QUARTERS_OF_2042))
        .chain([
            duration("2045-1-01", "2045-12-31"),
            duration(YEAR_2043.0, YEAR_2043.1),
            duration("2045-01-01", "2045-12-1"),
        ])
        .collect()
}

const YEARS_AROUND_THE_GAP: [(&str, &str); 3] = [YEAR_2041, YEAR_2043, YEAR_2044];

/// A filer that holds quarters, a half and balances, and no year.
fn no_year() -> Vec<Period> {
    durations(&QUARTERS_OF_2042)
        .into_iter()
        .chain([
            instant("2042-12-31"),
            duration("2042-01-01", "2042-06-30"),
            instant("2041-12-31"),
        ])
        .collect()
}

/// Each history above, with the years it is to be handed back as.
fn histories() -> Vec<(Vec<Period>, Named)> {
    vec![
        (changed_its_fiscal_year(), each_named(&YEARS_OF_THE_CHANGE)),
        (years_of_weeks(), each_named(&YEARS_OF_WEEKS)),
        (with_a_gap(), each_named(&YEARS_AROUND_THE_GAP)),
        (no_year(), Vec::new()),
    ]
}

#[test]
fn a_year_the_history_lacks_is_not_made_up() {
    assert_eq!(named(&with_a_gap()), each_named(&YEARS_AROUND_THE_GAP));
    assert_eq!(
        named(&durations(&[YEAR_2044, YEAR_2041])),
        each_named(&[YEAR_2041, YEAR_2044])
    );
}

/// `periods` as handed, turned to start at each place in turn, and each of
/// those backwards.
fn orders(periods: &[Period]) -> Vec<Vec<Period>> {
    (0..periods.len())
        .flat_map(|first| {
            let turned: Vec<Period> = periods[first..]
                .iter()
                .chain(&periods[..first])
                .cloned()
                .collect();
            let backwards = turned.iter().rev().cloned().collect();
            [turned, backwards]
        })
        .collect()
}

#[test]
fn the_same_periods_in_another_order_give_the_same_years_earliest_first() {
    for (periods, expected) in histories() {
        let orders = orders(&periods);
        assert_eq!(orders.len(), periods.len() + periods.len());
        for handed in orders {
            assert_eq!(named(&handed), expected, "{handed:?}");
        }
    }
}

/// Dates a ranking might be made as of: before every year above, on a year's
/// end, the day before one and the day after, between years, inside the two
/// that overlap, and after them all.
const AS_OF: [&str; 24] = [
    "0001-01-01",
    "2039-04-30",
    "2040-04-29",
    "2040-04-30",
    "2040-05-01",
    "2041-04-30",
    "2041-12-30",
    "2041-12-31",
    "2042-01-31",
    "2042-02-01",
    "2042-04-30",
    "2042-12-30",
    "2042-12-31",
    "2043-01-31",
    "2043-06-15",
    "2043-12-31",
    "2044-01-01",
    "2044-02-05",
    "2044-02-06",
    "2044-12-30",
    "2044-12-31",
    "2045-02-04",
    "2045-12-31",
    "9999-12-31",
];

/// The end of a year, as its characters. Beside an as-of date above, both in
/// the grammar's fixed digits, the characters order as the days do.
fn end_of(held: &HeldYear) -> &str {
    match held.year() {
        Period::Duration { end, .. } => end,
        Period::Instant { at } => at,
    }
}

#[test]
fn a_ranking_reads_the_last_year_named_that_ends_on_or_before_its_date() {
    let (mut read, mut unread) = (0, 0);
    for (periods, _) in histories() {
        let held = years(&periods);
        for as_of in AS_OF {
            let last = held.iter().rev().find(|held| end_of(held) <= as_of);
            let expected: Vec<Period> = last
                .map(|held| vec![held.year().clone(), held.closes_at().clone()])
                .unwrap_or_default();
            assert_eq!(read_at(&periods, as_of), expected, "{as_of} {periods:?}");
            if expected.is_empty() {
                unread += 1;
            } else {
                read += 1;
            }
        }
    }
    assert!(read > 0 && unread > 0, "{read} {unread}");
    assert_eq!(read + unread, histories().len() * AS_OF.len());
}

/// A row at `period` where every concept states one.
fn row(period: Period) -> Row {
    Row::at(
        period,
        std::array::from_fn(|_| Resolution::Value {
            amount: "1".into(),
            set_by: SetBy::Asserted {
                rule: Rule {
                    registry: "1".into(),
                    id: "asserted".into(),
                },
                filing: FILING.into(),
            },
        }),
    )
}

fn handed_over(periods: &[Period]) -> HandOver {
    let rows = periods.iter().cloned().map(row).collect();
    analyze(History::of(FILER.into(), rows), None, &Settings::preset())
        .expect("no crossing is handed")
}

/// Whether `outcome` is an absence one of whose reasons is that the period is
/// no year.
fn declined_as_no_year(outcome: &Outcome) -> bool {
    match outcome {
        Outcome::Absent { reasons } => reasons.each().any(|reason| {
            NO_YEAR
                .iter()
                .any(|condition| *reason == Reason::declined((*condition).into()))
        }),
        Outcome::Value { .. } => false,
    }
}

#[test]
fn a_metric_stated_over_a_year_is_declined_as_no_year_at_each_duration_not_named_and_at_none_named()
{
    let (mut at_a_year, mut at_no_year) = (0, 0);
    for (periods, _) in histories() {
        let held = years(&periods);
        let hand_over = handed_over(&periods);
        let at_durations = hand_over
            .results()
            .iter()
            .filter(|results| matches!(results.period(), Period::Duration { .. }));
        for results in at_durations {
            let period = results.period();
            let is_named = held.iter().any(|held| held.year() == period);
            let stated = results
                .metrics()
                .iter()
                .find(|metric| *metric.name == *STATED_OVER_A_YEAR)
                .expect("the metric is stated at every duration");
            assert_eq!(
                declined_as_no_year(&stated.outcome),
                !is_named,
                "{period:?}"
            );
            if is_named {
                for metric in results.metrics() {
                    assert!(
                        !declined_as_no_year(&metric.outcome),
                        "{} {period:?}",
                        metric.name
                    );
                }
                at_a_year += 1;
            } else {
                at_no_year += 1;
            }
        }
    }
    let named: usize = histories().iter().map(|(_, named)| named.len()).sum();
    let all: usize = histories()
        .iter()
        .flat_map(|(periods, _)| periods)
        .filter(|period| matches!(period, Period::Duration { .. }))
        .count();
    assert_eq!((at_a_year, at_no_year), (named, all - named));
    assert!(at_a_year > 0 && at_no_year > 0);
}
