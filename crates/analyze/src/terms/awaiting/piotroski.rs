//! Piotroski's nine signals, his score and the five conditions that stand
//! beside them.

use super::Family;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[
        (
            "metric piotroski_f_roa",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric piotroski_f_cfo",
            "plain_name high misleads source meaning",
        ),
        (
            "metric piotroski_f_accrual",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric piotroski_f_delta_roa",
            "plain_name measures high misleads source meaning",
        ),
        (
            "metric piotroski_f_delta_margin",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric piotroski_f_delta_turn",
            "plain_name measures misleads source meaning",
        ),
        (
            "metric piotroski_eq_offer",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric piotroski_f_delta_lever",
            "plain_name measures high low misleads source meaning",
        ),
        (
            "metric piotroski_f_delta_liquid",
            "plain_name high misleads meaning",
        ),
        (
            "metric piotroski_f_score",
            "measures high low misleads source meaning",
        ),
        ("condition zero_opening_total_assets", "said account"),
        (
            "condition zero_preceding_average_total_assets",
            "said account",
        ),
        (
            "condition zero_preceding_current_liabilities",
            "said account",
        ),
        (
            "condition zero_preceding_opening_total_assets",
            "said account",
        ),
        ("condition zero_preceding_revenue", "said account"),
    ],
    excused: &[],
};
