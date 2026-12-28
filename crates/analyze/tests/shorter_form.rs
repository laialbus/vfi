//! The shorter form of a figure and the grouping of a whole part, as
//! `docs/adr/how-a-figure-is-written-shorter-for-a-reader.md` words them,
//! through what analyze offers a caller. Every figure here is invented, or is
//! that record's own invented one.
//!
//! No entry of the catalogue states "per hundred" yet, so a caller reaches no
//! form per hundred. Those forms are held beside the catalogue, in
//! `crates/analyze/src/metrics/mod.rs`, over an entry the tests build.

use vfi_analyze::settings::ShownDigits;
use vfi_analyze::{Figure, NoShorterForm, grouped, metric_names, shorter};

/// One metric of each unit a figure is written in.
const A_FRACTION_OF_ONE: &str = "gross_margin";
const A_MULTIPLE: &str = "interest_coverage";
const A_CURRENCY_PER_SHARE: &str = "discounted_cash_flow_value_per_share";
const A_DISCRIMINANT_SCORE: &str = "altman_z_score";
const A_COUNT_OF_SIGNALS: &str = "piotroski_f_score";
const A_COUNT_OF_YEARS: &str = "dividend_streak";

/// Every kind of figure that is shortened: one metric of each of the four
/// units, a score and a share.
const SHORTENED: [Figure<'static>; 6] = [
    Figure::Metric(A_FRACTION_OF_ONE),
    Figure::Metric(A_MULTIPLE),
    Figure::Metric(A_CURRENCY_PER_SHARE),
    Figure::Metric(A_DISCRIMINANT_SCORE),
    Figure::Score,
    Figure::Share,
];

fn digits(count: u32) -> ShownDigits {
    ShownDigits::of(count).expect("the count is in the domain")
}

/// The form's characters, and whether they state another number than the
/// figure.
fn form(figure: &str, what: Figure<'_>, count: u32) -> (String, bool) {
    let shorter = shorter(figure, what, digits(count)).expect("the figure has a shorter form");
    (shorter.characters().into(), shorter.states_another_number())
}

fn repeated(digit: char, count: usize) -> String {
    std::iter::repeat_n(digit, count).collect()
}

/// Every row of the record's table under "The shorter form, whole", at three
/// digits: the figure as written, its shorter form, and whether the form
/// states another number. The rows' forms per hundred are held beside the
/// catalogue.
#[test]
fn every_row_of_the_records_table_of_forms_at_three_digits() {
    for (figure, shown, another) in [
        ("0", "0", false),
        ("0.87", "0.870", false),
        ("4.2", "4.20", false),
        ("0.1841236", "0.184", true),
        ("-0.4567", "-0.457", true),
        ("1.5234", "1.52", true),
        ("14.3127", "14.3", true),
        ("143.7", "144", true),
        ("1437.2", "1,437", true),
        ("99.96", "100", true),
        ("9.996", "10.0", true),
        ("0.1235", "0.124", true),
        ("-0.1235", "-0.124", true),
        ("0.00004123", "0.0000412", true),
        ("1234567.891", "1,234,568", true),
    ] {
        for what in SHORTENED {
            assert_eq!(
                form(figure, what, 3),
                (shown.into(), another),
                "{figure} as {what:?}"
            );
        }
    }
}

/// The record's worked case under "Two roundings". The figure `0.1235` is a
/// tie of the shorter form, and a tie goes away from zero, so three digits
/// show `0.124`. Where that figure was itself rounded up from the exact
/// number `0.1235` less one part in ten to the fortieth, one rounding of the
/// exact number would give `0.123`. The shorter form is a rounding of the
/// figure, which is all analyze keeps, so `0.124` is the answer and is
/// pinned.
#[test]
fn the_worked_case_of_two_roundings_gives_the_figures_own_rounding() {
    assert_eq!(
        form("0.1235", Figure::Metric(A_FRACTION_OF_ONE), 3),
        ("0.124".into(), true)
    );
    assert_eq!(form("0.1235", Figure::Score, 3), ("0.124".into(), true));
}

