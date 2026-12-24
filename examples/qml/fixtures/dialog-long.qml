import QtQuick
import ".."
import "../anui" as Anui

// Taller than the window.
Column {
    id: fixture

    property string status: "Waiting"

    spacing: Anui.Theme.spaceLg

    Status {
        text: fixture.status
    }
    Anui.Button {
        objectName: "open"
        text: "Read terms"
        onClicked: terms.open()
    }
    Anui.Dialog {
        id: terms

        objectName: "terms"
        title: "Terms"
        actions: Anui.Button {
            objectName: "accept"
            text: "Accept"
            onClicked: {
                fixture.status = "Accepted";
                terms.close();
            }
        }

        Repeater {
            model: 30

            Text {
                required property int index

                objectName: "paragraph-" + (index + 1)
                text: "Paragraph " + (index + 1)
                font: Anui.Theme.textBody
                color: Anui.Theme.colorText
            }
        }
    }
}
