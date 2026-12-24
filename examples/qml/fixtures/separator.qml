import QtQuick
import ".."
import "../anui" as Anui

Column {
    id: fixture

    spacing: Anui.Theme.spaceLg

    Status {
        text: "Above"
    }
    Anui.Separator {
        objectName: "line"
        width: fixture.width
    }
    Row {
        height: 40
        spacing: Anui.Theme.spaceLg

        Status {
            objectName: ""
            text: "Left"
        }
        Anui.Separator {
            objectName: "divider"
            orientation: Qt.Vertical
            height: parent.height
        }
        Status {
            objectName: ""
            text: "Right"
        }
    }
}
