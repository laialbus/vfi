//! An example's figure: what a metric's own derivation gives over the history
//! and the closes the example invents, so that an example cannot disagree
//! with the method. Why an example's result is worked and never typed is
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`'s, under "A
//! number in a sentence".
//!
//! The history holds one row for each period the example names, every
//! concept it gives no amount for unknown there, so a derivation that reads
//! what the example does not invent gives no figure. Each amount is read from
//! one invented element, in one invented currency where its concept is
//! measured in currency, which is also the closes'. No split is listed.

use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, Period, Resolution, Row, Rule, SetBy, SourceTag, Unit,
};
use vfi_contracts::fetch_analyze::{Answer, CloseCurrency, Crossing, Splits};

use super::{Computing, Derivation};
use crate::arithmetic::shorter::shown;
use crate::settings::{Settings, ShownDigits};
use crate::words::{Dated, Example, Invented};

/// What stands wherever a history or a crossing must name something no
/// example states: a filer, a ticker, a filing, a rule, an element, a
/// currency and where a close was retrieved from.
const INVENTED: &str = "invented";

/// The figure `derivation` gives at the period `example` is worked out at,
/// under `settings`, as a reader is shown a figure of the metric to
/// `digits`; or none where the metric is not stated at such a period or its
/// derivation gives no figure there.
pub(super) fn figure(
    example: &Example,
    derivation: &Derivation,
    settings: &Settings,
    digits: ShownDigits,
) -> Option<Box<str>> {
    let at = period(example.at);
    if !derivation.entry.stated_at.holds(&at) {
        return None;
    }
    let amounts: Vec<(Period, Concept, &str)> = example
        .invented()
        .filter_map(|invented| match invented {
            Invented::Amount { of, at, amount } => Some((period(at), of, amount)),
            Invented::Close { .. } => None,
        })
        .collect();
    let history: Vec<Row> = std::iter::once(&at)
        .chain(amounts.iter().map(|(period, ..)| period))
        .fold(Vec::new(), |mut once: Vec<&Period>, period| {
            if !once.contains(&period) {
                once.push(period);
            }
            once
        })
        .into_iter()
        .map(|period| row(period, &amounts))
        .collect();
    let crossing = crossing(example);

    let computing = Computing::at(history.first()?, &history, crossing.as_ref(), settings);
    let number = (derivation.derived)(&computing).ok()?;
    shown(&number.written(), derivation.entry.kind(), digits).map(|shown| shown.characters().into())
}

fn period(dated: Dated) -> Period {
    match dated {
        Dated::At(at) => Period::Instant { at: at.into() },
        Dated::Over(start, end) => Period::Duration {
            start: start.into(),
            end: end.into(),
        },
    }
}

/// The row at `period`: each concept `amounts` gives an amount for there
/// read as that amount, and every other unknown.
fn row(period: &Period, amounts: &[(Period, Concept, &str)]) -> Row {
    Row::at(
        period.clone(),
        std::array::from_fn(|at| {
            let concept = Concept::ALL[at];
            amounts
                .iter()
                .find(|(invented_at, of, _)| invented_at == period && *of == concept)
                .map_or_else(unknown, |(_, _, amount)| read(concept, amount))
        }),
    )
}

fn read(concept: Concept, amount: &str) -> Resolution {
    let currency = match concept.definition().unit {
        Unit::Currency | Unit::CurrencyPerShare => Some(INVENTED.into()),
        Unit::Shares => None,
    };
    Resolution::Value {
        amount: amount.into(),
        set_by: SetBy::Read {
            source_tags: vec![SourceTag {
                taxonomy: INVENTED.into(),
                tag: INVENTED.into(),
                currency,
            }],
            filing: INVENTED.into(),
            rule: Rule {
                registry: INVENTED.into(),
                id: INVENTED.into(),
            },
            kept_beside: Vec::new(),
        },
    }
}

fn unknown() -> Resolution {
    Resolution::Unknown {
        attempted: Attempts::in_filings(
            Attempted::in_filing(INVENTED.into(), Attempt::that_ran(Vec::new())),
            Vec::new(),
        ),
    }
}

/// The crossing the example's closes make, the first answering the valuation
/// date, or none where it invents no close.
fn crossing(example: &Example) -> Option<Crossing> {
    let mut answers = example.invented().filter_map(|invented| match invented {
        Invented::Close {
            asked,
            traded,
            close,
        } => Some(Answer::Price {
            date_asked: asked.into(),
            trading_date: traded.into(),
            close: close.into(),
            retrieved_from: INVENTED.into(),
        }),
        Invented::Amount { .. } => None,
    });
    Some(Crossing {
        cik: INVENTED.into(),
        ticker: INVENTED.into(),
        at_valuation_date: answers.next()?,
        at_earlier_dates: answers.collect(),
        splits: Splits::Listed {
            factors: Vec::new(),
        },
        close_currency: CloseCurrency::Stated {
            code: INVENTED.into(),
            retrieved_from: INVENTED.into(),
        },
    })
}

#[cfg(test)]
mod tests {
    use vfi_contracts::analyze_store::Reasons;
    use vfi_contracts::canonical_concepts::Concept;

    use super::figure;
    use crate::arithmetic::Number;
    use crate::metrics::gross_margin::GROSS_MARGIN;
    use crate::metrics::price_to_earnings_per_share::PRICE_TO_EARNINGS_PER_SHARE;
    use crate::metrics::{Computing, DERIVATIONS, Derivation, Entry, ReadAs, Shape, Unit, read};
    use crate::settings::{Settings, ShownDigits};
    use crate::words::{Dated, Example, Invented, Part, Told};

    const YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

    const fn amount(of: Concept, at: Dated, amount: &'static str) -> Invented {
        Invented::Amount { of, at, amount }
    }

    fn worked(example: &Example, derivation: &Derivation) -> Option<Box<str>> {
        figure(
            example,
            derivation,
            &Settings::preset(),
            ShownDigits::preset(),
        )
    }

    /// Invented amounts for a year's margin.
    const MARGIN: Example = Example {
        said: &[
            Told::Said("An invented company sold "),
            Told::Shown(amount(Concept::Revenue, YEAR, "1250")),
            Told::Said(" and kept "),
            Told::Shown(amount(Concept::GrossProfit, YEAR, "400")),
            Told::Said(": "),
            Told::Result,
        ],
        unshown: &[],
        at: YEAR,
    };

    #[test]
    fn an_examples_result_is_what_the_metrics_own_derivation_gives() {
        assert_eq!(worked(&MARGIN, &GROSS_MARGIN).as_deref(), Some("0.320"));
    }

    /// A metric no catalogue holds, whose figure is its one input doubled.
    const DOUBLED: Derivation = Derivation {
        entry: Entry {
            name: "invented_doubled",
            meaning: "An invented amount, twice over, which no catalogue holds.",
            meaning_terms: &[],
            plain_name: Part::NotYetWritten,
            measures: Part::NotYetWritten,
            high: Part::NotYetWritten,
            low: Part::NotYetWritten,
            misleads: Part::NotYetWritten,
            source: Part::NotYetWritten,
            unit: Unit::FractionOfOne,
            read_as: Some(ReadAs::PerHundred),
            stated_at: Shape::Instant,
            inputs: &[Concept::TotalAssets],
            conditions: &[],
        },
        readings: &[None],
        derived: doubled,
    };

    fn doubled(computing: &Computing) -> Result<Number, Reasons> {
        let [total_assets] = read(computing, &DOUBLED)?;
        Ok(total_assets.plus(&total_assets))
    }

    #[test]
    fn the_result_follows_the_derivation_handed_in_and_is_shown_as_its_entry_says() {
        const AT: Dated = Dated::At("2024-12-31");
        const EXAMPLE: Example = Example {
            said: &[
                Told::Said("Invented: "),
                Told::Shown(amount(Concept::TotalAssets, AT, "0.1234")),
                Told::Result,
            ],
            unshown: &[],
            at: AT,
        };
        assert!(
            DERIVATIONS
                .iter()
                .all(|held| held.entry.name != DOUBLED.entry.name)
        );
        assert_eq!(worked(&EXAMPLE, &DOUBLED).as_deref(), Some("24.7%"));
        assert_eq!(worked(&EXAMPLE, &GROSS_MARGIN), None);
    }

    #[test]
    fn an_example_that_leaves_an_input_out_or_meets_a_condition_gives_no_figure() {
        const SHORT: Example = Example {
            said: &[Told::Shown(amount(Concept::GrossProfit, YEAR, "400"))],
            ..MARGIN
        };
        assert_eq!(worked(&SHORT, &GROSS_MARGIN), None);

        const OVER_NOTHING: Example = Example {
            said: &[
                Told::Shown(amount(Concept::Revenue, YEAR, "0")),
                Told::Shown(amount(Concept::GrossProfit, YEAR, "400")),
            ],
            ..MARGIN
        };
        assert_eq!(worked(&OVER_NOTHING, &GROSS_MARGIN), None);
    }

    #[test]
    fn what_an_example_does_not_show_is_read_as_what_it_shows_is() {
        const UNSHOWN: Example = Example {
            said: &[Told::Said("Invented: "), Told::Result],
            unshown: &[
                amount(Concept::Revenue, YEAR, "1250"),
                amount(Concept::GrossProfit, YEAR, "400"),
            ],
            at: YEAR,
        };
        assert_eq!(worked(&UNSHOWN, &GROSS_MARGIN).as_deref(), Some("0.320"));
    }

    #[test]
    fn an_example_reads_another_period_and_a_close_it_invents() {
        const CLOSING: Dated = Dated::At("2024-12-31");
        const BALANCES: Example = Example {
            said: &[
                Told::Shown(amount(Concept::CurrentAssets, CLOSING, "300")),
                Told::Shown(amount(Concept::CurrentLiabilities, CLOSING, "120")),
            ],
            unshown: &[],
            at: CLOSING,
        };
        let current_ratio = DERIVATIONS
            .iter()
            .find(|held| held.entry.name == "current_ratio")
            .expect("the catalogue holds the current ratio");
        assert_eq!(worked(&BALANCES, current_ratio).as_deref(), Some("2.50"));

        const OPENING: Dated = Dated::At("2023-12-31");
        const AVERAGED: Example = Example {
            said: &[
                Told::Shown(amount(Concept::Revenue, YEAR, "900")),
                Told::Shown(amount(Concept::TotalAssets, OPENING, "500")),
                Told::Shown(amount(Concept::TotalAssets, CLOSING, "700")),
            ],
            unshown: &[],
            at: YEAR,
        };
        let asset_turnover = DERIVATIONS
            .iter()
            .find(|held| held.entry.name == "asset_turnover")
            .expect("the catalogue holds the asset turnover");
        assert_eq!(worked(&AVERAGED, asset_turnover).as_deref(), Some("1.50"));

        const PRICED: Example = Example {
            said: &[
                Told::Said("At an invented close of "),
                Told::Shown(Invented::Close {
                    asked: "2025-06-30",
                    traded: "2025-06-30",
                    close: "50",
                }),
                Told::Said(" and "),
                Told::Shown(amount(Concept::EarningsPerShareDiluted, YEAR, "4")),
                Told::Said(" a share: "),
                Told::Result,
            ],
            unshown: &[Invented::Close {
                asked: "2024-12-31",
                traded: "2024-12-31",
                close: "45",
            }],
            at: YEAR,
        };
        assert_eq!(
            worked(&PRICED, &PRICE_TO_EARNINGS_PER_SHARE).as_deref(),
            Some("12.5")
        );

        const UNCOVERED: Example = Example {
            unshown: &[],
            ..PRICED
        };
        assert_eq!(worked(&UNCOVERED, &PRICE_TO_EARNINGS_PER_SHARE), None);
    }
}
