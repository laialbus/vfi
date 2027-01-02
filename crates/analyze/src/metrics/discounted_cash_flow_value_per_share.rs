//! The discounted cash flow value per share: a year's free cash flow grown
//! over the forecast years and then for ever, discounted to the year's close,
//! less the average of net debt at the instants the year opens and closes at,
//! per diluted share. Its eight steps, its settings, its conditions and how
//! its absence composes are
//! `docs/adr/discounted-cash-flow-and-margin-of-safety.md`'s, under the method
//! version.
//!
//! It is stated over a year, so at a duration that is not one it gives the
//! year test's one reason and makes no read. The base is the computing year's
//! flow alone, and no other year is read. Free cash flow is formed in
//! [`super::free_cash_flow`] and net debt in [`super::capital`], with
//! short-term investments the one term that contributes nothing where they
//! are `NotApplicable`. Neither the preferred claim nor non-controlling
//! interests is subtracted. A negative equity value is a figure with its
//! sign.
//!
//! Its one group, every amount it reads, each balance at both instants, is
//! `docs/adr/figures-in-two-currencies-without-a-price.md`'s, under the
//! method version, and is asked after the year test. The diluted share count
//! has no currency, and short-term investments read as nothing at an instant
//! are in no group.
//!
//! Source: the survey [`survey_cited`] names, once, for these comments and for
//! the source a reader is shown. Its printed page numbers match their
//! positions. The copy is 1,602,127 bytes and was read again on 2026-12-30.
//! Page 28: "The value of the firm, in the most general case, can be written
//! as the present value of expected free cashflows to the firm." The equation
//! that follows is set as an object the page's text does not carry: the sum
//! over the years of each year's flow over one plus the discount rate to the
//! power of the year. The same page: "If the firm reaches steady state after
//! n years and starts growing at a stable growth rate gn after that, the value
//! of the firm can be written as:", and the equation, carried the same way,
//! is the sum of each of the n years' flows discounted so, plus year n + 1's
//! flow over the discount rate less the stable growth rate, discounted by one
//! plus the discount rate to the power n. Year n + 1's flow is year n's grown
//! once at the terminal growth rate. Page 27, of the stable growth rate: "the
//! growth rate used in the model has to be less than or equal to the growth
//! rate in the economy". Page 29, the bridge: "To get from the value of
//! operating assets to the value of equity, we have to first incorporate the
//! value of non-operating assets that are owned by the firm and then subtract
//! out all non-equity claims that may be outstanding against the firm." and
//! "The most common of the non-operating assets is cash and marketable
//! securities".
//!
//! The flow is free cash flow, and not the flow to the firm, which page 29
//! calls "a pre-debt cashflow". Operating cash flow is after interest where
//! the filer classifies it in operations, as United States GAAP does
//! (Financial Accounting Standards Board, ASC Topic 230, *Statement of Cash
//! Flows*, not read from the workspace), and the bridge then subtracts the
//! net debt that bears it, so net interest is counted twice. For a filer that
//! pays more interest than it receives the value is understated by the
//! present value of its net interest; for one whose cash earns more than its
//! debt costs it is overstated by the same.
//!
//! For a `bank`, an `insurer` or an `investment_company` the figure is
//! computed and is not a valuation the source would make, whose page 15 says
//! "estimating capital expenditures and working capital for a bank, an
//! investment bank or an insurance company is difficult to do."

use std::cmp::Ordering;
use std::iter;

use vfi_contracts::analyze_store::Reasons;
use vfi_contracts::canonical_concepts::Concept;

use super::capital::{NOTHING_WHERE_NOT_APPLICABLE, net_debt};
use super::free_cash_flow::{FREE_CASH_FLOW_FORM, free_cash_flow};
use super::reading::currency::{NOT_IN_ONE_CURRENCY, in_one_currency};
use super::reading::year::{END_NOT_A_DATE, NOT_A_YEAR, OVERLAPS_ANOTHER_YEAR, year};
use super::reading::{read_at, reads_with_nothing};
use super::{Computing, Derivation, Entry, Reading, Shape, Unit, declined};
use crate::arithmetic::Number;
use crate::date::START_NOT_A_DATE;
use crate::settings::sources::survey_cited;
use crate::terms::Term;
use crate::words::{Dated, Example, Invented, Part, Piece, Sentence, Told};

