import QtQuick
import QtQuick.Controls.Basic as Basic
import ".."
import "../anui" as Anui

// Qt's own popup, without an ID. It covers the controls behind it.
Column {
    spacing: Anui.Theme.spaceMd

    Status {
        text: "Two files"
    }
    Anui.Button {
        objectName: "open"
        text: "Delete files"
        onClicked: confirm.open()
    }
    Anui.Button {
        objectName: "other"
        text: "Rename"
    }
    Basic.Popup {
        id: confirm

        parent: Basic.Overlay.overlay
        padding: Anui.Theme.spaceXl
        modal: true
        focus: true
        background: Rectangle {
            color: Anui.Theme.colorSurfaceRaised
        }

        Row {
            spacing: Anui.Theme.spaceSm

            Anui.Button {
                objectName: "cancel"
                text: "Cancel"
                onClicked: confirm.close()
            }
            Anui.Button {
                objectName: "delete"
                variant: "danger"
                text: "Delete"
                onClicked: confirm.close()
            }
        }
    }
}
