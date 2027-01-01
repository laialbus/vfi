//! Return on equity, in its total form: net income over a duration as a
//! fraction of the average of shareholders' equity at the instants the
//! duration opens and closes at.
//!
//! Net income is a flow `canonical-concepts` v2 states at a duration, and
//! shareholders' equity a balance it states at an instant; both apply to every
//! kind of filer. So the metric is stated at the duration, reads net income at
//! its row, and reads shareholders' equity averaged, which
//! `docs/adr/which-other-period-a-metric-reads.md` fixes for return on equity
//! in its table. Both are read as v2 carries them: the equity with the
//! preferred claim included, and the income before any deduction for
//! preferred dividends. The common form waits on the record that forms common
//! equity, `docs/adr/common-shareholder-forms.md`. A net loss is a value that
//! gives a negative figure over a positive average equity. Below zero the
//! average is a condition, beside the one at zero, which
//! `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`
//! decides.
//!
//! Source: the origin and the item [`RETURN_ON_EQUITY_CITED`] names.
//!
//! Its one group, every amount it reads, each balance at both instants, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version.

use std::cmp::Ordering;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::read_at;
use super::return_on_assets::{
    A_DISCONTINUED_BUSINESS_COUNTED, A_QUARTER_BESIDE_A_YEAR, INVENTED_CLOSING, INVENTED_OPENING,
    INVENTED_YEAR,
};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit, declined, read};
use crate::arithmetic::Number;
use crate::constants::financial_ratio_list::RETURN_ON_EQUITY_CITED;
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Example, Invented, Part, Piece, Sentence, Told};

// R, here and below, is "In plain words" of
// `docs/adr/returns-over-a-negative-capital-and-retention-at-a-loss.md`.

/// Follows from the definition: which period a return on equity reads.
pub(super) const THE_STAKE_IS_AN_AVERAGE: Piece = Piece::Said(
    "The stake is the average of the start and the end of the period, so a change that came and \
     went in between is not seen.",
);

/// R's record, "Left open": "A capital just above zero gives a very large
/// return of the right sign".
pub(super) const A_STAKE_JUST_ABOVE_ZERO: Piece = Piece::Shared(&[
    Piece::Said("A stake just above zero gives a very large figure, above zero for a "),
    Piece::Term {
        words: "profit",
        of: Term::Profit,
    },
    Piece::Said(" and below zero for a "),
    Piece::Term {
        words: "loss",
        of: Term::Loss,
    },
    Piece::Said(". "),
]);

/// Follows from the definition of net income in `canonical-concepts`: what a
/// return on equity leaves out.
pub(super) const WHAT_THE_PROFIT_LEAVES_OUT: Piece = Piece::Shared(&[
    Piece::Said("The "),
    Piece::Term {
        words: "profit",
        of: Term::Profit,
    },
    Piece::Said(" leaves out the results of a "),
    Piece::Term {
        words: "business the company has discontinued",
        of: Term::DiscontinuedBusiness,
    },
    Piece::Said(", and the part that belongs to outside owners of companies it controls. "),
]);

/// The average of shareholders' equity at the instants a duration opens and
/// closes at is zero, and no ratio to zero is defined.
const ZERO_AVERAGE_SHAREHOLDERS_EQUITY: &str = "zero_average_shareholders_equity";

pub(super) const ZERO_AVERAGE_SHAREHOLDERS_EQUITY_SAID: Sentence = Sentence {
    name: ZERO_AVERAGE_SHAREHOLDERS_EQUITY,
    carries: &[],
    // R, "What you see instead", said of a stake of zero.
    said: Part::Written(&[Piece::Said(
        "The owners' stake was zero on average over the period.",
    )]),
    // R, "What a return on equity is", and its record, under Alternatives: at
    // zero, "an undefined division".
    account: Some(Part::Written(&[
        Piece::Said("The owners' stake in a company is what it owns, less what it owes. A "),
        Piece::Term {
            words: "return on equity",
            of: Term::ReturnOnEquity,
        },
        Piece::Said(" is the "),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said(" for each dollar of that stake, and nothing can be divided by zero."),
    ])),
};

