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
    SIGNAL,
    QCoreApplication,
    QEvent,
    QEventLoop,
    QObject,
    QPoint,
    QPointF,
    Qt,
    QTimer,
    qInstallMessageHandler,
)
from PySide6.QtGui import (
    QGuiApplication,
    QKeyEvent,
    QMouseEvent,
    QPainter,
    QWheelEvent,
)
from PySide6.QtQml import QQmlExpression, qmlContext
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import view_account, view_company, view_list, window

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

# The most of a year, all of it being one, that comes into sight or goes as the
# table moves by a pixel, where the years are of one width.
_A_STEP_OF_SEEING = 0.012
# Less than is seen, in pixels: Qt keeps where a thing drawn smaller stands in
# few digits.
_NOTHING = 1e-3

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


# What a rounded form leaves out of the figure as written.
_CUT_OFF = "0417"


def _explaining():
    """A catalogue that a figure's account can be made of too."""
    catalogue = _catalogue()
    return {
        **catalogue, "terms": [], "settings": [], "conditions": [],
        "metrics": [
            {**metric, "meaning": f"Invented form of {metric['name']}.",
             **{part: _written(f"Invented: {part} of {metric['name']}. " * 9)
                for part in view_account.PARTS},
             "terms_named": []} for metric in catalogue["metrics"]],
        "reasons": [{"name": "invented", "account": _written(
            "Invented: the longer account of a reason."), "shapes": []}]}


