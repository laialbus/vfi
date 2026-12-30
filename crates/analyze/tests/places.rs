//! The places of a series, as
//! `docs/adr/what-each-view-shows-and-how-it-is-laid-out.md` words them under
//! "A trend" and as the ruling in `sessions/2026-12-29-decider-1.md` reads
//! them for a series on both sides of zero, through what analyze offers a
//! caller. Which series share one scale is as
//! `docs/adr/which-currency-a-series-over-years-is-drawn-in.md` has it, and
//! its cases worked by hand are held here. Every figure and every currency
//! code here is invented.
//!
//! No entry of the catalogue states "per hundred" yet, so a caller reaches no
//! range written per hundred. That is held beside the function, in
//! `crates/analyze/src/arithmetic/places.rs`.

use vfi_analyze::catalogue::Unit;
use vfi_analyze::settings::ShownDigits;
use vfi_analyze::{
    Codes, Figure, Places, Plot, RefusedSeries, SeriesOf, Written, catalogue, grouped,
    metric_names, places, shorter,
};
use vfi_contracts::canonical_concepts::{self, Concept, SourceTag};

/// One metric of each unit a figure is written in.
const A_FRACTION_OF_ONE: &str = "gross_margin";
const A_MULTIPLE: &str = "interest_coverage";
const A_CURRENCY_PER_SHARE: &str = "discounted_cash_flow_value_per_share";
const A_DISCRIMINANT_SCORE: &str = "altman_z_score";
const A_COUNT_OF_SIGNALS: &str = "piotroski_f_score";
const A_COUNT_OF_YEARS: &str = "dividend_streak";

/// Every kind of figure that has a shorter form: one metric of each of the
/// four units, a score and a share.
const SHORTENED: [Figure<'static>; 6] = [
    Figure::Metric(A_FRACTION_OF_ONE),
    Figure::Metric(A_MULTIPLE),
    Figure::Metric(A_CURRENCY_PER_SHARE),
    Figure::Metric(A_DISCRIMINANT_SCORE),
    Figure::Score,
    Figure::Share,
];

/// Every kind of series that is drawn: those with a shorter form, and an
/// amount of a statement in each unit the vocabulary has.
const DRAWN: [SeriesOf<'static>; 9] = [
    SeriesOf::Figure(SHORTENED[0]),
    SeriesOf::Figure(SHORTENED[1]),
    SeriesOf::Figure(SHORTENED[2]),
    SeriesOf::Figure(SHORTENED[3]),
    SeriesOf::Figure(SHORTENED[4]),
    SeriesOf::Figure(SHORTENED[5]),
    AN_AMOUNT,
    A_DIVIDEND,
    A_COUNT_OF_SHARES,
];

const AN_AMOUNT: SeriesOf<'static> = SeriesOf::Amount(Concept::Revenue);
const A_DIVIDEND: SeriesOf<'static> = SeriesOf::Amount(Concept::DividendsDeclaredPerShare);
const A_COUNT_OF_SHARES: SeriesOf<'static> = SeriesOf::Amount(Concept::SharesOutstanding);

/// Those of `DRAWN` that are of money.
const MONEY: [SeriesOf<'static>; 3] = [SeriesOf::Figure(SHORTENED[2]), AN_AMOUNT, A_DIVIDEND];

/// The two kinds that are whole numbers that count.
const COUNTED: [SeriesOf<'static>; 2] = [
    SeriesOf::Figure(Figure::Metric(A_COUNT_OF_SIGNALS)),
    SeriesOf::Figure(Figure::Metric(A_COUNT_OF_YEARS)),
];

const A_RATIO: SeriesOf<'static> = SeriesOf::Figure(Figure::Metric(A_MULTIPLE));

/// One year of a series.
type At<'series> = Option<Written<'series>>;

const ABSENT: At<'static> = None;

fn digits(count: u32) -> ShownDigits {
    ShownDigits::of(count).expect("the count is in the domain")
}

fn figure(characters: &str) -> Option<Written<'_>> {
    Some(Written {
        figure: characters,
        codes: Codes::OfTags(&[]),
    })
}

/// A figure analyze wrote, with the one code it is in, or none.
fn written_in<'series>(characters: &'series str, code: Option<&'series str>) -> At<'series> {
    Some(Written {
        figure: characters,
        codes: Codes::One(code),
    })
}

/// A figure read from one tag for each of `codes`, each tag carrying its code
/// or none.
fn read_from<'series>(
    characters: &'series str,
    codes: &[Option<&str>],
) -> Option<Written<'series>> {
    let source_tags: Vec<SourceTag> = codes
        .iter()
        .map(|code| SourceTag {
            taxonomy: "invented".into(),
            tag: "Invented".into(),
            currency: code.map(Into::into),
        })
        .collect();
    Some(Written {
        figure: characters,
        codes: Codes::OfTags(Vec::leak(source_tags)),
    })
}

fn in_currency<'series>(characters: &'series str, code: &str) -> Option<Written<'series>> {
    read_from(characters, &[Some(code)])
}

/// A series of figures handed no currency code, with an absence where the
/// characters are empty.
fn series<'series>(figures: &[&'series str]) -> Vec<Option<Written<'series>>> {
    figures
        .iter()
        .map(|characters| {
            if characters.is_empty() {
                ABSENT
            } else {
                figure(characters)
            }
        })
        .collect()
}

