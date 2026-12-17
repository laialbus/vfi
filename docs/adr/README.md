# ADRs

Decision records. One file per decision, named `<slug>.md` for the decision
itself — `gui-toolkit.md`. Never numbered: parallel proposers collide on numbers,
not on names. Start one by copying `TEMPLATE.md`, which carries the sections, the
authority tiers, and the rules.

What belongs: a decision above an agent's own authority — an anchor, a contract,
a schema, a new consumer of a component with no explicit interface. What does
not: anything an agent may settle inside its own boundary, and a re-argument of
something already recorded here.

An accepted record is never edited. Supersede it with a new one; its value is
that it shows what was believed at the time.

## Partial supersessions and rulings

A record that supersedes part of another names the part in its **Touches**
line, and the pair is listed here so a reader of the older record can find the
newer one. The older record is not annotated. A ruling made outside a record —
in a task file or a pull request — is listed here too, since the file it lived in
is deleted when the task retires.

| Superseded or ruled on | By | What |
| :--- | :--- | :--- |
| `period-alignment.md`, Rule 3 | `which-filing-sets-the-value.md` | The latest filing sets every value, agreeing ones included. |
| `fetch-normalize-v2.md`, "no others" | PR #181, the owner's ruling on the 2026-09-13 M4-25 stop | `v2.toml` rewords three descriptive lines the record said cross unchanged; the published bytes are the record. |
| `which-filing-sets-the-value.md`, a silence `Value` "in the contest" | `silence-zero-supplied-once-per-period.md` | A silence zero is supplied once for the period and never enters Rule 3. |
| `what-normalize-emits.md`, its claims on CIK 0001778784 | `suspension-fixture-is-the-bank-fixture.md` | Re-derived under the `bank` kind; `short_term_investments` is `NotApplicable` there. |
| `period-alignment.md`, Rule 1 as read by M4-36 | PR #209, the owner's ruling on the 2026-09-18 M4-36 stop | A `Value` a silence reading supplied makes no period exist. |
| `declared-cash-dividends-stand-in.md`, "the years 2024 and 2025 remain the silence zero" | the owner's ruling on the 2026-09-21 M4-42 stop, in `tasks/M4-42.md` | The year 2024 and every 2025 period the fixture carries; no filing answers a 2025 year. |
| `what-normalize-emits.md`, the tie sentence of its `Unknown` section, and `canonical-concepts` v2's `Unknown` line as read at a tie | `tie-and-undated-cross-into-v2.md` | Tied filings cross as attempts beside the tie; an unreadable `filed` is a stop. |
| `golden-claims-and-baseline-re-recording.md`, the proof-of-catch sentence | `benchmark-proof-scales-to-the-baseline.md` | The proof keeps its target and allocates a tenth of the baseline's bytes per call; the baseline states its `passes`. |
| `tie-and-undated-cross-into-v2.md`, "lost on `filed` alone" | the owner, on the 2026-09-25 decider's flag, in the 2026-09-26 lead entry | A filing that lost on `form` beneath a tie on `filed` is not carried either; it is neither failed nor undecided. |
| `what-normalize-emits.md`, "five attempts and no candidate" for `revenue` over 2023 on CIK 0001778784; `suspension-fixture-is-the-bank-fixture.md`, its "re-derived under the bank kind" | the owner's ruling on the #243 rejection, in `tasks/M4-46.md` | Under `bank`, `revenue` reads 65,232,000 from the stand-in sum in `0001437749-25-010234`; the no-kind claim is superseded, not re-derived. |
| `fixtures/normalize/a-filer-whose-shape-has-no-gross-profit/claims`, its six `NotApplicable` lines as one group | the owner's ruling on the 2026-09-27 M4-52 stop | A grouping `expected` never held; split into six one-line groups, no line changed. |
| GOALS.md's M4, whether it is done | the owner's ruling on the 2026-09-29 planner stop, in `sessions/2026-09-29-lead.md` | Done as of #255; the planner plans M5. `MembersEquity` stands in for `shareholders_equity` (M4-53, the last M4 task); CIK 0001715819 needs no kind. |
| `tasks/M4-53.md` as first queued, "No other fixture changes" | the owner's ruling on the 2026-09-29 M4-53 stop, in `tasks/M4-53.md` | An `Unknown` lists every entry each attempt declined, so a new `shareholders_equity` entry moves every fixture by one declined line; all five re-record under the ruling, and the task owns them. |
| `worker-terminal-state.md`, one consequence | `escalated-refs-park-their-task.md` | An `escalated/` ref parks its task; the sweep deletes the ref when it folds the file. |
| `which-filing-sets-the-value.md`, the `short_term_investments` rows of its two tables; `silence-beside-a-read-figure.md`, "three silence rows stand"; `what-normalize-emits.md`, its counts for CIK 0002003750 | `silence-zero-only-at-the-concepts-own-shape.md` | A silence zero is supplied only at a period of the concept's own shape; those rows are `Unknown`, and the counts are 51 and 576. |
| `what-normalize-emits.md`, "the stage on the far side reads this contract and no other" | `what-analyze-takes-and-returns.md` | Analyze reads two input contracts, `canonical-concepts` v2 and the `fetch-analyze` contract that record publishes, and still no `fetch-normalize`; the decision the sentence supported, that the CIK crosses in v2, stands. |
| `what-analyze-takes-and-returns.md`, what `answered_absent`, `splits_absent` and `split_within` carry, against its one-copy rule | the owner's ruling on the 2026-10-07 M5-12 stop, in `tasks/M5-12.md` | The rule governs: a reason names its witness and copies nothing it carries. `answered_absent` carries the date asked only, `splits_absent` nothing, and `split_within` names the split by its date and factor, its only identity in the list. |
| `which-other-period-a-metric-reads.md`, "cites its source by page or exhibit as its task reads it", for the CFA text | the owner's ruling on the 2026-10-15 M5-29 stop, in `tasks/M5-29.md` | The book cannot be read from the workspace, so no exhibit of it is cited. The chapter is cited as the record cites it, and the locator is the CFA Institute's *CFA Program Level II Financial Ratio List* by item, quoted as printed: 14 for asset turnover, 20 for return on assets, 21 for return on equity. A citation nobody read is none. |
| `which-other-period-a-metric-reads.md`, "cites its source by page or exhibit as its task reads it", for every source | `sources-a-task-can-read.md` | The origin is named as the record names it; a locator is written only from a copy the worker opened in the run; an open primary source stands beside an unreadable origin; a closed book is cited by chapter alone, marked not read; the planner names only what can be read, and the owner supplies no pages. |
| `which-duration-precedes-a-duration.md`, what it said of the ordering it adds to `date.rs`: "It is used by the alone clause and by nothing else. It never seeks a row, never sorts, and never picks the latest." | `share-basis-rule-dates.md` | The ordering is used by the alone clause and by the share-basis rule with its covered range, and by nothing else. It picks the earliest and the latest only among the trading dates of one crossing's prices, and no period, row or date of the history; "never picks the latest" is the one clause that no longer holds as written. |
| `price-provider.md`, what its implementing task measures and reads "off a real response", against the licence it quotes | the owner's ruling on the Tiingo wait, in `sessions/2026-12-14-lead.md` | No real price response is committed, since the repository is public and the licence is "Internal Use Only". A committed price answer is invented and says so; what the real ones showed is in the entry. |
| `tasks/M5-71.md` as first queued, "Every existing test" and the limit on the diff in `enterprise_value.rs` | the owner's ruling on the 2026-11-29 M5-71 stop, in `tasks/M5-71.md` | The two tests M5-70 left that hold `enterprise_value_to_ebit` to be the only name holding `enterprise_value` carry `enterprise_value_to_ebitda` beside it, the first renamed. No record moves. |
| `price-provider.md`, "each with its date, as published", of a split factor | `how-a-price-date-reaches-analyze.md` | The factor crosses as published. Its date crosses in RFC 3339's `full-date`, as a trading date does. |
| `what-analyze-takes-and-returns.md`, "as `fetch-analyze` v1 publishes it" and "the split's date and factor as published" | `how-a-price-date-reaches-analyze.md` | The crossing is carried as `fetch-analyze` v2 publishes it, and `split_within` names the split as the crossing carries it. `analyze-store` moves to v2 in the same change. |
| `share-basis-rule-dates.md`, "nothing upstream checks it" | `how-a-price-date-reaches-analyze.md` | The provider in fetch checks each date and answers `unreadable` where it is no one day. The rule's own check stays. |
| `price-provider.md`, at the valuation date, "The price is the close on the last trading day on or before that date." | `how-old-a-close-may-be.md` | The close is also no more than the limit before that date, which the provider in fetch holds. An older close is an absence, `close_too_old`, carrying `last_traded`. |
| `price-provider.md`, at each past period end, "The price is the close on the last trading day on or before each period end." | `how-old-a-close-may-be.md` | The same: no more than the limit before each period end, and an older close is `close_too_old`. |
| `price-provider.md`, its list under "**The reasons are closed:**" | `how-old-a-close-may-be.md` | The list gains an eighth reason, `close_too_old`: the last close on or before the date asked traded more than the limit before it, its trading date carried as `last_traded`. The seven stand as written. |
| `how-a-price-date-reaches-analyze.md`, of the crossing `analyze-store` carries, "It is now as v2 does." | `how-old-a-close-may-be.md` | It is now as v3 does: `analyze-store` v3 carries the crossing as `fetch-analyze` v3 publishes it, under the same rule, that a store version carries a crossing version. |
| `what-normalize-emits.md`, the `read` way in its row "`Value` carries": "each source tag it was read from, the filing it was reported in, and the rule as the pair of registry version and rule id" | `which-currency-a-close-may-stand-beside.md` | Each source tag also carries the currency code its fact's unit key names, where the concept's unit is `currency` or `currency_per_share`, and none on a count of shares. `canonical-concepts` moves to v3, and `analyze-store` to v4 to carry it, in the same change. |
