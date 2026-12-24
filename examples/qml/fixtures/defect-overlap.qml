// A fault on purpose: `anui validate` must find it.
import QtQuick
import "../anui" as Anui

Row {
    spacing: -40

    Anui.Button {
        objectName: "first"
        text: "First action"
    }
    Anui.Button {
        objectName: "culprit"
        text: "Second action"
    }
}
