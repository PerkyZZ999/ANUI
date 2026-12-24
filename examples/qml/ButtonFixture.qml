import QtQuick
import "anui" as Anui

Column {
    id: fixture

    property bool inert: false
    property int count: 0

    spacing: Anui.Theme.spaceLg

    Text {
        objectName: "status"
        text: "Pressed " + fixture.count
        font: Anui.Theme.textBody
        color: Anui.Theme.colorText
        Accessible.role: Accessible.Notification
        Accessible.name: text
    }
    Anui.Button {
        objectName: "save"
        variant: "primary"
        text: "Save"
        onClicked: if (!fixture.inert) fixture.count += 1
    }
}
