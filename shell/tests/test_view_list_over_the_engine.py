"""The ranked list over what the engine hands, all of it invented.

The engine makes a store of invented companies in a folder that goes when the
run ends, and ranks them. Nothing here asks a network for anything or opens a
store of anyone's.

`(cd shell && .venv/bin/python -m tests.test_view_list_over_the_engine)` opens
the window over such a list, where a word can be typed and a title picked.
"""

import sys
import time
import unittest

import vfi_boundary
from PySide6.QtCore import (
    QEventLoop,
    QTemporaryDir,
    QTimer,
    qInstallMessageHandler,
)
from PySide6.QtGui import QGuiApplication
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import view_list, window

_SETTLE_MS = 100
_GIVE_UP_AFTER_S = 60
_COMPANIES = 24
_COMPANIES_TO_OPEN = 300
_DIGITS = 3

_NOTICE = "Every company, name and figure on this list is invented."


def _ended(job):
    """What a job came to. No window is open while this waits."""
    until = time.monotonic() + _GIVE_UP_AFTER_S
    while not job.is_finished():
        if time.monotonic() > until:
            raise TimeoutError("the job never ended")
        time.sleep(0.001)
    return job.take()


class _Corpus:
    """Invented companies in a store of their own, and what asks for a list
    over them."""

    def __init__(self, companies):
        self._folder = QTemporaryDir()
        kept = _ended(vfi_boundary.stand_in_corpus(
            self._folder.path(), companies))
        self._store, self._journal = kept["store"], kept["journal"]
        self.request = {
            "as_of": "2026-12-17",
            "premises": _ended(vfi_boundary.premises_held(
                self._store))["premises"][0],
            "screen": [{"kind": "within", "metric": "return_on_assets",
                        "lower": {"figure": "0", "inclusive": True}}],
            "ranking": {"criteria": [
                {"metric": "return_on_assets", "better": "higher",
                 "weight": "2"},
                {"metric": "debt_to_equity", "better": "lower",
                 "weight": "1"},
                {"metric": "current_ratio", "better": "higher",
                 "weight": "1"}]}}

    def ask(self, request):
        return vfi_boundary.ranked_list(
            self._store, self._journal, request, _DIGITS)


