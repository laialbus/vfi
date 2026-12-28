"""A trial list of invented rows at the corpus's size, for scrolling alone.

Every name and figure here is invented. The rows stand in for what the engine
will hand over, and this module goes when the engine is reached. They are made
by counting and by putting text together, the same every time, and read from
nothing. No figure is worked out from another.
"""

from PySide6.QtCore import Property, QAbstractTableModel, QModelIndex, Qt

# The sizes docs/adr/gui-toolkit.md gives the trial.
SCORED = 3158
APART = 1870

TITLES = (
    "Place",
    "Name",
    "Score",
    "First criterion",
    "Second criterion",
    "Third criterion",
    "Standing",
)
CRITERIA_COLUMNS = (3, 4, 5)
STANDING_COLUMN = 6

NOTICE = (
    f"A trial of scrolling. All {SCORED + APART:,} rows are invented, names "
    f"and figures alike: {SCORED:,} scored and {APART:,} listed apart. "
    "Nothing here is read from a filing."
)

NOT_PLACED = "apart"
NOT_SCORED = "not scored"
NO_YEAR = "no year read"
INPUT_NOT_STATED = "input not stated"
NOTHING_TO_DIVIDE_BY = "nothing to divide by"
UNITS_DIFFER = "units differ"

STANDING_SCORED = "scored"
STANDING_NO_YEAR = "apart: no year read"
STANDING_OUT_OF_DATE = "apart: latest year out of date"

# Every kind of row listed apart that the trial invents: what its standing
# says, and for each criterion the words that stand where its figure is
# absent, or None where the row has the figure.
_KINDS_APART = (
    (STANDING_NO_YEAR, (NO_YEAR, NO_YEAR, NO_YEAR)),
    (STANDING_OUT_OF_DATE, (None, None, None)),
    ("apart: first criterion absent", (INPUT_NOT_STATED, None, None)),
    ("apart: second criterion absent", (None, NOTHING_TO_DIVIDE_BY, None)),
    ("apart: third criterion absent", (None, None, UNITS_DIFFER)),
    ("apart: first and second criteria absent",
     (UNITS_DIFFER, INPUT_NOT_STATED, None)),
    ("apart: second and third criteria absent",
     (None, UNITS_DIFFER, INPUT_NOT_STATED)),
    ("apart: all three criteria absent",
     (NOTHING_TO_DIVIDE_BY, UNITS_DIFFER, INPUT_NOT_STATED)),
    ("apart: latest year out of date; third criterion absent",
     (None, None, NOTHING_TO_DIVIDE_BY)),
)

# Invented figures, one ring to a criterion. The rings differ in length so
# that the figures of a row vary down the list.
_FIGURES = (
    ("3.1%", "7.4%", "11.6%", "14.9%", "18.2%", "-2.7%", "22.5%"),
    ("0.18", "0.27", "0.35", "0.44", "0.52", "0.61", "0.73", "0.86", "0.94",
     "1.12", "0.39"),
    ("1.2", "2.5", "0.7", "3.9", "1.8", "4.3", "0.9", "2.1", "1.5", "6.4",
     "1.1", "2.8", "0.6"),
)

# An invented score is a count going down written after "0.", so that the
# scores fall with the places as a real list's would.
_SCORE_COUNTS_DOWN_FROM = 9999
_SCORE_COUNTS_DOWN_BY = 3

_ABSENT_ROLE = Qt.ItemDataRole.UserRole + 1


class Row:
    """One invented row: the text of each cell, and which cells are absences.

    Attributes:
        scored: Whether the row is scored, or listed apart.
        texts: The text of each cell, by column.
        absent: Whether each cell stands for an absent figure, by column.
    """

    __slots__ = ("scored", "texts", "absent")

    def __init__(self, scored: bool, texts: tuple[str, ...],
                 absent: tuple[bool, ...]):
        self.scored = scored
        self.texts = texts
        self.absent = absent


def _lands_on(ring: tuple, count: int):
    """The piece of a ring a count lands on, going round it."""
    return ring[count % len(ring)]


def _name(count: int) -> str:
    return f"Invented company {count:,}"


def invent() -> list[Row]:
    """Makes the invented rows: the scored in place order, then those apart.

    Returns:
        The rows, the same at every call.
    """
    rows = []
    score_counts = range(_SCORE_COUNTS_DOWN_FROM, 0, -_SCORE_COUNTS_DOWN_BY)
    for place, score_count in zip(range(1, SCORED + 1), score_counts):
        figures = tuple(_lands_on(ring, place) for ring in _FIGURES)
        rows.append(Row(
            scored=True,
            texts=(f"{place:,}", _name(place), f"0.{score_count:04d}",
                   *figures, STANDING_SCORED),
            absent=(False,) * len(TITLES),
        ))
    for count in range(SCORED + 1, SCORED + APART + 1):
        standing, reasons = _lands_on(_KINDS_APART, count)
        criteria = tuple(
            reason or _lands_on(ring, count)
            for reason, ring in zip(reasons, _FIGURES))
        rows.append(Row(
            scored=False,
            texts=(NOT_PLACED, _name(count), NOT_SCORED, *criteria, standing),
            absent=(True, False, True,
                    *(reason is not None for reason in reasons), False),
        ))
    return rows


class TrialRows(QAbstractTableModel):
    """The invented rows as a table for a view to show.

    Every answer is text made when the model is: a cell's answer hands it
    over and makes none.
    """

    def __init__(self, parent=None):
        super().__init__(parent)
        rows = invent()
        self._texts = tuple(row.texts for row in rows)
        self._absent = tuple(row.absent for row in rows)

    @Property(str, constant=True)
    def notice(self) -> str:
        """What the window says the list is."""
        return NOTICE

    def rowCount(self, parent=QModelIndex()) -> int:
        return 0 if parent.isValid() else len(self._texts)

    def columnCount(self, parent=QModelIndex()) -> int:
        return 0 if parent.isValid() else len(TITLES)

    def roleNames(self):
        return {
            Qt.ItemDataRole.DisplayRole: b"display",
            _ABSENT_ROLE: b"absent",
        }

    def data(self, index, role=Qt.ItemDataRole.DisplayRole):
        if not index.isValid():
            return None
        if role == Qt.ItemDataRole.DisplayRole:
            return self._texts[index.row()][index.column()]
        if role == _ABSENT_ROLE:
            return self._absent[index.row()][index.column()]
        return None

    def headerData(self, section, orientation,
                   role=Qt.ItemDataRole.DisplayRole):
        if (orientation == Qt.Orientation.Horizontal
                and role == Qt.ItemDataRole.DisplayRole):
            return TITLES[section]
        return None
