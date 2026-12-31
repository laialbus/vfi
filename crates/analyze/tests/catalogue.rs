//! The catalogue as a caller of analyze has it: what it states, that it is
//! made the same each time it is asked for, and that a reason handed in
//! comes back as its sentence whole or as not yet written.
//!
//! `docs/adr/where-the-plain-words-of-a-figure-are-kept.md`.

use vfi_analyze::catalogue::{
    Catalogue, ExplainedBy, Place, Run, Shape, Unheld, Unit, Words, apart_said, price_reason_said,
    reason_said, series_named, undrawn_said, unstated_said,
};
use vfi_analyze::rank::{Struck, Why};
use vfi_analyze::settings::ShownDigits;
use vfi_analyze::{
    Codes, Figure, SeriesOf, Settings, Written, catalogue, metric_names, places, shorter,
};
use vfi_contracts::analyze_store::Reason;
use vfi_contracts::canonical_concepts::{self, Concept, Period, SourceTag};
use vfi_contracts::fetch_analyze::{self, Unstated};

fn year() -> Period {
    Period::Duration {
        start: "2024-01-01".into(),
        end: "2024-12-31".into(),
    }
}

#[test]
fn the_catalogue_is_made_the_same_each_time_it_is_asked_for() {
    let first: Catalogue = catalogue();
    assert_eq!(first, catalogue());
}

#[test]
fn it_states_every_metric_the_method_computes_in_the_methods_order() {
    let catalogue = catalogue();
    let names: Vec<&str> = catalogue.metrics.iter().map(|metric| metric.name).collect();
    assert_eq!(names, metric_names().collect::<Vec<_>>());

    for metric in &catalogue.metrics {
        assert!(!metric.meaning.is_empty(), "{}", metric.name);
        assert!(!metric.inputs.is_empty(), "{}", metric.name);
        assert!(!metric.conditions.is_empty(), "{}", metric.name);
        assert!(
            catalogue
                .shapes
                .iter()
                .any(|said| said.shape == metric.stated_at),
            "{}",
            metric.name
        );
        assert!(
            catalogue.units.iter().any(|said| said.unit == metric.unit),
            "{}",
            metric.name
        );
        for input in &metric.inputs {
            assert!(
                catalogue.concepts.contains(input),
                "{} reads {:?}",
                metric.name,
                input.concept
            );
        }
        for condition in &metric.conditions {
            assert!(
                catalogue.conditions.contains(condition),
                "{} names {}",
                metric.name,
                condition.name
            );
        }
    }
}

#[test]
fn it_states_every_concept_of_the_vocabulary_and_every_setting_a_result_records() {
    let catalogue = catalogue();
    let concepts: Vec<Concept> = catalogue
        .concepts
        .iter()
        .map(|input| input.concept)
        .collect();
    assert_eq!(concepts, Concept::ALL);

    // The names a result records are the hand-over's premises, which no
    // call is made for here: each setting's own constructor is named for it.
    let settings: Vec<&str> = catalogue
        .settings
        .iter()
        .map(|setting| &*setting.name)
        .collect();
    assert_eq!(
        settings,
        [
            "dividend_streak_years",
            "discounted_cash_flow_discount_rate",
            "discounted_cash_flow_growth_rate",
            "discounted_cash_flow_years",
            "discounted_cash_flow_terminal_growth_rate",
            "dividend_growth_years",
            "dividend_discount_required_return",
            "dividend_discount_growth_rate",
            "dividend_discount_base_years",
            "relative_dividend_yield_years",
            "graham_aaa_bond_yield",
        ]
    );
    let refused = Settings::preset()
        .with_dividend_streak_years(0)
        .expect_err("zero years are outside the domain");
    assert_eq!(catalogue.settings[0].domain, refused.domain());
}

#[test]
fn it_says_how_a_figure_is_shown_as_the_shorter_form_writes_one() {
    let catalogue = catalogue();
    assert_eq!(catalogue.shown.digits, ShownDigits::preset());
    assert!(ShownDigits::of(catalogue.shown.full_digits).is_ok());
    assert!(ShownDigits::of(catalogue.shown.full_digits + 1).is_err());

    for metric in &catalogue.metrics {
        let form = shorter("3", Figure::Metric(metric.name), catalogue.shown.digits)
            .expect("the catalogue holds the metric");
        assert_eq!(
            metric.shortened,
            form.characters() != "3",
            "{}",
            metric.name
        );
    }
}

/// Whether a sentence handed back is whole: not yet written, or words with
/// no place left in them.
fn whole(words: &Words) -> bool {
    match words {
        Words::NotYetWritten => true,
        Words::Written(runs) => {
            !runs.is_empty() && !runs.iter().any(|run| matches!(run, Run::Place(_)))
        }
    }
}

