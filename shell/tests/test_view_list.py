"""The ranked list, over invented companies and with no engine.

Every company, name, ticker, CIK, figure and sentence below is invented. The
lists are records of the shape the engine hands over, written here by hand, so
that a row, a note, an absence or the longest form can stand in one whatever
the engine's own words are today. What asks for a list is a stand-in that ends
when a test says so.
"""

import unittest

from PySide6.QtCore import (
    QCoreApplication,
    QElapsedTimer,
    QEvent,
    QObject,
    QPoint,
    QPointF,
    Qt,
    QTimer,
    qInstallMessageHandler,
)
from PySide6.QtGui import (
    QGuiApplication,
    QKeyEvent,
    QKeySequence,
    QMouseEvent,
    QWheelEvent,
)
from PySide6.QtQml import QQmlExpression, qmlContext
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import view_list, window

_SETTLE_MS = 200
_LOOK_EVERY_MS = 10
_GIVE_UP_AFTER_MS = 10_000
# How many turns of the loop a list of rows of many heights is given to come
# to its end: each turn it learns the heights it had guessed.
_TURNS_TO_THE_END = 10
# How many times a list is scrolled under a still pointer, a row at a time.
_SCROLLS = 60
# How long after a key other rows come, in milliseconds: from at once to past
# the time in which a list would make rows ahead of sight.
_SOON_AFTER_A_KEY = range(0, 50, 2)

# How far a background may be from standing with one room on every side.
_A_PIXEL = 1

# Qt sets a thing that is centred on a whole pixel.
_HALF_A_PIXEL = 0.5

# The corpus's size: the companies scored and those listed apart.
_SCORED = 3158
_APART = 1870

# The names of the six views, as Tab leads through them after the two presses
# of the frame's own.
_NAMES = ("toList", "toCompany", "toAccount", "toMadeUnder", "toUpdate",
          "toShortlist")
# More than there are things for Tab to lead to over any list here.
_STOPS_AT_MOST = 20

# The keys for the two ends of a document differ by system: with no screen they
# are Home and End with Control, and on a Mac those two alone, or an arrow with
# Command. So the tests ask Qt for them, and send Home and End alone as well.
_ALONE = Qt.KeyboardModifier.NoModifier
_ARROWS = (Qt.Key.Key_Down, Qt.Key.Key_Up)


def _given(standard, *named):
    """The keys the system gives for a thing, and those named besides."""
    given = [(keys[0].key(), keys[0].keyboardModifiers())
             for keys in QKeySequence.keyBindings(standard)]
    return tuple(dict.fromkeys(
        [*given, *((key, _ALONE) for key in named)]))


# What a Mac gives for each thing the list takes such keys for, as Qt writes
# it: Ctrl is its Command, and Meta its Control.
_ON_A_MAC = {
    "toFirst": ("Ctrl+Up", "Home"),
    "toLast": ("Ctrl+Down", "End"),
    "pageDown": ("PgDown", "Meta+PgDown", "Meta+Down", "Meta+V",
                 "Alt+PgDown"),
    "pageUp": ("PgUp", "Meta+PgUp", "Meta+Up", "Alt+PgUp"),
}

_NOTICE = "Invented: every company, name and figure here was made up."

_UNWRITTEN = {"state": "not_yet_written"}
_NONE = {"state": "none"}
_HELD = Qt.MouseButton.LeftButton
_FREE = Qt.MouseButton.NoButton

# As long as the engine writes one: thirty-four digits before the point, and a
# fraction far below one, each below zero.
_LONGEST_FORMS = (
    "-1,234,567,890,123,456,789,012,345,678,901,234",
    "-0.0000000000000000000000000000000123",
)

_METRICS = (
    ("first_measure", "First invented measure"),
    ("second_measure", "Second invented measure"),
    ("third_measure", "Third invented measure"),
)
# Titles as short and as long as any, where the first column and the last each
# has both.
_SHORT = "Q"
_LONG = ("An invented measure whose title is long enough to run to three lines "
         "over the widest of the columns here and is read to its last word")
_OF_MANY_LENGTHS = tuple(
    tuple((name, plain) for (name, _), plain in zip(_METRICS, titles))
    for titles in ((_SHORT, _LONG, "An invented measure on two lines"),
                   (_LONG, "Invented measure", _SHORT),
                   (_SHORT, _SHORT, _LONG)))
_REASONS = {
    "lacking": (),
    "unpriced": ("never", "elsewhere"),
}

# How far a colour as drawn may be from the one worked out, in each part, and
# how far past a round corner, in pixels, the drawing softens its edge.
_A_STEP_OF_COLOUR = 2
_PAST_A_CORNER = 2.5


def _written(*words):
    """A sentence, a None among its words being a place left unfilled."""
    return {"state": "written", "runs": [
        {"kind": "place", "place": "date"} if text is None
        else {"kind": "said", "words": text} for text in words]}


def _told(name, said, account=_NONE, shapes=()):
    return {"name": name, "carries": [], "said": said, "account": account,
            "shapes": list(shapes)}


def _catalogue(written=True, metrics=_METRICS):
    """What a catalogue holds that the list reads, with every sentence
    written or with none."""
    def sentence(*words):
        return _written(*words) if written else _UNWRITTEN

    return {
        "metrics": [{"name": name, "plain_name": sentence(plain)}
                    for name, plain in metrics],
        "reasons": [
            _told(name, sentence(f"An invented {name} reason of ", None, "."),
                  sentence(f"An invented account of {name}."),
                  [_told(shape, sentence(f"An invented {shape} shape."))
                   for shape in shapes])
            for name, shapes in _REASONS.items()],
        "notes": [_told(
            "stated_otherwise", sentence("An invented note."), _NONE,
            [_told("other_sign", sentence("Invented: the other is a loss.")),
             _told("other_size", sentence("Invented: the other is larger."))],
        )],
        "ranking": {"score": {"plain_name": sentence("Invented score")}},
        "shown": {"digits": 3,
                  "rounded": sentence("Invented words on rounding.")},
    }


def _figure(shorter, rounded=False):
    return {"written": "invented", "shorter": shorter,
            "states_another_number": rounded}


def _company(at, named=True):
    held = {
        "name": {"state": "held", "text": f"Invented Company {at}"},
        "ticker": {"state": "held", "text": f"INV-{at}"},
    } if named else {"name": {"state": "not_held"},
                     "ticker": {"state": "not_held"}}
    return {"cik": f"9{at:09}", **held}


def _company_apart(at):
    return {**_company(at), "read": {"state": "not_read"}, "reasons": [
        {"kind": "no_year", "passed_over": [],
         "said": _written("Invented: no year ended.")}]}


def _placed(metric, figure, notes=()):
    return {"metric": metric, "figure": figure, "share": _figure("0.5"),
            "notes": [{"note": note, "said": said} for note, said in notes]}


def _scored(at, place, score, *figures, named=True, notes=()):
    return {
        "place": place, "company": _company(at, named), "score": score,
        "criteria": [
            _placed(name, figure, notes if name == _METRICS[0][0] else ())
            for (name, _), figure in zip(_METRICS, figures)]}


def _struck(metric, said, struck):
    return {"kind": "struck", "metric": metric, "said": said,
            "struck": struck}


def _request(*metrics):
    return {
        "as_of": "2001-12-17",
        "premises": {"method_version": 1, "settings": [
            {"name": "an_invented_setting", "value": "5"}]},
        "screen": [{"kind": "within", "metric": "first_measure",
                    "lower": {"figure": "0", "inclusive": True}}],
        "ranking": {
            "criteria": [
                {"metric": metric, "better": better, "weight": weight}
                for metric, better, weight in (
                    ("first_measure", "higher", "2"),
                    ("second_measure", "lower", "0.5"),
                    ("third_measure", "higher", "1"))
                if metric in metrics or not metrics],
            "valuation_date": "2001-12-01"}}


def _listed(order, apart=(), screened_out=(), request=None, scored=None):
    count = len(order["companies"]) if "companies" in order else 1
    return {
        "state": "done", "digits": 3, "order": order, "apart": list(apart),
        "screened_out": list(screened_out),
        "made": {"request": request or _request(), "ranking_version": 1,
                 "scored": count if scored is None else scored,
                 "written": []}}


_NOTES = (
    ("stated_otherwise", _written("An invented note.")),
    ("stated_otherwise.other_sign",
     _written("Invented: the other is a loss.")),
    ("stated_otherwise.other_size",
     _written("Invented: the other is larger.")))

_ABSENT_APART = {**_company(31), "read": {"state": "not_read"}, "reasons": [
    _struck("second_measure", _written("Invented: no second measure."), {
        "kind": "absent", "reasons": [
            {"reason": "lacking", "said": _written("Of ", None, ".")},
            {"reason": "unpriced.never", "said": _UNWRITTEN}]}),
    _struck("third_measure", _UNWRITTEN, {"kind": "not_held"})]}


def _small():
    """A list that holds each kind of row. Its places, scores and figures are
    in no order of their own, so that an order made here would show."""
    return _listed(
        {"kind": "scored", "companies": [
            _scored(7, 4, _figure("0.622", True), _figure("8.41%"),
                    _figure("0.433", True), _figure("1.52", True)),
            _scored(2, 1, _figure("0.9"), _figure(_LONGEST_FORMS[0], True),
                    _figure(_LONGEST_FORMS[1], True), _figure("0"),
                    notes=_NOTES),
            _scored(9, 4, _figure("0.000184", True), _figure("-3.10%"),
                    _figure("12,345", True), _figure("5"), named=False),
            _scored(5, 3158, _figure("0.1"), _figure("7"), _figure("6"),
                    _figure("-2"), notes=_NOTES[:2]),
        ]},
        apart=[
            _ABSENT_APART,
            {**_company(30, named=False), "read": {"state": "not_read"},
             "reasons": [{"kind": "no_year", "passed_over": [],
                          "said": _written("Invented: no year ended.")}]},
        ],
        screened_out=[
            {"company": _company(41), "failed": {
                "kind": "within", "metric": "first_measure",
                "lower": {"figure": "0.05", "inclusive": True},
                "upper": {"figure": "9", "inclusive": False}}},
            {"company": _company(40), "failed": {
                "kind": "absent", "metric": "second_measure",
                "reason": "lacking"}},
            {"company": _company(42), "failed": {
                "kind": "not_held", "metric": "third_measure"}},
        ])


def _at_the_corpus_s_size():
    """A list as long as the corpus, its figures going round a few forms."""
    forms = ("8.41%", "0.433", "-1.52", "12,345", "0.0000312", "0")
    ring = [_figure(form, at % 2 == 0) for at, form in enumerate(forms)]
    scored = [
        _scored(at, at, ring[at % 5], ring[at % 6], ring[at % 4], ring[at % 3],
                notes=_NOTES if at % 400 == 0 else ())
        for at in range(1, _SCORED + 1)]
    whys = (_ABSENT_APART["reasons"], _ABSENT_APART["reasons"][1:],
            [{"kind": "no_year", "passed_over": [],
              "said": _written("Invented: no year ended.")}])
    apart = [
        {**_company(at), "read": {"state": "not_read"},
         "reasons": whys[at % 3]}
        for at in range(_SCORED + 1, _SCORED + _APART + 1)]
    return _listed({"kind": "scored", "companies": scored}, apart)


def _only():
    """A list of a single company, as it is where nothing is ranked."""
    company = _small()["order"]["companies"][1]
    return _listed({
        "kind": "only", "company": company["company"],
        "figures": [{name: held for name, held in placed.items()
                     if name != "share"} for placed in company["criteria"]]})


def _with_high_rows(reasons):
    """A list whose every fourth row has as many reasons as said, and so is
    higher than the others, the first and the last among them."""
    apart = [_company_apart(at) for at in range(17)]
    for company in apart[::4]:
        company["reasons"] = company["reasons"] * reasons
    return _listed({"kind": "scored", "companies": []}, apart=apart)


class _Job:
    """A stand-in for a job of the engine's: it ends when a test says."""

    def __init__(self):
        self.ended = None
        self.taken = 0

    def is_finished(self):
        return self.ended is not None

    def take(self):
        if self.ended is None:
            raise RuntimeError("the job is still running")
        self.taken += 1
        return self.ended


class _Engine:
    """Keeps each request it is asked for a list with, and the job of it."""

    def __init__(self):
        self.asked = []
        self.jobs = []

    def ask(self, request):
        self.asked.append(request)
        self.jobs.append(_Job())
        return self.jobs[-1]


def _under(item):
    yield item
    for child in item.childItems():
        yield from _under(child)


def _named(item, name):
    """Each thing in sight under an item that has the name."""
    return [found for found in _under(item)
            if found.objectName() == name and found.isVisible()]


def _texts(item):
    return [found for found in _under(item)
            if found.inherits("QQuickText") and found.isVisible()]


def _says(item, name):
    return [found.property("text") for found in _named(item, name)]


def _asked(item, question):
    answer, undefined = QQmlExpression(
        qmlContext(item), item, question).evaluate()
    return None if undefined else answer


def _pointer(view, kind, at, held):
    button = _FREE if kind == QEvent.Type.MouseMove else _HELD
    QCoreApplication.sendEvent(view, QMouseEvent(
        kind, at, QPointF(view.mapToGlobal(at.toPoint())), button, held,
        Qt.KeyboardModifier.NoModifier))


def _press(view, item):
    """Presses and lets go in the middle of an item, as a pointer does."""
    _press_at(view, item.mapToScene(item.boundingRect().center()))


def _press_at(view, at):
    _pointer(view, QEvent.Type.MouseButtonPress, at, _HELD)
    _pointer(view, QEvent.Type.MouseButtonRelease, at, _FREE)


