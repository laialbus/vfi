# Graham's two rules of 1976 become four figures: each rule's buying point per share, which reads no price, and the close over that buying point; the earnings rule doubles an AAA bond yield that arrives as a setting, and the working capital rule reads working capital as the interview prints it, with no other liability subtracted

- **Status:** Accepted
- **Authority:** Structural
- **Proposed:** 2026-12-15, by `M5-93`
- **Decided:** 2026-12-15, by the decider
- **Touches:** Graham's part of "the established screens", which GOALS.md's
  fourth M5 criterion names and no record forms. It fixes the names and
  meanings of four metrics that cross `analyze-store` as characters, and no
  byte of any contract changes. It adds one setting under the analyze
  record's definition, `graham_aaa_bond_yield`, and four constants in a new
  `crates/analyze/src/constants/graham.rs`. It applies the accepted `declined`
  reason to two new conditions and reaches three existing ones, and adds no
  reason and no value of `Unit`. It adds consumers of `current_assets`,
  `current_liabilities`, `shares_outstanding` and
  `earnings_per_share_diluted`, and a new reader of the working capital
  term. It forms the price tests that `price-provider.md` lists under "the
  price tests in the established screens", and not the earnings growth and
  stability tests that `canonical-concepts.md` names. No accepted record is
  superseded. No schema, edge, gate or dependency moves. Nothing here is
  implemented.

## Context

GOALS.md's fourth M5 criterion ends with "the established screens".
Piotroski's score and Altman's Z-score are computed. Graham's screens were
carried for want of a source a run can open, since *The Intelligent Investor*
and *Security Analysis* are closed books here.

**The source.** Kahn, I. and Milne, R. D., *Benjamin Graham: The Father of
Financial Analysis*, Occasional Paper Number 5, The Financial Analysts
Research Foundation, 1977. Its section "An Hour with Mr. Graham" (printed
pages 33 to 41) prints Hartman L. Butler's conversation with Graham at La
Jolla on March 6, 1976. Opened on 2026-12-15 at
<https://rpc.cfainstitute.org/sites/default/files/-/media/documents/book/rf-publication/1977/rf-v1977-n1-4731-pdf.pdf>:
58 sheets, 2,666,500 bytes, sha256
`47f459fc38e1418e7b998494eb08dc4250de1d976ae3aa88d27fe5a0adb02bc1`. Printed
page *n* of the interview is sheet *n* + 8. The text layer is an old scan
with errors ("Grallam" on page 37), so every quotation below was read on the
page image, and is given as printed. The whole interview was read, for
anything more it says about either rule. It says nothing more than what is
quoted here.

**The owner's ruling,** in `sessions/2026-12-15-lead.md`: "the earnings rule
and the working capital rule of the 1976 interview, beside Piotroski's and
Altman's scores, satisfy "the established screens". The tests of *The
Intelligent Investor* are not needed for the criterion, and stay out until an
open copy states them." And, for this record: "Each says in plain words what
every figure it proposes measures, how to read a high and a low one, and
where it misleads."

**What the interview says.** Page 36, the method: "The thing that I have been
emphasizing in my own work for the last few years has been the group
approach. To try to buy groups of stocks that meet some simple criterion for
being undervalued", "with very little attention to the individual company."

Page 37, the earnings rule: "What I want is an earnings ratio twice as good
as the bond interest ratio typically for most years. One can also apply a
dividend criterion or an asset value criterion and get good results. My
research indicates the best results come from simple earnings criterions."
Butler: "I have always thought it was too bad that we use the price/earnings
ratio rather than the earnings yield measurement. It would be so much easier
to realize that a stock is selling at a 2.5 percent earnings yield rather
than 40 times earnings." Graham: "Yes. The earnings yield would be more
scientific and a more logical approach." Then: "Basically, I want to double
the interest rate in terms of earnings return. However, in most years the
interest rate was less than five percent on AAA bonds. Consequently, I have
set two limits. A maximum multiple of 10 even when interest rates are under
five percent, and a maximum multiple of 7 times even when interest rates are
above seven percent as they are now. So typically my buying point would be
double the current AAA interest rate with a maximum multiplier between 10
and 7. My research has been based on that."

