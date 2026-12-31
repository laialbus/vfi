//! Enterprise value, formed once, here: market capitalisation plus net debt,
//! the market's value of the common shares plus short-term and long-term debt
//! less cash and equivalents and short-term investments. Every metric that
//! reads it reads it from this module, and none writes the addition itself:
//! `enterprise_value_to_ebit` and `enterprise_value_to_ebitda`. What it is,
//! what it does not count and which metrics read it is
//! `docs/adr/enterprise-value-and-its-multiples.md`'s, under the method
//! version.
//!
//! It writes one addition and nothing else. The market capitalisation is what
//! [`super::market_capitalisation`] gives and the net debt what `net_debt` in
//! [`super::capital`] gives, each form cited there, so neither the close
//! times the count nor any part of net debt is written here. Inside net debt
//! a `NotApplicable` `short_term_investments` contributes nothing, that
//! module's one exception as accepted, and nothing else does.
//!
//! What it does not count. The preferred claim: `preferred_equity` is not
//! read, so a filer silent on it has an enterprise value, and one that
//! carries the claim has an enterprise value understated by its carrying
//! amount. Non-controlling interests: v2 carries no concept for them, so a
//! filer that consolidates a subsidiary it does not wholly own has an
//! enterprise value short of the part it does not own. Each makes a multiple
//! of enterprise value read low, which flatters, and nothing measures either.
//!
//! It is no metric of the method and is handed over nowhere: it has no
//! catalogue entry, and no name crosses `analyze-store` for it. As a
//! metric it would need a unit of currency, which the record names,
//! `Currency`, and leaves open.
//!
//! It is formed at each instant its inputs were read at, before any mean, so
//! an averaged enterprise value is the average of the term. Its reader makes
//! the five balances' reads and the price read, and the term's reasons are
//! theirs: no outcome says the term was absent.

use vfi_contracts::analyze_store::Reasons;

use super::capital::net_debt;
use super::market_capitalisation::market_capitalisation;
use super::reading::Reads;
use crate::arithmetic::Number;
use crate::settings::sources::survey_cited;
use crate::terms::Term;
use crate::words::{Part, Piece, Sentence};

// E, here and below, is `docs/adr/enterprise-value-and-its-multiples.md`.

/// The averaged enterprise value a multiple divides is zero or below. The
/// multiple asks this, of the average, and the term does not: an enterprise
/// value below zero at one instant and above at the other gives a figure
/// where their average is above zero.
///
/// No copy opened states either multiple at such an enterprise value, and
/// the decision is `docs/adr/enterprise-value-and-its-multiples.md`'s own.
/// At zero the multiple is zero whatever the earnings are. Below zero it
/// orders filers backwards: of two with the same negative enterprise value,
/// the one earning more has the multiple nearer zero and sorts as the dearer.
/// A negative enterprise value is no price paid, the buyer being handed more
/// cash than the firm costs, so it is no multiple of earnings. The cost: a
/// filer priced at or below its net cash is absent, found by its reason and
/// not by its rank.
pub(super) const NON_POSITIVE_ENTERPRISE_VALUE: &str = "non_positive_enterprise_value";

pub(super) const NON_POSITIVE_ENTERPRISE_VALUE_SAID: Sentence = Sentence {
    name: NON_POSITIVE_ENTERPRISE_VALUE,
    carries: &[],
    // Follows from the definition: for which company the figure is blank. E,
    // "A negative enterprise value is a value of the term."
    said: Part::Written(&[Piece::Said(
        "On average over the year, the company's cash and short-term investments came to as much \
         as the price of its shares and its debt together, or more.",
    )]),
    // E, "The `declined` conditions", "An enterprise value of zero or below
    // is a condition, and not a signed figure."
    account: Some(Part::Written(&[
        WHAT_ENTERPRISE_VALUE_IS,
        Piece::Said(
            "Here that came to zero or below, so a buyer would be handed at least as much cash as \
             the company costs. That is worth knowing, but it is no price paid for what the \
             company earned. At zero the figure would say nothing of the earnings. Below zero it \
             would put companies in the wrong order in a list.",
        ),
    ])),
};

