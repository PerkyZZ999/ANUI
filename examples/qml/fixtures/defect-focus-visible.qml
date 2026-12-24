// A fault on purpose: `anui validate` must find it.
import QtQuick
import QtQuick.Controls.Basic as Basic
import "../anui" as Anui

Row {
    spacing: Anui.Theme.spaceLg

    Anui.Button {
        objectName: "fine"
        text: "Fine"
    }
    Basic.Button {
        id: plain

        objectName: "culprit"
        text: "No ring"
        height: Anui.Theme.sizeControl
        contentItem: Text {
            text: plain.text
            font: Anui.Theme.textLabel
            color: Anui.Theme.colorOnAccent
            verticalAlignment: Text.AlignVCenter
        }
        background: Rectangle {
            radius: Anui.Theme.radiusMd
            color: Anui.Theme.colorAccent
        }
    }
}
