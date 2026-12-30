"""The windows the shell opens, and the QML file each shows."""

from PySide6.QtCore import QUrl
from PySide6.QtQuick import QQuickView

from vfi_shell import (
    view_account,
    view_company,
    view_list,
    view_made_under,
    view_shortlist,
    view_update,
)
from vfi_shell.trial_rows import TrialRows

# The one folder that holds every QML file of the shell.
QML = QUrl.fromLocalFile(__file__).resolved(QUrl("qml/"))

# What the frame's one press of its own says it will do, by whether the names
# of the views are in sight.
FOLD_WORDS = "Hide the list of views"
UNFOLD_WORDS = "Show the list of views"


def _window() -> QQuickView:
    view = QQuickView()
    view.setTitle("VFI")
    view.setResizeMode(QQuickView.ResizeMode.SizeRootObjectToView)
    return view


def load() -> QQuickView:
    """Loads the frame that holds the six views into a view not yet shown.

    A QGuiApplication must exist before this is called. The names of the
    views are in sight, however an earlier window was left. Each view is handed
    its own model, made here before the view is, and the trial list of
    invented rows stands in the list's place.

    Returns:
        The view. Its status and errors say whether the file loaded.
    """
    view = _window()
    view.setInitialProperties({
        "foldWords": FOLD_WORDS,
        "unfoldWords": UNFOLD_WORDS,
        "trialRows": TrialRows(view),
        "viewList": view_list.View(view),
        "viewCompany": view_company.View(view),
        "viewAccount": view_account.View(view),
        "viewMadeUnder": view_made_under.View(view),
        "viewUpdate": view_update.View(view),
        "viewShortlist": view_shortlist.View(view),
    })
    view.setSource(QML.resolved(QUrl("Main.qml")))
    return view


def load_samples(samples: dict) -> QQuickView:
    """Loads the page of samples of the look into a view not yet shown.

    A QGuiApplication must exist before this is called. The page types no
    word of its own, and the package holds none for it.

    Args:
        samples: Every text the page shows and every whole number it draws
            by, as the page's QML reads them.

    Returns:
        The view. Its status and errors say whether the file loaded.
    """
    view = _window()
    view.setInitialProperties({"samples": samples})
    view.setSource(QML.resolved(QUrl("Samples.qml")))
    return view