// F, here and in the margin's file, is
// `docs/adr/discounted-cash-flow-and-margin-of-safety.md`. A page is one of the
// survey's.

/// F, "The settings", which every result records; and what the figure leaves
/// out, which is any price.
pub(super) const AN_ESTIMATE_AND_NO_PRICE: Piece = Piece::Shared(&[
    Piece::Said("It is an estimate under the rates chosen in the settings, and not a price the "),
    Piece::Term {
        words: "share",
        of: Term::Share,
    },
    Piece::Said(" will reach. "),
]);

/// The plain-words record's review, its third condition.
pub(super) const HIGH_NOT_KNOWN: Piece = Piece::Said(
    "Beyond that, the tool does not know how to read a high figure. What its sources warn of \
     stands under where it misleads.",
);

/// The same, of a low figure.
pub(super) const LOW_NOT_KNOWN: Piece = Piece::Said(
    "Beyond that, the tool does not know how to read a low figure. What its sources warn of \
     stands under where it misleads.",
);

/// The year the example is worked over, the margin's among them.
pub(super) const INVENTED_YEAR: Dated = Dated::Over("2024-01-01", "2024-12-31");

const INVENTED_OPENING: Dated = Dated::At("2023-12-31");

const INVENTED_CLOSING: Dated = Dated::At("2024-12-31");

pub(super) const INVENTED_CASH_BROUGHT_IN: Invented = Invented::Amount {
    of: Concept::OperatingCashFlow,
    at: INVENTED_YEAR,
    amount: "800",
};

pub(super) const INVENTED_SPENDING: Invented = Invented::Amount {
    of: Concept::CapitalExpenditure,
    at: INVENTED_YEAR,
    amount: "228",
};

pub(super) const INVENTED_DEBT: Invented = invented_balance(Concept::LongTermDebt, "1000");

pub(super) const INVENTED_CASH_HELD: Invented =
    invented_balance(Concept::CashAndEquivalents, "400");

pub(super) const INVENTED_SHARES: Invented = Invented::Amount {
    of: Concept::DilutedSharesWeightedAverage,
    at: INVENTED_YEAR,
    amount: "120",
};

const fn invented_balance(of: Concept, amount: &'static str) -> Invented {
    Invented::Amount {
        of,
        at: INVENTED_OPENING,
        amount,
    }
}

/// What the example says once of the whole year, and so does not show twice:
/// the balances at the year's close, and the two that are none.
pub(super) const INVENTED_ALL_YEAR: &[Invented] = &[
    Invented::Amount {
        of: Concept::LongTermDebt,
        at: INVENTED_CLOSING,
        amount: "1000",
    },
    Invented::Amount {
        of: Concept::CashAndEquivalents,
        at: INVENTED_CLOSING,
        amount: "400",
    },
    invented_balance(Concept::ShortTermDebt, "0"),
    Invented::Amount {
        of: Concept::ShortTermDebt,
        at: INVENTED_CLOSING,
        amount: "0",
    },
    invented_balance(Concept::ShortTermInvestments, "0"),
    Invented::Amount {
        of: Concept::ShortTermInvestments,
        at: INVENTED_CLOSING,
        amount: "0",
    },
];

/// Free cash flow over the year is zero or below. Grown at a positive rate an
/// outflow is a larger outflow for ever, and a zero flow is worth nothing, so
/// neither is a valuation.
pub(super) const NON_POSITIVE_FREE_CASH_FLOW: &str = "non_positive_free_cash_flow";

