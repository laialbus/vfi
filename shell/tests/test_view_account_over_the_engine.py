"""A figure's account over what the engine hands: every metric of its
catalogue, every term one names, and what it makes of invented companies.

The engine makes a store of invented companies in a folder that goes when the
run ends. Nothing here asks a network for anything or opens a store of
anyone's, and no sentence of the engine's is pinned, so that this holds with a
part written and without.

Run by the tests' runner, this file opens nothing a person must watch. Started
by a person, from `shell/` and with the engine's module built, it opens the
window on the account of one figure of an invented company. A metric's name and
a company's place may be given, such as `return_on_assets 21` for one that is
absent. With no place there is no figure but its words alone:

    .venv/bin/python -m tests.test_view_account_over_the_engine
"""

import sys
import time
import unittest

import vfi_boundary
from PySide6.QtCore import QTemporaryDir, QTimer, qInstallMessageHandler
from PySide6.QtGui import QGuiApplication
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import view_account, view_list, window

_SETTLE_MS = 20
_GIVE_UP_AFTER_S = 60
_COMPANIES = 28
_DIGITS = 3
_STEPS = 24

# The places of the stand-in's table, at the head of
# crates/boundary/src/stand_in_corpus.rs, whose absences are read here.
_PLACES = range(17, _COMPANIES + 1)

_TO_OPEN = ("net_margin", "24")


def _ended(job):
    """What a job came to. No window is open while this waits."""
    until = time.monotonic() + _GIVE_UP_AFTER_S
    while not job.is_finished():
        if time.monotonic() > until:
            raise TimeoutError("the job never ended")
        time.sleep(0.001)
    return job.take()


class _Corpus:
    """Invented companies as the engine keeps them, and what it gives of
    each."""

    def __init__(self):
        self._folder = QTemporaryDir()
        self._kept = _ended(vfi_boundary.stand_in_corpus(
            self._folder.path(), _COMPANIES))

    def company(self, place):
        return _ended(vfi_boundary.company(
            self._kept["store"], self._kept["journal"], f"999999{place:04}",
            _DIGITS, _STEPS))


def _outcomes(company):
    """Each outcome of a company, with the day its period ends on."""
    for at in company["results"]:
        period = at["period"]
        for outcome in at["metrics"]:
            yield outcome, period.get("at") or period["end"]


def _under(item):
    yield item
    for child in item.childItems():
        yield from _under(child)


def _seen(item, name):
    return [found for found in _under(item)
            if found.objectName() == name and found.isVisible()]


def _says(item, name):
    return [found.property("text") for found in _seen(item, name)]


