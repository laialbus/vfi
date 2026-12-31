//! A stand-in for the corpus a pass leaves behind: a store and a journal over
//! invented filers, written into a folder the caller names, for the tests of
//! the list and of a company to read. It reads no network, registry or kept
//! document, and it writes nothing but the three files below.
//!
//! Every filer, name, ticker, figure, close, setting, filing and date here is
//! invented. A filer's figures are made from the digits of its place in the
//! set, as characters, and from nothing a source published. This is the one
//! file of the crate that writes a figure, and no operation but the stand-in
//! reads it.
//!
//! The store is written through `vfi_store::Writes`. The journal is written
//! by fetch's own seed step, over a transport with no wire that answers with
//! an invented list of filers, since a record's source is fetch's to make.
//!
//! What each filer is, by its place:
//!
//! | Place | In the store | In the journal |
//! |---|---|---|
//! | 1 | Every figure of the year | Named, and a later record names nothing |
//! | 2 | A figure carrying both shapes of the note `stated_otherwise` | Named twice, the later name another |
//! | 3 | Every figure of the year | Named by the first pass alone |
//! | 4 | Every figure of the year | Never named |
//! | 5 | One quarter, and no year | Named |
//! | 6 | A year long past | Named |
//! | 7 | One figure absent, its input unknown | Named |
//! | 8 | A row at the year's end that does not hold one metric | Named |
//! | 9 | No row at the year's end | Named |
//! | 10 | A figure below zero where the ranking's table reads none | Named |
//! | 11 | Held under other premises | Named |
//! | 12 | A return on assets below zero | Named |
//! | 13 | A year before, and a later year that overlaps the year | Named |
//! | 17 | Every figure of the year and one that reads a price, priced at one valuation date | Named |
//! | 18 | The same, priced at an earlier valuation date | Named |
//! | 19 | Five years out of order, the third absent and the second's end not held: amounts below and above zero, read, asserted, set by silence, in no state a value is, and no number | Named |
//! | 20 | Three years in two currencies, and two more that overlap one another | Named |
//! | 21 | Never priced, and absent for each reason that needs no price asked | Named |
//! | 22 | Priced, with every absence a date can be answered by, and absent for the reasons a price answered can give | Named |
//! | 23 | Priced, with no split list and no currency stated, and absent for each | Named |
//! | 24 | Eighteen years, each with three quarters, and every concept and metric stated at each | Named |
//! | 25 | Began to pay a dividend: two years of zero set by silence, then three read in one currency | Named |
//! | 26 | Stopped paying one: three years read in one currency, then two of zero set by silence | Named |
//! | 27 | A dividend of zero read in one currency, then three years read in another | Named |
//! | 28 | Changed its currency: every amount read in one for two years, then in another for three, and every metric in a currency per share with a figure at each | Named |
//! | 29 | The same, but for those metrics absent at the first two years | Named |
//! | Any other | Every figure of the year | Named |

use std::fs;
use std::io;
use std::num::NonZeroU32;
use std::path::Path;
use std::time::SystemTime;

use pyo3::prelude::*;
use vfi_analyze::catalogue::{self, Shape};
use vfi_contracts::analyze_store::{
    CoveredRange, HandOver, Metric, Note, Notes, Outcome, Premises, Prices, Reason, Reasons,
    Results, Setting,
};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, Declined, History, KeptBeside, Kind, Measure, Period,
    Resolution, Row, Rule, SetBy, Silence, SourceTag, Tie, Unit,
};
use vfi_contracts::fetch_analyze::{
    self, Answer, CloseCurrency, Crossing, SplitFactor, Splits, Unstated,
};
use vfi_fetch::funnel::{Calendar, Sweep, seed};
use vfi_fetch::ledger::{
    self, Filer, FilerKey, FilerLedger, Journal, Pass, Record, Ruleset, Step, Verdict, When,
};
use vfi_fetch::{Cik, Cleared, Declaration, Egress, Pace, Response, SystemClock, Transport};
use vfi_jobs::Link;
use vfi_store::{LocalStore, Writes};

use crate::job::{self, Job, Refusal};
use crate::place;
use crate::plain::Plain;

const STORE: &str = "invented-store";
const JOURNAL: &str = "invented-journal";
const JOURNAL_CUT_SHORT: &str = "invented-journal-cut-short";

/// The most filers whose place is written in four digits.
const MOST: u32 = 9999;

