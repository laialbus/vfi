"""The page of samples of the look: what it is handed, and what holds it.

Every company, name, ticker, date, figure and sentence below is invented, to
show the look alone. Nothing here is read from a filing, a store or the engine.

Run by the tests' runner, this file opens nothing a person must watch. Started
by a person, from `shell/`, it opens the page:

    .venv/bin/python -m tests.test_samples

The page opens in the mode the system states, light or dark, and a press on
its second line shows it in the other for as long as it is open.
"""

import sys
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
    QColor,
    QFontMetricsF,
    QGuiApplication,
    QKeyEvent,
    QMouseEvent,
)
from PySide6.QtQml import QQmlExpression, qmlContext
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import window

_SETTLE_MS = 200
_LOOK_EVERY_MS = 10
_GIVE_UP_AFTER_MS = 10_000

# How far a background may be from standing with one room on every side.
_A_PIXEL = 1

# Qt sets a thing that is centred on a whole pixel, so its centre may stand
# this far from the centre it was given.
_HALF_A_PIXEL = 0.5

# The words of the things shown at rest and under a pointer, in their order.
_RESTING_KINDS = ("view", "press", "title", "company", "absence", "hint")

# How many steps the page is scrolled by under a pointer that is still.
_SCROLLS = 40

# How many of one digit are measured in a row.
_MANY = 20

# How far a colour as drawn may be from the one worked out, in each part, and
# how far past a round corner, in pixels, the drawing softens its edge.
_A_STEP_OF_COLOUR = 2
_PAST_A_CORNER = 2.5


def _figure(text, rounded=True, noted_sign=False, noted_size=False):
    """A cell that holds a figure: its form, and what stands beside it."""
    return {"text": text, "absent": False, "rounded": rounded,
            "notedSign": noted_sign, "notedSize": noted_size}


def _absence(sentence):
    """A cell whose figure is absent: the reason, in words."""
    return {"text": sentence, "absent": True, "rounded": False,
            "notedSign": False, "notedSize": False}


def _year(closes, form, steps, below=False):
    """A year of a trend that has a figure: its form and its place."""
    return {"closes": closes, "absent": False, "form": form, "steps": steps,
            "below": below}


def _absent_year(closes):
    """A year of a trend with no figure, and so no form and no place."""
    return {"closes": closes, "absent": True}


# The count of steps the trend's places below were made to: the farthest
# figure from the zero line stands this many steps from it.
_TREND_STEPS = 24

# The longest form the page is handed. The engine writes a large number whole.
_LONGEST_FORM = "-1,234,567,890"

SAMPLES = {
    "notice": (
        "A page of samples of the look. Every company, name, ticker, date, "
        "figure and sentence on it is invented. Nothing here is read from a "
        "filing, a store or the engine."),
    "lightOrDark": "Show this invented page in the other mode, light or dark",
    "resting": {
        "heading": "Where a pointer rests, over invented things",
        "stand": ["At rest", "Under a pointer",
                  "A proposal: the same with a lighter edge inside"],
        "view": "An invented view that is open",
        "press": "An invented thing to press",
        "title": "An invented measure to rank by",
        "company": "Invented Fir Mills, picked",
        "absence": "None was read.",
        "hint": "An invented field to type in",
    },
    "type": {
        "heading": "Four kinds of text, over invented words",
        "aHeadingName": "A heading",
        "aHeading": "An invented heading",
        "aLabelName": "A label",
        "aLabel": "An invented column's title",
        "aFigureName": "A figure",
        "aFigure": "1,234.5",
        "aNoteName": "A note",
        "aNote": "An invented remark on an invented figure.",
    },
    "rows": {
        "titles": {
            "place": "Place",
            "name": "Invented company",
            "ticker": "Invented ticker",
            "score": "Score",
            "figures": ["First measure", "Second measure", "Third measure"],
        },
        "digits": (
            "Invented: a figure followed by this mark is shown rounded, to "
            "three digits."),
        "groups": [
            {
                "heading": "A row, invented, and one with the longest forms",
                "titled": True,
                "rows": [
                    {
                        "place": _figure("17", rounded=False),
                        "name": "Invented Alder Works",
                        "ticker": "INVENTED-A",
                        "score": _figure("0.622"),
                        "figures": [_figure("8.41%"), _figure("0.433"),
                                    _figure("1.52")],
                        "notes": [],
                    },
                    {
                        "place": _figure("4,902", rounded=False),
                        "name": "Invented Birch and Cedar Holdings",
                        "ticker": "INVENTED-B",
                        "score": _figure("0.000184"),
                        "figures": [_figure(_LONGEST_FORM, rounded=False),
                                    _figure("-0.00000312"),
                                    _figure("12,345.6%")],
                        "notes": [],
                    },
                ],
            },
            {
                "heading": "An absence, invented",
                "titled": False,
                "rows": [
                    {
                        "place": _absence("Listed apart."),
                        "name": "Invented Dogwood Mills",
                        "ticker": "INVENTED-D",
                        "score": _absence("Not scored."),
                        "figures": [_figure("3.10%"),
                                    _absence("No year was read."),
                                    _absence("Nothing to divide by.")],
                        "notes": [],
                    },
                ],
            },
            {
                "heading": "A noted figure, invented",
                "titled": False,
                "rows": [
                    {
                        "place": _figure("203", rounded=False),
                        "name": "Invented Elm Stores",
                        "ticker": "INVENTED-E",
                        "score": _figure("0.471"),
                        "figures": [_figure("6.00%", noted_sign=True),
                                    _figure("90.0%", noted_size=True),
                                    _figure("2.75")],
                        "notes": [
                            {
                                "ofSign": True,
                                "sentence": (
                                    "Invented: this report also gives a "
                                    "second profit figure, and one of the "
                                    "two is a loss."),
                            },
                            {
                                "ofSign": False,
                                "sentence": (
                                    "Invented: this report also gives a "
                                    "second profit figure, of another size."),
                            },
                        ],
                    },
                ],
            },
        ],
    },
    "trend": {
        "heading": "A trend, invented: a column for each year, from a zero "
                   "line",
        # How many steps tall the plot is, and how many of them the zero line
        # stands from its foot.
        "tall": 30,
        "line": 6,
        "years": [
            _year("2001-12-31", "0.0312", 9),
            _year("2002-12-31", "0.0518", 15),
            _year("2003-12-31", "-0.0207", 6, below=True),
            _absent_year("2004-12-31"),
            _year("2005-12-31", "0.0829", _TREND_STEPS),
            _year("2006-12-31", "0.0774", 22),
        ],
        "reason": (
            "Invented: the year marked on the line has no figure, because "
            "its invented report states none."),
    },
    "change": {
        "heading": "A change of view, invented",
        "press": "Change the invented view",
        "first": "The first invented view stands here.",
        "second": "The second invented view stands here.",
    },
    "field": {
        "heading": "A field, which checks nothing typed in it",
        "hint": "Type an invented word here",
    },
}


