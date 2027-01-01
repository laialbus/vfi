"""One company's page, over invented companies and with no engine.

Every company, name, ticker, CIK, figure, amount and sentence below is
invented. The companies are records of the shape the engine hands over,
written here, so that a note, an absence, an amount no filing states, a second
amount beside the one used, a year of nothing or the longest form can stand in
one whatever the engine's own words are today. What asks for a company is a
stand-in that ends when a test says so.

Run by the tests' runner, this file opens nothing a person must watch. Started
by a person, from `shell/`, it opens the window over a list of the companies,
each of which opens its page when it is picked:

    .venv/bin/python -m tests.test_view_company
"""

import sys
import time
import unittest

from PySide6.QtCore import (
    QCoreApplication,
    QEvent,
    QObject,
    QPoint,
    QPointF,
    Qt,
    QTimer,
    qInstallMessageHandler,
)
from PySide6.QtGui import QGuiApplication, QMouseEvent, QWheelEvent
from PySide6.QtQml import QQmlExpression, qmlContext
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import view_company, view_list, window

_SETTLE_MS = 100
_LOOK_EVERY_MS = 10
_GIVE_UP_AFTER_MS = 10_000
# How long a company that is slow to read takes, where a person watches.
_SLOW_S = 4

# Qt sets a thing that is centred on a whole pixel.
_HALF_A_PIXEL = 0.5

_NOTICE = "Every company, name and figure here is invented."
_WRITTEN = "2001-12-01T09:00:00Z"

_NOT_WRITTEN = {"state": "not_yet_written"}
_HELD = Qt.MouseButton.LeftButton
_FREE = Qt.MouseButton.NoButton

_STATEMENTS, _TRENDS, _SCORES, _VALUATION, _DIVIDENDS = view_company.PARTS

# As long as the engine writes one: thirty-four digits before the point, and a
# fraction far below one, each below zero.
_LONGEST_FORMS = (
    "-1,234,567,890,123,456,789,012,345,678,901,234",
    "-0.0000000000000000000000000000000123",
)

# Stated at the end of a year, where every other is stated over one.
_AT_AN_INSTANT = (
    "debt_to_equity", "liabilities_to_assets", "current_ratio", "quick_ratio",
    "cash_ratio", "price_to_common_book",
    "graham_working_capital_buying_point",
    "price_to_graham_working_capital_buying_point",
)
_COUNTS = (
    "piotroski_f_roa", "piotroski_f_cfo", "piotroski_f_accrual",
    "piotroski_f_delta_roa", "piotroski_f_delta_margin",
    "piotroski_f_delta_turn", "piotroski_eq_offer",
    "piotroski_f_delta_lever", "piotroski_f_delta_liquid",
    "piotroski_f_score", "dividend_streak",
    "dividend_per_share_increase_years", "earnings_per_share_increase_years",
)
# A signal is there or not, and these count further.
_COUNTS_PAST_ONE = (
    "piotroski_f_score", "dividend_streak",
    "dividend_per_share_increase_years", "earnings_per_share_increase_years",
)
_PRICED = (
    "discounted_cash_flow_margin_of_safety",
    "dividend_discount_margin_of_safety", "price_to_earnings_per_share",
    "price_to_common_book", "price_to_sales", "price_to_free_cash_flow",
    "enterprise_value_to_ebit", "enterprise_value_to_ebitda",
    "price_to_graham_earnings_buying_point",
    "price_to_graham_working_capital_buying_point",
    "dividend_yield_per_share", "relative_dividend_yield_per_share",
    "altman_z_score",
)
_METRICS = [name for names in view_company.HEADINGS.values()
            for name in names]
# What stands at a period the page has no business reading a figure from.
_DECOY = "999,999"

_CONCEPTS = [name for names in view_company.STATEMENT_HEADINGS.values()
             for name in names]
# Stated at the end of a year, where every other line is stated over one.
_BALANCES = (
    "shares_outstanding",
    *view_company.STATEMENT_HEADINGS["Balance sheet"])
_PER_SHARE = ("earnings_per_share_diluted", "dividends_declared_per_share")
_SHARES = ("diluted_shares_weighted_average", "shares_outstanding")

# How far a colour as drawn may be from the one worked out, in each part, and
# how far past a round corner, in pixels, the drawing softens its edge.
_A_STEP_OF_COLOUR = 2
_PAST_A_CORNER = 2.5


def _written(*words):
    """A sentence, a None among its words being a place left unfilled."""
    return {"state": "written", "runs": [
        {"kind": "place", "place": "date"} if text is None
        else {"kind": "said", "words": text} for text in words]}


def _plain(name):
    return name.replace("_", " ").capitalize()


_NO_SUCH_LINE_SAYS = "Invented words: a company of this kind has no such line."
_UNSETTLED_SAYS = "Invented words: the tool looked and could not settle one."
_SILENCE_SAYS = "Invented words: no filing states this. It was taken as zero."
_ASSERTED_SAYS = "Invented words: a rule of the tool's own states this."
_READ_SAYS = "Invented words: read from a filing."
_VALUE_SAYS = "Invented words: there is an amount."


def _catalogue(written=True, metrics=None, concepts=None):
    """What a catalogue holds that the two views read, with every sentence
    written or with none."""
    def sentence(*words):
        return _written(*words) if written else _NOT_WRITTEN

    return {
        "metrics": [
            {"name": name, "plain_name": sentence(_plain(name)),
             "stated_at": ("instant" if name in _AT_AN_INSTANT
                           else "duration")}
            for name in metrics or _METRICS],
        "concepts": [
            {"concept": name, "plain_name": sentence(_plain(name))}
            for name in concepts or _CONCEPTS],
        "states": [{"name": name, "said": sentence(says)}
                   for name, says in (("Value", _VALUE_SAYS),
                                      ("NotApplicable", _NO_SUCH_LINE_SAYS),
                                      ("Unknown", _UNSETTLED_SAYS))],
        "ways": [{"name": name, "said": sentence(says)}
                 for name, says in (("read", _READ_SAYS),
                                    ("asserted", _ASSERTED_SAYS),
                                    ("silence", _SILENCE_SAYS))],
        "reasons": [], "notes": [],
        "ranking": {"score": {"plain_name": sentence("Score")}},
        "shown": {"rounded": sentence("Invented words on rounding.")},
    }


def _figure(shorter, rounded=False):
    return {"written": "invented", "shorter": shorter,
            "states_another_number": rounded}


def _value(shorter, rounded=False, notes=()):
    return {"state": "value", "figure": _figure(shorter, rounded),
            "notes": [{"note": "stated_otherwise", "shape": shape,
                       "said": said} for shape, said in notes]}


def _absent(*said):
    return {"state": "absent",
            "reasons": [{"reason": "invented", "said": one} for one in said]}


_NO_PRICE_SAYS = "Invented reason: no price was asked for."
_NO_PRICE = _absent(_written(_NO_PRICE_SAYS))
_LOSS_SAYS = "Invented note: the same filing also gives a loss."
_LARGER_SAYS = "Invented note: the same filing also gives a larger amount."
_NOTES = (("other_sign", _written(_LOSS_SAYS)),
          ("other_size", _written(_LARGER_SAYS)))


class _NotRead:
    """What the page must not look into: every way in fails."""

    def __getitem__(self, name):
        raise AssertionError(f"the page read {name} where it must not look")

    __iter__ = __getitem__


class _Only(dict):
    """A record of which the page may read some names, and fails at any
    other."""

    def __init__(self, may, **record):
        super().__init__(record)
        self._may = may

    def __getitem__(self, name):
        if name not in self._may:
            raise AssertionError(f"the page read {name}, which it may not")
        return super().__getitem__(name)

    def get(self, name, default=None):
        return self[name] if name in self else default

    def __iter__(self):
        raise AssertionError("the page went through what it may not")

    keys = values = items = __iter__


def _year(closes):
    return {
        "year": {"shape": "duration", "start": f"{closes}-01-01",
                 "end": f"{closes}-12-31"},
        "closes_at": {"shape": "instant", "at": f"{closes}-12-31"}}


def _form(at, number):
    """An invented figure, made of characters alone."""
    if _METRICS[at] in _COUNTS:
        counts = 10 if _METRICS[at] in _COUNTS_PAST_ONE else 2
        return _value(str((at + number) % counts))
    return _value(f"0.{150 + (at * 53) % 600 + number * 11}", at % 5 != 0)


def _published(grouped):
    """An amount by its grouped form, made of characters alone."""
    return {"written": grouped.replace(",", ""),
            "grouped": {"state": "grouped", "characters": grouped}}


def _code(code):
    return {"state": "none"} if code is None else {
        "state": "named", "name": code}


def _tags(codes):
    return [_Only(("currency",), taxonomy="invented", tag="invented",
                  currency=_code(code)) for code in codes]


def _read(grouped, beside=(), codes=("USD",)):
    """An amount read from a tag of each code, and each kept beside it: its
    characters, and its own codes where they are not a dollar's."""
    beside = [(kept, ("USD",)) if isinstance(kept, str) else kept
              for kept in beside]
    return {"state": "Value", "amount": _published(grouped), "set_by": {
        "way": "read", "source_tags": _tags(codes), "filing": "invented",
        "rule": _NotRead(), "kept_beside": [
            {"amount": _published(kept), "source_tags": _tags(its),
             "rule": _NotRead()} for kept, its in beside]}}


def _set_by(way, grouped):
    return {"state": "Value", "amount": _published(grouped),
            "set_by": {"way": way}}


_NO_SUCH_LINE = {"state": "NotApplicable", "kind": "invented",
                 "applies_to": _NotRead()}
_UNSETTLED = {"state": "Unknown", "attempted": _NotRead(),
              "tie": _NotRead()}


def _placed(code):
    """What a series the engine placed hands over, of which the page may read
    its state and its currency."""
    return _Only(("state", "currency"), state="placed", currency=_code(code),
                 least=_NotRead(), greatest=_NotRead(), line=0, height=1,
                 places=_NotRead())


_NOT_IN_ONE = _Only(("state",), state="in_more_than_one_currency",
                    said=_NotRead())
