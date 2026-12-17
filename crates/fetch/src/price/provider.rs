//! The price provider: what any price source answers an ask with.

use vfi_contracts::fetch_analyze::{Answer, CloseCurrency, Reason, Splits};

use super::ask::Ask;
use super::spent::SpentRecord;
use super::tickers::TickerList;
use crate::funnel::Calendar;

/// A price source, asked one ticker at a time.
///
/// There is no error type. A date with no price, a source not reached and an
/// allowance spent are all answers, so a caller cannot stop a run on one.
pub trait PriceProvider {
    /// Answer `ask`, putting what it costs on `spent` and counting the
    /// allowance against the time `wall` reads.
    fn ask(&mut self, ask: &Ask, spent: &mut dyn SpentRecord, wall: &dyn Calendar) -> Answers;
}

/// What a provider answers one ask with: an answer for each date asked, the
/// split list, and the currency of the closes. The filer is not the provider's
/// business, so whoever asked attaches it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Answers {
    /// The answer for the ask's valuation date.
    pub at_valuation_date: Answer,
    /// The answer for each of the ask's earlier dates, oldest first.
    pub at_earlier_dates: Vec<Answer>,
    /// The split factors inside the range the request covered, or why there is
    /// no list.
    pub splits: Splits,
    /// The currency the source states the closes answered are in, or why it
    /// states none.
    pub close_currency: CloseCurrency,
}

impl Answers {
    /// `reason` for every date `ask` names and for the split list, beside the
    /// currency `tickers` states for the ticker where no close is answered.
    pub(super) fn absent(ask: &Ask, reason: &Reason, tickers: &TickerList) -> Self {
        let absence = |date: super::Date| Answer::Absence {
            date_asked: date.to_string().into(),
            reason: reason.clone(),
        };
        Self {
            at_valuation_date: absence(ask.valuation_date()),
            at_earlier_dates: ask.earlier_dates().map(absence).collect(),
            splits: Splits::Absence {
                reason: reason.clone(),
            },
            close_currency: tickers.currency(ask.ticker(), []),
        }
    }
}