def _cells(row):
    return [row["place"], row["score"], *row["figures"]]


def _all_rows():
    return [row for group in SAMPLES["rows"]["groups"]
            for row in group["rows"]]


def _under(item):
    """An item and every item under it, in the order they are laid out."""
    yield item
    for child in item.childItems():
        yield from _under(child)


def _named(item, name):
    return [found for found in _under(item) if found.objectName() == name]


def _texts(item):
    return [found for found in _under(item) if found.inherits("QQuickText")]


def _asked(item, question):
    """What QML answers of an item: PySide6 hands back no enumeration of
    Qt Quick's, so a property that holds one is asked about there."""
    answer, undefined = QQmlExpression(
        qmlContext(item), item, question).evaluate()
    return None if undefined else answer


def _colours(look):
    """Each colour of the look, by its name, as Qt hands it."""
    properties = [look.metaObject().property(at)
                  for at in range(look.metaObject().propertyCount())]
    return {found.name(): look.property(found.name())
            for found in properties if found.typeName() == "QColor"}


def _holds_a_digit(text):
    return any(letter.isdigit() for letter in text)


def _features(text):
    """What a text asks of its family, by each tag it names."""
    font = text.property("font")
    return {bytes(tag.toString()).decode(): font.featureValue(tag)
            for tag in font.featureTags()}


def _set_in(text):
    """The family, the size and the weight a text is set in."""
    font = text.property("font")
    return font.family(), font.pixelSize(), font.weight()


def _laid_out(item):
    """The things under an item that take room in it, in their order. What
    makes its rows takes none, and is left out."""
    return [child for child in item.childItems()
            if child.isVisible() and child.height() > 0]


def _press(view, item):
    """Presses and lets go in the middle of an item, as a pointer does."""
    at = item.mapToScene(item.boundingRect().center())
    for kind, held in (
            (QEvent.Type.MouseButtonPress, Qt.MouseButton.LeftButton),
            (QEvent.Type.MouseButtonRelease, Qt.MouseButton.NoButton)):
        QCoreApplication.sendEvent(view, QMouseEvent(
            kind, at, QPointF(view.mapToGlobal(at.toPoint())),
            Qt.MouseButton.LeftButton, held,
            Qt.KeyboardModifier.NoModifier))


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
    """Where each sign of a resting pointer in sight under an item stands, but
    for those of the sample that shows what one looks like."""
    shown = [sign for kinds in _named(item, "kinds")
             for sign in _named(kinds, "answer")]
    return [found.mapRectToScene(found.boundingRect())
            for found in _under(item)
            if found.objectName() == "answer" and found.isVisible()
            and found.childItems() and found not in shown]


def _drawn(was, now, near):
    """The edges of what one picture shows and another does not, near a place:
    the left, the top, the right and the bottom."""
    near = near.toAlignedRect().intersected(now.rect())
    other = [(x, y) for x in range(near.left(), near.right() + 1)
             for y in range(near.top(), near.bottom() + 1)
             if was.pixel(x, y) != now.pixel(x, y)]
    across, down = zip(*other)
    return min(across), min(down), max(across) + 1, max(down) + 1


def _type(view, key, text=""):
    for kind in (QEvent.Type.KeyPress, QEvent.Type.KeyRelease):
        QCoreApplication.sendEvent(view, QKeyEvent(
            kind, key, Qt.KeyboardModifier.NoModifier, text))


class _Heard(QObject):
    """Keeps what a field says was entered."""

    def __init__(self):
        super().__init__()
        self.entered = []

    def hear(self, typed):
        self.entered.append(typed)


