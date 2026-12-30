//! What a caller of analyze is given to read for a figure that is blank: each
//! reason and shape of one, each reason of the price source's, each rule that
//! seeks another period and the conditions every family meets, held through the
//! catalogue and the functions that finish a sentence alone.
//!
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`. Every filer, date,
//! split and failure here is invented.

use vfi_analyze::catalogue::{
    Place, Run, Told, Words, catalogue, price_reason_said, reason_said, unstated_said,
};
use vfi_contracts::analyze_store::{CoveredRange, Prices, Reason};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, Kind, Period, Resolution, Row, Rule, SetBy, SourceTag,
};
use vfi_contracts::fetch_analyze::{
    self, Answer, CloseCurrency, Crossing, SplitFactor, Splits, Unstated,
};

const FILING: &str = "0000000001-32-000001";
const FIRST_DAY: &str = "2031-04-01";
const LAST_DAY: &str = "2032-03-31";
const SPLIT_ON: &str = "2032-05-03";
const VALUED: &str = "2032-06-30";

/// The conditions whose constants stand in a file no family of metrics owns,
/// less the three of a division by zero.
const CONDITIONS: [&str; 7] = [
    "end_not_a_date",
    "not_a_year",
    "overlaps_another_year",
    "not_in_one_currency",
    "share_basis_date_not_a_date",
    "input_not_a_decimal",
    "start_not_a_date",
];

const RULES: [&str; 4] = [
    "opening_instant",
    "closing_instant",
    "preceding_year",
    "preceding_opening_instant",
];

fn over() -> Period {
    Period::Duration {
        start: FIRST_DAY.into(),
        end: LAST_DAY.into(),
    }
}

fn at() -> Period {
    Period::Instant {
        at: LAST_DAY.into(),
    }
}

fn rule() -> Rule {
    Rule {
        registry: "1".into(),
        id: "invented".into(),
    }
}

fn unknown() -> Resolution {
    Resolution::Unknown {
        attempted: Attempts::in_filings(
            Attempted::in_filing(FILING.into(), Attempt::that_ran(Vec::new())),
            Vec::new(),
        ),
    }
}

/// A row at `period` where every concept is `state`.
fn row(period: Period, state: &Resolution) -> Row {
    Row::at(period, std::array::from_fn(|_| state.clone()))
}

fn read_in(code: &str) -> Resolution {
    Resolution::Value {
        amount: "5".into(),
        set_by: SetBy::Read {
            source_tags: vec![SourceTag {
                taxonomy: "us-gaap".into(),
                tag: "WrittenForTheCase".into(),
                currency: Some(code.into()),
            }],
            filing: FILING.into(),
            rule: rule(),
            kept_beside: Vec::new(),
        },
    }
}

fn asserted() -> Resolution {
    Resolution::Value {
        amount: "5".into(),
        set_by: SetBy::Asserted {
            rule: rule(),
            filing: FILING.into(),
        },
    }
}

fn split() -> SplitFactor {
    SplitFactor {
        date: SPLIT_ON.into(),
        factor: "4.0".into(),
    }
}

/// A crossing that answers nothing, holds `splits` and states `currency`.
fn crossing(splits: Splits, currency: CloseCurrency) -> Crossing {
    Crossing {
        cik: "0000000001".into(),
        ticker: "INVENTED".into(),
        at_valuation_date: Answer::Absence {
            date_asked: VALUED.into(),
            reason: fetch_analyze::Reason::NoKey {},
        },
        at_earlier_dates: Vec::new(),
        splits,
        close_currency: currency,
    }
}

/// A crossing that holds one split and states its closes' currency.
fn stating() -> Crossing {
    crossing(
        Splits::Listed {
            factors: vec![split()],
        },
        CloseCurrency::Stated {
            code: "USD".into(),
            retrieved_from: "https://example.invalid/tickers.zip".into(),
        },
    )
}

/// A crossing whose split list is an absence and which states no currency.
fn silent() -> Crossing {
    crossing(
        Splits::Absence {
            reason: fetch_analyze::Reason::NoKey {},
        },
        CloseCurrency::Unstated {
            reason: Unstated::NoRow {},
        },
    )
}

/// `words` as one text, with each place it holds put in marks.
fn read(words: &Words, of: &str) -> String {
    let Words::Written(runs) = words else {
        panic!("{of} is not yet written");
    };
    runs.iter()
        .map(|run| match run {
            Run::Said(text) | Run::Term { words: text, .. } => text.to_string(),
            Run::Place(place) => format!("{{{place:?}}}"),
            Run::Quoted { .. } => panic!("{of} is given as a source's own words"),
        })
        .collect()
}

/// `reason` finished whole, as a reader is shown it.
fn told(reason: Option<Reason>) -> String {
    let reason = reason.expect("the case is a witness of the reason");
    let words = reason_said(&reason).expect("the catalogue holds what the reason names");
    let read = read(&words, &format!("{reason:?}"));
    assert!(!read.contains(['{', '}']), "{read}");
    read
}

/// Every entry this file is of.
fn entries() -> Vec<Told> {
    let catalogue = catalogue();
    let conditions = catalogue
        .conditions
        .into_iter()
        .filter(|condition| CONDITIONS.contains(&condition.name));
    catalogue
        .reasons
        .into_iter()
        .flat_map(|reason| [vec![reason.told], reason.shapes].concat())
        .chain(catalogue.price_reasons)
        .chain(catalogue.unstated_currencies)
        .chain(catalogue.rules)
        .chain(conditions)
        .collect()
}

#[test]
fn no_reason_shape_rule_or_condition_is_not_yet_written() {
    let entries = entries();
    assert_eq!(entries.len(), 7 + 9 + 8 + 2 + 4 + 7);
    for entry in &entries {
        read(&entry.said, entry.name);
        read(
            entry.account.as_ref().expect("the entry has an account"),
            entry.name,
        );
    }
    let catalogue = catalogue();
    let listed: Vec<&str> = catalogue.rules.iter().map(|rule| rule.name).collect();
    assert_eq!(listed, RULES);
    for condition in &catalogue.conditions {
        read(&condition.said, condition.name);
    }
}

#[test]
fn a_sentence_holds_a_place_for_each_thing_its_entry_carries_once() {
    for entry in entries() {
        let Words::Written(runs) = &entry.said else {
            panic!("{} is not yet written", entry.name);
        };
        let held: Vec<Place> = runs
            .iter()
            .filter_map(|run| match run {
                Run::Place(place) => Some(*place),
                Run::Said(_) | Run::Quoted { .. } | Run::Term { .. } => None,
            })
            .collect();
        assert_eq!(held, entry.carries, "{}", entry.name);
    }
}

#[test]
fn an_account_holds_no_place_and_is_no_repeat_of_its_sentence() {
    for entry in entries() {
        let account = read(
            entry.account.as_ref().expect("the entry has an account"),
            entry.name,
        );
        assert!(!account.contains('{'), "{}: {account}", entry.name);
        assert!(account.ends_with('.'), "{}: {account}", entry.name);
        assert_ne!(account, read(&entry.said, entry.name));
    }
}

#[test]
fn an_input_that_does_not_apply_and_one_that_could_not_be_read_are_told_apart() {
    let excluded = Concept::CurrentAssets
        .definition()
        .applies_to
        .excluding(Kind::Bank)
        .expect("a bank has no current assets");
    let bank = row(at(), &Resolution::NotApplicable { excluded });
    assert_eq!(
        told(Reason::input_not_applicable(&bank, Concept::CurrentAssets)),
        "An amount this figure needs does not apply to this kind of company: Current assets, \
         for the day 2032-03-31."
    );
    assert_eq!(
        told(Reason::input_unknown(
            &row(over(), &unknown()),
            Concept::NetIncome
        )),
        "An amount this figure needs could not be read: Net income from continuing operations, \
         for the time from 2031-04-01 to 2032-03-31."
    );
}

#[test]
fn a_period_not_found_is_said_with_the_one_sought() {
    let lead = "This figure is for the time from 2031-04-01 to 2032-03-31, and it also reads a \
                day or a year the tool did not find. ";
    for (rule, sought) in RULES.into_iter().zip([
        "Not found: the day before the period starts.",
        "Not found: the last day of the period.",
        "Not found: the year before, or a year further back that the figure reads.",
        "Not found: the day before the previous year starts.",
    ]) {
        assert_eq!(
            told(Some(Reason::no_period(over(), rule.into()))),
            [lead, sought].concat()
        );
    }
}

#[test]
fn a_missing_price_is_said_in_each_of_its_shapes() {
    let lead = "This figure needs a share price, and the tool has none to use. ";
    for (reason, shape) in [
        (
            Reason::not_asked(&Prices::NotAsked {}),
            "No price was looked up for this company when its figures were worked out.",
        ),
        (
            Reason::date_not_asked(&stating(), LAST_DAY),
            "The prices looked up for this company did not take in the one for 2032-03-31.",
        ),
        (
            Reason::answered_absent(&stating(), VALUED),
            "The answer for 2032-06-30 holds no price the tool can use.",
        ),
    ] {
        assert_eq!(told(reason), [lead, shape].concat());
    }
}

#[test]
fn a_share_basis_not_shown_is_said_in_each_of_its_shapes() {
    let lead = "The tool cannot show that the share price and the company's own amounts count \
                shares in the same way. ";
    let covered = CoveredRange {
        from: "2032-04-30".into(),
        through: VALUED.into(),
    };
    for (reason, shape) in [
        (
            Reason::splits_absent(&silent()),
            "The tool has no list of the company's splits from the price source.",
        ),
        (
            Some(Reason::not_covered(covered, LAST_DAY.into(), VALUED.into())),
            "The tool can see splits only from 2032-04-30 to 2032-06-30. That does not take in \
             both 2032-03-31, the day the company's amounts run to, and 2032-06-30, the day of \
             the price.",
        ),
        (
            Reason::split_within(&stating(), &split(), LAST_DAY.into(), VALUED.into()),
            "The price source lists a split on 2032-05-03, its factor given as 4.0. That is not \
             before both 2032-03-31, the day the company's amounts run to, and 2032-06-30, the \
             day of the price.",
        ),
    ] {
        assert_eq!(told(reason), [lead, shape].concat());
    }
}

#[test]
fn a_currency_not_shown_is_said_in_each_of_its_shapes() {
    let lead = "The tool cannot show that the company's amounts are in the same currency as the \
                share price. ";
    let net_income = Concept::NetIncome;
    for (reason, shape) in [
        (
            Reason::currency_differs(&stating(), &row(over(), &read_in("CAD")), net_income),
            "Not given in the currency of the price: Net income from continuing operations, for \
             the time from 2031-04-01 to 2032-03-31.",
        ),
        (
            Reason::currency_unstated(&row(over(), &asserted()), net_income),
            "No currency is stated for this amount: Net income from continuing operations, for \
             the time from 2031-04-01 to 2032-03-31.",
        ),
        (
            Reason::close_currency_unstated(&silent()),
            "The price source does not state one currency for the price.",
        ),
    ] {
        assert_eq!(told(reason), [lead, shape].concat());
    }
}

/// A condition's sentence, read whole inside the one of `declined`: those of
/// this file by their words, and every other the catalogue holds by its own.
#[test]
fn a_condition_is_read_whole_inside_its_reason() {
    let lead = "The tool gives no figure here. ";
    for (condition, said) in CONDITIONS.into_iter().zip([
        "The last day of the period is not given as a date the tool can read.",
        "This figure is only for a full year, and this period is not one.",
        "This year overlaps another full year the company gave amounts for, and the tool cannot \
         tell which one to use.",
        "The tool cannot show that the amounts this figure puts together are all in one \
         currency.",
        "A day the tool needs in order to check for splits is not given as a date it can read.",
        "An amount or a price this figure reads is not written as a number the tool can read.",
        "The first day of the period is not given as a date the tool can work from.",
    ]) {
        assert_eq!(
            told(Some(Reason::declined(condition.into()))),
            [lead, said].concat()
        );
    }
    for condition in &catalogue().conditions {
        assert_eq!(
            told(Some(Reason::declined(condition.name.into()))),
            [lead, &read(&condition.said, condition.name)].concat()
        );
    }
}

#[test]
fn each_reason_of_the_price_source_is_finished_with_what_it_carries() {
    for (reason, said) in [
        (
            fetch_analyze::Reason::NoKey {},
            "No key for the price source was given.",
        ),
        (
            fetch_analyze::Reason::KeyNotAHeaderValue {},
            "The key given for the price source cannot be sent.",
        ),
        (
            fetch_analyze::Reason::AllowanceSpent {
                allowance: "invented requests per day".into(),
            },
            "The tool has used up what it may ask of the price source: invented requests per day.",
        ),
        (
            fetch_analyze::Reason::Refused { status: 503 },
            "The price source answered without giving prices, with status 503.",
        ),
        (
            fetch_analyze::Reason::Unreachable {
                why: "an invented failure".into(),
            },
            "The price source could not be reached. The cause, in technical words: an invented \
             failure",
        ),
        (
            fetch_analyze::Reason::Unreadable {
                why: "an invented answer".into(),
            },
            "The price source answered, and the tool could not read the answer. The cause, in \
             technical words: an invented answer",
        ),
        (
            fetch_analyze::Reason::NoClose {},
            "The price source's answer holds no price on or before the day asked for.",
        ),
        (
            fetch_analyze::Reason::CloseTooOld {
                last_traded: LAST_DAY.into(),
            },
            "The last price on or before the day asked for is too old to use. It is from \
             2032-03-31.",
        ),
    ] {
        let name = reason.published_name();
        assert_eq!(read(&price_reason_said(&reason), name), said);
    }
    for (unstated, said) in [
        (
            Unstated::NoRow {},
            "The price source's list of currencies has no entry for this company.",
        ),
        (
            Unstated::RowsDisagree {},
            "The price source's list gives more than one currency for the name this company \
             trades under.",
        ),
    ] {
        let name = unstated.published_name();
        assert_eq!(read(&unstated_said(unstated), name), said);
    }
}

/// The limit on how old a close may be is the price source's, and analyze
/// does not hold it.
#[test]
fn a_price_too_old_is_said_with_no_count_of_days() {
    let too_old = entries()
        .into_iter()
        .find(|entry| entry.name == "close_too_old")
        .expect("the catalogue gives the reason");
    let account = too_old.account.as_ref().expect("the entry has an account");
    for words in [&too_old.said, account] {
        let said = read(words, too_old.name);
        assert!(!said.contains(|c: char| c.is_ascii_digit()), "{said}");
        assert!(!said.contains("week"), "{said}");
    }
}
