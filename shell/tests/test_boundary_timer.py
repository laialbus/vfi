"""A timer keeps firing while a job of the engine's runs.

`docs/adr/gui-toolkit.md` asks for this test: a stand-in that runs until
stopped, a timer that goes on firing beside it, and no wait before the end.
The only call that waits for a job is behind `take`, so what is held is that
`take` refuses at every tick until the job has finished.
"""

import unittest

from PySide6.QtCore import QTimer
from PySide6.QtGui import QGuiApplication

import vfi_boundary

_TICK_MS = 5
_TICKS_BEFORE_THE_STOP = 20
_GIVE_UP_AFTER_MS = 10_000


class TimerTest(unittest.TestCase):

    @classmethod
    def setUpClass(cls):
        # No window is shown here. The application is one that can hold a
        # window because a process has one, and a later file's test may show
        # a window in it.
        cls.app = QGuiApplication.instance() or QGuiApplication(
            ["vfi-shell-test", "-platform", "offscreen"])

    def test_the_timer_fires_and_take_refuses_until_the_job_ends(self):
        job = vfi_boundary.stand_in("done")
        self.addCleanup(job.stop)
        steps = []
        refusals = []
        ended = []
        ticker = QTimer()
        ticker.setInterval(_TICK_MS)

        def tick():
            if job.is_finished():
                ended.append(job.take())
                self.app.quit()
                return
            steps.append(job.steps())
            try:
                ended.append(job.take())
            except RuntimeError as refusal:
                refusals.append(str(refusal))
            if len(steps) == _TICKS_BEFORE_THE_STOP:
                job.stop()

        ticker.timeout.connect(tick)
        # A job that never ends would otherwise hold the run for ever. It is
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

        self.assertGreaterEqual(len(steps), _TICKS_BEFORE_THE_STOP)
        self.assertEqual(len(refusals), len(steps))
        self.assertEqual(steps, sorted(steps))
        self.assertGreater(steps[-1], steps[0])
        self.assertEqual([end["state"] for end in ended], ["done"])
        self.assertGreaterEqual(ended[0]["steps"], steps[-1])
