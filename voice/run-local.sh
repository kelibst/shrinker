#!/usr/bin/env bash
# Start Voicebox on this Linux laptop as a local web app (no Linux desktop build exists).
# Data (voices, clones, generated audio) and models live on ORICO-1TB; the code and venv on drive D.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
ORICO=/media/Kelib/ORICO-1TB
if [ ! -d "$ORICO/voicebox" ]; then
  echo "ORICO-1TB is not plugged in: voices and models live there. Plug it in and run again." >&2; exit 1
fi
export VOICEBOX_MODELS_DIR="$ORICO/voicebox/models"
export HF_HOME="$ORICO/voicebox/hf-home"
export VOICEBOX_WATERMARK=0   # owner, 2026-11-13: no Perth watermark on Chatterbox output
export NUMBA_CACHE_DIR="$ORICO/voicebox/numba-cache"
export TMPDIR="$ORICO/voicebox/tmp"; mkdir -p "$TMPDIR"
PORT=17493 URL=http://127.0.0.1:17493
if curl -fs "$URL/health" >/dev/null 2>&1; then echo "Voicebox already running: $URL"; [ -z "${VOICEBOX_NO_BROWSER:-}" ] && { xdg-open "$URL" >/dev/null 2>&1 || true; }; exit 0; fi
# Started by Keli Toolbox (VOICEBOX_NO_BROWSER=1): it shows the page itself, so don't open a tab.
[ -z "${VOICEBOX_NO_BROWSER:-}" ] && ( for _ in $(seq 120); do sleep 2; curl -fs "$URL/health" >/dev/null 2>&1 && { echo "Open $URL"; xdg-open "$URL" >/dev/null 2>&1; break; }; done ) &
exec backend/venv/bin/python -m backend.main --host 127.0.0.1 --port $PORT --data-dir "$ORICO/voicebox/data"
