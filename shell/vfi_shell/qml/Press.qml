import QtQuick

// A thing to press: words, and a rule beside them where it is the one chosen
// among several. The module the shell may use holds no button.
//
// Where the keyboard is on it, its words are underlined, and the space bar or
// either return key presses it. It is on no path of the keyboard's by itself:
// a file that wants it on one says so with activeFocusOnTab.
Item {
    id: press

    required property Look look
    property string words
    property bool chosen: false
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

    implicitWidth: line.width
    implicitHeight: look.rowHeight
    opacity: area.pressed || keyHeld ? look.held : 1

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