Page 38, the working capital rule: "I would say that if a stock with $50
working capital sells at $32, that would be an interesting stock. If you buy
30 companies of that sort, you're bound to make money. You can't lose when
you do that. There are two questions about this approach. One is, am I right
in saying if you buy stocks at two-thirds of the working capital value, you
have a dependable indication of group undervaluation? That's what our own
business experience proved to us."

**What is fixed around it.**

- `what-analyze-takes-and-returns.md` (Accepted): "A threshold the user
  applies to stored metrics when screening or ranking is not a setting. It is
  a ranking criterion, which is M6's, because it changes no number analyze
  computes." A methodology constant is "a value the metric's cited source
  fixes, such as Piotroski's thresholds, Altman's coefficients and cut-offs,
  or Graham's limits. It is not the user's to change." A setting carries a
  preset and "the preset's stated reason, with a source wherever one exists".
- `altman-z-score.md` (Accepted) reads that sentence: "A constant stands in
  `constants/` when the derivation reads it". Altman's cut-offs and
  Piotroski's portfolio cut-offs stay out of analyze.
- `price_to_earnings_per_share` exists: "The unadjusted close at the valuation
  date over diluted earnings per common share for a year, as the filer
  reports it", declined at zero and at negative earnings.
- Working capital is a term, formed once in
  `crates/analyze/src/metrics/working_capital.rs`: "current assets less
  current liabilities, at one instant", sourced to Altman (2000), page 10:
  "Working capital is defined as the difference between current assets and
  current liabilities." Altman's first ratio reads it at a year's close, over
  total assets.
- `price-provider.md` (Accepted) lists "the price tests in the established
  screens" among the consumers of the close at the valuation date.

## Decision

### Four metrics and one setting

| Name | What it is | Unit | Stated at | Price |
| :--- | :--- | :--- | :--- | :--- |
| `graham_earnings_buying_point` | A year's diluted earnings per share times the multiple Graham's earnings rule allows at the set AAA yield | `CurrencyPerShare` | a year | none |
| `price_to_graham_earnings_buying_point` | The close at the valuation date over that buying point | `Multiple` | a year | the close |
| `graham_working_capital_buying_point` | Two-thirds of working capital per common share outstanding, at an instant | `CurrencyPerShare` | an instant | none |
| `price_to_graham_working_capital_buying_point` | The close at the valuation date over that buying point | `Multiple` | an instant | the close |

The setting is `graham_aaa_bond_yield`, below. Only the first two read it.

### The earnings rule

**The multiple.** For a yield *r*, the most the rule pays for a unit of
earnings is

    M(r) = min(10, max(7, 1 ÷ (2 × r)))

- **The doubling is page 37's.** An earnings yield of twice *r* is a
  price/earnings multiple of 1 ÷ (2*r*). "Basically, I want to double the
  interest rate in terms of earnings return", and "my buying point would be
  double the current AAA interest rate".
- **Between five and seven percent, the doubling itself sets the multiple.**
  The two limits are what Graham "set" because rates moved, "Consequently";
  where neither binds, the basic rule stands. Page 37's last sentence states
  the whole: the doubling "with a maximum multiplier between 10 and 7". That
  is the bound above, read as a clamp.
- **The page's five and seven percent are where the bounds meet the
  doubling.** At 5%, 1 ÷ (2 × 0.05) is exactly 10, so "10 ... under five
  percent" and the doubling agree at the edge. At 7%, the doubling gives
  7.142857…, and the floor of 7 meets it at 1 ÷ 14, 7.142857…%. The record
  reads "above seven percent" as that meeting point in round words.
- **Where the two sentences part.** For a yield above 7% and below 1 ÷ 14,
  page 37's "a maximum multiple of 7 times even when interest rates are
  above seven percent" gives 7, and its summary sentence gives 1 ÷ (2*r*),
  up to 2% more. They cannot both hold in that band. The record takes the
  summary, which also keeps the floor what "even when" says it is, a
  multiple allowed beyond what the doubling would pay. Under it, the rates 5%
  and 7% enter nowhere; only 2, 10 and 7 do. The other reading is under
  Alternatives.