#[test]
fn a_tie_goes_away_from_zero_in_both_signs_and_from_an_even_digit_too() {
    for (figure, count, shown) in [
        ("0.1235", 3, "0.124"),
        ("-0.1235", 3, "-0.124"),
        ("0.1245", 3, "0.125"),
        ("-0.1245", 3, "-0.125"),
        ("0.25", 1, "0.3"),
        ("2.5", 1, "3"),
        ("-2.5", 1, "-3"),
        ("1234.5", 4, "1,235"),
    ] {
        assert_eq!(
            form(figure, Figure::Share, count),
            (shown.into(), true),
            "{figure}"
        );
    }
    assert_eq!(form("0.12449999", Figure::Share, 3), ("0.124".into(), true));
}

#[test]
fn a_negative_number_keeps_its_sign_and_zero_is_written_once() {
    assert_eq!(form("-0.4567", Figure::Score, 3), ("-0.457".into(), true));
    assert_eq!(form("-14.3", Figure::Score, 3), ("-14.3".into(), false));
    for zero in ["0", "-0", "0.000", "-0.0", "000"] {
        for count in [1, 3, 34] {
            assert_eq!(
                form(zero, Figure::Score, count),
                ("0".into(), false),
                "{zero}"
            );
        }
    }
}

#[test]
fn a_number_a_count_of_places_would_round_to_zero_is_shown_with_its_digits() {
    assert_eq!(
        form("0.00004123", Figure::Score, 3),
        ("0.0000412".into(), true)
    );
    assert_eq!(
        form("-0.0000000049", Figure::Score, 1),
        ("-0.000000005".into(), true)
    );
    assert_eq!(form("0.0004", Figure::Score, 3), ("0.000400".into(), false));
}

#[test]
fn a_form_is_positional_however_small_or_large_the_number() {
    let small = format!("0.{}1", repeated('0', 39));
    assert_eq!(
        form(&small, Figure::Metric(A_MULTIPLE), 3),
        (format!("0.{}100", repeated('0', 39)), false)
    );

    let large = format!("1{}", repeated('0', 40));
    let grouped_large = format!("10{}", ",000".repeat(13));
    assert_eq!(
        form(&large, Figure::Metric(A_MULTIPLE), 3),
        (grouped_large, false)
    );
}

#[test]
fn rounding_up_from_nines_carries_and_keeps_the_count_of_digits() {
    for (figure, shown) in [
        ("99.96", "100"),
        ("9.996", "10.0"),
        ("999.6", "1,000"),
        ("0.9996", "1.00"),
        ("0.09996", "0.100"),
        ("-9.996", "-10.0"),
        ("99999.5", "100,000"),
    ] {
        assert_eq!(
            form(figure, Figure::Metric(A_CURRENCY_PER_SHARE), 3),
            (shown.into(), true),
            "{figure}"
        );
    }
}

#[test]
fn zeros_after_the_point_are_kept_to_the_count_and_none_is_added_to_a_whole_part() {
    for (figure, count, shown) in [
        ("4.2", 3, "4.20"),
        ("4.2", 5, "4.2000"),
        ("4", 3, "4.00"),
        ("42", 3, "42.0"),
        ("420", 3, "420"),
        ("4200", 3, "4,200"),
        ("0.5", 1, "0.5"),
        ("0.5", 4, "0.5000"),
    ] {
        assert_eq!(
            form(figure, Figure::Metric(A_MULTIPLE), count),
            (shown.into(), false),
            "{figure}"
        );
    }
}

#[test]
fn equal_numbers_have_one_spelling() {
    for (one, another) in [
        ("0.50", "0.5"),
        ("0.5", "000.500"),
        ("14.30", "14.3"),
        ("-0", "0"),
    ] {
        for what in SHORTENED {
            for count in [1, 3, 7] {
                assert_eq!(
                    form(one, what, count),
                    form(another, what, count),
                    "{one} and {another}"
                );
            }
        }
    }
    assert_eq!(form("0.50", Figure::Score, 3).0, "0.500");
}

