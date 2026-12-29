import QtQuick

// The look, whole: every size, colour, family and length of time a view may
// use, each named here once and read from here by every other QML file.
//
// Every value is a starting value, with the reason it was picked beside it.
// None is a claim about taste. The owner corrects them on the page of samples,
// by docs/adr/what-each-view-shows-and-how-it-is-laid-out.md, "The look".
QtObject {
    // Type: one family, three sizes and one weight.

    // The system's own family, so that no font is installed or carried and
    // none is missing on a machine.
    readonly property string family: Qt.application.font.family
    // What a figure's text asks of the family, by the tag a font names it
    // with: digits of one width, so that the digits of two figures in a
    // column stand under one another. A family with no such digits shows the
    // digits it has.
    readonly property var figureFeatures: ({ "tnum": 1 })
    // A row's text. The trial list, which the owner opened and scrolled, sets
    // its text at thirteen, and this is one more.
    readonly property int typeBody: 14
    // A heading: half as large again as a row's text and a little over, so
    // that a heading is told by its size and needs no second weight.
    readonly property int typeLarge: 22
    // A column's heading, a date and a remark: one step below a row's text.
    readonly property int typeSmall: 12

    // Colour: one ground, one ink, one quieter ink, and one further ink for
    // what is absent or noted. All four are the trial list's, which the owner
    // has seen on a screen: its window's ground, its ink, its quiet ink and
    // the ink of its absences.
    readonly property color ground: "#f2f0eb"
    readonly property color ink: "#33322e"
    readonly property color quietInk: "#77756e"
    readonly property color furtherInk: "#9a6f4e"
    // How far the bed of a scroll track and the rule between two rows are
    // faded, so that each is the quieter ink again and no fifth colour.
    readonly property real faded: 0.25
    // How far a thing to press fades while it is held, so that a press is
    // answered at once and by no second colour.
    readonly property real held: 0.5

    // The signs after a figure, each told by its shape so that colour is
    // never the only sign: that the form shown is rounded, and the two shapes
    // of a note, a second amount of the other sign and one of another size.
    // Each is set at the smallest size, and the first in the quieter ink,
    // since nearly every figure carries it.
    readonly property string signRounded: "≈"
    readonly property string signOtherSign: "±"
    readonly property string signOtherSize: "≠"

    // Space: a scale of four, each step twice the one before, so that few
    // steps reach from the gap inside a row to the margin of the window.
    readonly property int spaceClose: 8
    readonly property int spaceNear: 16
    readonly property int spaceApart: 32
    readonly property int spaceFar: 64

    // The thickness of a rule: the thinnest a screen draws.
    readonly property int rule: 1
    // A row: near three times the size of its text, so that the gap between
    // two rows is wider than the text needs.
    readonly property int rowHeight: 40
    // The widest a line of words runs before it wraps: half the window, so
    // that words stand to one side of it.
    readonly property int measure: 640

    // The window as it opens: the trial's.
    readonly property int windowWidth: 1280
    readonly property int windowHeight: 760
    // The column of the views' names. The longest name fits it at a row's
    // size, and the view beside it keeps more than the trial list's columns
    // and track need.
    readonly property int namesWidth: 240

    // The columns of a row. Each is wider than the longest text the page of
    // samples hands it, with room to spare where a machine's family is wider.
    // A column of figures is that and the room for its signs.
    readonly property int columnPlace: 96
    readonly property int columnName: 256
    readonly property int columnTicker: 136
    readonly property int columnFigure: 168
    // One sign's room: about twice as wide as a sign at the smallest size,
    // so that a sign touches neither its figure nor the sign beside it.
    readonly property int signWidth: 16
    // The room kept after a figure for its signs, one of each of the three,
    // so that the figures of a column end at one edge and the column's title
    // ends there with them.
    readonly property int signRoom: 3 * signWidth

    // A trend. The count of steps is how fine the drawing is: the engine is
    // handed it and places each figure a whole number of steps from the zero
    // line. At this count and height a plot on one side of the line gives a
    // step five pixels, and a plot on both sides, which is at most twice as
    // many steps tall, half that at the least: a figure one step from the
    // line still shows as a column.
    readonly property int trendSteps: 24
    readonly property int trendPlotHeight: 120
    // A year: wide enough for its closing date at the smallest size.
    readonly property int trendYearWidth: 112
    // A column: narrower than its year, so that two columns never touch.
    readonly property int trendColumnWidth: 32
    // The mark that keeps an absent year's place on the zero line: small
    // enough to be quiet, and wider than a rule so that it is seen.
    readonly property int trendMark: 6

    // Pace: the one length of time a change of view takes, in milliseconds,
    // and its one easing. Long enough to be seen as a change and not a cut,
    // and eased at both ends so that it neither starts nor stops abruptly.
    readonly property int changeOfView: 400
    readonly property int easing: Easing.InOutQuad

    // A scroll track: narrower than the trial's, and wide enough to press.
    readonly property int trackWidth: 12
    // A field: half the measure, which holds a company's name.
    readonly property int fieldWidth: 320
}
