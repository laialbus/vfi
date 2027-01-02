import QtQuick

// The look, whole: every size, colour, family and length of time a view may
// use, each named here once and read from here by every other QML file.
//
// Every value is a starting value, with the reason it was picked beside it.
// None is a claim about taste. The owner corrects them on the page of samples,
// by docs/adr/what-each-view-shows-and-how-it-is-laid-out.md, "The look".
QtObject {
    // Type: two families, three sizes and two weights, and four voices made of
    // them: a heading, a label, a figure and a note.

    // The system's own family, so that no font is installed or carried and
    // none is missing on a machine.
    readonly property string family: Qt.application.font.family
    // What a figure's text asks of the family, by the tag a font names it
    // with: digits of one width, so that the digits of two figures in a
    // column stand under one another. A family with no such digits shows the
    // digits it has.
    readonly property var figureFeatures: ({ "tnum": 1 })
    // A row's text: one more than the thirteen of the first list of rows the
    // owner opened and scrolled.
    readonly property int typeBody: 14
    // A heading: half as large again as a row's text and a little over, so
    // that a heading is told by its size and needs no heavier weight.
    readonly property int typeLarge: 22
    // A column's heading, a date and a remark: one step below a row's text.
    readonly property int typeSmall: 12

    // The second family, asked for by name: a face with serifs, so that what
    // is told in words is told from what is counted by the shape of its
    // letters. This one was drawn for coarse printing, so its strokes stay
    // even and it can be read at a row's size. A Mac carries it.
    readonly property string wordsFamilyAsked: "Charter"
    // The second family as it is set: the system's own where the machine
    // lacks the one asked for. Qt would put a family of its own choosing in
    // its place.
    readonly property string wordsFamily:
        Qt.fontFamilies().includes(wordsFamilyAsked) ? wordsFamilyAsked : family
    // The weight of everything but a figure: the family's plain one.
    readonly property int weightPlain: Font.Normal
    // The weight of a figure: heavier than the words beside it by enough to
    // be seen at a row's size, and short of the family's bold.
    readonly property int weightFigure: Font.DemiBold

    // The four voices. No two are alike in family, size and weight together,
    // and that stays so where the second family is the system's.
    //
    // A heading: the second family at the largest size, so that it is found
    // first by its shape and its size, and stays light.
    readonly property string headingFamily: wordsFamily
    readonly property int headingSize: typeLarge
    readonly property int headingWeight: weightPlain
    // A label, which is the title of a column or a date: the smallest and
    // plainest of the four, since it is read only to learn what a figure is.
    readonly property string labelFamily: family
    readonly property int labelSize: typeSmall
    readonly property int labelWeight: weightPlain
    // A figure: the one heavy thing, so that the eye goes to it in a row. It
    // keeps the system's family, whose digits can be had in one width, and a
    // row's size, so that the longest still fits its column.
    readonly property string figureFamily: family
    readonly property int figureSize: typeBody
    readonly property int figureWeight: weightFigure
    // A note, which is a remark in a sentence: the second family, as a
    // heading's words are, at a row's size, since a sentence is read through
    // and not glanced at.
    readonly property string noteFamily: wordsFamily
    readonly property int noteSize: typeBody
    readonly property int noteWeight: weightPlain

    // Mode: the light or the dark. It is what the system states, as Qt
    // hands it to QML, and it follows the system's until a press sets it.
    // Nothing is kept, so a window opens on the system's each time. Where
    // the system states neither, the look is the light one, the mode the
    // owner has seen on a screen. Two files set it: the frame, for as long as
    // its window is open, and the page of samples, to show both. No view sets
    // it or reads it.
    property int mode: Application.styleHints.colorScheme
    readonly property bool dark: mode === Qt.ColorScheme.Dark
    // The mode the look is not in, which a press changes to.
    readonly property int otherMode:
        dark ? Qt.ColorScheme.Light : Qt.ColorScheme.Dark
    // Whether that is the light one, whose sign is a sun.
    readonly property bool otherIsLight: dark

    // Colour: ten in each mode, one to a job, and none without one. A view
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

    // What everything stands on. Light: the first ground the owner saw a list
    // on. Dark: Sumi-iro, "Ink color", so that the dark mode is paper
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
    // A thing to press: its words or its sign. Light: Tetsu-iro, "Iron color".
    // Dark: Kamenozoki, "Inside of a bottle".
    readonly property color pressInk: dark ? "#c6c2b6" : "#2b3733"
    // The mark of which view is open, beside its name. Light: Kakishibu-iro,
    // "Persimmon-juice color". Dark: Mizugaki, "Water persimmon".
    readonly property color chosenInk: dark ? "#b56c60" : "#934337"
    // A rule: under the titles of columns, between two rows, around a field,
    // the zero line of a trend, and a scroll track. Light: Rikyūcha, "Sen no
    // Rikyū's tea". Dark: Ginnezumi, "Silver-grey".
    readonly property color ruleInk: dark ? "#97867c" : "#826b58"
    // A column of a trend. Light: Koke-iro, "Moss color". Dark: Sabiseiji,
    // "Rusty celadon".
    readonly property color columnInk: dark ? "#898a74" : "#8b7d3a"
    // What a pointer rests on: the background of that thing, and nothing else.
    // It is laid thin, as clear glass is, so that the page shows through. Both
    // values are this file's own choice: a light, cool blue on paper, and on
    // ink a blue near to black, a glass that is smoked. None of the names above
    // is of such a glass. It darkens the page a little in both modes. One that
    // lightened it enough to be seen would, in the dark mode, leave the words of
    // an absence too near it to be read, and in the light mode white itself is
    // not light enough.
    readonly property color restedTint: dark ? "#001018" : "#7ec3e0"
    // How much of that tint is laid over the page. In the light mode the room is
    // narrow: any less is missed, and any more takes the words of an absence
    // below what can be read. In the dark mode every text gains by more of it,
    // and this is little over the least that is seen.
    readonly property real restedAlpha: dark ? 0.65 : 0.28
    // How far the bed of a scroll track and the rule between two rows are
    // faded, so that each is the rule's colour again and no further colour.
    readonly property real faded: 0.25
    // How far a thing to press fades while it is held, so that a press is
    // answered at once and by no second colour.
    readonly property real held: 0.5

    // How round the corners are of what is filled or outlined for a thing
    // pressed or typed into: a quarter of a row's height, so that they are seen
    // to be round at once and a row's sides are still straight for half its
    // height. A shape narrower than twice this has ends that are half circles.
    readonly property int roundness: 10
    // The sign beside what is open and the mark of the row picked: the least
    // width whose round ends can be seen.
    readonly property int markWidth: 4

    // The sign of a mode, which stands on a press in place of its words: half a
    // row's height, so that it is found at once beside the words of the same
    // line and leaves room on every side of it inside its press.
    readonly property int signSize: 20
    // The sun's disc: under half of the sign, so that the rays have the room to
    // be seen as rays and not as dots. It is no wider than twice the roundness
    // above, or its corners would leave it sides.
    readonly property int sunDisc: 8
    // Its rays: as many as stand evenly up, down, across and between, and how
    // far each is turned from the one before it, in degrees.
    readonly property int sunRays: 8
    readonly property real sunTurn: 360 / sunRays
    // A ray: a little thicker than the strokes of the words beside it, and as
    // long as leaves the disc a gap as wide as a ray is.
    readonly property int sunRayWidth: 2
    readonly property int sunRayLength: 4
    // The moon's disc: less than the whole sign, since a filled shape looks
    // larger than one with rays.
    readonly property int moonDisc: 18
    // What is taken out of it: a smaller disc, as far up as it is aside, so
    // that the horns are fine and the moon leans.
    readonly property int moonHollow: 15
    readonly property real moonAside: 3.75
    // A quarter of a turn, in degrees, and how many times its size the moon is
    // laid down: so many that a length in whole numbers is true to a small part
    // of a pixel, and a number that a screen's two or three pixels to one of
    // these, or one and a half, divide evenly.
    readonly property int moonTurn: 90
    readonly property int moonLarger: 96
    // The sign of the list of views, a window with its left side filled: as wide
    // as the moon's disc, so that the two signs of the top line look of one
    // size, and a little less high, as a window is.
    readonly property int foldSignWidth: moonDisc
    readonly property int foldSignHeight: 16
    // Its lines: as thick as a ray of the sun.
    readonly property int foldSignLine: sunRayWidth
    // How round its corners are: a quarter of its height, as a press's are, and
    // twice its lines, so that they are round on their inner side too.
    readonly property int foldSignCorner: 4
    // The side that is filled: a third of the window, so that it is seen to be
    // the smaller part, and three times a line, so that it is not taken for one.
    readonly property int foldSignStrip: 6
    // Where between two edges the middle is.
    readonly property real middle: 0.5
    // How far past a scroll track the background under a pointer goes, so that
    // it is seen on the page and not only through the track's bed.
    readonly property int trackAround: 4

    // How far a list fades while another is made, so that it is seen to be the
    // last one and can still be read.
    readonly property real quieter: 0.6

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

    // The window as it opens: as wide and as high as the first the owner saw.
    readonly property int windowWidth: 1280
    readonly property int windowHeight: 760
    // The column of the views' names. The longest name fits it at a row's
    // size, and the view beside it keeps what the list's columns and track
    // need for three measures.
    readonly property int namesWidth: 240
    // The room that column takes from the view beside it, which is what the
    // view is given when the names are folded away: the column, and the gap
    // that tells it from the view.
    readonly property int namesRoom: namesWidth + spaceApart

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

    // The columns of the list. They are narrower than those of the page of
    // samples, so that a score and three measures stand in the view with the
    // names of the views beside it.
    //
    // A place: five digits of a figure's size.
    readonly property int listPlace: 48
    // A name: most stand on one line, and a longer one wraps.
    readonly property int listName: 232
    // A ticker, and the words that none is held on two lines.
    readonly property int listTicker: 88
    // The least a column of figures takes, its signs' room included. A
    // column with a longer form is as wide as that form asks.
    readonly property int listFigure: 136
    // The words that say why a company is listed apart or was screened out:
    // what is left of the view beside a name and a ticker.
    readonly property int listWords: 552

    // The columns of a company's page. The name of a figure: most stand on one
    // line, and a longer one wraps. It stays in sight as the years move.
    readonly property int companyMeasure: 232
    // The least a year takes, its signs' room included: four of them stand in
    // the view with the names of the views beside it, and a short sentence
    // stands in one on three lines or four. The years in sight share out what
    // is left, and one with a longer form is as wide as that form asks.
    readonly property int companyYear: 180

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
    // How often a job of the engine's is asked whether it has ended, in
    // milliseconds: ten times a second, so that what it made shows at once
    // to a person and asking costs nothing that could be seen.
    readonly property int askedEvery: 100

    // A scroll track: narrow enough to be quiet, and wide enough to press.
    readonly property int trackWidth: 12
    // A field: half the measure, which holds a company's name.
    readonly property int fieldWidth: 320
}
