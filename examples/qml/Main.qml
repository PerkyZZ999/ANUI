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
        anchors.margins: Anui.Theme.spaceXl
        focus: true
        source: root.fixture.charAt(0).toUpperCase() + root.fixture.slice(1) + "Fixture.qml"
    }
}
