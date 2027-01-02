"""A figure's account: what its QML is handed, made of what the engine hands
over.

The engine says what a figure measures, how to read a high one and a low one,
where it misleads, where it comes from, and what each term it uses means. This
model lays those words out in the order handed and changes none of them. No
figure is read here: it is the characters handed. No text is searched for a
term: the entry names its own.

What it shows is view 3 of
docs/adr/what-each-view-shows-and-how-it-is-laid-out.md.
"""

from PySide6.QtCore import Property, QObject, Signal, Slot

from vfi_shell import view_company, view_list

NAME = "A figure's account"
SAYS = "No figure has been picked, so there is none to explain yet."

COMPANY = "Company"
FIGURE = "The figure in full"
ROUNDED = ("Elsewhere this figure is shown as {shorter}. That is rounded, so "
           "it is not the same number.")
SAME = "Elsewhere this figure is shown as {shorter}. That is the same number."
CAN_BE_COPIED = "The figure above can be selected and copied."
WHY_ABSENT = "Why there is no figure"
NOTED = "A note on this figure"

# The parts of an entry, in the order they are read, and what stands beside
# each.
PARTS = {
    "measures": "What it measures",
    "high": "A high figure",
    "low": "A low figure",
    "misleads": "Where it misleads",
    "source": "Where it comes from",
}
FORM = "How it is worked out"
TERMS = "Terms used above"
TERM_SOURCE = "Where this explanation comes from"
QUOTED_FROM = "Quoted from"

NOT_WRITTEN = "This part is not written yet."
ACCOUNT_NOT_WRITTEN = "The longer account of this is not written yet."
TERM_NOT_WRITTEN = "The explanation of this term is not written yet."
SOURCE_NOT_WRITTEN = "Where this comes from is not written yet."

MARK_OPENS = "\u201c"
MARK_CLOSES = "\u201d"
# What leads from a passage quoted to where it stands, in the order a printed
# page uses them. They are signs and no numbers, since a number here would be
# one the engine never handed. Past the last they are doubled, as in print.
SIGNS = "*\u2020\u2021\u00a7\u2016\u00b6"


def _is_whole(sentence: dict) -> bool:
    """Whether a sentence is written and no place in it is left unfilled."""
    return sentence["state"] == "written" and all(
        run["kind"] != "place" for run in sentence["runs"])


