# UTTER_KAYNAK: 16 kHz, tek kanal, s16 ham konuşma. BEKLENEN: metinde geçmesi gereken kelime.
pencere; sleep 1.2
UTTER_KAYNAK="$SES" "$UTTER" >"$C/utter.log" 2>&1 & sleep 1.4
cek bos-once
tus _meta _h :2600 ^h ^meta & sleep 1.9; cek dinliyor; wait $!; sleep .1; cek yaziyor; sleep 1.2
Y="$(icerik)"; echo "yazılan: $Y"
esit "basılı tutup bırakınca yazar" evet "$(grep -qi "$BEKLENEN" <<<"$Y" && echo evet)"
esit "Türkçe harfler bozulmaz" evet "$(grep -q '[şğıçöü]' <<<"$Y" && echo evet)"
N=${#Y}
tus meta+h; sleep 2.2; cek serbest; tus meta+h; sleep 3.5; Y2="$(icerik)"
esit "kısa dokunuşla eller serbest" evet "$([ ${#Y2} -gt $((N + 5)) ] && echo evet)"
"$UTTER" konus; sleep .8; "$UTTER" iptal; sleep 1.5
esit "iptal hiçbir şey yazmaz" "$Y2" "$(icerik)"
mkdir -p "$XDG_CONFIG_HOME/utter"; echo '{"adres":"127.0.0.1:9"}' > "$XDG_CONFIG_HOME/utter/ayar.json"
tus _meta _h :700 ^h ^meta; sleep .7; cek hata; esit "sunucu yoksa yazmaz" "$Y2" "$(icerik)"
esit "kayıt süreci kalmaz" "" "$(pgrep -f "cat .*$SES" || true)"
esit "arayüzde hata yok" "" "$(grep -E 'TypeError|ReferenceError|Error:|is not (defined|a function|a type)|kaydedilemedi' "$C/utter.log" | head -3)"