const YEAR: (&str, &str) = ("2025-01-01", "2025-12-31");
/// A quarter after the year, which is no year a ranking reads.
const QUARTER: (&str, &str) = ("2026-07-01", "2026-09-30");
const LONG_PAST: (&str, &str) = ("2021-01-01", "2021-12-31");
const YEAR_BEFORE: (&str, &str) = ("2024-01-01", "2024-12-31");
/// A year that ends after the year and begins inside it.
const OVERLAPPING: (&str, &str) = ("2025-04-01", "2026-03-31");
/// The quarters a year's filings state apart, and the year itself.
const STATED_EACH_YEAR: [(&str, &str); 4] = [
    ("01-01", "03-31"),
    ("04-01", "06-30"),
    ("07-01", "09-30"),
    ("01-01", "12-31"),
];
const FILING: &str = "0009999999-26-000001";
const OTHER_FILING: &str = "0009999999-26-000002";
const WRITTEN: &str = "2026-12-01T09:00:00Z";
const VALUED: &str = "2026-12-01";
const VALUED_EARLIER: &str = "2026-11-02";
/// Where no source is: a name no host answers to.
const NO_SOURCE: &str = "https://prices.example.invalid/";

const RETURN_ON_ASSETS: &str = "return_on_assets";
const SIGNALS: &str = "piotroski_f_score";
const DEBT_TO_EQUITY: &str = "debt_to_equity";
const CURRENT_RATIO: &str = "current_ratio";
const NET_MARGIN: &str = "net_margin";
const PRICE_TO_SALES: &str = "price_to_sales";
const GROSS_MARGIN: &str = "gross_margin";
const OPERATING_MARGIN: &str = "operating_margin";
const ASSET_TURNOVER: &str = "asset_turnover";
const EARNINGS_BUYING_POINT: &str = "graham_earnings_buying_point";
const PRICE_TO_EARNINGS: &str = "price_to_earnings_per_share";

const END_OF_LINE: u8 = b'\n';

/// Starts the writing of an invented store and journal into `folder`, which
/// must be there, and hands back its job at once.
///
/// It writes `filers` filers, each as the table above has its place.
/// The job ends "done" with where each of three files stands, as text:
/// `store`; `journal`; and `journal_cut_short`, the same journal with the
/// start of one more record after it and no end of line, as a pass leaves
/// one while it appends. It ends "refused" where `folder`'s real place is
/// inside the repository, where a file is already there or where one cannot
/// be written, and writes over nothing.
#[pyfunction]
pub(crate) fn stand_in_corpus(folder: String, filers: u32) -> Job {
    Job::over(vfi_jobs::start(move |link| {
        written(Path::new(&folder), filers, &link)
    }))
}

fn written(folder: &Path, filers: u32, link: &Link) -> job::Answer {
    place::outside("folder", folder)?;
    if filers > MOST {
        return Err(Refusal::of(format!(
            "the stand-in invents {MOST} filers at most, and was asked for {filers}"
        )));
    }
    let [store, journal, cut_short] =
        [STORE, JOURNAL, JOURNAL_CUT_SHORT].map(|file| folder.join(file));
    for file in [&store, &journal, &cut_short] {
        if file.try_exists().map_err(Refusal::of)? {
            return Err(Refusal::of(format!(
                "something is already at {}",
                file.display()
            )));
        }
    }

    let invented: Vec<Invented> = (1..=filers).map(Invented::at).collect();

    let mut held = LocalStore::create(&store).map_err(Refusal::of)?;
    for filer in &invented {
        held.write(&filer.handover(), WRITTEN)
            .map_err(Refusal::of)?;
        link.reached(filer.place.into());
    }

    journal_written(&journal, &invented)?;
    let whole = fs::read(&journal).map_err(Refusal::of)?;
    fs::write(
        &cut_short,
        [whole.as_slice(), start_of_last(&whole)].concat(),
    )
    .map_err(Refusal::of)?;

    let text = |file: &Path| Plain::Text(file.to_string_lossy().into());
    Ok(vec![
        ("store", text(&store)),
        ("journal", text(&journal)),
        ("journal_cut_short", text(&cut_short)),
    ])
}

/// The start of the last record of `journal`, short of the whole of it.
fn start_of_last(journal: &[u8]) -> &[u8] {
    journal
        .strip_suffix(&[END_OF_LINE])
        .unwrap_or(journal)
        .rsplit(|byte| *byte == END_OF_LINE)
        .next()
        .and_then(|last| last.split(|byte| *byte == b',').next())
        .unwrap_or_default()
}

/// What a filer is made to be, by its place.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Role {
    Plain,
    Noted,
    NamedOnce,
    NeverNamed,
    NoYear,
    LongPast,
    Absent,
    MetricNotHeld,
    NoYearEnd,
    BelowZero,
    OtherPremises,
    Loss,
    Overlapping,
    Priced,
    PricedEarlier,
    EveryState,
    TwoCurrencies,
    AbsentUnpriced,
    AbsentPriced,
    AbsentUnlisted,
    Long,
    BeganToPay,
    StoppedPaying,
    ZeroInTheOther,
    ChangedCurrency,
    ValuedSinceItChanged,
}

