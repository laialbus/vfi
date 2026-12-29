"""The look is one file: no other QML file states a colour, a family, or a
number but zero and one.

Each QML file is read as text, a comment as much as code, so a number in a
comment is reworded as one in a binding is moved to the look.

What this reader cannot see, said here rather than left to be found: a colour
named in a string that is bound to anything but a colour's property, a colour
or a number handed in by a model, and a number worked out from the look's.
"""

import unittest

from PySide6.QtCore import QDir, QDirIterator

from vfi_shell import window

_LOOK = "Look.qml"

# The trial list states sizes and colours of its own. It settles nothing of
# the look and goes with the trial, in the task that builds the list. No other
# file is left out.
_LEFT_OUT = "TrialList.qml"

_FOLDER = window.QML.toLocalFile()

_HEX = "0123456789abcdefABCDEF"
_SHORTEST_HEX_COLOUR = 3

# What makes a colour from numbers or from another colour.
_COLOUR_MAKERS = ("rgba", "hsla", "hsva", "color", "darker", "lighter",
                  "tint", "alpha")


def _in_a_name(letter):
    return letter.isalnum() or letter in "_$"


def _qml_files():
    """The text of each QML file in the one folder, by its name."""
    texts = {}
    names = QDir(_FOLDER).entryList(
        ["*.qml"], QDir.Filter.Files, QDir.SortFlag.Name)
    for name in names:
        with open(_FOLDER + name, encoding="utf-8") as file:
            texts[name] = file.read()
    return texts


def _numbers_and_hex_colours(line):
    """Each number but zero and one, and each colour written in hex."""
    found = []
    at = 0
    while at < len(line):
        letter = line[at]
        if letter == "#":
            end = at + 1
            while end < len(line) and line[end] in _HEX:
                end += 1
            if end - at - 1 >= _SHORTEST_HEX_COLOUR:
                found.append("the colour " + line[at:end])
                at = end
                continue
        if letter.isdigit() and not (at and _in_a_name(line[at - 1])):
            end = at
            while end < len(line) and (
                    _in_a_name(line[end]) or line[end] == "."):
                end += 1
            number = line[at:end].rstrip(".")
            if number not in ("0", "1"):
                found.append("the number " + number)
            at = end
            continue
        at += 1
    return found


def _bound_to(lines, at, name):
    """What a line binds to a property whose name ends as given, where it
    binds one: the rest of the line, and the lines the value runs on to."""
    line = lines[at]
    start = line.find(name)
    while start >= 0:
        after = line[start + len(name):]
        if after.lstrip().startswith(":"):
            value = after.lstrip()[1:]
            follows = at + 1
            while follows < len(lines) and (
                    not value.strip()
                    or lines[follows].strip().startswith(("?", ":"))):
                value += " " + lines[follows]
                follows += 1
            return value
        start = line.find(name, start + 1)
    return None


def _holds_a_string(value):
    return value is not None and ('"' in value or "'" in value)


def _stated(text):
    """Each colour, family and number a QML file states, with its line."""
    found = []
    lines = text.splitlines()
    for at, line in enumerate(lines):
        here = _numbers_and_hex_colours(line)
        if any("Qt." + maker + "(" in line for maker in _COLOUR_MAKERS):
            here.append("a colour made in place")
        declared = line.partition("property color ")[2].partition(":")[2]
        if (_holds_a_string(_bound_to(lines, at, "olor"))
                or _holds_a_string(declared or None)):
            here.append("a colour by its name")
        if (_holds_a_string(_bound_to(lines, at, "family"))
                or "Qt.font(" in line or "FontLoader" in line):
            here.append("a family")
        found += ["line " + str(at + 1) + ": " + what for what in here]
    return found


