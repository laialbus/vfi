//! The priced shortlist: at most ten filers store holds, their kept histories
//! valued through `vfi-valuation` with a price request, each written back and
//! judged at `stored`, under "The priced shortlist" of
//! `docs/adr/who-runs-the-corpus-pass-and-writes-to-store.md`.
//!
//! Nothing is normalized and no fact is asked of EDGAR: the histories are the
//! ones store keeps.

use std::collections::BTreeSet;
use std::fmt;
use std::io;
use std::rc::Rc;

use vfi_analyze::Settings;
use vfi_contracts::analyze_store::{HandOver, Prices};
use vfi_contracts::fetch_analyze::{Answer, Reason};
use vfi_fetch::funnel::Calendar;
use vfi_fetch::ledger::{FilerKey, FilerLedger, Pass, Step, Unkept};
use vfi_fetch::{Cik, Clock, Transport};
use vfi_store::{Kept, Refusal, Unwritten, Writes};
use vfi_valuation::{PriceRequest, Priced, Unpriced, Unvalued, Valued, value};

use crate::ledger::Handle;
use crate::stored::Stored;
use crate::{Halt, Run, written};

/// The most filers one call is handed: "at most ten CIKs", which bounds
/// memory, and what a kill loses, to ten.
pub const SHORTLIST_MOST: usize = 10;

/// What one call gives back.
#[derive(Debug)]
pub struct Shortlist {
    /// One per CIK handed, in CIK order.
    pub filers: Vec<(Cik, Shortlisted)>,
    /// Why each entry the spent record took did not land in its file, as
    /// `vfi-valuation` gives it back.
    pub unwritten: Vec<io::Error>,
    /// What ended the call before every filer it valued was written, if
    /// anything did.
    pub halted: Option<Halt>,
}

/// What came of one CIK.
#[derive(Debug)]
pub enum Shortlisted {
    /// Store holds no hand-over for it. Nothing was asked for it.
    NotHeld,
    /// Store holds it and the ledger has no record of it, so a `stored`
    /// verdict would have no source to take. Nothing was asked for it or
    /// written.
    Unrecorded,
    /// Written whole, priced, or without a price for this reason. Its
    /// `stored` verdict is Admitted, written.
    Written { without_price: Option<NoPrice> },
    /// Nothing was written and the stored rows stand. Its `stored` verdict is
    /// Unjudged, kept.
    Kept { because: Unstored },
    /// The call stopped or ended before it was written: nothing was written
    /// for it, and it has no verdict.
    NotReached,
}

/// Why a shortlist wrote nothing for a filer it valued.
#[derive(Debug)]
pub enum Unstored {
    /// A failure for the whole call, or the valuation date's answer is an
    /// absence for a price failure.
    Price(NoPrice),
    /// Store refused the write.
    Refused(Refusal),
}

/// Why a filer has no price at its valuation date.
#[derive(Clone, Debug)]
pub enum NoPrice {
    /// `vfi-valuation` asked no price for it.
    NotAsked(Unpriced),
    /// A price was asked, and the valuation date's answer is an absence.
    Absent(Reason),
}

/// Why a call wrote nothing at all.
#[derive(Debug)]
pub enum Unshortlisted {
    /// More CIKs than [`SHORTLIST_MOST`] were handed. Nothing was read, asked
    /// or written.
    TooMany { handed: usize },
    /// `vfi-valuation` gave back nothing. Nothing was written.
    Unvalued(Unvalued),
    /// The ledger did not keep or read back a verdict.
    Unkept(Unkept),
}

impl fmt::Display for Unshortlisted {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unshortlisted::TooMany { handed } => write!(
                out,
                "a shortlist is at most {SHORTLIST_MOST} filers, and {handed} were handed"
            ),
            Unshortlisted::Unvalued(why) => why.fmt(out),
            Unshortlisted::Unkept(why) => why.fmt(out),
        }
    }
}

impl std::error::Error for Unshortlisted {}

impl From<Unkept> for Unshortlisted {
    fn from(why: Unkept) -> Self {
        Unshortlisted::Unkept(why)
    }
}

