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
    QEvent,
    QObject,
    QPointF,
    Qt,
    QTimer,
    qInstallMessageHandler,
)
from PySide6.QtGui import QGuiApplication, QKeyEvent, QMouseEvent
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

# Qt sets a thing that is centred on a whole pixel.
_HALF_A_PIXEL = 0.5

# The corpus's size: the companies scored and those listed apart.
_SCORED = 3158
_APART = 1870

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
_REASONS = {
    "lacking": (),
    "unpriced": ("never", "elsewhere"),
}


def _written(*words):
    """A sentence, a None among its words being a place left unfilled."""
    return {"state": "written", "runs": [
        {"kind": "place", "place": "date"} if text is None
        else {"kind": "said", "words": text} for text in words]}


def _told(name, said, account=_NONE, shapes=()):
    return {"name": name, "carries": [], "said": said, "account": account,
            "shapes": list(shapes)}


def _catalogue(written=True):
    """What a catalogue holds that the list reads, with every sentence
    written or with none."""
    def sentence(*words):
        return _written(*words) if written else _UNWRITTEN

    return {
        "metrics": [{"name": name, "plain_name": sentence(plain)}
                    for name, plain in _METRICS],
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
    at = item.mapToScene(item.boundingRect().center())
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


def _signs(item):
    """Where each sign of a resting pointer in sight under an item stands."""
    return [found.mapRectToScene(found.boundingRect())
            for found in _under(item)
            if found.objectName() == "answer" and found.isVisible()
            and found.childItems()]


def _strike(view, key, text=""):
    for kind in (QEvent.Type.KeyPress, QEvent.Type.KeyRelease):
        QCoreApplication.sendEvent(view, QKeyEvent(
            kind, key, Qt.KeyboardModifier.NoModifier, text))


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

    @classmethod
    def tearDownClass(cls):
        qInstallMessageHandler(None)

    def setUp(self):
        self.messages.clear()
        self.open()

    def open(self, listed=None, written=True):
        """Opens the window over a list, with a stand-in for the engine."""
        self.engine = _Engine()
        self.model = view_list.View(
            catalogue=_catalogue(written), ask=self.engine.ask,
            notice=_NOTICE)
        self.view = window.load(self.model)
        errors = [error.toString() for error in self.view.errors()]
        self.assertEqual(errors, [], "\n".join(errors))
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        self.look = self.view.rootObject().findChild(QObject, "look")
        self.assertTrue(self.look.setProperty("mode", self.MODE.value))
        # As tall as it takes to hold every row of the small list at once.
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

    def assert_answers(self, thing, stands=None):
        """A thing shows the one sign in sight while a pointer rests on it, and
        is drawn as it was once the pointer leaves. Its texts stay put."""
        def texts():
            return [(text.property("text"),
                     text.mapRectToScene(text.boundingRect()).getRect())
                    for text in _under(self.view.contentItem())
                    if text.inherits("QQuickText") and text.isVisible()]

        _leave(self.view)
        self.assertEqual(_signs(self.view.contentItem()), [])
        was, stood = self.view.grabWindow(), texts()

        _rest(self.view, stands or thing)

        (sign,) = _signs(self.view.contentItem())
        where = thing.mapRectToScene(thing.boundingRect())
        self.assertTrue(
            sign.adjusted(-1, -1, 1, 1).contains(where), (sign, where))
        self.assertFalse(self.view.grabWindow() == was, "nothing is drawn")
        self.assertEqual(texts(), stood)
        _leave(self.view)
        self.assertEqual(_signs(self.view.contentItem()), [])
        self.assertTrue(self.view.grabWindow() == was, "a sign was left")

    def test_a_title_that_can_be_picked_answers_a_resting_pointer(self):
        for _, plain in _METRICS[:2]:
            title = self.title(plain)
            begins, ends = self.across(title)
            self.rows.setProperty("contentX", max(
                0, ends - self.across(self.rows)[1]))
            self.settle()
            # The top line of the tallest title is cut at the titles' edge.
            self.assert_answers(title)
            _rest(self.view, title)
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
                self.assert_answers(row)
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
                _strike(self.view, Qt.Key.Key_Tab)
                self.assertTrue(fold.hasActiveFocus())
                _press(self.view, self.title("First invented measure"))
                self.end(self.one_measure())
                for way in (Qt.Key.Key_Tab, Qt.Key.Key_Backtab):
                    _strike(self.view, way)
                    self.assertTrue(back.hasActiveFocus())
                    _strike(self.view, way)
                    self.assertTrue(fold.hasActiveFocus())
                _strike(self.view, Qt.Key.Key_Tab)
                _strike(self.view, Qt.Key.Key_Space)
                self.assertEqual(self.engine.asked[-1], _request())
                self.end(_small())
                self.assertFalse(back.isVisible())
                # The press that had the keyboard is gone, and Tab still
                # leads somewhere.
                _strike(self.view, Qt.Key.Key_Tab)
                self.assertTrue(fold.hasActiveFocus())
        self.assertEqual(self.said_by_the_qml(), [])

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
        only = _small()["order"]["companies"][1]
        self.open(_listed({
            "kind": "only", "company": only["company"],
            "figures": [
                {name: held for name, held in placed.items()
                 if name != "share"} for placed in only["criteria"]]}))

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
