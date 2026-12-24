import QtQuick
import ".."
import "../anui" as Anui

Row {
    id: fixture

    property string section: "look"

    spacing: Anui.Theme.spaceLg

    Anui.Sidebar {
        objectName: "nav"
        height: fixture.height
        label: "Settings sections"
        items: [
            { value: "look", label: "Appearance", icon: "palette" },
            { value: "alerts", label: "Notifications", icon: "bell" },
            { value: "account", label: "Account", icon: "user" }
        ]
        value: fixture.section
        onValueSelected: value => fixture.section = value
    }
    Column {
        Status {
            text: "Section " + fixture.section
        }
        Anui.Button {
            objectName: "after"
            text: "After"
        }
    }
}
