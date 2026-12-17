//! The golden fixture harness for the fetch stage.
//!
//! A fixture is a directory under `fixtures/fetch/`, and the directory's name
//! says what the case pins. It holds:
//!
//! - `expected` — what the stage must answer, rendered by this file.
//! - one file per recorded response, at the path its URL names:
//!   `www.sec.gov/files/company_tickers.json` is the answer to
//!   `https://www.sec.gov/files/company_tickers.json`.
//! - `ticker` — the symbol the case asks about, one line, where the case is
//!   about what one filer has filed.
//! - `cik` — the filer the case asks about, one line, where the case is about
//!   the facts that filer reported rather than the filings it made.
//!
//! A case that holds a `cik` holds the filer's submissions document beside its
//! company facts, because a retrieval of facts asks for the history after them
//! and joins each fact to the report date that history publishes for its
//! filing. A facts case without one would have no join to pin, and would stop
//! at that second request.
//!
//! A case holds one of those two, or neither. Neither makes it a pass of the
//! whole funnel over the filers its recordings publish, and what it pins is the
//! verdicts that pass put on record and the histories and facts it handed on.
//! Both would be two cases in one directory, and the harness refuses it rather
//! than resolving it in an order a reader would have to know.
//!
//! The responses are recordings, taken from EDGAR and committed as they
//! arrived. Nothing here is written by hand, and that is the point: a response
//! composed from memory has the shape somebody remembers rather than the shape
//! the source publishes, and the difference between the two is invisible until
//! it has been believed for a while. To add or refresh a case, run the stage's
//! own recorder — `crates/fetch/src/bin/record.rs` — naming who you are as
//! EDGAR's access policy requires, the case to record into, and the URLs to
//! ask for:
//!
//! ```text
//! cargo run -p vfi-fetch --bin record -- \
//!     "you you@example.com" fixtures/fetch/<case> \
//!     https://www.sec.gov/files/company_tickers.json
//! ```
//!
//! That is the one way to record a case, and it goes out through this stage
//! rather than through some other client because the two do not receive the
//! same thing. A coding undone, a redirect followed, an answer read as a
//! document that is not one — each of those happens between the wire and the
//! body, and a case recorded elsewhere pins whoever did them, leaving this
//! stage only assumed to agree.
//!
//! The seed document a funnel case reads is the one exception to "committed as
//! it arrived", and it is worth saying out loud. EDGAR's ticker map publishes
//! every listed filer, and a pass over all of them would want a recorded
//! metadata document for each — ten thousand of them, which is not a fixture
//! anybody commits. So a funnel case keeps the rows for the filers it is about
//! and drops the rest. Every row it keeps is EDGAR's, byte for byte, under the
//! row number EDGAR gave it; nothing is written, only left out.
//!
//! The filer a facts case is recorded from is a choice, and the first one is
//! recorded here so the second is a different case rather than a copy of this
//! one. `every-fact-a-filer-reported` is CIK 0002003750, the filer
//! `a-filer-the-gate-admits` already admits — a domestic 10-K filer whose whole
//! history fits one page. It was chosen for being small enough to commit whole
//! and still wide enough to have something to say: two taxonomies, six units
//! including two nobody would filter for, both period shapes, both an annual
//! and a quarterly form, and amounts that are decimals as well as integers. A
//! second facts case earns its place by differing in one of those — a filer
//! that amended a filing, one that changed its fiscal year, one whose history
//! is decades rather than years.
//!
//! A funnel case whose pass admits a filer at its history step reaches the
//! facts step too, so it holds that filer's company facts. The one in
//! `a-filer-the-gate-admits` is the recording `every-fact-a-filer-reported`
//! holds, byte for byte, and not a second recording of it. Its submissions
//! document is its own and newer than the one beside the facts there, and names
//! all ten filings the facts were reported in.
//!
//! `a-filer-that-changed-its-fiscal-year` takes the middle one, because it is
//! the case `docs/adr/period-alignment.md` says no filer in the repository has
//! yet. It is CIK 0001859199, which moved its year end from 30 April to
//! 31 December, and the change is in the filer's own dates rather than in
//! anything labelling them: the years either side stand at their own length,
//! 2022-05-01 to 2023-04-30 and 2024-01-01 to 2024-12-31, with a 245-day
//! transition period of 2023-05-01 to 2023-12-31 between them, reported on a
//! 10-KT. Its quarters run on two calendars that never coincide — May to July
//! and August to October before the change, January to March and April to June
//! and July to September after it. Nothing reads any of that here. What a
//! fiscal-year change does to a period is the alignment ruleset's, and this is
//! the recording the fixture that pins it will be written against.
//!
//! The submissions document in `every-fact-a-filer-reported` is the one
//! `a-ticker-resolves-to-its-history` recorded, byte for byte, and it is older
//! than the facts beside it. That is on purpose: the facts name a tenth
//! periodic filing, `0001213900-26-088707`, filed after that history was
//! recorded, and its 193 facts are what pin a report period end left empty
//! where the history does not name the filing. A history recorded later would
//! name it. The one in `a-filer-that-changed-its-fiscal-year` was recorded
//! after its facts, and names every filing they do.
//!
//! `a-filer-whose-key-is-a-bare-number` takes a difference neither of those
//! could: its company facts document spells the filer's key as the bare number
//! `1715819`, where both of theirs spell the ten-digit string. That is the
//! spelling most filers' documents carry, and it is the one case that fails if
//! the reader refuses it or lets the digits cross unpadded. It is CIK
//! 0001715819, chosen for being small enough to commit whole — 4461 facts, and
//! a history of 136 filings on one page, so the case holds every request it
//! makes — and for a history that names every filing its facts were reported
//! in. It carries amendments, a 10-K/A and 10-Q/As, and nothing reads them
//! here. A fourth facts case earns its place the way these did, on what is
//! left: a case about an amendment, or a history of decades.
//!
//! `a-filer-whose-shareholders-equity-is-negative` takes neither, because what
//! it differs in is a sign rather than a shape: it is the case recorded for a
//! filer whose liabilities exceed its assets. It is CIK 0002011954, whose
//! company facts document spells its key as the ten-digit string. At every
//! balance sheet it states under `us-gaap:StockholdersEquity` — the element the
//! committed registry reaches `shareholders_equity` by — the value is published
//! with a minus sign: 2024-12-29 on its 10-K, and 2025-03-30, 2025-06-29 and
//! 2025-09-28 on its 10-Qs. The three cases above carry a negative value under
//! that element at some instants too, and none was recorded for it. The filer's
//! deficit at 2023-12-31 is published under `us-gaap:MembersEquity` instead, and
//! the one at 2024-03-31 under each element by a different 10-Q. It was chosen
//! for being small enough to commit whole — 1157 facts, every one from a 10-K
//! or a 10-Q, and a history of 86 filings on one page that names every filing
//! they were reported in.
//!
//! `a-filer-that-suspended-its-dividend` is the case recorded for a filer that
//! paid a dividend and then stopped, rather than one that never started. It is
//! CIK 0001778784, whose company facts document spells its key as the bare
//! number `1778784`. What it pins is said in periods, because a period missing
//! from a paying history reads as a suspension too. A dividend is reported in
//! each of the eleven consecutive filings whose report period ends 2020-06-30,
//! 2020-09-30, 2020-12-31, 2021-03-31, 2021-06-30, 2021-09-30, 2021-12-31,
//! 2022-03-31, 2022-06-30, 2022-09-30 and 2022-12-31: each carries a non-zero
//! value at its own period end under both
//! `us-gaap:CommonStockDividendsPerShareDeclared` and
//! `us-gaap:PaymentsOfDividends`, the elements the committed registry reaches
//! `dividends_declared_per_share` and `dividends_paid` by. After 2022-12-31
//! none is. The eleven filings whose report period ends 2023-03-31,
//! 2023-06-30, 2023-09-30, 2023-12-31, 2024-03-31, 2024-06-30, 2024-09-30,
//! 2024-12-31, 2025-03-31, 2025-06-30 and 2025-09-30 carry no fact at it under
//! either of those or under `PaymentsOfDividendsCommonStock` or
//! `PaymentsOfDividendsPreferredStockAndPreferenceStock`, and no fact under any
//! of the four is for a period ending after 2022. That silence is the filer's
//! and not a tag it moved to: from 2023-06-30 on, all but the filing at
//! 2024-03-31 state a zero for the year to date, under `us-gaap:DividendsCash`
//! in 2023 and `us-gaap:Dividends` after, neither of which the registry maps. The three filings before the
//! paying run, at 2019-09-30, 2019-12-31 and 2020-03-31, are silent too, and
//! are a dividend not yet begun: the half year to 2020-06-30 declares the same
//! 0.03 as its second quarter. It was chosen for a suspension plain in its own
//! facts and for being small enough to commit whole — 12083 facts, every one
//! from a 10-K or a 10-Q, and a history of 313 filings on one page that names
//! every filing they were reported in.
//!
//! `a-filer-whose-shape-has-no-gross-profit` is the case recorded for the filer
//! the milestone names among the golden fixtures, the one whose statements do
//! not fit the ordinary shape. It is CIK 0002033615, Magnolia Bancorp, whose
//! company facts document spells its key as the ten-digit string. What it pins
//! is an absence, stated over the registry as it stands: `gross_profit` is
//! reached by `us-gaap:GrossProfit`, or by a difference between `revenue` and
//! one of `us-gaap:CostOfRevenue`, `CostOfGoodsAndServicesSold`,
//! `CostOfGoodsSold` and `CostOfServices`. The document carries no element of
//! any of those five names, under any of its taxonomies, so not one of the
//! eight filings its facts were reported in states a fact under one.
//!
//! The kind that absence is correct for is `bank`, read off this filer's own
//! facts against the vocabulary's clause for it — a depository or lender
//! earning net interest income and fees, funded by deposits and borrowings,
//! presenting an unclassified balance sheet ordered by liquidity rather than by
//! term. Nothing asserts the kind here. That is `registry/filers/`, decided
//! against different evidence in a task of its own, and this diff adds no file
//! there.
//!
//! The balance sheet closes to the dollar at both year ends and subtotals no
//! current section at either. At 2024-12-31 (10-K filed 2025-03-28) Assets
//! 43,962,000 is loans of 30,627,000 under
//! FinancingReceivableExcludingAccruedInterestAfterAllowanceForCreditLoss, with
//! CashAndDueFromBanks 9,937,000, PropertyPlantAndEquipmentNet 1,506,000,
//! OtherAssets 1,470,000, FederalHomeLoanBankStock 351,000, InterestReceivable
//! 68,000 and InterestBearingDepositsInBanks 3,000; and Liabilities 30,046,000
//! is Deposits 29,535,000 with AdvancePaymentsByBorrowersForTaxesAndInsurance
//! 343,000, AccruedLiabilitiesAndOtherLiabilities 145,000,
//! DeferredIncomeTaxLiabilitiesNet 21,000 and
//! InterestPayableCurrentAndNoncurrent 2,000. At 2025-12-31 (10-K filed
//! 2026-03-16) Assets 37,396,000 is 30,719,000, 4,513,000, 1,497,000, 234,000,
//! 367,000 and 66,000 under the same elements, and Liabilities 17,400,000 is
//! Deposits 16,852,000 with 485,000 and 63,000. The deposits are
//! InterestBearingDepositLiabilities 27,852,000 and
//! NoninterestBearingDepositLiabilities 1,683,000 at the earlier instant, and
//! 15,193,000 and 1,659,000 at the later. The borrowings are the Federal Home
//! Loan Bank's: AdvancesFromFederalHomeLoanBanks 500,000 at 2023-12-31, and
//! over 2024 ProceedsFromFederalHomeLoanBankBorrowings and
//! RepaymentsOfFederalHomeLoanBankBorrowings of 855,000 each.
//!
//! The income statement runs interest income to interest expense to net
//! interest income, and carries no line above that for a cost of revenue to be
//! subtracted from. Over 2024 (10-K filed 2025-03-28)
//! InterestAndDividendIncomeOperating 1,458,000 —
//! InterestAndFeeIncomeLoansAndLeases 1,337,000,
//! InterestIncomeDepositsWithFinancialInstitutions 102,000 and
//! DividendIncomeOperating 19,000 — less InterestExpenseOperating 390,000 is
//! InterestIncomeExpenseNet 1,068,000, which
//! ProvisionForLoanLeaseAndOtherLosses of 0 leaves as
//! InterestIncomeExpenseAfterProvisionForLoanLoss 1,068,000; with
//! NoninterestIncome 35,000 and NoninterestExpense 1,230,000 that comes to
//! -127,000 before tax. Over 2025 (10-K filed 2026-03-16)
//! InterestIncomeOperating 1,576,000 less 240,000 is 1,336,000, the provision
//! is 0 again, and 34,000 against 1,561,000 comes to -191,000, which
//! IncomeTaxExpenseBenefit -21,000 leaves as NetIncomeLoss -170,000. The 2024
//! run does not close that last step in the filing that states it:
//! IncomeTaxExpenseBenefit there is -26,977, the one figure that filing does
//! not round to thousands, and -127,000 less it is -100,023 against the
//! NetIncomeLoss -100,000 beside it. The 10-K filed
//! 2026-03-16 states that year's tax as -27,000 and closes.
//!
//! The elements those two statements are built from are what the `operating`
//! clause has no place for: Deposits and its two halves,
//! AdvancesFromFederalHomeLoanBanks, FederalHomeLoanBankStock,
//! FinancingReceivableExcludingAccruedInterestAfterAllowanceForCreditLoss,
//! InterestAndDividendIncomeOperating and InterestIncomeOperating,
//! InterestExpenseOperating, InterestIncomeExpenseNet,
//! ProvisionForLoanLeaseAndOtherLosses,
//! InterestIncomeExpenseAfterProvisionForLoanLoss, NoninterestIncome and
//! NoninterestExpense. Beside them the document states what a regulator reads
//! and a manufacturer does not: TierOneLeverageCapitalToAverageAssets 0.378 at
//! 2024-12-31 and 0.4648 at 2025-12-31, against the adequacy and
//! well-capitalised minimums it is published with.
//!
//! The other three non-operating kinds are refused by the same facts. No
//! element in the document names a premium, a policy, a claim or an insurance
//! reserve, so nothing reads as the insurer clause. The only element naming
//! real estate is TransferToOtherRealEstate — 39,000 over 2024, 0 over 2023 and
//! over 2025 — which is property taken out of loans rather than property the
//! filer earns rent on: the balance sheets above carry no real estate at cost
//! and no depreciation accumulated against one, and OperatingLeaseLeaseIncome
//! 24,000 over 2024 sits inside NoninterestIncome of 35,000, beside
//! RevenueFromContractWithCustomerExcludingAssessedTax 9,000 and
//! NoninterestIncomeOther 2,000, against interest and dividend income of
//! 1,458,000. And no element names a portfolio, an investment carried at fair
//! value, or the filer's net assets: FederalHomeLoanBankStock 351,000 and
//! 367,000 is the holding membership of that bank requires, and the one
//! fair-value element, FairValueDisclosureOffbalanceSheetRisksAmountLiability
//! 2,180,000 at 2026-06-30, is a commitment off the balance sheet.
//!
//! Five other concepts carry a clause narrower than all five kinds, and this
//! filer's statements show where each stands. `current_assets`,
//! `current_liabilities` and `inventory` apply to `operating` alone, and the
//! registry reaches them by `us-gaap:AssetsCurrent`, `LiabilitiesCurrent` and
//! `InventoryNet` — none of which the document carries, the balance sheets
//! above being the whole of what it presents. `short_term_investments` applies
//! to `operating` alone too, and none of `ShortTermInvestments`,
//! `MarketableSecuritiesCurrent`,
//! `AvailableForSaleSecuritiesDebtSecuritiesCurrent` and
//! `OtherShortTermInvestments`, the four the registry reaches it by, appears
//! either. `operating_income` applies to `operating` and `reit`, and
//! `us-gaap:OperatingIncomeLoss`, the one element the registry reaches it by,
//! is absent as well; where it would sit the filer states
//! `IncomeLossFromContinuingOperationsBeforeIncomeTaxesExtraordinaryItemsNoncontrollingInterest`.
//!
//! It was chosen for an absence plain in its own facts and for being small
//! enough to commit whole — 2591 facts, three taxonomies and four units, every
//! fact from a 10-K, a 10-Q or a 10-Q/A, and a history of 53 filings on one
//! page that names all eight of the filings they were reported in. Nothing
//! reads the case yet.
//!
//! No case reaches the network. The transport below answers from the case
//! directory and has no wire under it, so a request nothing recorded is a
//! fixture that was never finished — it stops the case and says which file to
//! record, rather than quietly reaching for the real thing.
//!
//! `expected` is never generated by the code it checks: an expected result the
//! subject wrote proves only that the subject agrees with itself. It is written
//! from the recording instead — a history of a thousand filings is read out of
//! the recorded document by something that is not this crate, and what the two
//! readings are being asked is whether they agree.
//!
//! `cargo test` does not select this target (`test = false` in the manifest);
//! `scripts/gates.sh` runs it by name, for the reason the normalize harness
//! gives: the test gate and the fixtures gate have to be able to go red apart.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry as Taken;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use vfi_contracts::fetch_normalize::{Filer, Period};
use vfi_fetch::funnel::{Calendar, Sweep, admitted, run};
use vfi_fetch::ledger::{FilerKey, FilerLedger, InMemory, Pass, Record, Step, Verdict};
use vfi_fetch::{
    Cik, Cleared, Declaration, Egress, Filing, History, Pace, Response, Retrieved, Ticker,
    Transport, company_facts, filing_history,
};

