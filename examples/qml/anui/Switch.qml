import QtQuick
import QtQuick.Controls.Basic as Basic

Basic.Switch {
    id: control

    // Accessible name. Show the same text in a Label.
    required property string label

    implicitWidth: 36
    implicitHeight: 20
    padding: 0
    opacity: enabled ? 1 : 0.5
    // Qt reports a check box by default.
    Accessible.role: Accessible.Switch
    Accessible.name: label

    contentItem: Item {}
    indicator: Rectangle {
        width: 36
        height: 20
        radius: 10
        color: control.checked ? Theme.colorAccent : Theme.colorControl
        border.width: 1
        border.color: control.checked ? Theme.colorAccent : Theme.colorControlBorder

        Rectangle {
            x: control.checked ? 19 : 3
            y: 3
            width: 14
            height: 14
            radius: 7
            color: control.checked ? Theme.colorOnAccent : Theme.colorControlBorder

            Behavior on x {
                NumberAnimation {
                    duration: Theme.motionFast
                }
            }
        }
        FocusRing {
            visible: control.visualFocus
        }
    }
}
