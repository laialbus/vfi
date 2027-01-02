"""A figure's account over invented words and with no engine: what it shows of
a figure, of an absence and of a term, and that all of it can be read.

Every figure, company, sentence, term and source below is invented. The records
are of the shape the engine hands over, written here, so that a part not yet
written, a passage quoted twice or an absence with two reasons can stand in one
whatever the engine's own words are today. Each test is run in the light mode
and in the dark.
"""

import unittest

from PySide6.QtCore import (
    QCoreApplication,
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
    QMouseEvent,
    QWheelEvent,
)
from PySide6.QtQml import QQmlExpression, qmlContext
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import view_account, view_company, view_list, window

_SETTLE_MS = 50
_LOOK_EVERY_MS = 10
_GIVE_UP_AFTER_MS = 10_000
# A fast turn of a wheel, in the eighths of a degree Qt counts one by, and more
# of them than the longest entry here takes.
_A_FAST_TURN = 1200
_TURNS = 8
_BETWEEN_MS = 500

_VIEW = "viewAccount"
_PLACE = "accountPlace"
_TO = "toAccount"

_HELD = Qt.MouseButton.LeftButton
_FREE = Qt.MouseButton.NoButton

_NOT_WRITTEN = {"state": "not_yet_written"}
_NONE = {"state": "none"}

# As long as the engine writes one: thirty-four digits, far below one or not.
_LONGEST_FIGURES = (
    "-1234567890123456789012345678901234",
    "-0.00000000000000000000000000000001234567890123456789012345678901234",
)

_COMPANY = "Example Birch Ltd"
_YEAR = "2001-12-31"

# A text Qt would take for one with a format of its own, were it let.
_MARKED_UP = "Invented <b>words</b> &amp; no <i>format</i>. "
_LONG = "Invented words that run on past the end of a line, and on. " * 12


def _term(name, words, kind="term"):
    return {"kind": "term", "words": words,
            "explained_by": {"kind": kind, "name": name}}


def _quoted(words, cited):
    return {"kind": "quoted", "words": words, "cited": cited,
            "terms_named": []}


def _written(*runs):
    """A sentence of the runs given, a text among them being words said."""
    runs = [{"kind": "said", "words": run} if isinstance(run, str) else run
            for run in runs]
    named = [run["explained_by"] for run in runs if run["kind"] == "term"]
    return {"state": "written", "runs": runs,
            "terms_named": [name for at, name in enumerate(named)
                            if name not in named[:at]]}


def _named(kind, name):
    return {"kind": kind, "name": name}


_BOOK = "Invented, A., A Book Nobody Wrote, page 7"
_PAPER = "Invented, B., A Paper Nobody Wrote, page 9"

_QUOTING = _written(
    "One has it as ", _quoted("sales less costs", _BOOK), ", and another as ",
    _quoted("what is left", _PAPER), ". The first adds: ",
    _quoted("and no more.", _BOOK), " So it is said.")
_QUOTING_SHOWN = (
    "One has it as “sales less costs”*, and another as “what is left”†. The "
    "first adds: “and no more.”* So it is said.")

_MARGIN = {
    "name": "invented_margin",
    "plain_name": _written("Invented margin"),
    "meaning": "Invented: one amount over another.",
    "measures": _written(_MARKED_UP, "What is left of ",
                         _term("sales", "sales"), "."),
    "high": _written("Invented: a high one."),
    "low": _written("Invented: a low one."),
    "misleads": _QUOTING,
    "source": _written("The tool's own, ", _quoted("as said", _BOOK), "."),
    # The order is the engine's, and no order of the names'.
    "terms_named": [
        _named("term", "sales"), _named("concept", "costs_of_sale"),
        _named("term", "blank"), _named("metric", "invented_bare"),
        _named("setting", "invented_years"), _named("concept", "bare_line"),
        _named("term", "half")],
}
_BARE = {
    "name": "invented_bare", "plain_name": _written("Invented bare figure"),
    "meaning": "Invented: a form with no term.",
    "measures": _written("Invented: what the bare one measures."),
    "high": _NOT_WRITTEN, "low": _NOT_WRITTEN, "misleads": _NOT_WRITTEN,
    "source": _written("Invented: where the bare one comes from."),
    "terms_named": [],
}
_UNWRITTEN = {
    "name": "invented_unwritten", "plain_name": _NOT_WRITTEN,
    "meaning": "Invented: a form alone.", "measures": _NOT_WRITTEN,
    "high": _NOT_WRITTEN, "low": _NOT_WRITTEN, "misleads": _NOT_WRITTEN,
    "source": _NOT_WRITTEN, "terms_named": [],
}
_LONGEST = {
    **_MARGIN, "name": "invented_longest",
    "plain_name": _written("Invented margin with a name that runs on " * 3),
    **{part: _written(_LONG, _quoted(_LONG, _PAPER + ", " + "x" * 200))
       for part in ("measures", "high", "low", "misleads", "source")},
}

