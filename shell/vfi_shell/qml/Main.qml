import QtQuick

// Settles nothing of the look: no view is designed yet.
Rectangle {
    width: 960
    height: 600
    color: "#f2f0eb"

    Column {
        anchors.centerIn: parent
        spacing: 12

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: "VFI"
            color: "#33322e"
            font.pixelSize: 28
        }

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: "Nothing is shown here yet."
            color: "#77756e"
            font.pixelSize: 14
        }
    }
}
