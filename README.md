# Utter

Dictation for KDE Plasma 6. Hold Meta+H, speak, let go; what you said is typed where your cursor is.

[Türkçe](README.tr.md)

- Browser, chat, code editor, terminal: it types into whatever has focus. Your clipboard is left alone.
- The text shows at the bottom of the screen while you speak. A quick tap on Meta+H listens hands-free, another tap types it.
- Audio goes to the [whisper.cpp](https://github.com/ggml-org/whisper.cpp) server on your own computer. The microphone is open only while listening and no audio is written to disk.

The interface is in Turkish.

## Install

```bash
./kur.sh --otomatik
```

Needs Plasma 6 on Wayland, Rust to build, PipeWire to record, and a `whisper-server` on port 8178:

```bash
whisper-server --model ggml-large-v3-turbo-q8_0.bin --port 8178 --inference-path /v1/audio/transcriptions --language en
```

Address, path and language can be changed in `~/.config/utter/ayar.json`:

```json
{ "adres": "127.0.0.1:8178", "yol": "/v1/audio/transcriptions", "dil": "en" }
```

`./kaldir.sh` removes the program and its shortcut.

## Tests

`cargo test -p utter-cekirdek` covers the core. `testler/oturum.sh` presses the real key in an invisible KWin session, plays the `SES` file instead of the microphone and reads what was typed; it needs the `dene` helper from [Stash](https://github.com/oktayyavuz/stash).

## License

[GPL-3.0](LICENSE)
