// Holds a QML application's window for the grader and obeys one JSON command per line.
// Usage: grader-qml <Main.qml> <width> <height>
#include <QAccessible>
#include <QtQuick/QtQuick>
#include <QtTest/QtTest>
#include <functional>
#include <iostream>

using namespace Qt::StringLiterals;

static QString role(QAccessible::Role r)
{
    static const QHash<int, QString> names{
        {QAccessible::Button, u"button"_s}, {QAccessible::CheckBox, u"checkbox"_s}, {QAccessible::Switch, u"switch"_s},
        {QAccessible::RadioButton, u"radio"_s}, {QAccessible::EditableText, u"textbox"_s}, {QAccessible::StaticText, u"text"_s},
        {QAccessible::Heading, u"heading"_s}, {QAccessible::ComboBox, u"combobox"_s}, {QAccessible::ListItem, u"option"_s},
        {QAccessible::MenuItem, u"menuitem"_s}, {QAccessible::PageTab, u"tab"_s}, {QAccessible::Dialog, u"dialog"_s},
        {QAccessible::AlertMessage, u"alert"_s}, {QAccessible::Notification, u"status"_s}, {QAccessible::Link, u"link"_s}};
    return names.value(r, u"other"_s);
}

static QRectF box(const QQuickItem *i) { return i->mapRectToScene({0, 0, i->width(), i->height()}); }

static void each(QQuickItem *i, const std::function<void(QQuickItem *)> &f)
{
    if (!i->isVisible() || i->opacity() == 0)
        return;
    f(i);
    for (auto *c : i->childItems())
        each(c, f);
}

int main(int argc, char **argv)
{
    QGuiApplication app(argc, argv);
    QAccessible::setActive(true);
    const auto args = app.arguments();
    QQuickView view;
    view.setResizeMode(QQuickView::SizeRootObjectToView);
    view.resize(args.value(2).toInt(), args.value(3).toInt());
    view.setSource(QUrl::fromLocalFile(args.value(1)));
    if (view.status() != QQuickView::Ready)
        return 1;
    view.show();
    view.requestActivate();
    if (!QTest::qWaitForWindowActive(&view))
        return 1;
    app.styleHints()->setCursorFlashTime(0);
    QTest::qWait(400);
    std::cout << "{}" << std::endl;

    const QHash<QString, Qt::Key> keys{{u"Tab"_s, Qt::Key_Tab}, {u"Enter"_s, Qt::Key_Return}, {u"Space"_s, Qt::Key_Space},
        {u"Escape"_s, Qt::Key_Escape}, {u"ArrowDown"_s, Qt::Key_Down}, {u"ArrowUp"_s, Qt::Key_Up}};
    std::string line;
    while (std::getline(std::cin, line)) {
        const auto command = QJsonDocument::fromJson(QByteArray::fromStdString(line)).object();
        const auto what = command[u"do"_s].toString();
        QJsonDocument out{QJsonObject{}};
        if (what == u"elements"_s) {
            QJsonArray list;
            each(view.contentItem(), [&](QQuickItem *i) {
                auto *a = QAccessible::queryAccessibleInterface(i);
                const bool known = a && a->role() != QAccessible::NoRole && a->role() != QAccessible::Client;
                // Plain text is not accessible by default, but a person sees it.
                const bool text = !known && i->inherits("QQuickText") && !i->property("text").toString().isEmpty();
                if (!known && !text)
                    return;
                const auto b = box(i);
                list.append(QJsonObject{
                    {u"role"_s, known ? role(a->role()) : u"text"_s},
                    {u"name"_s, known ? a->text(QAccessible::Name) : i->property("text").toString()},
                    {u"value"_s, known ? a->text(QAccessible::Value) : QString()},
                    {u"checked"_s, known && a->state().checked},
                    {u"focused"_s, view.activeFocusItem() == i},
                    {u"focusable"_s, i->activeFocusOnTab() && i->isEnabled()},
                    {u"box"_s, QJsonArray{b.x(), b.y(), b.width(), b.height()}}});
            });
            out = QJsonDocument(list);
        } else if (what == u"lostText"_s) {
            QJsonArray list;
            each(view.contentItem(), [&](QQuickItem *i) {
                if (!i->inherits("QQuickText") || i->property("text").toString().isEmpty())
                    return;
                const auto painted = i->mapRectToScene(i->boundingRect());
                bool lost = i->property("truncated").toBool() || painted.left() < -1 || painted.right() > view.width() + 1;
                for (auto *p = i->parentItem(); p && !lost; p = p->parentItem())
                    lost = p->clip() && (painted.right() > box(p).right() + 1 || painted.left() < box(p).left() - 1);
                if (lost)
                    list.append(i->property("text").toString());
            });
            out = QJsonDocument(list);
        } else if (what == u"tap"_s) {
            // Not toInt(), which turns a fraction into 0.
            const auto at = QPointF(command[u"x"_s].toDouble(), command[u"y"_s].toDouble()).toPoint();
            QTest::mouseMove(&view, at);
            QTest::mouseClick(&view, Qt::LeftButton, {}, at);
        } else if (what == u"key"_s) {
            QTest::keyClick(&view, keys.value(command[u"name"_s].toString()));
        } else if (what == u"type"_s) {
            for (const auto c : command[u"text"_s].toString())
                QTest::keyClick(&view, c.toLatin1());
        } else if (what == u"image"_s) {
            view.grabWindow().convertToFormat(QImage::Format_RGB888).save(command[u"file"_s].toString());
        }
        QTest::qWait(what == u"wait"_s ? command[u"ms"_s].toInt() : what == u"elements"_s ? 0 : 300);
        std::cout << out.toJson(QJsonDocument::Compact).toStdString() << std::endl;
    }
    return 0;
}
