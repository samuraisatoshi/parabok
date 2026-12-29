"""Compile Swift CoreGraphics renderer, emit thumbnail + QA frames, and encode 16:9 + 3x 9:16 MP4s."""
from __future__ import annotations

import argparse
import json
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
SWIFT_DIR = HERE / "swift"
OUT_DIR = REPO / "lab" / "videos" / "yt_launch"
SOCIAL_DIR = OUT_DIR / "social"
QA_DIR = OUT_DIR / "qa"
SOCIAL_QA_DIR = SOCIAL_DIR / "qa"
SWIFT_BIN = Path("/tmp/render_parabok_yt")


def encode(mode: str, w: int, h: int, tl_path: Path, m4a_path: Path, out_mp4: Path) -> None:
    tl = json.loads(tl_path.read_text(encoding="utf-8"))
    print(f"Encoding {mode} {w}x{h}@30fps ({tl['total_duration']}s) -> {out_mp4.name}", flush=True)
    p_sw = subprocess.Popen(
        [str(SWIFT_BIN), "--mode", mode, "--timeline", str(tl_path)],
        stdout=subprocess.PIPE, stderr=None,
    )
    p_ff = subprocess.Popen(
        [
            "ffmpeg", "-y", "-v", "error",
            "-f", "rawvideo", "-pix_fmt", "rgba", "-s", f"{w}x{h}", "-r", "30", "-i", "pipe:0",
            "-i", str(m4a_path),
            "-c:v", "libx264", "-profile:v", "high", "-preset", "medium", "-crf", "18",
            "-pix_fmt", "yuv420p", "-c:a", "copy", "-movflags", "+faststart", "-shortest",
            str(out_mp4),
        ],
        stdin=p_sw.stdout, stderr=subprocess.PIPE,
    )
    assert p_sw.stdout is not None
    p_sw.stdout.close()
    _, ff_err = p_ff.communicate()
    sw_rc = p_sw.wait()
    if sw_rc != 0:
        raise SystemExit(f"Swift renderer failed ({out_mp4.name}): rc={sw_rc}")
    if p_ff.returncode != 0:
        raise SystemExit(f"ffmpeg failed ({out_mp4.name}): {ff_err.decode(errors='replace')}")

    info = json.loads(subprocess.check_output(
        ["ffprobe", "-v", "error", "-show_format", "-show_streams", "-of", "json", str(out_mp4)],
        text=True,
    ))
    v_st = next(s for s in info["streams"] if s["codec_type"] == "video")
    a_st = next(s for s in info["streams"] if s["codec_type"] == "audio")
    size_mb = out_mp4.stat().st_size / (1024 * 1024)
    print(
        f"DONE: {out_mp4.name} ({size_mb:.2f} MB) "
        f"video={v_st['codec_name']} {v_st['width']}x{v_st['height']} {v_st['r_frame_rate']} {v_st['pix_fmt']} dur={v_st['duration']}s | "
        f"audio={a_st['codec_name']} {a_st['sample_rate']}Hz dur={a_st['duration']}s",
        flush=True,
    )


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--qa-only", action="store_true")
    ap.add_argument("--master-only", action="store_true")
    ap.add_argument("--social-only", action="store_true")
    args = ap.parse_args()

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    SOCIAL_DIR.mkdir(parents=True, exist_ok=True)
    QA_DIR.mkdir(parents=True, exist_ok=True)
    SOCIAL_QA_DIR.mkdir(parents=True, exist_ok=True)

    swift_files = sorted(str(p) for p in SWIFT_DIR.glob("*.swift"))
    print(f"1. Compiling {len(swift_files)} Swift modules...", flush=True)
    subprocess.run(["swiftc", "-O", *swift_files, "-o", str(SWIFT_BIN)], check=True)

    tl_master = OUT_DIR / "timeline_en-US.json"
    thumb = OUT_DIR / "parabok-youtube-thumbnail-en-US.png"
    cuts = [
        ("cut1_x", "parabok-cut1-x-en-US.mp4"),
        ("cut2_reels", "parabok-cut2-reels-en-US.mp4"),
        ("cut3_tiktok", "parabok-cut3-tiktok-en-US.mp4"),
    ]

    if args.qa_only:
        print("2. Emitting thumbnail + 16:9 QA PNGs...", flush=True)
        subprocess.run(
            [str(SWIFT_BIN), "--mode", "landscape", "--thumbnail", str(thumb), "--timeline", str(tl_master), "--qa-dir", str(QA_DIR)],
            check=True,
        )
        print("3. Emitting 9:16 social QA PNGs...", flush=True)
        for cid, _ in cuts:
            subprocess.run(
                [str(SWIFT_BIN), "--mode", "portrait", "--timeline", str(SOCIAL_DIR / f"{cid}_timeline.json"), "--qa-dir", str(SOCIAL_QA_DIR / cid)],
                check=True,
            )
        print("QA READY.", flush=True)
        return

    if not args.social_only:
        subprocess.run([str(SWIFT_BIN), "--mode", "landscape", "--thumbnail", str(thumb)], check=True)
        encode("landscape", 1920, 1080, tl_master, OUT_DIR / "narration_en-US.m4a", OUT_DIR / "parabok-youtube-en-US.mp4")

    if not args.master_only:
        for cid, mp4_name in cuts:
            encode("portrait", 1080, 1920, SOCIAL_DIR / f"{cid}_timeline.json", SOCIAL_DIR / f"{cid}_narration.m4a", SOCIAL_DIR / mp4_name)


if __name__ == "__main__":
    main()
