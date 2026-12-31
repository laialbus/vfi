"""One company whole, as the engine's module `vfi_boundary` hands it over.

The store and the journal read here are written by the engine's own stand-in
into a folder made for this run, over invented filers: no file is committed
and none is written by Python. What each invented filer is, by its place, is
the table at the head of `crates/boundary/src/stand_in_corpus.rs`. Every
company, name, ticker, figure, amount, filing and date below is invented.
"""

import time
import unittest

from PySide6.QtCore import QFileInfo, QTemporaryDir, QUrl

import vfi_boundary

_GIVE_UP_AFTER_S = 60
_BETWEEN_READS_S = 0.001

_DIGITS = 3
_STEPS = 100
# Every place the stand-in's table names.
_FILERS = 29

# Places of the stand-in's table.
_NOTED = 2
_NEVER_NAMED = 4
_PRICED = 17
_EVERY_STATE = 19
_TWO_CURRENCIES = 20
_ABSENT_UNPRICED = 21
_ABSENT_PRICED = 22
_ABSENT_UNLISTED = 23
_LONG = 24
_BEGAN_TO_PAY = 25
_STOPPED_PAYING = 26
_ZERO_IN_THE_OTHER = 27
_CHANGED_CURRENCY = 28
_VALUED_SINCE_IT_CHANGED = 29

_PLAIN = {str, int, bool}
_WHOLE = {
    "state", "cik", "name", "ticker", "written", "digits", "steps", "years",
    "history", "prices", "premises", "results", "series",
}
_FIGURE_NAMES = {"written", "shorter", "states_another_number"}
_PLOT_NAMES = {
    "state", "least", "greatest", "line", "height", "currency", "places"}
_NO_CURRENCY = {"state": "none"}
_USD = {"state": "named", "name": "USD"}
# What analyze names a series that has nothing missing, and the one state the
# module has of its own.
_DRAWN = "placed"
_COUNTED = "counted"
_REFUSED = "refused"
_PER_SHARE = [
    "discounted_cash_flow_value_per_share",
    "dividend_discount_value_per_share",
    "graham_earnings_buying_point",
    "graham_working_capital_buying_point",
]
# The one condition of the corpus that no method states, by its name there.
_UNHELD = "invented_by_the_stand_in"

_YEAR = {"shape": "duration", "start": "2025-01-01", "end": "2025-12-31"}

# The repository's top folder, two above the folder this file stands in.
_REPOSITORY = QUrl.fromLocalFile(__file__).resolved(QUrl("../../")).toLocalFile()

# What the module made for this run: the folder, where each file stands, the
# catalogue, and each company by its place.
_made = {}


def _taken(job):
    """Reads `job` until it has finished, and returns what it hands over."""
    give_up = time.monotonic() + _GIVE_UP_AFTER_S
    while not job.is_finished():
        if time.monotonic() > give_up:
            raise AssertionError("the job did not finish in time")
        time.sleep(_BETWEEN_READS_S)
    return job.take()


def _cik(place):
    return f"999999{place:04}"


def _asked(place=1, store=None, journal=None, cik=None, digits=_DIGITS,
           steps=_STEPS):
    return _taken(vfi_boundary.company(
        store or _made["store"], journal or _made["journal"],
        cik or _cik(place), digits, steps))


def setUpModule():
    folder = QTemporaryDir()
    if not folder.isValid():
        raise AssertionError("no folder could be made for the run")
    written = _taken(vfi_boundary.stand_in_corpus(folder.path(), _FILERS))
    if written["state"] != "done":
        raise AssertionError(f"the stand-in wrote no corpus: {written}")
    # The folder is removed when nothing holds it.
    _made.update(folder=folder, **written)
    _made["catalogue"] = _taken(vfi_boundary.catalogue())
    _made["companies"] = {
        place: _asked(place) for place in range(1, _FILERS + 1)}


def tearDownModule():
    _made.clear()


def _company(place):
    return _made["companies"][place]


def _values(value):
    """Yields `value` and every value held in it, names of records apart."""
    yield value
    if type(value) is dict:
        for held in value.values():
            yield from _values(held)
    elif type(value) is list:
        for held in value:
            yield from _values(held)


def _records(value, *names):
    """Yields every record in `value` that holds each of `names`."""
    for held in _values(value):
        if type(held) is dict and all(name in held for name in names):
            yield held