/// The average of shareholders' equity at the instants a duration opens and
/// closes at is below zero. A return over it is profit for no unit of the
/// owners' claim, and its sign is the equity's and not the profit's, so a loss
/// would read as a gain.
const NEGATIVE_AVERAGE_SHAREHOLDERS_EQUITY: &str = "negative_average_shareholders_equity";

pub(super) const NEGATIVE_AVERAGE_SHAREHOLDERS_EQUITY_SAID: Sentence = Sentence {
    name: NEGATIVE_AVERAGE_SHAREHOLDERS_EQUITY,
    carries: &[],
    // R, "What you see instead".
    said: Part::Written(&[Piece::Said(
        "The owners' stake was below zero on average over the period.",
    )]),
    account: Some(Part::Written(&[
        // R, "Why one over a negative equity misleads".
        Piece::Said(
            "A company that owes more than it owns has a stake below zero. Dividing by a number \
             below zero flips the sign, so a ",
        ),
        Piece::Term {
            words: "loss",
            of: Term::Loss,
        },
        Piece::Said(" comes out as a gain. "),
        // R, "What you see instead".
        Piece::Said("The "),
        Piece::Term {
            words: "profit",
            of: Term::Profit,
        },
        Piece::Said(" or loss itself, the "),
        Piece::Term {
            words: "dividend",
            of: Term::Dividend,
        },
        Piece::Said(", and "),
        Piece::Term {
            words: "debt",
            of: Term::Debt,
        },
        Piece::Said(" measures such as "),
        Piece::Term {
            words: "liabilities to assets",
            of: Term::LiabilitiesToAssets,
        },
        Piece::Said(" are still shown."),
    ])),
};

