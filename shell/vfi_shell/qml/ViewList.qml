import QtQuick

// The ranked list: one row for each company in the order handed, those listed
// apart and those screened out beneath, and above them how the list stands.
// Every text of a figure is the one the model was handed. The only lengths
// worked out are where things stand.
Item {
    id: ranked

    required property Look look
    required property var view
    required property string backWords
    // What the keyboard is led through, in the order it is read, for the frame
    // to pass over what is not in sight or answers nothing. The rows are one
    // stop, and none where no company is among them.
    readonly property list<Item> stops: {
        const all = [back, again, field.keys];
        for (const head of heads.children) {
            if (head.keys)
                all.push(head.keys);
        }
        if (list.currentIndex >= 0)
            all.push(rowKeys);
        return all;
    }
    readonly property Item rows: rowKeys

    // Whether a key was held down still as the keyboard went astray. Such a
    // key does not press what the keyboard comes to.
    property bool keyHeld: false

    // A row was picked, and the model has handed it on.
    signal picked()
    // The keyboard was led to the rows and no company is among them, so that
    // the frame has to lead it elsewhere.
    signal strayed()
    // No more rows are on their way.
    signal settled()

    onSettled: {
        if (rowKeys.activeFocus && list.currentIndex < 0) {
            keyHeld = rowKeys.keyHeld;
            strayed();
        }
        rowKeys.sought();
    }

    // Where the places end, past the room for the mark of the row picked.
    readonly property real placeRight: look.markWidth + look.listPlace
    // Where a name, a ticker and the first column of figures begin. A list
    // whose companies have no place keeps no room for one.
    readonly property real nameLeft: view.placed
        ? placeRight + look.spaceNear : look.markWidth + look.spaceClose
    readonly property real tickerLeft:
        nameLeft + look.listName + look.spaceNear
    readonly property real figuresLeft: tickerLeft + look.listTicker
    readonly property real rowWidth:
        figuresLeft + Math.max(heads.width, look.listWords)

    // The title of a column of figures, or of the places. It ends where the
    // column's figures end, and wraps upward from its rule. Where it can be
    // picked it is a thing to press, and answers the keyboard as one does. That
    // a pointer rests on it is said here and shown by the list, behind the
    // titles: the edge that cuts a title would cut the room round its words.
    component Title: Item {
        id: title

        required property Look look
        required property string says
        property real signRoom: look.signRoom
        property bool picks: false
        // What the keyboard is led to.
        readonly property Item keys: byKeys
        readonly property bool rested: over.hovered && picks
        // Where the words themselves stand, in a text as wide as the column.
        readonly property real wordsRight: words.x + words.width
        readonly property real wordsLeft: wordsRight - words.contentWidth

        signal picked()

        implicitHeight: words.height

        // It takes the keys alone: the pointer has an area of its own.
        Press {
            id: byKeys

            width: 0
            height: 0
            enabled: title.picks
            look: title.look
            onPressed: title.picked()
        }

        Text {
            id: words

            objectName: "title"
            anchors.right: parent.right
            anchors.rightMargin: title.signRoom
            // As wide as the column, less a gap to the title before it, whose
            // own sign room it may stand in.
            width: parent.width - (title.signRoom > 0 ? look.spaceNear : 0)
            text: title.says
            textFormat: Text.PlainText
            wrapMode: Text.WordWrap
            horizontalAlignment: Text.AlignRight
            color: title.picks ? title.look.pressInk : title.look.quietInk
            opacity: area.pressed || byKeys.keyHeld ? title.look.held : 1
            font.family: title.look.labelFamily
            font.pixelSize: title.look.labelSize
            font.weight: title.look.labelWeight
            font.underline: byKeys.activeFocus

            HoverHandler {
                id: over
            }
        }

        MouseArea {
            id: area

            anchors.fill: words
            enabled: title.picks
            cursorShape: Qt.PointingHandCursor
            onClicked: title.picked()
        }
    }

    // A figure, set as every figure is.
    component Figure: Text {
        required property Look look

        objectName: "figure"
        textFormat: Text.PlainText
        color: look.ink
        font.family: look.figureFamily
        font.pixelSize: look.figureSize
        font.weight: look.figureWeight
        font.features: look.figureFeatures
    }

    // A sign after a figure, in the middle of its own room.
    component Sign: Text {
        required property Look look

        objectName: "sign"
        width: look.signWidth
        horizontalAlignment: Text.AlignHCenter
        textFormat: Text.PlainText
        color: look.notedInk
        font.family: look.family
        font.pixelSize: look.typeSmall
    }

    // One cell of a column of figures: the figure, ending where the room for
    // its signs begins, and its signs, each in the first room still free, so
    // that none stands nearer the next column's figure than its own.
    component Cell: Item {
        id: cell

        required property Look look
        required property var handed

        objectName: "cell"

        Figure {
            id: figure

            look: cell.look
            anchors.right: signs.left
            anchors.verticalCenter: parent.verticalCenter
            text: cell.handed.text
        }

        Row {
            id: signs

            anchors.right: parent.right
            anchors.baseline: figure.baseline
            width: cell.look.signRoom
            // A row has no baseline of its own but its top.
            anchors.baselineOffset: -rounded.baselineOffset

            Sign {
                id: rounded

                look: cell.look
                visible: cell.handed.rounded
                text: cell.look.signRounded
                color: cell.look.quietInk
            }

            Sign {
                look: cell.look
                visible: cell.handed.otherSign
                text: cell.look.signOtherSign
            }

            Sign {
                look: cell.look
                visible: cell.handed.otherSize
                text: cell.look.signOtherSize
            }
        }
    }

    // A sentence: why a company is listed apart, the condition it failed, or
    // a note.
    component Sentence: Text {
        required property Look look

        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        font.family: look.noteFamily
        font.pixelSize: look.noteSize
        font.weight: look.noteWeight
    }

    // A line of the view's own words about the list.
    component Remark: Text {
        required property Look look

        visible: text.length > 0
        textFormat: Text.PlainText
        wrapMode: Text.WordWrap
        color: look.quietInk
        font.family: look.family
        font.pixelSize: look.typeBody
    }

    Timer {
        interval: ranked.look.askedEvery
        repeat: true
        running: ranked.view.running
        onTriggered: ranked.view.poll()
    }

    Column {
        id: above

        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.topMargin: ranked.look.spaceApart
        anchors.rightMargin: ranked.look.spaceApart
        spacing: ranked.look.spaceClose

        Text {
            objectName: "name"
            text: ranked.view.name
            textFormat: Text.PlainText
            color: ranked.look.ink
            font.family: ranked.look.headingFamily
            font.pixelSize: ranked.look.headingSize
            font.weight: ranked.look.headingWeight
        }

        Remark {
            objectName: "notice"
            look: ranked.look
            width: parent.width
            text: ranked.view.notice
        }

        // The words and the way back share a line, so that the rows below do
        // not move as one list gives way to another.
        Row {
            height: Math.max(ranked.look.rowHeight, says.height)
            spacing: ranked.look.spaceNear

            Remark {
                id: says

                objectName: "says"
                look: ranked.look
                anchors.verticalCenter: parent.verticalCenter
                width: back.visible ? ranked.look.measure : above.width
                text: ranked.view.says
            }

            Press {
                id: back

                objectName: "back"
                look: ranked.look
                anchors.verticalCenter: parent.verticalCenter
                visible: ranked.view.goesBack
                words: ranked.backWords
                onPressed: ranked.view.goBack()
            }
        }

        Sentence {
            objectName: "engineWords"
            look: ranked.look
            visible: text.length > 0
            width: ranked.look.measure
            text: ranked.view.engineWords
            color: ranked.look.ink
        }

        Press {
            id: again

            objectName: "again"
            look: ranked.look
            visible: ranked.view.failed
            words: ranked.view.againWords
            onPressed: ranked.view.askAgain()
            onVisibleChanged: {
                if (!visible && activeFocus) {
                    const held = keyHeld;
                    rowKeys.forceActiveFocus(Qt.OtherFocusReason);
                    rowKeys.keyHeld = held;
                    ranked.settled();
                }
            }
        }

        Row {
            visible: ranked.view.held
            spacing: ranked.look.spaceNear

            Field {
                id: field

                objectName: "narrow"
                look: ranked.look
                hint: ranked.view.hint
                onTypedChanged: ranked.view.narrow(typed)
            }

            Column {
                anchors.verticalCenter: parent.verticalCenter

                Remark {
                    objectName: "picked"
                    look: ranked.look
                    text: ranked.view.pickedSays
                }

                Remark {
                    objectName: "narrowed"
                    look: ranked.look
                    text: ranked.view.narrowedSays
                }
            }
        }
    }

    // Everything of the list itself, which grows quieter while another is
    // made.
    Item {
        id: whole

        objectName: "whole"
        anchors.top: above.bottom
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.topMargin: ranked.look.spaceNear
        visible: ranked.view.held
        opacity: ranked.view.running ? ranked.look.quieter : 1

        Behavior on opacity {
            NumberAnimation {
                duration: ranked.look.changeOfView
                easing.type: ranked.look.easing
            }
        }

        // The background of the title a pointer rests on: round its words, as
        // far as they are in sight, with one room on every side. Under them
        // that room ends at the rule.
        Press {
            id: behind

            readonly property Item title: {
                for (const head of heads.children) {
                    if (head.rested)
                        return head;
                }
                return null;
            }
            readonly property real before:
                heads.x + (title?.x ?? 0) - list.contentX
            readonly property real begins:
                Math.max(0, before + (title?.wordsLeft ?? 0))
            readonly property real ends:
                Math.min(titles.width, before + (title?.wordsRight ?? 0))

            x: begins - look.spaceClose
            y: heads.y + (title?.y ?? 0) - look.spaceClose
            width: ends - begins + look.spaceNear
            height: (title?.height ?? 0) + look.spaceNear
            enabled: false
            look: ranked.look
            rested: title !== null && begins < ends
        }

        // The titles, which stay in sight as the rows are scrolled and go
        // sideways with them.
        Item {
            id: titles

            objectName: "titles"
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: track.left
            height: Math.max(heads.height, placeTitle.height)
                + ranked.look.spaceClose
            clip: true

            Item {
                x: -list.contentX
                width: ranked.rowWidth
                height: parent.height

                Title {
                    id: placeTitle

                    look: ranked.look
                    anchors.bottom: rule.top
                    anchors.bottomMargin: ranked.look.spaceClose
                    visible: ranked.view.placed
                    width: ranked.placeRight
                    signRoom: 0
                    says: ranked.view.titles.place
                }

                Text {
                    objectName: "nameTitle"
                    anchors.bottom: placeTitle.bottom
                    x: ranked.nameLeft
                    text: ranked.view.titles.name
                    textFormat: Text.PlainText
                    color: ranked.look.quietInk
                    font.family: ranked.look.labelFamily
                    font.pixelSize: ranked.look.labelSize
                    font.weight: ranked.look.labelWeight
                }

                Text {
                    objectName: "tickerTitle"
                    anchors.bottom: placeTitle.bottom
                    x: ranked.tickerLeft
                    text: ranked.view.titles.ticker
                    textFormat: Text.PlainText
                    color: ranked.look.quietInk
                    font.family: ranked.look.labelFamily
                    font.pixelSize: ranked.look.labelSize
                    font.weight: ranked.look.labelWeight
                }

                Row {
                    id: heads

                    anchors.bottom: placeTitle.bottom
                    x: ranked.figuresLeft

                    Repeater {
                        id: columns

                        model: ranked.view.columns

                        Title {
                            required property var modelData
                            readonly property bool keyed: keys.activeFocus

                            look: ranked.look
                            anchors.bottom: parent.bottom
                            width: Math.max(
                                look.listFigure,
                                widest.implicitWidth + look.signRoom
                                + look.spaceClose)
                            says: modelData.title
                            picks: ranked.view.picksTitles
                                && modelData.metric.length > 0
                            onPicked: ranked.view.rankBy(modelData.metric)
                            onKeyedChanged: {
                                const left = heads.x + x;
                                if (keyed)
                                    list.contentX = Math.min(left, Math.max(
                                        list.contentX,
                                        left + width - list.width));
                            }

                            // Every form of the column, one to a line and out
                            // of sight: it is as wide as the widest of them.
                            Figure {
                                id: widest

                                objectName: "widest"
                                look: ranked.look
                                visible: false
                                text: parent.modelData.forms
                            }
                        }
                    }
                }

                Rectangle {
                    id: rule

                    anchors.bottom: parent.bottom
                    width: parent.width
                    height: ranked.look.rule
                    color: ranked.look.ruleInk
                }
            }
        }

        // The rows' one stop: it takes the keys for the row the keyboard is
        // on, which is the list's current one.
        Press {
            id: rowKeys

            // On to the next company's row, or back to the one before.
            property int step: 1
            signal moved()
            // A row was led to by its place alone: a heading gives way to the
            // next company by the step, or to the one before where none is.
            signal landed()
            // On by what is in sight, or back by it.
            signal paged()
            // The row is brought into sight, its company's name with it.
            signal sought()

            objectName: "rowKeys"
            width: 0
            height: 0
            look: ranked.look
            onPressed: {
                sought();
                list.currentItem?.opened();
            }
            onActiveFocusChanged: {
                // Rows led away by a pointer leave their own behind.
                if (activeFocus
                        && (list.currentIndex + 1 <= list.first
                            || list.currentIndex >= list.last)) {
                    list.currentIndex = Math.min(
                        list.count, Math.ceil(list.first)) - 1;
                    step = 1;
                    moved();
                    if (list.currentIndex < 0 || list.currentItem.heads) {
                        step = -1;
                        moved();
                    }
                }
                sought();
            }
            Keys.onUpPressed: {
                const from = list.currentIndex;
                step = -1;
                moved();
                // A heading may stand above the first company of all.
                if (list.currentIndex === from)
                    list.positionViewAtBeginning();
                sought();
            }
            Keys.onDownPressed: {
                step = 1;
                moved();
                sought();
            }
            onMoved: {
                const from = list.currentIndex;
                for (let at = from + step; at >= 0 && at < list.count;
                        at += step) {
                    list.currentIndex = at;
                    if (!list.currentItem.heads)
                        return;
                }
                list.currentIndex = from;
            }
            onLanded: {
                if (list.currentItem.heads)
                    moved();
                if (list.currentItem.heads) {
                    step = -step;
                    moved();
                }
            }
            // The last row wholly in sight comes to the top, or the first to
            // the foot, and the keyboard goes to the first wholly in sight
            // then. Where that is the row it is on, as with one higher than
            // what is in sight, it goes one on. The rows are asked for afresh:
            // where the list stands is not told anew as other rows come.
            onPaged: {
                const from = list.currentIndex;
                const by = step;
                const edge = list.contentY;
                const foot = edge + list.height;
                const top = list.indexAt(0, edge);
                if (by > 0) {
                    // None is at the foot where the rows end above it.
                    const at = list.indexAt(0, foot);
                    const whole = (at < 0 ? list.count : at) - 1;
                    list.currentIndex = Math.max(top, whole);
                    list.positionViewAtIndex(
                        list.currentIndex, ListView.Beginning);
                } else {
                    const row = list.itemAtIndex(top);
                    const whole = row.y < edge && row.y + row.height < foot
                        ? top + 1 : top;
                    list.positionViewAtIndex(whole, ListView.End);
                    const at = list.indexAt(0, list.contentY);
                    list.currentIndex = Math.min(
                        whole, list.itemAtIndex(at).y < list.contentY
                            ? at + 1 : at);
                }
                landed();
                if (list.currentIndex === from) {
                    step = by;
                    moved();
                }
                sought();
            }
            onSought: {
                if (!activeFocus || list.currentIndex < 0)
                    return;
                list.positionViewAtIndex(list.currentIndex, ListView.Contain);
                list.contentX = Math.min(ranked.nameLeft, Math.max(
                    list.contentX,
                    ranked.nameLeft + ranked.look.listName - list.width));
            }
        }

        // The system's own keys for the ends of a document and for a page. Qt
        // tells of a key that is both the system's and named here as ambiguous.
        Shortcut {
            objectName: "toFirst"
            enabled: rowKeys.activeFocus
            sequences: [StandardKey.MoveToStartOfDocument, "Home"]
            onActivated: {
                list.positionViewAtBeginning();
                list.currentIndex = 0;
                rowKeys.step = 1;
                rowKeys.landed();
                rowKeys.sought();
            }
            onActivatedAmbiguously: activated()
        }

        Shortcut {
            objectName: "toLast"
            enabled: rowKeys.activeFocus
            sequences: [StandardKey.MoveToEndOfDocument, "End"]
            onActivated: {
                list.positionViewAtEnd();
                list.currentIndex = list.count - 1;
                rowKeys.step = -1;
                rowKeys.landed();
                rowKeys.sought();
            }
            onActivatedAmbiguously: activated()
        }

        Shortcut {
            objectName: "pageDown"
            enabled: rowKeys.activeFocus
            sequences: [StandardKey.MoveToNextPage]
            onActivated: {
                rowKeys.step = 1;
                rowKeys.paged();
            }
        }

        Shortcut {
            objectName: "pageUp"
            enabled: rowKeys.activeFocus
            sequences: [StandardKey.MoveToPreviousPage]
            onActivated: {
                rowKeys.step = -1;
                rowKeys.paged();
            }
        }

        ListView {
            id: list

            // The row at the top edge and the row at the foot, each with how
            // much of it has gone by. Where the rows end above the foot, the
            // foot stands at their count.
            readonly property real first: {
                const at = indexAt(0, contentY);
                const row = at < 0 ? null : itemAtIndex(at);
                return row ? at + (contentY - row.y) / row.height : 0;
            }
            readonly property real last: {
                const foot = contentY + height;
                const at = indexAt(0, foot);
                const row = at < 0 ? null : itemAtIndex(at);
                return row ? at + (foot - row.y) / row.height : count;
            }

            // The company's row a pointer rests on. It is found once for the
            // list, so that no two rows show the sign, and from where the list
            // stands, so that it is the right one as the list moves under a
            // pointer that is still.
            readonly property Item rested: {
                // Of the window's place: the handler's own moves with the rows.
                const on = mapFromItem(null, over.point.scenePosition);
                const at = over.hovered
                    ? indexAt(on.x + contentX, on.y + contentY) : -1;
                const row = at < 0 ? null : itemAtIndex(at);
                return row && !row.heads ? row : null;
            }

            objectName: "rows"
            anchors.top: titles.bottom
            anchors.bottom: foot.top
            anchors.left: parent.left
            anchors.right: track.left
            // Clear of the background under a pointer on the track.
            anchors.rightMargin: ranked.look.trackAround
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            flickableDirection: Flickable.AutoFlickIfNeeded
            contentWidth: ranked.rowWidth
            model: ranked.view.rows
            // No row is made ahead of sight: where a shorter list comes while
            // one is, Qt lets go of a row past the list's end, and warns.
            cacheBuffer: 0
            // The list moves where the keys lead it, and by no motion of Qt's.
            highlightFollowsCurrentItem: false
            keyNavigationEnabled: false

            onHeightChanged: rowKeys.sought()
            // Told of whenever the rows are others, be they as many or not. A
            // list lands with its rows taken away, then its titles made anew,
            // then its own rows, so what the keyboard is on hands it over at
            // the first.
            onCountChanged: {
                for (const stop of ranked.stops) {
                    if (stop.activeFocus && stop !== field.keys
                            && stop !== rowKeys) {
                        const held = stop.keyHeld;
                        rowKeys.forceActiveFocus(Qt.OtherFocusReason);
                        rowKeys.keyHeld = held;
                    }
                }
                currentIndex = -1;
                rowKeys.step = 1;
                rowKeys.moved();
                Qt.callLater(ranked.settled);
            }

            HoverHandler {
                id: over
            }

            // Behind the rows, and moved with them: a list gives what is
            // declared in it no place among its rows. It is as wide as what is
            // in sight of a row, so that its corners are, and ends above the
            // rule under the row.
            Press {
                parent: list.contentItem
                z: -1
                x: list.contentX
                y: list.rested?.y ?? 0
                width: Math.min(ranked.rowWidth, list.width)
                height: list.rested
                    ? list.rested.height - ranked.look.rule : 0
                enabled: false
                look: ranked.look
                rested: list.rested !== null
            }

            delegate: Item {
                id: row

                required property var line

                readonly property bool heads: line.heading.length > 0
                readonly property bool explained: line.because.length > 0

                signal opened()

                onOpened: {
                    ranked.view.pick(
                        line.cik, line.nameHeld ? line.name : "");
                    ranked.picked();
                }

                objectName: "row"
                width: ranked.rowWidth
                height: all.height

                MouseArea {
                    objectName: "pick"
                    anchors.fill: parent
                    enabled: !row.heads
                    cursorShape: row.heads
                        ? Qt.ArrowCursor : Qt.PointingHandCursor
                    onClicked: row.opened()
                }

                Column {
                    id: all

                    width: parent.width

                    // The heading of the companies beneath it.
                    Column {
                        visible: row.heads
                        x: ranked.nameLeft
                        topPadding: ranked.look.spaceApart
                        bottomPadding: ranked.look.spaceNear
                        spacing: ranked.look.spaceClose

                        Text {
                            objectName: "heading"
                            text: row.line.heading
                            textFormat: Text.PlainText
                            color: ranked.look.quietInk
                            font.family: ranked.look.headingFamily
                            font.pixelSize: ranked.look.headingSize
                            font.weight: ranked.look.headingWeight
                        }

                        Remark {
                            objectName: "headingSays"
                            look: ranked.look
                            text: row.line.says
                        }
                    }

                    Item {
                        id: cells

                        objectName: "cells"
                        visible: !row.heads
                        width: parent.width
                        height: Math.max(
                            ranked.look.rowHeight,
                            name.height + ranked.look.spaceNear,
                            row.explained
                                ? reasons.y + reasons.height
                                  + ranked.look.spaceNear
                                : 0)

                        // The mark of the company picked.
                        Rectangle {
                            objectName: "mark"
                            anchors.verticalCenter: name.verticalCenter
                            visible: row.line.cik === ranked.view.pickedCik
                            width: ranked.look.markWidth
                            height: name.height
                            radius: ranked.look.roundness
                            color: ranked.look.chosenInk
                        }

                        Figure {
                            objectName: "place"
                            look: ranked.look
                            anchors.right: parent.left
                            anchors.rightMargin: -ranked.placeRight
                            anchors.verticalCenter: parent.verticalCenter
                            visible: text.length > 0
                            text: row.line.place
                        }

                        // On the line of the first sentence where the row has
                        // one, and in the middle of the row where it has none.
                        Text {
                            id: name

                            objectName: "company"
                            anchors.baseline:
                                row.explained ? because.baseline : undefined
                            anchors.verticalCenter: row.explained
                                ? undefined : parent.verticalCenter
                            x: ranked.nameLeft
                            width: ranked.look.listName
                            text: row.line.name
                            textFormat: Text.PlainText
                            wrapMode: Text.Wrap
                            color: row.line.nameHeld
                                ? ranked.look.ink : ranked.look.absentInk
                            font.family: ranked.look.family
                            font.pixelSize: ranked.look.typeBody
                            font.italic: !row.line.nameHeld
                            font.underline: rowKeys.activeFocus
                                && row.ListView.isCurrentItem
                        }

                        Text {
                            objectName: "ticker"
                            anchors.baseline:
                                row.explained ? because.baseline : undefined
                            anchors.verticalCenter: row.explained
                                ? undefined : parent.verticalCenter
                            x: ranked.tickerLeft
                            width: ranked.look.listTicker
                            text: row.line.ticker
                            textFormat: Text.PlainText
                            wrapMode: Text.WordWrap
                            color: row.line.tickerHeld
                                ? ranked.look.quietInk : ranked.look.absentInk
                            font.family: ranked.look.family
                            font.pixelSize: ranked.look.typeBody
                            font.italic: !row.line.tickerHeld
                        }

                        Row {
                            x: ranked.figuresLeft
                            height: parent.height

                            Repeater {
                                model: row.line.figures

                                Cell {
                                    required property int index
                                    required property var modelData

                                    look: ranked.look
                                    width: columns.count > index
                                        ? columns.itemAt(index).width : 0
                                    height: parent.height
                                    handed: modelData
                                }
                            }
                        }

                        Sentence {
                            id: because

                            objectName: "because"
                            look: ranked.look
                            x: ranked.figuresLeft
                            y: ranked.look.spaceNear
                            width: ranked.look.listWords
                            visible: row.explained
                            text: row.explained ? row.line.because[0] : ""
                            color: row.line.apart
                                ? ranked.look.absentInk : ranked.look.quietInk
                        }

                        Column {
                            id: reasons

                            anchors.top: because.bottom
                            anchors.left: because.left
                            topPadding: count > 0 ? ranked.look.spaceClose : 0
                            spacing: ranked.look.spaceClose

                            readonly property int count: further.count

                            Repeater {
                                id: further

                                model: row.line.because.slice(1)

                                Sentence {
                                    required property string modelData

                                    objectName: "because"
                                    look: ranked.look
                                    width: ranked.look.listWords
                                    text: modelData
                                    color: ranked.look.absentInk
                                }
                            }
                        }
                    }

                    // The notes of the row's figures, close under it.
                    Repeater {
                        model: row.line.notes

                        Row {
                            id: note

                            required property var modelData

                            objectName: "note"
                            leftPadding: ranked.nameLeft
                            bottomPadding: ranked.look.spaceClose

                            Sign {
                                look: ranked.look
                                anchors.baseline: noted.baseline
                                visible: text.length > 0
                                text: note.modelData.otherSign
                                    ? look.signOtherSign
                                    : note.modelData.otherSize
                                    ? look.signOtherSize : ""
                                horizontalAlignment: Text.AlignLeft
                            }

                            Sentence {
                                id: noted

                                look: ranked.look
                                width: ranked.look.measure
                                text: note.modelData.says
                                color: ranked.look.notedInk
                            }
                        }
                    }

                    Rectangle {
                        objectName: "rule"
                        visible: !row.heads
                        width: parent.width
                        height: ranked.look.rule
                        color: ranked.look.ruleInk
                        opacity: ranked.look.faded
                    }
                }
            }
        }

        // What the mark of a rounded form means, said once under the rows.
        Row {
            id: foot

            objectName: "digits"
            anchors.bottom: parent.bottom
            anchors.left: parent.left
            visible: ranked.view.digits.length > 0
            topPadding: ranked.look.spaceClose
            bottomPadding: ranked.look.spaceNear

            Sign {
                look: ranked.look
                anchors.baseline: digits.baseline
                text: look.signRounded
                horizontalAlignment: Text.AlignLeft
                color: look.quietInk
            }

            Sentence {
                id: digits

                look: ranked.look
                width: ranked.look.measure
                text: ranked.view.digits
                color: ranked.look.quietInk
            }
        }

        // Where the view stands in the list, told by its rows and not by
        // their heights: a row of the list is as high as its words, and Qt
        // guesses the height of the rows it has not laid out, so that the
        // shared track would jump as it was led.
        Item {
            id: track

            readonly property real inView: list.last - list.first
            readonly property bool leads: inView > 0 && inView < list.count

            objectName: "track"
            anchors.top: list.top
            anchors.bottom: list.bottom
            anchors.right: parent.right
            anchors.rightMargin: ranked.look.spaceClose
            anchors.bottomMargin: ranked.look.spaceClose
            width: ranked.look.trackWidth

            HoverHandler {
                id: resting
            }

            Press {
                anchors.fill: parent
                anchors.margins: -ranked.look.trackAround
                enabled: false
                look: ranked.look
                rested: resting.hovered && track.leads
            }

            Rectangle {
                objectName: "bed"
                anchors.fill: parent
                visible: track.leads
                radius: ranked.look.roundness
                color: ranked.look.ruleInk
                opacity: ranked.look.faded
            }

            Rectangle {
                id: thumb

                objectName: "thumb"
                visible: track.leads
                width: parent.width
                height: track.leads
                    ? Math.max(ranked.look.rowHeight,
                               track.height * track.inView / list.count)
                    : 0
                y: track.leads
                    ? (track.height - height)
                      * list.first / (list.count - track.inView)
                    : 0
                radius: ranked.look.roundness
                color: ranked.look.ruleInk
            }

            // In sight even where there is nothing to lead: an item that went
            // from sight for one turn of the loop would let go of the press.
            MouseArea {
                readonly property real reached:
                    Math.max(0, Math.min(1, mouseY / height))

                signal led()

                anchors.fill: parent
                onPressed: led()
                onPositionChanged: led()
                onLed: {
                    list.positionViewAtIndex(
                        Math.min(list.count - 1, reached * list.count),
                        ListView.Beginning);
                    if (reached === 1)
                        list.positionViewAtEnd();
                }
            }
        }
    }
}
