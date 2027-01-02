import QtQuick

// The frame: the names of the six views down one side, and beside them the
// place of the one shown. The names can be folded away, which gives the view
// their width and changes nothing else of it. It makes the look once and hands
// it to each view, and a press turns the look to its other mode.
Rectangle {
    id: frame

    required property string foldWords
    required property string unfoldWords
    required property var modeWords
    required property string backWords
    required property var viewList
    required property var viewCompany
    required property var viewAccount
    required property var viewMadeUnder
    required property var viewUpdate
    required property var viewShortlist

    property Item shown: listPlace
    property bool folded: false

    // The names and the place each opens, in one order.
    readonly property list<Item> names: [
        toList, toCompany, toAccount, toMadeUnder, toUpdate, toShortlist]
    readonly property list<Item> places: [
        listPlace, companyPlace, accountPlace, madeUnderPlace, updatePlace,
        shortlistPlace]

    // What Tab leads through, in the order it is read: what stands in sight
    // and answers.
    readonly property list<Item> stops: {
        const open = [];
        for (const stop of [fold, toOtherMode, ...names,
                            ...(shown === listPlace ? ranked.stops : []),
                            ...(shown === companyPlace ? opened.stops : [])]) {
            if (stop.visible && stop.enabled)
                open.push(stop);
        }
        return open;
    }
    // The place among them of the one the keyboard is on, below 0 where it is
    // on none.
    readonly property int at: stops.indexOf(Window.activeFocusItem)

    width: theLook.windowWidth
    height: theLook.windowHeight
    color: theLook.ground

    // Every Tab nothing else takes comes here. Qt's own order would not do on
    // a Mac set as it comes, where Tab stops at fields alone. From what is no
    // stop, the way leads to the fold.
    focus: true
    Keys.onTabPressed: (at < 0 ? fold : stops[(at + 1) % stops.length])
        .forceActiveFocus(Qt.TabFocusReason)
    Keys.onBacktabPressed:
        (at < 0 ? fold : stops[(at + stops.length - 1) % stops.length])
            .forceActiveFocus(Qt.BacktabFocusReason)

    // A person who opens the list and presses an arrow is led to its rows, to
    // the one Tab leads to. Once the keyboard is on a stop, an arrow is that
    // stop's, and a key held down goes on from there.
    Shortcut {
        objectName: "toRows"
        enabled: frame.at < 0 && frame.stops.includes(ranked.rows)
        sequences: ["Up", "Down"]
        onActivated: ranked.rows.forceActiveFocus(Qt.ShortcutFocusReason)
    }

    // An item out of sight would keep the keyboard, and answer it. A key that
    // is held down still does not press what the keyboard comes to.
    onShownChanged: {
        for (const stop of [...ranked.stops, ...opened.stops]) {
            if (stop.activeFocus) {
                const keyHeld = stop.keyHeld ?? false;
                const to = folded ? fold : names[places.indexOf(shown)];
                to.forceActiveFocus(Qt.OtherFocusReason);
                to.keyHeld = keyHeld;
            }
        }
    }

    Look {
        id: theLook

        objectName: "look"
    }

    Press {
        id: fold

        objectName: "fold"
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.topMargin: theLook.spaceClose
        anchors.leftMargin: theLook.spaceApart
        look: theLook
        words: frame.folded ? frame.unfoldWords : frame.foldWords
        signed: true
        wordsOnRight: true
        onPressed: {
            for (const name of frame.names) {
                if (name.activeFocus)
                    forceActiveFocus(Qt.OtherFocusReason);
            }
            frame.folded = !frame.folded;
        }

        Accessible.role: Accessible.Button
        Accessible.name: words
        Accessible.onPressAction: pressed()

        FoldSign {
            objectName: "foldSign"
            anchors.centerIn: parent
            look: theLook
        }
    }

    // It stands on the fold's line, which no view reaches, so that it is in
    // sight whatever is shown, and the background of a pointer on it ends
    // where the words of a press in its place would have theirs end. Setting
    // the mode ends its binding to what the system states.
    Press {
        id: toOtherMode

        objectName: "toOtherMode"
        anchors.top: fold.top
        anchors.right: parent.right
        anchors.rightMargin: theLook.spaceApart - theLook.spaceClose
        look: theLook
        words: frame.modeWords[theLook.otherMode]
        signed: true
        onPressed: theLook.mode = theLook.otherMode

        Accessible.role: Accessible.Button
        Accessible.name: words
        Accessible.onPressAction: pressed()

        ModeSign {
            objectName: "modeSign"
            anchors.centerIn: parent
            look: theLook
            sun: theLook.otherIsLight
        }
    }

    // The room the names stand in, which closes over them as they are folded
    // away. The names themselves stay where they stand.
    Item {
        id: side

        objectName: "side"
        anchors.top: fold.bottom
        anchors.bottom: parent.bottom
        anchors.left: fold.left
        width: frame.folded ? 0 : theLook.namesRoom
        visible: width > 0
        enabled: !frame.folded
        clip: true

        Behavior on width {
            NumberAnimation {
                id: folding

                duration: theLook.changeOfView
                easing.type: theLook.easing
            }
        }

        Column {
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.topMargin: theLook.spaceApart
            width: theLook.namesWidth

            Press {
                id: toList

                objectName: "toList"
                look: theLook
                words: frame.viewList.name
                chosen: frame.shown === listPlace
                onPressed: frame.shown = listPlace
            }

            Press {
                id: toCompany

                objectName: "toCompany"
                look: theLook
                words: frame.viewCompany.name
                chosen: frame.shown === companyPlace
                onPressed: frame.shown = companyPlace
            }

            Press {
                id: toAccount

                objectName: "toAccount"
                look: theLook
                words: frame.viewAccount.name
                chosen: frame.shown === accountPlace
                onPressed: frame.shown = accountPlace
            }

            Press {
                id: toMadeUnder

                objectName: "toMadeUnder"
                look: theLook
                words: frame.viewMadeUnder.name
                chosen: frame.shown === madeUnderPlace
                onPressed: frame.shown = madeUnderPlace
            }

            Press {
                id: toUpdate

                objectName: "toUpdate"
                look: theLook
                words: frame.viewUpdate.name
                chosen: frame.shown === updatePlace
                onPressed: frame.shown = updatePlace
            }

            Press {
                id: toShortlist

                objectName: "toShortlist"
                look: theLook
                words: frame.viewShortlist.name
                chosen: frame.shown === shortlistPlace
                onPressed: frame.shown = shortlistPlace
            }
        }
    }

    Item {
        anchors.top: side.top
        anchors.bottom: parent.bottom
        anchors.left: side.right
        anchors.right: parent.right

        Place {
            id: listPlace

            objectName: "listPlace"
            anchors.fill: parent
            look: theLook
            shown: frame.shown === listPlace

            ViewList {
                id: ranked

                objectName: "viewList"
                anchors.fill: parent
                look: theLook
                view: frame.viewList
                backWords: frame.backWords
                onPicked: frame.shown = companyPlace
                onStrayed: {
                    fold.forceActiveFocus(Qt.OtherFocusReason);
                    fold.keyHeld = keyHeld;
                }
            }
        }

        Place {
            id: companyPlace

            objectName: "companyPlace"
            anchors.fill: parent
            look: theLook
            shown: frame.shown === companyPlace

            ViewCompany {
                id: opened

                objectName: "viewCompany"
                anchors.fill: parent
                look: theLook
                view: frame.viewCompany
                account: frame.viewAccount
            }
        }

        Place {
            id: accountPlace

            objectName: "accountPlace"
            anchors.fill: parent
            look: theLook
            shown: frame.shown === accountPlace

            ViewAccount {
                objectName: "viewAccount"
                anchors.fill: parent
                look: theLook
                view: frame.viewAccount
            }
        }

        Place {
            id: madeUnderPlace

            objectName: "madeUnderPlace"
            anchors.fill: parent
            look: theLook
            shown: frame.shown === madeUnderPlace

            ViewMadeUnder {
                objectName: "viewMadeUnder"
                anchors.fill: parent
                look: theLook
                view: frame.viewMadeUnder
            }
        }

        Place {
            id: updatePlace

            objectName: "updatePlace"
            anchors.fill: parent
            look: theLook
            shown: frame.shown === updatePlace

            ViewUpdate {
                objectName: "viewUpdate"
                anchors.fill: parent
                look: theLook
                view: frame.viewUpdate
            }
        }

        Place {
            id: shortlistPlace

            objectName: "shortlistPlace"
            anchors.fill: parent
            look: theLook
            shown: frame.shown === shortlistPlace

            ViewShortlist {
                objectName: "viewShortlist"
                anchors.fill: parent
                look: theLook
                view: frame.viewShortlist
            }
        }
    }
}
