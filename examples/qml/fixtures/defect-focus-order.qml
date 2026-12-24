// A fault on purpose: `anui validate` must find it.
import QtQuick
import "../anui" as Anui

Item {
    Anui.Button {
        objectName: "read-last"
        y: 60
        text: "Continue"
    }
    Anui.Button {
        objectName: "culprit"
        text: "Back"
    }
}
