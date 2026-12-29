import QtQuick

// A trial of scrolling over invented rows, to go when the engine is reached.
// Settles nothing of the look, the columns or the layout of any view.
Item {
    id: trial

    required property Look look
    required property var rows

    readonly property int rowHeight: 34
    readonly property int cellPadding: 12
    readonly property int textSize: 13

    readonly property int placeWidth: 80
    readonly property int nameWidth: 220
    readonly property int scoreWidth: 100
    readonly property int criterionWidth: 170
    readonly property int narrowestStanding: 350
    // The last column takes what the window leaves, so that the table fills
    // it at any width.
    readonly property int standingWidth: Math.max(
        narrowestStanding,
        table.width - placeWidth - nameWidth - scoreWidth - 3 * criterionWidth)
    readonly property var columnWidths: [
        placeWidth, nameWidth, scoreWidth,
        criterionWidth, criterionWidth, criterionWidth,
        standingWidth
    ]

    onColumnWidthsChanged: table.forceLayout()

    Text {
        id: notice

        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.margins: trial.cellPadding
        text: trial.rows.notice
        color: trial.look.quietInk
        font.pixelSize: trial.textSize
        wrapMode: Text.WordWrap
    }

    Item {
        id: titles

        anchors.top: notice.bottom
        anchors.topMargin: trial.cellPadding
        anchors.left: table.left
        anchors.right: table.right
        height: trial.rowHeight
        clip: true

        Row {
            x: -table.contentX

            Repeater {
                model: trial.rows.columnCount()

                Text {
                    required property int index

                    width: trial.columnWidths[index]
                    height: trial.rowHeight
                    leftPadding: trial.cellPadding
                    rightPadding: trial.cellPadding
                    verticalAlignment: Text.AlignVCenter
                    text: trial.rows.headerData(index, Qt.Horizontal)
                    color: trial.look.quietInk
                    font.pixelSize: trial.textSize
                    elide: Text.ElideRight
                }
            }
        }

        Rectangle {
            anchors.bottom: parent.bottom
            width: parent.width
            height: 1
            color: trial.look.ruleInk
        }
    }

    TableView {
        id: table

        objectName: "trialTable"
        anchors.top: titles.bottom
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: track.left
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        model: trial.rows

        delegate: Item {
            id: cell

            required property int column
            required property string display
            required property bool absent

            implicitWidth: trial.columnWidths[column]
            implicitHeight: trial.rowHeight

            Text {
                anchors.fill: parent
                leftPadding: trial.cellPadding
                rightPadding: trial.cellPadding
                verticalAlignment: Text.AlignVCenter
                text: cell.display
                color: cell.absent ? trial.look.absentInk : trial.look.ink
                font.pixelSize: trial.textSize
                font.italic: cell.absent
                elide: Text.ElideRight
            }

            Rectangle {
                anchors.bottom: parent.bottom
                width: parent.width
                height: 1
                color: trial.look.ruleInk
                opacity: trial.look.faded
            }
        }
    }

    // Where the window stands in the list, and a way to move through it by
    // dragging: the one module the shell may use holds no scroll bar.
    Item {
        id: track

        anchors.top: table.top
        anchors.bottom: parent.bottom
        anchors.right: parent.right
        width: 14

        Rectangle {
            anchors.fill: parent
            color: trial.look.ruleInk
            opacity: trial.look.faded
        }

        Rectangle {
            id: thumb

            readonly property real travel: track.height - height

            width: parent.width
            height: Math.max(
                trial.rowHeight, table.visibleArea.heightRatio * track.height)
            y: table.visibleArea.heightRatio < 1
                ? travel * table.visibleArea.yPosition
                  / (1 - table.visibleArea.heightRatio)
                : 0
            color: trial.look.ruleInk
        }

        MouseArea {
            readonly property real reached: Math.max(
                0, Math.min(1, (mouseY - thumb.height / 2) / thumb.travel))
            readonly property real wanted:
                reached * (table.contentHeight - table.height)

            anchors.fill: parent
            enabled: table.contentHeight > table.height
            onPressed: table.contentY = wanted
            onPositionChanged: table.contentY = wanted
        }
    }
}