#[test]
fn a_number_is_never_rounded_to_the_left_of_the_point() {
    for (figure, count, shown, another) in [
        ("1437.2", 1, "1,437", true),
        ("1437.2", 4, "1,437", true),
        ("1437.2", 5, "1,437.2", false),
        ("1437", 2, "1,437", false),
        ("143.7", 2, "144", true),
        ("14.3127", 1, "14", true),
        ("1234567.891", 3, "1,234,568", true),
        ("1234567", 1, "1,234,567", false),
    ] {
        assert_eq!(
            form(figure, Figure::Metric(A_DISCRIMINANT_SCORE), count),
            (shown.into(), another),
            "{figure} to {count}"
        );
    }
}

#[test]
fn each_unit_that_is_shortened_is_and_a_whole_number_that_counts_is_handed_back_as_written() {
    for name in [
        A_FRACTION_OF_ONE,
        A_MULTIPLE,
        A_CURRENCY_PER_SHARE,
        A_DISCRIMINANT_SCORE,
    ] {
        assert_eq!(
            form("23.47", Figure::Metric(name), 3),
            ("23.5".into(), true),
            "{name}"
        );
    }
    for name in [A_COUNT_OF_SIGNALS, A_COUNT_OF_YEARS] {
        for (written, count) in [("7", 3), ("0", 3), ("12", 1), ("1000", 3)] {
            assert_eq!(
                form(written, Figure::Metric(name), count),
                (written.into(), false),
                "{name}"
            );
        }
    }
}

#[test]
fn a_fraction_of_one_is_shown_as_a_fraction_until_its_entry_says_per_hundred() {
    assert_eq!(
        form("0.1841236", Figure::Metric(A_FRACTION_OF_ONE), 3),
        ("0.184".into(), true)
    );
    for name in metric_names() {
        let (characters, _) = form("0.1841236", Figure::Metric(name), 3);
        assert!(!characters.contains('%'), "{name} as {characters}");
    }
}

#[test]
fn a_score_and_a_share_are_each_shortened_as_a_fraction_of_one() {
    for what in [Figure::Score, Figure::Share] {
        assert_eq!(form("0.62183", what, 3), ("0.622".into(), true));
        assert_eq!(form("0.62178", what, 3), ("0.622".into(), true));
        assert_eq!(form("1", what, 3), ("1.00".into(), false));
        assert_eq!(form("0.5", what, 3), ("0.500".into(), false));
    }
}

#[test]
fn the_mark_is_set_only_where_the_form_states_another_number() {
    for (figure, count, another) in [
        ("0.87", 3, false),
        ("0.87", 2, false),
        ("0.87", 1, true),
        ("0.1841236", 7, false),
        ("0.1841236", 6, true),
        ("1437", 3, false),
        ("1437.0", 3, false),
        ("1437.000001", 3, true),
    ] {
        assert_eq!(
            form(figure, Figure::Score, count).1,
            another,
            "{figure} to {count}"
        );
    }
}

#[test]
fn a_figure_shown_to_every_digit_it_holds_is_the_figure() {
    let third = format!("0.{}", repeated('3', 34));
    assert_eq!(form(&third, Figure::Share, 34), (third.clone(), false));
    assert_eq!(
        form(&third, Figure::Share, 33),
        (format!("0.{}", repeated('3', 33)), true)
    );
}

#[test]
fn a_count_outside_one_to_a_figures_own_digits_is_refused_and_never_clamped() {
    assert_eq!(ShownDigits::preset().count(), 3);
    assert_eq!(ShownDigits::of(1).map(ShownDigits::count), Ok(1));
    assert_eq!(ShownDigits::of(34).map(ShownDigits::count), Ok(34));
    for count in [0, 35, 36, 1000] {
        let refused = ShownDigits::of(count).expect_err("the count is outside the domain");
        assert_eq!(refused.value(), count.to_string());
        assert!(!refused.domain().is_empty());
    }
}

