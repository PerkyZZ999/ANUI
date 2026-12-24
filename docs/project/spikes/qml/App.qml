import QtQuick
import QtQuick.Controls.Basic
Rectangle {
    id: root
    objectName: "root"
    property bool dark: true
    property bool defect: false
    property bool saved: false
    width: 640; height: 400
    color: dark ? "#0C0D10" : "#FAFAFA"
    Rectangle {
        objectName: "card"
        width: 320; height: col.implicitHeight + 32; radius: 8
        anchors.centerIn: parent
        color: root.dark ? "#15171C" : "#FFFFFF"
        Accessible.role: Accessible.Grouping
        Accessible.name: "Preferences"
        Column {
            id: col
            objectName: "column"
            x: 16; y: 16; width: 288; spacing: 16
            Text { objectName: "title"; text: "Preferences"; font.pixelSize: 18; color: root.dark ? "#F4F4F5" : "#17181C" }
            Text { objectName: "status"; text: root.defect ? "Unsaved changes in appearance, notifications and keyboard shortcuts" : root.saved ? "Saved" : "Unsaved changes"; font.pixelSize: 14; color: root.dark ? "#F4F4F5" : "#17181C" }
            Button {
                id: save
                objectName: "save"
                text: "Save changes"
                width: parent.width; height: 36
                onClicked: root.saved = true
                contentItem: Text { text: save.text; color: "#FFFFFF"; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                background: Rectangle { radius: 6; color: "#4169E1"; border.width: save.visualFocus ? 2 : 0; border.color: "#F4F4F5" }
            }
        }
    }
}
