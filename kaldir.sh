#!/usr/bin/env bash
# Utter'ı ve kısayolunu kaldırır. Whisper sunucusuna dokunmaz.
set -euo pipefail
KIMLIK=io.github.oktayyavuz.utter
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"; AYAR="${XDG_CONFIG_HOME:-$HOME/.config}"; KOMUT="$HOME/.local/bin"
systemctl --user disable --now --quiet utter.service 2>/dev/null || true
if [ -x "$KOMUT/utter" ]; then "$KOMUT/utter" kapat || true; "$KOMUT/utter" tus-birak || true; fi
rm -f "$KOMUT/utter" "$VERI/applications/$KIMLIK.desktop" "$VERI/icons/hicolor/512x512/apps/utter.png" "$AYAR/systemd/user/utter.service"
systemctl --user daemon-reload 2>/dev/null || true
kbuildsycoca6 >/dev/null 2>&1 || true
echo "Utter kaldırıldı."
