"""The ranked list, as the engine's module `vfi_boundary` hands it over.

The store and the journal read here are written by the engine's own stand-in
into a folder made for this run, over invented filers: no file is committed
and none is written by Python, but for one copy of a store that a test
damages. What each invented filer is, by its place, is
the table at the head of `crates/boundary/src/stand_in_corpus.rs`. Every
company, name, ticker, figure, score and date below is invented.
"""

import time
import unittest

from PySide6.QtCore import QFile, QFileInfo, QTemporaryDir

import vfi_boundary

_GIVE_UP_AFTER_S = 60
_BETWEEN_READS_S = 0.001

_AS_OF = "2026-12-17"
_DIGITS = 3
_FILERS = 16
# The sixteen, and the two the stand-in prices, each at a date of its own.
_PRICED_FILERS = 18
_VALUED = "2026-12-01"
_VALUED_EARLIER = "2026-11-02"
# Enough filers that a list takes far longer than Python takes to be handed
# its lock, so that a job holding it, or a handle that waits, shows.
_MANY_FILERS = 1500
_ATTEMPTS = 3

_PLAIN = {str, int, bool}
_SENTENCE_STATES = {"written", "not_yet_written", "unheld"}
_REFUSED = ["cause", "state"]
_REFUSED_BY_ANALYZE = ["cause", "kind", "said", "state"]
_FIGURE_NAMES = ["shorter", "states_another_number", "written"]

_YEAR = {"shape": "duration", "start": "2025-01-01", "end": "2025-12-31"}

# What the module made for this run: the folders, and where each file stands.
_made = {}


def _taken(job):
    """Reads `job` until it has finished, and returns what it hands over."""
    give_up = time.monotonic() + _GIVE_UP_AFTER_S
    while not job.is_finished():
        if time.monotonic() > give_up:
            raise AssertionError("the job did not finish in time")
        time.sleep(_BETWEEN_READS_S)
    return job.take()


def _corpus(filers):
    """Has the engine write an invented store and journal, and says where."""
    folder = QTemporaryDir()
    if not folder.isValid():
        raise AssertionError("no folder could be made for the run")
    written = _taken(vfi_boundary.stand_in_corpus(folder.path(), filers))
    if written["state"] != "done":
        raise AssertionError(f"the stand-in wrote no corpus: {written}")
    # The folder is removed when nothing holds it.
    return {"folder": folder, **written}


def setUpModule():
    _made["few"] = _corpus(_FILERS)
    _made["many"] = _corpus(_MANY_FILERS)
    _made["priced"] = _corpus(_PRICED_FILERS)
    held = _taken(vfi_boundary.premises_held(_made["few"]["store"]))
    _made["premises"] = held["premises"]


def tearDownModule():
    _made.clear()


def _cik(place):
    return f"999999{place:04}"


def _named(place):
    return {
        "name": {"state": "held", "text": f"Invented Filer {place:04}"},
        "ticker": {"state": "held", "text": f"INV{place:04}"},
    }


def _request(**changed):
    """The request most tests here make, with `changed` in place of its own."""
    request = {
        "as_of": _AS_OF,
        "premises": _made["premises"][0],
        "screen": [
            {"kind": "within", "metric": "piotroski_f_score",
             "upper": {"figure": "9", "inclusive": True}},
            {"kind": "within", "metric": "return_on_assets",
             "lower": {"figure": "0", "inclusive": True}},
        ],
        "ranking": {"criteria": [
            {"metric": "return_on_assets", "better": "higher", "weight": "2"},
            {"metric": "debt_to_equity", "better": "lower", "weight": "1"},
            {"metric": "current_ratio", "better": "higher", "weight": "1"},
            {"metric": "piotroski_f_score", "better": "higher", "weight": "1"},
        ]},
    }
    request.update(changed)
    return request


def _start(request=None, journal=None, digits=_DIGITS, corpus="few"):
    made = _made[corpus]
    return vfi_boundary.ranked_list(
        made["store"],
        made["journal"] if journal is None else journal,
        _request() if request is None else request,
        digits)


def _listed(**asked):
    """A list taken at its end, which must be a list."""
    listed = _taken(_start(**asked))
    if listed["state"] != "done":
        raise AssertionError(f"no list was made: {listed}")
    return listed


def _a_screen_alone():
    request = _request()
    del request["ranking"]
    return request


def _one_company_passing():
    return _request(screen=[
        {"kind": "within", "metric": "return_on_assets",
         "lower": {"figure": "0.06", "inclusive": True}},
    ])


def _on_a_price(valuation_date):
    """A ranking on the one figure of the stand-in's that reads a price."""
    return _request(screen=[], ranking={
        "criteria": [
            {"metric": "price_to_sales", "better": "lower", "weight": "1"}],
        "valuation_date": valuation_date,
    })


