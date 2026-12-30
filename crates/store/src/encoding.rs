//! The kept hand-over as text, and back.
//!
//! One item per line, each indented two spaces deeper than the item it belongs
//! to. A line is tokens separated by one space. A word is lowercase ASCII
//! letters, digits and `_`, and names a shape, a concept, a kind or a count.
//! Text is any characters between `"`s, in which `\\`, `\"` and `\u{…}`, the
//! last in lowercase hexadecimal for a control character, stand for the one
//! character they name. Every value has one spelling, so what decodes encodes
//! again to the same bytes, and anything else fails to decode.
//! `schema/v2.handover` holds every line this writes.
//!
//! A value read from a filing holds, below its own tags, a `beside` line for
//! each figure kept beside it, in the order the hand-over holds them: the
//! figure's amount and its rule, with its own tags below it. A metric with a
//! figure holds a line below it for each note of that figure, as a metric that
//! is absent holds one for each reason.
//!
//! Decoding builds every value through the contract's public constructors, and
//! each reason and each note from its witness in the decoded history or
//! crossing, so one naming a state the history or crossing does not hold fails
//! to decode.
//!
//! Every change to what this reads or writes is a new schema version.

use std::fmt::Write as _;
use std::num::NonZeroU32;

use vfi_contracts::analyze_store::{
    BasisUnproven, CoveredRange, CurrencyUnproven, HandOver, Metric, Names, NoPrice, Note, Noted,
    Notes, Outcome, Premises, Prices, Reason, Reasons, Results, Setting, StatedOtherwise,
};
use vfi_contracts::canonical_concepts::{
    Attempt, Attempted, Attempts, Concept, Declined, History, KeptBeside, Kind, Period, Resolution,
    Row, Rule, SetBy, Silence, SourceTag, Tie,
};
use vfi_contracts::fetch_analyze::{
    self, Answer, CloseCurrency, Crossing, SplitFactor, Splits, Unstated,
};

/// What failed to decode, and on which line.
pub(crate) type Fault = String;

pub(crate) fn encode(handover: &HandOver) -> String {
    let mut out = Writer::default();
    out.history(handover.history());
    out.prices(handover.prices());
    out.premises(handover.premises());
    for results in handover.results() {
        out.results(results);
    }
    out.text
}

pub(crate) fn decode(text: &str) -> Result<HandOver, Fault> {
    let mut lines = Lines::of(text)?;
    let history = lines.history()?;
    let prices = lines.prices()?;
    let premises = lines.premises()?;
    let mut results = Vec::new();
    while let Some(line) = lines.next_at(0)? {
        results.push(lines.results(line, &history, &prices)?);
    }
    HandOver::of(history, prices, premises, results)
        .ok_or_else(|| "the crossing names another filer, or two results share a period".to_owned())
}

/// The settings as one set has one spelling: a `setting` line each, in the
/// order of their names.
pub(crate) fn encode_settings(settings: &[Setting]) -> String {
    let mut sorted: Vec<&Setting> = settings.iter().collect();
    sorted.sort_by(|one, other| one.name.cmp(&other.name));
    let mut out = Writer::default();
    for setting in sorted {
        out.setting(0, setting);
    }
    out.text
}

pub(crate) fn decode_settings(text: &str) -> Result<Vec<Setting>, Fault> {
    let mut lines = Lines::of(text)?;
    let mut settings: Vec<Setting> = Vec::new();
    while let Some(mut line) = lines.next_at(0)? {
        let setting = line.setting()?;
        if settings
            .last()
            .is_some_and(|last| last.name >= setting.name)
        {
            return Err(line.fault("a setting not after the one before it in name order"));
        }
        settings.push(setting);
    }
    Ok(settings)
}

/// The shapes `reasons` hold, as an absence cell keeps them: each reason's
/// name, and for a reason with a shape of its own, the name and shape joined
/// by `.`, each once, in byte order, separated by one space.
pub(crate) fn shapes(reasons: &Reasons) -> String {
    let mut held: Vec<String> = Vec::new();
    for reason in reasons.each() {
        let (name, shape) = reason_shape(reason.names());
        held.push(name.to_owned());
        if let Some(shape) = shape {
            held.push(format!("{name}.{shape}"));
        }
    }
    held.sort_unstable();
    held.dedup();
    held.join(" ")
}

/// The shapes `notes` hold, as a value's cell keeps them: each note's name, and
/// the name and the note's shape joined by `.`, each once, in byte order,
/// separated by one space.
pub(crate) fn note_shapes(notes: &Notes) -> String {
    let mut held: Vec<String> = Vec::new();
    for note in notes.each() {
        let (name, shape) = note_shape(note.names());
        held.push(name.to_owned());
        held.push(format!("{name}.{shape}"));
    }
    held.sort_unstable();
    held.dedup();
    held.join(" ")
}

/// A period's shape as a word.
pub(crate) fn period_shape(period: &Period) -> &'static str {
    match period {
        Period::Instant { .. } => "instant",
        Period::Duration { .. } => "duration",
    }
}

fn reason_shape(names: &Names) -> (&'static str, Option<&'static str>) {
    match names {
        Names::InputNotApplicable { .. } => ("input_not_applicable", None),
        Names::InputUnknown { .. } => ("input_unknown", None),
        Names::NoPeriod { .. } => ("no_period", None),
        Names::NoPrice { no_price } => (
            "no_price",
            Some(match no_price {
                NoPrice::NotAsked {} => "not_asked",
                NoPrice::DateNotAsked { .. } => "date_not_asked",
                NoPrice::AnsweredAbsent { .. } => "answered_absent",
            }),
        ),
        Names::BasisUnproven { basis_unproven } => (
            "basis_unproven",
            Some(match basis_unproven {
                BasisUnproven::SplitsAbsent {} => "splits_absent",
                BasisUnproven::NotCovered { .. } => "not_covered",
                BasisUnproven::SplitWithin { .. } => "split_within",
            }),
        ),
        Names::Declined { .. } => ("declined", None),
        Names::CurrencyUnproven { currency_unproven } => (
            "currency_unproven",
            Some(match currency_unproven {
                CurrencyUnproven::CurrencyDiffers { .. } => "currency_differs",
                CurrencyUnproven::CurrencyUnstated { .. } => "currency_unstated",
                CurrencyUnproven::CloseCurrencyUnstated {} => "close_currency_unstated",
            }),
        ),
    }
}

fn note_shape(noted: &Noted) -> (&'static str, &'static str) {
    match noted {
        Noted::StatedOtherwise { stated_otherwise } => (
            "stated_otherwise",
            match stated_otherwise {
                StatedOtherwise::OtherSign { .. } => "other_sign",
                StatedOtherwise::OtherSize { .. } => "other_size",
            },
        ),
    }
}

fn concept_word(concept: Concept) -> &'static str {
    match concept {
        Concept::Revenue => "revenue",
        Concept::GrossProfit => "gross_profit",
        Concept::OperatingIncome => "operating_income",
        Concept::PretaxIncome => "pretax_income",
        Concept::IncomeTaxExpense => "income_tax_expense",
        Concept::NetIncome => "net_income",
        Concept::InterestExpense => "interest_expense",
        Concept::DepreciationAndAmortization => "depreciation_and_amortization",
        Concept::PreferredDividends => "preferred_dividends",
        Concept::EarningsPerShareDiluted => "earnings_per_share_diluted",
        Concept::DilutedSharesWeightedAverage => "diluted_shares_weighted_average",
        Concept::SharesOutstanding => "shares_outstanding",
        Concept::DividendsDeclaredPerShare => "dividends_declared_per_share",
        Concept::TotalAssets => "total_assets",
        Concept::CurrentAssets => "current_assets",
        Concept::Inventory => "inventory",
        Concept::CashAndEquivalents => "cash_and_equivalents",
        Concept::ShortTermInvestments => "short_term_investments",
        Concept::TotalLiabilities => "total_liabilities",
        Concept::CurrentLiabilities => "current_liabilities",
        Concept::ShortTermDebt => "short_term_debt",
        Concept::LongTermDebt => "long_term_debt",
        Concept::ShareholdersEquity => "shareholders_equity",
        Concept::PreferredEquity => "preferred_equity",
        Concept::RetainedEarnings => "retained_earnings",
        Concept::OperatingCashFlow => "operating_cash_flow",
        Concept::CapitalExpenditure => "capital_expenditure",
        Concept::DividendsPaid => "dividends_paid",
    }
}

