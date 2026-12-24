import QtQuick
import QtQuick.Controls.Basic as Basic

Basic.Button {
    id: control

    // Name of an icon in Icon.qml.
    required property string iconName
    // Accessible name. Required, because the icon says nothing to a screen reader.
    required property string label
    // secondary or ghost
    property string variant: "ghost"

    implicitWidth: Theme.sizeControl
    implicitHeight: Theme.sizeControl
    padding: 0
    opacity: enabled ? 1 : 0.5
    Accessible.name: label

    // Qt activates buttons with Space only; the other targets also accept Enter.
    Keys.onReturnPressed: click()
    Keys.onEnterPressed: click()

    // The shared tool tip would read the label as rich text.
    Basic.ToolTip {
        visible: control.hovered
        delay: 600
        padding: Theme.spaceSm
        contentItem: Text {
            textFormat: Text.PlainText
            text: control.label
            font: Theme.textCaption
            color: Theme.colorText
        }
        background: Rectangle {
            radius: Theme.radiusSm
            color: Theme.colorSurfaceRaised
            border.width: 1
            border.color: Theme.colorBorder
        }
    }

    contentItem: Item {
        Icon {
            anchors.centerIn: parent
            name: control.iconName
        }
    }
    background: Rectangle {
        radius: Theme.radiusMd
        border.width: control.variant === "secondary" ? 1 : 0
        border.color: Theme.colorControlBorder
        color: control.hovered ? Theme.colorControlHover : control.variant === "secondary" ? Theme.colorControl : "transparent"

        FocusRing {
            visible: control.visualFocus
        }
    }
}