def _weighing(*weights, metric="return_on_assets"):
    """A ranking on `metric` alone, once for each of `weights`."""
    return _request(screen=[], ranking={"criteria": [
        {"metric": metric, "better": "higher", "weight": weight}
        for weight in weights]})


def _limited(metric="return_on_assets", **limits):
    """A screen alone, on `metric` within `limits`."""
    request = _request(screen=[{
        "kind": "within", "metric": metric,
        **{end: {"figure": figure, "inclusive": True}
           for end, figure in limits.items()}}])
    del request["ranking"]
    return request


def _refused_by_analyze():
    """Yields a request for each reason one can be refused for here: the name
    of the reason, the request, the metrics its sentence names and the text
    of the request its sentence repeats."""
    on_no_day = _on_a_price(_VALUED)
    del on_no_day["ranking"]["valuation_date"]
    yield "as_of_not_a_date", _request(as_of="17 December"), [], ["17 December"]
    yield "valuation_date_not_a_date", _on_a_price("2026-13-01"), [], [
        "2026-13-01"]
    yield "no_criterion", _weighing(), [], []
    yield "not_in_catalogue", _weighing("1", metric="return_on_luck"), [], [
        "return_on_luck"]
    # Ranked on where the table lets it be screened alone, and screened on
    # where the table lets it be neither.
    yield "not_usable", _weighing("1", metric="piotroski_f_roa"), [
        "piotroski_f_roa"], []
    yield "not_usable", _limited(
        "discounted_cash_flow_value_per_share", lower="1"), [
            "discounted_cash_flow_value_per_share"], []
    yield "weight_not_above_zero", _weighing("-0.25"), [
        "return_on_assets"], ["-0.25"]
    yield "metric_twice", _weighing("1", "2"), ["return_on_assets"], []
    yield "bound_not_a_figure", _limited(upper="ten"), [
        "return_on_assets"], ["ten"]
    yield "lower_above_upper", _limited(lower="0.2", upper="0.1"), [
        "return_on_assets"], []
    yield "no_valuation_date", on_no_day, ["price_to_sales"], []
    yield "unheld", _on_a_price(_VALUED), ["price_to_sales"], []


# The reasons of the catalogue's that no request handed to `ranked_list` can
# be refused for: the table places every metric of the catalogue, and a store
# keeps a company once, and a company's period once.
_REACHED_BY_NO_REQUEST = {
    "not_in_table", "filer_twice", "instant_twice", "duration_twice"}


def _words(sentence):
    """The words of a written sentence, with no place of it filled."""
    return [run["words"] for run in sentence["runs"] if run["kind"] != "place"]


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


def _records(value):
    """Yields every named record in what was handed over, with its name."""
    if type(value) is dict:
        for name, held in value.items():
            if type(held) is dict:
                yield name, held
            yield from _records(held)
    elif type(value) is list:
        for held in value:
            yield from _records(held)


def _under(value, wanted):
    """Yields every value held under the name `wanted`."""
    if type(value) is dict:
        for name, held in value.items():
            if name == wanted:
                yield held
            yield from _under(held, wanted)
    elif type(value) is list:
        for held in value:
            yield from _under(held, wanted)


def _without_sentences(value):
    """What was handed over, without the sentence beside each thing said."""
    if type(value) is dict:
        return {name: _without_sentences(held)
                for name, held in value.items() if name != "said"}
    if type(value) is list:
        return [_without_sentences(held) for held in value]
    return value


def _companies(listed):
    """Every company of a list, wherever it stands in it."""
    order = listed["order"]
    if order["kind"] == "scored":
        yield from (scored["company"] for scored in order["companies"])
    elif order["kind"] == "passing":
        yield from order["companies"]
    else:
        yield order["company"]
    yield from listed["apart"]
    yield from (out["company"] for out in listed["screened_out"])


def _company(listed, place):
    """The company at `place` of the invented set."""
    found = [company for company in _companies(listed)
             if company["cik"] == _cik(place)]
    if len(found) != 1:
        raise AssertionError(f"{_cik(place)} is in the list {len(found)} times")
    return found[0]


def _scored(listed, place):
    """The scored row of the company at `place` of the invented set."""
    return next(scored for scored in listed["order"]["companies"]
                if scored["company"]["cik"] == _cik(place))