_NO_NUMBER = _Only(("state",), state="refused", cause="invented")


def _line(at, number, code="USD"):
    """An invented line of a statement."""
    if _CONCEPTS[at] in _PER_SHARE:
        return _read(f"{at % 4}.{10 + number}", codes=(code,))
    if _CONCEPTS[at] in _SHARES:
        code = None
    return _read(f"{11 + at},{100 + (at * 137 + number * 41) % 900},000",
                 codes=(code,))


# Of an amount at another period, the code is as wrong as the characters.
_OTHER_PERIOD = _read(_DECOY, codes=("XXX",))


def _history(years, instead):
    """The lines at each period of the years, each as given instead where one
    is. A period, by its year's number and its shape, given as None is not
    held at all."""
    rows = []
    for number, year in enumerate(years):
        for period in (year["closes_at"], year["year"]):
            lines = []
            for at, name in enumerate(_CONCEPTS):
                shape = "instant" if name in _BALANCES else "duration"
                line = (instead.get((name, number)) or _line(at, number)
                        if shape == period["shape"] else _OTHER_PERIOD)
                lines.append({"concept": name, **line})
            if (number, period["shape"]) not in instead:
                rows.append({"period": period, "concepts": lines})
        quarter = {**year["year"], "end": f"{year['year']['end'][:4]}-03-31"}
        rows.append({"period": quarter, "concepts": [
            {"concept": name, **_OTHER_PERIOD} for name in _CONCEPTS]})
    return rows


def _company(cik, closes, instead=None, priced=False, lines=None, drawn=None):
    """A company of the years that close as given, each metric at each year
    but where another outcome, or None for nothing held, is given instead, and
    each line of its statements but where another is given among `lines`. Each
    line of money is placed in dollars but where `drawn` has it otherwise."""
    instead = instead or {}
    drawn = {**{name: _placed(None) for name in _SHARES}, **(drawn or {})}
    years = [_year(year) for year in closes]
    results = []
    for number, year in enumerate(years):
        for period in (year["closes_at"], year["year"]):
            metrics = []
            for at, name in enumerate(_METRICS):
                shape = "instant" if name in _AT_AN_INSTANT else "duration"
                if shape != period["shape"]:
                    outcome = _value(_DECOY)
                else:
                    outcome = _form(at, number)
                    if name in _PRICED and not priced:
                        outcome = _NO_PRICE
                    outcome = instead.get((name, number), outcome)
                if outcome is not None:
                    metrics.append({"metric": name, **outcome})
            results.append({"period": period, "metrics": metrics})
        quarter = {**year["year"], "end": f"{closes[number]}-03-31"}
        results.append({"period": quarter, "metrics": [
            {"metric": name, **_value(_DECOY)} for name in _METRICS]})
    return {"state": "done", "cik": cik, "name": {"state": "not_held"},
            "ticker": {"state": "not_held"}, "written": _WRITTEN,
            "digits": 3, "steps": 1, "years": years, "results": results,
            "series": {"metrics": _NotRead(), "concepts": [
                {"concept": name, "drawn": drawn.get(name) or _placed("USD"),
                 "stated_at": ("instant" if name in _BALANCES
                               else "duration")} for name in _CONCEPTS]},
            "history": _history(years, lines or {}),
            "prices": _NotRead(), "premises": _NotRead()}


_EIGHTEEN = [str(year) for year in range(1984, 2002)]
_FIVE = _EIGHTEEN[-5:]
_LAST = len(_EIGHTEEN) - 1

# In the company of eighteen years: a figure noted in each shape, one absent
# for two reasons, one whose reason is not written, and a year of nothing.
_INSTEAD = {
    ("net_margin", _LAST): _value("0.0841", True, _NOTES),
    ("return_on_equity", _LAST - 1): _value("-0.0310", False, _NOTES[:1]),
    ("interest_coverage", _LAST): _absent(
        _written("Invented reason: the filing gives no interest."),
        _written("Invented reason: nor does the year before.")),
    ("operating_margin", _LAST - 2): _absent(_NOT_WRITTEN),
    ("piotroski_f_score", _LAST): _absent(
        _written("Invented reason: ", None, " is missing.")),
    ("dividend_growth_rate", _LAST): _absent(
        _written("Invented reason: no dividend was paid.")),
    **{(name, _LAST - 1): None for name in (
        "gross_margin", "current_ratio", "altman_z_score",
        "dividend_payout_on_earnings")},
}
_LONG_FORMS_INSTEAD = {
    ("gross_margin", 0): _value(_LONGEST_FORMS[0], True, _NOTES),
    ("current_ratio", 2): _value(_LONGEST_FORMS[1], True, _NOTES),
    ("dividend_streak", 1): _value(_LONGEST_FORMS[0]),
    ("piotroski_f_score", 1): _value(_LONGEST_FORMS[1]),
    ("price_to_sales", 4): _value(_LONGEST_FORMS[0], True),
}

# In its statements: an amount beside the one used, and two; a line this kind
# of company has not, and one that could not be settled; a zero that was read,
# one taken from silence, and an amount a rule states; and a year whose end is
# not held.
_LINES = {
    ("net_income", _LAST): _read("41,250,000", ["-39,875,000"]),
    ("revenue", _LAST - 1): _read("512,000,000", ["498,000,000", "0"]),
    **{("current_assets", number): _NO_SUCH_LINE
       for number in range(_LAST + 1)},
    ("interest_expense", _LAST): _UNSETTLED,
    ("interest_expense", 0): _UNSETTLED,
    ("inventory", _LAST): _read("0"),
    ("preferred_equity", _LAST): _set_by("silence", "0"),
    ("dividends_paid", _LAST): _set_by("silence", "0"),
    ("long_term_debt", _LAST): _set_by("asserted", "7,300,000"),
    ("operating_income", _LAST): _read("-2,480,000"),
    (_LAST - 2, "instant"): None,
}
_AS_WRITTEN = "4125 and no number"
_LONG_LINES = {
    ("revenue", 0): _read(_LONGEST_FORMS[0]),
    ("net_income", 4): _read("1", [_LONGEST_FORMS[0], _LONGEST_FORMS[1]]),
    ("total_assets", 2): _read(_LONGEST_FORMS[1]),
    ("total_liabilities", 3): _set_by("silence", _LONGEST_FORMS[0]),
    ("dividends_paid", 4): {**_read("1"), "amount": {
        "written": _AS_WRITTEN, "grouped": {"state": "none"}}},
}

# In its statements each amount of money is in one currency for two years and
# in another for three. But for these: a zero read in the first, and one no
# filing states, before amounts in the second; zeros alone; an amount read in
# both at once; and two amounts beside one, in the first and in the second.
_CHANGED_LINES = {
    **{(name, number): _line(at, number, "CAD" if number < 2 else "USD")
       for at, name in enumerate(_CONCEPTS) for number in range(5)},
    **{("preferred_dividends", number): _read("0", codes=("CAD",))
       for number in range(2)},
    **{("dividends_declared_per_share", number): _set_by("silence", "0")
       for number in range(2)},
    **{("preferred_equity", number): _read(
        "0", codes=("CAD" if number < 2 else "USD",)) for number in range(4)},
    ("preferred_equity", 4): _set_by("silence", "0"),
    ("inventory", 1): _read("22,900,000", codes=("CAD", "USD", "CAD")),
    ("net_income", 4): _read(
        "41,250,000", [("55,000,000", ("CAD",)), "-39,875,000"]),
}
_CHANGED_DRAWN = {
    **{name: _NOT_IN_ONE for name in _CONCEPTS if name not in _SHARES},
    "preferred_dividends": _placed("USD"),
    "dividends_declared_per_share": _placed("USD"),
    "preferred_equity": _placed(None),
}
# In its statements, all in dollars: an amount whose tag carries no code, one
# of two tags where one carries none, one a rule states, and amounts beside
# one used that are in another code or in none. Beside a count of shares
# nothing is said, nor where the engine could place no line of them.
_UNHELD_LINES = {
    ("short_term_debt", 4): _read("6,100,000", codes=(None,)),
    ("cash_and_equivalents", 4): _read("9,400,000", codes=("USD", None)),
    ("long_term_debt", 4): _set_by("asserted", "7,300,000"),
    ("revenue", 4): _read("512,000,000", [("498,000,000", ("CAD",))]),
    ("net_income", 4): _read("41,250,000", [("40,000,000", (None,)), "0"]),
    ("income_tax_expense", 4): _read(
        "3,000,000", [("3,100,000", ("CAD",))], codes=("CAD", "USD")),
    **{("preferred_equity", number): _read("0") for number in range(4)},
    ("preferred_equity", 4): _read("0", [("5,000", ("USD",))]),
    ("diluted_shares_weighted_average", 4): _read(
        "20,000,000", [("21,000,000", (None,))], codes=(None,)),
}
_UNHELD_DRAWN = {
    "short_term_debt": _NOT_IN_ONE, "cash_and_equivalents": _NOT_IN_ONE,
    "long_term_debt": _NOT_IN_ONE, "income_tax_expense": _NOT_IN_ONE,
    "preferred_equity": _placed(None), "shares_outstanding": _NO_NUMBER,
}

_CAUSE = "invented: the store holds no company under this CIK"
_PANIC = "invented words of a stop"

_LONG = "9000000018"
_PRICE = "9000000005"
_ONE = "9000000001"
_NAMELESS = "9000000004"
_WIDE = "9000000034"
_CHANGED = "9000000124"
_UNHELD = "9000000125"
_SLOW = "9000000060"
_FAILING = "9000000500"
_NO_YEARS = "9000000000"
_GONE = "9000000404"

