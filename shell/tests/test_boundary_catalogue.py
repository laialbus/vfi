"""The catalogue, as the engine's module `vfi_boundary` hands it over.

What each entry says is analyze's, and a part analyze has not written yet says
so. So these tests hold what crosses and how, and pass with a part written and
with it not. The store two of them read is the engine's own stand-in, over
invented filers.
"""

import time
import unittest

from PySide6.QtCore import QTemporaryDir

import vfi_boundary

_GIVE_UP_AFTER_S = 60
_BETWEEN_READS_S = 0.001

_AS_OF = "2026-12-17"
_DIGITS = 3
_FILERS = 16
_STEPS = 100
# The place in the stand-in's table of a filer that holds every state.
_EVERY_STATE = 19

_PLAIN = {str, int, bool}

# Every record of the answer, by the names it holds.
_WHOLE = {
    "state", "method_version", "ranking_version", "shown", "metrics",
    "settings", "units", "shapes", "concepts", "states", "ways", "reasons",
    "rules", "conditions", "price_reasons", "unstated_currencies", "notes",
    "undrawn", "per_share", "ranking", "default_composite", "uses", "terms",
}
_SHOWN = {"digits", "full_digits", "rounded"}
_METRIC = {
    "name", "plain_name", "meaning", "measures", "high", "low", "misleads",
    "source", "unit", "shortened", "read_as", "stated_at", "inputs",
    "conditions", "terms_named",
}
_SETTING = {
    "name", "plain_name", "meaning", "unit", "domain", "preset_value",
    "reason", "source", "terms_named",
}
_UNIT = {"unit", "said", "terms_named"}
_SHAPE = {"shape", "said", "carries", "dated", "terms_named"}
_CONCEPT = {"concept", "plain_name", "what_it_is", "terms_named"}
_TOLD = {"name", "carries", "said", "account", "terms_named"}
_TERM = {"name", "term", "explanation", "source", "terms_named"}
_SHAPED = _TOLD | {"shapes"}
_BESIDE = _TOLD | {"metrics", "concepts"}
_RANKING = {"score", "share", "apart", "ranges", "refusals"}
_EXPLAINED = {
    "plain_name", "measures", "high", "low", "misleads", "source"}
_USE = {"metric", "use", "range"}

_RUNS = {
    "said": {"kind", "words"},
    "quoted": {"kind", "words", "cited", "terms_named"},
    "term": {"kind", "words", "explained_by"},
    "place": {"kind", "place"},
}

# What the module made for this run.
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
    _made["catalogue"] = _taken(vfi_boundary.catalogue())


def tearDownModule():
    _made.clear()


def _values(value):
    """Yields `value` and every value held in it, names of records apart."""
    yield value
    if type(value) is dict:
        for held in value.values():
            yield from _values(held)
    elif type(value) is list:
        for held in value:
            yield from _values(held)


def _names(entries, under="name"):
    return [entry[under] for entry in entries]


def _entry(entries, name):
    return next(entry for entry in entries if entry["name"] == name)


def _words(sentence):
    return "".join(run["words"] for run in sentence["runs"])


def _run_terms(run):
    """The entries that explain the terms one run uses."""
    if run["kind"] == "term":
        return [run["explained_by"]]
    return run.get("terms_named", [])


def _once(entries):
    """`entries`, each where it first stands."""
    return [entry for at, entry in enumerate(entries)
            if entry not in entries[:at]]


def _shaped_lists(catalogue):
    return {
        "reasons": catalogue["reasons"],
        "notes": catalogue["notes"],
        "apart": catalogue["ranking"]["apart"],
        "refusals": catalogue["ranking"]["refusals"],
    }


