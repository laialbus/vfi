import QtQuick

// A field a person types in. What is typed is handed on as typed: the field
// checks none of it, and the engine refuses in words what it cannot take.
Item {
    id: field

    required property Look look
    property string hint
    // Whether dots stand where each character typed would.
    property bool hidesTyped: false
    property alias typed: input.text
    // What the keyboard is led to.
    readonly property Item keys: input
    property bool rested: over.hovered

    signal entered(string typed)

    width: look.fieldWidth
    height: look.rowHeight

    HoverHandler {
        id: over
    }

    Rectangle {
        objectName: "outline"
        anchors.fill: parent
        radius: field.look.roundness
        color: field.look.ground
        border.width: field.look.rule
        border.color: field.look.ruleInk
    }

    Press.Answer {
        anchors.fill: parent
        anchors.margins: field.look.rule
        look: field.look
        shown: field.rested
    }

    // A text longer than the field is cut inside the outline. The room at each
    // end is the text's own, so that a press on it reaches the text.
    Item {
        anchors.fill: parent
        anchors.margins: field.look.rule
        clip: true

        Text {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            leftPadding: field.look.spaceClose
            rightPadding: field.look.spaceClose
            visible: input.length === 0
            text: field.hint
            textFormat: Text.PlainText
            color: field.look.quietInk
            font.family: field.look.family
            font.pixelSize: field.look.typeBody
            font.underline: input.activeFocus
        }

        TextInput {
            id: input

            objectName: "typed"
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            leftPadding: field.look.spaceClose
            rightPadding: field.look.spaceClose
            color: field.look.ink
            selectionColor: field.look.quietInk
            selectedTextColor: field.look.ground
            font.family: field.look.family
            font.pixelSize: field.look.typeBody
            font.underline: activeFocus
            echoMode: field.hidesTyped ? TextInput.Password : TextInput.Normal
            // A dot stands at once: Qt would else show a character typed for
            // as long as the platform's theme says, before its dot.
            passwordMaskDelay: 0
            onAccepted: field.entered(text)
        }
    }
}
