import QtQuick

// The figures of one part of a company's page: a row for each figure, or for
// each line of a statement, and a column for each year, in the orders handed.
// Where a row is handed a heading, it stands above the row. Where it is handed
// a drawing, each year's column stands over the year's figure. The names of the
// figures stay in sight as the years move sideways, and the dates of the years
// as the rows move up. It opens on the last year handed.
//
// A year that the edge of the room would cut is drawn smaller instead, within
// what is left of its place, and fades as it goes, so that no figure is ever
// read with its first digits cut away. The columns of a drawing grow narrower
// and no shorter.
//
// A year's figure of a row, or the words of its absence, can be picked with a
// pointer while the year is whole in sight. The one explained stays in sight as
// the room changes, until a person moves the table, and once its account is put
// away the table stands where it stood.
//
// The only lengths worked out are where things stand. No text of a figure is
// read. A column of a drawing is as tall as the steps handed, on the side of
// the zero line handed.
//
// The keyboard is led to it as to one thing, and is then on one of its rows,
// whose name is underlined.
Item {
    id: figures

    required property Look look
    required property var view
    // Whether what a figure is picked for can be shown.
    property bool explains: false

    readonly property var years: view.years
    readonly property string part: view.part
    // The room the years move in, beside the names.
    readonly property real room: table.width - look.companyMeasure
    // The years in sight share the room out evenly, each at least as wide as
    // the look's column.
    readonly property real yearWidth: Math.max(
        look.companyYear,
        Math.floor(room / Math.max(1, Math.floor(room / look.companyYear))))
    // The one line that a row's name, its figures and the first line of its
    // sentences stand on.
    readonly property real line: first.y + first.baselineOffset
    // Whether the last year is held in sight, which it is until the years are
    // moved.
    property bool atLast: true
    // What the keyboard is led to.
    readonly property Item keys: byKeys
    // The least room that shows the year held whole beside the names.
    readonly property real least:
        look.companyMeasure
        + (columns.count > held.year && held.year >= 0
            ? columns.itemAt(held.year)?.asks ?? 0 : look.companyYear)
        + look.trackAround + look.trackWidth + look.spaceClose

    // Where the table stands, by what is in sight and not by a length, since
    // the years and the rows take other lengths in another room.
    component Standing: QtObject {
        property bool atLast: false
        // A year by its place, none where below zero, and how far past the
        // edge of the room it ends.
        property int year: -1
        property real past: 0
        // A row by its place, and how far down from the top in sight it begins.
        property int row: -1
        property real down: 0
    }

    // Where the table is held, until a person moves it.
    Standing {
        id: held
    }

    // Where a person last had it, for when the account is put away.
    Standing {
        id: before
    }

    // Whether the figures give the account its room. It changes only once it is
    // noted where the table stood.
    property bool givesRoom: false
    readonly property bool explaining: view.explaining

    // What a person moved since it was held is noted where it stands.
    signal noted()

    onNoted: {
        if (held.year < 0) {
            before.atLast = atLast;
            for (let at = 0; at < columns.count; ++at) {
                const head = columns.itemAt(at);
                if (at > 0 && head.x >= table.contentX + room)
                    break;
                before.year = at;
                before.past = head.x + head.width - room - table.contentX;
            }
        }
        if (held.row < 0) {
            for (let at = 0; at < entries.count; ++at) {
                const entry = entries.itemAt(at);
                before.row = at;
                before.down = entry.y - table.contentY;
                if (entry.y + entry.height > table.contentY)
                    break;
            }
        }
    }
    onExplainingChanged: {
        if (!explaining) {
            noted();
            held.past = before.past;
            held.year = before.atLast ? -1 : before.year;
            held.down = before.down;
            held.row = before.row;
            atLast = before.atLast;
        }
        givesRoom = explaining;
    }

    onYearsChanged: {
        held.year = -1;
        held.row = -1;
        atLast = true;
        byKeys.row = 0;
    }
    onPartChanged: {
        held.row = -1;
        table.contentY = 0;
        byKeys.row = 0;
    }

    Item {
        height: figures.look.rowHeight
        visible: false

        ViewList.Figure {
            id: first

            objectName: "unseen"
            look: figures.look
            anchors.verticalCenter: parent.verticalCenter
        }
    }

    // The kinds of the list's that the page takes. It takes them from here:
    // where a file takes kinds from a second file and a third does not load,
    // Qt ends the process before the error is said.
    component Remark: ViewList.Remark {}
    component Figure: ViewList.Figure {}
    component Sign: ViewList.Sign {}
    component Sentence: ViewList.Sentence {}

    // The words for a currency. They stand under what they are said of, so
    // that no code is read as part of a number.
    component Currency: Text {
        required property Look look

        visible: text.length > 0
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        color: look.quietInk
        font.family: look.labelFamily
        font.pixelSize: look.labelSize
        font.weight: look.labelWeight
    }

    // One year of a drawing: a column from the zero line, or the mark that keeps
    // the place of a year with no figure. The column and the mark stand over the
    // edge that the year's figure and its date end at.
    component Plot: Item {
        id: plot

        required property Look look
        required property var place
        // How long one step is, and how far down the plot the line stands.
        required property real step
        required property real zeroLine

        objectName: "plot"
        height: look.trendPlotHeight

        Rectangle {
            id: column

            objectName: "column"
            anchors.right: parent.right
            anchors.rightMargin: plot.look.signRoom
            visible: plot.place.stands
            width: plot.look.trendColumnWidth
            height: plot.place.stands ? plot.step * plot.place.steps : 0
            y: plot.place.below ? plot.zeroLine : plot.zeroLine - height
            color: plot.look.columnInk
        }

        Rectangle {
            id: zero

            objectName: "zero"
            y: plot.zeroLine
            width: parent.width
            height: plot.look.rule
            color: plot.look.ruleInk
        }

        Rectangle {
            objectName: "mark"
            anchors.horizontalCenter: column.horizontalCenter
            anchors.verticalCenter: zero.verticalCenter
            visible: !plot.place.stands
            width: plot.look.trendMark
            height: plot.look.trendMark
            color: plot.look.absentInk
        }
    }

    // What stands at one year: a figure with its signs and its notes, an amount
    // with its currency where the line does not say it, how it was set and any
    // other the same filing gives, or the words of an absence.
    component Year: Item {
        id: year

        required property Look look
        required property var handed
        required property real line
        // Where the text of a figure on that line ends, down the row.
        required property real under
        required property string besideWords
        // Whether it can be picked, where it stands.
        required property bool answers

        signal picked()

        objectName: "year"
        height: Math.max(
            look.rowHeight,
            words.height > 0
                ? words.y + words.height + look.spaceNear : 0)

        HoverHandler {
            id: over

            enabled: year.answers
        }

        // Made while it is shown alone, so that the table moves lightly. It is
        // clear of the line above the figures and of the one below.
        Loader {
            anchors.fill: parent
            anchors.topMargin: year.look.rule
            anchors.bottomMargin: year.look.rule
            active: over.hovered && year.answers

            sourceComponent: Press {
                enabled: false
                look: year.look
                rested: true
            }
        }

        // A drag that the table cannot follow is no press either.
        MouseArea {
            property real fromX: 0
            property real fromY: 0
            property bool dragged: false

            objectName: "pick"
            anchors.fill: parent
            enabled: year.answers
            cursorShape: Qt.PointingHandCursor
            onPressed: {
                fromX = mouseX;
                fromY = mouseY;
                dragged = false;
            }
            onPositionChanged: {
                if (Math.max(Math.abs(mouseX - fromX), Math.abs(mouseY - fromY))
                        >= drag.threshold)
                    dragged = true;
            }
            onClicked: {
                if (!dragged)
                    year.picked();
            }
        }

        ViewList.Cell {
            id: cell

            look: year.look
            visible: !year.handed.absent
            width: parent.width
            height: look.rowHeight
            handed: year.handed.absent
                ? ({ text: "", rounded: false, otherSign: false,
                     otherSize: false })
                : year.handed
        }

        Column {
            id: words

            x: year.look.spaceNear
            y: year.handed.absent
                ? year.line - (sentences.count > 0
                    ? sentences.itemAt(0)?.baselineOffset ?? 0 : 0)
                : currency.visible ? year.under : cell.height
            width: parent.width - year.look.spaceNear
            spacing: year.look.spaceClose

            Currency {
                id: currency

                objectName: "currency"
                look: year.look
                width: words.width - look.signRoom
                horizontalAlignment: Text.AlignRight
                text: year.handed.currency ?? ""
            }

            Repeater {
                id: sentences

                model: year.handed.words

                ViewList.Sentence {
                    required property string modelData

                    objectName: year.handed.absent ? "because" : "way"
                    look: year.look
                    width: words.width
                    text: modelData
                    color: year.handed.absent
                        ? look.absentInk : look.notedInk
                }
            }

            // The amount used stands above, on the row's line and in the ink
            // of a figure. One that is not used is under its words, in the
            // quieter ink, and ends at the same edge.
            Repeater {
                model: year.handed.beside

                Column {
                    id: beside

                    required property var modelData

                    ViewList.Sentence {
                        objectName: "besideSays"
                        look: year.look
                        width: words.width
                        text: year.besideWords
                        color: look.notedInk
                    }

                    Item {
                        width: words.width
                        height: other.height

                        ViewList.Figure {
                            id: other

                            objectName: "beside"
                            look: year.look
                            anchors.right: parent.right
                            anchors.rightMargin: look.signRoom
                            text: beside.modelData.text
                            color: look.quietInk
                        }
                    }

                    Currency {
                        objectName: "besideCurrency"
                        look: year.look
                        width: words.width - look.signRoom
                        horizontalAlignment: Text.AlignRight
                        text: beside.modelData.currency
                    }
                }
            }

            Repeater {
                model: year.handed.notes

                Row {
                    id: note

                    required property var modelData

                    objectName: "note"

                    ViewList.Sign {
                        id: sign

                        look: year.look
                        anchors.baseline: noted.baseline
                        text: note.modelData.otherSign
                            ? look.signOtherSign
                            : note.modelData.otherSize
                            ? look.signOtherSize : ""
                        horizontalAlignment: Text.AlignLeft
                    }

                    ViewList.Sentence {
                        id: noted

                        look: year.look
                        width: words.width - sign.width
                        text: note.modelData.says
                        color: look.notedInk
                    }
                }
            }
        }
    }

    // The dates, which stay in sight as the rows are scrolled and go sideways
    // with them.
    Item {
        id: dates

        objectName: "dates"
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: track.left
        height: heads.height + figures.look.spaceClose

        Text {
            id: closes

            objectName: "closes"
            anchors.bottom: parent.bottom
            anchors.bottomMargin: figures.look.spaceClose
            text: figures.view.closesWords
            textFormat: Text.PlainText
            color: figures.look.quietInk
            font.family: figures.look.labelFamily
            font.pixelSize: figures.look.labelSize
            font.weight: figures.look.labelWeight
        }

        Item {
            x: figures.look.companyMeasure
            width: figures.room
            height: parent.height
            clip: true

            Row {
                id: heads

                x: -table.contentX

                Repeater {
                    id: columns

                    model: figures.years

                    ViewList.Title {
                        id: head

                        required property int index
                        required property string modelData
                        // How far it is past the one edge of the room, and how
                        // far past the other.
                        readonly property real past: table.contentX - x
                        readonly property real over:
                            x + width - figures.room - table.contentX
                        readonly property real out: Math.max(0, past, over)
                        // How much of it is seen, from all to none. It is gone
                        // where the next year stands whole at the other edge:
                        // there the table opens and there the keys lead it, and
                        // no year but the whole ones is seen. A year wider than
                        // the room is always shown.
                        readonly property real seen: {
                            if (out === 0 || width > figures.room)
                                return 1;
                            if (out >= width)
                                return 0;
                            let goes = width;
                            for (let at = 0; at < columns.count; ++at) {
                                const other = columns.itemAt(at);
                                const gap = !other ? 0 : past > 0
                                    ? other.x + other.width - figures.room - x
                                    : x + width - figures.room - other.x;
                                // Less than a pixel is no way to go by.
                                if (gap >= 1)
                                    goes = Math.min(goes, gap);
                            }
                            // By the square, so that it is all but gone before
                            // its characters are too small to read.
                            const left = Math.max(0, 1 - out / goes);
                            return left * left;
                        }
                        // How large it is drawn: as wide as what is left of its
                        // place in the room.
                        readonly property real size:
                            seen > 0 && width <= figures.room
                                ? 1 - out / width : 1
                        // The side it is held by, which is the one still in the
                        // room.
                        readonly property real held: past > 0 ? width : 0
                        // One for every row, so that the table moves lightly.
                        // What is on a row's line stays on it.
                        readonly property Scale ofCells: Scale {
                            origin.x: head.held
                            origin.y: figures.line
                            xScale: head.size
                            yScale: head.size
                        }
                        // A column of a drawing stays as tall as it was, and
                        // so stands the steps handed.
                        readonly property Scale ofPlots: Scale {
                            origin.x: head.held
                            xScale: head.size
                        }

                        // The least it takes, whatever the room.
                        readonly property real asks: Math.max(
                            look.companyYear,
                            widest.implicitWidth + look.signRoom
                            + look.spaceNear)

                        look: figures.look
                        says: modelData
                        width: Math.max(figures.yearWidth, asks)
                        opacity: seen
                        transform: Scale {
                            origin.x: head.held
                            origin.y: closes.baselineOffset
                            xScale: head.size
                            yScale: head.size
                        }

                        // Every form of the year, one to a line and out of
                        // sight: it is as wide as the widest of them.
                        ViewList.Figure {
                            id: widest

                            objectName: "widest"
                            look: figures.look
                            visible: false
                            text: figures.view.forms[head.index] ?? ""
                        }
                    }
                }
            }
        }

        Rectangle {
            anchors.bottom: parent.bottom
            width: parent.width
            height: figures.look.rule
            color: figures.look.ruleInk
        }
    }

    Flickable {
        id: table

        objectName: "table"
        anchors.top: dates.bottom
        anchors.bottom: along.top
        anchors.left: parent.left
        anchors.right: track.left
        // Clear of the background under a pointer on the track.
        anchors.rightMargin: figures.look.trackAround
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        contentWidth: figures.look.companyMeasure + heads.width
        contentHeight: rows.height
        onHeightChanged: byKeys.sought()
        onContentHeightChanged: byKeys.sought()
        onMovingHorizontallyChanged: {
            held.year = -1;
            figures.atLast = !movingHorizontally && atXEnd;
        }
        onMovingVerticallyChanged: held.row = -1

        // The rows stand still sideways, and the years within them move.
        Column {
            id: rows

            x: table.contentX
            width: table.width

            Repeater {
                id: entries

                model: figures.view.rows

                Column {
                    id: entry

                    required property int index
                    required property var modelData
                    // How far down it the name of the row ends.
                    readonly property real nameEnds:
                        row.y + named.y + name.height
                    readonly property string heading: modelData.heading ?? ""

                    Text {
                        objectName: "heading"
                        visible: entry.heading.length > 0
                        topPadding: figures.look.spaceApart
                        bottomPadding: figures.look.spaceNear
                        text: entry.heading
                        textFormat: Text.PlainText
                        color: figures.look.quietInk
                        font.family: figures.look.headingFamily
                        font.pixelSize: figures.look.headingSize
                        font.weight: figures.look.headingWeight
                    }

                    Item {
                        id: row

                        readonly property var drawn:
                            entry.modelData.drawn ?? null
                        readonly property bool placed:
                            (drawn?.places.length ?? 0) > 0
                        // What stands over the figures: a drawing, the words
                        // in the place of one, or nothing.
                        readonly property real over:
                            placed ? plots.y + plots.height
                            : drawn ? undrawn.y + undrawn.height : 0

                        objectName: "row"
                        width: rows.width
                        height: Math.max(
                            cells.y + cells.height,
                            named.y + named.height + figures.look.spaceClose)

                        Sentence {
                            id: undrawn

                            objectName: "undrawn"
                            x: figures.look.companyMeasure
                               + figures.look.spaceNear
                            y: figures.look.spaceNear
                            look: figures.look
                            visible: text.length > 0
                            width: Math.min(
                                look.measure,
                                figures.room - look.spaceNear)
                            text: row.drawn?.says ?? ""
                            color: look.absentInk
                        }

                        Column {
                            id: named

                            y: row.over + figures.line - name.baselineOffset
                            width: figures.look.companyMeasure

                            Text {
                                id: name

                                objectName: "measure"
                                width: parent.width
                                text: entry.modelData.name
                                textFormat: Text.PlainText
                                wrapMode: Text.Wrap
                                color: figures.look.ink
                                font.family: figures.look.family
                                font.pixelSize: figures.look.typeBody
                                font.underline: byKeys.activeFocus
                                    && byKeys.row === entry.index
                            }

                            Currency {
                                objectName: "lineCurrency"
                                look: figures.look
                                width: parent.width
                                text: entry.modelData.currency ?? ""
                            }
                        }

                        Item {
                            x: figures.look.companyMeasure
                            width: figures.room
                            height: parent.height
                            clip: true

                            Row {
                                id: plots

                                readonly property real step: row.placed
                                    ? figures.look.trendPlotHeight
                                      / row.drawn.height
                                    : 0
                                readonly property real zeroLine: row.placed
                                    ? figures.look.trendPlotHeight
                                      - step * row.drawn.line
                                    : 0

                                x: -table.contentX
                                y: figures.look.spaceNear

                                Repeater {
                                    model: row.drawn?.places ?? []

                                    Plot {
                                        required property int index
                                        required property var modelData
                                        readonly property Item column:
                                            columns.count > index
                                                ? columns.itemAt(index) : null

                                        look: figures.look
                                        place: modelData
                                        step: plots.step
                                        zeroLine: plots.zeroLine
                                        width: column?.width ?? 0
                                        opacity: column?.seen ?? 0
                                        transform: column?.ofPlots ?? []
                                    }
                                }
                            }

                            Row {
                                id: cells

                                x: -table.contentX
                                y: row.over

                                Repeater {
                                    model: entry.modelData.cells

                                    Year {
                                        required property int index
                                        required property var modelData
                                        readonly property Item column:
                                            columns.count > index
                                                ? columns.itemAt(index) : null

                                        look: figures.look
                                        line: figures.line
                                        under: first.y + first.height
                                        besideWords: figures.view.besideWords
                                        // Less than a pixel is not seen to be
                                        // gone.
                                        answers: figures.explains
                                            && (modelData.hasAccount ?? false)
                                            && (column?.out ?? 1) < 1
                                        handed: modelData
                                        width: column?.width ?? 0
                                        opacity: column?.seen ?? 0
                                        transform: column?.ofCells ?? []
                                        // The one picked first comes to stand
                                        // at the edge nearest its account, and
                                        // each after it where it stood.
                                        onPicked: {
                                            figures.noted();
                                            held.past = figures.givesRoom
                                                ? column.x + column.width
                                                  - figures.room
                                                  - table.contentX
                                                : 0;
                                            held.year = index;
                                            held.down =
                                                entry.y - table.contentY;
                                            held.row = entry.index;
                                            figures.atLast = false;
                                            figures.view.explain(
                                                entry.modelData.metric,
                                                figures.years[index]);
                                        }
                                    }
                                }
                            }
                        }

                        Rectangle {
                            anchors.bottom: parent.bottom
                            width: parent.width
                            height: figures.look.rule
                            color: figures.look.ruleInk
                            opacity: figures.look.faded
                        }
                    }
                }
            }
        }
    }

    // It takes the keys for the table. A row is brought into sight with the
    // heading over it.
    Press {
        id: byKeys

        // The row the keyboard is on, by its place among those handed.
        property int row: 0
        // On through the rows or the years, or back.
        property int step: 1
        property bool byPage: false
        // A row led away by a pointer is left for the first one in sight.
        signal met()
        // The row was come to, and its name is brought into sight.
        signal reached()
        // The row is kept in sight as the heights change.
        signal sought()
        signal moved()
        signal slid()

        objectName: "tableKeys"
        width: 0
        height: 0
        look: figures.look
        onActiveFocusChanged: {
            if (activeFocus) {
                met();
                reached();
            }
        }
        onMet: {
            const foot = table.contentY + table.height;
            const from = entries.itemAt(row);
            if (from && from.y < foot && from.y + from.height > table.contentY)
                return;
            for (let at = 0; at < entries.count; ++at) {
                const entry = entries.itemAt(at);
                if (entry.y >= foot)
                    return;
                if (entry.y + entry.height > table.contentY)
                    row = at;
                if (entry.y >= table.contentY)
                    return;
            }
        }
        onReached: {
            held.row = -1;
            const entry = entries.itemAt(row);
            if (entry && entry.height > table.height)
                table.contentY = Math.max(
                    entry.y, entry.y + entry.nameEnds - table.height);
            else
                sought();
        }
        onSought: {
            const entry = activeFocus && held.row < 0
                ? entries.itemAt(row) : null;
            if (!entry)
                return;
            const begins = entry.y;
            const ends = entry.y + entry.height - table.height;
            table.contentY = Math.max(
                Math.min(begins, ends),
                Math.min(table.contentY, Math.max(begins, ends)));
        }
        onMoved: {
            held.row = -1;
            if (byPage)
                met();
            const entry = entries.itemAt(row);
            if (!entry)
                return;
            const from = table.contentY;
            const begins = entry.y;
            const ends = entry.y + entry.height - table.height;
            // A row higher than what is in sight is read on before it is left,
            // with a line of what was read still in sight.
            const on = step * (table.height > look.rowHeight
                ? table.height - look.rowHeight : table.height);
            if (ends > begins && from > begins - table.height
                    && from < begins + entry.height
                    && (step > 0 ? from < ends : from > begins)) {
                table.contentY = Math.max(begins, Math.min(ends, from + on));
                return;
            }
            let to = row + step;
            // A page leads to the row farthest on that is whole in sight, and
            // that row comes to stand at the other edge.
            for (let at = to; byPage && at >= 0 && at < entries.count;
                    at += step) {
                const other = entries.itemAt(at);
                if (step > 0 ? other.y + other.height > from + table.height
                             : other.y < from)
                    break;
                to = at;
            }
            to = Math.max(0, Math.min(entries.count - 1, to));
            // Past either end it stays, a high row at the foot of it too.
            if (to === row) {
                sought();
                return;
            }
            row = to;
            if (byPage) {
                const other = entries.itemAt(row);
                table.contentY = Math.max(0, Math.min(
                    table.contentHeight - table.height,
                    step > 0 ? other.y
                             : other.y + other.height - table.height));
            }
            reached();
        }
        // One year more comes into sight, whole. A year wider than the room is
        // read across first.
        onSlid: {
            const from = table.contentX;
            let to = from;
            for (let at = 0; at < columns.count; ++at) {
                const year = columns.itemAt(at);
                const ends = year.x + year.width - figures.room;
                if (step < 0 && year.x < from)
                    to = Math.max(year.x, from - figures.room);
                if (step > 0 && ends > from) {
                    to = Math.min(ends, from + figures.room);
                    break;
                }
            }
            if (to !== from) {
                held.year = -1;
                figures.atLast = false;
                table.contentX = to;
                figures.atLast = table.atXEnd;
            }
        }
        Keys.onUpPressed: {
            step = -1;
            byPage = false;
            moved();
        }
        Keys.onDownPressed: {
            step = 1;
            byPage = false;
            moved();
        }
        Keys.onLeftPressed: {
            step = -1;
            slid();
        }
        Keys.onRightPressed: {
            step = 1;
            slid();
        }

        // The system says which keys these are. Where Home and End are among
        // them, each is named twice, which Qt tells of as it does of a key
        // that two things want.
        Shortcut {
            signal led()

            enabled: byKeys.activeFocus
            sequences: [StandardKey.MoveToStartOfDocument, "Home"]
            onActivated: led()
            onActivatedAmbiguously: led()
            onLed: {
                table.contentY = 0;
                byKeys.row = 0;
                byKeys.reached();
            }
        }

        Shortcut {
            signal led()

            enabled: byKeys.activeFocus
            sequences: [StandardKey.MoveToEndOfDocument, "End"]
            onActivated: led()
            onActivatedAmbiguously: led()
            onLed: {
                byKeys.row = Math.max(0, entries.count - 1);
                byKeys.reached();
            }
        }

        Shortcut {
            enabled: byKeys.activeFocus
            sequences: [StandardKey.MoveToPreviousPage]
            onActivated: {
                byKeys.step = -1;
                byKeys.byPage = true;
                byKeys.moved();
            }
        }

        Shortcut {
            enabled: byKeys.activeFocus
            sequences: [StandardKey.MoveToNextPage]
            onActivated: {
                byKeys.step = 1;
                byKeys.byPage = true;
                byKeys.moved();
            }
        }
    }

    Binding {
        target: table
        property: "contentX"
        value: Math.max(0, table.contentWidth - table.width)
        when: figures.atLast
        restoreMode: Binding.RestoreNone
    }

    // The year held, with the one explained kept whole in sight. One wider than
    // the room shows the end that its figure stands at.
    Binding {
        target: table
        property: "contentX"
        value: {
            const head = columns.count > held.year
                ? columns.itemAt(held.year) : null;
            if (!head)
                return 0;
            const ends = head.x + head.width - figures.room;
            const at = figures.givesRoom
                ? Math.max(ends, Math.min(head.x, ends - held.past))
                : ends - held.past;
            return Math.max(
                0, Math.min(table.contentWidth - table.width, at));
        }
        when: held.year >= 0 && columns.count > held.year
        restoreMode: Binding.RestoreNone
    }

    // The row held, with the one explained kept in sight, or its name where it
    // is higher than what is.
    Binding {
        target: table
        property: "contentY"
        value: {
            const entry = entries.count > held.row
                ? entries.itemAt(held.row) : null;
            if (!entry)
                return 0;
            const least = entry.y - table.height
                + Math.min(entry.height,
                           Math.max(table.height, entry.nameEnds));
            const at = figures.givesRoom
                ? Math.max(least, Math.min(entry.y, entry.y - held.down))
                : entry.y - held.down;
            return Math.max(
                0, Math.min(table.contentHeight - table.height, at));
        }
        when: held.row >= 0 && entries.count > held.row
        restoreMode: Binding.RestoreNone
    }

    Track {
        id: track

        objectName: "rowsTrack"
        look: figures.look
        over: table
        anchors.top: table.top
        anchors.bottom: table.bottom
        anchors.right: parent.right
        anchors.rightMargin: figures.look.spaceClose
        anchors.bottomMargin: figures.look.spaceClose
    }

    // A press on the track moves the rows. It is seen here and left to it.
    Item {
        anchors.fill: track

        PointHandler {
            onActiveChanged: held.row = -1
        }
    }

    // Where the years in sight stand among them all, and a way to move
    // through them by pressing and dragging. The shared track leads up and
    // down alone.
    Item {
        id: along

        readonly property bool leads: table.visibleArea.widthRatio < 1

        objectName: "along"
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: track.left
        height: leads
            ? Math.max(slides.height, figures.look.trackWidth)
              + figures.look.spaceClose
            : 0
        visible: leads

        Text {
            id: slides

            objectName: "slides"
            anchors.bottom: parent.bottom
            text: figures.view.slidesWords
            textFormat: Text.PlainText
            color: figures.look.quietInk
            font.family: figures.look.labelFamily
            font.pixelSize: figures.look.labelSize
            font.weight: figures.look.labelWeight
        }

        Item {
            id: bed

            objectName: "yearsBed"
            anchors.verticalCenter: slides.verticalCenter
            x: figures.look.companyMeasure
            width: figures.room
            height: figures.look.trackWidth

            HoverHandler {
                id: resting
            }

            Press {
                anchors.fill: parent
                anchors.margins: -figures.look.trackAround
                enabled: false
                look: figures.look
                rested: resting.hovered
            }

            Rectangle {
                anchors.fill: parent
                radius: figures.look.roundness
                color: figures.look.ruleInk
                opacity: figures.look.faded
            }

            Rectangle {
                id: thumb

                readonly property real travel: bed.width - width

                objectName: "yearsThumb"
                width: Math.max(
                    figures.look.rowHeight,
                    table.visibleArea.widthRatio * bed.width)
                height: parent.height
                x: along.leads
                    ? travel * table.visibleArea.xPosition
                      / (1 - table.visibleArea.widthRatio)
                    : 0
                radius: figures.look.roundness
                color: figures.look.ruleInk

                // The thumb's middle, found by an anchor, is where a press
                // leads it.
                Item {
                    id: middle

                    anchors.horizontalCenter: parent.horizontalCenter
                }
            }

            MouseArea {
                id: area

                readonly property real reached: Math.max(
                    0, Math.min(1, (mouseX - middle.x) / thumb.travel))

                anchors.fill: parent
                onPressed: {
                    held.year = -1;
                    figures.atLast = false;
                }
                onReleased: figures.atLast = table.atXEnd
            }

            Binding {
                target: table
                property: "contentX"
                value: area.reached * (table.contentWidth - table.width)
                when: area.pressed
                restoreMode: Binding.RestoreNone
            }
        }
    }
}