def _told_lists(catalogue):
    """Every list of what a reader is told, those of the shapes among them."""
    lists = {
        "states": catalogue["states"],
        "ways": catalogue["ways"],
        "rules": catalogue["rules"],
        "conditions": catalogue["conditions"],
        "price reasons": catalogue["price_reasons"],
        "unstated currencies": catalogue["unstated_currencies"],
        "undrawn": catalogue["undrawn"],
        "ranges": catalogue["ranking"]["ranges"],
    }
    for metric in catalogue["metrics"]:
        lists[f"conditions of {metric['name']}"] = metric["conditions"]
    for what, entries in _shaped_lists(catalogue).items():
        for entry in entries:
            lists[f"shapes of {what} {entry['name']}"] = entry["shapes"]
    return lists


class ValuesTest(unittest.TestCase):

    def test_nothing_handed_over_is_a_float_or_nothing_or_empty(self):
        for value in _values(_made["catalogue"]):
            if type(value) is dict:
                self.assertTrue(value)
                self.assertEqual({type(name) for name in value}, {str})
            elif type(value) is not list:
                self.assertIn(type(value), _PLAIN)
                self.assertNotEqual(value, "")

    def test_every_sentence_says_whether_it_is_written(self):
        catalogue = _made["catalogue"]
        always = [catalogue["shown"]["rounded"]]
        if_any = []
        for metric in catalogue["metrics"]:
            always += [metric[name] for name in _EXPLAINED]
            always += _names(metric["inputs"], "plain_name")
            always += _names(metric["inputs"], "what_it_is")
        for setting in catalogue["settings"]:
            always += [setting[name]
                       for name in ("plain_name", "meaning", "unit", "reason")]
            if_any.append(setting["source"])
        always += _names(catalogue["units"], "said")
        always += _names(catalogue["shapes"], "said")
        always += _names(catalogue["shapes"], "dated")
        always += _names(catalogue["concepts"], "plain_name")
        always += _names(catalogue["concepts"], "what_it_is")
        for told in [*_told_lists(catalogue).values(),
                     *_shaped_lists(catalogue).values()]:
            always += _names(told, "said")
            if_any += _names(told, "account")
        always.append(catalogue["per_share"]["said"])
        if_any.append(catalogue["per_share"]["account"])
        for name in ("score", "share"):
            always += [catalogue["ranking"][name][part] for part in _EXPLAINED]
        for term in catalogue["terms"]:
            always += [term["explanation"], term["source"]]

        for sentence in always:
            self.assertIn(sentence["state"], ("written", "not_yet_written"))
        for sentence in if_any:
            self.assertIn(
                sentence["state"], ("written", "not_yet_written", "none"))
        for sentence in always + if_any:
            if sentence["state"] != "written":
                self.assertEqual(list(sentence), ["state"])
                continue
            self.assertEqual(
                set(sentence), {"state", "runs", "terms_named"})
            self.assertTrue(sentence["runs"])
            for run in sentence["runs"]:
                self.assertEqual(set(run), _RUNS[run["kind"]])

    def test_what_there_is_none_of_says_so(self):
        catalogue = _made["catalogue"]

        for metric in catalogue["metrics"]:
            with self.subTest(metric=metric["name"]):
                if metric["unit"] == "fraction_of_one":
                    self.assertEqual(metric["read_as"]["state"], "named")
                    self.assertIn(
                        metric["read_as"]["name"], ("fraction", "per_hundred"))
                else:
                    self.assertEqual(metric["read_as"], {"state": "none"})
        # Every refusal's words are written, and some have no longer account.
        self.assertIn(
            {"state": "none"},
            _names(catalogue["ranking"]["refusals"], "account"))