class ValuesTest(unittest.TestCase):

    def test_nothing_handed_over_is_a_float_or_empty(self):
        handed = {
            "a ranking": _listed(),
            "a screen alone": _listed(request=_a_screen_alone()),
            "one company": _listed(request=_one_company_passing()),
            "a refusal": _taken(_start(request=_request(as_of="yesterday"))),
            "a refusal of a figure": _taken(_start(request=_weighing("0"))),
            "the premises": _made["premises"],
            "the stand-in's files": {
                name: held for name, held in _made["few"].items()
                if name != "folder"},
        }

        for what, value in handed.items():
            with self.subTest(what=what):
                leaves = list(_leaves(value))
                self.assertLessEqual({type(leaf) for leaf in leaves}, _PLAIN)
                self.assertNotIn("", leaves)
                self.assertNotIn({}, [held for _, held in _records(value)])

    def test_every_figure_comes_with_its_shorter_form_and_its_mark(self):
        ranked = _listed()
        alone = _listed(request=_one_company_passing())
        figures = []
        for scored in ranked["order"]["companies"]:
            figures.append(scored["score"])
            for placed in scored["criteria"]:
                figures.extend([placed["figure"], placed["share"]])
        figures.extend(
            unplaced["figure"] for unplaced in alone["order"]["figures"])

        self.assertEqual(len(figures), 7 * (1 + 4 + 4) + 4)
        for figure in figures:
            self.assertEqual(sorted(figure), _FIGURE_NAMES)
            self.assertIs(type(figure["written"]), str)
            self.assertIs(type(figure["shorter"]), str)
            self.assertIs(type(figure["states_another_number"]), bool)
        # No figure stands anywhere else in a list, and none stands bare.
        for listed in (ranked, alone):
            for name in ("figure", "score", "share"):
                for held in _under(listed, name):
                    if type(held) is dict:
                        self.assertEqual(sorted(held), _FIGURE_NAMES)
                    else:
                        # A bound, which is the text a person typed.
                        self.assertIn(held, ("0", "9", "0.06"))

    def test_a_figure_is_as_analyze_wrote_it_beside_what_analyze_shortened(self):
        second = _scored(_listed(), 15)
        placed = {placed["metric"]: placed for placed in second["criteria"]}

        self.assertEqual(second["score"], {
            "written": "0.7",
            "shorter": "0.700",
            "states_another_number": False,
        })
        self.assertEqual(placed["return_on_assets"]["figure"], {
            "written": "0.05100",
            "shorter": "0.0510",
            "states_another_number": False,
        })
        self.assertEqual(placed["return_on_assets"]["share"], {
            "written": "0.8333333333333333333333333333333333",
            "shorter": "0.833",
            "states_another_number": True,
        })
        # A count of signals is handed back as written.
        self.assertEqual(placed["piotroski_f_score"]["figure"], {
            "written": "5",
            "shorter": "5",
            "states_another_number": False,
        })

    def test_the_count_of_digits_is_stated_once_and_figures_are_shown_to_it(self):
        three = _listed()
        five = _listed(digits=5)

        self.assertEqual(list(_under(three, "digits")), [3])
        self.assertEqual(list(_under(five, "digits")), [5])
        share = _scored(five, 15)["criteria"][0]["share"]
        self.assertEqual(share["shorter"], "0.83333")
        self.assertEqual(
            share["written"], _scored(three, 15)["criteria"][0]["share"]["written"])

    def test_an_absence_comes_with_reasons_and_neither(self):
        listed = _listed()
        absent = [why["struck"]
                  for company in listed["apart"]
                  for why in company["reasons"]
                  if why["kind"] == "struck"
                  and why["struck"]["kind"] == "absent"]

        self.assertEqual(_without_sentences(absent), [
            {"kind": "absent", "reasons": [{"reason": "input_unknown"}]},
        ])
        for absence in absent:
            self.assertEqual(sorted(absence), ["kind", "reasons"])
            for reason in absence["reasons"]:
                self.assertEqual(sorted(reason), ["reason", "said"])
                # The catalogue holds the reason, so it is never said unheld.
                self.assertIn(
                    reason["said"]["state"], ("written", "not_yet_written"))
        for name in _FIGURE_NAMES:
            self.assertEqual(list(_under(listed["apart"], name)), [], name)

    def test_every_sentence_says_whether_it_is_written(self):
        listed = _listed()
        said = list(_under(listed, "said"))

        # One for each reason a company is apart, each reason of an absence
        # and each note.
        self.assertEqual(len(said), 8 + 1 + 3)
        for sentence in said:
            self.assertIn(sentence["state"], _SENTENCE_STATES)
            if sentence["state"] == "written":
                self.assertEqual(
                    sorted(sentence), ["runs", "state", "terms_named"])
                self.assertTrue(sentence["runs"])
            else:
                self.assertEqual(list(sentence), ["state"])
        for why in listed["apart"]:
            for reason in why["reasons"]:
                self.assertNotEqual(reason["said"]["state"], "unheld")

    def test_a_figure_that_carries_a_note_comes_with_it_and_its_shapes(self):
        listed = _listed()
        noted = {placed["metric"]: placed["notes"]
                 for placed in _scored(listed, 2)["criteria"]}

        self.assertEqual(_without_sentences(noted), {
            "return_on_assets": [
                {"note": "stated_otherwise"},
                {"note": "stated_otherwise.other_sign"},
                {"note": "stated_otherwise.other_size"},
            ],
            "debt_to_equity": [],
            "current_ratio": [],
            "piotroski_f_score": [],
        })
        for note in noted["return_on_assets"]:
            self.assertIn(note["said"]["state"], ("written", "not_yet_written"))
        for placed in _scored(listed, 1)["criteria"]:
            self.assertEqual(placed["notes"], [])


