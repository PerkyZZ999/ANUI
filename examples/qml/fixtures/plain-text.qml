import QtQuick
import "../anui" as Anui

// Text from users may look like markup. It must appear as typed.
Anui.Card {
    id: fixture

    readonly property string markup: "<b>Ada</b> &amp; co"

    objectName: "card"
    title: markup

    Anui.Label {
        objectName: "label"
        control: field
        text: fixture.markup
    }
    Anui.TextField {
        id: field

        objectName: "field"
        label: "Name"
        error: fixture.markup
    }
    Anui.Button {
        objectName: "button"
        text: fixture.markup
    }
    Anui.Checkbox {
        objectName: "box"
        text: fixture.markup
    }
}
