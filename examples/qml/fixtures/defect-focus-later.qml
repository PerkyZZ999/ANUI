// A fault on purpose: `anui validate` must find it. It is only in the view behind the button.
import QtQuick
import "../anui" as Anui

Item {
    id: fixture

    property bool open: false

    Anui.Button {
        objectName: "open"
        visible: !fixture.open
        text: "Edit"
        onClicked: fixture.open = true
    }
    Anui.Button {
        objectName: "read-last"
        visible: fixture.open
        x: 120
        text: "Save"
    }
    Anui.Button {
        objectName: "culprit"
        visible: fixture.open
        text: "Cancel"
    }
}