def _rest(view, at):
    """Moves a pointer to rest in the middle of an item, or at a point."""
    if isinstance(at, QQuickItem):
        at = at.mapToScene(at.boundingRect().center())
    QCoreApplication.sendEvent(view, QMouseEvent(
        QEvent.Type.MouseMove, at, QPointF(view.mapToGlobal(at.toPoint())),
        Qt.MouseButton.NoButton, Qt.MouseButton.NoButton,
        Qt.KeyboardModifier.NoModifier))


def _leave(view):
    """Moves the pointer to a corner where nothing stands."""
    _rest(view, QPointF(1, 1))


def _shapes(item):
    """Each filled or outlined shape in sight under an item."""
    return [found for found in _under(item)
            if found.inherits("QQuickRectangle") and found.isVisible()
            and found.opacity() > 0]


def _nearer(colour, one, other):
    """Whether a colour is nearer to one colour than to another."""
    def off(to):
        return sum(abs(part - its) for part, its in zip(
            colour.getRgb(), to.getRgb()))
    return off(one) < off(other)


def _signs(item):
    """Where each sign of a resting pointer in sight under an item stands."""
    return [found.mapRectToScene(found.boundingRect())
            for found in _under(item)
            if found.objectName() == "answer" and found.isVisible()
            and found.childItems()]


def _drawn(was, now, near):
    """The edges of what one picture shows and another does not, near a place:
    the left, the top, the right and the bottom."""
    near = near.toAlignedRect().intersected(now.rect())
    other = [(x, y) for x in range(near.left(), near.right() + 1)
             for y in range(near.top(), near.bottom() + 1)
             if was.pixel(x, y) != now.pixel(x, y)]
    across, down = zip(*other)
    return min(across), min(down), max(across) + 1, max(down) + 1


def _key(view, kind, key, text="", repeats=False, modifiers=_ALONE):
    QCoreApplication.sendEvent(view, QKeyEvent(
        kind, key, modifiers, text, repeats))


def _strike(view, key, text="", modifiers=_ALONE):
    for kind in (QEvent.Type.KeyPress, QEvent.Type.KeyRelease):
        _key(view, kind, key, text, modifiers=modifiers)


def _underlined(item):
    """The words of each text in sight under an item that is underlined, and so
    of what the keyboard is on."""
    return [text.property("text") for text in _under(item)
            if text.isVisible() and text.property("text")
            and text.property("font").underline()]


class ModelTest(unittest.TestCase):
    """The rows the model makes, held whole and with nothing drawn."""

    maxDiff = None

    def lines(self, view):
        rows = view.rows
        (role,) = rows.roleNames()
        return [rows.data(rows.index(at), role)
                for at in range(rows.rowCount())]

    def test_every_row_at_the_corpus_s_size_is_as_handed_and_in_order(self):
        listed = _at_the_corpus_s_size()
        view = view_list.View(catalogue=_catalogue())
        view.show(listed)

        lines = self.lines(view)

        companies = [line for line in lines if not line["heading"]]
        self.assertEqual(len(companies), 5028)
        self.assertEqual(len(companies), _SCORED + _APART)
        handed = listed["order"]["companies"]
        self.assertEqual(
            [(line["place"], line["cik"], line["name"], line["ticker"],
              [cell["text"] for cell in line["figures"]],
              [cell["rounded"] for cell in line["figures"]])
             for line in companies[:_SCORED]],
            [(str(row["place"]), row["company"]["cik"],
              row["company"]["name"]["text"],
              row["company"]["ticker"]["text"],
              [figure["shorter"] for figure in (
                  row["score"],
                  *(placed["figure"] for placed in row["criteria"]))],
              [figure["states_another_number"] for figure in (
                  row["score"],
                  *(placed["figure"] for placed in row["criteria"]))])
             for row in handed])
        self.assertEqual(
            [line["cik"] for line in companies[_SCORED:]],
            [row["cik"] for row in listed["apart"]])
        # Words in every absent cell, and none of them a stand-in for one.
        for line in companies[_SCORED:]:
            self.assertTrue(line["because"])
            for said in line["because"]:
                self.assertIn(" ", said.strip())
            self.assertEqual((line["place"], line["figures"]), ("", []))

    def test_every_figure_is_held_as_text(self):
        view = view_list.View(catalogue=_catalogue())
        view.show(_small())

        for line in self.lines(view):
            self.assertIs(type(line["place"]), str)
            for cell in line["figures"]:
                self.assertIs(type(cell["text"]), str)

    def test_a_typed_word_hides_rows_and_moves_none(self):
        view = view_list.View(catalogue=_catalogue())
        listed = _at_the_corpus_s_size()
        view.show(listed)
        every = self.lines(view)
        says = view.says

        for typed, field in (("company 311", "name"), ("InV-31", "ticker"),
                             ("9000003", "cik")):
            with self.subTest(typed=typed):
                view.narrow(typed)
                self.assertEqual(
                    self.lines(view),
                    [line for line in every if line["heading"]
                     or typed.lower() in line[field].lower()])
                self.assertGreater(len(self.lines(view)), 2)
                self.assertLess(len(self.lines(view)), len(every))
        # A figure, a place and a reason are not looked in.
        for typed in ("8.41%", "0.433", "no year ended"):
            view.narrow(typed)
            self.assertEqual(
                [line["heading"] for line in self.lines(view)],
                [view_list.APART])
        # No count is made of what is left.
        self.assertEqual(view.says, says)
        self.assertFalse(any(c.isdigit() for c in view.narrowedSays))
        view.narrow("")
        self.assertEqual(self.lines(view), every)
        self.assertEqual(view.narrowedSays, "")

    def test_a_company_with_no_name_is_found_by_its_cik_alone(self):
        view = view_list.View(catalogue=_catalogue())
        view.show(_small())

        view.narrow("9000000009")
        self.assertEqual(
            [line["cik"] for line in self.lines(view) if line["cik"]],
            ["9000000009"])
        # The view's own words for a name not held are no name.
        view.narrow("no name")
        self.assertEqual(
            [line["cik"] for line in self.lines(view) if line["cik"]], [])

    def test_only_the_engine_s_count_is_said(self):
        listed = _small()
        listed["made"]["scored"] = 8765
        view = view_list.View(catalogue=_catalogue())
        view.show(listed)

        self.assertIn("8765", view.says)

    def test_the_words_of_an_absence_are_the_first_that_can_be_whole(self):
        whole = "An invented sentence handed whole."
        for name, said, wanted in (
                ("lacking", _written(whole), whole),
                ("lacking", _written("On ", None, "."),
                 "An invented account of lacking."),
                ("unpriced.never", _UNWRITTEN,
                 "An invented account of unpriced."),
                ("in_no_catalogue", _UNWRITTEN,
                 view_list.REASON_NOT_WRITTEN)):
            with self.subTest(name=name, said=said):
                view = view_list.View(catalogue=_catalogue())
                view.show(_listed(
                    {"kind": "scored", "companies": []}, apart=[
                        {**_company(1), "read": {"state": "not_read"},
                         "reasons": [_struck("first_measure", _UNWRITTEN, {
                             "kind": "absent", "reasons": [
                                 {"reason": name, "said": said}]})]}]))
                self.assertEqual(self.lines(view)[-1]["because"][-1], wanted)

    def test_a_note_not_written_is_said_in_the_view_s_own_words(self):
        view = view_list.View(catalogue=_catalogue(written=False))
        view.show(_listed({"kind": "scored", "companies": [_scored(
            1, 1, *[_figure("1")] * 4,
            notes=[(name, _UNWRITTEN) for name, _ in _NOTES])]}))

        (line,) = self.lines(view)
        self.assertEqual(
            [(note["otherSign"], note["otherSize"]) for note in line["notes"]],
            [(True, False), (False, True)])
        for note in line["notes"]:
            self.assertTrue(note["says"].endswith(view_list.NOTE_NOT_WRITTEN))

    def test_the_year_read_is_handed_on_with_the_row_where_one_was(self):
        year = {"shape": "duration", "start": "2001-01-01",
                "end": "2001-12-31"}
        read = {**_company(1), "year": year}
        apart = {**_company(2), "reasons": [],
                 "read": {"state": "read", "year": year}}
        unread = {**_company(3), "reasons": [], "read": {"state": "not_read"}}
        for order in ({"kind": "passing", "companies": [read]},
                      {"kind": "only", "company": read, "figures": []}):
            view = view_list.View(catalogue=_catalogue())
            handed = []
            view.handedOn.connect(handed.append)
            view.show(_listed(order, apart=[apart, unread]))
            for company in (read, apart, unread):
                view.pick(company["cik"], "")
            self.assertEqual(handed, [
                {"company": read, "year": year},
                {"company": apart, "year": year}, {"company": unread}])

    def test_a_condition_says_each_bound_as_it_was_typed(self):
        name = "First invented measure"
        typed = {"figure": "00.50", "inclusive": True}
        short = {"figure": "7", "inclusive": False}
        for failed, wanted in (
                ({"kind": "within", "lower": typed},
                 f"{name} had to be at or above 00.50."),
                ({"kind": "within", "lower": short},
                 f"{name} had to be above 7."),
                ({"kind": "within", "upper": typed},
                 f"{name} had to be at or below 00.50."),
                ({"kind": "within", "lower": typed, "upper": short},
                 f"{name} had to be at or above 00.50 and below 7."),
                ({"kind": "within"}, f"{name} had to have a figure."),
                ({"kind": "absent"}, f"{name} had to be absent."),
                ({"kind": "not_held"},
                 f"{name} had to be a figure the tool has not worked out.")):
            with self.subTest(wanted=wanted):
                view = view_list.View(catalogue=_catalogue())
                view.show(_listed(
                    {"kind": "scored", "companies": []}, screened_out=[
                        {"company": _company(1),
                         "failed": {"metric": "first_measure", **failed}}]))
                self.assertEqual(self.lines(view)[-1]["because"], [wanted])


