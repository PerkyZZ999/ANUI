import QtQuick

Rectangle {
    id: root
    objectName: "root"

    property string fixture: "button"
    property string theme: "dark"

    color: "#0C0D10"

    Loader {
        anchors.fill: parent
        anchors.margins: 24
        focus: true
        source: root.fixture.charAt(0).toUpperCase() + root.fixture.slice(1) + "Fixture.qml"
    }
}