/// `fixtures/<stage>/` is this harness's half of `fixtures/`, and it is what
/// scripts/gates.sh reads to decide which harnesses to run. A stage directory
/// with no harness to match is a fixture nobody runs, so the gate goes red
/// there rather than here.
const STAGE: &str = "fetch";

/// The files a case holds itself, as opposed to the recordings, which sit under
/// a directory named for the host they came from.
const TICKER: &str = "ticker";
const CIK: &str = "cik";
const EXPECTED: &str = "expected";

fn stage_fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(STAGE)
}

/// The directories inside `dir`, in name order: `read_dir` yields whatever
/// order the filesystem holds them in, and a failure list that reorders between
/// two runs of the same tree is one nobody can diff.
///
/// One case is one of these under `fixtures/fetch/`, and one host a case
/// recorded from is one of these under the case.
fn subdirectories(dir: &Path) -> Vec<PathBuf> {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: cannot be read ({e})", dir.display()));

    let mut found: Vec<PathBuf> = entries
        .map(|entry| {
            entry
                .unwrap_or_else(|e| panic!("{}: an entry cannot be read ({e})", dir.display()))
                .path()
        })
        .filter(|path| path.is_dir())
        .collect();

    found.sort();
    found
}

fn read(case: &Path, name: &str) -> String {
    let path = case.join(name);
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: a case holds a {name} ({e})", path.display()))
}

