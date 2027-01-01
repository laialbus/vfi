//! Piotroski's F_SCORE: the count of his nine signals that are one for a year
//! and the year before it, from zero to nine. Each signal is formed in
//! `piotroski.rs`, which the score calls through the same nine functions the
//! signal metrics call, in §2.3.4's order, and the score forms none itself.
//! It is stated over a year as `docs/adr/piotroski-signals-and-score.md`
//! fixes it.
//!
//! Its reads are the signals' reads, each made once: a read two signals share
//! gives its reason once, and each reason is the one a signal gives for the
//! same read. Total assets at the instant the year opens at are the year's
//! opening balance, the first term of its average and the last of the year
//! before's, and are read once. Cash flow from operations is read at the year
//! alone, since no signal reads it at the year before. Its `declined` is the
//! first condition its signals give, in formula order, and it never says that
//! a signal was absent.
//!
//! Its groups are those of the six signals that join amounts, each as its
//! signal forms it, as `docs/adr/figures-in-two-currencies-without-a-price.md`
//! gives them under the method version. It asks for all of them at once,
//! after its reads and before its eight conditions, and gives the reason
//! once.
//!
//! Source: the origin and the open copy beside it, which
//! `constants/piotroski.rs` names once.
//! The section numbers below are the copy's, and its printed page numbers.
//! §2.3, p. 6: "I define the aggregate signal measure, F_SCORE, as the sum of
//! the nine binary signals." §2.3.4, p. 9: "F_SCORE = F_ROA + F_ΔROA + F_CFO +
//! F_ACCRUAL + F_ΔMARGIN + F_ΔTURN + F_ΔLEVER + F_ΔLIQUID + EQ_OFFER.", whose
//! = and + the copy's text gives as `(cid:4)` and `(cid:5)`, and "Given the
//! nine underlying signals, F_SCORE can range from a low of 0 to a high of 9".
//!
//! A filer whose shape lacks a concept a signal reads, as a bank lacks gross
//! profit and the current subtotals, has no score, and never a score over
//! seven signals: its reasons are the `input_not_applicable` of each read the
//! two signals make, and nothing stands in. Three reasons decide it. The
//! analyze record lets a `NotApplicable` term contribute nothing only where
//! the metric's definition states it, and Piotroski's states no signal that
//! does. A count over seven runs from 0 to 7 under a name that runs from 0 to
//! 9, so a ranking over stored results would mix the two. And the copy scores
//! only firms with the data for every signal, §3.1, p. 10: "After the BM
//! quintiles are formed, I retain firms in the highest BM quintile with
//! sufficient financial statement data to calculate the various financial
//! performance signals."
//!
//! The copy's portfolio cut-offs, §3.3, pp. 10–11, "I classify firms with the
//! lowest aggregate signals (F_SCORE equals 0 or 1) as low F_SCORE firms" and
//! "firms receiving the highest score (i.e., F_SCORE equals 8 or 9) have the
//! strongest fundamental signals and are classified as high F_SCORE firms",
//! are thresholds a user applies to the stored metric under M6. They enter
//! analyze nowhere, as no constant, no setting and no metric.

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::piotroski::{
    PAPER, ZERO_OPENING_TOTAL_ASSETS, ZERO_PRECEDING_AVERAGE_TOTAL_ASSETS,
    ZERO_PRECEDING_CURRENT_LIABILITIES, ZERO_PRECEDING_OPENING_TOTAL_ASSETS,
    ZERO_PRECEDING_REVENUE, accrual_group, both_years_a_group, each_year_a_group, eq_offer,
    f_accrual, f_cfo, f_delta_lever, f_delta_liquid, f_delta_margin, f_delta_roa, f_delta_turn,
    f_roa, f_score, over_a_year_and_the_year_before_read_once,
};
use super::piotroski_f_accrual::PIOTROSKI_F_ACCRUAL;
use super::piotroski_f_delta_lever::PIOTROSKI_F_DELTA_LEVER;
use super::piotroski_f_delta_liquid::PIOTROSKI_F_DELTA_LIQUID;
use super::piotroski_f_delta_margin::PIOTROSKI_F_DELTA_MARGIN;
use super::piotroski_f_delta_roa::PIOTROSKI_F_DELTA_ROA;
use super::piotroski_f_delta_turn::PIOTROSKI_F_DELTA_TURN;
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR};
use super::{
    Computing, Derivation, Entry, Reading, Shape, Unit, ZERO_AVERAGE_TOTAL_ASSETS,
    ZERO_CURRENT_LIABILITIES, ZERO_REVENUE,
};
use crate::arithmetic::Number;
use crate::constants::piotroski::{PIOTROSKI_SIGNALS, PIOTROSKI_SIGNALS_CITED};
use crate::date::START_NOT_A_DATE;
use crate::terms::Term;
use crate::words::{Part, Piece, Stated};

