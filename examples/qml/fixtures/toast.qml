import QtQuick
import "../anui" as Anui

Item {
    id: fixture

    property string message: ""
    property string shown: "Settings saved"

    Anui.Button {
        objectName: "save"
        variant: "primary"
        text: "Save"
        onClicked: fixture.message = fixture.shown
    }
    Anui.Toast {
        objectName: "saved"
        kind: "success"
        message: fixture.message
        duration: 3000
        onDismissed: fixture.message = ""
    }
}
