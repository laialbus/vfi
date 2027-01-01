//! The two returns on equity, the retention and the sustainable growth, and the
//! conditions stated in their files and with common equity.

use super::{Excused, Family};
use crate::terms::Term;

const OF_THE_COMMON_STAKE: &str =
    "of the common shareholders' stake, and neither a dividend's nor one assumed";

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::DividendGrowthRate,
            form: "growth rate",
            of: "metric sustainable_growth_on_common_equity",
            part: "plain_name",
            reason: OF_THE_COMMON_STAKE,
        },
        Excused {
            term: Term::DividendGrowthRate,
            form: "growth rate",
            of: "metric sustainable_growth_on_common_equity",
            part: "source",
            reason: OF_THE_COMMON_STAKE,
        },
        Excused {
            term: Term::Raise,
            form: "raised",
            of: "metric sustainable_growth_on_common_equity",
            part: "misleads",
            reason: "said of money brought in, and not of a dividend made higher",
        },
    ],
};
