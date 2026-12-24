//! Fetch stage: retrieves filings from their source.
//!
//! Every request this stage sends leaves through one chokepoint, [`Egress`],
//! and the hosts it may reach are [`ALLOWED_HOSTS`] — one list, in one file,
//! read before anything is opened.
//!
//! What makes that a property rather than a habit is that a transport cannot be
//! handed a request the list has not seen. [`Transport::send`] takes a
//! [`Cleared`], which only the chokepoint can make, so a call site that tried
//! to send around the list does not compile, and the build gate is that
//! compilation. The other direction — a call site that opens its own connection
//! and needs no transport at all — is not something the compiler can see, and
//! the `egress` gate in `scripts/gates.sh` is what reads the workspace for it.
//!
//! The same seam is where each source's published access policy is kept:
//! requests to EDGAR leave no faster than [`MAX_REQUESTS_PER_SECOND`], counted
//! by a [`Pace`] that callers share rather than each keep, and every one of them
//! carries the [`Declaration`] of who is asking. That declaration names a
//! person and how to reach them, so it is the user's to supply and arrives as
//! a parameter. Requests to Tiingo leave at Tiingo's pace carrying the user's
//! [`ApiKey`], which arrives the same way. Requests for the files Tiingo
//! publishes for anyone carry neither, at a pace of their own. An [`Egress`]
//! is one source's by type, so no header reaches another source.
//!
//! What reaches a real source is [`Https`], and it sits inside the chokepoint
//! because that is the one place the gate allows a connection to be opened. It
//! connects to the host the list cleared rather than reading the URL again, and
//! it follows no redirect: a 3xx comes back as the answer it is, and a caller
//! that wants it followed asks for the new URL, which reads the list for that
//! host like any other.
//!
//! What the stage asks those hosts for is [`filing_history`]: a ticker, the map
//! EDGAR keys it by, and then everything that filer has filed. Every record it
//! hands back carries the [`Source`] of the request that produced it, so a
//! later stage traces a value to the document it came out of without asking
//! again.
//!
//! What it asks them for once a filer is worth asking about is
//! [`company_facts`]: every fact that filer reported, in one request beside the
//! filer's history, each one stamped with the filing that reported it and the
//! date that filing's period of report ends. That is the only retrieval here
//! whose answer is a type the fetch → normalize boundary defines rather than
//! one this crate defines, because the answer is what crosses the boundary.
//!
//! Which filers it asks about at all is [`funnel`]: the filers EDGAR publishes,
//! then the ones its metadata does not rule out, then a history for those, then
//! the facts of the ones whose history arrived. Most of the corpus stops before
//! the last two, which is the point — the funnel is the requests it does not
//! send.
//!
//! What the stage decides about a filer it is asked to consider goes on record
//! through [`ledger`], which is the one way to a verdict and the only way back
//! to one. That stays a module of its own rather than more names out here,
//! because a step, a reason, and a verdict mean something beside the ledger
//! they belong to and very little without it.
//!
//! A price source is asked through [`price`], and what asking has cost goes on
//! record through [`price::spent`], one entry per request, so a free tier's
//! allowance holds across sessions. Each is a module of its own for the same
//! reason the ledger is.
//!
//! What a pass retrieves from EDGAR is kept through [`kept`]: a transport
//! around the one that sends writes each document to a folder the person
//! names, and a second transport with no wire under it answers a later run
//! from that folder in place of EDGAR. Neither opens a connection, and the
//! folder's format is that module's alone, so the funnel reaches it only as a
//! [`Transport`].

mod company;
mod edgar;
mod egress;
mod epoch;
mod filing;
pub mod funnel;
mod hosts;
pub mod kept;
pub mod ledger;
mod pace;
mod policy;
pub mod price;
mod source;

pub use company::{Cik, Company, Ticker};
pub use edgar::{
    Directory, Entry, Listed, Metadata, Retrieved, Seeds, Unretrieved, company_facts,
    filing_history, history, metadata, seed_set,
};
pub use egress::{ApiKey, Cleared, Egress, Error, Https, Response, Transport, Unnamed};
pub use filing::{Filing, History};
pub use hosts::{ALLOWED_HOSTS, TIINGO_HOST, Upstream};
pub use pace::{Clock, Pace, SystemClock};
pub use policy::{
    DECLARATION_HEADER, Declaration, MAX_REQUESTS_PER_SECOND, MINIMUM_SPACING, TIINGO_DAILY_WINDOW,
    TIINGO_MINIMUM_SPACING, TIINGO_MONTHLY_WINDOW, TIINGO_REQUESTS_PER_DAY,
    TIINGO_REQUESTS_PER_HOUR, TIINGO_SYMBOLS_PER_MONTH, Undeclared,
};
pub use source::Source;