def _duration(year):
    return {"shape": "duration", "start": f"{year}-01-01",
            "end": f"{year}-12-31"}


def _instant(year):
    return {"shape": "instant", "at": f"{year}-12-31"}


def _line(company, period, concept):
    """The one line of `concept` in the history's row at `period`."""
    [row] = [row for row in company["history"] if row["period"] == period]
    [line] = [line for line in row["concepts"] if line["concept"] == concept]
    return line


def _outcome(company, period, metric):
    [at] = [at for at in company["results"] if at["period"] == period]
    [found] = [held for held in at["metrics"] if held["metric"] == metric]
    return found


def _drawn(company, kind, name):
    under = {"metrics": "metric", "concepts": "concept"}[kind]
    [series] = [series for series in company["series"][kind]
                if series[under] == name]
    return series["drawn"]


def _undrawn():
    """What a series not known to be in one currency is handed over as."""
    [entry] = _made["catalogue"]["undrawn"]
    return {"state": entry["name"], "said": entry["said"]}


def _places(drawn):
    """Each place as its steps, below zero where it stands below the line."""
    return [
        (-place["steps"] if place["below"] else place["steps"])
        if place["state"] == "stands" else place["state"]
        for place in drawn["places"]]


def _without_sentences(value):
    if type(value) is dict:
        return {name: _without_sentences(held)
                for name, held in value.items() if name != "said"}
    if type(value) is list:
        return [_without_sentences(held) for held in value]
    return value


class ValuesTest(unittest.TestCase):

    def test_every_company_is_handed_over_whole(self):
        for place, company in _made["companies"].items():
            with self.subTest(place=place):
                self.assertEqual(company["state"], "done", company)
                self.assertEqual(set(company), _WHOLE)
                self.assertEqual(company["cik"], _cik(place))
                self.assertEqual(company["written"], "2026-12-01T09:00:00Z")
                self.assertEqual(company["digits"], _DIGITS)
                self.assertEqual(company["steps"], _STEPS)

    def test_nothing_handed_over_is_a_float_or_nothing_or_empty(self):
        for place, company in _made["companies"].items():
            with self.subTest(place=place):
                for value in _values(company):
                    if type(value) is dict:
                        self.assertTrue(value)
                        self.assertEqual({type(name) for name in value}, {str})
                    elif type(value) is not list:
                        self.assertIn(type(value), _PLAIN)
                        self.assertNotEqual(value, "")

    def test_a_metric_is_a_figure_with_its_forms_or_an_absence_with_reasons(self):
        states = set()
        for company in _made["companies"].values():
            for at in company["results"]:
                for metric in at["metrics"]:
                    states.add(metric["state"])
                    if metric["state"] == "value":
                        self.assertEqual(
                            set(metric), {"metric", "state", "figure", "notes"})
                        self.assertEqual(set(metric["figure"]), _FIGURE_NAMES)
                    else:
                        self.assertEqual(
                            set(metric), {"metric", "state", "reasons"})
                        self.assertTrue(metric["reasons"])
        self.assertEqual(states, {"value", "absent"})

    def test_a_concept_is_a_value_with_its_way_or_says_what_else_it_is(self):
        own = {
            "Value": {"amount", "set_by"},
            "NotApplicable": {"kind", "applies_to"},
            "Unknown": {"attempted", "tie"},
        }
        states = set()
        concepts = [entry["concept"]
                    for entry in _made["catalogue"]["concepts"]]
        for company in _made["companies"].values():
            for row in company["history"]:
                self.assertEqual(
                    [line["concept"] for line in row["concepts"]], concepts)
                for line in row["concepts"]:
                    states.add(line["state"])
                    self.assertEqual(
                        set(line), {"concept", "state"} | own[line["state"]])
        self.assertEqual(states, set(own))

    def test_every_sentence_says_whether_it_is_written(self):
        unheld = []
        for company in _made["companies"].values():
            for record in _records(company, "said"):
                said = record["said"]
                if said["state"] == "unheld":
                    unheld.append(record)
                elif said["state"] == "written":
                    self.assertEqual(
                        set(said), {"state", "runs", "terms_named"})
                    self.assertTrue(said["runs"])
                    # Analyze filled every place, so none is left to fill.
                    self.assertNotIn(
                        "place", [run["kind"] for run in said["runs"]])
                else:
                    self.assertEqual(said, {"state": "not_yet_written"})
        self.assertEqual(
            [record["condition"] for record in unheld], [_UNHELD])


