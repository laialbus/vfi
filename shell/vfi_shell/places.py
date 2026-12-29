"""The one convention for where the data folder and the registry stand.

Each place is a whole path, as plain text, worked out from where this package
stands. Nothing here asks whether anything is there: that is the engine's
answer to the operation that is handed the path.

Decided in docs/adr/where-the-shell-keeps-the-key-and-learns-its-paths.md.
"""

from PySide6.QtCore import QUrl

_REPOSITORY = QUrl.fromLocalFile(__file__).resolved(QUrl("../../"))
_DATA = _REPOSITORY.resolved(QUrl("../vfi-data/"))


def _path(folder: QUrl, name: str) -> str:
    return folder.resolved(QUrl(name)).toLocalFile()


def store() -> str:
    """The file the engine keeps its results in."""
    return _path(_DATA, "store")


def journal() -> str:
    """The file the engine keeps each filer's verdict in."""
    return _path(_DATA, "journal")


def kept() -> str:
    """The folder of the documents a pass retrieved."""
    return _path(_DATA, "kept")


def spent() -> str:
    """The file that counts what was asked of the price source."""
    return _path(_DATA, "spent")


def registry() -> str:
    """The folder of the mapping from filing tags to concepts."""
    return _path(_REPOSITORY, "registry")