pub(super) const NON_POSITIVE_FREE_CASH_FLOW_SAID: Sentence = Sentence {
    name: NON_POSITIVE_FREE_CASH_FLOW,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Term {
            words: "Free cash flow",
            of: Term::FreeCashFlow,
        },
        Piece::Said(" for the year was zero or below."),
    ]),
    // F, "Free cash flow, formed once", in the words of `canonical-concepts`;
    // and F, "The `declined` conditions", "Why a non-positive base declines."
    account: Some(Part::Written(&[
        Piece::Term {
            words: "Free cash flow",
            of: Term::FreeCashFlow,
        },
        Piece::Said(
            " is the cash a company's business brings in, less what it spends on property, \
             equipment and software. This figure, or the estimate it rests on, supposes that one \
             year's free cash flow goes on for ever. With nothing left over, there is nothing to \
             value. With more going out than coming in, it would value a loss that never ends. One \
             year of heavy investment can cause this.",
        ),
    ])),
};

/// The discount rate less the terminal growth rate is zero or below. At zero
/// the perpetuity divides by zero, and below it the perpetuity has no finite
/// sum.
pub(super) const DISCOUNT_RATE_NOT_ABOVE_TERMINAL_GROWTH: &str =
    "discount_rate_not_above_terminal_growth";

pub(super) const DISCOUNT_RATE_NOT_ABOVE_TERMINAL_GROWTH_SAID: Sentence = Sentence {
    name: DISCOUNT_RATE_NOT_ABOVE_TERMINAL_GROWTH,
    carries: &[],
    // F, "The `declined` conditions", when it holds.
    said: Part::Written(&[
        Piece::Said("The "),
        Piece::Term {
            words: "discount rate",
            of: Term::DiscountRate,
        },
        Piece::Said(" is not above the "),
        Piece::Term {
            words: "growth rate",
            of: Term::TerminalGrowthRate,
        },
        Piece::Said(" set for the years after the "),
        Piece::Term {
            words: "forecast",
            of: Term::Forecast,
        },
        Piece::Said("."),
    ]),
    // F, "The derivation, in formula order", "The terminal value is a growing
    // perpetuity."; and "The settings", "The relation is a `declined`
    // condition, not a domain."
    account: Some(Part::Written(&[
        Piece::Said(
            "Both rates are settings, so this says nothing of the company. The estimate supposes \
             cash that grows for ever, and the ",
        ),
        Piece::Term {
            words: "discount rate",
            of: Term::DiscountRate,
        },
        Piece::Said(
            " is what makes cash that comes later count for less. If the cash grows as fast as \
             that or faster, the later years never come to count for less, and their total has no \
             limit. There is a figure again once the discount rate is above that ",
        ),
        Piece::Term {
            words: "growth rate",
            of: Term::TerminalGrowthRate,
        },
        Piece::Said("."),
    ])),
};

/// The diluted shares weighted over the year are zero or below. Zero is a
/// zero divisor, and a negative count is no count and would turn the value's
/// sign.
pub(super) const NON_POSITIVE_DILUTED_SHARES: &str = "non_positive_diluted_shares";

