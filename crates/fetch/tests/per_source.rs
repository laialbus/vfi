//! That EDGAR is sent its own header at its own pace.
//!
//! That the two sources cannot be crossed by construction is the compiler's,
//! and the examples on [`vfi_fetch::Egress`] and
//! [`vfi_fetch::price::Tiingo::new`] hold it. Tiingo's chokepoint is built only
//! inside the crate, so what goes out to Tiingo, and what may be printed
//! afterwards, is shown beside it.
//!
//! Nothing here reaches a real source.

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use vfi_fetch::{
    ALLOWED_HOSTS, Cleared, Clock, Declaration, Egress, MINIMUM_SPACING, Pace, Response, Transport,
    Upstream,
};

const WHO: &str = "VFI test suite nobody@example.invalid";

/// Keeps what each request was to send, then answers.
#[derive(Default)]
struct Recorder {
    sent: Vec<(String, Vec<(String, String)>)>,
}

impl Transport for Recorder {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        self.sent.push((
            request.host().to_owned(),
            request
                .headers()
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
        ));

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

fn urls_of(source: Upstream) -> Vec<String> {
    let urls: Vec<_> = ALLOWED_HOSTS
        .iter()
        .filter(|(_, of)| *of == source)
        .map(|(host, _)| format!("https://{host}/x"))
        .collect();
    assert!(!urls.is_empty(), "{source:?} has no host on the list");
    urls
}

#[test]
fn each_edgar_host_is_sent_the_declaration_and_nothing_else_at_its_own_pace() {
    for url in urls_of(Upstream::Edgar) {
        let clock = Driven::new();
        let start = clock.now();
        let mut egress = edgar(&clock);

        for nth in 0..3 {
            egress.fetch(&url).expect("EDGAR's host is sent");
            assert_eq!(clock.now(), start + MINIMUM_SPACING * nth);
        }

        let header = ("User-Agent".to_owned(), WHO.to_owned());
        assert_eq!(egress.transport().sent.len(), 3);
        for (_, headers) in &egress.transport().sent {
            assert_eq!(*headers, vec![header.clone()]);
        }
    }
}
