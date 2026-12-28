import QtQuick

// Settles nothing of the look: no view is designed yet.
Rectangle {
    id: root

    required property var trialRows

    width: 1280
    height: 760
    color: "#f2f0eb"

    TrialList {
        anchors.fill: parent
        rows: root.trialRows
    }
}