pub(super) const NON_POSITIVE_DILUTED_SHARES_SAID: Sentence = Sentence {
    name: NON_POSITIVE_DILUTED_SHARES,
    carries: &[],
    // Follows from the definition: for which company the figure is blank.
    said: Part::Written(&[
        Piece::Said("The number of "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(" for the year was zero or below."),
    ]),
    // F, "The per-share step".
    account: Some(Part::Written(&[
        Piece::Said("The estimate for the whole company is shared out among its "),
        Piece::Term {
            words: "shares",
            of: Term::Share,
        },
        Piece::Said(", counting "),
        Piece::Term {
            words: "options",
            of: Term::Options,
        },
        Piece::Said(" and "),
        Piece::Term {
            words: "convertibles",
            of: Term::Convertibles,
        },
        Piece::Said(
            " that would take a part of it. With no shares there is nothing to share it among. A \
             number of shares below zero is no count at all.",
        ),
    ])),
};

pub(super) const DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE: Derivation = Derivation {
    entry: Entry {
        name: "discounted_cash_flow_value_per_share",
        meaning: "The equity value per diluted share: free cash flow, operating cash flow less \
                  capital expenditure, over a year, grown for the forecast years at the forecast \
                  growth rate and then for ever at the terminal growth rate, discounted at the \
                  discount rate, less the average of net debt at the instants the year opens \
                  and closes at, per diluted share weighted over the year; the preferred claim \
                  and non-controlling interests are not subtracted. It records the four \
                  settings it is computed under: discounted_cash_flow_discount_rate, \
                  discounted_cash_flow_growth_rate, discounted_cash_flow_years and \
                  discounted_cash_flow_terminal_growth_rate.",
        meaning_terms: &[
            Term::EquityValue,
            Term::DilutedShares,
            Term::FreeCashFlow,
            Term::OperatingCashFlow,
            Term::CapitalExpenditure,
            Term::Forecast,
            Term::AssumedGrowthRate,
            Term::TerminalGrowthRate,
            Term::Discounted,
            Term::DiscountRate,
            Term::NetDebt,
            Term::Instant,
            Term::WeightedAverage,
            Term::PreferredClaim,
            Term::NonControllingInterests,
        ],
        // F, its title and "Two metrics".
        plain_name: Part::Written(&[Piece::Said("Discounted cash flow value per share")]),
        measures: Part::Written(&[
            // F, "Two metrics", "Free cash flow, formed once", "The
            // derivation, in formula order", "The bridge" and "The per-share
            // step".
            Piece::Said("An estimate of what one "),
            Piece::Term {
                words: "share",
                of: Term::Share,
            },
            Piece::Said(
                " is worth, made from the cash the company's business brings in. It starts from \
                 one year's ",
            ),
            Piece::Term {
                words: "free cash flow",
                of: Term::FreeCashFlow,
            },
            Piece::Said(
                ", which is that cash less what the company spends on property, equipment and \
                 software. It supposes that this goes on for ever, growing each year at rates \
                 chosen in the settings. Cash that comes later counts for less, by a yearly rate \
                 called the ",
            ),
            Piece::Term {
                words: "discount rate",
                of: Term::DiscountRate,
            },
            Piece::Said(". The company's "),
            Piece::Term {
                words: "debt",
                of: Term::Debt,
            },
            Piece::Said(
                ", less its cash, is then taken off, and the rest is shared out among its shares. ",
            ),
            AN_ESTIMATE_AND_NO_PRICE,
            // F, "The proof the implementing tasks bring", its first case, with
            // the same net debt held in two balances.
            Piece::Example(Example {
                said: &[
                    Told::Said("In a year, an invented company's business brings in $"),
                    Told::Shown(INVENTED_CASH_BROUGHT_IN),
                    Told::Said(" of cash, and it spends $"),
                    Told::Shown(INVENTED_SPENDING),
                    Told::Said(" on equipment. All year it owes $"),
                    Told::Shown(INVENTED_DEBT),
                    Told::Said(" and holds $"),
                    Told::Shown(INVENTED_CASH_HELD),
                    Told::Said(" of cash, with no "),
                    Told::Term {
                        words: "short-term investments",
                        of: Term::ShortTermInvestments,
                    },
                    Told::Said(". It has "),
                    Told::Shown(INVENTED_SHARES),
                    Told::Said(
                        " shares. At the settings the tool starts with, its value per share is $",
                    ),
                    Told::Result,
                    Told::Said("."),
                ],
                unshown: INVENTED_ALL_YEAR,
                at: INVENTED_YEAR,
            }),
            // F, "The settings", the presets.
            Piece::Said(" Those settings are growth of "),
            Piece::Preset("discounted_cash_flow_growth_rate"),
            Piece::Said(" a year for a "),
            Piece::Term {
                words: "forecast",
                of: Term::Forecast,
            },
            Piece::Said(" of "),
            Piece::Preset("discounted_cash_flow_years"),
            Piece::Said(" years, growth of "),
            Piece::Preset("discounted_cash_flow_terminal_growth_rate"),
            Piece::Said(" a year after that, and a discount rate of "),
            Piece::Preset("discounted_cash_flow_discount_rate"),
            Piece::Said(" a year. Each rate is "),
            Piece::Term {
                words: "a fraction of 1",
                of: Term::FractionOfOne,
            },
            Piece::Said("."),
        ]),
        high: Part::Written(&[
            // The form.
            Piece::Said("More "),
            Piece::Term {
                words: "free cash flow",
                of: Term::FreeCashFlow,
            },
            Piece::Said(", faster growth, a lower "),
            Piece::Term {
                words: "discount rate",
                of: Term::DiscountRate,
            },
            Piece::Said(", less "),
            Piece::Term {
                words: "debt",
                of: Term::Debt,
            },
            Piece::Said(" or fewer "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(" each make the figure higher. "),
            AN_ESTIMATE_AND_NO_PRICE,
            HIGH_NOT_KNOWN,
        ]),
        low: Part::Written(&[
            // The form; and F, "A negative equity value is a figure."
            Piece::Said("Less "),
            Piece::Term {
                words: "free cash flow",
                of: Term::FreeCashFlow,
            },
            Piece::Said(", slower growth, a higher "),
            Piece::Term {
                words: "discount rate",
                of: Term::DiscountRate,
            },
            Piece::Said(", more "),
            Piece::Term {
                words: "debt",
                of: Term::Debt,
            },
            Piece::Said(" or more "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(
                " each make the figure lower. Below 0, the company's debt, less its cash, comes to \
                 more than the estimate of what its ",
            ),
            Piece::Term {
                words: "cash flows",
                of: Term::CashFlow,
            },
            Piece::Said(" are worth. "),
            AN_ESTIMATE_AND_NO_PRICE,
            LOW_NOT_KNOWN,
        ]),
        misleads: Part::Written(&[
            // Page 6.
            Piece::Said(
                "Nobody can check this estimate against a right answer. Damodaran writes that ",
            ),
            Piece::Quoted {
                words: "none of us ever gets to see what the true intrinsic value of an asset is",
                cited: survey_cited!("6"),
            },
            // Page 27.
            Piece::Said(". It leans on the rates chosen. Of this way of "),
            Piece::Term {
                words: "valuing",
                of: Term::Valuation,
            },
            Piece::Said(" he writes: "),
            Piece::Quoted {
                words: "Like all stable growth models, this one is sensitive to assumptions about \
                        the expected growth rate",
                cited: survey_cited!("27"),
            },
            Piece::Beside(&[Term::AssumedGrowthRate]),
            // F, "What no check can see", "The terminal value's weight."
            Piece::Said(". The closer the "),
            Piece::Term {
                words: "growth rate",
                of: Term::TerminalGrowthRate,
            },
            Piece::Said(" after the "),
            Piece::Term {
                words: "forecast",
                of: Term::Forecast,
            },
            Piece::Said(" comes to the "),
            Piece::Term {
                words: "discount rate",
                of: Term::DiscountRate,
            },
            Piece::Said(", the larger the figure, and nothing limits how large. "),
            // F, "The presets and their reasons", and "Consequences",
            // "Harder", its last item.
            Piece::Said(
                "The tool starts every company at the same rates, whatever its own growth and \
                 risk. At those, a company's cash is taken to grow no faster than prices in \
                 general, so the figure is low for a company that grows faster. ",
            ),
            // F, "What no check can see", "One year's flow as the base."
            Piece::Said("The whole figure rests on one year's cash. A year of heavy spending on "),
            Piece::Term {
                words: "plant",
                of: Term::Plant,
            },
            Piece::Said(
                " and equipment gives a low figure or none, and the year after it can give a high \
                 one. ",
            ),
            // F, "The flow is free cash flow, and not the flow to the firm".
            Piece::Term {
                words: "Interest",
                of: Term::InterestExpense,
            },
            Piece::Said(
                " can count twice. Where a company takes the interest it pays out of the cash its \
                 business brings in, this figure is lower for the interest, and lower again for \
                 the ",
            ),
            Piece::Term {
                words: "debt",
                of: Term::Debt,
            },
            Piece::Said(
                " the interest is paid on. That makes it too low for a company that pays more \
                 interest than it receives, and too high for one whose cash earns more than its \
                 debt costs. ",
            ),
            // F, "The bridge", "Neither the preferred claim nor non-controlling
            // interests is subtracted."
            Piece::Said("Nothing is taken off for "),
            Piece::Term {
                words: "preferred stock",
                of: Term::PreferredStock,
            },
            Piece::Said(", which ranks ahead of "),
            Piece::Term {
                words: "common stock",
                of: Term::Common,
            },
            Piece::Said(
                ", for the part of a subsidiary that belongs to outside owners, or for pensions \
                 the company has promised and not yet paid for. Each of these makes the figure too \
                 high. ",
            ),
            // F, "The bridge", "Read as written".
            Piece::Said(
                "The debt and the cash are the average of the start and the end of the year. \
                 Where debt, less cash, rose in the year, the figure is too high, and where it \
                 fell, too low. ",
            ),
            // F, "By kind"; and page 15.
            Piece::Said("For a "),
            Piece::Term {
                words: "bank",
                of: Term::Bank,
            },
            Piece::Said(", an "),
            Piece::Term {
                words: "insurer",
                of: Term::Insurer,
            },
            Piece::Said(" or an "),
            Piece::Term {
                words: "investment company",
                of: Term::InvestmentCompany,
            },
            Piece::Said(
                " the tool still works the figure out, but it is not a valuation its sources would \
                 make. Damodaran writes that ",
            ),
            Piece::Quoted {
                words: "estimating capital expenditures and working capital for a bank, an \
                        investment bank or an insurance company is difficult to do",
                cited: survey_cited!("15"),
            },
            Piece::Beside(&[
                Term::CapitalExpenditure,
                Term::WorkingCapital,
                Term::InvestmentBank,
            ]),
            Piece::Said(". The tool does not know which way that makes the figure wrong. "),
            // F, "What no check can see", "The value at Y's close beside a
            // price at T."; and "Which periods".
            Piece::Said(
                "It is an estimate as of the end of its year, and is not brought up to today. It \
                 is worked out for a whole year alone, because a ",
            ),
            Piece::Term {
                words: "quarter",
                of: Term::Quarter,
            },
            Piece::Said("'s cash would be taken for a year's. "),
            // Follows from the definition: for which company it is blank. And
            // F, "No term contributes nothing.", and "Consequences", "Harder",
            // its first item.
            Piece::Said("There is no figure where "),
            Piece::Term {
                words: "free cash flow",
                of: Term::FreeCashFlow,
            },
            Piece::Said(
                " was zero or below, or where the discount rate is not above the growth rate after \
                 the forecast. There is none either where the ",
            ),
            Piece::Term {
                words: "filings",
                of: Term::Filing,
            },
            Piece::Said(" do not give an amount it needs, give no "),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(", or give the amounts in more than one "),
            Piece::Term {
                words: "currency",
                of: Term::Currency,
            },
            Piece::Said(
                ". Where they say nothing of debt, or of spending on property and equipment, the \
                 tool does not read that as none. It needs no ",
            ),
            Piece::Term {
                words: "share price",
                of: Term::SharePrice,
            },
            Piece::Said("."),
        ]),
        source: Part::Written(&[
            // Page 28.
            Piece::Said("Damodaran's survey of the ways to "),
            Piece::Term {
                words: "value a company",
                of: Term::Valuation,
            },
            Piece::Said(". It has the value of a company as "),
            Piece::Quoted {
                words: "the present value of expected free cashflows to the firm",
                cited: survey_cited!("28"),
            },
            Piece::Beside(&[Term::Flow]),
            // Page 4, "the value of an asset is the present value of the
            // expected cashflows on the asset, discounted back"; and page 29.
            Piece::Said(
                ". Present value is what money that comes later counts for now. To get from there \
                 to what the ",
            ),
            Piece::Term {
                words: "shares",
                of: Term::Share,
            },
            Piece::Said(" are worth, it says to "),
            Piece::Quoted {
                words: "subtract out all non-equity claims that may be outstanding against the \
                        firm",
                cited: survey_cited!("29"),
            },
            Piece::Beside(&[Term::Equity]),
            // Page 29; and F, "The flow is free cash flow, and not the flow to
            // the firm".
            Piece::Said(". Those are what others than the owners can claim, such as "),
            Piece::Term {
                words: "lenders",
                of: Term::Lender,
            },
            Piece::Said(". The tool differs from him in the cash it starts from. His is "),
            Piece::Quoted {
                words: "a pre-debt cashflow",
                cited: survey_cited!("29"),
            },
            Piece::Beside(&[Term::Debt, Term::CashFlow]),
            Piece::Said(", before any "),
            Piece::Term {
                words: "interest",
                of: Term::InterestExpense,
            },
            Piece::Said(" is paid. The tool's is "),
            Piece::Term {
                words: "free cash flow",
                of: Term::FreeCashFlow,
            },
            Piece::Said(", which the United States Securities and Exchange Commission says is "),
            FREE_CASH_FLOW_FORM,
            // F, "The bridge", and "The per-share step".
            Piece::Said(
                ". Averaging the debt and the cash over the year, and which count of shares to \
                 use, are the tool's own choices. The form is one author's account.",
            ),
        ]),
        unit: Unit::CurrencyPerShare,
        read_as: None,
        stated_at: Shape::Duration,
        inputs: &[
            Concept::OperatingCashFlow,
            Concept::CapitalExpenditure,
            Concept::ShortTermDebt,
            Concept::LongTermDebt,
            Concept::CashAndEquivalents,
            Concept::ShortTermInvestments,
            Concept::DilutedSharesWeightedAverage,
        ],
        conditions: &[
            NOT_IN_ONE_CURRENCY,
            NON_POSITIVE_FREE_CASH_FLOW,
            DISCOUNT_RATE_NOT_ABOVE_TERMINAL_GROWTH,
            NON_POSITIVE_DILUTED_SHARES,
            START_NOT_A_DATE,
            END_NOT_A_DATE,
            NOT_A_YEAR,
            OVERLAPS_ANOTHER_YEAR,
        ],
    },
    readings: &[
        None,
        None,
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        Some(Reading::Averaged),
        None,
    ],
    derived: discounted_cash_flow_value_per_share,
};

/// The year test, then every read, then the one-currency rule, then the
/// three conditions in formula order, then the eight steps.
fn discounted_cash_flow_value_per_share(computing: &Computing) -> Result<Number, Reasons> {
    year(computing).map_err(|reason| Reasons::of(reason, Vec::new()))?;
    let [
        operating_cash_flow,
        capital_expenditure,
        short_term_debt,
        long_term_debt,
        cash_and_equivalents,
        short_term_investments,
        diluted_shares_weighted_average,
    ] = reads_with_nothing(
        computing,
        &DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE,
        NOTHING_WHERE_NOT_APPLICABLE,
    )?;
    in_one_currency(&[&read_at(computing, &DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE)])?;
    let settings = computing.settings();
    let discount_rate = settings.discounted_cash_flow_discount_rate();
    let terminal_growth_rate = settings.discounted_cash_flow_terminal_growth_rate();

    let base = free_cash_flow(&operating_cash_flow.mean(), &capital_expenditure.mean());
    if base.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_FREE_CASH_FLOW));
    }
    let spread = discount_rate.minus(terminal_growth_rate);
    if spread.sign() != Ordering::Greater {
        return Err(declined(DISCOUNT_RATE_NOT_ABOVE_TERMINAL_GROWTH));
    }
    let diluted_shares = diluted_shares_weighted_average.mean();
    if diluted_shares.sign() != Ordering::Greater {
        return Err(declined(NON_POSITIVE_DILUTED_SHARES));
    }

    let growth = Number::one().plus(settings.discounted_cash_flow_growth_rate());
    let discount = Number::one().plus(discount_rate);
    let present = |flow: &Number, discounting: &Number| {
        flow.divided(discounting)
            .expect("one plus a discount rate above zero is above one")
    };

    // Each pass is year t, from one to n: (1 + g)ᵗ and (1 + r)ᵗ as the running
    // product of the year before's, and the sum of Fₜ ÷ (1 + r)ᵗ so far.
    let (grown, discounting, forecast) =
        iter::repeat_n((), settings.discounted_cash_flow_years().get()).fold(
            (Number::one(), Number::one(), Number::zero()),
            |(grown, discounting, forecast), ()| {
                let grown = grown.times(&growth);
                let discounting = discounting.times(&discount);
                let forecast = forecast.plus(&present(&base.times(&grown), &discounting));
                (grown, discounting, forecast)
            },
        );
    let terminal_value = base
        .times(&grown)
        .times(&Number::one().plus(terminal_growth_rate))
        .divided(&spread)
        .expect("the discount rate is above the terminal growth rate");
    let value_of_operations = forecast.plus(&present(&terminal_value, &discounting));

    let equity_value = value_of_operations.minus(
        &net_debt(
            &short_term_debt,
            &long_term_debt,
            &cash_and_equivalents,
            &short_term_investments,
        )
        .mean(),
    );
    Ok(equity_value
        .divided(&diluted_shares)
        .expect("the diluted shares are above zero"))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::canonical_concepts::Concept;

    use super::DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE;
    use crate::arithmetic::INPUT_NOT_A_DECIMAL;
    use crate::metrics::{Shape, Unit};
    use crate::terms::Term;

    #[test]
    fn the_entry_states_the_metric_once() {
        let entry = &DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE.entry;
        assert_eq!(entry.name, "discounted_cash_flow_value_per_share");
        assert!(!entry.name.contains("common"));
        assert_eq!(entry.unit, Unit::CurrencyPerShare);
        assert_eq!(entry.stated_at, Shape::Duration);
        for term in [
            "free cash flow, operating cash flow less capital expenditure, over a year, grown \
             for the forecast years at the forecast growth rate and then for ever at the \
             terminal growth rate, discounted at the discount rate, less the average of net \
             debt at the instants the year opens and closes at, per diluted share weighted \
             over the year; the preferred claim and non-controlling interests are not \
             subtracted",
            "discounted_cash_flow_discount_rate",
            "discounted_cash_flow_growth_rate",
            "discounted_cash_flow_years",
            "discounted_cash_flow_terminal_growth_rate",
        ] {
            assert!(entry.meaning.contains(term), "{term}");
        }
        assert_eq!(
            entry.inputs,
            [
                Concept::OperatingCashFlow,
                Concept::CapitalExpenditure,
                Concept::ShortTermDebt,
                Concept::LongTermDebt,
                Concept::CashAndEquivalents,
                Concept::ShortTermInvestments,
                Concept::DilutedSharesWeightedAverage
            ]
        );
        for read in [Concept::PreferredEquity, Concept::SharesOutstanding] {
            assert!(!entry.inputs.contains(&read), "{read:?}");
        }
        assert_eq!(
            entry.declined().collect::<Vec<_>>(),
            [
                "not_in_one_currency",
                "non_positive_free_cash_flow",
                "discount_rate_not_above_terminal_growth",
                "non_positive_diluted_shares",
                "start_not_a_date",
                "end_not_a_date",
                "not_a_year",
                "overlaps_another_year",
                INPUT_NOT_A_DECIMAL
            ]
        );
    }

    /// Each stands in the meaning, in the order given.
    #[test]
    fn the_meaning_names_each_term_it_uses_and_no_other() {
        let entry = &DISCOUNTED_CASH_FLOW_VALUE_PER_SHARE.entry;
        let used = [
            ("equity value", Term::EquityValue),
            ("diluted share", Term::DilutedShares),
            ("free cash flow", Term::FreeCashFlow),
            ("operating cash flow", Term::OperatingCashFlow),
            ("capital expenditure", Term::CapitalExpenditure),
            ("forecast years", Term::Forecast),
            ("forecast growth rate", Term::AssumedGrowthRate),
            ("terminal growth rate", Term::TerminalGrowthRate),
            ("discounted", Term::Discounted),
            ("discount rate", Term::DiscountRate),
            ("net debt", Term::NetDebt),
            ("instants", Term::Instant),
            ("weighted over the year", Term::WeightedAverage),
            ("preferred claim", Term::PreferredClaim),
            ("non-controlling interests", Term::NonControllingInterests),
        ];
        assert_eq!(entry.meaning_terms, used.map(|(_, term)| term));
        let mut from = 0;
        for (words, _) in used {
            let at = entry.meaning[from..].find(words).expect(words);
            from += at;
        }
    }
}
