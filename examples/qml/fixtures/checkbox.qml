import QtQuick
import ".."
import "../anui" as Anui

Column {
    id: fixture

    property bool updates: false

    spacing: Anui.Theme.spaceLg

    Status {
        text: "Updates " + (fixture.updates ? "on" : "off")
    }
    Anui.Checkbox {
        objectName: "updates"
        text: "Send updates"
        checked: fixture.updates
        onToggled: fixture.updates = checked
    }
    Anui.Checkbox {
        objectName: "locked"
        text: "Required notices"
        checked: true
        enabled: false
    }
}
