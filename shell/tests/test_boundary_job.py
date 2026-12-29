"""A job of the engine's: started, read, stopped, and taken at each of its ends.

The job is the engine's stand-in, which runs until it is stopped and then ends
the way it was asked to. Every result it hands back is invented.
"""

import time
import unittest

import vfi_boundary

_GIVE_UP_AFTER_S = 10
_BETWEEN_READS_S = 0.001

_ENDINGS = ("done", "refused", "failed")
_PLAIN = (str, int, bool)


def _until(holds):
    """Reads `holds` until it is true, and fails where it never is."""
    give_up = time.monotonic() + _GIVE_UP_AFTER_S
    while not holds():
        if time.monotonic() > give_up:
            raise AssertionError("the job did not get there in time")
        time.sleep(_BETWEEN_READS_S)


def _ended(ending):
    """Runs the stand-in to its end and returns the job and what it handed over."""
    job = vfi_boundary.stand_in(ending)
    job.stop()
    _until(job.is_finished)
    return job, job.take()


def _leaves(value):
    """Yields every value in what was handed over that holds no other."""
    if type(value) is dict:
        for name, held in value.items():
            yield name
            yield from _leaves(held)
    elif type(value) is list:
        for held in value:
            yield from _leaves(held)
    else:
        yield value


class JobTest(unittest.TestCase):

    def test_a_job_runs_until_it_is_stopped(self):
        job = vfi_boundary.stand_in("done")
        self.addCleanup(job.stop)

        _until(lambda: job.steps() > 0)
        seen = job.steps()
        _until(lambda: job.steps() > seen)
        self.assertFalse(job.is_finished())

        job.stop()
        _until(job.is_finished)
        ended = job.take()

        self.assertEqual(ended["state"], "done")
        self.assertGreater(ended["steps"], seen)
        self.assertEqual(job.steps(), ended["steps"])

    def test_take_refuses_while_the_job_runs(self):
        job = vfi_boundary.stand_in("done")
        self.addCleanup(job.stop)

        with self.assertRaisesRegex(RuntimeError, "still running"):
            job.take()

        self.assertFalse(job.is_finished())
        job.stop()
        _until(job.is_finished)
        self.assertEqual(job.take()["state"], "done")

    def test_take_hands_the_result_over_once(self):
        job, _ = _ended("done")

        with self.assertRaisesRegex(RuntimeError, "taken already"):
            job.take()

        self.assertTrue(job.is_finished())
        job.stop()

    def test_a_result_is_invented_rows_whose_figures_are_text(self):
        _, ended = _ended("done")

        self.assertEqual(sorted(ended), ["rows", "state", "steps"])
        self.assertEqual(ended["rows"], [
            {"place": 1, "name": "Invented Alder Works",
             "figure": "0.1250000000000000000000000000000000"},
            {"place": 2, "name": "Invented Brindle Quay",
             "figure": "-3.500000000000000000000000000000000"},
            {"place": 3, "name": "Invented Cinder Vale",
             "figure": "1204.000000000000000000000000000000"},
        ])

    def test_a_refusal_is_a_value_with_the_cause_the_engine_named(self):
        _, ended = _ended("refused")

        self.assertEqual(ended, {
            "state": "refused",
            "cause": "the stand-in was asked to refuse",
        })

    def test_a_panic_is_a_value_with_its_words_and_raises_nothing(self):
        _, ended = _ended("failed")

        self.assertEqual(ended, {
            "state": "failed",
            "words": "the stand-in was asked to fail",
        })

    def test_nothing_handed_over_is_a_float(self):
        for ending in _ENDINGS:
            with self.subTest(ending=ending):
                _, ended = _ended(ending)
                kinds = {type(leaf) for leaf in _leaves(ended)}
                self.assertLessEqual(kinds, set(_PLAIN))

    def test_an_ending_the_stand_in_does_not_have_is_the_caller_s_error(self):
        with self.assertRaisesRegex(ValueError, "was asked for"):
            vfi_boundary.stand_in("planted")
