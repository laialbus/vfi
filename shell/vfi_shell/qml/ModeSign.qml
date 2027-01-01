import QtQuick

// The sign of a mode: a sun or a moon, drawn in the colour of a thing to
// press. It answers nothing by itself: the press it stands in does.
//
// No part of it lies over another, and none is there to hide another. So
// whatever is behind it shows round it and inside the moon's horns, and it
// fades evenly in a press that is held, where each part fades by itself.
Item {
    id: sign

    required property Look look
    required property bool sun

    implicitWidth: look.signSize
    implicitHeight: look.signSize

    Item {
        anchors.fill: parent
        visible: sign.sun

        Rectangle {
            anchors.centerIn: parent
            width: sign.look.sunDisc
            height: width
            radius: sign.look.roundness
            color: sign.look.pressInk
            antialiasing: true
        }

        Repeater {
            model: sign.look.sunRays

            Item {
                required property int index

                anchors.fill: parent
                rotation: index * sign.look.sunTurn

                Rectangle {
                    anchors.top: parent.top
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: sign.look.sunRayWidth
                    height: sign.look.sunRayLength
                    radius: sign.look.roundness
                    color: sign.look.pressInk
                    antialiasing: true
                }
            }
        }
    }

    // A disc less a second disc that stands to one side of its middle. It is
    // laid down in lines one pixel of the screen thick, each as long as the
    // first disc is there, less what the second takes of it, which leaves a
    // piece at either end.
    //
    // With no graphics card Qt softens the ends of a line that is turned and of
    // no other, and gives it a whole length. So the whole is turned a quarter,
    // and is laid down large and made small.
    Item {
        id: moon

        readonly property real reach: width * sign.look.middle
        readonly property real hollowReach:
            sign.look.moonHollow * sign.look.moonLarger * sign.look.middle
        readonly property real aside:
            sign.look.moonAside * sign.look.moonLarger

        anchors.centerIn: parent
        width: sign.look.moonDisc * sign.look.moonLarger
        height: width
        rotation: sign.look.moonTurn
        scale: 1 / sign.look.moonLarger
        visible: !sign.sun

        Repeater {
            model: Math.round(sign.look.moonDisc * Screen.devicePixelRatio)

            Item {
                id: line

                required property int index

                // From the middle of each disc to the middle of the line.
                readonly property real off:
                    (index + sign.look.middle) * height - moon.reach
                readonly property real hollowOff: off + moon.aside
                readonly property real half: Math.sqrt(
                    Math.max(0, moon.reach * moon.reach - off * off))
                readonly property real hollowHalf: Math.sqrt(Math.max(
                    0, moon.hollowReach * moon.hollowReach
                        - hollowOff * hollowOff))
                readonly property real from: moon.reach - half
                readonly property real to: moon.reach + half
                readonly property real hollowMiddle: moon.reach - moon.aside
                // Where the second disc does not come, one piece is the whole.
                readonly property real hollowFrom:
                    hollowHalf > 0 ? hollowMiddle - hollowHalf : to
                readonly property real hollowTo:
                    hollowHalf > 0 ? hollowMiddle + hollowHalf : to

                y: index * height
                width: parent.width
                height: sign.look.moonLarger / Screen.devicePixelRatio

                Rectangle {
                    x: line.from
                    width: Math.max(
                        0, Math.min(line.to, line.hollowFrom) - x)
                    height: parent.height
                    color: sign.look.pressInk
                    antialiasing: true
                }

                Rectangle {
                    x: Math.max(line.from, line.hollowTo)
                    width: Math.max(0, line.to - x)
                    height: parent.height
                    color: sign.look.pressInk
                    antialiasing: true
                }
            }
        }
    }
}
