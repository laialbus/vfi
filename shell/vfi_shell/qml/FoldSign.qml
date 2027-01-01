import QtQuick

// The sign of the list of views: a window whose left side is filled, where the
// list stands, drawn in the colour of a thing to press. It is the same whether
// the list is in sight or folded away. It answers nothing by itself: the press
// it stands in does.
//
// No part of it lies over another, and none is there to hide another, so the
// page or the background of a pointer shows inside it, and it fades evenly in
// a press that is held.
Item {
    id: sign

    required property Look look

    implicitWidth: look.signSize
    implicitHeight: look.signSize

    // One side of the window with its two round corners. Qt draws no outline
    // without a filling, so a corner is laid down in lines one pixel of the
    // screen thick, the first at the window's edge. They are turned, and laid
    // down large and made small, for the reason the moon's are.
    component End: Item {
        id: end

        required property Look look
        property bool filled: false

        readonly property real hollow: look.foldSignCorner - look.foldSignLine

        width: look.foldSignHeight * look.moonLarger
        height: look.foldSignCorner * look.moonLarger
        scale: 1 / look.moonLarger

        Repeater {
            model: Math.round(
                end.look.foldSignCorner * Screen.devicePixelRatio)

            Item {
                id: line

                required property int index

                // From the middle of each corner to the middle of the line.
                readonly property real off: end.look.foldSignCorner
                    - (index + end.look.middle) / Screen.devicePixelRatio
                readonly property bool whole: end.filled || off > end.hollow
                readonly property real from: end.look.moonLarger
                    * (end.look.foldSignCorner
                       - Math.sqrt(end.look.foldSignCorner
                                   * end.look.foldSignCorner - off * off))
                readonly property real to: whole
                    ? width - from
                    : end.look.moonLarger
                      * (end.look.foldSignCorner
                         - Math.sqrt(end.hollow * end.hollow - off * off))

                y: index * height
                width: parent.width
                height: end.look.moonLarger / Screen.devicePixelRatio

                Rectangle {
                    x: line.from
                    width: line.to - line.from
                    height: parent.height
                    color: end.look.pressInk
                    antialiasing: true
                }

                Rectangle {
                    x: line.width - line.to
                    width: line.to - line.from
                    height: parent.height
                    color: end.look.pressInk
                    antialiasing: true
                    visible: !line.whole
                }
            }
        }
    }

    Item {
        id: outline

        anchors.centerIn: parent
        width: sign.look.foldSignWidth
        height: sign.look.foldSignHeight

        End {
            anchors.verticalCenter: parent.verticalCenter
            anchors.horizontalCenter: parent.left
            anchors.horizontalCenterOffset:
                sign.look.foldSignCorner * sign.look.middle
            look: sign.look
            filled: true
            rotation: -sign.look.moonTurn
        }

        Rectangle {
            x: sign.look.foldSignCorner
            width: sign.look.foldSignStrip - x
            height: parent.height
            color: sign.look.pressInk
        }

        Rectangle {
            id: above

            x: sign.look.foldSignStrip
            width: parent.width - sign.look.foldSignCorner - x
            height: sign.look.foldSignLine
            color: sign.look.pressInk
        }

        Rectangle {
            anchors.bottom: parent.bottom
            x: above.x
            width: above.width
            height: above.height
            color: sign.look.pressInk
        }

        End {
            anchors.verticalCenter: parent.verticalCenter
            anchors.horizontalCenter: parent.right
            anchors.horizontalCenterOffset:
                -sign.look.foldSignCorner * sign.look.middle
            look: sign.look
            rotation: sign.look.moonTurn
        }
    }
}