/// What a case asks the stage for, read off which of its own files it holds.
enum Asked {
    /// What one filer has filed, looked up by the symbol it trades under.
    History(Ticker),
    /// What one filer reported, asked for by the key EDGAR answers to.
    Facts(Cik),
    /// A pass of the whole funnel over the filers the case's recordings
    /// publish.
    Pass,
}

impl Asked {
    fn of(case: &Path) -> Self {
        let names_ticker = case.join(TICKER).exists();
        let names_filer = case.join(CIK).exists();

        assert!(
            !(names_ticker && names_filer),
            "{}: holds a {TICKER} and a {CIK}, and a case asks one thing",
            case.display()
        );

        if names_ticker {
            Asked::History(Ticker::new(read(case, TICKER).trim()))
        } else if names_filer {
            let named = read(case, CIK);
            let named = named.trim();
            let key = named.parse().unwrap_or_else(|_| {
                panic!(
                    "{}: a {CIK} is the number EDGAR keys a filer by, and {named:?} is not one",
                    case.display()
                )
            });
            Asked::Facts(Cik::new(key))
        } else {
            Asked::Pass
        }
    }
}

/// Every recorded response in a case, keyed by the URL it is the answer to.
///
/// Read up front rather than on demand, so that a recording nothing asks for is
/// visible: a case that stopped following a page would still pass on the
/// records it did read, and the file left unread is the only sign of it.
fn recordings(case: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut recorded = BTreeMap::new();

    for host in subdirectories(case) {
        let name = host
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        collect(&host, &format!("https://{name}"), &mut recorded);
    }

    assert!(
        !recorded.is_empty(),
        "{}: holds no recorded response, so there is nothing for the case to read",
        case.display()
    );
    recorded
}

