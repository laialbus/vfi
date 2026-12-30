"""The ranked list: what its QML is handed, made of what the engine hands over.

The engine ranks, orders, shortens and explains. This model lays what it is
handed out as rows of text and changes none of it. No figure is read here: a
figure is the characters handed, and nothing orders, counts or compares one.
The one thing done over the rows is to hide those whose name, ticker and CIK
do not hold the characters a person typed.

What it shows is view 1 of
docs/adr/what-each-view-shows-and-how-it-is-laid-out.md.
"""

from PySide6.QtCore import (
    Property,
    QAbstractListModel,
    QModelIndex,
    QObject,
    Qt,
    Signal,
    Slot,
)

NAME = "The list"

NO_LIST = "No list has been made yet."
MAKING = "A list is being made."
MAKING_ANOTHER = ("A list is being made. The one below is the last, and it "
                  "stays until the new one is ready.")
REFUSED = "No new list was made. The engine refused it, in these words:"
FAILED = "No list was made. The engine stopped, with these words:"

RANKED = "{scored} companies are ranked, the highest score first."
PASSED = ("Companies that passed the screen: {scored}. The list was asked "
          "for without a ranking, so none has a place or a score.")
ALONE = ("Only the company below was left to rank, so it is shown with its "
         "figures and without a place or a score.")
PICK_A_TITLE = "Pick a measure's title to rank by that measure alone."

TITLES = {"place": "Place", "name": "Company", "ticker": "Ticker"}
APART = "Listed apart"
APART_SAYS = "These could not be ranked. The reason stands beside each."
SCREENED_OUT = "Screened out"
SCREENED_OUT_SAYS = (
    "These did not meet a condition the list was asked for with. The "
    "condition stands beside each.")

HINT = "Type part of a name, ticker or CIK"
NARROWED = ("Showing only companies whose name, ticker or CIK holds what is "
            "typed.")
PICKED = "You picked {company}."
DIGITS = "A figure with this mark is shown rounded, to {digits} digits."
ASK_AGAIN = "Ask for the list again"

NO_NAME = "No name is held. Its CIK is {cik}."
NO_TICKER = "No ticker is held."
NAMELESS = "the company whose CIK is {cik}"
NAME_NOT_WRITTEN = "{name}, whose plain name is not written yet"
REASON_NOT_WRITTEN = "The words for this reason are not written yet."
NOTE_NOT_WRITTEN = "The words for this note are not written yet."

_LINE_ROLE = Qt.ItemDataRole.UserRole + 1

# What stands between a name the engine keeps and the shape it is kept with.
_NAME_FROM_SHAPE = "."


def _whole(sentence: dict) -> str | None:
    """A sentence of the engine's, where it is written and no place in it is
    left unfilled."""
    if sentence["state"] != "written":
        return None
    if any(run["kind"] == "place" for run in sentence["runs"]):
        return None
    return "".join(run["words"] for run in sentence["runs"])


def _by_name(entries: list) -> dict:
    """Each entry, and each shape of one, by the name an answer carries."""
    named = {}
    for entry in entries:
        named[entry["name"]] = entry
        for shape in entry["shapes"]:
            named[entry["name"] + _NAME_FROM_SHAPE + shape["name"]] = shape
    return named