class OrderTest(unittest.TestCase):

    def test_the_rows_stand_in_the_order_of_their_places(self):
        order = _listed()["order"]

        self.assertEqual(order["kind"], "scored")
        self.assertEqual(
            [(scored["place"], scored["company"]["cik"])
             for scored in order["companies"]],
            [(1, _cik(16)), (2, _cik(15)), (3, _cik(14)), (4, _cik(4)),
             (5, _cik(3)), (6, _cik(2)), (7, _cik(1))])
        for scored in order["companies"]:
            self.assertEqual(
                sorted(scored), ["company", "criteria", "place", "score"])
            self.assertEqual(scored["company"]["year"], _YEAR)
            self.assertEqual(scored["company"]["passed_over"], [])
            self.assertEqual(
                [placed["metric"] for placed in scored["criteria"]],
                ["return_on_assets", "debt_to_equity", "current_ratio",
                 "piotroski_f_score"])

    def test_each_company_listed_apart_says_why(self):
        apart = _without_sentences(_listed()["apart"])
        read = {"state": "read", "year": _YEAR, "passed_over": []}

        def struck(metric, how):
            return {"kind": "struck", "metric": metric, "struck": how}

        self.assertEqual(apart, [
            {"cik": _cik(5), **_named(5), "read": {"state": "not_read"},
             "reasons": [{"kind": "no_year", "passed_over": []}]},
            {"cik": _cik(6), **_named(6),
             "read": {
                 "state": "read",
                 "year": {"shape": "duration",
                          "start": "2021-01-01", "end": "2021-12-31"},
                 "passed_over": []},
             "reasons": [{"kind": "out_of_date", "year_end": "2021-12-31"}]},
            {"cik": _cik(7), **_named(7), "read": read,
             "reasons": [struck("debt_to_equity", {
                 "kind": "absent",
                 "reasons": [{"reason": "input_unknown"}]})]},
            {"cik": _cik(8), **_named(8), "read": read,
             "reasons": [struck("current_ratio", {"kind": "not_held"})]},
            {"cik": _cik(9), **_named(9), "read": read,
             "reasons": [
                 struck("debt_to_equity",
                        {"kind": "no_instant", "at": "2025-12-31"}),
                 struck("current_ratio",
                        {"kind": "no_instant", "at": "2025-12-31"})]},
            {"cik": _cik(10), **_named(10), "read": read,
             "reasons": [struck("debt_to_equity", {
                 "kind": "outside_range", "range": "at_zero_or_above"})]},
            {"cik": _cik(13), **_named(13),
             "read": {
                 "state": "read",
                 "year": {"shape": "duration",
                          "start": "2024-01-01", "end": "2024-12-31"},
                 "passed_over": [
                     _YEAR,
                     {"shape": "duration",
                      "start": "2025-04-01", "end": "2026-03-31"}]},
             "reasons": [{"kind": "out_of_date", "year_end": "2024-12-31"}]},
        ])

    def test_a_company_screened_out_says_the_condition_it_failed(self):
        request = _request()

        self.assertEqual(_listed(request=request)["screened_out"], [{
            "company": {
                "cik": _cik(12), **_named(12),
                "year": _YEAR, "passed_over": []},
            "failed": request["screen"][1],
        }])

    def test_the_list_says_what_it_was_made_under(self):
        request = _request()
        listed = _listed(request=request)
        made = listed["made"]

        self.assertEqual(
            sorted(made), ["ranking_version", "request", "scored", "written"])
        self.assertEqual(made["request"], request)
        self.assertEqual(made["scored"], len(listed["order"]["companies"]))
        self.assertEqual(made["scored"], 7)
        self.assertGreaterEqual(made["ranking_version"], 1)
        # Every filer held under the premises asked, and not the one held
        # under others.
        self.assertEqual(made["written"], [
            {"cik": _cik(place), "written": "2026-12-01T09:00:00Z"}
            for place in range(1, _FILERS + 1) if place != 11])

    def test_a_screen_alone_hands_over_the_companies_that_pass(self):
        request = _a_screen_alone()
        listed = _listed(request=request)

        self.assertEqual(listed["made"]["request"], request)
        self.assertEqual(listed["order"]["kind"], "passing")
        self.assertEqual(
            [company["cik"] for company in listed["order"]["companies"]],
            [_cik(place) for place in (1, 2, 3, 4, 7, 8, 9, 10, 14, 15, 16)])
        self.assertEqual(listed["order"]["companies"][0], {
            "cik": _cik(1), **_named(1), "year": _YEAR, "passed_over": []})
        self.assertEqual(
            [out["company"]["cik"] for out in listed["screened_out"]],
            [_cik(12)])

    def test_one_company_alone_is_handed_over_with_its_figures(self):
        order = _listed(request=_one_company_passing())["order"]

        self.assertEqual(sorted(order), ["company", "figures", "kind"])
        self.assertEqual(order["kind"], "only")
        self.assertEqual(order["company"], {
            "cik": _cik(16), **_named(16), "year": _YEAR, "passed_over": []})
        self.assertEqual(order["figures"][0], {
            "metric": "return_on_assets",
            "figure": {
                "written": "0.06100",
                "shorter": "0.0610",
                "states_another_number": False},
            "notes": [],
        })
        self.assertEqual(
            [unplaced["metric"] for unplaced in order["figures"]],
            ["return_on_assets", "debt_to_equity", "current_ratio",
             "piotroski_f_score"])


