pragma ComponentBehavior: Bound

import QtQuick
import "../anui" as Anui

// The page itself scrolls.
Flickable {
    contentHeight: content.height

    Column {
        id: content

        Anui.Button {
            objectName: "first"
            text: "First"
        }
        Repeater {
            model: 30

            Text {
                required property int index

                objectName: "line-" + (index + 1)
                textFormat: Text.PlainText
                text: "Line " + (index + 1)
                font: Anui.Theme.textBody
                color: Anui.Theme.colorText
                Accessible.role: Accessible.StaticText
                Accessible.name: text
            }
        }
        Text {
            objectName: "status"
            textFormat: Text.PlainText
            text: "Saved"
            font: Anui.Theme.textBody
            color: Anui.Theme.colorText
            Accessible.role: Accessible.Notification
            Accessible.name: text
        }
    }
}
