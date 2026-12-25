pragma ComponentBehavior: Bound

import QtQuick
import "../anui" as Anui

// The scrolling area has no ID, and neither has half of its text.
Column {
    spacing: Anui.Theme.spaceMd

    Flickable {
        width: 240
        height: 100
        contentHeight: content.height
        clip: true

        Column {
            id: content

            Anui.Button {
                objectName: "first"
                text: "First"
            }
            Repeater {
                model: 12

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
            Repeater {
                model: 12

                Text {
                    textFormat: Text.PlainText
                    text: "More"
                    font: Anui.Theme.textBody
                    color: Anui.Theme.colorText
                }
            }
        }
    }
    Anui.Button {
        objectName: "after"
        text: "After"
    }
}