fn kind_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Operating => "operating",
        Kind::Bank => "bank",
        Kind::Insurer => "insurer",
        Kind::Reit => "reit",
        Kind::InvestmentCompany => "investment_company",
    }
}

fn silence_word(silence: Silence) -> &'static str {
    match silence {
        Silence::Unknown => "unknown",
        Silence::Zero => "zero",
        Silence::Conditional => "conditional",
    }
}

fn unstated_word(unstated: Unstated) -> &'static str {
    match unstated {
        Unstated::NoRow {} => "no_row",
        Unstated::RowsDisagree {} => "rows_disagree",
    }
}

/// The member of `all` whose word is `word`.
fn named<T: Copy>(all: &[T], as_word: fn(T) -> &'static str, word: &str) -> Option<T> {
    all.iter().copied().find(|member| as_word(*member) == word)
}

/// One token of a line being written.
#[derive(Clone, Copy)]
enum Token<'a> {
    Word(&'a str),
    Count(u32),
    Text(&'a str),
}

use Token::{Count, Text, Word};

#[derive(Default)]
struct Writer {
    text: String,
}

impl Writer {
    fn line(&mut self, depth: usize, tokens: &[Token<'_>]) {
        for _ in 0..depth {
            self.text.push_str("  ");
        }
        for (at, token) in tokens.iter().enumerate() {
            if at > 0 {
                self.text.push(' ');
            }
            match *token {
                Word(word) => self.text.push_str(word),
                Count(count) => {
                    write!(self.text, "{count}").expect("writing to a String does not fail")
                }
                Text(text) => self.quoted(text),
            }
        }
        self.text.push('\n');
    }

    fn quoted(&mut self, text: &str) {
        self.text.push('"');
        for character in text.chars() {
            match character {
                '\\' => self.text.push_str("\\\\"),
                '"' => self.text.push_str("\\\""),
                control if control.is_control() => {
                    write!(self.text, "\\u{{{:x}}}", u32::from(control))
                        .expect("writing to a String does not fail");
                }
                other => self.text.push(other),
            }
        }
        self.text.push('"');
    }

    fn history(&mut self, history: &History) {
        self.line(0, &[Word("history"), Text(history.filer())]);
        for row in history.periods() {
            self.line(1, &with(&[], row.period(), &[]));
            for (concept, state) in row.concepts() {
                self.resolution(concept, state);
            }
        }
    }

    fn resolution(&mut self, concept: Concept, state: &Resolution) {
        let concept = Word(concept_word(concept));
        match state {
            Resolution::Value { amount, set_by } => match set_by {
                SetBy::Read {
                    source_tags,
                    filing,
                    rule,
                    kept_beside,
                } => {
                    self.line(
                        2,
                        &[
                            concept,
                            Word("value"),
                            Text(amount),
                            Word("read"),
                            Text(filing),
                            Text(&rule.registry),
                            Text(&rule.id),
                        ],
                    );
                    self.tags(3, source_tags);
                    for kept in kept_beside {
                        self.line(
                            3,
                            &[
                                Word("beside"),
                                Text(&kept.amount),
                                Text(&kept.rule.registry),
                                Text(&kept.rule.id),
                            ],
                        );
                        self.tags(4, &kept.source_tags);
                    }
                }
                SetBy::Asserted { rule, filing } => self.line(
                    2,
                    &[
                        concept,
                        Word("value"),
                        Text(amount),
                        Word("asserted"),
                        Text(filing),
                        Text(&rule.registry),
                        Text(&rule.id),
                    ],
                ),
                SetBy::Silence { reading, registry } => self.line(
                    2,
                    &[
                        concept,
                        Word("value"),
                        Text(amount),
                        Word("silence"),
                        Word(silence_word(*reading)),
                        Text(registry),
                    ],
                ),
            },
            Resolution::NotApplicable { excluded } => {
                let mut tokens = vec![
                    concept,
                    Word("not_applicable"),
                    Word(kind_word(excluded.kind())),
                    Word("admits"),
                ];
                tokens.extend(
                    excluded
                        .clause()
                        .kinds()
                        .iter()
                        .map(|kind| Word(kind_word(*kind))),
                );
                self.line(2, &tokens);
            }
            Resolution::Unknown { attempted } => {
                self.line(2, &[concept, Word("unknown")]);
                for filing in attempted.in_each_filing() {
                    self.line(3, &[Word("filing"), Text(filing.accession())]);
                    for declined in filing.attempt().declined() {
                        self.line(
                            4,
                            &[
                                Word("declined"),
                                Text(&declined.candidate),
                                Text(&declined.rule),
                            ],
                        );
                    }
                }
                if let Some(tie) = attempted.tie() {
                    let mut tokens = vec![Word("tie")];
                    tokens.extend(tie.accessions().iter().map(|accession| Text(accession)));
                    self.line(3, &tokens);
                }
            }
        }
    }

    fn tags(&mut self, depth: usize, tags: &[SourceTag]) {
        for tag in tags {
            let mut tokens = vec![Word("tag"), Text(&tag.taxonomy), Text(&tag.tag)];
            tokens.extend(tag.currency.as_deref().map(Text));
            self.line(depth, &tokens);
        }
    }

    fn prices(&mut self, prices: &Prices) {
        let crossing = match prices {
            Prices::NotAsked {} => return self.line(0, &[Word("prices"), Word("not_asked")]),
            Prices::Asked { crossing } => crossing,
        };
        self.line(
            0,
            &[
                Word("prices"),
                Word("asked"),
                Text(&crossing.cik),
                Text(&crossing.ticker),
            ],
        );
        self.answer("valuation", &crossing.at_valuation_date);
        for answer in &crossing.at_earlier_dates {
            self.answer("earlier", answer);
        }
        match &crossing.splits {
            Splits::Listed { factors } => {
                self.line(1, &[Word("splits"), Word("listed")]);
                for split in factors {
                    self.line(2, &[Word("split"), Text(&split.date), Text(&split.factor)]);
                }
            }
            Splits::Absence { reason } => {
                let mut tokens = vec![Word("splits"), Word("absent")];
                tokens.extend(no_answer(reason));
                self.line(1, &tokens);
            }
        }
        match &crossing.close_currency {
            CloseCurrency::Stated {
                code,
                retrieved_from,
            } => self.line(
                1,
                &[
                    Word("close_currency"),
                    Word("stated"),
                    Text(code),
                    Text(retrieved_from),
                ],
            ),
            CloseCurrency::Unstated { reason } => self.line(
                1,
                &[
                    Word("close_currency"),
                    Word("unstated"),
                    Word(unstated_word(*reason)),
                ],
            ),
        }
    }

    fn answer(&mut self, which: &str, answer: &Answer) {
        match answer {
            Answer::Price {
                date_asked,
                trading_date,
                close,
                retrieved_from,
            } => self.line(
                1,
                &[
                    Word(which),
                    Word("price"),
                    Text(date_asked),
                    Text(trading_date),
                    Text(close),
                    Text(retrieved_from),
                ],
            ),
            Answer::Absence { date_asked, reason } => {
                let mut tokens = vec![Word(which), Word("absent"), Text(date_asked)];
                tokens.extend(no_answer(reason));
                self.line(1, &tokens);
            }
        }
    }

    fn premises(&mut self, premises: &Premises) {
        self.line(
            0,
            &[Word("premises"), Count(premises.method_version().get())],
        );
        for setting in premises.settings() {
            self.setting(1, setting);
        }
    }

    fn setting(&mut self, depth: usize, setting: &Setting) {
        self.line(
            depth,
            &[Word("setting"), Text(&setting.name), Text(&setting.value)],
        );
    }

    fn results(&mut self, results: &Results) {
        self.line(0, &with(&[Word("results")], results.period(), &[]));
        for metric in results.metrics() {
            match &metric.outcome {
                Outcome::Value { figure, notes } => {
                    self.line(
                        1,
                        &[
                            Word("metric"),
                            Text(&metric.name),
                            Word("value"),
                            Text(figure),
                        ],
                    );
                    for note in notes.each() {
                        self.note(note.names());
                    }
                }
                Outcome::Absent { reasons } => {
                    self.line(1, &[Word("metric"), Text(&metric.name), Word("absent")]);
                    for reason in reasons.each() {
                        self.reason(reason.names());
                    }
                }
            }
        }
    }

    fn note(&mut self, noted: &Noted) {
        let (name, shape) = note_shape(noted);
        let Noted::StatedOtherwise {
            stated_otherwise:
                StatedOtherwise::OtherSign { concept, period }
                | StatedOtherwise::OtherSize { concept, period },
        } = noted;
        let tokens = [Word(name), Word(shape), Word(concept_word(*concept))];
        self.line(2, &with(&tokens, period, &[]));
    }

    fn reason(&mut self, names: &Names) {
        let (name, shape) = reason_shape(names);
        let mut tokens = vec![Word(name)];
        tokens.extend(shape.map(Word));
        match names {
            Names::InputNotApplicable { concept, period }
            | Names::InputUnknown { concept, period }
            | Names::CurrencyUnproven {
                currency_unproven:
                    CurrencyUnproven::CurrencyDiffers { concept, period }
                    | CurrencyUnproven::CurrencyUnstated { concept, period },
            } => {
                tokens.push(Word(concept_word(*concept)));
                return self.line(2, &with(&tokens, period, &[]));
            }
            Names::NoPeriod {
                computing_at,
                sought_by,
            } => return self.line(2, &with(&tokens, computing_at, &[Text(sought_by)])),
            Names::NoPrice { no_price } => match no_price {
                NoPrice::NotAsked {} => {}
                NoPrice::DateNotAsked { date } => tokens.push(Text(date)),
                NoPrice::AnsweredAbsent { date_asked } => tokens.push(Text(date_asked)),
            },
            Names::BasisUnproven { basis_unproven } => match basis_unproven {
                BasisUnproven::SplitsAbsent {} => {}
                BasisUnproven::NotCovered {
                    covered_range,
                    period_end,
                    trading_date,
                } => tokens.extend([
                    Text(&covered_range.from),
                    Text(&covered_range.through),
                    Text(period_end),
                    Text(trading_date),
                ]),
                BasisUnproven::SplitWithin {
                    split,
                    period_end,
                    trading_date,
                } => tokens.extend([
                    Text(&split.date),
                    Text(&split.factor),
                    Text(period_end),
                    Text(trading_date),
                ]),
            },
            Names::Declined { condition } => tokens.push(Text(condition)),
            Names::CurrencyUnproven {
                currency_unproven: CurrencyUnproven::CloseCurrencyUnstated {},
            } => {}
        }
        self.line(2, &tokens);
    }
}

/// `before`, then the period's shape and dates, then `after`.
fn with<'a>(before: &[Token<'a>], period: &'a Period, after: &[Token<'a>]) -> Vec<Token<'a>> {
    let mut tokens = before.to_vec();
    tokens.push(Word(period_shape(period)));
    match period {
        Period::Instant { at } => tokens.push(Text(at)),
        Period::Duration { start, end } => tokens.extend([Text(start), Text(end)]),
    }
    tokens.extend_from_slice(after);
    tokens
}