# Each invented company: its name, its ticker, and what its reading ends as.
_COMPANIES = {
    _LONG: ("Invented Eighteen Years Ltd", "INV-18",
            _company(_LONG, _EIGHTEEN, _INSTEAD, lines=_LINES,
                     drawn={"long_term_debt": _NOT_IN_ONE})),
    _PRICE: ("Invented Five Years With a Price Ltd", "INV-5",
             _company(_PRICE, _FIVE, priced=True)),
    _ONE: ("Invented One Year Ltd", "INV-1", _company(_ONE, _FIVE[-1:])),
    _NAMELESS: (None, None, _company(_NAMELESS, _FIVE[:4])),
    _WIDE: ("Invented Very Long Figures Ltd", "INV-34",
            _company(_WIDE, _FIVE, _LONG_FORMS_INSTEAD, priced=True,
                     lines=_LONG_LINES, drawn={
                         "total_liabilities": _NOT_IN_ONE,
                         "dividends_paid": _NO_NUMBER})),
    _CHANGED: ("Invented Changed Its Currency Ltd", "INV-CAD",
               _company(_CHANGED, _FIVE, lines=_CHANGED_LINES,
                        drawn=_CHANGED_DRAWN)),
    _UNHELD: ("Invented Currency Not Held Ltd", "INV-NONE",
              _company(_UNHELD, _FIVE, lines=_UNHELD_LINES,
                       drawn=_UNHELD_DRAWN)),
    _SLOW: ("Invented Slow To Read Ltd", "INV-60", _company(_SLOW, _FIVE)),
    _FAILING: ("Invented Failing Ltd", "INV-500",
               {"state": "failed", "words": _PANIC}),
    _NO_YEARS: ("Invented No Year Ltd", "INV-0", _company(_NO_YEARS, [])),
    _GONE: ("Invented Refused Ltd", "INV-404",
            {"state": "refused", "cause": _CAUSE}),
}


# What each line of the statements is to say of its currency, written out:
# once for the line, at each year, and beside each amount kept, by its year.
_NONE_HELD = "No currency is held."
_BY_YEAR = ["in CAD", "in CAD", "in USD", "in USD", "in USD"]
_IN_DOLLARS = ("in USD", [""] * 5, {})
_NOTHING_SAID = ("", [""] * 5, {})
_SAID = {
    _CHANGED: {
        **{name: ("", _BY_YEAR, {}) for name in _CONCEPTS},
        **dict.fromkeys(_SHARES, _NOTHING_SAID),
        "preferred_dividends": (
            "in USD", ["in CAD", "in CAD", "", "", ""], {}),
        "dividends_declared_per_share": (
            "in USD", [_NONE_HELD, _NONE_HELD, "", "", ""], {}),
        "preferred_equity": _NOTHING_SAID,
        "inventory": ("", ["in CAD", "in CAD and USD", *_BY_YEAR[2:]], {}),
        "net_income": ("", _BY_YEAR, {4: ["in CAD", ""]}),
    },
    _UNHELD: {
        **{name: _IN_DOLLARS for name in _CONCEPTS},
        "short_term_debt": ("", ["in USD"] * 4 + [_NONE_HELD], {}),
        "cash_and_equivalents": ("", ["in USD"] * 4 + [
            "in USD, and for a part no currency is held"], {}),
        "long_term_debt": ("", ["in USD"] * 4 + [_NONE_HELD], {}),
        "revenue": ("in USD", [""] * 5, {4: ["in CAD"]}),
        "net_income": ("in USD", [""] * 5, {4: [_NONE_HELD, ""]}),
        "income_tax_expense": (
            "", ["in USD"] * 4 + ["in CAD and USD"], {4: ["in CAD"]}),
        "preferred_equity": ("", [""] * 5, {4: ["in USD"]}),
        "diluted_shares_weighted_average": ("", [""] * 5, {4: [""]}),
        "shares_outstanding": _NOTHING_SAID,
    },
    _PRICE: {**{name: _IN_DOLLARS for name in _CONCEPTS},
             **dict.fromkeys(_SHARES, _NOTHING_SAID)},
}


def _filer(cik):
    name, ticker, _ = _COMPANIES[cik]
    return {"cik": cik, **{
        what: {"state": "held", "text": text} if text
        else {"state": "not_held"}
        for what, text in (("name", name), ("ticker", ticker))}}


def _listed():
    """A list of the companies: most ranked, one listed apart with no year
    read, and one screened out."""
    ranked = [cik for cik in _COMPANIES if cik not in (_NO_YEARS, _GONE)]
    read = _year("2001")["year"]
    return {
        "state": "done", "digits": 3,
        "order": {"kind": "scored", "companies": [
            {"place": at + 1, "company": {**_filer(cik), "year": read},
             "score": _figure(f"0.{900 - at * 70}", True),
             "criteria": [{
                 "metric": "return_on_assets", "notes": [],
                 "figure": _figure(f"0.0{800 - at * 31}", True)}]}
            for at, cik in enumerate(ranked)]},
        "apart": [{**_filer(_NO_YEARS), "read": {"state": "not_read"},
                   "reasons": [{"kind": "no_year", "said": _written(
                       "Invented reason: no full year is held.")}]}],
        "screened_out": [{
            "company": {**_filer(_GONE), "year": read},
            "failed": {"kind": "within", "metric": "return_on_assets",
                       "lower": {"figure": "0", "inclusive": True}}}],
        "made": {"scored": len(ranked), "request": {"ranking": {
            "criteria": [{"metric": "return_on_assets", "better": "higher",
                          "weight": "1"}]}}}}


class _Job:
    """A stand-in for a job of the engine's: it ends when a test says."""

    def __init__(self):
        self.ended = None
        self.taken = 0

    def is_finished(self):
        return self.ended is not None

    def take(self):
        if self.ended is None:
            raise RuntimeError("the job is still running")
        self.taken += 1
        return self.ended


class _Engine:
    """Keeps each CIK it is asked for, and the job of it."""

    def __init__(self):
        self.asked = []
        self.jobs = []

    def ask(self, cik):
        self.asked.append(cik)
        self.jobs.append(_Job())
        return self.jobs[-1]


class _Clocked:
    """A job that ends by the clock, for a person to watch."""

    def __init__(self, cik):
        self._ended = _COMPANIES[cik][-1]
        self._ends = time.monotonic() + (_SLOW_S if cik == _SLOW else 0)

    def is_finished(self):
        return time.monotonic() >= self._ends

    def take(self):
        return self._ended


def _under(item):
    yield item
    for child in item.childItems():
        yield from _under(child)


def _named(item, name):
    """Each thing in sight under an item that has the name."""
    return [found for found in _under(item)
            if found.objectName() == name and found.isVisible()]


def _texts(item):
    return [found for found in _under(item)
            if found.inherits("QQuickText") and found.isVisible()]


def _says(item, name):
    return [found.property("text") for found in _named(item, name)]


def _asked(item, question):
    answer, undefined = QQmlExpression(
        qmlContext(item), item, question).evaluate()
    return None if undefined else answer


def _pointer(view, kind, at, held):
    button = _FREE if kind == QEvent.Type.MouseMove else _HELD
    QCoreApplication.sendEvent(view, QMouseEvent(
        kind, at, QPointF(view.mapToGlobal(at.toPoint())), button, held,
        Qt.KeyboardModifier.NoModifier))


def _rest(view, at):
    """Moves a pointer to rest in the middle of an item, or at a point."""
    if isinstance(at, QQuickItem):
        at = at.mapToScene(at.boundingRect().center())
    QCoreApplication.sendEvent(view, QMouseEvent(
        QEvent.Type.MouseMove, at, QPointF(view.mapToGlobal(at.toPoint())),
        Qt.MouseButton.NoButton, Qt.MouseButton.NoButton,
        Qt.KeyboardModifier.NoModifier))


def _leave(view):
    """Moves the pointer to a corner where nothing stands."""
    _rest(view, QPointF(1, 1))


def _shapes(item):
    """Each filled or outlined shape in sight under an item."""
    return [found for found in _under(item)
            if found.inherits("QQuickRectangle") and found.isVisible()
            and found.opacity() > 0]


def _nearer(colour, one, other):
    """Whether a colour is nearer to one colour than to another."""
    def off(to):
        return sum(abs(part - its) for part, its in zip(
            colour.getRgb(), to.getRgb()))
    return off(one) < off(other)


def _signs(item):
    """Where each sign of a resting pointer in sight under an item stands."""
    return [found.mapRectToScene(found.boundingRect())
            for found in _under(item)
            if found.objectName() == "answer" and found.isVisible()
            and found.childItems()]


def _press(view, item):
    """Presses and lets go in the middle of an item, as a pointer does."""
    at = item.mapToScene(item.boundingRect().center())
    _pointer(view, QEvent.Type.MouseButtonPress, at, _HELD)
    _pointer(view, QEvent.Type.MouseButtonRelease, at, _FREE)


def _handed(company, name, year):
    """The outcome a record holds of a metric at a year, found by the test's
    own way, or None where nothing is held."""
    period = (_year(year)["closes_at"] if name in _AT_AN_INSTANT
              else _year(year)["year"])
    (at,) = [at for at in company["results"] if at["period"] == period]
    return {metric["metric"]: metric for metric in at["metrics"]}.get(name)


def _line_handed(company, name, year):
    """The line a record holds of a concept at a year, or None where nothing
    is held, found by the test's own way."""
    period = _year(year)["closes_at" if name in _BALANCES else "year"]
    for row in company["history"]:
        if row["period"] == period:
            return {line["concept"]: line for line in row["concepts"]}[name]
    return None


def _expected(line):
    """What the page is to show of a line at one year: its amount, the words
    of its absence, the words of how it was set, and each amount kept beside
    it."""
    if line is None:
        return [], [view_company.NOT_HELD], [], []
    if line["state"] != "Value":
        return [], [{"NotApplicable": _NO_SUCH_LINE_SAYS,
                     "Unknown": _UNSETTLED_SAYS}[line["state"]]], [], []
    amounts = [amount["grouped"].get("characters", amount["written"])
               for amount in (line["amount"], *(
                   kept["amount"]
                   for kept in line["set_by"].get("kept_beside", [])))]
    says = {"read": [], "asserted": [_ASSERTED_SAYS],
            "silence": [_SILENCE_SAYS]}[line["set_by"]["way"]]
    return amounts[:1], [], says, amounts[1:]