class LookTest(unittest.TestCase):

    maxDiff = None

    @classmethod
    def setUpClass(cls):
        cls.files = _qml_files()
        cls.views = {name: text for name, text in cls.files.items()
                     if name not in (_LOOK, _LEFT_OUT)}

    def planted(self, *lines):
        """What is found in a file that is not the look's, once the lines
        are planted in it, and not found in it as it stands."""
        text = self.views["Main.qml"]
        self.assertEqual(_stated(text), [])
        count = len(text.splitlines())
        return [found.partition(": ")[2]
                for found in _stated(text + "\n".join(lines) + "\n")
                if int(found.split(":")[0].removeprefix("line ")) > count]

    def test_no_file_but_the_look_s_states_a_colour_a_family_or_a_number(self):
        self.assertIn(_LOOK, self.files)
        self.assertIn("Main.qml", self.views)
        self.assertIn("Samples.qml", self.views)
        self.assertGreater(len(self.views), 2)
        for name, text in self.views.items():
            self.assertEqual(_stated(text), [], name)

    def test_the_file_left_out_is_the_trial_s_and_does_state_them(self):
        self.assertIn(_LEFT_OUT, self.files)

        stated = " ".join(_stated(self.files[_LEFT_OUT]))

        self.assertIn("the colour #", stated)
        self.assertIn("the number ", stated)
        self.assertEqual(
            sorted(set(self.files) - set(self.views)),
            sorted([_LOOK, _LEFT_OUT]))

    def test_the_look_s_file_is_where_they_are_stated(self):
        stated = " ".join(_stated(self.files[_LOOK]))

        self.assertIn("the colour #", stated)
        self.assertIn("the number ", stated)

    def test_a_planted_colour_is_caught(self):
        for lines, what in (
                (['Rectangle { color: "#101010" }'], "the colour #101010"),
                (["Rectangle { color: '#abc' }"], "the colour #abc"),
                (['Rectangle { color: "tomato" }'], "a colour by its name"),
                (['Rectangle { border.color: "tomato" }'],
                 "a colour by its name"),
                (['TextInput { selectionColor: "transparent" }'],
                 "a colour by its name"),
                (["Rectangle {", "    color:", '        "tomato"', "}"],
                 "a colour by its name"),
                (["Rectangle {", "    color: frame.shown",
                  '        ? "tomato"', "        : theLook.ink", "}"],
                 "a colour by its name"),
                (['Item { property color tint: "tomato" }'],
                 "a colour by its name"),
                (['Item { readonly property color tint: "tomato" }'],
                 "a colour by its name"),
                (["Rectangle { color: Qt.rgba(0, 0, 0, 1) }"],
                 "a colour made in place"),
                (["Rectangle { color: Qt.darker(theLook.ink) }"],
                 "a colour made in place"),
        ):
            with self.subTest(lines=lines):
                self.assertIn(what, self.planted(*lines))

    def test_a_planted_number_is_caught(self):
        for line, what in (
                ("Item { width: 240 }", "the number 240"),
                ("Item { opacity: 0.5 }", "the number 0.5"),
                ("Item { opacity: .5 }", "the number 5"),
                ("Item { x: -3 }", "the number 3"),
                ("Item { scale: 1.5 }", "the number 1.5"),
                ("Item { scale: 1.0 }", "the number 1.0"),
                ("Item { z: 1e3 }", "the number 1e3"),
                ("Item { width: 0x10 }", "the number 0x10"),
                ("Item { width: parent.width / 2 }", "the number 2"),
                ("Item { width: 2*height }", "the number 2"),
                ("import QtQuick 2.15", "the number 2.15"),
                ("// A row is 40 high.", "the number 40"),
                ('Text { text: "12 rows" }', "the number 12"),
        ):
            with self.subTest(line=line):
                self.assertIn(what, self.planted(line))

    def test_a_planted_family_is_caught(self):
        for lines in (
                ['Text { font.family: "Serif" }'],
                ["Text {", "    font.family:", '        "Serif"', "}"],
                ['Text { font { family: "Serif" } }'],
                ['Text { font: Qt.font({ family: "Serif" }) }'],
                ['FontLoader { source: "planted.ttf" }'],
        ):
            with self.subTest(lines=lines):
                self.assertIn("a family", self.planted(*lines))

    def test_what_a_view_may_write_is_not_caught(self):
        for line in (
                "Item { opacity: shown ? 1 : 0 }",
                "Item { visible: opacity > 0 }",
                "Rectangle { color: theLook.ink }",
                "Rectangle { color: held ? theLook.ink : theLook.quietInk }",
                "Rectangle { border.color: theLook.quietInk }",
                "Item { property color tint: theLook.ink }",
                "Text { font.family: theLook.family }",
                "Text { font.pixelSize: theLook.typeBody }",
                "Item { width: theLook.spaceNear + theLook.rule }",
                "Item { focus: event.key === Qt.Key_0 }",
                "Item { id: column2 }",
                'Text { text: "# a remark" }',
                'Item { objectName: "colorOfNothing" }',
        ):
            with self.subTest(line=line):
                self.assertEqual(self.planted(line), [])

    def test_every_property_of_the_look_is_named_and_read_only(self):
        properties = [line.strip()
                      for line in self.files[_LOOK].splitlines()
                      if " property " in " " + line.strip()
                      and not line.strip().startswith("//")]

        self.assertGreater(len(properties), 0)
        for line in properties:
            self.assertTrue(line.startswith("readonly property "), line)
        named = [line.split()[3].rstrip(":") for line in properties]
        self.assertEqual(len(set(named)), len(named))
        # Each number and colour stands on the line of a property that
        # names it, and nowhere else outside a comment.
        for line in self.files[_LOOK].splitlines():
            if not line.strip().startswith("//"):
                self.assertTrue(
                    not _numbers_and_hex_colours(line)
                    or line.strip().startswith("readonly property "), line)

    def test_the_look_has_four_colours_and_one_family(self):
        properties = [line.split() for line in self.files[_LOOK].splitlines()
                      if line.strip().startswith("readonly property ")]

        colours = [words[3] for words in properties if words[2] == "color"]
        self.assertEqual(
            colours, ["ground:", "ink:", "quietInk:", "furtherInk:"])
        self.assertEqual(
            [words[3] for words in properties if "amily" in words[3]],
            ["family:"])

    def test_each_window_makes_the_look_once_and_no_view_makes_one(self):
        makes = {name: text.count("Look {")
                 for name, text in self.files.items() if "Look {" in text}

        self.assertEqual(makes, {"Main.qml": 1, "Samples.qml": 1})

    def test_all_qml_stands_in_the_one_folder(self):
        package = QDir(_FOLDER)
        self.assertTrue(package.cdUp())
        found = []
        walk = QDirIterator(
            package.absolutePath(), ["*.qml"], QDir.Filter.Files,
            QDirIterator.IteratorFlag.Subdirectories)
        while walk.hasNext():
            found.append(walk.next())

        self.assertEqual(
            sorted(found),
            sorted(QDir(_FOLDER).absoluteFilePath(name)
                   for name in self.files))

    def test_no_file_imports_but_qt_quick_or_names_what_checks_typing(self):
        for name, text in self.files.items():
            imports = [line.strip() for line in text.splitlines()
                       if line.strip().startswith("import")]
            self.assertEqual(imports, ["import QtQuick"], name)
            self.assertNotIn("Shapes", text, name)
            # A field checks nothing a person types, so none names one of
            # Qt's validators or a mask.
            self.assertNotIn("alidator", text, name)
            self.assertNotIn("inputMask", text, name)