// Words the two multiples share.

/// E, "Which instants the count and net debt are read at", "The rule's reason
/// does not fit.": "what a buyer pays for the firm at the valuation date: the
/// market value of the equity then, plus the debt taken on, less the cash
/// acquired."
pub(super) const WHAT_ENTERPRISE_VALUE_IS: Piece = Piece::Shared(&[
    Piece::Said("What it would take to buy a whole company at its "),
    Piece::Term {
        words: "share price",
        of: Term::SharePrice,
    },
    Piece::Said(" is the price of all its "),
    Piece::Term {
        words: "common shares",
        of: Term::Common,
    },
    Piece::Said(", plus the "),
    Piece::Term {
        words: "debt",
        of: Term::Debt,
    },
    Piece::Said(" the buyer takes on, less the cash and "),
    Piece::Term {
        words: "short-term investments",
        of: Term::ShortTermInvestments,
    },
    Piece::Said(" the buyer gets. That is called its "),
    Piece::Term {
        words: "enterprise value",
        of: Term::EnterpriseValue,
    },
    Piece::Said(". "),
]);

/// The survey, page 60: the author's account of a low figure of either
/// multiple, and his caution in the same sentence.
pub(super) const A_LOWER_MULTIPLE: Piece = Piece::Shared(&[
    Piece::Quoted {
        words: "While, as a buyer of the equity or the firm, a lower multiple is better than a \
                higher one, these multiples will be affected by the growth potential and risk of \
                the business being acquired.",
        cited: survey_cited!("60"),
    },
    Piece::Beside(&[Term::Equity, Term::Multiple]),
]);

/// `docs/adr/market-capitalisation-and-the-equity-multiples.md`, "The one
/// reason.", for what a multiple is.
pub(super) const WHAT_A_MULTIPLE_IS: Piece = Piece::Shared(&[
    Piece::Said(" A "),
    Piece::Term {
        words: "multiple",
        of: Term::Multiple,
    },
    Piece::Said(
        " is a figure like this one, the price paid for each $1 of something a company reports. ",
    ),
]);

/// `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`, its Decision
/// review, the third condition.
pub(super) const WHICH_LIES_BEHIND_IT: Piece =
    Piece::Said(" The tool does not know which of these lies behind a company's figure.");

/// E, "What no check can see", "The claims v2 does not carry."; and the
/// chapter, page 47, for a company owned in part.
pub(super) const OWNED_IN_PART: Piece = Piece::Shared(&[
    Piece::Said(
        "A company that owns most of another, but not all of it, reads low. All of the other \
         company's ",
    ),
    Piece::Term {
        words: "earnings",
        of: Term::Earnings,
    },
    Piece::Said(" are counted, but only the part of its worth that belongs to the company. "),
]);

/// E, "Non-controlling interests are not counted", its last item; and the
/// chapter, page 46.
pub(super) const A_SMALLER_HOLDING: Piece = Piece::Shared(&[
    Piece::Said("A company that owns a smaller part of another, whose "),
    Piece::Term {
        words: "earnings",
        of: Term::Earnings,
    },
    Piece::Said(" are not counted in its own, reads high. "),
]);

/// E, "The preferred claim is not counted", and "By kind".
pub(super) const PREFERRED_IS_NOT_COUNTED: Piece = Piece::Shared(&[
    Piece::Term {
        words: "Preferred stock",
        of: Term::PreferredStock,
    },
    Piece::Said(", which ranks ahead of "),
    Piece::Term {
        words: "common stock",
        of: Term::Common,
    },
    Piece::Said(", is not counted, so a company that has some reads low. A company whose "),
    Piece::Term {
        words: "filings",
        of: Term::Filing,
    },
    Piece::Said(" say nothing of preferred stock still has a figure. "),
]);

