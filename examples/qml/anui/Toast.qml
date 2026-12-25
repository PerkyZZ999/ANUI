import QtQuick

// Shown while `message` is not empty. Clear it in onDismissed.
// Not a Popup: Tab cannot enter one from outside, so the keyboard could not dismiss it.
Item {
    id: toast

    property string message: ""
    // info, success or danger
    property string kind: "info"
    // Milliseconds until it closes. The time stops while the pointer or focus is on it.
    property int duration: 5000

    signal dismissed

    visible: false
    onMessageChanged: {
        if (message === "")
            return;
        panel.Accessible.announce(message, kind === "danger" ? Accessible.Assertive : Accessible.Polite);
        timer.restart();
    }

    Timer {
        id: timer

        interval: toast.duration
        running: panel.visible && !hover.hovered && !dismiss.activeFocus
        onTriggered: toast.dismissed()
    }

    Rectangle {
        id: panel

        objectName: toast.objectName
        // In the corner of the window, above the page and below dialogs.
        parent: toast.Window.contentItem ?? toast
        x: parent.width - width - Theme.spaceXl
        y: parent.height - height - Theme.spaceXl
        z: 1000
        visible: toast.message !== ""
        width: row.implicitWidth + Theme.spaceMd + Theme.spaceXs
        height: row.implicitHeight + 2 * Theme.spaceXs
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
                width: Math.min(implicitWidth, 300, panel.parent.width - 132)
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