class OverTheEngineTest(unittest.TestCase):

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
        cls.catalogue = _ended(vfi_boundary.catalogue())
        cls.entries = {
            kind: {entry[name]: entry for entry in cls.catalogue[entries]}
            for kind, entries, name in (
                ("term", "terms", "name"), ("metric", "metrics", "name"),
                ("setting", "settings", "name"),
                ("concept", "concepts", "concept"),
                ("reason", "reasons", "name"))}

    @classmethod
    def tearDownClass(cls):
        qInstallMessageHandler(None)

    def setUp(self):
        self.messages.clear()
        self.model = view_account.View(catalogue=self.catalogue)
        self.view = window.load(account=self.model)
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        frame = self.view.rootObject()
        self.account = frame.findChild(QQuickItem, "viewAccount")
        self.assertTrue(frame.setProperty(
            "shown", frame.findChild(QQuickItem, "accountPlace")))
        self.view.show()
        self.settle()

    def tearDown(self):
        self.assertEqual([text for category, text in self.messages
                          if not category.startswith("qt.")], [])

    def settle(self):
        ends = QTimer()
        ends.setSingleShot(True)
        ends.setInterval(_SETTLE_MS)
        ends.timeout.connect(self.app.quit)
        ends.start()
        self.app.exec()
        ends.stop()
        self.assertFalse(self.view.grabWindow().isNull())

    def tell(self, *told):
        self.model.tell(*told)
        self.settle()

    def rows(self):
        """Each row in sight: its label, and each passage to the right."""
        return [(*_says(entry, "label"), _seen(entry, "passage"))
                for entry in _seen(self.account, "entry")]

    def assert_told(self, passage, sentence, otherwise):
        """Holds that a passage shows each run of a sentence, whole and in
        order, each quoted one between its marks with a sign that leads to
        where it stands. Or that it shows the words given, where the sentence
        is not written."""
        (shown,) = _says(passage, "words")
        places = dict(zip(
            _says(passage, "sign"), _says(passage, "where"), strict=True))
        if sentence["state"] != "written":
            self.assertEqual((shown, places), (otherwise, {}))
            return
        quoted = []
        for run in sentence["runs"]:
            words = run["words"]
            if run["kind"] == "quoted":
                words = f"“{words}”"
            self.assertTrue(shown.startswith(words), (shown, words))
            shown = shown.removeprefix(words)
            if run["kind"] == "quoted":
                # No sign begins another that stands in the same part.
                (sign,) = [sign for sign in places if shown.startswith(sign)]
                self.assertEqual(places[sign], run["cited"])
                shown = shown.removeprefix(sign)
                quoted.append(run["cited"])
        self.assertEqual(shown, "")
        self.assertEqual(set(places.values()), set(quoted))
        self.assertEqual(len(places), len(set(quoted)))

    def assert_named(self, row, named):
        """Holds that a row shows a term an entry names, with its explanation
        or the words that it is not yet written."""
        label, passages = row
        entry = self.entries[named["kind"]][named["name"]]
        explained = entry[{"term": "explanation", "concept": "what_it_is",
                           "metric": "measures", "setting": "meaning"}[
                               named["kind"]]]
        if named["kind"] == "term":
            self.assertEqual(label, entry["term"])
        else:
            self.assert_plain_name(label, named["name"], entry)
        self.assert_told(
            passages[0], explained, view_account.TERM_NOT_WRITTEN)
        source = entry.get("source", {"state": "none"})
        self.assertEqual(
            len(passages), 1 + (explained["state"] == "written"
                                and source["state"] != "none"))
        for passage in passages[1:]:
            self.assert_told(passage, source, view_account.SOURCE_NOT_WRITTEN)

    def assert_plain_name(self, shown, name, entry):
        plain_name = entry["plain_name"]
        self.assertEqual(
            shown,
            "".join(run["words"] for run in plain_name["runs"])
            if plain_name["state"] == "written"
            else view_list.NAME_NOT_WRITTEN.format(name=name))

    def test_every_metric_has_its_four_parts_its_source_and_its_form(self):
        self.assertGreater(len(self.catalogue["metrics"]), 0)
        for metric in self.catalogue["metrics"]:
            with self.subTest(metric=metric["name"]):
                self.tell(metric["name"])

                (title,) = _says(self.account, "name")
                self.assert_plain_name(title, metric["name"], metric)
                rows = self.rows()
                for (label, (passage,)), (part, stands) in zip(
                        rows, {"measures": "What it measures",
                               "high": "A high figure",
                               "low": "A low figure",
                               "misleads": "Where it misleads",
                               "source": "Where it comes from"}.items()):
                    self.assertEqual(label, stands)
                    self.assert_told(
                        passage, metric[part], view_account.NOT_WRITTEN)
                label, (passage,) = rows[len(view_account.PARTS)]
                self.assertEqual(label, view_account.FORM)
                self.assertEqual(_says(passage, "words"), [metric["meaning"]])

    def test_every_term_an_entry_names_is_shown_with_its_explanation(self):
        kinds = set()
        for metric in self.catalogue["metrics"]:
            with self.subTest(metric=metric["name"]):
                self.tell(metric["name"])

                terms = self.rows()[len(view_account.PARTS) + 1:]
                for row, named in zip(
                        terms, metric["terms_named"], strict=True):
                    self.assert_named(row, named)
                    kinds.add(named["kind"])
        self.assertLessEqual({"term", "concept", "metric"}, kinds)

    def test_every_kind_of_outcome_is_shown_as_handed(self):
        corpus = _Corpus()
        met = set()
        for place in _PLACES:
            for outcome, year in _outcomes(corpus.company(place)):
                kind = (
                    ("value", outcome["figure"]["states_another_number"],
                     bool(outcome["notes"]))
                    if outcome["state"] == "value" else
                    tuple((reason["reason"], reason.get("shape"))
                          for reason in outcome["reasons"]))
                if kind in met:
                    continue
                met.add(kind)
                with self.subTest(place=place, metric=outcome["metric"]):
                    self.assert_outcome(outcome, year)
        self.assertLessEqual(
            {("value", True, False), ("value", False, False)}, met)
        self.assertGreater(len(met), 2)
        self.assertTrue(any(len(kind) > 1 and kind[0] != "value"
                            for kind in met))

    def assert_outcome(self, outcome, year):
        self.tell(outcome["metric"], outcome, year, "Example Birch Ltd")
        figures = _says(self.account, "figure")
        rows = self.rows()[2:]
        if outcome["state"] == "value":
            figure = outcome["figure"]
            self.assertEqual(figures, [figure["written"]])
            form = (view_account.ROUNDED if figure["states_another_number"]
                    else view_account.SAME)
            (words,) = _says(self.account, "figureWords")
            self.assertTrue(words.startswith(
                form.format(shorter=figure["shorter"])))
            sentences = [note["said"] for note in outcome["notes"]]
            otherwise = view_list.NOTE_NOT_WRITTEN
        else:
            self.assertEqual(figures, [])
            sentences = [reason["said"] for reason in outcome["reasons"]]
            otherwise = view_list.REASON_NOT_WRITTEN
            # Each of the engine's reasons has a longer account.
            self.assertEqual(len(rows[0][1]), 2)
        for (_, passages), sentence in zip(rows, sentences):
            self.assert_told(passages[0], sentence, otherwise)
        # A term a sentence names is explained, as the entry's are.
        named = list(
            self.entries["metric"][outcome["metric"]]["terms_named"])
        for sentence in sentences:
            named += [term for term in sentence["terms_named"]
                      if term not in named]
        terms = rows[len(sentences) + len(view_account.PARTS) + 1:]
        self.assertGreaterEqual(len(terms), len(named))
        for row, term in zip(terms, named):
            if term in self.entries["metric"][
                    outcome["metric"]]["terms_named"]:
                self.assert_named(row, term)
        shown = [label for label, _ in terms]
        for term in named:
            if term["kind"] == "term":
                self.assertEqual(
                    shown.count(self.entries["term"][term["name"]]["term"]),
                    1)


def main() -> int:
    """Opens the window on the account of one figure.

    Returns:
        The exit status: the event loop's, or 1 where the QML did not load.
    """
    app = QGuiApplication(sys.argv)
    metric, *place = sys.argv[1:] or _TO_OPEN
    account = view_account.View(catalogue=_ended(vfi_boundary.catalogue()))
    view = window.load(account=account)
    if view.status() != QQuickView.Status.Ready:
        return 1
    if place:
        company = _Corpus().company(int(place[0]))
        last = company["years"][-1]
        outcome = next((
            outcome for at in company["results"]
            if at["period"] in (last["year"], last["closes_at"])
            for outcome in at["metrics"] if outcome["metric"] == metric), None)
        account.tell(metric, outcome, last["closes_at"]["at"],
                     company["name"].get("text", ""))
    else:
        account.tell(metric)
    frame = view.rootObject()
    frame.setProperty("shown", frame.findChild(QQuickItem, "accountPlace"))
    view.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
