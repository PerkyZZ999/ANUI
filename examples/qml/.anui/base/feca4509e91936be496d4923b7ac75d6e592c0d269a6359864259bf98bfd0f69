import QtQuick
import QtQuick.Controls.Basic as Basic

Basic.Button {
    id: control

    // primary, secondary, ghost or danger
    property string variant: "secondary"
    readonly property bool filled: variant === "primary" || variant === "danger"

    implicitHeight: Theme.sizeControl
    leftPadding: Theme.spaceLg
    rightPadding: Theme.spaceLg
    font: Theme.textLabel
    opacity: enabled ? 1 : 0.5
    // Qt would drop each "&" from the name.
    Accessible.name: text

    // Qt activates buttons with Space only; the other targets also accept Enter.
    Keys.onReturnPressed: click()
    Keys.onEnterPressed: click()

    contentItem: Text {
        textFormat: Text.PlainText
        text: control.text
        font: control.font
        color: control.filled ? Theme.colorOnAccent : Theme.colorText
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
    }
    background: Rectangle {
        radius: Theme.radiusMd
        border.width: control.variant === "secondary" ? 1 : 0
        border.color: Theme.colorControlBorder
        color: {
            switch (control.variant) {
            case "primary":
                return control.hovered ? Theme.colorAccentHover : Theme.colorAccent;
            case "danger":
                return Theme.colorDanger;
            case "ghost":
                return control.hovered ? Theme.colorControlHover : "transparent";
            default:
                return control.hovered ? Theme.colorControlHover : Theme.colorControl;
            }
        }

        FocusRing {
            visible: control.visualFocus
        }
    }
}