#[test]
fn a_reason_handed_in_comes_back_as_its_sentence_whole_or_as_not_yet_written() {
    let declined = Reason::declined("zero_revenue".into());
    let sought = Reason::no_period(year(), "opening_instant".into());
    for reason in [declined, sought] {
        let said = reason_said(&reason).expect("the catalogue holds what the reason names");
        assert!(whole(&said), "{said:?}");
    }

    let close_too_old = fetch_analyze::Reason::CloseTooOld {
        last_traded: "2025-01-02".into(),
    };
    assert!(whole(&price_reason_said(&close_too_old)));
    assert!(whole(&unstated_said(Unstated::NoRow {})));

    let out_of_date = Why::OutOfDate {
        year_end: "2023-12-31".into(),
    };
    let struck = Why::Struck {
        metric: "gross_margin".into(),
        struck: Struck::NotHeld,
    };
    for why in [out_of_date, struck] {
        let said = apart_said(&why).expect("the catalogue holds what the reason names");
        assert!(whole(&said), "{said:?}");
    }
}

/// The words of a part that holds the tool's own words alone, and names no
/// term.
fn own_words(words: &Words) -> &str {
    match words {
        Words::Written(runs) => match &runs[..] {
            [Run::Said(said)] => said,
            runs => panic!("the part holds more than its own words: {runs:?}"),
        },
        Words::NotYetWritten => panic!("the part is not yet written"),
    }
}

/// `figure` in a series alone, read from one tag for each of `codes`.
fn series_of(of: SeriesOf<'_>, codes: &[&str]) -> vfi_analyze::Places {
    let source_tags: Vec<SourceTag> = codes
        .iter()
        .map(|code| SourceTag {
            taxonomy: "invented".into(),
            tag: "Invented".into(),
            currency: Some((*code).into()),
        })
        .collect();
    let written = Written {
        figure: "3",
        codes: Codes::OfTags(&source_tags),
    };
    places(&[Some(written)], of, 4, ShownDigits::preset()).expect("the figure is a number")
}

#[test]
fn a_series_is_named_by_its_case_and_one_in_more_than_one_currency_says_why_it_is_not_drawn() {
    let placed = series_of(SeriesOf::Amount(Concept::Revenue), &["AAA"]);
    let counted = series_of(SeriesOf::Figure(Figure::Metric("piotroski_f_score")), &[]);
    let undrawn = series_of(SeriesOf::Amount(Concept::Revenue), &["AAA", "BBB"]);
    assert_eq!(
        [&placed, &counted, &undrawn].map(series_named),
        ["placed", "counted", "in_more_than_one_currency"]
    );
    assert_eq!(undrawn_said(&placed), None);
    assert_eq!(undrawn_said(&counted), None);

    let catalogue = catalogue();
    let [entry] = &catalogue.undrawn[..] else {
        panic!("one case of three has something missing");
    };
    assert_eq!(entry.name, series_named(&undrawn));
    assert_eq!(undrawn_said(&undrawn).as_ref(), Some(&entry.said));
    assert_eq!(entry.carries, []);
    assert_eq!(entry.terms_named, []);
    assert_eq!(
        own_words(&entry.said),
        "Not drawn: these amounts are not all known to be in one currency, so no one scale fits \
         them. The amounts themselves are still shown."
    );
    assert_eq!(
        own_words(entry.account.as_ref().expect("the entry has an account")),
        "A drawing of a company's amounts over the years stands them side by side on one scale, \
         so that the length of each bar says how large its amount is. That works only where every \
         amount that is not zero is in the same currency, such as US dollars. A zero is the same \
         amount in every currency, so it never stops a drawing. Here the amounts that are not \
         zero are not all known to be in one currency. A company can change the currency it \
         reports in, one amount can be made up of parts in different currencies, or the tool can \
         have an amount that is not zero and has no currency stated for it. Putting them all in \
         one currency would need an exchange rate for each date, from a source the tool does not \
         have. So nothing is drawn. The amounts themselves are still shown."
    );
}

/// The words of a part that holds no passage and no place, each term it names
/// in brackets.
fn terms_marked(words: &Words) -> String {
    let Words::Written(runs) = words else {
        panic!("the part is not yet written");
    };
    runs.iter()
        .map(|run| match run {
            Run::Said(said) => said.to_string(),
            Run::Term { words, .. } => format!("[{words}]"),
            run => panic!("the part holds more than its own words: {run:?}"),
        })
        .collect()
}

