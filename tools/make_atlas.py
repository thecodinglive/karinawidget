#!/usr/bin/env python3
"""프레임 PNG(알파 포함) 폴더를 아틀라스 WebP 한 장으로 합친다.

사용법:
    pip install pillow
    python3 tools/make_atlas.py frames/ --cols 5 --out assets/atlas.webp

출력된 config 값을 assets/config.toml에 적으면 된다.
모든 프레임은 첫 프레임 크기로 맞춰진다.
"""
import argparse
import math
from pathlib import Path

from PIL import Image


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("frames_dir", type=Path)
    parser.add_argument("--cols", type=int, default=5)
    parser.add_argument("--out", type=Path, default=Path("assets/atlas.webp"))
    parser.add_argument("--quality", type=int, default=86)
    args = parser.parse_args()

    files = sorted(args.frames_dir.glob("*.png"))
    if not files:
        raise SystemExit(f"{args.frames_dir}에 PNG 프레임이 없습니다")

    frames = [Image.open(f).convert("RGBA") for f in files]
    frame_w, frame_h = frames[0].size
    frames = [
        f if f.size == (frame_w, frame_h) else f.resize((frame_w, frame_h), Image.LANCZOS)
        for f in frames
    ]

    cols = args.cols
    rows = math.ceil(len(frames) / cols)
    atlas = Image.new("RGBA", (frame_w * cols, frame_h * rows), (0, 0, 0, 0))
    for i, frame in enumerate(frames):
        atlas.alpha_composite(frame, ((i % cols) * frame_w, (i // cols) * frame_h))

    args.out.parent.mkdir(parents=True, exist_ok=True)
    atlas.save(args.out, quality=args.quality, method=6)
    print(f"{args.out}: {atlas.width}x{atlas.height}, {args.out.stat().st_size} bytes")
    print("\nassets/config.toml에 적을 값:")
    print(f"frame_count = {len(frames)}")
    print(f"cols = {cols}")
    print(f"frame_w = {frame_w}")
    print(f"frame_h = {frame_h}")


if __name__ == "__main__":
    main()