impl Role {
    fn at(place: u32) -> Role {
        match place {
            2 => Role::Noted,
            3 => Role::NamedOnce,
            4 => Role::NeverNamed,
            5 => Role::NoYear,
            6 => Role::LongPast,
            7 => Role::Absent,
            8 => Role::MetricNotHeld,
            9 => Role::NoYearEnd,
            10 => Role::BelowZero,
            11 => Role::OtherPremises,
            12 => Role::Loss,
            13 => Role::Overlapping,
            17 => Role::Priced,
            18 => Role::PricedEarlier,
            19 => Role::EveryState,
            20 => Role::TwoCurrencies,
            21 => Role::AbsentUnpriced,
            22 => Role::AbsentPriced,
            23 => Role::AbsentUnlisted,
            24 => Role::Long,
            25 => Role::BeganToPay,
            26 => Role::StoppedPaying,
            27 => Role::ZeroInTheOther,
            28 => Role::ChangedCurrency,
            29 => Role::ValuedSinceItChanged,
            _ => Role::Plain,
        }
    }
}

/// One invented filer.
struct Invented {
    place: u32,
    /// The place in four digits, which every text of the filer is made from.
    digits: String,
    role: Role,
}

impl Invented {
    fn at(place: u32) -> Invented {
        Invented {
            place,
            digits: format!("{place:04}"),
            role: Role::at(place),
        }
    }

    /// Ten digits no filer of EDGAR's is keyed by.
    fn cik(&self) -> String {
        format!("999999{}", self.digits)
    }

    /// The filer's line in the list of filers a pass is answered with, under
    /// the name it had at `pass`, or none where that pass does not list it.
    fn listed(&self, pass: u64) -> Option<String> {
        let (ticker, title) = match (self.role, pass) {
            (Role::NeverNamed, _) | (Role::NamedOnce, 2) => return None,
            (Role::Noted, 1) => ("OLD", "Invented Earlier Name"),
            _ => ("INV", "Invented Filer"),
        };
        Some(format!(
            r#"{{"cik_str":{},"ticker":"{ticker}{}","title":"{title} {}"}}"#,
            self.cik(),
            self.digits,
            self.digits
        ))
    }

    fn handover(&self) -> HandOver {
        match self.role {
            Role::EveryState => self.every_state(),
            Role::TwoCurrencies => self.two_currencies(),
            Role::AbsentUnpriced => self.absent_unpriced(),
            Role::AbsentPriced => self.absent_priced(),
            Role::AbsentUnlisted => self.absent_unlisted(),
            Role::Long => self.long(),
            Role::BeganToPay => self.paying(&[
                ("2020", silent()),
                ("2021", silent()),
                ("2022", read("0.20", &[Some("USD")])),
                ("2023", read("0.30", &[Some("USD")])),
                ("2024", read("0.50", &[Some("USD")])),
            ]),
            Role::StoppedPaying => self.paying(&[
                ("2020", read("0.50", &[Some("USD")])),
                ("2021", read("0.40", &[Some("USD")])),
                ("2022", read("0.10", &[Some("USD")])),
                ("2023", silent()),
                ("2024", silent()),
            ]),
            Role::ZeroInTheOther => self.paying(&[
                ("2021", read("0", &[Some("CAD")])),
                ("2022", read("0.25", &[Some("USD")])),
                ("2023", read("0.40", &[Some("USD")])),
                ("2024", read("0.50", &[Some("USD")])),
            ]),
            Role::ChangedCurrency => self.changing_currency(&["CAD", "USD"]),
            Role::ValuedSinceItChanged => self.changing_currency(&["USD"]),
            _ => self.of_one_year(),
        }
    }

    fn handing(
        &self,
        history: Vec<Row>,
        prices: Prices,
        results: Vec<(Period, Vec<Metric>)>,
    ) -> HandOver {
        HandOver::of(
            History::of(self.cik().into(), history),
            prices,
            premises(METHOD),
            results
                .into_iter()
                .map(|(period, metrics)| Results::at(period, metrics).expect("each metric once"))
                .collect(),
        )
        .expect("one filer, each period once")
    }