class HeadingsTest(unittest.TestCase):

    def test_the_statements_hold_each_line_once_under_four_headings(self):
        self.assertEqual(
            {heading: len(names) for heading, names
             in view_company.STATEMENT_HEADINGS.items()},
            {"Income statement": 9, "Shares and amounts per share": 4,
             "Balance sheet": 12, "Cash flow": 3})
        self.assertEqual(len(set(_CONCEPTS)), 28)

    def test_the_five_parts_hold_each_figure_once(self):
        self.assertEqual(view_company.PARTS, (
            "Statements", "Trends", "Scores", "Valuation",
            "Dividend safety"))
        self.assertEqual(
            [len(names) for names in view_company.HEADINGS.values()],
            [15, 15, 14, 13])
        self.assertEqual(len(set(_METRICS)), 57)


class ModelTest(unittest.TestCase):
    """What the model makes, held whole and with nothing drawn."""

    maxDiff = None

    def open(self, cik=_LONG, company=None, part=_TRENDS, **catalogue):
        engine = _Engine()
        view = view_company.View(
            catalogue=_catalogue(**catalogue), ask=engine.ask)
        view.pick({"company": _filer(cik)})
        engine.jobs[0].ended = company or _COMPANIES[cik][-1]
        view.poll()
        view.turnTo(part)
        return view

    def test_every_line_is_the_one_handed_in_the_order_handed(self):
        # Neither the table's order nor any order a view would make.
        concepts = _CONCEPTS[::-1]
        for cik, closes in ((_LONG, _EIGHTEEN), (_WIDE, _FIVE)):
            company = _COMPANIES[cik][-1]
            backwards = {**company, "years": company["years"][::-1]}
            for handed, years in ((company, closes),
                                  (backwards, closes[::-1])):
                view = self.open(
                    company=handed, part=_STATEMENTS, concepts=concepts)
                stand = [
                    (heading if name == names[-1] else "", name)
                    for heading, names
                    in view_company.STATEMENT_HEADINGS.items()
                    for name in concepts if name in names]
                self.assertEqual(
                    [(row["heading"], row["name"]) for row in view.rows],
                    [(heading, _plain(name)) for heading, name in stand])
                for row, (_, name) in zip(view.rows, stand):
                    for cell, year in zip(row["cells"], years, strict=True):
                        amount, because, way, beside = _expected(
                            _line_handed(handed, name, year))
                        self.assertIs(cell["absent"], not amount)
                        self.assertEqual(
                            [cell["text"]] if amount else [], amount)
                        self.assertEqual(cell["words"], because or way)
                        self.assertEqual(
                            [kept["text"] for kept in cell["beside"]], beside)
                        self.assertEqual(cell["notes"], [])
                        if amount:
                            self.assertIs(cell["rounded"], False)
                            self.assertNotEqual(cell["text"], _DECOY)

    def line(self, view, name, year):
        (row,) = [row for row in view.rows if row["name"] == _plain(name)]
        return row["cells"][year]

    def test_each_line_and_amount_says_its_currency(self):
        for cik, said in _SAID.items():
            view = self.open(cik, part=_STATEMENTS)
            for row, name in zip(view.rows, _CONCEPTS, strict=True):
                with self.subTest(cik=cik, name=name):
                    line, years, beside = said[name]
                    self.assertEqual(row["currency"], line)
                    self.assertEqual(
                        [cell["currency"] for cell in row["cells"]], years)
                    self.assertEqual(
                        {number: [kept["currency"] for kept in cell["beside"]]
                         for number, cell in enumerate(row["cells"])
                         if cell["beside"]}, beside)

    def test_a_code_is_shown_in_the_characters_handed(self):
        for code in ("usd", " U.S.D ", "$", "X1Y"):
            with self.subTest(code=code):
                view = self.open(part=_STATEMENTS, company=_company(
                    _ONE, ["2001"],
                    lines={("revenue", 0): _read("1", codes=(code,)),
                           ("inventory", 0): _read("0", codes=(code,))},
                    drawn={"revenue": _placed(code)}))
                self.assertEqual(view.rows[0]["currency"], f"in {code}")
                self.assertEqual(self.line(view, "revenue", 0)["currency"], "")
                self.assertEqual(
                    self.line(view, "inventory", 0)["currency"], f"in {code}")

    def test_a_zero_read_and_a_zero_from_silence_are_told_apart(self):
        view = self.open(part=_STATEMENTS)
        read = self.line(view, "inventory", _LAST)
        silent = self.line(view, "preferred_equity", _LAST)

        self.assertEqual((read["text"], silent["text"]), ("0", "0"))
        self.assertEqual(read["words"], [])
        self.assertEqual(silent["words"], [_SILENCE_SAYS])

    def test_an_amount_with_no_grouped_form_is_shown_as_written(self):
        view = self.open(_WIDE, part=_STATEMENTS)
        self.assertEqual(
            self.line(view, "dividends_paid", 4)["text"], _AS_WRITTEN)

    def test_a_line_s_words_not_written_are_said_in_the_view_s_own(self):
        view = self.open(part=_STATEMENTS, written=False)

        self.assertEqual(
            view.rows[0]["name"],
            view_list.NAME_NOT_WRITTEN.format(name="revenue"))
        for name, says in (
                ("current_assets", view_company.STATE_NOT_WRITTEN),
                ("interest_expense", view_company.STATE_NOT_WRITTEN),
                ("preferred_equity", view_company.WAY_NOT_WRITTEN),
                ("long_term_debt", view_company.WAY_NOT_WRITTEN)):
            at = _CONCEPTS.index(name)
            self.assertEqual(view.rows[at]["cells"][_LAST]["words"], [says])
        self.assertEqual(
            view.rows[_CONCEPTS.index("inventory")]["cells"][_LAST]["words"],
            [])

    def test_the_page_begins_on_the_statements(self):
        self.assertEqual(view_company.View().part, _STATEMENTS)
        self.assertEqual(view_company.PARTS[0], _STATEMENTS)

    def test_every_figure_is_the_one_handed_in_the_order_handed(self):
        # Neither the table's order nor any order a view would make.
        metrics = _METRICS[::-1]
        company = _COMPANIES[_LONG][-1]
        backwards = {**company, "years": company["years"][::-1]}
        for handed, years in ((company, _EIGHTEEN),
                              (backwards, _EIGHTEEN[::-1])):
            view = self.open(company=handed, metrics=metrics)
            self.assertEqual(view.years, [f"{year}-12-31" for year in years])
            for part, names in view_company.HEADINGS.items():
                view.turnTo(part)
                stand = [name for name in metrics if name in names]
                self.assertEqual(
                    [row["name"] for row in view.rows],
                    [_plain(name) for name in stand])
                for row, name in zip(view.rows, stand):
                    for cell, year in zip(row["cells"], years, strict=True):
                        held = _handed(handed, name, year)
                        self.assertEqual(
                            cell["absent"],
                            held is None or held["state"] != "value")
                        if not cell["absent"]:
                            self.assertEqual(
                                (cell["text"], cell["rounded"]),
                                (held["figure"]["shorter"],
                                 held["figure"]["states_another_number"]))
                            self.assertIs(type(cell["text"]), str)
                            self.assertNotEqual(cell["text"], _DECOY)

    def test_an_absence_is_each_reason_s_sentence_and_no_other(self):
        view = self.open()
        rows = {row["name"]: row["cells"] for row in view.rows}

        self.assertEqual(rows["Interest coverage"][_LAST]["words"], [
            "Invented reason: the filing gives no interest.",
            "Invented reason: nor does the year before."])
        self.assertEqual(
            rows["Operating margin"][_LAST - 2]["words"],
            [view_list.REASON_NOT_WRITTEN])
        for name in ("Gross margin", "Current ratio"):
            self.assertEqual(
                rows[name][_LAST - 1]["words"], [view_company.NOT_HELD])
        view.turnTo(_SCORES)
        # A sentence with a place left in it is not shown with a hole.
        self.assertEqual(
            view.rows[9]["cells"][_LAST]["words"],
            [view_list.REASON_NOT_WRITTEN])
        self.assertNotEqual(
            view_company.NOT_HELD, view_list.REASON_NOT_WRITTEN)

    def test_a_sentence_not_written_is_said_in_the_view_s_own_words(self):
        company = _company(_ONE, ["2001"], {
            ("net_margin", 0): _value(
                "1", notes=[("other_sign", _NOT_WRITTEN)]),
            ("gross_margin", 0): _absent(
                _NOT_WRITTEN, {"state": "unheld"})})
        view = self.open(company=company, written=False)

        self.assertEqual(
            view.rows[0]["name"],
            view_list.NAME_NOT_WRITTEN.format(name="gross_margin"))
        self.assertEqual(
            view.rows[0]["cells"][0]["words"],
            [view_list.REASON_NOT_WRITTEN] * 2)
        (note,) = view.rows[2]["cells"][0]["notes"]
        self.assertEqual(note["says"], view_list.NOTE_NOT_WRITTEN)
        self.assertIn("3 digits", view.digits)

    def test_with_no_price_asked_each_figure_that_reads_one_says_why(self):
        reads = {_plain(name) for name in _PRICED}
        for cik, priced in ((_ONE, False), (_PRICE, True)):
            view = self.open(cik)
            view.turnTo(_VALUATION)
            for row in view.rows:
                for cell in row["cells"]:
                    self.assertIs(
                        cell["absent"], row["name"] in reads and not priced)
                    if cell["absent"]:
                        self.assertEqual(cell["words"], [_NO_PRICE_SAYS])

    def test_the_company_shown_is_the_last_picked_whichever_lands_first(self):
        for order in ((0, 1), (1, 0)):
            engine = _Engine()
            view = view_company.View(catalogue=_catalogue(), ask=engine.ask)
            for cik in (_LONG, _PRICE):
                view.pick({"company": _filer(cik)})
            for at in order:
                engine.jobs[at].ended = _COMPANIES[engine.asked[at]][-1]
                view.poll()
            self.assertEqual(engine.asked, [_LONG, _PRICE])
            self.assertEqual([job.taken for job in engine.jobs], [0, 1])
            self.assertEqual(view.title, _COMPANIES[_PRICE][0])
            self.assertEqual(
                view.years, [f"{year}-12-31" for year in _FIVE])

    def test_dividend_safety_is_its_measures_and_no_verdict(self):
        view = self.open(_PRICE)
        view.turnTo(_DIVIDENDS)
        self.assertEqual(len(view.rows), 13)
        self.assertEqual(view.says, "")
        for row in view.rows:
            self.assertEqual(set(row), {"name", "cells"})


