import QtQuick

// A thing to press: words, and a rule beside them where it is the one chosen
// among several. The module the shell may use holds no button.
Item {
    id: press

    required property Look look
    property string words
    property bool chosen: false

    signal pressed()

    implicitWidth: line.width
    implicitHeight: look.rowHeight
    opacity: area.pressed ? look.held : 1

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
        }
    }

    MouseArea {
        id: area

        anchors.fill: parent
        cursorShape: Qt.PointingHandCursor
        onClicked: press.pressed()
    }
}
