pragma Singleton
import QtQuick
import org.kde.kirigami.platform as Platform

QtObject {
    readonly property color kutu: "#f710141d"
    readonly property color yazi: "#f4f5f7"
    readonly property color secili: "#2b62f0"
    readonly property bool duragan: Platform.Units.longDuration <= 1
    property list<FontLoader> _yazilar: [
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_500Medium.ttf") },
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_600SemiBold.ttf") },
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_700Bold.ttf") }
    ]
}