/// Why a date or the split list has no answer, as tokens.
fn no_answer(reason: &fetch_analyze::Reason) -> Vec<Token<'_>> {
    use fetch_analyze::Reason as Why;
    match reason {
        Why::NoKey {} => vec![Word("no_key")],
        Why::KeyNotAHeaderValue {} => vec![Word("key_not_a_header_value")],
        Why::AllowanceSpent { allowance } => vec![Word("allowance_spent"), Text(allowance)],
        Why::Refused { status } => vec![Word("refused"), Count(u32::from(*status))],
        Why::Unreachable { why } => vec![Word("unreachable"), Text(why)],
        Why::Unreadable { why } => vec![Word("unreadable"), Text(why)],
        Why::NoClose {} => vec![Word("no_close")],
        Why::CloseTooOld { last_traded } => vec![Word("close_too_old"), Text(last_traded)],
    }
}

/// A token as read.
enum Taken {
    Word(String),
    Text(String),
}

/// The lines of a text, read ahead of the values they hold.
struct Lines {
    lines: std::iter::Peekable<std::vec::IntoIter<Line>>,
}

/// One line's tokens, taken in order, and its number for a fault.
struct Line {
    number: usize,
    depth: usize,
    tokens: std::collections::VecDeque<Taken>,
}

impl Lines {
    fn of(text: &str) -> Result<Self, Fault> {
        let mut lines = Vec::new();
        if !text.is_empty() {
            let body = text
                .strip_suffix('\n')
                .ok_or_else(|| "the text does not end with a line's end".to_owned())?;
            for (at, raw) in body.split('\n').enumerate() {
                lines.push(Line::parse(at + 1, raw)?);
            }
        }
        Ok(Lines {
            lines: lines.into_iter().peekable(),
        })
    }

    /// The next line where it is at `depth`, and nothing where the next is
    /// shallower or there is none. A deeper line belongs to nothing.
    fn next_at(&mut self, depth: usize) -> Result<Option<Line>, Fault> {
        match self.lines.peek() {
            Some(line) if line.depth == depth => Ok(self.lines.next()),
            Some(line) if line.depth > depth => {
                Err(line.fault("a line deeper than the item before it"))
            }
            _ => Ok(None),
        }
    }

    fn expect_at(&mut self, depth: usize, what: &str) -> Result<Line, Fault> {
        self.next_at(depth)?
            .ok_or_else(|| format!("{what} was expected and is not there"))
    }

    fn history(&mut self) -> Result<History, Fault> {
        let mut line = self.expect_at(0, "the history")?;
        line.keyword("history")?;
        let filer = line.text()?;
        line.end()?;

        let mut rows = Vec::new();
        while let Some(mut line) = self.next_at(1)? {
            let period = line.period()?;
            line.end()?;
            let mut states = Vec::with_capacity(Concept::ALL.len());
            for concept in Concept::ALL {
                let line = self.expect_at(2, concept_word(*concept))?;
                states.push(self.resolution(line, *concept)?);
            }
            let states = states
                .try_into()
                .unwrap_or_else(|_| unreachable!("one state was read per concept"));
            rows.push(Row::at(period, states));
        }
        Ok(History::of(filer, rows))
    }

    fn resolution(&mut self, mut line: Line, concept: Concept) -> Result<Resolution, Fault> {
        line.keyword(concept_word(concept))?;
        let state = match line.word()?.as_str() {
            "value" => {
                let amount = line.text()?;
                let set_by = match line.word()?.as_str() {
                    "read" => {
                        let filing = line.text()?;
                        let rule = line.rule()?;
                        line.end()?;
                        let mut source_tags = Vec::new();
                        let mut kept_beside = Vec::new();
                        while let Some(mut entry) = self.next_at(3)? {
                            if entry.peek_word() != Some("beside") {
                                if !kept_beside.is_empty() {
                                    return Err(entry.fault(
                                        "a line after a figure kept beside that is not one",
                                    ));
                                }
                                source_tags.push(entry.tag()?);
                                continue;
                            }
                            entry.keyword("beside")?;
                            let amount = entry.text()?;
                            let rule = entry.rule()?;
                            entry.end()?;
                            let mut tags = Vec::new();
                            while let Some(mut tag) = self.next_at(4)? {
                                tags.push(tag.tag()?);
                            }
                            kept_beside.push(KeptBeside {
                                amount,
                                source_tags: tags,
                                rule,
                            });
                        }
                        SetBy::Read {
                            source_tags,
                            filing,
                            rule,
                            kept_beside,
                        }
                    }
                    "asserted" => {
                        let filing = line.text()?;
                        let rule = line.rule()?;
                        line.end()?;
                        SetBy::Asserted { rule, filing }
                    }
                    "silence" => {
                        let word = line.word()?;
                        let reading = named(Silence::ALL, silence_word, &word)
                            .ok_or_else(|| line.fault("a silence reading with no such name"))?;
                        let registry = line.text()?;
                        line.end()?;
                        SetBy::Silence { reading, registry }
                    }
                    _ => return Err(line.fault("a value set no way there is")),
                };
                Resolution::Value { amount, set_by }
            }
            "not_applicable" => {
                let kind = line.kind()?;
                line.keyword("admits")?;
                let mut admits = Vec::new();
                while !line.done() {
                    admits.push(line.kind()?);
                }
                let clause = Concept::ALL
                    .iter()
                    .map(|concept| concept.definition().applies_to)
                    .find(|clause| clause.kinds() == admits)
                    .ok_or_else(|| line.fault("a clause no concept states"))?;
                let excluded = clause
                    .excluding(kind)
                    .ok_or_else(|| line.fault("a clause that admits the kind it excludes"))?;
                Resolution::NotApplicable { excluded }
            }
            "unknown" => {
                line.end()?;
                let mut filings = Vec::new();
                let mut tie = None;
                while let Some(mut entry) = self.next_at(3)? {
                    if tie.is_some() {
                        return Err(entry.fault("a line after the tie"));
                    }
                    match entry.word()?.as_str() {
                        "filing" => {
                            let accession = entry.text()?;
                            entry.end()?;
                            let mut declined = Vec::new();
                            while let Some(mut candidate) = self.next_at(4)? {
                                candidate.keyword("declined")?;
                                let found = Declined {
                                    candidate: candidate.text()?,
                                    rule: candidate.text()?,
                                };
                                candidate.end()?;
                                declined.push(found);
                            }
                            filings
                                .push(Attempted::in_filing(accession, Attempt::that_ran(declined)));
                        }
                        "tie" => {
                            let mut accessions = Vec::new();
                            while !entry.done() {
                                accessions.push(entry.text()?);
                            }
                            tie = Some(Tie::between(accessions));
                        }
                        _ => return Err(entry.fault("neither a filing nor a tie")),
                    }
                }
                let mut filings = filings.into_iter();
                let first = filings
                    .next()
                    .ok_or_else(|| line.fault("an unknown with no filing attempted"))?;
                let attempts = Attempts::in_filings(first, filings.collect());
                Resolution::Unknown {
                    attempted: match tie {
                        Some(tie) => attempts.undecided_by(tie),
                        None => attempts,
                    },
                }
            }
            _ => return Err(line.fault("a state there is not")),
        };
        Ok(state)
    }