**Which earnings.** Page 37 states the rule as an earnings yield and as a
multiple, in answer to Butler's contrast of "the price/earnings ratio" with
"the earnings yield measurement". It names no year, no average of years, no basic or
diluted figure, and no adjustment. So the rule reads the figure the
workspace's price/earnings ratio reads, under its accepted record:
`earnings_per_share_diluted` over a year, as the filer reports it. A reading
over an average of several years' earnings is not proposed, because this
copy states none, and a source that does is not open here.

**The buying point** is `earnings_per_share_diluted` over Y times M(*r*). It
reads no price.

**The ratio** is the close at the valuation date over that buying point.

- **How it differs from `price_to_earnings_per_share`.** It equals that
  multiple divided by M(*r*). It reads the same figure over the same year
  and the same close, and is absent exactly where the price/earnings ratio
  is, for the same reasons, in the same order: M(*r*) is above zero at every
  *r* the setting admits. At one setting it orders filers exactly as the
  price/earnings ratio does. What it adds is where 1 falls: a stock at 9
  times earnings is above Graham's buying point at an invented yield of 6%,
  where the multiple is 8.33…, and below it at 4%, where it is 10.

### The working capital rule

**Which working capital.** Page 38 says "working capital" and "the working
capital value", and defines neither. The whole interview subtracts no other
liability and names none. The biographical sketch in the same paper, page
22, says of a 1930s valuation that Graham "estimated that the minimum
liquidating value of the business was its net working capital, with no
allowance for plant or equipment". That is the authors' account and not the
interview, and it too names no liability.

- **What this copy supports** is the term as printed. The workspace defines
  that term once, in `working_capital.rs`, as current assets less current
  liabilities, from Altman's page 10. The rule reads that term, at the
  instant it is stated at.
- **What it does not support** is any reading that subtracts long-term debt,
  other non-current liabilities or the preferred claim as well. Such a
  reading is widely attributed to Graham's books, and no copy of them is
  open here. The record proposes none. It would need an open copy of
  Graham's own words stating the subtraction; the "recent article on three
  simple methods applied to common stocks" he names on page 36, "published
  in one of your Seminar Proceedings", may be one, and was not looked for in
  this run. A later record that finds one adds a metric of its own name; it
  does not change this one's meaning.
- **How it differs from Altman's first ratio.** Both read the one term.
  Altman's reads it at a year's closing instant over total assets, a
  fraction measuring liquidity against size. This one reads it at every
  instant the history holds, per common share, and against the price.

**Per share.** Page 38's "a stock with $50 working capital sells at $32" sets
a share's price against the working capital behind it, so the rule is per
share. The count is `shares_outstanding` at the same instant, the count
`price_to_common_book` reads.

**The buying point** is two-thirds of working capital, over that count. It
reads no price.

**The ratio** is the close at the valuation date over that buying point. On
page 38's own example, two-thirds of $50 is $33.33…, and $32 over it is 0.96.

### The setting `graham_aaa_bond_yield`

The AAA yield is in no filing and in no price answer. Analyze has no clock and
no network, so it cannot look one up, and the rule cannot be computed without
one. It is not a constant: the copy fixes it as "the current AAA interest
rate", a market value that moves. Two careful users on different days would
set it differently and the rule would still mean what page 37 says. So it is
a setting, by the analyze record's definition.

- **Meaning:** the current yield on AAA-rated bonds, which the earnings rule
  doubles.
- **Unit:** a rate per year, a fraction of one: `0.08` is 8 percent.
- **Domain:** rates above zero, the existing `ABOVE_ZERO`. The doubling
  divides by the yield. No yield at or below zero is one the rule was stated
  over.
- **Preset:** `0.08`. No source fixes it, so this is the record's own
  decision, as the preset of `discounted_cash_flow_growth_rate` is. At any
  yield of 1 ÷ 14 or above, M(*r*) is the floor of 7, so every yield there
  gives the same figures, and `0.08` is a short decimal clearly inside that
  range. The decimal itself changes no figure; only the range does.