class PricedTest(unittest.TestCase):

    def test_a_filer_priced_at_another_valuation_date_says_which(self):
        priced_at = {17: _VALUED, 18: _VALUED_EARLIER}

        for asked, other in ((17, 18), (18, 17)):
            with self.subTest(asked=priced_at[asked]):
                listed = _listed(
                    request=_on_a_price(priced_at[asked]), corpus="priced")

                self.assertEqual(listed["order"]["kind"], "only")
                self.assertEqual(
                    listed["order"]["company"]["cik"], _cik(asked))
                self.assertEqual(
                    _without_sentences(_company(listed, other)["reasons"]),
                    [{"kind": "struck", "metric": "price_to_sales",
                      "struck": {"kind": "other_valuation_date",
                                 "valuation_date": priced_at[other]}}])

    def test_a_filer_never_priced_says_so_and_names_no_date(self):
        listed = _listed(request=_on_a_price(_VALUED), corpus="priced")
        never = {"kind": "struck", "metric": "price_to_sales",
                 "struck": {"kind": "never_priced"}}
        out_of_date = {"kind": "out_of_date", "year_end": "2021-12-31"}

        self.assertEqual(
            _without_sentences(_company(listed, 14)["reasons"]), [never])
        self.assertEqual(
            _without_sentences(_company(listed, 6)["reasons"]),
            [out_of_date, never])
        # Of the sixteen never priced, one has no year to read and one is
        # held under other premises.
        on_a_price = [why["struck"]
                      for company in listed["apart"]
                      for why in company["reasons"]
                      if why["kind"] == "struck"]
        self.assertEqual(
            [struck["kind"] for struck in on_a_price],
            ["never_priced"] * 14 + ["other_valuation_date"])
        for struck in on_a_price[:14]:
            self.assertEqual(list(struck), ["kind"])

    def test_a_list_on_a_price_hands_over_no_float_and_nothing_empty(self):
        for valuation_date in (_VALUED, _VALUED_EARLIER):
            with self.subTest(valuation_date=valuation_date):
                listed = _listed(
                    request=_on_a_price(valuation_date), corpus="priced")

                leaves = list(_leaves(listed))
                self.assertLessEqual({type(leaf) for leaf in leaves}, _PLAIN)
                self.assertNotIn("", leaves)
                self.assertNotIn({}, [held for _, held in _records(listed)])
                said = [why["said"]
                        for company in listed["apart"]
                        for why in company["reasons"]]
                # One for each figure that cannot be placed, for the filer
                # with no year and for each of the two out of date.
                self.assertEqual(len(said), 15 + 1 + 2)
                for sentence in said:
                    self.assertIn(
                        sentence["state"], ("written", "not_yet_written"))

    def test_the_two_priced_are_scored_where_no_price_is_read(self):
        order = _listed(corpus="priced")["order"]

        self.assertEqual(
            [scored["company"]["cik"] for scored in order["companies"]],
            [_cik(place) for place in (18, 17, 16, 15, 14, 4, 3, 2, 1)])


