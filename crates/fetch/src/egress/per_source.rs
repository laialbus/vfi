//! That Tiingo is sent its own header at its own pace, that Tiingo's published
//! files are sent none at a pace of their own, and that no source is sent
//! another's.
//!
//! These are beside the chokepoint because Tiingo's is built nowhere else.
//! Nothing here reaches a real source, and the key is invented.

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::{ApiKey, Cleared, Egress, Error, KeyNotAHeaderValue, Response, Transport, Unnamed};
use crate::hosts::{ALLOWED_HOSTS, Upstream};
use crate::pace::{Clock, Pace};
use crate::policy::{Declaration, TIINGO_MINIMUM_SPACING};

/// Invented, and belonging to nobody. Upper case, so that no three characters of
/// it turn up in a message by chance.
const KEY: &str = "INVENTED0KEY0FOR0TESTS";

const WHO: &str = "VFI test suite nobody@example.invalid";

const PRICES: &str = "https://api.tiingo.com/tiingo/daily/VFIQ/prices";

const LIST: &str = "https://apimedia.tiingo.com/docs/tiingo/daily/supported_tickers.zip";

/// Keeps what each request was to send and how it prints, then answers or fails
/// as the case says.
#[derive(Default)]
struct Recorder {
    broken: bool,
    sent: Vec<(String, Vec<(String, String)>)>,
    printed: Vec<String>,
}

impl Transport for Recorder {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        self.printed.push(format!("{request:?} {request:#?}"));
        self.sent.push((
            request.host().to_owned(),
            request
                .headers()
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
        ));

        if self.broken {
            return Err(io::Error::other("the stand-in transport has no wire"));
        }
        Ok(Response {
            status: 200,
            body: Vec::new(),
        })
    }
}

/// Time that passes only when a request waits for it.
#[derive(Clone)]
struct Driven(Arc<Mutex<Instant>>);

impl Driven {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(Instant::now())))
    }
}

impl Clock for Driven {
    fn now(&self) -> Instant {
        *self.0.lock().expect("no case here panics under this lock")
    }

    fn wait_until(&self, moment: Instant) {
        let mut now = self.0.lock().expect("no case here panics under this lock");
        *now = moment.max(*now);
    }
}

fn edgar(clock: &Driven) -> Egress<Recorder> {
    let who = Declaration::new(WHO).expect("this names somebody");
    Egress::new(Recorder::default(), who, Pace::new(clock.clone()))
}

fn tiingo(transport: Recorder, clock: &Driven) -> Egress<Recorder, ApiKey> {
    Egress::tiingo(transport, ApiKey::new(KEY), Pace::tiingo(clock.clone()))
        .expect("the invented key is a header value")
}

fn media(clock: &Driven) -> Egress<Recorder, Unnamed> {
    Egress::tiingo_media(Recorder::default(), Pace::tiingo_media(clock.clone()))
}

fn urls_of(source: Upstream) -> Vec<String> {
    let urls: Vec<_> = ALLOWED_HOSTS
        .iter()
        .filter(|(_, of)| *of == source)
        .map(|(host, _)| format!("https://{host}/x"))
        .collect();
    assert!(!urls.is_empty(), "{source:?} has no host on the list");
    urls
}

fn assert_no_part_of_the_key(printed: &str) {
    for part in KEY.as_bytes().windows(3) {
        let part = std::str::from_utf8(part).expect("the invented key is ASCII");
        assert!(!printed.contains(part), "{part} is in {printed}");
    }
}

#[test]
fn tiingo_is_sent_the_key_and_nothing_else_at_its_own_pace() {
    let clock = Driven::new();
    let start = clock.now();
    let mut egress = tiingo(Recorder::default(), &clock);

    for nth in 0..3 {
        egress.fetch(PRICES).expect("Tiingo's host is sent");
        assert_eq!(clock.now(), start + TIINGO_MINIMUM_SPACING * nth);
    }

    let header = ("Authorization".to_owned(), format!("Token {KEY}"));
    let request = ("api.tiingo.com".to_owned(), vec![header]);
    assert_eq!(egress.transport().sent, vec![request; 3]);
}

/// Neither the key nor the declaration, which names the user, goes to the
/// list's host.
#[test]
fn tiingos_published_files_are_sent_no_header_at_their_own_pace() {
    let clock = Driven::new();
    let start = clock.now();
    let mut egress = media(&clock);

    for nth in 0..3 {
        egress.fetch(LIST).expect("the list's host is sent");
        assert_eq!(clock.now(), start + TIINGO_MINIMUM_SPACING * nth);
    }

    let request = ("apimedia.tiingo.com".to_owned(), Vec::new());
    assert_eq!(egress.transport().sent, vec![request; 3]);
    for printed in &egress.transport().printed {
        assert_no_part_of_the_key(printed);
        assert!(!printed.contains(WHO), "{printed}");
    }
}