fn collect(dir: &Path, url: &str, recorded: &mut BTreeMap<String, Vec<u8>>) {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: cannot be read ({e})", dir.display()));

    for entry in entries {
        let path = entry
            .unwrap_or_else(|e| panic!("{}: an entry cannot be read ({e})", dir.display()))
            .path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let url = format!("{url}/{name}");

        if path.is_dir() {
            collect(&path, &url, recorded);
        } else {
            let body = fs::read(&path)
                .unwrap_or_else(|e| panic!("{}: cannot be read ({e})", path.display()));
            recorded.insert(url, body);
        }
    }
}

/// The status a recording is answered with. A case pinning anything else would
/// have to record the status beside the body, and none does: what is pinned
/// here is what the stage makes of a document, and a document is what EDGAR
/// answers 200 with.
const RECORDED_STATUS: u16 = 200;

/// A transport with no wire under it, answering out of one case directory.
struct Recorded {
    case: PathBuf,
    recorded: BTreeMap<String, Vec<u8>>,
    read: Vec<String>,
}

impl Recorded {
    fn of(case: &Path) -> Self {
        Self {
            case: case.to_owned(),
            recorded: recordings(case),
            read: Vec::new(),
        }
    }

    /// Which recordings the case never asked for. A file here is either a
    /// request the stage stopped making or a recording taken for a case that
    /// was then written differently, and both are worth knowing about.
    fn unread(&self) -> Vec<&str> {
        self.recorded
            .keys()
            .filter(|url| !self.read.contains(url))
            .map(String::as_str)
            .collect()
    }
}

