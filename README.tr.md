# Utter

KDE Plasma 6 için sesle yazma. Meta+H'yi basılı tut, konuş, bırak; söylediğin imlecin olduğu yere yazılır.

[English](README.md)

- Tarayıcı, sohbet, kod düzenleyici, terminal: odak neredeyse oraya yazar. Panoya dokunmaz.
- Konuşurken metin ekranın altında belirir. Meta+H'ye kısa dokunursan eller serbest dinler, yeniden dokununca yazar.
- Ses, bilgisayarındaki [whisper.cpp](https://github.com/ggml-org/whisper.cpp) sunucusuna gider. Mikrofon yalnız dinlerken açılır, ses diske yazılmaz.

## Kurulum

```bash
./kur.sh --otomatik
```

Wayland üzerinde Plasma 6, derlemek için Rust, kayıt için PipeWire ve 8178 portunda çalışan bir `whisper-server` ister:

```bash
whisper-server --model ggml-large-v3-turbo-q8_0.bin --port 8178 --inference-path /v1/audio/transcriptions --language tr
```

Adres, yol ve dil `~/.config/utter/ayar.json` içinden değişir:

```json
{ "adres": "127.0.0.1:8178", "yol": "/v1/audio/transcriptions", "dil": "tr" }
```

`./kaldir.sh` programı ve kısayolu kaldırır.

## Testler

`cargo test -p utter-cekirdek` çekirdeği dener. `testler/oturum.sh` görünmez bir KWin oturumunda tuşa gerçekten basar, mikrofon yerine `SES` dosyasını dinletir ve yazılanı okur; [Stash](https://github.com/oktayyavuz/stash)'teki `dene` yardımcısını ister.

## Lisans

[GPL-3.0](LICENSE)
