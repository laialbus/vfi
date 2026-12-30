//! Piotroski's EQ_OFFER: one where the diluted weighted average share count
//! over a year is not above the same over the year before it, and zero
//! otherwise, standing for "did not issue common equity". The signal is
//! formed in `piotroski.rs`, which cites its source and names what the count
//! cannot see, and is stated over a year as
//! `docs/adr/piotroski-signals-and-score.md` fixes it. It reads no balance
//! and divides nothing.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::piotroski::{
    BAD_SIGN, GOOD_SIGN, PAPER, STUDIED, eq_offer, over_a_year_and_the_year_before,
};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{Computing, Derivation, Entry, Shape, Unit};
use crate::arithmetic::Number;
use crate::constants::piotroski::PIOTROSKI_FUNDS_CITED;
use crate::date::START_NOT_A_DATE;
use crate::words::{Part, Piece};

pub(super) const PIOTROSKI_EQ_OFFER: Derivation = Derivation {
    entry: Entry {
        name: "piotroski_eq_offer",
        meaning: "One where the diluted weighted average share count over a year is not above \
                  the same over the year before it; zero otherwise. It stands for 'did not \
                  issue common equity' and cannot see an issue offset by a repurchase.",
        meaning_terms: &[],
        // The record, "The nine signals, in formula order": what it asks.
        plain_name: Part::Written(&[Piece::Said("Piotroski's signal for no new shares")]),
        measures: Part::Written(&[
            // The record, "The nine signals, in formula order", 9. The record,
            // "EQ_OFFER through the weighted share count".
            Piece::Said(
                "Whether the company went the year without issuing new shares. The tool judges it \
                 by the average number of shares over the year, with those that options and the \
                 like could add. It is 1 where that number did not rise from the year before, and \
                 0 where it did.",
            ),
        ]),
        high: Part::Written(&[
            // The record, "EQ_OFFER through the weighted share count".
            Piece::Said(
                "1 means the number of shares did not rise, which the tool takes to mean that \
                 none were issued.",
            ),
            // The copy, §2.3, p. 6.
            GOOD_SIGN,
        ]),
        low: Part::Written(&[
            // The record, "EQ_OFFER through the weighted share count".
            Piece::Said(
                "0 means the number of shares rose, which the tool takes to mean that some were \
                 issued.",
            ),
            // The copy, §2.3, p. 6.
            BAD_SIGN,
            // The copy, §2.3.2, p. 8.
            Piece::Said(" He says that "),
            Piece::Quoted {
                words: "financially distressed firms that raise external capital could be \
                        signaling their inability to generate sufficient internal funds to \
                        service future obligations",
                cited: PIOTROSKI_FUNDS_CITED,
            },
            Piece::Said("."),
        ]),
        misleads: Part::Written(&[
            // The record, "EQ_OFFER through the weighted share count".
            Piece::Said(
                "It cannot see shares issued where the company bought back as many in the same \
                 year: it shows 1. It can also show 1 when a company goes from a profit to a \
                 loss, because options are not counted in a year of loss. It can show 0 where no \
                 shares were issued: when options begin to count, when shares issued late in the \
                 year before count for the whole of this one, or when a share split is not \
                 carried back into the year before's number. ",
            ),
            // Follows from the definition: what the figure leaves out.
            Piece::Said("A small rise counts the same as a large one. "),
            // The copy and the record, as the piece says.
            STUDIED,
        ]),
        source: Part::Written(&[
            // The record, "The source".
            PAPER,
            // The copy, §2.3.2, p. 8.
            Piece::Said("the signal is good where "),
            Piece::Quoted {
                words: "the firm did not issue common equity in the year preceding portfolio \
                        formation",
                cited: PIOTROSKI_FUNDS_CITED,
            },
            // The record, "EQ_OFFER through the weighted share count".
            Piece::Said(". Reading that from the number of shares is the tool's own choice."),
        ]),
        unit: Unit::Signals,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[Concept::DilutedSharesWeightedAverage],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
        ],
    },
    readings: &[None],
    derived: piotroski_eq_offer,
};

fn piotroski_eq_offer(computing: &Computing) -> Result<Number, Reasons> {
    let ([diluted_shares_weighted_average], [preceding_diluted_shares_weighted_average]) =
        over_a_year_and_the_year_before(computing, &PIOTROSKI_EQ_OFFER)?;
    Ok(eq_offer(
        &diluted_shares_weighted_average,
        &preceding_diluted_shares_weighted_average,
    ))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::PIOTROSKI_EQ_OFFER;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PIOTROSKI_EQ_OFFER.entry;
        assert_eq!(entry.name, "piotroski_eq_offer");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "One where the diluted weighted average share count over a year is not above the \
             same over the year before it; zero otherwise. It stands for 'did not issue common \
             equity' and cannot see an issue offset by a repurchase."
        );
        assert_eq!(entry.unit, Unit::Signals);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::DilutedSharesWeightedAverage]);
        assert_eq!(PIOTROSKI_EQ_OFFER.readings, [None]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }
}
