import QtQuick
import QtQuick.Controls.Basic

Item {
    id: root

    property string message: ""

    Rectangle {
        anchors.fill: parent
        color: "white"
    }
    Column {
        x: 32
        y: 32
        spacing: 16

        Text {
            text: "Profile"
            font.pixelSize: 20
            font.bold: true
        }
        Text {
            text: "Your profile is visible to everyone in the workspace, including guests who were invited to a single project, until you choose to hide it."
            font.pixelSize: 14
        }
        Text {
            text: "Display name"
            font.pixelSize: 14
        }
        TextField {
            width: 288
            text: "Ada Lovelace"
            Accessible.name: "Display name"
        }
        Row {
            spacing: 12

            Button {
                id: save

                text: "Save profile"
                onClicked: root.message = "Profile saved"
                contentItem: Text {
                    text: save.text
                    color: "white"
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                }
                background: Rectangle {
                    implicitWidth: 120
                    implicitHeight: 36
                    radius: 4
                    color: "#1d4ed8"
                }
            }
            Button {
                id: remove

                onClicked: root.message = "Profile deleted"
                contentItem: Item {
                    Rectangle {
                        anchors.centerIn: parent
                        width: 14
                        height: 2
                        color: "#111827"
                    }
                }
                background: Rectangle {
                    implicitWidth: 36
                    implicitHeight: 36
                    radius: 4
                    border.width: remove.visualFocus ? 3 : 1
                    border.color: remove.visualFocus ? "#1d4ed8" : "#6b7280"
                }
            }
        }
        Text {
            text: "Last saved an hour ago"
            font.pixelSize: 14
            color: "#d1d5db"
        }
        Text {
            text: root.message
            font.pixelSize: 14
        }
    }
}
