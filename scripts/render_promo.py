#!/usr/bin/env python3
"""
CraftLab AI — Multilingual Narrated Promo Video & GIF Renderer.
Combines a raw live-interface capture with natural neural TTS narration (edge-tts)
and burned-in captions using FFmpeg.

Usage:
  python scripts/render_promo.py --video media/raw_walkthrough.mp4 --narration scripts/narrations/en.json --out docs/assets/promo.mp4 --gif docs/assets/demo.gif
  python scripts/render_promo.py --video media/raw_walkthrough.mp4 --narration scripts/narrations/pt-BR.json --out docs/assets/promo-pt-BR.mp4
"""
import argparse
import asyncio
import json
import subprocess
import tempfile
from pathlib import Path

import edge_tts


def ffprobe_duration(path: Path) -> float:
    out = subprocess.check_output(
        [
            "ffprobe", "-v", "error", "-show_entries", "format=duration",
            "-of", "default=noprint_wrappers=1:nokey=1", str(path),
        ],
        text=True,
    ).strip()
    return float(out)


def fmt_srt_time(seconds: float) -> str:
    ms = int(round(seconds * 1000))
    h, rem = divmod(ms, 3600_000)
    m, rem = divmod(rem, 60_000)
    s, ms = divmod(rem, 1000)
    return f"{h:02d}:{m:02d}:{s:02d},{ms:03d}"


async def synth_segments(cfg: dict, tmp_dir: Path) -> tuple[Path, Path, float]:
    voice = cfg["voice"]
    rate = cfg.get("rate", "+0%")
    segments = cfg["segments"]

    audio_parts = []
    srt_lines = []
    cursor = 0.0
    gap = 0.45

    silence_path = tmp_dir / "silence.mp3"
    subprocess.run(
        [
            "ffmpeg", "-y", "-f", "lavfi", "-i", "anullsrc=r=24000:cl=mono",
            "-t", str(gap), "-q:a", "9", "-acodec", "libmp3lame", str(silence_path),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )

    for idx, seg in enumerate(segments, start=1):
        seg_mp3 = tmp_dir / f"seg_{idx:02d}.mp3"
        communicate = edge_tts.Communicate(seg["text"], voice=voice, rate=rate)
        await communicate.save(str(seg_mp3))
        dur = ffprobe_duration(seg_mp3)

        start = cursor
        end = cursor + dur
        srt_lines.append(f"{idx}\n{fmt_srt_time(start)} --> {fmt_srt_time(end)}\n{seg['caption']}\n")
        audio_parts.append(seg_mp3)
        cursor = end

        if idx < len(segments):
            audio_parts.append(silence_path)
            cursor += gap

    concat_list = tmp_dir / "concat.txt"
    concat_list.write_text(
        "\n".join(f"file '{p.as_posix()}'" for p in audio_parts),
        encoding="utf-8",
    )
    narration_wav = tmp_dir / "narration.wav"
    subprocess.run(
        [
            "ffmpeg", "-y", "-f", "concat", "-safe", "0", "-i", str(concat_list),
            "-ar", "48000", "-ac", "2", str(narration_wav),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )

    srt_path = tmp_dir / "captions.srt"
    srt_path.write_text("\n".join(srt_lines), encoding="utf-8")
    return narration_wav, srt_path, cursor + 0.5


def render_video(video_in: Path, narration_wav: Path, srt_path: Path, total_dur: float, out_mp4: Path, out_gif: Path | None):
    raw_dur = ffprobe_duration(video_in)
    pts_scale = max(0.35, min(2.5, total_dur / max(raw_dur, 0.5)))

    srt_escaped = str(srt_path).replace("\\", "/").replace(":", "\\:")
    style = (
        "FontName=Segoe UI,FontSize=15,PrimaryColour=&H00F2F7F6,"
        "OutlineColour=&H000B0A0A,BackColour=&H990B0A0A,BorderStyle=4,"
        "Outline=1,Shadow=0,MarginV=24,Bold=1"
    )
    vf = (
        f"setpts={pts_scale:.4f}*PTS,"
        f"scale=1280:720:force_original_aspect_ratio=decrease,"
        f"pad=1280:720:(ow-iw)/2:(oh-ih)/2:color=#0A0A0B,"
        f"subtitles='{srt_escaped}':force_style='{style}'"
    )

    out_mp4.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [
            "ffmpeg", "-y",
            "-i", str(video_in),
            "-i", str(narration_wav),
            "-vf", vf,
            "-c:v", "libx264", "-preset", "medium", "-crf", "22", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-b:a", "192k",
            "-t", f"{total_dur:.2f}",
            "-movflags", "+faststart",
            str(out_mp4),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )

    if out_gif:
        out_gif.parent.mkdir(parents=True, exist_ok=True)
        gif_dur = min(10.0, raw_dur)
        subprocess.run(
            [
                "ffmpeg", "-y",
                "-i", str(video_in),
                "-t", f"{gif_dur:.2f}",
                "-vf", "fps=10,scale=840:-1:flags=lanczos,split[s0][s1];[s0]palettegen=max_colors=128[p];[s1][p]paletteuse=dither=bayer",
                str(out_gif),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )


def main():
    parser = argparse.ArgumentParser(description="Render narrated promo video & GIF.")
    parser.add_argument("--video", required=True, type=Path, help="Raw interface capture MP4")
    parser.add_argument("--narration", required=True, type=Path, help="Narration JSON file")
    parser.add_argument("--out", required=True, type=Path, help="Output narrated MP4 path")
    parser.add_argument("--gif", type=Path, default=None, help="Optional output GIF path")
    args = parser.parse_args()

    cfg = json.loads(args.narration.read_text(encoding="utf-8"))
    with tempfile.TemporaryDirectory() as td:
        tmp_dir = Path(td)
        wav, srt, total_dur = asyncio.run(synth_segments(cfg, tmp_dir))
        render_video(args.video, wav, srt, total_dur, args.out, args.gif)
    print(f"Rendered: {args.out}" + (f" & {args.gif}" if args.gif else ""))


if __name__ == "__main__":
    main()
