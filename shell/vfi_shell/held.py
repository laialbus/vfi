"""What the window holds of a person until it closes: the price key and the
declaration, and nothing else.

A person types each into a field. This one object holds the two, in memory
alone, and nothing else in the shell does. QML hands it what was typed and is
told whether each is held, true or false; QML is offered neither text back,
by a property, a signal or a method. Python is handed each as plain text, to
pass as an argument to an operation that asks for it, or None where none is
held.

What is handed in is held as handed: nothing here tests it, trims it or says
whether it looks like a key or a declaration. The engine refuses in words what
it cannot take. Nothing is written to a file and nothing is printed.

Decided in docs/adr/where-the-shell-keeps-the-key-and-learns-its-paths.md.
"""

from PySide6.QtCore import Property, QObject, Signal, Slot


class Held(QObject):
    """The price key and the declaration, from when each is typed until this
    object goes, which is when its window closes."""

    keyHeldChanged = Signal()
    declarationHeldChanged = Signal()

    def __init__(self, parent=None):
        super().__init__(parent)
        self._key = None
        self._declaration = None

    @Slot(str)
    def takeKey(self, typed: str) -> None:
        """Holds what was typed as the price key, in place of any before."""
        was_held = self.keyHeld
        self._key = typed
        if not was_held:
            self.keyHeldChanged.emit()

    @Slot(str)
    def takeDeclaration(self, typed: str) -> None:
        """Holds what was typed as the declaration, in place of any before."""
        was_held = self.declarationHeld
        self._declaration = typed
        if not was_held:
            self.declarationHeldChanged.emit()

    @Property(bool, notify=keyHeldChanged)
    def keyHeld(self) -> bool:
        """Whether a key is held."""
        return self._key is not None

    @Property(bool, notify=declarationHeldChanged)
    def declarationHeld(self) -> bool:
        """Whether a declaration is held."""
        return self._declaration is not None

    # The two below are for Python alone. Neither is a slot or a property, so
    # QML cannot reach either: making one so hands the text back to QML.

    def key(self) -> str | None:
        """The key as typed, for the one operation that asks prices, or None
        where none is held."""
        return self._key

    def declaration(self) -> str | None:
        """The declaration as typed, for an operation that sends a request to
        EDGAR, or None where none is held."""
        return self._declaration
