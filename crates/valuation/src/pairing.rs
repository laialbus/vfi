//! Which ticker a filer is priced at: one EDGAR's map lists for it that names
//! no other filer, and the user's choice where the map lists several.

use std::collections::BTreeMap;

use vfi_fetch::{Cik, Seeds, Ticker};

use crate::reason::Unpriced;

/// EDGAR's map, read once for the call, both ways round.
pub(crate) struct Map {
    /// For each filer, by its ten digits, its tickers once each in the map's
    /// order.
    tickers: BTreeMap<Box<str>, Vec<Ticker>>,
    /// For each ticker, every filer it names, once each in the map's order.
    filers: BTreeMap<Ticker, Vec<Cik>>,
}

/// The ticker a filer is asked at.
pub(crate) struct Paired {
    pub(crate) ticker: Ticker,
    /// The others the map lists for the filer, where the user chose among them.
    pub(crate) chosen_among: Option<Vec<Ticker>>,
}

impl Map {
    /// The map `seeds` publishes. An entry with no filer pairs with none.
    pub(crate) fn of(seeds: &Seeds) -> Self {
        let mut tickers: BTreeMap<Box<str>, Vec<Ticker>> = BTreeMap::new();
        let mut filers: BTreeMap<Ticker, Vec<Cik>> = BTreeMap::new();
        for entry in seeds.entries() {
            let Some(cik) = entry.cik() else {
                continue;
            };
            let listed = tickers.entry(cik.to_string().into()).or_default();
            if !listed.contains(entry.ticker()) {
                listed.push(entry.ticker().clone());
            }
            let named = filers.entry(entry.ticker().clone()).or_default();
            if !named.contains(&cik) {
                named.push(cik);
            }
        }
        Self { tickers, filers }
    }

    /// The ticker `filer`, as its ten digits, is asked at where the user chose
    /// `chosen` or chose none, or why none is.
    pub(crate) fn pair(&self, filer: &str, chosen: Option<&Ticker>) -> Result<Paired, Unpriced> {
        let listed = self.tickers.get(filer).map_or(&[][..], Vec::as_slice);
        let ticker = match (chosen, listed) {
            (Some(choice), _) if listed.contains(choice) => choice,
            (Some(choice), _) => {
                return Err(Unpriced::TickerNotListed {
                    chosen: choice.clone(),
                    listed: listed.to_vec(),
                });
            }
            (None, []) => return Err(Unpriced::NoTicker),
            (None, [only]) => only,
            (None, _) => {
                return Err(Unpriced::SeveralTickers {
                    listed: listed.to_vec(),
                });
            }
        };

        let others: Vec<Cik> = self
            .filers
            .get(ticker)
            .into_iter()
            .flatten()
            .filter(|cik| cik.to_string() != filer)
            .copied()
            .collect();
        if !others.is_empty() {
            return Err(Unpriced::TickerShared {
                ticker: ticker.clone(),
                filers: others,
            });
        }

        let passed_over: Vec<Ticker> = listed.iter().filter(|t| *t != ticker).cloned().collect();
        Ok(Paired {
            ticker: ticker.clone(),
            chosen_among: (chosen.is_some() && !passed_over.is_empty()).then_some(passed_over),
        })
    }
}