/// The same figures, each handed one currency code where the series is of
/// money, and none where it has no currency.
fn series_of<'series>(of: SeriesOf<'_>, figures: &[&'series str]) -> Vec<At<'series>> {
    let of_money = MONEY.contains(&of);
    series(figures)
        .into_iter()
        .map(|at| at.and_then(|at| read_from(at.figure, &[of_money.then_some("AAA")])))
        .collect()
}

fn placed(series: &[Option<Written<'_>>], of: SeriesOf<'_>, steps: u32) -> Plot {
    match places(series, of, steps, digits(3)) {
        Ok(Places::Placed(plot)) => plot,
        other => panic!("the series is not placed: {other:?}"),
    }
}

/// The plot of a ratio whose figures are handed no currency code.
fn plot(figures: &[&str], steps: u32) -> Plot {
    placed(&series(figures), A_RATIO, steps)
}

/// Each place as steps from the zero line, those below it negative, with
/// none for an absence.
fn stands(plot: &Plot) -> Vec<Option<i64>> {
    plot.places()
        .iter()
        .map(|place| {
            place.map(|place| {
                let steps = i64::from(place.steps());
                if place.below() { -steps } else { steps }
            })
        })
        .collect()
}

/// What `stands` gives for a series with no absence.
fn steps(plot: &Plot) -> Vec<i64> {
    stands(plot)
        .into_iter()
        .map(|place| place.expect("the series holds no absence"))
        .collect()
}

fn range(plot: &Plot) -> (&str, &str) {
    (plot.least().written(), plot.greatest().written())
}

#[test]
fn the_range_always_holds_zero() {
    for (figures, least, greatest) in [
        (&["2", "5", "3"][..], "0", "5"),
        (&["-2", "-5", "-3"], "-5", "0"),
        (&["-2", "5", "3"], "-2", "5"),
        (&["0.25"], "0", "0.25"),
        (&["-0.25"], "-0.25", "0"),
        (&["0", "7"], "0", "7"),
        (&["-7", "0"], "-7", "0"),
    ] {
        for of in DRAWN {
            let plot = placed(&series_of(of, figures), of, 4);
            assert_eq!(range(&plot), (least, greatest), "{figures:?} as {of:?}");
        }
    }
}

#[test]
fn a_figure_that_is_not_zero_stands_at_least_one_step_from_the_line() {
    assert_eq!(
        steps(&plot(&["0.001", "10", "-0.002", "0"], 10)),
        [1, 10, -1, 0]
    );
    assert_eq!(steps(&plot(&["-0.000001", "-10", "0.4"], 10)), [-1, -10, 1]);
    assert_eq!(steps(&plot(&["0.001", "10"], 1)), [1, 1]);
    assert_eq!(steps(&plot(&["1", "1000000"], 12)), [1, 12]);
}

#[test]
fn an_absence_has_no_place_and_changes_no_other() {
    let with = plot(&["4", "", "-2", "", "1"], 4);
    assert_eq!(
        stands(&with),
        [Some(4), None, Some(-2), None, Some(1)],
        "an absence has no place"
    );

    let without = plot(&["4", "-2", "1"], 4);
    assert_eq!(steps(&without), [4, -2, 1]);
    assert_eq!(range(&with), range(&without));
    assert_eq!(with.line(), without.line());
    assert_eq!(with.height(), without.height());
}

#[test]
fn a_series_in_more_than_one_currency_is_not_placed() {
    let two_codes = [in_currency("5", "AAA"), in_currency("7", "BBB")];
    let among_many = [
        in_currency("5", "AAA"),
        in_currency("6", "AAA"),
        ABSENT,
        in_currency("7", "BBB"),
        in_currency("8", "AAA"),
    ];
    for of in DRAWN {
        for series in [&two_codes[..], &among_many] {
            assert_eq!(
                places(series, of, 4, digits(3)),
                Ok(Places::InMoreThanOneCurrency),
                "{series:?} as {of:?}"
            );
        }
    }
}

#[test]
fn a_figure_handed_no_code_beside_one_handed_a_code_differs_from_it() {
    for series in [
        [in_currency("5", "AAA"), figure("7")],
        [figure("5"), in_currency("7", "AAA")],
    ] {
        for of in DRAWN {
            assert_eq!(
                places(&series, of, 4, digits(3)),
                Ok(Places::InMoreThanOneCurrency),
                "{series:?} as {of:?}"
            );
        }
    }
}

#[test]
fn one_amount_whose_tags_carry_two_codes_is_in_more_than_one_currency() {
    let two_codes = read_from("5", &[Some("AAA"), Some("BBB")]);
    let a_code_and_none = read_from("5", &[Some("AAA"), None]);
    let beside = in_currency("7", "AAA");
    for amount in [two_codes, a_code_and_none] {
        for series in [&[amount][..], &[amount, beside], &[beside, ABSENT, amount]] {
            for of in DRAWN {
                assert_eq!(
                    places(series, of, 4, digits(3)),
                    Ok(Places::InMoreThanOneCurrency),
                    "{series:?} as {of:?}"
                );
            }
        }
    }
}

#[test]
fn an_amount_whose_tags_carry_one_code_twice_is_in_that_currency_and_stands_once() {
    let once = [in_currency("5", "AAA"), ABSENT, in_currency("-7", "AAA")];
    let twice = [
        read_from("5", &[Some("AAA"), Some("AAA")]),
        ABSENT,
        read_from("-7", &[Some("AAA"), Some("AAA")]),
    ];
    let mixed = [twice[0], ABSENT, once[2]];
    for of in DRAWN {
        let plot = placed(&once, of, 7);
        assert_eq!(stands(&plot), [Some(5), None, Some(-7)]);
        assert_eq!(placed(&twice, of, 7), plot, "as {of:?}");
        assert_eq!(placed(&mixed, of, 7), plot, "as {of:?}");
    }
}

/// A count of shares is read from tags that carry no code, and is placed. An
/// amount of money read so is in no known currency, and is not.
#[test]
fn an_amount_whose_tags_carry_no_code_is_as_one_with_no_tag() {
    let untagged = [figure("5"), figure("7")];
    let no_code = [read_from("5", &[None]), read_from("7", &[None, None])];
    let beside_one = [in_currency("5", "AAA"), read_from("7", &[None])];
    for of in DRAWN {
        let handed_back = places(&untagged, of, 7, digits(3));
        assert_eq!(
            handed_back == Ok(Places::InMoreThanOneCurrency),
            MONEY.contains(&of),
            "as {of:?}"
        );
        assert_eq!(places(&no_code, of, 7, digits(3)), handed_back);
        assert_eq!(
            places(&[no_code[0], untagged[1]], of, 7, digits(3)),
            handed_back
        );
        assert_eq!(
            places(&beside_one, of, 7, digits(3)),
            Ok(Places::InMoreThanOneCurrency)
        );
    }
}

/// Handed no code at all, a series that has no currency is placed, and so is
/// one of money that holds zeros and absences alone.
#[test]
fn a_series_handed_one_code_or_none_at_all_is_placed() {
    let no_code = [figure("5"), ABSENT, figure("-7")];
    let one_code = [in_currency("5", "AAA"), ABSENT, in_currency("-7", "AAA")];
    for of in DRAWN {
        let plot = placed(&one_code, of, 7);
        assert_eq!(stands(&plot), [Some(5), None, Some(-7)]);
        if MONEY.contains(&of) {
            let zeros = placed(&[figure("0"), ABSENT, figure("0.00")], of, 7);
            assert_eq!(stands(&zeros), [Some(0), None, Some(0)]);
        } else {
            assert_eq!(placed(&no_code, of, 7), plot, "as {of:?}");
        }
    }
}

/// A zero of each way of being set: by silence or by assertion, which leave
/// it no tag; read, in the code of the figures beside it, in another, in two
/// or in none; and written by analyze.
fn zeros() -> [At<'static>; 10] {
    [
        figure("0"),
        figure("0.00"),
        figure("-0"),
        in_currency("0", "AAA"),
        in_currency("0", "BBB"),
        in_currency("0.00", "BBB"),
        read_from("0", &[Some("AAA"), Some("BBB")]),
        read_from("0", &[None]),
        written_in("0", None),
        written_in("0", Some("BBB")),
    ]
}

/// `one` put among `others` at each place there is, with where it stands.
fn put_at_each_place<'series>(
    one: At<'series>,
    others: &[At<'series>],
) -> Vec<(usize, Vec<At<'series>>)> {
    (0..=others.len())
        .map(|at| {
            let mut series = others.to_vec();
            series.insert(at, one);
            (at, series)
        })
        .collect()
}

#[test]
fn a_zero_however_it_was_set_keeps_no_series_from_being_placed() {
    let others = [
        in_currency("5", "AAA"),
        in_currency("-7", "AAA"),
        in_currency("2", "AAA"),
    ];
    for of in DRAWN {
        let without = placed(&others, of, 7);
        for zero in zeros() {
            for (at, series) in put_at_each_place(zero, &others) {
                let plot = placed(&series, of, 7);
                let mut stood = vec![5, -7, 2];
                stood.insert(at, 0);
                assert_eq!(steps(&plot), stood, "{series:?} as {of:?}");
                assert_eq!(range(&plot), range(&without));
                assert_eq!(
                    (plot.line(), plot.height(), plot.currency()),
                    (without.line(), without.height(), without.currency())
                );
            }
        }
    }
}

#[test]
fn the_least_amount_in_another_code_or_in_none_keeps_a_series_of_money_from_being_placed() {
    let others = [
        in_currency("5", "AAA"),
        figure("0"),
        in_currency("7", "AAA"),
    ];
    for amount in ["0.01", "-0.01", "0.000000000000000000000000000000000001"] {
        for differs in [
            in_currency(amount, "BBB"),
            in_currency(amount, "aaa"),
            read_from(amount, &[Some("AAA"), Some("BBB")]),
            read_from(amount, &[None]),
            figure(amount),
            written_in(amount, None),
            written_in(amount, Some("BBB")),
        ] {
            for of in MONEY {
                for (_, series) in put_at_each_place(differs, &others) {
                    assert_eq!(
                        places(&series, of, 20, digits(3)),
                        Ok(Places::InMoreThanOneCurrency),
                        "{series:?} as {of:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn amounts_of_money_with_no_code_are_not_placed_though_every_one_is_alike() {
    for one in [
        figure("5"),
        read_from("5", &[None]),
        written_in("5", None),
        figure("-0.01"),
    ] {
        for series in [&[one][..], &[one, one], &[figure("0"), one, ABSENT]] {
            for of in DRAWN {
                assert_eq!(
                    places(series, of, 7, digits(3)) == Ok(Places::InMoreThanOneCurrency),
                    MONEY.contains(&of),
                    "{series:?} as {of:?}"
                );
            }
        }
    }
}

/// A series is of money by the unit the vocabulary or the entry states, and
/// not by whether a code came with it.
#[test]
fn every_concept_and_every_metric_is_of_money_as_its_unit_says() {
    let refused_with_no_code = |of| {
        places(&[figure("5"), figure("7")], of, 7, digits(3)) == Ok(Places::InMoreThanOneCurrency)
    };
    for concept in Concept::ALL {
        assert_eq!(
            refused_with_no_code(SeriesOf::Amount(*concept)),
            concept.definition().unit != canonical_concepts::Unit::Shares,
            "{concept:?}"
        );
    }
    for metric in catalogue().metrics {
        assert_eq!(
            refused_with_no_code(SeriesOf::Figure(Figure::Metric(metric.name))),
            metric.unit == Unit::CurrencyPerShare,
            "{}",
            metric.name
        );
    }
}

#[test]
fn a_placed_series_says_the_one_code_that_holds_it_or_that_it_has_none() {
    for of in DRAWN {
        let code = MONEY.contains(&of).then_some("AAA");
        let beside_zeros = [
            in_currency("0", "BBB"),
            ABSENT,
            in_currency("5", "AAA"),
            figure("0"),
            in_currency("7", "AAA"),
        ];
        assert_eq!(placed(&beside_zeros, of, 7).currency(), code, "as {of:?}");

        for of_nothing in [
            &[][..],
            &[ABSENT],
            &[figure("0"), ABSENT],
            &[in_currency("0", "AAA"), in_currency("0", "AAA")],
        ] {
            let plot = placed(of_nothing, of, 7);
            assert_eq!(plot.currency(), None, "{of_nothing:?} as {of:?}");
        }
    }
    for of in [A_RATIO, A_COUNT_OF_SHARES] {
        assert_eq!(placed(&series(&["5", "7"]), of, 7).currency(), None);
    }
}

/// The record's case 1, a dividend: two years no filing states, and then
/// three read; and the dividend discount value of the three that have one.
#[test]
fn a_company_that_began_to_pay_has_its_line_drawn() {
    let dividend = [
        figure("0"),
        figure("0"),
        in_currency("0.20", "USD"),
        in_currency("0.30", "USD"),
        in_currency("0.50", "USD"),
    ];
    let plot = placed(&dividend, A_DIVIDEND, 20);
    assert_eq!(steps(&plot), [0, 0, 8, 12, 20]);
    assert_eq!(plot.currency(), Some("USD"));

    let value = [
        ABSENT,
        ABSENT,
        written_in("0.678", Some("USD")),
        written_in("1.694", Some("USD")),
        written_in("3.389", Some("USD")),
    ];
    let of = SeriesOf::Figure(Figure::Metric("dividend_discount_value_per_share"));
    let plot = placed(&value, of, 20);
    assert_eq!(stands(&plot), [None, None, Some(4), Some(10), Some(20)]);
    assert_eq!(plot.currency(), Some("USD"));
}

/// Case 2, with the two years after no filing's, and then read as zero.
#[test]
fn a_company_that_stopped_paying_has_its_line_drawn() {
    for zero in [figure("0"), in_currency("0", "USD")] {
        let dividend = [
            in_currency("0.50", "USD"),
            in_currency("0.40", "USD"),
            in_currency("0.10", "USD"),
            zero,
            zero,
        ];
        let plot = placed(&dividend, A_DIVIDEND, 20);
        assert_eq!(steps(&plot), [20, 16, 4, 0, 0]);
        assert_eq!(plot.currency(), Some("USD"));
    }
}

/// Case 3.
#[test]
fn a_company_that_changed_its_reporting_currency_has_no_line_drawn() {
    let dividend = [
        in_currency("1.00", "CAD"),
        in_currency("1.00", "CAD"),
        in_currency("0.80", "USD"),
        in_currency("0.84", "USD"),
        in_currency("0.88", "USD"),
    ];
    assert_eq!(
        places(&dividend, A_DIVIDEND, 20, digits(3)),
        Ok(Places::InMoreThanOneCurrency)
    );
}

/// Case 4, and the same with one hundredth in place of the zero.
#[test]
fn a_year_of_zero_read_in_the_other_currency_is_drawn_and_one_of_a_hundredth_is_not() {
    let after = [
        in_currency("0.25", "USD"),
        in_currency("0.40", "USD"),
        in_currency("0.50", "USD"),
    ];
    let from = |first: At<'static>| [&[first][..], &after].concat();
    let plot = placed(&from(in_currency("0", "CAD")), A_DIVIDEND, 20);
    assert_eq!(steps(&plot), [0, 10, 16, 20]);
    assert_eq!(plot.currency(), Some("USD"));
    assert_eq!(
        places(&from(in_currency("0.01", "CAD")), A_DIVIDEND, 20, digits(3)),
        Ok(Places::InMoreThanOneCurrency)
    );
}

/// Case 5: a figure analyze wrote in a currency per share, handed with its
/// one code, then with a year that has none, and with one whose code is not
/// known.
#[test]
fn a_figure_per_share_handed_its_one_code_is_held_to_the_same_rule() {
    let of = SeriesOf::Figure(Figure::Metric("graham_earnings_buying_point"));
    let usd = |point| written_in(point, Some("USD"));
    let mut points = ["14.00", "17.50", "8.75", "21.00", "28.00"].map(usd);
    let plot = placed(&points, of, 20);
    assert_eq!(steps(&plot), [10, 13, 6, 15, 20]);
    assert_eq!(plot.currency(), Some("USD"));

    points[2] = ABSENT;
    assert_eq!(
        stands(&placed(&points, of, 20)),
        [Some(10), Some(13), None, Some(15), Some(20)]
    );

    for unlike in [None, Some("CAD")] {
        points[2] = written_in("8.75", unlike);
        assert_eq!(
            places(&points, of, 20, digits(3)),
            Ok(Places::InMoreThanOneCurrency),
            "{unlike:?}"
        );
    }
}

#[test]
fn a_count_of_steps_below_one_is_refused_and_never_clamped() {
    for of in DRAWN.into_iter().chain(COUNTED) {
        for figures in [&["3", "7"][..], &["-3", "7"], &["0"], &[""], &[]] {
            assert_eq!(
                places(&series(figures), of, 0, digits(3)),
                Err(RefusedSeries::NoSteps),
                "{figures:?} as {of:?}"
            );
        }
    }
}

#[test]
fn a_series_all_above_zero_stands_from_a_line_at_the_foot() {
    let plot = plot(&["2", "5", "10", "7.4"], 10);
    assert_eq!(steps(&plot), [2, 5, 10, 7]);
    assert_eq!((plot.line(), plot.height()), (0, 10));
    assert_eq!(range(&plot), ("0", "10"));
}

#[test]
fn a_series_all_below_zero_hangs_from_a_line_at_the_top() {
    let plot = plot(&["-2", "-5", "-10", "-7.4"], 10);
    assert_eq!(steps(&plot), [-2, -5, -10, -7]);
    assert_eq!((plot.line(), plot.height()), (10, 10));
    assert_eq!(range(&plot), ("-10", "0"));
}

#[test]
fn a_series_on_both_sides_of_zero_is_as_tall_as_its_two_sides_together() {
    let higher = plot(&["-5", "10", "2"], 10);
    assert_eq!(steps(&higher), [-5, 10, 2]);
    assert_eq!((higher.line(), higher.height()), (5, 15));
    assert_eq!(range(&higher), ("-5", "10"));

    let lower = plot(&["-10", "5", "-2"], 10);
    assert_eq!(steps(&lower), [-10, 5, -2]);
    assert_eq!((lower.line(), lower.height()), (10, 15));
    assert_eq!(range(&lower), ("-10", "5"));

    let even = plot(&["-10", "10"], 10);
    assert_eq!(steps(&even), [-10, 10]);
    assert_eq!((even.line(), even.height()), (10, 20));
}

#[test]
fn a_series_of_zeros_stands_on_a_line_at_the_foot_of_a_plot_the_count_tall() {
    for figures in [&["0", "0", "0"][..], &["0"], &["-0", "0.00", "000"]] {
        for of in DRAWN {
            let plot = placed(&series(figures), of, 7);
            assert!(
                steps(&plot).iter().all(|steps| *steps == 0),
                "{figures:?} as {of:?}"
            );
            assert_eq!((plot.line(), plot.height()), (0, 7));
            assert_eq!(range(&plot), ("0", "0"));
            assert_eq!(
                (plot.least().shown(), plot.greatest().shown()),
                ("0", "0"),
                "zero is written as a figure is, however it was handed in"
            );
        }
    }
}

#[test]
fn a_series_of_absences_alone_has_no_place_and_a_plot_the_count_tall() {
    for figures in [&["", "", ""][..], &[""], &[]] {
        for of in DRAWN {
            let plot = placed(&series(figures), of, 7);
            assert_eq!(plot.places().len(), figures.len());
            assert!(plot.places().iter().all(Option::is_none));
            assert_eq!((plot.line(), plot.height()), (0, 7));
            assert_eq!(range(&plot), ("0", "0"));
        }
    }
    let mixed = plot(&["", "0", ""], 7);
    assert_eq!(stands(&mixed), [None, Some(0), None]);
    assert_eq!((mixed.line(), mixed.height()), (0, 7));
}

/// The record's "a column twice as tall is a figure twice as large": the
/// figure farthest from zero stands the full count from the line, and one
/// half as large half as many, on the same side of the line or across it.
#[test]
fn the_farthest_figure_stands_the_full_count_and_one_half_as_large_half_as_many() {
    assert_eq!(steps(&plot(&["8", "4", "2"], 12)), [12, 6, 3]);
    assert_eq!(steps(&plot(&["-8", "-4", "-2"], 12)), [-12, -6, -3]);
    assert_eq!(steps(&plot(&["8", "-4", "2"], 12)), [12, -6, 3]);
    assert_eq!(steps(&plot(&["-8", "4", "-2"], 12)), [-12, 6, -3]);
    assert_eq!(steps(&plot(&["0.3", "0.6", "-0.15"], 4)), [2, 4, -1]);
}

#[test]
fn a_tie_goes_away_from_the_line_on_each_side_of_zero() {
    for (figures, stood) in [
        (&["6", "5"][..], [3, 3]),
        (&["-6", "-5"], [-3, -3]),
        (&["6", "-5"], [3, -3]),
        (&["-6", "5"], [-3, 3]),
        (&["6", "3"], [3, 2]),
        (&["-6", "-3"], [-3, -2]),
        (&["6", "-3"], [3, -2]),
        (&["-6", "3"], [-3, 2]),
    ] {
        assert_eq!(steps(&plot(figures, 3)), stood, "{figures:?}");
    }
}

#[test]
fn a_figure_short_of_a_tie_goes_to_the_step_below_and_one_past_it_to_the_step_above() {
    for (figures, stood) in [
        (&["6", "4.999"][..], [3, 2]),
        (&["6", "5.001"], [3, 3]),
        (&["-6", "-4.999"], [-3, -2]),
        (&["-6", "-5.001"], [-3, -3]),
        (&["6", "-4.999"], [3, -2]),
        (&["6", "4.1"], [3, 2]),
        (&["6", "3.9"], [3, 2]),
        (&["-6", "3.9"], [-3, 2]),
    ] {
        assert_eq!(steps(&plot(figures, 3)), stood, "{figures:?}");
    }
}

#[test]
fn at_a_count_of_one_each_figure_that_is_not_zero_stands_one_step_out() {
    let above = plot(&["3", "7", "0.2", "0"], 1);
    assert_eq!(steps(&above), [1, 1, 1, 0]);
    assert_eq!((above.line(), above.height()), (0, 1));

    let below = plot(&["-3", "-7", "-0.2", "0"], 1);
    assert_eq!(steps(&below), [-1, -1, -1, 0]);
    assert_eq!((below.line(), below.height()), (1, 1));

    for figures in [&["-1", "1"][..], &["-0.001", "7"], &["-7", "0.001"]] {
        let both = plot(figures, 1);
        assert_eq!(steps(&both), [-1, 1], "{figures:?}");
        assert_eq!((both.line(), both.height()), (1, 2), "{figures:?}");
    }
}

#[test]
fn each_unit_that_is_drawn_and_an_amount_are_placed_alike() {
    let figures = ["-0.5", "", "2", "1.25", "0"];
    for of in DRAWN {
        let plot = placed(&series_of(of, &figures), of, 8);
        assert_eq!(
            stands(&plot),
            [Some(-2), None, Some(8), Some(5), Some(0)],
            "as {of:?}"
        );
        assert_eq!((plot.line(), plot.height()), (2, 10), "as {of:?}");
    }
}

#[test]
fn a_whole_number_that_counts_is_handed_back_as_a_count_with_no_place() {
    for of in COUNTED {
        for figures in [&["3", "7", "", "5"][..], &["0"], &[""], &[]] {
            assert_eq!(
                places(&series(figures), of, 8, digits(3)),
                Ok(Places::ACount),
                "{figures:?} as {of:?}"
            );
        }
        assert_eq!(
            places(
                &[in_currency("3", "AAA"), in_currency("7", "BBB")],
                of,
                8,
                digits(3)
            ),
            Ok(Places::ACount),
            "a count is a count before its codes are compared"
        );
    }
}

/// A count is told from a figure that is drawn by what `shorter` does with
/// it: only a whole number that counts is handed back as written.
#[test]
fn every_metric_of_the_catalogue_is_placed_or_is_a_count_as_its_unit_says() {
    let mut counts = 0;
    for name in metric_names() {
        let unit = catalogue()
            .metrics
            .iter()
            .find(|metric| metric.name == name)
            .map(|metric| metric.unit);
        let code = (unit == Some(Unit::CurrencyPerShare)).then_some("AAA");
        let figures = ["1234.5", "-200.25"].map(|figure| written_in(figure, code));
        let as_written = shorter("1234.5", Figure::Metric(name), digits(3))
            .expect("the catalogue holds the metric")
            .characters()
            == "1234.5";
        let handed_back = places(
            &figures,
            SeriesOf::Figure(Figure::Metric(name)),
            6,
            digits(3),
        )
        .expect("the catalogue holds the metric");
        assert_eq!(handed_back == Places::ACount, as_written, "{name}");
        assert_eq!(
            matches!(handed_back, Places::Placed(_)),
            !as_written,
            "{name}"
        );
        counts += usize::from(as_written);
    }
    assert!(counts > 0, "the catalogue holds a whole number that counts");
}

#[test]
fn a_name_the_catalogue_does_not_hold_is_refused_and_taken_for_no_unit() {
    for name in [
        "",
        "gross margin",
        "GROSS_MARGIN",
        "amount",
        "no_such_metric",
    ] {
        for figures in [&["3", "7"][..], &[""], &[]] {
            assert_eq!(
                places(
                    &series(figures),
                    SeriesOf::Figure(Figure::Metric(name)),
                    4,
                    digits(3)
                ),
                Err(RefusedSeries::NoSuchMetric),
                "{name:?}"
            );
        }
    }
}

#[test]
fn characters_outside_the_reading_grammar_are_refused_in_any_series() {
    let shorter_form = shorter("1437.2", Figure::Metric(A_MULTIPLE), digits(3))
        .expect("the figure has a shorter form");
    let grouped_form = grouped("1234567").expect("the amount is in the grammar");
    assert_eq!(shorter_form.characters(), "1,437");
    assert_eq!(grouped_form.characters(), "1,234,567");

    for outside in [
        shorter_form.characters(),
        grouped_form.characters(),
        "18.4%",
        "1e3",
        "+1",
        " 1",
        "1.",
        "-",
        "NaN",
    ] {
        for of in DRAWN.into_iter().chain(COUNTED) {
            for series in [
                [figure(outside), figure("3")],
                [figure("3"), figure(outside)],
                [ABSENT, figure(outside)],
            ] {
                assert_eq!(
                    places(&series, of, 4, digits(3)),
                    Err(RefusedSeries::NotANumber),
                    "{outside:?} as {of:?}"
                );
            }
        }
    }
}

#[test]
fn an_end_of_a_range_handed_back_as_shown_is_refused() {
    let plot = plot(&["-1437.2", "2500.75"], 5);
    assert_eq!(
        (plot.least().shown(), plot.greatest().shown()),
        ("-1,437", "2,501")
    );
    for shown in [plot.least().shown(), plot.greatest().shown()] {
        assert_eq!(
            places(&[figure(shown)], A_RATIO, 5, digits(3)),
            Err(RefusedSeries::NotANumber)
        );
    }
}

#[test]
fn what_is_handed_back_stands_in_the_order_handed_in() {
    let figures = ["3", "-1", "9", "0", "", "4.5", "-9", "1"];
    let forward = plot(&figures, 9);
    assert_eq!(
        stands(&forward),
        [
            Some(3),
            Some(-1),
            Some(9),
            Some(0),
            None,
            Some(5),
            Some(-9),
            Some(1)
        ]
    );

    let mut reversed = figures;
    reversed.reverse();
    let backward = plot(&reversed, 9);
    let mut stood = stands(&backward);
    stood.reverse();
    assert_eq!(stood, stands(&forward));
    assert_eq!(range(&backward), range(&forward));
    assert_eq!(
        (backward.line(), backward.height()),
        (forward.line(), forward.height())
    );
}

/// The four series the first run of the task stopped on, each as the ruling
/// works it: no place passes the count, the line stands on a whole step, and
/// the plot is as tall as the places need.
#[test]
fn the_four_series_of_the_ruling_stand_as_it_works_them() {
    for (figures, count, stood, height, line) in [
        (&["-1", "1"][..], 1, &[-1, 1][..], 2, 1),
        (&["-1", "1"], 3, &[-3, 3], 6, 3),
        (&["-1", "3"], 2, &[-1, 2], 3, 1),
        (&["-0.001", "5", "10"], 10, &[-1, 5, 10], 11, 1),
    ] {
        for of in DRAWN {
            let plot = placed(&series_of(of, figures), of, count);
            assert_eq!(steps(&plot), stood, "{figures:?} at {count} as {of:?}");
            assert_eq!(plot.height(), height, "{figures:?} at {count} as {of:?}");
            assert_eq!(plot.line(), line, "{figures:?} at {count} as {of:?}");
        }
    }
}

/// Invented magnitudes, in thousandths, small and large, with halves, thirds
/// and near neighbours among them so that ties and near ties arise.
const THOUSANDTHS: [u64; 36] = [
    1, 2, 5, 9, 10, 25, 50, 99, 100, 125, 250, 333, 499, 500, 501, 667, 750, 999, 1000, 1001, 1500,
    2000, 2500, 3000, 4999, 5000, 5001, 7000, 9999, 10000, 12345, 50000, 99999, 100000, 250000,
    1000000,
];

fn written(thousandths: u64) -> String {
    format!("{}.{:03}", thousandths / 1000, thousandths % 1000)
}

/// The steps a magnitude stands from the line where `farthest` stands
/// `count`, reckoned in whole numbers and by no function of analyze: the
/// nearest whole number to their quotient times the count, a half going up,
/// and one where that is none.
fn reckoned(magnitude: u64, farthest: u64, count: u32) -> u64 {
    let (magnitude, farthest) = (u128::from(magnitude), u128::from(farthest));
    let nearest = (2 * magnitude * u128::from(count) + farthest) / (2 * farthest);
    u64::try_from(nearest.max(1)).expect("a place fits")
}

#[test]
fn no_place_passes_the_count_at_any_count_from_one_to_twelve() {
    let mut on_both_sides = 0;
    for count in 1..=12 {
        for below in THOUSANDTHS {
            for above in THOUSANDTHS {
                let (least, greatest) = (format!("-{}", written(below)), written(above));
                let plot = plot(&[&least, &greatest], count);
                let places: Vec<_> = plot.places().iter().flatten().collect();
                let said = format!("{least} and {greatest} at {count}");

                assert!(places.iter().all(|place| place.steps() <= count), "{said}");
                assert!(places.iter().all(|place| place.steps() >= 1), "{said}");
                assert!(places[0].below() && !places[1].below(), "{said}");

                let farthest = below.max(above);
                let (down, up) = (
                    reckoned(below, farthest, count),
                    reckoned(above, farthest, count),
                );
                assert_eq!(u64::from(places[0].steps()), down, "{said}");
                assert_eq!(u64::from(places[1].steps()), up, "{said}");
                assert_eq!(down.max(up), u64::from(count), "{said}");

                assert_eq!(u64::from(plot.line()), down, "{said}");
                assert_eq!(plot.height(), down + up, "{said}");
                assert!(plot.height() > u64::from(count), "{said}");
                assert!(plot.height() <= 2 * u64::from(count), "{said}");
                on_both_sides += 1;
            }
        }
    }
    assert_eq!(on_both_sides, 12 * 36 * 36);
}

#[test]
fn a_series_on_one_side_of_zero_is_the_count_tall_at_any_count_from_one_to_twelve() {
    for count in 1..=12 {
        for one in THOUSANDTHS {
            for other in THOUSANDTHS {
                let farthest = one.max(other);
                let stood = [
                    reckoned(one, farthest, count),
                    reckoned(other, farthest, count),
                ];
                let said = format!("{one} and {other} thousandths at {count}");

                let above = plot(&[&written(one), &written(other)], count);
                let up: Vec<_> = above.places().iter().flatten().collect();
                assert!(up.iter().all(|place| !place.below()), "{said}");
                assert_eq!(
                    [u64::from(up[0].steps()), u64::from(up[1].steps())],
                    stood,
                    "{said}"
                );
                assert_eq!((above.line(), above.height()), (0, u64::from(count)));

                let (least, greatest) =
                    (format!("-{}", written(one)), format!("-{}", written(other)));
                let below = plot(&[&least, &greatest], count);
                let down: Vec<_> = below.places().iter().flatten().collect();
                assert!(down.iter().all(|place| place.below()), "{said}");
                assert_eq!(
                    [u64::from(down[0].steps()), u64::from(down[1].steps())],
                    stood,
                    "{said}"
                );
                assert_eq!((below.line(), below.height()), (count, u64::from(count)));
            }
        }
    }
}

#[test]
fn the_plot_of_the_greatest_count_is_twice_it_tall_on_both_sides_of_zero() {
    let plot = plot(&["-3", "3", "1.5"], u32::MAX);
    assert_eq!(
        steps(&plot)[..2],
        [-i64::from(u32::MAX), i64::from(u32::MAX)]
    );
    assert_eq!(steps(&plot)[2], i64::from(u32::MAX / 2 + 1));
    assert_eq!(plot.line(), u32::MAX);
    assert_eq!(plot.height(), 2 * u64::from(u32::MAX));
}

#[test]
fn each_end_of_a_range_is_shown_by_its_shorter_form_at_the_count_of_digits_handed_in() {
    for what in SHORTENED {
        let of = SeriesOf::Figure(what);
        let figures = series_of(of, &["-0.4567", "14.3127", "1437.26", "0.87"]);
        for (count, least, greatest) in [
            (3, "-0.457", "1,437"),
            (5, "-0.45670", "1,437.3"),
            (1, "-0.5", "1,437"),
        ] {
            let Ok(Places::Placed(plot)) = places(&figures, of, 6, digits(count)) else {
                panic!("the series is placed");
            };
            assert_eq!(range(&plot), ("-0.4567", "1437.26"));
            assert_eq!(
                (plot.least().shown(), plot.greatest().shown()),
                (least, greatest),
                "{what:?} to {count}"
            );
            for end in [plot.least(), plot.greatest()] {
                let form = shorter(end.written(), what, digits(count)).expect("the end has a form");
                assert_eq!(end.shown(), form.characters());
                assert_eq!(end.states_another_number(), form.states_another_number());
            }
        }
    }
}

#[test]
fn an_end_that_is_zero_is_shown_as_zero_and_states_no_other_number() {
    for of in DRAWN {
        let above = placed(&series_of(of, &["0.87", "4.2"]), of, 6);
        assert_eq!((above.least().written(), above.least().shown()), ("0", "0"));
        assert!(!above.least().states_another_number());

        let below = placed(&series_of(of, &["-0.87", "-4.2"]), of, 6);
        assert_eq!(
            (below.greatest().written(), below.greatest().shown()),
            ("0", "0")
        );
        assert!(!below.greatest().states_another_number());
    }
}

#[test]
fn each_end_of_a_range_of_amounts_is_grouped_and_no_digit_of_it_changed() {
    let figures = series_of(
        AN_AMOUNT,
        &["-1234567.50", "0020", "987654321.123456", "15"],
    );
    for count in [1, 3, 34] {
        let Ok(Places::Placed(plot)) = places(&figures, AN_AMOUNT, 6, digits(count)) else {
            panic!("the series is placed");
        };
        assert_eq!(range(&plot), ("-1234567.50", "987654321.123456"));
        assert_eq!(
            (plot.least().shown(), plot.greatest().shown()),
            ("-1,234,567.50", "987,654,321.123456"),
            "to {count}"
        );
        for end in [plot.least(), plot.greatest()] {
            let form = grouped(end.written()).expect("the end is in the grammar");
            assert_eq!(end.shown(), form.characters());
            assert!(!end.states_another_number());
        }
    }
}

#[test]
fn an_end_is_handed_back_as_it_was_handed_in_and_is_the_first_of_equals() {
    for (figures, least, greatest) in [
        (&["6.10", "6.1", "-2.50", "-2.5"][..], "-2.50", "6.10"),
        (&["6.1", "6.10", "-2.5", "-2.50"], "-2.5", "6.1"),
        (&["007500", "7500.0", "12"], "0", "007500"),
        (&["-7500.0", "-007500", "-12"], "-7500.0", "0"),
    ] {
        let plot = placed(&series_of(AN_AMOUNT, figures), AN_AMOUNT, 6);
        assert_eq!(range(&plot), (least, greatest), "{figures:?}");
    }
}

#[test]
fn the_same_things_in_give_the_same_things_out() {
    let figures = [
        in_currency("-0.4567", "AAA"),
        ABSENT,
        in_currency("14.3127", "AAA"),
        in_currency("0", "AAA"),
    ];
    for of in DRAWN.into_iter().chain(COUNTED) {
        let once = places(&figures, of, 9, digits(3));
        assert_eq!(places(&figures, of, 9, digits(3)), once, "as {of:?}");
    }
}
