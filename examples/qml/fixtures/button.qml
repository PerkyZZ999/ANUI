import QtQuick
import ".."
import "../anui" as Anui

Column {
    id: fixture

    property bool inert: false
    property int count: 0

    spacing: Anui.Theme.spaceLg

    Status {
        text: "Pressed " + fixture.count
    }
    Anui.Button {
        objectName: "save"
        variant: "primary"
        text: "Save"
        onClicked: if (!fixture.inert) fixture.count += 1
    }
}
