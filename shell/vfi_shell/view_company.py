"""One company's page: what its QML is handed, made of what the engine hands
over.

The engine names the years, works out every figure, shortens it and says why
one is absent. This model lays that out as rows of text, a figure or a line of
a statement to a row and a year to a column, and changes none of it. No number
is read here: a figure and an amount are the characters handed, and nothing
orders, counts or compares one. Each is found at a year by the equality of the
periods handed. A currency is the code handed, and is only ever found equal to
another, character for character.

What it shows is view 2 of
docs/adr/what-each-view-shows-and-how-it-is-laid-out.md: the head, the
statements, the figures, and a drawing of each figure under Trends. The engine
places every column of a drawing. This model hands on the whole numbers of
steps it is handed and works none out.
"""

from PySide6.QtCore import Property, QObject, Signal, Slot

from vfi_shell import view_list

NAME = "The company"

STATEMENTS = "Statements"
TRENDS = "Trends"

# Which figure stands under which heading, by the record's table under "What a
# company opens to". The order of the figures under one is the engine's.
HEADINGS = {
    TRENDS: (
        "gross_margin",
        "operating_margin",
        "net_margin",
        "interest_coverage",
        "debt_to_equity",
        "liabilities_to_assets",
        "current_ratio",
        "quick_ratio",
        "cash_ratio",
        "return_on_assets",
        "asset_turnover",
        "return_on_equity",
        "return_on_common_equity",
        "return_on_capital_employed",
        "return_on_invested_capital",
    ),
    "Scores": (
        "piotroski_f_roa",
        "piotroski_f_cfo",
        "piotroski_f_accrual",
        "piotroski_f_delta_roa",
        "piotroski_f_delta_margin",
        "piotroski_f_delta_turn",
        "piotroski_eq_offer",
        "piotroski_f_delta_lever",
        "piotroski_f_delta_liquid",
        "piotroski_f_score",
        "altman_working_capital_to_total_assets",
        "altman_retained_earnings_to_total_assets",
        "altman_ebit_to_total_assets",
        "altman_market_value_of_equity_to_total_liabilities",
        "altman_z_score",
    ),
    "Valuation": (
        "discounted_cash_flow_value_per_share",
        "discounted_cash_flow_margin_of_safety",
        "dividend_discount_value_per_share",
        "dividend_discount_margin_of_safety",
        "price_to_earnings_per_share",
        "price_to_common_book",
        "price_to_sales",
        "price_to_free_cash_flow",
        "enterprise_value_to_ebit",
        "enterprise_value_to_ebitda",
        "graham_earnings_buying_point",
        "price_to_graham_earnings_buying_point",
        "graham_working_capital_buying_point",
        "price_to_graham_working_capital_buying_point",
    ),
    "Dividend safety": (
        "dividend_payout_on_earnings",
        "dividend_payout_on_free_cash_flow",
        "dividend_coverage",
        "dividend_payout_per_share",
        "dividend_coverage_per_share",
        "retention_per_share",
        "sustainable_growth_on_common_equity",
        "dividend_streak",
        "dividend_growth_rate",
        "dividend_yield_per_share",
        "relative_dividend_yield_per_share",
        "dividend_per_share_increase_years",
        "earnings_per_share_increase_years",
    ),
}
PARTS = (STATEMENTS, *HEADINGS)

# Which line stands under which heading of the statements, by the headings the
# comments of contracts/canonical-concepts/v4.toml give. The order of the lines
# under one is the engine's.
STATEMENT_HEADINGS = {
    "Income statement": (
        "revenue",
        "gross_profit",
        "operating_income",
        "pretax_income",
        "income_tax_expense",
        "net_income",
        "interest_expense",
        "depreciation_and_amortization",
        "preferred_dividends",
    ),
    "Shares and amounts per share": (
        "earnings_per_share_diluted",
        "diluted_shares_weighted_average",
        "shares_outstanding",
        "dividends_declared_per_share",
    ),
    "Balance sheet": (
        "total_assets",
        "current_assets",
        "inventory",
        "cash_and_equivalents",
        "short_term_investments",
        "total_liabilities",
        "current_liabilities",
        "short_term_debt",
        "long_term_debt",
        "shareholders_equity",
        "preferred_equity",
        "retained_earnings",
    ),
    "Cash flow": (
        "operating_cash_flow",
        "capital_expenditure",
        "dividends_paid",
    ),
}

