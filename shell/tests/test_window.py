"""The frame starts with no screen: its QML loads, the event loop turns, and
each of the six views is reached from it. The names of the views fold away and
come back. A press turns the window to its other mode, light or dark."""

import unittest

from PySide6.QtCore import (
    Property,
    QCoreApplication,
    QDir,
    QElapsedTimer,
    QEvent,
    QFile,
    QObject,
    QPoint,
    QPointF,
    Qt,
    QTemporaryDir,
    QTimer,
    QUrl,
    Signal,
    qInstallMessageHandler,
)
from PySide6.QtGui import QAccessible, QGuiApplication, QKeyEvent, QMouseEvent
from PySide6.QtQml import QQmlComponent, QQmlExpression, qmlContext
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import (
    view_account,
    view_company,
    view_list,
    view_made_under,
    view_shortlist,
    view_update,
    window,
)

_TURNS = 3
_SETTLE_MS = 200
_LOOK_EVERY_MS = 10
_GIVE_UP_AFTER_MS = 10_000

# The six views in the order the frame names them: what is pressed to reach
# each, the place it is shown in, the view or the stand-in for it that stands
# there, and the words its model hands it.
_VIEWS = (
    ("toList", "listPlace", "viewList", view_list),
    ("toCompany", "companyPlace", "viewCompany", view_company),
    ("toAccount", "accountPlace", "viewAccount", view_account),
    ("toMadeUnder", "madeUnderPlace", "viewMadeUnder", view_made_under),
    ("toUpdate", "updatePlace", "viewUpdate", view_update),
    ("toShortlist", "shortlistPlace", "viewShortlist", view_shortlist),
)


# Enough invented companies that the list is longer than the window.
_COMPANIES = 60

# How far a colour as drawn may be from the one worked out, in each part, and
# how far past a round corner, in pixels, the drawing softens its edge.
_A_STEP_OF_COLOUR = 2
_PAST_A_CORNER = 2.5

# Where in the sign of a mode, from its top left corner, a sun is drawn and a
# moon is not, and where a moon is and a sun is not: the middle of the disc and
# the ray above it, and the side the horns bend round.
_OF_A_SUN = ((10, 10), (10, 2), (17, 10))
_OF_A_MOON = ((3, 13), (3, 7), (7, 16))
# Where in the sign of the list of views, from its top left corner, it is drawn:
# the side that is filled, and the line above, below and on the right. And
# where it is not: inside it, and outside its corners.
_OF_A_WINDOW = ((2, 10), (6, 5), (6, 14), (12, 2), (12, 17), (18, 10))
_NOT_OF_A_WINDOW = ((8, 5), (8, 14), (12, 10), (15, 10), (1, 2), (18, 2),
                    (1, 17), (18, 17), (0, 10), (19, 10))


def _invented_list():
    """The list's model over a list as the engine hands one over, of invented
    companies that passed a screen alone, so that no figure is needed."""
    unwritten = {"state": "not_yet_written"}
    ranked = view_list.View(catalogue={
        "metrics": [], "reasons": [], "notes": [],
        "ranking": {"score": {"plain_name": unwritten}},
        "shown": {"rounded": unwritten}})
    ranked.show({
        "digits": 3,
        "order": {"kind": "passing", "companies": [
            {"cik": f"999999{at:04}",
             "name": {"state": "held", "text": f"Invented Company {at}"},
             "ticker": {"state": "held", "text": f"INV{at}"}}
            for at in range(_COMPANIES)]},
        "apart": [], "screened_out": [],
        "made": {"scored": _COMPANIES, "request": {"screen": []}}})
    return ranked


def _under(item):
    """An item and every item under it, in the order they are laid out."""
    yield item
    for child in item.childItems():
        yield from _under(child)


def _asked(item, question):
    """What QML answers of an item: PySide6 hands back no enumeration of
    Qt Quick's, so a property that holds one is asked about there."""
    answer, undefined = QQmlExpression(
        qmlContext(item), item, question).evaluate()
    return None if undefined else answer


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
            and found.opacity() > 0 and found.objectName() != "underWords"]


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


def _key(view, kind, key, repeats=False):
    QCoreApplication.sendEvent(view, QKeyEvent(
        kind, key, Qt.KeyboardModifier.NoModifier, "", repeats))


def _strike(view, key):
    """Presses a key and lets it go."""
    _key(view, QEvent.Type.KeyPress, key)
    _key(view, QEvent.Type.KeyRelease, key)


def _underlined(item):
    """The words of each text in sight under an item that is underlined, and so
    of what the keyboard is on."""
    return [text.property("text") for text in _under(item)
            if text.isVisible() and text.property("text")
            and text.property("font").underline()]


def _application():
    """The one application of this process, made where there is none yet."""
    app = QGuiApplication.instance()
    if app is None:
        # Neither a screen nor a graphics card is asked of the machine: the
        # platform is named here and not left to the environment, so the test
        # runs the same wherever it is started, and the software renderer
        # draws where no graphics card is.
        QQuickWindow.setSceneGraphBackend("software")
        app = QGuiApplication(["vfi-shell-test", "-platform", "offscreen"])
    return app


class WindowTest(unittest.TestCase):

    maxDiff = None

    @classmethod
    def setUpClass(cls):
        cls.app = _application()

    def test_main_qml_loads_with_no_error(self):
        view = window.load()

        self.assertEqual([error.toString() for error in view.errors()], [])
        self.assertEqual(view.status(), QQuickView.Status.Ready)
        self.assertIsNotNone(view.rootObject())

    def test_event_loop_turns_with_the_window_shown(self):
        view = window.load()
        self.assertEqual(view.status(), QQuickView.Status.Ready)
        view.show()
        turns = []
        ticker = QTimer()
        ticker.setInterval(0)

        def turn():
            turns.append(len(turns))
            if len(turns) == _TURNS:
                self.app.quit()

        ticker.timeout.connect(turn)
        # A loop that never turns would otherwise hold the run for ever. It is
        # stopped below: left running, it would end a later test's loop.
        gives_up = QTimer()
        gives_up.setSingleShot(True)
        gives_up.setInterval(_GIVE_UP_AFTER_MS)
        gives_up.timeout.connect(self.app.quit)
        ticker.start()
        gives_up.start()
        self.app.exec()
        ticker.stop()
        gives_up.stop()

        self.assertEqual(len(turns), _TURNS)
        self.assertFalse(view.grabWindow().isNull())


class _FrameCase(unittest.TestCase):
    """The frame, loaded and shown afresh for each test."""

    maxDiff = None

    def load(self):
        return window.load()

    @classmethod
    def setUpClass(cls):
        cls.messages = []
        qInstallMessageHandler(
            lambda kind, context, text: cls.messages.append(
                (context.category or "", text)))
        cls.app = _application()

    @classmethod
    def tearDownClass(cls):
        qInstallMessageHandler(None)

    def setUp(self):
        self.messages.clear()
        self.view = self.load()
        # Each of Qt's errors names the file it is in, and is said whole.
        errors = [error.toString() for error in self.view.errors()]
        self.assertEqual(errors, [], "\n".join(errors))
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        self.frame = self.view.rootObject()
        self.look = self.frame.findChild(QObject, "look")
        self.view.show()
        self.settle()

    def settle(self):
        """Turns the event loop, then draws: a view lays out as it draws."""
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

    def found(self, name):
        item = self.frame.findChild(QQuickItem, name)
        self.assertIsNotNone(item, name)
        return item

    def places_shown(self):
        return [place for _, place, _, _ in _VIEWS
                if self.found(place).isVisible()]