class NamesTest(unittest.TestCase):

    def test_a_row_has_its_name_and_ticker(self):
        listed = _listed()

        for place in (16, 15, 14, 12, 5):
            company = _company(listed, place)
            self.assertEqual(company["cik"], _cik(place))
            self.assertEqual(company["name"], _named(place)["name"])
            self.assertEqual(company["ticker"], _named(place)["ticker"])

    def test_a_name_is_the_latest_the_journal_holds(self):
        listed = _listed()

        # Named otherwise by the first pass, and by the second as here.
        self.assertEqual(_company(listed, 2)["name"], _named(2)["name"])
        self.assertEqual(_company(listed, 2)["ticker"], _named(2)["ticker"])
        # Named by the first pass and left out of the second.
        self.assertEqual(_company(listed, 3)["name"], _named(3)["name"])
        self.assertEqual(_company(listed, 3)["ticker"], _named(3)["ticker"])

    def test_a_name_stays_where_a_later_record_names_nothing(self):
        company = _company(_listed(), 1)

        self.assertEqual(company["name"], _named(1)["name"])
        self.assertEqual(company["ticker"], _named(1)["ticker"])

    def test_a_filer_the_journal_does_not_name_says_so(self):
        company = _company(_listed(), 4)

        self.assertEqual(company["cik"], _cik(4))
        self.assertEqual(company["name"], {"state": "not_held"})
        self.assertEqual(company["ticker"], {"state": "not_held"})

    def test_a_journal_that_is_not_there_makes_none_and_names_no_row(self):
        nowhere = _made["few"]["folder"].filePath("no-journal-is-here")
        self.assertFalse(QFileInfo.exists(nowhere))

        listed = _listed(journal=nowhere)

        self.assertFalse(QFileInfo.exists(nowhere))
        companies = list(_companies(listed))
        self.assertEqual(len(companies), 7 + 7 + 1)
        for company in companies:
            self.assertEqual(company["name"], {"state": "not_held"})
            self.assertEqual(company["ticker"], {"state": "not_held"})
        named = _listed()
        self.assertEqual(
            [company["cik"] for company in companies],
            [company["cik"] for company in _companies(named)])

    def test_a_journal_cut_short_is_read(self):
        whole = _made["few"]["journal"]
        cut_short = _made["few"]["journal_cut_short"]
        self.assertGreater(
            QFileInfo(cut_short).size(), QFileInfo(whole).size())

        listed = _listed(journal=cut_short)

        self.assertEqual(listed, _listed())
        self.assertEqual(_company(listed, 16)["name"], _named(16)["name"])
        # Reading it neither mended nor lengthened it.
        self.assertGreater(
            QFileInfo(cut_short).size(), QFileInfo(whole).size())


