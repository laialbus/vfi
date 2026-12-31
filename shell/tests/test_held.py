"""What the window holds until it closes: the two fields a person types the
price key and the declaration in, and the one object that holds the two.

The key and the declaration below are invented, and so is every word the two
fields show. No key of any price source and no person's name or address is
here, and nothing is read from a keychain, a file or the environment.

Each typed text is looked for, whole and by its pieces, in everything the
object and the two fields offer and in what is printed, and no message of a
failing test repeats one.

What these tests cannot see, said here rather than left to be found: what
Qt keeps of a typed text inside itself, what the system's clipboard holds,
and a picture of the screen.

Run by the tests' runner, this file opens nothing a person must watch.
Started by a person, from `shell/`, it opens the two fields:

    .venv/bin/python -m tests.test_held

They stand over invented words, in the mode the system states, and what is
typed in them goes nowhere but this window's memory, which ends with it.
"""

import sys
import unittest

from PySide6.QtCore import (
    QPoint,
    SIGNAL,
    QCoreApplication,
    QEvent,
    QMetaMethod,
    QMetaObject,
    QObject,
    QPointF,
    Qt,
    QTimer,
    QUrl,
    qInstallMessageHandler,
)
from PySide6.QtGui import QColor, QGuiApplication, QKeyEvent, QMouseEvent
from PySide6.QtQml import QQmlComponent, QQmlExpression, qmlContext
from PySide6.QtQuick import QQuickItem, QQuickView, QQuickWindow

from vfi_shell import window
from vfi_shell.held import Held

_SETTLE_MS = 200

# Invented, both. The key is no key of any price source, and the declaration
# names no person and no address that exists. Each begins or ends with a
# space and holds what a check would trim, fold or refuse, so that a
# character changed on the way is seen.
_KEY = " Zq#INVENTED+KEY/XyZZy=é<b>\\ "
_DECLARATION = "Made-Up Person <made.up@example.invalid> "

# The shortest piece of a typed text that is looked for: long enough that
# finding one is no chance, and short enough that a text trimmed, cut or
# folded into another still holds one.
_PIECE = 4

# Every word the two fields show, invented, until a view hands its own.
WORDS = {
    "keyWord": "Invented price key",
    "keyHint": "Type an invented key here, then press Return",
    "declarationWord": "Invented declaration",
    "declarationHint": "Type an invented name and address here",
}
_TITLE = "Invented: the two fields"

# Invented, and each longer than a field is wide.
_LONG_TEXT = (_KEY + _DECLARATION) * 2
_LONG_HINT = "An invented hint longer than its field. " * 4

_FIELDS = "Held.qml"
_LOOK = "Look.qml"
_SHARED_FIELD = "Field.qml"
# The shared field's line that has a dot stand at once.
_NO_DELAY = "            passwordMaskDelay: 0"

# What the object offers QML beyond what every object of Qt's does, and
# nothing else: a way to hand it each text, and whether each is held.
_OFFERED_METHODS = [
    ("signal", "keyHeldChanged()"),
    ("signal", "declarationHeldChanged()"),
    ("slot", "takeKey(QString)"),
    ("slot", "takeDeclaration(QString)"),
]
_OFFERED_PROPERTIES = [("keyHeld", "bool"), ("declarationHeld", "bool")]

# Printed on purpose, to show that what stands in for where Python prints
# and for where Qt does both hear.
_PRINTED_ON_PURPOSE = "An invented line, printed on purpose"

_MODES = (Qt.ColorScheme.Light, Qt.ColorScheme.Dark)

# How far a colour as drawn may be from the one worked out, in each part, and
# how far past a round corner, in pixels, the drawing softens its edge.
_A_STEP_OF_COLOUR = 2
_PAST_A_CORNER = 2.5


def _holds(text, typed):
    """Whether a text holds what was typed: the whole of it or any piece."""
    return any(typed[at:at + _PIECE] in text
               for at in range(len(typed) - _PIECE + 1))


def _under(item):
    """An item and every item under it, in the order they are laid out."""
    yield item
    for child in item.childItems():
        yield from _under(child)


def _named(item, name):
    return [found for found in _under(item) if found.objectName() == name]


def _asked(item, question):
    """What QML answers of an item, or None where it has no answer."""
    answer, undefined = QQmlExpression(
        qmlContext(item), item, question).evaluate()
    return None if undefined else answer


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


