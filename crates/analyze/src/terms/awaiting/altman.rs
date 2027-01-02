//! Altman's four ratios, his score and the three conditions that stand
//! beside them.

use super::{Excused, Family};
use crate::terms::Term;

const A_LEVEL_OF_THE_SCORE: &str =
    "in \"cut-off\", a level a score is set beside, and no dividend made smaller";

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::Filing,
            form: "filed",
            of: "metric altman_z_score",
            part: "measures",
            reason: "said of a bankruptcy asked of a court, and not of a report handed in",
        },
        Excused {
            term: Term::Cut,
            form: "cut",
            of: "metric altman_z_score",
            part: "low",
            reason: A_LEVEL_OF_THE_SCORE,
        },
        Excused {
            term: Term::Bond,
            form: "bond",
            of: "metric altman_z_score",
            part: "low",
            reason: "the paper's own spelling of \"bound\", the end of a range, and no loan",
        },
        Excused {
            term: Term::StandardizedScore,
            form: "z-scores",
            of: "metric altman_z_score",
            part: "low",
            reason: "Altman's own, one for each company, and none that is standardized",
        },
        Excused {
            term: Term::Cut,
            form: "cut",
            of: "metric altman_z_score",
            part: "misleads",
            reason: A_LEVEL_OF_THE_SCORE,
        },
        Excused {
            term: Term::Raise,
            form: "raise",
            of: "metric altman_z_score",
            part: "misleads",
            reason: "said of the score, which sales make higher, and not of a dividend",
        },
    ],
};
