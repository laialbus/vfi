import QtQuick

// The frame: the names of the six views down one side, and beside them the
// place of the one shown. The names can be folded away, which gives the view
// their width and changes nothing else of it. It makes the look once and hands
// it to each view.
Rectangle {
    id: frame

    required property string foldWords
    required property string unfoldWords
    required property var trialRows
    required property var viewList
    required property var viewCompany
    required property var viewAccount
    required property var viewMadeUnder
    required property var viewUpdate
    required property var viewShortlist

    property Item shown: listPlace
    property bool folded: false

    width: theLook.windowWidth
    height: theLook.windowHeight
    color: theLook.ground

    // Where nothing else has the keyboard, Tab leads it to the fold. Qt's own
    // order would not on a Mac set as it comes, where Tab stops at fields
    // alone.
    focus: true
    Keys.onTabPressed: fold.forceActiveFocus(Qt.TabFocusReason)
    Keys.onBacktabPressed: fold.forceActiveFocus(Qt.BacktabFocusReason)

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
        activeFocusOnTab: true
        look: theLook
        words: frame.folded ? frame.unfoldWords : frame.foldWords
        onPressed: frame.folded = !frame.folded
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
            id: names

            anchors.top: parent.top
            anchors.left: parent.left
            anchors.topMargin: theLook.spaceApart
            width: theLook.namesWidth

            Press {
                objectName: "toList"
                look: theLook
                words: frame.viewList.name
                chosen: frame.shown === listPlace
                onPressed: frame.shown = listPlace
            }

            Press {
                objectName: "toCompany"
                look: theLook
                words: frame.viewCompany.name
                chosen: frame.shown === companyPlace
                onPressed: frame.shown = companyPlace
            }

            Press {
                objectName: "toAccount"
                look: theLook
                words: frame.viewAccount.name
                chosen: frame.shown === accountPlace
                onPressed: frame.shown = accountPlace
            }

            Press {
                objectName: "toMadeUnder"
                look: theLook
                words: frame.viewMadeUnder.name
                chosen: frame.shown === madeUnderPlace
                onPressed: frame.shown = madeUnderPlace
            }

            Press {
                objectName: "toUpdate"
                look: theLook
                words: frame.viewUpdate.name
                chosen: frame.shown === updatePlace
                onPressed: frame.shown = updatePlace
            }

            Press {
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
                id: listStandIn

                objectName: "viewList"
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                height: implicitHeight
                look: theLook
                view: frame.viewList
            }

            // The trial of scrolling stands where the list will, until the
            // list is built.
            TrialList {
                objectName: "trial"
                anchors.top: listStandIn.bottom
                anchors.bottom: parent.bottom
                anchors.left: parent.left
                anchors.right: parent.right
                look: theLook
                rows: frame.trialRows
            }
        }

        Place {
            id: companyPlace

            objectName: "companyPlace"
            anchors.fill: parent
            look: theLook
            shown: frame.shown === companyPlace

            ViewCompany {
                objectName: "viewCompany"
                anchors.fill: parent
                look: theLook
                view: frame.viewCompany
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
