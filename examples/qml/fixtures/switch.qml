import QtQuick
import ".."
import "../anui" as Anui

Column {
    id: fixture

    property bool sounds: false

    spacing: Anui.Theme.spaceLg

    Status {
        text: "Sounds " + (fixture.sounds ? "on" : "off")
    }
    Anui.Switch {
        objectName: "sounds"
        label: "Sounds"
        checked: fixture.sounds
        onToggled: fixture.sounds = checked
    }
    Anui.Switch {
        objectName: "locked"
        label: "Security alerts"
        checked: true
        enabled: false
    }
}