_CATALOGUE = {
    "metrics": [_BARE, _MARGIN, _UNWRITTEN, _LONGEST],
    "settings": [{
        "name": "invented_years", "plain_name": _written("Invented years"),
        "meaning": _written("Invented: how many years are read."),
        "source": _NONE}],
    "concepts": [
        {"concept": "bare_line", "plain_name": _NOT_WRITTEN,
         "what_it_is": _NOT_WRITTEN},
        {"concept": "costs_of_sale", "plain_name": _written("Cost of sales"),
         "what_it_is": _written("Invented: what the goods cost.")}],
    "terms": [
        {"name": "price", "term": "price",
         "explanation": _written("Invented: what is asked."),
         "source": _written("The tool's own words on price.")},
        {"name": "half", "term": "half told",
         "explanation": _written("Invented: told by half."),
         "source": _NOT_WRITTEN},
        {"name": "blank", "term": "blank term",
         "explanation": _NOT_WRITTEN, "source": _NOT_WRITTEN},
        {"name": "sales", "term": "sales",
         "explanation": _written("Invented: what was sold."),
         "source": _written("A book, which has ",
                            _quoted("sold goods", _BOOK), ".")}],
    "reasons": [
        {"name": "no_amount", "account": _written(
            "Invented: the longer account of no amount."), "shapes": []},
        {"name": "no_price", "account": _written("Invented: of any price."),
         "shapes": [
             {"name": "not_asked",
              "account": _written("Invented: of a price not asked for.")},
             {"name": "too_old", "account": _NOT_WRITTEN}]},
        {"name": "declined", "account": _written("Invented: of any refusal."),
         "shapes": []},
        {"name": "curt", "account": _NONE, "shapes": []},
        {"name": "awaited", "account": _NOT_WRITTEN, "shapes": []}],
    "conditions": [
        {"name": "by_zero",
         "account": _written("Invented: of a division by zero.")}],
}

_PARTS = list(view_account.PARTS.values()) + [view_account.FORM]


def _value(written, shorter, another, *notes):
    return {"state": "value",
            "figure": {"written": written, "shorter": shorter,
                       "states_another_number": another},
            "notes": [{"note": "stated_otherwise", "shape": "other_sign",
                       "said": said} for said in notes]}


def _absent(*reasons):
    return {"state": "absent", "reasons": list(reasons)}


_NO_AMOUNT = {"reason": "no_amount",
              "said": _written("Invented: an amount is missing.")}
_NO_PRICE = {"reason": "no_price", "shape": "not_asked",
             "said": _written("Invented: no ", _term("price", "price"),
                              " was asked for, nor any ",
                              _term("sales", "sales"), ".")}


def _under(item):
    yield item
    for child in item.childItems():
        yield from _under(child)


def _seen(item, name):
    return [found for found in _under(item)
            if found.objectName() == name and found.isVisible()]


def _says(item, name):
    return [found.property("text") for found in _seen(item, name)]


def _texts(item):
    """Every text under an item, seen or not, a field that holds one too."""
    return [found for found in _under(item)
            if found.inherits("QQuickText")
            or found.inherits("QQuickTextInput")]


def _asked(item, question):
    """What QML answers of an item: PySide6 hands back no enumeration of Qt
    Quick's."""
    answer, undefined = QQmlExpression(
        qmlContext(item), item, question).evaluate()
    return None if undefined else answer


def _pointer(view, kind, at, button, held):
    QCoreApplication.sendEvent(view, QMouseEvent(
        kind, at, QPointF(view.mapToGlobal(at.toPoint())), button, held,
        Qt.KeyboardModifier.NoModifier))


