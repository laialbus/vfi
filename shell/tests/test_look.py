"""The look is one file: no other QML file states a colour, a family, or a
number but zero and one.

Each QML file is read as text, a comment as much as code, so a number in a
comment is reworded as one in a binding is moved to the look.

What this reader cannot see, said here rather than left to be found: a colour
named in a string that is bound to anything but a colour's property, a colour
or a number handed in by a model, and a number worked out from the look's.

The look has two modes, and each text can be read on its ground in each. The
ratio that says so is worked out here, from the look's own colours as Qt hands
them, and in no file of the shell's package.
"""

import unittest

from PySide6.QtCore import QDir, QDirIterator, Qt, QUrl
from PySide6.QtGui import QColor, QFontDatabase, QGuiApplication
from PySide6.QtQml import QQmlComponent, QQmlEngine
from PySide6.QtQuick import QQuickWindow

from vfi_shell import window

_LOOK = "Look.qml"
# What the sign of a resting pointer is kept in, and a size to draw it at.
_PRESS = "Press.qml"
_SIDE = 40
# The first sign of a resting pointer the owner saw was a wash of the light
# mode's ground, with a line above it and one below. This is that wash as Qt
# drew it, and the ground it was drawn on. The background that took its place
# stands no nearer to its own ground than the wash did, in either mode.
_WASH, _UNDER_THE_WASH = "#e2e1dc", "#f2f0eb"

_FOLDER = window.QML.toLocalFile()

_HEX = "0123456789abcdefABCDEF"
_SHORTEST_HEX_COLOUR = 3

# What would make more of the window than colours, shapes and words: a blur, a
# shadow, a gradient, or what draws one.
_NOT_BUILT = ("Gradient", "gradient", "layer", "MultiEffect", "ShaderEffect",
              "ShaderEffectSource", "BorderImage", "Canvas", "shadow", "blur")

# What makes a colour from numbers or from another colour.
_COLOUR_MAKERS = ("rgba", "hsla", "hsva", "color", "darker", "lighter",
                  "tint", "alpha")


# The files that lay the ground's own colour down again: inside a field's
# outline, under the words a signed press says beside itself, and in the
# proposal on the page of samples.
_LAYS_A_GROUND = ("Field.qml", "Press.qml", "Samples.qml")

# The one property of the look that may be set, whole: which mode, bound to
# what the system states.
_MODE = "property int mode: Application.styleHints.colorScheme"

# The family the look asks for by name, and one that no machine has.
_ASKED = "Charter"
_NO_FAMILY = "No Family Has This Name"

_VOICES = ("heading", "label", "figure", "note")

_MODES = (Qt.ColorScheme.Light, Qt.ColorScheme.Dark)

# The measure, each number of it named once. Every passage quoted is from "Web
# Content Accessibility Guidelines (WCAG) 2.2", W3C Recommendation 12 December
# 2024, https://www.w3.org/TR/WCAG22/, opened on 2026-12-30.
#
# Success Criterion 1.4.3, Contrast (Minimum): "The visual presentation of
# text and images of text has a contrast ratio of at least 4.5:1". It asks
# less of "Large-scale text", which is "with at least 18 point or 14 point
# bold". The look sets its sizes in pixels and that page does not say how many
# make a point, so no size is taken to be large and every text is held to
# this.
_LEAST_FOR_A_TEXT = 4.5
# Success Criterion 1.4.11, Non-text Contrast: "The visual presentation of the
# following have a contrast ratio of at least 3:1 against adjacent color(s)",
# which are "Visual information required to identify user interface components
# and states" and "Parts of graphics required to understand the content".
_LEAST_FOR_A_THING = 3
# "contrast ratio": "(L1 + 0.05) / (L2 + 0.05), where L1 is the relative
# luminance of the lighter of the colors, and L2 is the relative luminance of
# the darker of the colors."
_ADDED_TO_EACH = 0.05
# "relative luminance": "L = 0.2126 * R + 0.7152 * G + 0.0722 * B".
_OF_RED = 0.2126
_OF_GREEN = 0.7152
_OF_BLUE = 0.0722
# "if RsRGB <= 0.04045 then R = RsRGB/12.92 else R = ((RsRGB+0.055)/1.055) ^
# 2.4", and the same of green and of blue, where "RsRGB = R8bit/255".
_LOW = 0.04045
_LOW_OVER = 12.92
_HIGH_ADDED = 0.055
_HIGH_OVER = 1.055
_HIGH_POWER = 2.4
_EIGHT_BIT = 255
# "Contrast ratios can range from 1 to 21", and a relative luminance is
# "normalized to 0 for darkest black and 1 for lightest white".
_GREATEST = 21


