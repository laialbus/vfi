"""A timer keeps firing while a job of the engine's runs.

`docs/adr/gui-toolkit.md` asks for this test: a stand-in that runs until
stopped, a timer that goes on firing beside it, and no wait before the end.
The only call that waits for a job is behind `take`, so what is held is that
`take` refuses at every tick until the job has finished.
"""

import unittest

from PySide6.QtCore import QCoreApplication, QTimer

import vfi_boundary

_TICK_MS = 5
_TICKS_BEFORE_THE_STOP = 20
_GIVE_UP_AFTER_MS = 10_000


class TimerTest(unittest.TestCase):

    @classmethod
    def setUpClass(cls):
        cls.app = QCoreApplication.instance() or QCoreApplication(
            ["vfi-shell-test"])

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
        # A job that never ends would otherwise hold the run for ever.
        QTimer.singleShot(_GIVE_UP_AFTER_MS, self.app.quit)
        ticker.start()
        self.app.exec()
        ticker.stop()

        self.assertGreaterEqual(len(steps), _TICKS_BEFORE_THE_STOP)
        self.assertEqual(len(refusals), len(steps))
        self.assertEqual(steps, sorted(steps))
        self.assertGreater(steps[-1], steps[0])
        self.assertEqual([end["state"] for end in ended], ["done"])
        self.assertGreaterEqual(ended[0]["steps"], steps[-1])