class WholeTest(unittest.TestCase):

    def test_every_record_holds_each_of_its_names_and_no_other(self):
        catalogue = _made["catalogue"]

        self.assertEqual(set(catalogue), _WHOLE)
        self.assertEqual(catalogue["state"], "done")
        self.assertEqual(set(catalogue["shown"]), _SHOWN)
        self.assertEqual(set(catalogue["per_share"]), _BESIDE)
        self.assertEqual(set(catalogue["ranking"]), _RANKING)
        for name in ("score", "share"):
            self.assertEqual(
                set(catalogue["ranking"][name]), _EXPLAINED | {"terms_named"})
        lists = [
            (catalogue["metrics"], _METRIC),
            (catalogue["settings"], _SETTING),
            (catalogue["units"], _UNIT),
            (catalogue["shapes"], _SHAPE),
            (catalogue["concepts"], _CONCEPT),
            (catalogue["uses"], _USE),
            (catalogue["terms"], _TERM),
            *((metric["inputs"], _CONCEPT) for metric in catalogue["metrics"]),
            *((told, _TOLD) for told in _told_lists(catalogue).values()),
            *((shaped, _SHAPED)
              for shaped in _shaped_lists(catalogue).values()),
        ]
        for entries, names in lists:
            for entry in entries:
                self.assertEqual(set(entry), names)

    def test_each_list_stands_whole_and_in_analyze_s_order(self):
        catalogue = _made["catalogue"]

        self.assertEqual(len(catalogue["metrics"]), 57)
        # Two lists of analyze's own, each in the catalogue's order.
        self.assertEqual(
            _names(catalogue["uses"], "metric"), _names(catalogue["metrics"]))
        self.assertEqual(_names(catalogue["settings"]), [
            "dividend_streak_years",
            "discounted_cash_flow_discount_rate",
            "discounted_cash_flow_growth_rate",
            "discounted_cash_flow_years",
            "discounted_cash_flow_terminal_growth_rate",
            "dividend_growth_years",
            "dividend_discount_required_return",
            "dividend_discount_growth_rate",
            "dividend_discount_base_years",
            "relative_dividend_yield_years",
            "graham_aaa_bond_yield",
        ])
        self.assertEqual(_names(catalogue["units"], "unit"), [
            "fraction_of_one", "multiple", "years", "currency_per_share",
            "signals", "discriminant_score"])
        self.assertEqual(
            _names(catalogue["shapes"], "shape"), ["instant", "duration"])
        concepts = _names(catalogue["concepts"], "concept")
        self.assertEqual(len(concepts), 28)
        self.assertEqual(len(set(concepts)), 28)
        self.assertEqual(concepts[0], "revenue")
        self.assertEqual(
            _names(catalogue["states"]), ["Value", "NotApplicable", "Unknown"])
        self.assertEqual(
            _names(catalogue["ways"]), ["read", "asserted", "silence"])
        self.assertEqual(_names(catalogue["reasons"]), [
            "input_not_applicable", "input_unknown", "no_period", "no_price",
            "basis_unproven", "declined", "currency_unproven"])
        self.assertEqual(len(catalogue["price_reasons"]), 8)
        self.assertEqual(
            _names(catalogue["unstated_currencies"]),
            ["no_row", "rows_disagree"])
        self.assertEqual(_names(catalogue["notes"]), ["stated_otherwise"])
        self.assertEqual(
            _names(catalogue["undrawn"]), ["in_more_than_one_currency"])
        self.assertEqual(
            _names(catalogue["ranking"]["apart"]),
            ["no_year", "out_of_date", "struck"])
        self.assertEqual(
            _names(catalogue["ranking"]["ranges"]),
            ["any", "at_zero_or_above", "above_zero"])
        self.assertEqual(
            _names(catalogue["ranking"]["refusals"])[:3],
            ["as_of_not_a_date", "valuation_date_not_a_date", "no_criterion"])

    def test_an_entry_holds_its_own_values(self):
        catalogue = _made["catalogue"]
        margin = _entry(catalogue["metrics"], "gross_margin")
        signals = _entry(catalogue["metrics"], "piotroski_f_score")
        years = _entry(catalogue["settings"], "dividend_streak_years")

        self.assertEqual(margin["unit"], "fraction_of_one")
        self.assertEqual(margin["stated_at"], "duration")
        self.assertIs(margin["shortened"], True)
        # The two parts most easily handed over as one another.
        self.assertIn("high gross margin", _words(margin["high"]))
        self.assertIn("low gross margin", _words(margin["low"]))
        self.assertEqual(signals["unit"], "signals")
        self.assertIs(signals["shortened"], False)
        self.assertEqual(years["preset_value"], "10")
        self.assertEqual(years["domain"], "the positive integers")
        self.assertEqual(catalogue["shown"]["digits"], 3)
        self.assertEqual(catalogue["shown"]["full_digits"], 34)
        self.assertGreaterEqual(catalogue["method_version"], 1)
        self.assertGreaterEqual(catalogue["ranking_version"], 1)

    def test_why_a_series_is_not_drawn_crosses_with_its_account(self):
        [entry] = _made["catalogue"]["undrawn"]

        self.assertEqual(entry["carries"], [])
        self.assertIn("one currency", _words(entry["said"]))
        self.assertIn("exchange rate", _words(entry["account"]))

    def test_the_words_on_splits_cross_with_the_lines_they_stand_beside(self):
        catalogue = _made["catalogue"]
        entry = catalogue["per_share"]

        self.assertEqual(entry["name"], "may_be_a_split")
        self.assertEqual(entry["carries"], [])
        self.assertIn("sudden halving", _words(entry["said"]))
        self.assertIn("cannot see a split", _words(entry["account"]))
        self.assertEqual(entry["metrics"], [
            metric["name"] for metric in catalogue["metrics"]
            if metric["unit"] == "currency_per_share"])
        self.assertEqual(entry["concepts"], [
            "earnings_per_share_diluted", "dividends_declared_per_share"])

    def test_a_term_crosses_by_the_name_of_what_explains_it(self):
        said = _entry(_made["catalogue"]["reasons"], "no_price")["said"]
        needed, named, *_ = said["runs"]

        self.assertTrue(needed["words"].endswith("needs a "))
        self.assertEqual(
            named,
            {"kind": "term", "words": "share price",
             "explained_by": {"kind": "term", "name": "share_price"}})

    def test_what_a_line_is_crosses_with_the_terms_it_names(self):
        [revenue] = [line for line in _made["catalogue"]["concepts"]
                     if line["concept"] == "revenue"]

        self.assertEqual(_words(revenue["plain_name"]), "Revenue")
        self.assertIn(
            "depends on the kind of company", _words(revenue["what_it_is"]))
        self.assertIn(
            {"kind": "term", "words": "bank",
             "explained_by": {"kind": "term", "name": "bank"}},
            revenue["what_it_is"]["runs"])

    def test_a_company_s_lines_are_carried_by_the_names_of_their_words(self):
        catalogue = _made["catalogue"]
        folder = QTemporaryDir()
        self.assertTrue(folder.isValid())
        corpus = _taken(
            vfi_boundary.stand_in_corpus(folder.path(), _EVERY_STATE))
        company = _taken(vfi_boundary.company(
            corpus["store"], corpus["journal"], f"999999{_EVERY_STATE:04}",
            _DIGITS, _STEPS))
        lines = [line for row in company["history"]
                 for line in row["concepts"]]
        states = {line["state"] for line in lines}
        ways = {line["set_by"]["way"] for line in lines if "set_by" in line}

        self.assertEqual(states, set(_names(catalogue["states"])))
        self.assertEqual(ways, set(_names(catalogue["ways"])))
        self.assertEqual(
            {line["concept"] for line in lines},
            set(_names(catalogue["concepts"], "concept")))
        self.assertIn("no such line", _words(
            _entry(catalogue["states"], "NotApplicable")["said"]))
        self.assertIn("could not settle", _words(
            _entry(catalogue["states"], "Unknown")["said"]))
        self.assertIn("as zero", _words(
            _entry(catalogue["ways"], "silence")["said"]))
        for entry in [*catalogue["states"], *catalogue["ways"]]:
            self.assertEqual(entry["account"]["state"], "written")
            self.assertEqual(entry["carries"], [])

    def test_every_name_an_entry_gives_is_one_the_catalogue_holds(self):
        catalogue = _made["catalogue"]
        units = _names(catalogue["units"], "unit")
        shapes = _names(catalogue["shapes"], "shape")

        for metric in catalogue["metrics"]:
            with self.subTest(metric=metric["name"]):
                self.assertIn(metric["unit"], units)
                self.assertIn(metric["stated_at"], shapes)
                self.assertTrue(metric["inputs"])
                for concept in metric["inputs"]:
                    self.assertIn(concept, catalogue["concepts"])
                for condition in metric["conditions"]:
                    self.assertIn(condition, catalogue["conditions"])

    def test_a_sentence_holds_a_place_for_nothing_its_entry_does_not_carry(self):
        catalogue = _made["catalogue"]
        entries = [
            entry
            for told in [*_told_lists(catalogue).values(),
                         *_shaped_lists(catalogue).values()]
            for entry in told]
        entries += [{"carries": shape["carries"], "said": shape["dated"]}
                    for shape in catalogue["shapes"]]
        placed = 0

        for entry in entries:
            for run in entry["said"].get("runs", []):
                if run["kind"] == "place":
                    placed += 1
                    self.assertIn(run["place"], entry["carries"])
        self.assertGreater(placed, 0)


