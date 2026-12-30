//! What explains each term under "Periods and filings" that has an entry of its own.

use crate::terms::{Explanation, unexplained};

pub(in crate::terms) const FISCAL_YEAR: Explanation = unexplained("fiscal_year");
pub(in crate::terms) const CALENDAR_YEAR: Explanation = unexplained("calendar_year");
pub(in crate::terms) const QUARTER: Explanation = unexplained("quarter");
pub(in crate::terms) const PERIOD_END: Explanation = unexplained("period_end");
pub(in crate::terms) const YEAR_END: Explanation = unexplained("year_end");
pub(in crate::terms) const FILER: Explanation = unexplained("filer");
pub(in crate::terms) const STRUCTURED_HISTORY: Explanation = unexplained("structured_history");
pub(in crate::terms) const XBRL: Explanation = unexplained("xbrl");
pub(in crate::terms) const PHASE_IN: Explanation = unexplained("phase_in");
