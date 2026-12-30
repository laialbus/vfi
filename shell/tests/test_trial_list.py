"""The trial list loads with no screen, over every invented row."""

import unittest

from PySide6.QtCore import QTimer, qInstallMessageHandler
from PySide6.QtGui import QGuiApplication
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import trial_rows, window

_SETTLE_MS = 200


class TrialListTest(unittest.TestCase):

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

    def settle(self, view):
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
        self.assertFalse(view.grabWindow().isNull())

    def said_by_the_qml(self):
        # Qt's own notices, such as a font it looked up where no screen is,
        # come under a category of Qt's. What a QML file gets wrong does not.
        return [text for category, text in self.messages
                if not category.startswith("qt.")]

    def test_the_view_holds_the_model_s_count_of_rows(self):
        view = window.load()

        self.assertEqual([error.toString() for error in view.errors()], [])
        self.assertEqual(view.status(), QQuickView.Status.Ready)
        table = view.rootObject().findChild(QQuickItem, "trialTable")
        self.assertIsNotNone(table)
        self.assertEqual(table.property("rows"), 5028)
        self.assertEqual(table.property("columns"), len(trial_rows.TITLES))
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_view_reaches_the_last_row_with_no_complaint(self):
        view = window.load()
        self.assertEqual(view.status(), QQuickView.Status.Ready)
        table = view.rootObject().findChild(QQuickItem, "trialTable")
        view.show()
        self.settle(view)
        self.assertEqual(table.property("topRow"), 0)

        table.setProperty(
            "contentY", table.property("contentHeight") - table.height())
        self.settle(view)

        self.assertEqual(table.property("bottomRow"), 5027)
        self.assertEqual(
            table.property("rightColumn"), len(trial_rows.TITLES) - 1)
        self.assertEqual(self.said_by_the_qml(), [])
