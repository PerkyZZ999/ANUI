import QtQuick
import ".."
import "../anui" as Anui

Column {
    id: fixture


    spacing: Anui.Theme.spaceLg

    Status {
        text: "Theme " + Anui.Theme.theme
    }
    Anui.Button {
        objectName: "toggle"
        text: "Switch theme"
        onClicked: Anui.Theme.theme = Anui.Theme.theme === "dark" ? "light" : "dark"
    }
}