class NamesTest(unittest.TestCase):

    def test_every_name_in_a_company_is_one_the_catalogue_holds(self):
        catalogue = _made["catalogue"]
        concepts = {entry["concept"] for entry in catalogue["concepts"]}
        periods = {entry["shape"] for entry in catalogue["shapes"]}
        metrics = {entry["name"]: entry for entry in catalogue["metrics"]}
        shaped = {
            entry["name"]: {shape["name"] for shape in entry["shapes"]}
            for entry in catalogue["reasons"] + catalogue["notes"]}
        plain = {
            entry["name"] for entry in
            catalogue["price_reasons"] + catalogue["unstated_currencies"]
            + catalogue["undrawn"]}
        rules = {entry["name"] for entry in catalogue["rules"]}
        conditions = {entry["name"] for entry in catalogue["conditions"]}
        seen = set()

        for place, company in _made["companies"].items():
            with self.subTest(place=place):
                for record in _records(company, "concept"):
                    self.assertIn(record["concept"], concepts)
                for record in _records(company, "metric"):
                    self.assertIn(record["metric"], metrics)
                for record in _records(company, "stated_at"):
                    self.assertIn(record["stated_at"], periods)
                for record in _records(company, "condition"):
                    self.assertIn(record["condition"], conditions | {_UNHELD})
                for record in _records(company, "sought_by"):
                    self.assertIn(record["sought_by"], rules)
                for record in _records(company, "shape"):
                    if "said" not in record:
                        self.assertIn(record["shape"], periods)
                for record in _records(company, "said"):
                    name = record.get(
                        "note", record.get("reason", record.get("state")))
                    seen.add((name, record.get("shape")))
                    if name in shaped:
                        self.assertEqual("shape" in record, bool(shaped[name]))
                        if shaped[name]:
                            self.assertIn(record["shape"], shaped[name])
                    else:
                        self.assertIn(name, plain)
                self.assertEqual(
                    [(series["metric"], series["stated_at"])
                     for series in company["series"]["metrics"]],
                    [(name, entry["stated_at"])
                     for name, entry in metrics.items()])
                for record in _records(company, "drawn"):
                    self.assertIn(
                        record["drawn"]["state"],
                        {_DRAWN, _COUNTED, _REFUSED}
                        | {entry["name"] for entry in catalogue["undrawn"]})

        # The corpus reaches every reason, every note and every shape of one,
        # every reason a series is not drawn, and every reason of the price
        # source but one of its list's.
        reached = {(name, shape) for name, shapes in shaped.items()
                   for shape in shapes or {None}}
        reached |= {(name, None) for name in plain - {"rows_disagree"}}
        self.assertEqual(seen, reached)


class YearsTest(unittest.TestCase):

    def test_the_years_stand_earliest_first_each_with_its_close(self):
        company = _company(_EVERY_STATE)
        kept = [row["period"]["start"] for row in company["history"]
                if row["period"]["shape"] == "duration"]

        # The history is kept in another order, and is handed over in it.
        self.assertEqual(kept, [
            "2024-01-01", "2021-01-01", "2025-01-01", "2025-01-01",
            "2023-01-01", "2022-01-01"])
        self.assertEqual(company["years"], [
            {"year": _duration(year), "closes_at": _instant(year)}
            for year in range(2021, 2026)])

    def test_a_year_is_named_where_its_closing_instant_is_not_held(self):
        company = _company(_EVERY_STATE)

        self.assertNotIn(
            _instant(2022), [row["period"] for row in company["history"]])
        self.assertIn(
            _instant(2022), [year["closes_at"] for year in company["years"]])

    def test_years_that_overlap_are_none_and_are_handed_over_as_periods(self):
        company = _company(_TWO_CURRENCIES)
        periods = [row["period"] for row in company["history"]]

        self.assertEqual(
            [year["year"] for year in company["years"]],
            [_duration(year) for year in (2022, 2023, 2024)])
        self.assertIn(_YEAR, periods)
        self.assertIn(
            {"shape": "duration", "start": "2025-04-01", "end": "2026-03-31"},
            periods)

    def test_a_quarter_is_handed_over_and_is_no_year(self):
        company = _company(_EVERY_STATE)
        quarter = {
            "shape": "duration", "start": "2025-01-01", "end": "2025-03-31"}

        self.assertEqual(
            _line(company, quarter, "revenue")["amount"]["written"], "500000")
        self.assertNotIn(
            quarter, [year["year"] for year in company["years"]])