class TermsTest(unittest.TestCase):

    def test_each_term_has_one_entry_of_its_own(self):
        terms = _made["catalogue"]["terms"]

        self.assertEqual(len(terms), 185)
        self.assertEqual(len(set(_names(terms))), len(terms))
        self.assertEqual(len(set(_names(terms, "term"))), len(terms))
        self.assertEqual(
            _entry(terms, "working_capital")["term"], "working capital")
        # Each of these is the name of a line, a figure or a setting, whose
        # own entry explains it.
        for led in ("current assets", "dividend streak", "required return"):
            self.assertNotIn(led, _names(terms, "term"))

    def test_what_a_sentence_names_is_what_its_runs_name_each_once(self):
        written = [
            value for value in _values(_made["catalogue"])
            if type(value) is dict and "runs" in value]

        self.assertTrue(written)
        for sentence in written:
            self.assertEqual(sentence["terms_named"], _once(
                [entry for run in sentence["runs"]
                 for entry in _run_terms(run)]))

    def test_a_thing_names_the_terms_of_its_parts(self):
        catalogue = _made["catalogue"]
        figure = (
            "plain_name", "measures", "high", "low", "misleads", "source")
        things = [
            *((setting, ("plain_name", "meaning", "unit", "reason", "source"))
              for setting in catalogue["settings"]),
            *((unit, ("said",)) for unit in catalogue["units"]),
            *((shape, ("said", "dated")) for shape in catalogue["shapes"]),
            *((concept, ("plain_name", "what_it_is"))
              for concept in catalogue["concepts"]),
            *((catalogue["ranking"][name], figure)
              for name in ("score", "share")),
            *((told, ("said", "account"))
              for entries in [*_told_lists(catalogue).values(),
                              *_shaped_lists(catalogue).values()]
              for told in entries),
            (catalogue["per_share"], ("said", "account")),
            *((term, ("explanation", "source"))
              for term in catalogue["terms"]),
        ]

        def of_parts(thing, parts):
            return _once([entry for part in parts
                          for entry in thing[part].get("terms_named", [])])

        for thing, parts in things:
            self.assertEqual(thing["terms_named"], of_parts(thing, parts))
        # A metric's meaning is plain text, and its terms follow the parts'.
        for metric in catalogue["metrics"]:
            named = metric["terms_named"]
            held = of_parts(metric, figure)
            self.assertEqual(named[:len(held)], held)
            self.assertEqual(named, _once(named))

    def test_every_entry_named_is_one_the_catalogue_holds(self):
        catalogue = _made["catalogue"]
        held = {
            "term": _names(catalogue["terms"]),
            "concept": _names(catalogue["concepts"], "concept"),
            "metric": _names(catalogue["metrics"]),
            "setting": _names(catalogue["settings"]),
        }

        for value in _values(catalogue):
            if type(value) is not dict:
                continue
            named = [*value.get("terms_named", [])]
            if "explained_by" in value:
                named.append(value["explained_by"])
            for entry in named:
                self.assertEqual(set(entry), {"kind", "name"})
                self.assertIn(entry["name"], held[entry["kind"]])