def _sign(at: int) -> str:
    return SIGNS[at % len(SIGNS)] * (at // len(SIGNS) + 1)


def _passage(words: str, label: str = "", held: bool = True,
             quiet: bool = False, cited: tuple = ()) -> dict:
    """One stretch of text as the QML is handed it. One not held is words that
    stand for the want of something."""
    return {"label": label, "words": words, "held": held, "quiet": quiet,
            "cited": list(cited)}


def _told(sentence: dict, otherwise: str, **how) -> dict:
    """A sentence of the engine's with each passage it quotes between marks and
    a sign after it, and each place quoted from once beneath, by its sign. Or
    the words given, where it is not written."""
    if not _is_whole(sentence):
        return _passage(otherwise, **{**how, "held": False})
    signs = {}
    words = ""
    for run in sentence["runs"]:
        if run["kind"] == "quoted":
            sign = signs.setdefault(run["cited"], _sign(len(signs)))
            words += (MARK_OPENS + run["words"] + MARK_CLOSES
                      + sign)
        else:
            words += run["words"]
    return _passage(words, **how, cited=tuple(
        {"sign": sign, "where": where} for where, sign in signs.items()))


def _plain_name(name: str, sentence: dict) -> str:
    if not _is_whole(sentence):
        return view_list.NAME_NOT_WRITTEN.format(name=name)
    return "".join(run["words"] for run in sentence["runs"])


def _row(label: str, *passages: dict) -> dict:
    return {"label": label, "passages": list(passages)}


def _named(entries: list, name: str, under: str = "name") -> dict:
    (entry,) = [entry for entry in entries if entry[under] == name]
    return entry


def _longer(reason: dict, catalogue: dict) -> dict:
    """The longer account nearest to a reason handed: the condition's that was
    met, or the shape's, or else the reason's own."""
    entry = _named(catalogue["reasons"], reason["reason"])
    accounts = [entry["account"]]
    if "shape" in reason:
        accounts.insert(0, _named(entry["shapes"], reason["shape"])["account"])
    if "condition" in reason:
        accounts.insert(0, _named(
            catalogue["conditions"], reason["condition"])["account"])
    written = [account for account in accounts if _is_whole(account)]
    given = [account for account in accounts if account["state"] != "none"]
    return (written or given or accounts)[0]


def _reasons(outcome: dict, catalogue: dict) -> tuple[list, list]:
    """The rows of an absence, one for each reason, and each sentence they
    show. An account two reasons share is shown under the first alone."""
    rows = []
    sentences = []
    for reason in outcome["reasons"]:
        passages = [{**_told(reason["said"], view_list.REASON_NOT_WRITTEN),
                     "held": False}]
        account = _longer(reason, catalogue)
        if account["state"] != "none" and account not in sentences:
            passages.append(_told(account, ACCOUNT_NOT_WRITTEN))
        sentences += [reason["said"], account]
        rows.append(_row("" if rows else WHY_ABSENT, *passages))
    return rows, sentences


def _term(named: dict, catalogue: dict) -> dict:
    """A term an entry names: what it is called, its explanation, and where
    that came from where its own entry says. One led to a line, a figure or a
    setting has that entry's own words of what it is."""
    name = named["name"]
    if named["kind"] == "term":
        entry = _named(catalogue["terms"], name)
        called, explained = entry["term"], entry["explanation"]
    elif named["kind"] == "concept":
        entry = _named(catalogue["concepts"], name, under="concept")
        called = _plain_name(name, entry["plain_name"])
        explained = entry["what_it_is"]
    else:
        kinds, part = {"metric": ("metrics", "measures"),
                       "setting": ("settings", "meaning")}[named["kind"]]
        entry = _named(catalogue[kinds], name)
        called = _plain_name(name, entry["plain_name"])
        explained = entry[part]
    passages = [_told(explained, TERM_NOT_WRITTEN)]
    source = entry.get("source", {"state": "none"})
    if _is_whole(explained) and source["state"] != "none":
        passages.append(_told(
            source, SOURCE_NOT_WRITTEN, label=TERM_SOURCE, quiet=True))
    return _row(called, *passages)


class View(QObject):
    """What the view's QML is handed: a figure and its account, all as
    text."""

    toldChanged = Signal()

    def __init__(self, parent=None, catalogue=None):
        """Explains no figure until one is told.

        Args:
            parent: The object that owns this one.
            catalogue: What the engine's catalogue job hands over, which is
                needed before a figure can be told.
        """
        super().__init__(parent)
        self._catalogue = catalogue
        self._forget()

    def _forget(self) -> None:
        self._metric = None
        self._about = []
        self._figure = ""
        self._figure_words = ""
        self._outcome_rows = []
        self._parts = []
        self._terms = []

    @Slot()
    def forget(self) -> None:
        """Explains no figure, until another is told."""
        self._forget()
        self.toldChanged.emit()

    @Slot(str, object, str, str)
    def tell(self, metric: str, outcome: dict | None = None, year: str = "",
             company: str = "") -> None:
        """Shows the account of a figure.

        Args:
            metric: The metric's name, as the catalogue has it.
            outcome: What the engine gave for it at a year, as a company is
                handed over with it. Without it the words stand alone.
            year: The day that year closes on, as handed.
            company: The company's name, as handed.
        """
        self._forget()
        catalogue = self._catalogue
        entry = _named(catalogue["metrics"], metric)
        self._metric = entry
        sentences = []
        if outcome is not None:
            self._about = [
                _row(label, _passage(said))
                for label, said in ((COMPANY, company),
                                    (view_company.CLOSES, year)) if said]
            if outcome["state"] == "value":
                figure = outcome["figure"]
                form = ROUNDED if figure["states_another_number"] else SAME
                self._figure = figure["written"]
                self._figure_words = (
                    form.format(shorter=figure["shorter"])
                    + " " + CAN_BE_COPIED)
                sentences = [note["said"] for note in outcome["notes"]]
                self._outcome_rows = [
                    _row("" if at else NOTED,
                         _told(said, view_list.NOTE_NOT_WRITTEN))
                    for at, said in enumerate(sentences)]
            else:
                self._outcome_rows, sentences = _reasons(outcome, catalogue)
        self._parts = [
            *(_row(label, _told(entry[part], NOT_WRITTEN))
              for part, label in PARTS.items()),
            _row(FORM, _passage(entry["meaning"]))]
        named = list(entry["terms_named"])
        for sentence in sentences:
            named += [term for term in sentence.get("terms_named", [])
                      if term not in named]
        self._terms = [_term(term, catalogue) for term in named]
        self.toldChanged.emit()

    @Property(str, constant=True)
    def name(self) -> str:
        """Which view this is."""
        return NAME

    @Property(str, constant=True)
    def says(self) -> str:
        """That no figure was told."""
        return SAYS

    @Property(bool, constant=True)
    def explains(self) -> bool:
        """Whether a figure can be told."""
        return self._catalogue is not None

    @Property(bool, notify=toldChanged)
    def told(self) -> bool:
        """Whether there is a figure to explain."""
        return self._metric is not None

    @Property(str, notify=toldChanged)
    def title(self) -> str:
        """The name a person reads of the figure, or the view's own."""
        if self._metric is None:
            return NAME
        return _plain_name(self._metric["name"], self._metric["plain_name"])

    @Property(bool, notify=toldChanged)
    def titleHeld(self) -> bool:
        """Whether the title is a name, and no words for the want of one."""
        return self._metric is None or _is_whole(self._metric["plain_name"])

    @Property("QVariantList", notify=toldChanged)
    def about(self) -> list:
        """Whose figure it is and of which year, each a row."""
        return self._about

    @Property(str, constant=True)
    def figureLabel(self) -> str:
        """What stands beside the figure."""
        return FIGURE

    @Property(str, notify=toldChanged)
    def figure(self) -> str:
        """The figure as written, or an empty text where there is none."""
        return self._figure

    @Property(str, notify=toldChanged)
    def figureWords(self) -> str:
        """Whether the form shown elsewhere states another number."""
        return self._figure_words

    @Property("QVariantList", notify=toldChanged)
    def outcomeRows(self) -> list:
        """Why there is no figure, or what is noted of it, each a row."""
        return self._outcome_rows

    @Property("QVariantList", notify=toldChanged)
    def parts(self) -> list:
        """The parts of the entry, each a row."""
        return self._parts

    @Property(str, constant=True)
    def termsHeading(self) -> str:
        """What stands over the terms."""
        return TERMS

    @Property("QVariantList", notify=toldChanged)
    def terms(self) -> list:
        """Each term named, a row with its explanation."""
        return self._terms

    @Property(str, constant=True)
    def quotedFromWords(self) -> str:
        """What stands over the places passages were quoted from."""
        return QUOTED_FROM