def _part(eight_bit):
    """What one of a colour's three parts adds to its relative luminance."""
    part = eight_bit / _EIGHT_BIT
    if part <= _LOW:
        return part / _LOW_OVER
    return ((part + _HIGH_ADDED) / _HIGH_OVER) ** _HIGH_POWER


def _luminance(colour):
    return (_OF_RED * _part(colour.red())
            + _OF_GREEN * _part(colour.green())
            + _OF_BLUE * _part(colour.blue()))


def _ratio(one, other):
    """The contrast ratio of two colours, as the measure gives it."""
    lighter, darker = sorted(
        (_luminance(one), _luminance(other)), reverse=True)
    return (lighter + _ADDED_TO_EACH) / (darker + _ADDED_TO_EACH)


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


def _names(text):
    """Each name a text writes, a dotted path as its parts."""
    names = []
    name = ""
    for letter in text + " ":
        if _in_a_name(letter):
            name += letter
        elif name:
            names.append(name)
            name = ""
    return names


def _code(text):
    """The lines of a QML file that are no comment."""
    return [line for line in text.splitlines()
            if not line.strip().startswith("//")]


def _made_of(names, text, files):
    """The kind that a kind is made of in the end, where a QML file makes it
    inline. It is named as in the file, with the file it is in before it where
    that is another."""
    *of, kind = names
    text = files.get(".".join([*of[-1:], "qml"]), text)
    for words in map(_names, _code(text)):
        if words[:2] == ["component", kind]:
            return _made_of(words[2:], text, files)
    return kind