class StatementTest(unittest.TestCase):

    def test_a_value_read_comes_with_all_it_was_read_from(self):
        line = _line(_company(_NOTED), _YEAR, "net_income")
        rule = {"registry": "1"}
        usd = {"state": "named", "name": "USD"}

        self.assertEqual(line, {
            "concept": "net_income",
            "state": "Value",
            "amount": {
                "written": "100",
                "grouped": {"state": "grouped", "characters": "100"},
            },
            "set_by": {
                "way": "read",
                "source_tags": [{
                    "taxonomy": "us-gaap", "tag": "InventedForTheStandIn",
                    "currency": usd}],
                "filing": "0009999999-26-000001",
                "rule": rule | {"id": "exact"},
                "kept_beside": [
                    {
                        "amount": {
                            "written": amount,
                            "grouped": {
                                "state": "grouped", "characters": amount},
                        },
                        "source_tags": [{
                            "taxonomy": "us-gaap", "tag": "InventedBesideIt",
                            "currency": usd}],
                        "rule": rule | {"id": "stand_in"},
                    }
                    for amount in ("-100", "250")],
            },
        })

    def test_an_amount_is_as_published_beside_its_whole_part_grouped(self):
        company = _company(_EVERY_STATE)

        self.assertEqual(
            _line(company, _duration(2023), "revenue")["amount"], {
                "written": "1750000.50",
                "grouped": {"state": "grouped", "characters": "1,750,000.50"},
            })
        # Characters that state no number are kept, and nothing is grouped.
        self.assertEqual(
            _line(company, _duration(2025), "interest_expense")["amount"],
            {"written": "1e3", "grouped": {"state": "none"}})

    def test_a_value_asserted_and_one_set_by_silence_say_their_way(self):
        company = _company(_EVERY_STATE)
        asserted = _line(
            company, _duration(2023), "diluted_shares_weighted_average")
        silent = _line(company, _duration(2023), "dividends_paid")

        self.assertEqual(asserted["state"], "Value")
        self.assertEqual(asserted["set_by"], {
            "way": "asserted",
            "filing": "0009999999-26-000001",
            "rule": {"registry": "1", "id": "asserted"},
        })
        self.assertEqual(silent["state"], "Value")
        self.assertEqual(
            silent["set_by"],
            {"way": "silence", "reading": "zero", "registry": "1"})

    def test_a_count_of_shares_has_no_currency_and_says_so(self):
        line = _line(_company(_EVERY_STATE), _duration(2021),
                     "diluted_shares_weighted_average")

        self.assertEqual(
            line["set_by"]["source_tags"][0]["currency"], {"state": "none"})

    def test_the_two_states_that_are_no_value_carry_what_they_carry(self):
        company = _company(_EVERY_STATE)

        self.assertEqual(
            _line(company, _duration(2023), "gross_profit"), {
                "concept": "gross_profit", "state": "NotApplicable",
                "kind": "bank", "applies_to": ["operating"]})
        self.assertEqual(
            _line(company, _duration(2023), "net_income"), {
                "concept": "net_income", "state": "Unknown",
                "attempted": [
                    {"filing": "0009999999-26-000001", "declined": [
                        {"candidate": "InventedAndDeclined",
                         "rule": "stand_in"}]},
                    {"filing": "0009999999-26-000002", "declined": []},
                ],
                "tie": {"state": "tied", "filings": [
                    "0009999999-26-000001", "0009999999-26-000002"]},
            })
        self.assertEqual(
            _line(company, _duration(2023), "total_assets")["tie"],
            {"state": "none"})