impl Transport for Recorded {
    fn send(&mut self, request: Cleared<'_>) -> io::Result<Response> {
        let url = request.url();

        // Not an error the stage is asked to handle. A missing recording is an
        // unfinished fixture, and answering one with a failure would pin the
        // stage's behaviour on a case nobody meant to write.
        let body = self.recorded.get(url).unwrap_or_else(|| {
            panic!(
                "{}: nothing recorded for {url}\n  record it, into {}",
                self.case.display(),
                self.case.join(url.trim_start_matches("https://")).display()
            )
        });

        self.read.push(url.to_owned());
        Ok(Response {
            status: RECORDED_STATUS,
            body: body.clone(),
        })
    }
}

/// Who these cases say is asking. A declaration is the user's to supply, and
/// this is a test standing in for one; the address is `.invalid`, which by
/// RFC 2606 reaches nobody, and nothing here is sent anywhere in any case.
fn declaration() -> Declaration {
    Declaration::new("VFI fixture harness nobody@example.invalid").expect("this names somebody")
}

/// What the stage answered, as text.
///
/// Every record is shown with the request it came from, because that is half of
/// what these cases pin. Sources are written where they change rather than on
/// every line: the records of one request arrive together, so a record filed
/// under the wrong one shows up as a heading in the wrong place.
fn render(ticker: &Ticker, retrieved: &Retrieved, out: &mut String) {
    let _ = writeln!(out, "ticker {ticker}");

    match retrieved {
        Retrieved::UnknownTicker { ticker, source } => {
            let _ = writeln!(out, "unknown to EDGAR, which does not name {ticker}");
            let _ = writeln!(out, "  looked up in {source}");
        }
        Retrieved::NoFilings { company, source } => {
            let _ = writeln!(out, "company {} {}", company.cik(), company.name());
            let _ = writeln!(out, "  named by {}", company.source());
            let _ = writeln!(out, "no filings");
            let _ = writeln!(out, "  published by {source}");
        }
        Retrieved::History(history) => render_history(history, out),
    }
}

