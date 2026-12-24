import QtQuick
import QtQuick.Controls.Basic as Basic

// Named TextField, because QtQuick itself has a TextInput.
Basic.TextField {
    id: control

    // Accessible name. Show the same text in a Label.
    required property string label
    // Shown below the field, announced, and marks the field as invalid.
    property string error: ""
    readonly property real errorHeight: error === "" ? 0 : Theme.spaceXs + message.height

    implicitWidth: 240
    implicitHeight: Theme.sizeControl + errorHeight
    bottomInset: errorHeight
    bottomPadding: errorHeight
    topPadding: 0
    leftPadding: Theme.spaceMd
    rightPadding: Theme.spaceMd
    verticalAlignment: TextInput.AlignVCenter
    font: Theme.textBody
    color: Theme.colorText
    placeholderTextColor: Theme.colorTextMuted
    selectionColor: Theme.colorAccent
    selectedTextColor: Theme.colorOnAccent
    selectByMouse: true
    opacity: enabled ? 1 : 0.5
    Accessible.name: label
    Accessible.description: error

    background: Rectangle {
        radius: Theme.radiusMd
        color: Theme.colorControl
        border.width: 1
        border.color: control.error === "" ? Theme.colorControlBorder : Theme.colorDangerText

        FocusRing {
            visible: control.activeFocus
        }
    }

    Text {
        id: message

        objectName: control.objectName + "-error"
        textFormat: Text.PlainText
        anchors.bottom: parent.bottom
        visible: control.error !== ""
        width: parent.width
        text: control.error
        wrapMode: Text.Wrap
        font: Theme.textCaption
        color: Theme.colorDangerText
        Accessible.role: Accessible.AlertMessage
        Accessible.name: text
    }
}
