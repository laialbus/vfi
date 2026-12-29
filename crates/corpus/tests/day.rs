//! The rule from a moment to its day, as `vfi_corpus::day_of` holds it for
//! the pass tool and for the shell's door, over stated moments. No test here
//! reads a clock: every moment is a count of seconds from the epoch, invented.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use vfi_corpus::{day_of, moment_of};

fn after(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

fn before(seconds: u64) -> SystemTime {
    UNIX_EPOCH - Duration::from_secs(seconds)
}

#[test]
fn a_moment_falls_on_its_day_in_utc() {
    for (seconds, day) in [
        (0, "1970-01-01"),
        (86_399, "1970-01-01"),
        (86_400, "1970-01-02"),
        (951_782_400, "2000-02-29"),
        (951_868_799, "2000-02-29"),
        (951_868_800, "2000-03-01"),
        (1_835_442_855, "2028-02-29"),
        (1_893_455_999, "2029-12-31"),
        (1_893_456_000, "2030-01-01"),
        (1_898_812_800, "2030-03-04"),
        (4_107_542_399, "2100-02-28"),
        (4_107_542_400, "2100-03-01"),
    ] {
        assert_eq!(day_of(after(seconds)), day, "{seconds}");
    }
}

#[test]
fn a_moment_before_the_epoch_falls_on_the_day_it_is_in() {
    assert_eq!(day_of(UNIX_EPOCH - Duration::from_millis(1)), "1969-12-31");
    assert_eq!(day_of(before(86_400)), "1969-12-31");
    assert_eq!(
        day_of(before(86_400) - Duration::from_nanos(1)),
        "1969-12-30"
    );
    assert_eq!(day_of(before(2_203_891_200)), "1900-03-01");
}

#[test]
fn a_part_of_a_second_never_moves_the_day() {
    let last = after(1_893_455_999) + Duration::from_nanos(999_999_999);

    assert_eq!(day_of(last), "2029-12-31");
    assert_eq!(moment_of(last), "2029-12-31T23:59:59Z");
}

#[test]
fn the_day_is_the_date_the_moment_to_the_second_is_written_with() {
    for (moment, written) in [
        (after(0), "1970-01-01T00:00:00Z"),
        (after(951_868_799), "2000-02-29T23:59:59Z"),
        (after(1_835_442_855), "2028-02-29T13:14:15Z"),
        (after(1_898_816_461), "2030-03-04T01:01:01Z"),
        (
            UNIX_EPOCH - Duration::from_millis(1),
            "1969-12-31T23:59:59Z",
        ),
    ] {
        assert_eq!(moment_of(moment), written);
        assert_eq!(Some(day_of(moment).as_str()), written.split('T').next());
    }
}

#[test]
fn a_day_is_ten_characters_as_a_full_date_is() {
    for seconds in [0, 951_782_400, 1_898_812_800, 4_107_542_400] {
        let day = day_of(after(seconds));
        let parts: Vec<&str> = day.split('-').collect();

        assert_eq!(
            parts.iter().map(|part| part.len()).collect::<Vec<_>>(),
            [4, 2, 2]
        );
        assert!(
            parts
                .iter()
                .all(|part| part.chars().all(|c| c.is_ascii_digit())),
            "{day}"
        );
    }
}
