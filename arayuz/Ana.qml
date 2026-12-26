import QtQuick
import QtQuick.Window
import org.kde.layershell as Layer
import org.kde.kirigami as Kirigami
import utter

/* Durumlar: kapali → dinliyor → ceviriyor → bitti → kapali
   Odağı hiç almaz; yazı, konuşmaya başladığın pencereye gider. */
Window {
    id: kok
    property string durum: "kapali"
    property bool serbest: false
    property string metin: ""
    property bool hatali: false
    property var seviyeler: []
    readonly property int cubuk: 22
    visible: false; color: "transparent"; title: "Utter"; flags: Qt.FramelessWindowHint
    width: 620; height: kutu.height
    Layer.Window.scope: "utter"
    Layer.Window.layer: Layer.Window.LayerOverlay
    Layer.Window.anchors: Layer.Window.AnchorBottom
    Layer.Window.margins.bottom: 110
    Layer.Window.exclusionZone: -1
    Layer.Window.keyboardInteractivity: Layer.Window.KeyboardInteractivityNone

    function bitti(m, h) { metin = m; hatali = h; durum = "bitti"; sure.interval = h ? 3200 : 1300; sure.restart() }
    Timer { id: sure; onTriggered: { kok.durum = "kapali"; kok.visible = false } }
    Connections {
        target: Arka
        function onOlay(v) {
            const o = JSON.parse(v)
            switch (o.o) {
            case "basla": sure.stop(); kok.serbest = false; kok.hatali = false; kok.metin = ""; kok.seviyeler = []; kok.durum = "dinliyor"; kok.visible = true; break
            case "serbest": kok.serbest = true; break
            case "seviye": kok.seviyeler = [...kok.seviyeler, o.v].slice(-kok.cubuk); break
            case "ara": if (kok.durum === "dinliyor") kok.metin = o.m; break
            case "ceviriyor": kok.durum = "ceviriyor"; break
            case "metin": kok.bitti(o.m, false); break
            case "hata": kok.visible = true; kok.bitti(o.m, true); break
            case "kapat": kok.durum = "kapali"; kok.visible = false; break
            }
        }
    }
    Component.onCompleted: Arka.hazir()

    component Dugme: Rectangle {
        id: d
        property string simge
        property string ad
        signal tiklandi
        width: 36; height: 36; radius: 9; color: f.containsMouse ? "#2effffff" : "#14ffffff"
        Accessible.role: Accessible.Button; Accessible.name: ad
        Kirigami.Icon { anchors.centerIn: parent; width: 20; height: 20; source: d.simge; isMask: true; color: "#ffffff" }
        MouseArea { id: f; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: d.tiklandi() }
    }
    Rectangle {
        id: kutu
        width: parent.width; height: Math.max(64, yazi.implicitHeight + 32); radius: 14; color: Tema.kutu
        Row {
            id: ses
            anchors { left: parent.left; leftMargin: 20; verticalCenter: parent.verticalCenter }
            height: 32; spacing: 2; width: kok.cubuk * 5
            Repeater {
                model: kok.cubuk
                Rectangle {
                    required property int index
                    readonly property real v: kok.durum === "dinliyor" ? kok.seviyeler[index - (kok.cubuk - kok.seviyeler.length)] ?? 0 : 0
                    width: 3; radius: 1.5; height: 3 + v * 29; anchors.verticalCenter: parent.verticalCenter
                    color: kok.hatali ? "#ff8a7a" : "#5fd6e0"; opacity: kok.durum === "dinliyor" ? 1 : .5
                    Behavior on height { enabled: !Tema.duragan; NumberAnimation { duration: 60 } }
                }
            }
        }
        Yazi {
            id: yazi
            anchors { left: ses.right; leftMargin: 18; right: dugmeler.visible ? dugmeler.left : parent.right; rightMargin: 18; verticalCenter: parent.verticalCenter }
            text: kok.metin || (kok.durum === "ceviriyor" ? "Yazıya çevriliyor" : kok.serbest ? "Dinliyor, bitince yeniden bas" : "Dinliyor, bırakınca yazar")
            wrapMode: Text.Wrap; maximumLineCount: 3; font.pixelSize: 17
            // Uzun konuşmada son söylenen görünsün
            elide: Text.ElideLeft; opacity: kok.metin && kok.durum !== "dinliyor" ? 1 : .82
        }
        Row {
            id: dugmeler
            visible: kok.durum === "dinliyor" && kok.serbest
            anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter }
            spacing: 6
            Dugme { simge: "dialog-ok-apply"; ad: "Bitir ve yaz"; onTiklandi: Arka.bitir() }
            Dugme { simge: "window-close"; ad: "Yazmadan bırak"; onTiklandi: Arka.iptal() }
        }
    }
}