    fn every_state(&self) -> HandOver {
        let gross_profit = Resolution::NotApplicable {
            excluded: Concept::GrossProfit
                .definition()
                .applies_to
                .excluding(Kind::Bank)
                .expect("a bank states no gross profit"),
        };
        let undecided = Resolution::Unknown {
            attempted: Attempts::in_filings(
                Attempted::in_filing(
                    FILING.into(),
                    Attempt::that_ran(vec![Declined {
                        candidate: "InventedAndDeclined".into(),
                        rule: "stand_in".into(),
                    }]),
                ),
                vec![Attempted::in_filing(
                    OTHER_FILING.into(),
                    Attempt::that_ran(Vec::new()),
                )],
            )
            .undecided_by(Tie::between(vec![FILING.into(), OTHER_FILING.into()])),
        };
        let year = |year: &str,
                    revenue: &str,
                    net_income: Resolution,
                    shares: Resolution,
                    dividend: Resolution,
                    interest: &str| {
            stating_each(
                year_of(year),
                &[
                    (Concept::Revenue, read(revenue, &[Some("USD")])),
                    (Concept::GrossProfit, gross_profit.clone()),
                    (Concept::NetIncome, net_income),
                    (Concept::DilutedSharesWeightedAverage, shares),
                    (Concept::DividendsDeclaredPerShare, dividend),
                    (Concept::DividendsPaid, silent()),
                    (Concept::InterestExpense, read(interest, &[Some("USD")])),
                ],
            )
        };
        let usd = |amount: &str| read(amount, &[Some("USD")]);
        let shares = || read("1000", &[None]);
        let third = year(
            "2023",
            "1750000.50",
            undecided,
            asserted("1100"),
            silent(),
            "12",
        );
        let absent = Reason::input_unknown(&third, Concept::NetIncome)
            .expect("the third year's net income is unknown");
        let total_assets = |year: &str, amount: &str| {
            stating_each(
                close_of(year),
                &[(
                    Concept::TotalAssets,
                    read(amount, &[Some("USD"), Some("USD")]),
                )],
            )
        };
        let history = vec![
            year("2024", "2000000", usd("1000"), shares(), usd("0.40"), "11"),
            total_assets("2025", "9000"),
            year("2021", "1234567890", usd("-250"), shares(), silent(), "14"),
            stating_each(
                duration(("2025-01-01", "2025-03-31")),
                &[(Concept::Revenue, usd("500000"))],
            ),
            total_assets("2021", "5000"),
            year("2025", "2250000", usd("3"), shares(), silent(), "1e3"),
            third,
            total_assets("2023", "7000"),
            year(
                "2022",
                "1500000",
                read_beside("100", &["-100"]),
                shares(),
                silent(),
                "13",
            ),
            total_assets("2024", "8000"),
        ];
        let over = |year: &str, return_on_assets: Metric, signals: &str| {
            (
                year_of(year),
                vec![
                    return_on_assets,
                    value(SIGNALS, signals),
                    value(EARNINGS_BUYING_POINT, "20.5"),
                ],
            )
        };
        let at = |year: &str, ratio: &str| (close_of(year), vec![value(CURRENT_RATIO, ratio)]);
        let results = vec![
            over("2024", value(RETURN_ON_ASSETS, "0.1"), "6"),
            at("2025", "1.5"),
            over("2021", value(RETURN_ON_ASSETS, "-0.05"), "3"),
            over("2025", value(RETURN_ON_ASSETS, "0.02123456"), "7"),
            at("2021", "1.25"),
            over("2023", without(RETURN_ON_ASSETS, absent, Vec::new()), "5"),
            over("2022", value(RETURN_ON_ASSETS, "0"), "4"),
            at("2023", "1"),
            at("2024", "0.75"),
        ];
        self.handing(history, Prices::NotAsked {}, results)
    }

    fn two_currencies(&self) -> HandOver {
        let year = |period: Period, code: &str| {
            stating_each(
                period,
                &[
                    (Concept::Revenue, read("300", &[Some(code)])),
                    (Concept::NetIncome, read("30", &[Some("USD")])),
                ],
            )
        };
        let total_assets = |year: &str, codes: &[Option<&str>]| {
            stating_each(
                close_of(year),
                &[(Concept::TotalAssets, read("900", codes))],
            )
        };
        let history = vec![
            year(year_of("2022"), "CAD"),
            year(year_of("2023"), "USD"),
            year(year_of("2024"), "USD"),
            year(duration(YEAR), "USD"),
            year(duration(OVERLAPPING), "USD"),
            total_assets("2022", &[Some("USD")]),
            total_assets("2023", &[Some("USD"), Some("CAD")]),
            total_assets("2024", &[Some("USD")]),
        ];
        self.handing(history, Prices::NotAsked {}, Vec::new())
    }

    /// A company whose dividend for each share is as `dividends` has it for
    /// each year, and of which every other concept is unknown.
    fn paying(&self, dividends: &[(&str, Resolution)]) -> HandOver {
        let history = dividends
            .iter()
            .map(|(year, dividend)| {
                stating(
                    year_of(year),
                    Concept::DividendsDeclaredPerShare,
                    dividend.clone(),
                )
            })
            .collect();
        self.handing(history, Prices::NotAsked {}, Vec::new())
    }