class _Words:
    """The engine's words, looked up in the catalogue it handed over."""

    def __init__(self, catalogue: dict):
        self._metrics = {metric["name"]: metric["plain_name"]
                         for metric in catalogue["metrics"]}
        self._reasons = _by_name(catalogue["reasons"])
        self._notes = _by_name(catalogue["notes"])
        self.score = (_whole(catalogue["ranking"]["score"]["plain_name"])
                      or NAME_NOT_WRITTEN.format(name="score"))
        self.rounded = _whole(catalogue["shown"]["rounded"])

    def metric(self, name: str) -> str:
        plain_name = self._metrics.get(name)
        return (plain_name and _whole(plain_name)
                or NAME_NOT_WRITTEN.format(name=name))

    def reason(self, name: str, said: dict | None = None) -> str:
        return self._said(self._reasons, name, said) or REASON_NOT_WRITTEN

    def note(self, name: str, said: dict) -> str:
        return self._said(self._notes, name, said) or NOTE_NOT_WRITTEN

    @staticmethod
    def _said(entries: dict, name: str, said: dict | None) -> str | None:
        """The sentence handed, or the longer account of its shape or of the
        reason itself: the first that can be shown whole."""
        entry = entries.get(name)
        above = entries.get(name.partition(_NAME_FROM_SHAPE)[0])
        for sentence in (said or entry and entry["said"],
                         entry and entry["account"],
                         above and above["account"]):
            whole = sentence and _whole(sentence)
            if whole:
                return whole
        return None


def _condition(failed: dict, words: _Words) -> str:
    """The condition a company failed, with each bound as it was typed."""
    metric = words.metric(failed["metric"])
    if failed["kind"] == "within":
        ends = []
        if "lower" in failed:
            lower = failed["lower"]
            ends.append(("at or above " if lower["inclusive"] else "above ")
                        + lower["figure"])
        if "upper" in failed:
            upper = failed["upper"]
            ends.append(("at or below " if upper["inclusive"] else "below ")
                        + upper["figure"])
        if not ends:
            return f"{metric} had to have a figure."
        return f"{metric} had to be {' and '.join(ends)}."
    if failed["kind"] == "absent":
        if "reason" in failed:
            return (f"{metric} had to be absent, for one reason. "
                    + words.reason(failed["reason"]))
        return f"{metric} had to be absent."
    return f"{metric} had to be a figure the tool has not worked out."


def _because(why: dict, words: _Words) -> list[str]:
    """Why a company is listed apart: the engine's sentence, and beneath it
    each reason of an absence."""
    said = _whole(why["said"])
    if why["kind"] != "struck":
        return [said or REASON_NOT_WRITTEN]
    lines = [said or f"{words.metric(why['metric'])}: {REASON_NOT_WRITTEN}"]
    if why["struck"]["kind"] == "absent":
        lines += [words.reason(reason["reason"], reason["said"])
                  for reason in why["struck"]["reasons"]]
    return lines


def _cell(figure: dict, notes: list) -> dict:
    shapes = [note["note"].partition(_NAME_FROM_SHAPE)[2] for note in notes]
    return {
        "text": figure["shorter"],
        "rounded": figure["states_another_number"],
        "otherSign": "other_sign" in shapes,
        "otherSize": "other_size" in shapes,
    }


def _notes(placed: dict, words: _Words) -> list[dict]:
    """A line for each note of a figure, which says whose it is. A note kept
    with its shapes is said by each shape, and by itself only without one."""
    kept = [note["note"] for note in placed["notes"]]
    lines = []
    for note in placed["notes"]:
        name = note["note"]
        if any(other.startswith(name + _NAME_FROM_SHAPE) for other in kept):
            continue
        shape = name.partition(_NAME_FROM_SHAPE)[2]
        lines.append({
            "otherSign": shape == "other_sign",
            "otherSize": shape == "other_size",
            "says": (f"{words.metric(placed['metric'])}: "
                     + words.note(name, note["said"])),
        })
    return lines


def _line(**held) -> dict:
    """One row, with every name the QML reads."""
    line = {"heading": "", "says": "", "cik": "", "place": "",
            "name": "", "nameHeld": True, "ticker": "", "tickerHeld": True,
            "figures": [], "notes": [], "apart": False, "because": [],
            "sought": []}
    line.update(held)
    return line


def _company(company: dict, **held) -> dict:
    cik = company["cik"]
    name = company["name"].get("text")
    ticker = company["ticker"].get("text")
    return _line(
        cik=cik,
        name=name or NO_NAME.format(cik=cik), nameHeld=bool(name),
        ticker=ticker or NO_TICKER, tickerHeld=bool(ticker),
        sought=[text.casefold() for text in (name, ticker, cik) if text],
        **held)


