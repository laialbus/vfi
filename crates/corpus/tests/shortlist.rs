//! "The priced shortlist": each failure the record lists writes nothing and
//! leaves `stored` Unjudged, kept, with the reason; each answer it lists
//! writes, with the reason as the verdict's evidence; and what the call reads,
//! asks and writes around them.
//!
//! Every filer, ticker, map row, ticker list row, close, key and date here is
//! invented. What a call sent is every request the stand-ins for EDGAR and
//! Tiingo answered.

mod support;

use std::fs;
use std::io;

use vfi_analyze::Settings;
use vfi_contracts::analyze_store::{HandOver, Prices};
use vfi_contracts::canonical_concepts::Period;
use vfi_corpus::{Ended, Halt, SHORTLIST_MOST, Shortlist, Shortlisted, Unshortlisted, Unstored};
use vfi_fetch::Cik;
use vfi_fetch::ledger::{InMemory, Record, Verdict};
use vfi_store::{Answer, Held, Kept, LocalStore, Query, Reads, Refusal, Unread, Unwritten, Writes};

use support::*;

const REVENUE: &str = "1000000";
const VALUED: &str = "2030-03-02";
const RUN: u64 = 120;

/// `filers` through pass 100, each with its 2028 and 2029 annual reports, and
/// nothing sent since. The map names every one of them, each beside its own
/// ticker.
fn held(test: &str, filers: &[u64]) -> World {
    let mut edgar = Edgar::default().to(MAP, 200, map(filers));
    for cik in filers {
        edgar = admitted(edgar, *cik, &[K_2028, K_2029], REVENUE);
    }
    let mut world = World::new(test, edgar);
    let ended = world.pass(100, &Settings::preset());
    assert!(matches!(ended, Ok(Ended::Complete { .. })), "{ended:?}");
    world.edgar.forget();
    world
}

/// [`held`] for Example Holdings alone, with Tiingo answering a close for it
/// at every date asked.
fn quoted(test: &str) -> World {
    let mut world = held(test, &[EXHD]);
    world.quoted(EXHD, VALUED);
    world
}

/// An invented ticker map holding `rows`, each a key and a ticker, in this
/// order.
fn map_of(rows: &[(u64, &str)]) -> String {
    let rows: Vec<String> = rows
        .iter()
        .enumerate()
        .map(|(at, (cik, ticker))| {
            format!(
                r#""{at}":{{"cik_str":{cik},"ticker":"{ticker}","title":"Invented filer {cik}"}}"#
            )
        })
        .collect();
    format!("{{{}}}", rows.join(","))
}

/// The run's one `stored` verdict for `cik`, if it has one.
fn of_the_run(world: &World, cik: u64) -> Option<Record> {
    let mut ours: Vec<Record> = world
        .stored(cik)
        .into_iter()
        .filter(|record| record.when().pass().as_number() == RUN)
        .collect();
    assert!(ours.len() <= 1, "one verdict per filer per run: {ours:?}");
    ours.pop()
}

/// Example Holdings valued through `prices`, alone.
fn shortlisted<T: vfi_fetch::Transport>(
    world: &mut World,
    prices: vfi_valuation::PriceRequest<Answering, T, Time, Time, Answering>,
) -> Shortlisted {
    let shortlist = world
        .shortlist(&[EXHD], RUN, prices, &Settings::preset(), || false)
        .expect("the call runs");
    assert!(shortlist.halted.is_none(), "{shortlist:?}");
    the_one(shortlist)
}