# The lines that count shares, which are in no currency, by their unit in
# contracts/canonical-concepts/v4.toml. Every other line is of money.
COUNTS_OF_SHARES = ("diluted_shares_weighted_average", "shares_outstanding")

NOT_PICKED = "No company has been picked. Pick one in the list to see it here."
READING = "This company is being read."
NO_WAY = "This window was given no way to read a company."
REFUSED = "This company was not read. The engine refused it, in these words:"
FAILED = "This company was not read. The engine stopped, with these words:"
ASK_AGAIN = "Ask for this company again"

LINES_READ = ("These are the lines the tool reads from the company's filings, "
              "and not the whole statement.")
HOW_DRAWN = ("A column stands up from the line where a figure is above zero, "
             "and hangs down where it is below. Each row has a scale of its "
             "own.")
NOTHING_TO_DRAW = ("There is no figure to draw. The words for why stand at "
                   "each year.")
NOT_PLACED = ("These figures are not drawn. The engine refused to place them, "
              "in these words: {cause}")
WHY_NOT_DRAWN_NOT_WRITTEN = ("These figures are not drawn, and the words for "
                             "why are not written yet.")
NO_YEAR = ("No full year of this company is held, so there is no figure to "
           "show by year.")
NOT_HELD = "Nothing is held for this year."
STATE_NOT_WRITTEN = ("There is no amount here, and the words for why are not "
                     "written yet.")
WAY_NOT_WRITTEN = ("The words for how this amount was set are not written "
                   "yet.")
BESIDE = "The same filing also gives this one, which is not used:"
IN = "in {codes}"
AND = " and "
NO_CURRENCY = "No currency is held."
PART_NO_CURRENCY = "{says}, and for a part no currency is held"

PUT_AWAY = "Put this account away"

CLOSES = "Year closing on"
SLIDES = "Slide sideways for more years"

NO_NAME = "No name is held."
NOT_GIVEN = "The list gave none."
NO_YEAR_READ = "The list read none."
BEING_READ = "Being read."
NOT_READ = "Not read."
LABELS = {"ticker": "Ticker", "cik": "CIK", "place": "Place in the list",
          "year": "Year the list read", "written": "Worked out at"}
_FROM_TO = "{start} to {end}"


def _whole(sentence: dict) -> str | None:
    """A sentence of the engine's, where it is written and no place in it is
    left unfilled."""
    if sentence["state"] != "written":
        return None
    if any(run["kind"] == "place" for run in sentence["runs"]):
        return None
    return "".join(run["words"] for run in sentence["runs"])


def _plain_name(name: str, sentence: dict) -> str:
    return _whole(sentence) or view_list.NAME_NOT_WRITTEN.format(name=name)


def _absent(words: list) -> dict:
    return {"absent": True, "words": words, "beside": [], "notes": []}


def _cell(outcome: dict | None) -> dict:
    """What stands for one figure at one year: the characters handed and
    their signs, or words. Whatever the engine gave has an account."""
    if outcome is None:
        return _absent([NOT_HELD])
    if outcome["state"] != "value":
        return {"hasAccount": True, **_absent([
            _whole(reason["said"]) or view_list.REASON_NOT_WRITTEN
            for reason in outcome["reasons"]])}
    figure = outcome["figure"]
    notes = [{
        "otherSign": note["shape"] == "other_sign",
        "otherSize": note["shape"] == "other_size",
        "says": _whole(note["said"]) or view_list.NOTE_NOT_WRITTEN,
    } for note in outcome["notes"]]
    return {
        "hasAccount": True,
        "absent": False,
        "text": figure["shorter"],
        "rounded": figure["states_another_number"],
        "otherSign": any(note["otherSign"] for note in notes),
        "otherSize": any(note["otherSize"] for note in notes),
        "words": [],
        "beside": [],
        "notes": notes,
    }