def _type(view, key, text=""):
    for kind in (QEvent.Type.KeyPress, QEvent.Type.KeyRelease):
        QCoreApplication.sendEvent(view, QKeyEvent(
            kind, key, Qt.KeyboardModifier.NoModifier, text))


def _colours(look):
    """Each colour of the look, by its name, as Qt hands it."""
    properties = [look.metaObject().property(at)
                  for at in range(look.metaObject().propertyCount())]
    return {found.name(): look.property(found.name())
            for found in properties if found.typeName() == "QColor"}


def _offered(held):
    """The methods and the properties an object offers QML beyond those of
    every object of Qt's: each method's kind and signature, and each
    property's name and type."""
    kinds = {QMetaMethod.MethodType.Signal: "signal",
             QMetaMethod.MethodType.Slot: "slot"}
    meta = held.metaObject()
    every = QObject.staticMetaObject
    methods = [meta.method(at)
               for at in range(every.methodCount(), meta.methodCount())]
    properties = [meta.property(at)
                  for at in range(every.propertyCount(), meta.propertyCount())]
    return ([(kinds.get(method.methodType(), "another kind"),
              bytes(method.methodSignature()).decode())
             for method in methods],
            [(found.name(), found.typeName()) for found in properties])


class _Printed:
    """Stands in for where Python prints: it keeps what is written to it and
    shows none of it."""

    def __init__(self):
        self.written = []

    def write(self, text):
        self.written.append(text)
        return len(text)

    def flush(self):
        pass


class _Operation:
    """Stands in for an operation of the engine's that is handed the key and
    the declaration as arguments. It keeps what it is handed and answers
    nothing."""

    def __init__(self):
        self.handed = []

    def ask(self, key, declaration):
        self.handed.append((key, declaration))


def load(held, words=None) -> QQuickView:
    """Loads the two fields into a view not yet shown.

    A QGuiApplication must exist before this is called. The fields make no
    look of their own, so one is made here from the look's file, as a view's
    frame makes one, and handed to them. The window's ground is the look's.

    Args:
        held: The object the fields hand what is typed to.
        words: Every word the fields show. The invented ones, where none is
            given.

    Returns:
        The view. Its status and errors say whether the file loaded.
    """
    view = QQuickView()
    view.setTitle(_TITLE)
    component = QQmlComponent(
        view.engine(), window.QML.resolved(QUrl(_LOOK)))
    look = component.create()
    # The view's from here on: a look goes with what made it otherwise.
    look.setParent(view)
    look.setObjectName("look")
    view.setInitialProperties({
        "look": look,
        "held": held,
        "padding": look.property("spaceApart"),
        **(WORDS if words is None else words),
    })
    view.setSource(window.QML.resolved(QUrl(_FIELDS)))
    view.setColor(look.property("ground"))
    QObject.connect(look, SIGNAL("groundChanged()"),
                    lambda: view.setColor(look.property("ground")))
    return view


