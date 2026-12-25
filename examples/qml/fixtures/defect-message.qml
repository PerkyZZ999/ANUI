// A fault on purpose: `anui validate` must find it.
import QtQuick
import "../anui" as Anui

Item {
    Anui.Button {
        objectName: "save"
        text: "Save changes"
    }
    Rectangle {
        objectName: "culprit"
        x: 12
        y: 12
        width: label.width + 16
        height: label.height + 16
        color: Anui.Theme.colorSurfaceRaised
        Accessible.role: Accessible.Notification
        Accessible.name: label.text

        Text {
            id: label

            x: 8
            y: 8
            textFormat: Text.PlainText
            text: "Saved"
            font: Anui.Theme.textBody
            color: Anui.Theme.colorText
        }
    }
}
