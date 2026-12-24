import QtQuick
import QtQuick.Templates as Templates

Text {
    id: label

    // Control this text names. Clicking the label activates it.
    required property Item control

    textFormat: Text.PlainText
    font: Theme.textLabel
    lineHeight: Theme.textLabelLine
    lineHeightMode: Text.FixedHeight
    verticalAlignment: Text.AlignVCenter
    color: Theme.colorText
    Accessible.role: Accessible.StaticText
    Accessible.name: text
    Accessible.labelFor: control

    TapHandler {
        enabled: label.control.enabled
        onTapped: {
            label.control.forceActiveFocus(Qt.MouseFocusReason);
            // Checkboxes and switches also change, as they do on the web.
            (label.control as Templates.AbstractButton)?.click();
        }
    }
}