    /// A company whose every amount of money is read in one currency for two
    /// years and in another for three. Each metric in a currency per share has
    /// a figure at each year in a currency of `valued`, and is absent at any
    /// other.
    fn changing_currency(&self, valued: &[&str]) -> HandOver {
        let stated = catalogue::catalogue().metrics;
        let mut history = Vec::new();
        let mut results = Vec::new();
        for (year, code) in [
            ("2020", "CAD"),
            ("2021", "CAD"),
            ("2022", "USD"),
            ("2023", "USD"),
            ("2024", "USD"),
        ] {
            for (period, measure, shape) in [
                (year_of(year), Measure::Flow, Shape::Duration),
                (close_of(year), Measure::Balance, Shape::Instant),
            ] {
                let states: Vec<(Concept, Resolution)> = Concept::ALL
                    .iter()
                    .filter(|concept| concept.definition().measure == measure)
                    .map(|concept| {
                        let code = match concept.definition().unit {
                            Unit::Currency | Unit::CurrencyPerShare => Some(code),
                            Unit::Shares => None,
                        };
                        (*concept, read(year, &[code]))
                    })
                    .collect();
                let metrics = stated
                    .iter()
                    .filter(|metric| metric.unit == catalogue::Unit::CurrencyPerShare)
                    .filter(|metric| metric.stated_at == shape)
                    .map(|metric| {
                        if valued.contains(&code) {
                            value(metric.name, year)
                        } else {
                            let reason = Reason::declined("not_in_one_currency".into());
                            without(metric.name, reason, Vec::new())
                        }
                    })
                    .collect();
                history.push(stating_each(period.clone(), &states));
                results.push((period, metrics));
            }
        }
        self.handing(history, Prices::NotAsked {}, results)
    }

    fn absent_unpriced(&self) -> HandOver {
        let excluded = Concept::GrossProfit
            .definition()
            .applies_to
            .excluding(Kind::Insurer)
            .expect("an insurer states no gross profit");
        let row = stating_each(
            duration(YEAR),
            &[
                (Concept::GrossProfit, Resolution::NotApplicable { excluded }),
                (Concept::Revenue, asserted("400")),
            ],
        );
        let prices = Prices::NotAsked {};
        let declined = |condition: &str| Reason::declined(condition.into());
        let metrics = vec![
            without(
                GROSS_MARGIN,
                Reason::input_not_applicable(&row, Concept::GrossProfit).expect(WITNESSED),
                Vec::new(),
            ),
            without(
                RETURN_ON_ASSETS,
                Reason::input_unknown(&row, Concept::NetIncome).expect(WITNESSED),
                vec![Reason::no_period(duration(YEAR), "opening_instant".into())],
            ),
            without(
                PRICE_TO_SALES,
                Reason::not_asked(&prices).expect(WITNESSED),
                Vec::new(),
            ),
            without(NET_MARGIN, declined("not_in_one_currency"), Vec::new()),
            // No method states it, as a result kept under another may not.
            without(
                OPERATING_MARGIN,
                declined("invented_by_the_stand_in"),
                Vec::new(),
            ),
            without(
                ASSET_TURNOVER,
                Reason::currency_unstated(&row, Concept::Revenue).expect(WITNESSED),
                Vec::new(),
            ),
        ];
        self.handing(vec![row], prices, vec![(duration(YEAR), metrics)])
    }

    fn absent_priced(&self) -> HandOver {
        use fetch_analyze::Reason::{
            AllowanceSpent, CloseTooOld, KeyNotAHeaderValue, NoClose, NoKey, Refused, Unreachable,
            Unreadable,
        };
        let split = SplitFactor {
            date: "2026-03-02".into(),
            factor: "2".into(),
        };
        let unanswered = [
            ("2025-01-31", NoKey {}),
            ("2025-02-28", KeyNotAHeaderValue {}),
            (
                "2025-03-31",
                AllowanceSpent {
                    allowance: "an invented allowance".into(),
                },
            ),
            ("2025-04-30", Refused { status: 503 }),
            (
                "2025-05-30",
                Unreachable {
                    why: "invented: no host answers".into(),
                },
            ),
            (
                "2025-06-30",
                Unreadable {
                    why: "invented: no table in the answer".into(),
                },
            ),
            ("2025-07-31", NoClose {}),
            (
                "2025-08-29",
                CloseTooOld {
                    last_traded: "2025-03-03".into(),
                },
            ),
        ];
        let answered_absent = unanswered[0].0;
        let crossing = Crossing {
            at_earlier_dates: unanswered
                .into_iter()
                .map(|(date, reason)| Answer::Absence {
                    date_asked: date.into(),
                    reason,
                })
                .collect(),
            splits: Splits::Listed {
                factors: vec![split.clone()],
            },
            ..self.crossing(VALUED)
        };
        let row = stating_each(
            duration(YEAR),
            &[(Concept::Revenue, read("400", &[Some("CAD")]))],
        );
        let (_, year_end) = YEAR;
        let metrics = vec![
            without(
                PRICE_TO_SALES,
                Reason::currency_differs(&crossing, &row, Concept::Revenue).expect(WITNESSED),
                Vec::new(),
            ),
            without(
                PRICE_TO_EARNINGS,
                Reason::answered_absent(&crossing, answered_absent).expect(WITNESSED),
                vec![
                    Reason::date_not_asked(&crossing, year_end).expect(WITNESSED),
                    Reason::not_covered(
                        CoveredRange {
                            from: VALUED.into(),
                            through: VALUED.into(),
                        },
                        year_end.into(),
                        VALUED.into(),
                    ),
                    Reason::split_within(&crossing, &split, year_end.into(), VALUED.into())
                        .expect(WITNESSED),
                ],
            ),
        ];
        self.handing(
            vec![row],
            Prices::Asked { crossing },
            vec![(duration(YEAR), metrics)],
        )
    }