- **Reason, as a user reads it:** this is not today's AAA yield. It is a
  yield high enough that the earnings rule pays its least, 7 times earnings,
  so every earnings buying point at the preset is the lowest the rule ever
  sets, and no filer passes at the preset that would fail at the current
  yield. Replace it with the current AAA yield to see the rule as Graham
  stated it. One series a user can look up is Moody's Seasoned Aaa Corporate
  Bond Yield.

**Why no current yield is the preset.** The series of AAA bond yields this
run could open is Moody's, served by FRED. It cannot be
compiled into the engine; see Alternatives. The lead ruled it out in review
of this record's pull request, #477, on the cautious side of the owner's
ruling that no real Tiingo response is committed
(`sessions/2026-12-14-lead.md`). The copy names "AAA bonds" and no series,
so no other source fixes the yield either.

**What the preset costs.** At the preset every earnings buying point is 7
times the year's earnings. At any yield the rule allows at most 10 times. So
the preset's point is never less than seven-tenths of the point at the
current yield, and never more than it: a user who leaves the preset sees
buying points the same as, or up to 30 percent below, the rule's at today's
yield, and the ratios correspondingly higher. The error runs one way, toward
caution.

**The yield a user sets goes stale.**

- Analyze cannot see a stale setting, having no clock. The preset never goes
  stale, since it claims no current rate. A yield the user sets does, and
  only the user can see its age.
- Moving the preset is a preset change, and no version bump, since every
  result records the value it used.
- One yield serves every year. Every year's buying point is at the yield set,
  never at the yield of that year, as every year's price/earnings ratio is at
  today's close.

### What a metric is here, and what a screen is

- **Metrics** are the four figures. Each is a number analyze computes from
  the filings, the close and the setting. Graham's limits, 2, 10, 7 and
  two-thirds, enter the derivation, because each buying point is a price the
  rule names, and not a line drawn across a stored figure.
- **Screens are M6's:** a ratio at or below 1, the two rules together or
  either alone, a group of thirty, any other line. The 1 is no constant of
  Graham's. It is where a price meets a buying point. No Graham constant is
  needed in M6.
- **The difference from Altman's cut-offs.** A cut-off sorts a finished
  score, and changes no number analyze computes. Graham's limits are inside
  the number: the multiple at a yield, and the fraction of working capital
  the rule pays. Without them M6 would have to hold Graham's formula and the
  yield, and the proof would end before the rule did.

### What each figure shows without a price

- `graham_earnings_buying_point` is computed, at the setting handed in.
- `graham_working_capital_buying_point` is computed. It reads no setting.
- Both ratios are absent with `no_price`, as the analyze record fixes for
  every price-dependent metric.

So a user with no key sees, for each filer, the highest price each rule
would pay, and compares it with a price they know. The rules cannot be
applied to the corpus without a price. A buying point is per share, so it
does not rank filers against one another; M6's default composite without a
price has nothing here to rank on.

### The constants

In `crates/analyze/src/constants/graham.rs`, each citing the copy by page and
quotation:

| Constant | Value | Page 37 or 38 |
| :--- | :--- | :--- |
| the multiple of the yield the earnings yield must reach | 2 | "I want to double the interest rate in terms of earnings return" |
| the ceiling of the multiple | 10 | "A maximum multiple of 10 even when interest rates are under five percent" |
| the floor of the multiple | 7 | "a maximum multiple of 7 times even when interest rates are above seven percent" |
| the fraction of working capital paid | two-thirds | "if you buy stocks at two-thirds of the working capital value" |

Two-thirds is held exactly, as two and three, and never as a decimal. No
rate is a constant.

### Conditions, periods and the share-basis rule

- **Two new conditions,** each defined once beside
  `graham_working_capital_buying_point`: `zero_working_capital` and
  `negative_working_capital`. A buying point of zero or below is a price no
  seller takes. A close over a negative point is a negative ratio, which
  would sort below every real one, so a screen for low ratios would pass
  the filer whose current liabilities exceed its current assets by most.
- **Reached, not redefined:** `zero_earnings_per_share_diluted`,
  `negative_earnings_per_share_diluted` (whose `const` becomes visible
  beyond `price_to_earnings_per_share.rs`), `non_positive_shares_outstanding`,
  `non_positive_close` and `share_basis_date_not_a_date`. For a loss there is
  no earnings yield to compare with the bond, so no buying point.