def _figure(shorter, rounded=False):
    return {"written": shorter + _CUT_OFF * rounded, "shorter": shorter,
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


# The count of steps the invented drawings are made to, as the look has it.
_STEPS = 24


# More digits than any invented figure has after its point.
_DIGITS_AFTER_THE_POINT = 40


def _number(form):
    """The number a form's characters state, as a whole number of its last
    digits, so that two are measured against each other exactly."""
    whole, _, part = form.replace(",", "").strip("-").partition(".")
    number = int(whole + part.ljust(_DIGITS_AFTER_THE_POINT, "0"))
    return -number if form.startswith("-") else number


def _places(outcomes, steps=_STEPS):
    """What the engine hands over of a metric's drawing, by the rule in
    crates/analyze/src/arithmetic/places.rs, worked out here so that an
    invented figure stands where the engine would have it stand."""
    numbers = [
        _number(outcome["figure"]["shorter"])
        if outcome and outcome["state"] == "value" else None
        for outcome in outcomes]
    farthest = max([abs(number) for number in numbers if number] or [1])
    places = []
    for number, outcome in zip(numbers, outcomes):
        if number is None:
            places.append({"state": "none" if outcome else "not_held"})
            continue
        share = (2 * abs(number) * steps + farthest) // (2 * farthest)
        places.append({"state": "stands", "below": number < 0,
                       "steps": max(share, 1) if number else 0})
    below, above = (
        max([place["steps"] for place in places
             if place["state"] == "stands" and place["below"] is side] or [0])
        for side in (True, False))
    return _plot(below, below + above or steps, places)


def _plot(line, height, places):
    """A drawing as handed over. The page reads neither end of its range."""
    return _Only(("state", "line", "height", "places"), state="placed",
                 least=_NotRead(), greatest=_NotRead(), currency=_NotRead(),
                 line=line, height=height, places=places)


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


def _company(cik, closes, instead=None, priced=False, lines=None, drawn=None,
             plots=None):
    """A company of the years that close as given, each metric at each year
    but where another outcome, or None for nothing held, is given instead, and
    each line of its statements but where another is given among `lines`. Each
    line of money is placed in dollars but where `drawn` has it otherwise. Each
    metric under Trends is placed but where `plots` has it otherwise, and the
    page may not look into how any other is drawn."""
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
    metrics = []
    for at, name in enumerate(_METRICS):
        plot = _NotRead()
        if name in view_company.HEADINGS[_TRENDS]:
            plot = (plots or {}).get(name) or _places([
                instead.get((name, number), _form(at, number))
                for number in range(len(closes))])
        metrics.append({"metric": name, "drawn": plot})
    return {"state": "done", "cik": cik, "name": {"state": "not_held"},
            "ticker": {"state": "not_held"}, "written": _WRITTEN,
            "digits": 3, "steps": _STEPS, "years": years, "results": results,
            "series": {"metrics": metrics, "concepts": [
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
# one used that are in another code or in none. Of three zeros, a rule states
# one, a tag with no code carries one, and no filing states the last. Beside a
# count of shares nothing is said, nor where the engine could place no line of
# them.
_UNHELD_LINES = {
    ("short_term_debt", 4): _read("6,100,000", codes=(None,)),
    ("cash_and_equivalents", 4): _read("9,400,000", codes=("USD", None)),
    ("long_term_debt", 4): _set_by("asserted", "7,300,000"),
    ("retained_earnings", 4): _set_by("asserted", "0"),
    ("capital_expenditure", 4): _read("0", codes=(None,)),
    ("short_term_investments", 2): _set_by("silence", "0"),
    ("short_term_investments", 4): _read("5,200,000", codes=(None,)),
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
    "short_term_investments": _NOT_IN_ONE,
    "preferred_equity": _placed(None), "shares_outstanding": _NO_NUMBER,
}

# In its trends, a figure drawn in each way there is, over five years.
_NO_FIGURE_SAYS = "Invented reason: the filing gives none."
_NO_FIGURE = _absent(_written(_NO_FIGURE_SAYS))
_NOT_ONE_SCALE_SAYS = (
    "Invented words: two of these figures share no scale, so nothing is "
    "drawn. The figures themselves are still shown.")
_NO_PLACE_CAUSE = "invented: a figure of the series is no number"


def _series(name, *forms):
    """An outcome for each year: a figure, or what is given in its place."""
    return {(name, number): _value(form) if isinstance(form, str) else form
            for number, form in enumerate(forms)}


_DRAWN_INSTEAD = {
    **_series("gross_margin", "0.120", "0.240", "0.180", "0.300", "0.360"),
    **_series("operating_margin",
              "-0.0400", "-0.0100", "-0.0300", "-0.0600", "-0.0200"),
    **_series("net_margin", "-0.0500", "0", "0.0210", "0.100", "-0.0250"),
    **_series("interest_coverage", "0", "0", "0", "0", "0"),
    **_series("debt_to_equity",
              _NO_FIGURE, "0.800", "0.650", "0.500", "0.400"),
    **_series("liabilities_to_assets", "0.400", "0.450", "0.500", "0.550",
              _NO_FIGURE),
    **_series("current_ratio", None, "1.20", _NO_FIGURE, "1.50", None),
    **_series("quick_ratio", *[_NO_FIGURE] * 4, None),
    **_series("cash_ratio",
              "0.000100", "0.900", "0.450", "-0.000200", "0.300"),
    **_series("return_on_assets",
              _NO_FIGURE, "-0.0300", "-0.0700", "-0.0100", _NO_FIGURE),
    **_series("asset_turnover",
              _NO_FIGURE, "-0.200", "0.100", "0.300", _NO_FIGURE),
}
_DRAWN_OTHERWISE = {
    "return_on_equity": {
        "state": "invented_reason", "said": _written(_NOT_ONE_SCALE_SAYS)},
    "return_on_common_equity": {
        "state": "invented_reason", "said": _NOT_WRITTEN},
    "return_on_capital_employed": {
        "state": "refused", "cause": _NO_PLACE_CAUSE},
    "return_on_invested_capital": {"state": "a_count"},
}
_CAUSE = "invented: the store holds no company under this CIK"
_PANIC = "invented words of a stop"

_LONG = "9000000018"
_PRICE = "9000000005"
_ONE = "9000000001"
_ONE_BELOW = "9000000002"
_DRAWN = "9000000107"
_NAMELESS = "9000000004"
_WIDE = "9000000034"
_CHANGED = "9000000124"
_UNHELD = "9000000125"
_SLOW = "9000000060"
_FAILING = "9000000500"
_NO_YEARS = "9000000000"
_GONE = "9000000404"

# What stands where a drawing would, by its company and its figure.
_UNDRAWN_SAYS = {_DRAWN: {
    "quick_ratio": view_company.NOTHING_TO_DRAW,
    "return_on_equity": _NOT_ONE_SCALE_SAYS,
    "return_on_common_equity": view_company.WHY_NOT_DRAWN_NOT_WRITTEN,
    "return_on_capital_employed": (
        "These figures are not drawn. The engine refused to place them, in "
        f"these words: {_NO_PLACE_CAUSE}"),
    "return_on_invested_capital": view_company.WHY_NOT_DRAWN_NOT_WRITTEN,
}, _ONE_BELOW: {"net_margin": view_company.NOTHING_TO_DRAW}}

# Each invented company: its name, its ticker, and what its reading ends as.
_COMPANIES = {
    _LONG: ("Invented Eighteen Years Ltd", "INV-18",
            _company(_LONG, _EIGHTEEN, _INSTEAD, lines=_LINES,
                     drawn={"long_term_debt": _NOT_IN_ONE})),
    _DRAWN: ("Invented Drawn Each Way Ltd", "INV-DRAWN",
             _company(_DRAWN, _FIVE, _DRAWN_INSTEAD,
                      plots=_DRAWN_OTHERWISE)),
    _PRICE: ("Invented Five Years With a Price Ltd", "INV-5",
             _company(_PRICE, _FIVE, priced=True)),
    _ONE: ("Invented One Year Ltd", "INV-1", _company(_ONE, _FIVE[-1:])),
    _ONE_BELOW: ("Invented One Year Below Zero Ltd", "INV-1B",
                 _company(_ONE_BELOW, _FIVE[-1:], {
                     ("gross_margin", 0): _value("-0.210"),
                     ("operating_margin", 0): _value("0"),
                     ("net_margin", 0): _NO_FIGURE})),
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
        "dividends_declared_per_share": _IN_DOLLARS,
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
        "retained_earnings": ("in USD", [""] * 4 + [_NONE_HELD], {}),
        "capital_expenditure": ("in USD", [""] * 4 + [_NONE_HELD], {}),
        "short_term_investments": (
            "", ["in USD", "in USD", "", "in USD", _NONE_HELD], {}),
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
    """Keeps each CIK it is asked for, the steps asked with it, and the job of
    it."""

    def __init__(self):
        self.asked = []
        self.steps = []
        self.jobs = []

    def ask(self, cik, steps):
        self.asked.append(cik)
        self.steps.append(steps)
        self.jobs.append(_Job())
        return self.jobs[-1]


class _Clocked:
    """A job that ends by the clock, for a person to watch."""

    def __init__(self, cik, _steps):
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


def _key(view, kind, key, repeats=False,
         held=Qt.KeyboardModifier.NoModifier):
    QCoreApplication.sendEvent(view, QKeyEvent(kind, key, held, "", repeats))


def _strike(view, key, held=Qt.KeyboardModifier.NoModifier):
    """Presses a key and lets it go."""
    _key(view, QEvent.Type.KeyPress, key, held=held)
    _key(view, QEvent.Type.KeyRelease, key, held=held)


def _underlined(item):
    """The words of each text in sight under an item that is underlined, and so
    of what the keyboard is on."""
    return [text.property("text") for text in _texts(item)
            if text.property("text") and text.property("font").underline()]


def _handed(company, name, year):
    """The outcome a record holds of a metric at a year, found by the test's
    own way, or None where nothing is held."""
    period = (_year(year)["closes_at"] if name in _AT_AN_INSTANT
              else _year(year)["year"])
    (at,) = [at for at in company["results"] if at["period"] == period]
    return {metric["metric"]: metric for metric in at["metrics"]}.get(name)


def _plot_of(company, name):
    """What a record holds of how a metric is drawn."""
    (line,) = [line for line in company["series"]["metrics"]
               if line["metric"] == name]
    return line["drawn"]


def _backwards(company):
    """A record handed over with its years, and each place, last first."""
    return {
        **company, "years": company["years"][::-1],
        "series": {**company["series"], "metrics": [
            {**line, "drawn": _plot(
                line["drawn"]["line"], line["drawn"]["height"],
                line["drawn"]["places"][::-1])}
            if line["metric"] in view_company.HEADINGS[_TRENDS] else line
            for line in company["series"]["metrics"]]}}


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
            backwards = _backwards(company)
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

    def test_the_way_alone_says_whether_a_currency_is_missing(self):
        for amount in ("0", "0.00", "7,300,000", "invented and no number"):
            for drawn, of_zeros in ((_placed("USD"), False),
                                    (_NOT_IN_ONE, False),
                                    (_placed(None), True)):
                for line, says, words in (
                        (_set_by("silence", amount), "", [_SILENCE_SAYS]),
                        (_set_by("asserted", amount), _NONE_HELD,
                         [_ASSERTED_SAYS]),
                        (_read(amount, codes=(None,)), _NONE_HELD, []),
                        (_read(amount, codes=("CAD",)), "in CAD", [])):
                    with self.subTest(amount=amount, drawn=drawn["state"],
                                      way=line["set_by"]["way"], says=says):
                        view = self.open(part=_STATEMENTS, company=_company(
                            _ONE, ["2001"], lines={("revenue", 0): line},
                            drawn={"revenue": drawn}))
                        cell = self.line(view, "revenue", 0)
                        self.assertEqual(
                            cell["currency"], "" if of_zeros else says)
                        self.assertEqual(cell["words"], words)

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
        backwards = _backwards(company)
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

    def test_each_place_is_the_one_handed_in_the_order_handed(self):
        for cik in (_LONG, _DRAWN, _WIDE, _ONE_BELOW):
            company = _COMPANIES[cik][-1]
            handed = [name for name in view_company.HEADINGS[_TRENDS]
                      if name not in _UNDRAWN_SAYS.get(cik, {})]
            for record in (company, *(
                    [_backwards(company)] if cik != _DRAWN else [])):
                view = self.open(cik, company=record)
                rows = {row["name"]: row["drawn"] for row in view.rows}
                for name in handed:
                    plot, drawn = _plot_of(record, name), rows[_plain(name)]
                    self.assertEqual(
                        (drawn["says"], drawn["line"], drawn["height"]),
                        ("", plot["line"], plot["height"]))
                    self.assertEqual(drawn["places"], [
                        {"stands": True, "steps": place["steps"],
                         "below": place["below"]}
                        if place["state"] == "stands" else {"stands": False}
                        for place in plot["places"]])

    def test_a_place_is_taken_as_handed_whatever_the_figure_says(self):
        # Each place is at odds with its figure, which is no number at all.
        places = [{"state": "stands", "steps": 3, "below": True},
                  {"state": "stands", "steps": 7, "below": False}]
        view = self.open(company=_company(
            _ONE, ["2000", "2001"],
            _series("gross_margin", "invented and no number", "-9"),
            plots={"gross_margin": _plot(5, 31, places)}))
        drawn = view.rows[0]["drawn"]
        self.assertEqual((drawn["line"], drawn["height"]), (5, 31))
        self.assertEqual(
            [(place["steps"], place["below"]) for place in drawn["places"]],
            [(3, True), (7, False)])

    def test_what_is_not_drawn_says_why_in_the_engine_s_words(self):
        for cik, said in _UNDRAWN_SAYS.items():
            view = self.open(cik)
            rows = {row["name"]: row for row in view.rows}
            for name, says in said.items():
                row = rows[_plain(name)]
                self.assertEqual(row["drawn"], {"says": says, "places": []})
                self.assertEqual(len(row["cells"]), len(view.years))

    def test_no_part_but_the_trends_has_a_drawing(self):
        # How a figure of another part is drawn cannot even be looked into.
        view = self.open(_DRAWN)
        for part in view_company.PARTS:
            view.turnTo(part)
            for row in view.rows:
                self.assertIs("drawn" in row, part == _TRENDS)

    def test_the_engine_is_asked_for_the_steps_the_model_was_set_to(self):
        engine = _Engine()
        view = view_company.View(catalogue=_catalogue(), ask=engine.ask)
        for steps in (7, 31):
            view.steps = steps
            view.pick({"company": _filer(_ONE)})
        view.askAgain()
        self.assertEqual(engine.steps, [7, 31, 31])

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

    def test_a_figure_picked_is_handed_on_as_the_engine_gave_it(self):
        view = self.open()
        handed = []
        view.figurePicked.connect(lambda *told: handed.append(told))
        for name in _METRICS:
            for year in (_LAST - 2, _LAST):
                outcome = _handed(_COMPANIES[_LONG][-1], name, _EIGHTEEN[year])
                view.explain(name, f"{_EIGHTEEN[year]}-12-31")
                self.assertEqual(handed.pop(), (
                    name, outcome, f"{_EIGHTEEN[year]}-12-31",
                    _COMPANIES[_LONG][0]))
                self.assertIs(view.explaining, True)
        view.putAway()
        self.assertIs(view.explaining, False)
        self.assertEqual(handed, [])

    def test_dividend_safety_is_its_measures_and_no_verdict(self):
        view = self.open(_PRICE)
        view.turnTo(_DIVIDENDS)
        self.assertEqual(len(view.rows), 13)
        self.assertEqual(view.says, "")
        for row in view.rows:
            self.assertEqual(set(row), {"name", "metric", "cells"})


class _PageTest(unittest.TestCase):
    """What each test of the page drawn is made with."""

    MODE = Qt.ColorScheme.Light
    # How many times the height it opens at the window has. It is set before
    # the window is shown, and the page takes its height from the window's, so
    # no later word of the window's size changes what a test stands on.
    WINDOWS_TALL = 1
    # Its width, where it is not the one it opens at.
    WINDOWS_WIDE = None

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
        self.account = self.explainer()
        self.view = window.load(self.ranked, self.model, self.account)
        errors = [error.toString() for error in self.view.errors()]
        self.assertEqual(errors, [], "\n".join(errors))
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        self.look = self.view.rootObject().findChild(QObject, "look")
        self.assertTrue(self.look.setProperty("mode", self.MODE.value))
        self.view.resize(
            self.WINDOWS_WIDE or self.view.width(),
            self.WINDOWS_TALL * self.view.height())
        self.ranked.show(_listed())
        self.page = self.found("viewCompany")
        self.table = self.found("table")
        self.view.show()
        self.settle()

    def explainer(self):
        """What a figure picked is explained by, where there is one."""
        return None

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

    def fold(self, away=True):
        """Folds the names of the views away, or back into sight, and waits
        until the room the years have changes no more."""
        _press(self.view, self.found("fold"))
        to = 0 if away else self.look.property("namesRoom")
        self.turn_until(
            lambda: self.found("side").width() == to,
            "the names never came to rest")

    def assert_years_go_by_degrees(self):
        """Leads the table from its first place to its last, a pixel at a time.
        At each, every text and every shape of a year seen at all stands within
        what is left of that year's own place in the room, and so neither past
        an edge nor over another year's. Gives the largest step that how much
        of a year is seen takes."""
        self.found("figures").setProperty("atLast", False)
        begins, ends = self.across(self.found("yearsBed"))
        room = ends - begins
        heads = [title.parentItem() for title in self.titles()]
        places = [(head.x(), head.x() + head.width()) for head in heads]
        columns = list(zip(*(
            _named(row, name) for row in self.rows()
            for name in ("year", "plot") if _named(row, name))))
        texts = [[title, *(text for item in items for text in _texts(item)
                           if text.property("text"))]
                 for title, items in zip(self.titles(), columns, strict=True)]
        shapes = [[shape for item in items for shape in _shapes(item)]
                  for items in columns]
        # Where the keys lead the table: each year at the one edge, or the
        # other.
        stops = [at for left, right in places for at in (left, right - room)]
        ways = []
        for left, right in places:
            past = [at - left for at in stops if at - left >= 1]
            over = [right - room - at for at in stops
                    if right - room - at >= 1]
            ways.append((min([right - left, *past]),
                         min([right - left, *over])))
        most = self.table.property("contentWidth") - self.table.width()
        largest, partly, before = 0, set(), None
        for at in [*range(int(most) + 1), most]:
            self.table.setProperty("contentX", at)
            now = []
            for number, (head, (left, right)) in enumerate(
                    zip(heads, places)):
                seen = head.opacity()
                now.append(seen)
                for item in columns[number]:
                    self.assertEqual(item.opacity(), seen)
                if right - left > room:
                    self.assertEqual(seen, 1)
                    self.assertEqual(
                        self.across(head), (begins + left - at,
                                            begins + right - at))
                    continue
                whole = left >= at and right <= at + room
                if whole:
                    self.assertEqual(seen, 1)
                elif any(abs(at - stop) < _NOTHING for stop in stops):
                    self.assertAlmostEqual(seen, 0)
                if before:
                    step = abs(seen - before[number])
                    largest = max(largest, step)
                    self.assertLessEqual(
                        step, 2 / min(ways[number]) + _NOTHING)
                if not seen:
                    continue
                if not whole:
                    partly.add(number)
                    self.assertLess(seen, 1)
                edges = (max(begins, begins + left - at),
                         min(ends, begins + right - at))
                for item in columns[number]:
                    self.assertAlmostEqual(
                        self.across(item)[0], edges[0], delta=_NOTHING)
                    self.assertAlmostEqual(
                        self.across(item)[1], edges[1], delta=_NOTHING)
                for item in texts[number] + shapes[number]:
                    from_, to = self.across(item)
                    if from_ < edges[0] - _NOTHING or to > edges[1] + _NOTHING:
                        self.fail(
                            f"{item.objectName()} at {at}: {from_} to {to} is "
                            f"past {edges}")
                # A column of a drawing is as tall as it ever is.
                for shape in shapes[number]:
                    self.assertAlmostEqual(
                        shape.mapRectToScene(shape.boundingRect()).height(),
                        shape.height(), delta=_NOTHING)
            before = now
        # Every year that the room does not hold at each place was met so.
        self.assertEqual(partly, {
            number for number, (left, right) in enumerate(places)
            if right - left <= room
            and (left <= most - 1 or right >= room + 1)})
        return largest

    def assert_unlike_years_are_never_cut(self, wider_than_the_room):
        self.open(_WIDE)
        for folded in (False, True):
            if folded:
                self.fold()
            for part in view_company.PARTS:
                self.go_to(part)
                with self.subTest(part=part, folded=folded):
                    self.assertGreater(self.assert_years_go_by_degrees(), 0)
                    widths = {title.parentItem().width()
                              for title in self.titles()}
                    self.assertGreater(len(widths), 1)
                    if not folded:
                        self.assertIs(
                            max(widths) > self.found("yearsBed").width(),
                            wider_than_the_room)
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

    def facts(self):
        said = []
        for fact in _named(self.page, "fact"):
            (label,) = _says(fact, "label")
            (text,) = _says(fact, "said") + _says(fact, "figure")
            said.append((label, text))
        return said


class CompanyTest(_PageTest):
    """The page in the light mode, in a window tall enough for every row."""

    WINDOWS_TALL = 5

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
                    _TRENDS: [view_company.HOW_DRAWN]}.get(part, []))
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
        # With no account to show, nothing is picked by a row, a date or a
        # figure.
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

    def drawn(self, company):
        """Each figure of the trends with its row, its plots, and what was
        handed of how it is drawn."""
        return [
            (name, row, _named(row, "plot"), _plot_of(company, name))
            for name, row in zip(
                view_company.HEADINGS[_TRENDS], self.rows(), strict=True)]

    def assert_stands(self, plot, place, handed):
        """Holds one year of a drawing to the place handed: as many steps
        tall, on the side of the line, and the line as many from the foot."""
        (zero,) = _named(plot, "zero")
        self.assertEqual(plot.height(), self.look.property("trendPlotHeight"))
        self.assertAlmostEqual(
            (plot.height() - zero.y()) * handed["height"],
            plot.height() * handed["line"])
        self.assertEqual((zero.width(), zero.height()),
                         (plot.width(), self.look.property("rule")))
        columns, marks = _named(plot, "column"), _named(plot, "mark")
        if place["state"] != "stands":
            (mark,) = marks
            self.assertEqual(columns, [])
            self.assertEqual(
                (mark.width(), mark.height()),
                (self.look.property("trendMark"),) * 2)
            top = mark.mapToItem(zero, QPointF(0, 0)).y()
            self.assertLess(top, 0)
            self.assertGreater(top + mark.height(), zero.height())
            return
        (column,) = columns
        self.assertEqual(marks, [])
        self.assertEqual(
            column.width(), self.look.property("trendColumnWidth"))
        self.assertAlmostEqual(
            column.height() * handed["height"],
            plot.height() * place["steps"])
        begins, ends = column.y(), column.y() + column.height()
        self.assertAlmostEqual(begins if place["below"] else ends, zero.y())
        self.assertGreaterEqual(begins, -_HALF_A_PIXEL)
        self.assertLessEqual(ends, plot.height() + _HALF_A_PIXEL)

    def test_each_column_stands_the_steps_handed_from_the_zero_line(self):
        met = set()
        for cik, closes in ((_LONG, _EIGHTEEN), (_DRAWN, _FIVE),
                            (_WIDE, _FIVE), (_ONE, _FIVE[-1:]),
                            (_ONE_BELOW, _FIVE[-1:])):
            self.open(cik)
            for name, row, plots, handed in self.drawn(_COMPANIES[cik][-1]):
                if name in _UNDRAWN_SAYS.get(cik, {}):
                    continue
                with self.subTest(cik=cik, name=name):
                    self.assertEqual(_named(row, "undrawn"), [])
                    self.assertEqual(len(plots), len(closes))
                    for plot, place in zip(
                            plots, handed["places"], strict=True):
                        self.assert_stands(plot, place, handed)
                    met.add((len(closes), *sorted({
                        "absent" if place["state"] != "stands"
                        else "zero" if not place["steps"]
                        else "below" if place["below"] else "above"
                        for place in handed["places"]})))
        self.assertLessEqual({
            (5, "above"), (5, "below"), (5, "zero"),
            (5, "above", "below", "zero"), (5, "above", "absent"),
            (5, "absent", "below"), (5, "above", "absent", "below"),
            (1, "above"), (1, "below"), (1, "zero")}, met)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_drawing_is_seen_as_it_stands(self):
        """The picture itself, read along the middle of each column."""
        self.open(_DRAWN)
        ground, column_ink, mark_ink = (
            self.look.property(name)
            for name in ("ground", "columnInk", "absentInk"))
        image = self.view.grabWindow()
        seen = set()
        for name, _, plots, handed in self.drawn(_COMPANIES[_DRAWN][-1]):
            for plot, place in zip(
                    plots, handed["places"] if plots else (), strict=True):
                if plot.opacity() != 1:
                    continue
                at = plot.mapRectToScene(plot.boundingRect())
                x = int(at.right() - self.look.property("signRoom")
                        - self.look.property("trendColumnWidth") / 2)
                line = _named(plot, "zero")[0].mapToScene(QPointF(0, 0)).y()
                drawn = {
                    side: [
                        y for y in (range(round(at.top()), round(line))
                                    if side == "above" else
                                    range(round(line) + 1,
                                          round(at.bottom()) + 1))
                        if image.pixelColor(x, y) != ground]
                    for side in ("above", "below")}
                with self.subTest(name=name, place=place):
                    if place["state"] != "stands":
                        seen.add("mark")
                        for ys in drawn.values():
                            self.assertLess(
                                len(ys), self.look.property("trendMark"))
                        self.assertEqual(
                            image.pixelColor(x, round(line) - 1), mark_ink)
                        continue
                    tall = (at.height() * place["steps"] / handed["height"])
                    side, other = (("below", "above") if place["below"]
                                   else ("above", "below"))
                    self.assertEqual(drawn[other], [])
                    self.assertAlmostEqual(len(drawn[side]), tall, delta=1.5)
                    if place["steps"]:
                        seen.add(side)
                        middle = drawn[side][len(drawn[side]) // 2]
                        self.assertEqual(
                            image.pixelColor(x, middle), column_ink)
        self.assertEqual(seen, {"above", "below", "mark"})

    def test_a_series_with_no_drawing_says_why_and_keeps_its_figures(self):
        self.open(_DRAWN)
        begins, ends = self.across(self.found("yearsBed"))
        for name, row, plots, _ in self.drawn(_COMPANIES[_DRAWN][-1]):
            with self.subTest(name=name):
                says = _UNDRAWN_SAYS[_DRAWN].get(name)
                self.assertEqual(
                    _says(row, "undrawn"), [says] if says else [])
                self.assertEqual(len(plots), 0 if says else len(_FIVE))
                if not says:
                    continue
                # No empty frame, and no line of zero.
                for part in ("column", "zero", "mark"):
                    self.assertEqual(_named(row, part), [])
                (text,) = _named(row, "undrawn")
                self.assertGreaterEqual(self.across(text)[0], begins)
                self.assertLessEqual(self.across(text)[1], ends)
                foot = text.mapToScene(QPointF(0, text.height())).y()
                for cell, year in zip(
                        _named(row, "year"), _FIVE, strict=True):
                    self.assertGreaterEqual(
                        cell.mapToScene(QPointF(0, 0)).y(), foot)
                    held = _handed(_COMPANIES[_DRAWN][-1], name, year)
                    shown = held is not None and held["state"] == "value"
                    self.assertEqual(
                        _says(cell, "figure"),
                        [held["figure"]["shorter"]] if shown else [])
                    self.assertEqual(
                        _says(cell, "because"),
                        [] if shown else [view_company.NOT_HELD]
                        if held is None else [_NO_FIGURE_SAYS])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_column_stands_over_its_figure_and_ends_at_its_edge(self):
        for cik in (_LONG, _DRAWN, _WIDE):
            self.open(cik)
            for _, row, plots, _ in self.drawn(_COMPANIES[cik][-1]):
                if not plots:
                    continue
                edges = [self.across(title)[1] for title in self.titles()]
                for plot, cell, edge in zip(
                        plots, _named(row, "year"), edges, strict=True):
                    self.assertEqual(self.across(plot), self.across(cell))
                    foot = plot.mapToScene(QPointF(0, plot.height())).y()
                    (text, *_) = (_named(cell, "figure")
                                  + _named(cell, "because"))
                    begins = text.mapToScene(QPointF(0, 0)).y()
                    self.assertGreater(begins, foot)
                    self.assertLess(
                        begins, foot + self.look.property("rowHeight"))
                    for column in _named(plot, "column"):
                        self.assertAlmostEqual(self.across(column)[1], edge)
                        self.assertGreater(
                            self.across(column)[0], self.across(plot)[0])

    def test_no_figure_and_nothing_held_are_told_apart_by_their_words(self):
        self.open(_DRAWN)
        row = self.row("current_ratio")
        self.assertEqual(
            [_says(cell, "because") for cell in _named(row, "year")],
            [[view_company.NOT_HELD], [], [_NO_FIGURE_SAYS], [],
             [view_company.NOT_HELD]])
        self.assertEqual(
            [len(_named(plot, "mark")) for plot in _named(row, "plot")],
            [1, 0, 1, 0, 1])
        # A zero has its character, and neither a mark nor a column to see.
        row = self.row("interest_coverage")
        self.assertEqual(_says(row, "figure"), ["0"] * 5)
        self.assertEqual(_named(row, "mark"), [])
        self.assertEqual(
            [column.height() for column in _named(row, "column")], [0] * 5)

    def test_a_drawing_has_square_corners_and_the_look_s_colours(self):
        self.open(_DRAWN)
        for name, colour in (("column", "columnInk"), ("zero", "ruleInk"),
                             ("mark", "absentInk")):
            shapes = _named(self.table, name)
            self.assertGreater(len(shapes), 0)
            for shape in shapes:
                self.assertEqual(shape.property("radius"), 0, name)
                self.assertEqual(
                    shape.property("color"), self.look.property(colour), name)

    def test_a_column_is_as_tall_whatever_is_in_sight(self):
        self.open()

        def heights():
            return [column.height() for column in _named(self.table, "column")]

        stood = heights()
        self.assertGreater(len(set(stood)), 2)
        self.found("figures").setProperty("atLast", False)
        self.table.setProperty("contentX", 0)
        self.settle()
        self.assertEqual(heights(), stood)
        _press(self.view, self.found("fold"))
        self.turn_until(
            lambda: self.found("side").width() == 0,
            "the names were never folded away")
        self.assertEqual(heights(), stood)

    def test_no_other_part_has_a_drawing(self):
        self.open(_DRAWN)
        for part in view_company.PARTS:
            self.go_to(part)
            for name in ("plot", "column", "zero", "mark", "undrawn"):
                self.assertIs(
                    bool(_named(self.table, name)), part == _TRENDS, part)

    def test_the_engine_is_asked_for_the_look_s_count_of_steps(self):
        self.open(_FAILING)
        _press(self.view, _named(self.page, "again")[0])
        self.assertEqual(
            self.engine.steps, [self.look.property("trendSteps")] * 2)
        self.assertEqual(self.look.property("trendSteps"), _STEPS)

    def test_a_year_goes_from_sight_by_degrees_and_is_never_cut(self):
        for cik, closes in ((_LONG, _EIGHTEEN), (_CHANGED, _FIVE)):
            self.open(cik)
            for folded in (False, True):
                if folded:
                    self.fold()
                for part in view_company.PARTS:
                    self.go_to(part)
                    with self.subTest(cik=cik, part=part, folded=folded):
                        largest = self.assert_years_go_by_degrees()
                        self.assertLessEqual(largest, _A_STEP_OF_SEEING)
                        # Folded, the room holds all five of the few.
                        self.assertIs(
                            largest > 0, closes is _EIGHTEEN or not folded)
            self.fold(away=False)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_years_of_unlike_widths_are_never_cut(self):
        self.assert_unlike_years_are_never_cut(wider_than_the_room=False)

    def test_how_a_year_goes_tells_nothing_of_its_figures(self):
        gone = []
        for cik in (_PRICE, _DRAWN):
            self.open(cik)
            self.found("figures").setProperty("atLast", False)
            heads = [title.parentItem() for title in self.titles()]
            places = []
            for at in range(int(heads[0].width())):
                self.table.setProperty("contentX", at)
                places.append([(head.opacity(), self.across(head))
                               for head in heads])
            gone.append(places)
        self.assertEqual(gone[0], gone[1])

    def test_a_year_partly_gone_is_drawn_clear_of_the_edges(self):
        """The picture itself: a year at each edge is drawn, paler than it is
        whole, and nothing of it touches the edge."""
        self.open(part=_SCORES)
        self.found("figures").setProperty("atLast", False)
        begins, ends = map(round, self.across(self.found("yearsBed")))
        ground = self.look.property("ground")
        width = round(self.titles()[0].parentItem().width())
        cells = [(number, cell) for row in self.rows()
                 for number, cell in enumerate(_named(row, "year"))]
        drawn = set()
        for share in (0.1, 0.3, 0.5, 0.7):
            self.table.setProperty("contentX", width + round(share * width))
            image = self.view.grabWindow()
            for number, cell in cells:
                if not 0 < cell.opacity() < 1:
                    continue
                at = cell.mapRectToScene(cell.boundingRect()).toAlignedRect()
                # Less the rule between two rows.
                inked = [x for x in range(at.left(), at.right() + 1)
                         if any(image.pixelColor(x, y) != ground
                                for y in range(at.top() + 1, at.bottom() - 2))]
                if inked:
                    drawn.add((share, number == 1))
                    self.assertGreater(min(inked), begins)
                    self.assertLess(max(inked), ends - 1)
        self.assertLessEqual({(0.1, True), (0.3, True), (0.7, False)}, drawn)

    def test_what_is_on_a_row_s_line_stays_on_it_as_a_year_goes(self):
        self.open()
        self.found("figures").setProperty("atLast", False)
        (closes,) = _named(self.found("dates"), "closes")
        met = 0
        for part in view_company.PARTS:
            self.go_to(part)
            for at in range(0, 200, 20):
                self.table.setProperty("contentX", at)
                for title in self.titles():
                    self.assertAlmostEqual(
                        self.line_of(title), self.line_of(closes),
                        delta=_HALF_A_PIXEL)
                for row in self.rows():
                    (name,) = _named(row, "measure")
                    for cell in _named(row, "year"):
                        met += 0 < cell.opacity() < 1
                        first = (_named(cell, "figure")
                                 + _named(cell, "because"))[0]
                        self.assertAlmostEqual(
                            self.line_of(first), self.line_of(name),
                            delta=_HALF_A_PIXEL)
        self.assertGreater(met, 0)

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


class NarrowWindowTest(_PageTest):
    """The page in a window so narrow that the widest years are wider than the
    room they move in. Such a year is always shown, as it stands."""

    WINDOWS_WIDE = 900

    def test_a_year_wider_than_the_room_is_shown_and_no_other_is_cut(self):
        self.assert_unlike_years_are_never_cut(wider_than_the_room=True)


class NarrowWindowInTheDarkTest(NarrowWindowTest):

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


# The rows of each part by their names, and the presses and the names of views
# that the frame leads through before the page.
_ROWS = {_STATEMENTS: [_plain(name) for name in _CONCEPTS],
         **{part: [_plain(name) for name in names]
            for part, names in view_company.HEADINGS.items()}}
_FRAME = ["fold", "toOtherMode", "toList", "toCompany", "toAccount",
          "toMadeUnder", "toUpdate", "toShortlist"]
_FOLDED = _FRAME[:2]
_PRESSES = (Qt.Key.Key_Space, Qt.Key.Key_Return, Qt.Key.Key_Enter)
_CONTROL = Qt.KeyboardModifier.ControlModifier
# As a system with no screen gives them, and by the names of the keys.
_TO_THE_START = ((Qt.Key.Key_Home, _CONTROL),
                 (Qt.Key.Key_Home, Qt.KeyboardModifier.NoModifier))
_TO_THE_END = ((Qt.Key.Key_End, _CONTROL),
               (Qt.Key.Key_End, Qt.KeyboardModifier.NoModifier))
# A company of many years and one of few.
_OF_MANY_AND_FEW = ((_LONG, _EIGHTEEN), (_PRICE, _FIVE))
# How much less than it opens at a window is, so that it holds no row whole.
_LESS_TALL = 300
# More presses than any way through a part takes.
_NEVER_ENDS = 400


class KeyboardTest(_PageTest):
    """The page worked from the keyboard, in the light mode and in a window as
    high as it opens."""

    # Each wait has a loop of its own: one that tells the application to quit
    # closes the window, and Qt finds no key of the system's in a closed one.
    def settle(self):
        loop = QEventLoop()
        QTimer.singleShot(_SETTLE_MS, loop.quit)
        loop.exec()
        self.draw()

    def turn_until(self, holds, what):
        until = time.monotonic() + _GIVE_UP_AFTER_MS / 1000
        while not holds() and time.monotonic() < until:
            loop = QEventLoop()
            QTimer.singleShot(_LOOK_EVERY_MS, loop.quit)
            loop.exec()
        self.assertTrue(holds(), what)
        self.draw()

    def draw(self):
        self.assertFalse(self.view.grabWindow().isNull())

    def strike(self, key, held=Qt.KeyboardModifier.NoModifier):
        _strike(self.view, key, held)
        self.draw()

    def keyed(self):
        """The one thing in sight that is underlined, by its words, after
        holding that it stands whole in the window and has the keyboard."""
        whole = self.view.contentItem()
        (text,) = [text for text in _texts(whole)
                   if text.property("text")
                   and text.property("font").underline()]
        at = text.mapRectToScene(text.boundingRect())
        self.assertTrue(
            whole.boundingRect().contains(at), text.property("text"))
        self.assertTrue(self.view.activeFocusItem().isVisible())
        if text.objectName() == "measure":
            self.assertIs(
                self.view.activeFocusItem(), self.found("tableKeys"))
            begins, ends = self.down(self.table)
            self.assertGreaterEqual(at.top(), begins - _HALF_A_PIXEL)
            self.assertLessEqual(at.bottom(), ends + _HALF_A_PIXEL)
        return text.property("text")

    def lead_to(self, words, way):
        """Strikes Tab, or Shift with it, until the keyboard is on one of
        these, and gives up once round."""
        for _ in range(len(_FRAME) + len(view_company.PARTS) + 2):
            if self.keyed() in words:
                return
            self.strike(way)
        self.fail(f"the keyboard never came to {words}")

    def down(self, item):
        """Where an item begins and ends, down the window."""
        at = item.mapRectToScene(item.boundingRect())
        return at.top(), at.bottom()

    def part(self, name):
        (press,) = [press for press in _named(self.page, "part")
                    if press.property("words") == name]
        return press

    def entry(self, name):
        """A row, with the heading over it where one stands there."""
        return self.named_row(name).parentItem()

    def named_row(self, name):
        (row,) = [row for row in self.rows()
                  if _says(row, "measure") == [name]]
        return row

    def to_table(self):
        self.found("tableKeys").forceActiveFocus()
        self.draw()

    def assert_whole(self, name):
        """A row, with its heading, stands whole in sight."""
        begins, ends = self.down(self.table)
        above, under = self.down(self.entry(name))
        self.assertGreaterEqual(above, begins - _HALF_A_PIXEL, name)
        self.assertLessEqual(under, ends + _HALF_A_PIXEL, name)

    def assert_led_round(self, names, of_the_page):
        """Tab leads through these and no more, and round to the first again,
        and back the other way, however Tab is set to stop."""
        hints = self.app.styleHints()
        self.addCleanup(hints.setTabFocusBehavior, hints.tabFocusBehavior())
        path = [self.found(name).property("words") for name in names]
        path += of_the_page
        for behaviour in (Qt.TabFocusBehavior.TabFocusTextControls,
                          Qt.TabFocusBehavior.TabFocusAllControls):
            hints.setTabFocusBehavior(behaviour)
            for way, expected in (
                    (Qt.Key.Key_Tab, path),
                    (Qt.Key.Key_Backtab, path[:1] + path[:0:-1])):
                with self.subTest(behaviour=behaviour, way=way):
                    self.found("fold").forceActiveFocus()
                    led = []
                    for _ in range(len(path) + 1):
                        led.append(self.keyed())
                        _strike(self.view, way)
                    self.assertEqual(led, expected + path[:1])

    def test_tab_leads_through_the_page_as_it_is_read_and_round_again(self):
        parts = list(view_company.PARTS)
        _press(self.view, self.found("toCompany"))
        self.turn_to("companyPlace", "listPlace")
        self.assert_led_round(_FRAME, [])

        for cik, _ in _OF_MANY_AND_FEW:
            self.pick(cik)
            # Being read, it has no row yet.
            self.assert_led_round(_FRAME, parts)
            self.end(_COMPANIES[cik][-1])
            for part in parts:
                self.go_to(part)
                with self.subTest(cik=cik, part=part):
                    self.assert_led_round(
                        _FRAME, [*parts, _ROWS[part][0]])
        _press(self.view, self.found("fold"))
        self.assert_led_round(_FOLDED, [*parts, _ROWS[parts[-1]][0]])
        self.turn_until(
            lambda: not self.found("side").isVisible(), "side")
        self.assert_led_round(_FOLDED, [*parts, _ROWS[parts[-1]][0]])
        _press(self.view, self.found("fold"))
        self.turn_until(
            lambda: self.found("side").width()
            == self.look.property("namesRoom"), "side")
        _press(self.view, self.found("toList"))
        self.assert_led_round_leaves_out(parts)
        self.turn_to("listPlace", "companyPlace")
        self.pick(_FAILING)
        for cik, more in ((_FAILING, [view_company.ASK_AGAIN]),
                          (_GONE, []), (_NO_YEARS, [])):
            self.model.pick({"company": _filer(cik)})
            self.end(_COMPANIES[cik][-1])
            with self.subTest(cik=cik):
                self.assert_led_round(_FRAME, [*parts, *more])
        self.assertEqual(self.said_by_the_qml(), [])

    def assert_led_round_leaves_out(self, words):
        """No stop of a page that is going from sight is led to."""
        self.assertTrue(self.page.isVisible())
        self.found("fold").forceActiveFocus()
        for _ in range(2 * len(_FRAME)):
            _strike(self.view, Qt.Key.Key_Tab)
            self.assertNotIn(
                self.view.activeFocusItem().property("words"), words)
            self.assertIsNot(
                self.view.activeFocusItem(), self.found("tableKeys"))

    def test_each_part_is_opened_by_its_name_and_keeps_the_keyboard(self):
        for cik, _ in _OF_MANY_AND_FEW:
            self.open(cik, _STATEMENTS)
            self.part(_STATEMENTS).forceActiveFocus()
            parts = view_company.PARTS[1:] + view_company.PARTS[:1]
            for part, key in zip(parts, _PRESSES * 2):
                with self.subTest(cik=cik, part=part, key=key):
                    self.lead_to([part], Qt.Key.Key_Backtab)
                    self.assertFalse(self.part(part).property("chosen"))
                    _key(self.view, QEvent.Type.KeyPress, key)
                    self.assertEqual(self.part(part).opacity(),
                                     self.look.property("held"))
                    _key(self.view, QEvent.Type.KeyRelease, key)
                    self.settle()
                    self.assertTrue(self.part(part).property("chosen"))
                    self.assertEqual(self.keyed(), part)
                    self.assertEqual(
                        _says(self.table, "measure"), _ROWS[part])
                    self.lead_to(_ROWS[part], Qt.Key.Key_Tab)
                    self.assertEqual(self.keyed(), _ROWS[part][0])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_up_and_down_lead_from_row_to_row_and_pass_over_headings(self):
        for cik, _ in _OF_MANY_AND_FEW:
            self.open(cik)
            for part in view_company.PARTS:
                self.go_to(part)
                names = _ROWS[part]
                years = self.table.property("contentX")
                with self.subTest(cik=cik, part=part):
                    self.to_table()
                    self.assertEqual(self.keyed(), names[0])
                    self.strike(Qt.Key.Key_Up)
                    for name in names + names[-1:]:
                        self.assertEqual(self.keyed(), name)
                        self.assert_whole(name)
                        self.strike(Qt.Key.Key_Down)
                    self.assertEqual(self.keyed(), names[-1])
                    for name in names[-2::-1] + names[:1]:
                        # A key held down goes on from row to row.
                        _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Up,
                             repeats=True)
                        self.draw()
                        self.assertEqual(self.keyed(), name)
                        self.assert_whole(name)
                    self.assertEqual(self.table.property("contentY"), 0)
                    self.assertEqual(self.table.property("contentX"), years)
                    self.assertEqual(self.engine.asked[-1], cik)
        self.assertEqual(self.said_by_the_qml(), [])

    def assert_no_year_in_part(self):
        """Gives the years in sight, each of which stands whole in the room,
        and holds that no other is drawn."""
        begins, ends = self.across(self.found("yearsBed"))
        shown = []
        for title in self.titles():
            head = title.parentItem()
            left, right = self.across(head)
            whole = (left >= begins - _HALF_A_PIXEL
                     and right <= ends + _HALF_A_PIXEL)
            self.assertEqual(head.opacity(), 1 if whole else 0)
            if whole:
                shown.append(title.property("text")[:4])
        return shown

    def test_left_and_right_move_the_years_by_one(self):
        for cik, closes in _OF_MANY_AND_FEW:
            self.open(cik)
            for part in view_company.PARTS:
                self.go_to(part)
                with self.subTest(cik=cik, part=part):
                    self.to_table()
                    self.strike(Qt.Key.Key_Down)
                    shown = self.assert_no_year_in_part()
                    count = len(shown)
                    self.assertGreater(count, 1)
                    self.assertLess(count, len(closes))
                    last = len(closes) - count
                    self.assertEqual(shown, closes[last:])
                    for key, firsts in (
                            (Qt.Key.Key_Left,
                             [*range(last - 1, -1, -1), 0]),
                            (Qt.Key.Key_Right,
                             [*range(1, last + 1), last])):
                        for first in firsts:
                            self.strike(key)
                            self.assertEqual(
                                self.assert_no_year_in_part(),
                                closes[first:first + count])
                            # The row stays as the years move.
                            self.assertEqual(self.keyed(), _ROWS[part][1])
                    self.assertIs(self.table.property("atXEnd"), True)
                    self.assertIs(
                        self.found("figures").property("atLast"), True)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_years_of_other_widths_each_come_into_sight(self):
        self.open(_WIDE)
        for part in view_company.PARTS:
            self.go_to(part)
            with self.subTest(part=part):
                self.to_table()
                for key in (Qt.Key.Key_Left, Qt.Key.Key_Right):
                    seen = set(self.assert_no_year_in_part())
                    for _ in _FIVE:
                        self.strike(key)
                        shown = self.assert_no_year_in_part()
                        self.assertGreater(len(shown), 0)
                        # Never more than one that was not yet seen.
                        self.assertLessEqual(len(set(shown) - seen), 1)
                        seen |= set(shown)
                    self.assertEqual(seen, set(_FIVE))

    def test_one_year_is_moved_nowhere_and_the_years_stay_where_led(self):
        self.open(_ONE)
        self.to_table()
        for key in (Qt.Key.Key_Left, Qt.Key.Key_Right):
            self.strike(key)
            self.assertEqual(self.assert_no_year_in_part(), _FIVE[-1:])
            self.assertEqual(self.table.property("contentX"), 0)
        # Another part is shown at the years led to, and another company at
        # its last.
        self.open(_LONG)
        self.to_table()
        for _ in range(3):
            self.strike(Qt.Key.Key_Left)
        shown = self.assert_no_year_in_part()
        self.assertNotIn(_EIGHTEEN[-1], shown)
        self.go_to(_SCORES)
        self.assertEqual(self.assert_no_year_in_part(), shown)
        self.open(_PRICE)
        self.assertIn(_FIVE[-1], self.assert_no_year_in_part())
        self.assertIs(self.table.property("atXEnd"), True)

    def test_keys_lead_to_the_first_row_and_to_the_last(self):
        for cik, _ in _OF_MANY_AND_FEW:
            self.open(cik)
            for part in view_company.PARTS:
                self.go_to(part)
                self.to_table()
                for to_end, to_start in zip(_TO_THE_END, _TO_THE_START):
                    with self.subTest(cik=cik, part=part, keys=to_end):
                        self.strike(*to_end)
                        self.assertEqual(self.keyed(), _ROWS[part][-1])
                        self.assert_whole(_ROWS[part][-1])
                        self.assertIs(self.table.property("atYEnd"), True)
                        self.strike(*to_start)
                        self.assertEqual(self.keyed(), _ROWS[part][0])
                        self.assertEqual(self.table.property("contentY"), 0)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_page_down_or_up_passes_no_row_that_was_not_in_sight(self):
        for cik, _ in _OF_MANY_AND_FEW:
            self.open(cik)
            for part in view_company.PARTS:
                self.go_to(part)
                self.to_table()
                names = _ROWS[part]
                for key, end in ((Qt.Key.Key_PageDown, names[-1]),
                                 (Qt.Key.Key_PageUp, names[0])):
                    with self.subTest(cik=cik, part=part, key=key):
                        self.assert_pages(key, end, names)
        self.assertEqual(self.said_by_the_qml(), [])

    def assert_pages(self, key, end, names):
        down = key == Qt.Key.Key_PageDown
        for pages in range(_NEVER_ENDS):
            if self.keyed() == end:
                break
            was = names.index(self.keyed())
            in_sight = self.rows_whole(names)
            stood = self.table.property("contentY")
            # A key held down goes on.
            _key(self.view, QEvent.Type.KeyPress, key, repeats=pages > 0)
            self.draw()
            now = names.index(self.keyed())
            self.assertGreater((now - was) * (1 if down else -1), 0)
            farthest = (max if down else min)(
                map(names.index, in_sight), default=was)
            self.assertEqual(
                abs(now - was), max(1, abs(farthest - was)))
            self.assert_whole(names[now])
            if not self.table.property("atYEnd" if down else "atYBeginning"):
                edge = 0 if down else 1
                self.assertAlmostEqual(
                    self.down(self.entry(names[now]))[edge],
                    self.down(self.table)[edge], delta=_HALF_A_PIXEL)
                self.assertGreater(
                    (self.table.property("contentY") - stood)
                    * (1 if down else -1), 0)
        _key(self.view, QEvent.Type.KeyRelease, key)
        self.assertEqual(self.keyed(), end)
        self.assertGreater(pages, 1)
        self.assertLess(pages, len(names))
        self.strike(key)
        self.assertEqual(self.keyed(), end)

    def rows_whole(self, names):
        begins, ends = self.down(self.table)
        stand = [self.down(row.parentItem()) for row in self.rows()]
        return [name for name, (above, under) in zip(
                    names, stand, strict=True)
                if above >= begins and under <= ends]

    def test_a_row_higher_than_what_is_in_sight_is_read_to_its_foot(self):
        self.view.resize(
            self.view.width(), self.view.height() - _LESS_TALL)
        self.settle()
        for cik, part, tall in (
                (_LONG, _TRENDS, "net_margin"),
                (_DRAWN, _TRENDS, "gross_margin"),
                (_LONG, _STATEMENTS, "revenue"),
                (_LONG, _SCORES, None), (_LONG, _DIVIDENDS, None),
                (_LONG, _VALUATION, None)):
            self.open(cik, part)
            self.to_table()
            names = _ROWS[part]
            if tall:
                self.assertGreater(
                    self.entry(_plain(tall)).height(), self.table.height())
            for key, back in (
                    (Qt.Key.Key_Down, Qt.Key.Key_Up),
                    (Qt.Key.Key_PageDown, Qt.Key.Key_PageUp)):
                with self.subTest(cik=cik, part=part, key=key):
                    on = self.seen_by(key, lambda: _underlined(self.table)
                                      == names[-1:])
                    back = self.seen_by(
                        back, lambda: self.table.property("contentY") == 0)
                    self.assertIs(self.table.property("atYBeginning"), True)
                    # A row come to shows its name, which stands under its
                    # drawing. What of a drawing is over that is read by the
                    # key that leads back.
                    self.assert_no_gap(
                        on + back if part == _TRENDS else on)
                    self.strike(*_TO_THE_START[0])
        self.assertEqual(self.said_by_the_qml(), [])

    def seen_by(self, key, there):
        """What of the rows comes in sight, from where to where, as a key leads
        on until it moves nothing more."""
        seen = []
        for _ in range(_NEVER_ENDS):
            head = self.table.property("contentY")
            seen.append((head, head + self.table.height()))
            _strike(self.view, key)
            self.draw()
            if self.table.property("contentY") == head and there():
                return seen
        self.fail("it led on without an end")

    def assert_no_gap(self, seen):
        reached = 0
        for begins, ends in sorted(seen):
            self.assertLessEqual(begins, reached + _HALF_A_PIXEL)
            reached = max(reached, ends)
        self.assertAlmostEqual(
            reached, self.table.property("contentHeight"))

    def test_a_row_higher_than_what_is_in_sight_shows_its_name_as_led_to(
            self):
        self.view.resize(
            self.view.width(), self.view.height() - _LESS_TALL)
        self.settle()
        self.open()
        names = _ROWS[_TRENDS]
        self.to_table()
        self.assertEqual(self.keyed(), names[0])
        met = [names[0]]
        for key in (Qt.Key.Key_Down, Qt.Key.Key_Up):
            met = met[-1:]
            for _ in range(_NEVER_ENDS):
                was = self.found("tableKeys").property("row")
                self.strike(key)
                if self.found("tableKeys").property("row") != was:
                    met.append(self.keyed())
                if met[-1] == (names[-1] if key == Qt.Key.Key_Down
                               else names[0]):
                    break
            self.assertEqual(
                met, names if key == Qt.Key.Key_Down else names[::-1])

    def test_tab_leads_to_a_row_in_sight_where_a_pointer_scrolled_away(self):
        for part in view_company.PARTS:
            self.open(_LONG, part)
            with self.subTest(part=part):
                most = (self.table.property("contentHeight")
                        - self.table.height())
                self.table.setProperty("contentY", most / 2)
                self.draw()
                self.to_table()
                keyed = self.keyed()
                self.assertNotEqual(keyed, _ROWS[part][0])
                self.assertEqual(self.table.property("contentY"), most / 2)
                self.assertEqual(keyed, self.rows_whole(_ROWS[part])[0])
                # And a page goes on from what is in sight.
                self.table.setProperty("contentY", 0)
                self.strike(Qt.Key.Key_PageDown)
                self.assertIn(self.keyed(), _ROWS[part][1:9])

    def test_the_row_stays_in_sight_as_the_names_fold_and_it_grows(self):
        self.open(part=_STATEMENTS)
        self.to_table()
        self.strike(*_TO_THE_END[0])
        for _ in range(6):
            self.strike(Qt.Key.Key_Left)
        years = self.table.property("contentX")
        for folded in (True, False):
            _press(self.view, self.found("fold"))
            self.turn_until(
                lambda: (self.found("side").width() == 0) is folded
                and (folded or self.found("side").width()
                     == self.look.property("namesRoom")), "side")
            self.assertEqual(self.keyed(), _ROWS[_STATEMENTS][-1])
            self.assert_whole(_ROWS[_STATEMENTS][-1])
            # The years stay where the keys led them, as where a pointer did.
            self.assertEqual(self.table.property("contentX"), years)
        self.view.resize(self.view.width(), self.view.height() - 100)
        self.settle()
        self.assertEqual(self.keyed(), _ROWS[_STATEMENTS][-1])
        self.assert_whole(_ROWS[_STATEMENTS][-1])

    def presses_of(self, item):
        """Keeps each press of a thing from here on."""
        presses = []
        QObject.connect(item, SIGNAL("pressed()"),
                        lambda: presses.append(item))
        return presses

    def assert_presses_nothing(self, key):
        """A key held down still presses nothing of the page or the frame, and
        the next one does."""
        presses = [self.presses_of(press)
                   for press in (*_named(self.page, "part"),
                                 *map(self.found, _FRAME))]
        asked = len(self.engine.asked)
        on = self.view.activeFocusItem()
        for _ in range(3):
            _key(self.view, QEvent.Type.KeyPress, key, True)
        self.assertEqual(sum(presses, []), [])
        _key(self.view, QEvent.Type.KeyRelease, key)
        self.assertEqual(len(self.engine.asked), asked)
        _strike(self.view, key)
        self.assertEqual(sum(presses, []), [on])

    def test_a_company_that_failed_is_asked_for_again_by_the_keyboard(self):
        for key, part in zip(_PRESSES, view_company.PARTS[1:]):
            with self.subTest(key=key):
                self.open(_FAILING, part)
                asked = len(self.engine.asked)
                self.part(view_company.PARTS[-1]).forceActiveFocus()
                self.strike(Qt.Key.Key_Tab)
                self.assertEqual(self.keyed(), view_company.ASK_AGAIN)
                _key(self.view, QEvent.Type.KeyPress, key)
                self.assertEqual(self.engine.asked[asked:], [_FAILING])
                self.assertEqual(self.keyed(), part)
                self.assert_presses_nothing(key)
                # It fails again, and then lands.
                self.end(_COMPANIES[_FAILING][-1])
                self.assertEqual(self.keyed(), part)
                _press(self.view, _named(self.page, "again")[0])
                self.end(_company(_FAILING, _FIVE))
                self.assertEqual(self.keyed(), part)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_company_in_the_place_of_one_leaves_the_keyboard_in_sight(self):
        for part, key in zip(view_company.PARTS, _PRESSES * 2):
            with self.subTest(part=part, key=key):
                self.open(_LONG, part)
                self.to_table()
                self.strike(Qt.Key.Key_Down)
                _key(self.view, QEvent.Type.KeyPress, key)
                self.model.pick({"company": _filer(_PRICE)})
                self.assertEqual(self.keyed(), part)
                self.assert_presses_nothing(key)
                self.end(_COMPANIES[_PRICE][-1])
                self.assertEqual(self.keyed(), part)
                self.to_table()
                self.assertEqual(self.keyed(), _ROWS[part][0])
        # From a name of a part the keyboard is led nowhere.
        self.part(_SCORES).forceActiveFocus()
        for cik in (_FAILING, _LONG, _GONE, _NO_YEARS):
            self.model.pick({"company": _filer(cik)})
            self.assertEqual(self.keyed(), _SCORES)
            self.end(_COMPANIES[cik][-1])
            self.assertEqual(self.keyed(), _SCORES)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_part_turned_to_by_a_pointer_leaves_the_keyboard_on_a_row(self):
        self.open(_LONG, view_company.PARTS[-1])
        for part in view_company.PARTS:
            with self.subTest(part=part):
                self.to_table()
                self.strike(*_TO_THE_END[0])
                self.go_to(part)
                self.assertEqual(self.keyed(), _ROWS[part][0])
                self.assertEqual(self.table.property("contentY"), 0)

    def test_the_keyboard_alone_opens_a_company_and_goes_back(self):
        self.found("rowKeys").forceActiveFocus()
        row = self.keyed()
        _key(self.view, QEvent.Type.KeyPress, Qt.Key.Key_Return)
        self.assertEqual(self.keyed(), view_company.NAME)
        self.assert_presses_nothing(Qt.Key.Key_Return)
        self.turn_to("companyPlace", "listPlace")
        self.end(_COMPANIES[_LONG][-1])
        self.assertEqual(self.keyed(), view_company.NAME)
        self.strike(Qt.Key.Key_Tab)
        self.assertEqual(
            self.keyed(), self.found("toAccount").property("words"))
        for _ in range(4):
            self.strike(Qt.Key.Key_Tab)
        self.assertEqual(self.keyed(), _STATEMENTS)
        self.lead_to([self.found("toList").property("words")],
                     Qt.Key.Key_Backtab)
        self.strike(Qt.Key.Key_Return)
        self.turn_to("listPlace", "companyPlace")
        for _ in range(3):
            self.strike(Qt.Key.Key_Backtab)
        self.assertEqual(self.keyed(), row)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_page_left_by_a_pointer_keeps_no_keyboard(self):
        for cik, name in ((_LONG, "tableKeys"), (_LONG, "part"),
                          (_FAILING, "again")):
            with self.subTest(stop=name):
                self.open(cik)
                _named(self.page, name)[0].forceActiveFocus()
                _press(self.view, self.found("toUpdate"))
                self.assertTrue(self.found("toUpdate").hasActiveFocus())

    def test_the_keys_of_the_table_do_nothing_elsewhere(self):
        self.open()
        for name in (*_FRAME, "part"):
            stop = (self.part(_SCORES) if name == "part"
                    else self.found(name))
            stop.forceActiveFocus()
            self.draw()
            was = self.view.grabWindow()
            for key in (*_TO_THE_END, (Qt.Key.Key_PageDown,),
                        (Qt.Key.Key_Down,), (Qt.Key.Key_Left,)):
                self.strike(*key)
                self.assertTrue(self.view.grabWindow() == was, (name, key))
                self.assertEqual(self.found("tableKeys").property("row"), 0)
        # Nor do the keys that press a thing, on a row.
        self.to_table()
        was = self.view.grabWindow()
        for key in _PRESSES:
            self.strike(key)
            self.assertTrue(self.view.grabWindow() == was, key)

    def test_where_the_keyboard_is_is_told_from_every_other_state(self):
        def drawn(item):
            return self.view.grabWindow().copy(item.mapRectToScene(
                item.boundingRect()).toAlignedRect())

        for part in view_company.PARTS:
            for cik, _ in _OF_MANY_AND_FEW:
                with self.subTest(part=part, cik=cik):
                    self.open(cik, part)
                    _leave(self.view)
                    self.view.rootObject().forceActiveFocus()
                    at_rest = self.view.grabWindow()
                    self.assertEqual(_underlined(self.page), [])
                    other = next(one for one in view_company.PARTS
                                 if one != part)
                    for press in (self.part(part), self.part(other)):
                        states = []
                        for keyed in (False, True):
                            (press if keyed else self.view.rootObject()
                             ).forceActiveFocus()
                            for rests in (False, True):
                                (_rest(self.view, press) if rests
                                 else _leave(self.view))
                                states.append(drawn(press))
                        states.append(drawn(
                            self.part(other if press is self.part(part)
                                      else part)))
                        for at, state in enumerate(states):
                            for another in states[at + 1:]:
                                self.assertFalse(state == another, at)
                        _leave(self.view)
                    # The name of the row alone is drawn otherwise, and in the
                    # colour it has.
                    self.to_table()
                    keyed = self.view.grabWindow()
                    (name,) = _named(self.rows()[0], "measure")
                    at = name.mapRectToScene(
                        name.boundingRect()).toAlignedRect()
                    changed = {
                        keyed.pixelColor(x, y).name()
                        for x in range(at.left(), at.right() + 1)
                        for y in range(at.top(), at.bottom() + 1)
                        if keyed.pixelColor(x, y) != at_rest.pixelColor(x, y)}
                    self.assertIn(
                        self.look.property("ink").name(), changed)
                    for image in (keyed, at_rest):
                        painter = QPainter(image)
                        painter.fillRect(at, Qt.GlobalColor.black)
                        painter.end()
                    self.assertTrue(keyed == at_rest, "more was drawn")
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_row_and_the_year_are_told_to_nobody_as_numbers(self):
        self.open()
        for part in view_company.PARTS:
            self.go_to(part)
            was = [text.property("text") for text in _texts(self.page)]
            self.to_table()
            for key in (Qt.Key.Key_Down, Qt.Key.Key_Left,
                        Qt.Key.Key_PageDown):
                self.strike(key)
                self.assertEqual(
                    [text.property("text") for text in _texts(self.page)],
                    was)


class KeyboardInTheDarkTest(KeyboardTest):
    """Every test above, in the dark mode."""

    MODE = Qt.ColorScheme.Dark


# Under each part a figure and an absence can be picked under, one of each in
# the company of eighteen years, by its metric and its year's place.
_TO_PICK = {
    _TRENDS: (("net_margin", _LAST), ("interest_coverage", _LAST)),
    _SCORES: (("altman_z_score", _LAST - 2), ("piotroski_f_score", _LAST)),
    _VALUATION: (("graham_earnings_buying_point", _LAST),
                 ("price_to_sales", _LAST - 1)),
    _DIVIDENDS: (("dividend_coverage", _LAST - 3),
                 ("dividend_growth_rate", _LAST)),
}
# An invented price is asked for nowhere, so that figure is given one.
_PICKED = _company(_LONG, _EIGHTEEN, {
    **_INSTEAD, ("altman_z_score", _LAST - 2): _value("2.18", True)},
    lines=_LINES)


class PickedFigureTest(_PageTest):
    """A figure picked by a pointer, in the light mode and in a window as high
    as it opens."""

    def explainer(self):
        return view_account.View(catalogue=_explaining())

    def open_picked(self, part=_TRENDS, company=_PICKED, cik=_LONG):
        self.pick(cik)
        self.end(company)
        self.go_to(part)

    def cell(self, name, year):
        (row,) = [row for row in self.rows()
                  if _says(row, "measure") == [_plain(name)]]
        return _named(row, "year")[year]

    def bring(self, name, year):
        """Scrolls a figure into sight, its year whole and its row at the top,
        as a person does."""
        cell = self.cell(name, year)
        row = cell.parentItem().parentItem().parentItem().parentItem()
        self.found("figures").setProperty("atLast", False)
        if not self.stands(cell):
            column = self.titles()[year].parentItem()
            self.table.setProperty("contentX", max(
                0, column.x() + column.width()
                - self.found("yearsBed").width()))
            most = self.table.property("contentHeight") - self.table.height()
            self.table.setProperty("contentY", min(row.y(), max(0, most)))
            self.settle()
        self.assertTrue(self.stands(cell), (name, year))
        return cell

    def stands(self, cell):
        """Whether what is pressed of a cell is in sight in the table."""
        at = cell.mapRectToItem(self.table, cell.boundingRect())
        names = self.look.property("companyMeasure")
        return (at.left() > names - _HALF_A_PIXEL
                and at.right() < self.table.width() + _HALF_A_PIXEL
                and at.top() >= 0
                and at.bottom() < self.table.height() + _HALF_A_PIXEL)

    def pick_figure(self, name, year):
        cell = self.bring(name, year)
        _press(self.view, cell)
        self.settle()
        self.settle()
        return cell

    def beside(self):
        """The account beside the figures, or None where none is in sight."""
        return next(iter(_named(self.page, "accountBeside")), None)

    def put_away(self):
        _press(self.view, _named(self.page, "putAway")[0])
        self.settle()
        self.settle()

    def assert_explains(self, account, name, year, company=_PICKED,
                        named=_COMPANIES[_LONG][0]):
        """An account is of this metric, year and company, and shows what the
        record holds of them, found by the test's own way."""
        outcome = _handed(company, name, _EIGHTEEN[year])
        entries = [(*_says(entry, "label"), _says(entry, "words"))
                   for entry in _named(account, "entry")]
        self.assertEqual(_says(account, "name"), [_plain(name)])
        self.assertEqual(entries[:2], [
            (view_account.COMPANY, [named]),
            (view_company.CLOSES, [f"{_EIGHTEEN[year]}-12-31"])])
        if outcome["state"] == "value":
            self.assertEqual(
                _says(account, "figure"), [outcome["figure"]["written"]])
            return
        self.assertEqual(_says(account, "figure"), [])
        reasons = [words[0] for _, words in
                   entries[2:2 + len(outcome["reasons"])]]
        self.assertEqual(
            reasons, [view_company._whole(reason["said"])
                      or view_list.REASON_NOT_WRITTEN
                      for reason in outcome["reasons"]])

    def assert_in_sight_beside(self, name, year):
        """The figure picked, its row's name and its date stand whole in sight
        beside the account, and no text of either is cut or meets another."""
        cell = self.cell(name, year)
        row = cell
        while row.objectName() != "row":
            row = row.parentItem()
        begins, ends = self.across(self.found("yearsBed"))
        table = self.table.mapRectToScene(self.table.boundingRect())
        panel = self.beside()
        self.assertGreaterEqual(self.across(panel)[0], table.right())
        self.assertLessEqual(self.across(panel)[1], self.view.width())
        (named,) = _named(row, "measure")
        date = self.titles()[year]
        self.assertEqual(date.parentItem().opacity(), 1)
        for text in (named, date, *_texts(cell)):
            at = text.mapRectToScene(text.boundingRect())
            self.assertLessEqual(at.right(), ends + _HALF_A_PIXEL)
            if text is not named:
                self.assertGreaterEqual(at.left(), begins - _HALF_A_PIXEL)
            if text is not date:
                self.assertGreaterEqual(at.top(), table.top() - _HALF_A_PIXEL)
                self.assertLessEqual(
                    at.bottom(), table.bottom() + _HALF_A_PIXEL)
        rooms = []
        for text in (*_texts(row), *_texts(panel),
                     *_named(panel, "figure"), *_named(self.page, "putAway")):
            if text.inherits("QQuickText"):
                self.assertFalse(text.property("truncated"))
                self.assertLessEqual(
                    text.property("contentWidth"),
                    text.width() + _HALF_A_PIXEL)
            # A year out of the room is not drawn.
            at = text.mapRectToScene(text.boundingRect())
            if text in _texts(row) and text is not named and (
                    at.left() < begins or at.right() > ends):
                continue
            rooms.append(at.adjusted(_HALF_A_PIXEL, _HALF_A_PIXEL,
                                     -_HALF_A_PIXEL, -_HALF_A_PIXEL))
        for at, room in enumerate(rooms):
            for other in rooms[at + 1:]:
                self.assertFalse(room.intersects(other), (room, other))

    def test_a_figure_or_an_absence_picked_has_its_account_beside_it(self):
        self.open_picked()
        for folded in (False, True):
            if folded:
                self.fold()
            for part, picks in _TO_PICK.items():
                self.go_to(part)
                for (name, year), state in zip(picks, ("value", "absent")):
                    with self.subTest(name=name, folded=folded):
                        self.assertEqual(_handed(
                            _PICKED, name, _EIGHTEEN[year])["state"], state)

                        self.pick_figure(name, year)

                        self.assert_explains(self.beside(), name, year)
                        self.assert_in_sight_beside(name, year)
                        self.assertTrue(self.found("companyPlace").isVisible())
                        # The view of its own holds the same.
                        self.assertEqual(self.found("viewAccount").property(
                            "view"), self.account)
                        self.put_away()
                        self.assertIsNone(self.beside())
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_view_of_its_own_shows_the_same_figure(self):
        self.open_picked()
        self.pick_figure("net_margin", _LAST)

        _press(self.view, self.found("toAccount"))
        self.turn_to("accountPlace", "companyPlace")

        self.assert_explains(self.found("viewAccount"), "net_margin", _LAST)

    def test_the_figure_stays_in_sight_as_the_names_fold(self):
        self.open_picked()
        for year in (_LAST, _LAST - 9, 0):
            self.pick_figure("current_ratio", year)
            for folded in (True, False):
                self.fold(folded)
                self.settle()
                with self.subTest(year=year, folded=folded):
                    self.assert_in_sight_beside("current_ratio", year)
            self.put_away()

    def test_what_can_be_picked_answers_a_pointer_and_nothing_else_does(self):
        self.open_picked()
        for name, year in _TO_PICK[_TRENDS]:
            self.assert_answers(self.bring(name, year), within=self.table)
        # A year nothing is held for, a name and a date.
        unheld = self.bring("gross_margin", _LAST - 1)
        self.assertEqual(_says(unheld, "because"), [view_company.NOT_HELD])
        (row,) = [row for row in self.rows()
                  if _says(row, "measure") == ["Gross margin"]]
        self.assert_answers_nothing(
            unheld, _named(row, "measure")[0], self.dates_in_sight()[0])
        self.go_to(_STATEMENTS)
        self.assert_answers_nothing(
            *(cell for cell in _named(self.rows()[0], "year")
              if self.stands(cell)))
        self.assertEqual(self.said_by_the_qml(), [])

    def assert_answers_nothing(self, *things):
        self.assertGreater(len(things), 0)
        for thing in things:
            _rest(self.view, thing)
            self.settle()
            self.assertEqual(_signs(self.view.contentItem()), [])
            _press(self.view, thing)
            self.settle()
            self.assertIsNone(self.beside())
            self.assertIs(self.account.told, False)

    def test_a_year_partly_gone_answers_nothing(self):
        self.open_picked()
        self.found("figures").setProperty("atLast", False)
        most = self.table.property("contentWidth") - self.table.width()
        for off in (20, 60, 90):
            self.table.setProperty("contentX", most - off)
            self.settle()
            partly = self.cell("gross_margin", _LAST)
            self.assertLess(partly.opacity(), 1)
            self.assertGreater(partly.opacity(), 0)
            at = partly.mapRectToItem(self.table, partly.boundingRect())
            self.assertTrue(
                self.table.boundingRect().contains(at.center()))
            with self.subTest(off=off):
                self.assert_answers_nothing(partly)

    def test_a_drag_or_a_scroll_picks_nothing(self):
        # The one of a single year moves nowhere sideways, and a drag there is
        # let go over the figure it began on.
        for company, cik in ((_COMPANIES[_ONE][-1], _ONE), (_PICKED, _LONG)):
            self.open_picked(_SCORES, company, cik)
            for across, down in ((60, 0), (-60, 0), (0, 16), (0, -16)):
                with self.subTest(cik=cik, across=across, down=down):
                    cell = next(
                        cell for row in self.rows()
                        for cell in _named(row, "year")
                        if self.stands(cell) and cell.opacity() == 1)
                    at = cell.mapToScene(cell.boundingRect().center())
                    _pointer(self.view, QEvent.Type.MouseButtonPress, at,
                             _HELD)
                    for step in range(1, 5):
                        _pointer(self.view, QEvent.Type.MouseMove, at + QPointF(
                            across, down) * step / 4, _HELD)
                    _pointer(self.view, QEvent.Type.MouseButtonRelease,
                             at + QPointF(across, down), _FREE)
                    self.turn_until(
                        lambda: not self.table.property("moving"), "moving")
                    self.assertIsNone(self.beside())
            at = self.table.mapToScene(self.table.boundingRect().center())
            QCoreApplication.sendEvent(self.view, QWheelEvent(
                at, QPointF(self.view.mapToGlobal(at.toPoint())),
                QPoint(0, 0), QPoint(0, -240), _FREE,
                Qt.KeyboardModifier.NoModifier,
                Qt.ScrollPhase.NoScrollPhase, False))
            self.settle()
            self.assertIsNone(self.beside())
        self.assertIs(self.account.told, False)

    def sheet(self):
        return _named(self.beside(), "sheet")[0]

    def test_another_figure_picked_is_shown_from_its_top_where_it_stood(self):
        self.open_picked()
        self.fold()
        self.pick_figure("net_margin", _LAST)
        self.assertTrue(self.sheet().setProperty("contentY", 90.0))
        self.settle()
        was = self.table.property("contentX"), self.table.property("contentY")

        self.pick_figure("net_margin", _LAST - 1)

        self.assert_explains(self.beside(), "net_margin", _LAST - 1)
        self.assertEqual(self.sheet().property("contentY"), 0)
        # Qt sets the table on a whole pixel under a press.
        for name, stood in zip(("contentX", "contentY"), was):
            self.assertAlmostEqual(
                self.table.property(name), stood, delta=_HALF_A_PIXEL)

    def test_the_account_is_read_to_its_foot_with_a_pointer(self):
        self.open_picked()
        for folded in (False, True):
            if folded:
                self.fold()
            self.pick_figure("net_margin", _LAST)
            sheet = self.sheet()
            last = _texts(self.beside())[-1]
            self.assertGreater(
                sheet.property("contentHeight"), sheet.height())
            (track,) = _named(self.beside(), "track")
            foot = track.mapToScene(
                QPointF(track.width() / 2, track.height() - 1))
            _pointer(self.view, QEvent.Type.MouseButtonPress, foot, _HELD)
            _pointer(self.view, QEvent.Type.MouseButtonRelease, foot, _FREE)
            self.settle()
            self.assert_within(last, sheet)
            sheet.setProperty("contentY", 0)
            at = sheet.mapToScene(sheet.boundingRect().center())
            for turn in range(8):
                turned = QWheelEvent(
                    at, QPointF(self.view.mapToGlobal(at.toPoint())),
                    QPoint(0, 0), QPoint(0, -1200), _FREE,
                    Qt.KeyboardModifier.NoModifier,
                    Qt.ScrollPhase.NoScrollPhase, False)
                turned.setTimestamp((1 + turn) * 500)
                QCoreApplication.sendEvent(self.view, turned)
                self.turn_until(
                    lambda: not sheet.property("moving"), "moving")
            self.assert_within(last, sheet)
            self.put_away()

    def assert_within(self, item, sheet):
        at = item.mapRectToItem(sheet, item.boundingRect())
        self.assertGreaterEqual(at.top(), 0)
        self.assertLessEqual(at.bottom(), sheet.height())

    def stood(self):
        """Each year and row in sight, and where it stands."""
        whole = self.table.boundingRect()
        return (
            [(title.property("text"), round(self.across(title)[1], 3))
             for title in self.dates_in_sight()],
            [(text, round(row.mapToItem(self.table, QPointF(0, 0)).y(), 3))
             for row in self.rows() for text in _says(row, "measure")
             if whole.intersects(
                 row.mapRectToItem(self.table, row.boundingRect()))],
            self.found("figures").property("atLast"))

    def test_put_away_it_gives_the_figures_their_room_where_they_stood(self):
        self.open_picked()
        self.assertTrue(self.stood()[-1])
        at_last = self.stood()
        # As it opened, with a year that is not the last picked.
        for name, year in (("gross_margin", _LAST), ("gross_margin", 15)):
            _press(self.view, self.cell(name, year))
            self.settle()
            self.settle()
            self.assertIsNotNone(self.beside())
            self.assertNotEqual(self.stood(), at_last)
            self.put_away()
            self.assertEqual(self.stood(), at_last)
        for across, down in ((0, 0), (437, 611), (1800, 5000)):
            with self.subTest(across=across, down=down):
                # A person moves it, and it is led on from there.
                self.scroll()
                self.found("figures").setProperty("atLast", False)
                self.table.setProperty("contentX", across)
                self.table.setProperty("contentY", min(
                    down, self.table.property("contentHeight")
                    - self.table.height()))
                self.settle()
                stood = self.stood()
                for cell in [cell for row in self.rows()
                             for cell in _named(row, "year")
                             if self.stands(cell) and cell.opacity() == 1
                             and not _says(cell, "because")][:3]:
                    _press(self.view, cell)
                    self.settle()
                    self.settle()
                    self.assertIsNotNone(self.beside())
                    self.put_away()
                    self.assertEqual(self.stood(), stood)
                # And where the names were folded while it was read.
                _press(self.view, cell)
                self.settle()
                self.fold()
                self.put_away()
                self.fold(False)
                self.settle()
                self.assertEqual(self.stood(), stood)

    def scroll(self, across=10, down=10):
        """Moves the table a little by a wheel, both ways."""
        at = self.table.mapToScene(self.table.boundingRect().center())
        for turned in (QPoint(across, 0), QPoint(0, down),
                       QPoint(-across, 0), QPoint(0, -down)):
            QCoreApplication.sendEvent(self.view, QWheelEvent(
                at, QPointF(self.view.mapToGlobal(at.toPoint())),
                turned, turned * 2, _FREE, Qt.KeyboardModifier.NoModifier,
                Qt.ScrollPhase.NoScrollPhase, False))
            self.turn_until(
                lambda: not self.table.property("moving"), "moving")

    def test_moved_while_it_is_read_the_table_stays_where_it_was_moved(self):
        self.open_picked()
        self.pick_figure("net_margin", _LAST)
        self.scroll()
        self.found("figures").setProperty("atLast", False)
        column = self.titles()[7].parentItem()
        self.table.setProperty("contentX", column.x())
        self.table.setProperty("contentY", 300)
        self.settle()
        (dates, rows, _) = self.stood()
        self.assertEqual([date for date, _ in dates], ["1991-12-31"])

        self.put_away()

        now_dates, now_rows, at_last = self.stood()
        self.assertEqual(now_dates[-1][0], "1991-12-31")
        self.assertEqual(now_rows[0], rows[0])
        self.assertFalse(at_last)

    def test_the_press_that_puts_it_away_is_a_stop_and_leaves_the_keyboard(
            self):
        for part, key in zip(_TO_PICK, _PRESSES + _PRESSES[:1]):
            with self.subTest(part=part, key=key):
                self.open_picked(part)
                self.pick_figure(*_TO_PICK[part][0])
                self.found("tableKeys").forceActiveFocus()
                _strike(self.view, Qt.Key.Key_Tab)
                (away,) = _named(self.page, "putAway")
                self.assertTrue(away.hasActiveFocus())
                self.assertEqual(
                    _underlined(self.view.contentItem()),
                    [view_company.PUT_AWAY])
                _strike(self.view, Qt.Key.Key_Tab)
                self.assertTrue(self.found("fold").hasActiveFocus())
                _strike(self.view, Qt.Key.Key_Backtab)
                self.assertTrue(away.hasActiveFocus())

                _key(self.view, QEvent.Type.KeyPress, key)
                self.settle()

                self.assertIsNone(self.beside())
                on = self.view.activeFocusItem()
                self.assertTrue(on.isVisible())
                self.assertEqual(on.property("words"), part)
                # Held down still, the key presses nothing more.
                _key(self.view, QEvent.Type.KeyPress, key, True)
                _key(self.view, QEvent.Type.KeyRelease, key)
                self.assertEqual(self.model.part, part)
                self.found("tableKeys").forceActiveFocus()
                _strike(self.view, Qt.Key.Key_Tab)
                self.assertTrue(self.found("fold").hasActiveFocus())

    def test_it_never_stands_beside_another_company_s_figures(self):
        self.open_picked()
        self.pick_figure("net_margin", _LAST)

        self.model.pick({"company": _filer(_PRICE)})
        self.assertIsNone(self.beside())
        self.assertIs(self.account.told, False)
        self.end(_COMPANIES[_PRICE][-1])
        self.assertIsNone(self.beside())
        self.assertIs(self.account.told, False)
        # Opened as any other is, on its last year and its first row.
        self.assertTrue(self.found("figures").property("atLast"))
        self.assertTrue(self.table.property("atXEnd"))
        self.assertEqual(self.table.property("contentY"), 0)

        # And where the same one is asked for again.
        self.pick_figure("net_margin", 4)
        self.assertEqual(
            _says(self.beside(), "figure"),
            [_handed(_COMPANIES[_PRICE][-1], "net_margin", "2001")
             ["figure"]["written"]])
        self.model.askAgain()
        self.assertIsNone(self.beside())
        self.assertIs(self.account.told, False)
        self.end(_COMPANIES[_PRICE][-1])
        self.assertIsNone(self.beside())
        self.assertEqual(self.said_by_the_qml(), [])

    def test_another_part_of_the_page_puts_it_away_and_begins_at_its_top(self):
        self.open_picked()
        years = self.stood()[0]
        self.pick_figure("current_ratio", _LAST)

        self.go_to(_DIVIDENDS)
        self.settle()

        self.assertIsNone(self.beside())
        self.assertEqual(self.table.property("contentY"), 0)
        self.assertEqual(self.stood()[0], years)

    def test_the_longest_figure_is_shown_whole_beside_its_year(self):
        self.open_picked(_TRENDS, _COMPANIES[_WIDE][-1], _WIDE)
        for folded in (False, True):
            if folded:
                self.fold()
            for name, year in (("gross_margin", 0), ("current_ratio", 2)):
                with self.subTest(name=name, folded=folded):
                    self.pick_figure(name, year)
                    (figure,) = _named(self.beside(), "figure")
                    self.assertEqual(
                        figure.property("text"), _handed(
                            _COMPANIES[_WIDE][-1], name, _FIVE[year])
                        ["figure"]["written"])
                    self.assertLessEqual(
                        figure.property("contentWidth"), figure.width())
                    self.assertGreaterEqual(
                        figure.height(), figure.property("contentHeight"))
                    self.assertLessEqual(
                        self.across(figure)[1],
                        self.across(_named(self.beside(), "track")[0])[0])
                    self.assert_in_sight_beside(name, year)
                    self.put_away()


class PickedFigureInTheDarkTest(PickedFigureTest):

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
    catalogue = _explaining()
    ranked = view_list.View(catalogue=catalogue, notice=_NOTICE)
    view = window.load(
        ranked,
        view_company.View(catalogue=catalogue, ask=_Clocked, notice=_NOTICE),
        view_account.View(catalogue=catalogue))
    if view.status() != QQuickView.Status.Ready:
        return 1
    ranked.show(_listed())
    view.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