def _press(view, item):
    """Presses and lets go in the middle of an item, as a pointer does."""
    at = item.mapToScene(item.boundingRect().center())
    _pointer(view, QEvent.Type.MouseButtonPress, at, _HELD, _HELD)
    _pointer(view, QEvent.Type.MouseButtonRelease, at, _HELD, _FREE)


def _turn_the_wheel(view, item, at_ms):
    """Turns a wheel once over an item, so that what it holds moves up. Qt
    passes over a turn that came at the same time as the last."""
    at = item.mapToScene(item.boundingRect().center())
    turned = QWheelEvent(
        at, QPointF(view.mapToGlobal(at.toPoint())), QPoint(0, 0),
        QPoint(0, -_A_FAST_TURN), _FREE, Qt.KeyboardModifier.NoModifier,
        Qt.ScrollPhase.NoScrollPhase, False)
    turned.setTimestamp(at_ms)
    QCoreApplication.sendEvent(view, turned)


def _strike(view, key, text="", held=Qt.KeyboardModifier.NoModifier):
    for kind in (QEvent.Type.KeyPress, QEvent.Type.KeyRelease):
        QCoreApplication.sendEvent(view, QKeyEvent(kind, key, held, text))


class WordsTest(unittest.TestCase):

    def test_its_model_says_which_view_it_is_and_that_no_figure_is_told(self):
        words = view_account.View()

        self.assertEqual(words.name, "A figure's account")
        self.assertEqual(words.name, view_account.NAME)
        self.assertEqual(words.says, view_account.SAYS)
        self.assertIs(words.told, False)
        self.assertIs(words.explains, False)
        self.assertEqual(words.figure, "")
        self.assertEqual(
            [words.about, words.outcomeRows, words.parts, words.terms],
            [[], [], [], []])

    def test_no_word_of_the_view_s_own_is_blank_or_states_a_number(self):
        own = [value for name, value in vars(view_account).items()
               if name.isupper() and isinstance(value, str)]
        own += view_account.PARTS.values()

        self.assertIn(view_account.SAYS, own)
        for text in own:
            self.assertTrue(text.strip())
            self.assertFalse(any(letter.isdigit() for letter in text), text)


