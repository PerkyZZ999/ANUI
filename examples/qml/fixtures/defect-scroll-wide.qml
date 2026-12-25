// A fault on purpose: `anui validate` must find it.
import QtQuick
import "../anui" as Anui

// The scrolling area has no ID. It only scrolls up and down, so the end of the line is lost.
Item {
    Flickable {
        width: 160
        height: 60
        contentHeight: 200
        clip: true

        Text {
            objectName: "culprit"
            textFormat: Text.PlainText
            text: "Connected accounts and privacy settings"
            font: Anui.Theme.textBody
            color: Anui.Theme.colorText
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
    }
}