- **The earnings pair** is stated over a year, with the four year conditions,
  as the price/earnings ratio is. The buying point's conditions are the
  price/earnings ratio's less `non_positive_close` and
  `share_basis_date_not_a_date`. The ratio's are the price/earnings ratio's,
  in its order. E for the share-basis rule is Y's end.
- **The working capital pair** is stated at an instant and reads only
  balances at its own row, as `price_to_common_book` does, quarters
  included. Inputs: `shares_outstanding`, `current_assets`,
  `current_liabilities`. The buying point's conditions:
  `non_positive_shares_outstanding`, `zero_working_capital`,
  `negative_working_capital`. The ratio's: `non_positive_close`, then those
  three, then `share_basis_date_not_a_date`, the order `price_to_common_book`
  keeps. E is the instant's date.
- **The ratio is built on its buying point** and carries its reasons, as the
  discounted cash flow margin is built on its value. Neither buying point
  reads a price, so neither asks the share-basis rule.
- **By kind.** The earnings pair applies to every kind. The working capital
  pair is absent for a `bank`, an `insurer`, an `investment_company` and a
  `reit` with `input_not_applicable` for both current subtotals, as Altman's
  first ratio is.

### The catalogue entries' meanings

- `graham_earnings_buying_point`: "Graham's earnings buying point: diluted
  earnings per common share for a year, as the filer reports it, times the
  price/earnings multiple his 1976 rule allows at the set AAA bond yield, one
  over twice the yield, kept between 7 and 10."
- `price_to_graham_earnings_buying_point`: "The unadjusted close at the
  valuation date over Graham's earnings buying point for a year. At 1 or
  below, the price is at or under the point."
- `graham_working_capital_buying_point`: "Graham's working capital buying
  point: two-thirds of current assets less current liabilities, per common
  share outstanding, at one instant. No other liability is subtracted."
- `price_to_graham_working_capital_buying_point`: "The unadjusted close at
  the valuation date over Graham's working capital buying point at an
  instant. At 1 or below, the price is at or under the point."

### In plain words

Where the engine carries these words for the shell is not decided here, and
no catalogue field is added. They are written for the owner first.

**`graham_aaa_bond_yield`, the setting.** What the safest corporate bonds pay
a year. Graham asks a stock to earn, for each dollar of its price, twice what
such a bond pays. The higher the yield, the less he pays for a dollar of
earnings, never less than 7 dollars and never more than 10. Its preset is
not today's yield: it is a yield high enough that the rule pays its least.
Replace it with the current one.

**`graham_earnings_buying_point`.**
- *Measures:* the highest price per share Graham's earnings rule pays for
  this year's earnings, at the yield set. Earnings of $2 at a yield of 6.25%
  give a multiple of 8 and a buying point of $16.
- *High and low:* higher means more earnings per share or a lower yield. It
  is per share, so it compares only with the same filer's own price. A $40
  buying point is not better than a $20 one.
- *Misleads:* it is one year, as reported. A one-time gain raises it, and a
  peak year of a cyclical business raises it just before earnings fall. At
  the preset it is the lowest point the rule ever sets, up to 30 percent
  below the point at today's yield. A stale yield moves every figure. A
  filer reporting in another currency is set against a United States bond
  yield. A loss gives no buying point.

**`price_to_graham_earnings_buying_point`.**
- *Measures:* today's price as a multiple of that buying point, which is the
  price/earnings ratio over the most Graham pays. A $12 price against the $16
  point is 0.75.
- *High and low:* 1 or below is at or under his buying point; 0.75 is a
  quarter under it. Above 1 is above it; 1.5 is half again. At one yield it
  orders filers exactly as the price/earnings ratio does. Only the line at 1
  is new.
- *Misleads:* as the buying point. Graham meant the rule for groups, "with
  very little attention to the individual company". One filer under 1 is a
  member of the group he would buy, and no more. A business whose earnings
  are about to fall passes on the year before.

**`graham_working_capital_buying_point`.**
- *Measures:* two-thirds of what the filer would have left per share if its
  current assets became cash and paid its current liabilities. $50 of working
  capital per share gives $33.33.
