import QtQuick

// A figure's account. What each thing is stands to the left, and what is said
// of it to the right, in a column no wider than the look's measure. Everything
// is one text under another, and the whole of it moves up and down together.
// Where it is narrow, what each thing is stands over what is said of it.
//
// The only lengths worked out are where things stand.
Item {
    id: account

    required property Look look
    required property var view
    property bool narrow: false
    // The room that what each thing is takes from the words beside it.
    readonly property real labelsRoom: narrow ? 0 : look.columnName

    // Another figure told is read from its top.
    readonly property var parts: view.parts
    onPartsChanged: sheet.contentY = 0

    component Label: Text {
        required property Look look

        objectName: "label"
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: look.quietInk
        font.family: look.family
        font.pixelSize: look.typeBody
    }

    component Small: Text {
        required property Look look

        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: look.quietInk
        font.family: look.labelFamily
        font.pixelSize: look.labelSize
        font.weight: look.labelWeight
    }

    component Words: Text {
        required property Look look

        objectName: "words"
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        font.family: look.noteFamily
        font.pixelSize: look.noteSize
        font.weight: look.noteWeight
    }

    // One stretch of text, and beneath it each place it quotes from, by the
    // sign that stands after the passage.
    component Passage: Column {
        id: passage

        required property Look look
        required property var handed
        required property string quotedFromWords

        objectName: "passage"

        Small {
            objectName: "over"
            look: passage.look
            visible: text.length > 0
            width: parent.width
            text: passage.handed.label
        }

        Words {
            look: passage.look
            width: parent.width
            text: passage.handed.words
            color: !passage.handed.held ? look.absentInk
                : passage.handed.quiet ? look.quietInk : look.ink
        }

        Small {
            objectName: "quotedFrom"
            look: passage.look
            visible: passage.handed.cited.length > 0
            topPadding: look.spaceClose
            leftPadding: look.spaceNear
            text: passage.quotedFromWords
        }

        Repeater {
            model: passage.handed.cited

            Item {
                id: place

                required property var modelData

                width: passage.width
                height: where.height

                Small {
                    id: sign

                    objectName: "sign"
                    x: passage.look.spaceNear
                    look: passage.look
                    text: place.modelData.sign
                }

                Small {
                    id: where

                    objectName: "where"
                    anchors.left: sign.left
                    anchors.right: parent.right
                    anchors.leftMargin: look.signWidth
                    look: passage.look
                    text: place.modelData.where
                }
            }
        }
    }

    // What a thing is, and what is said of it.
    component Entry: Item {
        id: entry

        required property Look look
        required property var handed
        required property real labelsRoom
        required property real wordsWidth
        required property string quotedFromWords

        objectName: "entry"
        width: parent.width
        height: Math.max(label.height, said.y + said.height)

        Label {
            id: label

            look: entry.look
            width: entry.labelsRoom > 0
                ? entry.labelsRoom - look.spaceApart : entry.wordsWidth
            text: entry.handed.label
        }

        Column {
            id: said

            x: entry.labelsRoom
            y: entry.labelsRoom > 0 || entry.handed.label.length === 0
                ? 0 : label.height
            width: entry.wordsWidth
            spacing: entry.look.spaceClose

            Repeater {
                model: entry.handed.passages

                Passage {
                    required property var modelData

                    width: said.width
                    look: entry.look
                    handed: modelData
                    quotedFromWords: entry.quotedFromWords
                }
            }
        }
    }

    component Entries: Repeater {
        id: entries

        required property Look look
        required property real labelsRoom
        required property real wordsWidth
        required property string quotedFromWords

        Entry {
            required property var modelData

            look: entries.look
            handed: modelData
            labelsRoom: entries.labelsRoom
            wordsWidth: entries.wordsWidth
            quotedFromWords: entries.quotedFromWords
        }
    }

    Flickable {
        id: sheet

        readonly property real wordsWidth: Math.min(
            account.look.measure, width - account.labelsRoom)

        objectName: "sheet"
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: track.left
        anchors.rightMargin: account.look.spaceNear
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        contentHeight: whole.height

        Column {
            id: whole

            width: sheet.width
            topPadding: account.narrow
                ? account.look.spaceClose : account.look.spaceApart
            bottomPadding: account.look.spaceApart
            spacing: account.look.spaceNear + account.look.spaceClose

            Text {
                objectName: "name"
                width: Math.min(account.look.measure, parent.width)
                text: account.view.title
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                color: account.view.titleHeld
                    ? account.look.ink : account.look.absentInk
                font.family: account.look.headingFamily
                font.pixelSize: account.look.headingSize
                font.weight: account.look.headingWeight
            }

            Label {
                objectName: "says"
                look: account.look
                visible: !account.view.told
                width: Math.min(look.measure, parent.width)
                text: account.view.says
            }

            Entries {
                model: account.view.about
                look: account.look
                labelsRoom: account.labelsRoom
                wordsWidth: sheet.wordsWidth
                quotedFromWords: account.view.quotedFromWords
            }

            Loader {
                active: account.view.figure.length > 0
                visible: active
                width: parent.width

                sourceComponent: Item {
                    height: beneath.y + beneath.height

                    Label {
                        id: label

                        y: account.narrow
                            ? 0 : figure.baselineOffset - baselineOffset
                        look: account.look
                        width: account.narrow
                            ? sheet.wordsWidth
                            : account.labelsRoom - look.spaceApart
                        text: account.view.figureLabel
                    }

                    // A field that takes no typing, so that the figure can be
                    // selected and copied. It is as wide as the figure asks,
                    // and where there is less room the figure runs on beneath.
                    TextInput {
                        id: figure

                        objectName: "figure"
                        x: account.labelsRoom
                        y: account.narrow ? label.height : 0
                        width: Math.min(implicitWidth, sheet.width - x)
                        wrapMode: TextInput.WrapAnywhere
                        readOnly: true
                        selectByMouse: true
                        text: account.view.figure
                        color: account.look.ink
                        selectionColor: account.look.quietInk
                        selectedTextColor: account.look.ground
                        font.family: account.look.figureFamily
                        font.pixelSize: account.look.figureSize
                        font.weight: account.look.figureWeight
                        font.features: account.look.figureFeatures
                    }

                    Words {
                        id: beneath

                        objectName: "figureWords"
                        anchors.top: figure.bottom
                        anchors.left: figure.left
                        anchors.topMargin: look.spaceClose
                        look: account.look
                        width: sheet.wordsWidth
                        text: account.view.figureWords
                        color: look.quietInk
                    }
                }
            }

            Entries {
                model: account.view.outcomeRows
                look: account.look
                labelsRoom: account.labelsRoom
                wordsWidth: sheet.wordsWidth
                quotedFromWords: account.view.quotedFromWords
            }

            Entries {
                model: account.view.parts
                look: account.look
                labelsRoom: account.labelsRoom
                wordsWidth: sheet.wordsWidth
                quotedFromWords: account.view.quotedFromWords
            }

            Loader {
                active: account.view.terms.length > 0
                visible: active

                sourceComponent: Text {
                    objectName: "termsHeading"
                    topPadding: account.look.spaceApart
                    text: account.view.termsHeading
                    textFormat: Text.PlainText
                    color: account.look.quietInk
                    font.family: account.look.headingFamily
                    font.pixelSize: account.look.headingSize
                    font.weight: account.look.headingWeight
                }
            }

            Entries {
                model: account.view.terms
                look: account.look
                labelsRoom: account.labelsRoom
                wordsWidth: sheet.wordsWidth
                quotedFromWords: account.view.quotedFromWords
            }
        }
    }

    Track {
        id: track

        objectName: "track"
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.right: parent.right
        anchors.rightMargin: account.look.spaceApart
        anchors.topMargin: whole.topPadding
        anchors.bottomMargin: account.look.spaceApart
        look: account.look
        over: sheet
    }
}
