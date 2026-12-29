import QtQuick

// The page of samples: the look, shown over text the page is handed. It types
// no word of its own, and every word it is handed is invented.
Rectangle {
    id: page

    required property var samples

    width: theLook.windowWidth
    height: theLook.windowHeight
    color: theLook.ground

    // One cell of a column of figures: a figure with its signs after it, or
    // the words of an absence. A figure ends where the room for its signs
    // begins, whatever its length, and so do an absence's words. The sign
    // that a form is rounded keeps the first room, and a note's sign the
    // next one free. Which it shows, and where, is the kind of thing it is
    // handed, never what a figure is worth.
    component Cell: Item {
        id: cell

        required property Look look
        required property var handed

        objectName: "cell"
        width: look.columnFigure
        height: look.rowHeight

        Item {
            id: secondNoteRoom

            anchors.right: parent.right
            width: cell.look.signWidth
            height: parent.height
        }

        Item {
            id: firstNoteRoom

            anchors.right: secondNoteRoom.left
            width: cell.look.signWidth
            height: parent.height
        }

        Item {
            id: roundedRoom

            anchors.right: firstNoteRoom.left
            width: cell.look.signWidth
            height: parent.height
        }

        Text {
            id: figure

            objectName: "figure"
            anchors.right: roundedRoom.left
            anchors.verticalCenter: parent.verticalCenter
            visible: !cell.handed.absent
            text: cell.handed.text
            textFormat: Text.PlainText
            color: cell.look.ink
            font.family: cell.look.family
            font.pixelSize: cell.look.typeBody
            font.features: cell.look.figureFeatures
        }

        Text {
            objectName: "sign"
            anchors.horizontalCenter: roundedRoom.horizontalCenter
            anchors.baseline: figure.baseline
            visible: cell.handed.rounded
            text: cell.look.signRounded
            textFormat: Text.PlainText
            color: cell.look.quietInk
            font.family: cell.look.family
            font.pixelSize: cell.look.typeSmall
        }

        Text {
            objectName: "sign"
            anchors.horizontalCenter: firstNoteRoom.horizontalCenter
            anchors.baseline: figure.baseline
            visible: cell.handed.notedSign
            text: cell.look.signOtherSign
            textFormat: Text.PlainText
            color: cell.look.notedInk
            font.family: cell.look.family
            font.pixelSize: cell.look.typeSmall
        }

        Text {
            objectName: "sign"
            anchors.horizontalCenter: cell.handed.notedSign
                ? secondNoteRoom.horizontalCenter
                : firstNoteRoom.horizontalCenter
            anchors.baseline: figure.baseline
            visible: cell.handed.notedSize
            text: cell.look.signOtherSize
            textFormat: Text.PlainText
            color: cell.look.notedInk
            font.family: cell.look.family
            font.pixelSize: cell.look.typeSmall
        }

        Text {
            objectName: "absence"
            anchors.left: parent.left
            anchors.right: roundedRoom.left
            anchors.verticalCenter: parent.verticalCenter
            visible: cell.handed.absent
            text: cell.handed.text
            textFormat: Text.PlainText
            wrapMode: Text.WordWrap
            horizontalAlignment: Text.AlignRight
            color: cell.look.absentInk
            font.family: cell.look.family
            font.pixelSize: cell.look.typeBody
            font.italic: true
        }
    }

    // The title of a column of figures. It ends where the column's figures
    // end, so that a title and its figures are read down one edge.
    component Title: Item {
        id: title

        required property Look look
        required property string says

        width: look.columnFigure
        height: look.rowHeight

        Text {
            objectName: "title"
            anchors.right: parent.right
            anchors.rightMargin: title.look.signRoom
            anchors.verticalCenter: parent.verticalCenter
            text: title.says
            textFormat: Text.PlainText
            color: title.look.quietInk
            font.family: title.look.family
            font.pixelSize: title.look.typeSmall
        }
    }

    Look {
        id: theLook

        objectName: "look"
    }

    Flickable {
        id: sheet

        objectName: "sheet"
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: track.left
        contentHeight: all.height
        boundsBehavior: Flickable.StopAtBounds

        // Each sample is a heading and, close under it, what it heads. Two
        // samples stand further apart than that.
        Column {
            id: all

            x: theLook.spaceFar
            topPadding: theLook.spaceApart
            bottomPadding: theLook.spaceFar
            spacing: theLook.spaceApart

            Text {
                width: theLook.measure
                text: page.samples.notice
                textFormat: Text.PlainText
                wrapMode: Text.WordWrap
                color: theLook.quietInk
                font.family: theLook.family
                font.pixelSize: theLook.typeBody
            }

            // The page in the other mode, for as long as it is open: the
            // look is told, and nothing is kept.
            Press {
                objectName: "toOtherMode"
                look: theLook
                words: page.samples.lightOrDark
                onPressed: theLook.mode = theLook.otherMode
            }

            Column {
                objectName: "sample"
                spacing: theLook.spaceClose

                Text {
                    objectName: "heading"
                    text: page.samples.type.heading
                    textFormat: Text.PlainText
                    color: theLook.quietInk
                    font.family: theLook.family
                    font.pixelSize: theLook.typeSmall
                }

                Text {
                    text: page.samples.type.large
                    textFormat: Text.PlainText
                    color: theLook.ink
                    font.family: theLook.family
                    font.pixelSize: theLook.typeLarge
                }

                Text {
                    text: page.samples.type.body
                    textFormat: Text.PlainText
                    color: theLook.ink
                    font.family: theLook.family
                    font.pixelSize: theLook.typeBody
                }

                Text {
                    text: page.samples.type.small
                    textFormat: Text.PlainText
                    color: theLook.ink
                    font.family: theLook.family
                    font.pixelSize: theLook.typeSmall
                }
            }

            Repeater {
                model: page.samples.rows.groups

                Column {
                    id: group

                    required property var modelData

                    objectName: "sample"
                    spacing: theLook.spaceClose

                    Text {
                        objectName: "heading"
                        text: group.modelData.heading
                        textFormat: Text.PlainText
                        color: theLook.quietInk
                        font.family: theLook.family
                        font.pixelSize: theLook.typeSmall
                    }

                    Column {
                        Row {
                            id: titles

                            visible: group.modelData.titled

                            Title {
                                width: theLook.columnPlace
                                look: theLook
                                says: page.samples.rows.titles.place
                            }

                            Text {
                                width: theLook.columnName
                                anchors.verticalCenter: parent.verticalCenter
                                text: page.samples.rows.titles.name
                                textFormat: Text.PlainText
                                color: theLook.quietInk
                                font.family: theLook.family
                                font.pixelSize: theLook.typeSmall
                            }

                            Text {
                                width: theLook.columnTicker
                                anchors.verticalCenter: parent.verticalCenter
                                text: page.samples.rows.titles.ticker
                                textFormat: Text.PlainText
                                color: theLook.quietInk
                                font.family: theLook.family
                                font.pixelSize: theLook.typeSmall
                            }

                            Title {
                                look: theLook
                                says: page.samples.rows.titles.score
                            }

                            Repeater {
                                model: page.samples.rows.titles.figures

                                Title {
                                    required property string modelData

                                    look: theLook
                                    says: modelData
                                }
                            }
                        }

                        Rectangle {
                            visible: group.modelData.titled
                            width: titles.width
                            height: theLook.rule
                            color: theLook.ruleInk
                        }

                        // A row, the notes of its figures close under it,
                        // and the rule that tells it from the row below.
                        Repeater {
                            model: group.modelData.rows

                            Column {
                                id: line

                                required property var modelData

                                objectName: "row"

                                Row {
                                    id: cells

                                    objectName: "cells"

                                    Cell {
                                        width: theLook.columnPlace
                                        look: theLook
                                        handed: line.modelData.place
                                    }

                                    Text {
                                        width: theLook.columnName
                                        anchors.verticalCenter:
                                            parent.verticalCenter
                                        text: line.modelData.name
                                        textFormat: Text.PlainText
                                        color: theLook.ink
                                        font.family: theLook.family
                                        font.pixelSize: theLook.typeBody
                                    }

                                    Text {
                                        width: theLook.columnTicker
                                        anchors.verticalCenter:
                                            parent.verticalCenter
                                        text: line.modelData.ticker
                                        textFormat: Text.PlainText
                                        color: theLook.quietInk
                                        font.family: theLook.family
                                        font.pixelSize: theLook.typeBody
                                    }

                                    Cell {
                                        look: theLook
                                        handed: line.modelData.score
                                    }

                                    Repeater {
                                        model: line.modelData.figures

                                        Cell {
                                            required property var modelData

                                            look: theLook
                                            handed: modelData
                                        }
                                    }
                                }

                                Repeater {
                                    model: line.modelData.notes

                                    Row {
                                        id: note

                                        required property var modelData

                                        objectName: "note"
                                        leftPadding: theLook.columnPlace
                                        bottomPadding: theLook.spaceClose

                                        Text {
                                            objectName: "sign"
                                            width: theLook.signWidth
                                            text: note.modelData.ofSign
                                                ? theLook.signOtherSign
                                                : theLook.signOtherSize
                                            textFormat: Text.PlainText
                                            color: theLook.notedInk
                                            font.family: theLook.family
                                            font.pixelSize: theLook.typeSmall
                                        }

                                        Text {
                                            width: theLook.measure
                                            text: note.modelData.sentence
                                            textFormat: Text.PlainText
                                            wrapMode: Text.WordWrap
                                            color: theLook.notedInk
                                            font.family: theLook.family
                                            font.pixelSize: theLook.typeSmall
                                        }
                                    }
                                }

                                Rectangle {
                                    objectName: "rule"
                                    width: cells.width
                                    height: theLook.rule
                                    color: theLook.ruleInk
                                    opacity: theLook.faded
                                }
                            }
                        }
                    }

                    Row {
                        objectName: "digits"
                        visible: group.modelData.titled

                        Text {
                            objectName: "sign"
                            width: theLook.signWidth
                            text: theLook.signRounded
                            textFormat: Text.PlainText
                            color: theLook.quietInk
                            font.family: theLook.family
                            font.pixelSize: theLook.typeSmall
                        }

                        Text {
                            width: theLook.measure
                            text: page.samples.rows.digits
                            textFormat: Text.PlainText
                            wrapMode: Text.WordWrap
                            color: theLook.quietInk
                            font.family: theLook.family
                            font.pixelSize: theLook.typeSmall
                        }
                    }
                }
            }

            Column {
                objectName: "sample"
                spacing: theLook.spaceClose

                Text {
                    objectName: "heading"
                    text: page.samples.trend.heading
                    textFormat: Text.PlainText
                    color: theLook.quietInk
                    font.family: theLook.family
                    font.pixelSize: theLook.typeSmall
                }

                // The plot's height is shared out by the steps it is handed
                // as tall, and the zero line stands the steps handed from its
                // foot. A column's height is its year's steps, and nothing
                // here reads a figure. A year's figure, its column and its
                // closing date stand on the year's one centre.
                Row {
                    id: trend

                    readonly property real step:
                        theLook.trendPlotHeight / page.samples.trend.tall
                    readonly property real zeroLine:
                        theLook.trendPlotHeight
                        - step * page.samples.trend.line

                    Repeater {
                        model: page.samples.trend.years

                        Column {
                            id: year

                            required property var modelData

                            objectName: "year"
                            width: theLook.trendYearWidth

                            Item {
                                objectName: "cell"
                                width: parent.width
                                height: theLook.rowHeight

                                Text {
                                    objectName: "form"
                                    anchors.horizontalCenter:
                                        parent.horizontalCenter
                                    anchors.verticalCenter:
                                        parent.verticalCenter
                                    visible: !year.modelData.absent
                                    text: year.modelData.absent
                                        ? "" : year.modelData.form
                                    textFormat: Text.PlainText
                                    color: theLook.ink
                                    font.family: theLook.family
                                    font.pixelSize: theLook.typeBody
                                    font.features: theLook.figureFeatures
                                }
                            }

                            Item {
                                objectName: "plot"
                                width: parent.width
                                height: theLook.trendPlotHeight

                                Rectangle {
                                    objectName: "column"
                                    anchors.horizontalCenter:
                                        parent.horizontalCenter
                                    visible: !year.modelData.absent
                                    width: theLook.trendColumnWidth
                                    height: year.modelData.absent
                                        ? 0 : trend.step * year.modelData.steps
                                    y: year.modelData.below
                                        ? trend.zeroLine
                                        : trend.zeroLine - height
                                    color: theLook.columnInk
                                }

                                Rectangle {
                                    id: zero

                                    objectName: "zero"
                                    y: trend.zeroLine
                                    width: parent.width
                                    height: theLook.rule
                                    color: theLook.ruleInk
                                }

                                Rectangle {
                                    objectName: "mark"
                                    anchors.horizontalCenter:
                                        parent.horizontalCenter
                                    anchors.verticalCenter: zero.verticalCenter
                                    visible: year.modelData.absent
                                    width: theLook.trendMark
                                    height: theLook.trendMark
                                    color: theLook.absentInk
                                }
                            }

                            Item {
                                objectName: "cell"
                                width: parent.width
                                height: theLook.rowHeight

                                Text {
                                    objectName: "closes"
                                    anchors.horizontalCenter:
                                        parent.horizontalCenter
                                    anchors.verticalCenter:
                                        parent.verticalCenter
                                    text: year.modelData.closes
                                    textFormat: Text.PlainText
                                    color: theLook.quietInk
                                    font.family: theLook.family
                                    font.pixelSize: theLook.typeSmall
                                }
                            }
                        }
                    }
                }

                Text {
                    width: theLook.measure
                    text: page.samples.trend.reason
                    textFormat: Text.PlainText
                    wrapMode: Text.WordWrap
                    color: theLook.absentInk
                    font.family: theLook.family
                    font.pixelSize: theLook.typeBody
                    font.italic: true
                }
            }

            Column {
                id: change

                property bool turned: false

                objectName: "sample"
                spacing: theLook.spaceClose

                Text {
                    objectName: "heading"
                    text: page.samples.change.heading
                    textFormat: Text.PlainText
                    color: theLook.quietInk
                    font.family: theLook.family
                    font.pixelSize: theLook.typeSmall
                }

                Press {
                    objectName: "toChange"
                    look: theLook
                    words: page.samples.change.press
                    onPressed: change.turned = !change.turned
                }

                Item {
                    width: theLook.measure
                    height: theLook.rowHeight

                    Place {
                        objectName: "first"
                        anchors.fill: parent
                        look: theLook
                        shown: !change.turned

                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: page.samples.change.first
                            textFormat: Text.PlainText
                            color: theLook.ink
                            font.family: theLook.family
                            font.pixelSize: theLook.typeLarge
                        }
                    }

                    Place {
                        objectName: "second"
                        anchors.fill: parent
                        look: theLook
                        shown: change.turned

                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: page.samples.change.second
                            textFormat: Text.PlainText
                            color: theLook.ink
                            font.family: theLook.family
                            font.pixelSize: theLook.typeLarge
                        }
                    }
                }
            }

            Column {
                objectName: "sample"
                spacing: theLook.spaceClose

                Text {
                    objectName: "heading"
                    text: page.samples.field.heading
                    textFormat: Text.PlainText
                    color: theLook.quietInk
                    font.family: theLook.family
                    font.pixelSize: theLook.typeSmall
                }

                Field {
                    objectName: "field"
                    look: theLook
                    hint: page.samples.field.hint
                }
            }
        }
    }

    Track {
        id: track

        objectName: "track"
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.right: parent.right
        look: theLook
        over: sheet
    }
}
