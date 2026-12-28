"""Starts the shell: `python -m vfi_shell`, run from `shell/`."""

import sys

from PySide6.QtGui import QGuiApplication
from PySide6.QtQuick import QQuickView

from vfi_shell import window


def main() -> int:
    """Opens the window and runs the event loop until the window closes.

    Returns:
        The exit status: the event loop's, or 1 where the QML did not load.
    """
    app = QGuiApplication(sys.argv)
    view = window.load()
    if view.status() != QQuickView.Status.Ready:
        return 1
    view.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
