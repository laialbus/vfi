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

    signal entered(string typed)

    width: look.fieldWidth
    height: look.rowHeight
    clip: true

    HoverHandler {
        id: over
    }

    Press.Answer {
        anchors.fill: parent
        look: field.look
        shown: over.hovered
    }

    Text {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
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

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: field.look.rule
        color: field.look.ruleInk
    }
}