#[test]
fn a_name_the_catalogue_does_not_hold_is_refused_and_taken_for_no_unit() {
    for name in ["", "invented_metric", "Gross_Margin", "score", "share"] {
        for figure in ["0.5", "7", "not a number"] {
            assert_eq!(
                shorter(figure, Figure::Metric(name), digits(3)),
                Err(NoShorterForm::NoSuchMetric),
                "{name:?}"
            );
        }
    }
}

#[test]
fn every_metric_of_the_catalogue_has_a_form() {
    let mut metrics = 0;
    for name in metric_names() {
        let (characters, another) = form("1", Figure::Metric(name), 3);
        assert!(characters == "1" || characters == "1.00", "{name}");
        assert!(!another, "{name}");
        metrics += 1;
    }
    assert!(metrics > 0);
}

#[test]
fn characters_outside_the_reading_grammar_have_no_form_of_any_kind() {
    let kinds = SHORTENED.into_iter().chain([
        Figure::Metric(A_COUNT_OF_SIGNALS),
        Figure::Metric(A_COUNT_OF_YEARS),
    ]);
    for what in kinds {
        for characters in [
            "",
            "-",
            "1e9",
            "+1",
            ".5",
            "1.",
            "1 000",
            "NaN",
            "18.4%",
            "0%",
            "1,437",
            "1,234,568",
            "1,235%",
        ] {
            assert_eq!(
                shorter(characters, what, digits(3)),
                Err(NoShorterForm::NotANumber),
                "{characters:?} as {what:?}"
            );
            assert_eq!(grouped(characters), None, "{characters:?}");
        }
    }
}

/// A grouped form is what `shorter` wrote, handed back as if it were a
/// figure: the one reader refuses it, so it has no form.
#[test]
fn a_grouped_form_handed_back_is_refused() {
    let (characters, _) = form("1437.2", Figure::Score, 3);
    assert_eq!(characters, "1,437");
    assert_eq!(
        shorter(&characters, Figure::Score, digits(3)),
        Err(NoShorterForm::NotANumber)
    );

    let whole = grouped("1437.2").expect("the characters are in the grammar");
    assert_eq!(whole.characters(), "1,437.2");
    assert_eq!(grouped(whole.characters()), None);
}

#[test]
fn grouping_alone_changes_no_digit_sign_or_point() {
    for (characters, shown) in [
        ("1234567.891", "1,234,567.891"),
        ("-1234567.891", "-1,234,567.891"),
        ("394328000000", "394,328,000,000"),
        ("-30810", "-30,810"),
        ("1000", "1,000"),
        ("5028", "5,028"),
        ("6.10", "6.10"),
        ("1437.20", "1,437.20"),
        ("0012345", "0,012,345"),
    ] {
        let whole = grouped(characters).expect("the characters are in the grammar");
        assert_eq!(whole.characters(), shown);
        let unmarked: String = whole
            .characters()
            .chars()
            .filter(|character| *character != ',')
            .collect();
        assert_eq!(unmarked, characters);
    }
}

#[test]
fn fewer_than_four_digits_in_the_whole_part_gain_no_mark() {
    for characters in [
        "0",
        "7",
        "42",
        "999",
        "-999",
        "0.0004",
        "999.99999",
        "-0",
        "17",
        "007",
    ] {
        let whole = grouped(characters).expect("the characters are in the grammar");
        assert_eq!(whole.characters(), characters);
    }
}

#[test]
fn digits_after_the_point_are_not_grouped() {
    for (characters, shown) in [
        ("0.123456789", "0.123456789"),
        ("1234.56789", "1,234.56789"),
        ("-12.3456789", "-12.3456789"),
        ("1234567.1234567", "1,234,567.1234567"),
    ] {
        let whole = grouped(characters).expect("the characters are in the grammar");
        assert_eq!(whole.characters(), shown);
    }
    assert_eq!(
        form("0.123456789", Figure::Score, 9),
        ("0.123456789".into(), false)
    );
    assert_eq!(
        form("1234.56789", Figure::Score, 9),
        ("1,234.56789".into(), false)
    );
}
