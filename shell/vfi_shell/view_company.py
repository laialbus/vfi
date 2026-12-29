"""A stand-in for the company's view: it says which view it is, and no more."""

from PySide6.QtCore import Property, QObject

NAME = "The company"
SAYS = ("A stand-in. One company's page is not built yet: it shows no figure, "
        "and nothing here is asked of the engine.")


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
