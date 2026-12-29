"""A stand-in for what the list is made under: it says which view it is."""

from PySide6.QtCore import Property, QObject

NAME = "What the list is made under"
SAYS = ("A stand-in. What the list is made under is not built yet: it shows "
        "no setting, and nothing here is asked of the engine.")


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
