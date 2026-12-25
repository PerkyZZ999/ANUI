import QtQuick
import QtQuick.Controls.Basic as Basic

// Tool tip in the theme's colors. The shared one of Qt would read the text as markup.
Basic.ToolTip {
    id: hint

    delay: 600
    padding: Theme.spaceSm
    contentItem: Text {
        textFormat: Text.PlainText
        text: hint.text
        font: Theme.textCaption
        color: Theme.colorText
    }
    background: Rectangle {
        radius: Theme.radiusSm
        color: Theme.colorSurfaceRaised
        border.width: 1
        border.color: Theme.colorBorder
    }
}