def _measured(company: dict, criteria: list, words: _Words, score=None,
              place="") -> dict:
    figures = [_cell(placed["figure"], placed["notes"])
               for placed in criteria]
    if score is not None:
        figures.insert(0, _cell(score, []))
    return _company(
        company, place=place, figures=figures,
        notes=[note for placed in criteria for note in _notes(placed, words)])


def _laid_out(listed: dict, words: _Words) -> list[dict]:
    """Every row of a list, in the order handed."""
    order = listed["order"]
    if order["kind"] == "scored":
        lines = [
            _measured(scored["company"], scored["criteria"], words,
                      score=scored["score"], place=str(scored["place"]))
            for scored in order["companies"]]
    elif order["kind"] == "only":
        lines = [_measured(order["company"], order["figures"], words)]
    else:
        lines = [_company(company) for company in order["companies"]]
    if listed["apart"]:
        lines.append(_line(heading=APART, says=APART_SAYS))
        lines += [
            _company(company, apart=True, because=[
                said for why in company["reasons"]
                for said in _because(why, words)])
            for company in listed["apart"]]
    if listed["screened_out"]:
        lines.append(_line(heading=SCREENED_OUT, says=SCREENED_OUT_SAYS))
        lines += [
            _company(out["company"],
                     because=[_condition(out["failed"], words)])
            for out in listed["screened_out"]]
    return lines


def _handed_on(listed: dict) -> dict:
    """What the list holds of each company as the engine handed it, by its
    CIK: the company, and its place, its score and the year read, each where
    there is one."""
    order = listed["order"]
    if order["kind"] == "scored":
        rows = [{name: scored[name] for name in ("company", "place", "score")}
                for scored in order["companies"]]
    elif order["kind"] == "only":
        rows = [{"company": order["company"]}]
    else:
        rows = [{"company": company} for company in order["companies"]]
    rows += [{"company": out["company"]} for out in listed["screened_out"]]
    rows += [{"company": company} for company in listed["apart"]]
    for row in rows:
        read = row["company"].get("read", row["company"])
        if "year" in read:
            row["year"] = read["year"]
    return {row["company"]["cik"]: row for row in rows}


class Rows(QAbstractListModel):
    """The rows of a list, each one record of text, less those a typed word
    hides."""

    def __init__(self, parent=None):
        super().__init__(parent)
        self._lines = []
        self._shown = []
        self._typed = ""

    def hold(self, lines: list) -> None:
        self._lines = lines
        self._narrow()

    def narrow(self, typed: str) -> None:
        self._typed = typed.casefold()
        self._narrow()

    def _narrow(self) -> None:
        self.beginResetModel()
        self._shown = [
            line for line in self._lines
            if line["heading"]
            or any(self._typed in text for text in line["sought"])]
        self.endResetModel()

    def rowCount(self, parent=QModelIndex()) -> int:
        return 0 if parent.isValid() else len(self._shown)

    def roleNames(self):
        return {_LINE_ROLE: b"line"}

    def data(self, index, role=_LINE_ROLE):
        if index.isValid() and role == _LINE_ROLE:
            return self._shown[index.row()]
        return None


