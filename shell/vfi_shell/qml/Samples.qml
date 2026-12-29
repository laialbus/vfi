import QtQuick

// The page of samples: the look, shown over text the page is handed. It types
// no word of its own, and every word it is handed is invented.
Rectangle {
    id: page

    required property var samples

    width: theLook.windowWidth
    height: theLook.windowHeight
    color: theLook.ground

    // One cell of a row: a figure with its signs, or the words of an absence.
    // Which it shows is the kind of thing it is handed, never what a figure
    // is worth.
    component Cell: Item {
        id: cell

        required property Look look
        required property var handed

        objectName: "cell"
        width: look.columnFigure
        height: look.rowHeight

        Row {
            objectName: "figure"
            anchors.verticalCenter: parent.verticalCenter
            visible: !cell.handed.absent

            Item {
                width: cell.look.signRoom
                height: rounded.height

                Text {
                    id: rounded

                    objectName: "sign"
                    visible: cell.handed.rounded
                    text: cell.look.signRounded
                    textFormat: Text.PlainText
                    color: cell.look.quietInk
                    font.family: cell.look.family
                    font.pixelSize: cell.look.typeBody
                }
            }

            Text {
                text: cell.handed.text
                textFormat: Text.PlainText
                color: cell.look.ink
                font.family: cell.look.family
                font.pixelSize: cell.look.typeBody
            }

            Text {
                objectName: "sign"
                visible: cell.handed.notedSign
                leftPadding: cell.look.spaceClose
                text: cell.look.signOtherSign
                textFormat: Text.PlainText
                color: cell.look.furtherInk
                font.family: cell.look.family
                font.pixelSize: cell.look.typeBody
            }

            Text {
                objectName: "sign"
                visible: cell.handed.notedSize
                leftPadding: cell.look.spaceClose
                text: cell.look.signOtherSize
                textFormat: Text.PlainText
                color: cell.look.furtherInk
                font.family: cell.look.family
                font.pixelSize: cell.look.typeBody
            }
        }

        Text {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            leftPadding: cell.look.signRoom
            visible: cell.handed.absent
            text: cell.handed.text
            textFormat: Text.PlainText
            wrapMode: Text.WordWrap
            color: cell.look.furtherInk
            font.family: cell.look.family
            font.pixelSize: cell.look.typeBody
            font.italic: true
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

            Column {
                spacing: theLook.spaceClose

                Text {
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

            Column {
                Row {
                    id: titles

                    height: theLook.rowHeight

                    Text {
                        width: theLook.columnPlace
                        leftPadding: theLook.signRoom
                        anchors.verticalCenter: parent.verticalCenter
                        text: page.samples.rows.titles.place
                        textFormat: Text.PlainText
                        color: theLook.quietInk
                        font.family: theLook.family
                        font.pixelSize: theLook.typeSmall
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

                    Text {
                        width: theLook.columnFigure
                        leftPadding: theLook.signRoom
                        anchors.verticalCenter: parent.verticalCenter
                        text: page.samples.rows.titles.score
                        textFormat: Text.PlainText
                        color: theLook.quietInk
                        font.family: theLook.family
                        font.pixelSize: theLook.typeSmall
                    }

                    Repeater {
                        model: page.samples.rows.titles.figures

                        Text {
                            required property string modelData

                            width: theLook.columnFigure
                            leftPadding: theLook.signRoom
                            anchors.verticalCenter: parent.verticalCenter
                            text: modelData
                            textFormat: Text.PlainText
                            color: theLook.quietInk
                            font.family: theLook.family
                            font.pixelSize: theLook.typeSmall
                        }
                    }
                }

                Rectangle {
                    width: titles.width
                    height: theLook.rule
                    color: theLook.quietInk
                }

                Repeater {
                    model: page.samples.rows.groups

                    Column {
                        id: group

                        required property var modelData

                        topPadding: theLook.spaceNear

                        Text {
                            text: group.modelData.heading
                            textFormat: Text.PlainText
                            color: theLook.quietInk
                            font.family: theLook.family
                            font.pixelSize: theLook.typeSmall
                        }

                        Repeater {
                            model: group.modelData.rows

                            Row {
                                id: line

                                required property var modelData

                                objectName: "row"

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
                        }

                        Repeater {
                            model: group.modelData.notes

                            Row {
                                id: note

                                required property var modelData

                                height: theLook.rowHeight

                                Text {
                                    objectName: "sign"
                                    width: theLook.signRoom
                                    anchors.verticalCenter:
                                        parent.verticalCenter
                                    text: note.modelData.ofSign
                                        ? theLook.signOtherSign
                                        : theLook.signOtherSize
                                    textFormat: Text.PlainText
                                    color: theLook.furtherInk
                                    font.family: theLook.family
                                    font.pixelSize: theLook.typeBody
                                }

                                Text {
                                    width: theLook.measure
                                    anchors.verticalCenter:
                                        parent.verticalCenter
                                    text: note.modelData.sentence
                                    textFormat: Text.PlainText
                                    wrapMode: Text.WordWrap
                                    color: theLook.furtherInk
                                    font.family: theLook.family
                                    font.pixelSize: theLook.typeBody
                                }
                            }
                        }
                    }
                }
            }

            Column {
                spacing: theLook.spaceClose

                Text {
                    text: page.samples.trend.heading
                    textFormat: Text.PlainText
                    color: theLook.quietInk
                    font.family: theLook.family
                    font.pixelSize: theLook.typeSmall
                }

                // The plot's height is shared out by the steps it is handed
                // as tall, and the zero line stands the steps handed from its
                // foot. A column's height is its year's steps, and nothing
                // here reads a figure.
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
                                    anchors.verticalCenter:
                                        parent.verticalCenter
                                    visible: !year.modelData.absent
                                    text: year.modelData.absent
                                        ? "" : year.modelData.form
                                    textFormat: Text.PlainText
                                    color: theLook.ink
                                    font.family: theLook.family
                                    font.pixelSize: theLook.typeBody
                                }
                            }

                            Item {
                                objectName: "plot"
                                width: parent.width
                                height: theLook.trendPlotHeight

                                Rectangle {
                                    objectName: "column"
                                    visible: !year.modelData.absent
                                    width: theLook.trendColumnWidth
                                    height: year.modelData.absent
                                        ? 0 : trend.step * year.modelData.steps
                                    y: year.modelData.below
                                        ? trend.zeroLine
                                        : trend.zeroLine - height
                                    color: theLook.quietInk
                                }

                                Rectangle {
                                    id: zero

                                    objectName: "zero"
                                    y: trend.zeroLine
                                    width: parent.width
                                    height: theLook.rule
                                    color: theLook.ink
                                }

                                Rectangle {
                                    objectName: "mark"
                                    anchors.verticalCenter: zero.verticalCenter
                                    visible: year.modelData.absent
                                    width: theLook.trendMark
                                    height: theLook.trendMark
                                    color: theLook.furtherInk
                                }
                            }

                            Item {
                                objectName: "cell"
                                width: parent.width
                                height: theLook.rowHeight

                                Text {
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
                    color: theLook.furtherInk
                    font.family: theLook.family
                    font.pixelSize: theLook.typeBody
                    font.italic: true
                }
            }

            Column {
                id: change

                property bool turned: false

                spacing: theLook.spaceClose

                Text {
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
                spacing: theLook.spaceClose

                Text {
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
