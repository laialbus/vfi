"""The shell starts with no screen: its QML loads and the event loop turns."""

import unittest

from PySide6.QtCore import QTimer
from PySide6.QtGui import QGuiApplication
from PySide6.QtQuick import QQuickView, QQuickWindow

from vfi_shell import window

_TURNS = 3
_GIVE_UP_AFTER_MS = 10_000


class WindowTest(unittest.TestCase):

    @classmethod
    def setUpClass(cls):
        # Neither a screen nor a graphics card is asked of the machine: the
        # platform is named here and not left to the environment, so the test
        # runs the same wherever it is started, and the software renderer
        # draws where no graphics card is.
        QQuickWindow.setSceneGraphBackend("software")
        cls.app = QGuiApplication.instance() or QGuiApplication(
            ["vfi-shell-test", "-platform", "offscreen"])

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
        # A loop that never turns would otherwise hold the run for ever.
        QTimer.singleShot(_GIVE_UP_AFTER_MS, self.app.quit)
        ticker.start()
        self.app.exec()
        ticker.stop()

        self.assertEqual(len(turns), _TURNS)
        self.assertFalse(view.grabWindow().isNull())
