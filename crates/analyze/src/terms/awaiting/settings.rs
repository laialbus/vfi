//! Every setting but Graham's.

use super::{Excused, Family};
use crate::terms::Term;

pub(super) const FAMILY: Family = Family {
    not_yet_passed: &[],
    excused: &[
        Excused {
            term: Term::DividendGrowthRate,
            form: "growth rate",
            of: "setting discounted_cash_flow_growth_rate",
            part: "plain_name",
            reason: "of the cash flow over the forecast, and no dividend's",
        },
        Excused {
            term: Term::DividendGrowthRate,
            form: "growth rate",
            of: "setting dividend_discount_required_return",
            part: "meaning",
            reason: "the rate assumed for ever, and not the one a dividend grew at",
        },
        Excused {
            term: Term::DividendGrowthRate,
            form: "growth rate",
            of: "setting dividend_discount_growth_rate",
            part: "plain_name",
            reason: "the rate assumed for ever, and not the one a dividend grew at",
        },
        Excused {
            term: Term::DividendGrowthRate,
            form: "growth rate",
            of: "setting dividend_discount_growth_rate",
            part: "reason",
            reason: "of the economy a firm operates in, and no dividend's",
        },
        Excused {
            term: Term::Market,
            form: "market",
            of: "setting discounted_cash_flow_terminal_growth_rate",
            part: "source",
            reason: "in the name of the Federal Open Market Committee",
        },
        Excused {
            term: Term::Market,
            form: "market",
            of: "setting dividend_discount_growth_rate",
            part: "source",
            reason: "in the name of the Federal Open Market Committee",
        },
        Excused {
            term: Term::Multiple,
            form: "multiple",
            of: "setting relative_dividend_yield_years",
            part: "reason",
            reason: "several, said of market cycles, and no price set over a figure",
        },
    ],
};
