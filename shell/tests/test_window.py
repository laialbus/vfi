"""The frame starts with no screen: its QML loads, the event loop turns, and
each of the six views is reached from it."""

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
from PySide6.QtGui import QGuiApplication, QMouseEvent
from PySide6.QtQml import QQmlExpression, qmlContext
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
# each, the place it is shown in, the stand-in that stands there, and the
# words its model hands it.
_VIEWS = (
    ("toList", "listPlace", "viewList", view_list),
    ("toCompany", "companyPlace", "viewCompany", view_company),
    ("toAccount", "accountPlace", "viewAccount", view_account),
    ("toMadeUnder", "madeUnderPlace", "viewMadeUnder", view_made_under),
    ("toUpdate", "updatePlace", "viewUpdate", view_update),
    ("toShortlist", "shortlistPlace", "viewShortlist", view_shortlist),
)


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


class FrameTest(unittest.TestCase):

    maxDiff = None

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
        self.view = window.load()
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

    def test_the_frame_opens_on_the_list_with_the_trial_in_its_place(self):
        self.assertEqual(self.places_shown(), ["listPlace"])
        self.assertIs(self.found("toList").property("chosen"), True)

        table = self.found("trialTable")
        above = table.parentItem()
        while above is not None and above.objectName() != "listPlace":
            above = above.parentItem()
        self.assertIsNotNone(above)
        self.assertTrue(table.isVisible())
        self.assertEqual(table.property("rows"), 5028)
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
        handed += [text for _, _, _, words in _VIEWS
                   for text in (words.NAME, words.SAYS)]
        trial = self.found("trial")
        texts = []

        def gather(item):
            # The trial list names no text format and shows invented
            # figures. It goes with the trial.
            if item is trial:
                return
            if item.inherits("QQuickText"):
                texts.append(item)
            for child in item.childItems():
                gather(child)

        gather(self.frame)

        self.assertEqual(
            sorted(text.property("text") for text in texts), sorted(handed))
        for text in texts:
            shows = text.property("text")
            self.assertIs(
                _asked(text, "textFormat === Text.PlainText"), True, shows)
            self.assertFalse(
                any(letter.isdigit() for letter in shows), shows)
        self.assertGreater(len(list(_under(trial))), 1)