fn render_history(history: &History, out: &mut String) {
    let company = history.company();

    let _ = writeln!(out, "company {} {}", company.cik(), company.name());
    let _ = writeln!(out, "  named by {}", company.source());
    let _ = writeln!(out, "filings {}", history.filings().len());
    let _ = writeln!(out, "  published by {}", history.source());

    let mut carried_by = None;
    for filing in history.filings() {
        if carried_by != Some(filing.source()) {
            let _ = writeln!(out, "  from {}", filing.source());
            carried_by = Some(filing.source());
        }
        render_filing(filing, out);
    }
}

/// One line per filing, with no column widened to fit the widest value in the
/// case: a form type longer than the rest would otherwise move every line in
/// the file, and a golden result is read as a diff.
fn render_filing(filing: &Filing, out: &mut String) {
    let _ = writeln!(
        out,
        "    {} {} filed {} period {} doc {}",
        filing.accession(),
        filing.form(),
        filing.filed(),
        filing.period().unwrap_or("none"),
        filing.document(),
    );
}

/// What the retrieval hands the boundary, as text.
///
/// Every fact on a line of its own, in the order the retrieval put them in, and
/// every one of its nine fields on that line. Nothing is summarised and
/// nothing is sampled, because the two properties this shape of case exists for
/// are that no fact was dropped and no value was rewritten — and a rendering
/// that folded a thousand facts into a count would be blind to both.
///
/// An empty report period end is written `none`, as a filing's empty period
/// is, so every field is one word on the line and none is trailing space.
fn render_facts(filer: &Filer, out: &mut String) {
    let _ = writeln!(out, "filer {}", filer.cik);
    let _ = writeln!(out, "  retrieved from {}", filer.retrieved_from);
    let _ = writeln!(out, "facts {}", filer.facts.len());

    for fact in &filer.facts {
        let _ = writeln!(
            out,
            "    {} {} {} {} value {} in {} {} filed {} report period end {}",
            fact.taxonomy,
            fact.tag,
            fact.unit,
            period(&fact.period),
            fact.value,
            fact.accession,
            fact.form,
            fact.filed,
            match &*fact.report_period_end {
                "" => "none",
                date => date,
            },
        );
    }
}

/// A period as whichever of the two shapes it is.
fn period(period: &Period) -> String {
    match period {
        Period::Instant { at } => format!("at {at}"),
        Period::Duration { start, end } => format!("from {start} to {end}"),
    }
}