def _published(amount: dict) -> str:
    """An amount as published: with its whole part grouped, or as it is
    written where the engine grouped none."""
    return amount["grouped"].get("characters", amount["written"])


def _codes(tags: list) -> list:
    """The currency code of each tag an amount was read from, each once and in
    the order handed. A None stands for a tag with no code, and for the want of
    any tag."""
    return list(dict.fromkeys(
        tag["currency"].get("name") for tag in tags)) or [None]


def _in(codes: list) -> str:
    """The words for the currency of what has these codes."""
    named = [code for code in codes if code is not None]
    if not named:
        return NO_CURRENCY
    says = IN.format(codes=AND.join(named))
    return says if named == codes else PART_NO_CURRENCY.format(says=says)


def _line_codes(series: dict) -> list:
    """The one code a line of money is in, a None where the engine placed it
    with no code, being of zeros alone, and nothing where no one code holds
    it."""
    drawn = series["drawn"]
    if drawn["state"] != "placed":
        return []
    return [drawn["currency"].get("name")]


def _line_currency(series: dict) -> str:
    """What a line says, once, of the currency of its amounts."""
    if series["concept"] in COUNTS_OF_SHARES:
        return ""
    return "".join(_in([code]) for code in _line_codes(series) if code)


def _currencies(set_by: dict, series: dict) -> tuple[str, list]:
    """What is said of the currency of an amount, and of each kept beside it.

    An amount says its own where that is not what its line says. One the engine
    set by silence says nothing, since no filing states it and so none of its
    currency is missing. One beside an amount says its own where that is not
    what is shown for the amount used, by the line or by itself."""
    beside = [_codes(kept["source_tags"])
              for kept in set_by.get("kept_beside", [])]
    if series["concept"] in COUNTS_OF_SHARES:
        return "", ["" for _ in beside]
    line = _line_codes(series)
    if line == [None]:
        says, shown = "", []
    else:
        shown = _codes(set_by.get("source_tags", []))
        says = ("" if set_by["way"] == "silence" or shown == line
                else _in(shown))
    return says, ["" if codes == shown and None not in codes else _in(codes)
                  for codes in beside]


def _amount_cell(line: dict | None, series: dict, states: dict,
                 ways: dict) -> dict:
    """What stands for one line of a statement at one year: the characters
    handed, or words. An amount not read from a filing says how it was set,
    and one with others kept beside it has them under it. Each says its
    currency where the line does not say it."""
    if line is None:
        return _absent([NOT_HELD])
    if line["state"] != "Value":
        return _absent([states.get(line["state"]) or STATE_NOT_WRITTEN])
    set_by = line["set_by"]
    currency, currencies_beside = _currencies(set_by, series)
    return {
        "absent": False,
        "text": _published(line["amount"]),
        "rounded": False,
        "otherSign": False,
        "otherSize": False,
        "currency": currency,
        "words": ([] if set_by["way"] == "read"
                  else [ways.get(set_by["way"]) or WAY_NOT_WRITTEN]),
        "beside": [
            {"text": _published(kept["amount"]), "currency": says}
            for kept, says in zip(
                set_by.get("kept_beside", []), currencies_beside)],
        "notes": [],
    }


def _held_at(company: dict, period: dict) -> dict:
    """Each metric's outcome at a period, by its name."""
    return {metric["metric"]: metric
            for at in company["results"] if at["period"] == period
            for metric in at["metrics"]}


def _drawing(drawn: dict) -> dict:
    """How one figure is drawn over the years: how tall its plot is and where
    its zero line stands, in the steps handed, and the place of each year. Or
    the words that stand where the drawing would."""
    if drawn["state"] == "placed":
        places = [
            {"stands": True, "steps": place["steps"], "below": place["below"]}
            if place["state"] == "stands" else {"stands": False}
            for place in drawn["places"]]
        if any(place["stands"] for place in places):
            return {"says": "", "height": drawn["height"],
                    "line": drawn["line"], "places": places}
        says = NOTHING_TO_DRAW
    elif drawn["state"] == "refused":
        says = NOT_PLACED.format(cause=drawn["cause"])
    else:
        says = (_whole(drawn["said"]) if "said" in drawn
                else None) or WHY_NOT_DRAWN_NOT_WRITTEN
    return {"says": says, "places": []}