class MetricTest(unittest.TestCase):

    def test_a_figure_comes_as_written_beside_its_shorter_form(self):
        company = _company(_EVERY_STATE)
        five = _asked(_EVERY_STATE, digits=5)

        self.assertEqual(
            _outcome(company, _duration(2025), "return_on_assets"), {
                "metric": "return_on_assets", "state": "value",
                "figure": {
                    "written": "0.02123456", "shorter": "0.0212",
                    "states_another_number": True},
                "notes": []})
        self.assertEqual(
            _outcome(five, _duration(2025), "return_on_assets")["figure"],
            {"written": "0.02123456", "shorter": "0.021235",
             "states_another_number": True})

    def test_a_figure_with_a_note_comes_with_each_shape_of_it(self):
        found = _outcome(_company(_NOTED), _YEAR, "return_on_assets")

        self.assertEqual(_without_sentences(found["notes"]), [
            {"note": "stated_otherwise", "shape": shape,
             "concept": "net_income", "period": _YEAR}
            for shape in ("other_sign", "other_size")])
        for note in found["notes"]:
            self.assertIn(
                note["said"]["state"], ("written", "not_yet_written"))

    def test_an_absence_keeps_its_reasons_in_their_order(self):
        company = _company(_ABSENT_UNPRICED)
        found = _outcome(company, _YEAR, "return_on_assets")

        self.assertEqual(_without_sentences(found["reasons"]), [
            {"reason": "input_unknown", "concept": "net_income",
             "period": _YEAR},
            {"reason": "no_period", "computing_at": _YEAR,
             "sought_by": "opening_instant"},
        ])
        self.assertEqual(
            _without_sentences(
                _outcome(company, _YEAR, "price_to_sales")["reasons"]),
            [{"reason": "no_price", "shape": "not_asked"}])
        self.assertEqual(
            _outcome(company, _YEAR, "operating_margin")["reasons"],
            [{"reason": "declined", "condition": _UNHELD,
              "said": {"state": "unheld"}}])

    def test_a_reason_a_price_answered_gives_carries_what_it_names(self):
        company = _company(_ABSENT_PRICED)
        found = _outcome(company, _YEAR, "price_to_earnings_per_share")
        ends = {"period_end": "2025-12-31", "trading_date": "2026-12-01"}

        self.assertEqual(_without_sentences(found["reasons"]), [
            {"reason": "no_price", "shape": "answered_absent",
             "date_asked": "2025-01-31"},
            {"reason": "no_price", "shape": "date_not_asked",
             "date": "2025-12-31"},
            {"reason": "basis_unproven", "shape": "not_covered",
             "covered_range": {"from": "2026-12-01", "through": "2026-12-01"},
             **ends},
            {"reason": "basis_unproven", "shape": "split_within",
             "split": {
                 "date": "2026-03-02",
                 "factor": {
                     "written": "2",
                     "grouped": {"state": "grouped", "characters": "2"}}},
             **ends},
        ])


class PricesTest(unittest.TestCase):

    def test_a_company_never_priced_says_so(self):
        self.assertEqual(_company(1)["prices"], {"state": "not_asked"})

    def test_a_priced_company_comes_with_its_close(self):
        self.assertEqual(_company(_PRICED)["prices"], {
            "state": "asked",
            "ticker": "INV0017",
            "at_valuation_date": {
                "state": "price",
                "date_asked": "2026-12-01",
                "trading_date": "2026-12-01",
                "close": {
                    "written": "40017",
                    "grouped": {"state": "grouped", "characters": "40,017"}},
                "retrieved_from": "https://prices.example.invalid/",
            },
            "at_earlier_dates": [],
            "splits": {"state": "listed", "factors": []},
            "close_currency": {
                "state": "stated", "code": "USD",
                "retrieved_from": "https://prices.example.invalid/"},
        })

    def test_each_date_with_no_price_says_why(self):
        answers = _company(_ABSENT_PRICED)["prices"]["at_earlier_dates"]

        self.assertEqual({answer["state"] for answer in answers}, {"absence"})
        self.assertEqual(
            _without_sentences([answer["reason"] for answer in answers]), [
                {"reason": "no_key"},
                {"reason": "key_not_a_header_value"},
                {"reason": "allowance_spent",
                 "allowance": "an invented allowance"},
                {"reason": "refused", "status": 503},
                {"reason": "unreachable", "why": "invented: no host answers"},
                {"reason": "unreadable",
                 "why": "invented: no table in the answer"},
                {"reason": "no_close"},
                {"reason": "close_too_old", "last_traded": "2025-03-03"},
            ])

    def test_no_split_list_and_no_currency_each_say_why(self):
        prices = _company(_ABSENT_UNLISTED)["prices"]

        self.assertEqual(
            _without_sentences(prices["splits"]),
            {"state": "absence", "reason": {"reason": "no_key"}})
        self.assertEqual(
            _without_sentences(prices["close_currency"]),
            {"state": "unstated", "reason": {"reason": "no_row"}})


