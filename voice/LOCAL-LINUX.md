# Voicebox on this Linux laptop (local web app)

Voicebox ships no Linux build, so on this machine it runs as the Docker image does, without Docker: the Python
backend serves the built web UI on http://127.0.0.1:17493. Windows and Mac use the normal installers from
https://github.com/jamiepine/voicebox/releases.

This folder is `voice/` inside **Keli Toolbox** (`projects/kelitools`, moved there 2026-12-04 from
`projects/voicebox`). The Toolbox's **Voice** tab starts it and shows it; it also still runs on its own.

## Start it

```bash
voicebox            # = ./run-local.sh: starts the server and opens the browser
kelitools voice     # same, without opening a browser tab
```

Stop it with Ctrl+C in that terminal. **ORICO-1TB must be plugged in**: models, voices and generated audio live there.

| What | Where |
|---|---|
| Code, `backend/venv` (CPU torch, 2.2 GB), `frontend/` (built web UI) | this folder, drive D |
| Database, voice profiles, generated audio (`data/generations/*.wav`) | `/media/Kelib/ORICO-1TB/voicebox/data` |
| Models (`VOICEBOX_MODELS_DIR`) | `/media/Kelib/ORICO-1TB/voicebox/models` |
| Server log, when started in the background | `/media/Kelib/ORICO-1TB/voicebox/server.log` |

`models/models--ResembleAI--chatterbox-turbo` is a link to the copy the movie-recaps project already downloaded.

## Voices set up

- **Michael (movie narrator)**: Kokoro `am_michael`, the *In His Shoes* recap voice.
- **Bella**: Kokoro `af_bella`.
- **Test clone (synthetic)**: Chatterbox Turbo cloned from a machine-made reference (not a real person). Engine test.

Watermark: Chatterbox normally hides a Perth watermark in every clip. `run-local.sh` sets `VOICEBOX_WATERMARK=0`
(owner, 2026-11-13), so clips here carry none; unset it to turn the watermark back on.

Tone (Chatterbox Turbo only): put a tag in the text, e.g. `[dramatic]`, `[whispering]`, `[happy]`, `[sarcastic]`,
`[narration]`, or sounds like `[laugh]`, `[sigh]`. Kokoro voices ignore tags; they have speed only.

On this CPU, Kokoro is faster than real time; a cloned voice takes several minutes per minute of speech.

## Rebuild from scratch

```bash
uv venv --python /usr/bin/python3.12 backend/venv
export VIRTUAL_ENV=$PWD/backend/venv
uv pip install "torch==2.11.*" "torchaudio==2.11.*" --index-url https://download.pytorch.org/whl/cpu
# requirements.txt minus Japanese/Chinese G2P: pyopenjtalk (misaki[ja]) fails to compile here
sed -e 's/misaki\[en,ja,zh\]/misaki[en]/' -e '/^unidic-lite/d' backend/requirements.txt > /tmp/req.txt
uv pip install -r /tmp/req.txt "torch==2.11.*" "torchaudio==2.11.*" \
    --extra-index-url https://download.pytorch.org/whl/cpu --index-strategy unsafe-best-match
uv pip install --no-deps chatterbox-tts hume-tada omnivoice
uv pip install "torch==2.11.*" git+https://github.com/QwenLM/Qwen3-TTS.git \
    --extra-index-url https://download.pytorch.org/whl/cpu --index-strategy unsafe-best-match
# web UI, as the Dockerfile builds it (package.json without the tauri workspace)
cp package.json /tmp/pkg.json && sed -i '/"tauri"/d' package.json && sed -i -z 's/,\n  ]/\n  ]/' package.json
bun install --no-save && (cd web && bunx --bun vite build); cp /tmp/pkg.json package.json
rm -rf frontend && cp -r web/dist frontend
```

A native desktop window (Tauri) would need `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev
libayatana-appindicator3-dev libssl-dev build-essential`, a Rust toolchain, then `just setup && just build`.