    fn prices(&mut self) -> Result<Prices, Fault> {
        let mut line = self.expect_at(0, "the prices")?;
        line.keyword("prices")?;
        match line.word()?.as_str() {
            "not_asked" => {
                line.end()?;
                return Ok(Prices::NotAsked {});
            }
            "asked" => {}
            _ => return Err(line.fault("prices neither asked nor not asked")),
        }
        let cik = line.text()?;
        let ticker = line.text()?;
        line.end()?;

        let mut valuation = self.expect_at(1, "the valuation date's answer")?;
        valuation.keyword("valuation")?;
        let at_valuation_date = valuation.answer()?;
        let mut at_earlier_dates = Vec::new();
        let mut splits = self.expect_at(1, "the split list")?;
        while splits.peek_word() == Some("earlier") {
            splits.keyword("earlier")?;
            at_earlier_dates.push(splits.answer()?);
            splits = self.expect_at(1, "the split list")?;
        }

        splits.keyword("splits")?;
        let splits = match splits.word()?.as_str() {
            "listed" => {
                splits.end()?;
                let mut factors = Vec::new();
                while let Some(mut split) = self.next_at(2)? {
                    split.keyword("split")?;
                    let factor = SplitFactor {
                        date: split.text()?,
                        factor: split.text()?,
                    };
                    split.end()?;
                    factors.push(factor);
                }
                Splits::Listed { factors }
            }
            "absent" => {
                let reason = splits.no_answer()?;
                Splits::Absence { reason }
            }
            _ => return Err(splits.fault("a split list neither listed nor absent")),
        };

        let mut currency = self.expect_at(1, "the closes' currency")?;
        currency.keyword("close_currency")?;
        let close_currency = match currency.word()?.as_str() {
            "stated" => {
                let code = currency.text()?;
                let retrieved_from = currency.text()?;
                currency.end()?;
                CloseCurrency::Stated {
                    code,
                    retrieved_from,
                }
            }
            "unstated" => {
                let word = currency.word()?;
                let reason = [Unstated::NoRow {}, Unstated::RowsDisagree {}]
                    .into_iter()
                    .find(|reason| unstated_word(*reason) == word)
                    .ok_or_else(|| currency.fault("no such reason a currency is unstated"))?;
                currency.end()?;
                CloseCurrency::Unstated { reason }
            }
            _ => return Err(currency.fault("a currency neither stated nor unstated")),
        };

        Ok(Prices::Asked {
            crossing: Crossing {
                cik,
                ticker,
                at_valuation_date,
                at_earlier_dates,
                splits,
                close_currency,
            },
        })
    }

    fn premises(&mut self) -> Result<Premises, Fault> {
        let mut line = self.expect_at(0, "the premises")?;
        line.keyword("premises")?;
        let version = line.count()?;
        line.end()?;
        let method_version =
            NonZeroU32::new(version).ok_or_else(|| line.fault("a method version of zero"))?;
        let mut settings = Vec::new();
        while let Some(mut setting) = self.next_at(1)? {
            settings.push(setting.setting()?);
        }
        Premises::under(method_version, settings)
            .ok_or_else(|| line.fault("two settings that share a name"))
    }

    fn results(
        &mut self,
        mut line: Line,
        history: &History,
        prices: &Prices,
    ) -> Result<Results, Fault> {
        line.keyword("results")?;
        let period = line.period()?;
        line.end()?;
        let mut metrics = Vec::new();
        while let Some(mut metric) = self.next_at(1)? {
            metric.keyword("metric")?;
            let name = metric.text()?;
            let outcome = match metric.word()?.as_str() {
                "value" => {
                    let figure = metric.text()?;
                    metric.end()?;
                    let mut notes = Vec::new();
                    while let Some(note) = self.next_at(2)? {
                        notes.push(note.note(history)?);
                    }
                    let notes =
                        Notes::of(notes).ok_or_else(|| metric.fault("a note given twice"))?;
                    Outcome::Value { figure, notes }
                }
                "absent" => {
                    metric.end()?;
                    let mut reasons = Vec::new();
                    while let Some(reason) = self.next_at(2)? {
                        reasons.push(reason.reason(history, prices)?);
                    }
                    let mut reasons = reasons.into_iter();
                    let first = reasons
                        .next()
                        .ok_or_else(|| metric.fault("an absence with no reason"))?;
                    Outcome::Absent {
                        reasons: Reasons::of(first, reasons.collect()),
                    }
                }
                _ => return Err(metric.fault("an outcome neither a value nor absent")),
            };
            metrics.push(Metric { name, outcome });
        }
        Results::at(period, metrics).ok_or_else(|| line.fault("two metrics that share a name"))
    }
}

impl Line {
    fn parse(number: usize, raw: &str) -> Result<Self, Fault> {
        let fault = |what: &str| format!("line {number}: {what}");
        let content = raw.trim_start_matches(' ');
        let indent = raw.len() - content.len();
        if !indent.is_multiple_of(2) {
            return Err(fault("an indent that is not two spaces a level"));
        }
        let mut tokens = std::collections::VecDeque::new();
        let mut rest = content;
        loop {
            if let Some(quoted) = rest.strip_prefix('"') {
                let (text, after) = unquote(quoted).map_err(|what| fault(&what))?;
                tokens.push_back(Taken::Text(text));
                rest = after;
            } else {
                let end = rest
                    .find(|character: char| {
                        !(character.is_ascii_lowercase()
                            || character.is_ascii_digit()
                            || character == '_')
                    })
                    .unwrap_or(rest.len());
                if end == 0 {
                    return Err(fault("a token that is neither a word nor text"));
                }
                tokens.push_back(Taken::Word(rest[..end].to_owned()));
                rest = &rest[end..];
            }
            if rest.is_empty() {
                break;
            }
            rest = rest
                .strip_prefix(' ')
                .ok_or_else(|| fault("tokens not separated by one space"))?;
        }
        Ok(Line {
            number,
            depth: indent / 2,
            tokens,
        })
    }

    fn fault(&self, what: &str) -> Fault {
        format!("line {}: {what}", self.number)
    }

    fn done(&self) -> bool {
        self.tokens.is_empty()
    }

    fn end(&self) -> Result<(), Fault> {
        if self.done() {
            Ok(())
        } else {
            Err(self.fault("more on the line than its item holds"))
        }
    }

    fn peek_word(&self) -> Option<&str> {
        match self.tokens.front() {
            Some(Taken::Word(word)) => Some(word),
            _ => None,
        }
    }