/// The boundary's third property, read off what a case produced: taxonomy, tag,
/// unit, period and accession identify a fact, and no two facts crossing share
/// those five while carrying different values.
///
/// Checked over a recorded document rather than stated as a type, because it is
/// a property of what EDGAR publishes and not of the code that reads it. Two
/// values under one key would mean the document publishes a dimensioned fact —
/// a consolidated figure and a segment of it, say — and which of them a later
/// stage should take is a decision above the run that finds one. So both are
/// reported and neither is chosen, and the case goes red until somebody decides.
fn collisions(filer: &Filer) -> Vec<String> {
    let mut carried: BTreeMap<(&str, &str, &str, String, &str), &str> = BTreeMap::new();
    let mut found = Vec::new();

    for fact in &filer.facts {
        let identity = (
            fact.taxonomy.as_ref(),
            fact.tag.as_ref(),
            fact.unit.as_ref(),
            period(&fact.period),
            fact.accession.as_ref(),
        );

        match carried.entry(identity) {
            Taken::Vacant(slot) => {
                slot.insert(&fact.value);
            }
            Taken::Occupied(taken) if *taken.get() != fact.value.as_ref() => {
                let (taxonomy, tag, unit, period, accession) = taken.key();
                found.push(format!(
                    "{taxonomy} {tag} {unit} {period} in {accession} carries {} and {}",
                    taken.get(),
                    fact.value
                ));
            }
            Taken::Occupied(_) => {}
        }
    }

    found
}

/// The sweep a funnel case runs as. Both halves are the case's rather than the
/// machine's: the pass so that every verdict carries a number the file can pin,
/// and the moment because a record that read the machine's clock could only be
/// checked by running the case at the instant it was recorded.
const PASS: Pass = Pass::new(1);
const MOMENT: Duration = Duration::from_secs(1_767_225_600);

/// A calendar standing still at [`MOMENT`]. That every verdict carries the date
/// the pass was given, rather than the one the machine holds, is half of what a
/// funnel case pins — a step that reached for the clock itself would show up
/// here as every line changing at once.
struct Stopped;

impl Calendar for Stopped {
    fn now(&self) -> SystemTime {
        UNIX_EPOCH + MOMENT
    }
}

/// A pass of the whole funnel over the filers the case's recordings publish,
/// rendered as the verdicts it put on record and the histories and facts it
/// handed on.
///
/// The ledger is in memory, because what a case is about is the verdicts and
/// not the file they would be written to. What comes back from the pass is the
/// keys it considered; who those verdicts admitted is read out of the ledger,
/// which is the same derivation the funnel itself does.
///
/// A retrieved history is shown as a line and not as its filings, and facts
/// handed on as a count and not fact by fact. What the filings are is pinned by
/// the cases that ask about one ticker, and what the facts are by the cases
/// that ask about one filer; pinning either twice would mean a filer that filed
/// once more moving two files.
fn render_pass<T: Transport>(edgar: &mut Egress<T>, out: &mut String) {
    let sweep = Sweep::new(PASS, Stopped);
    let mut ledger = InMemory::new();
    let mut retrieved = Vec::new();
    let mut reported = Vec::new();

    let considered = match run(
        edgar,
        &mut ledger,
        &sweep,
        |history| retrieved.push(history),
        |facts| reported.push(facts),
    ) {
        Ok(considered) => considered,
        Err(why) => {
            let _ = writeln!(out, "no pass, {why}");
            return;
        }
    };

    for key in &considered {
        render_filer(&ledger, key, out);
    }

    let admitted =
        admitted(&ledger, Step::Facts, &considered).expect("a ledger in memory refuses nothing");

    if admitted.is_empty() {
        let _ = writeln!(out, "admitted nobody");
    }
    for record in &admitted {
        let _ = writeln!(out, "admitted {}", key_of(record.filer().key()));
    }

    for history in &retrieved {
        let _ = writeln!(
            out,
            "retrieved {} {} filings",
            history.company().cik(),
            history.filings().len()
        );
    }

    for filer in &reported {
        let _ = writeln!(out, "handed on {} {} facts", filer.cik, filer.facts.len());
    }
}

fn render_filer(ledger: &InMemory, key: &FilerKey, out: &mut String) {
    let verdicts = ledger
        .verdicts(key)
        .expect("a ledger in memory refuses nothing");

    let _ = writeln!(out, "filer {}", key_of(key));
    if let Some(first) = verdicts.first() {
        if let Some(ticker) = first.filer().ticker() {
            let _ = writeln!(out, "  seen as {ticker}");
        }
        if let Some(name) = first.filer().name() {
            let _ = writeln!(out, "  named {name}");
        }
    }

    for record in &verdicts {
        render_verdict(record, out);
    }
}

