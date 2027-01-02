//! A ranking's score and share, the reasons a company is listed apart, the
//! ranges, and the reasons a request is refused.

use super::{Excused, Family};
use crate::terms::Term;

const BEATEN: &str = "a part of the other companies, and not of a company's stock";

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::Share,
            form: "share",
            of: "score",
            part: "measures",
            reason: BEATEN,
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "score",
            part: "misleads",
            reason: BEATEN,
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "score",
            part: "source",
            reason: BEATEN,
        },
        Excused {
            term: Term::Share,
            form: "shares",
            of: "score",
            part: "source",
            reason: BEATEN,
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "share",
            part: "plain_name",
            reason: BEATEN,
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "share",
            part: "measures",
            reason: BEATEN,
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "share",
            part: "high",
            reason: BEATEN,
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "share",
            part: "low",
            reason: BEATEN,
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "share",
            part: "misleads",
            reason: BEATEN,
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "share",
            part: "source",
            reason: BEATEN,
        },
        Excused {
            term: Term::Split,
            form: "split",
            of: "share",
            part: "measures",
            reason: "said of a tie, which is shared evenly between the companies in it",
        },
        Excused {
            term: Term::Cut,
            form: "cut",
            of: "listed apart out_of_date",
            part: "account",
            reason: "in cut-off, the last day a year may end on, and no dividend made lower",
        },
        Excused {
            term: Term::Share,
            form: "share",
            of: "refused screened",
            part: "account",
            reason: "what companies with the same answer do with one place, and no company's stock",
        },
        Excused {
            term: Term::Report,
            form: "report",
            of: "refused no",
            part: "account",
            reason: "what companies do in a currency, and no document",
        },
    ],
};