class RankingTest(unittest.TestCase):

    def test_each_metric_has_its_use_and_its_range_where_it_has_one(self):
        catalogue = _made["catalogue"]
        used = {entry["metric"]: entry for entry in catalogue["uses"]}
        not_usable = _entry(catalogue["ranking"]["refusals"], "not_usable")
        ranges = _names(catalogue["ranking"]["ranges"])

        for entry in catalogue["uses"]:
            with self.subTest(metric=entry["metric"]):
                self.assertIn(entry["use"], _names(not_usable["shapes"]))
                if entry["use"] == "ranked":
                    self.assertEqual(entry["range"]["state"], "named")
                    self.assertIn(entry["range"]["name"], ranges)
                else:
                    self.assertEqual(entry["range"], {"state": "none"})
        self.assertEqual(
            used["debt_to_equity"]["range"],
            {"state": "named", "name": "at_zero_or_above"})
        self.assertEqual(used["price_to_sales"]["use"], "priced")
        self.assertEqual(used["piotroski_f_roa"]["use"], "screened")
        self.assertEqual(
            used["graham_earnings_buying_point"]["use"], "no")

    def test_the_preset_ranking_is_handed_over_as_a_request_s(self):
        self.assertEqual(_made["catalogue"]["default_composite"], {
            "criteria": [
                {"metric": "return_on_assets", "better": "higher",
                 "weight": "2"},
                {"metric": "liabilities_to_assets", "better": "lower",
                 "weight": "1"},
                {"metric": "current_ratio", "better": "higher",
                 "weight": "1"},
            ],
        })

    def test_the_preset_ranking_can_be_handed_back(self):
        preset = _made["catalogue"]["default_composite"]
        folder = QTemporaryDir()
        self.assertTrue(folder.isValid())
        corpus = _taken(vfi_boundary.stand_in_corpus(folder.path(), _FILERS))
        held = _taken(vfi_boundary.premises_held(corpus["store"]))

        def listed(ranking):
            return _taken(vfi_boundary.ranked_list(
                corpus["store"], corpus["journal"],
                {"as_of": _AS_OF, "premises": held["premises"][0],
                 "screen": [], "ranking": ranking},
                _DIGITS))

        # The invented store holds two of the three metrics, so the whole
        # preset is read and judged, and is refused for that alone.
        self.assertEqual(
            listed(preset)["cause"],
            "the ranking was refused: no stored row holds "
            "liabilities_to_assets")
        held_there = {"criteria": [
            criterion for criterion in preset["criteria"]
            if criterion["metric"] != "liabilities_to_assets"]}
        made = listed(held_there)
        self.assertEqual(made["state"], "done")
        self.assertEqual(made["made"]["request"]["ranking"], held_there)


class JobTest(unittest.TestCase):

    def test_the_catalogue_is_the_same_each_time_it_is_asked(self):
        self.assertEqual(
            _taken(vfi_boundary.catalogue()), _made["catalogue"])

    def test_it_is_handed_over_once(self):
        job = vfi_boundary.catalogue()
        _taken(job)

        with self.assertRaisesRegex(RuntimeError, "taken already"):
            job.take()
