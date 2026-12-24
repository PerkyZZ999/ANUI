import QtQuick
import QtQuick.Controls.Basic as Basic

// `text` is the visible label and the accessible name.
Basic.CheckBox {
    id: control

    implicitHeight: Theme.sizeControl
    padding: 0
    spacing: Theme.spaceSm
    font: Theme.textBody
    opacity: enabled ? 1 : 0.5
    // Qt would drop each "&" from the name.
    Accessible.name: text

    indicator: Rectangle {
        anchors.verticalCenter: parent.verticalCenter
        width: Theme.sizeIndicator
        height: Theme.sizeIndicator
        radius: Theme.radiusSm
        color: control.checked ? Theme.colorAccent : Theme.colorControl
        border.width: control.checked ? 0 : 1
        border.color: Theme.colorControlBorder

        Icon {
            anchors.centerIn: parent
            width: 12
            height: 12
            visible: control.checked
            name: "check"
            color: Theme.colorOnAccent
        }
        FocusRing {
            visible: control.visualFocus
        }
    }
    contentItem: Text {
        textFormat: Text.PlainText
        leftPadding: control.indicator.width + control.spacing
        text: control.text
        font: control.font
        color: Theme.colorText
        verticalAlignment: Text.AlignVCenter
    }
}
