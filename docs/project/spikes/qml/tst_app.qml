import QtQuick
import QtTest
Item {
    width: 640; height: 400
    App { id: app; anchors.fill: parent }
    TestCase {
        name: "Spike"; when: windowShown
        function test_1_render() { var a = grabImage(app); a.save("qt-dark.png"); verify(a.equals(grabImage(app))) }
        function test_2_key() { var b = findChild(app, "save"); b.forceActiveFocus(Qt.TabFocusReason); keyClick(Qt.Key_Space); compare(app.saved, true) }
        function test_3_click() { app.saved = false; mouseClick(findChild(app, "save")); compare(app.saved, true) }
        function test_4_overflow_seeded() { app.defect = true; var s = findChild(app, "status"), c = findChild(app, "card"); verify(s.mapToItem(c, s.width, 0).x > c.width); app.defect = false }
    }
}
