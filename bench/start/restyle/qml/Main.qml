import QtQuick
import "anui" as Anui

Rectangle {
    id: root

    property string message: ""

    color: Anui.Theme.colorCanvas

    Anui.Card {
        x: 24
        y: 24
        width: 400
        title: "Release 2.4"

        Anui.Checkbox {
            text: "Notify everyone"
            checked: true
        }
        Row {
            spacing: Anui.Theme.spaceSm

            Anui.Button {
                text: "Publish"
                variant: "primary"
                onClicked: root.message = "Published"
            }
            Anui.Button {
                text: "Preview"
                onClicked: root.message = "Preview opened"
            }
        }
        Text {
            text: root.message
            font: Anui.Theme.textBody
            color: Anui.Theme.colorText
        }
    }
}
