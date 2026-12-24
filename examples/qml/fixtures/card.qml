import QtQuick
import ".."
import "../anui" as Anui

Item {
    id: fixture

    property int count: 0

    Anui.Card {
        objectName: "profile"
        title: "Profile"
        width: fixture.width

        Status {
            text: "Pressed " + fixture.count
        }
        Anui.Button {
            objectName: "edit"
            text: "Edit"
            onClicked: fixture.count += 1
        }
    }
}
