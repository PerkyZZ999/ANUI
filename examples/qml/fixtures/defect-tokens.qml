// A fault on purpose: `anui validate` must find it.
import QtQuick
import "../anui" as Anui

Item {
    Text {
        objectName: "culprit"
        text: "Off the palette"
        font.family: Anui.Theme.fontSans
        font.pixelSize: 15
        color: "#FFC0CB"
        Accessible.role: Accessible.StaticText
        Accessible.name: text
    }
}