- *High and low:* higher means more current assets per share beyond what is
  due within a year. Per share, so it compares only with the filer's own
  price.
- *Misleads:* long-term debt and preferred stock are not subtracted, so a
  filer whose lenders are owed more than its working capital can show a high
  point. Current assets are at book: inventory and receivables may fetch
  less. A quarter's balance sheet can differ from the year's, with seasonal
  inventory. A filer losing money spends its working capital down. There is no
  figure for banks, insurers, investment companies and REITs, for which the
  concepts record reads no current subtotals.

**`price_to_graham_working_capital_buying_point`.**
- *Measures:* today's price as a multiple of that point. Page 38's stock with
  $50 of working capital at $32 is 0.96.
- *High and low:* 1 or below is at or under his buying point. Most filers are
  far above it, and a high figure does not mean overpriced: a business whose
  value is in its plant, brands or people holds little working capital.
- *Misleads:* as the buying point. Graham's claim was for "30 companies of
  that sort", together: "a dependable indication of group undervaluation".
  One stock this cheap may be cheap for a reason the figure cannot see; the
  claim is about thirty bought together.

### What stays out

- **The tests of *The Intelligent Investor*,** and of *Security Analysis*.
  They are in closed books and are not taken from a summary, under
  `sources-a-task-can-read.md`. By the owner's ruling they stay out until an
  open copy states them. So the earnings growth and stability tests that
  `canonical-concepts.md` names as a consumer of
  `earnings_per_share_diluted` are not formed. The sentence names a consumer
  and requires none, so it is not superseded.
- **The dividend criterion and the asset value criterion** page 37 mentions.
  It states neither.
- **A working capital net of every liability.** Above.
- **Any book value.** `common-shareholder-forms.md` leaves "what book value
  Graham's screens read" to these metrics. They read none.

### The established screens

The record's own reading of GOALS.md: "the established screens" is met by
Piotroski's score, Altman's Z-score and these two rules. Each is a published
method for picking stocks out of a list by a stated test on the filings,
from a source a run can open. The owner ruled the same before this record
was written. That ruling is the owner's, and the record does not stand in
for it. The working capital rule carries Graham's name because the owner
ruled on the interview's working capital rule by name; its meaning says that
no other liability is subtracted, though his books are said to read it
otherwise. The record leaves to the owner one thing: when an open copy of the
book's tests appears, whether they join.

### The method version

Adding metrics and a setting that only they read changes no held outcome, so
the version does not move. Results gain one line of premises, as they did
when `relative_dividend_yield_years` landed. A later change to the multiple,
the earnings read, the working capital read, a constant or a condition is a
bump and a superseding record. A preset change is not.

### The tier

Structural, argued against the template's tiers:

- **Not Routine.** The four names and meanings cross `analyze-store` as
  characters, and the setting is shown to the user with its preset and
  reason. Those are the contract meanings and new surface the Structural
  tier names, as every metric record before this one was.
- **Not Constitutional.** No anchor, gate, protected path or tier moves. The
  scope of GOALS.md does not move either: the owner has already ruled what
  "the established screens" holds, and this record applies the ruling. No
  question in its reach is left to wait on the owner.

### The implementing tasks, in order

None is exclusive but the first, which touches every test that pins the
premises. The file lists are as of `5ed1dcc`.

1. **The setting.** Owns `crates/analyze/src/settings/graham.rs`,
   `crates/analyze/src/settings/mod.rs`, and the 34 files under
   `crates/analyze/tests/` that name `relative_dividend_yield_years`, each of
   which pins the premises' list. **Exclusive.** Waits on this record. Proof:
   the preset is `0.08` and written `0.08`, and its reason says it is not
   today's yield and names the series a user can look up; zero and a negative
   rate are refused and never clamped; a rate set is the value used and
   recorded.