class RefusalTest(unittest.TestCase):

    def test_a_request_analyze_refuses_comes_back_as_its_refusal(self):
        no_weight = _request()
        no_weight["ranking"]["criteria"][0]["weight"] = "0"
        priced = _request(ranking={
            "criteria": [
                {"metric": "price_to_sales", "better": "lower", "weight": "1"}],
            "valuation_date": "2026-12-01",
        })
        refused = {
            "the ranking was refused: "
            "the as-of date 17 December is no full-date":
                ("as_of_not_a_date", _request(as_of="17 December")),
            "the ranking was refused: "
            "the weight 0 on return_on_assets is no decimal above zero":
                ("weight_not_above_zero", no_weight),
            "the ranking was refused: no stored row holds price_to_sales":
                ("unheld", priced),
        }

        for cause, (kind, request) in refused.items():
            with self.subTest(cause=cause):
                ended = _taken(_start(request=request))

                self.assertEqual(sorted(ended), _REFUSED_BY_ANALYZE)
                self.assertEqual(ended["state"], "refused")
                self.assertEqual(ended["cause"], cause)
                self.assertEqual(ended["kind"], kind)
                self.assertEqual(ended["said"]["state"], "written")

    def test_a_request_analyze_refuses_is_handed_its_reason_in_plain_words(self):
        catalogue = _taken(vfi_boundary.catalogue())
        entries = {entry["name"]: entry
                   for entry in catalogue["ranking"]["refusals"]}
        names = {metric["name"]: "".join(_words(metric["plain_name"]))
                 for metric in catalogue["metrics"]
                 if metric["plain_name"]["state"] == "written"}

        for kind, request, metrics, typed in _refused_by_analyze():
            with self.subTest(kind=kind, request=request):
                ended = _taken(_start(request=request))

                self.assertEqual(sorted(ended), _REFUSED_BY_ANALYZE)
                self.assertEqual(ended["state"], "refused")
                self.assertEqual(ended["kind"], kind)
                self.assertIn(kind, entries)
                said = ended["said"]
                self.assertEqual(said["state"], "written")
                self.assertEqual(
                    sorted(said), ["runs", "state", "terms_named"])
                self.assertNotIn("place", [run["kind"] for run in said["runs"]])
                # The entry's own words in their order, and between them what
                # the request named and typed.
                sentence = "".join(_words(said))
                rest = sentence
                for words in _words(entries[kind]["said"]):
                    self.assertIn(words, rest)
                    rest = rest.split(words, 1)[1]
                for carried in [names[metric] for metric in metrics] + typed:
                    self.assertIn(carried, sentence)

    def test_each_reason_of_the_catalogue_s_is_reached_or_said_not_to_be(self):
        catalogue = _taken(vfi_boundary.catalogue())
        entries = [entry["name"] for entry in catalogue["ranking"]["refusals"]]
        reached = {kind for kind, *_ in _refused_by_analyze()}

        self.assertEqual(
            sorted(entries), sorted(reached | _REACHED_BY_NO_REQUEST))
        self.assertEqual(reached & _REACHED_BY_NO_REQUEST, set())

    def test_every_other_refusal_has_its_cause_and_nothing_more(self):
        few = _made["few"]
        folder = few["folder"]
        nowhere = folder.filePath("no-store-is-here")
        # As long as it was, so that it opens, with its second half gone.
        damaged = folder.filePath("a-damaged-store")
        self.assertTrue(QFile.copy(few["store"], damaged))
        size = QFileInfo(damaged).size()
        self.assertTrue(QFile.resize(damaged, size // 2))
        self.assertTrue(QFile.resize(damaged, size))
        request = _request()

        def listed(store=few["store"], journal=few["journal"], digits=_DIGITS):
            return vfi_boundary.ranked_list(store, journal, request, digits)

        refused = {
            "no store is there": (listed(store=nowhere), "no store is at"),
            "the file is no store": (
                listed(store=few["journal"]), "the file at the path is not a store"),
            "the store cannot be read": (
                listed(store=damaged), "store could not be read: "),
            "the journal cannot be read": (
                listed(journal=few["store"]), "what is on record did not read"),
            "a count of digits": (listed(digits=0), "the setting admits"),
            "the premises of no store": (
                vfi_boundary.premises_held(nowhere), "no store is at"),
            "a stand-in over another": (
                vfi_boundary.stand_in_corpus(folder.path(), _FILERS),
                "something is already at"),
            "a company the store does not hold": (
                vfi_boundary.company(
                    few["store"], few["journal"], _cik(0), _DIGITS, 4),
                "the store holds no company"),
        }

        for why, (job, begins) in refused.items():
            with self.subTest(why=why):
                ended = _taken(job)

                self.assertEqual(sorted(ended), _REFUSED)
                self.assertEqual(ended["state"], "refused")
                self.assertTrue(ended["cause"].startswith(begins), ended)

    def test_a_store_that_is_not_there_is_a_refusal_and_none_is_made(self):
        nowhere = _made["few"]["folder"].filePath("no-store-is-here")
        refusal = {"state": "refused", "cause": "no store is at the path"}

        listed = _taken(vfi_boundary.ranked_list(
            nowhere, _made["few"]["journal"], _request(), _DIGITS))
        held = _taken(vfi_boundary.premises_held(nowhere))

        self.assertEqual(listed, refusal)
        self.assertEqual(held, refusal)
        self.assertFalse(QFileInfo.exists(nowhere))

    def test_a_count_of_digits_analyze_does_not_admit_is_its_refusal(self):
        for digits in (0, 35):
            with self.subTest(digits=digits):
                self.assertEqual(_taken(_start(digits=digits)), {
                    "state": "refused",
                    "cause": "the setting admits the whole numbers from one "
                             "to the count of significant digits a figure is "
                             f"written to, and {digits} is not among them",
                })

    def test_no_float_is_taken(self):
        store = _made["few"]["store"]
        journal = _made["few"]["journal"]
        weighed = _request()
        weighed["ranking"]["criteria"][0]["weight"] = 2.0
        bounded = _request()
        bounded["screen"][0]["upper"]["figure"] = 9.0
        versioned = _request(premises={
            **_made["premises"][0], "method_version": 1.0})
        set_to = _request(premises={
            **_made["premises"][0],
            "settings": [{"name": "dividend_growth_years", "value": 5.0}]})
        handed = {
            "a weight": (store, journal, weighed, _DIGITS),
            "a bound": (store, journal, bounded, _DIGITS),
            "an as-of date": (store, journal, _request(as_of=2026.1217), _DIGITS),
            "a method version": (store, journal, versioned, _DIGITS),
            "a setting's value": (store, journal, set_to, _DIGITS),
            "a count of digits": (store, journal, _request(), 3.0),
            "where the store stands": (1.5, journal, _request(), _DIGITS),
            "where the journal stands": (store, 1.5, _request(), _DIGITS),
        }

        for what, (store, journal, request, digits) in handed.items():
            with self.subTest(what=what):
                with self.assertRaises(TypeError):
                    vfi_boundary.ranked_list(store, journal, request, digits)
        with self.assertRaises(TypeError):
            vfi_boundary.premises_held(1.5)
        with self.assertRaises(TypeError):
            vfi_boundary.stand_in_corpus(_made["few"]["folder"].path(), 3.0)

    def test_a_record_of_another_shape_is_the_caller_s_error(self):
        no_date = _request()
        del no_date["as_of"]
        best = _request()
        best["ranking"]["criteria"][0]["better"] = "best"
        misnamed = {
            "a name a request does not have": _request(rankng={}),
            "a request with no as-of date": no_date,
            "a way no criterion is better": best,
            "a kind no condition is of": _request(
                screen=[{"kind": "above", "metric": "current_ratio"}]),
            "a reason analyze does not name": _request(screen=[
                {"kind": "absent", "metric": "current_ratio",
                 "reason": "unlucky"}]),
            "a bound on an absence": _request(screen=[
                {"kind": "absent", "metric": "current_ratio",
                 "lower": {"figure": "1", "inclusive": True}}]),
            "a setting named twice": _request(premises={
                "method_version": 1,
                "settings": [{"name": "one", "value": "1"},
                             {"name": "one", "value": "2"}]}),
        }

        for what, request in misnamed.items():
            with self.subTest(what=what):
                with self.assertRaises(ValueError):
                    _start(request=request)
        with self.assertRaises(TypeError):
            _start(request=[_request()])


class PremisesTest(unittest.TestCase):

    def test_each_set_of_premises_the_store_holds_is_handed_over(self):
        held = _taken(vfi_boundary.premises_held(_made["few"]["store"]))
        settings = [
            {"name": "dividend_growth_years", "value": "5"},
            {"name": "graham_aaa_bond_yield", "value": "0.05"},
        ]

        self.assertEqual(held, {
            "state": "done",
            "premises": [
                {"method_version": 1, "settings": settings},
                {"method_version": 2, "settings": settings},
            ],
        })

    def test_a_list_is_made_under_the_premises_its_request_names(self):
        request = _request(premises=_made["premises"][1])
        listed = _listed(request=request)

        self.assertEqual(listed["made"]["request"], request)
        self.assertEqual(listed["order"]["kind"], "only")
        self.assertEqual(listed["order"]["company"]["cik"], _cik(11))
        self.assertEqual(
            [written["cik"] for written in listed["made"]["written"]],
            [_cik(11)])
        self.assertEqual(listed["apart"], [])


class JobTest(unittest.TestCase):

    def test_take_refuses_before_the_end_and_after_the_result_is_taken(self):
        job = _start(corpus="many")

        with self.assertRaisesRegex(RuntimeError, "still running"):
            job.take()
        self.assertFalse(job.is_finished())

        self.assertEqual(_taken(job)["state"], "done")
        self.assertTrue(job.is_finished())
        with self.assertRaisesRegex(RuntimeError, "taken already"):
            job.take()

    def test_python_goes_on_running_while_a_list_is_made(self):
        # A job that held Python's lock while it ranked would leave no read
        # of it between the first few and its end.
        attempts = []
        for _ in range(_ATTEMPTS):
            job = _start(corpus="many")
            started = last = time.perf_counter()
            longest = 0.0
            while not job.is_finished():
                now = time.perf_counter()
                longest = max(longest, now - last)
                last = now
            ended = time.perf_counter()
            self.assertEqual(job.take()["state"], "done")
            attempts.append((max(longest, ended - last), ended - started))

        self.assertTrue(
            any(longest < whole / 2 for longest, whole in attempts), attempts)

    def test_a_list_job_let_go_of_does_not_hold_the_interface(self):
        whole = []
        let_go = []
        for _ in range(_ATTEMPTS):
            started = time.perf_counter()
            job = _start(corpus="many")
            while not job.is_finished():
                pass
            whole.append(time.perf_counter() - started)
            job.take()
        for _ in range(_ATTEMPTS):
            started = time.perf_counter()
            job = _start(corpus="many")
            del job
            let_go.append(time.perf_counter() - started)
        # The jobs let go of read the store until they end, and the folder
        # it stands in is removed when this file's tests have run.
        time.sleep(2 * max(whole))

        self.assertLess(min(let_go), min(whole) / 2, (let_go, whole))


class StandInTest(unittest.TestCase):

    def test_the_stand_in_writes_three_files_and_over_nothing(self):
        made = _made["few"]
        folder = made["folder"]

        self.assertEqual(
            sorted(name for name in made if name != "folder"),
            ["journal", "journal_cut_short", "state", "store"])
        for name in ("store", "journal", "journal_cut_short"):
            self.assertTrue(made[name].startswith(folder.path()))
            self.assertTrue(QFileInfo.exists(made[name]))
        sizes = {name: QFileInfo(made[name]).size()
                 for name in ("store", "journal", "journal_cut_short")}

        again = _taken(vfi_boundary.stand_in_corpus(folder.path(), _FILERS))

        self.assertEqual(again["state"], "refused")
        self.assertEqual(sizes, {
            name: QFileInfo(made[name]).size() for name in sizes})