    fn word(&mut self) -> Result<String, Fault> {
        match self.tokens.pop_front() {
            Some(Taken::Word(word)) => Ok(word),
            Some(Taken::Text(_)) => Err(self.fault("text where a word was expected")),
            None => Err(self.fault("the line ends where a word was expected")),
        }
    }

    fn text(&mut self) -> Result<Box<str>, Fault> {
        match self.tokens.pop_front() {
            Some(Taken::Text(text)) => Ok(text.into()),
            Some(Taken::Word(_)) => Err(self.fault("a word where text was expected")),
            None => Err(self.fault("the line ends where text was expected")),
        }
    }

    fn keyword(&mut self, expected: &str) -> Result<(), Fault> {
        let word = self.word()?;
        if word == expected {
            Ok(())
        } else {
            Err(self.fault(&format!("`{word}` where `{expected}` was expected")))
        }
    }

    /// A count, in decimal with no leading zero.
    fn count<T: std::str::FromStr + ToString>(&mut self) -> Result<T, Fault> {
        let word = self.word()?;
        word.parse::<T>()
            .ok()
            .filter(|count| count.to_string() == word)
            .ok_or_else(|| self.fault("a count not written as one"))
    }

    fn kind(&mut self) -> Result<Kind, Fault> {
        let word = self.word()?;
        named(Kind::ALL, kind_word, &word).ok_or_else(|| self.fault("a kind with no such name"))
    }

    fn concept(&mut self) -> Result<Concept, Fault> {
        let word = self.word()?;
        named(Concept::ALL, concept_word, &word)
            .ok_or_else(|| self.fault("a concept with no such name"))
    }

    fn period(&mut self) -> Result<Period, Fault> {
        match self.word()?.as_str() {
            "instant" => Ok(Period::Instant { at: self.text()? }),
            "duration" => Ok(Period::Duration {
                start: self.text()?,
                end: self.text()?,
            }),
            _ => Err(self.fault("a period neither an instant nor a duration")),
        }
    }

    fn rule(&mut self) -> Result<Rule, Fault> {
        Ok(Rule {
            registry: self.text()?,
            id: self.text()?,
        })
    }

    /// A source tag, ending the line.
    fn tag(&mut self) -> Result<SourceTag, Fault> {
        self.keyword("tag")?;
        let taxonomy = self.text()?;
        let tag = self.text()?;
        let currency = if self.done() {
            None
        } else {
            Some(self.text()?)
        };
        self.end()?;
        Ok(SourceTag {
            taxonomy,
            tag,
            currency,
        })
    }

    fn setting(&mut self) -> Result<Setting, Fault> {
        self.keyword("setting")?;
        let setting = Setting {
            name: self.text()?,
            value: self.text()?,
        };
        self.end()?;
        Ok(setting)
    }

    fn answer(&mut self) -> Result<Answer, Fault> {
        match self.word()?.as_str() {
            "price" => {
                let answer = Answer::Price {
                    date_asked: self.text()?,
                    trading_date: self.text()?,
                    close: self.text()?,
                    retrieved_from: self.text()?,
                };
                self.end()?;
                Ok(answer)
            }
            "absent" => {
                let date_asked = self.text()?;
                let reason = self.no_answer()?;
                Ok(Answer::Absence { date_asked, reason })
            }
            _ => Err(self.fault("an answer neither a price nor absent")),
        }
    }

    /// Why a date or the split list has no answer, ending the line.
    fn no_answer(&mut self) -> Result<fetch_analyze::Reason, Fault> {
        use fetch_analyze::Reason as Why;
        let reason = match self.word()?.as_str() {
            "no_key" => Why::NoKey {},
            "key_not_a_header_value" => Why::KeyNotAHeaderValue {},
            "allowance_spent" => Why::AllowanceSpent {
                allowance: self.text()?,
            },
            "refused" => Why::Refused {
                status: self.count()?,
            },
            "unreachable" => Why::Unreachable { why: self.text()? },
            "unreadable" => Why::Unreadable { why: self.text()? },
            "no_close" => Why::NoClose {},
            "close_too_old" => Why::CloseTooOld {
                last_traded: self.text()?,
            },
            _ => return Err(self.fault("no such reason a date has no answer")),
        };
        self.end()?;
        Ok(reason)
    }

    /// A note, rebuilt from its witness in `history`.
    fn note(mut self, history: &History) -> Result<Note, Fault> {
        let name = self.word()?;
        let build = match name.as_str() {
            "stated_otherwise" => match self.word()?.as_str() {
                "other_sign" => Note::other_sign,
                "other_size" => Note::other_size,
                _ => return Err(self.fault("no such way to be stated otherwise")),
            },
            _ => return Err(self.fault("no such note")),
        };
        let (concept, period) = (self.concept()?, self.period()?);
        self.end()?;
        history
            .periods()
            .iter()
            .filter(|row| row.period() == &period)
            .find_map(|row| build(row, concept))
            .ok_or_else(|| {
                self.fault(&format!(
                    "a `{name}` note whose witness the history does not hold"
                ))
            })
    }

    /// A reason, rebuilt from its witness in `history` or `prices`.
    fn reason(mut self, history: &History, prices: &Prices) -> Result<Reason, Fault> {
        let crossing = match prices {
            Prices::Asked { crossing } => Some(crossing),
            Prices::NotAsked {} => None,
        };
        let name = self.word()?;
        let built = match name.as_str() {
            "input_not_applicable" => {
                let (concept, period) = (self.concept()?, self.period()?);
                at_period(history, &period, |row| {
                    Reason::input_not_applicable(row, concept)
                })
            }
            "input_unknown" => {
                let (concept, period) = (self.concept()?, self.period()?);
                at_period(history, &period, |row| Reason::input_unknown(row, concept))
            }
            "no_period" => {
                let computing_at = self.period()?;
                Some(Reason::no_period(computing_at, self.text()?))
            }
            "no_price" => match self.word()?.as_str() {
                "not_asked" => Reason::not_asked(prices),
                "date_not_asked" => {
                    let date = self.text()?;
                    crossing.and_then(|crossing| Reason::date_not_asked(crossing, &date))
                }
                "answered_absent" => {
                    let date = self.text()?;
                    crossing.and_then(|crossing| Reason::answered_absent(crossing, &date))
                }
                _ => return Err(self.fault("no such way to have no price")),
            },
            "basis_unproven" => match self.word()?.as_str() {
                "splits_absent" => crossing.and_then(Reason::splits_absent),
                "not_covered" => {
                    let covered_range = CoveredRange {
                        from: self.text()?,
                        through: self.text()?,
                    };
                    Some(Reason::not_covered(
                        covered_range,
                        self.text()?,
                        self.text()?,
                    ))
                }
                "split_within" => {
                    let split = SplitFactor {
                        date: self.text()?,
                        factor: self.text()?,
                    };
                    let (period_end, trading_date) = (self.text()?, self.text()?);
                    crossing.and_then(|crossing| {
                        Reason::split_within(crossing, &split, period_end, trading_date)
                    })
                }
                _ => return Err(self.fault("no such way a basis is unproven")),
            },
            "declined" => Some(Reason::declined(self.text()?)),
            "currency_unproven" => match self.word()?.as_str() {
                "currency_differs" => {
                    let (concept, period) = (self.concept()?, self.period()?);
                    crossing.and_then(|crossing| {
                        at_period(history, &period, |row| {
                            Reason::currency_differs(crossing, row, concept)
                        })
                    })
                }
                "currency_unstated" => {
                    let (concept, period) = (self.concept()?, self.period()?);
                    at_period(history, &period, |row| {
                        Reason::currency_unstated(row, concept)
                    })
                }
                "close_currency_unstated" => crossing.and_then(Reason::close_currency_unstated),
                _ => return Err(self.fault("no such way a currency is unproven")),
            },
            _ => return Err(self.fault("no such reason")),
        };
        self.end()?;
        built.ok_or_else(|| {
            self.fault(&format!(
                "a `{name}` reason whose witness the history or crossing does not hold"
            ))
        })
    }
}

/// The reason `build` makes from a row of `history` at `period`, or nothing
/// where no row there holds its witness.
fn at_period(
    history: &History,
    period: &Period,
    build: impl Fn(&Row) -> Option<Reason>,
) -> Option<Reason> {
    history
        .periods()
        .iter()
        .filter(|row| row.period() == period)
        .find_map(build)
}