2. **The earnings pair.** Owns `crates/analyze/src/constants/graham.rs`,
   `crates/analyze/src/constants/mod.rs`,
   `crates/analyze/src/metrics/graham_earnings_buying_point.rs`,
   `crates/analyze/src/metrics/price_to_graham_earnings_buying_point.rs`,
   `crates/analyze/src/metrics/mod.rs`,
   `crates/analyze/src/metrics/price_to_earnings_per_share.rs`,
   `crates/analyze/src/metrics/reading.rs`,
   `crates/analyze/tests/graham_earnings.rs`,
   `crates/analyze/tests/margins_and_coverage.rs`,
   `crates/analyze/tests/discounted_cash_flow_margin_of_safety.rs` and
   `crates/analyze/tests/dividend_discount_margin_of_safety.rs`. After 1.
   It adds the first three constants. Proof, with diluted earnings of 2 and
   a close of 12: at a yield of `0.0625`, a point of 16 and a ratio of 0.75;
   at `0.04`, the ceiling, 20; at `0.05`, 20; at `0.08`, the floor, 14; at
   `0.0714`, 2 ÷ 0.1428, which pins the clamp against the literal reading's
   14; and at every year and every setting tried, the ratio is absent
   exactly where `price_to_earnings_per_share` is, with the same reasons.
3. **The working capital pair.** Owns `crates/analyze/src/constants/graham.rs`,
   `crates/analyze/src/metrics/graham_working_capital_buying_point.rs`,
   `crates/analyze/src/metrics/price_to_graham_working_capital_buying_point.rs`,
   `crates/analyze/src/metrics/mod.rs`,
   `crates/analyze/src/metrics/working_capital.rs`, whose module comment names
   its readers and whose test pins which names hold `working_capital`,
   `crates/analyze/tests/graham_working_capital.rs`,
   `crates/analyze/tests/the_call.rs`, `crates/analyze/tests/leverage.rs`,
   `crates/analyze/tests/discounted_cash_flow_margin_of_safety.rs` and
   `crates/analyze/tests/dividend_discount_margin_of_safety.rs`. After 2,
   since both touch `metrics/mod.rs` and two tests. It adds two-thirds.
   Proof: current assets 900, current liabilities 400 and 10 shares give a
   point of 33.33… and, at a close of 32, page 38's 0.96; a
   `long_term_debt` of 10,000 changes neither; working capital of zero and
   below declines; a `bank` is absent with two `input_not_applicable`.

`docs/adr/README.md` needs no row: nothing is superseded.

## Alternatives

- **The rules as M6 thresholds, with no Graham metric.** The price/earnings
  ratio exists, and a price to working capital multiple would be a plain
  metric, with "at most 1 ÷ (2*r*) within 7 and 10" and "at most two-thirds"
  left to M6, as Altman's and Piotroski's cut-offs are. Rejected: the
  earnings line is a formula over a market yield, which M6 would then hold
  with three of Graham's constants and a parameter the proof never saw. The
  analyze record names Graham's limits among analyze's constants, and
  GOALS.md asks for the screens to be computed in M5.
- **The literal reading of the band.** 10 below 5%, 1 ÷ (2*r*) from 5% to
  7%, 7 above 7%. It honours "above seven percent" to the letter, and keeps
  the multiple between 10 and 7 as well. Not taken: between 7% and 1 ÷ 14
  it pays less than the doubling itself, which turns the floor Graham set
  "even when" rates were high into a cut. It moves a figure by at most 2%,
  and only for a yield inside that band. The decider may prefer it.
- **The latest month of Moody's Seasoned Aaa yield, read from FRED, as the
  preset.** It is the one open series of AAA bond yields, and it would show
  the rule at a current rate. Rejected: Moody's notice on the series reads
  "MOODY’S INFORMATION MAY NOT BE COPIED OR OTHERWISE REPRODUCED ... IN
  WHOLE OR IN PART ... WITHOUT MOODY’S PRIOR WRITTEN CONSENT", and FRED's
  terms, <https://fred.stlouisfed.org/legal/>, list among prohibited uses
  "Use the FRED® Services or FRED® Content in connection with the
  development or training of any software program or system or machine
  learning". A preset compiled into this engine is such a use, and
  "Copyrighted: Citation required" allows use only "provided you have not
  engaged in any prohibited uses". It would also go stale month by month.
  A user may still type the current figure in, as their own setting.
- **The yield from a price provider.** Rejected: a rate source is a new
  interface into fetch and a new contract field, for one number a user can
  set. A later record may propose it.
