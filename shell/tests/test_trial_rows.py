"""The trial's invented rows, and the model that hands their text to a view."""

import unittest

from PySide6.QtCore import Qt

from vfi_shell import trial_rows

_REASONS_OF_A_CRITERION = {
    trial_rows.NO_YEAR,
    trial_rows.INPUT_NOT_STATED,
    trial_rows.NOTHING_TO_DIVIDE_BY,
    trial_rows.UNITS_DIFFER,
}


class InventedRowsTest(unittest.TestCase):

    @classmethod
    def setUpClass(cls):
        cls.rows = trial_rows.invent()
        cls.apart = [row for row in cls.rows if not row.scored]

    def absent_criteria(self, row):
        return [column for column in trial_rows.CRITERIA_COLUMNS
                if row.absent[column]]

    def test_the_rows_are_the_corpus_s_size(self):
        self.assertEqual(len(self.rows), 5028)
        self.assertEqual(sum(row.scored for row in self.rows), 3158)
        self.assertEqual(len(self.apart), 1870)

    def test_the_scored_stand_first_in_place_order(self):
        scored = self.rows[:trial_rows.SCORED]

        self.assertTrue(all(row.scored for row in scored))
        self.assertEqual(
            [row.texts[0] for row in scored],
            [f"{place:,}" for place in range(1, trial_rows.SCORED + 1)])

    def test_a_scored_row_has_every_figure(self):
        for row in self.rows:
            if row.scored:
                self.assertFalse(any(row.absent), row.texts)

    def test_the_rows_are_the_same_every_time(self):
        again = trial_rows.invent()

        self.assertEqual([row.texts for row in again],
                         [row.texts for row in self.rows])
        self.assertEqual([row.absent for row in again],
                         [row.absent for row in self.rows])

    def test_every_name_says_it_is_invented_and_none_is_used_twice(self):
        names = [row.texts[1] for row in self.rows]

        self.assertTrue(all(name.startswith("Invented ") for name in names))
        self.assertEqual(len(set(names)), len(names))

    def test_an_absent_figure_shows_its_reason_in_words_and_no_zero(self):
        absences = 0
        for row in self.rows:
            for column, text in enumerate(row.texts):
                if not row.absent[column]:
                    continue
                absences += 1
                self.assertTrue(any(letter.isalpha() for letter in text), text)
                self.assertFalse(any(letter.isdigit() for letter in text), text)
                self.assertNotIn("zero", text.lower())
                if column in trial_rows.CRITERIA_COLUMNS:
                    self.assertIn(text, _REASONS_OF_A_CRITERION)
        self.assertGreater(absences, 0)

    def test_a_row_apart_shows_no_place_no_score_and_why(self):
        for row in self.apart:
            self.assertTrue(row.absent[0], row.texts)
            self.assertEqual(row.texts[0], trial_rows.NOT_PLACED)
            self.assertTrue(row.absent[2], row.texts)
            self.assertEqual(row.texts[2], trial_rows.NOT_SCORED)
            standing = row.texts[trial_rows.STANDING_COLUMN]
            self.assertTrue(standing.startswith("apart: "), standing)
            self.assertTrue(
                self.absent_criteria(row)
                or trial_rows.STANDING_OUT_OF_DATE in standing,
                row.texts)

    def test_the_rows_apart_hold_every_kind_of_absence(self):
        no_year = out_of_date = several = 0
        alone = {column: set() for column in trial_rows.CRITERIA_COLUMNS}
        for row in self.apart:
            standing = row.texts[trial_rows.STANDING_COLUMN]
            absent = self.absent_criteria(row)
            if standing == trial_rows.STANDING_NO_YEAR:
                no_year += 1
                self.assertEqual(
                    [row.texts[column] for column in absent],
                    [trial_rows.NO_YEAR] * len(trial_rows.CRITERIA_COLUMNS))
                continue
            self.assertNotIn(
                trial_rows.NO_YEAR, [row.texts[column] for column in absent])
            if standing == trial_rows.STANDING_OUT_OF_DATE:
                out_of_date += 1
                self.assertEqual(absent, [])
            elif (len(absent) == 1
                  and trial_rows.STANDING_OUT_OF_DATE not in standing):
                alone[absent[0]].add(row.texts[absent[0]])
            else:
                several += 1

        self.assertGreater(no_year, 0)
        self.assertGreater(out_of_date, 0)
        self.assertGreater(several, 0)
        for column in trial_rows.CRITERIA_COLUMNS:
            self.assertTrue(alone[column], trial_rows.TITLES[column])

    def test_every_reason_stands_in_some_criterion_s_cell(self):
        shown = {row.texts[column] for row in self.apart
                 for column in self.absent_criteria(row)}

        self.assertEqual(shown, _REASONS_OF_A_CRITERION)


class TrialRowsModelTest(unittest.TestCase):

    @classmethod
    def setUpClass(cls):
        cls.rows = trial_rows.invent()
        cls.model = trial_rows.TrialRows()
        cls.absent_role = next(
            role for role, name in cls.model.roleNames().items()
            if bytes(name) == b"absent")

    def test_the_model_has_a_row_for_every_invented_row(self):
        self.assertEqual(self.model.rowCount(), 5028)
        self.assertEqual(self.model.columnCount(), len(trial_rows.TITLES))

    def test_every_cell_answers_with_the_text_made_for_it(self):
        for row in range(self.model.rowCount()):
            for column in range(self.model.columnCount()):
                index = self.model.index(row, column)
                text = self.model.data(index, Qt.ItemDataRole.DisplayRole)
                self.assertIsInstance(text, str)
                self.assertTrue(text.strip(), (row, column))
                self.assertEqual(text, self.rows[row].texts[column])
                # The same text is handed over at every asking: none is made.
                self.assertIs(
                    self.model.data(index, Qt.ItemDataRole.DisplayRole), text)
                self.assertIs(self.model.data(index, self.absent_role),
                              self.rows[row].absent[column])

    def test_every_column_has_a_title(self):
        titles = [
            self.model.headerData(column, Qt.Orientation.Horizontal)
            for column in range(self.model.columnCount())
        ]

        self.assertEqual(titles, list(trial_rows.TITLES))

    def test_the_notice_says_the_rows_are_invented(self):
        self.assertIn("invented", self.model.notice)
        self.assertIn("5,028", self.model.notice)
