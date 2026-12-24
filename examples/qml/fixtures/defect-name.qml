// A fault on purpose: `anui validate` must find it.
import QtQuick
import "../anui" as Anui

Item {
    Rectangle {
        objectName: "culprit"
        width: 36
        height: 36
        radius: Anui.Theme.radiusMd
        color: Anui.Theme.colorAccent
        activeFocusOnTab: true
        Accessible.role: Accessible.Button
    }
}
