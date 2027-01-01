//! Return on assets: net income over a duration as a fraction of the average
//! of total assets at the instants the duration opens and closes at.
//!
//! Net income is a flow `canonical-concepts` v2 states at a duration, and
//! total assets a balance it states at an instant; both apply to every kind
//! of filer. So the metric is stated at the duration, reads net income at its
//! row, and reads total assets averaged, which
//! `docs/adr/which-other-period-a-metric-reads.md` fixes for return on assets
//! in its table. A net loss is a value that gives a negative figure.
//!
//! Source: the origin and the item [`RETURN_ON_ASSETS_CITED`] names.
//!
//! Its one group, every amount it reads, each balance at both instants, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::{
    Computing, Derivation, Entry, Reading, Shape, Unit, ZERO_AVERAGE_TOTAL_ASSETS, declined, read,
};
use crate::arithmetic::Number;
use crate::constants::financial_ratio_list::RETURN_ON_ASSETS_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Told};

/// The periods an example over a year's flow and its two balances is worked
/// at.
pub(super) const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");
pub(super) const INVENTED_OPENING: Dated = Dated::At("2023-12-31");
pub(super) const INVENTED_CLOSING: Dated = Dated::At("2024-12-31");

/// What an example over total assets invents of them: 1,000 on average.
pub(super) const INVENTED_OPENING_ASSETS: Invented = Invented::Amount {
    of: Concept::TotalAssets,
    at: INVENTED_OPENING,
    amount: "900",
};

pub(super) const INVENTED_CLOSING_ASSETS: Invented = Invented::Amount {
    of: Concept::TotalAssets,
    at: INVENTED_CLOSING,
    amount: "1100",
};

/// Follows from the definition: which period the figure reads. And
/// `docs/adr/which-other-period-a-metric-reads.md`, "Consequences": "A return
/// over a quarter is stated beside a return over a year", and "A ranking that
/// mixes them misleads."
pub(super) const A_QUARTER_BESIDE_A_YEAR: Piece = Piece::Shared(&[
    Piece::Said("The tool works this out for a "),
    Piece::Term {
        words: "quarter",
        of: Term::Quarter,
    },
    Piece::Said(" as well as for a year. A quarter's figure counts only that quarter's "),
    Piece::Term {
        words: "profit",
        of: Term::Profit,
    },
    Piece::Said(", so comparing it with a year's misleads. "),
]);

/// `registry/concepts/net_income.toml`, its stand-in, against the meaning
/// `canonical-concepts` v4 gives net income; and
/// `docs/adr/what-a-reader-is-told-where-a-filers-own-tags-disagree.md`,
/// "Decision": "where the company gives only a total, the total is used."
pub(super) const A_DISCONTINUED_BUSINESS_COUNTED: Piece = Piece::Shared(&[
    Piece::Said("Where a company reports only a "),
    Piece::Term {
        words: "profit",
        of: Term::Profit,
    },
    Piece::Said(" that counts a "),
    Piece::Term {
        words: "discontinued business",
        of: Term::DiscontinuedBusiness,
    },
    Piece::Said(", the tool takes that one. "),
]);

