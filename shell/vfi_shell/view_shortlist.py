"""A stand-in for the shortlist: it says which view it is, and no more."""

from PySide6.QtCore import Property, QObject

NAME = "The shortlist"
SAYS = ("A stand-in. The shortlist is not built yet: it asks no price, and "
        "nothing here is asked of the engine.")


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
