pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic as Basic

// Items get the ID `<objectName>-item-<value>`.
Rectangle {
    id: sidebar

    // Accessible name, such as "Settings sections".
    required property string label
    // List of { value, label, icon }.
    required property var items
    property string value
    // Show only the icons, for narrow windows.
    property bool compact: false

    signal valueSelected(string value)

    implicitWidth: compact ? Theme.sizeControl + 2 * Theme.spaceSm + 1 : 192
    color: Theme.colorSurface
    Accessible.role: Accessible.PageTabList
    Accessible.name: label

    // The arrows move the selection and the focus together. Only the selected item is in the Tab order.
    function step(by) {
        const at = items.findIndex(i => i.value === value);
        const next = (at + by + items.length) % items.length;
        valueSelected(items[next].value);
        list.itemAt(next).forceActiveFocus(Qt.TabFocusReason);
    }

    Rectangle {
        anchors.right: parent.right
        width: 1
        height: parent.height
        color: Theme.colorBorder
    }
    Column {
        x: Theme.spaceSm
        y: Theme.spaceSm
        width: parent.width - 2 * Theme.spaceSm - 1
        spacing: Theme.spaceXs

        Repeater {
            id: list

            model: sidebar.items

            Basic.AbstractButton {
                id: item

                required property var modelData
                readonly property bool current: sidebar.value === modelData.value

                objectName: sidebar.objectName + "-item-" + modelData.value
                width: parent.width
                height: Theme.sizeControl
                text: modelData.label
                activeFocusOnTab: current
                onClicked: sidebar.valueSelected(modelData.value)
                Keys.onUpPressed: sidebar.step(-1)
                Keys.onDownPressed: sidebar.step(1)
                Accessible.role: Accessible.PageTab
                Accessible.name: text
                Accessible.selected: current

                Hint {
                    visible: sidebar.compact && item.hovered
                    text: item.text
                }

                Rectangle {
                    anchors.fill: parent
                    radius: Theme.radiusMd
                    color: item.current ? Theme.colorSelected : item.hovered ? Theme.colorControlHover : "transparent"
                    border.width: item.visualFocus ? Theme.focusWidth : 0
                    border.color: Theme.colorFocus
                }
                Icon {
                    x: sidebar.compact ? (item.width - width) / 2 : Theme.spaceSm
                    anchors.verticalCenter: parent.verticalCenter
                    name: item.modelData.icon
                    color: item.current ? Theme.colorText : Theme.colorTextMuted
                }
                Text {
                    visible: !sidebar.compact
                    textFormat: Text.PlainText
                    x: 2 * Theme.spaceSm + Theme.sizeIcon
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width - x - Theme.spaceSm
                    text: item.text
                    elide: Text.ElideRight
                    font: Theme.textLabel
                    color: item.current ? Theme.colorText : Theme.colorTextMuted
                }
            }
        }
    }
}
