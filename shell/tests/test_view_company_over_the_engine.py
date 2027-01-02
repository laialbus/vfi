"""One company's page over what the engine hands, all of it invented.

The engine makes a store of invented companies in a folder that goes when the
run ends, and hands each one over whole. What each is, by its place, is the
table at the head of `crates/boundary/src/stand_in_corpus.rs`. Nothing here
asks a network for anything or opens a store of anyone's, and no sentence of
the engine's is pinned, so that this holds with a part written and without.

Run by the tests' runner, this file opens nothing a person must watch. Started
by a person, from `shell/` and with the engine's module built, it opens the
window on the page of an invented company, where a figure can be picked. A
company's place may be given:

    .venv/bin/python -m tests.test_view_company_over_the_engine
"""

import sys
import time
import unittest

import vfi_boundary
from PySide6.QtCore import (
    QCoreApplication,
    QEvent,
    QObject,
    QPointF,
    Qt,
    QTemporaryDir,
    QTimer,
    qInstallMessageHandler,
)
from PySide6.QtGui import QGuiApplication, QKeyEvent, QMouseEvent
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import view_account, view_company, view_list, window

_SETTLE_MS = 50
_GIVE_UP_AFTER_S = 60
_COMPANIES = 28
_DIGITS = 3
# More presses than a row takes to be read to its foot.
_MOST_TO_READ_ONE = 10

# The places of the stand-in's table that the page is opened over, and those
# of them that hold a year.
_PLACES = range(17, 29)
_OF_NO_YEAR = (17, 18, 23)

# Under Trends it has a figure, and an absence with its reason, in one row.
_TO_OPEN = 19

# The company that has a figure of each metric at each of its years, and under
# each part one to pick, which no two of its years have alike, and another.
_OF_EVERY_FIGURE = 24
_TO_PICK = {
    view_company.TRENDS: ("net_margin", "current_ratio"),
    "Scores": ("altman_z_score", "altman_ebit_to_total_assets"),
    "Valuation": ("price_to_sales", "price_to_common_book"),
    "Dividend safety": ("dividend_coverage", "dividend_growth_rate"),
}
# An absence of the engine's own for each part, by its company and its metric.
# The stand-in makes none under Scores or Dividend safety, so one from another
# part is lent to a metric there, as the engine worded it.
_ABSENCES = {
    view_company.TRENDS: (21, "return_on_assets"),
    "Scores": (21, "net_margin"),
    "Valuation": (22, "price_to_earnings_per_share"),
    "Dividend safety": (21, "gross_margin"),
}

_SHARES = ("diluted_shares_weighted_average", "shares_outstanding")


def _ended(job):
    """What a job came to. No window is open while this waits."""
    until = time.monotonic() + _GIVE_UP_AFTER_S
    while not job.is_finished():
        if time.monotonic() > until:
            raise TimeoutError("the job never ended")
        time.sleep(0.001)
    return job.take()


def _cik(place):
    return f"999999{place:04}"


def _under(item):
    yield item
    for child in item.childItems():
        yield from _under(child)


def _named(item, name):
    return [found for found in _under(item)
            if found.objectName() == name and found.isVisible()]


def _says(item, name):
    return [found.property("text") for found in _named(item, name)]


def _press(view, at):
    """Presses and lets go at a point of the window, as a pointer does."""
    for kind, held in (
            (QEvent.Type.MouseButtonPress, Qt.MouseButton.LeftButton),
            (QEvent.Type.MouseButtonRelease, Qt.MouseButton.NoButton)):
        QCoreApplication.sendEvent(view, QMouseEvent(
            kind, at, QPointF(view.mapToGlobal(at.toPoint())),
            Qt.MouseButton.LeftButton, held, Qt.KeyboardModifier.NoModifier))


class _Ended:
    """A job that has ended with what it is given."""

    def __init__(self, ended):
        self._ended = ended

    def is_finished(self):
        return True

    def take(self):
        return self._ended