/// Each of `ciks` that store holds, its kept history valued under `settings`
/// with `prices`, written back to `store` under `run`, and judged at `stored`
/// on `ledger`.
///
/// `calendar` dates each verdict and each write. `stopping` is asked between
/// one filer's valuation and the next; once it says stop, the filers not yet
/// valued are not reached.
#[allow(clippy::too_many_arguments)]
pub fn value_shortlist<L, S, E, T, C, W, K>(
    ciks: &BTreeSet<Cik>,
    store: &mut S,
    ledger: &mut L,
    settings: &Settings,
    prices: PriceRequest<E, T, C, W, K>,
    run: Pass,
    calendar: impl Calendar + 'static,
    stopping: impl FnMut() -> bool,
) -> Result<Shortlist, Unshortlisted>
where
    L: FilerLedger,
    S: Writes,
    E: Transport,
    T: Transport,
    C: Clock + 'static,
    W: Calendar,
    K: Transport,
{
    if ciks.len() > SHORTLIST_MOST {
        return Err(Unshortlisted::TooMany { handed: ciks.len() });
    }

    let mut quiet = |_: Step, _: u64| {};
    let handle = Handle::new(
        ledger,
        Run {
            pass: run,
            resumes: false,
        },
        &mut quiet,
    );
    let stored = Stored::new(handle.clone(), run, Rc::new(calendar), None);

    let mut filers: Vec<(Cik, Shortlisted)> = Vec::with_capacity(ciks.len());
    let mut held: Vec<(usize, Kept)> = Vec::with_capacity(ciks.len());
    for &cik in ciks {
        let kept = match store.read(&cik.to_string()) {
            Ok(Some(kept)) => kept,
            Ok(None) => {
                filers.push((cik, Shortlisted::NotHeld));
                continue;
            }
            Err(why) => {
                filers.extend(ciks.range(cik..).map(|&cik| (cik, Shortlisted::NotReached)));
                return Ok(Shortlist {
                    filers,
                    unwritten: Vec::new(),
                    halted: Some(Halt::Unread(why)),
                });
            }
        };
        if handle.verdicts_of(&FilerKey::Cik(cik))?.is_empty() {
            filers.push((cik, Shortlisted::Unrecorded));
            continue;
        }
        held.push((filers.len(), kept));
        filers.push((cik, Shortlisted::NotReached));
    }

    if held.is_empty() {
        return Ok(Shortlist {
            filers,
            unwritten: Vec::new(),
            halted: None,
        });
    }

    let histories = held
        .iter()
        .map(|(_, kept)| kept.handover().history().clone())
        .collect();
    let valuation =
        value(histories, settings, Some(prices), stopping).map_err(Unshortlisted::Unvalued)?;

    let mut halted = None;
    for ((at, kept), valued) in held.iter().zip(valuation.filers) {
        if halted.is_some() {
            break;
        }
        let Valued::Reached { hand_over, price } = valued else {
            halted = Some(Halt::Asked);
            break;
        };
        let cik = filers[*at].0;
        let key = FilerKey::Cik(cik);

        filers[*at].1 = match judged(&hand_over, price) {
            Judged::Kept(because) => {
                stored.unpriced(&key, &because)?;
                Shortlisted::Kept {
                    because: Unstored::Price(because),
                }
            }
            Judged::Written(without_price) => {
                match store.write(&hand_over, &written::at(run, stored.now())) {
                    Ok(()) => {
                        stored.shortlisted(
                            &key,
                            hand_over.results().len(),
                            valued_at(kept),
                            without_price.as_ref(),
                        )?;
                        Shortlisted::Written { without_price }
                    }
                    Err(Unwritten::Refused(refusal)) => {
                        stored.refused(&key, &refusal)?;
                        Shortlisted::Kept {
                            because: Unstored::Refused(refusal),
                        }
                    }
                    Err(why) => {
                        halted = Some(Halt::Unwritten(why));
                        continue;
                    }
                }
            }
        };
    }

    Ok(Shortlist {
        filers,
        unwritten: valuation.unwritten,
        halted,
    })
}

