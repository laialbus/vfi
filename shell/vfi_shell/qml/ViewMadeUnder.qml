import QtQuick

// A stand-in for what the list is made under. It says which view it is, in
// words it is handed by its model, and shows nothing of a figure.
Item {
    id: standIn

    required property Look look
    required property var view

    implicitHeight: says.y + says.height + look.spaceApart

    Text {
        id: name

        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.topMargin: standIn.look.spaceApart
        anchors.rightMargin: standIn.look.spaceApart
        text: standIn.view.name
        textFormat: Text.PlainText
        color: standIn.look.ink
        font.family: standIn.look.family
        font.pixelSize: standIn.look.typeLarge
    }

    Text {
        id: says

        anchors.top: name.bottom
        anchors.left: parent.left
        anchors.topMargin: standIn.look.spaceNear
        width: standIn.look.measure
        text: standIn.view.says
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        color: standIn.look.quietInk
        font.family: standIn.look.family
        font.pixelSize: standIn.look.typeBody
    }
}