/// Nothing was written, the stored rows stand, and `stored` is Unjudged, kept,
/// with the reason, which `named` begins.
fn kept_for(world: &World, before: &Option<Kept>, came: &Shortlisted, named: &str) {
    let Shortlisted::Kept {
        because: Unstored::Price(because),
    } = came
    else {
        panic!("{named}: nothing is written, and the call says {came:?}");
    };
    assert!(because.to_string().starts_with(named), "{because}");
    assert_eq!(&world.kept(EXHD), before, "{named}: the stored rows stand");

    let stored = of_the_run(world, EXHD).expect("a stored verdict");
    assert!(matches!(stored.verdict(), Verdict::Unjudged(_)), "{named}");
    assert_eq!(reason(&stored).0, "kept");
    assert_eq!(
        evidence(&stored, "price failure"),
        Some(because.to_string()),
        "{named}"
    );
}

/// Written whole under the run, and `stored` is Admitted, written, with the
/// reason, which `named` begins, as its evidence.
fn written_for(world: &World, came: &Shortlisted, named: &str) -> HandOver {
    let Shortlisted::Written {
        without_price: Some(because),
    } = came
    else {
        panic!("{named}: written without a price, and the call says {came:?}");
    };
    assert!(because.to_string().starts_with(named), "{because}");
    let kept = world.kept(EXHD).expect("the filer is held");
    assert_eq!(
        kept.written(),
        "pass 120 at 2030-03-04T00:00:00Z",
        "{named}"
    );
    assert!(!priced_at_2029(kept.handover()), "{named}");

    let stored = of_the_run(world, EXHD).expect("a stored verdict");
    assert!(is_admitted(&stored), "{named}");
    assert_eq!(reason(&stored).0, "written");
    assert_eq!(
        evidence(&stored, "written without a price"),
        Some(because.to_string()),
        "{named}"
    );
    kept.handover().clone()
}

// A failure for the whole call: `map_unretrieved`, `record_unread`,
// `currencies_unretrieved`. Tiingo is never asked for a close.

#[test]
fn a_map_edgar_refuses_writes_nothing() {
    let mut world = quoted("map-unretrieved");
    world.edgar.answer(MAP, 503, "");
    let before = world.kept(EXHD);

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    kept_for(&world, &before, &came, "map_unretrieved");
    assert!(!asked(&world.edgar).contains(&prices_url("EXHD")));
}

#[test]
fn a_spent_record_that_cannot_be_read_writes_nothing() {
    let mut world = quoted("record-unread");
    fs::write(world.spent(), "not an entry\n").expect("the test's own file can be written");
    let before = world.kept(EXHD);

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    kept_for(&world, &before, &came, "record_unread");
    assert!(world.edgar.sent().is_empty());
}

#[test]
fn a_ticker_list_tiingo_refuses_writes_nothing() {
    let mut world = quoted("currencies-unretrieved");
    world.edgar.answer(LIST, 503, "");
    let before = world.kept(EXHD);

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    kept_for(&world, &before, &came, "currencies_unretrieved");
    assert!(!asked(&world.edgar).contains(&prices_url("EXHD")));
}

// The valuation date's answer an absence for `no_key`,
// `key_not_a_header_value`, `allowance_spent`, `refused`, `unreachable` or
// `unreadable`.

#[test]
fn no_key_writes_nothing() {
    let mut world = quoted("no-key");
    let before = world.kept(EXHD);
    let quotes = key::keyless(world.edgar.wire(), world.time.clone());

    let prices = world.request(VALUED, quotes, &[]);
    let came = shortlisted(&mut world, prices);

    kept_for(&world, &before, &came, "no_key");
}

#[test]
fn a_key_no_header_can_carry_writes_nothing() {
    let mut world = quoted("key-not-a-header-value");
    let before = world.kept(EXHD);
    let quotes = key::unsendable(world.edgar.wire(), world.time.clone());

    let prices = world.request(VALUED, quotes, &[]);
    let came = shortlisted(&mut world, prices);

    kept_for(&world, &before, &came, "key_not_a_header_value");
}

#[test]
fn a_spent_allowance_writes_nothing() {
    let mut world = quoted("allowance-spent");
    world.spend_the_day();
    let before = world.kept(EXHD);

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    kept_for(&world, &before, &came, "allowance_spent");
    assert!(!asked(&world.edgar).contains(&prices_url("EXHD")));
}

