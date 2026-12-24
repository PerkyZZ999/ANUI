// A fault on purpose: `anui validate` must find it.
import QtQuick
import "../anui" as Anui

Item {
    Text {
        objectName: "culprit"
        text: "Last saved an hour ago"
        font: Anui.Theme.textBody
        color: Anui.Theme.colorControlBorder
        Accessible.role: Accessible.StaticText
        Accessible.name: text
    }
}