/// The list is asked for before the first price, and that price still owes
/// no wait.
#[test]
fn asking_for_the_list_delays_no_price() {
    let clock = Driven::new();
    let start = clock.now();

    media(&clock).fetch(LIST).expect("the list's host is sent");
    tiingo(Recorder::default(), &clock)
        .fetch(PRICES)
        .expect("Tiingo's host is sent");

    assert_eq!(clock.now(), start);
}

/// The turn is read off the next request that does leave: one that was refused
/// and had still been counted would have pushed it out by a spacing.
#[test]
fn no_source_is_asked_through_another() {
    let clock = Driven::new();
    let start = clock.now();

    let mut to_edgar = edgar(&clock);
    for url in [urls_of(Upstream::Tiingo), urls_of(Upstream::TiingoMedia)].concat() {
        let refused = to_edgar.fetch(&url);
        assert!(matches!(refused, Err(Error::Withheld { .. })), "{url}");
    }
    assert!(to_edgar.transport().sent.is_empty());
    to_edgar
        .fetch(&urls_of(Upstream::Edgar)[0])
        .expect("EDGAR's host is sent");

    let mut to_tiingo = tiingo(Recorder::default(), &clock);
    for url in [urls_of(Upstream::Edgar), urls_of(Upstream::TiingoMedia)].concat() {
        let refused = to_tiingo.fetch(&url);
        assert!(matches!(refused, Err(Error::Withheld { .. })), "{url}");
    }
    assert!(to_tiingo.transport().sent.is_empty());
    to_tiingo.fetch(PRICES).expect("Tiingo's host is sent");

    let mut to_media = media(&clock);
    for url in [urls_of(Upstream::Edgar), urls_of(Upstream::Tiingo)].concat() {
        let refused = to_media.fetch(&url);
        assert!(matches!(refused, Err(Error::Withheld { .. })), "{url}");
    }
    assert!(to_media.transport().sent.is_empty());
    to_media.fetch(LIST).expect("the list's host is sent");

    assert_eq!(clock.now(), start);
}

/// A refused key is a value a caller held, so it is never mistaken for holding
/// none, and there is no chokepoint to send it through.
#[test]
fn a_key_no_header_can_carry_is_refused_and_prints_nothing_of_itself() {
    for unsendable in [
        format!("{KEY}é"),
        format!("{KEY}\r\nX-Second: {KEY}"),
        format!("{KEY}\n"),
        format!("{KEY}\0"),
        format!("{KEY}\u{7f}"),
    ] {
        let key = ApiKey::new(&unsendable);
        assert_no_part_of_the_key(&format!("{key:?} {key:#?}"));

        let refused = Egress::tiingo(Recorder::default(), key, Pace::tiingo(Driven::new())).err();
        assert_eq!(refused, Some(KeyNotAHeaderValue));
        assert_no_part_of_the_key(&format!("{KeyNotAHeaderValue} {KeyNotAHeaderValue:?}"));
    }
}

#[test]
fn nothing_printed_about_a_request_holds_any_part_of_its_key() {
    let key = ApiKey::new(KEY);
    assert_no_part_of_the_key(&format!("{key:?} {key:#?}"));

    let broken = Recorder {
        broken: true,
        ..Recorder::default()
    };
    let mut egress = tiingo(broken, &Driven::new());

    for url in [
        PRICES,
        "https://www.sec.gov/x",
        "https://filings.example.invalid/x",
        "http://api.tiingo.com/x",
        "https://api.tiingo.com/x y",
    ] {
        let error = egress.fetch(url).expect_err("this transport has no wire");
        assert_no_part_of_the_key(&format!("{error} {error:?} {error:#?}"));
    }

    let printed = &egress.transport().printed;
    assert_eq!(printed.len(), 1, "one of those URLs is cleared");
    assert!(printed[0].contains("api.tiingo.com"), "{}", printed[0]);
    assert_no_part_of_the_key(&printed[0]);
}

/// A second `Host` line above the real one is how the key would reach somebody
/// else over a connection to the right host.
#[test]
fn a_url_that_would_write_a_line_of_its_own_never_carries_the_key() {
    let mut egress = tiingo(Recorder::default(), &Driven::new());

    for path in [
        "x HTTP/1.1\r\nHost: prices.example.invalid\r\n\r\n",
        "x\ny",
        "x y",
        "x\u{e9}",
    ] {
        let refused = egress.fetch(&format!("https://api.tiingo.com/{path}"));
        assert!(
            matches!(refused, Err(Error::Unreadable { .. })),
            "{path:?} gave {refused:?}"
        );
    }

    assert!(egress.transport().sent.is_empty());
}