/// E, "What no check can see", "The claims v2 does not carry."
pub(super) const PENSIONS_AND_LEASES: Piece = Piece::Shared(&[
    Piece::Said(
        "Pensions and health care the company has promised and not yet paid for are left out, and \
         that makes the figure read low. What the company owes on operating leases is left out \
         too. Their cost is already taken off its ",
    ),
    Piece::Term {
        words: "operating income",
        of: Term::OperatingIncome,
    },
    Piece::Said(
        ", but a company that leases still does not compare with one that borrows to buy. ",
    ),
]);

/// E, "Enterprise value, formed once", what it says each netting costs.
pub(super) const ALL_CASH_IS_TAKEN_OFF: Piece = Piece::Shared(&[
    Piece::Said(
        "All of the company's cash is taken off, even the cash it needs to run, and that makes \
         the figure read low. Investments it does not class as ",
    ),
    Piece::Term {
        words: "short-term",
        of: Term::ShortTermInvestments,
    },
    Piece::Said(" are not taken off, and that makes it read high. "),
]);

/// E, "Debt is at its carrying amount.", its cost.
pub(super) const DEBT_AS_THE_BOOKS_HAVE_IT: Piece = Piece::Shared(&[
    Piece::Term {
        words: "Debt",
        of: Term::Debt,
    },
    Piece::Said(" stands as the "),
    Piece::Term {
        words: "balance sheet",
        of: Term::BalanceSheet,
    },
    Piece::Said(
        " has it, and not as it would sell for. Where the debt of a company in trouble would sell \
         for less, the figure reads high. Where debt would sell for more, it reads low. ",
    ),
]);

/// E, "Which instants the count and net debt are read at", "What it costs".
pub(super) const DEBT_AND_CASH_ARE_AVERAGES: Piece = Piece::Shared(&[
    Piece::Said("The "),
    Piece::Term {
        words: "debt",
        of: Term::Debt,
    },
    Piece::Said(
        " and the cash are averages of the start and the end of the year too. Where debt, less \
         cash, rose in the year, the figure reads low, and where it fell, high. ",
    ),
]);

