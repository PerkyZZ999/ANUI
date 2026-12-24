// Plain Qt Quick Controls on purpose: the grader must accept any correct structure, not only ANUI's.
import QtQuick
import QtQuick.Controls.Basic

Item {
    id: root

    property bool dark: true
    property bool compact: false
    property bool sounds: true
    property bool summary: false
    property string name: "Ada Lovelace"
    property string message: ""
    readonly property color ink: dark ? "white" : "#111111"

    Rectangle {
        anchors.fill: parent
        color: root.dark ? "#111111" : "white"
    }
    Column {
        x: 20
        y: 20
        spacing: root.compact ? 6 : 20

        Row {
            spacing: 8

            Repeater {
                id: tabs

                property int page: 0

                model: ["Appearance", "Notifications", "Account"]

                RadioButton {
                    required property int index
                    required property string modelData

                    text: modelData
                    checked: index === tabs.page
                    palette.windowText: root.ink
                    onClicked: tabs.page = index
                }
            }
        }
        Column {
            visible: tabs.page === 0
            spacing: 8

            Text {
                text: "Theme"
                color: root.ink
            }
            ButtonGroup {
                id: themes
            }
            RadioButton {
                text: "Dark"
                ButtonGroup.group: themes
                palette.windowText: root.ink
                checked: root.dark
                onClicked: root.dark = true
            }
            RadioButton {
                text: "Light"
                ButtonGroup.group: themes
                palette.windowText: root.ink
                checked: !root.dark
                onClicked: root.dark = false
            }
            Text {
                text: "Density"
                color: root.ink
            }
            Button {
                text: "Comfortable"
                onClicked: root.compact = false
            }
            Button {
                text: "Compact"
                onClicked: root.compact = true
            }
        }
        Column {
            visible: tabs.page === 1

            CheckBox {
                text: "Play sounds"
                palette.windowText: root.ink
                checked: root.sounds
                onToggled: root.sounds = checked
            }
            CheckBox {
                text: "Send a weekly summary"
                palette.windowText: root.ink
                checked: root.summary
                onToggled: root.summary = checked
            }
        }
        Column {
            visible: tabs.page === 2
            spacing: 8

            TextField {
                text: root.name
                Accessible.name: "Display name"
                onTextEdited: root.name = text
            }
            Button {
                text: "Reset settings"
                onClicked: question.open()
            }
        }
        Button {
            text: "Save changes"
            Keys.onReturnPressed: click()
            onClicked: root.message = "Settings saved"
        }
        Text {
            text: root.message
            color: root.ink
        }
    }
    Dialog {
        id: question

        anchors.centerIn: parent
        title: "Reset all settings?"
        modal: true
        focus: true

        contentItem: Button {
            text: "Confirm"
            onClicked: {
                root.dark = true;
                root.compact = false;
                root.sounds = true;
                root.summary = false;
                root.name = "Ada Lovelace";
                question.close();
            }
        }
    }
}
