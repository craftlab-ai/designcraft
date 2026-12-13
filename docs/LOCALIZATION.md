# Translating & Re-Rendering Promo Videos in Other Languages

All official release assets for **DesignCraft** are produced in **English (`en`)** first, using natural human-like neural narration (`edge-tts`) synced to the real native-Rust interface capture (`docs/assets/walkthrough.mp4`).

You can generate a localized version — such as **Portuguese (PT-BR)**, **Spanish**, **French**, or **Japanese** — in under 30 seconds without re-recording the screen.

## Prerequisites

```bash
pip install edge-tts
# Ensure ffmpeg and ffprobe are on your PATH
ffmpeg -version
```

## 1. Ready-to-Use Portuguese (PT-BR) Version

A complete PT-BR narration script is already included at `scripts/narrations/pt-BR.json` using the natural neural voice `pt-BR-AntonioNeural` (or swap to `pt-BR-ThalitaMultilingualNeural`).

Run:

```bash
python scripts/render_promo.py \
  --video docs/assets/walkthrough.mp4 \
  --narration scripts/narrations/pt-BR.json \
  --out docs/assets/promo-pt-BR.mp4
```

## 2. Adding Any New Language

1. Copy `scripts/narrations/en.json` to `scripts/narrations/<lang-code>.json` (e.g. `es-ES.json`).
2. Translate each `text` (spoken narration) and `caption` (on-screen lower-third banner) inside `segments`.
3. Pick a natural neural voice from `edge-tts --list-voices`:
   - **English (US):** `en-US-ChristopherNeural` / `en-US-AriaNeural`
   - **Portuguese (BR):** `pt-BR-AntonioNeural` / `pt-BR-ThalitaMultilingualNeural`
   - **Spanish:** `es-ES-AlvaroNeural` / `es-MX-DaliaNeural`
   - **French:** `fr-FR-HenriNeural` / `fr-FR-DeniseNeural`
4. Render the localized video:

```bash
python scripts/render_promo.py \
  --video docs/assets/walkthrough.mp4 \
  --narration scripts/narrations/<lang-code>.json \
  --out docs/assets/promo-<lang-code>.mp4
```

The script automatically synthesizes natural speech, aligns the video playback speed to match the translated narration length, burns styled CraftLab captions, and exports an H.264/AAC MP4 ready for YouTube, LinkedIn, and X.
