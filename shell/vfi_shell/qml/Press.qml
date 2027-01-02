import QtQuick

// A thing to press: words, and a mark beside them where it is the one chosen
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
//
// One that is signed shows the sign a file puts in it and no words. Its words
// stand on its left, or on its right where a file says so, while a pointer rests
// on it or the keyboard is on it. They answer nothing there, so what they lie
// over can still be pressed.
Item {
    id: press

    required property Look look
    property string words
    property bool chosen: false
    property bool signed: false
    property bool wordsOnRight: false
    property bool rested: over.hovered && enabled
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

    // The sign that a pointer rests on a thing: a background with round corners.
    // It is made while it is shown alone, takes no room, and stands behind what
    // it is of. One set in by a margin keeps its corners even with those around
    // it.
    component Answer: Loader {
        id: answer

        required property Look look
        property bool shown: false

        objectName: "answer"
        active: shown

        sourceComponent: Rectangle {
            radius: answer.look.roundness - answer.anchors.margins
            color: answer.look.restedTint
            opacity: answer.look.restedAlpha
        }
    }

    implicitWidth: signed ? look.rowHeight : line.width
    implicitHeight: look.rowHeight
    opacity: area.pressed || keyHeld ? look.held : 1
    // The words lie over a press that is laid out after this one.
    z: signed && line.visible ? 1 : 0

    HoverHandler {
        id: over
    }

    // Past the end of the words by the gap that stands before them.
    Answer {
        anchors.fill: parent
        anchors.rightMargin:
            label.visible && !press.signed ? -press.look.spaceClose : 0
        look: press.look
        shown: press.rested
    }

    // What the words of a signed press lie over does not show through them.
    Loader {
        anchors.fill: line
        active: press.signed && line.visible

        sourceComponent: Rectangle {
            objectName: "underWords"
            color: press.look.ground
        }
    }

    Row {
        id: line

        anchors.verticalCenter: parent.verticalCenter
        anchors.left: press.wordsOnRight ? parent.right : undefined
        anchors.leftMargin: press.look.spaceClose
        anchors.right:
            press.signed && !press.wordsOnRight ? parent.left : undefined
        anchors.rightMargin: press.look.spaceClose
        visible: !press.signed || press.rested || press.activeFocus
        spacing: press.look.spaceClose

        // The room is kept where nothing is chosen, so that the words of
        // several stand at one edge.
        Rectangle {
            width: press.look.markWidth
            height: label.height
            radius: press.look.roundness
            color: press.look.chosenInk
            opacity: press.chosen ? 1 : 0
            visible: !press.wordsOnRight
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