#[test]
fn a_request_tiingo_refuses_writes_nothing() {
    let mut world = quoted("refused");
    world.edgar.answer(&prices_url("EXHD"), 403, "");
    let before = world.kept(EXHD);

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    kept_for(&world, &before, &came, "refused: status 403");
}

#[test]
fn a_tiingo_that_cannot_be_reached_writes_nothing() {
    let mut world = quoted("unreachable");
    let before = world.kept(EXHD);
    let quotes = key::quotes(world.edgar.cut(), world.time.clone());

    let prices = world.request(VALUED, quotes, &[]);
    let came = shortlisted(&mut world, prices);

    kept_for(&world, &before, &came, "unreachable");
}

#[test]
fn an_answer_that_cannot_be_read_writes_nothing() {
    let mut world = quoted("unreadable");
    world
        .edgar
        .answer(&prices_url("EXHD"), 200, "not an invented answer");
    let before = world.kept(EXHD);

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    kept_for(&world, &before, &came, "unreadable");
}

// An answer: `no_ticker`, `several_tickers`, `ticker_not_listed`,
// `ticker_shared`, `unaskable`, or a close absent for `no_close` or
// `close_too_old`.

#[test]
fn a_filer_the_map_lists_no_ticker_for_is_written_with_the_reason() {
    let mut world = quoted("no-ticker");
    world.edgar.answer(MAP, 200, map(&[SECOND]));

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    let written = written_for(&world, &came, "no_ticker");
    assert_eq!(written.prices(), &Prices::NotAsked {});
}

#[test]
fn a_filer_the_map_lists_two_tickers_for_is_written_with_the_reason() {
    let mut world = quoted("several-tickers");
    world
        .edgar
        .answer(MAP, 200, map_of(&[(EXHD, "EXHD"), (EXHD, "EXHX")]));

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    written_for(&world, &came, "several_tickers: EXHD, EXHX");
}

#[test]
fn a_chosen_ticker_the_map_does_not_list_is_written_with_the_reason() {
    let mut world = quoted("ticker-not-listed");
    let quotes = key::quotes(world.edgar.wire(), world.time.clone());

    let prices = world.request(VALUED, quotes, &[(EXHD, "EXHQ")]);
    let came = shortlisted(&mut world, prices);

    written_for(&world, &came, "ticker_not_listed: EXHQ chosen, EXHD listed");
}

#[test]
fn a_ticker_another_filer_shares_is_written_with_the_reason() {
    let mut world = quoted("ticker-shared");
    world
        .edgar
        .answer(MAP, 200, map_of(&[(EXHD, "EXHD"), (SECOND, "EXHD")]));

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    written_for(
        &world,
        &came,
        &format!("ticker_shared: EXHD also names {}", digits(SECOND)),
    );
}

#[test]
fn a_ticker_the_ask_refuses_is_written_with_the_reason() {
    let mut world = quoted("unaskable");
    world.edgar.answer(MAP, 200, map_of(&[(EXHD, "")]));

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    written_for(&world, &came, "unaskable");
}

#[test]
fn an_answer_with_no_close_is_written_with_the_reason() {
    let mut world = quoted("no-close");
    world.edgar.answer(&prices_url("EXHD"), 200, "[]");

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    let written = written_for(&world, &came, "no_close");
    assert_eq!(valued_at(&written).as_deref(), Some(VALUED));
}

#[test]
fn a_close_too_old_is_written_with_the_reason() {
    let mut world = quoted("close-too-old");
    world
        .edgar
        .answer(&prices_url("EXHD"), 200, closes(&["2030-01-02"]));

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    let written = written_for(&world, &came, "close_too_old: last traded 2030-01-02");
    assert_eq!(valued_at(&written).as_deref(), Some(VALUED));
}