class FrameTest(_FrameCase):

    def test_a_loop_ended_early_does_not_end_the_one_after_it(self):
        cut = []
        cuts = QTimer()
        cuts.setSingleShot(True)
        cuts.setInterval(0)
        cuts.timeout.connect(lambda: cut.append(True))
        cuts.timeout.connect(self.app.quit)
        cuts.start()
        self.settle()
        cuts.stop()
        self.assertEqual(cut, [True])

        # Longer than what the loop cut short had left to run, so a timer
        # left over from it would go off first.
        lasted = []
        ends = QTimer()
        ends.setSingleShot(True)
        ends.setInterval(2 * _SETTLE_MS)
        ends.timeout.connect(lambda: lasted.append(True))
        ends.timeout.connect(self.app.quit)
        ends.start()
        self.app.exec()
        ends.stop()
        self.assertEqual(lasted, [True], "the loop was ended before its time")

    def test_the_frame_names_the_six_views_in_order_down_one_side(self):
        names = [self.found(to) for to, _, _, _ in _VIEWS]

        self.assertEqual(
            [name.property("words") for name in names],
            ["The list", "The company", "A figure's account",
             "What the list is made under", "The update", "The shortlist"])
        self.assertEqual(
            [name.property("words") for name in names],
            [words.NAME for _, _, _, words in _VIEWS])
        tops = [name.mapToScene(QPointF(0, 0)).y() for name in names]
        self.assertEqual(tops, sorted(set(tops)))
        # The names stand to one side and the view shown beside them, and
        # the two are not equal in width.
        for name in names:
            self.assertTrue(name.isVisible())
            self.assertLessEqual(
                name.mapToScene(QPointF(name.width(), 0)).x(),
                self.found("listPlace").mapToScene(QPointF(0, 0)).x())
        self.assertGreater(
            self.found("listPlace").width(),
            self.look.property("namesWidth"))
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_frame_opens_on_the_list_which_says_none_was_made(self):
        self.assertEqual(self.places_shown(), ["listPlace"])
        self.assertIs(self.found("toList").property("chosen"), True)

        ranked = self.found("viewList")
        self.assertIs(ranked.parentItem(), self.found("listPlace"))
        self.assertTrue(ranked.isVisible())
        self.assertEqual(
            [text.property("text") for text in _under(ranked)
             if text.inherits("QQuickText") and text.isVisible()],
            [view_list.NAME, view_list.NO_LIST])
        self.assertEqual(self.found("rows").property("count"), 0)
        self.assertEqual(self.frame.width(), self.look.property("windowWidth"))
        self.assertEqual(
            self.frame.height(), self.look.property("windowHeight"))

    def test_each_view_is_reached_and_only_it_is_shown(self):
        for to, place, stand_in, _ in reversed(_VIEWS):
            with self.subTest(view=stand_in):
                _press(self.view, self.found(to))
                self.turn_until(
                    lambda: (self.found(place).opacity() == 1
                             and self.places_shown() == [place]),
                    place + " never came to be the one shown")
                self.assertTrue(self.found(stand_in).isVisible())
                self.assertEqual(
                    [name for name, _, _, _ in _VIEWS
                     if self.found(name).property("chosen")],
                    [to])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_change_of_view_takes_the_look_s_one_length_of_time(self):
        length = self.look.property("changeOfView")
        self.assertGreater(length, 0)
        for _, place, _, _ in _VIEWS:
            # The motion is no item, and is reached from the behaviour that
            # holds it, by the name its own file gives it.
            (behaviour,) = [child for child in self.found(place).children()
                            if child.inherits("QQuickBehavior")]
            self.assertEqual(_asked(behaviour, "change.duration"), length)
            self.assertEqual(
                _asked(behaviour, "change.easing.type"),
                self.look.property("easing"))

        _press(self.view, self.found("toCompany"))

        # The loop has not turned since the press: the change has begun and
        # is not over, so the list has not yet gone.
        self.assertIs(self.found("toCompany").property("chosen"), True)
        self.assertTrue(self.found("listPlace").isVisible())
        self.assertLess(self.found("companyPlace").opacity(), 1)
        self.turn_until(
            lambda: self.places_shown() == ["companyPlace"],
            "the company never came to be the one shown")
        self.assertEqual(self.found("companyPlace").opacity(), 1)

    def test_every_text_of_the_frame_is_plain_and_shows_no_figure(self):
        handed = [words.NAME for _, _, _, words in _VIEWS]
        handed += [window.FOLD_WORDS, window.MODE_WORDS[
            Qt.ColorScheme(self.look.property("otherMode"))]]
        built = (view_list, view_company)
        handed += [text for _, _, _, words in _VIEWS if words not in built
                   for text in (words.NAME, words.SAYS)]
        handed += [view_list.NAME, view_list.NO_LIST]
        ranked = list(_under(self.found("viewList")))
        # The company's page is not the view shown, and is read below.
        page = self.found("viewCompany")
        texts = []

        def gather(item):
            if item is page:
                return
            # The list is the view shown, and what it holds out of sight has
            # nothing to say until there is a list.
            if item.inherits("QQuickText") and (
                    item not in ranked or item.isVisible()):
                texts.append(item)
            for child in item.childItems():
                gather(child)

        gather(self.frame)
        _press(self.view, self.found("toCompany"))
        self.turn_until(
            lambda: self.places_shown() == ["companyPlace"],
            "the company never came to be the one shown")
        handed += [view_company.NAME, view_company.NOT_PICKED]
        texts += [item for item in _under(page)
                  if item.inherits("QQuickText") and item.isVisible()]

        self.assertEqual(
            sorted(text.property("text") for text in texts), sorted(handed))
        for text in texts:
            shows = text.property("text")
            self.assertIs(
                _asked(text, "textFormat === Text.PlainText"), True, shows)
            self.assertFalse(
                any(letter.isdigit() for letter in shows), shows)


class PickedRowTest(_FrameCase):
    """A row picked in the list, and the page it opens."""

    def load(self):
        return window.load(_invented_list())

    def test_a_picked_row_opens_the_company_s_page(self):
        (first, *_) = [item for item in _under(self.found("rows"))
                       if item.objectName() == "company" and item.isVisible()]
        name = first.property("text")

        _press(self.view, first)

        self.assertIs(self.found("toCompany").property("chosen"), True)
        self.turn_until(
            lambda: self.places_shown() == ["companyPlace"],
            "the page was never opened")
        shown = [item.property("text")
                 for item in _under(self.found("viewCompany"))
                 if item.inherits("QQuickText") and item.isVisible()]
        self.assertEqual(shown[0], name)
        # The window was handed no way to ask for a company, and says so.
        self.assertIn(view_company.NO_WAY, shown)
        self.assertEqual(self.said_by_the_qml(), [])


