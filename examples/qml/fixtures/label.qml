import QtQuick
import ".."
import "../anui" as Anui

Column {
    id: fixture

    property string name: ""
    property bool sounds: false

    spacing: Anui.Theme.spaceLg

    Status {
        text: fixture.name + ", sounds " + (fixture.sounds ? "on" : "off")
    }
    Anui.Label {
        objectName: "name-label"
        text: "Name"
        control: nameField
    }
    Anui.TextField {
        id: nameField

        objectName: "name"
        width: fixture.width
        label: "Name"
        text: fixture.name
        onTextEdited: fixture.name = text
    }
    Anui.Label {
        objectName: "sounds-label"
        text: "Sounds"
        control: soundsSwitch
    }
    Anui.Switch {
        id: soundsSwitch

        objectName: "sounds"
        label: "Sounds"
        checked: fixture.sounds
        onToggled: fixture.sounds = checked
    }
}