/// A second shortlist replaces the first one's crossing, and says so.
#[test]
fn a_filer_valued_again_names_the_crossing_it_replaced() {
    let mut world = quoted("valued-again");
    world.priced(EXHD, 110, "2030-02-01", &Settings::preset());
    world.quoted(EXHD, VALUED);

    let prices = world.asking(VALUED);
    let came = shortlisted(&mut world, prices);

    assert!(
        matches!(
            came,
            Shortlisted::Written {
                without_price: None
            }
        ),
        "{came:?}"
    );
    let kept = world.kept(EXHD).expect("held");
    assert_eq!(valued_at(kept.handover()).as_deref(), Some(VALUED));
    let stored = of_the_run(&world, EXHD).expect("a stored verdict");
    assert_eq!(
        evidence(&stored, "crossing replaced, valued at").as_deref(),
        Some("2030-02-01")
    );
}

// What the call reads, and asks for.

#[test]
fn a_cik_store_does_not_hold_is_not_held_and_nothing_is_asked_for_it() {
    let mut world = quoted("not-held");
    let prices = world.asking(VALUED);

    let shortlist = world
        .shortlist(&[FOURTH], RUN, prices, &Settings::preset(), || false)
        .expect("the call runs");

    assert!(matches!(the_one(shortlist), Shortlisted::NotHeld));
    assert!(world.edgar.sent().is_empty());
    assert!(world.kept(FOURTH).is_none());
    assert!(world.verdicts(FOURTH).is_empty());
}

#[test]
fn beside_a_held_filer_a_cik_store_does_not_hold_is_asked_nothing() {
    let mut world = quoted("not-held-beside");
    let prices = world.asking(VALUED);

    let shortlist = world
        .shortlist(&[FOURTH, EXHD], RUN, prices, &Settings::preset(), || false)
        .expect("the call runs");

    let filers: Vec<(Cik, &Shortlisted)> = shortlist
        .filers
        .iter()
        .map(|(cik, came)| (*cik, came))
        .collect();
    assert!(
        matches!(
            filers[..],
            [
                (
                    _,
                    Shortlisted::Written {
                        without_price: None
                    }
                ),
                (_, Shortlisted::NotHeld)
            ]
        ),
        "{filers:?}"
    );
    assert_eq!(filers[0].0, Cik::new(EXHD));
    assert_eq!(
        asked(&world.edgar),
        [MAP.to_owned(), LIST.to_owned(), prices_url("EXHD")]
    );
    assert!(world.verdicts(FOURTH).is_empty());
}

/// Store holds the filer and the ledger holds nothing of it: there is no
/// source for a `stored` record to take, so it is not valued.
#[test]
fn a_held_filer_the_ledger_has_no_record_of_is_not_valued() {
    let mut world = quoted("unrecorded");
    world.ledger = InMemory::new();
    let before = world.kept(EXHD);
    let prices = world.asking(VALUED);

    let shortlist = world
        .shortlist(&[EXHD], RUN, prices, &Settings::preset(), || false)
        .expect("the call runs");

    assert!(matches!(the_one(shortlist), Shortlisted::Unrecorded));
    assert!(world.edgar.sent().is_empty());
    assert_eq!(world.kept(EXHD), before);
    assert!(world.verdicts(EXHD).is_empty());
}

#[test]
fn an_eleventh_cik_is_refused_before_anything_is_read_asked_or_written() {
    let mut world = quoted("eleven");
    let before = world.kept(EXHD);
    let verdicts = world.verdicts(EXHD).len();
    let eleven: Vec<u64> = (0..=SHORTLIST_MOST as u64)
        .map(|nth| EXHD - 100 * nth)
        .collect();
    assert_eq!(eleven.len(), 11);
    let prices = world.asking(VALUED);

    let refused = world.shortlist(&eleven, RUN, prices, &Settings::preset(), || false);

    assert!(
        matches!(refused, Err(Unshortlisted::TooMany { handed: 11 })),
        "{refused:?}"
    );
    assert!(world.edgar.sent().is_empty());
    assert_eq!(world.kept(EXHD), before);
    assert_eq!(world.verdicts(EXHD).len(), verdicts);
}

