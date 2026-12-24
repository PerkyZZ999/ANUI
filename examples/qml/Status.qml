import QtQuick
import "anui" as Anui

Text {
    objectName: "status"
    textFormat: Text.PlainText
    font: Anui.Theme.textBody
    lineHeight: Anui.Theme.textBodyLine
    lineHeightMode: Text.FixedHeight
    color: Anui.Theme.colorText
    Accessible.role: Accessible.Notification
    Accessible.name: text
}
