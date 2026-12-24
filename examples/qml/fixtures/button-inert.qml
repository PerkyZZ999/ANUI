// Same look without a handler: proves that the button scenario can fail.
import QtQuick

Loader {
    Component.onCompleted: setSource("button.qml", { inert: true })
}
