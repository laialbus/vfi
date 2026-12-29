import QtQuick

// The frame: the names of the six views down one side, and beside them the
// place of the one shown. It makes the look once and hands it to each view.
Rectangle {
    id: frame

    required property var trialRows
    required property var viewList
    required property var viewCompany
    required property var viewAccount
    required property var viewMadeUnder
    required property var viewUpdate
    required property var viewShortlist

    property Item shown: listPlace

    width: theLook.windowWidth
    height: theLook.windowHeight
    color: theLook.ground

    Look {
        id: theLook

        objectName: "look"
    }

    Column {
        id: names

        anchors.top: parent.top
        anchors.left: parent.left
        anchors.topMargin: theLook.spaceApart
        anchors.leftMargin: theLook.spaceApart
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

    Item {
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.left: names.right
        anchors.right: parent.right
        anchors.leftMargin: theLook.spaceApart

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
