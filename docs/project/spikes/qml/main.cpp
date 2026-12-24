#include <QtQuick/QtQuick>
#include <QtTest/QtTest>
#include <QAccessible>
static QJsonObject node(QAccessibleInterface *i) {
    QJsonObject o; auto r = i->rect(); auto s = i->state();
    o["role"] = QVariant::fromValue(i->role()).toString(); o["name"] = i->text(QAccessible::Name);
    if (i->object()) o["id"] = i->object()->objectName();
    o["bounds"] = QJsonArray{r.x(), r.y(), r.width(), r.height()}; o["focusable"] = bool(s.focusable); o["focused"] = bool(s.focused);
    if (auto a = i->actionInterface()) o["actions"] = QJsonArray::fromStringList(a->actionNames());
    QJsonArray c; for (int k = 0; k < i->childCount(); ++k) if (auto x = i->child(k)) c.append(node(x)); if (!c.isEmpty()) o["children"] = c; return o;
}
static void walk(QQuickItem *i, QJsonArray &out, QQuickItem *anc) {
    auto *next = anc;
    if (!i->objectName().isEmpty()) {
        QRectF r = i->mapRectToScene(QRectF(0, 0, i->width(), i->height())), ink = i->mapRectToScene(i->boundingRect()); QJsonObject o{{"id", i->objectName()}, {"type", i->metaObject()->className()}, {"bounds", QJsonArray{r.x(), r.y(), r.width(), r.height()}}, {"visible", i->isVisible()}, {"focusable", i->activeFocusOnTab()}};
        if (anc) { QRectF p = anc->mapRectToScene(QRectF(0, 0, anc->width(), anc->height())).adjusted(-.5, -.5, .5, .5); if (!p.contains(r)) o["overflows"] = anc->objectName(); if (!p.contains(ink)) o["inkOverflows"] = anc->objectName(); }
        out.append(o); next = i;
    }
    for (auto *c : i->childItems()) walk(c, out, next);
}
int main(int argc, char **argv) {
    QGuiApplication app(argc, argv); QAccessible::setActive(true);
    QQuickView v(QUrl::fromLocalFile("App.qml")); if (v.status() != QQuickView::Ready) return 2;
    v.show(); if (!QTest::qWaitForWindowExposed(&v)) return 3;
    QJsonObject out; out["platform"] = app.platformName(); out["graphicsApi"] = int(v.rendererInterface()->graphicsApi()); out["dpr"] = v.devicePixelRatio();
    auto a = v.grabWindow(), b = v.grabWindow(); out["deterministic"] = a == b; a.save("harness-dark.png");
    if (auto *i = QAccessible::queryAccessibleInterface(&v)) out["a11y"] = node(i);
    QJsonArray items; walk(v.rootObject(), items, nullptr); out["items"] = items;
    QTest::keyClick(&v, Qt::Key_Tab); out["focusAfterTab"] = v.activeFocusItem() ? v.activeFocusItem()->objectName() : QString();
    QTest::keyClick(&v, Qt::Key_Space); out["savedByKey"] = v.rootObject()->property("saved").toBool();
    v.rootObject()->setProperty("saved", false); auto *s = v.rootObject()->findChild<QQuickItem *>("save");
    QTest::mouseClick(&v, Qt::LeftButton, {}, s->mapToScene({s->width() / 2, s->height() / 2}).toPoint()); out["savedByClick"] = v.rootObject()->property("saved").toBool();
    v.rootObject()->setProperty("dark", false); out["themeChanges"] = v.grabWindow() != a; v.grabWindow().save("harness-light.png");
    v.rootObject()->setProperty("defect", true); v.grabWindow().save("harness-defect.png"); QJsonArray d; walk(v.rootObject(), d, nullptr); QJsonArray f; for (auto x : d) if (x.toObject().contains("overflows")) f.append(x); out["seededOverflow"] = f;
    fputs(QJsonDocument(out).toJson(QJsonDocument::Indented).constData(), stdout); return 0;
}