#[test]
fn ten_ciks_are_taken() {
    let mut world = quoted("ten");
    let ten: Vec<u64> = (0..SHORTLIST_MOST as u64)
        .map(|nth| EXHD - 100 * nth)
        .collect();
    let prices = world.asking(VALUED);

    let shortlist = world
        .shortlist(&ten, RUN, prices, &Settings::preset(), || false)
        .expect("ten is a shortlist");

    assert_eq!(shortlist.filers.len(), 10);
    let (last, rest) = shortlist.filers.split_last().expect("ten");
    assert_eq!(last.0, Cik::new(EXHD), "CIK order");
    assert!(matches!(
        last.1,
        Shortlisted::Written {
            without_price: None
        }
    ));
    assert!(
        rest.iter()
            .all(|(_, came)| matches!(came, Shortlisted::NotHeld))
    );
}

// Stopped, and store's answers.

/// Example Holdings and the second filer through pass 100, Tiingo answering a
/// close for each at every date asked.
fn two(test: &str) -> World {
    let mut world = held(test, &[EXHD, SECOND]);
    world.quoted(EXHD, VALUED);
    world.quoted(SECOND, VALUED);
    world
}

#[test]
fn a_call_stopped_after_its_first_filer_leaves_the_rest_not_reached() {
    let mut world = two("stopped");
    let second = world.kept(SECOND);
    let prices = world.asking(VALUED);

    let shortlist = world
        .shortlist(&[EXHD, SECOND], RUN, prices, &Settings::preset(), || true)
        .expect("the call runs");

    assert!(
        matches!(shortlist.halted, Some(Halt::Asked)),
        "{shortlist:?}"
    );
    assert!(matches!(
        shortlist.filers[..],
        [
            (
                _,
                Shortlisted::Written {
                    without_price: None
                }
            ),
            (_, Shortlisted::NotReached)
        ]
    ));
    assert_eq!(
        asked(&world.edgar),
        [MAP.to_owned(), LIST.to_owned(), prices_url("EXHD")]
    );
    assert!(of_the_run(&world, EXHD).is_some());
    assert_eq!(world.kept(SECOND), second);
    assert!(of_the_run(&world, SECOND).is_none());
}

/// A write store answered `Busy` or `Io` for the first filer ends the call:
/// neither filer has a verdict in the run, and the second is not written.
#[test]
fn busy_or_io_ends_the_call() {
    let why = |test: &str| match test {
        "busy" => Unwritten::Busy,
        _ => Unwritten::Io(io::Error::other("invented")),
    };
    for test in ["busy", "io"] {
        let mut world = two(&format!("shortlist-{test}"));
        let kept = [EXHD, SECOND].map(|cik| world.kept(cik));
        let prices = world.asking(VALUED);

        let shortlist = world
            .shortlist_failing(&[EXHD, SECOND], RUN, prices, move |held| {
                (held == digits(EXHD)).then(|| why(test))
            })
            .expect("the call runs");

        assert!(
            matches!(shortlist.halted, Some(Halt::Unwritten(_))),
            "{test}: {shortlist:?}"
        );
        assert!(
            shortlist
                .filers
                .iter()
                .all(|(_, came)| matches!(came, Shortlisted::NotReached)),
            "{test}: {shortlist:?}"
        );
        assert_eq!([EXHD, SECOND].map(|cik| world.kept(cik)), kept, "{test}");
        assert!(of_the_run(&world, EXHD).is_none(), "{test}");
        assert!(of_the_run(&world, SECOND).is_none(), "{test}");
    }
}

