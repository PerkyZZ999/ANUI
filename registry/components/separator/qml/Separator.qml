import QtQuick

Rectangle {
    property int orientation: Qt.Horizontal

    implicitWidth: orientation === Qt.Vertical ? 1 : 100
    implicitHeight: orientation === Qt.Vertical ? 100 : 1
    color: Theme.colorBorder
    Accessible.role: Accessible.Separator
}
