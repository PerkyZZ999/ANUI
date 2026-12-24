import QtQuick
import QtQuick.Controls.Basic as Basic

// Shown while `message` is not empty. Clear it in onDismissed.
Basic.Popup {
    id: toast

    property string message: ""
    // info, success or danger
    property string kind: "info"
    // Milliseconds until it closes. The time stops while the pointer or focus is on it.
    property int duration: 5000

    signal dismissed

    parent: Basic.Overlay.overlay
    x: parent ? parent.width - width - Theme.spaceXl : 0
    y: parent ? parent.height - height - Theme.spaceXl : 0
    padding: 0
    modal: false
    focus: false
    closePolicy: Basic.Popup.NoAutoClose
    visible: message !== ""
    onMessageChanged: {
        if (message === "")
            return;
        panel.Accessible.announce(message, kind === "danger" ? Accessible.Assertive : Accessible.Polite);
        timer.restart();
    }

    Timer {
        id: timer

        interval: toast.duration
        running: toast.visible && !hover.hovered && !dismiss.activeFocus
        onTriggered: toast.dismissed()
    }

    background: Item {}
    contentItem: Rectangle {
        id: panel

        objectName: toast.objectName
        implicitWidth: row.implicitWidth + Theme.spaceMd + Theme.spaceXs
        implicitHeight: row.implicitHeight + 2 * Theme.spaceXs
        radius: Theme.radiusLg
        color: Theme.colorSurfaceRaised
        border.width: 1
        border.color: Theme.colorBorder
        Accessible.role: toast.kind === "danger" ? Accessible.AlertMessage : Accessible.Notification
        Accessible.name: toast.message

        HoverHandler {
            id: hover
        }
        Row {
            id: row

            x: Theme.spaceMd
            y: Theme.spaceXs
            spacing: Theme.spaceSm

            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: toast.kind === "danger" ? "triangle-alert" : toast.kind === "success" ? "check" : "info"
                color: toast.kind === "danger" ? Theme.colorDangerText : toast.kind === "success" ? Theme.colorSuccessText : Theme.colorAccentText
            }
            Text {
                textFormat: Text.PlainText
                anchors.verticalCenter: parent.verticalCenter
                // As wide as the text, up to 384 for the whole message, and never wider than the window.
                width: Math.min(implicitWidth, 300, (toast.parent?.width ?? 384) - 132)
                wrapMode: Text.Wrap
                text: toast.message
                font: Theme.textBody
                lineHeight: Theme.textBodyLine
                lineHeightMode: Text.FixedHeight
                color: Theme.colorText
            }
            IconButton {
                id: dismiss

                objectName: toast.objectName + "-dismiss"
                anchors.verticalCenter: parent.verticalCenter
                iconName: "x"
                label: qsTr("Dismiss")
                onClicked: toast.dismissed()
            }
        }
    }
}