class SamplesTest(unittest.TestCase):
    """The page in the light mode. Every test sets the mode it is of, and
    none rests on what the machine it runs on states."""

    maxDiff = None

    MODE = Qt.ColorScheme.Light
    OTHER_MODE = Qt.ColorScheme.Dark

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
        self.view = window.load_samples(SAMPLES)
        # Each of Qt's errors names the file it is in, and is said whole.
        errors = [error.toString() for error in self.view.errors()]
        self.assertEqual(errors, [], "\n".join(errors))
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        self.page = self.view.rootObject()
        self.look = self.page.findChild(QObject, "look")
        self.assertTrue(self.look.setProperty("mode", self.MODE.value))
        self.view.show()
        self.settle()

    def settle(self):
        """Turns the event loop, then draws: a view lays out as it draws."""
        settled = QTimer()
        settled.setSingleShot(True)
        settled.setInterval(_SETTLE_MS)
        settled.timeout.connect(self.app.quit)
        settled.start()
        self.app.exec()
        settled.stop()
        self.assertFalse(self.view.grabWindow().isNull())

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

    def said_by_the_qml(self):
        # Qt's own notices, such as a font it looked up where no screen is,
        # come under a category of Qt's. What a QML file gets wrong does not.
        return [text for category, text in self.messages
                if not category.startswith("qt.")]

    def shown(self):
        """Every text the page shows, in the order it is laid out."""
        return [text.property("text") for text in _texts(self.page)
                if text.isVisible()]

    def of_a_cell(self, cell):
        """The texts a cell shows: a figure and the signs after it, or the
        words of an absence."""
        if cell["absent"]:
            return [cell["text"]]
        return [
            cell["text"],
            *([self.look.property("signRounded")] if cell["rounded"] else []),
            *([self.look.property("signOtherSign")]
              if cell["notedSign"] else []),
            *([self.look.property("signOtherSize")]
              if cell["notedSize"] else []),
        ]

    def of_a_note(self, note):
        """The sign a note's line begins with: the one its figure carries."""
        return self.look.property(
            "signOtherSign" if note["ofSign"] else "signOtherSize")

    def handed(self, turned=False):
        """Every text the page was handed, in the order handed, with the
        look's own sign wherever a cell, a note or the line on the digits
        shown is handed one."""
        texts = [SAMPLES["notice"], SAMPLES["lightOrDark"],
                 SAMPLES["resting"]["heading"]]
        for stands in SAMPLES["resting"]["stand"]:
            texts += [stands, *(
                SAMPLES["resting"][kind] for kind in _RESTING_KINDS
                # The proposal leaves the field out.
                if (stands, kind) != (SAMPLES["resting"]["stand"][-1],
                                      "hint"))]
        texts += SAMPLES["type"].values()
        titles = SAMPLES["rows"]["titles"]
        for group in SAMPLES["rows"]["groups"]:
            texts.append(group["heading"])
            if group["titled"]:
                texts += [titles["place"], titles["name"], titles["ticker"],
                          titles["score"], *titles["figures"]]
            for row in group["rows"]:
                texts += self.of_a_cell(row["place"])
                texts += [row["name"], row["ticker"]]
                texts += self.of_a_cell(row["score"])
                for figure in row["figures"]:
                    texts += self.of_a_cell(figure)
                for note in row["notes"]:
                    texts += [self.of_a_note(note), note["sentence"]]
            if group["titled"]:
                texts += [self.look.property("signRounded"),
                          SAMPLES["rows"]["digits"]]
        trend = SAMPLES["trend"]
        texts.append(trend["heading"])
        for year in trend["years"]:
            if not year["absent"]:
                texts.append(year["form"])
            texts.append(year["closes"])
        texts.append(trend["reason"])
        change = SAMPLES["change"]
        texts += [change["heading"], change["press"],
                  change["second"] if turned else change["first"]]
        texts += [SAMPLES["field"]["heading"], SAMPLES["field"]["hint"]]
        return texts

    def in_mode(self, mode):
        """Each colour of the look in a mode, the look left as it was."""
        was = self.look.property("mode")
        self.assertTrue(self.look.setProperty("mode", mode.value))
        colours = _colours(self.look)
        self.assertTrue(self.look.setProperty("mode", was))
        return colours

    def colours_shown(self):
        """Each colour the page shows, in the order it is laid out: its
        ground's, each text's and each drawn thing's, and a selection's."""
        shown = []
        for item in _under(self.page):
            for bound in ("color", "selectionColor", "selectedTextColor"):
                colour = item.property(bound)
                if isinstance(colour, QColor):
                    shown.append(colour.name())
            if item.objectName() == "outline":
                shown.append(_asked(item, "border.color").name())
        return shown

    def test_the_page_loads_with_no_complaint(self):
        self.assertIsNotNone(self.look)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_page_is_in_the_mode_this_test_set(self):
        self.assertEqual(self.look.property("mode"), self.MODE.value)
        self.assertIs(
            self.look.property("dark"), self.MODE is Qt.ColorScheme.Dark)
        self.assertEqual(
            self.page.property("color"), self.look.property("ground"))
        self.assertEqual(_colours(self.look), self.in_mode(self.MODE))
        self.assertNotEqual(
            _colours(self.look), self.in_mode(self.OTHER_MODE))

    def test_a_press_shows_the_other_mode_and_a_second_the_first_again(self):
        (to_other,) = _named(self.page, "toOtherMode")
        here = self.in_mode(self.MODE)
        there = self.in_mode(self.OTHER_MODE)
        self.assertGreater(len(here), 0)
        self.assertEqual(sorted(here), sorted(there))
        for name in here:
            self.assertNotEqual(here[name], there[name], name)
        # In one mode no two colours share a value, so a colour shown is
        # told by its name in the look.
        named = {colour.name(): name for name, colour in here.items()}
        self.assertEqual(len(named), len(here))
        shown = self.colours_shown()
        self.assertGreater(len(shown), len(here))
        for colour in shown:
            self.assertIn(colour, named)
        was = [named[colour] for colour in shown]
        self.assertEqual(self.page.property("color"), here["ground"])
        self.assertIn(SAMPLES["lightOrDark"], self.shown())

        _press(self.view, to_other)
        self.settle()

        self.assertEqual(self.look.property("mode"), self.OTHER_MODE.value)
        self.assertEqual(
            self.colours_shown(), [there[name].name() for name in was])
        self.assertEqual(self.page.property("color"), there["ground"])
        self.assertEqual(self.shown(), self.handed())

        _press(self.view, to_other)
        self.settle()

        self.assertEqual(self.look.property("mode"), self.MODE.value)
        self.assertEqual(self.colours_shown(), shown)
        self.assertEqual(self.shown(), self.handed())
        self.assertEqual(self.said_by_the_qml(), [])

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

    def test_each_kind_of_thing_answers_a_resting_pointer(self):
        (sheet,) = _named(self.page, "sheet")
        (track,) = _named(self.page, "track")
        (field,) = _named(self.page, "field")
        rows = [row for row, _ in self.rows_shown()]
        titles = [title for title in _named(self.page, "title")
                  if title.isVisible()]
        picks = [title for title in titles if title.property("text")
                 in SAMPLES["rows"]["titles"]["figures"]]
        self.assertGreater(len(rows), 0)
        self.assertGreater(len(picks), 0)
        self.assertGreater(len(titles), len(picks))
        for thing in (*_named(self.page, "toOtherMode"),
                      *_named(self.page, "toChange"), *titles, *rows, field,
                      track):
            # Led into sight, as a person does.
            top = 0 if thing is track else thing.mapToItem(
                sheet.property("contentItem"), QPointF(0, 0)).y()
            sheet.setProperty("contentY", max(0, min(
                top - sheet.height() / 2,
                sheet.property("contentHeight") - sheet.height())))
            self.settle()
            with self.subTest(thing=thing.objectName()):
                if thing in titles and thing not in picks:
                    _rest(self.view, thing)
                    self.assertEqual(_signs(self.view.contentItem()), [])
                else:
                    # A row can be wider than the window: rest at its start.
                    self.assert_answers(thing, thing.mapToScene(
                        QPointF(1, thing.height() / 2)))
        self.assertEqual(self.said_by_the_qml(), [])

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

    def test_a_title_s_background_has_one_room_round_its_words(self):
        # Among the kinds, where it is shown and no pointer rests. The ground
        # is all there is round each but the background and the words.
        now = self.view.grabWindow()
        ground = now.copy()
        ground.fill(self.look.property("ground"))
        near = self.look.property("spaceClose") / 2
        for stands, name in zip(
                _named(self.page, "kinds")[1:], ("answer", "glass"),
                strict=True):
            (thing,) = _named(stands, "aTitle")
            (label,) = [text for text in _texts(thing) if text.isVisible()]
            words = label.mapRectToScene(label.boundingRect())
            (sign,) = [
                at for at in (
                    found.mapRectToScene(found.boundingRect())
                    for found in _named(stands, name) if found.isVisible())
                if at.intersects(words)]
            self.assert_rooms(
                words, (sign.left(), sign.top(), sign.right(), sign.bottom()),
                _drawn(ground, now, sign.adjusted(-near, -near, near, near)))

        # Over the sample rows, under a pointer.
        (sheet,) = _named(self.page, "sheet")
        picks = [title for title in _named(self.page, "title")
                 if title.isVisible() and title.property("text")
                 in SAMPLES["rows"]["titles"]["figures"]]
        self.assertGreater(len(picks), 0)
        sheet.setProperty("contentY", picks[0].mapToItem(
            sheet.property("contentItem"), QPointF(0, 0)).y()
            - sheet.height() / 2)
        self.settle()
        past = 2 * self.look.property("spaceNear")
        for title in picks:
            _leave(self.view)
            was = self.view.grabWindow()
            _rest(self.view, title)
            (sign,) = _signs(self.view.contentItem())
            self.assert_rooms(
                title.mapRectToScene(title.boundingRect()),
                (sign.left(), sign.top(), sign.right(), sign.bottom()),
                _drawn(was, self.view.grabWindow(),
                       sign.adjusted(-past, -past, past, past)))
        self.assertEqual(self.said_by_the_qml(), [])

    def test_each_kind_is_shown_at_rest_and_under_a_pointer_side_by_side(self):
        kinds = _named(self.page, "kinds")
        self.assertEqual(len(kinds), len(SAMPLES["resting"]["stand"]))
        names = ("aView", "aPress", "aTitle", "aRow", "aField", "aBar",
                 "aTrack")
        for which, (stands, rests, panes) in enumerate(zip(
                kinds, (0, len(names), 0), (0, 0, len(names) - 1),
                strict=True)):
            shown = [sign for sign in _named(stands, "answer")
                     if sign.isVisible() and sign.childItems()]
            self.assertEqual(len(shown), rests)
            self.assertEqual(
                len([pane for pane in _named(stands, "glass")
                     if pane.isVisible()]), panes)
            for name in names:
                (thing,) = _named(stands, name)
                self.assertIs(
                    thing.isVisible(), (name, panes > 0) != ("aField", True))
                # None of them answers a pointer or a press.
                self.assertFalse(thing.isEnabled())
                (same,) = _named(kinds[0], name)
                self.assertAlmostEqual(
                    thing.mapToItem(self.page, QPointF(0, 0)).y(),
                    same.mapToItem(self.page, QPointF(0, 0)).y())
                _rest(self.view, thing)
                self.assertEqual(_signs(self.view.contentItem()), [])
            if which == 0:
                for name, colour in (("picked", "chosenInk"),
                                     ("bed", None), ("thumb", None),
                                     ("outline", "ruleInk")):
                    shapes = _named(stands, name)
                    self.assertGreater(len(shapes), 0)
                    for shape in shapes:
                        if colour:
                            self.assert_round(
                                shape, self.look.property(colour))
                        else:
                            self.assertEqual(
                                shape.property("radius"),
                                self.look.property("roundness"))
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_row_is_left_as_the_page_scrolls_under_a_still_pointer(self):
        (sheet,) = _named(self.page, "sheet")
        rows = [row for row, _ in self.rows_shown()]
        top = rows[0].mapToItem(
            sheet.property("contentItem"), QPointF(0, 0)).y()
        sheet.setProperty("contentY", top)
        self.settle()
        at = rows[0].mapToScene(QPointF(1, rows[0].height() / 2))
        _rest(self.view, at)
        met = set()
        step = self.look.property("rowHeight") / 4
        for _ in range(_SCROLLS):
            under = [row for row in rows if row.mapRectToScene(
                row.boundingRect()).contains(at)]
            signs = _signs(self.view.contentItem())
            self.assertEqual(len(signs), len(under))
            for sign, row in zip(signs, under):
                self.assertTrue(sign.adjusted(0, 0, 0, 1).contains(at))
                met.add(rows.index(row))
            sheet.setProperty("contentY", sheet.property("contentY") + step)
            self.assertFalse(self.view.grabWindow().isNull())
        # From the first row to another, and over what is no row.
        self.assertGreater(len(met), 1)
        # A pointer moved once the page has moved is answered where it is.
        for row in rows[-1:]:
            sheet.setProperty("contentY", row.mapToItem(
                sheet.property("contentItem"), QPointF(0, 0)).y())
            self.settle()
            self.assert_answers(
                row, row.mapToScene(QPointF(1, row.height() / 2)))
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_column_of_a_trend_and_its_marks_keep_their_corners(self):
        (sheet,) = _named(self.page, "sheet")
        years = [year for year in _named(self.page, "year")]
        sheet.setProperty("contentY", years[0].mapToItem(
            sheet.property("contentItem"), QPointF(0, 0)).y())
        self.settle()
        image = self.view.grabWindow()
        columns = [column for column in _named(self.page, "column")
                   if column.isVisible()]
        self.assertGreater(len(columns), 0)
        for column in columns:
            self.assertEqual(column.property("radius"), 0)
            at = column.mapRectToScene(column.boundingRect()).toRect()
            # The corners away from the zero line, which is drawn over one end.
            y = at.bottom() - 1 if column.y() == _named(
                column.parentItem(), "zero")[0].y() else at.top() + 1
            for x in (at.left(), at.right()):
                self.assertEqual(
                    image.pixelColor(x, y), self.look.property("columnInk"))
        for name in ("zero", "mark", "rule"):
            shapes = _named(self.page, name)
            self.assertGreater(len(shapes), 0)
            for shape in shapes:
                self.assertEqual(shape.property("radius"), 0, name)

    def test_a_track_with_nothing_to_lead_shows_no_sign(self):
        (sheet,) = _named(self.page, "sheet")
        (track,) = _named(self.page, "track")
        self.assertTrue(track.isVisible())
        _rest(self.view, track)
        self.assertEqual(len(_signs(self.view.contentItem())), 1)

        # The sheet is given less to show than any window has room for. The
        # page is not made taller: the window gives it its own height again
        # whenever Qt says that the window was resized.
        self.assertTrue(sheet.setProperty("contentHeight", 1))
        self.settle()

        self.assertFalse(track.isVisible())
        _rest(self.view, track)
        self.assertEqual(_signs(self.view.contentItem()), [])

    def voice(self, name):
        """What the look says one of its four voices is set in."""
        return (self.look.property(name + "Family"),
                self.look.property(name + "Size"),
                self.look.property(name + "Weight"))

    def voices_shown(self):
        """Each text the page shows in one of the four voices, by the voice."""
        titles = SAMPLES["rows"]["titles"]
        remarks = [SAMPLES["rows"]["digits"], *(
            note["sentence"] for row in _all_rows() for note in row["notes"])]
        visible = [text for text in _texts(self.page) if text.isVisible()]
        specimens = _named(self.page, "specimen")
        self.assertEqual(
            [text.property("text") for text in specimens],
            [SAMPLES["type"][kind] for kind in (
                "aHeading", "aLabel", "aFigure", "aNote")])
        heading, label, figure, note = specimens
        return {
            "heading": [heading] + [
                text for text in visible if text.objectName() == "heading"],
            "label": [label] + [
                text for text in visible
                if text.objectName() in ("title", "closes")
                or text.property("text") in (
                    titles["name"], titles["ticker"])],
            "figure": [figure] + [
                text for text in visible
                if text.objectName() in ("figure", "form")],
            "note": [note] + [
                text for text in visible
                if text.property("text") in remarks],
        }

    def test_the_page_opens_on_the_revised_type(self):
        view = window.load_samples(SAMPLES)
        self.assertEqual(view.status(), QQuickView.Status.Ready)
        self.look = view.rootObject().findChild(QObject, "look")

        family, words, small, body, large, plain, heavy = (
            self.look.property(name) for name in (
                "family", "wordsFamily", "typeSmall", "typeBody",
                "typeLarge", "weightPlain", "weightFigure"))
        self.assertEqual(self.voice("heading"), (words, large, plain))
        self.assertEqual(self.voice("label"), (family, small, plain))
        self.assertEqual(self.voice("figure"), (family, body, heavy))
        self.assertEqual(self.voice("note"), (words, body, plain))

    def test_each_voice_is_set_as_the_look_says_and_named_in_words(self):
        for name, texts in self.voices_shown().items():
            self.assertGreater(len(texts), 1, name)
            for text in texts:
                self.assertEqual(
                    _set_in(text), self.voice(name), text.property("text"))
        named = _named(self.page, "name")
        specimens = _named(self.page, "specimen")
        self.assertEqual(
            [text.property("text") for text in named],
            ["A heading", "A label", "A figure", "A note"])
        # The four stand in the one sample, each beside its name.
        self.assertEqual(
            len({text.parentItem().parentItem() for text in named}), 1)
        for name, specimen in zip(named, specimens):
            self.assertTrue(name.isVisible())
            self.assertTrue(specimen.isVisible())
            self.assertIs(name.parentItem(), specimen.parentItem())
            self.assertLess(self.ends(name), self.begins(specimen))

    def test_a_figure_s_ten_digits_are_of_one_width_on_this_machine(self):
        for figure in self.voices_shown()["figure"]:
            shows = figure.property("text")
            measure = QFontMetricsF(figure.property("font"))
            # The measure is of the text as it is drawn.
            self.assertAlmostEqual(
                measure.horizontalAdvance(shows),
                figure.property("contentWidth"), delta=_HALF_A_PIXEL,
                msg=shows)
            # Many of a digit in a row, so that a small difference in one
            # is a large one in all.
            widths = {digit: measure.horizontalAdvance(digit * _MANY)
                      for digit in "0123456789"}
            self.assertGreater(widths["0"], 0)
            for digit, width in widths.items():
                self.assertAlmostEqual(width, widths["0"], msg=(shows, digit))

    def test_no_text_is_cut_or_meets_another(self):
        placed = []
        for text in _texts(self.page):
            if not text.isVisible():
                continue
            shows = text.property("text")
            self.assertIs(text.property("truncated"), False, shows)
            self.assertLessEqual(
                text.property("contentWidth"),
                text.width() + _HALF_A_PIXEL, shows)
            self.assertLessEqual(
                text.property("contentHeight"),
                text.height() + _HALF_A_PIXEL, shows)
            at = text.mapRectToItem(self.page, text.boundingRect())
            self.assertGreaterEqual(at.left(), 0, shows)
            self.assertLessEqual(at.right(), self.page.width(), shows)
            cell = text.parentItem()
            while cell is not None and cell.objectName() != "cell":
                cell = cell.parentItem()
            if cell is not None:
                room = cell.mapRectToItem(self.page, cell.boundingRect())
                self.assertTrue(room.contains(at), (shows, room, at))
            placed.append((shows, at.adjusted(
                _HALF_A_PIXEL, _HALF_A_PIXEL, -_HALF_A_PIXEL, -_HALF_A_PIXEL)))
        self.assertEqual(len(placed), len(self.handed()))
        for at, (shows, room) in enumerate(placed):
            for other, its_room in placed[at + 1:]:
                self.assertFalse(room.intersects(its_room), (shows, other))

    def test_what_is_chosen_is_told_by_its_mark_and_by_no_colour(self):
        (to_other,) = _named(self.page, "toOtherMode")
        (mark,) = [found for found in _under(to_other)
                   if found.inherits("QQuickRectangle")]
        (words,) = _texts(to_other)
        self.assertIs(to_other.property("chosen"), False)
        self.assertEqual(mark.opacity(), 0)
        self.assertGreater(mark.width(), 0)
        self.assertGreater(mark.height(), 0)
        colours = (mark.property("color"), words.property("color"))
        self.assertEqual(
            colours,
            (self.look.property("chosenInk"), self.look.property("pressInk")))

        self.assertTrue(to_other.setProperty("chosen", True))

        self.assertEqual(mark.opacity(), 1)
        self.assertEqual(
            (mark.property("color"), words.property("color")), colours)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_every_text_is_what_the_page_was_handed_in_the_order_handed(self):
        self.assertEqual(self.shown(), self.handed())
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_page_says_that_everything_on_it_is_invented(self):
        self.assertIn("invented", SAMPLES["notice"])
        self.assertIn(SAMPLES["notice"], self.shown())
        for row in _all_rows():
            self.assertTrue(row["name"].startswith("Invented "), row["name"])
            self.assertTrue(
                row["ticker"].startswith("INVENTED-"), row["ticker"])
        names = [row["name"] for row in _all_rows()]
        self.assertEqual(len(set(names)), len(names))

    def test_every_text_is_plain_text(self):
        texts = _texts(self.page)

        self.assertGreater(len(texts), len(self.shown()))
        for text in texts:
            self.assertIs(
                _asked(text, "textFormat === Text.PlainText"), True,
                text.property("text"))

    def test_no_number_is_cut_and_each_is_within_its_cell(self):
        numbers = [text for text in _texts(self.page)
                   if text.isVisible()
                   and _holds_a_digit(text.property("text"))]

        self.assertIn(
            _LONGEST_FORM, [text.property("text") for text in numbers])
        self.assertEqual(
            max((cell["text"] for row in _all_rows() for cell in _cells(row)
                 if not cell["absent"]), key=len),
            _LONGEST_FORM)
        for text in numbers:
            shows = text.property("text")
            self.assertIs(text.property("truncated"), False, shows)
            self.assertEqual(text.property("lineCount"), 1, shows)
            self.assertIs(
                _asked(text, "elide === Text.ElideNone"
                             " && wrapMode === Text.NoWrap && !clip"),
                True, shows)
            cell = text.parentItem()
            while cell.objectName() != "cell":
                cell = cell.parentItem()
                self.assertIsNotNone(cell, shows)
            self.assertIs(cell.property("clip"), False, shows)
            begins = text.mapToItem(cell, QPointF(0, 0)).x()
            self.assertGreaterEqual(begins, 0, shows)
            self.assertGreater(text.property("contentWidth"), 0, shows)
            self.assertLessEqual(
                begins + text.property("contentWidth"), cell.width(), shows)
        figures = [figure for figure in _named(self.page, "figure")
                   if figure.isVisible()]
        self.assertGreater(len(figures), 0)
        for figure in figures:
            self.assertGreaterEqual(figure.x(), 0)
            self.assertLessEqual(
                figure.width(), figure.parentItem().width())

    def test_an_absence_is_a_sentence_and_never_a_zero_a_dash_or_a_blank(self):
        absences = [cell["text"] for row in _all_rows()
                    for cell in _cells(row) if cell["absent"]]
        shown = {text.property("text"): text
                 for text in _texts(self.page) if text.isVisible()}

        self.assertGreater(len(absences), 0)
        for sentence in absences:
            self.assertTrue(sentence.strip(), repr(sentence))
            self.assertTrue(sentence[0].isupper(), sentence)
            self.assertTrue(sentence.endswith("."), sentence)
            self.assertIn(" ", sentence)
            self.assertFalse(_holds_a_digit(sentence), sentence)
            self.assertNotIn("zero", sentence.lower())
            self.assertFalse(
                any(dash in sentence for dash in "-\u2010\u2012\u2013\u2014"),
                sentence)
            # Told from a figure by more than its colour.
            self.assertTrue(shown[sentence].property("font").italic())
        for row in _all_rows():
            for cell in _cells(row):
                if not cell["absent"]:
                    self.assertFalse(
                        shown[cell["text"]].property("font").italic())

    def test_a_noted_figure_carries_a_sign_told_by_its_shape(self):
        signs = [self.look.property(name) for name in (
            "signRounded", "signOtherSign", "signOtherSize")]
        noted = [cell for row in _all_rows() for cell in _cells(row)
                 if cell["notedSign"] or cell["notedSize"]]

        self.assertEqual(len(set(signs)), len(signs))
        for sign in signs:
            self.assertTrue(sign.strip(), repr(sign))
            self.assertFalse(_holds_a_digit(sign), sign)
        self.assertTrue(any(cell["notedSign"] for cell in noted))
        self.assertTrue(any(cell["notedSize"] for cell in noted))
        shown = [text.property("text") for text in _named(self.page, "sign")
                 if text.isVisible()]
        self.assertIn(signs[1], shown)
        self.assertIn(signs[2], shown)

    def ends(self, item):
        """Where an item ends, across its window, as Qt reports it."""
        return item.mapToScene(QPointF(item.width(), 0)).x()

    def begins(self, item):
        """Where an item begins, across its window, as Qt reports it."""
        return item.mapToScene(QPointF(0, 0)).x()

    def rows_shown(self):
        """Each row the page shows, beside the row it was handed."""
        rows = _named(self.page, "row")
        self.assertEqual(len(rows), len(_all_rows()))
        return list(zip(rows, _all_rows()))

    def test_the_figures_of_a_column_and_its_title_end_at_one_edge(self):
        titles = SAMPLES["rows"]["titles"]
        heads = [title for title in _named(self.page, "title")
                 if title.isVisible()]
        shown = {text.property("text"): text
                 for text in _texts(self.page) if text.isVisible()}

        self.assertEqual(
            [head.property("text") for head in heads],
            [titles["place"], titles["score"], *titles["figures"]])
        edges = [self.ends(head) for head in heads]
        self.assertEqual(edges, sorted(set(edges)))
        figures = absences = 0
        for row, handed in self.rows_shown():
            cells = _named(row, "cell")
            self.assertEqual(len(cells), len(heads))
            for cell, head, edge, was in zip(
                    cells, heads, edges, _cells(handed)):
                (figure,) = _named(cell, "figure")
                (absence,) = _named(cell, "absence")
                self.assertIs(figure.isVisible(), not was["absent"])
                self.assertIs(absence.isVisible(), was["absent"])
                # The title stands within its column, over the cell.
                self.assertGreaterEqual(self.begins(head), self.begins(cell))
                if was["absent"]:
                    absences += 1
                    self.assertAlmostEqual(self.ends(absence), edge)
                    self.assertIs(_asked(
                        absence, "horizontalAlignment === Text.AlignRight"),
                        True)
                    continue
                figures += 1
                # A figure's item is as wide as what it shows, so where
                # the item ends is where its last character does.
                self.assertAlmostEqual(
                    figure.width(), figure.property("contentWidth"))
                self.assertAlmostEqual(self.ends(figure), edge, msg=was)
            # A name and a ticker begin at the left, under their titles.
            for words in ("name", "ticker"):
                self.assertAlmostEqual(
                    self.begins(shown[handed[words]]),
                    self.begins(shown[titles[words]]))
        for head in heads:
            self.assertAlmostEqual(
                head.width(), head.property("contentWidth"))
        self.assertGreater(figures, len(heads))
        self.assertGreater(absences, 0)

    def test_a_figure_asks_its_family_for_digits_of_one_width(self):
        asked = self.look.property("figureFeatures").toVariant()
        figures = [figure for figure in (
            _named(self.page, "figure") + _named(self.page, "form"))
            if figure.isVisible()]

        self.assertTrue(asked)
        self.assertEqual(
            sorted(figure.property("text") for figure in figures),
            sorted([cell["text"] for row in _all_rows()
                    for cell in _cells(row) if not cell["absent"]]
                   + [year["form"] for year in SAMPLES["trend"]["years"]
                      if not year["absent"]]))
        for figure in figures:
            self.assertEqual(
                _features(figure), asked, figure.property("text"))

    def test_the_mark_of_a_rounded_form_is_quiet_and_after_the_edge(self):
        rounded = self.look.property("signRounded")
        quiet = self.look.property("quietInk")
        marked = 0
        for row, handed in self.rows_shown():
            for cell, was in zip(_named(row, "cell"), _cells(handed)):
                (figure,) = _named(cell, "figure")
                signs = [sign for sign in _named(cell, "sign")
                         if sign.isVisible()]
                marks = [sign for sign in signs
                         if sign.property("text") == rounded]
                self.assertEqual(len(marks), 1 if was["rounded"] else 0, was)
                if was["absent"]:
                    self.assertEqual(signs, [])
                    continue
                # Each sign stands after the figure and after the sign
                # before it, within the cell.
                reached = self.ends(figure)
                for sign in signs:
                    self.assertGreaterEqual(self.begins(sign), reached, was)
                    reached = self.ends(sign)
                self.assertLessEqual(reached, self.ends(cell), was)
                # No sign's room is left empty between two signs.
                for before, after in zip(signs, signs[1:]):
                    self.assertLess(
                        self.begins(after) - self.ends(before),
                        self.look.property("signWidth"), was)
                for mark in marks:
                    marked += 1
                    self.assertIs(mark, signs[0])
                    self.assertLess(
                        mark.property("font").pixelSize(),
                        figure.property("font").pixelSize())
                    self.assertEqual(mark.property("color"), quiet)
                    self.assertNotEqual(figure.property("color"), quiet)
        self.assertGreater(marked, 0)
        self.assertTrue(any(
            not cell["absent"] and not cell["rounded"]
            for row in _all_rows() for cell in _cells(row)))
        # The page says once how many digits it shows, beside the mark.
        digits = SAMPLES["rows"]["digits"]
        shown = self.shown()
        self.assertEqual(shown.count(digits), 1)
        self.assertEqual(shown[shown.index(digits) - 1], rounded)
        self.assertIn("Invented", digits)
        self.assertFalse(_holds_a_digit(digits), digits)

    def test_a_figure_with_every_sign_carries_them_one_after_another(self):
        # No figure of the page carries all three, so the page is handed
        # again with one that does, and no text it was not handed before.
        last = SAMPLES["rows"]["groups"][-1]
        row = last["rows"][0]
        every = {**row["figures"][0], "notedSign": True, "notedSize": True}
        self.assertTrue(every["rounded"])
        view = window.load_samples({**SAMPLES, "rows": {
            **SAMPLES["rows"],
            "groups": [*SAMPLES["rows"]["groups"][:-1], {**last, "rows": [
                {**row, "figures": [every, *row["figures"][1:]]}]}]}})
        self.assertEqual(view.status(), QQuickView.Status.Ready)
        view.show()
        self.settle()
        self.assertFalse(view.grabWindow().isNull())

        cell = _named(_named(view.rootObject(), "row")[-1], "cell")[
            _cells(row).index(row["figures"][0])]
        (figure,) = _named(cell, "figure")
        signs = [sign for sign in _named(cell, "sign") if sign.isVisible()]
        self.assertEqual(figure.property("text"), every["text"])
        self.assertEqual(
            [sign.property("text") for sign in signs],
            [self.look.property(name) for name in (
                "signRounded", "signOtherSign", "signOtherSize")])
        reached = self.ends(figure)
        for sign in signs:
            self.assertGreaterEqual(self.begins(sign), reached)
            reached = self.ends(sign)
        self.assertLessEqual(reached, self.ends(cell))
        self.assertEqual(self.said_by_the_qml(), [])

    def test_two_samples_stand_further_apart_than_a_heading_and_its_own(self):
        scale = [self.look.property(step) for step in (
            "spaceClose", "spaceNear", "spaceApart", "spaceFar")]
        samples = _named(self.page, "sample")

        others = [SAMPLES[name]["heading"] for name in (
            "resting", "type", "trend", "change", "field")]
        self.assertEqual(
            len(samples), len(SAMPLES["rows"]["groups"]) + len(others))
        self.assertEqual(scale, sorted(set(scale)))
        within = []
        for sample in samples:
            heading, headed = _laid_out(sample)[:2]
            self.assertEqual(heading.objectName(), "heading")
            self.assertEqual(len(_named(sample, "heading")), 1)
            # A heading begins at the left edge of what it heads.
            self.assertEqual(heading.x(), 0)
            self.assertEqual(headed.x(), 0)
            within.append(headed.y() - (heading.y() + heading.height()))
        between = [below.y() - (above.y() + above.height())
                   for above, below in zip(samples, samples[1:])]
        for gap in within + between:
            self.assertAlmostEqual(gap, round(gap))
            self.assertIn(round(gap), scale)
        self.assertGreater(min(between), max(within))

    def test_two_rows_are_told_apart_by_a_rule(self):
        told = 0
        rows = [row for row, _ in self.rows_shown()]
        for row in rows:
            (cells,) = _named(row, "cells")
            (rule,) = _named(row, "rule")
            self.assertTrue(rule.isVisible())
            self.assertEqual(rule.height(), self.look.property("rule"))
            self.assertEqual(rule.width(), cells.width())
            self.assertGreater(rule.width(), 0)
            # The rule closes its row: all of the row stands above it.
            self.assertIs(_laid_out(row)[-1], rule)
            self.assertAlmostEqual(rule.y() + rule.height(), row.height())
        for above, below in zip(rows, rows[1:]):
            if above.parentItem() is not below.parentItem():
                continue
            told += 1
            self.assertAlmostEqual(below.y(), above.y() + above.height())
        self.assertGreater(told, 0)

    def test_a_note_s_line_stands_close_under_the_row_it_belongs_to(self):
        noted = 0
        for row, handed in self.rows_shown():
            (cells,) = _named(row, "cells")
            (rule,) = _named(row, "rule")
            notes = _named(row, "note")
            self.assertEqual(len(notes), len(handed["notes"]))
            carried = [sign.property("text")
                       for sign in _named(cells, "sign") if sign.isVisible()]
            under = cells.y() + cells.height()
            for note, was in zip(notes, handed["notes"]):
                noted += 1
                # Nothing stands between a row and its note.
                self.assertAlmostEqual(note.y(), under)
                under = note.y() + note.height()
                sign, sentence = _texts(note)
                self.assertEqual(sign.property("text"), self.of_a_note(was))
                self.assertEqual(sentence.property("text"), was["sentence"])
                self.assertIn(sign.property("text"), carried)
                self.assertLessEqual(self.ends(sign), self.begins(sentence))
                # A note is a remark, and is not taken for a row.
                self.assertLess(note.height(), cells.height())
            self.assertLessEqual(under, rule.y())
        self.assertGreater(noted, 1)

    def test_each_column_stands_the_steps_handed_from_the_zero_line(self):
        trend = SAMPLES["trend"]
        years = _named(self.page, "year")

        self.assertEqual(len(years), len(trend["years"]))
        self.assertEqual(
            [year.x() for year in years], sorted(year.x() for year in years))
        drawn = 0
        for year, handed in zip(years, trend["years"]):
            (plot,) = _named(year, "plot")
            (zero,) = _named(year, "zero")
            self.assertEqual(
                plot.height(), self.look.property("trendPlotHeight"))
            self.assertAlmostEqual(
                (plot.height() - zero.y()) * trend["tall"],
                plot.height() * trend["line"])
            if handed["absent"]:
                continue
            drawn += 1
            (column,) = _named(year, "column")
            (mark,) = _named(year, "mark")
            self.assertTrue(column.isVisible())
            self.assertFalse(mark.isVisible())
            self.assertGreater(column.height(), 0)
            self.assertAlmostEqual(
                column.height() * trend["tall"],
                plot.height() * handed["steps"])
            if handed["below"]:
                self.assertAlmostEqual(column.y(), zero.y())
            else:
                self.assertAlmostEqual(column.y() + column.height(), zero.y())
            self.assertGreaterEqual(column.y(), 0)
            self.assertLessEqual(column.y() + column.height(), plot.height())
        self.assertGreater(drawn, 0)
        self.assertTrue(any(year.get("below") for year in trend["years"]))

    def test_an_absent_year_has_no_column_and_a_mark_on_the_zero_line(self):
        trend = SAMPLES["trend"]
        absent = [year for year, handed
                  in zip(_named(self.page, "year"), trend["years"])
                  if handed["absent"]]

        self.assertEqual(len(absent), 1)
        for year in absent:
            (column,) = _named(year, "column")
            (mark,) = _named(year, "mark")
            (zero,) = _named(year, "zero")
            self.assertFalse(column.isVisible())
            self.assertEqual(column.height(), 0)
            self.assertTrue(mark.isVisible())
            self.assertGreater(mark.height(), zero.height())
            top = mark.mapToItem(zero, QPointF(0, 0)).y()
            self.assertLess(top, 0)
            self.assertGreater(top + mark.height(), zero.height())
            # Its place among the years is kept: it is as wide as the others.
            self.assertEqual(
                year.width(), self.look.property("trendYearWidth"))
        self.assertNotIn("form", _absent_year(""))
        self.assertNotIn("steps", _absent_year(""))

    def test_a_year_s_figure_column_and_date_stand_on_one_centre(self):
        trend = SAMPLES["trend"]
        years = _named(self.page, "year")

        self.assertEqual(len(years), len(trend["years"]))
        for year, handed in zip(years, trend["years"]):
            (form,) = _named(year, "form")
            (column,) = _named(year, "column")
            (mark,) = _named(year, "mark")
            (closes,) = _named(year, "closes")
            self.assertEqual(closes.property("text"), handed["closes"])
            parts = [mark, closes] if handed["absent"] else [
                form, column, closes]
            centre = year.boundingRect().center().x()
            for part in parts:
                self.assertTrue(part.isVisible())
                self.assertAlmostEqual(
                    part.mapToItem(year, part.boundingRect().center()).x(),
                    centre, delta=_HALF_A_PIXEL, msg=handed)
                # Narrower than its year, so that two years never touch.
                self.assertLess(part.width(), year.width())
            for text in (form, closes):
                self.assertAlmostEqual(
                    text.width(), text.property("contentWidth"))

    def test_the_trend_is_made_to_the_look_s_count_of_steps(self):
        trend = SAMPLES["trend"]
        places = [year["steps"] for year in trend["years"]
                  if not year["absent"]]

        self.assertEqual(self.look.property("trendSteps"), _TREND_STEPS)
        self.assertIn(_TREND_STEPS, places)
        for steps in places:
            self.assertIsInstance(steps, int)
            self.assertGreaterEqual(steps, 1)
            self.assertLessEqual(steps, _TREND_STEPS)

    def test_the_change_of_view_takes_the_look_s_one_length(self):
        (first,) = _named(self.page, "first")
        (second,) = _named(self.page, "second")
        (to_change,) = _named(self.page, "toChange")
        self.assertTrue(first.isVisible())
        self.assertFalse(second.isVisible())
        for place in (first, second):
            # The motion is no item, and is reached from the behaviour that
            # holds it, by the name its own file gives it.
            (behaviour,) = [child for child in place.children()
                            if child.inherits("QQuickBehavior")]
            self.assertEqual(
                _asked(behaviour, "change.duration"),
                self.look.property("changeOfView"))
            self.assertEqual(
                _asked(behaviour, "change.easing.type"),
                self.look.property("easing"))
        self.assertGreater(self.look.property("changeOfView"), 0)
        # The sample stands below what the window shows as it opens, and a
        # pointer presses only what is in view.
        (sheet,) = _named(self.page, "sheet")
        sheet.setProperty(
            "contentY", sheet.property("contentHeight") - sheet.height())
        self.settle()

        _press(self.view, to_change)

        # The loop has not turned since the press, so the change has begun
        # and is not over.
        self.assertTrue(first.isVisible())
        self.turn_until(
            lambda: second.opacity() == 1 and not first.isVisible(),
            "the second view never came to be the one shown")
        self.assertEqual(self.shown(), self.handed(turned=True))

        _press(self.view, to_change)
        self.turn_until(
            lambda: first.opacity() == 1 and not second.isVisible(),
            "the first view never came back")
        self.assertEqual(self.shown(), self.handed())
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_track_moves_the_page_to_its_foot(self):
        (sheet,) = _named(self.page, "sheet")
        (track,) = _named(self.page, "track")
        (thumb,) = _named(track, "thumb")
        further = sheet.property("contentHeight") - sheet.height()
        self.assertGreater(further, 0)
        self.assertTrue(track.isVisible())
        self.assertEqual(sheet.property("contentY"), 0)
        self.assertEqual(thumb.y(), 0)

        foot = track.mapToScene(QPointF(1, track.height() - 1))
        QCoreApplication.sendEvent(self.view, QMouseEvent(
            QEvent.Type.MouseButtonPress, foot,
            QPointF(self.view.mapToGlobal(foot.toPoint())),
            Qt.MouseButton.LeftButton, Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier))
        QCoreApplication.sendEvent(self.view, QMouseEvent(
            QEvent.Type.MouseButtonRelease, foot,
            QPointF(self.view.mapToGlobal(foot.toPoint())),
            Qt.MouseButton.LeftButton, Qt.MouseButton.NoButton,
            Qt.KeyboardModifier.NoModifier))
        self.settle()

        self.assertAlmostEqual(sheet.property("contentY"), further)
        self.assertAlmostEqual(thumb.y() + thumb.height(), track.height())
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_field_keeps_what_is_typed_and_checks_none_of_it(self):
        (field,) = _named(self.page, "field")
        (typed,) = _named(field, "typed")
        heard = _Heard()
        field.entered.connect(heard.hear)
        self.assertIsNone(typed.property("validator"))
        self.assertEqual(typed.property("inputMask"), "")
        self.assertIn(SAMPLES["field"]["hint"], self.shown())

        # Nothing a number's field would refuse is refused here.
        odd = " 12abc,-3.5e9 ?<b>"
        typed.forceActiveFocus()
        for letter in odd:
            _type(self.view, Qt.Key.Key_unknown, letter)

        self.assertEqual(field.property("typed"), odd)
        self.assertIs(typed.property("acceptableInput"), True)
        self.assertNotIn(SAMPLES["field"]["hint"], self.shown())
        _type(self.view, Qt.Key.Key_Return, "\r")
        self.assertEqual(heard.entered, [odd])
        self.assertEqual(self.said_by_the_qml(), [])


class SamplesInTheDarkTest(SamplesTest):
    """The page in the dark mode: every test above, run again."""

    MODE = Qt.ColorScheme.Dark
    OTHER_MODE = Qt.ColorScheme.Light


def main() -> int:
    """Opens the page of samples and runs the event loop until it closes.

    Returns:
        The exit status: the event loop's, or 1 where the QML did not load.
    """
    app = QGuiApplication(sys.argv)
    view = window.load_samples(SAMPLES)
    if view.status() != QQuickView.Status.Ready:
        return 1
    view.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
