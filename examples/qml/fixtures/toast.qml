import QtQuick
import "../anui" as Anui

Item {
    id: fixture

    property string message: ""

    Anui.Button {
        objectName: "save"
        variant: "primary"
        text: "Save"
        onClicked: fixture.message = "Settings saved"
    }
    Anui.Toast {
        objectName: "saved"
        kind: "success"
        message: fixture.message
        duration: 3000
        onDismissed: fixture.message = ""
    }
}