class FoldTest(_FrameCase):
    """The names of the views, folded away and brought back over a list of
    invented companies, in the light mode."""

    MODE = Qt.ColorScheme.Light

    def load(self):
        return window.load(_invented_list())

    def setUp(self):
        super().setUp()
        self.assertTrue(self.look.setProperty("mode", self.MODE.value))
        # The press that turns the mode takes its new words' width as it draws.
        self.assertFalse(self.view.grabWindow().isNull())
        self.fold = self.found("fold")
        self.side = self.found("side")

    def turn_until_folded(self):
        self.turn_until(
            lambda: self.side.width() == 0, "the names were never folded away")
        self.assertFalse(self.view.grabWindow().isNull())

    def turn_until_open(self):
        self.turn_until(
            lambda: self.side.width() == self.look.property("namesRoom"),
            "the names never came back")
        self.assertFalse(self.view.grabWindow().isNull())

    def at(self, item):
        """Where an item stands in the window: left, top, width, height."""
        return item.mapRectToScene(item.boundingRect()).getRect()

    def layout(self):
        """What each item of the frame is, and where, and whether in sight.
        The list's rows are left out: a list lays its rows out afresh."""
        table = self.found("rows")
        placed = []

        def gather(item):
            placed.append((item.objectName(), self.at(item),
                           item.isVisible(), item.opacity()))
            if item is not table:
                for child in item.childItems():
                    gather(child)

        gather(self.frame)
        return placed

    def underlined(self, press):
        """Whether a press shows its words underlined."""
        (words,) = [item for item in _under(press)
                    if item.inherits("QQuickText")]
        return words.isVisible() and words.property("font").underline()

    def made_in(self, place, name):
        """One of the shell's own items, made in a place as a view's is."""
        component = QQmlComponent(
            self.view.engine(), window.QML.resolved(QUrl(name)))
        item = component.createWithInitialProperties(
            {"look": self.look, "parent": place}, qmlContext(place))
        self.assertIsNotNone(item, component.errorString())
        # Qt's from here on, and gone with the window.
        item.setParent(place)
        return item

    def test_the_view_has_the_window_s_width_while_the_names_are_folded(self):
        margin = self.look.property("spaceApart")
        room = self.look.property("namesRoom")
        self.assertEqual(
            room, self.look.property("namesWidth") + margin)
        whole = self.frame.width()
        for _, name, _, _ in _VIEWS:
            left, top, width, height = self.at(self.found(name))
            self.assertEqual((left, width),
                             (margin + room, whole - margin - room))
            self.assertEqual(top + height, self.frame.height())
        _, top, _, height = self.at(self.found("listPlace"))

        _press(self.view, self.fold)
        self.turn_until_folded()

        for _, name, _, _ in _VIEWS:
            self.assertEqual(
                self.at(self.found(name)),
                (margin, top, whole - margin, height))
        # The press stands above the view and takes none of its width.
        _, above, _, tall = self.at(self.fold)
        self.assertLessEqual(above + tall, top)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_folding_twice_gives_back_the_first_layout(self):
        first = self.layout()

        _press(self.view, self.fold)
        self.turn_until_folded()
        self.assertNotEqual(self.layout(), first)
        _press(self.view, self.fold)
        self.turn_until_open()

        self.assertEqual(self.layout(), first)
        # And each view is reached as before.
        for to, place, _, _ in _VIEWS:
            _press(self.view, self.found(to))
            self.turn_until(
                lambda: self.places_shown() == [place], place)

    def test_the_view_shown_stays_and_keeps_what_was_typed_and_scrolled(self):
        for to, place, stand_in, _ in _VIEWS:
            with self.subTest(view=stand_in):
                _press(self.view, self.found(to))
                self.turn_until(
                    lambda: self.places_shown() == [place], place)
                shown = self.found(stand_in)
                field = self.made_in(self.found(place), "Field.qml")
                self.assertTrue(field.setProperty("typed", "as typed"))
                field.findChild(QQuickItem, "typed").forceActiveFocus()

                for turned in (self.turn_until_folded, self.turn_until_open):
                    _press(self.view, self.fold)
                    turned()

                    self.assertEqual(self.places_shown(), [place])
                    self.assertIs(self.found(stand_in), shown)
                    self.assertIs(field.parentItem(), self.found(place))
                    self.assertEqual(field.property("typed"), "as typed")
                    # A pointer on the press leaves the keyboard where it was.
                    self.assertEqual(
                        self.view.activeFocusItem().objectName(), "typed")

    def test_the_list_stays_scrolled_to_where_it_was(self):
        table = self.found("rows")
        down = table.height()
        self.assertGreater(table.property("contentHeight"), 2 * down)
        self.assertTrue(table.setProperty("contentY", down))
        self.settle()

        for turned in (self.turn_until_folded, self.turn_until_open):
            _press(self.view, self.fold)
            turned()
            self.assertIs(self.found("rows"), table)
            self.assertEqual(table.property("contentY"), down)

    def test_the_list_keeps_the_word_typed_in_its_own_field(self):
        table = self.found("rows")
        field = self.found("narrow")
        every = table.property("count")
        self.assertTrue(field.setProperty("typed", "5"))
        self.settle()
        narrowed = table.property("count")
        self.assertGreater(narrowed, 0)
        self.assertLess(narrowed, every)
        self.assertTrue(table.setProperty(
            "contentY", self.look.property("rowHeight")))
        self.settle()
        at = table.property("contentY")
        self.assertGreater(at, 0)

        for turned in (self.turn_until_folded, self.turn_until_open):
            _press(self.view, self.fold)
            turned()
            self.assertEqual(field.property("typed"), "5")
            self.assertEqual(table.property("count"), narrowed)
            self.assertEqual(table.property("contentY"), at)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_press_says_what_it_will_do(self):
        self.assertEqual(self.fold.property("words"), window.FOLD_WORDS)
        _press(self.view, self.fold)
        self.assertEqual(self.fold.property("words"), window.UNFOLD_WORDS)
        self.turn_until_folded()
        self.assertTrue(self.fold.isVisible())
        _press(self.view, self.fold)
        self.assertEqual(self.fold.property("words"), window.FOLD_WORDS)
        for words in (window.FOLD_WORDS, window.UNFOLD_WORDS):
            self.assertFalse(any(letter.isdigit() for letter in words))

    def test_the_keyboard_alone_reaches_the_press_and_uses_it(self):
        hints = self.app.styleHints()
        self.addCleanup(hints.setTabFocusBehavior, hints.tabFocusBehavior())
        # A Mac as it comes stops Tab at fields alone.
        for stops in (Qt.TabFocusBehavior.TabFocusTextControls,
                      Qt.TabFocusBehavior.TabFocusAllControls):
            for way in (Qt.Key.Key_Tab, Qt.Key.Key_Backtab):
                with self.subTest(stops=stops, way=way):
                    hints.setTabFocusBehavior(stops)
                    self.frame.forceActiveFocus()
                    self.assertFalse(self.underlined(self.fold))
                    _strike(self.view, way)
                    self.assertTrue(self.fold.hasActiveFocus())
                    self.assertTrue(self.underlined(self.fold))
        for key in (Qt.Key.Key_Space, Qt.Key.Key_Return, Qt.Key.Key_Enter):
            with self.subTest(key=key):
                _strike(self.view, key)
                self.turn_until_folded()
                self.assertTrue(self.fold.hasActiveFocus())
                self.assertTrue(self.underlined(self.fold))
                _strike(self.view, key)
                self.turn_until_open()
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_field_hands_the_keyboard_on_to_the_press(self):
        hints = self.app.styleHints()
        self.addCleanup(hints.setTabFocusBehavior, hints.tabFocusBehavior())
        field = self.made_in(self.found("listPlace"), "Field.qml")
        for stops in (Qt.TabFocusBehavior.TabFocusTextControls,
                      Qt.TabFocusBehavior.TabFocusAllControls):
            with self.subTest(stops=stops):
                hints.setTabFocusBehavior(stops)
                field.findChild(QQuickItem, "typed").forceActiveFocus()
                _strike(self.view, Qt.Key.Key_Tab)
                self.assertTrue(self.fold.hasActiveFocus())

    def assert_led_round(self, stops):
        """Tab leads through these and no more, from the fold round to the fold
        again, and back the other way, however Tab is set to stop."""
        hints = self.app.styleHints()
        self.addCleanup(hints.setTabFocusBehavior, hints.tabFocusBehavior())
        for behaviour in (Qt.TabFocusBehavior.TabFocusTextControls,
                          Qt.TabFocusBehavior.TabFocusAllControls):
            hints.setTabFocusBehavior(behaviour)
            for way, path in ((Qt.Key.Key_Tab, stops),
                              (Qt.Key.Key_Backtab, stops[:1] + stops[:0:-1])):
                with self.subTest(behaviour=behaviour, way=way):
                    self.fold.forceActiveFocus()
                    led = []
                    for _ in range(len(path) + 1):
                        led.append(self.view.activeFocusItem().objectName())
                        self.assertEqual(
                            len(_underlined(self.frame)), 1, led)
                        _strike(self.view, way)
                    self.assertEqual(led, path + stops[:1])

    def test_tab_leads_through_what_stands_in_sight_and_round_again(self):
        names = [to for to, _, _, _ in _VIEWS]
        of_the_list = ["typed", "rowKeys"]
        self.assert_led_round(["fold", "toOtherMode", *names, *of_the_list])

        _press(self.view, self.fold)
        # From the press on, and not only once the names are out of sight.
        self.assert_led_round(["fold", "toOtherMode", *of_the_list])
        self.turn_until_folded()
        self.assert_led_round(["fold", "toOtherMode", *of_the_list])
        _press(self.view, self.fold)
        self.turn_until_open()

        for to, place, _, _ in _VIEWS[1:]:
            _press(self.view, self.found(to))
            self.assert_led_round(["fold", "toOtherMode", *names])
            self.turn_until(lambda: self.places_shown() == [place], place)
            self.assert_led_round(["fold", "toOtherMode", *names])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_tab_leads_on_to_the_page_s_parts_while_it_is_shown(self):
        names = [to for to, _, _, _ in _VIEWS]
        (first, *_) = [item for item in _under(self.found("rows"))
                       if item.objectName() == "company" and item.isVisible()]
        _press(self.view, first)
        self.turn_until(
            lambda: self.places_shown() == ["companyPlace"], "companyPlace")
        # The window was handed no way to read a company, so no row is there.
        parts = ["part"] * len(view_company.PARTS)
        self.assert_led_round(["fold", "toOtherMode", *names, *parts])
        _press(self.view, self.fold)
        self.turn_until_folded()
        self.assert_led_round(["fold", "toOtherMode", *parts])
        _press(self.view, self.fold)
        self.turn_until_open()

        # A view that takes its place takes the keyboard, and has the path.
        for to, place, _, _ in (_VIEWS[0], *_VIEWS[2:]):
            with self.subTest(view=to):
                _press(self.view, self.found("toCompany"))
                self.turn_until(
                    lambda: self.places_shown() == ["companyPlace"],
                    "companyPlace")
                (*_, last) = [item for item in _under(
                                  self.found("viewCompany"))
                              if item.objectName() == "part"]
                last.forceActiveFocus()
                _press(self.view, self.found(to))
                self.assertTrue(self.found(to).hasActiveFocus())
                # From the press on, and not only once the page is gone.
                self.fold.forceActiveFocus()
                for _ in range(2 * len(names)):
                    _strike(self.view, Qt.Key.Key_Tab)
                    self.assertNotEqual(
                        self.view.activeFocusItem().objectName(), "part")
                self.turn_until(lambda: self.places_shown() == [place], place)
                self.assert_led_round([
                    "fold", "toOtherMode", *names,
                    *(["typed", "rowKeys"] if to == "toList" else [])])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_keyboard_alone_opens_each_view(self):
        # The list is open as the window opens, and so comes last.
        for _ in ("fold", "toOtherMode", "toList", "toCompany"):
            _strike(self.view, Qt.Key.Key_Tab)
        keys = (Qt.Key.Key_Space, Qt.Key.Key_Return, Qt.Key.Key_Enter)
        for (to, place, _, words), key in zip(_VIEWS[1:], keys + keys):
            with self.subTest(view=to, key=key):
                self.assertTrue(self.found(to).hasActiveFocus())
                self.assertEqual(_underlined(self.frame), [words.NAME])
                _strike(self.view, key)
                self.turn_until(
                    lambda: self.places_shown() == [place], place)
                self.assertTrue(self.found(to).hasActiveFocus())
                self.assertEqual(_underlined(self.frame), [words.NAME])
            _strike(self.view, Qt.Key.Key_Tab)
        # Round by way of the fold and the press beside it.
        for _ in ("fold", "toOtherMode"):
            _strike(self.view, Qt.Key.Key_Tab)
        _strike(self.view, Qt.Key.Key_Space)
        self.turn_until(
            lambda: self.places_shown() == ["listPlace"], "listPlace")
        self.assertEqual(self.said_by_the_qml(), [])

    def lead_to(self, place, folded):
        """Turns the loop until one place alone is shown and the names are in
        sight or folded away, and leaves the window active: a loop that is
        ended closes it, and no arrow leads in one that is closed."""
        width = 0 if folded else self.look.property("namesRoom")
        self.view.show()
        self.app.processEvents()
        since = QElapsedTimer()
        since.start()
        while (self.side.width() != width
               or self.places_shown() != [place]):
            self.assertLess(since.elapsed(), _GIVE_UP_AFTER_MS)
            self.app.processEvents()
        self.assertFalse(self.view.grabWindow().isNull())
        self.assertIsNotNone(self.app.focusWindow())

    def shown_by_a_pointer(self, to, folded):
        """Shows a view by a press of its name, then folds the names away or
        leaves them, by a pointer too."""
        if self.frame.property("folded"):
            _press(self.view, self.fold)
            (stays,) = self.places_shown()
            self.lead_to(stays, False)
        _press(self.view, self.found(to))
        if folded:
            _press(self.view, self.fold)
        (place,) = [place for name, place, _, _ in _VIEWS if name == to]
        self.lead_to(place, folded)

    def assert_on_no_stop(self):
        self.assertTrue(self.frame.hasActiveFocus())
        self.assertEqual(_underlined(self.frame), [])

    def test_an_arrow_leads_to_the_rows_once_the_list_s_name_is_pressed(self):
        for folded in (False, True):
            for before in ("toList", "toUpdate", "toCompany"):
                for key in (Qt.Key.Key_Down, Qt.Key.Key_Up):
                    with self.subTest(folded=folded, before=before, key=key):
                        self.frame.forceActiveFocus()
                        self.shown_by_a_pointer(before, False)
                        self.shown_by_a_pointer("toList", folded)
                        self.assert_on_no_stop()
                        _strike(self.view, key)
                        self.assertTrue(self.found("rowKeys").hasActiveFocus())
                        self.assertEqual(
                            _underlined(self.frame), ["Invented Company 0"])
                        _strike(self.view, Qt.Key.Key_Down)
                        self.assertEqual(
                            _underlined(self.frame), ["Invented Company 1"])
                        _strike(self.view, Qt.Key.Key_Up)
                        self.assertEqual(
                            _underlined(self.frame), ["Invented Company 0"])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_an_arrow_on_no_stop_does_nothing_in_another_view(self):
        rows = self.found("rows")
        for folded in (False, True):
            for to, place, _, _ in _VIEWS[1:]:
                self.frame.forceActiveFocus()
                self.shown_by_a_pointer(to, folded)
                stood = rows.property("currentIndex"), rows.property("contentY")
                for key in (Qt.Key.Key_Down, Qt.Key.Key_Up):
                    with self.subTest(folded=folded, view=to, key=key):
                        _strike(self.view, key)
                        self.assert_on_no_stop()
                        self.assertEqual(
                            (rows.property("currentIndex"),
                             rows.property("contentY")), stood)
                        self.assertEqual(self.places_shown(), [place])
                for way in (Qt.Key.Key_Tab, Qt.Key.Key_Backtab):
                    self.frame.forceActiveFocus()
                    _strike(self.view, way)
                    self.assertTrue(self.fold.hasActiveFocus())
        # Nor from the press on, while the list is still going from sight.
        self.frame.forceActiveFocus()
        self.shown_by_a_pointer("toList", False)
        _press(self.view, self.found("toUpdate"))
        self.assertTrue(rows.isVisible())
        _strike(self.view, Qt.Key.Key_Down)
        self.assert_on_no_stop()
        self.assertEqual(self.said_by_the_qml(), [])

    def test_an_arrow_on_a_stop_of_the_frame_does_nothing(self):
        rows = self.found("rows")
        for folded in (False, True):
            self.shown_by_a_pointer("toList", folded)
            names = [] if folded else [to for to, _, _, _ in _VIEWS]
            for name in ("fold", "toOtherMode", *names):
                self.found(name).forceActiveFocus()
                for key in (Qt.Key.Key_Down, Qt.Key.Key_Up):
                    with self.subTest(folded=folded, on=name, key=key):
                        _strike(self.view, key)
                        self.assertTrue(self.found(name).hasActiveFocus())
                        self.assertEqual(rows.property("currentIndex"), 0)
                        self.assertEqual(self.places_shown(), ["listPlace"])
                        self.assertIs(self.frame.property("folded"), folded)
                        self.assertEqual(
                            self.look.property("mode"), self.MODE.value)

    def test_folding_leads_the_keyboard_from_a_name_to_the_fold(self):
        for to, _, _, _ in _VIEWS:
            with self.subTest(name=to):
                self.found(to).forceActiveFocus()
                _press(self.view, self.fold)
                self.assertTrue(self.fold.hasActiveFocus())
                self.turn_until_folded()
                self.assertEqual(
                    _underlined(self.frame), [window.UNFOLD_WORDS])
                _press(self.view, self.fold)
                self.turn_until_open()

    def test_a_row_opened_leads_the_keyboard_to_what_is_in_sight(self):
        for folded, to in ((False, "toCompany"), (True, "fold")):
            with self.subTest(folded=folded):
                self.found("rowKeys").forceActiveFocus()
                _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Space)
                self.assertIs(
                    _asked(self.frame, "shown === companyPlace"), True)
                self.assertTrue(self.found(to).hasActiveFocus())
                # The key that opened the row does not press what is come to.
                for _ in range(_TURNS):
                    _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Space,
                         True)
                _key(self.view, QEvent.Type.KeyRelease, Qt.Key.Key_Space)
                self.assertIs(self.frame.property("folded"), folded)
                self.turn_until(
                    lambda: self.places_shown() == ["companyPlace"],
                    "the page was never opened")
                # And the next one does.
                _strike(self.view, Qt.Key.Key_Space)
                self.assertIs(self.frame.property("folded"), False)
                self.turn_until_open()
                _press(self.view, self.found("toList"))
                self.turn_until(
                    lambda: self.places_shown() == ["listPlace"],
                    "the list never came back")
                if not folded:
                    _press(self.view, self.fold)
                    self.turn_until_folded()

    def test_a_view_left_by_a_pointer_keeps_no_keyboard(self):
        for name in ("typed", "rowKeys"):
            with self.subTest(stop=name):
                self.found(name).forceActiveFocus()
                _press(self.view, self.found("toUpdate"))
                self.assertTrue(self.found("toUpdate").hasActiveFocus())
                _press(self.view, self.found("toList"))
                self.turn_until(
                    lambda: self.places_shown() == ["listPlace"],
                    "the list never came back")

    def test_a_key_held_down_presses_once(self):
        self.fold.forceActiveFocus()
        _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Space)
        self.assertEqual(self.fold.opacity(), self.look.property("held"))
        for _ in range(_TURNS):
            _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Space, True)
        self.assertIs(self.frame.property("folded"), True)
        _key(self.view, QEvent.Type.KeyRelease, Qt.Key.Key_Space)
        self.assertEqual(self.fold.opacity(), 1)
        _strike(self.view, Qt.Key.Key_Space)
        self.assertIs(self.frame.property("folded"), False)

    def test_no_name_of_a_view_is_in_reach_while_the_names_are_folded(self):
        names = [self.found(to) for to, _, _, _ in _VIEWS]
        # The rows of the list come to stand where the names stood, and one
        # pressed opens a company.
        self.found("rows").setEnabled(False)

        _press(self.view, self.fold)

        # From the press on, and not only once the names are out of sight.
        self.assertTrue(names[-1].isVisible())
        for turned in (lambda: None, self.turn_until_folded):
            turned()
            for name in names:
                self.assertFalse(name.isEnabled())
                _press(self.view, name)
                self.assertIs(
                    _asked(self.frame, "shown === listPlace"), True)
        for name in names:
            self.assertFalse(name.isVisible())
        self.assertEqual(self.places_shown(), ["listPlace"])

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
        is drawn as it was once the pointer leaves. Its texts stay put, and a
        signed press alone says its words beside itself. What is out of sight
        of the item it stands within shows none."""
        says = ([thing.property("words")] if thing.property("signed")
                else [])

        def texts():
            return [(text.property("text"),
                     text.mapRectToScene(text.boundingRect()).getRect())
                    for text in _under(self.view.contentItem())
                    if text.inherits("QQuickText") and text.isVisible()
                    and text.property("text") not in says]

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
        self.assertEqual(self.said_beside(thing), says)
        _leave(self.view)
        self.assertEqual(self.said_beside(thing), [])
        self.assertEqual(_signs(self.view.contentItem()), [])
        self.assertTrue(self.view.grabWindow() == was, "a sign was left")

    def said_beside(self, thing):
        """The words in sight under a signed press."""
        return [text.property("text") for text in _under(thing)
                if thing.property("signed") and text.inherits("QQuickText")
                and text.isVisible()]

    def folded_and_not(self):
        """Runs what follows with the names in sight, then folded away."""
        yield False
        self.assertTrue(self.frame.setProperty("folded", True))
        self.turn_until_folded()
        yield True

    def narrowed_to(self, width):
        """The window's picture once it is so many pixels wide."""
        self.view.show()
        self.view.resize(width, self.view.height())
        self.app.processEvents()
        self.assertEqual(self.frame.width(), width)
        return self.view.grabWindow()

    def turns_to(self):
        """The words of the press that turns the mode."""
        return window.MODE_WORDS[
            Qt.ColorScheme.Light if self.MODE is Qt.ColorScheme.Dark
            else Qt.ColorScheme.Dark]

    def signed(self):
        """Each press that shows a sign: the press, its sign, the words it has
        as the window stands, and whether they stand on its right."""
        folded = self.frame.property("folded")
        return (
            (self.found("toOtherMode"), self.found("modeSign"),
             self.turns_to(), False),
            (self.fold, self.found("foldSign"),
             window.UNFOLD_WORDS if folded else window.FOLD_WORDS, True))

    def hold(self, item):
        """Presses in the middle of an item, and does not let go."""
        at = item.mapToScene(item.boundingRect().center())
        QCoreApplication.sendEvent(self.view, QMouseEvent(
            QEvent.Type.MouseButtonPress, at,
            QPointF(self.view.mapToGlobal(at.toPoint())),
            Qt.MouseButton.LeftButton, Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier))

    def test_the_sign_is_of_the_mode_a_press_turns_to(self):
        turns, sign = self.found("toOtherMode"), self.found("modeSign")
        for folded in self.folded_and_not():
            for keyed in (False, True):
                with self.subTest(folded=folded, keyed=keyed):
                    (turns if keyed else self.frame).forceActiveFocus()
                    _leave(self.view)
                    self.assert_sign(sign, self.MODE is Qt.ColorScheme.Dark)
        _press(self.view, turns)
        _leave(self.view)
        self.assert_sign(sign, self.MODE is Qt.ColorScheme.Light)
        _press(self.view, turns)
        _leave(self.view)
        self.assert_sign(sign, self.MODE is Qt.ColorScheme.Dark)
        self.assertEqual(self.said_by_the_qml(), [])

    def assert_sign(self, sign, sun):
        """A sun is drawn, or a moon, in the ink of a thing to press."""
        image = self.view.grabWindow()
        at = sign.mapToScene(QPointF(0, 0)).toPoint()
        for points, drawn in ((_OF_A_SUN, sun), (_OF_A_MOON, not sun)):
            for point in points:
                for part, wanted in zip(
                        image.pixelColor(at + QPoint(*point)).getRgb(),
                        self.look.property(
                            "pressInk" if drawn else "ground").getRgb()):
                    self.assertAlmostEqual(
                        part, wanted, delta=_A_STEP_OF_COLOUR, msg=point)

    def test_the_fold_s_sign_is_a_window_with_its_left_side_filled(self):
        sign = self.found("foldSign")
        self.assertEqual(
            (sign.width(), sign.height()),
            (self.found("modeSign").width(), self.found("modeSign").height()))
        for folded in self.folded_and_not():
            for keyed in (False, True):
                with self.subTest(folded=folded, keyed=keyed):
                    (self.fold if keyed else self.frame).forceActiveFocus()
                    _leave(self.view)
                    image = self.view.grabWindow()
                    at = sign.mapToScene(QPointF(0, 0)).toPoint()
                    for points, name in ((_OF_A_WINDOW, "pressInk"),
                                         (_NOT_OF_A_WINDOW, "ground")):
                        for point in points:
                            self.assertEqual(
                                image.pixelColor(at + QPoint(*point)),
                                self.look.property(name), point)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_sign_takes_no_room_from_what_stands_below_it(self):
        apart, close, row, names = (self.look.property(name) for name in (
            "spaceApart", "spaceClose", "rowHeight", "namesRoom"))
        self.assertEqual(self.at(self.found("toList"))[:2],
                         (apart, close + row + apart))
        for folded in self.folded_and_not():
            with self.subTest(folded=folded):
                self.assertEqual(self.at(self.fold), (apart, close, row, row))
                left = apart + (0 if folded else names)
                self.assertEqual(
                    self.at(self.found("listPlace")),
                    (left, close + row, self.frame.width() - left,
                     self.frame.height() - close - row))

    def test_no_part_of_the_sign_shows_that_is_hidden_at_rest(self):
        for folded in self.folded_and_not():
            for press, sign, _, _ in self.signed():
                with self.subTest(folded=folded, press=press.objectName()):
                    self.assert_nothing_hidden(press, sign)
                    self.assertIs(self.frame.property("folded"), folded)

    def assert_nothing_hidden(self, turns, sign):
        """How much a sign covers of each pixel is the same at rest, under a
        pointer and while its press is held."""
        ground, ink, tint = (self.look.property(name) for name in (
            "ground", "pressInk", "restedTint"))
        over, held = (self.look.property(name) for name in (
            "restedAlpha", "held"))

        def laid(colour, on, alpha):
            return [part * alpha + under * (1 - alpha)
                    for part, under in zip(colour.getRgb(), on)]

        at = sign.mapRectToScene(sign.boundingRect()).toRect()
        points = [QPoint(x, y) for x in range(at.left(), at.right() + 1)
                  for y in range(at.top(), at.bottom() + 1)]
        _leave(self.view)
        image = self.view.grabWindow()
        # How much of each pixel the sign covers.
        covers = {
            (point.x(), point.y()):
            (image.pixelColor(point).red() - ground.red())
            / (ink.red() - ground.red()) for point in points}
        self.assertGreater(min(covers.values()), -0.02)
        self.assertLess(max(covers.values()), 1.02)
        self.assertEqual(round(min(covers.values())), 0)
        self.assertEqual(round(max(covers.values())), 1)
        for pressed in (False, True):
            _rest(self.view, turns)
            if pressed:
                self.hold(turns)
            fades = held if pressed else 1
            self.assertEqual(turns.opacity(), fades)
            image = self.view.grabWindow()
            behind = laid(tint, ground.getRgb(), over * fades)
            for point, cover in covers.items():
                for part, wanted in zip(
                        image.pixelColor(*point).getRgb(),
                        laid(ink, behind, cover * fades)):
                    self.assertAlmostEqual(
                        part, wanted, delta=2 * _A_STEP_OF_COLOUR,
                        msg=(pressed, point))
        # Let go outside of it, so that nothing is pressed.
        at = QPointF(1, 1)
        for kind, button, held_down in (
                (QEvent.Type.MouseMove, Qt.MouseButton.NoButton,
                 Qt.MouseButton.LeftButton),
                (QEvent.Type.MouseButtonRelease, Qt.MouseButton.LeftButton,
                 Qt.MouseButton.NoButton)):
            QCoreApplication.sendEvent(self.view, QMouseEvent(
                kind, at, QPointF(self.view.mapToGlobal(at.toPoint())),
                button, held_down, Qt.KeyboardModifier.NoModifier))
        self.assertEqual(turns.opacity(), 1)
        self.assertEqual(self.look.property("mode"), self.MODE.value)

    def test_the_words_of_the_sign_are_shown_to_a_pointer_and_the_keyboard(
            self):
        for folded in self.folded_and_not():
            for press, _, says, on_right in self.signed():
                with self.subTest(folded=folded, press=press.objectName()):
                    self.assert_says_beside(press, says, on_right)
        self.assertEqual(self.said_by_the_qml(), [])

    def assert_says_beside(self, press, says, on_right):
        """A signed press shows these words on its one side while a pointer
        rests on it or the keyboard is on it, and they move nothing."""
        whole = self.at_rect(self.frame)
        self.frame.forceActiveFocus()
        _leave(self.view)
        at_rest, stood = self.view.grabWindow(), self.layout_but(press)
        self.assertEqual(self.said_beside(press), [])
        for rests, keyed in ((True, False), (False, True), (True, True)):
            with self.subTest(rests=rests, keyed=keyed):
                (press if keyed else self.frame).forceActiveFocus()
                _rest(self.view, press) if rests else _leave(self.view)
                self.assertFalse(self.view.grabWindow() == at_rest)
                words = self.words_beside(press)
                self.assertEqual(words.property("text"), says)
                self.assertIs(words.property("font").underline(), keyed)
                self.assertEqual(
                    _underlined(self.frame), [says] if keyed else [])
                self.assertEqual(
                    words.property("color"), self.look.property("pressInk"))
                at = self.at_rect(words)
                self.assertTrue(whole.contains(at))
                # As far from the press on the one side as on the other.
                close = self.look.property("spaceClose")
                if on_right:
                    self.assertEqual(
                        at.left(), self.at_rect(press).right() + close)
                else:
                    self.assertAlmostEqual(
                        at.right(), self.at_rect(press).left() - close)
                # They touch nothing that is in sight.
                for other in (self.fold, self.found("toOtherMode"),
                              self.found("foldSign"), self.found("modeSign"),
                              self.found("toList"), self.found("listPlace")):
                    self.assertFalse(at.intersects(self.at_rect(other)))
                self.assertEqual(self.layout_but(press), stood)
        self.frame.forceActiveFocus()
        _leave(self.view)
        self.assertEqual(self.said_beside(press), [])
        self.assertTrue(self.view.grabWindow() == at_rest)

    def words_beside(self, press):
        """The one text in sight under a signed press."""
        (words,) = [text for text in _under(press)
                    if text.inherits("QQuickText") and text.isVisible()]
        return words

    def layout_but(self, press):
        """Where each item of the frame stands but those of one press, and
        where that press does."""
        own = list(_under(press))[1:]
        table = self.found("rows")
        return [(item, self.at(item), item.isVisible(), item.opacity())
                for item in _under(self.frame)
                if item not in own and not table.isAncestorOf(item)]

    def test_the_words_can_be_read_over_what_they_lie_on_and_leave_it_be(self):
        for folded in self.folded_and_not():
            for at, (press, _, _, on_right) in enumerate(self.signed()):
                other = self.signed()[1 - at][0]
                for keyed in (False, True):
                    with self.subTest(folded=folded, keyed=keyed,
                                      press=press.objectName()):
                        self.assert_lies_over(press, other, on_right, keyed)
        self.assertEqual(self.said_by_the_qml(), [])

    def assert_lies_over(self, press, other, on_right, keyed):
        """In a window so narrow that the words of a signed press lie over the
        other, they are drawn as they are alone, and a press there is the
        other's."""
        (press if keyed else self.frame).forceActiveFocus()
        _leave(self.view) if keyed else _rest(self.view, press)
        words = self.words_beside(press)
        wide = self.view.width()

        def drawn(image):
            return image.copy(self.at_pixels(words))

        alone = drawn(self.view.grabWindow())
        # So far that they reach the other's sign, and not its press alone.
        over = self.look.property("signSize")
        if on_right:
            apart = self.at_pixels(other).left() - self.at_pixels(words).right()
        else:
            apart = self.at_pixels(words).left() - self.at_pixels(other).right()
        narrow = self.narrowed_to(wide - apart - over)
        if not keyed:
            _rest(self.view, press)
            narrow = self.view.grabWindow()
        lies_on = self.at_pixels(other).intersected(self.at_pixels(words))
        self.assertGreater(lies_on.width(), 0)
        _, sign, _, _ = [
            each for each in self.signed() if each[0] is other][0]
        self.assertTrue(
            self.at_pixels(sign).intersects(self.at_pixels(words)))
        self.assertTrue(
            self.at_pixels(self.frame).contains(self.at_pixels(words)))
        self.assertTrue(drawn(narrow) == alone)

        def pressed():
            return self.frame.property("folded"), self.look.property("mode")

        # A press on what they lie over is that thing's, and one more there
        # turns it back.
        (folded, mode), at = pressed(), QPointF(lies_on.center())
        for turned in (True, False):
            for kind, held in (
                    (QEvent.Type.MouseButtonPress, Qt.MouseButton.LeftButton),
                    (QEvent.Type.MouseButtonRelease,
                     Qt.MouseButton.NoButton)):
                QCoreApplication.sendEvent(self.view, QMouseEvent(
                    kind, at, QPointF(self.view.mapToGlobal(at.toPoint())),
                    Qt.MouseButton.LeftButton, held,
                    Qt.KeyboardModifier.NoModifier))
            now_folded, now = pressed()
            self.assertIs(
                now_folded, folded != (turned and other is self.fold))
            self.assertIs(
                now != mode, turned and other is not self.fold)
        _leave(self.view)
        self.narrowed_to(wide)
        self.turn_until(
            lambda: self.side.width() == (
                0 if folded else self.look.property("namesRoom")),
            "the names were left part way")

    def at_pixels(self, item):
        return item.mapRectToScene(item.boundingRect()).toAlignedRect()

    def test_the_press_is_called_by_its_words_where_it_cannot_be_seen(self):
        for folded in self.folded_and_not():
            _leave(self.view)
            for press, _, says, _ in self.signed():
                with self.subTest(folded=folded, press=press.objectName()):
                    called = QAccessible.queryAccessibleInterface(press)
                    self.assertIsNotNone(called)
                    self.assertEqual(called.role(), QAccessible.Role.Button)
                    self.assertEqual(
                        called.text(QAccessible.Text.Name), says)
        # And by the other words once it is pressed, as a reader presses it.
        for press, says in (
                (self.found("toOtherMode"), window.MODE_WORDS[self.MODE]),
                (self.fold, window.FOLD_WORDS)):
            called = QAccessible.queryAccessibleInterface(press)
            self.assertNotEqual(called.text(QAccessible.Text.Name), says)
            does = called.actionInterface()
            does.doAction(does.pressAction())
            self.assertEqual(called.text(QAccessible.Text.Name), says)
        self.assertNotEqual(self.look.property("mode"), self.MODE.value)
        self.assertIs(self.frame.property("folded"), False)

    def test_the_fold_and_the_sign_stand_apart_while_both_fit(self):
        turns = self.found("toOtherMode")
        for folded in self.folded_and_not():
            with self.subTest(folded=folded):
                both = (self.fold.x() + self.fold.width() + turns.width()
                        + self.frame.width() - turns.x() - turns.width())
                least = int(-(-both // 1))
                for width in (640, 320, least + 1, least):
                    self.narrowed_to(width)
                    self.assertFalse(
                        self.at_rect(turns).intersects(
                            self.at_rect(self.fold)), width)
                    self.assertTrue(
                        self.at_rect(self.frame).contains(
                            self.at_rect(turns)), width)
                self.narrowed_to(least - 1)
                self.assertTrue(
                    self.at_rect(turns).intersects(self.at_rect(self.fold)))

    def at_rect(self, item):
        return item.mapRectToScene(item.boundingRect())

    def test_each_name_and_the_frame_s_presses_answer_a_resting_pointer(self):
        for to, _, _, _ in _VIEWS:
            with self.subTest(name=to):
                self.assert_answers(self.found(to))
        self.assert_answers(self.fold)
        self.assert_answers(self.found("toOtherMode"))
        self.assertEqual(self.said_by_the_qml(), [])

    def test_no_name_answers_a_pointer_while_the_names_are_folded(self):
        self.found("rows").setEnabled(False)
        name = self.found("toUpdate")
        at = name.mapToScene(name.boundingRect().center())
        _rest(self.view, at)
        self.assertEqual(len(_signs(self.view.contentItem())), 1)

        self.fold.forceActiveFocus()
        _strike(self.view, Qt.Key.Key_Space)

        # From the press on, and wherever the pointer moves. What comes to
        # stand where the names stood may answer for itself.
        for turned in (lambda: None, self.turn_until_folded):
            turned()
            self.assertEqual(_signs(self.side), [])
            for to, _, _, _ in _VIEWS:
                _rest(self.view, self.found(to))
                self.assertEqual(_signs(self.side), [], to)

    def test_a_resting_pointer_s_sign_is_told_from_each_that_stands(self):
        chosen, press = self.found("toList"), self.found("toUpdate")

        def drawn(item):
            image = self.view.grabWindow()
            return image.copy(item.mapRectToScene(
                item.boundingRect()).toAlignedRect())

        def mark(item):
            (found,) = [child for child in _under(item)
                        if child.inherits("QQuickRectangle")
                        and child.property("color")
                        == self.look.property("chosenInk")]
            return found.opacity()

        states = []
        # The rule beside the view that is open is drawn with and without the
        # sign, and a pointer brings it to no other name.
        _leave(self.view)
        self.assertEqual((mark(chosen), mark(press)), (1, 0))
        _rest(self.view, press)
        self.assertEqual((mark(chosen), mark(press)), (1, 0))
        _rest(self.view, chosen)
        self.assertEqual((mark(chosen), mark(press)), (1, 0))
        ends = chosen.mapRectToScene(chosen.boundingRect()).toAlignedRect()
        self.assertEqual(
            self.view.grabWindow().pixelColor(ends.x(), ends.center().y()),
            self.look.property("chosenInk"))
        # The name of the open view and the same name of one that is not, each
        # with the background and without: no two are drawn alike.
        for opened in (True, False):
            self.assertTrue(chosen.setProperty("chosen", opened))
            for rests in (True, False):
                _rest(self.view, chosen) if rests else _leave(self.view)
                states.append(drawn(chosen))
        for one, state in enumerate(states):
            for other in states[one + 1:]:
                self.assertFalse(state == other, one)
        self.assertTrue(chosen.setProperty("chosen", True))
        _leave(self.view)
        (sign,) = [shape for shape in _shapes(chosen)
                   if shape.property("color")
                   == self.look.property("chosenInk")]
        self.assertEqual(sign.width(), self.look.property("markWidth"))
        self.assert_round(sign, self.look.property("chosenInk"))
        states.clear()

        def line():
            """The fold and the words beside it, which are no part of its own
            size."""
            return self.view.grabWindow().copy(
                0, 0, self.view.width(), int(self.side.y()))

        # At rest, under a pointer, with the keyboard, with both, and pressed:
        # no two are drawn alike.
        for rests, keyed in (
                (False, False), (True, False), (False, True), (True, True)):
            (self.fold if keyed else self.frame).forceActiveFocus()
            _rest(self.view, self.fold) if rests else _leave(self.view)
            self.assertIs(self.underlined(self.fold), keyed)
            self.assertEqual(len(_signs(self.view.contentItem())), rests)
            self.assertEqual(self.fold.opacity(), 1)
            states.append(line())
        self.frame.forceActiveFocus()
        at = self.fold.mapToScene(self.fold.boundingRect().center())
        _rest(self.view, at)
        QCoreApplication.sendEvent(self.view, QMouseEvent(
            QEvent.Type.MouseButtonPress, at,
            QPointF(self.view.mapToGlobal(at.toPoint())),
            Qt.MouseButton.LeftButton, Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier))
        self.assertEqual(self.fold.opacity(), self.look.property("held"))
        self.assertEqual(len(_signs(self.view.contentItem())), 1)
        states.append(line())
        for one, state in enumerate(states):
            for other in states[one + 1:]:
                self.assertFalse(state == other, one)

    def test_the_names_fold_over_the_look_s_one_length_of_time(self):
        (behaviour,) = [child for child in self.side.children()
                        if child.inherits("QQuickBehavior")]
        self.assertEqual(
            _asked(behaviour, "folding.duration"),
            self.look.property("changeOfView"))
        self.assertEqual(
            _asked(behaviour, "folding.easing.type"),
            self.look.property("easing"))
        room = self.look.property("namesRoom")

        _press(self.view, self.fold)

        # The loop has not turned since the press.
        self.assertEqual(self.side.width(), room)
        self.turn_until(
            lambda: 0 < self.side.width() < room, "the fold was a cut")
        self.turn_until_folded()

    def test_a_window_opened_again_has_the_names_in_sight(self):
        first = self.layout()
        _press(self.view, self.fold)
        self.turn_until_folded()
        self.view.close()

        self.setUp()

        self.assertIs(self.frame.property("folded"), False)
        self.assertEqual(self.layout(), first)


class FoldInTheDarkTest(FoldTest):
    """The names folded away in the dark mode: every test above, run again."""

    MODE = Qt.ColorScheme.Dark


class _System(QObject):
    """What stands in for the system: the mode it states, which a test may
    change while a window is open. With no screen Qt states none, whatever it
    is asked for."""

    changed = Signal()

    def __init__(self, states):
        super().__init__()
        self._states = states

    def _stated(self):
        return self._states.value

    def state(self, mode):
        self._states = mode
        self.changed.emit()

    colorScheme = Property(int, _stated, notify=changed)


class ModeTest(_FrameCase):
    """The press that turns the window to its other mode, over a list of
    invented companies, where the system states no mode."""

    STATES = Qt.ColorScheme.Unknown

    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        # The shell's own QML files, but that the look asks the stand-in.
        cls.folder = QTemporaryDir()
        package = QDir(window.QML.toLocalFile())
        for name in package.entryList(["*.qml"], QDir.Filter.Files):
            copy = cls.folder.filePath(name)
            if name != "Look.qml":
                assert QFile.copy(package.filePath(name), copy), name
                continue
            with open(package.filePath(name), encoding="utf-8") as file:
                text = file.read()
            asks = "Application.styleHints.colorScheme"
            assert text.count(asks) == 1
            with open(copy, "w", encoding="utf-8") as file:
                file.write(text.replace(asks, "theSystem.colorScheme"))

    @classmethod
    def tearDownClass(cls):
        super().tearDownClass()
        cls.folder.remove()

    def load(self):
        self.system = _System(self.STATES)
        makes, folder = window._window, window.QML

        def told():
            view = makes()
            view.rootContext().setContextProperty("theSystem", self.system)
            return view

        window._window = told
        window.QML = QUrl.fromLocalFile(self.folder.path() + "/")
        try:
            return window.load(_invented_list())
        finally:
            window._window, window.QML = makes, folder

    def setUp(self):
        super().setUp()
        self.turns = self.found("toOtherMode")
        self.opened, self.other = (
            (Qt.ColorScheme.Dark, Qt.ColorScheme.Light)
            if self.STATES is Qt.ColorScheme.Dark
            else (Qt.ColorScheme.Light, Qt.ColorScheme.Dark))
        self.colours = {mode: self.colours_in(mode)
                        for mode in (self.opened, self.other)}

    def colours_in(self, mode):
        """The name of each colour of the look in a mode, by its value."""
        component = QQmlComponent(
            self.view.engine(), window.QML.resolved(QUrl("Look.qml")))
        look = component.create()
        self.assertIsNotNone(look, component.errorString())
        self.assertTrue(look.setProperty("mode", mode.value))
        names = [look.metaObject().property(at).name()
                 for at in range(look.metaObject().propertyCount())]
        colours = {look.property(name).name(): name for name in names
                   if name == "ground" or name.endswith(("Ink", "ink"))
                   or name == "restedTint"}
        self.assertEqual(len(colours), 10)
        return colours

    def drawn(self, mode):
        """Each thing of the window that has a colour, in sight or not, and the
        look's name for that colour in a mode."""
        _leave(self.view)
        drawn = []
        for item in _under(self.frame):
            if any(item.inherits(kind) for kind in (
                    "QQuickText", "QQuickTextInput", "QQuickRectangle")):
                colour = item.property("color").name()
                self.assertIn(
                    colour, self.colours[mode],
                    (item.objectName(), item.property("text"), mode))
                drawn.append((item, self.colours[mode][colour]))
        for _, _, view, _ in _VIEWS:
            within = list(_under(self.found(view)))
            self.assertTrue(any(item in within for item, _ in drawn), view)
        return drawn

    def assert_in(self, mode):
        """The window is in a mode, and its press says what it will do."""
        turns_to = self.other if mode is self.opened else self.opened
        self.assertIs(
            self.look.property("dark"), mode is Qt.ColorScheme.Dark)
        self.assertEqual(
            self.turns.property("words"), window.MODE_WORDS[turns_to])
        corner = self.view.grabWindow().pixelColor(0, 0)
        self.assertEqual(self.colours[mode].get(corner.name()), "ground")

    def stands(self):
        """Each item of the window but the press itself: where it stands, and
        what it says."""
        _leave(self.view)
        self.settle()
        turns = list(_under(self.turns))
        return [(item, item.mapRectToScene(item.boundingRect()).getRect(),
                 item.isVisible(), item.opacity(), item.property("text"),
                 item.property("font"))
                for item in _under(self.frame) if item not in turns]

    def open_view(self, to, place):
        _press(self.view, self.found(to))
        self.turn_until(
            lambda: (self.places_shown() == [place]
                     and self.found(place).opacity() == 1), place)

    def test_the_window_opens_in_the_mode_the_system_states(self):
        self.assertEqual(self.look.property("mode"), self.STATES.value)
        self.assert_in(self.opened)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_press_turns_every_view_and_a_press_again_turns_it_back(self):
        # The list's rows are made as they come in sight, and the page says
        # more of a company that was picked.
        (first, *_) = [item for item in _under(self.found("rows"))
                       if item.objectName() == "company" and item.isVisible()]
        _press(self.view, first)
        self.turn_until(
            lambda: self.places_shown() == ["companyPlace"], "companyPlace")
        for to, place, view, _ in _VIEWS:
            with self.subTest(view=view):
                self.open_view(to, place)
                was = self.drawn(self.opened)
                # At once: the event loop does not turn after the press.
                _press(self.view, self.turns)
                self.assertEqual(self.drawn(self.other), was)
                self.assert_in(self.other)
                _press(self.view, self.turns)
                self.assertEqual(self.drawn(self.opened), was)
                self.assert_in(self.opened)
                self.assertEqual(self.places_shown(), [place])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_view_opened_after_the_press_is_in_the_mode_pressed_for(self):
        _press(self.view, self.turns)
        for to, place, _, _ in _VIEWS[1:] + _VIEWS[:1]:
            self.open_view(to, place)
            self.drawn(self.other)
            self.assert_in(self.other)

    def test_the_window_follows_the_system_until_it_is_pressed(self):
        modes = (Qt.ColorScheme.Dark, Qt.ColorScheme.Light,
                 Qt.ColorScheme.Unknown, Qt.ColorScheme.Dark)
        for states in (*modes, self.STATES):
            self.system.state(states)
            self.assertEqual(self.look.property("mode"), states.value)
            self.assertIs(
                self.look.property("dark"), states is Qt.ColorScheme.Dark)
        for pressed_for in (self.other, self.opened):
            _press(self.view, self.turns)
            for states in modes:
                with self.subTest(pressed_for=pressed_for, states=states):
                    self.system.state(states)
                    self.assert_in(pressed_for)
            self.system.state(self.STATES)

    def test_a_window_opened_again_is_in_the_system_s_mode(self):
        for presses in (1, 2):
            with self.subTest(presses=presses):
                for _ in range(presses):
                    _press(self.view, self.turns)
                self.view.close()

                self.setUp()

                self.assertEqual(
                    self.look.property("mode"), self.STATES.value)
                self.assert_in(self.opened)

    def test_the_press_is_in_sight_in_each_view_folded_or_not(self):
        whole = self.frame.mapRectToScene(self.frame.boundingRect())
        for folded in (False, True):
            for to, place, view, _ in _VIEWS:
                with self.subTest(folded=folded, view=view):
                    self.open_view(to, place)
                    if folded:
                        _press(self.view, self.found("fold"))
                        self.turn_until(
                            lambda: self.found("side").width() == 0, "side")
                    self.assertTrue(self.turns.isVisible())
                    self.assertTrue(self.turns.isEnabled())
                    self.assertEqual(self.turns.opacity(), 1)
                    at = self.turns.mapRectToScene(self.turns.boundingRect())
                    self.assertTrue(whole.contains(at))
                    for other in ("fold", "side", place):
                        other = self.found(other)
                        self.assertFalse(at.intersects(other.mapRectToScene(
                            other.boundingRect())))
                    # Nothing lies over it that would take the press.
                    _press(self.view, self.turns)
                    self.assert_in(self.other)
                    _press(self.view, self.turns)
                    if folded:
                        _press(self.view, self.found("fold"))
                        self.turn_until(
                            lambda: self.found("side").width()
                            == self.look.property("namesRoom"), "side")

    def test_the_words_are_plain_and_differ_by_mode(self):
        said = list(window.MODE_WORDS.values())
        self.assertEqual(
            set(window.MODE_WORDS),
            {Qt.ColorScheme.Light, Qt.ColorScheme.Dark})
        self.assertNotEqual(*said)
        self.assertIn("light", window.MODE_WORDS[Qt.ColorScheme.Light])
        self.assertIn("dark", window.MODE_WORDS[Qt.ColorScheme.Dark])
        for words in said:
            self.assertFalse(any(letter.isdigit() for letter in words))
        _press(self.view, self.turns)
        (shown,) = [item.property("text") for item in _under(self.turns)
                    if item.inherits("QQuickText")]
        self.assertEqual(shown, window.MODE_WORDS[self.opened])

    def test_each_key_presses_it_once(self):
        self.turns.forceActiveFocus()
        mode, then = self.other, self.opened
        for key in (Qt.Key.Key_Space, Qt.Key.Key_Return, Qt.Key.Key_Enter):
            with self.subTest(key=key):
                _key(self.view, QEvent.Type.KeyPress, key)
                self.assertEqual(
                    self.turns.opacity(), self.look.property("held"))
                for _ in range(_TURNS):
                    _key(self.view, QEvent.Type.KeyPress, key, True)
                self.assert_in(mode)
                _key(self.view, QEvent.Type.KeyRelease, key)
                self.assertEqual(self.turns.opacity(), 1)
                self.assertEqual(
                    _underlined(self.frame), [window.MODE_WORDS[then]])
                mode, then = then, mode

    def test_it_fades_while_a_pointer_holds_it(self):
        at = self.turns.mapToScene(self.turns.boundingRect().center())
        QCoreApplication.sendEvent(self.view, QMouseEvent(
            QEvent.Type.MouseButtonPress, at,
            QPointF(self.view.mapToGlobal(at.toPoint())),
            Qt.MouseButton.LeftButton, Qt.MouseButton.LeftButton,
            Qt.KeyboardModifier.NoModifier))
        self.assertEqual(self.turns.opacity(), self.look.property("held"))
        self.assert_in(self.opened)

    def test_the_other_mode_moves_nothing_but_the_press_s_own_words(self):
        self.assertTrue(self.found("narrow").setProperty("typed", "5"))
        self.settle()
        self.assertTrue(self.found("rows").setProperty(
            "contentY", self.look.property("rowHeight")))
        self.found("typed").forceActiveFocus()
        for folded in (False, True):
            if folded:
                _press(self.view, self.found("fold"))
                self.turn_until(
                    lambda: self.found("side").width() == 0, "side")
            for to, place, view, _ in _VIEWS:
                if folded and view != "viewList":
                    continue
                with self.subTest(folded=folded, view=view):
                    if not folded:
                        self.open_view(to, place)
                    was = self.stands()
                    # A list makes the rows near those in sight as it has time.
                    for _ in range(_GIVE_UP_AFTER_MS // _SETTLE_MS):
                        before, was = was, self.stands()
                        if was == before:
                            break
                    keyed = self.view.activeFocusItem()
                    top, right = self.turns.y(), (
                        self.turns.x() + self.turns.width())
                    for _ in range(2):
                        _press(self.view, self.turns)
                        self.assertEqual(self.stands(), was)
                        self.assertIs(self.view.activeFocusItem(), keyed)
                        self.assertEqual(self.turns.y(), top)
                        self.assertEqual(
                            self.turns.x() + self.turns.width(), right)
            if not folded:
                self.open_view("toList", "listPlace")


class ModeWhereTheSystemIsLightTest(ModeTest):
    """Every test above, where the system states the light mode."""

    STATES = Qt.ColorScheme.Light


class ModeWhereTheSystemIsDarkTest(ModeTest):
    """Every test above, where the system states the dark mode."""

    STATES = Qt.ColorScheme.Dark
