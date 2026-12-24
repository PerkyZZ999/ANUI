import QtQuick

// Wider than the window without a line break.
Loader {
    Component.onCompleted: setSource("toast.qml", {
        shown: "Your settings are saved on this device. ".repeat(4).trim()
    })
}