def _under(item):
    yield item
    for child in item.childItems():
        yield from _under(child)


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
        cls.corpus = _Corpus(_COMPANIES)
        cls.listed = _ended(cls.corpus.ask(cls.corpus.request))

    @classmethod
    def tearDownClass(cls):
        qInstallMessageHandler(None)

    def setUp(self):
        self.assertEqual(self.listed["state"], "done", self.listed)
        self.messages.clear()
        self.model = view_list.View(
            catalogue=self.catalogue, ask=self.corpus.ask, notice=_NOTICE)
        self.view = window.load(self.model)
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        self.view.show()

    def settle(self):
        # A loop of its own. Qt closes every window where an application is
        # told to quit, and a closed window tells its page of no new size.
        loop = QEventLoop()
        ends = QTimer()
        ends.setSingleShot(True)
        ends.setInterval(_SETTLE_MS)
        ends.timeout.connect(loop.quit)
        ends.start()
        loop.exec()
        self.assertFalse(self.view.grabWindow().isNull())

    def show(self, listed):
        """Shows a list in a window tall enough to hold every row of it."""
        self.model.show(listed)
        rows = self.view.rootObject().findChild(QQuickItem, "rows")
        # The height the list states is a guess until it has laid out every
        # row, so the window grows until the rows have room.
        until = time.monotonic() + _GIVE_UP_AFTER_S
        while (rows.height() < rows.property("contentHeight")
               and time.monotonic() < until):
            self.view.resize(self.view.width(), 1 + int(
                self.view.height() - rows.height()
                + rows.property("contentHeight")))
            self.settle()
        self.assertEqual(
            len(self.named(rows, "row")), rows.property("count"))
        self.assertEqual([text for category, text in self.messages
                          if not category.startswith("qt.")], [])

    def named(self, item, name):
        return sorted(
            (found for found in _under(item)
             if found.objectName() == name and found.isVisible()),
            key=lambda found: found.mapToScene(
                found.boundingRect().topLeft()).toTuple()[::-1])

    def said(self, item, name):
        return [text.property("text") for text in self.named(item, name)]

    def companies(self):
        root = self.view.rootObject()
        return [row for row in self.named(root, "row")
                if self.named(row, "company")]

    def assert_words(self, text):
        """Words, and neither a zero, a dash nor nothing in their place."""
        self.assertGreater(
            len([word for word in text.split()
                 if any(letter.isalpha() for letter in word)]), 1, repr(text))

    def test_the_list_the_engine_made_is_shown_as_it_was_handed(self):
        order = self.listed["order"]
        self.assertEqual(order["kind"], "scored")
        self.show(self.listed)

        rows = self.companies()
        scored = order["companies"]
        beside = self.listed["apart"] + [
            out["company"] for out in self.listed["screened_out"]]
        self.assertGreater(len(self.listed["apart"]), 0)
        self.assertGreater(len(self.listed["screened_out"]), 0)
        self.assertEqual(len(rows), len(scored) + len(beside))
        for row, handed in zip(rows, scored):
            self.assertEqual(
                self.said(row, "place"), [str(handed["place"])])
            self.assertEqual(sorted(self.said(row, "figure")), sorted([
                handed["score"]["shorter"],
                *(placed["figure"]["shorter"]
                  for placed in handed["criteria"])]))
        for row, company in zip(
                rows, [handed["company"] for handed in scored] + beside):
            for field, name in (("name", "company"), ("ticker", "ticker")):
                (shown,) = self.said(row, name)
                if company[field]["state"] == "held":
                    self.assertEqual(shown, company[field]["text"])
                else:
                    self.assert_words(shown)
        for row in rows[len(scored):]:
            self.assertEqual(self.named(row, "figure"), [])
            because = self.said(row, "because")
            self.assertGreater(len(because), 0)
            for words in because:
                self.assert_words(words)

    def reasons(self):
        for entry in self.catalogue["reasons"]:
            yield entry["name"], entry["said"]
            for shape in entry["shapes"]:
                yield f"{entry['name']}.{shape['name']}", shape["said"]

    def test_every_reason_and_way_of_being_listed_apart_is_in_words(self):
        """The engine's own row listed apart, handed again with each kind the
        catalogue names in turn."""
        kinds = {entry["name"]: entry
                 for entry in self.catalogue["ranking"]["apart"]}
        struck = kinds.pop("struck")
        self.assertGreater(len(kinds), 0)
        self.assertGreater(len(struck["shapes"]), 0)
        reasons = list(self.reasons())
        self.assertGreater(
            len(reasons), len(self.catalogue["reasons"]))

        whys = [{"kind": name, "said": entry["said"]}
                for name, entry in kinds.items()]
        whys += [{"kind": "struck", "metric": "current_ratio",
                  "said": shape["said"], "struck": {
                      "kind": shape["name"], "reasons": []}}
                 for shape in struck["shapes"]]
        whys += [{"kind": "struck", "metric": "current_ratio",
                  "said": struck["said"], "struck": {
                      "kind": "absent",
                      "reasons": [{"reason": name, "said": said}]}}
                 for name, said in reasons]
        company = self.listed["apart"][0]
        self.show({**self.listed, "screened_out": [], "apart": [
            {**company, "reasons": [why]} for why in whys]})

        rows = self.companies()[len(self.listed["order"]["companies"]):]
        self.assertEqual(len(rows), len(whys))
        for row, why in zip(rows, whys):
            because = self.said(row, "because")
            self.assertEqual(
                len(because),
                1 + len(why.get("struck", {}).get("reasons", [])), why)
            for words in because:
                self.assert_words(words)

    def test_every_note_and_shape_of_one_is_a_sign_and_words(self):
        looks = self.view.rootObject().findChild(object, "look")
        rounded = looks.property("signRounded")
        noted = [(entry["name"], entry["said"], shape)
                 for entry in self.catalogue["notes"]
                 for shape in entry["shapes"]]
        self.assertGreater(len(noted), 0)
        first = self.listed["order"]["companies"][0]
        rows = []
        for name, said, shape in noted:
            notes = [
                {"note": name, "said": said},
                {"note": f"{name}.{shape['name']}", "said": shape["said"]}]
            rows.append({**first, "criteria": [
                {**placed, "notes": [] if at else notes}
                for at, placed in enumerate(first["criteria"])]})
        self.show({**self.listed, "order": {
            "kind": "scored", "companies": rows}})

        signs = []
        for row in self.companies()[:len(rows)]:
            (note,) = self.named(row, "note")
            (sign,) = self.said(note, "sign")
            self.assertIn(sign, [
                shown for cell in self.named(row, "cell")
                for shown in self.said(cell, "sign")])
            signs.append(sign)
            texts = [text.property("text") for text in _under(note)
                     if text.inherits("QQuickText") and text.isVisible()]
            for words in texts:
                if words != sign:
                    self.assert_words(words)
        self.assertEqual(len(set(signs) - {rounded, ""}), len(noted))

    def test_a_title_picked_ranks_by_it_and_the_way_back_leads_back(self):
        self.show(self.listed)

        def settled():
            until = time.monotonic() + _GIVE_UP_AFTER_S
            while self.model.running and time.monotonic() < until:
                self.settle()
            self.assertEqual(self.model.engineWords, "")
            self.settle()

        opened = self.said(self.view.rootObject(), "place")
        self.model.rankBy("debt_to_equity")
        settled()
        self.assertTrue(self.model.goesBack)
        self.assertEqual(
            [column["metric"] for column in self.model.columns],
            ["", "debt_to_equity"])
        self.model.goBack()
        settled()
        self.assertFalse(self.model.goesBack)
        self.assertEqual(
            self.said(self.view.rootObject(), "place"), opened)

    def test_a_screen_alone_is_shown(self):
        request = {name: held for name, held in self.corpus.request.items()
                   if name != "ranking"}
        listed = _ended(self.corpus.ask(request))
        self.assertEqual(listed["order"]["kind"], "passing")
        self.show(listed)

        self.assertEqual(
            len(self.companies()),
            len(listed["order"]["companies"]) + len(listed["apart"])
            + len(listed["screened_out"]))
        self.assertEqual(self.said(self.view.rootObject(), "figure"), [])

    def test_a_refusal_of_the_engine_s_is_shown_in_its_words(self):
        self.show(self.listed)
        request = {**self.corpus.request, "as_of": "an invented day"}
        refused = _ended(self.corpus.ask(request))
        self.assertEqual(refused["state"], "refused")

        self.model.ask_for(request)
        until = time.monotonic() + _GIVE_UP_AFTER_S
        while self.model.running and time.monotonic() < until:
            self.settle()

        self.settle()
        self.assertEqual(
            self.said(self.view.rootObject(), "engineWords"),
            [refused["cause"]])
        self.assertGreater(
            len(self.said(self.view.rootObject(), "place")), 0)


def main() -> int:
    """Opens the window over a list of invented companies.

    Returns:
        The exit status: the event loop's, or 1 where the QML did not load.
    """
    app = QGuiApplication(sys.argv)
    corpus = _Corpus(_COMPANIES_TO_OPEN)
    ranked = view_list.View(
        catalogue=_ended(vfi_boundary.catalogue()), ask=corpus.ask,
        notice=_NOTICE)
    view = window.load(ranked)
    if view.status() != QQuickView.Status.Ready:
        return 1
    view.show()
    ranked.ask_for(corpus.request)
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