class ListTest(unittest.TestCase):
    """The view, drawn with no screen, in the light mode."""

    maxDiff = None

    MODE = Qt.ColorScheme.Light

    @classmethod
    def setUpClass(cls):
        cls.messages = []
        qInstallMessageHandler(
            lambda kind, context, text: cls.messages.append(
                (context.category or "", text)))
        QQuickWindow.setSceneGraphBackend("software")
        cls.app = QGuiApplication.instance() or QGuiApplication(
            ["vfi-shell-test", "-platform", "offscreen"])
        # Qt ends the process where it is asked for these with no application.
        standard = QKeySequence.StandardKey
        cls.TO_FIRST = _given(
            standard.MoveToStartOfDocument, Qt.Key.Key_Home)
        cls.TO_LAST = _given(standard.MoveToEndOfDocument, Qt.Key.Key_End)
        cls.PAGE_DOWN = _given(standard.MoveToNextPage)
        cls.PAGE_UP = _given(standard.MoveToPreviousPage)
        cls.FAR = (*cls.TO_FIRST, *cls.TO_LAST, *cls.PAGE_DOWN, *cls.PAGE_UP)

    @classmethod
    def tearDownClass(cls):
        qInstallMessageHandler(None)

    def setUp(self):
        self.messages.clear()
        self.open()

    def open(self, listed=None, written=True, tall=True, metrics=_METRICS):
        """Opens the window over a list, with a stand-in for the engine."""
        self.engine = _Engine()
        self.model = view_list.View(
            catalogue=_catalogue(written, metrics), ask=self.engine.ask,
            notice=_NOTICE)
        self.view = window.load(self.model)
        errors = [error.toString() for error in self.view.errors()]
        self.assertEqual(errors, [], "\n".join(errors))
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        self.look = self.view.rootObject().findChild(QObject, "look")
        self.assertTrue(self.look.setProperty("mode", self.MODE.value))
        # As tall as it takes to hold every row of the small list at once.
        if tall:
            self.view.resize(self.view.width(), 2 * self.view.height())
        self.ranked = self.found("viewList")
        self.rows = self.found("rows")
        self.model.show(_small() if listed is None else listed)
        self.view.show()
        self.settle()

    def settle(self):
        """Turns the event loop, then draws: a view lays out as it draws."""
        ends = QTimer()
        ends.setSingleShot(True)
        ends.setInterval(_SETTLE_MS)
        ends.timeout.connect(self.app.quit)
        ends.start()
        self.app.exec()
        ends.stop()
        self.assertFalse(self.view.grabWindow().isNull())

    def turn_until(self, holds, what):
        looks = QTimer()
        looks.setInterval(_LOOK_EVERY_MS)
        looks.timeout.connect(lambda: holds() and self.app.quit())
        gives_up = QTimer()
        gives_up.setSingleShot(True)
        gives_up.setInterval(_GIVE_UP_AFTER_MS)
        gives_up.timeout.connect(self.app.quit)
        looks.start()
        gives_up.start()
        self.app.exec()
        looks.stop()
        gives_up.stop()
        self.assertTrue(holds(), what)
        self.assertFalse(self.view.grabWindow().isNull())

    def found(self, name):
        item = self.view.rootObject().findChild(QQuickItem, name)
        self.assertIsNotNone(item, name)
        return item

    def said_by_the_qml(self):
        return [text for category, text in self.messages
                if not category.startswith("qt.")]

    def rows_shown(self):
        """The rows laid out and in sight, from the first."""
        shown = _named(self.rows, "row")
        return sorted(shown, key=lambda row: row.y())

    def companies_shown(self):
        return [row for row in self.rows_shown() if _named(row, "company")]

    def across(self, item):
        """Where an item begins and ends, across the window."""
        at = item.mapRectToScene(item.boundingRect())
        return at.left(), at.right()

    def end(self, ended):
        """Ends the job asked for last, and waits for the view to take it."""
        job = self.engine.jobs[-1]
        job.ended = ended
        self.turn_until(lambda: job.taken, "the view never took the job")
        self.settle()

    def test_each_row_shows_what_it_was_handed_in_the_order_handed(self):
        listed = _small()
        rows = self.companies_shown()
        scored = listed["order"]["companies"]
        beside = listed["apart"] + [
            out["company"] for out in listed["screened_out"]]

        self.assertEqual(len(rows), len(scored) + len(beside))
        for row, handed in zip(rows, scored):
            self.assertEqual(_says(row, "place"), [str(handed["place"])])
            self.assertEqual(
                _says(row, "figure"),
                [handed["score"]["shorter"],
                 *(placed["figure"]["shorter"]
                   for placed in handed["criteria"])])
        for row, company in zip(rows, [
                *(handed["company"] for handed in scored), *beside]):
            if company["name"]["state"] == "held":
                self.assertEqual(
                    _says(row, "company"), [company["name"]["text"]])
                self.assertEqual(
                    _says(row, "ticker"), [company["ticker"]["text"]])
        self.assertEqual(
            _says(self.rows, "heading"),
            [view_list.APART, view_list.SCREENED_OUT])
        self.assertIn(_NOTICE, _says(self.ranked, "notice"))
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_column_is_headed_from_the_catalogue(self):
        self.assertEqual(
            _says(self.ranked, "title"),
            ["Place", "Invented score", *(plain for _, plain in _METRICS)])
        self.assertEqual(_says(self.ranked, "nameTitle"), ["Company"])
        self.assertEqual(_says(self.ranked, "tickerTitle"), ["Ticker"])

    def test_the_figures_of_a_column_and_its_title_end_at_one_edge(self):
        titles = _named(self.ranked, "title")
        edges = [self.across(title)[1] for title in titles]

        self.assertEqual(edges, sorted(set(edges)))
        for title in titles:
            self.assertIs(_asked(
                title, "horizontalAlignment === Text.AlignRight"), True)
        for row in self.companies_shown()[:4]:
            figures = _named(row, "place") + _named(row, "figure")
            self.assertEqual(len(figures), len(edges))
            for figure, edge in zip(figures, edges):
                self.assertAlmostEqual(
                    figure.width(), figure.property("contentWidth"))
                self.assertAlmostEqual(
                    self.across(figure)[1], edge, msg=figure.property("text"))
        (name,) = _named(self.ranked, "nameTitle")
        (ticker,) = _named(self.ranked, "tickerTitle")
        for row in self.companies_shown():
            for text, title in ((_named(row, "company")[0], name),
                                (_named(row, "ticker")[0], ticker)):
                self.assertAlmostEqual(
                    self.across(text)[0], self.across(title)[0])

    def test_the_longest_form_stands_whole_in_its_cell(self):
        shown = _says(self.rows, "figure")
        for form in _LONGEST_FORMS:
            self.assertIn(form, shown)
        for row in self.companies_shown():
            # What stands before a column's figure never reaches into it.
            reached = 0
            for cell in _named(row, "cell"):
                (figure,) = _named(cell, "figure")
                shows = figure.property("text")
                self.assertIs(figure.property("truncated"), False, shows)
                self.assertEqual(figure.property("lineCount"), 1, shows)
                begins, ends = self.across(figure)
                of_the_cell = self.across(cell)
                self.assertGreaterEqual(begins, of_the_cell[0], shows)
                for sign in _named(cell, "sign"):
                    self.assertGreaterEqual(self.across(sign)[0], ends, shows)
                    ends = self.across(sign)[1]
                self.assertLessEqual(
                    ends, of_the_cell[1] + _HALF_A_PIXEL, shows)
                self.assertGreater(begins, reached, shows)
                reached = ends
        # The columns are wider than the view, which is led sideways.
        self.assertGreater(
            self.rows.property("contentWidth"), self.rows.width())

    def test_no_text_of_a_number_can_be_cut_and_every_text_is_plain(self):
        for text in _under(self.ranked):
            if not text.inherits("QQuickText"):
                continue
            shows = text.property("text")
            self.assertIs(
                _asked(text, "textFormat === Text.PlainText"), True, shows)
            self.assertIs(
                _asked(text, "elide === Text.ElideNone && !clip"), True,
                shows)
            self.assertIs(text.property("truncated"), False, shows)
            if text.objectName() in ("figure", "place", "sign"):
                self.assertIs(
                    _asked(text, "wrapMode === Text.NoWrap"), True, shows)

    def test_no_two_texts_of_a_row_meet(self):
        for row in self.rows_shown():
            placed = [
                (text.property("text"),
                 text.mapRectToScene(text.boundingRect()).adjusted(
                     _HALF_A_PIXEL, _HALF_A_PIXEL,
                     -_HALF_A_PIXEL, -_HALF_A_PIXEL))
                for text in _texts(row)]
            whole = row.mapRectToScene(row.boundingRect())
            for at, (shows, room) in enumerate(placed):
                self.assertTrue(whole.contains(room), shows)
                for other, its_room in placed[at + 1:]:
                    self.assertFalse(
                        room.intersects(its_room), (shows, other))

    def test_a_form_that_is_rounded_and_a_noted_figure_carry_their_signs(self):
        rounded, sign, size = (self.look.property(name) for name in (
            "signRounded", "signOtherSign", "signOtherSize"))
        rows = self.companies_shown()

        self.assertEqual(len({rounded, sign, size}), 3)
        self.assertEqual(
            [_says(cell, "sign") for cell in _named(rows[0], "cell")],
            [[rounded], [], [rounded], [rounded]])
        self.assertEqual(
            [_says(cell, "sign") for cell in _named(rows[1], "cell")],
            [[], [rounded, sign, size], [rounded], []])
        self.assertEqual(
            [_says(cell, "sign") for cell in _named(rows[3], "cell")],
            [[], [sign], [], []])

    def test_a_note_stands_under_its_row_and_says_whose_it_is(self):
        rows = self.companies_shown()
        named = "First invented measure: "
        sign, size = (self.look.property(name) for name in (
            "signOtherSign", "signOtherSize"))

        for row, wanted in (
                (rows[0], []),
                (rows[1], [
                    [sign, named + "Invented: the other is a loss."],
                    [size, named + "Invented: the other is larger."]]),
                (rows[3], [
                    [sign, named + "Invented: the other is a loss."]])):
            notes = _named(row, "note")
            self.assertEqual(
                [[text.property("text") for text in _texts(note)]
                 for note in notes], wanted)
            (cells,) = _named(row, "cells")
            (rule,) = _named(row, "rule")
            under = cells.y() + cells.height()
            for note in notes:
                self.assertAlmostEqual(note.y(), under)
                self.assertLess(note.height(), cells.height())
                under = note.y() + note.height()
            self.assertAlmostEqual(rule.y(), under)

    def test_an_absence_is_words_with_the_engine_s_written_and_without(self):
        for written in (True, False):
            with self.subTest(written=written):
                self.open(written=written)
                apart = self.companies_shown()[4:6]
                nameless = [self.companies_shown()[2], apart[1]]
                for row, cik in zip(nameless, ("9000000009", "9000000030")):
                    (name,) = _named(row, "company")
                    self.assertEqual(
                        name.property("text"),
                        view_list.NO_NAME.format(cik=cik))
                    self.assertTrue(name.property("font").italic())
                    self.assertEqual(
                        _says(row, "ticker"), [view_list.NO_TICKER])
                reasons = _says(apart[0], "because")
                self.assertEqual(reasons, [
                    "Invented: no second measure.",
                    *(["An invented account of lacking.",
                       "An invented account of unpriced.",
                       "Third invented measure: "
                       + view_list.REASON_NOT_WRITTEN] if written else
                      [view_list.REASON_NOT_WRITTEN,
                       view_list.REASON_NOT_WRITTEN,
                       view_list.NAME_NOT_WRITTEN.format(
                           name="third_measure")
                       + ": " + view_list.REASON_NOT_WRITTEN])])
                self.assertEqual(
                    _says(apart[1], "because"), ["Invented: no year ended."])
                for row in self.companies_shown():
                    for text in _texts(row):
                        self.assertTrue(text.property("text").strip())
                for row in self.companies_shown()[4:]:
                    self.assertTrue(_named(row, "because"))
                    self.assertEqual(_named(row, "figure"), [])

    def test_it_says_once_how_many_digits_it_shows_as_handed(self):
        for written in (True, False):
            listed = {**_small(), "digits": 7}
            self.open(listed, written=written)
            (digits,) = _named(self.ranked, "digits")
            sign, says = _texts(digits)
            self.assertEqual(
                sign.property("text"), self.look.property("signRounded"))
            self.assertIn("7 digits", says.property("text"))
            self.assertIs(
                "Invented words on rounding." in says.property("text"),
                written)
            self.assertEqual(sum(
                "digits" in text.property("text")
                for text in _texts(self.ranked)), 1)

    def test_each_voice_is_set_as_the_look_says(self):
        for name, voice, colour in (
                ("figure", "figure", "ink"), ("place", "figure", "ink"),
                ("because", "note", None), ("heading", "heading", "quietInk"),
                ("nameTitle", "label", "quietInk"), ("title", "label", None)):
            texts = _named(self.ranked, name)
            self.assertGreater(len(texts), 0, name)
            for text in texts:
                font = text.property("font")
                self.assertEqual(
                    (font.family(), font.pixelSize(), font.weight()),
                    tuple(self.look.property(voice + part)
                          for part in ("Family", "Size", "Weight")), name)
                if colour:
                    self.assertEqual(
                        text.property("color"), self.look.property(colour))

    def test_no_colour_depends_on_what_a_figure_is_worth(self):
        self.assertEqual(
            {figure.property("color").name()
             for figure in _named(self.rows, "figure")},
            {self.look.property("ink").name()})

    def test_a_word_typed_in_the_field_hides_rows_and_keeps_places(self):
        field = self.found("narrow")
        field.findChild(QQuickItem, "typed").forceActiveFocus()
        for letter in "inv-5":
            _strike(self.view, Qt.Key.Key_unknown, letter)
        self.settle()

        self.assertEqual(
            _says(self.rows, "company"), ["Invented Company 5"])
        self.assertEqual(_says(self.rows, "place"), ["3158"])
        self.assertEqual(
            _says(self.ranked, "narrowed"), [view_list.NARROWED])
        # A list that lands is narrowed by the same word.
        self.model.show(_small())
        self.settle()
        self.assertEqual(
            _says(self.rows, "company"), ["Invented Company 5"])
        self.assertEqual(self.said_by_the_qml(), [])

    def title(self, says):
        (title,) = [title for title in _named(self.ranked, "title")
                    if title.property("text") == says]
        return title

    def test_a_title_asks_for_the_request_with_that_criterion_alone(self):
        for metric, plain in _METRICS:
            with self.subTest(metric=metric):
                self.open()
                # A title past the edge is led into sight, as a person does.
                begins, ends = self.across(self.title(plain))
                self.rows.setProperty("contentX", max(
                    0, ends - self.across(self.rows)[1]))
                self.settle()
                _press(self.view, self.title(plain))
                self.assertEqual(self.engine.asked, [_request(metric)])
                (criterion,) = self.engine.asked[0]["ranking"]["criteria"]
                self.assertIn(
                    criterion, _small()["made"]["request"]["ranking"][
                        "criteria"])

    def test_no_other_title_asks_for_anything(self):
        for title in (self.title("Place"), self.title("Invented score"),
                      *_named(self.ranked, "nameTitle"),
                      *_named(self.ranked, "tickerTitle")):
            _press(self.view, title)
        self.assertEqual(self.engine.asked, [])

    def assert_round(self, shape, colour):
        """A shape has the look's round corners: each shows what is behind the
        shape, and between them it is drawn in its colour."""
        self.assertEqual(
            shape.property("radius"), self.look.property("roundness"))
        at = shape.mapRectToScene(shape.boundingRect()).toAlignedRect()
        image = self.view.grabWindow()
        ground = self.look.property("ground")
        for x in (at.left(), at.right()):
            for y in (at.top(), at.bottom()):
                self.assertTrue(_nearer(
                    image.pixelColor(x, y), ground, colour), (x, y))
        # An edge that falls between two pixels is seen in one of them.
        self.assertTrue(any(
            _nearer(image.pixelColor(at.center().x(), y), colour, ground)
            for y in (at.bottom(), at.bottom() - 1)))

    def assert_background(self, sign, was, before, within):
        """The one thing drawn for a pointer is a background in the look's
        tint with round corners: no line stands on its edge, each corner shows
        what is behind it, and no text is there to be cut."""
        now = self.view.grabWindow()
        (background,) = [shape for shape in _shapes(self.view.contentItem())
                         if shape not in before]
        tint = self.look.property("restedTint")
        alpha = self.look.property("restedAlpha")
        self.assertEqual(background.property("color"), tint)
        self.assertEqual(background.opacity(), alpha)
        radius = background.property("radius")
        self.assertGreater(radius, 0)
        shape = sign.toAlignedRect()
        # Where the ground alone was, the outermost line of it is the tint laid
        # over the ground, as all of it is, but for its corners.
        ground = self.look.property("ground")
        laid = 0
        keeps = int(radius) + 1
        # A side that falls between two pixels is read in from its soft edge.
        whole = shape.adjusted(*(
            step * (side != round(side)) for step, side in zip(
                (1, 1, -1, -1), sign.getCoords())))
        across = range(whole.left() + keeps, whole.right() - keeps)
        down = range(whole.top() + keeps, whole.bottom() - keeps)
        for x, y in (*((x, y) for x in across
                       for y in (whole.top(), whole.bottom())),
                     *((x, y) for y in down
                       for x in (whole.left(), whole.right()))):
            if (not within.contains(QPointF(x, y))
                    or not now.rect().contains(QPoint(x, y))
                    or was.pixelColor(x, y) != ground):
                continue
            laid += 1
            for part, under, over in zip(
                    now.pixelColor(x, y).getRgb(), ground.getRgb(),
                    tint.getRgb()):
                self.assertAlmostEqual(
                    part, over * alpha + under * (1 - alpha),
                    delta=_A_STEP_OF_COLOUR, msg=(x, y))
        self.assertGreater(laid, 0)
        cut = set()
        for x_from, x_step in ((shape.left(), 1), (shape.right(), -1)):
            for y_from, y_step in ((shape.top(), 1), (shape.bottom(), -1)):
                for along in range(int(radius)):
                    for up in range(int(radius)):
                        off = ((radius - along - 0.5) ** 2
                               + (radius - up - 0.5) ** 2) ** 0.5
                        at = QPoint(
                            x_from + along * x_step, y_from + up * y_step)
                        if (off > radius + _PAST_A_CORNER
                                and within.contains(QPointF(at))
                                and now.rect().contains(at)):
                            cut.add((x_from, y_from))
                            self.assertEqual(
                                now.pixelColor(at), ground, at)
        # A thing half out of sight shows the corners of the other half.
        self.assertGreaterEqual(len(cut), 2)

    def assert_round_track(self, track):
        """The bed and the handle of a track, whose handle stands at its
        beginning: the bed's end and the handle's are round alike."""
        (bed,), (thumb,) = _named(track, "bed"), _named(track, "thumb")
        rule = self.look.property("ruleInk")
        image = self.view.grabWindow()
        at = track.mapRectToScene(track.boundingRect()).toAlignedRect()
        for shape in (bed, thumb):
            self.assertEqual(
                shape.property("radius"), self.look.property("roundness"))
        for x in (at.left(), at.right()):
            for y in (at.top(), at.bottom()):
                self.assertEqual(
                    image.pixelColor(x, y), self.look.property("ground"))
            # Where the handle ends, its corner shows the bed.
            self.assertFalse(_nearer(
                image.pixelColor(x, int(
                    at.top() + thumb.y() + thumb.height()) - 1),
                rule, self.look.property("ground")))

    def assert_answers(self, thing, stands=None, within=None):
        """A thing shows the one sign in sight while a pointer rests on it, and
        is drawn as it was once the pointer leaves. Its texts stay put. What
        is out of sight of the item it stands within shows none."""
        def texts():
            return [(text.property("text"),
                     text.mapRectToScene(text.boundingRect()).getRect())
                    for text in _under(self.view.contentItem())
                    if text.inherits("QQuickText") and text.isVisible()]

        _leave(self.view)
        self.assertEqual(_signs(self.view.contentItem()), [])
        was, stood = self.view.grabWindow(), texts()
        before = _shapes(self.view.contentItem())
        within = within or self.view.contentItem()
        within = within.mapRectToScene(within.boundingRect())

        _rest(self.view, stands or thing)

        (sign,) = _signs(self.view.contentItem())
        where = thing.mapRectToScene(thing.boundingRect()).intersected(within)
        self.assertTrue(
            sign.adjusted(-1, -1, 1, 1).contains(where), (sign, where))
        self.assertFalse(self.view.grabWindow() == was, "nothing is drawn")
        self.assert_background(sign, was, before, within)
        self.assertEqual(texts(), stood)
        _leave(self.view)
        self.assertEqual(_signs(self.view.contentItem()), [])
        self.assertTrue(self.view.grabWindow() == was, "a sign was left")

    def assert_rooms(self, words, *edges):
        """Each background handed, by its edges, leaves one room round the
        words, and it is the look's."""
        room = self.look.property("spaceClose")
        for left, top, right, bottom in edges:
            for side in (words.left() - left, words.top() - top,
                         right - words.right(), bottom - words.bottom()):
                self.assertAlmostEqual(
                    side, room, delta=_A_PIXEL,
                    msg=((left, top, right, bottom), words))

    def assert_background_round(self, title, stands=None):
        """Under a pointer on a title, all that is drawn is laid round the words
        in sight, as Qt sets their lines, with one room on every side. It
        reaches no other title's words and not the rule."""
        _leave(self.view)
        was = self.view.grabWindow()
        _rest(self.view, stands or title)
        now = self.view.grabWindow()
        (sign,) = _signs(self.view.contentItem())
        titles = self.found("titles")
        in_sight = titles.mapRectToScene(titles.boundingRect())
        words = title.mapRectToScene(title.boundingRect())
        self.assertAlmostEqual(words.width(), title.property("contentWidth"))
        self.assertAlmostEqual(words.height(), title.property("contentHeight"))
        words.setLeft(max(words.left(), in_sight.left()))
        words.setRight(min(words.right(), in_sight.right()))
        past = 2 * self.look.property("spaceNear")
        drawn = _drawn(was, now, sign.adjusted(-past, -past, past, past))
        self.assert_rooms(
            words,
            (sign.left(), sign.top(), sign.right(), sign.bottom()), drawn)
        rule = in_sight.bottom() - self.look.property("rule")
        self.assertLessEqual(sign.bottom(), rule)
        self.assertLessEqual(drawn[3], rule)
        for name in ("title", "nameTitle", "tickerTitle"):
            for other in _named(self.ranked, name):
                if other is not title:
                    self.assertFalse(sign.intersects(
                        other.mapRectToScene(other.boundingRect())),
                        other.property("text"))

    def test_the_background_has_one_room_round_the_words_of_any_title(self):
        lines = set()
        for metrics in _OF_MANY_LENGTHS:
            self.open(metrics=metrics)
            # Two can say the same, so each is told by where it stands.
            picked = [title for title in _named(self.ranked, "title")
                      if title.property("text") in dict(metrics).values()]
            self.assertEqual(
                [title.property("text") for title in picked],
                [plain for _, plain in metrics])
            end = self.rows.property("contentWidth") - self.rows.width()
            self.assertGreater(end, 0)
            edge = self.across(self.found("titles"))
            for at, title in enumerate(picked):
                lines.add(title.property("lineCount"))
                self.rows.setProperty("contentX", 0)
                self.assertFalse(self.view.grabWindow().isNull())
                begins, ends = self.across(title)
                # As it opens, as far as it goes, and with the words against
                # either edge.
                for led_to in {0, end, begins - edge[0], ends - edge[1]}:
                    if not (0 <= led_to <= end
                            and begins - led_to >= edge[0]
                            and ends - led_to <= edge[1]):
                        continue
                    with self.subTest(metrics=metrics, at=at, led_to=led_to):
                        self.rows.setProperty("contentX", led_to)
                        self.assertFalse(self.view.grabWindow().isNull())
                        self.assert_background_round(title)
        self.assertGreaterEqual(lines, {1, 2, 3})
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_background_of_a_title_half_in_sight_is_round_that_half(self):
        title = self.title(_METRICS[1][1])
        edge = self.across(self.found("titles"))
        begins, ends = self.across(title)
        half = (begins + ends) / 2
        for side, led_to in ((1, half - edge[0]), (-1, half - edge[1])):
            with self.subTest(side=side):
                self.rows.setProperty("contentX", led_to)
                self.assertFalse(self.view.grabWindow().isNull())
                self.assert_background_round(title, title.mapToScene(
                    QPointF(title.boundingRect().center().x() + side * 9,
                            title.height() / 2)))
        # Past the edge, no word of it is there to lay a background round.
        self.rows.setProperty("contentX", begins - 1 - edge[1])
        self.assertFalse(self.view.grabWindow().isNull())
        _rest(self.view, QPointF(
            edge[1] - 1, title.mapToScene(QPointF(0, title.height() / 2)).y()))
        self.assertEqual(_signs(self.view.contentItem()), [])

    def test_a_title_is_picked_and_answers_beside_its_words_as_on_them(self):
        metric, plain = _METRICS[0]
        title = self.title(plain)
        beside = title.mapToScene(QPointF(1, title.height() / 2))
        self.assertLess(
            beside.x() + self.look.property("spaceNear"),
            self.across(title)[0])
        self.assert_background_round(title, beside)
        _press_at(self.view, beside)
        self.assertEqual(self.engine.asked, [_request(metric)])

    def test_a_title_that_can_be_picked_answers_a_resting_pointer(self):
        for _, plain in _METRICS[:2]:
            title = self.title(plain)
            begins, ends = self.across(title)
            self.rows.setProperty("contentX", max(
                0, ends - self.across(self.rows)[1]))
            self.settle()
            self.assert_answers(title)
            self.assert_background_round(title)
            # An underline is the keyboard's.
            self.assertFalse(title.property("font").underline())
        self.rows.setProperty("contentX", 0)
        self.settle()
        for title in (self.title("Place"), self.title("Invented score"),
                      *_named(self.ranked, "nameTitle"),
                      *_named(self.ranked, "tickerTitle")):
            _rest(self.view, title)
            self.assertEqual(
                _signs(self.view.contentItem()), [], title.property("text"))
        self.assertEqual(self.engine.asked, [])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_row_answers_a_resting_pointer_and_a_heading_does_not(self):
        headings = 0
        for row in self.rows_shown():
            if _named(row, "company"):
                self.assert_answers(row, within=self.rows)
                continue
            headings += 1
            for at in (row, *_texts(row)):
                _rest(self.view, at)
                self.assertEqual(_signs(self.view.contentItem()), [])
        self.assertGreater(headings, 0)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_row_picked_keeps_its_mark_under_a_pointer(self):
        picked, other = self.companies_shown()[:2]
        _press(self.view, picked)
        _press(self.view, self.found("toList"))
        self.turn_until(
            lambda: (self.found("listPlace").opacity() == 1
                     and not self.found("companyPlace").isVisible()),
            "the list never came back")
        for rests_on in (picked, other):
            _rest(self.view, rests_on)
            self.assertEqual(len(_signs(self.view.contentItem())), 1)
            (mark,) = _named(self.rows, "mark")
            at = mark.mapRectToScene(mark.boundingRect()).toAlignedRect()
            # Drawn over the sign, and beside no other row.
            self.assertTrue(mark.isVisible())
            self.assertEqual(
                self.view.grabWindow().pixelColor(at.x(), at.center().y()),
                self.look.property("chosenInk"))
            self.assertEqual(_named(picked, "mark"), [mark])
            # It stands clear of the place and the name.
            self.assertEqual(mark.width(), self.look.property("markWidth"))
            for name in ("place", "company"):
                (text,) = _named(picked, name)
                self.assertGreaterEqual(
                    self.across(text)[0], self.across(mark)[1])
        _leave(self.view)
        self.assert_round(mark, self.look.property("chosenInk"))

    def test_one_row_answers_as_the_list_scrolls_under_a_still_pointer(self):
        self.open(_at_the_corpus_s_size())
        at = self.rows.mapToScene(self.rows.boundingRect().center())
        _rest(self.view, at)
        rested = set()
        # Under a row's height at a time, and past where the window ended.
        for _ in range(_SCROLLS):
            self.rows.setProperty(
                "contentY", self.rows.property("contentY")
                + self.look.property("rowHeight") - 1)
            self.assertFalse(self.view.grabWindow().isNull())
            (sign,) = _signs(self.view.contentItem())
            self.assertTrue(sign.contains(at), (sign, at))
            rested.add(self.rows.property("rested").y())
        self.assertGreater(len(rested), _SCROLLS // 2)
        # A pointer moved once the list has moved is answered where it is.
        for further in (1, self.look.property("rowHeight"),
                        -2 * self.look.property("rowHeight")):
            _rest(self.view, at + QPointF(0, further))
            (sign,) = _signs(self.view.contentItem())
            self.assertTrue(sign.contains(at + QPointF(0, further)))
        self.model.narrow("no company has this")
        self.settle()
        self.assertEqual(_signs(self.view.contentItem()), [])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_track_answers_a_pointer_and_is_not_led_by_one(self):
        track = self.found("track")
        _rest(self.view, track)
        self.assertEqual(_signs(self.view.contentItem()), [])

        self.open(_at_the_corpus_s_size())
        track = self.found("track")
        self.assert_answers(track)
        _leave(self.view)
        self.assert_round_track(track)
        for share in (0.25, 0.75):
            _rest(self.view, track.mapToScene(
                QPointF(1, share * track.height())))
            self.assertEqual(self.rows.property("first"), 0)

    def test_the_field_and_each_press_of_the_list_answer_a_pointer(self):
        self.assert_answers(self.found("narrow"))
        _press(self.view, self.title("First invented measure"))
        self.end(self.one_measure())
        self.assert_answers(self.found("back"))
        self.assertEqual(self.said_by_the_qml(), [])

    def one_measure(self):
        return _listed(
            {"kind": "scored", "companies": [
                {**row, "criteria": row["criteria"][:1]}
                for row in _small()["order"]["companies"]]},
            request=_request("first_measure"))

    def test_the_way_back_asks_for_the_request_handed_back(self):
        opened = _small()
        # A field the shell knows nothing of is sent back with the rest.
        opened["made"]["request"]["invented_field"] = ["as", {"it": "was"}]
        self.open(opened)
        back = self.found("back")
        self.assertFalse(back.isVisible())

        _press(self.view, self.title("First invented measure"))
        # Not before the list by one measure is the one shown.
        self.assertFalse(back.isVisible())
        self.end(self.one_measure())
        self.assertTrue(back.isVisible())
        self.assertEqual(back.property("words"), window.BACK_WORDS)
        # Nor is it lost where that list is ranked by its one title again.
        _press(self.view, self.title("First invented measure"))
        self.end(self.one_measure())
        self.assertTrue(back.isVisible())

        _press(self.view, back)
        self.assertEqual(
            self.engine.asked[-1],
            {**_request(), "invented_field": ["as", {"it": "was"}]})
        self.assertEqual(self.engine.asked[-1], opened["made"]["request"])
        self.end(opened)
        self.assertFalse(back.isVisible())
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_way_back_is_reached_by_the_keyboard_as_the_fold_is(self):
        hints = self.app.styleHints()
        self.addCleanup(hints.setTabFocusBehavior, hints.tabFocusBehavior())
        back = self.found("back")
        fold = self.found("fold")
        for stops in (Qt.TabFocusBehavior.TabFocusTextControls,
                      Qt.TabFocusBehavior.TabFocusAllControls):
            with self.subTest(stops=stops):
                hints.setTabFocusBehavior(stops)
                fold.forceActiveFocus()
                self.assertNotIn(back, self.led_through(Qt.Key.Key_Tab))
                self.assertTrue(fold.hasActiveFocus())
                _press(self.view, self.title("First invented measure"))
                self.end(self.one_measure())
                # After the frame's other press and the six names, and before
                # the field.
                for way, at in ((Qt.Key.Key_Tab, len(_NAMES) + 2),
                                (Qt.Key.Key_Backtab, -len(_NAMES) - 3)):
                    led = self.led_through(way)
                    self.assertIs(led[at], back)
                    self.assertTrue(fold.hasActiveFocus())
                back.forceActiveFocus()
                _strike(self.view, Qt.Key.Key_Space)
                self.assertEqual(self.engine.asked[-1], _request())
                self.end(_small())
                self.assertFalse(back.isVisible())
                # The press that had the keyboard is gone, and the first row
                # has it, the last thing Tab leads to.
                self.assertEqual(
                    _underlined(self.view.rootObject()),
                    ["Invented Company 7"])
                _strike(self.view, Qt.Key.Key_Tab)
                self.assertTrue(fold.hasActiveFocus())
        self.assertEqual(self.said_by_the_qml(), [])

    def led_through(self, way):
        """What a key leads through, from where the keyboard is and until it is
        there again."""
        led = [self.view.activeFocusItem()]
        while len(led) == 1 or led[-1] is not led[0]:
            self.assertLess(len(led), _STOPS_AT_MOST, led)
            _strike(self.view, way)
            led.append(self.view.activeFocusItem())
        return led

    def tab_to(self, words):
        """Leads the keyboard by Tab from the fold to what has these words."""
        self.found("fold").forceActiveFocus()
        for _ in range(_STOPS_AT_MOST):
            if self.keyed() == words:
                return
            _strike(self.view, Qt.Key.Key_Tab)
        self.fail(f"Tab never led to {words}")

    def keyed(self):
        """The one text underlined in the window."""
        (words,) = _underlined(self.view.rootObject())
        return words

    def assert_in_sight(self, item, within):
        """An item stands whole within another, up and down and across."""
        self.assertTrue(
            within.mapRectToScene(within.boundingRect()).adjusted(
                -_HALF_A_PIXEL, -_HALF_A_PIXEL,
                _HALF_A_PIXEL, _HALF_A_PIXEL).contains(
                    item.mapRectToScene(item.boundingRect())),
            item.property("text"))

    def assert_row_keyed(self, name):
        """The keyboard is on this company's row, which is in sight."""
        self.assertTrue(self.found("rowKeys").hasActiveFocus())
        self.assertEqual(self.keyed(), name)
        (company,) = [text for text in _named(self.rows, "company")
                      if text.property("font").underline()]
        self.assert_in_sight(company, self.rows)

    def test_tab_leads_through_all_the_list_has_in_the_order_it_is_read(self):
        hints = self.app.styleHints()
        self.addCleanup(hints.setTabFocusBehavior, hints.tabFocusBehavior())
        plain = [says for _, says in _METRICS]
        # A list by one title that failed to be made again: all there can be.
        back, again = window.BACK_WORDS, view_list.ASK_AGAIN
        rows = "Invented Company 7"
        for stops in (Qt.TabFocusBehavior.TabFocusTextControls,
                      Qt.TabFocusBehavior.TabFocusAllControls):
            hints.setTabFocusBehavior(stops)
            self.open()
            self.assert_led_by_words([view_list.HINT, *plain, rows])
            _press(self.view, self.title(plain[0]))
            self.end(self.one_measure())
            self.assert_led_by_words(
                [back, view_list.HINT, plain[0], rows])
            self.model.ask_for(_request())
            self.end({"state": "failed", "words": "invented words"})
            self.assert_led_by_words(
                [back, again, view_list.HINT, plain[0], rows])
        self.assertEqual(self.said_by_the_qml(), [])

    def assert_led_by_words(self, of_the_list):
        """Both ways round, each stop underlines its own words alone."""
        fold = self.found("fold")
        path = [window.FOLD_WORDS,
                *(self.found(name).property("words")
                  for name in ("toOtherMode", *_NAMES)),
                *of_the_list]
        for way, wanted in (
                (Qt.Key.Key_Tab, path),
                (Qt.Key.Key_Backtab, path[:1] + path[:0:-1])):
            fold.forceActiveFocus()
            led = []
            for _ in range(len(path) + 1):
                led.append(self.keyed())
                _strike(self.view, way)
            self.assertEqual(led, wanted + path[:1])

    def test_a_list_not_yet_made_and_titles_that_ask_nothing_are_passed(self):
        model = view_list.View(catalogue=_catalogue())
        self.view = window.load(model)
        self.view.show()
        self.found("fold").forceActiveFocus()
        names = ["fold", "toOtherMode", *_NAMES]
        self.assertEqual(
            [item.objectName() for item in self.led_through(Qt.Key.Key_Tab)],
            [*names, "fold"])
        # With no way to ask for a list, no title can be picked.
        model.show(_small())
        self.assertEqual(
            [item.objectName() for item in self.led_through(Qt.Key.Key_Tab)],
            [*names, "typed", "rowKeys", "fold"])

    def test_the_other_mode_leaves_what_was_typed_scrolled_and_ranked(self):
        def stands():
            """Each item of the window but the press that turns the mode: what
            it is, where, and what it says. A row is the same item still."""
            _leave(self.view)
            self.settle()
            turns = list(_under(self.found("toOtherMode")))
            return [
                (item, item.mapRectToScene(item.boundingRect()).getRect(),
                 item.isVisible(), item.opacity(), item.property("text"),
                 item.property("font"))
                for item in _under(self.view.contentItem())
                if item not in turns]

        def kept():
            return (self.found("narrow").property("typed"),
                    self.rows.property("contentX"),
                    self.rows.property("contentY"),
                    self.rows.property("count"),
                    _says(self.ranked, "picked"), _says(self.rows, "figure"),
                    len(self.engine.asked), self.found("back").isVisible())

        self.open(_at_the_corpus_s_size(), tall=False)
        _press(self.view, self.companies_shown()[1])
        _press(self.view, self.found("toList"))
        self.turn_until(
            lambda: (self.found("listPlace").opacity() == 1
                     and not self.found("companyPlace").isVisible()),
            "the list never came back")
        _press(self.view, self.title("First invented measure"))
        self.end({**_at_the_corpus_s_size(),
                  "made": self.one_measure()["made"]})
        self.assertTrue(self.found("narrow").setProperty("typed", "1"))
        self.settle()
        self.assertTrue(self.rows.setProperty(
            "contentY", self.rows.height()))
        # A list learns the heights of its rows as it draws them.
        for _ in range(_TURNS_TO_THE_END):
            self.settle()
        self.found("typed").forceActiveFocus()
        was, had = stands(), kept()
        typed, _, down, _, picked, _, asked, back = had
        self.assertEqual((typed, asked, back), ("1", 1, True))
        self.assertGreater(down, 0)
        self.assertEqual(len(picked), 1)

        for _ in range(2):
            mode = self.look.property("mode")
            _press(self.view, self.found("toOtherMode"))
            self.assertNotEqual(self.look.property("mode"), mode)
            self.assertEqual(stands(), was)
            self.assertEqual(kept(), had)
            self.assertTrue(self.found("typed").hasActiveFocus())
        self.assertEqual(self.said_by_the_qml(), [])

    def test_up_and_down_lead_from_row_to_row_and_pass_over_headings(self):
        names = [_says(row, "company")[0] for row in self.companies_shown()]
        self.assertGreater(len(self.rows_shown()), len(names))
        # As tall as the window opens, which does not hold every row.
        self.open(tall=False)
        self.assertLess(
            self.rows.property("last"), self.rows.property("count"))
        self.found("rowKeys").forceActiveFocus()
        self.assert_row_keyed(names[0])
        _strike(self.view, Qt.Key.Key_Up)
        self.assert_row_keyed(names[0])
        for name in names[1:] + names[-1:]:
            _strike(self.view, Qt.Key.Key_Down)
            self.assertFalse(self.view.grabWindow().isNull())
            self.assert_row_keyed(name)
        for name in names[-2::-1]:
            # A key held down goes on from row to row.
            _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Up,
                 repeats=True)
            self.assertFalse(self.view.grabWindow().isNull())
            self.assert_row_keyed(name)
        self.assertEqual(self.engine.asked, [])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_heading_above_the_first_company_comes_into_sight_again(self):
        self.open(_listed({"kind": "scored", "companies": []},
                          apart=[_company_apart(at) for at in range(60)]))
        self.found("rowKeys").forceActiveFocus()
        for key in (Qt.Key.Key_Down, Qt.Key.Key_Up):
            for _ in range(59):
                _strike(self.view, key)
            self.settle()
        self.assert_row_keyed("Invented Company 0")
        self.assertGreater(self.rows.property("first"), 0)
        _strike(self.view, Qt.Key.Key_Up)
        self.assert_row_keyed("Invented Company 0")
        self.assertEqual(self.rows.property("first"), 0)

    def test_the_keys_that_press_the_fold_open_a_row_as_a_pointer_does(self):
        handed = []
        self.model.handedOn.connect(handed.append)
        rows = self.companies_shown()
        opened = []
        for at in (0, 2, 4, 6):
            _press(self.view, rows[at])
            opened.append((handed.pop(), self.model.pickedSays))
            _press(self.view, self.found("toList"))
        self.turn_until(
            lambda: (self.found("listPlace").opacity() == 1
                     and not self.found("companyPlace").isVisible()),
            "the list never came back")
        for key in (Qt.Key.Key_Space, Qt.Key.Key_Return, Qt.Key.Key_Enter):
            for at, wanted in zip((0, 2, 4, 6), opened):
                with self.subTest(key=key, row=at):
                    self.open()
                    self.model.handedOn.connect(handed.append)
                    self.found("rowKeys").forceActiveFocus()
                    for _ in range(at):
                        _strike(self.view, Qt.Key.Key_Down)
                    _key(self.view, QEvent.Type.KeyPress, key)
                    for _ in range(3):
                        _key(self.view, QEvent.Type.KeyPress, key,
                             repeats=True)
                    _key(self.view, QEvent.Type.KeyRelease, key)
                    self.assertEqual(
                        [(row, self.model.pickedSays) for row in handed],
                        [wanted])
                    handed.clear()
                    self.assertIs(
                        self.found("toCompany").property("chosen"), True)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_keyboard_comes_back_to_the_row_it_opened(self):
        self.found("rowKeys").forceActiveFocus()
        for _ in range(2):
            _strike(self.view, Qt.Key.Key_Down)
        keyed = self.keyed()
        _strike(self.view, Qt.Key.Key_Return)
        self.assertEqual(self.keyed(), "The company")
        _strike(self.view, Qt.Key.Key_Backtab)
        _strike(self.view, Qt.Key.Key_Return)
        self.turn_until(
            lambda: self.found("listPlace").opacity() == 1,
            "the list never came back")
        # By way of the frame's two presses.
        for _ in range(3):
            _strike(self.view, Qt.Key.Key_Backtab)
        self.assert_row_keyed(keyed)

    def test_a_title_is_brought_into_sight_and_picked_by_the_keyboard(self):
        for key, (metric, plain) in zip(
                (Qt.Key.Key_Space, Qt.Key.Key_Return, Qt.Key.Key_Enter),
                _METRICS):
            with self.subTest(metric=metric):
                self.open()
                self.tab_to(plain)
                title = self.title(plain)
                begins, ends = self.across(title)
                self.assertLessEqual(ends, self.across(self.rows)[1])
                # The longest form's column is wider than its title, and its
                # end is where the title stands.
                self.assertGreaterEqual(begins, self.across(self.rows)[0])
                _key(self.view, QEvent.Type.KeyPress, key)
                self.assertEqual(
                    title.opacity(), self.look.property("held"))
                _key(self.view, QEvent.Type.KeyPress, key, repeats=True)
                self.assertEqual(self.engine.asked, [_request(metric)])
                _key(self.view, QEvent.Type.KeyRelease, key)
                self.assertEqual(title.opacity(), 1)
                self.assertTrue(title.property("font").underline())
        # From the last title, past the edge, on to the rows: the company's
        # name is led back into sight.
        self.assertGreater(self.rows.property("contentX"), 0)
        _strike(self.view, Qt.Key.Key_Tab)
        self.assert_row_keyed("Invented Company 7")
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_list_that_lands_leaves_the_keyboard_on_its_first_row(self):
        for name in ("title", "rowKeys", "back"):
            with self.subTest(on=name):
                self.open()
                if name == "back":
                    _press(self.view, self.title("First invented measure"))
                    self.end(self.one_measure())
                if name == "title":
                    self.found("typed").forceActiveFocus()
                    _strike(self.view, Qt.Key.Key_Tab)
                else:
                    self.found(name).forceActiveFocus()
                if name == "rowKeys":
                    for _ in range(3):
                        _strike(self.view, Qt.Key.Key_Down)
                    self.model.ask_for(_request("first_measure"))
                else:
                    _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Space)
                asked = len(self.engine.asked)
                self.end(_small() if name == "back" else self.one_measure())
                self.assert_row_keyed("Invented Company 7")
                # A key still down opens no row.
                _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Space,
                     repeats=name != "rowKeys")
                self.assertEqual(self.model.pickedCik == "", name != "rowKeys")
                self.assertEqual(len(self.engine.asked), asked)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_list_that_lands_leaves_the_keyboard_in_the_field(self):
        typed = self.found("typed")
        typed.forceActiveFocus()
        self.model.ask_for(_request("first_measure"))
        self.end(self.one_measure())
        self.assertTrue(typed.hasActiveFocus())

    def test_a_list_that_lands_with_no_row_leads_the_keyboard_to_the_fold(self):
        self.model.narrow("no company has this")
        self.found("typed").forceActiveFocus()
        _strike(self.view, Qt.Key.Key_Tab)
        _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Space)
        self.end(self.one_measure())
        self.assertEqual(self.keyed(), window.FOLD_WORDS)
        _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Space, repeats=True)
        self.assertEqual(self.keyed(), window.FOLD_WORDS)

    def test_a_list_that_failed_is_asked_for_again_by_the_keyboard(self):
        for held in (True, False):
            with self.subTest(held=held):
                self.open()
                if not held:
                    # Not even a first list was made.
                    self.model = view_list.View(
                        catalogue=_catalogue(), ask=self.engine.ask)
                    self.view = window.load(self.model)
                    self.view.show()
                    self.settle()
                self.model.ask_for(_request())
                job = self.engine.jobs[-1]
                job.ended = {"state": "failed", "words": "invented words"}
                self.turn_until(lambda: job.taken, "the job was not taken")
                self.tab_to(view_list.ASK_AGAIN)
                _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Space)
                self.assertEqual(self.engine.asked, [_request()] * 2)
                self.assertFalse(self.found("again").isVisible())
                # The press is gone as it is pressed, and the key still down.
                led_to = "Invented Company 7" if held else window.FOLD_WORDS
                self.assertEqual(self.keyed(), led_to)
                _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Space,
                     repeats=True)
                self.assertEqual(self.keyed(), led_to)
                self.assertEqual(self.model.pickedCik, "")

    def test_a_narrowing_leaves_the_keyboard_on_a_row_in_sight(self):
        self.found("rowKeys").forceActiveFocus()
        for _ in range(3):
            _strike(self.view, Qt.Key.Key_Down)
        self.assert_row_keyed("Invented Company 5")
        # As many rows each time, the headings among them, and other ones.
        for typed, name in (("inv-2", "Invented Company 2"),
                            ("inv-7", "Invented Company 7"),
                            ("inv-42", "Invented Company 42")):
            self.model.narrow(typed)
            self.settle()
            self.assertEqual(self.rows.property("count"), 3)
            self.assert_row_keyed(name)
        self.model.narrow("no company has this")
        self.settle()
        self.assertEqual(self.keyed(), window.FOLD_WORDS)
        # Two headings are left, and Tab leads to neither.
        self.assertNotIn(
            "rowKeys",
            [item.objectName() for item in self.led_through(Qt.Key.Key_Tab)])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_key_typed_in_the_field_is_the_field_s(self):
        typed = self.found("typed")
        typed.forceActiveFocus()
        for key, text in ((Qt.Key.Key_unknown, "a"), (Qt.Key.Key_Space, " "),
                          (Qt.Key.Key_unknown, "b"), (Qt.Key.Key_Left, ""),
                          (Qt.Key.Key_Left, ""), (Qt.Key.Key_Down, ""),
                          (Qt.Key.Key_unknown, "c"), (Qt.Key.Key_Up, ""),
                          (Qt.Key.Key_Return, "\r")):
            _strike(self.view, key, text)
        self.assertEqual(typed.property("text"), "ac b")
        self.assertTrue(typed.hasActiveFocus())
        self.assertEqual(self.keyed(), "ac b")
        self.assertEqual(self.engine.asked, [])
        self.assertEqual(self.model.pickedCik, "")

    def test_the_row_the_keyboard_is_on_is_told_from_every_other_state(self):
        row = self.companies_shown()[0]
        keys, frame = self.found("rowKeys"), self.view.rootObject()

        def drawn():
            image = self.view.grabWindow()
            return image.copy(
                row.mapRectToScene(row.boundingRect()).toAlignedRect())

        states = []
        for picked in (False, True):
            if picked:
                _press(self.view, row)
                _press(self.view, self.found("toList"))
                self.turn_until(
                    lambda: (self.found("listPlace").opacity() == 1
                             and not self.found("companyPlace").isVisible()),
                    "the list never came back")
            for rests, keyed in ((False, False), (True, False),
                                 (False, True), (True, True)):
                (keys if keyed else frame).forceActiveFocus()
                _rest(self.view, row) if rests else _leave(self.view)
                self.assertEqual(len(_underlined(frame)), keyed)
                self.assertEqual(len(_signs(self.view.contentItem())), rests)
                states.append(drawn())
        for one, state in enumerate(states):
            for other in states[one + 1:]:
                self.assertFalse(state == other, one)

    def test_the_keyboard_reaches_the_last_of_every_row_and_the_first(self):
        self.open(_at_the_corpus_s_size())
        self.found("rowKeys").forceActiveFocus()
        for key, last in ((Qt.Key.Key_Down, _SCORED + _APART),
                          (Qt.Key.Key_Up, 1)):
            for _ in range(_SCORED + _APART - 1):
                _strike(self.view, key)
            self.settle()
            self.assert_row_keyed(f"Invented Company {last}")
        self.assertEqual(self.rows.property("first"), 0)
        self.assertEqual(self.said_by_the_qml(), [])

    def open_at_the_rows(self, listed=None, shorter_by=0, typed=""):
        """Opens a list with the keyboard on its first row, in a window that
        is active, since the system's own keys reach no other. A wait closes
        the window, so none comes after."""
        self.open(listed, tall=False)
        self.view.show()
        self.view.resize(self.view.width(), self.view.height() - shorter_by)
        self.model.narrow(typed)
        self.app.processEvents()
        self.assertFalse(self.view.grabWindow().isNull())
        self.found("rowKeys").forceActiveFocus()
        self.assertIsNotNone(self.app.focusWindow())

    def strike(self, key):
        """Strikes a key with what is held beside it, and draws."""
        _strike(self.view, key[0], modifiers=key[1])
        self.assertFalse(self.view.grabWindow().isNull())

    def places_of_companies(self):
        """The name of each company of the list, by its row's place in it."""
        rows = self.model.rows
        (role,) = rows.roleNames()
        lines = (rows.data(rows.index(at), role)
                 for at in range(rows.rowCount()))
        return {at: line["name"] for at, line in enumerate(lines)
                if not line["heading"]}

    def places_in_sight(self, whole=False):
        """The place of each row in sight, in part or whole, from the top."""
        top = self.rows.property("contentY")
        foot = top + self.rows.height()
        return [
            int(_asked(self.rows, f"indexAt(0, {row.y()})"))
            for row in self.rows_shown()
            if (row.y() >= top - _HALF_A_PIXEL
                and row.y() + row.height() <= foot + _HALF_A_PIXEL
                if whole else row.y() < foot and row.y() + row.height() > top)]

    def keyed_at(self):
        return self.rows.property("currentIndex")

    def test_one_key_leads_to_the_last_company_and_one_to_the_first(self):
        for name, listed, typed in (
                ("with headings", _small(), ""),
                ("a heading first", _with_high_rows(1), ""),
                ("as long as the corpus", _at_the_corpus_s_size(), ""),
                ("narrowed", _at_the_corpus_s_size(), "company 31"),
                ("narrowed, headings first", _small(), "company 4"),
                ("narrowed, headings last", _small(), "company 7"),
                ("of one", _only(), "")):
            self.open_at_the_rows(listed, typed=typed)
            companies = self.places_of_companies()
            first, last = min(companies), max(companies)
            count = self.rows.property("count")
            for to_last, to_first in zip(self.TO_LAST, self.TO_FIRST):
                with self.subTest(name, keys=(to_last, to_first)):
                    # Twice each: there is no further to go.
                    for _ in range(2):
                        self.strike(to_last)
                        self.assertEqual(self.keyed_at(), last)
                        self.assert_row_keyed(companies[last])
                        if last == count - 1:
                            self.assertIn(
                                last, self.places_in_sight(whole=True))
                    for _ in range(2):
                        self.strike(to_first)
                        self.assertEqual(self.keyed_at(), first)
                        self.assert_row_keyed(companies[first])
                        self.assertIn(0, self.places_in_sight(whole=True))
        self.assertEqual(self.said_by_the_qml(), [])

    def assert_pages(self):
        """Each page, down to the last company and up to the first, begins
        where the one before it ended, passes no row unseen and moves the
        keyboard on."""
        companies = self.places_of_companies()
        for keys, end, way in ((self.PAGE_DOWN, max(companies), 1),
                               (self.PAGE_UP, min(companies), -1)):
            (key,) = keys
            edge_of_all = self.rows.property("count") - 1 if way > 0 else 0
            seen = set(self.places_in_sight())
            while self.keyed_at() != end:
                was, whole = self.keyed_at(), self.places_in_sight(whole=True)
                self.strike(key)
                self.assert_row_keyed(companies[self.keyed_at()])
                self.assertGreater(way * self.keyed_at(), way * was)
                now = self.places_in_sight()
                seen.update(now)
                self.assertEqual(
                    seen, set(range(min(seen), max(seen) + 1)))
                # An end in sight is a page away at most.
                if edge_of_all in whole:
                    self.assertEqual(self.keyed_at(), end)
                # Nearer an end than a page, the list goes no further than it.
                if whole and edge_of_all not in now:
                    edge = self.places_in_sight(whole=True) or now
                    self.assertLessEqual(
                        abs(whole[-1] - edge[0] if way > 0
                            else whole[0] - edge[-1]), 1)
            self.strike(key)
            self.assertEqual(self.keyed_at(), end)
            self.assert_row_keyed(companies[end])

    def test_a_page_is_what_is_in_sight_and_passes_no_row_unseen(self):
        for name, listed, shorter_by, typed in (
                ("with headings", _small(), 0, ""),
                ("with headings, lower", _small(), 250, ""),
                ("a heading first", _with_high_rows(1), 0, ""),
                ("a heading first, lower", _with_high_rows(1), 250, ""),
                ("as long as the corpus", _at_the_corpus_s_size(), 0, ""),
                ("narrowed", _at_the_corpus_s_size(), 100, "company 31"),
                ("narrowed, headings first", _small(), 250, "company 4"),
                ("narrowed, headings last", _small(), 250, "company 7"),
                ("of one", _only(), 0, "")):
            with self.subTest(name):
                self.open_at_the_rows(listed, shorter_by, typed)
                self.assert_pages()
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_row_higher_than_what_is_in_sight_holds_no_page_still(self):
        for reasons, shorter_by in ((12, 200), (30, 200), (12, 330)):
            with self.subTest(reasons=reasons, shorter_by=shorter_by):
                self.open_at_the_rows(_with_high_rows(reasons), shorter_by)
                self.assertGreater(
                    max(row.height() for row in self.rows_shown()),
                    self.rows.height())
                self.assert_pages()
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_page_goes_on_from_the_row_the_keyboard_is_on(self):
        self.open_at_the_rows(_at_the_corpus_s_size())
        companies = self.places_of_companies()
        last = self.places_in_sight(whole=True)[-1]
        while self.keyed_at() < last:
            _strike(self.view, Qt.Key.Key_Down)
        self.assertEqual(self.rows.property("first"), 0)
        # On the last row in sight already, it is led on to the next.
        self.strike(self.PAGE_DOWN[0])
        self.assertEqual(self.rows.property("first"), last)
        self.assertEqual(self.keyed_at(), last + 1)
        # The up and down keys go on from where a page or an end led.
        for key, step in ((Qt.Key.Key_Down, 1), (Qt.Key.Key_Up, -1)):
            at = self.keyed_at()
            _strike(self.view, key)
            self.assert_row_keyed(companies[at + step])
        self.strike(self.TO_LAST[0])
        _strike(self.view, Qt.Key.Key_Up)
        self.assert_row_keyed(companies[max(companies) - 1])

    def test_a_page_goes_on_from_where_a_pointer_scrolled(self):
        self.open_at_the_rows(_at_the_corpus_s_size())
        track = self.found("track")
        for (key,), way, share in ((self.PAGE_DOWN, 1, 0.5),
                                   (self.PAGE_UP, -1, 0.7)):
            at = track.mapToScene(QPointF(1, share * track.height()))
            for kind in (QEvent.Type.MouseButtonPress,
                         QEvent.Type.MouseMove,
                         QEvent.Type.MouseButtonRelease):
                _pointer(self.view, kind, at, _HELD)
            self.assertFalse(self.view.grabWindow().isNull())
            whole = self.places_in_sight(whole=True)
            self.assertNotIn(self.keyed_at(), whole)
            self.strike(key)
            now = self.places_in_sight(whole=True)
            self.assertEqual(
                *((whole[-1], now[0]) if way > 0 else (whole[0], now[-1])))
            self.assertEqual(self.keyed_at(), now[0])
            self.strike(self.TO_FIRST[0])

    def test_a_key_held_down_goes_on_paging_and_presses_nothing(self):
        self.open_at_the_rows(_at_the_corpus_s_size())
        handed = []
        self.model.handedOn.connect(handed.append)
        for key in self.FAR:
            onward = key in self.TO_LAST + self.PAGE_DOWN
            self.strike((self.TO_FIRST if onward else self.TO_LAST)[0])
            at = [self.keyed_at()]
            # As fast as they come, with nothing drawn between them.
            for repeats in (False, True, True, True):
                _key(self.view, QEvent.Type.KeyPress, key[0],
                     repeats=repeats, modifiers=key[1])
                at.append(self.keyed_at())
            _key(self.view, QEvent.Type.KeyRelease, key[0], modifiers=key[1])
            self.assertFalse(self.view.grabWindow().isNull())
            self.assert_row_keyed(self.keyed())
            if key in self.PAGE_DOWN + self.PAGE_UP:
                self.assertEqual(
                    at, sorted(set(at), reverse=key in self.PAGE_UP))
        self.assertEqual((handed, self.model.pickedCik), ([], ""))
        self.assertEqual(self.engine.asked, [])
        self.assertTrue(self.found("toList").property("chosen"))
        # The row led to is the one that opens.
        self.strike(self.TO_LAST[0])
        _strike(self.view, Qt.Key.Key_Return)
        self.assertEqual(
            self.model.pickedCik, _company(_SCORED + _APART)["cik"])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_far_keys_are_the_field_s_in_the_field(self):
        self.open_at_the_rows(_at_the_corpus_s_size())
        typed = self.found("typed")
        typed.setProperty("text", "invented")
        self.app.processEvents()
        self.strike(self.PAGE_DOWN[0])
        typed.forceActiveFocus()
        at, down = self.keyed_at(), self.rows.property("contentY")
        self.assertGreater(down, 0)
        for key, wanted in (
                *((key, 0) for key in self.TO_FIRST if key[1] == _ALONE),
                *((key, 0) for key in self.PAGE_DOWN),
                *((key, len("invented")) for key in self.TO_LAST
                  if key[1] == _ALONE),
                *((key, len("invented")) for key in self.PAGE_UP)):
            self.strike(key)
            self.assertEqual(typed.property("cursorPosition"), wanted)
        for key in self.FAR:
            self.strike(key)
            self.assertEqual(self.keyed_at(), at)
            self.assertEqual(self.rows.property("contentY"), down)
            self.assertTrue(typed.hasActiveFocus())
            self.assertEqual(typed.property("text"), "invented")

    def test_the_far_keys_do_nothing_but_on_the_rows(self):
        self.open_at_the_rows(_at_the_corpus_s_size())
        for _ in range(3):
            self.strike(self.PAGE_DOWN[0])
        at, down = self.keyed_at(), self.rows.property("contentY")
        self.assertGreater(down, 0)
        names = ("fold", "toOtherMode", *_NAMES)
        titles = [self.title(plain).parentItem().property("keys")
                  for _, plain in _METRICS]
        for stop in (*map(self.found, names), *titles):
            stop.forceActiveFocus()
            for key in self.FAR:
                with self.subTest(on=stop, key=key):
                    self.strike(key)
                    self.assertEqual(self.keyed_at(), at)
                    self.assertEqual(self.rows.property("contentY"), down)
                    self.assertTrue(stop.hasActiveFocus())
        self.assertEqual(self.engine.asked, [])
        self.assertTrue(self.found("toList").property("chosen"))
        # With no company left the keyboard is on the fold, and stays there.
        self.found("rowKeys").forceActiveFocus()
        self.model.narrow("no company has this")
        self.app.processEvents()
        for key in self.FAR:
            self.strike(key)
            self.assertEqual(self.keyed(), window.FOLD_WORDS)
            self.assertEqual(self.keyed_at(), -1)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_other_rows_come_soon_after_a_key_and_qt_says_nothing(self):
        every, few = _at_the_corpus_s_size(), _small()

        def narrows():
            self.model.narrow("no company has this")

        def lands():
            self.engine.jobs[-1].ended = few
            self.model.poll()

        self.open_at_the_rows(every)
        for comes in (narrows, lands):
            for soon in _SOON_AFTER_A_KEY:
                with self.subTest(comes.__name__, soon=soon):
                    self.messages.clear()
                    self.model.narrow("")
                    self.model.show(every)
                    self.model.ask_for(_request())
                    self.app.processEvents()
                    self.found("rowKeys").forceActiveFocus()
                    for _ in range(3):
                        self.strike(self.PAGE_DOWN[0])
                    self.assertGreater(self.rows.property("contentY"), 0)
                    since = QElapsedTimer()
                    since.start()
                    while since.elapsed() < soon:
                        self.app.processEvents()
                    comes()
                    self.app.processEvents()
                    self.assertFalse(self.view.grabWindow().isNull())
                    self.assertLess(self.rows.property("count"), 20)
                    self.assertEqual(self.said_by_the_qml(), [])

    def test_the_keys_a_mac_gives_lead_as_far(self):
        self.open_at_the_rows(_at_the_corpus_s_size())
        last = max(self.places_of_companies())
        for name, keys in _ON_A_MAC.items():
            leads = self.ranked.findChild(QObject, name)
            # After the system's own, as the list names them itself: one that
            # is both is told of twice.
            named = [key for key in leads.property("sequences")
                     if isinstance(key, str)]
            self.assertEqual(
                named, [key for key in keys if key in ("Home", "End")])
            leads.setProperty("sequences", [*keys, *named])
            for written in keys:
                with self.subTest(written):
                    onward = name in ("toLast", "pageDown")
                    self.strike((self.TO_FIRST if onward else self.TO_LAST)[-1])
                    was = self.keyed_at()
                    held = QKeySequence(written)[0]
                    # A Mac's arrows count as keys of the number pad.
                    self.strike((
                        held.key(), held.keyboardModifiers()
                        | Qt.KeyboardModifier.KeypadModifier))
                    now = self.keyed_at()
                    if name == "toFirst":
                        self.assertEqual(now, 0)
                    elif name == "toLast":
                        self.assertEqual(now, last)
                    elif name == "pageDown":
                        self.assertGreater(now, was + 1)
                    else:
                        self.assertLess(now, was - 1)
        self.assertEqual(self.said_by_the_qml(), [])

    def open_on_no_stop(self, listed=None, folded=False, typed="",
                        shorter_by=0, **how):
        """Opens a list with the keyboard where the window opens with it, the
        names of the views in sight or folded away, in a window that is active.
        A wait closes the window, so none comes after."""
        self.open(listed, tall=False, **how)
        self.view.show()
        self.view.resize(self.view.width(), self.view.height() - shorter_by)
        self.model.narrow(typed)
        self.fold_to(folded)
        self.assertIsNotNone(self.app.focusWindow())
        self.assert_on_no_stop()

    def fold_to(self, folded):
        frame = self.view.rootObject()
        self.assertTrue(frame.setProperty("folded", folded))
        room = 0 if folded else self.look.property("namesRoom")
        since = QElapsedTimer()
        since.start()
        while self.found("side").width() != room:
            self.assertLess(since.elapsed(), _GIVE_UP_AFTER_MS)
            self.app.processEvents()
        self.app.processEvents()
        self.assertFalse(self.view.grabWindow().isNull())

    def assert_on_no_stop(self):
        self.assertTrue(self.view.rootObject().hasActiveFocus())
        self.assertEqual(_underlined(self.view.rootObject()), [])

    def assert_arrows_go_on(self, companies):
        """Each arrow from here leads one company on, or one back."""
        places = sorted(companies)
        at = places.index(self.keyed_at())
        for key, step in ((Qt.Key.Key_Down, 1), (Qt.Key.Key_Up, -1)):
            at = max(0, min(len(places) - 1, at + step))
            self.strike((key, _ALONE))
            self.assertEqual(self.keyed_at(), places[at])
            self.assert_row_keyed(companies[places[at]])

    def test_an_arrow_on_no_stop_leads_to_the_first_company(self):
        handed = []
        # A Mac's arrows count as keys of the number pad.
        for folded, held in ((False, Qt.KeyboardModifier.KeypadModifier),
                             (True, _ALONE)):
            for name, listed, typed in (
                    ("with headings", _small(), ""),
                    ("a heading first", _with_high_rows(1), ""),
                    ("as long as the corpus", _at_the_corpus_s_size(), ""),
                    ("narrowed, headings first", _small(), "company 4"),
                    ("of one", _only(), "")):
                for key in _ARROWS:
                    with self.subTest(name, folded=folded, key=key):
                        self.open_on_no_stop(listed, folded, typed)
                        self.model.handedOn.connect(handed.append)
                        companies = self.places_of_companies()
                        self.strike((key, held))
                        self.assertEqual(self.keyed_at(), min(companies))
                        self.assert_row_keyed(companies[min(companies)])
                        self.assertEqual(self.rows.property("first"), 0)
                        self.assert_arrows_go_on(companies)
                        self.assertEqual(self.engine.asked, [])
        self.assertEqual(handed, [])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_an_arrow_held_down_on_no_stop_goes_on_from_the_first_row(self):
        for folded in (False, True):
            with self.subTest(folded=folded):
                self.open_on_no_stop(_at_the_corpus_s_size(), folded)
                for at, repeats in enumerate((False, True, True, True), 1):
                    _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Down,
                         repeats=repeats)
                    self.assert_row_keyed(f"Invented Company {at}")

    def test_an_arrow_on_no_stop_leads_to_where_a_pointer_scrolled(self):
        for folded in (False, True):
            for name, listed, shorter_by in (
                    ("as long as the corpus", _at_the_corpus_s_size(), 0),
                    ("with headings", _small(), 250),
                    ("high rows", _with_high_rows(4), 100)):
                for key in _ARROWS:
                    for share in (0.5, 0.999):
                        with self.subTest(name, folded=folded, key=key,
                                          share=share):
                            self.open_on_no_stop(
                                listed, folded, shorter_by=shorter_by)
                            self.assert_led_to_sight(key, share)
        self.assertEqual(self.said_by_the_qml(), [])

    def assert_led_to_sight(self, key, share):
        """Scrolled by its track, and led sideways, the list keeps no keyboard;
        then an arrow leads to the first company wholly in sight."""
        track = self.found("track")
        at = track.mapToScene(QPointF(1, share * track.height()))
        for kind in (QEvent.Type.MouseButtonPress, QEvent.Type.MouseMove,
                     QEvent.Type.MouseButtonRelease):
            _pointer(self.view, kind, at, _HELD)
        self.assertTrue(self.rows.setProperty(
            "contentX", self.rows.property("contentWidth")
            - self.rows.width()))
        self.assertFalse(self.view.grabWindow().isNull())
        self.assert_on_no_stop()
        companies = self.places_of_companies()
        down = self.rows.property("contentY")
        self.assertGreater(down, 0)
        self.assertNotIn(self.keyed_at(), self.places_in_sight())
        first = [place for place in self.places_in_sight(whole=True)
                 if place in companies][0]
        self.strike((key, _ALONE))
        self.assertEqual(self.keyed_at(), first)
        self.assert_row_keyed(companies[first])
        self.assertAlmostEqual(self.rows.property("contentY"), down)
        self.assert_arrows_go_on(companies)

    def test_an_arrow_on_no_stop_leads_to_the_row_left_while_in_sight(self):
        for folded in (False, True):
            for key in _ARROWS:
                with self.subTest(folded=folded, key=key):
                    self.open_on_no_stop(_at_the_corpus_s_size(), folded)
                    # Part of the first row has gone by.
                    self.assertTrue(self.rows.setProperty(
                        "contentY", self.look.property("rowHeight") / 2))
                    self.assertFalse(self.view.grabWindow().isNull())
                    self.strike((key, _ALONE))
                    self.assert_row_keyed("Invented Company 1")
                    self.assertEqual(self.rows.property("first"), 0)

    def test_a_pointer_on_the_rows_hands_them_no_keyboard(self):
        for folded in (False, True):
            with self.subTest(folded=folded):
                self.open_on_no_stop(_at_the_corpus_s_size(), folded)
                for row in self.companies_shown()[:3]:
                    _rest(self.view, row)
                    self.assert_on_no_stop()
                at = self.rows.mapToScene(self.rows.boundingRect().center())
                QCoreApplication.sendEvent(self.view, QWheelEvent(
                    at, QPointF(self.view.mapToGlobal(at.toPoint())),
                    QPoint(0, -200), QPoint(0, -240), _FREE, _ALONE,
                    Qt.ScrollPhase.NoScrollPhase, False))
                since = QElapsedTimer()
                since.start()
                while (self.rows.property("contentY") == 0
                       or self.rows.property("moving")):
                    self.assertLess(since.elapsed(), _GIVE_UP_AFTER_MS)
                    self.app.processEvents()
                self.assertFalse(self.view.grabWindow().isNull())
                self.assert_on_no_stop()
                self.strike((Qt.Key.Key_Down, _ALONE))
                self.assertIn(
                    self.keyed_at(), self.places_in_sight(whole=True))
                self.assert_row_keyed(self.keyed())

    def test_no_other_key_on_no_stop_leads_to_the_rows(self):
        shift, control = (Qt.KeyboardModifier.ShiftModifier,
                          Qt.KeyboardModifier.ControlModifier)
        for folded in (False, True):
            self.open_on_no_stop(_at_the_corpus_s_size(), folded)
            at = self.keyed_at()
            for key in (*self.FAR, *((arrow, held) for arrow in _ARROWS
                                     for held in (shift, control)),
                        *((key, _ALONE) for key in (
                            Qt.Key.Key_Left, Qt.Key.Key_Right,
                            Qt.Key.Key_Space, Qt.Key.Key_Return,
                            Qt.Key.Key_Enter, Qt.Key.Key_Escape,
                            Qt.Key.Key_J))):
                with self.subTest(folded=folded, key=key):
                    self.strike(key)
                    self.assert_on_no_stop()
                    self.assertEqual(self.keyed_at(), at)
                    self.assertEqual(self.rows.property("contentY"), 0)
            for way in (Qt.Key.Key_Tab, Qt.Key.Key_Backtab):
                self.view.rootObject().forceActiveFocus()
                _strike(self.view, way)
                self.assertTrue(self.found("fold").hasActiveFocus())
            self.assertEqual((self.engine.asked, self.model.pickedCik),
                             ([], ""))

    def test_an_arrow_in_the_field_is_the_field_s(self):
        for folded in (False, True):
            self.open_on_no_stop(_at_the_corpus_s_size(), folded)
            typed = self.found("typed")
            typed.setProperty("text", "invented")
            self.app.processEvents()
            self.assertTrue(self.rows.setProperty("contentY", 200))
            typed.forceActiveFocus()
            at = self.keyed_at()
            typed.setProperty("cursorPosition", 4)
            for key, cursor in (
                    (Qt.Key.Key_Left, 3), (Qt.Key.Key_Left, 2),
                    (Qt.Key.Key_Right, 3), (Qt.Key.Key_Down, None),
                    (Qt.Key.Key_Up, None)):
                with self.subTest(folded=folded, key=key):
                    self.strike((key, _ALONE))
                    if cursor is not None:
                        self.assertEqual(
                            typed.property("cursorPosition"), cursor)
                    self.assertTrue(typed.hasActiveFocus())
                    self.assertEqual(self.keyed(), "invented")
                    self.assertEqual(self.keyed_at(), at)
                    self.assertEqual(self.rows.property("contentY"), 200)

    def test_an_arrow_on_a_title_or_a_press_of_the_list_does_nothing(self):
        for folded in (False, True):
            self.open_on_no_stop(_small(), folded, shorter_by=250)
            # A list by one title that failed to be made again has them all.
            self.model.rankBy(_METRICS[0][0])
            for ended in (self.one_measure(),
                          {"state": "failed", "words": "invented words"}):
                self.engine.jobs[-1].ended = ended
                self.model.poll()
                self.app.processEvents()
                if ended["state"] == "done":
                    self.model.ask_for(_request())
            self.assertFalse(self.view.grabWindow().isNull())
            asked, at = len(self.engine.asked), self.keyed_at()
            title = self.title(_METRICS[0][1]).parentItem().property("keys")
            for name, stop in (("title", title), ("back", self.found("back")),
                               ("again", self.found("again"))):
                self.assertTrue(stop.isVisible())
                stop.forceActiveFocus()
                for key in _ARROWS:
                    with self.subTest(folded=folded, on=name, key=key):
                        self.strike((key, _ALONE))
                        self.assertTrue(stop.hasActiveFocus())
                        self.assertEqual(self.keyed_at(), at)
                        self.assertEqual(self.rows.property("contentY"), 0)
            self.assertEqual(len(self.engine.asked), asked)

    def test_an_arrow_on_no_stop_does_nothing_where_no_company_is(self):
        for folded in (False, True):
            for name, listed, typed in (
                    ("headings alone", _small(), "no company has this"),
                    ("no row", _listed({"kind": "scored", "companies": []}),
                     "")):
                self.open_on_no_stop(listed, folded, typed)
                for key in _ARROWS:
                    with self.subTest(name, folded=folded, key=key):
                        self.strike((key, _ALONE))
                        self.assert_on_no_stop()
                        self.assertEqual(self.keyed_at(), -1)
                _strike(self.view, Qt.Key.Key_Tab)
                self.assertTrue(self.found("fold").hasActiveFocus())
        self.assertEqual(self.said_by_the_qml(), [])

    def test_tab_leads_to_a_row_in_sight_where_a_pointer_scrolled_away(self):
        self.open(_at_the_corpus_s_size())
        track = self.found("track")
        for share in (0.5, 0.999, 0.25):
            _press_at(self.view, track.mapToScene(
                QPointF(1, share * track.height())))
            self.settle()
            shown = self.rows.property("first")
            self.view.rootObject().forceActiveFocus()
            self.found("rowKeys").forceActiveFocus()
            self.settle()
            self.assert_row_keyed(self.keyed())
            self.assertAlmostEqual(
                self.rows.property("first"), shown, delta=1)

    def test_the_row_stays_in_sight_where_the_list_grows_shorter(self):
        self.open(_at_the_corpus_s_size())
        self.found("rowKeys").forceActiveFocus()
        for _ in range(int(self.rows.property("last")) + 1):
            _strike(self.view, Qt.Key.Key_Down)
        self.assertGreater(self.rows.property("first"), 0)
        keyed = self.keyed()
        self.model.ask_for(_request())
        self.end({"state": "failed", "words": "invented words\n" * 5})
        self.assert_row_keyed(keyed)

    def test_while_a_list_is_made_the_last_stays_quieter_and_says_so(self):
        before = _says(self.rows, "figure")
        whole = self.found("whole")
        self.assertEqual(whole.opacity(), 1)

        _press(self.view, self.title("Invented score"))
        self.model.ask_for(_request())
        self.turn_until(
            lambda: whole.opacity() == self.look.property("quieter"),
            "the last list never grew quieter")

        self.assertLess(whole.opacity(), 1)
        self.assertEqual(
            _says(self.ranked, "says"), [view_list.MAKING_ANOTHER])
        self.assertEqual(_says(self.rows, "figure"), before)
        self.assertEqual(self.engine.jobs[-1].taken, 0)
        self.end(self.one_measure())
        self.turn_until(lambda: whole.opacity() == 1, "it stayed quiet")
        self.assertNotEqual(_says(self.rows, "figure"), before)
        self.assertEqual(self.engine.jobs[-1].taken, 1)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_list_asked_for_and_wanted_no_longer_is_never_taken(self):
        self.model.ask_for(_request())
        self.model.ask_for(_request("first_measure"))
        self.engine.jobs[0].ended = _small()
        self.end(self.one_measure())

        self.assertEqual([job.taken for job in self.engine.jobs], [0, 1])

    def test_a_refusal_is_in_the_engine_s_words_and_the_last_list_stays(self):
        before = _says(self.rows, "figure")
        cause = "invented: the weight <b>0</b> is no decimal above zero"
        self.model.ask_for(_request())
        # What it may come to hold beside its cause is not read.
        self.end({"state": "refused", "cause": cause, "more": "invented"})

        self.assertEqual(_says(self.ranked, "says"), [view_list.REFUSED])
        self.assertEqual(_says(self.ranked, "engineWords"), [cause])
        self.assertFalse(self.found("again").isVisible())
        self.assertEqual(_says(self.rows, "figure"), before)
        self.turn_until(
            lambda: self.found("whole").opacity() == 1, "it stayed quiet")

        self.model.ask_for(_request())
        self.end(_small())
        self.assertEqual(_says(self.ranked, "engineWords"), [])

    def test_a_failure_shows_its_words_and_a_way_to_ask_again(self):
        before = _says(self.rows, "figure")
        _press(self.view, self.title("First invented measure"))
        self.end({"state": "failed", "words": "invented words of a panic"})

        self.assertEqual(_says(self.ranked, "says"), [view_list.FAILED])
        self.assertIn("No list was made", view_list.FAILED)
        self.assertEqual(
            _says(self.ranked, "engineWords"), ["invented words of a panic"])
        self.assertEqual(_says(self.rows, "figure"), before)
        self.assertFalse(self.found("back").isVisible())
        again = self.found("again")
        self.assertTrue(again.isVisible())
        _press(self.view, again)
        self.assertEqual(self.engine.asked[1:], self.engine.asked[:1])
        self.end(self.one_measure())
        self.assertFalse(again.isVisible())
        # What was asked again is still a list by one measure.
        self.assertTrue(self.found("back").isVisible())

    def test_a_row_picked_opens_the_company_and_the_list_says_which(self):
        self.assertEqual(_says(self.ranked, "picked"), [])
        rows = self.companies_shown()
        listed = _small()
        ranked = listed["order"]["companies"]
        handed = []
        self.model.handedOn.connect(handed.append)

        for at, wanted, row in (
                (0, "Invented Company 7", {
                    name: ranked[0][name]
                    for name in ("company", "place", "score")}),
                (2, view_list.NAMELESS.format(cik="9000000009"), {
                    name: ranked[2][name]
                    for name in ("company", "place", "score")}),
                (4, "Invented Company 31", {"company": listed["apart"][0]}),
                (6, "Invented Company 41", {
                    "company": listed["screened_out"][0]["company"]})):
            (name,) = _named(rows[at], "company")
            _press(self.view, name)
            self.turn_until(
                lambda: (self.found("companyPlace").opacity() == 1
                         and not self.found("listPlace").isVisible()),
                "the company's page was never opened")
            self.assertEqual(handed.pop(), row)
            self.assertEqual(handed, [])
            _press(self.view, self.found("toList"))
            self.turn_until(
                lambda: (self.found("listPlace").opacity() == 1
                         and not self.found("companyPlace").isVisible()),
                "the list never came back")
            self.assertEqual(
                _says(self.ranked, "picked"),
                [view_list.PICKED.format(company=wanted)])
            self.assertEqual(
                [bool(_named(row, "mark")) for row in rows],
                [other == at for other in range(len(rows))])
        self.assertEqual(self.engine.asked, [])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_screen_alone_shows_its_companies_and_no_place_or_score(self):
        request = _request()
        del request["ranking"]
        self.open(_listed(
            {"kind": "passing", "companies": [
                _company(8), _company(3), _company(6, named=False)]},
            request=request, scored=321))

        self.assertEqual(_says(self.rows, "company"), [
            "Invented Company 8", "Invented Company 3",
            view_list.NO_NAME.format(cik="9000000006")])
        self.assertEqual(_named(self.ranked, "title"), [])
        self.assertEqual(_named(self.rows, "figure"), [])
        self.assertEqual(_named(self.ranked, "digits"), [])
        self.assertEqual(
            _says(self.ranked, "says"),
            [view_list.PASSED.format(scored=321)])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_one_company_of_a_list_of_one_is_shown_with_its_figures(self):
        self.open(_only())

        self.assertEqual(_says(self.rows, "company"), ["Invented Company 2"])
        self.assertEqual(
            _says(self.ranked, "title"), [plain for _, plain in _METRICS])
        self.assertEqual(
            _says(self.rows, "figure"), [*_LONGEST_FORMS, "0"])
        self.assertEqual(_named(self.rows, "place"), [])
        self.assertEqual(len(_named(self.rows, "note")), 2)
        self.assertEqual(_says(self.ranked, "says"), [view_list.ALONE])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_view_reaches_the_last_of_every_row_and_the_first_again(self):
        self.open(_at_the_corpus_s_size())
        self.assertEqual(
            self.rows.property("count"), _SCORED + _APART + 1)
        self.assertEqual(self.rows.property("first"), 0)

        for _ in range(_TURNS_TO_THE_END):
            self.rows.setProperty(
                "contentY",
                self.rows.property("originY")
                + self.rows.property("contentHeight") - self.rows.height())
            self.settle()

        self.assertIs(self.rows.property("atYEnd"), True)
        self.assertEqual(
            self.rows.property("last"), self.rows.property("count"))
        last = f"Invented Company {_SCORED + _APART}"
        self.assertEqual(_says(self.rows, "company")[-1], last)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_track_leads_through_every_row_and_back(self):
        self.open(_at_the_corpus_s_size())
        track = self.found("track")
        thumb = self.found("thumb")
        at = track.mapRectToScene(track.boundingRect())
        count = self.rows.property("count")

        def lead(share, kind=QEvent.Type.MouseMove, held=_HELD):
            _pointer(self.view, kind, QPointF(
                at.center().x(), at.top() + share * at.height()), held)
            self.assertFalse(self.view.grabWindow().isNull())

        lead(0, QEvent.Type.MouseButtonPress)
        for share in (0, 0.25, 0.5, 0.9, 1, 0.99, 0.5, 0.25, 0):
            lead(share)
            if share == 1:
                self.assertEqual(self.rows.property("last"), count)
                self.assertAlmostEqual(
                    thumb.y() + thumb.height(), track.height())
            else:
                first = self.rows.property("first")
                self.assertAlmostEqual(first / count, share, places=2)
                self.assertAlmostEqual(
                    thumb.y() / (track.height() - thumb.height()), share,
                    places=2)
        lead(0, QEvent.Type.MouseButtonRelease, _FREE)
        self.assertEqual(self.rows.property("first"), 0)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_where_every_row_is_in_sight_there_is_no_track(self):
        self.assertFalse(self.found("thumb").isVisible())
        self.assertFalse(self.found("bed").isVisible())

    def test_it_is_reached_from_the_frame(self):
        self.assertIs(self.ranked.parentItem(), self.found("listPlace"))
        _press(self.view, self.found("toCompany"))
        self.turn_until(
            lambda: not self.ranked.isVisible(),
            "the list never gave way to another view")

        _press(self.view, self.found("toList"))

        self.turn_until(
            lambda: (self.found("listPlace").opacity() == 1
                     and not self.found("companyPlace").isVisible()),
            "the list never came to be the one shown")
        self.assertTrue(self.ranked.isVisible())
        self.assertIs(self.found("toList").property("chosen"), True)
        self.assertEqual(self.said_by_the_qml(), [])


class ListInTheDarkTest(ListTest):
    """The view in the dark mode: every test above, run again."""

    MODE = Qt.ColorScheme.Dark


class NoListTest(unittest.TestCase):

    def test_handed_no_list_it_says_none_was_made_and_shows_no_more(self):
        model = view_list.View()

        self.assertEqual(model.says, view_list.NO_LIST)
        self.assertIs(model.held, False)
        self.assertEqual(model.rows.rowCount(), 0)
        for text in (model.notice, model.digits, model.engineWords):
            self.assertEqual(text, "")
        for text in (view_list.NAME, view_list.NO_LIST):
            self.assertFalse(any(letter.isdigit() for letter in text))

    def test_the_first_list_asked_for_says_that_it_is_being_made(self):
        engine = _Engine()
        model = view_list.View(catalogue=_catalogue(), ask=engine.ask)

        model.ask_for(_request())

        self.assertEqual(model.says, view_list.MAKING)
        self.assertIs(model.running, True)
        model.poll()
        self.assertEqual(engine.jobs[0].taken, 0)
        engine.jobs[0].ended = _small()
        model.poll()
        self.assertIs(model.running, False)
        self.assertIs(model.held, True)


if __name__ == "__main__":
    unittest.main()