class _PageTest(unittest.TestCase):
    """What each test of the page drawn is made with."""

    MODE = Qt.ColorScheme.Light
    # How many times the height it opens at the window has. It is set before
    # the window is shown, and the page takes its height from the window's, so
    # no later word of the window's size changes what a test stands on.
    WINDOWS_TALL = 1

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

    @classmethod
    def tearDownClass(cls):
        qInstallMessageHandler(None)

    def setUp(self):
        self.messages.clear()
        self.engine = _Engine()
        self.ranked = view_list.View(catalogue=_catalogue())
        self.model = view_company.View(
            catalogue=_catalogue(), ask=self.engine.ask, notice=_NOTICE)
        self.view = window.load(self.ranked, self.model)
        errors = [error.toString() for error in self.view.errors()]
        self.assertEqual(errors, [], "\n".join(errors))
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        self.look = self.view.rootObject().findChild(QObject, "look")
        self.assertTrue(self.look.setProperty("mode", self.MODE.value))
        self.view.resize(
            self.view.width(), self.WINDOWS_TALL * self.view.height())
        self.ranked.show(_listed())
        self.page = self.found("viewCompany")
        self.table = self.found("table")
        self.view.show()
        self.settle()

    def settle(self):
        """Turns the event loop, then draws: a view lays out as it draws."""
        ends = QTimer()
        ends.setSingleShot(True)
        ends.setInterval(_SETTLE_MS)
        ends.timeout.connect(self.app.quit)
        ends.start()
        self.app.exec()
        ends.stop()
        self.assertFalse(self.view.grabWindow().isNull())

    def turn_until(self, holds, what):
        looks = QTimer()
        looks.setInterval(_LOOK_EVERY_MS)
        looks.timeout.connect(lambda: holds() and self.app.quit())
        gives_up = QTimer()
        gives_up.setSingleShot(True)
        gives_up.setInterval(_GIVE_UP_AFTER_MS)
        gives_up.timeout.connect(self.app.quit)
        looks.start()
        gives_up.start()
        self.app.exec()
        looks.stop()
        gives_up.stop()
        self.assertTrue(holds(), what)
        self.assertFalse(self.view.grabWindow().isNull())

    def found(self, name):
        item = self.view.rootObject().findChild(QQuickItem, name)
        self.assertIsNotNone(item, name)
        return item

    def said_by_the_qml(self):
        return [text for category, text in self.messages
                if not category.startswith("qt.")]

    def turn_to(self, shown, gone):
        self.turn_until(
            lambda: (self.found(shown).opacity() == 1
                     and not self.found(gone).isVisible()),
            f"{shown} never came to be the one shown")

    def pick(self, cik):
        """Picks a company's row in the list, as a person does."""
        if not self.found("listPlace").isVisible():
            _press(self.view, self.found("toList"))
            self.turn_to("listPlace", "companyPlace")
        (row,) = [row for row in _named(self.found("rows"), "row")
                  if _asked(row, "line.cik") == cik]
        _press(self.view, _named(row, "company")[0])
        self.turn_to("companyPlace", "listPlace")

    def end(self, ended):
        job = self.engine.jobs[-1]
        job.ended = ended
        self.turn_until(lambda: job.taken, "the page never took the job")
        self.settle()

    def open(self, cik=_LONG, part=_TRENDS):
        self.pick(cik)
        self.end(_COMPANIES[cik][-1])
        self.go_to(part)

    def go_to(self, part):
        (press,) = [press for press in _named(self.page, "part")
                    if press.property("words") == part]
        _press(self.view, press)
        self.settle()

    def across(self, item):
        """Where an item begins and ends, across the window."""
        at = item.mapRectToScene(item.boundingRect())
        return at.left(), at.right()

    def line_of(self, text):
        """The line a text's first letters stand on, down the window."""
        return text.mapToScene(
            QPointF(0, text.property("baselineOffset"))).y()

    def rows(self):
        return _named(self.table, "row")

    def titles(self):
        return _named(self.found("dates"), "title")

    def dates_in_sight(self):
        return [title for title in self.titles()
                if title.parentItem().opacity() == 1]

    def facts(self):
        said = []
        for fact in _named(self.page, "fact"):
            (label,) = _says(fact, "label")
            (text,) = _says(fact, "said") + _says(fact, "figure")
            said.append((label, text))
        return said


