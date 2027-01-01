import QtQuick

// One company's page: its head, the five parts it opens to, and beneath them
// the figures of the part shown. Every text is one the model was handed or its
// own words. The kinds of text are the list's, so that the two views read
// alike.
Item {
    id: page

    required property Look look
    required property var view

    // The engine makes a drawing as fine as the look says.
    Binding {
        target: page.view
        property: "steps"
        value: page.look.trendSteps
    }

    Timer {
        interval: page.look.askedEvery
        repeat: true
        running: page.view.running
        onTriggered: page.view.poll()
    }

    Column {
        id: above

        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.topMargin: page.look.spaceApart
        anchors.rightMargin: page.look.spaceApart
        spacing: page.look.spaceClose

        Text {
            objectName: "name"
            width: parent.width
            text: page.view.title
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            color: page.view.titleHeld ? page.look.ink : page.look.absentInk
            font.family: page.look.headingFamily
            font.pixelSize: page.look.headingSize
            font.weight: page.look.headingWeight
            font.italic: !page.view.titleHeld
        }

        CompanyFigures.Remark {
            objectName: "notice"
            look: page.look
            width: parent.width
            text: page.view.notice
        }

        // What the list and the engine say of the company as a whole. Each
        // stands on one line, and those that do not fit beside the others go
        // under them.
        Flow {
            width: parent.width
            topPadding: page.look.spaceClose
            spacing: page.look.spaceApart
            visible: page.view.picked

            Repeater {
                model: page.view.facts

                Column {
                    id: fact

                    required property var modelData

                    objectName: "fact"

                    Text {
                        objectName: "label"
                        text: fact.modelData.label
                        textFormat: Text.PlainText
                        color: page.look.quietInk
                        font.family: page.look.labelFamily
                        font.pixelSize: page.look.labelSize
                        font.weight: page.look.labelWeight
                    }

                    Text {
                        objectName: "said"
                        visible: !fact.modelData.figure
                        text: fact.modelData.text
                        textFormat: Text.PlainText
                        color: fact.modelData.held
                            ? page.look.ink : page.look.absentInk
                        font.family: page.look.family
                        font.pixelSize: page.look.typeBody
                        font.italic: !fact.modelData.held
                    }

                    Row {
                        visible: fact.modelData.figure

                        CompanyFigures.Figure {
                            id: figure

                            look: page.look
                            text: fact.modelData.text
                        }

                        CompanyFigures.Sign {
                            look: page.look
                            anchors.baseline: figure.baseline
                            visible: fact.modelData.rounded
                            text: look.signRounded
                            color: look.quietInk
                        }
                    }
                }
            }
        }

        Row {
            objectName: "parts"
            visible: page.view.picked
            spacing: page.look.spaceApart

            Repeater {
                model: page.view.parts

                Press {
                    required property string modelData

                    objectName: "part"
                    look: page.look
                    words: modelData
                    chosen: page.view.part === modelData
                    onPressed: page.view.turnTo(modelData)
                }
            }
        }

        // Its line is kept where it has nothing to say, so that the figures
        // stand still as one part gives way to another.
        Item {
            width: parent.width
            height: says.height

            CompanyFigures.Remark {
                id: says

                objectName: "says"
                look: page.look
                width: parent.width
                text: page.view.says
            }
        }

        CompanyFigures.Sentence {
            objectName: "engineWords"
            look: page.look
            visible: text.length > 0
            width: page.look.measure
            text: page.view.engineWords
            color: page.look.ink
        }

        Press {
            objectName: "again"
            look: page.look
            visible: page.view.failed
            words: page.view.againWords
            onPressed: page.view.askAgain()
        }
    }

    CompanyFigures {
        objectName: "figures"
        anchors.top: above.bottom
        anchors.bottom: foot.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.topMargin: page.look.spaceNear
        look: page.look
        view: page.view
        visible: page.view.rows.length > 0
    }

    // What the mark of a rounded form means, said once for the whole page.
    Row {
        id: foot

        objectName: "digits"
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        visible: page.view.digits.length > 0
        topPadding: page.look.spaceClose
        bottomPadding: page.look.spaceNear

        CompanyFigures.Sign {
            look: page.look
            anchors.baseline: digits.baseline
            text: look.signRounded
            horizontalAlignment: Text.AlignLeft
            color: look.quietInk
        }

        CompanyFigures.Sentence {
            id: digits

            look: page.look
            width: page.look.measure
            text: page.view.digits
            color: page.look.quietInk
        }
    }
}