class SeriesTest(unittest.TestCase):

    def test_a_series_below_and_above_zero_stands_on_both_sides(self):
        drawn = _drawn(_company(_EVERY_STATE), "concepts", "net_income")

        self.assertEqual(set(drawn), _PLOT_NAMES)
        self.assertEqual(drawn["state"], _DRAWN)
        self.assertEqual(drawn["least"], {
            "written": "-250", "shown": "-250",
            "states_another_number": False})
        self.assertEqual(drawn["greatest"], {
            "written": "1000", "shown": "1,000",
            "states_another_number": False})
        self.assertEqual((drawn["line"], drawn["height"]), (25, 125))
        # One for each year in their order. The last, 3 beside 1,000, is not
        # zero, so analyze stands it one step from the line.
        self.assertEqual(_places(drawn), [-25, 10, "none", 100, 1])

    def test_a_metric_s_series_is_placed_with_its_ends_shortened(self):
        company = _company(_EVERY_STATE)
        drawn = _drawn(company, "metrics", "return_on_assets")

        self.assertEqual(drawn["least"]["shown"], "-0.0500")
        self.assertEqual(drawn["greatest"]["shown"], "0.100")
        self.assertEqual((drawn["line"], drawn["height"]), (50, 150))
        # The absent year has no place, and its reasons stand at its period.
        self.assertEqual(_places(drawn), [-50, 0, "none", 100, 21])
        self.assertEqual(
            _outcome(company, _duration(2023), "return_on_assets")["state"],
            "absent")

    def test_what_is_stated_at_an_instant_is_placed_at_each_year_s_close(self):
        company = _company(_EVERY_STATE)

        self.assertEqual(
            _places(_drawn(company, "metrics", "current_ratio")),
            [83, "not_held", 67, 50, 100])
        self.assertEqual(
            _places(_drawn(company, "concepts", "total_assets")),
            [56, "not_held", 78, 89, 100])

    def test_a_series_is_drawn_as_fine_as_it_is_asked(self):
        drawn = _drawn(
            _asked(_EVERY_STATE, steps=8), "concepts", "net_income")

        self.assertEqual((drawn["line"], drawn["height"]), (2, 10))
        self.assertEqual(_places(drawn), [-2, 1, "none", 8, 1])

    def test_a_series_in_two_currencies_has_no_place_and_says_why(self):
        company = _company(_TWO_CURRENCIES)
        [entry] = _made["catalogue"]["undrawn"]
        undrawn = {"state": entry["name"], "said": entry["said"]}

        self.assertEqual(entry["said"]["state"], "written")
        self.assertEqual(_drawn(company, "concepts", "revenue"), undrawn)
        # One amount read from tags of two currencies is enough.
        self.assertEqual(_drawn(company, "concepts", "total_assets"), undrawn)
        self.assertEqual(
            _places(_drawn(company, "concepts", "net_income")),
            [100, 100, 100])
        # The amounts are still handed over, each with its currency.
        self.assertEqual(
            [_line(company, _duration(year), "revenue")
             ["set_by"]["source_tags"][0]["currency"]["name"]
             for year in (2022, 2023, 2024)],
            ["CAD", "USD", "USD"])

    def test_a_year_of_zero_keeps_no_dividend_from_being_drawn(self):
        read, silent = "read", "silence"
        cad = {"state": "named", "name": "CAD"}
        for place, first, amounts, ways, codes, stood in (
                (_BEGAN_TO_PAY, 2020, ["0", "0", "0.20", "0.30", "0.50"],
                 [silent, silent, read, read, read], [_USD] * 3,
                 [0, 0, 8, 12, 20]),
                (_STOPPED_PAYING, 2020, ["0.50", "0.40", "0.10", "0", "0"],
                 [read, read, read, silent, silent], [_USD] * 3,
                 [20, 16, 4, 0, 0]),
                (_ZERO_IN_THE_OTHER, 2021, ["0", "0.25", "0.40", "0.50"],
                 [read] * 4, [cad] + [_USD] * 3, [0, 10, 16, 20])):
            with self.subTest(place=place):
                company = _asked(place, steps=20)
                years = [_duration(first + at) for at in range(len(amounts))]
                lines = [_line(company, year, "dividends_declared_per_share")
                         for year in years]

                self.assertEqual(
                    [year["year"] for year in company["years"]], years)
                self.assertEqual(
                    [line["amount"]["written"] for line in lines], amounts)
                # Which years no filing states is told beside the drawing.
                self.assertEqual(
                    [line["set_by"]["way"] for line in lines], ways)
                self.assertEqual(
                    [tag["currency"] for line in lines
                     for tag in line["set_by"].get("source_tags", [])], codes)

                drawn = _drawn(
                    company, "concepts", "dividends_declared_per_share")
                self.assertEqual(drawn, {
                    "state": _DRAWN,
                    "least": {"written": "0", "shown": "0",
                              "states_another_number": False},
                    "greatest": {"written": "0.50", "shown": "0.50",
                                 "states_another_number": False},
                    "line": 0,
                    "height": 20,
                    "currency": _USD,
                    "places": [{"state": "stands", "steps": steps,
                                "below": False} for steps in stood],
                })

                for series in company["series"]["concepts"]:
                    if series["concept"] != "dividends_declared_per_share":
                        self.assertEqual(
                            _places(series["drawn"]),
                            ["none" if series["stated_at"] == "duration"
                             else "not_held"] * len(years))
                self.assertEqual(company["results"], [])

    def test_a_series_placed_says_its_one_currency_or_that_it_has_none(self):
        company = _company(_EVERY_STATE)

        for name, currency in (
                ("net_income", _USD),
                ("total_assets", _USD),
                # One year read beside four that no filing states.
                ("dividends_declared_per_share", _USD),
                # Zeros alone, and a count.
                ("dividends_paid", _NO_CURRENCY),
                ("diluted_shares_weighted_average", _NO_CURRENCY)):
            with self.subTest(concept=name):
                self.assertEqual(
                    _drawn(company, "concepts", name)["currency"], currency)
        self.assertEqual(
            _drawn(company, "metrics", "return_on_assets")["currency"],
            _NO_CURRENCY)

    def test_an_amount_no_currency_is_stated_for_is_not_drawn(self):
        company = _company(_ABSENT_UNPRICED)
        [entry] = _made["catalogue"]["undrawn"]

        self.assertEqual(
            _line(company, _YEAR, "revenue")["set_by"]["way"], "asserted")
        self.assertEqual(
            _drawn(company, "concepts", "revenue"),
            {"state": entry["name"], "said": entry["said"]})

    def test_a_metric_that_counts_has_no_place_and_every_other_is_drawn(self):
        for place in (_EVERY_STATE, _LONG):
            company = _company(place)
            for entry in _made["catalogue"]["metrics"]:
                with self.subTest(place=place, metric=entry["name"]):
                    drawn = _drawn(company, "metrics", entry["name"])
                    if (place, entry["name"]) == (
                            _EVERY_STATE, "graham_earnings_buying_point"):
                        # Its history says of no year what was earned.
                        self.assertEqual(drawn, _undrawn())
                    elif entry["shortened"]:
                        self.assertEqual(set(drawn), _PLOT_NAMES)
                        self.assertEqual(drawn["state"], _DRAWN)
                        self.assertEqual(
                            len(drawn["places"]), len(company["years"]))
                    else:
                        self.assertEqual(drawn, {"state": _COUNTED})

    def test_the_figures_per_share_are_placed_with_their_currency(self):
        self.assertEqual(
            [entry["name"] for entry in _made["catalogue"]["metrics"]
             if entry["unit"] == "currency_per_share"],
            _PER_SHARE)
        company = _company(_LONG)
        for name in _PER_SHARE:
            with self.subTest(metric=name):
                drawn = _drawn(company, "metrics", name)

                self.assertEqual(drawn["state"], _DRAWN)
                self.assertEqual(drawn["currency"], _USD)
                self.assertEqual(
                    [place["state"] for place in drawn["places"]],
                    ["stands"] * 18)

    def test_the_figures_per_share_of_a_changed_currency_are_not_placed(self):
        company = _company(_CHANGED_CURRENCY)

        self.assertEqual(
            [year["year"] for year in company["years"]],
            [_duration(year) for year in range(2020, 2025)])
        for name in _PER_SHARE:
            with self.subTest(metric=name):
                self.assertEqual(
                    _drawn(company, "metrics", name), _undrawn())
                # The figures themselves are still handed over.
                self.assertEqual(
                    [metric["state"] for at in company["results"]
                     for metric in at["metrics"] if metric["metric"] == name],
                    ["value"] * 5)

    def test_each_figure_per_share_has_the_currency_of_its_own_year(self):
        # The two years in the other currency have no figure, so a code taken
        # from the year before its own would leave the line undrawn.
        company = _company(_VALUED_SINCE_IT_CHANGED)

        for name in _PER_SHARE:
            with self.subTest(metric=name):
                drawn = _drawn(company, "metrics", name)

                self.assertEqual(drawn["state"], _DRAWN)
                self.assertEqual(drawn["currency"], _USD)
                self.assertEqual(
                    _places(drawn), ["none", "none", 100, 100, 100])

    def test_characters_that_are_no_number_cost_their_series_alone(self):
        self.assertEqual(
            _drawn(_company(_EVERY_STATE), "concepts", "interest_expense"), {
                "state": "refused",
                "cause": "the characters of a figure are outside the reading "
                         "grammar"})


