import QtQuick
import ".."
import "../anui" as Anui

Column {
    id: fixture

    property int count: 0

    spacing: Anui.Theme.spaceLg

    Status {
        text: "Pressed " + fixture.count
    }
    Anui.IconButton {
        objectName: "close"
        iconName: "x"
        label: "Close"
        variant: "secondary"
        onClicked: fixture.count += 1
    }
    Anui.IconButton {
        objectName: "off"
        iconName: "settings"
        label: "Settings"
        enabled: false
        onClicked: fixture.count = 100
    }
}