pub(super) const RETURN_ON_EQUITY: Derivation = Derivation {
    entry: Entry {
        name: "return_on_equity",
        meaning: "Net income over the duration, divided by the average of shareholders' \
                  equity, preferred claim included, at the instants it opens and closes at: \
                  the profit the business earned for each unit of its owners' claim while \
                  earning it.",
        meaning_terms: &[
            Term::NetIncome,
            Term::Duration,
            Term::ShareholdersEquity,
            Term::PreferredClaim,
            Term::Instant,
            Term::Profit,
        ],
        // R, "What a return on equity is".
        plain_name: Part::Written(&[Piece::Said("Return on equity")]),
        measures: Part::Written(&[
            // R, "What a return on equity is".
            Piece::Term {
                words: "Equity",
                of: Term::Equity,
            },
            Piece::Said(
                " is the owners' stake in a company: what it owns, less what it owes. A return on \
                 equity is the year's ",
            ),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" for each dollar of that stake. "),
            // R, the second company under "Why one over a negative equity
            // misleads", which gives the stake at both ends.
            Piece::Example(Example {
                said: &[
                    Told::Said("An invented company's stake goes from $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::ShareholdersEquity,
                        at: INVENTED_OPENING,
                        amount: "225",
                    }),
                    Told::Said(" to $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::ShareholdersEquity,
                        at: INVENTED_CLOSING,
                        amount: "275",
                    }),
                    Told::Said(" on a profit of $"),
                    Told::Shown(Invented::Amount {
                        of: Concept::NetIncome,
                        at: INVENTED_YEAR,
                        amount: "50",
                    }),
                    Told::Said(", and its "),
                    Told::Term {
                        words: "return",
                        of: Term::Return,
                    },
                    Told::Said(" is "),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: &[],
                at: INVENTED_YEAR,
            }),
        ]),
        // R's record, "The average, not each balance": "Over a positive
        // divisor the figure's sign is the profit's". And the plain-words
        // record's review, its third condition. So too the low figure.
        high: Part::Written(&[
            Piece::Said("A figure above zero means the company made a "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(
                ". Beyond that, the tool does not know how to read a high figure. No source it has \
                 read says.",
            ),
        ]),
        low: Part::Written(&[
            Piece::Said("A figure below zero means the company made a "),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(
                ". Beyond that, the tool does not know how to read a low figure. No source it has \
                 read says.",
            ),
        ]),
        misleads: Part::Written(&[
            // R, "Why one over a negative equity misleads" and "What you see
            // instead".
            Piece::Said(
                "There is no figure where the owners' stake was zero or below zero on average over \
                 the period. A company that owes more than it owns has a stake below zero, and \
                 dividing by it would make a ",
            ),
            Piece::Term {
                words: "loss",
                of: Term::Loss,
            },
            Piece::Said(" come out as a gain. "),
            // R, "What still shows a sign".
            Piece::Said("If "),
            Piece::Term {
                words: "equity",
                of: Term::Equity,
            },
            Piece::Said(" was below zero at the start of the year but above zero on average, the "),
            Piece::Term {
                words: "return",
                of: Term::Return,
            },
            Piece::Said(" is shown, and a loss reads as a loss. "),
            A_STAKE_JUST_ABOVE_ZERO,
            // `docs/adr/common-shareholder-forms.md`, "Which metrics take a
            // common form" and "The three terms, each formed once".
            Piece::Said("It counts "),
            Piece::Term {
                words: "preferred stock",
                of: Term::PreferredStock,
            },
            Piece::Said(", which ranks ahead of "),
            Piece::Term {
                words: "common stock",
                of: Term::Common,
            },
            Piece::Said(", together with the common. The "),
            Piece::Term {
                words: "return on common equity",
                of: Term::ReturnOnCommonEquity,
            },
            Piece::Said(" leaves the preferred out. "),
            WHAT_THE_PROFIT_LEAVES_OUT,
            A_DISCONTINUED_BUSINESS_COUNTED,
            A_QUARTER_BESIDE_A_YEAR,
            THE_STAKE_IS_AN_AVERAGE,
        ]),
        source: Part::Written(&[
            Piece::Said("The CFA Institute's list of financial ratios: "),
            Piece::Quoted {
                words: "Return on equity = Net income ÷ Average shareholders’ equity",
                cited: RETURN_ON_EQUITY_CITED,
            },
            Piece::Beside(&[
                Term::NetIncome,
                Term::ShareholdersEquity,
                Term::Shareholder,
                Term::Equity,
            ]),
        ]),
        unit: Unit::FractionOfOne,
        read_as: Some(super::ReadAs::Fraction),
        stated_at: Shape::Duration,
        inputs: &[Concept::NetIncome, Concept::ShareholdersEquity],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            ZERO_AVERAGE_SHAREHOLDERS_EQUITY,
            NEGATIVE_AVERAGE_SHAREHOLDERS_EQUITY,
            START_NOT_A_DATE,
        ],
    },
    readings: &[None, Some(Reading::Averaged)],
    derived: return_on_equity,
};

fn return_on_equity(computing: &Computing) -> Result<Number, Reasons> {
    let [net_income, average_shareholders_equity] = read(computing, &RETURN_ON_EQUITY)?;
    in_one_currency(&[&read_at(computing, &RETURN_ON_EQUITY)])?;
    match average_shareholders_equity.sign() {
        Ordering::Equal => Err(declined(ZERO_AVERAGE_SHAREHOLDERS_EQUITY)),
        Ordering::Less => Err(declined(NEGATIVE_AVERAGE_SHAREHOLDERS_EQUITY)),
        Ordering::Greater => Ok(net_income
            .divided(&average_shareholders_equity)
            .expect("the average is above zero")),
    }
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::RETURN_ON_EQUITY;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &RETURN_ON_EQUITY.entry;
        assert_eq!(entry.name, "return_on_equity");
        assert_eq!(entry.unit, Unit::FractionOfOne);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [Concept::NetIncome, Concept::ShareholdersEquity]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "zero_average_shareholders_equity",
                "negative_average_shareholders_equity",
                "start_not_a_date",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &RETURN_ON_EQUITY.entry;
        let used = [
            ("Net income", Term::NetIncome),
            ("duration", Term::Duration),
            ("shareholders' equity", Term::ShareholdersEquity),
            ("preferred claim", Term::PreferredClaim),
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