class LedgerTest(unittest.TestCase):

    def test_a_company_comes_with_its_latest_name_and_its_ticker(self):
        company = _company(_NOTED)

        self.assertEqual(
            company["name"], {"state": "held", "text": "Invented Filer 0002"})
        self.assertEqual(
            company["ticker"], {"state": "held", "text": "INV0002"})

    def test_a_company_the_journal_does_not_name_says_so(self):
        for name in ("name", "ticker"):
            self.assertEqual(
                _company(_NEVER_NAMED)[name], {"state": "not_held"})

    def test_a_journal_that_is_not_there_makes_none(self):
        nowhere = _made["folder"].filePath("no-journal-is-here")

        company = _asked(1, journal=nowhere)

        self.assertEqual(company["state"], "done")
        self.assertEqual(company["name"], {"state": "not_held"})
        self.assertFalse(QFileInfo.exists(nowhere))

    def test_the_premises_are_those_a_list_is_asked_under(self):
        held = _taken(vfi_boundary.premises_held(_made["store"]))["premises"]

        for company in _made["companies"].values():
            self.assertIn(company["premises"], held)


class RefusalTest(unittest.TestCase):

    def _refused(self, ended, cause):
        self.assertEqual(ended, {"state": "refused", "cause": cause})

    def test_a_cik_the_store_does_not_hold_is_named(self):
        self._refused(
            _asked(cik="9999990099"),
            'the store holds no company under the CIK "9999990099"')
        # It is asked as handed, and neither checked nor mended.
        self._refused(
            _asked(cik="19"),
            'the store holds no company under the CIK "19"')

    def test_a_count_of_steps_below_one_is_refused(self):
        nowhere = _made["folder"].filePath("no-store-is-here")

        for store in (None, nowhere):
            self._refused(
                _asked(store=store, steps=0), "the count of steps is below one")
        self.assertEqual(_asked(steps=1)["state"], "done")

    def test_a_count_of_digits_analyze_does_not_admit_is_refused(self):
        for digits in (0, 35):
            ended = _asked(digits=digits)

            self.assertEqual(set(ended), {"state", "cause"})
            self.assertEqual(ended["state"], "refused")
            self.assertIn(str(digits), ended["cause"])

    def test_a_store_that_is_not_there_is_refused_and_none_is_made(self):
        nowhere = _made["folder"].filePath("no-store-is-here")

        self._refused(_asked(store=nowhere), "no store is at the path")
        self.assertFalse(QFileInfo.exists(nowhere))

    def test_a_place_inside_the_repository_is_refused(self):
        inside = _REPOSITORY + "shell/tests/nothing-stands-here"

        for what in ("store", "journal"):
            with self.subTest(what=what):
                ended = _asked(**{what: inside})

                self.assertEqual(set(ended), {"state", "cause"})
                self.assertEqual(ended["state"], "refused")
                self.assertTrue(ended["cause"].startswith(
                    f"the {what} at {inside} is inside the repository at "))
                self.assertFalse(QFileInfo.exists(inside))

    def test_no_float_is_taken(self):
        for counts in ({"digits": 3.0}, {"steps": 100.0}):
            with self.assertRaises(TypeError):
                _asked(**counts)
