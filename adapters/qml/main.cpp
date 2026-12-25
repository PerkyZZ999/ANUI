// Plays one ANUI scenario against a QML application.
// Usage: anui-qml-harness <request.json>   writes session.json and images next to it
//        anui-qml-harness --version        prints the Qt version
//
// The application's root item may have the properties `fixture` and `theme`, both strings.
#include <QAccessible>
#include <QFontDatabase>
#include <QTextDocumentFragment>
#include <QtQuick/QtQuick>
#include <QtTest/QtTest>

using namespace Qt::StringLiterals;

namespace {

QJsonArray rect(const QRectF &r)
{
    auto round = [](qreal v) { return std::round(v * 100) / 100; };
    return {round(r.x()), round(r.y()), round(r.width()), round(r.height())};
}

QString hex(const QColor &c)
{
    return u"#%1%2"_s.arg(c.name(QColor::HexRgb).mid(1)).arg(c.alpha(), 2, 16, u'0');
}

// ARIA names for the roles Qt Quick reports.
QString roleName(QAccessible::Role role)
{
    switch (role) {
    case QAccessible::Button: return u"button"_s;
    case QAccessible::CheckBox: return u"checkbox"_s;
    case QAccessible::Switch: return u"switch"_s;
    case QAccessible::RadioButton: return u"radio"_s;
    case QAccessible::EditableText: return u"textbox"_s;
    case QAccessible::StaticText: return u"text"_s;
    case QAccessible::Heading: return u"heading"_s;
    case QAccessible::ComboBox: return u"combobox"_s;
    case QAccessible::List: return u"listbox"_s;
    case QAccessible::ListItem: return u"option"_s;
    case QAccessible::Dialog: return u"dialog"_s;
    case QAccessible::Separator: return u"separator"_s;
    case QAccessible::Grouping: return u"group"_s;
    case QAccessible::Pane: return u"region"_s;
    case QAccessible::AlertMessage: return u"alert"_s;
    case QAccessible::Notification: return u"status"_s;
    case QAccessible::StatusBar: return u"status"_s;
    case QAccessible::PageTabList: return u"tablist"_s;
    case QAccessible::PageTab: return u"tab"_s;
    case QAccessible::Link: return u"link"_s;
    case QAccessible::Graphic: return u"img"_s;
    default: return u"none"_s;
    }
}

// The text a person sees: markup in it is gone unless the item shows plain text.
QString painted(QQuickItem *item)
{
    const auto text = item->property("text").toString();
    switch (item->property("textFormat").toInt()) {
    case Qt::PlainText: return text;
    case Qt::MarkdownText: return QTextDocumentFragment::fromMarkdown(text).toPlainText();
    case Qt::AutoText:
        if (!Qt::mightBeRichText(text))
            return text;
        [[fallthrough]];
    default: return QTextDocumentFragment::fromHtml(text).toPlainText();
    }
}

QRectF inScene(const QQuickItem *item)
{
    return item->mapRectToScene({0, 0, item->width(), item->height()});
}

bool scrolls(const QQuickItem *item)
{
    return item->inherits("QQuickFlickable") && item->property("interactive").toBool();
}

QJsonObject describe(QQuickItem *item)
{
    QJsonObject n{
        {u"id"_s, item->objectName()},
        {u"role"_s, u"none"_s},
        {u"bounds"_s, rect(inScene(item))},
        {u"visible"_s, item->isVisible() && item->opacity() > 0},
        {u"focusable"_s, item->activeFocusOnTab() && item->isEnabled()},
        {u"focused"_s, item->hasActiveFocus() && item->window()->activeFocusItem() == item},
        {u"clips"_s, item->clip()},
        {u"scrolls"_s, scrolls(item)},
        {u"native"_s, QJsonObject{{u"type"_s, QString::fromLatin1(item->metaObject()->className()).section(u"_QML"_s, 0, 0)}}},
    };
    if (auto *a = QAccessible::queryAccessibleInterface(item)) {
        const auto s = a->state();
        // Text that names a control has its own role in ARIA. Qt records it as a relation.
        const bool names = a->role() == QAccessible::StaticText && !a->relations(QAccessible::Labelled).isEmpty();
        n[u"role"_s] = names ? u"label"_s : roleName(a->role());
        n[u"name"_s] = a->text(QAccessible::Name);
        if (const auto v = a->text(QAccessible::Value); !v.isEmpty())
            n[u"value"_s] = v;
        // QAccessible's `invalid` means a dead object, not a failed validation, so it is left out.
        QJsonArray states;
        for (auto [on, name] : {std::pair{bool(s.checked), u"checked"_s}, {bool(s.disabled), u"disabled"_s},
                 {bool(s.expanded), u"expanded"_s}, {bool(s.modal), u"modal"_s},
                 {bool(s.readOnly), u"readonly"_s}, {bool(s.selected), u"selected"_s}})
            if (on)
                states.append(name);
        n[u"states"_s] = states;
    }
    return n;
}

// Items without an objectName add their text and color to the nearest named ancestor.
void addPaint(QJsonObject &n, QQuickItem *item, const QQuickItem *area)
{
    const auto color = item->property("color");
    // An inner shape, such as the box of a checkbox, is not what the text stands on.
    const auto box = n[u"bounds"_s].toArray();
    const bool covers = item->width() * item->height() >= 0.8 * box[2].toDouble() * box[3].toDouble();
    if (item->inherits("QQuickRectangle") && covers && !n.contains(u"background"_s)) {
        const auto c = color.value<QColor>();
        if (c.alpha() > 0)
            n[u"background"_s] = hex(c);
    }
    const bool isText = item->inherits("QQuickText"), isInput = item->inherits("QQuickTextInput");
    const auto text = isText ? painted(item) : item->property("text").toString();
    if ((!isText && !isInput) || text.isEmpty() || !item->isVisible())
        return;
    n[u"text"_s] = n.contains(u"text"_s) ? n[u"text"_s].toString() + u' ' + text : text;
    n[u"color"_s] = hex(color.value<QColor>());
    n[u"fontSize"_s] = item->property("font").value<QFont>().pixelSize();
    if (item->property("truncated").toBool())
        n[u"truncated"_s] = true;
    // boundingRect() is the painted text; the item itself may be larger or smaller.
    QRectF ink = item->mapRectToScene(item->boundingRect());
    if (area) {
        // Lines that are scrolled out of sight are not painted.
        const auto seen = inScene(area);
        ink.setTop(std::max(ink.top(), seen.top()));
        ink.setBottom(std::min(ink.bottom(), seen.bottom()));
        if (ink.height() <= 0)
            return;
    }
    if (n.contains(u"ink"_s)) {
        const auto o = n[u"ink"_s].toArray();
        ink |= QRectF(o[0].toDouble(), o[1].toDouble(), o[2].toDouble(), o[3].toDouble());
    }
    n[u"ink"_s] = rect(ink);
}

// `area` is the closest scrolling item without an objectName between the item and its owner.
void walk(QQuickItem *item, QJsonObject *owner, QJsonArray &out, const QQuickItem *area = nullptr)
{
    if (!item->isVisible())
        return;
    QJsonObject own;
    QJsonArray children;
    const bool named = !item->objectName().isEmpty();
    if (named) {
        own = describe(item);
        if (area)
            own[u"scrollArea"_s] = rect(inScene(area));
        area = nullptr;
    } else if (scrolls(item)) {
        area = item;
    }
    QJsonObject *target = named ? &own : owner;
    if (target)
        addPaint(*target, item, area);
    auto items = item->childItems();
    std::stable_sort(items.begin(), items.end(), [](auto *a, auto *b) { return a->z() < b->z(); });
    for (auto *child : std::as_const(items))
        walk(child, target, named ? children : out, area);
    if (named) {
        if (!children.isEmpty())
            own[u"children"_s] = children;
        out.append(own);
    }
}

QQuickItem *find(QQuickItem *item, const QString &id)
{
    if (!item->isVisible())
        return nullptr;
    if (item->objectName() == id)
        return item;
    for (auto *child : item->childItems())
        if (auto *hit = find(child, id))
            return hit;
    return nullptr;
}

// Wait until three frames in a row look the same, so that no image shows half an animation.
void settle(QQuickView &view)
{
    QImage last;
    for (int same = 0, frames = 0; same < 3 && frames < 60; ++frames) {
        QTest::qWait(16);
        const auto image = view.grabWindow();
        same = image == last ? same + 1 : 0;
        last = image;
    }
}

const QHash<QString, Qt::Key> keys{
    {u"Tab"_s, Qt::Key_Tab}, {u"Enter"_s, Qt::Key_Return}, {u"Space"_s, Qt::Key_Space}, {u"Escape"_s, Qt::Key_Escape},
    {u"ArrowUp"_s, Qt::Key_Up}, {u"ArrowDown"_s, Qt::Key_Down}, {u"ArrowLeft"_s, Qt::Key_Left},
    {u"ArrowRight"_s, Qt::Key_Right}, {u"Home"_s, Qt::Key_Home}, {u"End"_s, Qt::Key_End}, {u"Backspace"_s, Qt::Key_Backspace},
};

int fail(const QString &message)
{
    qCritical().noquote() << message;
    return 1;
}

} // namespace

