import QtQuick

// Where a view stands in what it scrolls over, and a way to move through it
// by pressing and dragging: the module the shell may use holds no scroll bar.
// Where everything is in view there is nothing to scroll, so nothing is drawn.
Item {
    id: track

    required property Look look
    required property Flickable over
    property bool rested: resting.hovered && visible

    width: look.trackWidth
    visible: over.visibleArea.heightRatio < 1

    HoverHandler {
        id: resting
    }

    Press.Answer {
        anchors.fill: parent
        anchors.margins: -track.look.trackAround
        look: track.look
        shown: track.rested
    }

    Rectangle {
        objectName: "bed"
        anchors.fill: parent
        radius: track.look.roundness
        color: track.look.ruleInk
        opacity: track.look.faded
    }

    Rectangle {
        id: thumb

        readonly property real travel: track.height - height

        objectName: "thumb"
        width: parent.width
        height: Math.max(
            track.look.rowHeight,
            track.over.visibleArea.heightRatio * track.height)
        y: track.over.visibleArea.heightRatio < 1
            ? travel * track.over.visibleArea.yPosition
              / (1 - track.over.visibleArea.heightRatio)
            : 0
        radius: track.look.roundness
        color: track.look.ruleInk

        // The thumb's middle, found by an anchor, is where a press leads it.
        Item {
            id: middle

            anchors.verticalCenter: parent.verticalCenter
        }
    }

    MouseArea {
        id: area

        readonly property real reached: Math.max(
            0, Math.min(1, (mouseY - middle.y) / thumb.travel))
        readonly property real wanted:
            reached * (track.over.contentHeight - track.over.height)

        anchors.fill: parent
    }

    // While the track is held, what it scrolls over stands where the press
    // leads, and stays there when the press is let go.
    Binding {
        target: track.over
        property: "contentY"
        value: area.wanted
        when: area.pressed
        restoreMode: Binding.RestoreNone
    }
}