/// Text up to its closing `"`, and what follows it.
fn unquote(quoted: &str) -> Result<(String, &str), String> {
    let mut text = String::new();
    let mut characters = quoted.char_indices();
    while let Some((at, character)) = characters.next() {
        match character {
            '"' => return Ok((text, &quoted[at + 1..])),
            '\\' => match characters.next() {
                Some((_, '\\')) => text.push('\\'),
                Some((_, '"')) => text.push('"'),
                Some((_, 'u')) => {
                    let rest = &quoted[at + 2..];
                    let hex = rest
                        .strip_prefix('{')
                        .and_then(|rest| rest.split_once('}'))
                        .map(|(hex, _)| hex)
                        .ok_or("a `\\u` without its braces")?;
                    let canonical = !hex.is_empty()
                        && hex
                            .chars()
                            .all(|digit| digit.is_ascii_digit() || ('a'..='f').contains(&digit))
                        && (hex == "0" || !hex.starts_with('0'));
                    let character = u32::from_str_radix(hex, 16)
                        .ok()
                        .filter(|_| canonical)
                        .and_then(char::from_u32)
                        .filter(|character| character.is_control())
                        .ok_or("a `\\u` that is not one control character's spelling")?;
                    text.push(character);
                    for _ in 0..hex.len() + 2 {
                        characters.next();
                    }
                }
                _ => return Err("an escape that names nothing".to_owned()),
            },
            control if control.is_control() => {
                return Err("a control character written as itself".to_owned());
            }
            other => text.push(other),
        }
    }
    Err("text that is not closed".to_owned())
}

