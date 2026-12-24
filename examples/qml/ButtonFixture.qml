import QtQuick

Column {
    id: fixture

    property bool inert: false
    property int count: 0

    spacing: 16

    Text {
        objectName: "status"
        text: "Pressed " + fixture.count
        color: "#F4F4F5"
        Accessible.role: Accessible.Notification
        Accessible.name: text
    }
    AnuiButton {
        objectName: "save"
        text: "Save"
        onClicked: if (!fixture.inert) fixture.count += 1
    }
}