def _colours_read(text, colours, files):
    """Each colour a QML file binds: the kind of thing that binds it, whether
    that thing is the file's outermost, the property bound, a dotted one whole,
    and each colour of the look the binding names. A kind made of another, inline, in the
    file or in another it names, is read as the one it is made of."""
    read = []
    kinds = []
    lines = _code(text)
    for at, line in enumerate(lines):
        value = _bound_to(lines, at, "olor")
        if value is not None:
            bound = ".".join(_names(line.partition(":")[0])[-2:]
                             if "." in line.partition(":")[0]
                             else _names(line.partition(":")[0])[-1:])
            read.append((kinds[-1], len(kinds) == 1, bound,
                         [name for name in _names(value) if name in colours]))
        if line.strip().endswith("{"):
            kinds.append(_made_of(_names(line), text, files))
        elif line.strip().startswith("}"):
            kinds.pop()
    return read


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
                     if name != _LOOK}
        QQuickWindow.setSceneGraphBackend("software")
        cls.app = QGuiApplication.instance() or QGuiApplication(
            ["vfi-shell-test", "-platform", "offscreen"])
        cls.engine = QQmlEngine()
        cls.component = QQmlComponent(
            cls.engine, window.QML.resolved(QUrl(_LOOK)))

    @classmethod
    def tearDownClass(cls):
        del cls.component
        del cls.engine

    def setUp(self):
        # A look of the test's own, as Qt makes it from the look's file, so
        # that a mode one test sets is not the mode another finds.
        self.look = self.component.create()
        # Each further component a test makes: a look goes when its own does.
        self.made = []
        errors = [error.toString() for error in self.component.errors()]
        self.assertEqual(errors, [], "\n".join(errors))

    def colour_lines(self):
        """The line of each colour of the look, as its words, by its name."""
        lines = [line.split() for line in self.files[_LOOK].splitlines()
                 if line.strip().startswith("readonly property color ")]
        return {words[3].rstrip(":"): words for words in lines}

    def in_mode(self, mode):
        """Each colour of the look in a mode, by its name, as Qt hands it."""
        self.assertTrue(self.look.setProperty("mode", mode.value))
        return {name: self.look.property(name)
                for name in self.colour_lines()}

    def asking_for(self, family):
        """A look made from the look's own file, but for the family it asks
        for by name."""
        text = self.files[_LOOK]
        self.assertEqual(text.count('"' + _ASKED + '"'), 1)
        component = QQmlComponent(self.engine)
        component.setData(
            text.replace('"' + _ASKED + '"', '"' + family + '"').encode(),
            window.QML.resolved(QUrl(_LOOK)))
        self.made.append(component)
        look = component.create()
        errors = [error.toString() for error in component.errors()]
        self.assertEqual(errors, [], "\n".join(errors))
        self.assertEqual(look.property("wordsFamilyAsked"), family)
        return look

    def voices(self, look):
        """The family, the size and the weight of each of the four."""
        return {name: tuple(look.property(name + part)
                            for part in ("Family", "Size", "Weight"))
                for name in _VOICES}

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
        self.assertIn("ViewList.qml", self.views)
        self.assertIn("ViewCompany.qml", self.views)
        self.assertIn("CompanyFigures.qml", self.views)
        self.assertGreater(len(self.views), 2)
        # No file is excused: every one but the look's own is read here.
        self.assertEqual(set(self.files) - set(self.views), {_LOOK})
        for name, text in self.views.items():
            self.assertEqual(_stated(text), [], name)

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

    def test_every_property_of_the_look_is_named_and_one_may_be_set(self):
        properties = [line.strip()
                      for line in self.files[_LOOK].splitlines()
                      if " property " in " " + line.strip()
                      and not line.strip().startswith("//")]

        self.assertGreater(len(properties), 0)
        # The one that may be set says which mode, and is no colour, size or
        # family.
        self.assertEqual(
            [line for line in properties
             if not line.startswith("readonly property ")],
            [_MODE])
        named = [line.removeprefix("readonly ").split()[2].rstrip(":")
                 for line in properties]
        self.assertEqual(len(set(named)), len(named))
        # Each number and colour stands on the line of a property that
        # names it, and nowhere else outside a comment.
        for line in self.files[_LOOK].splitlines():
            if not line.strip().startswith("//"):
                self.assertTrue(
                    not _numbers_and_hex_colours(line)
                    or line.strip().startswith("readonly property "), line)

    def test_the_frame_and_the_samples_alone_set_the_mode_and_no_view_reads_it(
            self):
        sets = {}
        for name, text in self.files.items():
            if name == _LOOK:
                continue
            for line in _code(text):
                names = _names(line)
                # A colour is read by its one name, whatever the mode.
                for of_the_mode in ("dark", "colorScheme", "ColorScheme",
                                    "styleHints"):
                    self.assertNotIn(of_the_mode, names, name)
                if {"mode", "otherMode", "otherIsLight"} & set(names):
                    sets.setdefault(name, []).append(line.strip())

        self.assertEqual(
            sets,
            # The frame reads which mode a press turns to for its words and its
            # sign alone.
            {"Main.qml": ["words: frame.modeWords[theLook.otherMode]",
                          "onPressed: theLook.mode = theLook.otherMode",
                          "sun: theLook.otherIsLight"],
             "Samples.qml": ["onPressed: theLook.mode = theLook.otherMode"]})

    def test_the_look_has_ten_colours_in_each_mode_and_two_families(self):
        properties = [line.split() for line in self.files[_LOOK].splitlines()
                      if line.strip().startswith("readonly property ")]

        colours = [words[3] for words in properties if words[2] == "color"]
        self.assertEqual(
            colours,
            ["ground:", "ink:", "quietInk:", "absentInk:", "notedInk:",
             "pressInk:", "chosenInk:", "ruleInk:", "columnInk:",
             "restedTint:"])
        self.assertEqual(
            [words[3] for words in properties if "amily" in words[3]],
            ["family:", "wordsFamilyAsked:", "wordsFamily:",
             "headingFamily:", "labelFamily:", "figureFamily:",
             "noteFamily:"])
        # The system's own and the one asked for by name, and no third.
        self.assertEqual(
            self.look.property("family"), self.app.font().family())
        self.assertEqual(self.look.property("wordsFamilyAsked"), _ASKED)
        self.assertIn(
            self.look.property("wordsFamily"),
            (_ASKED, self.look.property("family")))
        for name, (family, _, _) in self.voices(self.look).items():
            self.assertIn(
                family, (self.look.property("family"),
                         self.look.property("wordsFamily")), name)
        # The two modes name the same colours: each colour's one line gives
        # the dark mode's value and then the light mode's, and no third.
        written = {}
        for name, words in self.colour_lines().items():
            choice = words[4:]
            self.assertEqual(
                [word for word in choice if not word.startswith('"')],
                ["dark", "?", ":"], name)
            self.assertEqual(
                [word.startswith('"') for word in choice],
                [False, False, True, False, True], name)
            dark, light = choice[2], choice[4]
            for value in (dark, light):
                self.assertEqual(
                    _numbers_and_hex_colours(value),
                    ["the colour " + value.strip('"')], name)
                self.assertEqual(len(value), len('"#rrggbb"'), name)
            self.assertNotEqual(dark, light, name)
            written[name] = {Qt.ColorScheme.Dark: dark.strip('"'),
                             Qt.ColorScheme.Light: light.strip('"')}
        self.assertEqual(len(written), len(colours))
        for mode in _MODES:
            with self.subTest(mode=mode):
                handed = self.in_mode(mode)
                self.assertEqual(
                    {name: colour.name() for name, colour in handed.items()},
                    {name: values[mode] for name, values in written.items()})
                # One colour to a job: no two jobs share a value.
                self.assertEqual(
                    len({colour.name() for colour in handed.values()}),
                    len(colours))
                self.assertIs(
                    self.look.property("dark"), mode is Qt.ColorScheme.Dark)

    def test_no_two_of_the_four_voices_are_alike_and_the_type_is_few(self):
        sizes = [self.look.property(name) for name in (
            "typeSmall", "typeBody", "typeLarge")]
        # Whether or not the machine has the family asked for.
        for look in (self.look, self.asking_for(_NO_FAMILY)):
            voices = self.voices(look)
            self.assertEqual(len(set(voices.values())), len(_VOICES), voices)
            families, used, weights = map(set, zip(*voices.values()))
            self.assertLessEqual(len(families), 2)
            self.assertLessEqual(used, set(sizes))
            self.assertEqual(
                weights, {look.property("weightPlain"),
                          look.property("weightFigure")})
            self.assertEqual(len(weights), 2)

    def test_a_family_the_machine_lacks_falls_back_to_the_system_s_own(self):
        has = QFontDatabase.families()
        self.assertNotIn(_NO_FAMILY, has)

        lacking = self.asking_for(_NO_FAMILY)

        self.assertEqual(
            lacking.property("wordsFamily"), self.app.font().family())
        for name, (family, _, _) in self.voices(lacking).items():
            self.assertEqual(family, self.app.font().family(), name)
        # And one it has is the one set.
        for family in has[:1]:
            having = self.asking_for(family)
            self.assertEqual(having.property("wordsFamily"), family)
            self.assertEqual(having.property("headingFamily"), family)
            self.assertEqual(having.property("noteFamily"), family)
        self.assertEqual(
            self.look.property("wordsFamily"),
            _ASKED if _ASKED in has else self.app.font().family())

    def test_the_look_opens_in_the_mode_the_system_states(self):
        stated = self.app.styleHints().colorScheme()

        self.assertEqual(self.look.property("mode"), stated.value)
        self.assertIs(
            self.look.property("dark"), stated is Qt.ColorScheme.Dark)
        self.assertEqual(
            self.look.property("otherMode"),
            (Qt.ColorScheme.Light if stated is Qt.ColorScheme.Dark
             else Qt.ColorScheme.Dark).value)

    def test_where_the_system_states_no_mode_the_look_is_the_light_one(self):
        light = self.in_mode(Qt.ColorScheme.Light)
        dark = self.in_mode(Qt.ColorScheme.Dark)

        unknown = self.in_mode(Qt.ColorScheme.Unknown)

        self.assertIs(self.look.property("dark"), False)
        self.assertEqual(unknown, light)
        self.assertNotEqual(unknown, dark)
        self.assertEqual(
            self.look.property("otherMode"), Qt.ColorScheme.Dark.value)

    def read_by_kind(self, files, colours):
        """The colours of the look that files read, by the kind of thing
        that reads each: a text, a selection's text, a selection, a ground,
        a thing that is no text, and the background of a thing a pointer
        rests on."""
        texts, selected, selections, grounds, things, rested = (
            set(), set(), set(), set(), set(), set())
        for name, text in files.items():
            for kind, outermost, bound, names in _colours_read(
                    text, colours, self.files):
                reads = (name, kind, bound)
                # Read from the look, and nowhere else.
                self.assertGreater(len(names), 0, reads)
                if kind in ("Text", "TextInput") and bound == "color":
                    texts.update(names)
                elif kind == "TextInput" and bound == "selectedTextColor":
                    selected.update(names)
                elif kind == "TextInput" and bound == "selectionColor":
                    selections.update(names)
                elif kind == "Rectangle" and bound == "color" and outermost:
                    grounds.update(names)
                elif (name in _LAYS_A_GROUND and kind == "Rectangle"
                      and bound == "color" and names == ["ground"]):
                    grounds.update(names)
                elif (kind == "Rectangle" and bound == "color"
                      and names == ["restedTint"]):
                    rested.update(names)
                elif kind == "Rectangle" and bound in (
                        "color", "border.color"):
                    things.update(names)
                else:
                    self.fail(
                        "a colour bound where none is read: %s" % (reads,))
        return texts, selected, selections, grounds, things, rested

    def test_each_text_can_be_read_on_its_ground_in_each_mode(self):
        colours = list(self.colour_lines())
        (texts, selected, selections, grounds, things,
         rested) = self.read_by_kind(self.views, colours)

        self.assertEqual(grounds, {"ground"})
        self.assertEqual(
            texts, {"ink", "quietInk", "absentInk", "notedInk", "pressInk"})
        # A selection in a field: its text, on the selection's own ground.
        self.assertEqual((selected, selections), ({"ground"}, {"quietInk"}))
        self.assertEqual(
            things, {"chosenInk", "ruleInk", "columnInk", "absentInk",
                     "pressInk"})
        # What stands on it is measured over what Qt draws, further down.
        self.assertEqual(rested, {"restedTint"})
        # No colour of the look is left unread, and so none unmeasured.
        self.assertEqual(
            texts | selected | selections | grounds | things | rested,
            set(colours))
        pairs = (
            [(text, ground, _LEAST_FOR_A_TEXT)
             for text in texts for ground in grounds]
            + [(text, ground, _LEAST_FOR_A_TEXT)
               for text in selected for ground in selections]
            + [(thing, ground, _LEAST_FOR_A_THING)
               for thing in things for ground in grounds])
        for mode in _MODES:
            handed = self.in_mode(mode)
            for stands, ground, least in pairs:
                with self.subTest(mode=mode, stands=stands, on=ground):
                    self.assertGreaterEqual(
                        _ratio(handed[stands], handed[ground]), least)

    def drawn_under_a_pointer(self):
        """The ground as it is drawn under a resting pointer, once it is seen
        to be drawn in one colour from side to side, with no line."""
        drawn_in = QQuickWindow()
        drawn_in.resize(_SIDE, _SIDE)
        drawn_in.setColor(self.look.property("ground"))
        component = QQmlComponent(
            self.engine, window.QML.resolved(QUrl(_PRESS)))
        self.made += [component, drawn_in]
        sign = component.createWithInitialProperties({
            "look": self.look, "parent": drawn_in.contentItem(),
            "width": _SIDE, "height": _SIDE, "rested": True})
        self.assertIsNotNone(sign, component.errorString())
        self.made.append(sign)
        drawn_in.show()
        image = drawn_in.grabWindow()
        middle, last = image.width() // 2, image.width() - 1
        (colour,) = {image.pixelColor(*at).name() for at in (
            *((middle, along) for along in range(last + 1)),
            *((along, middle) for along in range(last + 1)))}
        # And each corner shows the ground.
        for at in ((0, 0), (0, last), (last, 0), (last, last)):
            self.assertEqual(
                image.pixelColor(*at), self.look.property("ground"))
        return QColor(colour)

    def test_each_text_can_be_read_where_a_pointer_rests(self):
        texts, _, _, _, things, _ = self.read_by_kind(
            self.views, list(self.colour_lines()))
        for mode in _MODES:
            handed = self.in_mode(mode)
            rested = self.drawn_under_a_pointer()
            for stands, least in (
                    *((text, _LEAST_FOR_A_TEXT) for text in texts),
                    *((thing, _LEAST_FOR_A_THING) for thing in things)):
                with self.subTest(mode=mode, stands=stands):
                    self.assertGreaterEqual(
                        _ratio(handed[stands], rested), least)

    def test_the_background_under_a_pointer_is_seen_on_its_ground(self):
        least = _ratio(QColor(_WASH), QColor(_UNDER_THE_WASH))
        self.assertGreater(least, 1)
        for mode in _MODES:
            with self.subTest(mode=mode):
                ground = self.in_mode(mode)["ground"]
                self.assertGreaterEqual(
                    _ratio(self.drawn_under_a_pointer(), ground), least)
                # The page shows through it: it is laid thin and is no paint.
                alpha = self.look.property("restedAlpha")
                self.assertGreater(alpha, 0)
                self.assertLess(alpha, 1)

    def test_the_tint_is_for_a_resting_pointer_and_for_nothing_else(self):
        for name in ("restedTint", "restedAlpha"):
            read = {}
            for file, text in self.views.items():
                kind = None
                for words in map(_names, _code(text)):
                    if words[:1] == ["component"]:
                        kind = words[1]
                    if name in words:
                        read.setdefault((file, kind), []).append(words)
            # The one shared part, and the proposal on the page of samples.
            self.assertEqual(
                {where: len(lines) for where, lines in read.items()},
                {(_PRESS, "Answer"): 1, ("Samples.qml", "Glass"): 2}, name)
        # No other screen shows the proposal.
        self.assertEqual(
            [file for file, text in self.files.items()
             if any("Glass" in _names(line) for line in _code(text))],
            ["Samples.qml"])

    def test_one_file_says_how_round_a_corner_is(self):
        self.assertGreater(self.look.property("roundness"), 0)
        rounded = {}
        for file, text in self.views.items():
            lines = _code(text)
            for at, line in enumerate(lines):
                self.assertNotIn("topLeftRadius", line)
                self.assertNotIn("bottomLeftRadius", line)
                self.assertNotIn("topRightRadius", line)
                self.assertNotIn("bottomRightRadius", line)
                value = _bound_to(lines, at, "radius")
                if value is None:
                    continue
                # The look's, or the look's less the margin it is set in by.
                (_, *read) = _names(value)
                self.assertIn(
                    read[-1:] if read[-1:] == ["roundness"] else read[-3:],
                    (["roundness"], ["roundness", "anchors", "margins"],
                     ["answer", "anchors", "margins"]), (file, value))
                self.assertIn("roundness", read)
                rounded[file] = rounded.get(file, 0) + 1
        self.assertEqual(rounded, {
            # The background, and the sign beside what is open.
            "Press.qml": 2,
            # The sun's disc and its rays.
            "ModeSign.qml": 2,
            "Field.qml": 1,
            # The bed and the handle, here and of the years' bar.
            "Track.qml": 2, "CompanyFigures.qml": 2,
            # The bed, the handle and the mark of the row picked.
            "ViewList.qml": 3,
            # The mark, the bar's bed and handle, and the proposal's three.
            "Samples.qml": 6})

    def test_the_sizes_of_the_sign_keep_its_parts_round_and_apart(self):
        size = self.look.property
        # A corner can be no rounder than the look's, so a wider disc would
        # have straight sides.
        self.assertLessEqual(size("sunDisc"), 2 * size("roundness"))
        self.assertLessEqual(size("moonDisc"), size("signSize"))
        self.assertGreater(
            size("signSize") - 2 * size("sunRayLength"), size("sunDisc"))
        self.assertEqual(size("sunTurn") * size("sunRays"), 360)
        # The hollow opens the moon's disc on one side, and does not reach
        # its middle from there, so that the horns are seen.
        aside = 2 ** 0.5 * size("moonAside")
        self.assertGreater(
            aside + size("moonHollow") / 2, size("moonDisc") / 2)
        self.assertLess(aside, size("moonHollow") / 2)

    def test_the_sign_of_the_list_is_of_one_kind_with_the_sun_and_the_moon(
            self):
        size = self.look.property
        wide, high, line, corner, strip = (size("foldSign" + part) for part in (
            "Width", "Height", "Line", "Corner", "Strip"))
        # No larger than the room of a sign, and as wide as the moon.
        self.assertEqual(wide, size("moonDisc"))
        self.assertLess(high, wide)
        self.assertLessEqual(wide, size("signSize"))
        # It stands on whole pixels, so that its lines are not blurred.
        self.assertEqual((size("signSize") - wide) % 2, 0)
        self.assertEqual((size("signSize") - high) % 2, 0)
        self.assertEqual(line, size("sunRayWidth"))
        # Round on both sides of its line, and straight between two corners.
        self.assertGreater(corner, line)
        self.assertLess(2 * corner, high)
        # The filled side holds its corners, is told from a line, and is the
        # lesser part.
        self.assertGreaterEqual(strip, corner)
        self.assertGreater(strip, 2 * line)
        self.assertLess(strip, wide - strip - line)

    def test_a_modern_look_brings_no_blur_shadow_or_gradient(self):
        for file, text in self.files.items():
            for line in _code(text):
                for name in _NOT_BUILT:
                    self.assertNotIn(name, _names(line), file)

    def test_the_measure_is_worked_out_as_its_page_gives_it(self):
        white = QColor(_EIGHT_BIT, _EIGHT_BIT, _EIGHT_BIT)
        black = QColor(0, 0, 0)

        self.assertEqual(_luminance(black), 0)
        self.assertAlmostEqual(_luminance(white), 1)
        self.assertAlmostEqual(_ratio(white, black), _GREATEST)
        self.assertAlmostEqual(_ratio(black, white), _GREATEST)
        self.assertEqual(_ratio(white, white), 1)
        self.assertEqual(_ratio(black, black), 1)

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