class View(QObject):
    """What the view's QML is handed: the rows, the titles of their columns,
    and the words that say how the list stands."""

    stateChanged = Signal()
    listChanged = Signal()
    typedChanged = Signal()
    pickedChanged = Signal()
    # A row picked, as `_handed_on` holds it, for the company's page.
    handedOn = Signal(object)

    def __init__(self, parent=None, catalogue=None, ask=None, notice=""):
        """Holds no list until one is handed over or asked for.

        Args:
            parent: The object that owns this one.
            catalogue: What the engine's catalogue job hands over, which is
                needed before a list can be shown.
            ask: What asks the engine for a list: handed a request, it starts
                the job and hands it back at once. Without it nothing here
                offers to ask.
            notice: What a person is told of where the list comes from.
        """
        super().__init__(parent)
        self._words = _Words(catalogue) if catalogue else None
        self._ask = ask
        self._notice = notice
        self._rows = Rows(self)
        self._typed = ""
        self._picked = None
        self._job = None
        self._asked = None
        self._by_a_title = False
        # The request of the list a title was picked in, as it was handed
        # back, while a list ranked by that title is shown.
        self._opened_with = None
        self._state = "none"
        self._engine_words = ""
        self._listed = None
        self._handed_on = {}
        self._columns = []

    def show(self, listed: dict) -> None:
        """Shows a list the engine made, in place of the one before it."""
        columns = []
        if listed["order"]["kind"] == "scored":
            columns.append({"title": self._words.score, "metric": ""})
        columns += [
            {"title": self._words.metric(criterion["metric"]),
             "metric": criterion["metric"]}
            for criterion in listed["made"]["request"].get(
                "ranking", {"criteria": []})["criteria"]]
        lines = _laid_out(listed, self._words)
        # The rows of the list before go first and the new ones come last, so
        # that no row is ever laid out over another list's columns.
        self._rows.hold([])
        self._listed = listed
        self._handed_on = _handed_on(listed)
        self._columns = [
            # Every form of the column, one to a line, for the QML to set the
            # column as wide as the widest of them.
            {**column, "forms": "\n".join(dict.fromkeys(
                line["figures"][at]["text"]
                for line in lines if line["figures"]))}
            for at, column in enumerate(columns)]
        self._state = "landed"
        self.listChanged.emit()
        self.stateChanged.emit()
        self._rows.hold(lines)

    def ask_for(self, request: dict) -> None:
        """Asks for a list and returns at once. The list shown stays until
        the new one is ready. A list asked for before and not yet ready is
        wanted no longer, and its job is let go."""
        self._start(request, by_a_title=False)

    def _start(self, request: dict, by_a_title: bool) -> None:
        self._job = self._ask(request)
        self._asked = request
        self._by_a_title = by_a_title
        self._state = "running"
        self._engine_words = ""
        self.stateChanged.emit()

    @Slot()
    def poll(self) -> None:
        """Takes the list asked for where its job has ended, and waits for
        nothing."""
        if self._job is None or not self._job.is_finished():
            return
        ended = self._job.take()
        self._job = None
        if ended["state"] == "done":
            if not self._by_a_title:
                self._opened_with = None
            elif self._opened_with is None:
                self._opened_with = self._listed["made"]["request"]
            self.show(ended)
            return
        self._state = ended["state"]
        self._engine_words = ended[
            "cause" if ended["state"] == "refused" else "words"]
        self.stateChanged.emit()

    @Slot(str)
    def rankBy(self, metric: str) -> None:
        """Asks for the list shown to be ranked by one of its criteria alone:
        the request as it was handed back, with that criterion as it was."""
        if self._ask is None:
            return
        request = self._listed["made"]["request"]
        ranking = request["ranking"]
        alone = [criterion for criterion in ranking["criteria"]
                 if criterion["metric"] == metric]
        self._start({**request, "ranking": {**ranking, "criteria": alone}},
                    by_a_title=True)

    @Slot()
    def goBack(self) -> None:
        """Asks again for the list a title was picked in, with the request
        that list handed back."""
        if self._opened_with is not None:
            self._start(self._opened_with, by_a_title=False)

    @Slot()
    def askAgain(self) -> None:
        """Asks again for what was last asked for."""
        if self._asked is not None:
            self._start(self._asked, self._by_a_title)

    @Slot(str)
    def narrow(self, typed: str) -> None:
        """Hides each row whose name, ticker and CIK do not hold what is
        typed, whether in capitals or not."""
        if typed != self._typed:
            self._typed = typed
            self._rows.narrow(typed)
            self.typedChanged.emit()

    @Slot(str, str)
    def pick(self, cik: str, name: str) -> None:
        """Holds which company was picked, by its CIK and by its name or an
        empty text where none is held, and hands its row on."""
        self._picked = (cik, name)
        self.pickedChanged.emit()
        self.handedOn.emit(self._handed_on[cik])

    @Property(str, constant=True)
    def name(self) -> str:
        """Which view this is."""
        return NAME

    @Property(str, constant=True)
    def notice(self) -> str:
        """Where the list comes from, or an empty text where nothing is
        said of it."""
        return self._notice

    @Property(str, constant=True)
    def hint(self) -> str:
        """What the field asks for while nothing is typed."""
        return HINT

    @Property(str, constant=True)
    def againWords(self) -> str:
        """What the press after a failure says it will do."""
        return ASK_AGAIN

    @Property("QVariantMap", constant=True)
    def titles(self) -> dict:
        """The titles of the columns that hold no figure of a metric's."""
        return TITLES

    @Property(QObject, constant=True)
    def rows(self) -> QObject:
        """The rows of the list shown."""
        return self._rows

    @Property(str, notify=stateChanged)
    def says(self) -> str:
        """How the list stands, in the view's own words."""
        if self._state == "running":
            return MAKING if self._listed is None else MAKING_ANOTHER
        if self._state == "refused":
            return REFUSED
        if self._state == "failed":
            return FAILED
        if self._listed is None:
            return NO_LIST
        kind = self._listed["order"]["kind"]
        if kind == "only":
            return ALONE
        says = (RANKED if kind == "scored" else PASSED).format(
            scored=self._listed["made"]["scored"])
        if self.picksTitles and self._opened_with is None:
            return f"{says} {PICK_A_TITLE}"
        return says

    @Property(str, notify=stateChanged)
    def engineWords(self) -> str:
        """Why no list was made, in the engine's words, or an empty text."""
        return self._engine_words

    @Property(bool, notify=stateChanged)
    def running(self) -> bool:
        """Whether a list is being made."""
        return self._state == "running"

    @Property(bool, notify=stateChanged)
    def failed(self) -> bool:
        """Whether the engine stopped before it had made the list."""
        return self._state == "failed"

    @Property(bool, notify=listChanged)
    def goesBack(self) -> bool:
        """Whether the list shown was asked for by a title, and so whether
        there is one to go back to."""
        return self._opened_with is not None

    @Property(bool, notify=listChanged)
    def held(self) -> bool:
        """Whether a list is shown."""
        return self._listed is not None

    @Property(bool, notify=listChanged)
    def placed(self) -> bool:
        """Whether the companies of the list have places."""
        return (self._listed is not None
                and self._listed["order"]["kind"] == "scored")

    @Property("QVariantList", notify=listChanged)
    def columns(self) -> list:
        """The title of each column of figures, the metric it can be ranked
        by, or an empty text for the score, and the forms it holds."""
        return self._columns

    @Property(bool, notify=listChanged)
    def picksTitles(self) -> bool:
        """Whether picking a title asks for a list."""
        return self._ask is not None and bool(self._columns)

    @Property(str, notify=listChanged)
    def digits(self) -> str:
        """How many digits the figures are shown to, or an empty text where
        no figure is shown."""
        if not self._columns:
            return ""
        says = DIGITS.format(digits=self._listed["digits"])
        rounded = self._words.rounded
        return f"{says} {rounded}" if rounded else says

    @Property(str, notify=typedChanged)
    def narrowedSays(self) -> str:
        """That rows are hidden by what is typed, or an empty text."""
        return NARROWED if self._typed else ""

    @Property(str, notify=pickedChanged)
    def pickedCik(self) -> str:
        """The CIK of the company picked, or an empty text."""
        return self._picked[0] if self._picked else ""

    @Property(str, notify=pickedChanged)
    def pickedSays(self) -> str:
        """Which company was picked, or an empty text."""
        if self._picked is None:
            return ""
        cik, name = self._picked
        return PICKED.format(company=name or NAMELESS.format(cik=cik))