def _strike(view, key):
    for kind in (QEvent.Type.KeyPress, QEvent.Type.KeyRelease):
        QCoreApplication.sendEvent(view, QKeyEvent(
            kind, key, Qt.KeyboardModifier.NoModifier))


class HeadingsOverTheEngineTest(unittest.TestCase):

    def test_every_metric_the_catalogue_gives_is_under_one_heading(self):
        catalogue = _ended(vfi_boundary.catalogue())

        self.assertEqual(
            sorted(name for names in view_company.HEADINGS.values()
                   for name in names),
            sorted(metric["name"] for metric in catalogue["metrics"]))

    def test_every_concept_the_catalogue_gives_is_under_one_heading(self):
        catalogue = _ended(vfi_boundary.catalogue())

        self.assertEqual(
            sorted(name for names in view_company.STATEMENT_HEADINGS.values()
                   for name in names),
            sorted(concept["concept"] for concept in catalogue["concepts"]))


def _whole(sentence, otherwise):
    """A sentence of the engine's, or what the page is to say where it is not
    written or has a place in it."""
    if (sentence["state"] != "written"
            or any(run["kind"] == "place" for run in sentence["runs"])):
        return otherwise
    return "".join(run["words"] for run in sentence["runs"])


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
        cls.folder = QTemporaryDir()
        cls.kept = _ended(vfi_boundary.stand_in_corpus(
            cls.folder.path(), _COMPANIES))

    @classmethod
    def tearDownClass(cls):
        qInstallMessageHandler(None)

    @classmethod
    def ask(cls, cik, steps):
        return vfi_boundary.company(
            cls.kept["store"], cls.kept["journal"], cik, _DIGITS, steps)

    def company(self, cik):
        """A company handed over at the look's count of steps."""
        return _ended(self.ask(cik, self.look.property("trendSteps")))

    def setUp(self):
        self.messages.clear()
        self.ranked = view_list.View(catalogue=self.catalogue)
        self.open(self.ask)

    def open(self, ask):
        self.model = view_company.View(catalogue=self.catalogue, ask=ask)
        self.view = window.load(
            self.ranked, self.model,
            view_account.View(catalogue=self.catalogue))
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        self.view.show()
        frame = self.view.rootObject()
        self.look = frame.findChild(QObject, "look")
        self.page = frame.findChild(QQuickItem, "viewCompany")
        self.assertTrue(frame.setProperty(
            "shown", frame.findChild(QQuickItem, "companyPlace")))
        self.settle()

    def settle(self):
        ends = QTimer()
        ends.setSingleShot(True)
        ends.setInterval(_SETTLE_MS)
        ends.timeout.connect(self.app.quit)
        ends.start()
        self.app.exec()
        ends.stop()
        self.assertFalse(self.view.grabWindow().isNull())

    def wait(self):
        until = time.monotonic() + _GIVE_UP_AFTER_S
        while self.model.running and time.monotonic() < until:
            self.settle()
        self.settle()

    def list_of_all(self):
        request = {
            "as_of": "2026-12-17",
            "premises": _ended(vfi_boundary.premises_held(
                self.kept["store"]))["premises"][0],
            "screen": [],
            "ranking": {"criteria": [
                {"metric": "return_on_assets", "better": "higher",
                 "weight": "1"}]}}
        listed = _ended(vfi_boundary.ranked_list(
            self.kept["store"], self.kept["journal"], request, _DIGITS))
        self.assertEqual(listed["state"], "done", listed)
        return listed

    def assert_words(self, text):
        """Words, and neither a zero, a dash nor nothing in their place."""
        self.assertGreater(
            len([word for word in text.split()
                 if any(letter.isalpha() for letter in word)]), 1, repr(text))

    def test_every_cell_shows_a_figure_s_characters_or_words(self):
        stated_at = {metric["name"]: metric["stated_at"]
                     for metric in self.catalogue["metrics"]}
        absences = 0
        for place in _PLACES:
            with self.subTest(place=place):
                company = self.company(_cik(place))
                held = {}
                for at in company["results"]:
                    for metric in at["metrics"]:
                        held[tuple(at["period"].values()),
                             metric["metric"]] = metric
                self.model.pick({"company": company})
                self.wait()
                self.assertEqual(
                    bool(company["years"]), place not in _OF_NO_YEAR)
                for part, names in view_company.HEADINGS.items():
                    self.model.turnTo(part)
                    self.settle()
                    rows = _named(self.page, "row")
                    if not company["years"]:
                        self.assertEqual(rows, [])
                        (says,) = _says(self.page, "says")
                        self.assert_words(says)
                        continue
                    self.assertEqual(
                        _says(self.page, "title"),
                        [year["closes_at"]["at"]
                         for year in company["years"]])
                    order = [name for name in stated_at if name in names]
                    self.assertEqual(len(rows), len(order))
                    for row, name in zip(rows, order):
                        self.assertTrue(_says(row, "measure")[0].strip())
                        cells = _named(row, "year")
                        for cell, year in zip(
                                cells, company["years"], strict=True):
                            (period,) = [
                                period for period in year.values()
                                if period["shape"] == stated_at[name]]
                            outcome = held.get(
                                (tuple(period.values()), name))
                            absences += self.assert_shown(cell, outcome)
        self.assertGreater(absences, 0)
        self.assertEqual([text for category, text in self.messages
                          if not category.startswith("qt.")], [])

    def test_every_cell_of_the_statements_shows_what_it_was_handed(self):
        order = [
            concept
            for names in view_company.STATEMENT_HEADINGS.values()
            for concept in self.catalogue["concepts"]
            if concept["concept"] in names]
        met = set()
        for place in _PLACES:
            with self.subTest(place=place):
                company = self.company(_cik(place))
                stated_at, drawn = (
                    {series["concept"]: series[what]
                     for series in company["series"]["concepts"]}
                    for what in ("stated_at", "drawn"))
                held = {
                    (tuple(row["period"].values()), line["concept"]): line
                    for row in company["history"] for line in row["concepts"]}
                self.model.pick({"company": company})
                self.wait()
                self.assertEqual(self.model.part, view_company.STATEMENTS)
                rows = _named(self.page, "row")
                if not company["years"]:
                    self.assertEqual(rows, [])
                    continue
                self.assertEqual(
                    _says(self.page, "says"), [view_company.LINES_READ])
                self.assertEqual(
                    _says(self.page, "heading"),
                    list(view_company.STATEMENT_HEADINGS))
                for row, concept in zip(rows, order, strict=True):
                    name = concept["concept"]
                    self.assertEqual(_says(row, "measure"), [_whole(
                        concept["plain_name"],
                        view_list.NAME_NOT_WRITTEN.format(name=name))])
                    code = self.assert_line_currency_shown(
                        row, name, drawn[name])
                    for cell, year in zip(
                            _named(row, "year"), company["years"],
                            strict=True):
                        (period,) = [
                            period for period in year.values()
                            if period["shape"] == stated_at[name]]
                        line = held.get((tuple(period.values()), name))
                        met.add(self.assert_line_shown(cell, line))
                        met.add(self.assert_currency_shown(
                            cell, name, line, code))
                        met |= self.assert_currencies_beside_shown(
                            cell, line, code)
        self.assertLessEqual(
            {None, "Unknown", "NotApplicable", "read", "read_beside",
             "asserted", "silence", "a count of shares", "zeros alone",
             "its line's", "its own", "its own, two", "its own, under a line's",
             "none held, asserted", "assumed, under a line's",
             "beside, that of the one used"}, met)
        self.assertEqual([text for category, text in self.messages
                          if not category.startswith("qt.")], [])

    def test_each_column_of_the_trends_stands_the_steps_handed(self):
        names = [metric["name"] for metric in self.catalogue["metrics"]
                 if metric["name"] in view_company.HEADINGS[
                     view_company.TRENDS]]
        met = set()
        for place in _PLACES:
            if place in _OF_NO_YEAR:
                continue
            company = self.company(_cik(place))
            self.assertEqual(
                company["steps"], self.look.property("trendSteps"))
            drawn = {series["metric"]: series["drawn"]
                     for series in company["series"]["metrics"]}
            self.model.pick({"company": company})
            self.wait()
            self.model.turnTo(view_company.TRENDS)
            self.settle()
            self.assertEqual(
                _says(self.page, "says"), [view_company.HOW_DRAWN])
            for row, name in zip(
                    _named(self.page, "row"), names, strict=True):
                with self.subTest(place=place, name=name):
                    handed = drawn[name]
                    # None of the fifteen is left unplaced today.
                    self.assertEqual(handed["state"], "placed")
                    plots = _named(row, "plot")
                    if not any(at["state"] == "stands"
                               for at in handed["places"]):
                        self.assertEqual(plots, [])
                        self.assertEqual(_says(row, "undrawn"), [
                            view_company.NOTHING_TO_DRAW])
                        met.add("nothing")
                        continue
                    self.assertEqual(_named(row, "undrawn"), [])
                    for plot, cell, at in zip(
                            plots, _named(row, "year"), handed["places"],
                            strict=True):
                        met.add(self.assert_stands(plot, cell, at, handed))
        self.assertLessEqual(
            {"above", "below", "none", "not_held", "nothing"}, met)
        self.assertEqual([text for category, text in self.messages
                          if not category.startswith("qt.")], [])

    def assert_stands(self, plot, cell, at, handed):
        """Holds one year of a drawing to its place as handed, and says what
        kind of place it is."""
        (zero,) = _named(plot, "zero")
        step = plot.height() / handed["height"]
        self.assertAlmostEqual(
            plot.height() - zero.y(), step * handed["line"])
        if at["state"] != "stands":
            self.assertEqual(_named(plot, "column"), [])
            self.assertEqual(len(_named(plot, "mark")), 1)
            self.assertEqual(_named(cell, "figure"), [])
            for words in _says(cell, "because"):
                self.assertIs(words == view_company.NOT_HELD,
                              at["state"] == "not_held")
            return at["state"]
        (column,) = _named(plot, "column")
        self.assertEqual(_named(plot, "mark"), [])
        self.assertEqual(len(_named(cell, "figure")), 1)
        self.assertAlmostEqual(column.height(), step * at["steps"])
        self.assertAlmostEqual(
            column.y() + (0 if at["below"] else column.height()), zero.y())
        if not at["steps"]:
            return "zero"
        return "below" if at["below"] else "above"

    def assert_line_currency_shown(self, row, name, drawn):
        """Holds that a line says its series' code, and gives the code, or
        why the line says none."""
        says = _says(row, "lineCurrency")
        if name in _SHARES:
            self.assertEqual(says, [])
            return "a count of shares"
        if drawn["state"] != "placed":
            self.assertEqual(says, [])
            return "no one code"
        if drawn["currency"]["state"] == "none":
            self.assertEqual(says, [])
            return "zeros alone"
        self.assertEqual(says, [f"in {drawn['currency']['name']}"])
        return says[0]

    def assert_currency_shown(self, cell, name, line, code):
        """Holds that an amount says the codes its own tags carry wherever its
        line does not say them for it, and says which of those cases it is."""
        says = _says(cell, "currency")
        if line is None or line["state"] != "Value":
            self.assertEqual(says, [])
            return None
        tags = line["set_by"].get("source_tags", [])
        if code in ("a count of shares", "zeros alone"):
            self.assertEqual(says, [])
            if code == "a count of shares":
                self.assertLessEqual(
                    {tag["currency"]["state"] for tag in tags}, {"none"})
            else:
                self.assertEqual(set(line["amount"]["written"]) - set("0."),
                                 set())
            return code
        under = "" if code == "no one code" else ", under a line's"
        if line["set_by"]["way"] == "silence":
            self.assertEqual(says, [])
            self.assertEqual(len(_says(cell, "way")), 1)
            return f"assumed{under}"
        own = self.codes_of(tags)
        if own and f"in {' and '.join(map(str, own))}" == code:
            self.assertEqual(says, [])
            return "its line's"
        if own in ([], [None]):
            self.assertEqual(says, [view_company.NO_CURRENCY])
            return f"none held, {line['set_by']['way']}{under}"
        self.assertEqual(says, [f"in {' and '.join(own)}"])
        return "its own, two" if len(own) > 1 else f"its own{under}"

    def assert_currencies_beside_shown(self, cell, line, code):
        """Holds that each amount kept beside one says the codes its own tags
        carry wherever they are not those shown for the one used, and says
        which of those cases were there."""
        kept_beside = (line["set_by"].get("kept_beside", [])
                       if line and line["state"] == "Value" else [])
        expected, cases = [], set()
        for kept in kept_beside:
            own = self.codes_of(kept["source_tags"])
            self.assertNotIn(None, own)
            if code == "a count of shares" or (
                    code != "zeros alone" and own == self.codes_of(
                        line["set_by"]["source_tags"])):
                cases.add("beside, that of the one used")
            else:
                expected.append(f"in {' and '.join(own)}")
                cases.add("beside, its own")
        self.assertEqual(_says(cell, "besideCurrency"), expected)
        return cases

    def codes_of(self, tags):
        """The code of each tag, each once, a None for one with none."""
        own = []
        for tag in tags:
            if tag["currency"].get("name") not in own:
                own.append(tag["currency"].get("name"))
        return own

    def test_the_lines_that_count_shares_are_those_in_no_currency(self):
        # The invented company whose every line is read at every year, each
        # tag with a code where the contract's unit for the line is money.
        company = self.company(_cik(28))
        self.assertEqual(
            {line["concept"] for row in company["history"]
             for line in row["concepts"] if line["state"] == "Value"
             and all(tag["currency"]["state"] == "none"
                     for tag in line["set_by"]["source_tags"])},
            set(view_company.COUNTS_OF_SHARES))
        self.assertEqual(set(_SHARES), set(view_company.COUNTS_OF_SHARES))

    def test_the_currency_of_each_year_of_one_that_changed_it(self):
        for place, name, line, years in (
                (28, "revenue", [], ["CAD", "CAD", "USD", "USD", "USD"]),
                (28, "total_assets", [], ["CAD", "CAD", "USD", "USD", "USD"]),
                # A zero in the one, before three amounts in the other.
                (27, "dividends_declared_per_share", ["USD"],
                 ["CAD", None, None, None]),
                # Two zeros no filing states, before three amounts and after.
                (25, "dividends_declared_per_share", ["USD"], [None] * 5),
                (26, "dividends_declared_per_share", ["USD"], [None] * 5)):
            with self.subTest(place=place, name=name):
                self.model.pick({"company": self.company(_cik(place))})
                self.wait()
                order = [
                    concept
                    for names in view_company.STATEMENT_HEADINGS.values()
                    for concept in (one["concept"]
                                    for one in self.catalogue["concepts"])
                    if concept in names]
                (row,) = [
                    row for row, concept in zip(
                        _named(self.page, "row"), order, strict=True)
                    if concept == name]
                self.assertEqual(
                    _says(row, "lineCurrency"), [f"in {one}" for one in line])
                self.assertEqual(
                    [_says(cell, "currency") for cell in _named(row, "year")],
                    [[f"in {one}"] if one else [] for one in years])

    def assert_line_shown(self, cell, line):
        """Holds that a cell shows a line as handed, and says how the line
        stands: its state, the way its amount was set and whether another is
        beside it, or None where nothing is held."""
        def said(kind, name, otherwise):
            (told,) = [told for told in self.catalogue[kind]
                       if told["name"] == name]
            return _whole(told["said"], otherwise)

        def characters(amount):
            grouped = amount["grouped"]
            return (grouped["characters"] if grouped["state"] == "grouped"
                    else amount["written"])

        self.assertEqual(_named(cell, "sign"), [])
        because = _says(cell, "because")
        if line is None or line["state"] != "Value":
            self.assertEqual(_named(cell, "figure"), [])
            self.assertEqual(_named(cell, "beside"), [])
            self.assertEqual(because, [
                view_company.NOT_HELD if line is None
                else said("states", line["state"],
                          view_company.STATE_NOT_WRITTEN)])
            self.assert_words(because[0])
            return line and line["state"]
        set_by = line["set_by"]
        self.assertEqual(because, [])
        self.assertEqual(
            _says(cell, "figure"), [characters(line["amount"])])
        self.assertEqual(_says(cell, "beside"), [
            characters(kept["amount"])
            for kept in set_by.get("kept_beside", [])])
        self.assertEqual(
            _says(cell, "way"), [] if set_by["way"] == "read"
            else [said("ways", set_by["way"], view_company.WAY_NOT_WRITTEN)])
        return (f"{set_by['way']}_beside" if set_by.get("kept_beside")
                else set_by["way"])

    def assert_shown(self, cell, outcome):
        """Holds that a cell shows an outcome, and says whether it is an
        absence's."""
        because = _says(cell, "because")
        if outcome and outcome["state"] == "value":
            self.assertEqual(
                _says(cell, "figure"), [outcome["figure"]["shorter"]])
            self.assertEqual(because, [])
            return False
        self.assertEqual(_named(cell, "figure"), [])
        self.assertEqual(
            len(because), len(outcome["reasons"]) if outcome else 1)
        self.assertGreater(len(because), 0)
        for words in because:
            self.assert_words(words)
            self.assertIs(
                words == view_company.NOT_HELD, outcome is None)
        return True

    def outcome(self, company, metric, year):
        """What the engine gave for a metric at one of a company's years, found
        by the test's own way."""
        (stated_at,) = [entry["stated_at"]
                        for entry in self.catalogue["metrics"]
                        if entry["name"] == metric]
        held = company["years"][year]
        period = held["closes_at" if stated_at == "instant" else "year"]
        (outcome,) = [
            outcome for at in company["results"] if at["period"] == period
            for outcome in at["metrics"] if outcome["metric"] == metric]
        return outcome

    def test_a_figure_or_an_absence_picked_is_explained_as_handed(self):
        company = self.company(_cik(_OF_EVERY_FIGURE))
        last = len(company["years"]) - 1
        for part, (figure, absent) in _TO_PICK.items():
            # The years on either side have another, so none is taken for it.
            written = [
                self.outcome(company, figure, year)["figure"]["written"]
                for year in (last - 2, last - 1, last)]
            self.assertEqual(len(set(written)), len(written), part)
            place, metric = _ABSENCES[part]
            lent = self.outcome(self.company(_cik(place)), metric, 0)
            self.assertEqual(lent["state"], "absent")
            outcome = self.outcome(company, absent, last)
            outcome.clear()
            outcome.update(lent, metric=absent)
        self.open(lambda cik, steps: _Ended(company))
        self.model.pick({"company": company})
        self.wait()
        for part, (figure, absent) in _TO_PICK.items():
            for metric, year in ((figure, last - 1), (absent, last)):
                with self.subTest(part=part, metric=metric):
                    self.assert_picked_is_explained(
                        company, part, metric, year)

    def test_an_absence_is_explained_where_the_engine_gave_it(self):
        met = 0
        for part, (place, metric) in _ABSENCES.items():
            if metric in view_company.HEADINGS[part]:
                company = self.company(_cik(place))
                self.model.pick({"company": company})
                self.wait()
                with self.subTest(place=place, metric=metric):
                    self.assert_picked_is_explained(company, part, metric, 0)
                met += 1
        self.assertGreater(met, 1)

    def assert_picked_is_explained(self, company, part, metric, year):
        """Scrolls a figure into sight and presses it, and holds that the
        account beside it is of this metric, this year and this company, and
        has the whole figure or each reason."""
        self.model.putAway()
        self.model.turnTo(part)
        self.settle()
        order = [entry["name"] for entry in self.catalogue["metrics"]
                 if entry["name"] in view_company.HEADINGS[part]]
        row = _named(self.page, "row")[order.index(metric)]
        table, keys = (self.page.findChild(QQuickItem, name)
                       for name in ("table", "tableKeys"))
        cell = _named(row, "year")[year]
        for _ in company["years"]:
            at = cell.mapRectToItem(table, cell.boundingRect())
            before = at.left() + 0.5 < self.look.property("companyMeasure")
            if before or at.right() - 0.5 > table.width():
                keys.forceActiveFocus()
                _strike(self.view,
                        Qt.Key.Key_Left if before else Qt.Key.Key_Right)
        self.settle()
        table.setProperty("contentY", min(
            row.parentItem().y(), max(
                0, table.property("contentHeight") - table.height())))
        self.settle()
        _press(self.view, self.middle_in_sight(cell, table))
        self.settle()
        self.settle()
        (account,) = _named(self.page, "accountBeside")
        outcome = self.outcome(company, metric, year)
        (entry,) = [entry for entry in self.catalogue["metrics"]
                    if entry["name"] == metric]
        self.assertEqual(_says(account, "name"), [_whole(
            entry["plain_name"],
            view_list.NAME_NOT_WRITTEN.format(name=metric))])
        rows = [(*_says(row, "label"), _says(row, "words"))
                for row in _named(account, "entry")]
        self.assertEqual(rows[:2], [
            (view_account.COMPANY, [company["name"]["text"]]),
            (view_company.CLOSES,
             [company["years"][year]["closes_at"]["at"]])])
        if outcome["state"] == "value":
            self.assertEqual(
                _says(account, "figure"), [outcome["figure"]["written"]])
            return
        self.assertEqual(_says(account, "figure"), [])
        said = [_whole(reason["said"], view_list.REASON_NOT_WRITTEN)
                for reason in outcome["reasons"]]
        self.assertEqual(
            [words[0] for _, words in rows[2:2 + len(said)]], said)

    def middle_in_sight(self, cell, table):
        """The middle of what is in sight of a cell. The words of an absence
        can be higher than the table, and how high is the font's to say."""
        at = cell.mapRectToItem(table, cell.boundingRect())
        seen = at.intersected(table.boundingRect())
        self.assertAlmostEqual(seen.width(), at.width(), delta=0.5)
        self.assertGreaterEqual(
            seen.height() + 0.5,
            min(at.height(), self.look.property("rowHeight")))
        self.assertGreaterEqual(at.top() + 0.5, 0)
        return table.mapToScene(seen.center())

    def test_every_row_and_year_comes_into_sight_by_the_keyboard(self):
        table, keys = (self.page.findChild(QQuickItem, name)
                       for name in ("table", "tableKeys"))
        higher = 0
        for place in _PLACES:
            if place in _OF_NO_YEAR:
                continue
            company = self.company(_cik(place))
            self.model.pick({"company": company})
            self.wait()
            years = [year["closes_at"]["at"] for year in company["years"]]
            for part in view_company.PARTS:
                with self.subTest(place=place, part=part):
                    self.model.turnTo(part)
                    self.settle()
                    keys.forceActiveFocus()
                    rows = _named(self.page, "row")
                    for row in rows:
                        (name,) = _named(row, "measure")
                        self.assertEqual(
                            [other for other in _named(self.page, "measure")
                             if other.property("font").underline()], [name])
                        self.assert_in_sight(row, table)
                        # A row higher than what is in sight is read to its
                        # foot before it is left.
                        on = keys.property("row")
                        for _ in range(_MOST_TO_READ_ONE):
                            if keys.property("row") == on:
                                _strike(self.view, Qt.Key.Key_Down)
                        higher += row.height() > table.height()
                        foot = row.mapToItem(
                            table, QPointF(0, row.height())).y()
                        self.assertLessEqual(foot - 0.5, table.height())
                    self.assertTrue(table.property("atYEnd"))
                    seen = set()
                    for _ in years:
                        seen |= {title.property("text")
                                 for title in _named(self.page, "title")
                                 if title.parentItem().opacity() == 1}
                        _strike(self.view, Qt.Key.Key_Left)
                    self.assertEqual(seen, set(years))
                    self.assertEqual(table.property("contentX"), 0)
                    for _ in years:
                        _strike(self.view, Qt.Key.Key_Right)
                    self.assertTrue(table.property("atXEnd"))
        self.assertGreater(higher, 0)
        self.assertEqual([text for category, text in self.messages
                          if not category.startswith("qt.")], [])

    def assert_in_sight(self, row, table):
        """A row stands whole in sight, or fills it where it is higher."""
        at = row.mapRectToItem(table, row.boundingRect())
        self.assertGreaterEqual(at.bottom() + 0.5, min(
            table.height(), at.height()))
        self.assertLessEqual(at.top() - 0.5, max(
            0, table.height() - at.height()))

    def facts(self):
        return [text for fact in _named(self.page, "fact")
                for text in _says(fact, "said") + _says(fact, "figure")]

    def test_a_row_of_the_engine_s_list_opens_its_company(self):
        listed = self.list_of_all()
        self.ranked.show(listed)
        scored = listed["order"]["companies"][0]
        apart = listed["apart"][0]

        self.ranked.pick(scored["company"]["cik"], "")
        self.wait()

        facts = self.facts()
        self.assertEqual(len(facts), 6)
        self.assertEqual(facts[1:4], [
            scored["company"]["cik"], str(scored["place"]),
            scored["score"]["shorter"]])
        year = scored["company"]["year"]
        self.assertEqual(facts[4], f"{year['start']} to {year['end']}")
        self.assertTrue(facts[5][:1].isdigit())

        self.ranked.pick(apart["cik"], "")
        self.wait()
        facts = self.facts()
        self.assertEqual(facts[1], apart["cik"])
        for words in facts[2:4]:
            self.assert_words(words)

    def test_a_company_the_store_does_not_hold_is_refused_in_its_words(self):
        refused = self.company("9999990099")
        self.assertEqual(refused["state"], "refused")

        self.model.pick({"company": {
            "cik": "9999990099", "name": {"state": "not_held"},
            "ticker": {"state": "not_held"}}})
        self.wait()

        self.assertEqual(
            _says(self.page, "engineWords"), [refused["cause"]])
        self.assertEqual(_named(self.page, "row"), [])


def main() -> int:
    """Opens the window on the page of an invented company.

    Returns:
        The exit status: the event loop's, or 1 where the QML did not load.
    """
    app = QGuiApplication(sys.argv)
    catalogue = _ended(vfi_boundary.catalogue())
    folder = QTemporaryDir()
    kept = _ended(vfi_boundary.stand_in_corpus(folder.path(), _COMPANIES))

    def ask(cik, steps):
        return vfi_boundary.company(
            kept["store"], kept["journal"], cik, _DIGITS, steps)

    company = view_company.View(catalogue=catalogue, ask=ask)
    view = window.load(
        company=company, account=view_account.View(catalogue=catalogue))
    if view.status() != QQuickView.Status.Ready:
        return 1
    frame = view.rootObject()
    (place,) = sys.argv[1:] or [_TO_OPEN]
    company.pick({"company": _ended(ask(_cik(int(place)), company.steps))})
    company.turnTo(view_company.TRENDS)
    frame.setProperty("shown", frame.findChild(QQuickItem, "companyPlace"))
    view.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
