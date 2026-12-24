pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls.Basic as Basic

// Options get the ID `<objectName>-option-<value>`.
Basic.ComboBox {
    id: control

    // Accessible name. Show the same text in a Label.
    required property string label
    // List of { value, label }.
    required property var options
    property string value

    signal valueSelected(string value)

    implicitWidth: 240
    implicitHeight: Theme.sizeControl
    leftPadding: Theme.spaceMd
    rightPadding: Theme.spaceMd
    model: options
    textRole: "label"
    valueRole: "value"
    currentIndex: options.findIndex(o => o.value === value)
    font: Theme.textBody
    opacity: enabled ? 1 : 0.5
    Accessible.name: label
    Accessible.expandable: true
    Accessible.expanded: popup.visible
    onActivated: index => valueSelected(options[index].value)

    // Qt changes the value with the arrows while closed. Open the list instead, as elsewhere.
    function openWith(event) {
        event.accepted = !popup.visible;
        if (!popup.visible)
            popup.open();
    }
    Keys.onDownPressed: event => openWith(event)
    Keys.onUpPressed: event => openWith(event)
    Keys.onReturnPressed: event => openWith(event)
    Keys.onEnterPressed: event => openWith(event)

    contentItem: Text {
        textFormat: Text.PlainText
        text: control.displayText
        font: control.font
        color: Theme.colorText
        elide: Text.ElideRight
        verticalAlignment: Text.AlignVCenter
    }
    indicator: Icon {
        x: control.width - width - control.rightPadding
        anchors.verticalCenter: parent.verticalCenter
        name: "chevron-down"
    }
    background: Rectangle {
        radius: Theme.radiusMd
        color: control.hovered ? Theme.colorControlHover : Theme.colorControl
        border.width: 1
        border.color: Theme.colorControlBorder

        FocusRing {
            visible: control.visualFocus
        }
    }
    delegate: Basic.ItemDelegate {
        id: option

        required property var modelData
        required property int index

        objectName: control.objectName + "-option-" + modelData.value
        width: ListView.view.width
        height: Theme.sizeControl
        leftPadding: Theme.spaceSm
        rightPadding: Theme.spaceSm
        text: modelData.label
        font: control.font
        highlighted: control.highlightedIndex === index
        Accessible.role: Accessible.ListItem
        Accessible.name: text
        Accessible.selected: control.currentIndex === index

        contentItem: Text {
            textFormat: Text.PlainText
            text: option.text
            font: option.font
            color: Theme.colorText
            verticalAlignment: Text.AlignVCenter
        }
        background: Rectangle {
            radius: Theme.radiusSm
            color: option.highlighted ? Theme.colorSelected : "transparent"

            Icon {
                anchors.right: parent.right
                anchors.rightMargin: Theme.spaceSm
                anchors.verticalCenter: parent.verticalCenter
                visible: control.currentIndex === option.index
                name: "check"
            }
        }
    }
    popup: Basic.Popup {
        y: control.height + 4
        width: control.width
        // A long list scrolls instead of leaving the window. The margin also moves it up when space is short.
        height: Math.min(implicitHeight, (Basic.Overlay.overlay?.height ?? Infinity) - 2 * margins)
        margins: Theme.spaceSm
        padding: Theme.spaceXs

        contentItem: ListView {
            objectName: control.objectName + "-listbox"
            implicitHeight: contentHeight
            clip: true
            boundsBehavior: Flickable.StopAtBounds
            highlightMoveDuration: 0
            model: control.delegateModel
            currentIndex: control.highlightedIndex
            Accessible.role: Accessible.List
            Accessible.name: control.label
        }
        background: Rectangle {
            radius: Theme.radiusMd
            color: Theme.colorSurfaceRaised
            border.width: 1
            border.color: Theme.colorControlBorder
        }
    }
}
