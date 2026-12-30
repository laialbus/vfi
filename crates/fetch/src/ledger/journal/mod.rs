//! The ledger as a file: one journal, appended to and never rewritten.
//!
//! Where it sits is the caller's, always. The path arrives as a parameter — the
//! engine holds no per-user state, so nothing here reads an environment, a
//! config file, or a constant to find a journal, and there is no default for a
//! caller to fall through to. What the caller owes is that the path is neither
//! inside the repository nor the metrics store the analyze → store edge writes;
//! this end of it cannot see either, which is why the ADR says so and this says
//! so and no gate does.
//!
//! Append-only, in the sense the ADR fixes rather than as a manner of speaking.
//! Nothing already on record is rewritten or moved: a later verdict for a filer
//! and step goes behind the earlier one, so a rejection reversed next month
//! reads as the two facts it is, and current state is the last record for that
//! filer and step. A journal only ever grows.
//!
//! Three properties are what the layout beneath has to hold to, and each is
//! bought here rather than argued:
//!
//! - **A record appends whole.** One record is one `write_all` of one buffer, to
//!   a file opened for append. Nothing sits in a buffer above the file, because a
//!   buffer is exactly what a killed process loses — and it loses it having told
//!   the caller the verdict was on record.
//! - **The journal reads back whole, in the order written.** Records are read
//!   out of the file rather than out of anything remembered beside it, so a
//!   journal reopened answers what the one that wrote it answers.
//! - **A process killed mid-write costs at most the record it was writing.** A
//!   record cut short is recognised by its own length (see [`written`]) and
//!   passed over; every record that landed before it still reads back. The next
//!   append closes the cut-short line off rather than continuing it, so the
//!   wreck cannot swallow the record written after it either.
//!
//! What this does not buy is a machine losing power, which is a different
//! failure with a different answer — a `fsync` per record, at a cost per record
//! this has no reason to pay yet. A record here reaches the operating system,
//! not the platter.
//!
//! One journal per file, which is the arrangement the ADR describes and the one
//! this holds to: a second writer on one path would leave a record cut short
//! that the first knows nothing about, and would append onto the end of it. The
//! interface is what keeps that to a review point rather than a race — nothing
//! outside here opens the file at all.
//!
//! One thing is remembered beside the file: where each filer's records begin.
//! That index is built by reading the journal once when it is opened and grows
//! by one number per record after that, and it is what keeps "what happened to
//! this filer" from being a scan of every verdict ever recorded. It holds
//! offsets and no records, so what it can be wrong about is where to look, and
//! the file is what answers.

mod written;

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use super::{FilerKey, FilerLedger, Record, Unkept};

/// A ledger that keeps what it is given in a file at a path it is handed.
pub struct Journal {
    path: PathBuf,
    sink: File,
    /// Where each filer's records begin, in the order they were written.
    kept: BTreeMap<FilerKey, Vec<u64>>,
    /// Whether the file ends in a whole line. It does not when a write was cut
    /// short, and then the next record is written after a terminator of its own
    /// so that the two never share a line.
    ends_whole: bool,
}

impl Journal {
    /// The journal at `path`, created there if there is none.
    ///
    /// The file is created and the directory holding it is not. A journal that
    /// made its own path would turn a mistyped one into a tree of empty
    /// directories and a ledger nobody can find, which is the case where the
    /// operating system's own complaint is worth more than the convenience.
    ///
    /// Opening reads what is already on record, so a path holding something
    /// other than a journal is answered here rather than at the first lookup.
    pub fn at(path: impl AsRef<Path>) -> Result<Self, Unkept> {
        let path = path.as_ref().to_path_buf();
        let sink = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|why| Unkept::Unwritten { why })?;

        let (kept, ends_whole) = read_back(&path)?;

        Ok(Self {
            path,
            sink,
            kept,
            ends_whole,
        })
    }

    /// The journal at `path`, opened for reading alone, or `None` where no
    /// file is there.
    ///
    /// The operating system is asked for reading and nothing else, so a file
    /// this user may not write still opens, and none is ever made. What is
    /// read back is what [`Journal::at`] reads back.
    pub fn for_reading(path: impl AsRef<Path>) -> Result<Option<ReadJournal>, Unkept> {
        let path = path.as_ref().to_path_buf();
        let sink = match File::open(&path) {
            Ok(file) => file,
            Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(why) => return Err(unread(why)),
        };

        let (kept, ends_whole) = read_back(&path)?;

        Ok(Some(ReadJournal(Self {
            path,
            sink,
            kept,
            ends_whole,
        })))
    }
}

