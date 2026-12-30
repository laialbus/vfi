"""The day, and the refusal of a place inside the repository.

Both are the engine's, through its module `vfi_boundary`: the shell reads no
clock for a date and checks no path. An operation handed where a store, a
journal or a folder stands refuses one inside the repository the module was
built from, before it opens or makes anything.

The places inside the repository are worked out from where this file stands,
and nothing stands at any of them, before a test or after it. The store and
the journal that stand outside it are written by the engine's own stand-in
into a folder made for this run, over invented filers.
"""

import time
import unittest

from PySide6.QtCore import QDate, QFileInfo, Qt, QTemporaryDir, QUrl

import vfi_boundary

_GIVE_UP_AFTER_S = 60
_BETWEEN_READS_S = 0.001

_DIGITS = 3
_FILERS = 3

# The repository's top folder, two above the folder this file stands in.
_REPOSITORY = QUrl.fromLocalFile(__file__).resolved(QUrl("../../")).toLocalFile()
# A name nothing in the repository has.
_NOTHING_HERE = "nothing-stands-here"

_SAYS_INSIDE = " is inside the repository at "
_SAYS_WHERE_IT_IS_KEPT = ". It is kept outside it, in a folder beside it"

# What the module made for this run: the folder, and where each file stands.
_made = {}


def _taken(job):
    """Reads `job` until it has finished, and returns what it hands over."""
    give_up = time.monotonic() + _GIVE_UP_AFTER_S
    while not job.is_finished():
        if time.monotonic() > give_up:
            raise AssertionError("the job did not finish in time")
        time.sleep(_BETWEEN_READS_S)
    return job.take()


def setUpModule():
    folder = QTemporaryDir()
    if not folder.isValid():
        raise AssertionError("no folder could be made for the run")
    written = _taken(vfi_boundary.stand_in_corpus(folder.path(), _FILERS))
    if written["state"] != "done":
        raise AssertionError(f"the stand-in wrote no corpus: {written}")
    held = _taken(vfi_boundary.premises_held(written["store"]))
    if held["state"] != "done":
        raise AssertionError(f"no premises were read: {held}")
    # The folder is removed when nothing holds it.
    _made.update(folder=folder, premises=held["premises"], **written)


def tearDownModule():
    _made.clear()


def _request(as_of):
    return {
        "as_of": as_of,
        "premises": _made["premises"][0],
        "screen": [],
        "ranking": {"criteria": [
            {"metric": "return_on_assets", "better": "higher", "weight": "1"},
        ]},
    }


def _list(store, journal, as_of="2026-12-17"):
    return _taken(
        vfi_boundary.ranked_list(store, journal, _request(as_of), _DIGITS))


def _inside():
    """Places inside the repository where nothing stands, each with why."""
    below = _REPOSITORY + "shell/tests/" + _NOTHING_HERE
    return {
        "in a folder that is there": below,
        "in a folder that is not made yet": below + "/not-made/a-file",
        "at the top": _REPOSITORY + _NOTHING_HERE,
    }


class InsideTheRepositoryTest(unittest.TestCase):

    def setUp(self):
        self.assertTrue(QFileInfo(_REPOSITORY + "ANCHORS.md").isFile())
        self._nothing_stands()
        self.addCleanup(self._nothing_stands)

    def _nothing_stands(self):
        for place in _inside().values():
            self.assertFalse(QFileInfo.exists(place), place)

    def _refused_as_inside(self, ended, what, place):
        """Holds that `ended` is the engine's refusal of `what` at `place`."""
        self.assertEqual(sorted(ended), ["cause", "state"])
        self.assertEqual(ended["state"], "refused")
        cause = ended["cause"]
        self.assertTrue(
            cause.startswith(f"the {what} at {place}{_SAYS_INSIDE}"), cause)
        self.assertTrue(cause.endswith(_SAYS_WHERE_IT_IS_KEPT), cause)

    def test_a_list_refuses_a_store_inside_the_repository(self):
        for why, place in _inside().items():
            with self.subTest(why=why):
                ended = _list(place, _made["journal"])

                self._refused_as_inside(ended, "store", place)
                self.assertFalse(QFileInfo.exists(place))

    def test_a_list_refuses_a_journal_inside_the_repository(self):
        for why, place in _inside().items():
            with self.subTest(why=why):
                ended = _list(_made["store"], place)

                self._refused_as_inside(ended, "journal", place)
                self.assertFalse(QFileInfo.exists(place))

    def test_the_premises_refuse_a_store_inside_the_repository(self):
        for why, place in _inside().items():
            with self.subTest(why=why):
                ended = _taken(vfi_boundary.premises_held(place))

                self._refused_as_inside(ended, "store", place)
                self.assertFalse(QFileInfo.exists(place))

    def test_the_stand_in_refuses_a_folder_inside_the_repository(self):
        for why, place in _inside().items():
            with self.subTest(why=why):
                ended = _taken(vfi_boundary.stand_in_corpus(place, _FILERS))

                self._refused_as_inside(ended, "folder", place)
                self.assertFalse(QFileInfo.exists(place))

    def test_the_repository_s_own_top_folder_is_refused_as_a_store(self):
        held = _taken(vfi_boundary.premises_held(_REPOSITORY))
        listed = _list(_REPOSITORY, _made["journal"])

        self._refused_as_inside(held, "store", _REPOSITORY)
        self._refused_as_inside(listed, "store", _REPOSITORY)

    def test_a_place_outside_the_repository_is_answered_as_it_was(self):
        nowhere = _made["folder"].filePath("no-store-is-here")

        listed = _list(_made["store"], _made["journal"])
        unnamed = _list(_made["store"], nowhere)
        no_store = _taken(vfi_boundary.premises_held(nowhere))

        self.assertEqual(listed["state"], "done")
        self.assertEqual(unnamed["state"], "done")
        self.assertEqual(
            no_store, {"state": "refused", "cause": "no store is at the path"})
        self.assertFalse(QFileInfo.exists(nowhere))


class DayTest(unittest.TestCase):

    def test_the_day_comes_back_as_a_full_date(self):
        day = vfi_boundary.today()

        self.assertIs(type(day), str)
        self.assertEqual([len(part) for part in day.split("-")], [4, 2, 2])
        read = QDate.fromString(day, Qt.DateFormat.ISODate)
        self.assertTrue(read.isValid(), day)
        self.assertEqual(read.toString(Qt.DateFormat.ISODate), day)

    def test_the_day_is_taken_as_an_as_of_date(self):
        day = vfi_boundary.today()

        listed = _list(_made["store"], _made["journal"], as_of=day)

        self.assertEqual(listed["state"], "done", listed)
        self.assertEqual(listed["made"]["request"]["as_of"], day)

    def test_text_that_is_no_full_date_is_refused_as_an_as_of_date(self):
        listed = _list(_made["store"], _made["journal"], as_of="17 December")

        self.assertEqual(sorted(listed), ["cause", "kind", "said", "state"])
        self.assertEqual(listed["state"], "refused")
        self.assertEqual(
            listed["cause"],
            "the ranking was refused: "
            "the as-of date 17 December is no full-date")
        self.assertEqual(listed["kind"], "as_of_not_a_date")
        self.assertEqual(listed["said"]["state"], "written")
