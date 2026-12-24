// A fault on purpose: `anui validate` must find it.
import QtQuick
import "../anui" as Anui

Item {
    Text {
        objectName: "culprit"
        text: "Unsaved changes in appearance, notifications, keyboard shortcuts, connected accounts and privacy"
        font: Anui.Theme.textBody
        color: Anui.Theme.colorText
        width: 160
        elide: Text.ElideRight
        Accessible.role: Accessible.StaticText
        Accessible.name: text
    }
}
