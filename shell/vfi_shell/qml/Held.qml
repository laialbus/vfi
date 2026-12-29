import QtQuick

// The two fields a person types the price key and the declaration in. What
// is entered in one is handed to the object that holds it and the field is
// emptied, so that nothing typed stays in a field or is read from here
// again. The key's field shows dots; the declaration's shows what is typed,
// since it is typed and not pasted. Every word shown is handed in, and
// nothing typed is checked.
Column {
    id: fields

    required property Look look
    // What holds the two while the window stands. It is told what was typed
    // and whether each is held, and hands neither text back.
    required property var held
    required property string keyWord
    required property string keyHint
    required property string declarationWord
    required property string declarationHint

    // The two words take one width, so that the two fields begin at one edge.
    readonly property real wordWidth: Math.max(
        keyWordText.implicitWidth, declarationWordText.implicitWidth)

    spacing: look.spaceClose

    Row {
        spacing: fields.look.spaceNear

        Text {
            id: keyWordText

            objectName: "keyWord"
            width: fields.wordWidth
            anchors.verticalCenter: parent.verticalCenter
            text: fields.keyWord
            textFormat: Text.PlainText
            color: fields.look.ink
            font.family: fields.look.family
            font.pixelSize: fields.look.typeBody
        }

        // The shared field draws a text longer than itself past its own
        // edge. The edge is kept here, so that nothing typed is drawn over
        // the word beside the field.
        Item {
            width: keyField.width
            height: keyField.height
            clip: true

            Field {
                id: keyField

                objectName: "key"
                look: fields.look
                hint: fields.keyHint
                hidesTyped: true
                // With nothing typed there is nothing to hand on, and a key
                // held already is not lost to a second press.
                onEntered: {
                    if (keyField.typed.length > 0) {
                        fields.held.takeKey(keyField.typed)
                        keyField.typed = ""
                    }
                }
            }
        }
    }

    Row {
        spacing: fields.look.spaceNear

        Text {
            id: declarationWordText

            objectName: "declarationWord"
            width: fields.wordWidth
            anchors.verticalCenter: parent.verticalCenter
            text: fields.declarationWord
            textFormat: Text.PlainText
            color: fields.look.ink
            font.family: fields.look.family
            font.pixelSize: fields.look.typeBody
        }

        Item {
            width: declarationField.width
            height: declarationField.height
            clip: true

            Field {
                id: declarationField

                objectName: "declaration"
                look: fields.look
                hint: fields.declarationHint
                onEntered: {
                    if (declarationField.typed.length > 0) {
                        fields.held.takeDeclaration(declarationField.typed)
                        declarationField.typed = ""
                    }
                }
            }
        }
    }
}
