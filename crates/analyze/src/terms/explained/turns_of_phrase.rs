//! What explains each term under "The tool's own turns of phrase" that has an entry of its own.

use crate::terms::{Explanation, unexplained};

pub(in crate::terms) const YEAR_COMPUTED_AT: Explanation = unexplained("year_computed_at");
pub(in crate::terms) const YEAR_STATED_AT: Explanation = unexplained("year_stated_at");
pub(in crate::terms) const MEASURED_RATHER_THAN_ABSENT: Explanation =
    unexplained("measured_rather_than_absent");
pub(in crate::terms) const ABSENT_FIGURE: Explanation = unexplained("absent_figure");
pub(in crate::terms) const FRACTION_OF_ONE: Explanation = unexplained("fraction_of_one");