def _rows(company: dict, metrics: list) -> dict:
    """The rows under each heading, each in the order the metrics are handed,
    with a cell for each year in the order the years are. Those under Trends
    have a drawing."""
    series = {line["metric"]: line for line in company["series"]["metrics"]}
    years = [
        {period["shape"]: _held_at(company, period)
         for period in (year["year"], year["closes_at"])}
        for year in company["years"]]
    return {
        part: [
            {"name": _plain_name(metric["name"], metric["plain_name"]),
             "metric": metric["name"],
             "cells": [_cell(year[metric["stated_at"]].get(metric["name"]))
                       for year in years],
             **({"drawn": _drawing(series[metric["name"]]["drawn"])}
                if part == TRENDS else {})}
            for metric in metrics if metric["name"] in names]
        for part, names in HEADINGS.items()}


def _lines_at(company: dict, period: dict) -> dict:
    """Each line of the statements held at a period, by its concept's name."""
    return {line["concept"]: line
            for row in company["history"] if row["period"] == period
            for line in row["concepts"]}


def _statement_rows(company: dict, catalogue: dict) -> list:
    """The rows of the statements, those under one heading together and each
    in the order the concepts are handed. The first under a heading carries
    it."""
    states, ways = (
        {told["name"]: _whole(told["said"]) for told in catalogue[kind]}
        for kind in ("states", "ways"))
    series = {line["concept"]: line for line in company["series"]["concepts"]}
    years = [
        {period["shape"]: _lines_at(company, period)
         for period in (year["year"], year["closes_at"])}
        for year in company["years"]]
    rows = []
    for heading, names in STATEMENT_HEADINGS.items():
        for concept in catalogue["concepts"]:
            name = concept["concept"]
            if name not in names:
                continue
            rows.append({
                "heading": heading,
                "name": _plain_name(name, concept["plain_name"]),
                "currency": _line_currency(series[name]),
                "cells": [
                    _amount_cell(
                        year[series[name]["stated_at"]].get(name),
                        series[name], states, ways)
                    for year in years]})
            heading = ""
    return rows


