import QtQuick
import ".."
import "../anui" as Anui

Column {
    id: fixture

    property string status: "Waiting"

    spacing: Anui.Theme.spaceLg

    Status {
        text: fixture.status
    }
    Anui.Button {
        objectName: "open"
        text: "Delete project"
        onClicked: {
            confirm.result = "Closed";
            confirm.open();
        }
    }
    Anui.Dialog {
        id: confirm

        property string result

        objectName: "confirm"
        title: "Delete project?"
        description: "All 12 files are removed. This cannot be undone."
        onClosed: fixture.status = result
        actions: [
            Anui.Button {
                objectName: "cancel"
                text: "Cancel"
                onClicked: confirm.close()
            },
            Anui.Button {
                objectName: "delete"
                variant: "danger"
                text: "Delete"
                onClicked: {
                    confirm.result = "Deleted";
                    confirm.close();
                }
            }
        ]
    }
}