#[test]
fn a_write_store_refuses_is_kept_and_the_call_goes_on() {
    let mut world = two("shortlist-refused");
    let before = world.kept(EXHD);
    let prices = world.asking(VALUED);

    let shortlist = world
        .shortlist_failing(&[EXHD, SECOND], RUN, prices, |held| {
            (held == digits(EXHD)).then(|| {
                Unwritten::Refused(Refusal::Figure {
                    metric: "net_margin".into(),
                    period: Period::Instant {
                        at: "2029-12-31".into(),
                    },
                    figure: "an invented figure outside the grammar".into(),
                })
            })
        })
        .expect("the call runs");

    assert!(shortlist.halted.is_none(), "{shortlist:?}");
    assert!(matches!(
        shortlist.filers[0].1,
        Shortlisted::Kept {
            because: Unstored::Refused(_)
        }
    ));
    assert_eq!(world.kept(EXHD), before);
    let stored = of_the_run(&world, EXHD).expect("a stored verdict");
    assert!(matches!(stored.verdict(), Verdict::Unjudged(_)));
    assert_eq!(reason(&stored).0, "kept");
    assert!(evidence(&stored, "store refused").is_some());

    assert!(matches!(
        shortlist.filers[1].1,
        Shortlisted::Written {
            without_price: None
        }
    ));
    assert!(priced_at_2029(world.kept(SECOND).expect("held").handover()));
    assert!(is_admitted(&of_the_run(&world, SECOND).expect("a verdict")));
}

/// A store that cannot read back the second filer.
struct Unreadable<'a>(&'a mut LocalStore);

impl Reads for Unreadable<'_> {
    fn read(&self, cik: &str) -> Result<Option<Kept>, Unread> {
        if cik == digits(SECOND) {
            return Err(Unread::Damaged {
                cik: cik.into(),
                what: "an invented damage".into(),
            });
        }
        self.0.read(cik)
    }

    fn held(&self) -> Result<Vec<Held>, Unread> {
        self.0.held()
    }

    fn query(&self, query: &Query) -> Result<Answer, Unread> {
        self.0.query(query)
    }

    fn chosen(
        &self,
        metrics: &[Box<str>],
        premises: &vfi_contracts::analyze_store::Premises,
        wanted: &dyn Fn(&[Period]) -> Vec<Period>,
    ) -> Result<vfi_store::Chosen, Unread> {
        self.0.chosen(metrics, premises, wanted)
    }
}

impl Writes for Unreadable<'_> {
    fn write(&mut self, handover: &HandOver, written: &str) -> Result<(), Unwritten> {
        self.0.write(handover, written)
    }

    fn remove(&mut self, cik: &str) -> Result<bool, Unwritten> {
        self.0.remove(cik)
    }
}

#[test]
fn a_filer_store_cannot_read_ends_the_call_before_anything_is_asked() {
    let mut world = two("shortlist-unread");
    let kept = [EXHD, SECOND].map(|cik| world.kept(cik));
    let prices = world.asking(VALUED);
    let ciks = [EXHD, SECOND].map(Cik::new).into_iter().collect();

    let shortlist: Shortlist = vfi_corpus::value_shortlist(
        &ciks,
        &mut Unreadable(&mut world.store),
        &mut world.ledger,
        &Settings::preset(),
        prices,
        vfi_corpus::Pass::new(RUN),
        world.time.clone(),
        || false,
    )
    .expect("the call runs");

    assert!(
        matches!(shortlist.halted, Some(Halt::Unread(_))),
        "{shortlist:?}"
    );
    assert!(
        shortlist
            .filers
            .iter()
            .all(|(_, came)| matches!(came, Shortlisted::NotReached))
    );
    assert!(world.edgar.sent().is_empty());
    assert_eq!([EXHD, SECOND].map(|cik| world.kept(cik)), kept);
    assert!(of_the_run(&world, EXHD).is_none());
    assert!(of_the_run(&world, SECOND).is_none());
}