fn render_verdict(record: &Record, out: &mut String) {
    let step = match record.step() {
        Step::Seed => "seed",
        Step::Metadata => "metadata",
        Step::History => "history",
        Step::Facts => "facts",
    };
    let verdict = match record.verdict() {
        Verdict::Admitted(_) => "admitted",
        Verdict::Rejected(_) => "rejected",
        Verdict::Unjudged(_) => "not judged",
    };
    let reason = record.verdict().reason();

    let _ = writeln!(out, "  {step} {verdict}: {}", reason.name());
    for judged in reason.judged_on() {
        let _ = writeln!(out, "    {} {}", judged.what(), judged.value());
    }
    let _ = writeln!(out, "    from {}", record.source());

    let when = record.when();
    let moment = when
        .moment()
        .duration_since(UNIX_EPOCH)
        .expect("the moment a case gives is after the epoch");
    let _ = writeln!(
        out,
        "    at {} pass {} rules {}",
        moment.as_secs(),
        when.pass().as_number(),
        when.ruleset().as_number()
    );
}

/// A key as one line: the identifier where there is one, and what the entry was
/// listed as where there is not. The two cannot be confused for each other,
/// which is the distinction a seed verdict exists to keep.
fn key_of(key: &FilerKey) -> String {
    match key {
        FilerKey::Cik(cik) => cik.to_string(),
        FilerKey::Unresolved(listed) => format!("unresolved {listed}"),
    }
}

/// The first line the two disagree on, rather than both files whole. A golden
/// failure is read by someone deciding which of the two is wrong, and that
/// decision is made at the difference.
fn difference(expected: &str, produced: &str) -> String {
    let mut expected = expected.lines();
    let mut produced = produced.lines();
    let mut number = 1;

    loop {
        match (expected.next(), produced.next()) {
            (None, None) => {
                return "every line matches, so the two differ in what follows the last one"
                    .to_owned();
            }
            (e, p) if e == p => number += 1,
            (e, p) => {
                return format!(
                    "line {number}\n      expected: {}\n      produced: {}",
                    show(e),
                    show(p)
                );
            }
        }
    }
}

/// Quoted and escaped, because a difference that is only trailing whitespace is
/// invisible printed bare and is exactly the kind a golden gate catches.
fn show(line: Option<&str>) -> String {
    match line {
        Some(line) => format!("{line:?}"),
        None => "end of file".to_owned(),
    }
}

#[test]
fn every_fixture_produces_its_expected_result() {
    let dir = stage_fixtures();
    let cases = subdirectories(&dir);

    // An empty sweep is not an absence: the baseline is committed, so no case
    // here means the baseline was deleted, and a gate that passes over nothing
    // reads exactly like one that is holding.
    assert!(
        !cases.is_empty(),
        "{}: holds no fixture, so this gate checks nothing",
        dir.display()
    );

    let mut produced = String::new();
    let mut failures = String::new();

    for case in &cases {
        let name = case.file_name().unwrap_or_default().to_string_lossy();
        let expected = read(case, EXPECTED);

        // A pace of its own per case, against the machine's clock. Nothing
        // waits: a turn is owed only to the request after it, and these
        // requests reach no source to owe anything to.
        let mut egress = Egress::new(Recorded::of(case), declaration(), Pace::system());

        produced.clear();
        match Asked::of(case) {
            Asked::History(ticker) => match filing_history(&mut egress, &ticker) {
                Ok(retrieved) => render(&ticker, &retrieved, &mut produced),
                Err(why) => {
                    let _ = writeln!(produced, "ticker {ticker}");
                    let _ = writeln!(produced, "not retrieved, {why}");
                }
            },
            Asked::Facts(cik) => match company_facts(&mut egress, cik) {
                Ok(filer) => {
                    render_facts(&filer, &mut produced);
                    for collision in collisions(&filer) {
                        failures.push_str(&format!(
                            "    fixtures/{STAGE}/{name}: two facts share what identifies one, \
                             and {collision}\n"
                        ));
                    }
                }
                Err(why) => {
                    let _ = writeln!(produced, "filer {cik}");
                    let _ = writeln!(produced, "not retrieved, {why}");
                }
            },
            Asked::Pass => render_pass(&mut egress, &mut produced),
        }

        if produced != expected {
            failures.push_str(&format!(
                "    fixtures/{STAGE}/{name}: {}\n",
                difference(&expected, &produced)
            ));
        }

        for url in egress.transport().unread() {
            failures.push_str(&format!(
                "    fixtures/{STAGE}/{name}: {url} is recorded and the case never asked for it\n"
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "the stage no longer produces what these fixtures expect:\n{failures}"
    );
}
