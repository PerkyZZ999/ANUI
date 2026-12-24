import QtQuick
import "anui" as Anui

Rectangle {
    id: root
    objectName: "root"

    property string fixture: "button"
    property string theme: "dark"

    color: Anui.Theme.colorCanvas
    Component.onCompleted: Anui.Theme.theme = theme

    Loader {
        anchors.fill: parent
        // The settings application brings its own margins.
        anchors.margins: root.fixture === "settings" ? 0 : Anui.Theme.spaceXl
        focus: true
        source: "fixtures/" + root.fixture + ".qml"
    }
}