- **Working capital net of every liability.** Rejected for want of an open
  source, above.
- **A margin of safety, (point − close) ÷ point,** as the valuation records
  use. Not taken: page 37 states a "buying point" and page 38 a price
  against working capital, and the ratio is that comparison. A margin is
  one less the ratio, one M6 query away.
- **Only the two ratios.** Rejected: a user with no key would see nothing of
  either rule.

## Consequences

**Easier:**

- GOALS.md's "the established screens" has a record for each of its three
  methods, every constant read from a copy anyone can open.
- A user with no key sees both buying points.
- M6 screens Graham's rules with one comparison against 1, and holds no
  Graham constant.

**Harder:**

- **The preset is not current.** A user who leaves it sees every earnings
  buying point at 7 times earnings, up to 30 percent below the rule's at
  today's yield. The reason says so, and only the user can replace it.
- **A yield the user sets ages.** Nothing in the engine can tell them it is
  old.
- **The first task is exclusive,** across 34 test files.
- **A low ratio in the working capital rule can be a debt-laden filer,**
  stored under Graham's name.
- **No working capital rule for four kinds.**

**Expensive to reverse:**

- The four names and their meanings, once results are stored and ranked on.
- The working capital read. Subtracting more liabilities later lowers every
  stored point, under a bump and a new name.
- The clamp reading, under a bump, though it moves little.

## Enforcement

This applies anchor 5 and edits no anchor.

- **Every constant named, defined once and cited.** `literals` keeps 2, 10
  and 7 out of the derivation, and the three stand in
  `constants/graham.rs`. Two-thirds is held as two numbers there.
  - **Gap:** nothing checks a citation is true. The proof's figures hold the
    values, not their source.
- **The setting arrives as a setting.** The derivation reads only the
  `Settings` handed in, and the settings tests hold the preset and the
  domain.
  - **Gap:** nothing can check that a yield a user sets is current. The
    preset claims no current rate, and its reason says so; only review sees
    that the reason keeps saying it.
- **The clamp.** Task 2's `0.0714` test holds the reading.
- **The working capital read.** Task 3's `long_term_debt` test holds that
  no other liability is subtracted.
- **No wrong number without a price.** The ratios' `no_price` tests hold it.
- **The method version.**
  - **Gap:** nothing forces a bump, as the accepted analyze record says.

## Decision review

By the decider, not the proposer.

- **Authority:** Structural, and within reach: four metric names and meanings,
  one setting, and constants under the method version. No anchor, gate,
  protected path, schema or contract byte moves. That these two rules serve for
  "the established screens" is the owner's ruling
  (`sessions/2026-12-15-lead.md`). Flagged for later human review.
- **Checked:**
  - The copy, downloaded on 2026-12-15 at the digest the record names. Printed
    pages 37 and 38 were read as images, and pages 22 and 36 by their text.
    Every quotation stands.
  - The multiple at six yields and the working capital example, worked again.
    All match the proofs the tasks are to bring.
  - The price/earnings ratio, price/book and the working capital term as they
    stand in the code, with the conditions the record reaches.
  - FRED's terms, which bar use of its content "in connection with the
    development or training of any software program".
  - The alternatives as argued: the rules as M6 thresholds, the literal reading
    between 7% and 1 ÷ 14, working capital net of every liability, only the two
    ratios.
- **Verdict and why:** Accepted. Graham names a price he would pay, so his
  limits belong inside the figure, where Altman's cut-offs sort a finished
  score. The clamp keeps his summary sentence whole and parts from the other by
  at most 2%, in one narrow band. Working capital is read as he said it in this
  copy, and the entry says that no other liability is subtracted, so the figure
  does not claim to be the stricter test his books are said to state. The preset
  errs toward caution and says that it is not today's yield.
- **What would have changed it:** a passage of the interview that subtracts
  another liability or names the earnings to read; an open copy of the books;
  an AAA yield from a source whose terms allow a preset.
- **Flagged for the human:** at the preset, every earnings buying point is 7
  times earnings until the user enters a yield; a company deep in long-term debt
  can look cheap under the working capital rule; the first task touches 34 test
  files.
