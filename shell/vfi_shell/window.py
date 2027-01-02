"""The windows the shell opens, and the QML file each shows."""

from PySide6.QtCore import Qt, QUrl
from PySide6.QtQuick import QQuickView

from vfi_shell import (
    view_account,
    view_company,
    view_list,
    view_made_under,
    view_shortlist,
    view_update,
)

# The one folder that holds every QML file of the shell.
QML = QUrl.fromLocalFile(__file__).resolved(QUrl("qml/"))

# What the press that folds the names of the views away says it will do, by
# whether they are in sight.
FOLD_WORDS = "Hide the list of views"
UNFOLD_WORDS = "Show the list of views"

# What the press that turns the window to its other mode says it will do, by
# the mode it turns to.
MODE_WORDS = {
    Qt.ColorScheme.Light: "Change to light mode",
    Qt.ColorScheme.Dark: "Change to dark mode",
}

# What the press says that leads from a list ranked by one title back to the
# list the title was picked in.
BACK_WORDS = "Go back to the list as it opened"


def _window() -> QQuickView:
    view = QQuickView()
    view.setTitle("VFI")
    view.setResizeMode(QQuickView.ResizeMode.SizeRootObjectToView)
    return view


def load(ranked: view_list.View | None = None,
         company: view_company.View | None = None,
         account: view_account.View | None = None) -> QQuickView:
    """Loads the frame that holds the six views into a view not yet shown.

    A QGuiApplication must exist before this is called. The names of the
    views are in sight and the mode is the system's, however an earlier window
    was left. Each view is handed its own model, made here before the view is.

    Args:
        ranked: The list's model, where the caller has one that can be handed
            a list. Without it the list says that none has been made.
        company: The company's model, where the caller has one that can ask
            for a company. A row picked in the list is handed to it.
        account: The account's model, where the caller has one that can be
            told a figure. A figure picked on the company's page is told to
            it. Without it the view says that none was picked, and no figure
            can be.

    Returns:
        The view. Its status and errors say whether the file loaded.
    """
    view = _window()
    if ranked is None:
        ranked = view_list.View()
    ranked.setParent(view)
    if company is None:
        company = view_company.View()
    company.setParent(view)
    if account is None:
        account = view_account.View()
    account.setParent(view)
    ranked.handedOn.connect(company.pick)
    company.figurePicked.connect(account.tell)
    company.figuresGone.connect(account.forget)
    view.setInitialProperties({
        "foldWords": FOLD_WORDS,
        "unfoldWords": UNFOLD_WORDS,
        # Qt hands QML a mapping whose keys are text, and no other.
        "modeWords": {
            str(mode.value): words for mode, words in MODE_WORDS.items()},
        "backWords": BACK_WORDS,
        "viewList": ranked,
        "viewCompany": company,
        "viewAccount": account,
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