    fn absent_unlisted(&self) -> HandOver {
        let crossing = Crossing {
            splits: Splits::Absence {
                reason: fetch_analyze::Reason::NoKey {},
            },
            close_currency: CloseCurrency::Unstated {
                reason: Unstated::NoRow {},
            },
            ..self.crossing(VALUED)
        };
        let metrics = vec![without(
            PRICE_TO_SALES,
            Reason::splits_absent(&crossing).expect(WITNESSED),
            vec![Reason::close_currency_unstated(&crossing).expect(WITNESSED)],
        )];
        self.handing(
            Vec::new(),
            Prices::Asked { crossing },
            vec![(duration(YEAR), metrics)],
        )
    }

    fn long(&self) -> HandOver {
        let stated = catalogue::catalogue().metrics;
        let mut history = Vec::new();
        let mut results = Vec::new();
        for year in 2008..=2025 {
            for (start, end) in STATED_EACH_YEAR {
                let end = format!("{year}-{end}");
                let over = Period::Duration {
                    start: format!("{year}-{start}").into(),
                    end: end.as_str().into(),
                };
                let at_end = Period::Instant { at: end.into() };
                for (period, measure, shape) in [
                    (over, Measure::Flow, Shape::Duration),
                    (at_end, Measure::Balance, Shape::Instant),
                ] {
                    let states: Vec<(Concept, Resolution)> = Concept::ALL
                        .iter()
                        .enumerate()
                        .filter(|(_, concept)| concept.definition().measure == measure)
                        .map(|(at, concept)| {
                            let code = match concept.definition().unit {
                                Unit::Currency | Unit::CurrencyPerShare => Some("USD"),
                                Unit::Shares => None,
                            };
                            (*concept, read(&format!("{year}{at:02}000"), &[code]))
                        })
                        .collect();
                    let metrics = stated
                        .iter()
                        .filter(|metric| metric.stated_at == shape)
                        .map(|metric| {
                            if metric.shortened {
                                value(metric.name, &format!("0.{year}{}", "7".repeat(30)))
                            } else {
                                value(metric.name, "1")
                            }
                        })
                        .collect();
                    history.push(stating_each(period.clone(), &states));
                    results.push((period, metrics));
                }
            }
        }
        self.handing(history, Prices::NotAsked {}, results)
    }

    fn of_one_year(&self) -> HandOver {
        let turned: String = self.digits.chars().rev().collect();
        let signals: String = self.digits.chars().last().into_iter().collect();
        let return_on_assets = match self.role {
            Role::Loss => "-0.02".to_owned(),
            _ => format!("0.0{turned}"),
        };
        let debt_to_equity = match self.role {
            Role::BelowZero => "-3".to_owned(),
            _ => format!("0.{}", self.digits),
        };
        let current_ratio = format!("1.{turned}");

        let (start, end) = match self.role {
            Role::NoYear => QUARTER,
            Role::LongPast => LONG_PAST,
            _ => YEAR,
        };
        let over = duration((start, end));
        let at_end = Period::Instant { at: end.into() };

        let mut history = Vec::new();
        let notes = if self.role == Role::Noted {
            let row = stating(
                over.clone(),
                Concept::NetIncome,
                read_beside("100", &["-100", "250"]),
            );
            let notes = [Note::other_sign, Note::other_size]
                .map(|shape| shape(&row, Concept::NetIncome).expect(STATED_BESIDE));
            history.push(row);
            Notes::of(notes.into()).expect("each shape once")
        } else {
            Notes::none()
        };
        let valued = match self.role {
            Role::Priced => Some(VALUED),
            Role::PricedEarlier => Some(VALUED_EARLIER),
            _ => None,
        };
        let over_the_year = [
            Metric {
                name: RETURN_ON_ASSETS.into(),
                outcome: Outcome::Value {
                    figure: return_on_assets.into(),
                    notes,
                },
            },
            value(SIGNALS, &signals),
        ]
        .into_iter()
        .chain(valued.map(|_| value(PRICE_TO_SALES, &format!("2.{}", self.digits))))
        .collect();

        let debt = if self.role == Role::Absent {
            let row = unknown(at_end.clone());
            let reason = Reason::input_unknown(&row, Concept::LongTermDebt)
                .expect("every concept of the row is unknown");
            history.push(row);
            Metric {
                name: DEBT_TO_EQUITY.into(),
                outcome: Outcome::Absent {
                    reasons: Reasons::of(reason, Vec::new()),
                },
            }
        } else {
            value(DEBT_TO_EQUITY, &debt_to_equity)
        };
        let at_the_end = match self.role {
            Role::NoYearEnd => None,
            Role::MetricNotHeld => Some(vec![debt]),
            _ => Some(vec![debt, value(CURRENT_RATIO, &current_ratio)]),
        };

        let beside = match self.role {
            Role::Overlapping => vec![
                (
                    duration(YEAR_BEFORE),
                    vec![value(RETURN_ON_ASSETS, "0.02"), value(SIGNALS, "4")],
                ),
                (
                    Period::Instant {
                        at: YEAR_BEFORE.1.into(),
                    },
                    vec![value(DEBT_TO_EQUITY, "0.3"), value(CURRENT_RATIO, "1.2")],
                ),
                (duration(OVERLAPPING), vec![value(NET_MARGIN, "0.07")]),
            ],
            _ => Vec::new(),
        };

        let results = std::iter::once((over, over_the_year))
            .chain(at_the_end.map(|metrics| (at_end, metrics)))
            .chain(beside)
            .map(|(period, metrics)| Results::at(period, metrics).expect("each metric once"))
            .collect();
        HandOver::of(
            History::of(self.cik().into(), history),
            valued.map_or(Prices::NotAsked {}, |valued| self.priced(valued)),
            premises(match self.role {
                Role::OtherPremises => OTHER_METHOD,
                _ => METHOD,
            }),
            results,
        )
        .expect("one filer, each period once")
    }