/// A journal opened by [`Journal::for_reading`].
///
/// It lends its ledger and never hands it over, and recording needs more than
/// a loan:
///
/// ```
/// # use vfi_fetch::ledger::{FilerKey, FilerLedger, ReadJournal, Record, Unkept};
/// fn read(journal: &mut ReadJournal, filer: &FilerKey) -> Result<Vec<Record>, Unkept> {
///     journal.ledger().verdicts(filer)
/// }
/// ```
///
/// ```compile_fail,E0596
/// # use vfi_fetch::ledger::{FilerLedger, ReadJournal, Record, Unkept};
/// fn write(journal: &mut ReadJournal, verdict: Record) -> Result<(), Unkept> {
///     journal.ledger().record(verdict)
/// }
/// ```
// The file inside is open for reading alone, so a record that got past the
// types would still be refused by the operating system.
pub struct ReadJournal(Journal);

impl ReadJournal {
    /// The ledger, to read verdicts back from.
    pub fn ledger(&self) -> &impl FilerLedger {
        &self.0
    }
}

impl FilerLedger for Journal {
    fn record(&mut self, verdict: Record) -> Result<(), Unkept> {
        let line = written::line(&verdict).map_err(unwritable)?;

        // One buffer, so one record is one call on the file. The terminator in
        // front closes off a record an earlier write left cut short: the wreck
        // stays where it is, unread, and this record starts a line of its own.
        let mut append = Vec::with_capacity(line.len() + 1);
        if !self.ends_whole {
            append.push(written::END_OF_LINE);
        }
        let at = self.sink.metadata().map_err(unwritten)?.len() + append.len() as u64;
        append.extend_from_slice(&line);

        // Not whole until the write says it is. A write that returns short of
        // the whole buffer has left a record cut short, and the next one heals
        // it rather than appending onto the end of it.
        self.ends_whole = false;
        self.sink.write_all(&append).map_err(unwritten)?;
        self.ends_whole = true;

        self.kept
            .entry(verdict.filer().key().clone())
            .or_default()
            .push(at);

        Ok(())
    }

    fn verdicts(&self, filer: &FilerKey) -> Result<Vec<Record>, Unkept> {
        let Some(offsets) = self.kept.get(filer) else {
            return Ok(Vec::new());
        };

        let mut journal = BufReader::new(File::open(&self.path).map_err(unread)?);
        let mut kept = Vec::with_capacity(offsets.len());
        let mut line = Vec::new();

        for at in offsets {
            journal.seek(SeekFrom::Start(*at)).map_err(unread)?;
            line.clear();
            journal
                .read_until(written::END_OF_LINE, &mut line)
                .map_err(unread)?;
            if line.last() == Some(&written::END_OF_LINE) {
                line.pop();
            }

            match written::read(&line) {
                Ok(Some(record)) => kept.push(record),
                // The index names whole records only, so neither of these is
                // the journal this ledger wrote: the file changed underneath it.
                Ok(None) => {
                    return Err(corrupt(format!(
                        "the record at byte {at} is no longer a whole one"
                    )));
                }
                Err(why) => return Err(corrupt(why)),
            }
        }

        Ok(kept)
    }
}

/// What is already on record at `path`: where each filer's records begin, and
/// whether the file ends in a whole line.
///
/// One pass, in the order the records were written, so the offsets a filer
/// collects are in that order too. A record cut short is passed over and the
/// pass carries on: the run that was killed part way through a journal cost
/// that record and no other.
fn read_back(path: &Path) -> Result<(BTreeMap<FilerKey, Vec<u64>>, bool), Unkept> {
    let mut journal = BufReader::new(File::open(path).map_err(unread)?);
    let mut kept: BTreeMap<FilerKey, Vec<u64>> = BTreeMap::new();
    let mut line = Vec::new();
    let mut at = 0;
    let mut ends_whole = true;

    loop {
        line.clear();
        let read = journal
            .read_until(written::END_OF_LINE, &mut line)
            .map_err(unread)?;
        if read == 0 {
            break;
        }

        // A line with no terminator is the end of the file, and the write that
        // was to have terminated it never returned. Whether the record itself
        // landed whole is the length's to say, not the terminator's.
        ends_whole = line.last() == Some(&written::END_OF_LINE);
        if ends_whole {
            line.pop();
        }

        match written::read(&line) {
            Ok(Some(record)) => kept
                .entry(record.filer().key().clone())
                .or_default()
                .push(at),
            Ok(None) => {}
            Err(why) => return Err(corrupt(format!("{why}, at byte {at}"))),
        }

        at += read as u64;
    }

    Ok((kept, ends_whole))
}

