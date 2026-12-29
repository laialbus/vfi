"""A stand-in for a figure's account: it says which view it is, and no more."""

from PySide6.QtCore import Property, QObject

NAME = "A figure's account"
SAYS = ("A stand-in. The account a figure gives of itself is not built yet: "
        "it explains no figure, and nothing here is asked of the engine.")


class View(QObject):
    """What the view's QML is handed: the view's own words and nothing else."""

    @Property(str, constant=True)
    def name(self) -> str:
        """Which view this is."""
        return NAME

    @Property(str, constant=True)
    def says(self) -> str:
        """That the view is a stand-in, and what it does not do."""
        return SAYS
