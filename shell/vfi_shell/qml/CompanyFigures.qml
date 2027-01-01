import QtQuick

// The figures of one part of a company's page: a row for each figure, or for
// each line of a statement, and a column for each year, in the orders handed.
// Where a row is handed a heading, it stands above the row. Where it is handed
// a drawing, each year's column stands over the year's figure. The names of the
// figures stay in sight as the years move sideways, and the dates of the years
// as the rows move up. It opens on the last year handed.
//
// The only lengths worked out are where things stand. No text of a figure is
// read. A column of a drawing is as tall as the steps handed, on the side of
// the zero line handed.
Item {
    id: figures

    required property Look look
    required property var view

    readonly property var years: view.years
    readonly property string part: view.part
    // The room the years move in, beside the names.
    readonly property real room: table.width - look.companyMeasure
    // The years in sight share the room out evenly, each at least as wide as
    // the look's column.
    readonly property real yearWidth: Math.max(
        look.companyYear,
        Math.floor(room / Math.max(1, Math.floor(room / look.companyYear))))
    // The one line that a row's name, its figures and the first line of its
    // sentences stand on.
    readonly property real line: first.y + first.baselineOffset
    // Whether the last year is held in sight, which it is until the years are
    // moved.
    property bool atLast: true

    onYearsChanged: atLast = true
    onPartChanged: table.contentY = 0

    Item {
        height: figures.look.rowHeight
        visible: false

        ViewList.Figure {
            id: first

            objectName: "unseen"
            look: figures.look
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    // The kinds of the list's that the page takes. It takes them from here:
    // where a file takes kinds from a second file and a third does not load,
    // Qt ends the process before the error is said.
    component Remark: ViewList.Remark {}
    component Figure: ViewList.Figure {}
    component Sign: ViewList.Sign {}
    component Sentence: ViewList.Sentence {}

    // The words for a currency. They stand under what they are said of, so
    // that no code is read as part of a number.
    component Currency: Text {
        required property Look look

        visible: text.length > 0
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: look.quietInk
        font.family: look.labelFamily
        font.pixelSize: look.labelSize
        font.weight: look.labelWeight
    }

    // One year of a drawing: a column from the zero line, or the mark that keeps
    // the place of a year with no figure. The column and the mark stand over the
    // edge that the year's figure and its date end at.
    component Plot: Item {
        id: plot

        required property Look look
        required property var place
        // How long one step is, and how far down the plot the line stands.
        required property real step
        required property real zeroLine

        objectName: "plot"
        height: look.trendPlotHeight

        Rectangle {
            id: column

            objectName: "column"
            anchors.right: parent.right
            anchors.rightMargin: plot.look.signRoom
            visible: plot.place.stands
            width: plot.look.trendColumnWidth
            height: plot.place.stands ? plot.step * plot.place.steps : 0
            y: plot.place.below ? plot.zeroLine : plot.zeroLine - height
            color: plot.look.columnInk
        }

        Rectangle {
            id: zero

            objectName: "zero"
            y: plot.zeroLine
            width: parent.width
            height: plot.look.rule
            color: plot.look.ruleInk
        }

        Rectangle {
            objectName: "mark"
            anchors.horizontalCenter: column.horizontalCenter
            anchors.verticalCenter: zero.verticalCenter
            visible: !plot.place.stands
            width: plot.look.trendMark
            height: plot.look.trendMark
            color: plot.look.absentInk
        }
    }

    // What stands at one year: a figure with its signs and its notes, an amount
    // with its currency where the line does not say it, how it was set and any
    // other the same filing gives, or the words of an absence.
    component Year: Item {
        id: year

        required property Look look
        required property var handed
        required property real line
        // Where the text of a figure on that line ends, down the row.
        required property real under
        required property string besideWords

        objectName: "year"
        height: Math.max(
            look.rowHeight,
            words.height > 0
                ? words.y + words.height + look.spaceNear : 0)

        ViewList.Cell {
            id: cell

            look: year.look
            visible: !year.handed.absent
            width: parent.width
            height: look.rowHeight
            handed: year.handed.absent
                ? ({ text: "", rounded: false, otherSign: false,
                     otherSize: false })
                : year.handed
        }

        Column {
            id: words

            x: year.look.spaceNear
            y: year.handed.absent
                ? year.line - (sentences.count > 0
                    ? sentences.itemAt(0)?.baselineOffset ?? 0 : 0)
                : currency.visible ? year.under : cell.height
            width: parent.width - year.look.spaceNear
            spacing: year.look.spaceClose

            Currency {
                id: currency

                objectName: "currency"
                look: year.look
                width: words.width - look.signRoom
                horizontalAlignment: Text.AlignRight
                text: year.handed.currency ?? ""
            }

            Repeater {
                id: sentences

                model: year.handed.words

                ViewList.Sentence {
                    required property string modelData

                    objectName: year.handed.absent ? "because" : "way"
                    look: year.look
                    width: words.width
                    text: modelData
                    color: year.handed.absent
                        ? look.absentInk : look.notedInk
                }
            }

            // The amount used stands above, on the row's line and in the ink
            // of a figure. One that is not used is under its words, in the
            // quieter ink, and ends at the same edge.
            Repeater {
                model: year.handed.beside

                Column {
                    id: beside

                    required property var modelData

                    ViewList.Sentence {
                        objectName: "besideSays"
                        look: year.look
                        width: words.width
                        text: year.besideWords
                        color: look.notedInk
                    }

                    Item {
                        width: words.width
                        height: other.height

                        ViewList.Figure {
                            id: other

                            objectName: "beside"
                            look: year.look
                            anchors.right: parent.right
                            anchors.rightMargin: look.signRoom
                            text: beside.modelData.text
                            color: look.quietInk
                        }
                    }

                    Currency {
                        objectName: "besideCurrency"
                        look: year.look
                        width: words.width - look.signRoom
                        horizontalAlignment: Text.AlignRight
                        text: beside.modelData.currency
                    }
                }
            }

            Repeater {
                model: year.handed.notes

                Row {
                    id: note

                    required property var modelData

                    objectName: "note"

                    ViewList.Sign {
                        id: sign

                        look: year.look
                        anchors.baseline: noted.baseline
                        text: note.modelData.otherSign
                            ? look.signOtherSign
                            : note.modelData.otherSize
                            ? look.signOtherSize : ""
                        horizontalAlignment: Text.AlignLeft
                    }

                    ViewList.Sentence {
                        id: noted

                        look: year.look
                        width: words.width - sign.width
                        text: note.modelData.says
                        color: look.notedInk
                    }
                }
            }
        }
    }

    // The dates, which stay in sight as the rows are scrolled and go sideways
    // with them.
    Item {
        id: dates

        objectName: "dates"
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: track.left
        height: heads.height + figures.look.spaceClose

        Text {
            objectName: "closes"
            anchors.bottom: parent.bottom
            anchors.bottomMargin: figures.look.spaceClose
            text: figures.view.closesWords
            textFormat: Text.PlainText
            color: figures.look.quietInk
            font.family: figures.look.labelFamily
            font.pixelSize: figures.look.labelSize
            font.weight: figures.look.labelWeight
        }

        Item {
            x: figures.look.companyMeasure
            width: figures.room
            height: parent.height
            clip: true

            Row {
                id: heads

                x: -table.contentX

                Repeater {
                    id: columns

                    model: figures.years

                    ViewList.Title {
                        id: head

                        required property int index
                        required property string modelData
                        // Whether the whole of the year is in sight, so that
                        // no figure is read with its first digits cut away. A
                        // year wider than the room is always shown.
                        readonly property bool whole:
                            width > figures.room
                            || (x >= table.contentX
                                && x + width <= table.contentX + figures.room)

                        look: figures.look
                        says: modelData
                        width: Math.max(
                            figures.yearWidth,
                            widest.implicitWidth + look.signRoom
                            + look.spaceNear)
                        opacity: whole ? 1 : 0

                        // Every form of the year, one to a line and out of
                        // sight: it is as wide as the widest of them.
                        ViewList.Figure {
                            id: widest

                            objectName: "widest"
                            look: figures.look
                            visible: false
                            text: figures.view.forms[head.index] ?? ""
                        }
                    }
                }
            }
        }

        Rectangle {
            anchors.bottom: parent.bottom
            width: parent.width
            height: figures.look.rule
            color: figures.look.ruleInk
        }
    }

    Flickable {
        id: table

        objectName: "table"
        anchors.top: dates.bottom
        anchors.bottom: along.top
        anchors.left: parent.left
        anchors.right: track.left
        // Clear of the background under a pointer on the track.
        anchors.rightMargin: figures.look.trackAround
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        contentWidth: figures.look.companyMeasure + heads.width
        contentHeight: rows.height
        onMovingHorizontallyChanged:
            figures.atLast = !movingHorizontally && atXEnd

        // The rows stand still sideways, and the years within them move.
        Column {
            id: rows

            x: table.contentX
            width: table.width

            Repeater {
                model: figures.view.rows

                Column {
                    id: entry

                    required property var modelData
                    readonly property string heading: modelData.heading ?? ""

                    Text {
                        objectName: "heading"
                        visible: entry.heading.length > 0
                        topPadding: figures.look.spaceApart
                        bottomPadding: figures.look.spaceNear
                        text: entry.heading
                        textFormat: Text.PlainText
                        color: figures.look.quietInk
                        font.family: figures.look.headingFamily
                        font.pixelSize: figures.look.headingSize
                        font.weight: figures.look.headingWeight
                    }

                    Item {
                        id: row

                        readonly property var drawn:
                            entry.modelData.drawn ?? null
                        readonly property bool placed:
                            (drawn?.places.length ?? 0) > 0
                        // What stands over the figures: a drawing, the words
                        // in the place of one, or nothing.
                        readonly property real over:
                            placed ? plots.y + plots.height
                            : drawn ? undrawn.y + undrawn.height : 0

                        objectName: "row"
                        width: rows.width
                        height: Math.max(
                            cells.y + cells.height,
                            named.y + named.height + figures.look.spaceClose)

                        Sentence {
                            id: undrawn

                            objectName: "undrawn"
                            x: figures.look.companyMeasure
                               + figures.look.spaceNear
                            y: figures.look.spaceNear
                            look: figures.look
                            visible: text.length > 0
                            width: Math.min(
                                look.measure,
                                figures.room - look.spaceNear)
                            text: row.drawn?.says ?? ""
                            color: look.absentInk
                        }

                        Column {
                            id: named

                            y: row.over + figures.line - name.baselineOffset
                            width: figures.look.companyMeasure

                            Text {
                                id: name

                                objectName: "measure"
                                width: parent.width
                                text: entry.modelData.name
                                textFormat: Text.PlainText
                                wrapMode: Text.Wrap
                                color: figures.look.ink
                                font.family: figures.look.family
                                font.pixelSize: figures.look.typeBody
                            }

                            Currency {
                                objectName: "lineCurrency"
                                look: figures.look
                                width: parent.width
                                text: entry.modelData.currency ?? ""
                            }
                        }

                        Item {
                            x: figures.look.companyMeasure
                            width: figures.room
                            height: parent.height
                            clip: true

                            Row {
                                id: plots

                                readonly property real step: row.placed
                                    ? figures.look.trendPlotHeight
                                      / row.drawn.height
                                    : 0
                                readonly property real zeroLine: row.placed
                                    ? figures.look.trendPlotHeight
                                      - step * row.drawn.line
                                    : 0

                                x: -table.contentX
                                y: figures.look.spaceNear

                                Repeater {
                                    model: row.drawn?.places ?? []

                                    Plot {
                                        required property int index
                                        required property var modelData
                                        readonly property Item column:
                                            columns.count > index
                                                ? columns.itemAt(index) : null

                                        look: figures.look
                                        place: modelData
                                        step: plots.step
                                        zeroLine: plots.zeroLine
                                        width: column?.width ?? 0
                                        opacity: column?.opacity ?? 0
                                    }
                                }
                            }

                            Row {
                                id: cells

                                x: -table.contentX
                                y: row.over

                                Repeater {
                                    model: entry.modelData.cells

                                    Year {
                                        required property int index
                                        required property var modelData
                                        readonly property Item column:
                                            columns.count > index
                                                ? columns.itemAt(index) : null

                                        look: figures.look
                                        line: figures.line
                                        under: first.y + first.height
                                        besideWords: figures.view.besideWords
                                        handed: modelData
                                        width: column?.width ?? 0
                                        opacity: column?.opacity ?? 0
                                    }
                                }
                            }
                        }

                        Rectangle {
                            anchors.bottom: parent.bottom
                            width: parent.width
                            height: figures.look.rule
                            color: figures.look.ruleInk
                            opacity: figures.look.faded
                        }
                    }
                }
            }
        }
    }

    Binding {
        target: table
        property: "contentX"
        value: Math.max(0, table.contentWidth - table.width)
        when: figures.atLast
        restoreMode: Binding.RestoreNone
    }

    Track {
        id: track

        objectName: "rowsTrack"
        look: figures.look
        over: table
        anchors.top: table.top
        anchors.bottom: table.bottom
        anchors.right: parent.right
        anchors.rightMargin: figures.look.spaceClose
        anchors.bottomMargin: figures.look.spaceClose
    }

    // Where the years in sight stand among them all, and a way to move
    // through them by pressing and dragging. The shared track leads up and
    // down alone.
    Item {
        id: along

        readonly property bool leads: table.visibleArea.widthRatio < 1

        objectName: "along"
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: track.left
        height: leads
            ? Math.max(slides.height, figures.look.trackWidth)
              + figures.look.spaceClose
            : 0
        visible: leads

        Text {
            id: slides

            objectName: "slides"
            anchors.bottom: parent.bottom
            text: figures.view.slidesWords
            textFormat: Text.PlainText
            color: figures.look.quietInk
            font.family: figures.look.labelFamily
            font.pixelSize: figures.look.labelSize
            font.weight: figures.look.labelWeight
        }

        Item {
            id: bed

            objectName: "yearsBed"
            anchors.verticalCenter: slides.verticalCenter
            x: figures.look.companyMeasure
            width: figures.room
            height: figures.look.trackWidth

            HoverHandler {
                id: resting
            }

            Press {
                anchors.fill: parent
                anchors.margins: -figures.look.trackAround
                enabled: false
                look: figures.look
                rested: resting.hovered
            }

            Rectangle {
                anchors.fill: parent
                radius: figures.look.roundness
                color: figures.look.ruleInk
                opacity: figures.look.faded
            }

            Rectangle {
                id: thumb

                readonly property real travel: bed.width - width

                objectName: "yearsThumb"
                width: Math.max(
                    figures.look.rowHeight,
                    table.visibleArea.widthRatio * bed.width)
                height: parent.height
                x: along.leads
                    ? travel * table.visibleArea.xPosition
                      / (1 - table.visibleArea.widthRatio)
                    : 0
                radius: figures.look.roundness
                color: figures.look.ruleInk

                // The thumb's middle, found by an anchor, is where a press
                // leads it.
                Item {
                    id: middle

                    anchors.horizontalCenter: parent.horizontalCenter
                }
            }

            MouseArea {
                id: area

                readonly property real reached: Math.max(
                    0, Math.min(1, (mouseX - middle.x) / thumb.travel))

                anchors.fill: parent
                onPressed: figures.atLast = false
                onReleased: figures.atLast = table.atXEnd
            }

            Binding {
                target: table
                property: "contentX"
                value: area.reached * (table.contentWidth - table.width)
                when: area.pressed
                restoreMode: Binding.RestoreNone
            }
        }
    }
}
