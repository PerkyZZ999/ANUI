import QtQuick
import QtQuick.Controls.Basic as Basic
import QtQuick.Layouts

// Call open() and close(). `closed` reports every way of closing.
Basic.Popup {
    id: dialog

    required property string title
    property string description: ""
    default property alias content: body.data
    // Buttons at the end. Put the safe choice first: it gets the focus when nothing precedes it.
    property alias actions: buttons.data

    parent: Basic.Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(420, parent ? parent.width - 32 : 420)
    height: Math.min(implicitHeight, parent ? parent.height - 32 : Infinity)
    padding: 0
    modal: true
    focus: true
    closePolicy: Basic.Popup.CloseOnEscape | Basic.Popup.CloseOnPressOutside
    onOpened: panel.nextItemInFocusChain().forceActiveFocus(Qt.TabFocusReason)

    Basic.Overlay.modal: Rectangle {
        color: Theme.colorScrim
    }
    background: Item {}
    contentItem: Rectangle {
        id: panel

        objectName: dialog.objectName
        implicitHeight: column.implicitHeight + 2 * Theme.spaceXl
        radius: Theme.radiusLg
        color: Theme.colorSurfaceRaised
        border.width: 1
        border.color: Theme.colorBorder
        Accessible.role: Accessible.Dialog
        Accessible.name: dialog.title
        Accessible.description: dialog.description

        ColumnLayout {
            id: column

            x: Theme.spaceXl
            y: Theme.spaceXl
            width: panel.width - 2 * Theme.spaceXl
            height: panel.height - 2 * Theme.spaceXl
            spacing: Theme.spaceLg

            Column {
                Layout.fillWidth: true
                Layout.rightMargin: Theme.sizeControl
                spacing: Theme.spaceSm

                Text {
                    objectName: dialog.objectName + "-title"
                    textFormat: Text.PlainText
                    width: parent.width
                    text: dialog.title
                    wrapMode: Text.Wrap
                    font: Theme.textTitle
                    lineHeight: Theme.textTitleLine
                    lineHeightMode: Text.FixedHeight
                    color: Theme.colorText
                    Accessible.role: Accessible.Heading
                    Accessible.name: text
                }
                Text {
                    objectName: dialog.objectName + "-description"
                    textFormat: Text.PlainText
                    width: parent.width
                    visible: text !== ""
                    text: dialog.description
                    wrapMode: Text.Wrap
                    font: Theme.textBody
                    lineHeight: Theme.textBodyLine
                    lineHeightMode: Text.FixedHeight
                    color: Theme.colorTextMuted
                    Accessible.role: Accessible.StaticText
                    Accessible.name: text
                }
            }
            // Only the content scrolls. The padding leaves room for focus rings, which would be cut off.
            Flickable {
                id: view

                // Bring the focused element into view, as the other targets do.
                function reveal() {
                    let item = body.Window.activeFocusItem;
                    let inside = item;
                    while (inside && inside !== body)
                        inside = inside.parent;
                    if (!inside)
                        return;
                    const top = item.mapToItem(contentItem, 0, 0).y - Theme.spaceXs;
                    const bottom = top + item.height + 2 * Theme.spaceXs;
                    contentY = Math.max(Math.min(contentY, top), bottom - height);
                }

                objectName: dialog.objectName + "-content"
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.margins: -Theme.spaceXs
                visible: body.children.length > 0
                implicitHeight: contentHeight
                contentHeight: body.implicitHeight + 2 * Theme.spaceXs
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                // Content that scrolls takes the focus, so that the keyboard can scroll it.
                activeFocusOnTab: contentHeight > height
                Accessible.role: Accessible.Grouping
                Accessible.name: dialog.title
                Keys.onUpPressed: contentY = Math.max(0, contentY - Theme.sizeControl)
                Keys.onDownPressed: contentY = Math.min(contentHeight - height, contentY + Theme.sizeControl)
                Keys.onPressed: event => {
                    const page = height - Theme.sizeControl;
                    const to = {
                        [Qt.Key_Home]: 0,
                        [Qt.Key_End]: contentHeight,
                        [Qt.Key_PageUp]: contentY - page,
                        [Qt.Key_PageDown]: contentY + page
                    }[event.key];
                    event.accepted = to !== undefined;
                    if (event.accepted)
                        contentY = Math.max(0, Math.min(contentHeight - height, to));
                }

                Connections {
                    target: body.Window.window

                    function onActiveFocusItemChanged() {
                        view.reveal();
                    }
                }
                Column {
                    id: body

                    x: Theme.spaceXs
                    y: Theme.spaceXs
                    width: view.width - 2 * Theme.spaceXs
                    spacing: Theme.spaceLg
                }
                FocusRing {
                    parent: view
                    anchors.margins: 0
                    visible: view.activeFocus
                }
            }
            Row {
                id: buttons

                Layout.alignment: Qt.AlignRight
                visible: children.length > 0
                spacing: Theme.spaceSm
            }
        }
        // Last in the Tab order, so that the content gets the focus first.
        IconButton {
            objectName: dialog.objectName + "-close"
            anchors.top: parent.top
            anchors.right: parent.right
            anchors.margins: Theme.spaceLg
            iconName: "x"
            label: qsTr("Close")
            onClicked: dialog.close()
        }
    }
}
