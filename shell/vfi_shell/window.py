"""The window the shell opens, and the QML file it shows."""

from PySide6.QtCore import QUrl
from PySide6.QtQuick import QQuickView

_MAIN_QML = QUrl.fromLocalFile(__file__).resolved(QUrl("qml/Main.qml"))


def load() -> QQuickView:
    """Loads the main QML file into a view that is not yet shown.

    A QGuiApplication must exist before this is called.

    Returns:
        The view. Its status and errors say whether the file loaded.
    """
    view = QQuickView()
    view.setTitle("VFI")
    view.setResizeMode(QQuickView.ResizeMode.SizeRootObjectToView)
    view.setSource(_MAIN_QML)
    return view