class CompanyTest(_PageTest):
    """The page in the light mode, in a window tall enough for every row."""

    WINDOWS_TALL = 3

    def test_a_row_picked_shows_its_head_while_it_is_being_read(self):
        self.pick(_LONG)

        self.assertEqual(self.engine.asked, [_LONG])
        self.assertEqual(_says(self.page, "name"), [_COMPANIES[_LONG][0]])
        self.assertEqual(self.facts(), [
            ("Ticker", "INV-18"), ("CIK", _LONG), ("Place in the list", "1"),
            ("Score", "0.900"),
            ("Year the list read", "2001-01-01 to 2001-12-31"),
            ("Worked out at", view_company.BEING_READ)])
        self.assertEqual(_says(self.page, "says"), [view_company.READING])
        self.assertEqual(
            [press.property("words")
             for press in _named(self.page, "part")],
            list(view_company.PARTS))
        self.assertFalse(self.found("figures").isVisible())
        self.assertEqual(self.engine.jobs[0].taken, 0)
        self.assertIs(self.found("toCompany").property("chosen"), True)

        self.end(_COMPANIES[_LONG][-1])

        self.assertEqual(self.facts()[-1], ("Worked out at", _WRITTEN))
        # The first of the five parts is the one it opens on.
        self.assertEqual(
            [press.property("chosen")
             for press in _named(self.page, "part")], [True] + [False] * 4)
        self.assertEqual(
            _says(self.table, "heading"),
            list(view_company.STATEMENT_HEADINGS))
        self.assertTrue(self.found("figures").isVisible())
        self.assertEqual(self.said_by_the_qml(), [])

    def test_what_the_list_did_not_hand_is_said_in_words(self):
        for cik, year in (
                (_NO_YEARS, view_company.NO_YEAR_READ),
                (_GONE, "2001-01-01 to 2001-12-31")):
            self.open(cik)
            self.assertEqual(self.facts()[2:5], [
                ("Place in the list", view_company.NOT_GIVEN),
                ("Score", view_company.NOT_GIVEN),
                ("Year the list read", year)])
        self.open(_NAMELESS)
        self.assertEqual(_says(self.page, "name"), [view_company.NO_NAME])
        self.assertEqual(
            self.facts()[:2],
            [("Ticker", view_list.NO_TICKER), ("CIK", _NAMELESS)])

    def test_each_of_the_five_parts_is_reached(self):
        self.open()
        tops = set()
        for part in (*view_company.PARTS[::-1], _TRENDS):
            with self.subTest(part=part):
                self.go_to(part)
                self.assertEqual(
                    [press.property("words")
                     for press in _named(self.page, "part")
                     if press.property("chosen")], [part])
                self.assertEqual(
                    _says(self.table, "measure"),
                    [_plain(name) for name in (
                        _CONCEPTS if part == _STATEMENTS
                        else view_company.HEADINGS[part])])
                self.assertEqual(
                    _says(self.table, "heading"),
                    list(view_company.STATEMENT_HEADINGS)
                    if part == _STATEMENTS else [])
                self.assertEqual(_says(self.page, "says"), {
                    _STATEMENTS: [view_company.LINES_READ],
                    _TRENDS: [view_company.NOT_DRAWN]}.get(part, []))
                tops.add(self.table.mapToScene(QPointF(0, 0)).y())
        self.assertEqual(len(tops), 1, "the figures moved with the part")
        self.assertEqual(self.engine.asked, [_LONG])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_each_cell_shows_what_it_was_handed(self):
        company = _COMPANIES[_LONG][-1]
        self.open()
        for part in view_company.PARTS[1:]:
            self.go_to(part)
            for row, name in zip(
                    self.rows(), view_company.HEADINGS[part], strict=True):
                for cell, year in zip(
                        _named(row, "year"), _EIGHTEEN, strict=True):
                    held = _handed(company, name, year)
                    because = _says(cell, "because")
                    if held and held["state"] == "value":
                        self.assertEqual(
                            _says(cell, "figure"),
                            [held["figure"]["shorter"]])
                        self.assertEqual(because, [])
                        self.assertEqual(
                            len(_named(cell, "note")), len(held["notes"]))
                        continue
                    self.assertEqual(_named(cell, "figure"), [])
                    self.assertEqual(_named(cell, "sign"), [])
                    self.assertEqual(
                        len(because), len(held["reasons"]) if held else 1)
                    for words in because:
                        self.assertGreater(len(words.split()), 2)

    def test_each_cell_of_the_statements_shows_what_it_was_handed(self):
        for cik, closes in ((_LONG, _EIGHTEEN), (_WIDE, _FIVE)):
            self.open(cik, _STATEMENTS)
            for row, name in zip(self.rows(), _CONCEPTS, strict=True):
                for cell, year in zip(
                        _named(row, "year"), closes, strict=True):
                    amount, because, way, beside = _expected(
                        _line_handed(_COMPANIES[cik][-1], name, year))
                    self.assertEqual(_says(cell, "figure"), amount)
                    self.assertEqual(_says(cell, "because"), because)
                    self.assertEqual(_says(cell, "way"), way)
                    self.assertEqual(_says(cell, "beside"), beside)
                    self.assertEqual(
                        _says(cell, "besideSays"),
                        [view_company.BESIDE] * len(beside))
                    self.assertEqual(_named(cell, "sign"), [])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_each_line_and_amount_shows_its_currency(self):
        for cik, said in _SAID.items():
            self.open(cik, _STATEMENTS)
            for row, name in zip(self.rows(), _CONCEPTS, strict=True):
                with self.subTest(cik=cik, name=name):
                    line, years, beside = said[name]
                    self.assertEqual(
                        _says(row, "lineCurrency"), [line] if line else [])
                    for number, (cell, says) in enumerate(zip(
                            _named(row, "year"), years, strict=True)):
                        self.assertEqual(
                            _says(cell, "currency"), [says] if says else [])
                        self.assertEqual(
                            _says(cell, "besideCurrency"),
                            [one for one in beside.get(number, []) if one])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_no_other_part_says_a_currency(self):
        self.open(_CHANGED)
        for part in view_company.PARTS[1:]:
            self.go_to(part)
            for name in ("lineCurrency", "currency", "besideCurrency"):
                self.assertEqual(_named(self.page, name), [], part)

    def test_a_currency_stands_under_what_it_is_said_of(self):
        met = set()
        for cik in _SAID:
            self.open(cik, _STATEMENTS)
            for row in self.rows():
                (name,) = _named(row, "measure")
                for says in _named(row, "lineCurrency"):
                    self.assert_under(says, name)
                    self.assertAlmostEqual(
                        self.across(says)[0], self.across(name)[0])
                    self.assertLessEqual(
                        self.across(says)[1],
                        self.across(self.found("yearsBed"))[0])
                    met.add("lineCurrency")
                for cell in _named(row, "year"):
                    for kind, of in (("currency", "figure"),
                                     ("besideCurrency", "beside")):
                        for says in _named(cell, kind):
                            # The amount it is said of is the nearest over it.
                            amounts = [
                                amount for amount in (
                                    _named(cell, "figure")
                                    + _named(cell, "beside"))
                                if self.line_of(amount) < self.line_of(says)]
                            nearest = max(amounts, key=self.line_of)
                            self.assertEqual(nearest.objectName(), of)
                            self.assert_under(says, nearest)
                            self.assertAlmostEqual(
                                self.across(says)[1], self.across(nearest)[1])
                            self.assertIs(_asked(
                                says, "horizontalAlignment"
                                " === Text.AlignRight"), True)
                            met.add(kind)
        self.assertEqual(met, {"lineCurrency", "currency", "besideCurrency"})

    def assert_under(self, says, what):
        """Words begin where a text ends, or lower, and no farther from it
        than a gap within a row."""
        ends = what.mapToScene(QPointF(0, what.height())).y()
        begins = says.mapToScene(QPointF(0, 0)).y()
        self.assertGreaterEqual(begins, ends - _HALF_A_PIXEL)
        self.assertLessEqual(
            begins, ends + self.look.property("spaceClose"))

    def test_each_heading_stands_over_the_lines_it_names(self):
        self.open(part=_STATEMENTS)
        tops = {name: row.mapToScene(QPointF(0, 0)).y()
                for row in self.rows() for name in _says(row, "measure")}
        reached = 0
        for heading, names in zip(
                _named(self.table, "heading"),
                view_company.STATEMENT_HEADINGS.values(), strict=True):
            begins, ends = (
                heading.mapToScene(QPointF(0, at)).y()
                for at in (0, heading.height()))
            self.assertGreater(begins, reached)
            self.assertAlmostEqual(ends, tops[_plain(names[0])])
            reached = tops[_plain(names[-1])]

    def test_it_is_plain_which_of_two_amounts_is_used(self):
        self.open(part=_STATEMENTS)
        for name, year, count in (
                ("net_income", _LAST, 1), ("revenue", _LAST - 1, 2)):
            row = self.row(name)
            cell = _named(row, "year")[year]
            (used,) = _named(cell, "figure")
            (shown,) = _named(row, "measure")
            self.assertAlmostEqual(
                self.line_of(used), self.line_of(shown),
                delta=_HALF_A_PIXEL)
            others = _named(cell, "beside")
            labels = _named(cell, "besideSays")
            self.assertEqual((len(others), len(labels)), (count, count))
            under = self.line_of(used)
            for label, other in zip(labels, others):
                self.assertGreater(self.line_of(label), under)
                self.assertGreater(self.line_of(other), self.line_of(label))
                under = self.line_of(other)
                self.assertAlmostEqual(
                    self.across(other)[1], self.across(used)[1])
                self.assertNotEqual(
                    other.property("color"), used.property("color"))

    def test_it_opens_on_the_last_year_and_is_led_to_the_first(self):
        self.open()
        dates = [f"{year}-12-31" for year in _EIGHTEEN]
        self.assertEqual(_says(self.found("dates"), "title"), dates)

        def in_sight():
            return [title.property("text") for title in self.dates_in_sight()]

        shown = in_sight()
        self.assertGreater(len(shown), 2)
        self.assertEqual(shown, dates[-len(shown):])
        names = [self.across(name) for name in _named(self.table, "measure")]
        thumb = self.found("yearsThumb")
        bed = self.found("yearsBed")
        self.assertAlmostEqual(thumb.x() + thumb.width(), bed.width())
        at = bed.mapRectToScene(bed.boundingRect())

        def lead(share, kind=QEvent.Type.MouseMove, held=_HELD):
            _pointer(self.view, kind, QPointF(
                at.left() + share * at.width(), at.center().y()), held)
            self.assertFalse(self.view.grabWindow().isNull())

        lead(0.99, QEvent.Type.MouseButtonPress)
        for share in (0.75, 0.5, 0, 0.25, 0):
            lead(share)
            # The names stay where they stood.
            self.assertEqual(
                [self.across(name)
                 for name in _named(self.table, "measure")], names)
        lead(0, QEvent.Type.MouseButtonRelease, _FREE)
        self.settle()
        self.assertEqual(in_sight(), dates[:len(shown)])
        self.assertEqual(thumb.x(), 0)
        # Another part is shown at the same years.
        self.go_to(_SCORES)
        self.assertEqual(in_sight(), dates[:len(shown)])
        # And another company at its last.
        self.open(_WIDE)
        self.assertGreater(self.table.property("contentX"), 0)
        self.assertIs(self.table.property("atXEnd"), True)
        self.assertEqual(self.said_by_the_qml(), [])

    def assert_round(self, shape, colour):
        """A shape has the look's round corners: each shows what is behind the
        shape, and between them it is drawn in its colour."""
        self.assertEqual(
            shape.property("radius"), self.look.property("roundness"))
        at = shape.mapRectToScene(shape.boundingRect()).toAlignedRect()
        image = self.view.grabWindow()
        ground = self.look.property("ground")
        for x in (at.left(), at.right()):
            for y in (at.top(), at.bottom()):
                self.assertTrue(_nearer(
                    image.pixelColor(x, y), ground, colour), (x, y))
        # An edge that falls between two pixels is seen in one of them.
        self.assertTrue(any(
            _nearer(image.pixelColor(at.center().x(), y), colour, ground)
            for y in (at.bottom(), at.bottom() - 1)))

    def assert_background(self, sign, was, before, within):
        """The one thing drawn for a pointer is a background in the look's
        tint with round corners: no line stands on its edge, each corner shows
        what is behind it, and no text is there to be cut."""
        now = self.view.grabWindow()
        (background,) = [shape for shape in _shapes(self.view.contentItem())
                         if shape not in before]
        tint = self.look.property("restedTint")
        alpha = self.look.property("restedAlpha")
        self.assertEqual(background.property("color"), tint)
        self.assertEqual(background.opacity(), alpha)
        radius = background.property("radius")
        self.assertGreater(radius, 0)
        shape = sign.toAlignedRect()
        # Where the ground alone was, the outermost line of it is the tint laid
        # over the ground, as all of it is, but for its corners.
        ground = self.look.property("ground")
        laid = 0
        keeps = int(radius) + 1
        # A side that falls between two pixels is read in from its soft edge.
        whole = shape.adjusted(*(
            step * (side != round(side)) for step, side in zip(
                (1, 1, -1, -1), sign.getCoords())))
        across = range(whole.left() + keeps, whole.right() - keeps)
        down = range(whole.top() + keeps, whole.bottom() - keeps)
        for x, y in (*((x, y) for x in across
                       for y in (whole.top(), whole.bottom())),
                     *((x, y) for y in down
                       for x in (whole.left(), whole.right()))):
            if (not within.contains(QPointF(x, y))
                    or not now.rect().contains(QPoint(x, y))
                    or was.pixelColor(x, y) != ground):
                continue
            laid += 1
            for part, under, over in zip(
                    now.pixelColor(x, y).getRgb(), ground.getRgb(),
                    tint.getRgb()):
                self.assertAlmostEqual(
                    part, over * alpha + under * (1 - alpha),
                    delta=_A_STEP_OF_COLOUR, msg=(x, y))
        self.assertGreater(laid, 0)
        cut = set()
        for x_from, x_step in ((shape.left(), 1), (shape.right(), -1)):
            for y_from, y_step in ((shape.top(), 1), (shape.bottom(), -1)):
                for along in range(int(radius)):
                    for up in range(int(radius)):
                        off = ((radius - along - 0.5) ** 2
                               + (radius - up - 0.5) ** 2) ** 0.5
                        at = QPoint(
                            x_from + along * x_step, y_from + up * y_step)
                        if (off > radius + _PAST_A_CORNER
                                and within.contains(QPointF(at))
                                and now.rect().contains(at)):
                            cut.add((x_from, y_from))
                            self.assertEqual(
                                now.pixelColor(at), ground, at)
        # A thing half out of sight shows the corners of the other half.
        self.assertGreaterEqual(len(cut), 2)

    def assert_answers(self, thing, stands=None, within=None):
        """A thing shows the one sign in sight while a pointer rests on it, and
        is drawn as it was once the pointer leaves. Its texts stay put. What
        is out of sight of the item it stands within shows none."""
        def texts():
            return [(text.property("text"),
                     text.mapRectToScene(text.boundingRect()).getRect())
                    for text in _under(self.view.contentItem())
                    if text.inherits("QQuickText") and text.isVisible()]

        _leave(self.view)
        self.assertEqual(_signs(self.view.contentItem()), [])
        was, stood = self.view.grabWindow(), texts()
        before = _shapes(self.view.contentItem())
        within = within or self.view.contentItem()
        within = within.mapRectToScene(within.boundingRect())

        _rest(self.view, stands or thing)

        (sign,) = _signs(self.view.contentItem())
        where = thing.mapRectToScene(thing.boundingRect()).intersected(within)
        self.assertTrue(
            sign.adjusted(-1, -1, 1, 1).contains(where), (sign, where))
        self.assertFalse(self.view.grabWindow() == was, "nothing is drawn")
        self.assert_background(sign, was, before, within)
        self.assertEqual(texts(), stood)
        _leave(self.view)
        self.assertEqual(_signs(self.view.contentItem()), [])
        self.assertTrue(self.view.grabWindow() == was, "a sign was left")

    def test_what_can_be_pressed_on_the_page_answers_a_pointer(self):
        self.open()
        parts = _named(self.found("parts"), "part")
        self.assertEqual(len(parts), len(view_company.PARTS))
        for part in parts:
            self.assert_answers(part)
        years = self.table.property("contentX")
        bed = self.found("yearsBed")
        self.assert_answers(bed)
        # The bed and the handle that stands at its end are round.
        _leave(self.view)
        thumb = self.found("yearsThumb")
        beds = [shape for shape in _shapes(bed) if shape is not thumb]
        self.assertEqual(len(beds), 1)
        image = self.view.grabWindow()
        at = bed.mapRectToScene(bed.boundingRect()).toAlignedRect()
        for shape in (*beds, thumb):
            self.assertEqual(
                shape.property("radius"), self.look.property("roundness"))
        for y in (at.top(), at.bottom()):
            for x in (at.left(), at.right()):
                self.assertEqual(
                    image.pixelColor(x, y), self.look.property("ground"))
            self.assertFalse(_nearer(
                image.pixelColor(at.left() + int(thumb.x()) + 1, y),
                self.look.property("ruleInk"), self.look.property("ground")))
        # The years are led by a press and by no resting pointer.
        for share in (0.1, 0.5):
            _rest(self.view, bed.mapToScene(
                QPointF(share * bed.width(), bed.height() / 2)))
            self.assertEqual(self.table.property("contentX"), years)
        # Nothing is picked by a row, a date or a figure here.
        begins, _ = self.across(self.found("figures"))
        for name in ("measure", "title", "figure"):
            in_sight = [item for item in _named(self.found("figures"), name)
                        if self.across(item)[0] >= begins]
            self.assertGreater(len(in_sight), 0)
            for item in in_sight:
                _rest(self.view, item)
                self.assertEqual(_signs(self.view.contentItem()), [], name)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_years_move_under_a_sideways_scroll_and_a_drag(self):
        self.open()
        at = self.table.mapToScene(self.table.boundingRect().center())
        last = self.table.property("contentX")

        # A wheel's scroll has no phase. A trackpad's begins, moves and ends.
        for phase in (Qt.ScrollPhase.NoScrollPhase,
                      Qt.ScrollPhase.ScrollBegin,
                      *[Qt.ScrollPhase.ScrollUpdate] * 5,
                      Qt.ScrollPhase.ScrollEnd):
            QCoreApplication.sendEvent(self.view, QWheelEvent(
                at, QPointF(self.view.mapToGlobal(at.toPoint())),
                QPoint(40, 0), QPoint(80, 0), _FREE,
                Qt.KeyboardModifier.NoModifier, phase, False))
            self.settle()
            self.assertLess(self.table.property("contentX"), last)
        scrolled = self.table.property("contentX")
        self.assertLess(scrolled, last)
        self.assertEqual(self.table.property("contentY"), 0)

        _pointer(self.view, QEvent.Type.MouseButtonPress, at, _HELD)
        for step in range(1, 9):
            _pointer(self.view, QEvent.Type.MouseMove,
                     at + QPointF(20 * step, 0), _HELD)
        self.settle()
        _pointer(self.view, QEvent.Type.MouseButtonRelease,
                 at + QPointF(160, 0), _FREE)
        self.turn_until(
            lambda: not self.table.property("moving"), "it never came to rest")
        moved = self.table.property("contentX")
        self.assertLess(moved, scrolled)

        # They stay where they were moved to as the room changes.
        _press(self.view, self.found("fold"))
        self.turn_until(
            lambda: self.found("side").width() == 0,
            "the names were never folded away")
        self.assertEqual(self.table.property("contentX"), moved)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_no_year_is_shown_in_part(self):
        for part in (_TRENDS, _STATEMENTS):
            with self.subTest(part=part):
                self.assert_no_year_is_shown_in_part(part)

    def assert_no_year_is_shown_in_part(self, part):
        self.open(part=part)
        self.found("figures").setProperty("atLast", False)
        begins, ends = self.across(self.found("yearsBed"))
        for at in (0, 0.3, 0.77, 1):
            self.table.setProperty("contentX", at * (
                self.table.property("contentWidth") - self.table.width()))
            self.assertFalse(self.view.grabWindow().isNull())
            self.assertGreater(len(self.dates_in_sight()), 1)
            for row in self.rows():
                for year, title in zip(
                        _named(row, "year"), self.titles(), strict=True):
                    left, right = self.across(year)
                    whole = left >= begins and right <= ends
                    self.assertEqual(year.opacity(), 1 if whole else 0)
                    self.assertEqual(
                        title.parentItem().opacity(), year.opacity())

    def test_the_years_in_sight_share_out_the_room_there_is(self):
        self.open()
        least = self.look.property("companyYear")
        counts = []
        for folded in (False, True):
            if folded:
                _press(self.view, self.found("fold"))
                self.turn_until(
                    lambda: self.found("side").width() == 0,
                    "the names were never folded away")
            begins, ends = self.across(self.found("yearsBed"))
            years = [self.across(title.parentItem())
                     for title in self.dates_in_sight()]
            counts.append(len(years))
            self.assertAlmostEqual(years[-1][1], ends)
            self.assertLess(years[0][0] - begins, len(years))
            for left, right in years:
                self.assertGreaterEqual(right - left, least)
        self.assertGreater(counts[1], counts[0])

    def test_the_figures_of_a_year_and_its_date_end_at_one_edge(self):
        for cik in (_LONG, _WIDE):
            self.open(cik)
            for part in view_company.PARTS:
                self.go_to(part)
                edges = [self.across(title)[1] for title in self.titles()]
                self.assertEqual(edges, sorted(set(edges)))
                for title in self.titles():
                    self.assertIs(_asked(
                        title, "horizontalAlignment === Text.AlignRight"),
                        True)
                for row in self.rows():
                    for cell, edge in zip(
                            _named(row, "year"), edges, strict=True):
                        for figure in (_named(cell, "figure")
                                       + _named(cell, "beside")):
                            self.assertAlmostEqual(
                                figure.width(),
                                figure.property("contentWidth"))
                            self.assertAlmostEqual(
                                self.across(figure)[1], edge)

    def test_a_row_stands_on_one_line(self):
        self.open()
        for part in (_TRENDS, _STATEMENTS):
            self.go_to(part)
            for row in self.rows():
                (name,) = _named(row, "measure")
                for cell in _named(row, "year"):
                    first = (_named(cell, "figure")
                             + _named(cell, "because"))[0]
                    self.assertAlmostEqual(
                        self.line_of(first), self.line_of(name),
                        delta=_HALF_A_PIXEL)

    def test_the_longest_form_stands_whole_in_its_cell(self):
        self.open(_WIDE)
        shown = []
        for part in view_company.PARTS:
            self.go_to(part)
            for cell in _named(self.table, "year"):
                for figure in (_named(cell, "figure")
                               + _named(cell, "beside")):
                    text = figure.property("text")
                    shown.append(text)
                    self.assertIs(figure.property("truncated"), False, text)
                    self.assertEqual(figure.property("lineCount"), 1, text)
                    self.assertLessEqual(
                        figure.property("contentWidth"), cell.width(), text)
                    begins, ends = self.across(figure)
                    self.assertGreater(begins, self.across(cell)[0], text)
                    for sign in _named(_named(cell, "cell")[0], "sign"):
                        self.assertGreaterEqual(self.across(sign)[0], ends)
                        ends = self.across(sign)[1]
                    self.assertLessEqual(
                        ends, self.across(cell)[1] + _HALF_A_PIXEL, text)
        # Twice among the figures, and as an amount used and one beside it.
        for form in _LONGEST_FORMS:
            self.assertGreater(shown.count(form), 3)

    def test_no_text_of_a_number_can_be_cut_and_every_text_is_plain(self):
        self.open()
        for part in (_TRENDS, _STATEMENTS):
            self.go_to(part)
            self.assert_no_number_can_be_cut()

    def assert_no_number_can_be_cut(self):
        for text in _under(self.page):
            if not text.inherits("QQuickText"):
                continue
            shows = text.property("text")
            self.assertIs(
                _asked(text, "textFormat === Text.PlainText"), True, shows)
            self.assertIs(
                _asked(text, "elide === Text.ElideNone && !clip"), True,
                shows)
            self.assertIs(text.property("truncated"), False, shows)
            if text.objectName() in ("figure", "beside", "sign", "said"):
                self.assertIs(
                    _asked(text, "wrapMode === Text.NoWrap"), True, shows)

    def test_no_two_texts_of_a_row_meet(self):
        for cik in (_LONG, _WIDE, _CHANGED, _UNHELD):
            self.open(cik)
            for part in view_company.PARTS:
                self.go_to(part)
                for row in self.rows():
                    whole = row.mapRectToScene(row.boundingRect())
                    (name,) = _named(row, "measure")
                    self.assertTrue(whole.contains(
                        name.mapRectToScene(name.boundingRect())))
                    for says in _named(row, "lineCurrency"):
                        self.assertTrue(whole.contains(
                            says.mapRectToScene(says.boundingRect())))
                    reached = 0
                    for cell in _named(row, "year"):
                        rooms = [
                            text.mapRectToScene(text.boundingRect()).adjusted(
                                _HALF_A_PIXEL, _HALF_A_PIXEL,
                                -_HALF_A_PIXEL, -_HALF_A_PIXEL)
                            for text in _texts(cell)]
                        for at, room in enumerate(rooms):
                            self.assertGreaterEqual(room.top(), whole.top())
                            self.assertLess(room.bottom(), whole.bottom())
                            for other in rooms[at + 1:]:
                                self.assertFalse(room.intersects(other))
                        if reached:
                            self.assertGreater(
                                min(room.left() for room in rooms), reached)
                        reached = max(room.right() for room in rooms)

    def row(self, name):
        (row,) = [row for row in self.rows()
                  if _says(row, "measure") == [_plain(name)]]
        return row

    def cell(self, name, year):
        return _named(self.row(name), "year")[year]

    def test_a_rounded_form_and_a_noted_figure_carry_their_signs(self):
        rounded, sign, size = (self.look.property(name) for name in (
            "signRounded", "signOtherSign", "signOtherSize"))
        self.assertEqual(len({rounded, sign, size}), 3)
        self.open()

        for name, year, signs, notes in (
                ("net_margin", _LAST, [rounded, sign, size],
                 [[sign, _LOSS_SAYS], [size, _LARGER_SAYS]]),
                ("return_on_equity", _LAST - 1, [sign],
                 [[sign, _LOSS_SAYS]]),
                ("operating_margin", 0, [rounded], []),
                ("gross_margin", 0, [], [])):
            with self.subTest(name=name):
                cell = self.cell(name, year)
                self.assertEqual(
                    _says(_named(cell, "cell")[0], "sign"), signs)
                self.assertEqual(
                    [[text.property("text") for text in _texts(note)]
                     for note in _named(cell, "note")], notes)

    def test_a_count_is_shown_as_its_number_with_no_sign(self):
        self.open(part=_SCORES)
        (text,) = _texts(self.cell("piotroski_f_roa", 0))
        self.assertTrue(text.property("text").isdigit())

    def test_it_says_once_how_many_digits_it_shows_as_handed(self):
        self.pick(_LONG)
        self.end({**_COMPANIES[_LONG][-1], "digits": 7})
        for part in view_company.PARTS:
            self.go_to(part)
            (digits,) = _named(self.page, "digits")
            sign, says = _texts(digits)
            self.assertEqual(
                sign.property("text"), self.look.property("signRounded"))
            self.assertIn("7 digits", says.property("text"))
            self.assertIn(
                "Invented words on rounding.", says.property("text"))
            self.assertEqual(sum(
                "digits" in text.property("text")
                for text in _texts(self.page)), 1)

    def test_each_voice_is_set_as_the_look_says(self):
        self.open()
        for name, voice, colour in (
                ("figure", "figure", "ink"), ("because", "note", "absentInk"),
                ("name", "heading", "ink"), ("title", "label", "quietInk"),
                ("label", "label", "quietInk"),
                ("closes", "label", "quietInk"),
                ("slides", "label", "quietInk")):
            self.assert_set_as_the_look_says(name, voice, colour)
        self.open(_CHANGED, _STATEMENTS)
        for name in ("lineCurrency", "currency", "besideCurrency"):
            self.assert_set_as_the_look_says(name, "label", "quietInk")
        self.open(part=_STATEMENTS)
        for name, voice, colour in (
                ("figure", "figure", "ink"), ("because", "note", "absentInk"),
                ("heading", "heading", "quietInk"),
                ("way", "note", "notedInk"),
                ("besideSays", "note", "notedInk"),
                ("beside", "figure", "quietInk")):
            self.assert_set_as_the_look_says(name, voice, colour)

    def assert_set_as_the_look_says(self, name, voice, colour):
        texts = _named(self.page, name)
        self.assertGreater(len(texts), 0, name)
        for text in texts:
            font = text.property("font")
            self.assertEqual(
                (font.family(), font.pixelSize(), font.weight()),
                tuple(self.look.property(voice + part)
                      for part in ("Family", "Size", "Weight")), name)
            # No colour depends on what a figure is worth.
            self.assertEqual(
                text.property("color"), self.look.property(colour), name)

    def test_a_refusal_is_shown_in_the_engine_s_words(self):
        cause = "invented: <b>no company</b> stands under this CIK"
        self.pick(_GONE)
        self.end({"state": "refused", "cause": cause})

        self.assertEqual(_says(self.page, "name"), [_COMPANIES[_GONE][0]])
        self.assertEqual(_says(self.page, "says"), [view_company.REFUSED])
        self.assertEqual(_says(self.page, "engineWords"), [cause])
        self.assertEqual(_named(self.page, "again"), [])
        self.assertFalse(self.found("figures").isVisible())
        self.assertEqual(
            self.facts()[-1], ("Worked out at", view_company.NOT_READ))

    def test_a_failure_shows_its_words_and_a_way_to_ask_again(self):
        self.open(_FAILING)

        self.assertEqual(_says(self.page, "says"), [view_company.FAILED])
        self.assertEqual(_says(self.page, "engineWords"), [_PANIC])
        (again,) = _named(self.page, "again")
        _press(self.view, again)
        self.assertEqual(self.engine.asked, [_FAILING, _FAILING])
        self.assertEqual(_says(self.page, "says"), [view_company.READING])
        self.assertEqual(_says(self.page, "engineWords"), [])
        self.end(_company(_FAILING, _FIVE))
        self.assertEqual(_named(self.page, "again"), [])
        self.assertEqual(len(self.rows()), 15)

    def test_a_company_of_no_year_says_so(self):
        self.open(_NO_YEARS)
        for part in view_company.PARTS:
            self.go_to(part)
            self.assertEqual(
                _says(self.page, "says"), [view_company.NO_YEAR])
            self.assertFalse(self.found("figures").isVisible())
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_company_of_one_year_has_nothing_to_slide(self):
        self.open(_ONE)
        self.assertEqual(
            [title.property("text") for title in self.dates_in_sight()],
            ["2001-12-31"])
        self.assertFalse(self.found("along").isVisible())
        self.assertEqual(self.table.property("contentX"), 0)

    def test_another_company_takes_the_place_of_the_one_shown(self):
        self.open(_LONG)
        self.pick(_PRICE)
        # None of the last company's figures stands under this one's name.
        self.assertEqual(_named(self.page, "year"), [])
        self.assertEqual(_says(self.page, "name"), [_COMPANIES[_PRICE][0]])

        self.end(_COMPANIES[_PRICE][-1])
        self.go_to(_TRENDS)

        self.assertEqual(
            _says(self.rows()[0], "figure"),
            [_handed(_COMPANIES[_PRICE][-1], "gross_margin", year)
             ["figure"]["shorter"] for year in _FIVE])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_it_is_reached_from_the_frame_with_no_company_picked(self):
        self.assertFalse(self.page.isVisible())
        self.assertIs(self.page.parentItem(), self.found("companyPlace"))

        _press(self.view, self.found("toCompany"))

        self.turn_to("companyPlace", "listPlace")
        self.assertIs(self.found("toCompany").property("chosen"), True)
        self.assertEqual(
            [text.property("text") for text in _texts(self.page)],
            [view_company.NAME, _NOTICE, view_company.NOT_PICKED])
        self.assertEqual(self.engine.asked, [])
        self.assertEqual(self.said_by_the_qml(), [])


