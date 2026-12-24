import QtQuick

// Keyboard focus indicator around its parent.
Rectangle {
    anchors.fill: parent
    anchors.margins: -(Theme.focusOffset + Theme.focusWidth)
    radius: ((parent as Rectangle)?.radius ?? 0) - anchors.margins
    color: "transparent"
    border.width: Theme.focusWidth
    border.color: Theme.colorFocus
}