pub(super) const RETURN_ON_ASSETS: Derivation = Derivation {
    entry: Entry {
        name: "return_on_assets",
        meaning: "Net income over the duration, divided by the average of total assets at \
                  the instants it opens and closes at: the profit the business earned for \
                  each unit of what it held while earning it.",
        meaning_terms: &[
            Term::NetIncome,
            Term::Duration,
            Term::TotalAssets,
            Term::Instant,
            Term::Profit,
        ],
        // C, here and below, is "In plain words" of
        // `docs/adr/which-criteria-the-default-composite-weighs.md`. C, the
        // measure's heading.
        plain_name: Part::Written(&[Piece::Said("Return on assets")]),
        measures: Part::Written(&[
            // C, "Return on assets".
            Piece::Said("The year's "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" for each dollar the company owns. "),
            // C, its worked case, given over the opening and closing amounts
            // the figure reads.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company owns $"),
                    Told::Shown(INVENTED_OPENING_ASSETS),
                    Told::Said(" at the start of the year and $"),
                    Told::Shown(INVENTED_CLOSING_ASSETS),
                    Told::Said(" at the end, and makes a profit of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::NetIncome,
                        at: INVENTED_YEAR,
                        amount: "80",
                    }),
                    Told::Said(". Its return on assets is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // C, "What the default list shows", "Return on assets" and "What the
        // list does not tell you".
        high: Part::Written(&[
            Piece::Said(
                "In the tool's default ranking, higher is better. That is how the ranking counts \
                 this figure, and it is not advice to buy or sell. A higher figure means more ",
            ),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" from what the company has."),
        ]),
        // C, "Return on assets".
        low: Part::Written(&[
            Piece::Said("A "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" gives a figure below zero."),
        ]),
        misleads: Part::Written(&[
            // C, "Who is not on the list", its first item, said of this
            // measure alone.
            Piece::Said("Comparing "),
            Piece::Term {
                words: "banks",
                of: Term::Bank,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "insurers",
                of: Term::Insurer,
            },
            Piece::Said(", property trusts ("),
            Piece::Term {
                words: "REITs",
                of: Term::Reit,
            },
            Piece::Said(") and "),
            Piece::Term {
                words: "investment funds",
                of: Term::InvestmentCompany,
            },
            Piece::Said(" with shops and factories on this figure would mislead. "),
            // C's record, "Consequences".
            Piece::Said("A "),
            Piece::Term {
                words: "one-off loss",
                of: Term::OneTimeGain,
            },
            Piece::Said(" counts in full. "),
            // Follows from the definition of net income in
            // `canonical-concepts`: what the figure leaves out.
            Piece::Said("But the results of a "),
            Piece::Term {
                words: "business the company has discontinued",
                of: Term::DiscontinuedBusiness,
            },
            Piece::Said(" are left out, and so is the part of the "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" that belongs to outside owners of companies it controls. "),
            A_DISCONTINUED_BUSINESS_COUNTED,
            A_QUARTER_BESIDE_A_YEAR,
            // Follows from the definition: which period it reads.
            Piece::Said(
                "What the company owns is the average of the start and the end of the period, so \
                 a change that came and went in between is not seen. ",
            ),
            // C, "What the list does not tell you".
            Piece::Said("It does not say whether a "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(" is cheap, because cheapness needs a "),
            Piece::Term {
                words: "share price",
                of: Term::SharePrice,
            },
            Piece::Said(", and this figure uses none."),
        ]),
        source: Part::Written(&[
            Piece::Said("The CFA Institute's list of financial ratios: "),
            Piece::Quoted {
                words: "Return on assets = Net income ÷ Average total assets",
                cited: RETURN_ON_ASSETS_CITED,
            },
            Piece::Beside(&[Term::NetIncome, Term::TotalAssets]),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::NetIncome, Concept::TotalAssets],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            ZERO_AVERAGE_TOTAL_ASSETS,
            START_NOT_A_DATE,
        ],
    },
    readings: &[None, Some(Reading::Averaged)],
    derived: return_on_assets,
};

fn return_on_assets(computing: &Computing) -> Result<Number, Reasons> {
    let [net_income, average_total_assets] = read(computing, &RETURN_ON_ASSETS)?;
    in_one_currency(&[&read_at(computing, &RETURN_ON_ASSETS)])?;
    net_income
        .divided(&average_total_assets)
        .ok_or_else(|| declined(ZERO_AVERAGE_TOTAL_ASSETS))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::RETURN_ON_ASSETS;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &RETURN_ON_ASSETS.entry;
        assert_eq!(entry.name, "return_on_assets");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(entry.inputs, [Concept::NetIncome, Concept::TotalAssets]);
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_average_total_assets",
                "start_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &RETURN_ON_ASSETS.entry;
        let used = [
            ("Net income", Term::NetIncome),
            ("duration", Term::Duration),
            ("total assets", Term::TotalAssets),
            ("instants", Term::Instant),
            ("profit", Term::Profit),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
