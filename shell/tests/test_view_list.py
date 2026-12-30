"""The stand-in for the list: it loads with no complaint, says which
view it is, and is reached from the frame."""

import unittest

from PySide6.QtCore import (
    QCoreApplication,
    QEvent,
    QPointF,
    Qt,
    QTimer,
    qInstallMessageHandler,
)
from PySide6.QtGui import QGuiApplication, QMouseEvent
from PySide6.QtQml import QQmlExpression, qmlContext
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import view_list, window

_SETTLE_MS = 200
_LOOK_EVERY_MS = 10
_GIVE_UP_AFTER_MS = 10_000

# What the frame calls the view's stand-in, its place, and the thing pressed
# to reach it.
_STAND_IN = "viewList"
_PLACE = "listPlace"
_TO = "toList"


def _texts(item):
    """Every text under an item, in the order they are laid out."""
    if item.inherits("QQuickText"):
        yield item
    for child in item.childItems():
        yield from _texts(child)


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


class ListStandInTest(unittest.TestCase):

    maxDiff = None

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
        self.view = window.load()
        # Each of Qt's errors names the file it is in, and is said whole.
        errors = [error.toString() for error in self.view.errors()]
        self.assertEqual(errors, [], "\n".join(errors))
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        self.stand_in = self.found(_STAND_IN)
        self.place = self.found(_PLACE)
        self.view.show()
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

    def test_its_model_says_which_view_it_is_and_nothing_of_a_figure(self):
        words = view_list.View()

        self.assertEqual(words.name, "The list")
        self.assertEqual(words.name, view_list.NAME)
        self.assertEqual(words.says, view_list.SAYS)
        self.assertIn("stand-in", words.says)
        for text in (words.name, words.says):
            self.assertTrue(text.strip())
            self.assertFalse(any(letter.isdigit() for letter in text), text)

    def test_it_loads_with_no_complaint_and_shows_its_model_s_words(self):
        texts = list(_texts(self.stand_in))

        self.assertEqual(
            [text.property("text") for text in texts],
            [view_list.NAME, view_list.SAYS])
        for text in texts:
            answer, undefined = QQmlExpression(
                qmlContext(text), text,
                "textFormat === Text.PlainText").evaluate()
            self.assertFalse(undefined)
            self.assertIs(answer, True, text.property("text"))
        self.assertIs(self.stand_in.parentItem(), self.place)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_it_is_reached_from_the_frame(self):
        # The frame opens on the list, so another view is reached first and
        # the list is come back to.
        self.assertTrue(self.stand_in.isVisible())
        _press(self.view, self.found("toCompany"))
        self.turn_until(
            lambda: not self.stand_in.isVisible(),
            "the list never gave way to another view")

        _press(self.view, self.found(_TO))

        self.turn_until(
            lambda: (self.place.opacity() == 1
                     and not self.found("companyPlace").isVisible()),
            "the list never came to be the one shown")
        self.assertTrue(self.stand_in.isVisible())
        self.assertIs(self.found(_TO).property("chosen"), True)
        self.assertEqual(self.said_by_the_qml(), [])