class CompanyInTheDarkTest(CompanyTest):
    """The page in the dark mode: every test above, run again."""

    MODE = Qt.ColorScheme.Dark


class ShortWindowTest(_PageTest):
    """The page in a window as high as it opens, which holds no part whole."""

    def test_rows_past_the_foot_are_scrolled_to_and_the_dates_stay(self):
        self.open()
        dates = [title.mapToScene(QPointF(0, 0)) for title in self.titles()]
        most = self.table.property("contentHeight") - self.table.height()
        self.assertGreater(most, 0)
        self.assertTrue(self.found("rowsTrack").isVisible())

        self.table.setProperty("contentY", most)
        self.settle()

        self.assertIs(self.table.property("atYEnd"), True)
        self.assertEqual(
            [title.mapToScene(QPointF(0, 0)) for title in self.titles()],
            dates)
        last = self.rows()[-1]
        self.assertAlmostEqual(
            last.mapToScene(QPointF(0, last.height())).y(),
            self.table.mapToScene(QPointF(0, self.table.height())).y())
        # Another part begins at its first row.
        self.go_to(_SCORES)
        self.assertEqual(self.table.property("contentY"), 0)


class ShortWindowInTheDarkTest(ShortWindowTest):

    MODE = Qt.ColorScheme.Dark


