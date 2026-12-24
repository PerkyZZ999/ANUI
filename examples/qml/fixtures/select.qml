import QtQuick
import ".."
import "../anui" as Anui

Column {
    id: fixture

    property string language: "en"
    readonly property var languages: [
        { value: "en", label: "English" },
        { value: "fr", label: "French" },
        { value: "de", label: "German" }
    ]

    spacing: Anui.Theme.spaceLg

    Status {
        text: "Language " + fixture.language
    }
    Anui.Select {
        objectName: "language"
        width: fixture.width
        label: "Language"
        options: fixture.languages
        value: fixture.language
        onValueSelected: value => fixture.language = value
    }
    Anui.Select {
        objectName: "locked"
        width: fixture.width
        label: "Region"
        options: fixture.languages
        value: "en"
        enabled: false
    }
}