class _InAMode:
    """The view's tests, which each mode runs."""

    maxDiff = None
    mode = None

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
        self.model = view_account.View(catalogue=_CATALOGUE)
        self.open(self.model)

    def open(self, model, tall=lambda height: height):
        """Opens a window on the list, as it opens for a person, or as tall as
        is given of that."""
        self.view = window.load(account=model)
        # Each of Qt's errors names the file it is in, and is said whole.
        errors = [error.toString() for error in self.view.errors()]
        self.assertEqual(errors, [], "\n".join(errors))
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        self.account = self.found(_VIEW)
        self.place = self.found(_PLACE)
        self.look = self.view.rootObject().findChild(QObject, "look")
        self.assertTrue(self.look.setProperty("mode", self.mode.value))
        self.view.resize(self.view.width(), tall(self.view.height()))
        self.view.show()
        self.settle()

    def tearDown(self):
        said = [text for category, text in self.messages
                # Qt's own notices, such as a font it looked up where no
                # screen is, come under a category of Qt's. What a QML file
                # gets wrong does not.
                if not category.startswith("qt.")]
        self.assertEqual(said, [])

    def settle(self):
        # Held and stopped: were this loop ended early, a timer left running
        # would end the next one early too.
        ends = QTimer()
        ends.setSingleShot(True)
        ends.setInterval(_SETTLE_MS)
        ends.timeout.connect(self.app.quit)
        ends.start()
        self.app.exec()
        ends.stop()
        self.assertFalse(self.view.grabWindow().isNull())

    def found(self, name):
        item = self.view.rootObject().findChild(QQuickItem, name)
        self.assertIsNotNone(item, name)
        return item

    def part(self, name):
        """A thing of the view's own, which another view may have by the same
        name."""
        item = self.account.findChild(QQuickItem, name)
        self.assertIsNotNone(item, name)
        return item

    def turn_until(self, holds, what):
        """Turns the event loop until a thing holds, and fails if it never
        does."""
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

    def tell(self, metric, *told):
        """Tells the view a figure and brings it into sight."""
        self.model.tell(metric, *told)
        self.show()

    def show(self):
        self.assertTrue(
            self.view.rootObject().setProperty("shown", self.place))
        self.turn_until(lambda: self.place.opacity() == 1, "never shown")
        self.settle()

    def rows(self):
        """Each row in sight, down the view: what stands to the left, and each
        stretch of words to the right."""
        return [(*_says(entry, "label"), _says(entry, "words"))
                for entry in _seen(self.account, "entry")]

    def colour(self, name):
        return self.look.property(name).name()

    def drawn(self, item):
        return item.property("color").name()

    def test_with_no_figure_told_it_shows_its_name_and_one_sentence(self):
        for handed_a_model in (True, False):
            with self.subTest(handed_a_model=handed_a_model):
                if not handed_a_model:
                    self.open(None)

                self.show()
                texts = _texts(self.account)
                self.assertTrue(all(text.isVisible() for text in texts))

                self.assertEqual(
                    [text.property("text") for text in texts],
                    [view_account.NAME, view_account.SAYS])
                for text in texts:
                    self.assertIs(
                        _asked(text, "textFormat === Text.PlainText"), True)
                self.assertFalse(self.account.findChild(
                    QQuickItem, "track").isVisible())
                self.assertIs(self.account.parentItem(), self.place)

    def test_it_is_reached_from_the_frame(self):
        self.assertFalse(self.account.isVisible())
        self.assertIs(self.found(_TO).property("chosen"), False)

        _press(self.view, self.found(_TO))

        self.turn_until(
            lambda: (self.place.opacity() == 1
                     and not self.found("listPlace").isVisible()),
            "the view never came to be the one shown")
        self.assertTrue(self.account.isVisible())
        self.assertIs(self.found(_TO).property("chosen"), True)

    def test_the_parts_stand_in_order_as_handed(self):
        self.tell("invented_margin")

        self.assertEqual(_says(self.account, "name"), ["Invented margin"])
        self.assertEqual(self.rows()[:len(_PARTS)], [
            ("What it measures", [_MARKED_UP + "What is left of sales."]),
            ("A high figure", ["Invented: a high one."]),
            ("A low figure", ["Invented: a low one."]),
            ("Where it misleads", [_QUOTING_SHOWN]),
            ("Where it comes from", ["The tool's own, “as said”*."]),
            (view_account.FORM, ["Invented: one amount over another."])])
        self.assertEqual(_says(self.account, "says"), [])
        for words in _seen(self.account, "words")[:len(_PARTS)]:
            self.assertEqual(self.drawn(words), self.colour("ink"))

    def test_with_no_outcome_nothing_stands_where_a_figure_would(self):
        self.tell("invented_margin")

        self.assertEqual(_seen(self.account, "figure"), [])
        self.assertEqual(_seen(self.account, "figureWords"), [])
        labels = [row[0] for row in self.rows()]
        self.assertEqual(labels[:len(_PARTS)], _PARTS)

    def test_a_part_not_written_is_said_to_be_so(self):
        self.tell("invented_unwritten")

        (title,) = _seen(self.account, "name")
        self.assertEqual(
            title.property("text"),
            view_list.NAME_NOT_WRITTEN.format(name="invented_unwritten"))
        self.assertEqual(self.drawn(title), self.colour("absentInk"))
        self.assertEqual(self.rows(), [
            *((label, [view_account.NOT_WRITTEN])
              for label in view_account.PARTS.values()),
            (view_account.FORM, ["Invented: a form alone."])])
        for words in _seen(self.account, "words")[:-1]:
            self.assertEqual(self.drawn(words), self.colour("absentInk"))

    def test_an_entry_with_no_term_has_no_heading_for_them(self):
        self.tell("invented_bare")

        self.assertEqual([row[0] for row in self.rows()], _PARTS)
        self.assertEqual(_seen(self.account, "termsHeading"), [])

    def test_a_figure_stands_whole_and_says_what_is_shown_elsewhere(self):
        for written, shorter, another, form in (
                ("0.08414999", "0.0841", True, view_account.ROUNDED),
                ("0.07100", "0.0710", False, view_account.SAME),
                *((longest, "0.000", True, view_account.ROUNDED)
                  for longest in _LONGEST_FIGURES)):
            with self.subTest(written=written):
                self.tell("invented_margin",
                          _value(written, shorter, another), _YEAR, _COMPANY)

                (figure,) = _seen(self.account, "figure")
                self.assertEqual(figure.property("text"), written)
                self.assertEqual(self.drawn(figure), self.colour("ink"))
                (words,) = _says(self.account, "figureWords")
                self.assertEqual(words, " ".join((
                    form.format(shorter=shorter),
                    view_account.CAN_BE_COPIED)))
                self.assertGreaterEqual(
                    figure.width(), figure.property("contentWidth"))
                self.assertLessEqual(
                    figure.mapToScene(QPointF(figure.width(), 0)).x(),
                    self.part("track").mapToScene(QPointF(0, 0)).x())
                self.assertEqual(self.rows()[:3], [
                    (view_account.COMPANY, [_COMPANY]),
                    (view_company.CLOSES, [_YEAR]),
                    ("What it measures",
                     [_MARKED_UP + "What is left of sales."])])
        self.assertNotEqual(view_account.ROUNDED, view_account.SAME)

    def test_a_figure_can_be_selected_and_copied_and_not_changed(self):
        self.tell("invented_margin", _value("0.08414999", "0.0841", True))
        (figure,) = _seen(self.account, "figure")
        self.app.clipboard().clear()
        top, middle = (figure.mapToScene(QPointF(0, 0)),
                       QPointF(0, figure.height() / 2))
        start, end = (top + middle + QPointF(1, 0),
                      top + middle + QPointF(figure.width() + 20, 0))

        _pointer(self.view, QEvent.Type.MouseButtonPress, start, _HELD, _HELD)
        for share in (0.3, 0.6, 1):
            _pointer(self.view, QEvent.Type.MouseMove,
                     start + (end - start) * share, _FREE, _HELD)
        _pointer(self.view, QEvent.Type.MouseButtonRelease, end, _HELD, _FREE)
        self.assertEqual(figure.property("selectedText"), "0.08414999")
        _strike(self.view, Qt.Key.Key_C,
                held=Qt.KeyboardModifier.ControlModifier)
        self.assertEqual(self.app.clipboard().text(), "0.08414999")

        _strike(self.view, Qt.Key.Key_7, "7")
        _strike(self.view, Qt.Key.Key_Backspace)
        self.assertEqual(figure.property("text"), "0.08414999")

    def test_an_absence_has_each_reason_and_its_longer_account(self):
        self.tell("invented_bare", _absent(_NO_AMOUNT, _NO_PRICE), _YEAR,
                  _COMPANY)

        self.assertEqual(_seen(self.account, "figure"), [])
        self.assertEqual(self.rows()[2:5], [
            (view_account.WHY_ABSENT,
             ["Invented: an amount is missing.",
              "Invented: the longer account of no amount."]),
            ("", ["Invented: no price was asked for, nor any sales.",
                  "Invented: of a price not asked for."]),
            ("What it measures", ["Invented: what the bare one measures."])])
        first, account = _seen(
            _seen(self.account, "entry")[2], "words")
        self.assertEqual(self.drawn(first), self.colour("absentInk"))
        self.assertEqual(self.drawn(account), self.colour("ink"))

    def test_the_account_nearest_to_a_reason_is_the_one_shown(self):
        said = _written("Invented: none.")
        for reason, account in (
                ({"reason": "declined", "condition": "by_zero"},
                 ["Invented: of a division by zero."]),
                ({"reason": "no_price", "shape": "too_old"},
                 ["Invented: of any price."]),
                ({"reason": "curt"}, []),
                ({"reason": "awaited"}, [view_account.ACCOUNT_NOT_WRITTEN])):
            with self.subTest(reason=reason):
                self.tell("invented_bare", _absent({**reason, "said": said}))

                self.assertEqual(
                    self.rows()[0],
                    (view_account.WHY_ABSENT, ["Invented: none.", *account]))

    def test_a_reason_not_written_is_words_and_a_shared_account_is_once(self):
        self.tell("invented_bare", _absent(
            _NO_AMOUNT, {**_NO_AMOUNT, "said": _NOT_WRITTEN}))

        self.assertEqual(self.rows()[:2], [
            (view_account.WHY_ABSENT,
             ["Invented: an amount is missing.",
              "Invented: the longer account of no amount."]),
            ("", [view_list.REASON_NOT_WRITTEN])])

    def test_a_note_has_its_sentence(self):
        self.tell("invented_bare", _value(
            "0.0841", "0.0841", False,
            _written("Invented note: a ", _term("price", "price"), "."),
            _NOT_WRITTEN))

        self.assertEqual(len(_seen(self.account, "figure")), 1)
        self.assertEqual(self.rows()[:2], [
            (view_account.NOTED, ["Invented note: a price."]),
            ("", [view_list.NOTE_NOT_WRITTEN])])
        # And a term it names is explained with the entry's.
        self.assertEqual([row[0] for row in self.rows()][-1], "price")

    def test_each_term_named_is_shown_once_in_the_order_handed(self):
        self.tell("invented_margin", _absent(_NO_PRICE))

        self.assertEqual(
            _says(self.account, "termsHeading"), [view_account.TERMS])
        self.assertEqual(self.rows()[1 + len(_PARTS):], [
            ("sales", ["Invented: what was sold.",
                       "A book, which has “sold goods”*."]),
            ("Cost of sales", ["Invented: what the goods cost."]),
            ("blank term", [view_account.TERM_NOT_WRITTEN]),
            ("Invented bare figure",
             ["Invented: what the bare one measures.",
              "Invented: where the bare one comes from."]),
            ("Invented years", ["Invented: how many years are read."]),
            (view_list.NAME_NOT_WRITTEN.format(name="bare_line"),
             [view_account.TERM_NOT_WRITTEN]),
            ("half told", ["Invented: told by half.",
                           view_account.SOURCE_NOT_WRITTEN]),
            # Named by the reason alone, and so after the entry's.
            ("price", ["Invented: what is asked.",
                       "The tool's own words on price."])])
        sales = _seen(self.account, "entry")[1 + len(_PARTS)]
        explained, source = _seen(sales, "words")
        self.assertEqual(_says(sales, "over"), [view_account.TERM_SOURCE])
        self.assertEqual(self.drawn(explained), self.colour("ink"))
        self.assertEqual(self.drawn(source), self.colour("quietInk"))

    def test_a_passage_quoted_is_told_apart_and_says_where_it_stands(self):
        self.tell("invented_margin")

        (misleads,) = [entry for entry in _seen(self.account, "entry")
                       if _says(entry, "label") == ["Where it misleads"]]
        self.assertEqual(_says(misleads, "words"), [_QUOTING_SHOWN])
        # Each place once, by the sign that stands after what it is of.
        self.assertEqual(
            _says(misleads, "quotedFrom"), [view_account.QUOTED_FROM])
        self.assertEqual(
            list(zip(_says(misleads, "sign"), _says(misleads, "where"),
                     strict=True)),
            [("*", _BOOK), ("†", _PAPER)])
        (words,), signs = _seen(misleads, "words"), _seen(misleads, "sign")
        self.assertLess(
            words.mapToScene(QPointF(0, words.height())).y(),
            signs[0].mapToScene(QPointF(0, 0)).y())
        for sign, where in zip(signs, _seen(misleads, "where"), strict=True):
            self.assertEqual(sign.mapToScene(QPointF(0, 0)).y(),
                             where.mapToScene(QPointF(0, 0)).y())
        # A part that quotes nothing says nothing of a place.
        (high,) = [entry for entry in _seen(self.account, "entry")
                   if _says(entry, "label") == ["A high figure"]]
        self.assertEqual(_seen(high, "quotedFrom"), [])

    def test_no_two_places_of_one_part_share_a_sign(self):
        places = [f"Invented place {at}" for at in range(15)]
        catalogue = {**_CATALOGUE, "metrics": [{**_BARE, "low": _written(
            *(_quoted("so", place) for place in places))}]}
        self.model = view_account.View(catalogue=catalogue)
        self.open(self.model)
        self.tell("invented_bare")

        signs = _says(self.account, "sign")

        self.assertEqual(_says(self.account, "where"), places)
        self.assertEqual(len(set(signs)), len(places))
        self.assertIn(
            "".join("“so”" + sign for sign in signs),
            _says(self.account, "words"))

    def test_every_text_is_plain_and_whole_and_no_wider_than_the_measure(self):
        measure = self.look.property("measure")
        for metric, outcome in (
                ("invented_margin", _absent(_NO_AMOUNT, _NO_PRICE)),
                ("invented_longest", _value("0.1", "0.100", False, _QUOTING))):
            self.tell(metric, outcome, _YEAR, _COMPANY)
            for text in _texts(self.account):
                if not text.isVisible() or text.inherits("QQuickTextInput"):
                    continue
                with self.subTest(text=text.property("text")):
                    self.assertIs(
                        _asked(text, "textFormat === Text.PlainText"), True)
                    self.assertIs(
                        _asked(text, "elide === Text.ElideNone"), True)
                    self.assertIs(text.property("truncated"), False)
                    self.assertFalse(text.property("clip"))
                    self.assertLessEqual(text.width(), measure)
                    self.assertLessEqual(
                        text.property("contentWidth"), text.width())
                    self.assertGreaterEqual(
                        text.height(), text.property("contentHeight"))
        # The longest runs to the measure, and so was held by it.
        self.assertEqual(
            max(text.width() for text in _seen(self.account, "words")),
            measure)

    def assert_foot_is_read(self):
        """Holds that the last text stands wholly in sight."""
        last = [text for text in _texts(self.account) if text.isVisible()][-1]
        top = last.mapToItem(self.account, QPointF(0, 0)).y()
        self.assertGreaterEqual(top, 0)
        self.assertLessEqual(top + last.height(), self.account.height())

    def longest_at_each_height(self):
        """Opens the longest entry in a window as it opens, and then in one
        of half that height."""
        whole = self.look.property("windowHeight")
        for height in (whole, whole // 2):
            self.model = view_account.View(catalogue=_CATALOGUE)
            self.open(self.model, lambda _, height=height: height)
            self.assertEqual(self.view.rootObject().height(), height)
            self.tell("invented_longest")
            self.assertEqual(self.part("sheet").property("contentY"), 0)
            yield height

    def test_the_longest_is_read_to_its_foot_with_a_wheel(self):
        for _ in self.longest_at_each_height():
            sheet = self.part("sheet")
            for turn in range(_TURNS):
                _turn_the_wheel(self.view, sheet, (1 + turn) * _BETWEEN_MS)
                self.turn_until(
                    lambda: not sheet.property("moving"), "it never stood")
            self.assertIs(_asked(sheet, "atYEnd"), True)
            self.assert_foot_is_read()

    def test_the_longest_is_read_to_its_foot_with_the_track(self):
        for _ in self.longest_at_each_height():
            track = self.part("track")
            self.assertTrue(track.isVisible())
            foot = track.mapToScene(
                QPointF(track.width() / 2, track.height() - 1))
            _pointer(self.view, QEvent.Type.MouseButtonPress, foot,
                     _HELD, _HELD)
            self.settle()
            _pointer(self.view, QEvent.Type.MouseButtonRelease, foot,
                     _HELD, _FREE)
            self.settle()
            self.assert_foot_is_read()

    def test_another_figure_told_takes_the_place_of_the_last(self):
        self.tell("invented_margin", _value("0.0841", "0.0841", False,
                                            _written("Invented note.")),
                  _YEAR, _COMPANY)

        self.tell("invented_bare")

        self.assertEqual(_says(self.account, "name"), ["Invented bare figure"])
        self.assertEqual(_seen(self.account, "figure"), [])
        self.assertEqual([row[0] for row in self.rows()], _PARTS)

    def test_a_figure_forgotten_leaves_the_view_as_it_opened(self):
        self.assertIs(self.model.explains, True)
        self.tell("invented_margin", _absent(_NO_AMOUNT), _YEAR, _COMPANY)

        self.model.forget()
        self.settle()

        self.assertEqual(
            [text.property("text") for text in _texts(self.account)
             if text.isVisible()], [view_account.NAME, view_account.SAYS])

    def test_another_figure_told_is_read_from_its_top(self):
        self.tell("invented_longest", _absent(_NO_AMOUNT))
        sheet = self.part("sheet")
        self.assertTrue(sheet.setProperty("contentY", 100.0))
        self.settle()
        self.assertEqual(sheet.property("contentY"), 100)

        # As long as the last, so that nothing else leads back to the top.
        self.tell("invented_longest")

        self.assertEqual(sheet.property("contentY"), 0)


class LightTest(_InAMode, unittest.TestCase):

    mode = Qt.ColorScheme.Light


class DarkTest(_InAMode, unittest.TestCase):

    mode = Qt.ColorScheme.Dark


if __name__ == "__main__":
    unittest.main()
