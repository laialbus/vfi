import QtQuick

// A thing to press: words, and a rule beside them where it is the one chosen
// among several. The module the shell may use holds no button.
//
// It answers a pointer resting on it with the sign kept here, which each other
// thing that answers one shows too. A field and a track take the sign alone. A
// view takes a press with no words, not enabled, and says when it is rested on:
// where a file takes a kind from inside another and a third does not load, Qt
// ends the process before the error is said.
//
// Where the keyboard is on it, its words are underlined, and the space bar or
// either return key presses it. It is on no path of the keyboard's by itself:
// a file that wants it on one says so with activeFocusOnTab.
Item {
    id: press

    required property Look look
    property string words
    property bool chosen: false
    property bool rested: over.hovered && enabled
    // Whether the sign's edges stand on either side and not above and below.
    property bool upright: false
    // A key held down repeats, and only its first press counts.
    property bool keyHeld: false

    signal pressed()
    signal byKey()

    onActiveFocusChanged: keyHeld = false
    onByKey: {
        if (!keyHeld) {
            keyHeld = true;
            pressed();
        }
    }
    Keys.onSpacePressed: byKey()
    Keys.onReturnPressed: byKey()
    Keys.onEnterPressed: byKey()
    Keys.onReleased: keyHeld = false

    // The sign that a pointer rests on a thing: a wash with an edge above and
    // below it, or on either side where the thing stands upright. It is made
    // while it is shown alone, takes no room, and stands behind what it is of.
    component Answer: Loader {
        id: answer

        required property Look look
        property bool shown: false
        property bool upright: false

        objectName: "answer"
        active: shown

        sourceComponent: Item {
            Rectangle {
                objectName: "wash"
                anchors.fill: parent
                color: answer.look.pressInk
                opacity: answer.look.restedWash
            }

            Rectangle {
                objectName: "edge"
                width: answer.upright ? answer.look.restedEdge : parent.width
                height: answer.upright ? parent.height : answer.look.restedEdge
                color: answer.look.pressInk
            }

            Rectangle {
                objectName: "edge"
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                width: answer.upright ? answer.look.restedEdge : parent.width
                height: answer.upright ? parent.height : answer.look.restedEdge
                color: answer.look.pressInk
            }
        }
    }

    implicitWidth: line.width
    implicitHeight: look.rowHeight
    opacity: area.pressed || keyHeld ? look.held : 1

    HoverHandler {
        id: over
    }

    // Past the end of the words by the gap that stands before them.
    Answer {
        anchors.fill: parent
        anchors.rightMargin: label.visible ? -press.look.spaceClose : 0
        look: press.look
        shown: press.rested
        upright: press.upright
    }

    Row {
        id: line

        anchors.verticalCenter: parent.verticalCenter
        spacing: press.look.spaceClose

        // The room is kept where nothing is chosen, so that the words of
        // several stand at one edge.
        Rectangle {
            width: press.look.rule
            height: label.height
            color: press.look.chosenInk
            opacity: press.chosen ? 1 : 0
        }

        Text {
            id: label

            visible: press.words.length > 0
            text: press.words
            textFormat: Text.PlainText
            color: press.look.pressInk
            font.family: press.look.family
            font.pixelSize: press.look.typeBody
            font.underline: press.activeFocus
        }
    }

    MouseArea {
        id: area

        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: press.pressed()
    }
}