/// The invented hand-over that writes this encoding down.
#[cfg(test)]
pub(crate) fn v2_text() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/v2.handover");
    std::fs::read_to_string(&path).unwrap_or_else(|why| panic!("{}: {why}", path.display()))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{
        Answer, Attempt, Attempted, Attempts, BasisUnproven, CloseCurrency, Concept, CoveredRange,
        Crossing, CurrencyUnproven, HandOver, Kind, Lines, Metric, Names, NoPrice, Noted, Notes,
        Outcome, Period, Prices, Reason, Reasons, Resolution, Results, Rule, SetBy, Silence,
        SplitFactor, Splits, StatedOtherwise, Unstated, Word, Writer, concept_word, decode, encode,
        fetch_analyze, kind_word, named, no_answer, note_shape, period_shape, reason_shape,
        silence_word, v2_text,
    };

    #[test]
    fn v2_decodes_and_encodes_again_byte_for_byte() {
        let v2 = v2_text();
        let handover = decode(&v2).unwrap_or_else(|fault| panic!("v2.handover: {fault}"));
        assert!(
            encode(&handover) == v2,
            "v2.handover encodes again to other bytes"
        );
    }

    /// Every shape v2 holds, each as one label.
    fn shapes_held(handover: &HandOver) -> BTreeSet<String> {
        let mut held = BTreeSet::new();
        let mut hold = |label: &str| {
            held.insert(label.to_owned());
        };
        for row in handover.history().periods() {
            hold(period_shape(row.period()));
            for (_, state) in row.concepts() {
                match state {
                    Resolution::Value { set_by, .. } => match set_by {
                        SetBy::Read {
                            source_tags,
                            kept_beside,
                            ..
                        } => {
                            hold("value read");
                            if source_tags.len() > 1 {
                                hold("value read from more than one tag");
                            }
                            for tag in source_tags {
                                hold(match tag.currency {
                                    Some(_) => "tag with a currency",
                                    None => "tag with no currency",
                                });
                            }
                            hold(match kept_beside.len() {
                                0 => "value read with no figure beside",
                                1 => "value read with a figure beside",
                                _ => "value read with more than one figure beside",
                            });
                            for kept in kept_beside {
                                if kept.source_tags.len() > 1 {
                                    hold("figure beside from more than one tag");
                                }
                                for tag in &kept.source_tags {
                                    hold(match tag.currency {
                                        Some(_) => "figure beside's tag with a currency",
                                        None => "figure beside's tag with no currency",
                                    });
                                }
                            }
                        }
                        SetBy::Asserted { .. } => hold("value asserted"),
                        SetBy::Silence { reading, .. } => {
                            hold(&format!("value by silence {}", silence_word(*reading)));
                        }
                    },
                    Resolution::NotApplicable { .. } => hold("not_applicable"),
                    Resolution::Unknown { attempted } => {
                        hold("unknown");
                        if attempted.in_each_filing().count() > 1 {
                            hold("unknown in more than one filing");
                        }
                        hold(match attempted.tie() {
                            Some(_) => "unknown with a tie",
                            None => "unknown with no tie",
                        });
                        for filing in attempted.in_each_filing() {
                            hold(match filing.attempt().declined() {
                                [] => "attempt that declined nothing",
                                _ => "attempt that declined a candidate",
                            });
                        }
                    }
                }
            }
        }
        let Prices::Asked { crossing } = handover.prices() else {
            panic!("v2 asks prices");
        };
        for answer in std::iter::once(&crossing.at_valuation_date).chain(&crossing.at_earlier_dates)
        {
            match answer {
                Answer::Price { .. } => hold("price"),
                Answer::Absence { reason, .. } => {
                    let mut words = no_answer(reason).into_iter();
                    let Some(Word(word)) = words.next() else {
                        unreachable!("a reason is named by a word first")
                    };
                    hold(&format!("absent {word}"));
                }
            }
        }
        if matches!(crossing.splits, Splits::Listed { .. }) {
            hold("splits listed");
        }
        if matches!(crossing.close_currency, CloseCurrency::Stated { .. }) {
            hold("close currency stated");
        }
        for results in handover.results() {
            hold(&format!("results at {}", period_shape(results.period())));
            for metric in results.metrics() {
                match &metric.outcome {
                    Outcome::Value { notes, .. } => {
                        hold("value");
                        hold(match notes.each().count() {
                            0 => "value with no note",
                            1 => "value with a note",
                            _ => "value with more than one note",
                        });
                        for note in notes.each() {
                            let (name, shape) = note_shape(note.names());
                            hold(&format!("{name}.{shape}"));
                        }
                    }
                    Outcome::Absent { reasons } => {
                        if reasons.each().count() > 1 {
                            hold("absent for more than one reason");
                        }
                        for reason in reasons.each() {
                            hold(&match reason_shape(reason.names()) {
                                (name, Some(shape)) => format!("{name}.{shape}"),
                                (name, None) => name.to_owned(),
                            });
                        }
                    }
                }
            }
        }
        held
    }

    /// What one hand-over can hold at once. Left out, each written and read
    /// back in a test of its own: a price not asked, which stands beside no
    /// crossing; a split list absent, which stands beside no split; a close
    /// currency unstated, which stands beside no currency it differs from; and
    /// a silence reading of unknown, which supplies no figure.
    #[test]
    fn v2_holds_every_shape_one_hand_over_can_hold_at_once() {
        let expected = [
            "instant",
            "duration",
            "value read",
            "value read from more than one tag",
            "tag with a currency",
            "tag with no currency",
            "value read with no figure beside",
            "value read with a figure beside",
            "value read with more than one figure beside",
            "figure beside from more than one tag",
            "figure beside's tag with a currency",
            "figure beside's tag with no currency",
            "value asserted",
            "value by silence zero",
            "value by silence conditional",
            "not_applicable",
            "unknown",
            "unknown in more than one filing",
            "unknown with a tie",
            "unknown with no tie",
            "attempt that declined nothing",
            "attempt that declined a candidate",
            "price",
            "absent no_key",
            "absent key_not_a_header_value",
            "absent allowance_spent",
            "absent refused",
            "absent unreachable",
            "absent unreadable",
            "absent no_close",
            "absent close_too_old",
            "splits listed",
            "close currency stated",
            "results at instant",
            "results at duration",
            "value",
            "value with no note",
            "value with a note",
            "value with more than one note",
            "stated_otherwise.other_sign",
            "stated_otherwise.other_size",
            "absent for more than one reason",
            "input_not_applicable",
            "input_unknown",
            "no_period",
            "no_price.date_not_asked",
            "no_price.answered_absent",
            "basis_unproven.not_covered",
            "basis_unproven.split_within",
            "declined",
            "currency_unproven.currency_differs",
            "currency_unproven.currency_unstated",
        ];
        let handover = decode(&v2_text()).unwrap_or_else(|fault| panic!("v2.handover: {fault}"));
        assert_eq!(
            shapes_held(&handover),
            expected.iter().map(|label| (*label).to_owned()).collect()
        );
    }

    #[test]
    fn every_name_reads_back_as_the_member_it_names() {
        for concept in Concept::ALL {
            assert_eq!(
                named(Concept::ALL, concept_word, concept_word(*concept)),
                Some(*concept)
            );
        }
        for kind in Kind::ALL {
            assert_eq!(named(Kind::ALL, kind_word, kind_word(*kind)), Some(*kind));
        }
        for silence in Silence::ALL {
            assert_eq!(
                named(Silence::ALL, silence_word, silence_word(*silence)),
                Some(*silence)
            );
        }
    }

    /// Every case whose word here is not the name the contracts crate offers
    /// for it: the set, the name offered and the word written.
    const SPELLED_OTHERWISE: [(&str, &str, &str); 5] = [
        ("Resolution", "Value", "value"),
        ("Resolution", "NotApplicable", "not_applicable"),
        ("Resolution", "Unknown", "unknown"),
        ("Answer", "absence", "absent"),
        ("Splits", "absence", "absent"),
    ];

    /// The token at `at` on line `line` of what `write` writes.
    fn token(line: usize, at: usize, write: impl FnOnce(&mut Writer)) -> String {
        let mut writer = Writer::default();
        write(&mut writer);
        writer
            .text
            .lines()
            .nth(line)
            .and_then(|line| line.split_whitespace().nth(at))
            .unwrap_or_else(|| panic!("no token {at} on line {line} of {:?}", writer.text))
            .to_owned()
    }

    /// The cases of one set whose word is not the name offered. `cases` holds
    /// one value of each case, in the order the contract declares them, and
    /// one left out stops the test here.
    fn spelled_otherwise<T>(
        set: &'static str,
        offered: &[&'static str],
        cases: &[T],
        name: fn(&T) -> &'static str,
        word: impl Fn(&T) -> String,
    ) -> Vec<(&'static str, &'static str, String)> {
        assert_eq!(
            cases.iter().map(name).collect::<Vec<_>>(),
            offered,
            "the cases of `{set}` walked here are not the ones the contracts crate offers"
        );
        cases
            .iter()
            .map(|case| (set, name(case), word(case)))
            .filter(|(_, name, word)| name != word)
            .collect()
    }

    #[test]
    fn every_word_is_the_name_the_contracts_crate_offers_but_for_those_listed() {
        use fetch_analyze::Reason as Why;

        let day = || Box::<str>::from("2023-12-31");
        let text = || Box::<str>::from("invented");
        let concept = Concept::Revenue;
        let instant = || Period::Instant { at: day() };
        let rule = || Rule {
            registry: text(),
            id: text(),
        };
        let silence = |reading| SetBy::Silence {
            reading,
            registry: text(),
        };
        let set = |set_by: &SetBy| Resolution::Value {
            amount: "1".into(),
            set_by: set_by.clone(),
        };
        let absence = |reason: &Why| Answer::Absence {
            date_asked: day(),
            reason: reason.clone(),
        };
        let asked = |splits: &Splits, close_currency: &CloseCurrency| Prices::Asked {
            crossing: Crossing {
                cik: "9999999901".into(),
                ticker: text(),
                at_valuation_date: absence(&Why::NoKey {}),
                at_earlier_dates: Vec::new(),
                splits: splits.clone(),
                close_currency: close_currency.clone(),
            },
        };
        let listed = Splits::Listed {
            factors: Vec::new(),
        };
        let unstated = |reason| CloseCurrency::Unstated { reason };
        let no_row = unstated(Unstated::NoRow {});

        let state = |at, state: &Resolution| token(0, at, |out| out.resolution(concept, state));
        let reason = |at, names: &Names| token(0, at, |out| out.reason(names));
        let note = |at, noted: &Noted| token(0, at, |out| out.note(noted));
        let prices = |line, at, prices: &Prices| token(line, at, |out| out.prices(prices));
        let answer = |at, answer: &Answer| token(0, at, |out| out.answer("valuation", answer));

        let mut found = Vec::new();
        found.extend(spelled_otherwise(
            "Period",
            Period::PUBLISHED_NAMES,
            &[
                instant(),
                Period::Duration {
                    start: day(),
                    end: day(),
                },
            ],
            Period::published_name,
            |period| period_shape(period).to_owned(),
        ));
        found.extend(spelled_otherwise(
            "Concept",
            Concept::PUBLISHED_NAMES,
            Concept::ALL,
            Concept::published_name,
            |concept| concept_word(*concept).to_owned(),
        ));
        found.extend(spelled_otherwise(
            "Kind",
            Kind::PUBLISHED_NAMES,
            Kind::ALL,
            Kind::published_name,
            |kind| kind_word(*kind).to_owned(),
        ));
        found.extend(spelled_otherwise(
            "Silence",
            Silence::PUBLISHED_NAMES,
            Silence::ALL,
            Silence::published_name,
            |reading| silence_word(*reading).to_owned(),
        ));
        found.extend(spelled_otherwise(
            "Resolution",
            Resolution::PUBLISHED_NAMES,
            &[
                set(&silence(Silence::Zero)),
                Resolution::NotApplicable {
                    excluded: Concept::GrossProfit
                        .definition()
                        .applies_to
                        .excluding(Kind::Bank)
                        .expect("a bank states no gross profit"),
                },
                Resolution::Unknown {
                    attempted: Attempts::in_filings(
                        Attempted::in_filing(text(), Attempt::that_ran(Vec::new())),
                        Vec::new(),
                    ),
                },
            ],
            Resolution::published_name,
            |case| state(1, case),
        ));
        found.extend(spelled_otherwise(
            "SetBy",
            SetBy::PUBLISHED_NAMES,
            &[
                SetBy::Read {
                    source_tags: Vec::new(),
                    filing: text(),
                    rule: rule(),
                    kept_beside: Vec::new(),
                },
                SetBy::Asserted {
                    rule: rule(),
                    filing: text(),
                },
                silence(Silence::Zero),
            ],
            SetBy::published_name,
            |way| state(3, &set(way)),
        ));

        found.extend(spelled_otherwise(
            "Prices",
            Prices::PUBLISHED_NAMES,
            &[asked(&listed, &no_row), Prices::NotAsked {}],
            Prices::published_name,
            |case| prices(0, 1, case),
        ));
        found.extend(spelled_otherwise(
            "Answer",
            Answer::PUBLISHED_NAMES,
            &[
                Answer::Price {
                    date_asked: day(),
                    trading_date: day(),
                    close: "1".into(),
                    retrieved_from: text(),
                },
                absence(&Why::NoKey {}),
            ],
            Answer::published_name,
            |case| answer(1, case),
        ));
        found.extend(spelled_otherwise(
            "fetch_analyze::Reason",
            Why::PUBLISHED_NAMES,
            &[
                Why::NoKey {},
                Why::KeyNotAHeaderValue {},
                Why::AllowanceSpent { allowance: text() },
                Why::Refused { status: 503 },
                Why::Unreachable { why: text() },
                Why::Unreadable { why: text() },
                Why::NoClose {},
                Why::CloseTooOld { last_traded: day() },
            ],
            Why::published_name,
            |why| answer(3, &absence(why)),
        ));
        found.extend(spelled_otherwise(
            "Splits",
            Splits::PUBLISHED_NAMES,
            &[
                listed.clone(),
                Splits::Absence {
                    reason: Why::NoKey {},
                },
            ],
            Splits::published_name,
            |splits| prices(2, 1, &asked(splits, &no_row)),
        ));
        found.extend(spelled_otherwise(
            "CloseCurrency",
            CloseCurrency::PUBLISHED_NAMES,
            &[
                CloseCurrency::Stated {
                    code: "USD".into(),
                    retrieved_from: text(),
                },
                no_row.clone(),
            ],
            CloseCurrency::published_name,
            |currency| prices(3, 1, &asked(&listed, currency)),
        ));
        found.extend(spelled_otherwise(
            "Unstated",
            Unstated::PUBLISHED_NAMES,
            &[Unstated::NoRow {}, Unstated::RowsDisagree {}],
            Unstated::published_name,
            |reason| prices(3, 2, &asked(&listed, &unstated(*reason))),
        ));

        found.extend(spelled_otherwise(
            "Outcome",
            Outcome::PUBLISHED_NAMES,
            &[
                Outcome::Value {
                    figure: "1".into(),
                    notes: Notes::none(),
                },
                Outcome::Absent {
                    reasons: Reasons::of(Reason::declined(text()), Vec::new()),
                },
            ],
            Outcome::published_name,
            |outcome| {
                let metric = Metric {
                    name: text(),
                    outcome: outcome.clone(),
                };
                let results = Results::at(instant(), vec![metric]).expect("one metric");
                token(1, 2, |out| out.results(&results))
            },
        ));
        let no_price = |no_price: &NoPrice| Names::NoPrice {
            no_price: no_price.clone(),
        };
        let basis_unproven = |basis_unproven: &BasisUnproven| Names::BasisUnproven {
            basis_unproven: basis_unproven.clone(),
        };
        let currency_unproven = |currency_unproven: &CurrencyUnproven| Names::CurrencyUnproven {
            currency_unproven: currency_unproven.clone(),
        };
        found.extend(spelled_otherwise(
            "Names",
            Names::PUBLISHED_NAMES,
            &[
                Names::InputNotApplicable {
                    concept,
                    period: instant(),
                },
                Names::InputUnknown {
                    concept,
                    period: instant(),
                },
                Names::NoPeriod {
                    computing_at: instant(),
                    sought_by: text(),
                },
                no_price(&NoPrice::NotAsked {}),
                basis_unproven(&BasisUnproven::SplitsAbsent {}),
                Names::Declined { condition: text() },
                currency_unproven(&CurrencyUnproven::CloseCurrencyUnstated {}),
            ],
            Names::published_name,
            |names| reason(0, names),
        ));
        found.extend(spelled_otherwise(
            "NoPrice",
            NoPrice::PUBLISHED_NAMES,
            &[
                NoPrice::NotAsked {},
                NoPrice::DateNotAsked { date: day() },
                NoPrice::AnsweredAbsent { date_asked: day() },
            ],
            NoPrice::published_name,
            |shape| reason(1, &no_price(shape)),
        ));
        found.extend(spelled_otherwise(
            "BasisUnproven",
            BasisUnproven::PUBLISHED_NAMES,
            &[
                BasisUnproven::SplitsAbsent {},
                BasisUnproven::NotCovered {
                    covered_range: CoveredRange {
                        from: day(),
                        through: day(),
                    },
                    period_end: day(),
                    trading_date: day(),
                },
                BasisUnproven::SplitWithin {
                    split: SplitFactor {
                        date: day(),
                        factor: "2:1".into(),
                    },
                    period_end: day(),
                    trading_date: day(),
                },
            ],
            BasisUnproven::published_name,
            |shape| reason(1, &basis_unproven(shape)),
        ));
        found.extend(spelled_otherwise(
            "CurrencyUnproven",
            CurrencyUnproven::PUBLISHED_NAMES,
            &[
                CurrencyUnproven::CurrencyDiffers {
                    concept,
                    period: instant(),
                },
                CurrencyUnproven::CurrencyUnstated {
                    concept,
                    period: instant(),
                },
                CurrencyUnproven::CloseCurrencyUnstated {},
            ],
            CurrencyUnproven::published_name,
            |shape| reason(1, &currency_unproven(shape)),
        ));

        let stated_otherwise = |stated_otherwise: &StatedOtherwise| Noted::StatedOtherwise {
            stated_otherwise: stated_otherwise.clone(),
        };
        let other_sign = StatedOtherwise::OtherSign {
            concept,
            period: instant(),
        };
        let other_size = StatedOtherwise::OtherSize {
            concept,
            period: instant(),
        };
        found.extend(spelled_otherwise(
            "Noted",
            Noted::PUBLISHED_NAMES,
            &[stated_otherwise(&other_sign)],
            Noted::published_name,
            |noted| note(0, noted),
        ));
        found.extend(spelled_otherwise(
            "StatedOtherwise",
            StatedOtherwise::PUBLISHED_NAMES,
            &[other_sign, other_size],
            StatedOtherwise::published_name,
            |shape| note(1, &stated_otherwise(shape)),
        ));

        assert_eq!(
            found,
            SPELLED_OTHERWISE.map(|(set, name, word)| (set, name, word.to_owned())),
            "the words that differ from the names offered (left) are not the ones listed (right)"
        );
    }

    /// Each change leaves every line well spelled, so what fails is where a
    /// figure kept beside or a note stands, or what it names.
    #[test]
    fn a_figure_beside_or_a_note_out_of_place_fails_to_decode() {
        const YEAR: &str = "duration \"2023-01-01\" \"2023-12-31\"";
        let tag = "      tag \"us-gaap\" \"ProfitLoss\" \"EUR\"\n";
        let beside = "      beside \"91700000\" \"3\" \"net_income.stand_in\"\n        \
                      tag \"us-gaap\" \"NetIncomeLoss\" \"EUR\"\n";
        let asserted = "    earnings_per_share_diluted value \"0.77\" asserted \
                        \"9999999901-24-000001\" \"3\" \"9999999901.earnings_per_share_diluted\"\n";
        let silence = "    dividends_declared_per_share value \"0\" silence conditional \"3\"\n";
        let note = format!("    stated_otherwise other_size net_income {YEAR}\n");
        let absent = "  metric \"ebitda\" absent\n";
        let v2 = v2_text();
        for (what, from, to) in [
            (
                "a tag below a figure kept beside",
                format!("{tag}{beside}"),
                format!("{beside}{tag}"),
            ),
            (
                "a figure beside an asserted value",
                asserted.to_owned(),
                format!("{asserted}{beside}"),
            ),
            (
                "a figure beside a value set by silence",
                silence.to_owned(),
                format!("{silence}{beside}"),
            ),
            ("a note given twice", note.clone(), note.repeat(2)),
            (
                "a note below an absence",
                absent.to_owned(),
                format!("{absent}{note}"),
            ),
            (
                "a note of a value read with nothing beside it",
                note.clone(),
                format!("    stated_otherwise other_size revenue {YEAR}\n"),
            ),
            (
                "a note of a value that was not read",
                note.clone(),
                format!("    stated_otherwise other_size earnings_per_share_diluted {YEAR}\n"),
            ),
            (
                "a note at a period the concept has no value at",
                note.clone(),
                "    stated_otherwise other_size net_income instant \"2023-12-31\"\n".to_owned(),
            ),
            (
                "a note in a shape there is not",
                note.clone(),
                format!("    stated_otherwise other net_income {YEAR}\n"),
            ),
        ] {
            assert!(v2.contains(&from), "v2.handover holds no {from:?}");
            let changed = v2.replacen(&from, &to, 1);
            assert!(decode(&changed).is_err(), "{what} decoded");
        }
    }

    #[test]
    fn text_with_escapes_comes_back_as_it_went() {
        let text = "a \"quoted\" back\\slash,\ta tab, a line\nend, \u{7f} and \u{0} and é";
        let mut writer = super::Writer::default();
        writer.line(0, &[super::Token::Text(text)]);
        let mut lines = Lines::of(&writer.text).expect("the line reads");
        let mut line = lines.next_at(0).expect("a line").expect("a line");
        assert_eq!(&*line.text().expect("text"), text);
        assert!(line.done());
    }

    #[test]
    fn any_other_spelling_fails_to_decode() {
        let v2 = v2_text();
        for (from, to) in [
            ("history \"", "history  \""),
            ("premises 2", "premises 02"),
            ("\n  instant", "\n   instant"),
            ("\\u{9}", "\\u{09}"),
            ("\\u{9}", "\\u{A}"),
            ("\\u{9}", "\\u{41}"),
            ("\\u{9}", "\t"),
            ("\\\"", "\\'"),
        ] {
            assert!(v2.contains(from), "v2.handover holds no {from:?}");
            let changed = v2.replacen(from, to, 1);
            assert!(decode(&changed).is_err(), "{from:?} as {to:?} decoded");
        }
        assert!(
            decode(v2.trim_end()).is_err(),
            "a last line with no end decoded"
        );
    }
}
