import QtQuick
import "anui" as Anui

// This file is yours: ANUI created it once and never changes it.
Anui.SettingsView {
    onSave: console.info("save")
    onReset: console.info("reset")
}