class HeldTest(unittest.TestCase):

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
        self.printed = _Printed()
        was = (sys.stdout, sys.stderr)
        sys.stdout = sys.stderr = self.printed
        self.addCleanup(setattr, sys, "stdout", was[0])
        self.addCleanup(setattr, sys, "stderr", was[1])

        self.held = Held()
        self.heard = self.listen(self.held)
        self.view = load(self.held)
        # Each of Qt's errors names the file it is in, and is said whole.
        errors = [error.toString() for error in self.view.errors()]
        self.assertEqual(errors, [], "\n".join(errors))
        self.assertEqual(self.view.status(), QQuickView.Status.Ready)
        self.fields = self.view.rootObject()
        self.look = self.view.findChild(QObject, "look")
        self.view.show()
        self.settle()

    def settle(self):
        """Turns the event loop, then draws: a view lays out as it draws."""
        # Held and stopped: were this loop ended early, a timer left running
        # would end the next one early too.
        ends = QTimer()
        ends.setSingleShot(True)
        ends.setInterval(_SETTLE_MS)
        ends.timeout.connect(self.app.quit)
        ends.start()
        self.app.exec()
        ends.stop()
        self.assertFalse(self.view.grabWindow().isNull())

    def listen(self, held):
        """Each signal an object sends from here on, by its name, with what
        the signal carries."""
        heard = []
        meta = held.metaObject()
        for at in range(meta.methodCount()):
            method = meta.method(at)
            if method.methodType() != QMetaMethod.MethodType.Signal:
                continue
            name = bytes(method.name()).decode()
            getattr(held, name).connect(
                lambda *carried, name=name: heard.append((name, carried)))
        return heard

    def field(self, name):
        """One of the two fields, and what is typed in it."""
        (field,) = _named(self.fields, name)
        (typed,) = _named(field, "typed")
        return field, typed

    def type_into(self, name, text):
        """Types a text into a field, a character at a time, as a person
        does, and does not enter it."""
        _, typed = self.field(name)
        typed.forceActiveFocus()
        for letter in text:
            _type(self.view, Qt.Key.Key_unknown, letter)

    def enter(self, name):
        _, typed = self.field(name)
        typed.forceActiveFocus()
        _type(self.view, Qt.Key.Key_Return, "\r")

    def type_and_enter_both(self):
        self.type_into("key", _KEY)
        self.enter("key")
        self.type_into("declaration", _DECLARATION)
        self.enter("declaration")

    def said_by_the_qml(self):
        # Qt's own notices, such as a font it looked up where no screen is,
        # come under a category of Qt's. What a QML file gets wrong does not.
        return [text for category, text in self.messages
                if not category.startswith("qt.")]

    def everything_printed(self):
        """What Python printed and what Qt did, under any category."""
        return self.printed.written + [text for _, text in self.messages]

    def shown(self):
        """Every text the fields show, in the order it is laid out. What is
        typed in a field is no text of this kind."""
        return [item.property("text") for item in _under(self.fields)
                if item.inherits("QQuickText") and item.isVisible()]

    def assert_neither_in(self, texts, where):
        """Neither typed text, nor a piece of one, is among some texts. The
        message names where it was found, and never what."""
        self.assertGreater(len(texts), 0, where)
        for text in texts:
            self.assertIsInstance(text, str, where)
            self.assertFalse(_holds(text, _KEY), "the key is in " + where)
            self.assertFalse(
                _holds(text, _DECLARATION), "the declaration is in " + where)

    def offered_by_the_fields(self):
        """Every property of every item of the two fields, as QML reads it
        and as text, with the item's kind and the property's name."""
        offered = []
        for item in _under(self.fields):
            meta = item.metaObject()
            for at in range(meta.propertyCount()):
                name = meta.property(at).name()
                answer = _asked(item, "String(" + name + ")")
                self.assertIsInstance(answer, str, name)
                offered.append((meta.className() + "." + name, answer))
        return offered

    def offered_to_qml_by_the_object(self):
        """Every name QML finds on the object, and what QML reads there, as
        text."""
        names = _asked(self.fields, "Object.keys(held).join(' ')").split()
        return {name: _asked(self.fields, "String(held['" + name + "'])")
                for name in names}

    def test_the_typed_texts_are_invented_and_no_word_shown_holds_one(self):
        self.assertIn("INVENTED", _KEY)
        self.assertIn("Made-Up", _DECLARATION)
        self.assertTrue(_DECLARATION.strip().endswith(".invalid>"))
        # Neither is looked for in vain: each is long enough to have pieces,
        # the two share none, and no word the fields are handed holds one.
        for typed in (_KEY, _DECLARATION):
            self.assertGreater(len(typed), _PIECE)
            self.assertTrue(_holds("before" + typed + "after", typed))
            self.assertTrue(_holds(typed.strip().lower(), typed.lower()))
        self.assertFalse(_holds(_KEY, _DECLARATION))
        self.assertFalse(_holds(_DECLARATION, _KEY))
        self.assert_neither_in([*WORDS.values(), _TITLE], "a word shown")
        for word in (*WORDS.values(), _TITLE):
            self.assertIn("nvented", word)

    def test_the_fields_load_with_no_complaint_and_show_the_words_handed(self):
        self.assertEqual(
            self.shown(),
            [WORDS["keyWord"], WORDS["keyHint"],
             WORDS["declarationWord"], WORDS["declarationHint"]])
        for item in _under(self.fields):
            if item.inherits("QQuickText"):
                self.assertIs(
                    _asked(item, "textFormat === Text.PlainText"), True,
                    item.property("text"))
        self.assertEqual(self.said_by_the_qml(), [])
        self.assertEqual(self.printed.written, [])

    def test_other_words_handed_are_the_words_shown(self):
        other = {name: "Another invented word, for " + name
                 for name in WORDS}
        view = load(Held(), other)
        self.assertEqual(view.status(), QQuickView.Status.Ready)

        shown = [item.property("text") for item in _under(view.rootObject())
                 if item.inherits("QQuickText")]

        self.assertEqual(shown, [other["keyWord"], other["keyHint"],
                                 other["declarationWord"],
                                 other["declarationHint"]])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_two_are_the_shared_field_and_nothing_checks_typing(self):
        with open(window.QML.toLocalFile() + _FIELDS,
                  encoding="utf-8") as file:
            text = file.read()

        self.assertEqual(text.count("Field {"), 2)
        self.assertNotIn("TextInput", text)
        for name in ("key", "declaration"):
            _, typed = self.field(name)
            self.assertIsNone(typed.property("validator"), name)
            self.assertEqual(typed.property("inputMask"), "", name)
            self.assertIs(typed.property("acceptableInput"), True, name)

    def test_with_nothing_typed_no_key_and_no_declaration_is_handed(self):
        operation = _Operation()

        operation.ask(self.held.key(), self.held.declaration())

        self.assertEqual(operation.handed, [(None, None)])
        self.assertIs(self.held.keyHeld, False)
        self.assertIs(self.held.declarationHeld, False)
        self.assertIs(_asked(self.fields, "held.keyHeld"), False)
        self.assertIs(_asked(self.fields, "held.declarationHeld"), False)
        self.assertEqual(self.heard, [])

    def test_a_press_with_nothing_typed_hands_nothing_on(self):
        self.enter("key")
        self.enter("declaration")

        self.assertIsNone(self.held.key())
        self.assertIsNone(self.held.declaration())
        self.assertIs(self.held.keyHeld, False)
        self.assertIs(self.held.declarationHeld, False)
        self.assertEqual(self.heard, [])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_key_typed_reaches_an_operation_character_for_character(self):
        operation = _Operation()
        self.type_into("key", _KEY)
        self.assertIsNone(self.held.key())

        self.enter("key")
        operation.ask(self.held.key(), self.held.declaration())

        ((key, declaration),) = operation.handed
        self.assertIs(type(key), str)
        self.assertTrue(key == _KEY, "the key handed is not the key typed")
        self.assertIsNone(declaration)
        self.assertIs(self.held.keyHeld, True)
        self.assertIs(self.held.declarationHeld, False)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_declaration_typed_reaches_an_operation_as_typed(self):
        operation = _Operation()
        self.type_into("declaration", _DECLARATION)
        self.assertIsNone(self.held.declaration())

        self.enter("declaration")
        operation.ask(self.held.key(), self.held.declaration())

        ((key, declaration),) = operation.handed
        self.assertIs(type(declaration), str)
        self.assertTrue(declaration == _DECLARATION,
                        "the declaration handed is not the one typed")
        self.assertIsNone(key)
        self.assertIs(self.held.declarationHeld, True)
        self.assertIs(self.held.keyHeld, False)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_each_is_handed_again_for_as_long_as_the_object_stands(self):
        operation = _Operation()
        self.type_and_enter_both()

        operation.ask(self.held.key(), self.held.declaration())
        operation.ask(self.held.key(), self.held.declaration())

        self.assertTrue(
            operation.handed == [(_KEY, _DECLARATION)] * 2,
            "what is handed a second time is not what was typed")

    def test_the_key_s_field_shows_dots_and_no_character_of_the_key(self):
        field, typed = self.field("key")
        self.assertIs(field.property("hidesTyped"), True)
        self.assertIs(_asked(typed, "echoMode === TextInput.Password"), True)
        # No character stands as typed for a moment before its dot does. With
        # no screen Qt's own delay is none as well, so the value alone would
        # not tell a field that states none: the line is read in its file.
        self.assertEqual(typed.property("passwordMaskDelay"), 0)
        with open(window.QML.toLocalFile() + _SHARED_FIELD,
                  encoding="utf-8") as file:
            self.assertIn(_NO_DELAY, file.read().splitlines())
        dot = typed.property("passwordCharacter")
        self.assertEqual(len(dot), 1)
        self.assertNotIn(dot, _KEY)
        self.assertIn(WORDS["keyHint"], self.shown())

        typed.forceActiveFocus()
        for count, letter in enumerate(_KEY, start=1):
            _type(self.view, Qt.Key.Key_unknown, letter)
            self.assertTrue(
                typed.property("displayText") == dot * count,
                "the field shows something other than a dot for each"
                " character typed")

        self.assertNotIn(WORDS["keyHint"], self.shown())
        self.assert_neither_in(self.shown(), "a text the fields show")
        # The field holds what is typed until it is entered, and nothing but
        # the field does.
        self.assertTrue(field.property("typed") == _KEY)
        self.assertIsNone(self.held.key())
        self.assertEqual(typed.property("selectedText"), "")
        self.assertEqual(self.said_by_the_qml(), [])

    def test_the_declaration_s_field_shows_what_is_typed(self):
        field, typed = self.field("declaration")
        self.assertIs(field.property("hidesTyped"), False)
        self.assertIs(_asked(typed, "echoMode === TextInput.Normal"), True)

        typed.forceActiveFocus()
        for count, letter in enumerate(_DECLARATION, start=1):
            _type(self.view, Qt.Key.Key_unknown, letter)
            self.assertTrue(
                typed.property("displayText") == _DECLARATION[:count],
                "the field does not show the declaration as typed")

        self.assertNotIn(WORDS["declarationHint"], self.shown())
        self.assertIsNone(self.held.declaration())

    def drawn(self, item):
        """What the window draws where an item stands."""
        where = item.mapRectToScene(item.boundingRect()).toAlignedRect()
        return self.view.grabWindow().copy(where)

    def test_a_text_longer_than_its_field_is_not_drawn_over_its_word(self):
        for name, word in (("key", "keyWord"),
                           ("declaration", "declarationWord")):
            (beside,) = _named(self.fields, word)
            field, typed = self.field(name)
            was = self.drawn(beside)
            ground = was.copy()
            ground.fill(self.view.color())
            self.assertFalse(was == ground, "the word is not drawn")

            self.type_into(name, (_KEY + _DECLARATION) * 2)
            self.settle()

            self.assertGreater(
                typed.property("contentWidth"), field.width(), name)
            self.assertTrue(
                self.drawn(beside) == was,
                "what is typed is drawn over the word beside its field")

    def drawn_around(self, field):
        """What the window draws outside a field's edge, by the side of the
        field it is on, and what it draws inside."""
        image = self.view.grabWindow()
        edge = field.mapRectToScene(field.boundingRect()).toAlignedRect()
        left, top = edge.x(), edge.y()
        right, bottom = left + edge.width(), top + edge.height()
        sides = {
            "before its near edge": (0, top, left, edge.height()),
            "past its far edge": (
                right, top, image.width() - right, edge.height()),
            "above it": (0, 0, image.width(), top),
            "below it": (0, bottom, image.width(), image.height() - bottom),
        }
        for side, (_, _, width, height) in sides.items():
            self.assertGreater(min(width, height), 0, side)
        return ({side: image.copy(*where) for side, where in sides.items()},
                image.copy(edge))

    def assert_drawn_inside_alone(self, field, was, what):
        """What is drawn has changed inside a field's edge, and is as it was
        on every side of it."""
        outside, inside = self.drawn_around(field)
        was_outside, was_inside = was
        self.assertFalse(inside == was_inside, what + " is not drawn")
        for side, drawn in outside.items():
            with self.subTest(what=what, side=side):
                self.assertTrue(drawn == was_outside[side],
                                what + " is drawn outside the field")

    def test_a_text_longer_than_its_field_is_drawn_inside_its_edge(self):
        for name in ("key", "declaration"):
            field, typed = self.field(name)
            # The cursor leaves the other field before the first look.
            typed.forceActiveFocus()
            self.settle()
            was = self.drawn_around(field)

            self.type_into(name, _LONG_TEXT)
            self.settle()

            self.assertGreater(
                typed.property("contentWidth"), field.width(), name)
            self.assert_drawn_inside_alone(
                field, was, "the end of what is typed, in " + name)

            # With the cursor at its end a text runs out over the near edge,
            # and with the cursor at its start, over the far one.
            self.assertTrue(typed.setProperty("cursorPosition", 0))
            self.settle()
            self.assert_drawn_inside_alone(
                field, was, "the start of what is typed, in " + name)
            self.assertTrue(field.property("typed") == _LONG_TEXT,
                            "the field holds another text than was typed")

    def test_a_hint_longer_than_its_field_is_drawn_inside_its_edge(self):
        for name in ("key", "declaration"):
            field, _ = self.field(name)
            was = self.drawn_around(field)

            self.assertTrue(
                self.fields.setProperty(name + "Hint", _LONG_HINT))
            self.settle()

            (hint,) = [item for item in _under(field)
                       if item.property("text") == _LONG_HINT]
            self.assertGreater(
                hint.property("contentWidth"), field.width(), name)
            self.assert_drawn_inside_alone(
                field, was, "the hint, in " + name)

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

    def test_each_field_answers_a_resting_pointer_in_each_mode(self):
        for mode in _MODES:
            self.assertTrue(self.look.setProperty("mode", mode.value))
            for name in ("key", "declaration"):
                with self.subTest(mode=mode, field=name):
                    field, _ = self.field(name)
                    self.assert_answers(field)
                    (outline,) = _named(field, "outline")
                    self.assertEqual(
                        outline.mapRectToScene(outline.boundingRect()),
                        field.mapRectToScene(field.boundingRect()))
                    self.assertEqual(
                        _asked(outline, "border.width"),
                        self.look.property("rule"))
                    self.assert_round(outline, self.look.property("ruleInk"))
                    # The outline keeps its colour under a pointer.
                    at = outline.mapToScene(QPointF(
                        outline.width() / 2, outline.height() - 1)).toPoint()
                    for moves in (_leave, lambda view: _rest(view, field)):
                        moves(self.view)
                        self.assertEqual(
                            self.view.grabWindow().pixelColor(at),
                            self.look.property("ruleInk"))
                    (word,) = _named(self.fields, name + "Word")
                    _rest(self.view, word)
                    self.assertEqual(_signs(self.view.contentItem()), [])
        self.assertEqual(self.said_by_the_qml(), [])

    def test_a_field_is_typed_into_as_before_while_a_pointer_rests(self):
        field, typed = self.field("declaration")
        _rest(self.view, field)

        self.type_into("declaration", _DECLARATION)

        # What has the keyboard keeps its cursor.
        self.assertTrue(typed.hasActiveFocus())
        self.assertIs(typed.property("cursorVisible"), True)
        self.assertEqual(len(_signs(self.view.contentItem())), 1)
        self.enter("declaration")
        self.assertTrue(self.held.declaration() == _DECLARATION,
                        "the declaration handed is not the one typed")
        self.assertEqual(len(_signs(self.view.contentItem())), 1)

    def test_each_field_is_empty_once_its_text_is_taken(self):
        self.type_and_enter_both()

        for name, hint in (("key", WORDS["keyHint"]),
                           ("declaration", WORDS["declarationHint"])):
            field, typed = self.field(name)
            for holds in ("text", "displayText", "preeditText",
                          "selectedText"):
                self.assertEqual(typed.property(holds), "", name)
            self.assertEqual(field.property("typed"), "", name)
            self.assertEqual(typed.property("length"), 0, name)
            # And nothing brings it back.
            self.assertIs(typed.property("canUndo"), False, name)
            self.assertIs(typed.property("canRedo"), False, name)
            typed.forceActiveFocus()
            self.assertTrue(QMetaObject.invokeMethod(typed, "undo"))
            self.assertTrue(QMetaObject.invokeMethod(typed, "redo"))
            self.assertEqual(typed.property("text"), "", name)
            self.assertIn(hint, self.shown())
        self.assertIs(self.held.keyHeld, True)
        self.assertIs(self.held.declarationHeld, True)
        self.assertEqual(self.said_by_the_qml(), [])

    def test_neither_is_in_anything_the_fields_offer_once_taken(self):
        self.type_and_enter_both()
        self.settle()

        offered = self.offered_by_the_fields()

        names = [name for name, _ in offered]
        for expected in ("QQuickTextInput.text",
                         "QQuickTextInput.displayText",
                         "QQuickText.text"):
            self.assertIn(expected, names)
        self.assertTrue(any(name.endswith(".typed") for name in names))
        self.assertTrue(any(name.endswith(".held") for name in names))
        for name, answer in offered:
            self.assert_neither_in([answer], "the fields' " + name)
        self.assert_neither_in(self.shown(), "a text the fields show")
        self.assert_neither_in(
            [item.objectName() + " " for item in _under(self.fields)],
            "a name of the fields'")

    def test_neither_is_in_anything_the_object_offers_qml(self):
        self.type_and_enter_both()

        # What it offers is these and no more, and none carries a text out.
        self.assertEqual(
            _offered(self.held), (_OFFERED_METHODS, _OFFERED_PROPERTIES))
        read = self.offered_to_qml_by_the_object()
        for name in ("keyHeld", "declarationHeld", "takeKey",
                     "takeDeclaration", "keyHeldChanged"):
            self.assertIn(name, read)
        for name, answer in read.items():
            self.assert_neither_in([answer], "the object's " + name)
        self.assertEqual(
            (read["keyHeld"], read["declarationHeld"]), ("true", "true"))
        # QML reaches neither way Python is handed a text, by any name.
        for name in ("key", "declaration", "_key", "_declaration"):
            self.assertNotIn(name, read)
            self.assertIsNone(_asked(self.fields, "held." + name), name)
            self.assertIsNone(_asked(self.fields, "held." + name + "()"))
        meta = self.held.metaObject()
        for at in range(meta.propertyCount()):
            self.assert_neither_in(
                [str(self.held.property(meta.property(at).name()))],
                "a property of the object's")
        self.assertEqual(self.held.dynamicPropertyNames(), [])
        # A signal says that a text is held, and carries none.
        self.assertEqual(
            self.heard,
            [("keyHeldChanged", ()), ("declarationHeldChanged", ())])
        self.assert_neither_in(
            [repr(self.held), str(self.held)], "the object as text")
        self.assertTrue(self.held.key() == _KEY)
        self.assertTrue(self.held.declaration() == _DECLARATION)

    def test_being_handed_a_text_answers_qml_nothing(self):
        for hand in ("takeKey", "takeDeclaration"):
            answer, undefined = QQmlExpression(
                qmlContext(self.fields), self.fields,
                "held." + hand + "(keyWord)").evaluate()
            self.assertIs(undefined, True, hand)
            self.assertIsNone(answer, hand)

        self.assertEqual(self.held.key(), WORDS["keyWord"])
        self.assertEqual(self.held.declaration(), WORDS["keyWord"])
        self.assertIsNone(self.held.takeKey(WORDS["keyWord"]))
        self.assertIsNone(self.held.takeDeclaration(WORDS["keyWord"]))
        self.assertEqual(self.said_by_the_qml(), [])

    def test_nothing_printed_holds_either(self):
        operation = _Operation()

        self.type_and_enter_both()
        operation.ask(self.held.key(), self.held.declaration())
        self.settle()

        self.assertTrue(operation.handed == [(_KEY, _DECLARATION)])
        self.assertEqual(self.printed.written, [])
        self.assertEqual(self.said_by_the_qml(), [])
        for text in self.everything_printed():
            self.assert_neither_in([text], "what was printed")

    def test_what_stands_in_for_printing_hears_python_and_qt(self):
        print(_PRINTED_ON_PURPOSE)
        sys.stderr.write(_PRINTED_ON_PURPOSE)
        _asked(self.fields, "console.log(keyWord)")

        self.assertEqual(
            self.printed.written,
            [_PRINTED_ON_PURPOSE, "\n", _PRINTED_ON_PURPOSE])
        self.assertEqual(self.said_by_the_qml(), [WORDS["keyWord"]])
        self.assertEqual(
            self.everything_printed().count(_PRINTED_ON_PURPOSE), 2)
        self.assertIn(WORDS["keyWord"], self.everything_printed())

    def test_qml_is_told_once_that_each_is_held_as_true_or_false(self):
        self.type_into("key", _KEY)
        self.assertIs(_asked(self.fields, "held.keyHeld"), False)

        self.enter("key")

        self.assertIs(_asked(self.fields, "held.keyHeld"), True)
        self.assertIs(_asked(self.fields, "held.declarationHeld"), False)
        self.assertEqual(self.heard, [("keyHeldChanged", ())])

        self.type_into("declaration", _DECLARATION)
        self.enter("declaration")

        self.assertIs(_asked(self.fields, "held.declarationHeld"), True)
        self.assertEqual(
            self.heard,
            [("keyHeldChanged", ()), ("declarationHeldChanged", ())])

    def test_a_second_press_with_nothing_typed_loses_nothing(self):
        self.type_and_enter_both()

        self.enter("key")
        self.enter("declaration")

        self.assertTrue(self.held.key() == _KEY, "the key was lost")
        self.assertTrue(self.held.declaration() == _DECLARATION,
                        "the declaration was lost")
        self.assertEqual(len(self.heard), 2)

    def test_a_key_typed_again_takes_the_place_of_the_first(self):
        again = _KEY[::-1]
        self.type_into("key", _KEY)
        self.enter("key")

        self.type_into("key", again)
        self.enter("key")

        self.assertTrue(self.held.key() == again,
                        "the key held is not the one typed last")
        self.assertEqual(self.heard, [("keyHeldChanged", ())])
        _, typed = self.field("key")
        self.assertEqual(typed.property("text"), "")

    def test_a_second_object_made_after_the_first_holds_nothing(self):
        self.type_and_enter_both()
        self.assertTrue(self.held.key() == _KEY)

        second = Held()
        heard = self.listen(second)
        operation = _Operation()
        operation.ask(second.key(), second.declaration())

        self.assertEqual(operation.handed, [(None, None)])
        self.assertIs(second.keyHeld, False)
        self.assertIs(second.declarationHeld, False)
        # Nor does what the second is handed reach the first.
        second.takeKey(WORDS["keyWord"])
        second.takeDeclaration(WORDS["declarationWord"])
        self.assertEqual(
            heard, [("keyHeldChanged", ()), ("declarationHeldChanged", ())])
        self.assertTrue(self.held.key() == _KEY)
        self.assertTrue(self.held.declaration() == _DECLARATION)
        self.assertEqual(len(self.heard), 2)

    def test_the_object_holds_what_it_is_handed_and_checks_none_of_it(self):
        # Nothing a check would refuse, trim or fold is refused, trimmed or
        # folded: each comes back as it went in.
        for odd in (_KEY, _DECLARATION, " ", "\t\n", "", "0", "é" * 3,
                    "<b>&amp;</b>", "INVENTED" * 512, _KEY.lower()):
            held = Held()

            held.takeKey(odd)
            held.takeDeclaration(odd)

            self.assertIs(type(held.key()), str)
            self.assertTrue(held.key() == odd, "a key came back changed")
            self.assertTrue(held.declaration() == odd,
                            "a declaration came back changed")
            self.assertIs(held.keyHeld, True)
            self.assertIs(held.declarationHeld, True)
        self.assertEqual(self.printed.written, [])

    def test_each_colour_shown_is_the_look_s_in_each_mode(self):
        self.type_into("key", _KEY)
        for mode in _MODES:
            with self.subTest(mode=mode):
                self.assertTrue(self.look.setProperty("mode", mode.value))
                self.settle()

                colours = _colours(self.look)
                named = {colour.name(): name
                         for name, colour in colours.items()}
                self.assertEqual(len(named), len(colours))
                shown = []
                for item in _under(self.fields):
                    for bound in ("color", "selectionColor",
                                  "selectedTextColor"):
                        colour = item.property(bound)
                        if isinstance(colour, QColor):
                            self.assertIn(colour.name(), named)
                            shown.append(named[colour.name()])
                    if item.objectName() == "outline":
                        shown.append(named[
                            _asked(item, "border.color").name()])
                self.assertEqual(
                    sorted(set(shown)),
                    ["ground", "ink", "quietInk", "ruleInk"])
                self.assertEqual(self.view.color(), colours["ground"])
                self.assertIs(
                    self.look.property("dark"), mode is Qt.ColorScheme.Dark)
        self.assertEqual(self.said_by_the_qml(), [])


def main() -> int:
    """Opens the two fields and runs the event loop until they are closed.

    Returns:
        The exit status: the event loop's, or 1 where the QML did not load.
    """
    app = QGuiApplication(sys.argv)
    view = load(Held())
    if view.status() != QQuickView.Status.Ready:
        return 1
    view.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
