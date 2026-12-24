import QtQuick
import QtQuick.Controls.Basic as Basic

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

        Column {
            id: column

            x: Theme.spaceXl
            y: Theme.spaceXl
            width: panel.width - 2 * Theme.spaceXl
            spacing: Theme.spaceLg

            Column {
                width: parent.width - Theme.sizeControl
                spacing: Theme.spaceSm

                Text {
                    objectName: dialog.objectName + "-title"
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
            Column {
                id: body

                width: parent.width
                visible: children.length > 0
                spacing: Theme.spaceLg
            }
            Row {
                id: buttons

                anchors.right: parent.right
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