/// Whether a valued filer is written, and without what price.
enum Judged {
    Written(Option<NoPrice>),
    Kept(NoPrice),
}

/// The record's two lists: a failure for the whole call, or a price failure at
/// the valuation date, writes nothing; an answer writes, with its reason.
fn judged(hand_over: &HandOver, price: Priced) -> Judged {
    let absent = match (price, hand_over.prices()) {
        (Priced::NotAsked { reason }, _) => {
            return match reason {
                Unpriced::MapUnretrieved(_)
                | Unpriced::RecordUnread(_)
                | Unpriced::CurrenciesUnretrieved(_) => Judged::Kept(NoPrice::NotAsked(reason)),
                Unpriced::NoTicker
                | Unpriced::SeveralTickers { .. }
                | Unpriced::TickerNotListed { .. }
                | Unpriced::TickerShared { .. }
                | Unpriced::Unaskable(_) => Judged::Written(Some(NoPrice::NotAsked(reason))),
            };
        }
        (_, Prices::Asked { crossing }) => match &crossing.at_valuation_date {
            Answer::Price { .. } => return Judged::Written(None),
            Answer::Absence { reason, .. } => reason.clone(),
        },
        (_, Prices::NotAsked {}) => {
            unreachable!("a shortlist hands a price request, so each filer is asked or not asked")
        }
    };
    match absent {
        Reason::NoKey {}
        | Reason::KeyNotAHeaderValue {}
        | Reason::AllowanceSpent { .. }
        | Reason::Refused { .. }
        | Reason::Unreachable { .. }
        | Reason::Unreadable { .. } => Judged::Kept(NoPrice::Absent(absent)),
        Reason::NoClose {} | Reason::CloseTooOld { .. } => {
            Judged::Written(Some(NoPrice::Absent(absent)))
        }
    }
}

/// The valuation date of the crossing store held, if it held one.
fn valued_at(kept: &Kept) -> Option<&str> {
    match kept.handover().prices() {
        Prices::Asked { crossing } => Some(crossing.valuation_date()),
        Prices::NotAsked {} => None,
    }
}

/// The reason as the record names it, and what it carries.
impl fmt::Display for NoPrice {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NoPrice::NotAsked(reason) => match reason {
                Unpriced::NoTicker => write!(out, "no_ticker"),
                Unpriced::SeveralTickers { listed } => {
                    write!(out, "several_tickers: {}", joined(listed))
                }
                Unpriced::TickerNotListed { chosen, listed } => write!(
                    out,
                    "ticker_not_listed: {chosen} chosen, {} listed",
                    joined(listed)
                ),
                Unpriced::TickerShared { ticker, filers } => {
                    write!(out, "ticker_shared: {ticker} also names {}", joined(filers))
                }
                Unpriced::MapUnretrieved(why) => write!(out, "map_unretrieved: {why}"),
                Unpriced::RecordUnread(why) => write!(out, "record_unread: {why}"),
                Unpriced::Unaskable(why) => write!(out, "unaskable: {why}"),
                Unpriced::CurrenciesUnretrieved(why) => {
                    write!(out, "currencies_unretrieved: {why}")
                }
            },
            NoPrice::Absent(reason) => match reason {
                Reason::NoKey {} => write!(out, "no_key"),
                Reason::KeyNotAHeaderValue {} => write!(out, "key_not_a_header_value"),
                Reason::AllowanceSpent { allowance } => {
                    write!(out, "allowance_spent: {allowance}")
                }
                Reason::Refused { status } => write!(out, "refused: status {status}"),
                Reason::Unreachable { why } => write!(out, "unreachable: {why}"),
                Reason::Unreadable { why } => write!(out, "unreadable: {why}"),
                Reason::NoClose {} => write!(out, "no_close"),
                Reason::CloseTooOld { last_traded } => {
                    write!(out, "close_too_old: last traded {last_traded}")
                }
            },
        }
    }
}

fn joined(each: &[impl fmt::Display]) -> String {
    each.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}