int main(int argc, char **argv)
{
    QGuiApplication app(argc, argv);
    if (app.arguments().value(1) == u"--version"_s) {
        fputs(qVersion(), stdout);
        return 0;
    }
    QFile file(app.arguments().value(1));
    if (!file.open(QIODevice::ReadOnly))
        return fail(u"usage: anui-qml-harness <request.json>"_s);
    const auto request = QJsonDocument::fromJson(file.readAll()).object();
    const auto scenario = request[u"scenario"_s].toObject();
    const auto out = request[u"out"_s].toString() + u'/';

    for (const auto &font : QDir(QStringLiteral(ANUI_FONT_DIR)).entryInfoList({u"*.ttf"_s}))
        QFontDatabase::addApplicationFont(font.absoluteFilePath());
    QFont base(u"Inter"_s);
    base.setPixelSize(14);
    base.setHintingPreference(QFont::PreferNoHinting);
    app.setFont(base);
    QLocale::setDefault(QLocale(QLocale::English, QLocale::UnitedStates));
    QAccessible::setActive(true);

    QElapsedTimer clock;
    clock.start();
    QQuickView view;
    view.setResizeMode(QQuickView::SizeRootObjectToView);
    const auto size = scenario[u"viewport"_s].toObject();
    view.resize(size[u"width"_s].toInt(), size[u"height"_s].toInt());
    const auto source = QUrl::fromLocalFile(request[u"app"_s].toString());
    QQmlComponent component(view.engine(), source);
    auto *root = component.beginCreate(view.rootContext());
    if (root) {
        // An ordinary application knows nothing about fixtures or ANUI's theme choice.
        for (const auto &name : {u"fixture"_s, u"theme"_s}) {
            if (scenario.contains(name) && root->metaObject()->indexOfProperty(name.toLatin1()) >= 0)
                component.setInitialProperties(root, {{name, scenario[name].toString()}});
        }
        component.completeCreate();
    }
    if (component.isError() || !qobject_cast<QQuickItem *>(root))
        return fail(component.isError() ? component.errorString() : u"the root of the QML file must be an Item, not a Window"_s);
    view.setContent(source, &component, root);
    view.show();
    view.requestActivate();
    if (!QTest::qWaitForWindowActive(&view))
        return fail(u"the window never became active"_s);
    const auto startup = clock.elapsed();
    // A blinking cursor would never settle.
    app.styleHints()->setCursorFlashTime(0);
    settle(view);

    QJsonArray captures;
    QJsonObject session{{u"environment"_s, QJsonObject{{u"qt"_s, QString::fromLatin1(qVersion())}, {u"renderer"_s, u"software"_s}, {u"scale"_s, view.devicePixelRatio()}, {u"startupMs"_s, startup}}}};
    const auto steps = scenario[u"steps"_s].toArray();
    for (int i = 0; i < steps.size(); ++i) {
        const auto step = steps[i].toObject();
        const auto kind = step.keys().value(0);
        const auto value = step[kind];
        if (kind == u"snapshot"_s || kind == u"expect"_s) {
            // A capture before the tree makes sure layout and polish are done.
            const auto image = view.grabWindow();
            QJsonArray roots;
            for (auto *child : view.contentItem()->childItems())
                walk(child, nullptr, roots);
            captures.append(QJsonObject{{u"step"_s, i}, {u"roots"_s, roots}});
            if (kind == u"snapshot"_s && !image.save(out + value.toString() + u".png"_s))
                return fail(u"cannot write the image"_s);
            continue;
        }
        if (kind == u"click"_s) {
            auto *item = find(view.contentItem(), value.toString());
            if (!item) {
                session[u"stopped"_s] = QJsonObject{{u"step"_s, i}, {u"message"_s, u"cannot click `%1`: no such element"_s.arg(value.toString())}};
                break;
            }
            const auto point = item->mapToScene({item->width() / 2, item->height() / 2}).toPoint();
            // Qt would deliver the click even where no person could point.
            if (!QRect({0, 0}, view.size()).contains(point)) {
                session[u"stopped"_s] = QJsonObject{{u"step"_s, i}, {u"message"_s, u"cannot click `%1`: it is outside the window"_s.arg(value.toString())}};
                break;
            }
            QTest::mouseMove(&view, point);
            QTest::mouseClick(&view, Qt::LeftButton, {}, point);
        } else if (kind == u"key"_s) {
            const auto key = value.toString();
            if (key == u"Shift+Tab"_s)
                QTest::keyClick(&view, Qt::Key_Backtab, Qt::ShiftModifier);
            else if (keys.contains(key))
                QTest::keyClick(&view, keys[key]);
            else
                QTest::keyClick(&view, key.at(0).toLatin1());
        } else if (kind == u"type"_s) {
            for (const QChar c : value.toString())
                QTest::keyClick(&view, c.toLatin1());
        } else if (kind == u"wait"_s) {
            QTest::qWait(value.toInt());
        }
        settle(view);
    }
    session[u"captures"_s] = captures;

    QFile result(out + u"session.json"_s);
    if (!result.open(QIODevice::WriteOnly))
        return fail(u"cannot write session.json"_s);
    result.write(QJsonDocument(session).toJson(QJsonDocument::Compact));
    return 0;
}