fn unwritten(why: io::Error) -> Unkept {
    Unkept::Unwritten { why }
}

fn unread(why: io::Error) -> Unkept {
    Unkept::Unread { why }
}

/// A verdict this cannot write down, which is a verdict no journal can hold.
fn unwritable(why: String) -> Unkept {
    Unkept::Unwritten {
        why: io::Error::other(why),
    }
}

/// A journal that does not read as one. Every implementation of the interface
/// is behind [`Unkept`], and what is behind this one is a file, so what a
/// caller is told is that what is on record did not read back.
fn corrupt(why: String) -> Unkept {
    Unkept::Unread {
        why: io::Error::other(why),
    }
}

#[cfg(test)]
mod tests {
    use super::{Journal, ReadJournal, written};
    use crate::company::{Cik, Ticker};
    use crate::ledger::{
        Filer, FilerKey, FilerLedger, Pass, Reason, Record, Ruleset, Step, Unkept, Verdict, When,
    };
    use crate::source::Source;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime};

    const RULES: Ruleset = Ruleset::version(1);
    const PASS: Pass = Pass::new(7);

    const MAITONG_SUBMISSIONS: &str = "https://data.sec.gov/submissions/CIK0002003750.json";
    const APPLE_SUBMISSIONS: &str = "https://data.sec.gov/submissions/CIK0000320193.json";

    /// A directory of this test's own, outside the repository, made by the test
    /// and taken away with it however the test ends. Named for the test and the
    /// process, so two tests at once — or two runs at once — never share one.
    struct Scratch(PathBuf);

    impl Scratch {
        fn named(test: &str) -> Self {
            let at =
                std::env::temp_dir().join(format!("vfi-journal-{}-{test}", std::process::id()));
            let _ = fs::remove_dir_all(&at);
            fs::create_dir_all(&at).expect("a directory of its own is a test's to make");

            Self(at)
        }

        fn journal(&self) -> PathBuf {
            self.0.join("verdicts")
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn at(seconds: u64) -> When {
        When::new(
            SystemTime::UNIX_EPOCH + Duration::from_secs(seconds),
            PASS,
            RULES,
        )
    }

    fn maitong() -> Filer {
        Filer::keyed(Cik::new(2003750))
            .seen_as(&Ticker::new("MGSD"))
            .named("Maitong Sunshine Cultural Development Co., Ltd")
    }

    fn apple() -> Filer {
        Filer::keyed(Cik::new(320193))
            .seen_as(&Ticker::new("AAPL"))
            .named("Apple Inc.")
    }

    fn dropped(filer: Filer, submissions: &str, when: When) -> Record {
        Record::new(
            filer,
            Step::Metadata,
            Verdict::Rejected(Reason::new(
                "filed as a foreign private issuer",
                "form",
                "20-F",
            )),
            Source::new(submissions),
            when,
        )
    }

    fn admitted(filer: Filer, submissions: &str, when: When) -> Record {
        Record::new(
            filer,
            Step::Metadata,
            Verdict::Admitted(Reason::new("files the annual report", "form", "10-K")),
            Source::new(submissions),
            when,
        )
    }

    fn journal(path: &Path) -> Journal {
        Journal::at(path).expect("a journal opens where a test put one")
    }

    fn verdicts(journal: &Journal, filer: &FilerKey) -> Vec<Record> {
        journal.verdicts(filer).expect("a journal reads back")
    }

    fn record(journal: &mut Journal, verdict: Record) {
        journal.record(verdict).expect("a journal takes a record");
    }

    /// What was recorded, out of the file rather than out of anything the
    /// writing journal remembered: the reader here is a second journal over the
    /// same path, which is what the next run is.
    #[test]
    fn what_was_recorded_reads_back_out_of_the_file() {
        let scratch = Scratch::named("what-was-recorded");
        let verdict = dropped(maitong(), MAITONG_SUBMISSIONS, at(1_754_000_000));

        record(&mut journal(&scratch.journal()), verdict.clone());

        assert_eq!(
            verdicts(&journal(&scratch.journal()), maitong().key()),
            [verdict]
        );
    }

    /// In the order written, which for one filer is the order its verdicts were
    /// reached — and interleaved with another filer's, because a pass records as
    /// it goes rather than a filer at a time.
    #[test]
    fn records_read_back_in_the_order_they_were_written() {
        let scratch = Scratch::named("in-order");
        let mut ledger = journal(&scratch.journal());

        let seed = Record::new(
            maitong(),
            Step::Seed,
            Verdict::Admitted(Reason::new("named in the ticker map", "ticker", "MGSD")),
            Source::new("https://www.sec.gov/files/company_tickers.json"),
            at(1_754_000_000),
        );
        let metadata = dropped(maitong(), MAITONG_SUBMISSIONS, at(1_754_000_002));

        record(&mut ledger, seed.clone());
        record(
            &mut ledger,
            admitted(apple(), APPLE_SUBMISSIONS, at(1_754_000_001)),
        );
        record(&mut ledger, metadata.clone());

        assert_eq!(
            verdicts(&journal(&scratch.journal()), maitong().key()),
            [seed, metadata]
        );
    }

    /// Nothing is overwritten. Both verdicts read back, and the later of them is
    /// where that step now stands.
    #[test]
    fn a_later_verdict_is_kept_behind_the_earlier_one() {
        let scratch = Scratch::named("nothing-overwritten");
        let earlier = dropped(maitong(), MAITONG_SUBMISSIONS, at(1_754_000_000));
        let later = admitted(maitong(), MAITONG_SUBMISSIONS, at(1_764_000_000));

        let mut ledger = journal(&scratch.journal());
        record(&mut ledger, earlier.clone());
        record(&mut ledger, later.clone());

        let kept = verdicts(&journal(&scratch.journal()), maitong().key());

        assert_eq!(kept, [earlier, later.clone()]);
        assert_eq!(kept.last(), Some(&later));
    }

    /// A filer nothing was recorded for reads back as nothing recorded, out of a
    /// journal that has records in it and out of one that has none. Both are an
    /// answer rather than a failure.
    #[test]
    fn a_filer_with_nothing_on_record_reads_back_as_nothing() {
        let scratch = Scratch::named("nothing-recorded");
        let unresolved = FilerKey::Unresolved(Box::from("ZZZZ"));

        assert!(verdicts(&journal(&scratch.journal()), &unresolved).is_empty());

        record(
            &mut journal(&scratch.journal()),
            dropped(maitong(), MAITONG_SUBMISSIONS, at(1_754_000_000)),
        );

        assert!(verdicts(&journal(&scratch.journal()), &unresolved).is_empty());
    }

    /// The criterion a green suite would not notice missing, proved against a
    /// journal with a torn tail rather than argued: a pass records three
    /// verdicts, the process dies part way through the third, and what landed
    /// before it still reads back — from every place inside the record in flight
    /// that the process could have been killed.
    ///
    /// The record in flight rides on whether its own bytes all landed, which is
    /// its length's to say and not its terminator's. There is one cut where they
    /// did — the byte before the end — and the verdict there is a whole one that
    /// nothing but the line ending is missing from.
    #[test]
    fn a_process_killed_mid_write_costs_at_most_the_record_in_flight() {
        let scratch = Scratch::named("torn-tail");
        let path = scratch.journal();

        let first = dropped(maitong(), MAITONG_SUBMISSIONS, at(1_754_000_000));
        let second = admitted(apple(), APPLE_SUBMISSIONS, at(1_754_000_001));
        let third = admitted(maitong(), MAITONG_SUBMISSIONS, at(1_754_000_002));

        let mut ledger = journal(&path);
        record(&mut ledger, first.clone());
        record(&mut ledger, second.clone());
        let landed = read(&path).len();
        record(&mut ledger, third.clone());
        let whole = read(&path);
        drop(ledger);

        for killed_at in landed..whole.len() {
            holds(&path, &whole[..killed_at]);

            let mut kept = vec![first.clone()];
            if killed_at == whole.len() - 1 {
                kept.push(third.clone());
            }

            let ledger = journal(&path);
            assert_eq!(
                verdicts(&ledger, maitong().key()),
                kept,
                "a journal cut at byte {killed_at} does not hold what landed before the cut"
            );
            assert_eq!(
                verdicts(&ledger, apple().key()),
                std::slice::from_ref(&second)
            );
        }
    }

    /// And the run after that one. The record cut short is not continued — the
    /// verdict written next is its own line and reads back — and what landed
    /// before the tear is still there.
    #[test]
    fn a_verdict_recorded_after_a_torn_write_reads_back() {
        let scratch = Scratch::named("after-a-tear");
        let path = scratch.journal();

        let landed = dropped(maitong(), MAITONG_SUBMISSIONS, at(1_754_000_000));
        let torn = admitted(maitong(), MAITONG_SUBMISSIONS, at(1_754_000_001));
        let after = admitted(apple(), APPLE_SUBMISSIONS, at(1_754_000_002));

        let mut ledger = journal(&path);
        record(&mut ledger, landed.clone());
        let whole = read(&path).len();
        record(&mut ledger, torn);
        let cut_short = read(&path);
        drop(ledger);

        holds(&path, &cut_short[..whole + 4]);

        let mut ledger = journal(&path);
        record(&mut ledger, after.clone());
        drop(ledger);

        let ledger = journal(&path);
        assert_eq!(verdicts(&ledger, maitong().key()), [landed]);
        assert_eq!(verdicts(&ledger, apple().key()), [after]);
    }

    /// A journal is a file this ledger wrote, so a path holding something else
    /// is answered rather than read past. The line planted here is whole — it is
    /// not a record cut short — and reading a record out of it would be reading
    /// one out of a file no ledger wrote.
    #[test]
    fn a_file_that_is_not_a_journal_is_not_read_as_one() {
        let scratch = Scratch::named("not-a-journal");
        let path = scratch.journal();

        holds(&path, b"a line no ledger wrote\n");

        assert!(matches!(Journal::at(&path), Err(Unkept::Unread { .. })));
    }

    /// A journal as the ledger wrote it before the funnel had a facts step: one
    /// verdict from each step there was, for the filer
    /// `fixtures/fetch/a-filer-the-gate-admits` admits.
    const BEFORE_THE_FACTS_STEP: &str = concat!(
        r#"368 {"filer":{"key":{"cik":2003750},"ticker":"MGSD","name":"Maitong Sunshine Cultural Development Co., Ltd"},"step":"seed","verdict":{"admitted":{"rule":"the entry names the filer EDGAR keys it under","judged_on":[{"what":"cik","value":"0002003750"}]}},"source":"https://www.sec.gov/files/company_tickers.json","when":{"seconds":1767225600,"nanos":0,"pass":1,"ruleset":1}}"#,
        "\n",
        r#"417 {"filer":{"key":{"cik":2003750},"ticker":"MGSD","name":"Maitong Sunshine Cultural Development Co., Ltd"},"step":"metadata","verdict":{"admitted":{"rule":"files its annual report as a domestic filer","judged_on":[{"what":"annual report","value":"10-K"},{"what":"filed","value":"2026-01-09"}]}},"source":"https://data.sec.gov/submissions/CIK0002003750.json","when":{"seconds":1767225600,"nanos":0,"pass":1,"ruleset":1}}"#,
        "\n",
        r#"384 {"filer":{"key":{"cik":2003750},"ticker":"MGSD","name":"Maitong Sunshine Cultural Development Co., Ltd"},"step":"history","verdict":{"admitted":{"rule":"the filings EDGAR publishes for this filer were retrieved","judged_on":[{"what":"filings","value":"42"}]}},"source":"https://data.sec.gov/submissions/CIK0002003750.json","when":{"seconds":1767225600,"nanos":0,"pass":1,"ruleset":1}}"#,
        "\n",
    );

    fn before_the_facts_step() -> [Record; 3] {
        let when = When::new(
            SystemTime::UNIX_EPOCH + Duration::from_secs(1_767_225_600),
            Pass::new(1),
            Ruleset::version(1),
        );

        [
            Record::new(
                maitong(),
                Step::Seed,
                Verdict::Admitted(Reason::new(
                    "the entry names the filer EDGAR keys it under",
                    "cik",
                    "0002003750",
                )),
                Source::new("https://www.sec.gov/files/company_tickers.json"),
                when,
            ),
            Record::new(
                maitong(),
                Step::Metadata,
                Verdict::Admitted(
                    Reason::new(
                        "files its annual report as a domestic filer",
                        "annual report",
                        "10-K",
                    )
                    .and("filed", "2026-01-09"),
                ),
                Source::new(MAITONG_SUBMISSIONS),
                when,
            ),
            Record::new(
                maitong(),
                Step::History,
                Verdict::Admitted(Reason::new(
                    "the filings EDGAR publishes for this filer were retrieved",
                    "filings",
                    42,
                )),
                Source::new(MAITONG_SUBMISSIONS),
                when,
            ),
        ]
    }

    /// A journal on somebody's disk from before the step was added. Every
    /// verdict in it reads back as the one it was written from, and writing
    /// those verdicts down again gives the same bytes, so no step it holds is
    /// spelled differently now.
    #[test]
    fn a_journal_written_before_the_facts_step_reads_back_as_it_did() {
        let scratch = Scratch::named("before-the-facts-step");
        let path = scratch.journal();
        let kept = before_the_facts_step();

        holds(&path, BEFORE_THE_FACTS_STEP.as_bytes());

        assert_eq!(verdicts(&journal(&path), maitong().key()), kept);
        assert_eq!(
            kept.iter()
                .flat_map(
                    |verdict| written::line(verdict).expect("a record this crate made writes down")
                )
                .collect::<Vec<_>>(),
            BEFORE_THE_FACTS_STEP.as_bytes()
        );
    }

    /// A verdict of the facts step, appended to that journal, reads back as it
    /// was written, under a spelling of its own, behind the verdicts that were
    /// already there and leaving their bytes as they were.
    #[test]
    fn a_verdict_of_the_facts_step_reads_back_as_it_was_written() {
        let scratch = Scratch::named("facts-step");
        let path = scratch.journal();
        let facts = Record::new(
            maitong(),
            Step::Facts,
            Verdict::Admitted(Reason::new(
                "the facts EDGAR publishes for this filer were retrieved",
                "facts",
                1643,
            )),
            Source::new("https://data.sec.gov/api/xbrl/companyfacts/CIK0002003750.json"),
            at(1_767_225_601),
        );

        holds(&path, BEFORE_THE_FACTS_STEP.as_bytes());
        record(&mut journal(&path), facts.clone());

        let mut kept = before_the_facts_step().to_vec();
        kept.push(facts);
        assert_eq!(verdicts(&journal(&path), maitong().key()), kept);

        let whole = read(&path);
        let (before, appended) = whole.split_at(BEFORE_THE_FACTS_STEP.len());
        assert_eq!(before, BEFORE_THE_FACTS_STEP.as_bytes());
        assert!(
            String::from_utf8_lossy(appended).contains(r#""step":"facts""#),
            "the step is spelled {}",
            String::from_utf8_lossy(appended)
        );
    }

    /// The line a facts verdict was written on before the ledger had a `stored`
    /// step. Behind [`BEFORE_THE_FACTS_STEP`], it makes a journal holding one
    /// verdict from each step there was.
    const A_FACTS_VERDICT: &str = concat!(
        r#"390 {"filer":{"key":{"cik":2003750},"ticker":"MGSD","name":"Maitong Sunshine Cultural Development Co., Ltd"},"step":"facts","verdict":{"admitted":{"rule":"the facts EDGAR publishes for this filer were retrieved","judged_on":[{"what":"facts","value":"1643"}]}},"source":"https://data.sec.gov/api/xbrl/companyfacts/CIK0002003750.json","when":{"seconds":1767225600,"nanos":0,"pass":1,"ruleset":1}}"#,
        "\n",
    );

    fn before_the_stored_step() -> (Vec<u8>, [Record; 4]) {
        let [seed, metadata, history] = before_the_facts_step();
        let facts = Record::new(
            maitong(),
            Step::Facts,
            Verdict::Admitted(Reason::new(
                "the facts EDGAR publishes for this filer were retrieved",
                "facts",
                1643,
            )),
            Source::new("https://data.sec.gov/api/xbrl/companyfacts/CIK0002003750.json"),
            history.when(),
        );

        (
            [BEFORE_THE_FACTS_STEP, A_FACTS_VERDICT]
                .concat()
                .into_bytes(),
            [seed, metadata, history, facts],
        )
    }

    /// A journal on somebody's disk from before the `stored` step was added,
    /// holding a verdict of every step there was. It reads back as it did, and
    /// writing it down again gives the same bytes.
    #[test]
    fn a_journal_written_before_the_stored_step_reads_back_as_it_did() {
        let scratch = Scratch::named("before-the-stored-step");
        let path = scratch.journal();
        let (bytes, kept) = before_the_stored_step();

        holds(&path, &bytes);

        assert_eq!(verdicts(&journal(&path), maitong().key()), kept);
        assert_eq!(
            kept.iter()
                .flat_map(
                    |verdict| written::line(verdict).expect("a record this crate made writes down")
                )
                .collect::<Vec<_>>(),
            bytes
        );
    }

    /// A `stored` verdict of each kind, appended to that journal, reads back as
    /// it was written, under a spelling of its own, behind the verdicts that
    /// were already there and leaving their bytes as they were.
    #[test]
    fn a_verdict_of_the_stored_step_reads_back_as_it_was_written() {
        let scratch = Scratch::named("stored-step");
        let path = scratch.journal();
        let (bytes, before) = before_the_stored_step();
        let stored = |verdict| {
            Record::new(
                maitong(),
                Step::Stored,
                verdict,
                Source::new("https://data.sec.gov/api/xbrl/companyfacts/CIK0002003750.json"),
                at(1_767_225_601),
            )
        };
        let appended = [
            stored(Verdict::Admitted(Reason::new("written", "periods", 10))),
            stored(Verdict::Rejected(Reason::new(
                "removed", "step", "metadata",
            ))),
            stored(Verdict::Unjudged(Reason::new("kept", "step", "facts"))),
        ];

        holds(&path, &bytes);
        let mut ledger = journal(&path);
        for verdict in &appended {
            record(&mut ledger, verdict.clone());
        }

        let mut kept = before.to_vec();
        kept.extend(appended);
        assert_eq!(verdicts(&journal(&path), maitong().key()), kept);

        let whole = read(&path);
        let (unmoved, added) = whole.split_at(bytes.len());
        assert_eq!(unmoved, bytes);
        let added = String::from_utf8_lossy(added);
        assert_eq!(
            added.matches(r#""step":"stored""#).count(),
            3,
            "the step is spelled {added}"
        );
    }

    /// The path is the caller's, and so is the directory holding it. A journal
    /// that made the directory would answer a mistyped path with an empty ledger
    /// nobody can find, in place of the mistake.
    #[test]
    fn a_journal_makes_its_file_and_not_the_directory_holding_it() {
        let scratch = Scratch::named("no-directory");

        assert!(matches!(
            Journal::at(scratch.0.join("nothing-made-this").join("verdicts")),
            Err(Unkept::Unwritten { .. })
        ));

        let path = scratch.journal();
        assert!(Journal::at(&path).is_ok());
        assert!(path.exists());
    }

    fn invented(cik: u64, ticker: &str, name: &str) -> Filer {
        Filer::keyed(Cik::new(cik))
            .seen_as(&Ticker::new(ticker))
            .named(name)
    }

    fn first_invented() -> Filer {
        invented(9_000_000_001, "INVA", "Invented Company A")
    }

    fn second_invented() -> Filer {
        invented(9_000_000_002, "INVB", "Invented Company B")
    }

    const INVENTED_SOURCE: &str = "https://example.com/submissions";

    /// Three verdicts of two invented filers, the first filer's on either side
    /// of the second's, written through [`Journal::at`].
    fn three_written(path: &Path) -> [Record; 3] {
        let written = [
            dropped(first_invented(), INVENTED_SOURCE, at(1_754_000_000)),
            admitted(second_invented(), INVENTED_SOURCE, at(1_754_000_001)),
            admitted(first_invented(), INVENTED_SOURCE, at(1_754_000_002)),
        ];
        let mut ledger = journal(path);
        for verdict in &written {
            record(&mut ledger, verdict.clone());
        }
        written
    }

    fn for_reading(path: &Path) -> ReadJournal {
        Journal::for_reading(path)
            .expect("a journal opens for reading")
            .expect("a journal is there")
    }

    fn read_verdicts(journal: &ReadJournal, filer: &Filer) -> Vec<Record> {
        journal
            .ledger()
            .verdicts(filer.key())
            .expect("a journal reads back")
    }

    #[test]
    fn a_journal_opened_for_reading_answers_what_was_written() {
        let scratch = Scratch::named("for-reading");
        let path = scratch.journal();
        let [first, second, third] = three_written(&path);

        let reading = for_reading(&path);

        assert_eq!(read_verdicts(&reading, &first_invented()), [first, third]);
        assert_eq!(read_verdicts(&reading, &second_invented()), [second]);
        let unheld = invented(9_000_000_003, "INVC", "Invented Company C");
        assert!(read_verdicts(&reading, &unheld).is_empty());
        for filer in [first_invented(), second_invented(), unheld] {
            assert_eq!(
                read_verdicts(&reading, &filer),
                verdicts(&journal(&path), filer.key())
            );
        }
    }

    #[test]
    fn opening_for_reading_where_no_file_is_makes_none() {
        let scratch = Scratch::named("for-reading-no-file");

        for nowhere in [
            scratch.journal(),
            scratch.0.join("nothing-made-this").join("verdicts"),
        ] {
            assert!(matches!(Journal::for_reading(&nowhere), Ok(None)));
        }

        let made = fs::read_dir(&scratch.0).expect("the test's directory is there");
        assert_eq!(made.count(), 0);
    }

    /// [`Journal::at`] being refused is what shows the file is one this user
    /// may not write. A user who may write any file, as root may, fails there.
    #[test]
    fn a_file_that_may_only_be_read_opens_for_reading_and_is_left_as_it_was() {
        let scratch = Scratch::named("for-reading-only-readable");
        let path = scratch.journal();
        let [first, second, third] = three_written(&path);

        let mut permissions = fs::metadata(&path).expect("it is there").permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&path, permissions).expect("a test's own file is its to close");
        assert!(matches!(Journal::at(&path), Err(Unkept::Unwritten { .. })));

        let state = || {
            let about = fs::metadata(&path).expect("it is there");
            let changed = about.modified().expect("a file says when it was changed");
            (read(&path), about.len(), changed)
        };
        let before = state();

        let reading = for_reading(&path);
        assert_eq!(read_verdicts(&reading, &first_invented()), [first, third]);
        assert_eq!(read_verdicts(&reading, &second_invented()), [second]);
        drop(reading);

        assert_eq!(state(), before);
        let beside = fs::read_dir(&scratch.0).expect("the test's directory is there");
        assert_eq!(beside.count(), 1);
    }

    /// The types keep a record out of a journal opened for reading. This goes
    /// behind them, on a file this user may write, to what was asked of the
    /// operating system.
    #[test]
    fn the_file_beneath_a_journal_opened_for_reading_takes_no_record() {
        let scratch = Scratch::named("for-reading-takes-none");
        let path = scratch.journal();
        let [first, ..] = three_written(&path);
        let before = read(&path);

        let ReadJournal(mut beneath) = for_reading(&path);

        assert!(matches!(
            beneath.record(first),
            Err(Unkept::Unwritten { .. })
        ));
        assert_eq!(read(&path), before);
    }

    #[test]
    fn a_journal_cut_short_reads_as_far_for_reading_as_it_does_for_writing() {
        let scratch = Scratch::named("for-reading-cut-short");
        let path = scratch.journal();
        let [first, second, third] = three_written(&path);
        let whole = read(&path);
        let last = written::line(&third).expect("a record writes down").len();

        for cut_at in whole.len() - last..whole.len() {
            holds(&path, &whole[..cut_at]);

            let mut kept = vec![first.clone()];
            if cut_at == whole.len() - 1 {
                kept.push(third.clone());
            }

            let reading = for_reading(&path);
            assert_eq!(
                read_verdicts(&reading, &first_invented()),
                kept,
                "cut at byte {cut_at}"
            );
            assert_eq!(
                read_verdicts(&reading, &second_invented()),
                std::slice::from_ref(&second)
            );
            assert_eq!(verdicts(&journal(&path), first_invented().key()), kept);
            assert_eq!(read(&path), whole[..cut_at]);
        }
    }

    #[test]
    fn a_file_that_is_not_a_journal_does_not_open_for_reading() {
        let scratch = Scratch::named("for-reading-not-a-journal");
        let path = scratch.journal();

        holds(&path, b"a line no ledger wrote\n");

        assert!(matches!(
            Journal::for_reading(&path),
            Err(Unkept::Unread { .. })
        ));
    }

    /// What the journal file holds, byte for byte. A test that cuts one short
    /// has to see the bytes; nothing else outside this module does.
    fn read(path: &Path) -> Vec<u8> {
        fs::read(path).expect("a journal a test wrote is there")
    }

    /// The journal file holding exactly `bytes` — which, for a prefix of what it
    /// held, is what a process killed part way through a write leaves behind.
    fn holds(path: &Path, bytes: &[u8]) {
        fs::write(path, bytes).expect("a test writes its own scratch file");
    }
}
