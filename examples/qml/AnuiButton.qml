import QtQuick
import QtQuick.Controls.Basic

Button {
    id: control

    implicitHeight: 36
    leftPadding: 16
    rightPadding: 16

    // Qt activates buttons with Space only; the other targets also accept Enter.
    Keys.onReturnPressed: click()
    Keys.onEnterPressed: click()

    contentItem: Text {
        text: control.text
        color: "#FFFFFF"
        font.weight: Font.Medium
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
    }
    background: Rectangle {
        radius: 6
        color: "#4169E1"

        Rectangle {
            visible: control.visualFocus
            anchors.fill: parent
            anchors.margins: -4
            radius: 10
            color: "transparent"
            border.width: 2
            border.color: "#4169E1"
        }
    }
}
