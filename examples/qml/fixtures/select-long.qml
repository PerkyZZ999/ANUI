import QtQuick
import ".."
import "../anui" as Anui

// More options than fit in the window.
Column {
    id: fixture

    property string year: "2000"

    spacing: Anui.Theme.spaceLg

    Status {
        text: "Year " + fixture.year
    }
    Anui.Select {
        objectName: "year"
        width: fixture.width
        label: "Year"
        options: Array.from({ length: 40 }, (_, i) => ({ value: String(2000 + i), label: "Year " + (2000 + i) }))
        value: fixture.year
        onValueSelected: value => fixture.year = value
    }
}