/// Follows from the definition: for which company the figure is blank. E, "By
/// kind".
pub(super) const BLANK_WITHOUT_THE_BALANCES: Piece = Piece::Shared(&[
    Piece::Said("There is no figure either where the "),
    Piece::Term {
        words: "filings",
        of: Term::Filing,
    },
    Piece::Said(" do not give the "),
    Piece::Term {
        words: "shares",
        of: Term::Share,
    },
    Piece::Said(", the "),
    Piece::Term {
        words: "debt",
        of: Term::Debt,
    },
    Piece::Said(
        " and the cash at both ends of the year. Where they say nothing of debt, the tool does \
         not read that as none, so a company with no debt at all can be blank. There is none for ",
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
    Piece::Said(" and "),
    Piece::Term {
        words: "investment companies",
        of: Term::InvestmentCompany,
    },
    Piece::Said(", for which the tool reads no "),
    Piece::Term {
        words: "operating income",
        of: Term::OperatingIncome,
    },
    Piece::Said(". A property trust ("),
    Piece::Term {
        words: "REIT",
        of: Term::Reit,
    },
    Piece::Said(") has one, with no "),
    Piece::Term {
        words: "short-term investments",
        of: Term::ShortTermInvestments,
    },
    Piece::Said(" taken off, so it reads high where it holds some. "),
]);

/// E, "Where no source fixes a form, an instant or a condition".
pub(super) const THE_TOOLS_OWN_CHOICES: Piece = Piece::Shared(&[
    Piece::Said("Taking the "),
    Piece::Term {
        words: "debt",
        of: Term::Debt,
    },
    Piece::Said(" as the "),
    Piece::Term {
        words: "balance sheet",
        of: Term::BalanceSheet,
    },
    Piece::Said(" has it, taking off "),
    Piece::Term {
        words: "short-term investments",
        of: Term::ShortTermInvestments,
    },
    Piece::Said(" beside the cash, and averaging the "),
    Piece::Term {
        words: "shares",
        of: Term::Share,
    },
    Piece::Said(
        ", the debt and the cash over the year are the tool's own choices. The form is one \
         author's account.",
    ),
]);

/// Enterprise value at each instant its inputs were read at: the market
/// capitalisation [`market_capitalisation`] gives for `close` and
/// `shares_outstanding` there, plus the net debt [`net_debt`] gives for the
/// four balances there; or the first of the market capitalisation term's two
/// conditions that holds. The term adds no condition to those two. It gives a
/// number with its sign: an enterprise value of zero or below, a filer
/// holding more cash and investments than its market capitalisation and debt
/// together, is a value of the term.
///
/// Source of the form: the chapter
/// [`super::price_to_earnings_per_share::earnings_multiples_cited`] names,
/// once, read again on 2026-12-30. Page
/// 46: "The enterprise value to EBITDA multiple relates the total market
/// value of the firm, net of cash, to the earnings before interest, taxes and
/// depreciation of the firm." The equation beneath it is set as an object
/// whose words the extraction prints one to a line: `Market`, `Value`, `of`,
/// `Equity`, `+`, `Market`, `Value`, `of`, `-Debt`, `Cash`, over `EBITDA`,
/// the minus sign extracted ahead of the word it follows. Read with the
/// sentence's "net of cash", the numerator is the market value of equity plus
/// the market value of debt less cash.
///
/// The netting, on the same page: "Since the interest income from the cash is
/// not counted as part of the EBITDA, not netting out the cash will result in
/// an overstatement of the true value to EBITDA multiple." v2's
/// `operating_income` excludes interest and investment income, so the reason
/// reaches the securities that earn that income.
///
/// Debt at what is outstanding, page 47: "The market value of equity at
/// Segovia is $1,529 million and the consolidated debt outstanding at the
/// firm is $500 million.", which page 48 works as `1529`, `+`, `500` and `0`
/// over `500`.
///
/// Non-controlling interests left out, which no check can see. Page 46: "When
/// a holding is categorized as a minority holding, the operating income of a
/// firm does not reflect the income from the holding." Page 47, of a majority
/// holding that is consolidated: "The EBITDA includes 100% of the EBITDA of
/// the holding, but the numerator reflects only the percentage (not 100%) of
/// the holding that belongs to the firm. Thus, the value to EBITDA will be
/// too low, leading it to be categorized as an undervalued stock."
///
/// Beside it, the survey [`survey_cited`] names, once, read again the same
/// day. Page
/// 29, for `short_term_investments` netted beside cash: "The most common of
/// the non-operating assets is cash and marketable securities". The same
/// page, which names no preferred claim, and no check can see what the claim
/// left out costs: "The non-equity claims that have to be subtracted out
/// include not only all debt, but all capitalized leases as well as unfunded
/// pension plan and health care obligations."
///
/// What no source fixes, and the record decides: debt at its carrying amount,
/// where the chapter's equation sets its market value and v2 carries none;
/// `short_term_investments` netted beside cash, against the chapter's one
/// word "Cash"; and that the preferred claim is not counted.
pub(super) fn enterprise_value(
    close: &Number,
    shares_outstanding: &Reads,
    short_term_debt: &Reads,
    long_term_debt: &Reads,
    cash_and_equivalents: &Reads,
    short_term_investments: &Reads,
) -> Result<Reads, Reasons> {
    Ok(market_capitalisation(close, shares_outstanding)?.with(
        &net_debt(
            short_term_debt,
            long_term_debt,
            cash_and_equivalents,
            short_term_investments,
        ),
        Number::plus,
    ))
}

#[cfg(test)]
mod tests {
    use vfi_contracts::analyze_store::{Reason, Reasons};
    use vfi_contracts::canonical_concepts::{Concept, Period, Resolution, Row, Rule, SetBy};
    use vfi_contracts::fetch_analyze::{Answer, CloseCurrency, Crossing, Splits};

    use super::{NON_POSITIVE_ENTERPRISE_VALUE, enterprise_value};
    use crate::date::START_NOT_A_DATE;
    use crate::metrics::capital::NOTHING_WHERE_NOT_APPLICABLE;
    use crate::metrics::discounted_cash_flow_margin_of_safety::NON_POSITIVE_CLOSE;
    use crate::metrics::market_capitalisation::NON_POSITIVE_SHARES_OUTSTANDING;
    use crate::metrics::reading::price::beside_the_close;
    use crate::metrics::reading::{Computing, Reading, reads_with_nothing};
    use crate::metrics::{DERIVATIONS, Derivation, Entry, Shape, Unit};
    use crate::settings::Settings;
    use crate::words::Part;

    const OPENING: &str = "2023-12-31";

    const CLOSING: &str = "2024-12-31";

    const VALUATION: &str = "2025-06-30";

    /// The term as a reader that averages forms it over a year, and asks
    /// nothing of it: the mean of the term at the year's two instants, with
    /// its sign.
    const AVERAGED: Derivation = Derivation {
        entry: Entry {
            name: "averaged_term",
            meaning: "Market capitalisation plus net debt at each of the year's two instants, \
                      averaged.",
            meaning_terms: &[],
            plain_name: Part::NotYetWritten,
            measures: Part::NotYetWritten,
            high: Part::NotYetWritten,
            low: Part::NotYetWritten,
            misleads: Part::NotYetWritten,
            source: Part::NotYetWritten,
            unit: Unit::Multiple,
            read_as: None,
            stated_at: Shape::Duration,
            inputs: &[
                Concept::SharesOutstanding,
                Concept::ShortTermDebt,
                Concept::LongTermDebt,
                Concept::CashAndEquivalents,
                Concept::ShortTermInvestments,
            ],
            conditions: &[
                NON_POSITIVE_CLOSE,
                NON_POSITIVE_SHARES_OUTSTANDING,
                START_NOT_A_DATE,
            ],
        },
        readings: &[Some(Reading::Averaged); 5],
        derived: |computing| {
            let (
                [
                    shares_outstanding,
                    short_term_debt,
                    long_term_debt,
                    cash_and_equivalents,
                    short_term_investments,
                ],
                close,
            ) = beside_the_close(
                reads_with_nothing(computing, &AVERAGED, NOTHING_WHERE_NOT_APPLICABLE),
                computing.close_at_valuation_date(),
            )?;
            Ok(enterprise_value(
                &close,
                &shares_outstanding,
                &short_term_debt,
                &long_term_debt,
                &cash_and_equivalents,
                &short_term_investments,
            )?
            .mean())
        },
    };

    fn value(amount: &str) -> Resolution {
        Resolution::Value {
            amount: amount.into(),
            set_by: SetBy::Asserted {
                rule: Rule {
                    registry: "1".into(),
                    id: "asserted".into(),
                },
                filing: "0000320193-25-000079".into(),
            },
        }
    }

    /// A row at `period` stating the count, the two debts, cash and
    /// short-term investments as given, and every other concept a value the
    /// term does not read.
    fn row(period: Period, balances: [&str; 5]) -> Row {
        Row::at(
            period,
            std::array::from_fn(|at| {
                value(
                    AVERAGED
                        .entry
                        .inputs
                        .iter()
                        .position(|input| *input == Concept::ALL[at])
                        .map_or("7", |input| balances[input]),
                )
            }),
        )
    }

    fn traded(date: &str, close: &str) -> Answer {
        Answer::Price {
            date_asked: date.into(),
            trading_date: date.into(),
            close: close.into(),
            retrieved_from: "https://example.invalid/prices".into(),
        }
    }

    /// The averaged term over 2024, its five balances being `opening` and
    /// `closing` at the year's two instants, beside the preset crossing
    /// closing at `close`.
    fn averaged(opening: [&str; 5], closing: [&str; 5], close: &str) -> Result<Box<str>, Reasons> {
        let history = [
            row(
                Period::Duration {
                    start: "2024-01-01".into(),
                    end: CLOSING.into(),
                },
                ["7"; 5],
            ),
            row(Period::Instant { at: OPENING.into() }, opening),
            row(Period::Instant { at: CLOSING.into() }, closing),
        ];
        let crossing = Crossing {
            cik: "0000000001".into(),
            ticker: "VFI".into(),
            at_valuation_date: traded(VALUATION, close),
            at_earlier_dates: vec![traded(CLOSING, "50")],
            splits: Splits::Listed {
                factors: Vec::new(),
            },
            close_currency: CloseCurrency::Stated {
                code: "USD".into(),
                retrieved_from: "https://example.invalid/tickers.zip".into(),
            },
        };
        let settings = Settings::preset();
        (AVERAGED.derived)(&Computing::at(
            &history[0],
            &history,
            Some(&crossing),
            &settings,
        ))
        .map(|number| number.written())
    }

    fn declined(condition: &'static str) -> Result<Box<str>, Reasons> {
        Err(Reasons::of(Reason::declined(condition.into()), Vec::new()))
    }

    /// 60 × 90 + 100 + 900 − 300 − 100 is 6000 and 60 × 110 + 200 + 1300 −
    /// 400 − 100 is 7600, whose mean is 6800.
    #[test]
    fn an_averaged_term_is_the_average_of_market_capitalisation_plus_net_debt_at_each_instant() {
        assert_eq!(
            averaged(
                ["90", "100", "900", "300", "100"],
                ["110", "200", "1300", "400", "100"],
                "60"
            ),
            Ok("6800".into())
        );
    }

    /// Cash of 7900 and 6400 gives −1600 and 1600, cash of 7900 and 6600
    /// gives −1600 and 1400, and cash of 7900 and 8200 gives −1600 and −200.
    #[test]
    fn an_enterprise_value_of_zero_or_below_is_a_value_of_the_term_with_its_sign() {
        for (closing_cash, mean) in [("6400", "0"), ("6600", "-100"), ("8200", "-900")] {
            assert_eq!(
                averaged(
                    ["90", "100", "900", "7900", "100"],
                    ["110", "200", "1300", closing_cash, "100"],
                    "60"
                ),
                Ok(mean.into()),
                "{closing_cash}"
            );
        }
    }

    #[test]
    fn the_term_asks_the_market_capitalisation_terms_two_conditions_and_no_other() {
        for (close, count, condition) in [
            ("0", "110", NON_POSITIVE_CLOSE),
            ("-1", "0", NON_POSITIVE_CLOSE),
            ("60", "0", NON_POSITIVE_SHARES_OUTSTANDING),
            ("60", "-110", NON_POSITIVE_SHARES_OUTSTANDING),
        ] {
            assert_eq!(
                averaged(
                    ["90", "100", "900", "7900", "100"],
                    [count, "200", "1300", "7900", "100"],
                    close
                ),
                declined(condition),
                "{close} and {count}"
            );
        }
    }

    #[test]
    fn the_condition_is_named_as_the_record_names_it() {
        assert_eq!(
            NON_POSITIVE_ENTERPRISE_VALUE,
            "non_positive_enterprise_value"
        );
    }

    #[test]
    fn no_entry_is_named_for_enterprise_value_and_the_two_multiples_hold_its_characters() {
        let holding: Vec<&str> = DERIVATIONS
            .iter()
            .map(|derivation| derivation.entry.name)
            .filter(|name| name.contains("enterprise_value"))
            .collect();
        assert_eq!(
            holding,
            ["enterprise_value_to_ebit", "enterprise_value_to_ebitda"]
        );
    }
}