    /// A crossing that answers `valued` with a close made from the filer's
    /// place, and lists no split.
    fn priced(&self, valued: &str) -> Prices {
        Prices::Asked {
            crossing: self.crossing(valued),
        }
    }

    fn crossing(&self, valued: &str) -> Crossing {
        Crossing {
            cik: self.cik().into(),
            ticker: format!("INV{}", self.digits).into(),
            at_valuation_date: Answer::Price {
                date_asked: valued.into(),
                trading_date: valued.into(),
                close: format!("4{}", self.digits).into(),
                retrieved_from: NO_SOURCE.into(),
            },
            at_earlier_dates: Vec::new(),
            splits: Splits::Listed {
                factors: Vec::new(),
            },
            close_currency: CloseCurrency::Stated {
                code: "USD".into(),
                retrieved_from: NO_SOURCE.into(),
            },
        }
    }
}

fn duration((start, end): (&str, &str)) -> Period {
    Period::Duration {
        start: start.into(),
        end: end.into(),
    }
}

/// The calendar year `year`.
fn year_of(year: &str) -> Period {
    Period::Duration {
        start: format!("{year}-01-01").into(),
        end: format!("{year}-12-31").into(),
    }
}

/// The instant the calendar year `year` closes at.
fn close_of(year: &str) -> Period {
    Period::Instant {
        at: format!("{year}-12-31").into(),
    }
}

const METHOD: u32 = 1;
const OTHER_METHOD: u32 = 2;
const STATED_BESIDE: &str = "the value was read with a figure of each shape beside it";
const WITNESSED: &str = "the state the reason names is made beside it";

/// Invented premises under `method_version`: two settings, each a text.
fn premises(method_version: u32) -> Premises {
    let setting = |name: &str, value: &str| Setting {
        name: name.into(),
        value: value.into(),
    };
    Premises::under(
        NonZeroU32::new(method_version).expect("a version above zero"),
        vec![
            setting("dividend_growth_years", "5"),
            setting("graham_aaa_bond_yield", "0.05"),
        ],
    )
    .expect("each name once")
}

fn value(name: &str, figure: &str) -> Metric {
    Metric {
        name: name.into(),
        outcome: Outcome::Value {
            figure: figure.into(),
            notes: Notes::none(),
        },
    }
}

fn without(name: &str, reason: Reason, others: Vec<Reason>) -> Metric {
    Metric {
        name: name.into(),
        outcome: Outcome::Absent {
            reasons: Reasons::of(reason, others),
        },
    }
}

/// A row at `period` where every concept is unknown.
fn unknown(period: Period) -> Row {
    Row::at(
        period,
        std::array::from_fn(|_| Resolution::Unknown {
            attempted: Attempts::in_filings(
                Attempted::in_filing(FILING.into(), Attempt::that_ran(Vec::new())),
                Vec::new(),
            ),
        }),
    )
}

/// A row at `period` where `concept` is `stated` and every other is unknown.
fn stating(period: Period, concept: Concept, stated: Resolution) -> Row {
    stating_each(period, &[(concept, stated)])
}

