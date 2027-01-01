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
            font.family: cell.look.figureFamily
            font.pixelSize: cell.look.figureSize
            font.weight: cell.look.figureWeight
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
    // end, so that a title and its figures are read down one edge. One that
    // the list could be ranked by answers a pointer as it does there, and a
    // press on it here does nothing.
    component Title: Item {
        id: title

        required property Look look
        required property string says
        property bool picks: false

        width: look.columnFigure
        height: look.rowHeight

        Press {
            anchors.fill: parent
            anchors.leftMargin: title.look.spaceNear
            anchors.rightMargin: title.look.signRoom - title.look.spaceClose
            enabled: false
            look: title.look
            rested: over.hovered && title.picks
        }

        HoverHandler {
            id: over

            enabled: title.picks
            cursorShape: Qt.PointingHandCursor
        }

        Text {
            objectName: "title"
            anchors.right: parent.right
            anchors.rightMargin: title.look.signRoom
            anchors.verticalCenter: parent.verticalCenter
            text: title.says
            textFormat: Text.PlainText
            color: title.picks ? title.look.pressInk : title.look.quietInk
            font.family: title.look.labelFamily
            font.pixelSize: title.look.labelSize
            font.weight: title.look.labelWeight
        }
    }

    // One kind of text, handed whole, beside its name in words, both on one
    // baseline.
    component Voice: Item {
        id: voice

        required property Look look
        required property string name
        required property Item specimen

        objectName: "cell"
        width: look.measure
        height: look.rowHeight

        Text {
            objectName: "name"
            anchors.left: parent.left
            anchors.baseline: voice.specimen.baseline
            text: voice.name
            textFormat: Text.PlainText
            color: voice.look.ink
            font.family: voice.look.family
            font.pixelSize: voice.look.typeBody
        }
    }

    // A proposal, and no part of the look: the same background with a soft
    // lighter edge inside it, as the rim of a pane of glass. The edge is the
    // ground's own colour, which is lighter than the background in both modes.
    component Glass: Item {
        id: glass

        required property Look look

        objectName: "glass"

        Rectangle {
            anchors.fill: parent
            radius: glass.look.roundness
            color: glass.look.restedTint
            opacity: glass.look.restedAlpha
        }

        Rectangle {
            anchors.fill: parent
            anchors.margins: glass.look.rule
            radius: glass.look.roundness - anchors.margins
            color: glass.look.ground
        }

        Rectangle {
            anchors.fill: parent
            anchors.margins: glass.look.rule + glass.look.rule
            radius: glass.look.roundness - anchors.margins
            color: glass.look.restedTint
            opacity: glass.look.restedAlpha
        }
    }

    // One of each kind of thing that answers a pointer, held as it is at rest
    // or as it is under one. None of them can be pressed or typed into.
    component Kinds: Column {
        id: kinds

        required property Look look
        required property var handed
        property bool rests: false
        // Whether the background is the one proposed.
        property bool proposed: false
        readonly property bool built: rests && !proposed

        enabled: false
        width: look.fieldWidth
        spacing: look.spaceClose

        Item {
            objectName: "cell"
            width: parent.width
            height: kinds.look.rowHeight

            Glass {
                anchors.fill: view
                anchors.rightMargin: -kinds.look.spaceClose
                look: kinds.look
                visible: kinds.proposed
            }

            Press {
                id: view

                objectName: "aView"
                look: kinds.look
                words: kinds.handed.view
                chosen: true
                rested: kinds.built
            }
        }

        Item {
            objectName: "cell"
            width: parent.width
            height: kinds.look.rowHeight

            Glass {
                anchors.fill: button
                anchors.rightMargin: -kinds.look.spaceClose
                look: kinds.look
                visible: kinds.proposed
            }

            Press {
                id: button

                objectName: "aPress"
                look: kinds.look
                words: kinds.handed.press
                rested: kinds.built
            }
        }

        Item {
            objectName: "cell"
            width: parent.width
            height: kinds.look.rowHeight

            Glass {
                anchors.fill: picks
                look: kinds.look
                visible: kinds.proposed
            }

            Press {
                id: picks

                objectName: "aTitle"
                anchors.verticalCenter: parent.verticalCenter
                width: label.width + kinds.look.spaceNear
                height: label.height + kinds.look.spaceClose
                look: kinds.look
                rested: kinds.built

                Text {
                    id: label

                    x: kinds.look.spaceClose
                    text: kinds.handed.title
                    textFormat: Text.PlainText
                    color: kinds.look.pressInk
                    font.family: kinds.look.labelFamily
                    font.pixelSize: kinds.look.labelSize
                    font.weight: kinds.look.labelWeight
                }
            }
        }

        Item {
            objectName: "cell"
            width: parent.width
            height: kinds.look.rowHeight

            Glass {
                anchors.fill: row
                look: kinds.look
                visible: kinds.proposed
            }

            Press {
                id: row

                objectName: "aRow"
                width: parent.width
                height: parent.height - kinds.look.rule
                look: kinds.look
                rested: kinds.built
            }

            Rectangle {
                objectName: "picked"
                anchors.verticalCenter: company.verticalCenter
                width: kinds.look.markWidth
                height: company.height
                radius: kinds.look.roundness
                color: kinds.look.chosenInk
            }

            Text {
                id: company

                anchors.verticalCenter: parent.verticalCenter
                x: kinds.look.markWidth + kinds.look.spaceClose
                text: kinds.handed.company
                textFormat: Text.PlainText
                color: kinds.look.ink
                font.family: kinds.look.family
                font.pixelSize: kinds.look.typeBody
            }

            Text {
                objectName: "none"
                anchors.verticalCenter: parent.verticalCenter
                anchors.right: parent.right
                anchors.rightMargin: kinds.look.spaceClose
                text: kinds.handed.absence
                textFormat: Text.PlainText
                color: kinds.look.absentInk
                font.family: kinds.look.family
                font.pixelSize: kinds.look.typeBody
                font.italic: true
            }

            Rectangle {
                anchors.bottom: parent.bottom
                width: parent.width
                height: kinds.look.rule
                color: kinds.look.ruleInk
                opacity: kinds.look.faded
            }
        }

        // The proposal leaves a field out: its outline is filled, and would
        // cover what stands behind it.
        Item {
            objectName: "cell"
            width: parent.width
            height: kinds.look.rowHeight

            Field {
                objectName: "aField"
                visible: !kinds.proposed
                look: kinds.look
                hint: visible ? kinds.handed.hint : ""
                rested: kinds.built
            }
        }

        // The bar the years of a company slide by.
        Item {
            objectName: "cell"
            width: parent.width
            height: kinds.look.rowHeight

            Glass {
                anchors.fill: along
                anchors.margins: -kinds.look.trackAround
                look: kinds.look
                visible: kinds.proposed
            }

            Item {
                id: along

                objectName: "aBar"
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width
                height: kinds.look.trackWidth

                Press {
                    anchors.fill: parent
                    anchors.margins: -kinds.look.trackAround
                    look: kinds.look
                    rested: kinds.built
                }

                Rectangle {
                    objectName: "bed"
                    anchors.fill: parent
                    radius: kinds.look.roundness
                    color: kinds.look.ruleInk
                    opacity: kinds.look.faded
                }

                Rectangle {
                    objectName: "thumb"
                    anchors.right: parent.right
                    width: kinds.look.trendPlotHeight
                    height: parent.height
                    radius: kinds.look.roundness
                    color: kinds.look.ruleInk
                }
            }
        }

        Item {
            objectName: "cell"
            width: parent.width
            height: kinds.look.trendPlotHeight

            Glass {
                anchors.fill: track
                anchors.margins: -kinds.look.trackAround
                look: kinds.look
                visible: kinds.proposed
            }

            Flickable {
                id: led

                height: parent.height
                contentHeight: height + kinds.look.trendPlotHeight
            }

            Track {
                id: track

                objectName: "aTrack"
                x: kinds.look.trackAround
                height: parent.height
                look: kinds.look
                over: led
                rested: kinds.built
            }
        }
    }

    Look {
        id: theLook

        objectName: "look"
    }

    Flickable {
        id: sheet

        // The row a pointer rests on. It is found as the list finds its own,
        // from where the page stands, so that it is the right one as the page
        // moves under a pointer that is still.
        readonly property Item rested: {
            const on = mapFromItem(null, over.point.scenePosition);
            for (let of = 0; over.hovered && of < groups.count; ++of) {
                const lines = groups.itemAt(of)?.rowsMade;
                for (let at = 0; at < (lines?.count ?? 0); ++at) {
                    const row = lines.itemAt(at);
                    if (row?.contains(row.mapFromItem(
                            contentItem, on.x + contentX, on.y + contentY)))
                        return row;
                }
            }
            return null;
        }

        objectName: "sheet"
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: track.left
        contentHeight: all.height
        boundsBehavior: Flickable.StopAtBounds

        HoverHandler {
            id: over

            cursorShape: sheet.rested
                ? Qt.PointingHandCursor : Qt.ArrowCursor
        }

        Press {
            objectName: "ofTheRow"
            x: all.x
            y: sheet.rested?.mapToItem(sheet.contentItem, 0, 0).y ?? 0
            width: sheet.rested?.width ?? 0
            height: sheet.rested
                ? sheet.rested.height - theLook.rule : 0
            enabled: false
            look: theLook
            rested: sheet.rested !== null
        }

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
                id: resting

                readonly property var handed: page.samples.resting

                objectName: "sample"
                spacing: theLook.spaceClose

                Text {
                    objectName: "heading"
                    text: resting.handed.heading
                    textFormat: Text.PlainText
                    color: theLook.quietInk
                    font.family: theLook.headingFamily
                    font.pixelSize: theLook.headingSize
                    font.weight: theLook.headingWeight
                }

                Row {
                    spacing: theLook.spaceApart

                    Repeater {
                        model: resting.handed.stand

                        Column {
                            id: stands

                            required property var modelData
                            required property int index

                            objectName: "stands"
                            spacing: theLook.spaceNear

                            Text {
                                objectName: "closes"
                                text: stands.modelData
                                textFormat: Text.PlainText
                                color: theLook.quietInk
                                font.family: theLook.labelFamily
                                font.pixelSize: theLook.labelSize
                                font.weight: theLook.labelWeight
                            }

                            Kinds {
                                objectName: "kinds"
                                look: theLook
                                handed: resting.handed
                                rests: stands.index > 0
                                proposed: stands.index > 1
                            }
                        }
                    }
                }
            }

            Column {
                objectName: "sample"
                spacing: theLook.spaceClose

                Text {
                    objectName: "heading"
                    text: page.samples.type.heading
                    textFormat: Text.PlainText
                    color: theLook.quietInk
                    font.family: theLook.headingFamily
                    font.pixelSize: theLook.headingSize
                    font.weight: theLook.headingWeight
                }

                Voice {
                    look: theLook
                    name: page.samples.type.aHeadingName
                    specimen: aHeading

                    Text {
                        id: aHeading

                        objectName: "specimen"
                        x: theLook.columnName
                        anchors.verticalCenter: parent.verticalCenter
                        text: page.samples.type.aHeading
                        textFormat: Text.PlainText
                        color: theLook.quietInk
                        font.family: theLook.headingFamily
                        font.pixelSize: theLook.headingSize
                        font.weight: theLook.headingWeight
                    }
                }

                Voice {
                    look: theLook
                    name: page.samples.type.aLabelName
                    specimen: aLabel

                    Text {
                        id: aLabel

                        objectName: "specimen"
                        x: theLook.columnName
                        anchors.verticalCenter: parent.verticalCenter
                        text: page.samples.type.aLabel
                        textFormat: Text.PlainText
                        color: theLook.quietInk
                        font.family: theLook.labelFamily
                        font.pixelSize: theLook.labelSize
                        font.weight: theLook.labelWeight
                    }
                }

                Voice {
                    look: theLook
                    name: page.samples.type.aFigureName
                    specimen: aFigure

                    Text {
                        id: aFigure

                        objectName: "specimen"
                        x: theLook.columnName
                        anchors.verticalCenter: parent.verticalCenter
                        text: page.samples.type.aFigure
                        textFormat: Text.PlainText
                        color: theLook.ink
                        font.family: theLook.figureFamily
                        font.pixelSize: theLook.figureSize
                        font.weight: theLook.figureWeight
                        font.features: theLook.figureFeatures
                    }
                }

                Voice {
                    look: theLook
                    name: page.samples.type.aNoteName
                    specimen: aNote

                    Text {
                        id: aNote

                        objectName: "specimen"
                        x: theLook.columnName
                        anchors.verticalCenter: parent.verticalCenter
                        text: page.samples.type.aNote
                        textFormat: Text.PlainText
                        color: theLook.notedInk
                        font.family: theLook.noteFamily
                        font.pixelSize: theLook.noteSize
                        font.weight: theLook.noteWeight
                    }
                }
            }

            Repeater {
                id: groups

                model: page.samples.rows.groups

                Column {
                    id: group

                    required property var modelData
                    readonly property Repeater rowsMade: lines

                    objectName: "sample"
                    spacing: theLook.spaceClose

                    Text {
                        objectName: "heading"
                        text: group.modelData.heading
                        textFormat: Text.PlainText
                        color: theLook.quietInk
                        font.family: theLook.headingFamily
                        font.pixelSize: theLook.headingSize
                        font.weight: theLook.headingWeight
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
                                font.family: theLook.labelFamily
                                font.pixelSize: theLook.labelSize
                                font.weight: theLook.labelWeight
                            }

                            Text {
                                width: theLook.columnTicker
                                anchors.verticalCenter: parent.verticalCenter
                                text: page.samples.rows.titles.ticker
                                textFormat: Text.PlainText
                                color: theLook.quietInk
                                font.family: theLook.labelFamily
                                font.pixelSize: theLook.labelSize
                                font.weight: theLook.labelWeight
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
                                    picks: true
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
                        //
                        // A row answers a pointer as the list's do, and a
                        // press on it here does nothing.
                        Repeater {
                            id: lines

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
                                            anchors.baseline: sentence.baseline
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
                                            id: sentence

                                            width: theLook.measure
                                            text: note.modelData.sentence
                                            textFormat: Text.PlainText
                                            wrapMode: Text.WordWrap
                                            color: theLook.notedInk
                                            font.family: theLook.noteFamily
                                            font.pixelSize: theLook.noteSize
                                            font.weight: theLook.noteWeight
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
                            anchors.baseline: digits.baseline
                            width: theLook.signWidth
                            text: theLook.signRounded
                            textFormat: Text.PlainText
                            color: theLook.quietInk
                            font.family: theLook.family
                            font.pixelSize: theLook.typeSmall
                        }

                        Text {
                            id: digits

                            width: theLook.measure
                            text: page.samples.rows.digits
                            textFormat: Text.PlainText
                            wrapMode: Text.WordWrap
                            color: theLook.quietInk
                            font.family: theLook.noteFamily
                            font.pixelSize: theLook.noteSize
                            font.weight: theLook.noteWeight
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
                    font.family: theLook.headingFamily
                    font.pixelSize: theLook.headingSize
                    font.weight: theLook.headingWeight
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
                                    font.family: theLook.figureFamily
                                    font.pixelSize: theLook.figureSize
                                    font.weight: theLook.figureWeight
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
                                    font.family: theLook.labelFamily
                                    font.pixelSize: theLook.labelSize
                                    font.weight: theLook.labelWeight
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
                    font.family: theLook.headingFamily
                    font.pixelSize: theLook.headingSize
                    font.weight: theLook.headingWeight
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
                    font.family: theLook.headingFamily
                    font.pixelSize: theLook.headingSize
                    font.weight: theLook.headingWeight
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
        anchors.topMargin: theLook.spaceClose
        anchors.rightMargin: theLook.spaceClose
        anchors.bottomMargin: theLook.spaceClose
        look: theLook
        over: sheet
    }
}
