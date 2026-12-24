import QtQuick
import "anui" as Anui

Column {
    spacing: Anui.Theme.spaceLg

    Text {
        objectName: "status"
        text: "Theme " + Anui.Theme.theme
        font: Anui.Theme.textBody
        color: Anui.Theme.colorText
        Accessible.role: Accessible.Notification
        Accessible.name: text
    }
    Anui.Button {
        objectName: "toggle"
        text: "Switch theme"
        onClicked: Anui.Theme.theme = Anui.Theme.theme === "dark" ? "light" : "dark"
    }
}
