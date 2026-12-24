import QtQuick

Rectangle {
    id: card

    required property string title
    default property alias content: column.data

    implicitWidth: 320
    implicitHeight: column.implicitHeight + 2 * Theme.spaceLg
    radius: Theme.radiusLg
    color: Theme.colorSurface
    border.width: 1
    border.color: Theme.colorBorder
    Accessible.role: Accessible.Grouping
    Accessible.name: title

    Column {
        id: column

        x: Theme.spaceLg
        y: Theme.spaceLg
        width: card.width - 2 * Theme.spaceLg
        spacing: Theme.spaceLg

        Text {
            objectName: card.objectName + "-title"
            textFormat: Text.PlainText
            width: parent.width
            text: card.title
            wrapMode: Text.Wrap
            font: Theme.textTitle
            lineHeight: Theme.textTitleLine
            lineHeightMode: Text.FixedHeight
            color: Theme.colorText
            Accessible.role: Accessible.Heading
            Accessible.name: text
        }
    }
}
