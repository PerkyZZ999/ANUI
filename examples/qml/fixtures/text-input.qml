import QtQuick
import ".."
import "../anui" as Anui

Column {
    id: fixture

    property string name: ""

    spacing: Anui.Theme.spaceLg

    Status {
        text: "Hello " + fixture.name
    }
    Anui.TextInput {
        objectName: "name"
        width: fixture.width
        label: "Name"
        placeholderText: "Your name"
        text: fixture.name
        onTextEdited: fixture.name = text
    }
    Anui.TextInput {
        objectName: "email"
        width: fixture.width
        label: "Email"
        text: "ada"
        error: "Enter a full address, such as ada@example.com"
    }
    Anui.TextInput {
        objectName: "locked"
        width: fixture.width
        label: "Account"
        text: "Fixed"
        enabled: false
    }
}