#[test]
fn a_line_per_share_says_that_a_sudden_halving_may_be_a_split() {
    let told = catalogue().per_share.told;
    assert_eq!(told.name, "may_be_a_split");
    assert_eq!(told.carries, []);
    assert_eq!(
        terms_marked(&told.said),
        "A sudden halving here may be a [split] of the [shares], and not a [cut] in the \
         [dividend] or a fall in [earnings] or in value."
    );
    assert_eq!(
        terms_marked(told.account.as_ref().expect("the entry has an account")),
        "In a drawing of an amount per [share] over the years, each bar is the amount for one \
         share. A company can [split] its shares, for example by turning each share into two. If \
         the [dividend] on each share is then halved, nobody is paid less, because each owner has \
         twice as many shares. [Earnings per share] and an estimate of value per share halve in \
         the same way when the same whole is divided among twice as many shares. Years from \
         before the split may still be counted in the old, larger shares, where no later report \
         gives them again in the new ones. The bars can then drop by half. That looks like a \
         [cut] in the dividend, or a fall in [earnings] or in value, and is none. An estimate \
         that averages several years can drop in smaller steps instead. The tool cannot see a \
         split between two years, so it cannot say whether a drop comes from one."
    );
    assert_eq!(
        told.terms_named,
        [
            "split",
            "share",
            "cut",
            "dividend",
            "earnings",
            "earnings_per_share"
        ]
        .map(ExplainedBy::Term)
    );
}

#[test]
fn the_words_on_splits_are_for_every_line_in_a_currency_per_share_and_no_other() {
    let catalogue = catalogue();
    let held = &catalogue.per_share;

    let metrics: Vec<&str> = catalogue
        .metrics
        .iter()
        .filter(|metric| metric.unit == Unit::CurrencyPerShare)
        .map(|metric| metric.name)
        .collect();
    assert!(metrics.contains(&"graham_earnings_buying_point"));
    assert_eq!(held.metrics, metrics);

    let concepts: Vec<Concept> = catalogue
        .concepts
        .iter()
        .map(|input| input.concept)
        .filter(|concept| concept.definition().unit == canonical_concepts::Unit::CurrencyPerShare)
        .collect();
    assert!(concepts.contains(&Concept::DividendsDeclaredPerShare));
    assert_eq!(held.concepts, concepts);
}

#[test]
fn a_reason_that_names_what_the_catalogue_does_not_hold_has_no_sentence() {
    let declined = Reason::declined("an_invented_condition".into());
    assert_eq!(reason_said(&declined), Err(Unheld::Condition));
    let sought = Reason::no_period(year(), "an_invented_rule".into());
    assert_eq!(reason_said(&sought), Err(Unheld::Rule));
    let struck = Why::Struck {
        metric: "an_invented_metric".into(),
        struck: Struck::NotHeld,
    };
    assert_eq!(apart_said(&struck), Err(Unheld::Metric));
}

#[test]
fn a_sentence_the_catalogue_gives_names_a_place_for_each_thing_its_reason_carries() {
    let catalogue = catalogue();
    let carried = |name: &str| {
        catalogue
            .reasons
            .iter()
            .flat_map(|reason| std::iter::once(&reason.told).chain(&reason.shapes))
            .find(|told| told.name == name)
            .map(|told| told.carries)
            .expect("the contract states the name")
    };
    assert_eq!(carried("input_unknown"), [Place::Concept, Place::Period]);
    assert_eq!(carried("no_period"), [Place::ComputingAt, Place::SoughtBy]);
    assert_eq!(carried("declined"), [Place::Condition]);
    assert_eq!(carried("no_price"), [Place::Shape]);
    assert_eq!(carried("answered_absent"), [Place::DateAsked]);

    let dates = |shape: Shape| {
        catalogue
            .shapes
            .iter()
            .find(|said| said.shape == shape)
            .map(|said| said.carries)
            .expect("the catalogue holds both shapes")
    };
    assert_eq!(dates(Shape::Instant), [Place::At]);
    assert_eq!(dates(Shape::Duration), [Place::Start, Place::End]);
}

#[test]
fn a_refusals_sentence_names_a_place_for_each_thing_the_refusal_carries() {
    let refusals = catalogue().ranking.refusals;
    let carried = |name: &str| {
        refusals
            .iter()
            .flat_map(|refusal| std::iter::once(&refusal.told).chain(&refusal.shapes))
            .find(|told| told.name == name)
            .map(|told| told.carries)
            .expect("the catalogue holds the refusal")
    };
    assert_eq!(carried("as_of_not_a_date"), [Place::AsOf]);
    assert_eq!(carried("no_criterion"), []);
    assert_eq!(carried("not_in_catalogue"), [Place::MetricTyped]);
    assert_eq!(carried("not_usable"), [Place::Metric, Place::Use]);
    assert_eq!(carried("ranked"), [Place::Range]);
    assert_eq!(
        carried("weight_not_above_zero"),
        [Place::Metric, Place::Weight]
    );
    assert_eq!(carried("bound_not_a_figure"), [Place::Metric, Place::Bound]);
    assert_eq!(carried("filer_twice"), [Place::Company]);
    assert_eq!(carried("unheld"), [Place::Metrics]);
}
