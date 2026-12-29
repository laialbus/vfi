import QtQuick

// The place of one view among several that share it. One is shown at a time,
// and the change from one to another takes the look's one length of time.
Item {
    id: place

    required property Look look
    property bool shown: false

    opacity: shown ? 1 : 0
    visible: opacity > 0

    Behavior on opacity {
        NumberAnimation {
            id: change

            duration: place.look.changeOfView
            easing.type: place.look.easing
        }
    }
}
