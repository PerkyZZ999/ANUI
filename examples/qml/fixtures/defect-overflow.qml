// A fault on purpose: `anui validate` must find it.
import QtQuick
import "../anui" as Anui

Item {
    Anui.Card {
        objectName: "card"
        title: "Preferences"
        width: 320

        Text {
            objectName: "culprit"
            text: "Unsaved changes in appearance, notifications, keyboard shortcuts, connected accounts and privacy"
            font: Anui.Theme.textBody
            color: Anui.Theme.colorText
            Accessible.role: Accessible.StaticText
            Accessible.name: text
        }
    }
}