/// How many signals there are, as a sentence fills it in.
const SIGNALS: Piece = Piece::Constant(Stated::Count(PIOTROSKI_SIGNALS));

pub(super) const PIOTROSKI_F_SCORE: Derivation = Derivation {
    entry: Entry {
        name: "piotroski_f_score",
        meaning: "The count of Piotroski's nine signals that are one for a year and the year \
                  before it, from zero to nine.",
        meaning_terms: &[Term::Signal],
        // The author's own name for it, from the record, "Ten metrics".
        plain_name: Part::Written(&[Piece::Said("Piotroski's score")]),
        measures: Part::Written(&[
            // The record, "The nine signals, in formula order", F_SCORE.
            Piece::Said("How many of Piotroski's "),
            // The constant, filled in.
            SIGNALS,
            // The copy, §2.3, p. 6, the "three areas".
            Piece::Said(" "),
            Piece::Term {
                words: "signals",
                of: Term::Signal,
            },
            Piece::Said(" are good for the company this year. They look at its "),
            Piece::Term {
                words: "profit",
                of: Term::Profit,
            },
            Piece::Said(" and cash, at its "),
            Piece::Term {
                words: "debt",
                of: Term::Debt,
            },
            Piece::Said(" and its means to pay, and at how well it uses what it has. "),
            // The copy, §2.3.4, p. 9.
            Piece::Said("It runs from 0 to "),
            // The constant, filled in.
            SIGNALS,
            // The copy, §2.3.4, p. 9.
            Piece::Said("."),
        ]),
        high: Part::Written(&[
            // The copy, §2.3.4, p. 9.
            Piece::Said("A high score means most of the "),
            Piece::Term {
                words: "signals",
                of: Term::Signal,
            },
            Piece::Said(" are good. Piotroski's paper says the count "),
            // The copy, §2.3, p. 6.
            Piece::Quoted {
                words: "is designed to measure the overall quality, or strength, of the firm's \
                        financial position",
                cited: PIOTROSKI_SIGNALS_CITED,
            },
            Piece::Said("."),
        ]),
        low: Part::Written(&[
            // The copy, §2.3.4, pp. 9–10.
            Piece::Said("A low score means very few of the "),
            Piece::Term {
                words: "signals",
                of: Term::Signal,
            },
            Piece::Said(
                " are good. Piotroski uses the count to tell weak companies from strong ones.",
            ),
        ]),
        misleads: Part::Written(&[
            // The record, "The proof the implementing tasks bring", the F_ROA
            // row of its flips.
            Piece::Said("A company that "),
            Piece::Term {
                words: "lost money",
                of: Term::Loss,
            },
            Piece::Said(" can still have a high score, where the other "),
            Piece::Term {
                words: "signals",
                of: Term::Signal,
            },
            Piece::Said(" are good. "),
            // Follows from the definition: what the figure leaves out.
            Piece::Said("Each good signal adds 1, however small the change behind it. "),
            // The record, "What no check can see".
            Piece::Said("Some signals can flatter: "),
            Piece::Term {
                words: "debt",
                of: Term::Debt,
            },
            Piece::Said(" that moves into the part due within a year reads as less debt, and new "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(" do not show where as many were "),
            Piece::Term {
                words: "bought back",
                of: Term::BuyingBackShares,
            },
            Piece::Said(". "),
            // The record, "What no check can see", the score outside the
            // copy's population. The copy, §3.1, p. 10.
            Piece::Said("Piotroski formed the score for companies with a low "),
            Piece::Term {
                words: "market value",
                of: Term::MarketCapitalisation,
            },
            Piece::Said(" beside their "),
            Piece::Term {
                words: "book value",
                of: Term::BookValue,
            },
            Piece::Said(". What a high score means for a "),
            Piece::Term {
                words: "growth company",
                of: Term::GrowthCompany,
            },
            Piece::Said(" is not something the tool can measure. "),
            // The record, "By kind" and "Consequences".
            Piece::Said(
                "Where any signal is blank the score is blank, and never a count of the rest. So \
                 there is no score for the first year the tool holds of a company, and none for ",
            ),
            Piece::Term {
                words: "banks",
                of: Term::Bank,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "insurers",
                of: Term::Insurer,
            },
            Piece::Said(", "),
            Piece::Term {
                words: "investment companies",
                of: Term::InvestmentCompany,
            },
            Piece::Said(" and "),
            Piece::Term {
                words: "REITs",
                of: Term::Reit,
            },
            Piece::Said(", for which the tool reads no "),
            Piece::Term {
                words: "gross profit",
                of: Term::GrossProfit,
            },
            Piece::Said(", no "),
            Piece::Term {
                words: "current assets",
                of: Term::CurrentAssets,
            },
            Piece::Said(" and no "),
            Piece::Term {
                words: "current liabilities",
                of: Term::CurrentLiabilities,
            },
            Piece::Said("."),
        ]),
        source: Part::Written(&[
            // The record, "The source".
            PAPER,
            // The copy, §2.3, p. 6.
            Piece::Quoted {
                words: "the sum of the nine binary signals",
                cited: PIOTROSKI_SIGNALS_CITED,
            },
            Piece::Beside(&[Term::Signal]),
            Piece::Said("."),
        ]),
        unit: Unit::Signals,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[
            Concept::NetIncome,
            Concept::TotalAssets,
            Concept::OperatingCashFlow,
            Concept::GrossProfit,
            Concept::Revenue,
            Concept::LongTermDebt,
            Concept::CurrentAssets,
            Concept::CurrentLiabilities,
            Concept::DilutedSharesWeightedAverage,
        ],
        conditions: &[
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
            NOT_IN_ONE_CURRENCY,
            ZERO_OPENING_TOTAL_ASSETS,
            ZERO_PRECEDING_OPENING_TOTAL_ASSETS,
            ZERO_REVENUE,
            ZERO_PRECEDING_REVENUE,
            ZERO_AVERAGE_TOTAL_ASSETS,
            ZERO_PRECEDING_AVERAGE_TOTAL_ASSETS,
            ZERO_CURRENT_LIABILITIES,
            ZERO_PRECEDING_CURRENT_LIABILITIES,
        ],
    },
    readings: &[
        None,
        Some(Reading::Averaged),
        None,
        None,
        None,
        Some(Reading::Closing),
        Some(Reading::Closing),
        Some(Reading::Closing),
        None,
    ],
    derived: piotroski_f_score,
};

fn piotroski_f_score(computing: &Computing) -> Result<Number, Reasons> {
    let (
        [
            net_income,
            total_assets,
            operating_cash_flow,
            gross_profit,
            revenue,
            long_term_debt,
            current_assets,
            current_liabilities,
            diluted_shares_weighted_average,
        ],
        [
            preceding_net_income,
            preceding_total_assets,
            preceding_gross_profit,
            preceding_revenue,
            preceding_long_term_debt,
            preceding_current_assets,
            preceding_current_liabilities,
            preceding_diluted_shares_weighted_average,
        ],
    ) = over_a_year_and_the_year_before_read_once(
        computing,
        &PIOTROSKI_F_SCORE,
        Concept::OperatingCashFlow,
    )?;
    let (roa, roa_before) = each_year_a_group(computing, &PIOTROSKI_F_DELTA_ROA)?;
    let (margin, margin_before) = each_year_a_group(computing, &PIOTROSKI_F_DELTA_MARGIN)?;
    let (turn, turn_before) = each_year_a_group(computing, &PIOTROSKI_F_DELTA_TURN)?;
    let (liquid, liquid_before) = each_year_a_group(computing, &PIOTROSKI_F_DELTA_LIQUID)?;
    in_one_currency(&[
        &roa,
        &roa_before,
        &accrual_group(computing, &PIOTROSKI_F_ACCRUAL),
        &margin,
        &margin_before,
        &turn,
        &turn_before,
        &both_years_a_group(computing, &PIOTROSKI_F_DELTA_LEVER)?,
        &liquid,
        &liquid_before,
    ])?;
    let [opening_total_assets, preceding_opening_total_assets] =
        [&total_assets, &preceding_total_assets].map(|reads| reads.opening());
    f_score([
        f_roa(&net_income.mean(), &opening_total_assets),
        f_delta_roa(
            &net_income.mean(),
            &opening_total_assets,
            &preceding_net_income.mean(),
            &preceding_opening_total_assets,
        ),
        f_cfo(&operating_cash_flow.mean(), &opening_total_assets),
        f_accrual(
            &net_income.mean(),
            &operating_cash_flow.mean(),
            &opening_total_assets,
        ),
        f_delta_margin(
            &gross_profit.mean(),
            &revenue.mean(),
            &preceding_gross_profit.mean(),
            &preceding_revenue.mean(),
        ),
        f_delta_turn(
            &revenue.mean(),
            &opening_total_assets,
            &preceding_revenue.mean(),
            &preceding_opening_total_assets,
        ),
        f_delta_lever(
            &long_term_debt.mean(),
            &total_assets.mean(),
            &preceding_long_term_debt.mean(),
            &preceding_total_assets.mean(),
        ),
        f_delta_liquid(
            &current_assets.mean(),
            &current_liabilities.mean(),
            &preceding_current_assets.mean(),
            &preceding_current_liabilities.mean(),
        ),
        Ok(eq_offer(
            &diluted_shares_weighted_average.mean(),
            &preceding_diluted_shares_weighted_average.mean(),
        )),
    ])
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::PIOTROSKI_F_SCORE;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Reading, Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &PIOTROSKI_F_SCORE.entry;
        assert_eq!(entry.name, "piotroski_f_score");
        assert!(!entry.name.contains("common"));
        assert_eq!(
            entry.meaning,
            "The count of Piotroski's nine signals that are one for a year and the year before \
             it, from zero to nine."
        );
        assert_eq!(entry.unit, Unit::Signals);
        assert_eq!(entry.stated_at, Shape::Duration);
        assert_eq!(
            entry.inputs,
            [
                Concept::NetIncome,
                Concept::TotalAssets,
                Concept::OperatingCashFlow,
                Concept::GrossProfit,
                Concept::Revenue,
                Concept::LongTermDebt,
                Concept::CurrentAssets,
                Concept::CurrentLiabilities,
                Concept::DilutedSharesWeightedAverage,
            ]
        );
        assert_eq!(
            PIOTROSKI_F_SCORE.readings,
            [
                None,
                Some(Reading::Averaged),
                None,
                None,
                None,
                Some(Reading::Closing),
                Some(Reading::Closing),
                Some(Reading::Closing),
                None,
            ]
        );
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                "not_in_one_currency",
                "zero_opening_total_assets",
                "zero_preceding_opening_total_assets",
                "zero_revenue",
                "zero_preceding_revenue",
                "zero_average_total_assets",
                "zero_preceding_average_total_assets",
                "zero_current_liabilities",
                "zero_preceding_current_liabilities",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &PIOTROSKI_F_SCORE.entry;
        let used = [("signals", Term::Signal)];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