class NoCompanyTest(unittest.TestCase):

    def test_handed_nothing_it_says_that_no_company_was_picked(self):
        model = view_company.View()

        self.assertEqual(model.name, "The company")
        self.assertEqual(model.title, view_company.NAME)
        self.assertEqual(model.says, view_company.NOT_PICKED)
        self.assertEqual((model.facts, model.years, model.rows), ([], [], []))
        for text in (model.notice, model.digits, model.engineWords):
            self.assertEqual(text, "")
        for text in (model.name, model.says):
            self.assertFalse(any(letter.isdigit() for letter in text), text)

    def test_with_no_way_to_ask_the_head_is_shown_and_it_says_so(self):
        model = view_company.View()

        model.pick({"company": _filer(_ONE)})

        self.assertEqual(model.title, _COMPANIES[_ONE][0])
        self.assertEqual(model.says, view_company.NO_WAY)
        self.assertIs(model.running, False)


def main() -> int:
    """Opens the window over a list of invented companies.

    Returns:
        The exit status: the event loop's, or 1 where the QML did not load.
    """
    app = QGuiApplication(sys.argv)
    catalogue = _catalogue()
    ranked = view_list.View(catalogue=catalogue, notice=_NOTICE)
    view = window.load(ranked, view_company.View(
        catalogue=catalogue, ask=_Clocked, notice=_NOTICE))
    if view.status() != QQuickView.Status.Ready:
        return 1
    ranked.show(_listed())
    view.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
