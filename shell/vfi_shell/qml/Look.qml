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

    // Mode: the light or the dark. It is what the system states, as Qt
    // hands it to QML, and it follows the system's while a window is open.
    // Nothing is kept, so a window opens on the system's each time. Where
    // the system states neither, the look is the light one, the mode the
    // owner has seen on a screen. It is the one value here that may be set,
    // and the page of samples alone sets it, to show both.
    property int mode: Application.styleHints.colorScheme
    readonly property bool dark: mode === Qt.ColorScheme.Dark
    // The mode the look is not in, which the page of samples changes to.
    readonly property int otherMode:
        dark ? Qt.ColorScheme.Light : Qt.ColorScheme.Dark

    // Colour: nine in each mode, one to a job, and none without one. A view
    // reads a colour by its name here and never by the mode. On each line
    // the dark mode's value stands first and the light mode's second.
    //
    // They are quiet colours, most of them named for a thing of the way of
    // tea: ink, paper, tea, plaster, earth, indigo, water, iron, persimmon
    // and moss. Where a value has a traditional name, the name, what it
    // means and the value are as "Traditional colors of Japan" gives them,
    // https://en.wikipedia.org/wiki/Traditional_colors_of_Japan, opened on
    // 2026-12-30. That page gives no source for any one value, so each is a
    // starting value like every other here and no claim of a colour's true
    // value. A value with no name beside it is this file's own choice.
    //
    // Each text can be read on its ground in each mode by a published
    // measure, which shell/tests/test_look.py works out and holds. Nothing
    // here works it out.

    // What everything stands on. Light: the trial's ground, which the owner
    // has seen. Dark: Sumi-iro, "Ink color", so that the dark mode is paper
    // on ink where the light is ink on paper.
    readonly property color ground: dark ? "#27221f" : "#f2f0eb"
    // What is read first: a figure, a name, a heading. Light: Sumi-iro, "Ink
    // color". Dark: Torinoko-iro, "Eggshell paper-colored".
    readonly property color ink: dark ? "#e2be9f" : "#27221f"
    // What is read second: the heading of a sample or a column, a ticker, a
    // date, a remark, the mark of a rounded form. Light: Rikyūnezumi,
    // "Greyish dark green". Dark: Rikyūshiracha, "Faded Sen no Rikyū's tea".
    readonly property color quietInk: dark ? "#b0927a" : "#656255"
    // What is absent: the sentence that stands where a figure would, and the
    // mark that keeps an absent year's place. Light: Namakabe-iro, "The
    // color of undried plaster". Dark: Ōdo-iro, "Ochre (lit. earthen
    // yellow)".
    readonly property color absentInk: dark ? "#be7f51" : "#785e49"
    // What is noted: the sign after a noted figure, and its note. Light:
    // Ai-iro, "Indigo color". Dark: Mizu-iro, "Aqua Blue color".
    readonly property color notedInk: dark ? "#86aba5" : "#264348"
    // A thing to press: its words. Light: Tetsu-iro, "Iron color". Dark:
    // Kamenozoki, "Inside of a bottle".
    readonly property color pressInk: dark ? "#c6c2b6" : "#2b3733"
    // The mark of which view is open, beside its name. Light: Kakishibu-iro,
    // "Persimmon-juice color". Dark: Mizugaki, "Water persimmon".
    readonly property color chosenInk: dark ? "#b56c60" : "#934337"
    // A rule: under the titles of columns, between two rows, under a field,
    // the zero line of a trend, and a scroll track. Light: Rikyūcha, "Sen no
    // Rikyū's tea". Dark: Ginnezumi, "Silver-grey".
    readonly property color ruleInk: dark ? "#97867c" : "#826b58"
    // A column of a trend. Light: Koke-iro, "Moss color". Dark: Sabiseiji,
    // "Rusty celadon".
    readonly property color columnInk: dark ? "#898a74" : "#8b7d3a"
    // How far the bed of a scroll track and the rule between two rows are
    // faded, so that each is the rule's colour again and no further colour.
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