class View(QObject):
    """What the page's QML is handed: the head, the five parts, and the rows
    of the part shown, all as text."""

    stateChanged = Signal()
    yearsChanged = Signal()
    rowsChanged = Signal()
    stepsChanged = Signal()
    explainingChanged = Signal()
    # A figure picked: its metric's name, the outcome as the engine gave it,
    # the day its year closes on and the company's name.
    figurePicked = Signal(str, object, str, str)
    # The company a figure was picked of is shown no longer.
    figuresGone = Signal()

    def __init__(self, parent=None, catalogue=None, ask=None, notice=""):
        """Holds no company until one is picked.

        Args:
            parent: The object that owns this one.
            catalogue: What the engine's catalogue job hands over, which is
                needed before a company can be shown.
            ask: What asks the engine for a company: handed a CIK and the
                count of steps a drawing is made to, it starts the job and
                hands it back at once. Without it a company picked shows its
                head and no figure.
            notice: What a person is told of where the companies come from.
        """
        super().__init__(parent)
        self._catalogue = catalogue
        self._ask = ask
        self._notice = notice
        self._steps = 0
        self._state = "none"
        self._picked = None
        self._job = None
        self._engine_words = ""
        self._company = None
        self._part = STATEMENTS
        self._explaining = False
        self._years = []
        self._rows = {part: [] for part in PARTS}

    @Slot(object)
    def pick(self, row: dict) -> None:
        """Shows the head of a company at once, from the row the list hands
        on, and asks for the company. One asked for before and not yet ready
        is wanted no longer, and its job is let go."""
        self._picked = row
        self._start()

    def _start(self) -> None:
        self.putAway()
        self.figuresGone.emit()
        self._company = None
        self._engine_words = ""
        if self._ask is None:
            self._state = "unread"
        else:
            self._job = self._ask(
                self._picked["company"]["cik"], self._steps)
            self._state = "running"
        # The rows go before the years do, and come after them, so that no
        # row is ever laid out over another company's years.
        self._rows = {part: [] for part in PARTS}
        self.rowsChanged.emit()
        self._years = []
        self.yearsChanged.emit()
        self.stateChanged.emit()

    @Slot()
    def poll(self) -> None:
        """Takes the company asked for where its job has ended, and waits for
        nothing."""
        if self._job is None or not self._job.is_finished():
            return
        ended = self._job.take()
        self._job = None
        self._state = ended["state"]
        if ended["state"] == "done":
            self._company = ended
            self._years = [year["closes_at"]["at"] for year in ended["years"]]
            self.yearsChanged.emit()
            if self._years:
                self._rows = {
                    STATEMENTS: _statement_rows(ended, self._catalogue),
                    **_rows(ended, self._catalogue["metrics"])}
            self.rowsChanged.emit()
        else:
            self._engine_words = ended[
                "cause" if ended["state"] == "refused" else "words"]
        self.stateChanged.emit()

    @Slot()
    def askAgain(self) -> None:
        """Asks again for the company picked."""
        if self._picked is not None:
            self._start()

    @Slot(str)
    def turnTo(self, part: str) -> None:
        """Shows one of the five parts. The figure explained is not under
        another, so its account is put away."""
        if part != self._part:
            self.putAway()
            self._part = part
            self.rowsChanged.emit()
            self.stateChanged.emit()

    @Slot(str, str)
    def explain(self, metric: str, closes: str) -> None:
        """Hands on a figure to be explained beside the others: what the
        engine gave for a metric at the year that closes on a day."""
        (year,) = [year for year in self._company["years"]
                   if year["closes_at"]["at"] == closes]
        (stated_at,) = [entry["stated_at"]
                        for entry in self._catalogue["metrics"]
                        if entry["name"] == metric]
        (period,) = [period for period in (year["year"], year["closes_at"])
                     if period["shape"] == stated_at]
        self.figurePicked.emit(
            metric, _held_at(self._company, period)[metric], closes,
            self._picked["company"]["name"].get("text", ""))
        if not self._explaining:
            self._explaining = True
            self.explainingChanged.emit()

    @Slot()
    def putAway(self) -> None:
        """Shows the figures with no account beside them."""
        if self._explaining:
            self._explaining = False
            self.explainingChanged.emit()

    @Property(bool, notify=explainingChanged)
    def explaining(self) -> bool:
        """Whether the account of a figure stands beside the figures."""
        return self._explaining

    @Property(str, constant=True)
    def putAwayWords(self) -> str:
        """What the press that puts the account away says it will do."""
        return PUT_AWAY

    @Property(int, notify=stepsChanged)
    def steps(self) -> int:
        """The count of steps the engine is asked to make a drawing to. The
        page sets it to the look's. Until then it is zero, which the engine
        refuses."""
        return self._steps

    @steps.setter
    def steps(self, steps: int) -> None:
        if steps != self._steps:
            self._steps = steps
            self.stepsChanged.emit()

    @Property(str, constant=True)
    def name(self) -> str:
        """Which view this is."""
        return NAME

    @Property(str, constant=True)
    def notice(self) -> str:
        """Where the companies come from, or an empty text where nothing is
        said of it."""
        return self._notice

    @Property(str, constant=True)
    def againWords(self) -> str:
        """What the press after a failure says it will do."""
        return ASK_AGAIN

    @Property(str, constant=True)
    def closesWords(self) -> str:
        """What the dates over the columns are."""
        return CLOSES

    @Property(str, constant=True)
    def slidesWords(self) -> str:
        """How the years out of sight are reached."""
        return SLIDES

    @Property("QVariantList", constant=True)
    def parts(self) -> list:
        """The name of each part, in the order they stand."""
        return list(PARTS)

    @Property(str, notify=stateChanged)
    def part(self) -> str:
        """The part shown."""
        return self._part

    @Property(bool, notify=stateChanged)
    def picked(self) -> bool:
        """Whether a company has been picked."""
        return self._picked is not None

    @Property(str, notify=stateChanged)
    def title(self) -> str:
        """The company's name as the ledger holds it, words where none is
        held, or the view's own name where no company was picked."""
        if self._picked is None:
            return NAME
        return self._picked["company"]["name"].get("text", NO_NAME)

    @Property(bool, notify=stateChanged)
    def titleHeld(self) -> bool:
        """Whether the title is a name, and no words for the want of one."""
        return (self._picked is None
                or "text" in self._picked["company"]["name"])

    @Property("QVariantList", notify=stateChanged)
    def facts(self) -> list:
        """What the head says beneath the name, each with its label: the
        characters handed, or words where nothing was."""
        if self._picked is None:
            return []
        company = self._picked["company"]

        def fact(label, text, otherwise, figure=False, rounded=False):
            return {"label": label, "text": text or otherwise,
                    "held": text is not None, "figure": figure,
                    "rounded": rounded}

        place = self._picked.get("place")
        score = self._picked.get("score", {})
        year = self._picked.get("year")
        score_name = _plain_name(
            "score", self._catalogue["ranking"]["score"]["plain_name"]
            if self._catalogue else {"state": "none"})
        return [
            fact(LABELS["ticker"], company["ticker"].get("text"),
                 view_list.NO_TICKER),
            fact(LABELS["cik"], company["cik"], ""),
            fact(LABELS["place"], None if place is None else str(place),
                 NOT_GIVEN, figure=place is not None),
            fact(score_name, score.get("shorter"), NOT_GIVEN,
                 figure=bool(score),
                 rounded=score.get("states_another_number", False)),
            fact(LABELS["year"], year and _FROM_TO.format(**year),
                 NO_YEAR_READ),
            fact(LABELS["written"],
                 self._company["written"] if self._company else None,
                 BEING_READ if self.running else NOT_READ),
        ]

    @Property(str, notify=stateChanged)
    def says(self) -> str:
        """How the company, or the part of it shown, stands, in the view's
        own words, or an empty text where its figures say all there is."""
        if self._state != "done":
            return {"none": NOT_PICKED, "unread": NO_WAY, "running": READING,
                    "refused": REFUSED, "failed": FAILED}[self._state]
        if not self._years:
            return NO_YEAR
        return {STATEMENTS: LINES_READ, TRENDS: HOW_DRAWN}.get(self._part, "")

    @Property(str, notify=stateChanged)
    def engineWords(self) -> str:
        """Why no company was read, in the engine's words, or an empty
        text."""
        return self._engine_words

    @Property(bool, notify=stateChanged)
    def running(self) -> bool:
        """Whether a company is being read."""
        return self._state == "running"

    @Property(bool, notify=stateChanged)
    def failed(self) -> bool:
        """Whether the engine stopped before it had read the company."""
        return self._state == "failed"

    @Property("QVariantList", notify=yearsChanged)
    def years(self) -> list:
        """The closing date of each year, in the order handed."""
        return self._years

    @Property("QVariantList", notify=rowsChanged)
    def rows(self) -> list:
        """The rows of the part shown."""
        return self._rows[self._part]

    @Property("QVariantList", notify=rowsChanged)
    def forms(self) -> list:
        """For each year, every form its column holds in the part shown, one
        to a line, for the QML to set the column as wide as the widest."""
        return [
            "\n".join(dict.fromkeys(
                text for cell in column if not cell["absent"]
                for text in (
                    cell["text"],
                    *(kept["text"] for kept in cell["beside"]))))
            for column in zip(*(row["cells"] for row in self.rows))]

    @Property(str, constant=True)
    def besideWords(self) -> str:
        """What stands over an amount kept beside the one used."""
        return BESIDE

    @Property(str, notify=stateChanged)
    def digits(self) -> str:
        """How many digits the figures are shown to, or an empty text where
        no company is shown."""
        if self._company is None:
            return ""
        says = view_list.DIGITS.format(digits=self._company["digits"])
        rounded = _whole(self._catalogue["shown"]["rounded"])
        return f"{says} {rounded}" if rounded else says