/// A row at `period` where each concept `stated` names is as it has it, and
/// every other is unknown.
fn stating_each(period: Period, stated: &[(Concept, Resolution)]) -> Row {
    let unknown = unknown(period.clone());
    Row::at(
        period,
        std::array::from_fn(|at| {
            let concept = Concept::ALL[at];
            stated
                .iter()
                .find(|(named, _)| *named == concept)
                .map_or_else(|| unknown.of(concept), |(_, state)| state)
                .clone()
        }),
    )
}

/// A value of `amount` read from one invented tag for each of `codes`.
fn read(amount: &str, codes: &[Option<&str>]) -> Resolution {
    Resolution::Value {
        amount: amount.into(),
        set_by: SetBy::Read {
            source_tags: codes
                .iter()
                .map(|code| SourceTag {
                    taxonomy: "us-gaap".into(),
                    tag: "InventedForTheStandIn".into(),
                    currency: code.map(Into::into),
                })
                .collect(),
            filing: FILING.into(),
            rule: Rule {
                registry: "1".into(),
                id: "exact".into(),
            },
            kept_beside: Vec::new(),
        },
    }
}

/// A value of zero that a silence reading supplied.
fn silent() -> Resolution {
    Resolution::Value {
        amount: "0".into(),
        set_by: SetBy::Silence {
            reading: Silence::Zero,
            registry: "1".into(),
        },
    }
}

/// A value of `amount` an invented override stated outright.
fn asserted(amount: &str) -> Resolution {
    Resolution::Value {
        amount: amount.into(),
        set_by: SetBy::Asserted {
            rule: Rule {
                registry: "1".into(),
                id: "asserted".into(),
            },
            filing: FILING.into(),
        },
    }
}

/// A value of `amount` read from one invented fact, with each of `kept` kept
/// beside it as another the same filing states.
fn read_beside(amount: &str, kept: &[&str]) -> Resolution {
    let tag = |element: &str| SourceTag {
        taxonomy: "us-gaap".into(),
        tag: element.into(),
        currency: Some("USD".into()),
    };
    let rule = |id: &str| Rule {
        registry: "1".into(),
        id: id.into(),
    };
    Resolution::Value {
        amount: amount.into(),
        set_by: SetBy::Read {
            source_tags: vec![tag("InventedForTheStandIn")],
            filing: FILING.into(),
            rule: rule("exact"),
            kept_beside: kept
                .iter()
                .map(|amount| KeptBeside {
                    amount: (*amount).into(),
                    source_tags: vec![tag("InventedBesideIt")],
                    rule: rule("stand_in"),
                })
                .collect(),
        },
    }
}

/// EDGAR with no wire: whatever is asked, it answers with the one invented
/// list of filers it holds.
struct NoWire(Vec<u8>);

impl Transport for NoWire {
    fn send(&mut self, _: Cleared<'_>) -> io::Result<Response> {
        Ok(Response {
            status: 200,
            body: self.0.clone(),
        })
    }
}

/// A date no pass ran on, which every invented record is dated.
struct Epoch;

impl Calendar for Epoch {
    fn now(&self) -> SystemTime {
        SystemTime::UNIX_EPOCH
    }
}

/// The journal two passes of fetch's seed step leave at `path`, each over the
/// filers that pass lists, and then one record for the first filer that
/// names nothing, as a later step's may.
fn journal_written(path: &Path, invented: &[Invented]) -> Result<(), Refusal> {
    let mut journal = Journal::at(path).map_err(Refusal::of)?;
    for pass in [1, 2] {
        let lines: Vec<String> = invented
            .iter()
            .filter_map(|filer| filer.listed(pass))
            .enumerate()
            .map(|(row, line)| format!(r#""{row}":{line}"#))
            .collect();
        let list = format!("{{{}}}", lines.join(","));
        let who = Declaration::new("VFI stand-in nobody@example.invalid").map_err(Refusal::of)?;
        let mut edgar = Egress::new(NoWire(list.into()), who, Pace::new(SystemClock));
        seed(
            &mut edgar,
            &mut journal,
            &Sweep::new(Pass::new(pass), Epoch),
            || false,
        )
        .map_err(Refusal::of)?;
    }

    let Some(first) = invented.first() else {
        return Ok(());
    };
    let cik = Cik::new(first.cik().parse().expect("ten digits"));
    let named = journal.verdicts(&FilerKey::Cik(cik)).map_err(Refusal::of)?;
    if let Some(last) = named.last() {
        journal
            .record(Record::new(
                Filer::keyed(cik),
                Step::Stored,
                Verdict::Admitted(ledger::Reason::new(
                    "invented by the stand-in",
                    "filer",
                    cik,
                )),
                last.source().clone(),
                When::new(SystemTime::UNIX_EPOCH, Pass::new(2), Ruleset::version(1)),
            ))
            .map_err(Refusal::of)?;
    }
    Ok(())
}
