"""The shell's five places are the convention's, one file states them, and the
shell writes no file of its own.

The places are read as text, and nothing is opened at one. No message here
holds a place, so a test that fails prints nothing of the machine it ran on.

What the reader of names cannot see, said here rather than left to be found: a
name put together from pieces, and a class that writes a file and is not among
the eight.
"""

import unittest

from PySide6.QtCore import QDir, QDirIterator

from vfi_shell import places, window

_REPOSITORY = QDir.fromNativeSeparators(__file__).rsplit("/", 3)[0]
_BESIDE = _REPOSITORY.rsplit("/", 1)[0]

_CONVENTION = {
    "store": (places.store, _BESIDE + "/vfi-data/store"),
    "journal": (places.journal, _BESIDE + "/vfi-data/journal"),
    "kept": (places.kept, _BESIDE + "/vfi-data/kept"),
    "spent": (places.spent, _BESIDE + "/vfi-data/spent"),
    "registry": (places.registry, _REPOSITORY + "/registry"),
}

_PACKAGE = window.QML.toLocalFile().removesuffix("qml/")
_STATES_THE_CONVENTION = "places.py"

# By each of these the shell could write a file, or learn a place from
# somewhere other than where it stands.
_REFUSED = ("open", "QSettings", "QSaveFile", "QFile", "QDir",
            "QStandardPaths", "QLockFile", "QProcessEnvironment")


def _python_files():
    """The text of each Python file of the package, by its path within it."""
    texts = {}
    files = QDirIterator(_PACKAGE, ["*.py"], QDir.Filter.Files,
                         QDirIterator.IteratorFlag.Subdirectories)
    while files.hasNext():
        path = files.next()
        with open(path, encoding="utf-8") as file:
            texts[path.removeprefix(_PACKAGE)] = file.read()
    return texts


def _names(text):
    """Every name in a text, whole, a comment's words as much as code's."""
    return set("".join(
        letter if letter.isalnum() or letter == "_" else " "
        for letter in text).split())


def _typed_as_a_place(text):
    """Each name of the convention that a text types as a path or a part of
    one: between two quotes, two slashes, or one of each."""
    ends = ("\"", "'", "/")
    return [name for name in ("vfi-data", *_CONVENTION)
            if any(before + name + after in text
                   for before in ends for after in ends)]


class Places(unittest.TestCase):

    def test_the_five_are_the_convention_s(self):
        for name, (place, expected) in _CONVENTION.items():
            with self.subTest(name):
                self.assertTrue(place() == expected,
                                "it is not where the convention has it")

    def test_the_data_folder_is_beside_the_repository_and_not_in_it(self):
        for name, (place, _) in _CONVENTION.items():
            with self.subTest(name):
                inside = place().startswith(_REPOSITORY + "/")
                self.assertEqual(inside, name == "registry")

    def test_each_is_a_whole_path_in_plain_text(self):
        for name, (place, _) in _CONVENTION.items():
            with self.subTest(name):
                self.assertIs(type(place()), str)
                self.assertTrue(QDir.isAbsolutePath(place()),
                                "it is not a whole path")
                steps = place().split("/")
                self.assertFalse(".." in steps or "." in steps,
                                 "a step is left in it")

    def test_worked_out_twice_they_are_the_same(self):
        for name, (place, _) in _CONVENTION.items():
            with self.subTest(name):
                self.assertTrue(place() == place(), "the two differ")


class ThePackage(unittest.TestCase):

    def setUp(self):
        self.texts = _python_files()
        self.assertIn(_STATES_THE_CONVENTION, self.texts)
        self.assertIn("__main__.py", self.texts)

    def test_no_file_names_a_way_to_write_a_file(self):
        for file, text in self.texts.items():
            with self.subTest(file):
                self.assertEqual(
                    [name for name in _REFUSED if name in _names(text)], [])

    def test_no_other_file_types_a_name_of_the_convention(self):
        for file, text in self.texts.items():
            if file == _STATES_THE_CONVENTION:
                continue
            with self.subTest(file):
                self.assertEqual(_typed_as_a_place(text), [])
