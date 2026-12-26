#!/usr/bin/env bash
# Utter'ı yalnız bu kullanıcıya kurar. Yönetici yetkisi istemez.
#   ./kur.sh              kur
#   ./kur.sh --otomatik   kur ve oturum açılınca başlat
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"
KIMLIK=io.github.oktayyavuz.utter
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; AYAR="${XDG_CONFIG_HOME:-$HOME/.config}"; KOMUT="$HOME/.local/bin"
OTOMATIK=0
for a in "$@"; do
  case "$a" in
    --otomatik) OTOMATIK=1 ;;
    -h|--yardim|--help) sed -n '2,4p' "$0" | cut -c3-; exit 0 ;;
    *) echo "Bilinmeyen seçenek: $a" >&2; exit 2 ;;
  esac
done
eksik=()
[ -x hazir/utter ] || command -v cargo >/dev/null || eksik+=("cargo (Rust)")
QML="$(qtpaths6 --query QT_INSTALL_QML 2>/dev/null || echo /usr/lib/qt6/qml)"
for m in org/kde/layershell org/kde/kirigami; do [ -d "$QML/$m" ] || eksik+=("$m"); done
if [ ${#eksik[@]} -gt 0 ]; then
  echo "Kurulamadı, şunlar eksik:" >&2; printf '  - %s\n' "${eksik[@]}" >&2
  echo "Utter, KDE Plasma 6 (Wayland) için yazıldı: layer-shell-qt, kirigami." >&2; exit 1
fi
command -v pw-record >/dev/null || { echo "Kurulamadı: pw-record yok (pipewire paketi)." >&2; exit 1; }

if [ -x hazir/utter ]; then IKILI=hazir/utter; else
  # Derleme proje klasörünün dışında yapılır.
  D="${UTTER_DERLEME:-}"
  if [ -z "$D" ]; then mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}"; D="$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/utter-derleme.XXXXXX")"; trap 'rm -rf "$D"' EXIT; fi
  echo "Derleniyor, bir iki dakika sürebilir..."
  CARGO_TARGET_DIR="$D" cargo build --release --locked --quiet
  IKILI="$D/release/utter"
fi

ACIKTI=0; [ -S "${XDG_RUNTIME_DIR:-/yok}/utter.sock" ] && [ -x "$KOMUT/utter" ] && { ACIKTI=1; "$KOMUT/utter" kapat || true; sleep .3; }
mkdir -p "$KOMUT" "$VERI/applications" "$VERI/icons/hicolor/512x512/apps" "$AYAR/systemd/user"
install -m755 "$IKILI" "$KOMUT/utter"
install -m644 simge/utter.png "$VERI/icons/hicolor/512x512/apps/utter.png"
# KWin, başka pencereye yazma iznini yalnız burada isteyen programa verir.
cat > "$VERI/applications/$KIMLIK.desktop" <<D
[Desktop Entry]
Type=Application
Name=Utter
GenericName=Sesle yazma
Comment=Tuşa basılı tut, konuş, bırak; söylediğin yazılır
Exec=$KOMUT/utter konus
Icon=utter
Terminal=false
Categories=Utility;Qt;KDE;
Keywords=ses;konuş;dikte;mikrofon;yazı;dictation;speech;
StartupNotify=false
OnlyShowIn=KDE;
X-KDE-Wayland-Interfaces=org_kde_kwin_fake_input
D
cat > "$AYAR/systemd/user/utter.service" <<D
[Unit]
Description=Utter
PartOf=graphical-session.target
After=graphical-session.target

[Service]
ExecStart=$KOMUT/utter
Restart=on-failure
RestartSec=1
Slice=session.slice

[Install]
WantedBy=graphical-session.target
D
kbuildsycoca6 >/dev/null 2>&1 || true
dbus-send --session --type=signal /KIconLoader org.kde.KIconLoader.iconChanged int32:0 2>/dev/null || true
systemctl --user daemon-reload 2>/dev/null || true
echo "Utter kuruldu."
if [ $OTOMATIK = 1 ]; then systemctl --user enable --quiet utter.service && echo "Oturum açılınca kendiliğinden başlayacak."; fi
if [ $OTOMATIK = 1 ] || [ $ACIKTI = 1 ]; then systemctl --user restart utter.service; fi
echo "Meta+H'yi basılı tut ve konuş. Tuş: Sistem Ayarları > Kısayollar > Utter."
(exec 3<>/dev/tcp/127.0.0.1/8178) 2>/dev/null || echo "Not: 127.0.0.1:8178'de Whisper sunucusu yok; README'deki whisper-server adımına bak."
